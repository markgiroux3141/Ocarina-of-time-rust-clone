//! A room as faces (docs/adr/0114): what it is once it's **carved**. Until then a room is drawn, and its
//! walls follow its plan; from then on it's these faces, which are pushed, cut and opened by hand.
//!
//! - **A face is flat, with any number of corners** and holes in it, not a triangle. It looks into the
//!   room: its corners go counter-clockwise seen from the air.
//! - **The room stays closed.** Every edge has a face on either side of it, and no operation leaves
//!   one open. One that would is refused, and says why.
//! - **Pushing is one thing** (`push`), not a choice of ways: the face moves and sides grow behind it. A
//!   side that lies in a neighbour's plane isn't a new face but more of that neighbour, or less of it. So
//!   a whole wall slides, a panel in its middle becomes a block or an alcove, and a panel that stands on
//!   the floor becomes a pillar on the floor.
//! - **Everything else is lines on a face** (`draw`): closed ones make a panel, others cut it in two.
//! - **A texture is laid once** (`Face::lay`), as a map from where a point is to where that is in the
//!   picture, and stays when the face is moved or cut.

use crate::geom::{P2, P3};
use crate::mesh::Mesh;
use crate::theme::Theme;
use serde::{Deserialize, Serialize};
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Corners nearer than this are one.
const WELD: f64 = 0.1;
/// How far from a face's plane a corner may be for the face to be flat.
const FLAT: f64 = 0.5;
/// Two faces look the same way: the cosine between them is at least this.
const SAME: f64 = 0.9999;

pub type Ring = Vec<usize>;

/// Where a point is in a texture: `u` and `v` as a, b, c, d of ax + by + cz + d.
pub type Lay = [[f64; 4]; 2];

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Carved {
    /// x east, y north, z up.
    pub corners: Vec<P3>,
    pub faces: Vec<Face>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub water: Vec<Pool>,
}

/// Water standing in a carved room, up to `z` within `ring`: whatever's in the way of it stands out of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pool {
    pub ring: Vec<P2>,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Face {
    /// Its corners, counter-clockwise seen from the air before it.
    pub ring: Ring,
    /// The holes in it, clockwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Ring>,
    /// What it's made of, by the theme's name for it.
    pub material: String,
    /// What it is to walk on or climb.
    pub surface: String,
    pub lay: Lay,
}

/// Which way faces go when they're pushed.
#[derive(Debug, Clone, Copy)]
enum Way {
    /// Each straight ahead.
    Ahead(f64),
    /// The same, along whatever neighbours stand at a slant to it.
    Along(f64),
    /// All the same way.
    By(P3),
}

impl Way {
    fn far(self) -> f64 {
        match self {
            Way::Ahead(by) | Way::Along(by) => by.abs(),
            Way::By(by) => len(by),
        }
    }

    /// Part `t` of it.
    fn part(self, t: f64) -> Way {
        match self {
            Way::Ahead(by) => Way::Ahead(by * t),
            Way::Along(by) => Way::Along(by * t),
            Way::By(by) => Way::By(by.map(|x| x * t)),
        }
    }

    /// How a face that looks along `n` goes.
    fn of(self, n: P3) -> P3 {
        match self {
            Way::Ahead(by) | Way::Along(by) => n.map(|x| x * by),
            Way::By(by) => by,
        }
    }
}

/// What a new face is made of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub name: String,
    pub material: String,
    pub surface: String,
    /// How big one repeat of the texture is, across and up.
    pub tile: [f64; 2],
    /// Its texture goes once from the wall's foot to its top.
    pub fit: bool,
}

/// What the theme makes floors, walls and ceilings of.
#[derive(Debug, Clone, PartialEq)]
pub struct Looks {
    pub floor: Look,
    pub wall: Look,
    pub ceiling: Look,
    /// Every one there is to choose from, these three first. Other themes' are `<theme>:<name>`.
    pub all: Vec<Look>,
    /// What walls' feet and trims are made of.
    pub strips: HashSet<String>,
    /// What its floors are made of.
    pub floors: HashSet<String>,
}

impl Looks {
    pub fn of(theme: &Theme) -> Looks {
        let floor = Look { name: "floor".into(), material: theme.floor.material.clone(), surface: theme.floor.surface.clone(), tile: [theme.floor.tile; 2], fit: false };
        let ceiling = match &theme.ceiling {
            Some(c) => Look { name: "ceiling".into(), material: c.material.clone(), surface: c.surface.clone(), tile: [c.tile, c.tile_v.unwrap_or(c.tile)], fit: false },
            None => Look { name: "ceiling".into(), surface: "wall".into(), ..floor.clone() },
        };
        // The last of the theme's rules is what a wall is when nothing else is said.
        let usual = theme.wall_rules.last().map(|r| r.style.clone()).unwrap_or_default();
        let wall = |name: &String, s: &crate::theme::WallStyle| {
            let high = s.band.or(s.caps.as_ref().map(|c| c.tile_v)).unwrap_or(s.tile_u);
            Look { name: name.clone(), material: s.material.clone(), surface: s.surface.clone(), tile: [s.tile_u, high], fit: s.band.is_none() }
        };
        let own = theme.wall_styles.get_key_value(&usual).or_else(|| theme.wall_styles.iter().next()).map_or(floor.clone(), |(k, s)| wall(k, s));
        let mut all = vec![floor.clone(), own.clone(), ceiling.clone()];
        let floors = theme.floors.iter().map(|(k, f)| Look { name: k.clone(), material: f.material.clone(), surface: f.surface.clone(), tile: [f.tile; 2], fit: false });
        all.extend(floors.chain(theme.wall_styles.iter().filter(|(k, _)| **k != own.name).map(|(k, s)| wall(k, s))));
        // a style with grass and a foot has its rock alone too
        all.extend(theme.wall_styles.iter().filter_map(|(k, s)| {
            let (material, high) = s.body()?;
            Some(Look { name: format!("{k} (plain)"), material, surface: s.surface.clone(), tile: [s.tile_u, high], fit: false })
        }));
        // its own before the other themes'
        all[3..].sort_by_key(|l| l.name.contains(':'));
        let strips = theme.wall_styles.values().flat_map(|s| [&s.foot, &s.trim]).flatten().filter_map(|s| Some(theme.wall_styles.get(&s.style)?.material.clone())).collect();
        let floors = theme.floors.values().chain([&theme.floor]).map(|f| f.material.clone()).collect();
        Looks { floor, wall: own, ceiling, all, strips, floors }
    }

    /// The one for a face that looks along `n`.
    pub fn facing(&self, n: P3) -> &Look {
        if n[2] > 0.5 {
            &self.floor
        } else if n[2] < -0.5 {
            &self.ceiling
        } else {
            &self.wall
        }
    }
}

// ---- vectors ----------------------------------------------------------------------------------

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn along(a: P3, d: P3, t: f64) -> P3 {
    [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t]
}

pub fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross3(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn len(a: P3) -> f64 {
    dot3(a, a).sqrt()
}

pub fn unit(a: P3) -> P3 {
    let l = len(a).max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Which way is right and which is up on a face that looks along `n`: right is level, unless the face
/// is itself.
pub fn axes(n: P3) -> (P3, P3) {
    let right = if n[2].abs() > 0.98 { [1.0, 0.0, 0.0] } else { unit([-n[1], n[0], 0.0]) };
    let up = unit(cross3(n, right));
    (unit(cross3(up, n)), up)
}

/// How far `p` is from the line from `a` to `b`, and how far along it, 0 to 1.
fn from_line(p: P3, a: P3, b: P3) -> (f64, f64) {
    let d = sub(b, a);
    let t = dot3(sub(p, a), d) / dot3(d, d).max(1e-12);
    (len(sub(p, along(a, d, t))), t)
}

fn area(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
}

fn inside(p: P2, ring: &[P2]) -> bool {
    crate::geom::point_in_poly(p, ring)
}

/// A face's plane laid flat: from a point in it to two numbers.
struct Flat {
    o: P3,
    r: P3,
    u: P3,
}

impl Flat {
    fn at(&self, p: P3) -> P2 {
        let d = sub(p, self.o);
        [dot3(d, self.r), dot3(d, self.u)]
    }
}

impl Face {
    /// Its rings: the one round it, then its holes.
    pub fn rings(&self) -> impl Iterator<Item = &Ring> {
        std::iter::once(&self.ring).chain(&self.holes)
    }

    fn rings_mut(&mut self) -> impl Iterator<Item = &mut Ring> {
        std::iter::once(&mut self.ring).chain(&mut self.holes)
    }

    /// Its edges, each from one corner to the next, the face on its left.
    pub fn edges(&self) -> impl Iterator<Item = [usize; 2]> + '_ {
        self.rings().flat_map(|r| (0..r.len()).map(|i| [r[i], r[(i + 1) % r.len()]]))
    }

    pub fn uv(&self, p: P3) -> P2 {
        self.lay.map(|l| l[0] * p[0] + l[1] * p[1] + l[2] * p[2] + l[3])
    }
}

/// `look`'s texture on a face that looks along `n`, whose heights are from `lo` to `hi`: in the room's
/// own measures, so that it goes on from one face to the next in the same plane.
pub fn lay(look: &Look, n: P3, lo: f64, hi: f64) -> Lay {
    let (r, u) = axes(n);
    let s = [r[0] / look.tile[0], r[1] / look.tile[0], r[2] / look.tile[0], 0.0];
    if look.fit && u[2] > 0.3 && hi - lo > 1.0 {
        return [s, [0.0, 0.0, 1.0 / (hi - lo), -lo / (hi - lo)]];
    }
    [s, [u[0] / look.tile[1], u[1] / look.tile[1], u[2] / look.tile[1], 0.0]]
}

impl Carved {
    // ---- what's there --------------------------------------------------------------------------

    /// Face `f`, and if it's a wall the foot and the trim it has, or the wall whose foot or trim it is
    /// with the other one: what's one wall to whoever points at it.
    pub fn whole(&self, f: usize, looks: &Looks) -> Vec<usize> {
        let mut out = vec![f];
        let mut next = 0;
        while next < out.len() {
            let a = out[next];
            next += 1;
            let strip = |f: usize| looks.strips.contains(&self.faces[f].material);
            for b in 0..self.faces.len() {
                if !out.contains(&b) && strip(a) != strip(b) && self.in_one(a, b) {
                    out.push(b);
                }
            }
        }
        out
    }

    /// Which way face `f` looks: into the room.
    pub fn normal(&self, f: usize) -> P3 {
        let r = &self.faces[f].ring;
        let mut n = [0.0; 3];
        for i in 0..r.len() {
            let (a, b) = (self.corners[r[i]], self.corners[r[(i + 1) % r.len()]]);
            n = [n[0] + (a[1] - b[1]) * (a[2] + b[2]), n[1] + (a[2] - b[2]) * (a[0] + b[0]), n[2] + (a[0] - b[0]) * (a[1] + b[1])];
        }
        unit(n)
    }

    /// The middle of its corners.
    pub fn middle(&self, f: usize) -> P3 {
        let r = &self.faces[f].ring;
        r.iter().fold([0.0; 3], |m, &c| along(m, self.corners[c], 1.0 / r.len() as f64))
    }

    fn flat(&self, f: usize) -> Flat {
        let (r, u) = axes(self.normal(f));
        Flat { o: self.middle(f), r, u }
    }

    /// How far `p` is before face `f`'s plane.
    pub fn before(&self, f: usize, p: P3) -> f64 {
        dot3(sub(p, self.middle(f)), self.normal(f))
    }

    /// Its lowest and highest corner's height.
    fn heights(&self, f: usize) -> (f64, f64) {
        self.faces[f].ring.iter().map(|&c| self.corners[c][2]).fold((f64::MAX, f64::MIN), |(a, b), z| (a.min(z), b.max(z)))
    }

    pub fn area(&self, f: usize) -> f64 {
        let flat = self.flat(f);
        self.faces[f].rings().map(|r| area(&r.iter().map(|&c| flat.at(self.corners[c])).collect::<Vec<_>>())).sum()
    }

    /// Whether `p`, a point in its plane, is on face `f`.
    pub fn on(&self, f: usize, p: P3) -> bool {
        let flat = self.flat(f);
        let q = flat.at(p);
        let round = |r: &Ring| inside(q, &r.iter().map(|&c| flat.at(self.corners[c])).collect::<Vec<_>>());
        round(&self.faces[f].ring) && !self.faces[f].holes.iter().any(round)
    }

    /// The face a ray meets first, and how far along `d` (a unit vector) it is: from the side it looks to,
    /// or with `behind` from the back.
    pub fn hit(&self, o: P3, d: P3, behind: bool) -> Option<(usize, f64)> {
        let mut best: Option<(usize, f64)> = None;
        for f in 0..self.faces.len() {
            let n = self.normal(f);
            let k = dot3(n, d);
            if if behind { k < 1e-6 } else { k > -1e-6 } {
                continue;
            }
            let t = -self.before(f, o) / k;
            if t > 1e-3 && best.is_none_or(|b| t < b.1) && self.on(f, along(o, d, t)) {
                best = Some((f, t));
            }
        }
        best
    }

    /// The face nearest `p` of those that look about along `n`.
    pub fn face_at(&self, p: P3, n: P3) -> Option<usize> {
        let n = unit(n);
        let fits = (0..self.faces.len()).filter(|&f| dot3(self.normal(f), n) > 0.7 && self.on(f, along(p, self.normal(f), -self.before(f, p))));
        fits.min_by(|&a, &b| self.before(a, p).abs().total_cmp(&self.before(b, p).abs()))
    }

    /// The face on the other side of each edge, by the edge as the face itself has it.
    pub fn sides(&self) -> HashMap<[usize; 2], usize> {
        (0..self.faces.len()).flat_map(|f| self.faces[f].edges().map(move |e| (e, f))).collect()
    }

    /// The edges that haven't one face on either side: none in a room that's closed.
    pub fn open(&self) -> Vec<[usize; 2]> {
        let mut all: HashMap<[usize; 2], usize> = HashMap::new();
        self.faces.iter().flat_map(Face::edges).for_each(|e| *all.entry(e).or_default() += 1);
        all.iter().filter(|(e, n)| **n != 1 || !all.contains_key(&[e[1], e[0]])).map(|x| *x.0).collect()
    }

    /// The faces that aren't flat any more: the game bends them along lines nobody chose.
    pub fn bent(&self) -> Vec<usize> {
        self.bent_by(FLAT)
    }

    fn bent_by(&self, far: f64) -> Vec<usize> {
        (0..self.faces.len()).filter(|&f| self.faces[f].edges().any(|e| self.before(f, self.corners[e[0]]).abs() > far)).collect()
    }

    // ---- lines on a face -----------------------------------------------------------------------

    /// The corner at `p`, a point on face `f`: one that's there, a new one on an edge (on both sides of
    /// it), or a new one in the face's middle, of which nothing is made yet.
    fn corner(&mut self, f: usize, p: P3) -> usize {
        for e in self.faces[f].edges() {
            if len(sub(self.corners[e[0]], p)) < WELD {
                return e[0];
            }
        }
        let on = self.faces[f].edges().find(|e| {
            let (d, t) = from_line(p, self.corners[e[0]], self.corners[e[1]]);
            d < WELD && (0.0..=1.0).contains(&t)
        });
        self.corners.push(p);
        let c = self.corners.len() - 1;
        if let Some([a, b]) = on {
            self.split_edge(a, b, c);
        }
        c
    }

    /// Puts corner `c` between `a` and `b`, in every face with that edge.
    fn split_edge(&mut self, a: usize, b: usize, c: usize) {
        for r in self.faces.iter_mut().flat_map(Face::rings_mut) {
            let mut i = 0;
            while i < r.len() {
                let (x, y) = (r[i], r[(i + 1) % r.len()]);
                if [x, y] == [a, b] || [x, y] == [b, a] {
                    r.insert(i + 1, c);
                    i += 1;
                }
                i += 1;
            }
        }
    }

    /// Draws `line` on face `f`, `closed` or from edge to edge, and returns the faces it makes of it. The
    /// first keeps the number `f`; of a closed line, the last is what's inside it.
    pub fn draw(&mut self, f: usize, line: &[P3], closed: bool) -> Result<Vec<usize>, String> {
        let was = self.clone();
        self.try_draw(f, line, closed).inspect_err(|_| *self = was)
    }

    fn try_draw(&mut self, f: usize, line: &[P3], closed: bool) -> Result<Vec<usize>, String> {
        if line.len() < if closed { 3 } else { 2 } {
            return Err(if closed { "a panel has three corners or more" } else { "a cut has two ends" }.into());
        }
        let n = self.normal(f);
        // onto the face, and onto its edges where it nearly touches them
        let line: Vec<P3> = line.iter().map(|&p| along(p, n, -self.before(f, p))).map(|p| self.near_edge(f, p)).collect();
        let c: Vec<usize> = line.iter().map(|&p| self.corner(f, p)).collect();
        let pairs = if closed { c.len() } else { c.len() - 1 };
        let mut chords: Vec<[usize; 2]> = vec![];
        for i in 0..pairs {
            let e = [c[i], c[(i + 1) % c.len()]];
            if e[0] == e[1] {
                continue;
            }
            // through any corner that's on its way
            let (a, b) = (self.corners[e[0]], self.corners[e[1]]);
            let mut on: Vec<(f64, usize)> = self.faces[f].edges().map(|x| x[0]).chain(c.iter().copied()).filter(|x| !e.contains(x)).filter_map(|x| {
                let (d, t) = from_line(self.corners[x], a, b);
                (d < WELD && t > 0.0 && t < 1.0).then_some((t, x))
            }).collect();
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            on.dedup_by_key(|x| x.1);
            let way: Vec<usize> = std::iter::once(e[0]).chain(on.into_iter().map(|x| x.1)).chain([e[1]]).collect();
            chords.extend(way.windows(2).map(|w| [w[0], w[1]]));
        }
        let old: HashSet<[usize; 2]> = self.faces[f].edges().flat_map(|e| [e, [e[1], e[0]]]).collect();
        chords.retain(|e| !old.contains(e));
        if chords.is_empty() {
            return Err("it's on the face's edge already".into());
        }
        if !closed {
            let ring: HashSet<usize> = self.faces[f].edges().map(|e| e[0]).collect();
            if !ring.contains(&c[0]) || !ring.contains(&c[c.len() - 1]) {
                return Err("a cut goes from edge to edge".into());
            }
        }
        // nothing may cross
        let flat = self.flat(f);
        let q = |c: usize| flat.at(self.corners[c]);
        let edges: Vec<[usize; 2]> = self.faces[f].edges().collect();
        for (i, a) in chords.iter().enumerate() {
            let m = self.half(a);
            if !self.on(f, m) {
                return Err("it goes outside the face".into());
            }
            for b in edges.iter().chain(&chords[i + 1..]) {
                if !a.iter().any(|x| b.contains(x)) && cross_over(q(a[0]), q(a[1]), q(b[0]), q(b[1])) {
                    return Err("it goes over an edge, or over itself".into());
                }
            }
        }
        let both = chords.iter().flat_map(|&[a, b]| [[a, b], [b, a]]);
        let made = trace(&edges.into_iter().chain(both).collect::<Vec<_>>(), &q)?;
        if made.len() < 2 {
            return Err("it doesn't part the face".into());
        }
        // what's inside a closed line last
        let within = |x: &(Ring, Vec<Ring>)| closed && x.0.iter().all(|k| c.contains(k) || line_has(self, &line, *k));
        let mut made = made;
        made.sort_by_key(within);
        let like = self.faces[f].clone();
        let mut out = vec![];
        for (k, (ring, holes)) in made.into_iter().enumerate() {
            let face = Face { ring, holes, ..like.clone() };
            if k == 0 {
                self.faces[f] = face;
                out.push(f);
            } else {
                self.faces.push(face);
                out.push(self.faces.len() - 1);
            }
        }
        Ok(out)
    }

    fn half(&self, e: &[usize; 2]) -> P3 {
        let (a, b) = (self.corners[e[0]], self.corners[e[1]]);
        along(a, sub(b, a), 0.5)
    }

    /// `p`, on the corner or the edge of `f` it's within a hair of.
    fn near_edge(&self, f: usize, p: P3) -> P3 {
        /// How near is on it.
        const NEAR: f64 = 0.6;
        if let Some(c) = self.faces[f].edges().map(|e| self.corners[e[0]]).find(|&c| len(sub(c, p)) < NEAR) {
            return c;
        }
        for e in self.faces[f].edges() {
            let (a, b) = (self.corners[e[0]], self.corners[e[1]]);
            let (d, t) = from_line(p, a, b);
            if d < NEAR && (0.0..=1.0).contains(&t) {
                return along(a, sub(b, a), t);
            }
        }
        p
    }

    /// Cuts face `f` along the plane through `p` that looks along `n`: every part of it is its own face
    /// then. The faces it made.
    pub fn slice(&mut self, f: usize, p: P3, n: P3) -> Result<Vec<usize>, String> {
        let was = self.clone();
        let on = self.crossing(f, p, n);
        let mut parts = vec![f];
        for w in on.windows(2) {
            let m = along(w[0], sub(w[1], w[0]), 0.5);
            let Some(&k) = parts.iter().find(|&&k| self.on(k, m)) else { continue };
            match self.try_draw(k, w, false) {
                Ok(new) => parts.extend(new.into_iter().filter(|x| *x != k)),
                Err(e) if e.contains("already") || e.contains("part") => {}
                Err(e) => {
                    *self = was;
                    return Err(e);
                }
            }
        }
        if parts.len() < 2 {
            *self = was;
            return Err("the cut misses it".into());
        }
        Ok(parts)
    }

    /// Where a cut along that plane would run on face `f`.
    pub fn cut_lines(&self, f: usize, p: P3, n: P3) -> Vec<[P3; 2]> {
        let on = self.crossing(f, p, n);
        on.windows(2).map(|w| [w[0], w[1]]).filter(|w| self.on(f, along(w[0], sub(w[1], w[0]), 0.5))).collect()
    }

    /// Where the edges of face `f` meet the plane, in order along it.
    fn crossing(&self, f: usize, p: P3, n: P3) -> Vec<P3> {
        let n = unit(n);
        let far = |c: P3| dot3(sub(c, p), n);
        let mut on: Vec<P3> = vec![];
        for e in self.faces[f].edges() {
            let (a, b) = (self.corners[e[0]], self.corners[e[1]]);
            let (x, y) = (far(a), far(b));
            if x.abs() < WELD {
                on.push(a);
            } else if y.abs() >= WELD && x * y < 0.0 {
                on.push(along(a, sub(b, a), x / (x - y)));
            }
        }
        let way = cross3(self.normal(f), n);
        on.sort_by(|a, b| dot3(*a, way).total_cmp(&dot3(*b, way)));
        on.dedup_by(|a, b| len(sub(*a, *b)) < WELD);
        on
    }

    /// The same cut right through all of `fs`, those it misses left as they are: a line round a room to
    /// bend its walls at, or to push what's under it.
    pub fn slice_all(&mut self, fs: &[usize], p: P3, n: P3) -> Result<Vec<usize>, String> {
        let was = self.clone();
        let mut parts = vec![];
        for &f in fs {
            match self.slice(f, p, n) {
                Ok(x) => parts.extend(x),
                Err(e) if e.contains("misses") => {}
                Err(e) => {
                    *self = was;
                    return Err(e);
                }
            }
        }
        if parts.is_empty() { Err("the cut misses them all".into()) } else { Ok(parts) }
    }

    // ---- joining -------------------------------------------------------------------------------

    /// Makes one face of `a` and `b`, neighbours that look the same way: `a`, with `a`'s texture. The faces
    /// after `b` are one number lower then.
    pub fn join(&mut self, a: usize, b: usize) -> Result<(), String> {
        self.join_only(a, b)?;
        self.tidy();
        Ok(())
    }

    fn join_only(&mut self, a: usize, b: usize) -> Result<(), String> {
        if a == b || dot3(self.normal(a), self.normal(b)) < SAME {
            return Err("only faces in the same plane can be joined".into());
        }
        let q = {
            let flat = self.flat(a);
            let c = self.corners.clone();
            move |k: usize| flat.at(c[k])
        };
        let all: Vec<[usize; 2]> = self.faces[a].edges().chain(self.faces[b].edges()).collect();
        let has: HashSet<[usize; 2]> = all.iter().copied().collect();
        let left: Vec<[usize; 2]> = all.iter().filter(|e| !has.contains(&[e[1], e[0]])).copied().collect();
        if left.len() == all.len() {
            return Err("they don't touch".into());
        }
        let mut made = trace(&left, &q)?;
        if made.len() != 1 {
            return Err("they can't be one face".into());
        }
        let (ring, holes) = made.remove(0);
        self.faces[a] = Face { ring, holes, ..self.faces[a].clone() };
        self.faces.remove(b);
        Ok(())
    }

    /// Drops what an operation left over: corners that are one, faces with nothing to them, corners in the
    /// middle of a straight edge. Faces keep their order.
    pub fn tidy(&mut self) {
        // corners in one spot
        let mut to: Vec<usize> = (0..self.corners.len()).collect();
        let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, &p) in self.corners.iter().enumerate() {
            let k = p.map(|x| (x / 1.0).floor() as i64);
            let near = (0..27).flat_map(|m| at.get(&[k[0] + m % 3 - 1, k[1] + m / 3 % 3 - 1, k[2] + m / 9 - 1])).flatten().find(|&&j| len(sub(self.corners[j], p)) < WELD);
            match near {
                Some(&j) => to[i] = j,
                None => at.entry(k).or_default().push(i),
            }
        }
        for r in self.faces.iter_mut().flat_map(Face::rings_mut) {
            r.iter_mut().for_each(|c| *c = to[*c]);
            // there and straight back again is nowhere
            while let Some(i) = (0..r.len()).find(|&i| r.len() > 1 && (r[i] == r[(i + 1) % r.len()] || r[i] == r[(i + 2) % r.len()])) {
                r.remove((i + 1) % r.len());
            }
        }
        for f in &mut self.faces {
            f.holes.retain(|h| h.len() > 2);
        }
        self.faces.retain(|f| f.ring.len() > 2);
        // corners that no face turns at
        let mut turns = vec![false; self.corners.len()];
        for r in self.faces.iter().flat_map(|f| f.rings()) {
            for i in 0..r.len() {
                let (a, b, c) = (r[(i + r.len() - 1) % r.len()], r[i], r[(i + 1) % r.len()]);
                let (d, t) = from_line(self.corners[b], self.corners[a], self.corners[c]);
                turns[b] |= d > 0.01 || !(0.0..=1.0).contains(&t);
            }
        }
        for r in self.faces.iter_mut().flat_map(Face::rings_mut) {
            r.retain(|&c| turns[c]);
        }
        // only the corners that are left
        let mut now = vec![usize::MAX; self.corners.len()];
        let mut kept = vec![];
        for r in self.faces.iter_mut().flat_map(Face::rings_mut) {
            for c in r.iter_mut() {
                if now[*c] == usize::MAX {
                    now[*c] = kept.len();
                    kept.push(self.corners[*c]);
                }
                *c = now[*c];
            }
        }
        self.corners = kept;
    }

    // ---- pushing -------------------------------------------------------------------------------

    /// Moves faces `fs` by `by`, straight ahead into the room or, less than nothing, back. Sides grow
    /// where they part from their neighbours; what lies in a neighbour's plane is the neighbour's. Faces
    /// that look different ways each go their own, and stay joined where they meet: a ledge right round a
    /// tower is one push. The pushed faces' numbers afterwards.
    pub fn push(&mut self, fs: &[usize], by: f64, looks: &Looks) -> Result<Vec<usize>, String> {
        self.go(fs, Way::Along(by), looks).or_else(|e| self.go(fs, Way::Ahead(by), looks).map_err(|_| e))
    }

    /// The same, straight ahead whatever's beside them: where a neighbour stands at a slant a new side
    /// begins, and a passage that narrowed goes on as wide as it is.
    pub fn push_on(&mut self, fs: &[usize], by: f64, looks: &Looks) -> Result<Vec<usize>, String> {
        self.go(fs, Way::Ahead(by), looks)
    }

    /// The same, any way: along a wall a panel slides, up it a ledge rises.
    pub fn shift(&mut self, fs: &[usize], by: P3, looks: &Looks) -> Result<Vec<usize>, String> {
        self.go(fs, Way::By(by), looks)
    }

    fn go(&mut self, fs: &[usize], way: Way, looks: &Looks) -> Result<Vec<usize>, String> {
        if fs.is_empty() {
            return Err("there's no face to push".into());
        }
        if way.far() < WELD {
            return Ok(fs.to_vec());
        }
        let was = self.clone();
        let r = (|| {
            self.clear(fs, way)?;
            // in steps, from each corner on its way to the next: at one it may pass from alcove to block
            let (mut fs, mut left) = (fs.to_vec(), way);
            while let Some(t) = self.next_stop(&fs, &self.moves(&fs, left)?) {
                fs = self.try_shift(&fs, left.part(t), looks)?;
                left = left.part(1.0 - t);
            }
            self.try_shift(&fs, left, looks)
        })();
        r.inspect_err(|_| *self = was)
    }

    /// How far each corner of `fs` goes: where faces that look different ways meet, as far as brings it
    /// into the planes of all of them. A whole wall slides along the ones beside it, however they stand to
    /// it, if it can; a panel goes straight, but along a neighbour that leans over its way.
    fn moves(&self, fs: &[usize], way: Way) -> Result<BTreeMap<usize, P3>, String> {
        let mut ways: BTreeMap<usize, Vec<P3>> = BTreeMap::new();
        for &f in fs {
            let n = self.normal(f);
            for [c, _] in self.faces[f].edges() {
                let has = ways.entry(c).or_default();
                if has.iter().all(|m| dot3(*m, n) < SAME) {
                    has.push(n);
                }
            }
        }
        let (by, slide) = match way {
            Way::By(by) => return Ok(ways.into_keys().map(|c| (c, by)).collect()),
            Way::Ahead(by) => (by, false),
            Way::Along(by) => (by, true),
        };
        // the neighbours: each edge's two corners, the face that's pushed and the one beside it
        let of = self.sides();
        let edges = fs.iter().flat_map(|&f| self.faces[f].edges().map(move |e| (f, e)));
        let beside: Vec<([usize; 2], P3, P3)> = edges.filter_map(|(f, e)| of.get(&[e[1], e[0]]).filter(|g| !fs.contains(g)).map(|&g| (e, self.normal(f), self.normal(g)))).collect();
        let whole = beside.iter().all(|(_, n, m)| dot3(*n, *m) < SAME);
        let mut along_them: BTreeMap<usize, Vec<P3>> = BTreeMap::new();
        for (e, n, m) in beside {
            let k = dot3(n, m);
            if slide && k.abs() < SAME && (whole || by > 0.0 && k < -0.001) {
                e.into_iter().for_each(|c| along_them.entry(c).or_default().push(m));
            }
        }
        // the shortest way that's `by` along each of `n` and nothing along each of `m`: each in turn till all are right
        let solve = |n: &[P3], m: &[P3]| {
            let all = || n.iter().map(|&n| (n, by)).chain(m.iter().map(|&m| (m, 0.0)));
            let mut d = n[0].map(|x| x * by);
            for _ in 0..2000 {
                all().for_each(|(a, k)| d = along(d, a, k - dot3(d, a)));
                if all().all(|(a, k)| (dot3(d, a) - k).abs() < 1e-10) {
                    break;
                }
            }
            (all().all(|(a, k)| (dot3(d, a) - k).abs() < 0.01) && len(d) < by.abs() * 6.0).then_some(d)
        };
        let of = |c: usize| along_them.get(&c).map_or(&[][..], |v| v);
        ways.into_iter().map(|(c, n)| solve(&n, of(c)).or_else(|| solve(&n, &[])).map(|d| (c, d)).ok_or("those faces can't be pushed together".to_string())).collect()
    }

    /// Whether faces `fs` can go all of the way without coming to another: one before them in the air, or
    /// the back of one behind them in the rock.
    fn clear(&self, fs: &[usize], way: Way) -> Result<(), String> {
        for &f in fs {
            let by = way.of(self.normal(f));
            let (l, d) = (len(by), unit(by));
            let beside: HashSet<[usize; 2]> = self.faces[f].edges().map(|e| [e[1], e[0]]).collect();
            // how far there must be to `g`: one that's coming the other way takes its share, and along one
            // beside it that leans over its way it slides
            let need = |g: usize| {
                let near = self.faces[g].edges().any(|e| beside.contains(&e));
                match (fs.contains(&g), way) {
                    (true, _) if near => -1.0,
                    (false, Way::Along(by)) if near && by > 0.0 && dot3(self.normal(g), self.normal(f)).abs() < SAME => -1.0,
                    (true, _) => l - dot3(way.of(self.normal(g)), d),
                    (false, _) => l,
                }
            };
            let ahead = dot3(self.normal(f), d);
            if ahead.abs() < 0.01 {
                continue;
            }
            for t in self.triangles(f) {
                let p = t.map(|c| self.corners[c]);
                let m = along(along(along([0.0; 3], p[0], 1.0 / 3.0), p[1], 1.0 / 3.0), p[2], 1.0 / 3.0);
                for q in [m].into_iter().chain(p.map(|p| along(p, sub(m, p), 0.03))) {
                    if self.hit(q, d, ahead < 0.0).is_some_and(|(g, t)| t < need(g) + WELD) {
                        return Err("there's something in the way".into());
                    }
                }
            }
        }
        Ok(())
    }

    /// How much of the way it is till a corner of faces `fs` comes to one of their neighbours', if that's
    /// before the end.
    fn next_stop(&self, fs: &[usize], moves: &BTreeMap<usize, P3>) -> Option<f64> {
        let of = self.sides();
        let mut best: Option<f64> = None;
        for e in fs.iter().flat_map(|&f| self.faces[f].edges()) {
            let Some(&g) = of.get(&[e[1], e[0]]).filter(|g| !fs.contains(g)) else { continue };
            for c in self.faces[g].edges().map(|x| self.corners[x[0]]) {
                for (a, by) in e.map(|a| (self.corners[a], moves[&a])) {
                    let l = len(by).max(1e-9);
                    let t = dot3(sub(c, a), by) / (l * l);
                    if t * l > WELD && (1.0 - t) * l > WELD && len(sub(c, along(a, by, t))) < WELD && best.is_none_or(|b| t < b) {
                        best = Some(t);
                    }
                }
            }
        }
        best
    }

    fn try_shift(&mut self, fs: &[usize], way: Way, looks: &Looks) -> Result<Vec<usize>, String> {
        let moves = self.moves(fs, way)?;
        let gaps = self.open().len();
        let of = self.sides();
        let edge: Vec<(usize, [usize; 2])> = fs.iter().flat_map(|&f| self.faces[f].edges().map(move |e| (f, e))).filter(|(_, e)| of.get(&[e[1], e[0]]).is_none_or(|g| !fs.contains(g))).collect();
        let before: Vec<P3> = fs.iter().map(|&f| self.normal(f)).collect();
        let mut used = vec![false; self.corners.len()];
        self.faces.iter().flat_map(Face::rings).flatten().for_each(|&c| used[c] = true);
        // the faces' own corners, moved
        let mut new: BTreeMap<usize, usize> = BTreeMap::new();
        for &f in fs {
            for r in self.faces[f].rings_mut() {
                for c in r.iter_mut() {
                    *c = *new.entry(*c).or_insert_with(|| {
                        // onto the corner that's there, if there's one
                        let p = along(self.corners[*c], moves[c], 1.0);
                        (0..used.len()).find(|&k| used[k] && len(sub(self.corners[k], p)) < WELD).unwrap_or_else(|| {
                            self.corners.push(p);
                            self.corners.len() - 1
                        })
                    });
                }
            }
        }
        // (a belt that's drawn in till nothing's left of a side turns it over)
        if fs.iter().zip(&before).any(|(&f, &n)| dot3(self.normal(f), n) < 0.9) {
            return Err("there's something in the way".into());
        }
        // or onto the edge
        for &c in new.values().filter(|&&c| c >= used.len()) {
            let p = self.corners[c];
            let on: HashSet<[usize; 2]> = (0..self.faces.len()).filter(|g| !fs.contains(g)).flat_map(|g| self.faces[g].edges()).filter(|e| {
                let (d, t) = from_line(p, self.corners[e[0]], self.corners[e[1]]);
                d < WELD && t > 0.0 && t < 1.0
            }).map(|e| [e[0].min(e[1]), e[0].max(e[1])]).collect();
            on.into_iter().for_each(|[a, b]| self.split_edge(a, b, c));
        }
        // their textures go with them, along the face
        for &f in fs {
            let n = self.normal(f);
            let by = way.of(n);
            let slid = along(by, n, -dot3(by, n));
            for l in &mut self.faces[f].lay {
                l[3] -= l[0] * slid[0] + l[1] * slid[1] + l[2] * slid[2];
            }
        }
        // a side behind each edge: more of the neighbour, less of it, or a face of its own
        let mut gone: Vec<usize> = vec![];
        for (from, [a, b]) in edge {
            let (a2, b2) = (new[&a], new[&b]);
            let side = [a, b, b2, a2];
            let m = self.quad_normal(side);
            let next = self.sides().get(&[b, a]).copied();
            let Some(m) = m else {
                return Err("it can't be moved along its own edge".into());
            };
            if let Some(g) = next
                && side.iter().all(|&c| self.before(g, self.corners[c]).abs() < FLAT)
            {
                let k = dot3(self.normal(g), m);
                if k > SAME {
                    // more of it
                    self.grow(g, side)?;
                    continue;
                }
                if k < -SAME {
                    self.shrink(g, side)?;
                    if self.faces[g].ring.is_empty() {
                        gone.push(g);
                    }
                    continue;
                }
            }
            let look = self.side_look(from, m, looks);
            let z: Vec<f64> = side.iter().map(|&c| self.corners[c][2]).collect();
            let (lo, hi) = z.iter().fold((f64::MAX, f64::MIN), |(a, b), &z| (a.min(z), b.max(z)));
            // a wall's side carries its texture on
            let l = if look.fit && self.faces[from].material == look.material { self.turned(from, m) } else { lay(&look, m, lo, hi) };
            self.faces.push(Face { ring: side.to_vec(), holes: vec![], material: look.material.clone(), surface: look.surface.clone(), lay: l });
        }
        if self.open().len() > gaps {
            return Err("it would tear the room open".into());
        }
        // where it went back to where it had been, or against another
        let marks: Vec<P3> = fs.iter().map(|&f| self.middle(f)).collect();
        let ways: Vec<P3> = fs.iter().map(|&f| self.normal(f)).collect();
        gone.sort_unstable();
        gone.dedup();
        for g in gone.into_iter().rev() {
            self.faces.remove(g);
        }
        self.fold();
        self.tidy();
        if self.faces.iter().enumerate().any(|(f, x)| x.rings().any(|r| r.len() < 3) || self.area(f) < 0.5) {
            return Err("there's something in the way".into());
        }
        if self.open().len() > gaps {
            return Err("it would tear the room open".into());
        }
        let at = marks.iter().zip(&ways).filter_map(|(&p, &n)| (0..self.faces.len()).find(|&f| len(sub(self.middle(f), p)) < 1.0 && dot3(self.normal(f), n) > 0.99));
        let mut at: Vec<usize> = at.collect();
        if at.is_empty() {
            at.extend(marks.iter().zip(&ways).filter_map(|(&p, &n)| self.face_at(p, n)));
        }
        Ok(at)
    }

    fn quad_normal(&self, q: [usize; 4]) -> Option<P3> {
        let p = q.map(|c| self.corners[c]);
        let n = cross3(sub(p[2], p[0]), sub(p[3], p[1]));
        (len(n) > 1e-6).then(|| unit(n))
    }

    /// Adds the side to its neighbour `g`, in whose plane it lies.
    fn grow(&mut self, g: usize, side: [usize; 4]) -> Result<(), String> {
        let mut all: Vec<[usize; 2]> = self.faces[g].edges().collect();
        for i in 0..4 {
            let e = [side[i], side[(i + 1) % 4]];
            match all.iter().position(|x| *x == [e[1], e[0]]) {
                Some(k) => {
                    all.remove(k);
                }
                None => all.push(e),
            }
        }
        self.retrace(g, all)
    }

    /// Takes the side off its neighbour `g`, in whose plane it lies the other way round.
    fn shrink(&mut self, g: usize, side: [usize; 4]) -> Result<(), String> {
        const OVER: &str = "there's something in the way";
        let mut all: Vec<[usize; 2]> = self.faces[g].edges().collect();
        // what's left of it has the side's edges the same way round
        for i in 0..4 {
            let e = [side[i], side[(i + 1) % 4]];
            match all.iter().position(|x| *x == [e[1], e[0]]) {
                Some(k) => {
                    all.remove(k);
                }
                None => {
                    let m = self.half(&e);
                    if !self.on(g, m) {
                        return Err(OVER.into());
                    }
                    all.push(e);
                }
            }
        }
        if all.is_empty() {
            self.faces[g].ring.clear();
            self.faces[g].holes.clear();
            return Ok(());
        }
        // the new line mustn't leave the face
        let flat = self.flat(g);
        let q = |c: usize| flat.at(self.corners[c]);
        for i in 0..4 {
            let e = [side[i], side[(i + 1) % 4]];
            if all.contains(&e) && all.iter().any(|x| !x.contains(&e[0]) && !x.contains(&e[1]) && cross_over(q(e[0]), q(e[1]), q(x[0]), q(x[1]))) {
                return Err(OVER.into());
            }
        }
        self.retrace(g, all)
    }

    fn retrace(&mut self, g: usize, edges: Vec<[usize; 2]>) -> Result<(), String> {
        let made = {
            let flat = self.flat(g);
            trace(&edges, &|c| flat.at(self.corners[c]))?
        };
        let like = self.faces[g].clone();
        for (k, (ring, holes)) in made.into_iter().enumerate() {
            let face = Face { ring, holes, ..like.clone() };
            if k == 0 {
                self.faces[g] = face;
            } else {
                self.faces.push(face);
            }
        }
        Ok(())
    }

    /// What a side that looks along `m`, behind face `f`, is made of: a wall goes on being the wall it is.
    fn side_look(&self, f: usize, m: P3, looks: &Looks) -> Look {
        let look = looks.facing(m);
        let face = &self.faces[f];
        if m[2].abs() <= 0.5 && self.normal(f)[2].abs() <= 0.5 {
            let like = looks.all.iter().find(|l| l.material == face.material).unwrap_or(look);
            return Look { material: face.material.clone(), surface: face.surface.clone(), ..like.clone() };
        }
        look.clone()
    }

    /// Face `f`'s texture turned round the corner, onto one that looks along `m`: the heights stay.
    fn turned(&self, f: usize, m: P3) -> Lay {
        let l = self.faces[f].lay;
        let (r, _) = axes(self.normal(f));
        let (r2, _) = axes(m);
        l.map(|l| {
            let k = l[0] * r[0] + l[1] * r[1];
            [k * r2[0], k * r2[1], l[2], if k.abs() > 1e-9 && l[2].abs() < 1e-9 { 0.0 } else { l[3] }]
        })
    }

    /// Moves corners, whatever hangs on them following: how a slope is made of a floor. A face it bends is
    /// folded into flat ones.
    pub fn drag(&mut self, corners: &[usize], by: P3) -> Result<(), String> {
        let to: Vec<(usize, P3)> = corners.iter().map(|&c| (c, along(self.corners[c], by, 1.0))).collect();
        self.place(&to)
    }

    /// Makes face `f` `size` times as big about its middle and turns it `turn` degrees, what's round it
    /// following: a shaft that narrows, a ceiling that draws in, a pillar with a twist.
    pub fn resize(&mut self, f: usize, size: f64, turn: f64) -> Result<(), String> {
        let flat = self.flat(f);
        let (s, k) = turn.to_radians().sin_cos();
        let mut to: BTreeMap<usize, P3> = BTreeMap::new();
        for [c, _] in self.faces[f].edges() {
            let p = flat.at(self.corners[c]);
            let q = [(p[0] * k - p[1] * s) * size, (p[0] * s + p[1] * k) * size];
            to.insert(c, along(along(flat.o, flat.r, q[0]), flat.u, q[1]));
        }
        self.place(&to.into_iter().collect::<Vec<_>>())
    }

    /// Puts corners where they're told, whatever hangs on them following.
    pub fn place(&mut self, to: &[(usize, P3)]) -> Result<(), String> {
        let was = self.clone();
        self.try_place(to).inspect_err(|_| *self = was)
    }

    fn try_place(&mut self, to: &[(usize, P3)]) -> Result<(), String> {
        const OVER: &str = "it would turn a face inside out";
        let gaps = self.open().len();
        let ways: Vec<P3> = (0..self.faces.len()).map(|f| self.normal(f)).collect();
        for &(c, p) in to {
            self.corners[c] = p;
        }
        // one that's turned over has gone through another; one there's nothing left of just goes
        if (0..self.faces.len()).any(|f| self.area(f) > 0.5 && dot3(self.normal(f), ways[f]) < 0.05) {
            return Err(OVER.into());
        }
        self.fold();
        self.tidy();
        self.cancel();
        if (0..self.faces.len()).any(|f| self.area(f) < 0.5) || self.open().len() > gaps {
            return Err(OVER.into());
        }
        Ok(())
    }

    /// Raises (or sinks) the point `p` of face `f` by `by`, the face falling away from it on all sides: a
    /// roof, a cone, a heap.
    pub fn peak(&mut self, f: usize, p: P3, by: f64) -> Result<(), String> {
        let n = self.normal(f);
        let p = along(p, n, -self.before(f, p));
        let face = self.faces[f].clone();
        if !face.holes.is_empty() || !self.on(f, p) {
            return Err("there's no such point on the face".into());
        }
        let edges: Vec<[usize; 2]> = face.edges().collect();
        // every side of it must be seen from there
        if edges.iter().any(|e| dot3(cross3(sub(self.corners[e[0]], p), sub(self.corners[e[1]], p)), n) < 1.0) {
            return Err("not all of the face can be seen from there".into());
        }
        self.corners.push(along(p, n, by));
        let c = self.corners.len() - 1;
        for (k, e) in edges.into_iter().enumerate() {
            let part = Face { ring: vec![e[0], e[1], c], ..face.clone() };
            if k == 0 {
                self.faces[f] = part;
            } else {
                self.faces.push(part);
            }
        }
        Ok(())
    }

    /// Takes away pairs of faces that lie on each other and look opposite ways: two blocks that have been
    /// brought together are one.
    fn cancel(&mut self) {
        let key = |f: &Face| {
            let mut k = f.ring.clone();
            k.sort_unstable();
            f.holes.is_empty().then_some(k)
        };
        let mut at: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut gone = HashSet::new();
        for f in 0..self.faces.len() {
            let Some(k) = key(&self.faces[f]) else { continue };
            match at.get(&k) {
                Some(&g) if dot3(self.normal(f), self.normal(g)) < -SAME && !gone.contains(&g) => gone.extend([f, g]),
                _ => {
                    at.insert(k, f);
                }
            }
        }
        if !gone.is_empty() {
            let mut i = 0;
            self.faces.retain(|_| {
                i += 1;
                !gone.contains(&(i - 1))
            });
            self.tidy();
        }
    }

    /// Makes flat faces of those that are bent.
    fn fold(&mut self) {
        for f in self.bent_by(FLAT / 2.0) {
            let first = self.faces.len();
            let like = Face { holes: vec![], ..self.faces[f].clone() };
            for (k, t) in self.triangles(f).into_iter().enumerate() {
                let part = Face { ring: t.to_vec(), ..like.clone() };
                if k == 0 {
                    self.faces[f] = part;
                } else {
                    self.faces.push(part);
                }
            }
            // as few of them as there can be
            let mut all: Vec<usize> = std::iter::once(f).chain(first..self.faces.len()).collect();
            while let Some((a, b)) = all.iter().enumerate().find_map(|(i, &a)| all[i + 1..].iter().find(|&&b| self.in_one(a, b)).map(|&b| (a, b))) {
                let was = self.clone();
                if self.join_only(a, b).is_err() {
                    *self = was;
                    break;
                }
                all.retain(|&x| x != b);
                all.iter_mut().filter(|x| **x > b).for_each(|x| *x -= 1);
            }
        }
    }

    /// Whether `a` and `b` are neighbours that would make one flat face.
    fn in_one(&self, a: usize, b: usize) -> bool {
        let e: HashSet<[usize; 2]> = self.faces[b].edges().collect();
        self.faces[a].edges().any(|x| e.contains(&[x[1], x[0]])) && self.faces[b].edges().all(|x| self.before(a, self.corners[x[0]]).abs() < FLAT / 5.0) && dot3(self.normal(a), self.normal(b)) > SAME
    }

    // ---- through -------------------------------------------------------------------------------

    /// Opens panel `f` through to the face behind it: an arch, a window, a passage. Faces keep their
    /// numbers but for `f` and those after it.
    pub fn through(&mut self, f: usize, looks: &Looks) -> Result<(), String> {
        let was = self.clone();
        self.try_through(f, false, looks).inspect_err(|_| *self = was)
    }

    /// Takes panel `f` across to the face before it: a pillar from the floor to the ceiling, however that
    /// slants, or a beam from wall to wall. Numbers as after `through`.
    pub fn across(&mut self, f: usize, looks: &Looks) -> Result<(), String> {
        let was = self.clone();
        self.try_through(f, true, looks).inspect_err(|_| *self = was)
    }

    /// Joins panel `f` to what's behind it, or `before` it: the two go, and the sides between them come.
    fn try_through(&mut self, f: usize, before: bool, looks: &Looks) -> Result<(), String> {
        let gaps = self.open().len();
        if !self.faces[f].holes.is_empty() {
            return Err(if before { "a panel with holes in it can't go across" } else { "a panel with holes in it can't be opened" }.into());
        }
        let n = self.normal(f);
        let back = if before { n } else { [-n[0], -n[1], -n[2]] };
        let ring: Vec<P3> = self.faces[f].ring.iter().map(|&c| self.corners[c]).collect();
        let mid = self.middle(f);
        let (g, _) = self.hit(mid, back, !before).ok_or("there's nothing behind it to open into")?;
        let m = self.normal(g);
        let k = dot3(m, back);
        if k.abs() < 0.2 {
            return Err(if before { "what's before it is too steep to meet" } else { "what's behind it is too steep to open into" }.into());
        }
        if before && ring.iter().any(|&p| self.hit(along(p, sub(mid, p), 0.03), back, false).is_none_or(|h| h.0 != g)) {
            return Err("it would meet more than one face: something's in the way, or it's too wide".into());
        }
        // the same shape on the other side, which sees it the other way round
        let far: Vec<P3> = ring.iter().rev().map(|&p| along(p, back, self.before(g, p) / -k)).collect();
        if far.iter().zip(ring.iter().rev()).any(|(a, b)| dot3(sub(*a, *b), back) < WELD) {
            return Err("there's nothing between them".into());
        }
        let same = self.faces[g].holes.is_empty() && self.faces[g].ring.len() == far.len() && far.iter().all(|p| self.faces[g].ring.iter().any(|&c| len(sub(self.corners[c], *p)) < 0.6));
        let g = if same { g } else { *self.try_draw(g, &far, true)?.last().ok_or("it can't be opened there")? };
        // (drawing may have put corners on the edges of f)
        let a = self.faces[f].ring.clone();
        let b = self.faces[g].ring.clone();
        let to = |p: P3| {
            let q = along(p, back, self.before(g, p) / -k);
            b.iter().copied().find(|&c| len(sub(self.corners[c], q)) < 1.0)
        };
        let over: Vec<usize> = a.iter().map(|&c| to(self.corners[c])).collect::<Option<_>>().ok_or("the two sides don't match")?;
        if b.len() != a.len() {
            return Err("the two sides don't match".into());
        }
        let mut new = vec![];
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            let q = [a[i], a[j], over[j], over[i]];
            let w = self.quad_normal(q).ok_or("the two sides don't match")?;
            if before {
                let mid = along(self.corners[a[i]], sub(self.corners[over[j]], self.corners[a[i]]), 0.5);
                let flush = |g: usize| dot3(self.normal(g), w) < -SAME && self.before(g, mid).abs() < FLAT && self.on(g, mid);
                if (0..self.faces.len()).any(flush) {
                    return Err("a side of it lies against a wall: draw it on the wall instead, and push it out".into());
                }
            }
            let look = self.side_look(f, w, looks);
            let (lo, hi) = q.iter().map(|&c| self.corners[c][2]).fold((f64::MAX, f64::MIN), |(a, b), z| (a.min(z), b.max(z)));
            let l = if look.fit && self.faces[f].material == look.material { self.turned(f, w) } else { lay(&look, w, lo, hi) };
            new.push(Face { ring: q.to_vec(), holes: vec![], material: look.material, surface: look.surface, lay: l });
        }
        self.faces.extend(new);
        for x in [f.max(g), f.min(g)] {
            self.faces.remove(x);
        }
        // a side in the plane of what it meets is more of it, or a strip off it
        self.merge_flush();
        if self.open().len() > gaps {
            return Err("it would tear the room open".into());
        }
        self.tidy();
        Ok(())
    }

    /// Joins neighbours in one plane that are the same to look at and to walk on, and takes away pairs that
    /// lie on each other looking opposite ways.
    fn merge_flush(&mut self) {
        loop {
            let of = self.sides();
            let pair = of.iter().find_map(|(e, &f)| {
                let &g = of.get(&[e[1], e[0]])?;
                let (x, y) = (&self.faces[f], &self.faces[g]);
                (f < g && x.material == y.material && x.surface == y.surface && dot3(self.normal(f), self.normal(g)) > SAME && self.faces[g].ring.len() == 4 && g >= f).then_some((f, g))
            });
            let Some((f, g)) = pair else { break };
            let keep = self.clone();
            if self.join(f, g).is_err() {
                *self = keep;
                break;
            }
        }
    }

    // ---- looks ---------------------------------------------------------------------------------

    /// Makes faces `fs` of `look`, its texture laid afresh.
    pub fn paint(&mut self, fs: &[usize], look: &Look) {
        for &f in fs {
            let (n, (lo, hi)) = (self.normal(f), self.heights(f));
            let face = &mut self.faces[f];
            (face.material, face.surface) = (look.material.clone(), look.surface.clone());
            face.lay = lay(look, n, lo, hi);
        }
    }

    /// After its theme changed from the one called `theme`: what was made of that one's floor, wall or
    /// ceiling, or of something both have a name for, is made of the new one's; anything else stays
    /// what it was.
    pub fn redress(&mut self, theme: &str, was: &Looks, now: &Looks) {
        for f in 0..self.faces.len() {
            let (n, face) = (self.normal(f), &self.faces[f]);
            if face.material.contains(':') {
                continue;
            }
            let is = |l: &&Look| l.material == face.material && l.surface == face.surface;
            let look = if is(&was.facing(n)) {
                Some(now.facing(n))
            } else {
                was.all.iter().find(is).and_then(|l| now.all.iter().find(|x| x.name == l.name))
            };
            match look {
                Some(l) => self.paint(&[f], l),
                None => self.faces[f].material = format!("{theme}:{}", self.faces[f].material),
            }
        }
    }

    /// Moves face `f`'s texture by `by` of a repeat, turns it by `turn` degrees and makes it `size` times as
    /// big, about the face's middle.
    pub fn relay(&mut self, f: usize, by: P2, turn: f64, size: f64) {
        let m = self.middle(f);
        let c = self.faces[f].uv(m);
        let (s, k) = turn.to_radians().sin_cos();
        // (turned in units, not in repeats: a texture that's wider than high stays so)
        let (r, u) = axes(self.normal(f));
        let l = self.faces[f].lay;
        let at = |l: &[f64; 4], d: P3| l[0] * d[0] + l[1] * d[1] + l[2] * d[2];
        let (r2, u2) = (along([r[0] * k, r[1] * k, r[2] * k], u, -s), along([u[0] * k, u[1] * k, u[2] * k], r, s));
        for i in 0..2 {
            // where the picture's right and up come from now
            let (x, y) = (at(&l[i], r2) / size.max(0.01), at(&l[i], u2) / size.max(0.01));
            let mut n = [r[0] * x + u[0] * y, r[1] * x + u[1] * y, r[2] * x + u[2] * y, 0.0];
            n[3] = c[i] - at(&n, m) - by[i];
            self.faces[f].lay[i] = n;
        }
    }

    pub fn move_by(&mut self, d: P3) {
        for c in &mut self.corners {
            *c = along(*c, d, 1.0);
        }
        for w in &mut self.water {
            w.ring.iter_mut().for_each(|p| *p = [p[0] + d[0], p[1] + d[1]]);
            w.z += d[2];
        }
        for l in self.faces.iter_mut().flat_map(|f| &mut f.lay) {
            l[3] -= l[0] * d[0] + l[1] * d[1] + l[2] * d[2];
        }
    }

    // ---- to a mesh and from one ----------------------------------------------------------------

    /// Face `f` in triangles, by its corners.
    pub fn triangles(&self, f: usize) -> Vec<[usize; 3]> {
        let face = &self.faces[f];
        if face.holes.is_empty() && face.ring.len() == 3 {
            return vec![[face.ring[0], face.ring[1], face.ring[2]]];
        }
        let flat = self.flat(f);
        let mut t: ConstrainedDelaunayTriangulation<Point2<f64>> = ConstrainedDelaunayTriangulation::new();
        let mut at = HashMap::new();
        let mut of = HashMap::new();
        for r in face.rings() {
            for &c in r {
                let p = flat.at(self.corners[c]);
                if let Ok(h) = t.insert(Point2::new(p[0], p[1])) {
                    at.insert(c, h);
                    of.insert(h, c);
                }
            }
        }
        for e in face.edges() {
            if let (Some(&a), Some(&b)) = (at.get(&e[0]), at.get(&e[1]))
                && a != b
                && t.can_add_constraint(a, b)
            {
                t.add_constraint(a, b);
            }
        }
        let rings: Vec<Vec<P2>> = face.rings().map(|r| r.iter().map(|&c| flat.at(self.corners[c])).collect()).collect();
        let mut out = vec![];
        for x in t.inner_faces() {
            let v = x.vertices();
            let p = v.map(|v| [v.position().x, v.position().y]);
            let m = [(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0];
            if inside(m, &rings[0]) && !rings[1..].iter().any(|h| inside(m, h)) {
                out.push(v.map(|v| of[&v.fix()]));
            }
        }
        out
    }

    /// All of it into `mesh`, under the names the rest of the builder looks for: what's level is ground or
    /// ceilings, the rest walls.
    pub fn build(&self, mesh: &mut Mesh) {
        (0..self.faces.len()).for_each(|f| self.build_face(f, mesh));
    }

    pub fn build_face(&self, f: usize, mesh: &mut Mesh) {
        let (n, face) = (self.normal(f), &self.faces[f]);
        let name = if n[2] > 0.5 {
            "ground"
        } else if n[2] < -0.5 {
            "ceilings"
        } else {
            "walls"
        };
        for t in self.triangles(f) {
            let p = t.map(|c| self.corners[c]);
            mesh.tri(name, p, p.map(|p| face.uv(p)), &face.material, &face.surface);
        }
    }

    pub fn build_water(&self, mesh: &mut Mesh, theme: &Theme) {
        let w = &theme.water;
        for p in &self.water {
            for t in crate::build::triangulate(&p.ring, &[], 0.0) {
                mesh.tri("water", t.map(|q| [q[0], q[1], p.z]), t.map(|q| [q[0] / w.tile, q[1] / w.tile]), &w.material, &w.surface);
            }
        }
    }

    /// The faces a finished mesh's triangles make: those of its objects that are ground, wall or ceiling.
    /// `looks` lays a texture again where a face takes in several pieces that had theirs apart.
    pub fn of(mesh: &Mesh, looks: &Looks) -> Carved {
        struct Tri {
            c: [usize; 3],
            n: P3,
            mat: usize,
            surf: i64,
            uv: [P2; 3],
        }
        let mut out = Carved::default();
        let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        let mut tris: Vec<Tri> = vec![];
        for o in mesh.objects.iter().filter(|o| !o.collision_only && !["water", "foliage", "trunks"].contains(&o.name.as_str())) {
            for (t, tri) in o.tris.iter().enumerate().filter(|(t, _)| o.surf[*t] >= 0) {
                let c = tri.map(|v| {
                    let p = o.verts[v];
                    let k = p.map(|x| x.floor() as i64);
                    let near = (0..27).flat_map(|m| at.get(&[k[0] + m % 3 - 1, k[1] + m / 3 % 3 - 1, k[2] + m / 9 - 1])).flatten().find(|&&j| len(sub(out.corners[j], p)) < WELD).copied();
                    near.unwrap_or_else(|| {
                        out.corners.push(p);
                        at.entry(k).or_default().push(out.corners.len() - 1);
                        out.corners.len() - 1
                    })
                });
                let p = c.map(|c| out.corners[c]);
                let n = cross3(sub(p[1], p[0]), sub(p[2], p[0]));
                if len(n) > 1e-3 {
                    tris.push(Tri { c, n: unit(n), mat: o.mat[t], surf: o.surf[t], uv: o.uvs[t] });
                }
            }
        }
        // those in one plane, edge to edge, are one face: but not a wall and its trim, or two floors
        let apart = |a: usize, b: usize| {
            let (a, b) = (&mesh.materials[a], &mesh.materials[b]);
            a != b && (looks.strips.contains(a) || looks.strips.contains(b) || looks.floors.contains(a) && looks.floors.contains(b))
        };
        let mut of: HashMap<[usize; 2], usize> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            for k in 0..3 {
                of.insert([t.c[k], t.c[(k + 1) % 3]], i);
            }
        }
        let mut seen = vec![false; tris.len()];
        for s in 0..tris.len() {
            if seen[s] {
                continue;
            }
            seen[s] = true;
            let mut group = vec![s];
            let mut i = 0;
            while i < group.len() {
                let t = &tris[group[i]];
                for k in 0..3 {
                    if let Some(&j) = of.get(&[t.c[(k + 1) % 3], t.c[k]])
                        && !seen[j]
                        && tris[j].surf == tris[s].surf
                        && !apart(tris[j].mat, tris[s].mat)
                        && dot3(tris[j].n, tris[s].n) > SAME
                        && tris[j].c.iter().all(|&c| dot3(sub(out.corners[c], out.corners[tris[s].c[0]]), tris[s].n).abs() < 0.2)
                    {
                        seen[j] = true;
                        group.push(j);
                    }
                }
                i += 1;
            }
            // what most of it is made of
            let size = |t: &Tri| len(cross3(sub(out.corners[t.c[1]], out.corners[t.c[0]]), sub(out.corners[t.c[2]], out.corners[t.c[0]])));
            let mut sizes: BTreeMap<usize, f64> = BTreeMap::new();
            group.iter().for_each(|&g| *sizes.entry(tris[g].mat).or_default() += size(&tris[g]));
            let mat = sizes.iter().max_by(|a, b| a.1.total_cmp(b.1)).map_or(tris[s].mat, |m| *m.0);
            let big = group.iter().copied().filter(|&g| tris[g].mat == mat).max_by(|&a, &b| size(&tris[a]).total_cmp(&size(&tris[b]))).unwrap_or(s);
            let edges: Vec<[usize; 2]> = group.iter().flat_map(|&g| (0..3).map(move |k| (g, k))).map(|(g, k)| [tris[g].c[k], tris[g].c[(k + 1) % 3]]).collect();
            let has: HashSet<[usize; 2]> = edges.iter().copied().collect();
            let left: Vec<[usize; 2]> = edges.into_iter().filter(|e| !has.contains(&[e[1], e[0]])).collect();
            let (r, u) = axes(tris[s].n);
            let flat = Flat { o: out.corners[tris[s].c[0]], r, u };
            let t = &tris[big];
            let l = lay_of(t.c.map(|c| out.corners[c]), t.uv, t.n);
            let (material, surface) = (mesh.materials[mat].clone(), mesh.surfaces[tris[s].surf as usize].clone());
            let face = Face { material, surface, lay: l, ..Default::default() };
            // one texture all over it?
            let whole = group.iter().all(|&g| tris[g].mat == mat && (0..3).all(|k| {
                let q = face.uv(out.corners[tris[g].c[k]]);
                (q[0] - tris[g].uv[k][0]).abs() < 0.02 && (q[1] - tris[g].uv[k][1]).abs() < 0.02
            }));
            let first = out.faces.len();
            match trace(&left, &|c| flat.at(out.corners[c])) {
                Ok(made) => out.faces.extend(made.into_iter().map(|(ring, holes)| Face { ring, holes, ..face.clone() })),
                Err(_) => out.faces.extend(group.iter().map(|&g| Face { ring: tris[g].c.to_vec(), ..face.clone() })),
            }
            if !whole {
                let look = looks.all.iter().find(|l| l.material == face.material).cloned().unwrap_or(looks.facing(tris[s].n).clone());
                for f in first..out.faces.len() {
                    let (n, (lo, hi)) = (out.normal(f), out.heights(f));
                    out.faces[f].lay = lay(&look, n, lo, hi);
                }
            }
        }
        out.stitch();
        out.tidy();
        out
    }

    /// Gives every edge the corners that lie on it, so that faces that only touched are neighbours.
    fn stitch(&mut self) {
        let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        const CELL: f64 = 64.0;
        for (i, p) in self.corners.iter().enumerate() {
            at.entry(p.map(|x| (x / CELL).floor() as i64)).or_default().push(i);
        }
        for f in 0..self.faces.len() {
            let mut face = std::mem::take(&mut self.faces[f]);
            for r in face.rings_mut() {
                let mut new: Ring = vec![];
                for i in 0..r.len() {
                    let (a, b) = (self.corners[r[i]], self.corners[r[(i + 1) % r.len()]]);
                    new.push(r[i]);
                    let mut cells: Vec<[i64; 3]> = vec![];
                    let steps = (len(sub(b, a)) / (CELL * 0.5)).ceil().max(1.0) as usize;
                    for s in 0..=steps {
                        let k = along(a, sub(b, a), s as f64 / steps as f64).map(|x| (x / CELL).floor() as i64);
                        cells.extend((0..27).map(|m| [k[0] + m % 3 - 1, k[1] + m / 3 % 3 - 1, k[2] + m / 9 - 1]));
                    }
                    cells.sort_unstable();
                    cells.dedup();
                    let mut on: Vec<(f64, usize)> = cells.iter().filter_map(|c| at.get(c)).flatten().filter(|&&c| c != r[i] && c != r[(i + 1) % r.len()]).filter_map(|&c| {
                        let (d, t) = from_line(self.corners[c], a, b);
                        (d < WELD && t > 0.0 && t < 1.0).then_some((t, c))
                    }).collect();
                    on.sort_by(|a, b| a.0.total_cmp(&b.0));
                    new.extend(on.into_iter().map(|x| x.1));
                }
                *r = new;
            }
            self.faces[f] = face;
        }
    }

    /// The walls round its floors from above, the longest way round: where it is in the plan.
    pub fn footprint(&self) -> Vec<P2> {
        let key = |c: usize| [self.corners[c][0], self.corners[c][1]].map(|x| (x * 2.0).round() as i64);
        let mut edges: BTreeMap<[[i64; 2]; 2], ()> = BTreeMap::new();
        for f in (0..self.faces.len()).filter(|&f| self.normal(f)[2] > 0.5) {
            for e in self.faces[f].edges() {
                let e = e.map(key);
                if e[0] != e[1] && edges.remove(&[e[1], e[0]]).is_none() {
                    edges.insert(e, ());
                }
            }
        }
        let mut best: Vec<P2> = vec![];
        while let Some((&first, _)) = edges.iter().next() {
            edges.remove(&first);
            let mut ring = vec![first[0], first[1]];
            while let Some((&e, _)) = edges.range([*ring.last().unwrap(), [i64::MIN; 2]]..=[*ring.last().unwrap(), [i64::MAX; 2]]).next() {
                edges.remove(&e);
                if e[1] == ring[0] {
                    break;
                }
                ring.push(e[1]);
            }
            let ring: Vec<P2> = ring.iter().map(|p| p.map(|x| x as f64 / 2.0)).collect();
            if area(&ring).abs() > area(&best).abs() {
                best = ring;
            }
        }
        best
    }
}

/// Whether corner `c` lies on one of `line`'s own points: part of what was drawn.
fn line_has(x: &Carved, line: &[P3], c: usize) -> bool {
    (0..line.len()).any(|i| {
        let (d, t) = from_line(x.corners[c], line[i], line[(i + 1) % line.len()]);
        d < WELD && (-1e-6..=1.0 + 1e-6).contains(&t)
    })
}

/// Whether the lines from `a` to `b` and from `c` to `d` cross, other than by touching.
fn cross_over(a: P2, b: P2, c: P2, d: P2) -> bool {
    let k = |a: P2, b: P2, p: P2| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / l
    };
    let (p, q, r, s) = (k(a, b, c), k(a, b, d), k(c, d, a), k(c, d, b));
    let opposite = |x: f64, y: f64| (x > WELD && y < -WELD) || (x < -WELD && y > WELD);
    opposite(p, q) && opposite(r, s)
}

/// The texture map that puts `p`'s corners where `uv` has them, on a face that looks along `n`.
fn lay_of(p: [P3; 3], uv: [P2; 3], n: P3) -> Lay {
    let (r, u) = axes(n);
    let q = p.map(|x| [dot3(sub(x, p[0]), r), dot3(sub(x, p[0]), u)]);
    let det = q[1][0] * q[2][1] - q[2][0] * q[1][1];
    [0, 1].map(|k| {
        let (d1, d2) = (uv[1][k] - uv[0][k], uv[2][k] - uv[0][k]);
        let (a, b) = ((d1 * q[2][1] - d2 * q[1][1]) / det, (d2 * q[1][0] - d1 * q[2][0]) / det);
        let l = [a * r[0] + b * u[0], a * r[1] + b * u[1], a * r[2] + b * u[2]];
        [l[0], l[1], l[2], uv[0][k] - dot3(l, p[0])]
    })
}

/// The faces that edges with their face on the left make, laid flat by `q`: each its ring and its holes.
fn trace(edges: &[[usize; 2]], q: &dyn Fn(usize) -> P2) -> Result<Vec<(Ring, Vec<Ring>)>, String> {
    let mut from: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        from.entry(e[0]).or_default().push(i);
    }
    let mut used = vec![false; edges.len()];
    let (mut rings, mut holes): (Vec<Ring>, Vec<Ring>) = (vec![], vec![]);
    for s in 0..edges.len() {
        if used[s] {
            continue;
        }
        let mut ring = vec![];
        let mut i = s;
        loop {
            used[i] = true;
            let [a, b] = edges[i];
            ring.push(a);
            if b == edges[s][0] && from[&b].iter().all(|&k| used[k] || k == s) {
                break;
            }
            // the first to the right of straight back, so the face stays on the left
            let (pa, pb) = (q(a), q(b));
            let back = (pa[1] - pb[1]).atan2(pa[0] - pb[0]);
            let turn = |k: usize| {
                let c = q(edges[k][1]);
                let t = back - (c[1] - pb[1]).atan2(c[0] - pb[0]);
                let t = t.rem_euclid(std::f64::consts::TAU);
                if t < 1e-9 { std::f64::consts::TAU } else { t }
            };
            let next = from.get(&b).into_iter().flatten().copied().filter(|&k| !used[k] || k == s).min_by(|&x, &y| turn(x).total_cmp(&turn(y)));
            match next {
                Some(k) if k == s => break,
                Some(k) => i = k,
                None => return Err("its edges don't close".into()),
            }
        }
        let a = area(&ring.iter().map(|&c| q(c)).collect::<Vec<_>>());
        if a > 1e-6 {
            rings.push(ring);
        } else if a < -1e-6 {
            holes.push(ring);
        }
    }
    let mut out: Vec<(Ring, Vec<Ring>)> = rings.into_iter().map(|r| (r, vec![])).collect();
    for h in holes {
        // in the smallest that has all of it
        let round = |r: &Ring| -> Option<f64> {
            let p: Vec<P2> = r.iter().map(|&c| q(c)).collect();
            let within = h.iter().all(|c| r.contains(c) || inside(q(*c), &p)) && !h.iter().all(|c| r.contains(c));
            within.then(|| area(&p))
        };
        let best = (0..out.len()).filter_map(|i| Some((round(&out[i].0)?, i))).min_by(|a, b| a.0.total_cmp(&b.0));
        out[best.ok_or("a hole is outside its face")?.1].1.push(h);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Doc;

    fn looks() -> Looks {
        Looks::of(&Theme::kokiri())
    }

    /// A room 400 by 600, 300 high, as it's drawn, made faces.
    fn room() -> Carved {
        let doc: Doc = serde_json::from_value(serde_json::json!({
            "outline": { "nodes": [[0, 0, 1], [400, 0, 1], [400, 600, 1], [0, 600, 1]], "ceiling": { "kind": "closed", "height": 300 } },
            "settings": { "detail": "low", "edges": "hard", "wall_texture": "stretched" }
        }))
        .unwrap();
        Carved::of(&crate::build(&doc, &Theme::kokiri()).unwrap().mesh, &looks())
    }

    /// Closed and flat, with this much air in it.
    fn sound(c: &Carved, air: f64) {
        assert_eq!(c.open(), Vec::<[usize; 2]>::new());
        assert_eq!(c.bent(), Vec::<usize>::new());
        let mut v = 0.0;
        for f in 0..c.faces.len() {
            assert!(!c.triangles(f).is_empty(), "face {f} has no triangles");
            for t in c.triangles(f) {
                let p = t.map(|k| c.corners[k]);
                v -= dot3(p[0], cross3(p[1], p[2])) / 6.0;
            }
        }
        assert!((v - air).abs() < 1.0, "{v} of air, not {air}");
    }

    const AIR: f64 = 400.0 * 600.0 * 300.0;

    fn west(c: &Carved) -> usize {
        c.face_at([0.0, 300.0, 150.0], [1.0, 0.0, 0.0]).unwrap()
    }

    fn panel(c: &mut Carved, y: [f64; 2], z: [f64; 2]) -> usize {
        let f = west(c);
        *c.draw(f, &[[0.0, y[0], z[0]], [0.0, y[1], z[0]], [0.0, y[1], z[1]], [0.0, y[0], z[1]]], true).unwrap().last().unwrap()
    }

    /// Corners dropped on others are one with them, and what's left flat between them is gone.
    #[test]
    fn corners_are_dropped_on_corners() {
        let mut c = room();
        let f = panel(&mut c, [200.0, 300.0], [0.0, 80.0]);
        c.push(&[f], 60.0, &looks()).unwrap();
        sound(&c, AIR - 60.0 * 100.0 * 80.0);
        let block = c.clone();
        let at = |c: &Carved, p: P3| c.corners.iter().position(|q| dot3(sub(*q, p), sub(*q, p)) < 0.01).unwrap();
        // the block's upper edge onto its lower one: a ramp
        let edge = [at(&c, [60.0, 200.0, 80.0]), at(&c, [60.0, 300.0, 80.0])];
        c.drag(&edge, [0.0, 0.0, -80.0]).unwrap();
        sound(&c, AIR - 60.0 * 100.0 * 80.0 / 2.0);
        assert_eq!(c.faces.len(), 6 + 3);
        // only one of them: what's left of the block without a corner
        let mut c = block;
        let one = at(&c, [60.0, 200.0, 80.0]);
        c.drag(&[one], [0.0, 0.0, -80.0]).unwrap();
        assert_eq!((c.open().len(), c.bent().len()), (0, 0));
        assert!(!c.corners.iter().any(|p| dot3(sub(*p, [60.0, 200.0, 80.0]), sub(*p, [60.0, 200.0, 80.0])) < 0.01));
    }

    #[test]
    fn a_drawn_room_is_six_faces() {
        let c = room();
        assert_eq!((c.faces.len(), c.corners.len()), (6, 8));
        sound(&c, AIR);
        let mut f = c.footprint();
        f.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        assert_eq!(f, [[0.0, 0.0], [0.0, 600.0], [400.0, 0.0], [400.0, 600.0]]);
    }

    #[test]
    fn a_wall_slides() {
        let mut c = room();
        let f = west(&c);
        let f = c.push(&[f], -50.0, &looks()).unwrap()[0];
        assert_eq!((c.faces.len(), c.corners.len()), (6, 8));
        sound(&c, AIR + 50.0 * 600.0 * 300.0);
        c.push(&[f], 150.0, &looks()).unwrap();
        assert_eq!((c.faces.len(), c.corners.len()), (6, 8));
        sound(&c, AIR - 100.0 * 600.0 * 300.0);
    }

    #[test]
    fn a_panel_becomes_an_alcove_and_a_block() {
        let mut c = room();
        let p = panel(&mut c, [200.0, 300.0], [50.0, 150.0]);
        assert_eq!(c.faces.len(), 7);
        sound(&c, AIR);
        let mut deep = c.clone();
        let q = deep.push(&[p], -40.0, &looks()).unwrap()[0];
        assert_eq!(deep.faces.len(), 11);
        sound(&deep, AIR + 100.0 * 100.0 * 40.0);
        // its foot is a floor, its top a ceiling
        let foot = deep.face_at([-20.0, 250.0, 60.0], [0.0, 0.0, 1.0]).unwrap();
        assert_eq!(deep.faces[foot].material, looks().floor.material);
        // and back again, there's only the panel
        deep.push(&[q], 40.0, &looks()).unwrap();
        assert_eq!(deep.faces.len(), 7);
        sound(&deep, AIR);
        c.push(&[p], 40.0, &looks()).unwrap();
        sound(&c, AIR - 100.0 * 100.0 * 40.0);
    }

    /// From floor to ceiling it stands on the one and meets the other: neither goes on behind it.
    #[test]
    fn a_pillar_stands_on_the_floor() {
        let mut c = room();
        let p = panel(&mut c, [200.0, 260.0], [0.0, 300.0]);
        let mut in_the_corner = c.clone();
        c.push(&[p], 30.0, &looks()).unwrap();
        // two bits of wall, the pillar's front and sides, and the room's other five
        assert_eq!(c.faces.len(), 10);
        sound(&c, AIR - 60.0 * 300.0 * 30.0);
        let floor = c.face_at([100.0, 100.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        assert!((c.area(floor) - (400.0 * 600.0 - 60.0 * 30.0)).abs() < 0.5);
        // a doorway's recess is more floor
        let q = in_the_corner.push(&[p], -30.0, &looks()).unwrap()[0];
        sound(&in_the_corner, AIR + 60.0 * 300.0 * 30.0);
        let floor = in_the_corner.face_at([100.0, 100.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        assert!((in_the_corner.area(floor) - (400.0 * 600.0 + 60.0 * 30.0)).abs() < 0.5);
        in_the_corner.push(&[q], 60.0, &looks()).unwrap();
        sound(&in_the_corner, AIR - 60.0 * 300.0 * 30.0);
    }

    #[test]
    fn a_step_and_a_slope() {
        let mut c = room();
        let floor = c.face_at([200.0, 300.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        // the north half of the floor raised
        let two = c.draw(floor, &[[0.0, 400.0, 0.0], [400.0, 400.0, 0.0]], false).unwrap();
        let north = *two.iter().find(|&&f| c.middle(f)[1] > 400.0).unwrap();
        c.push(&[north], 80.0, &looks()).unwrap();
        sound(&c, AIR - 400.0 * 200.0 * 80.0);
        assert_eq!(c.faces.len(), 8);
        // and its front edge down again: a slope
        let edge: Vec<usize> = (0..c.corners.len()).filter(|&k| (c.corners[k][1] - 400.0).abs() < 0.1 && (c.corners[k][2] - 80.0).abs() < 0.1).collect();
        assert_eq!(edge.len(), 2);
        c.drag(&edge, [0.0, 0.0, -40.0]).unwrap();
        sound(&c, AIR - 400.0 * 200.0 * 60.0);
        assert!(c.drag(&edge, [0.0, 400.0, 0.0]).is_err());
        // right down: there's no step left, and no face where it was
        let mut flat = c.clone();
        flat.drag(&edge, [0.0, 0.0, -40.0]).unwrap();
        sound(&flat, AIR - 400.0 * 200.0 * 40.0);
        assert_eq!(flat.faces.len(), 7);
        // one corner alone: what it bends is folded
        c.drag(&edge[..1], [0.0, 0.0, 30.0]).unwrap();
        assert_eq!(c.bent(), Vec::<usize>::new());
        assert_eq!(c.open(), Vec::<[usize; 2]>::new());
        assert_eq!(c.faces.len(), 9, "the slope is two triangles");
    }

    fn walls(c: &Carved) -> Vec<usize> {
        (0..c.faces.len()).filter(|&f| c.normal(f)[2].abs() < 0.1).collect()
    }

    #[test]
    fn a_ledge_goes_right_round() {
        let mut c = room();
        let w = walls(&c);
        for z in [100.0, 130.0] {
            let w = walls(&c);
            c.slice_all(&w, [0.0, 0.0, z], [0.0, 0.0, 1.0]).unwrap();
        }
        assert_eq!((w.len(), walls(&c).len()), (4, 12));
        let belt: Vec<usize> = walls(&c).into_iter().filter(|&f| (c.middle(f)[2] - 115.0).abs() < 1.0).collect();
        let mut out = c.clone();
        let now = c.push(&belt, 50.0, &looks()).unwrap();
        assert_eq!(now.len(), 4);
        // one floor all round, one ceiling under it
        sound(&c, AIR - (400.0 * 600.0 - 300.0 * 500.0) * 30.0);
        assert_eq!(c.faces.len(), 2 + 12 + 8);
        // a groove the same way
        out.push(&belt, -50.0, &looks()).unwrap();
        sound(&out, AIR + (500.0 * 700.0 - 400.0 * 600.0) * 30.0);
        // no further than to the middle
        assert!(c.push(&now, 200.0, &looks()).is_err());
    }

    /// A wall slides along the ones beside it, whatever way they stand; two shelves brought together are one.
    #[test]
    fn walls_that_arent_square() {
        let doc: Doc = serde_json::from_value(serde_json::json!({
            "outline": { "nodes": [[0, 0, 1], [400, 0, 1], [300, 300, 1], [100, 300, 1]], "ceiling": { "kind": "closed", "height": 100 } },
            "settings": { "detail": "low", "edges": "hard", "wall_texture": "stretched" }
        }))
        .unwrap();
        let mut c = Carved::of(&crate::build(&doc, &Theme::kokiri()).unwrap().mesh, &looks());
        let air = |a: f64| (400.0 + a) / 2.0 * (400.0 - a) / 2.0 * 3.0 * 100.0;
        sound(&c, air(200.0));
        let north = |c: &Carved, y: f64| c.face_at([200.0, y, 50.0], [0.0, -1.0, 0.0]).unwrap();
        let f = north(&c, 300.0);
        c.push(&[f], 150.0, &looks()).unwrap();
        assert_eq!(c.faces.len(), 6);
        sound(&c, air(300.0));
        let f = north(&c, 150.0);
        c.push(&[f], -225.0, &looks()).unwrap();
        assert_eq!(c.faces.len(), 6);
        sound(&c, air(150.0));

        let mut c = room();
        for y in [100.0, 300.0] {
            let p = panel(&mut c, [y, y + 100.0], [100.0, 120.0]);
            c.push(&[p], 80.0, &looks()).unwrap();
        }
        sound(&c, AIR - 2.0 * 100.0 * 80.0 * 20.0);
        let n = c.faces.len();
        let end: Vec<usize> = (0..c.corners.len()).filter(|&k| (c.corners[k][1] - 200.0).abs() < 0.1 && (100.0..=120.0).contains(&c.corners[k][2])).collect();
        assert_eq!(end.len(), 4);
        c.drag(&end, [0.0, 100.0, 0.0]).unwrap();
        sound(&c, AIR - 300.0 * 80.0 * 20.0);
        assert_eq!(c.faces.len(), n - 2);
    }

    #[test]
    fn a_ceiling_draws_in_and_rises() {
        let mut c = room();
        let w = walls(&c);
        c.slice_all(&w, [0.0, 0.0, 200.0], [0.0, 0.0, 1.0]).unwrap();
        let top = c.face_at([200.0, 300.0, 299.0], [0.0, 0.0, -1.0]).unwrap();
        c.resize(top, 0.5, 0.0).unwrap();
        // a cut-off pyramid on a box
        let (a, b) = (400.0 * 600.0, 200.0 * 300.0f64);
        let taper = 100.0 / 3.0 * (a + b + (a * b).sqrt());
        sound(&c, a * 200.0 + taper);
        let top = c.face_at([200.0, 300.0, 299.0], [0.0, 0.0, -1.0]).unwrap();
        c.peak(top, [200.0, 300.0, 300.0], -60.0).unwrap();
        sound(&c, a * 200.0 + taper + b * 60.0 / 3.0);
        assert!(c.peak(top, [900.0, 300.0, 300.0], 10.0).is_err());
        // turned, its sides fold
        let mut r = room();
        let top = r.face_at([200.0, 300.0, 299.0], [0.0, 0.0, -1.0]).unwrap();
        r.resize(top, 0.6, 20.0).unwrap();
        assert_eq!((r.bent().len(), r.open().len(), r.faces.len()), (0, 0, 10));
    }

    /// Two rooms' worth of air with a wall between, opened.
    #[test]
    fn an_opening_goes_through() {
        let mut c = room();
        let floor = c.face_at([200.0, 300.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        // a block across the middle, not up to the ceiling
        let bar = *c.draw(floor, &[[0.0, 280.0, 0.0], [400.0, 280.0, 0.0], [400.0, 320.0, 0.0], [0.0, 320.0, 0.0]], true).unwrap().last().unwrap();
        c.push(&[bar], 200.0, &looks()).unwrap();
        let air = AIR - 400.0 * 40.0 * 200.0;
        sound(&c, air);
        let south = c.face_at([200.0, 280.0, 100.0], [0.0, -1.0, 0.0]).unwrap();
        let mut window = c.clone();
        let w = *window.draw(south, &[[150.0, 280.0, 80.0], [250.0, 280.0, 80.0], [250.0, 280.0, 160.0], [150.0, 280.0, 160.0]], true).unwrap().last().unwrap();
        window.through(w, &looks()).unwrap();
        sound(&window, air + 100.0 * 80.0 * 40.0);
        // down to the floor it's a way to walk
        let w = *c.draw(south, &[[150.0, 280.0, 0.0], [250.0, 280.0, 0.0], [250.0, 280.0, 120.0], [150.0, 280.0, 120.0]], true).unwrap().last().unwrap();
        c.through(w, &looks()).unwrap();
        sound(&c, air + 100.0 * 120.0 * 40.0);
        let walk = |c: &Carved, y: f64| c.face_at([200.0, y, 1.0], [0.0, 0.0, 1.0]).is_some_and(|f| c.before(f, [200.0, y, 0.0]).abs() < 0.1);
        assert!([200.0, 300.0, 400.0].iter().all(|&y| walk(&c, y)));
    }

    /// From the floor to the ceiling, however that slants; beside a wall it says how instead.
    #[test]
    fn a_pillar_goes_across_to_the_ceiling() {
        let on_floor = |c: &mut Carved, x: [f64; 2]| {
            let f = c.face_at([200.0, 100.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
            *c.draw(f, &[[x[0], 280.0, 0.0], [x[1], 280.0, 0.0], [x[1], 320.0, 0.0], [x[0], 320.0, 0.0]], true).unwrap().last().unwrap()
        };
        let mut c = room();
        let p = on_floor(&mut c, [180.0, 220.0]);
        let mut flat = c.clone();
        flat.across(p, &looks()).unwrap();
        sound(&flat, AIR - 40.0 * 40.0 * 300.0);
        assert!(flat.face_at([180.0, 300.0, 250.0], [-1.0, 0.0, 0.0]).is_some());

        // the ceiling 100 lower along the east
        let low: Vec<usize> = (0..c.corners.len()).filter(|&k| c.corners[k][2] > 299.0 && c.corners[k][0] > 399.0).collect();
        c.drag(&low, [0.0, 0.0, -100.0]).unwrap();
        let p = c.face_at([200.0, 300.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        assert!((c.area(p) - 1600.0).abs() < 0.1);
        c.across(p, &looks()).unwrap();
        sound(&c, AIR - 400.0 * 600.0 * 50.0 - 40.0 * 40.0 * 250.0);

        let mut c = room();
        let p = on_floor(&mut c, [0.0, 40.0]);
        let was = c.clone();
        assert!(c.across(p, &looks()).unwrap_err().contains("against a wall"));
        assert_eq!(c, was);
    }

    /// Whatever is drawn comes out closed: ledges, slopes, a pool, a smooth outline, storeys.
    #[test]
    fn a_drawn_room_is_carved_as_it_is() {
        let doc = |j: serde_json::Value| -> Doc {
            let mut all = serde_json::json!({
                "outline": { "nodes": [[0, 0, 1], [800, 0, 1], [800, 600, 1], [800, 900, 1], [0, 900, 1], [0, 600, 1]], "ceiling": { "kind": "closed", "height": 400 } },
                "settings": { "detail": "low", "edges": "hard", "wall_texture": "stretched" }
            });
            all.as_object_mut().unwrap().extend(j.as_object().unwrap().clone());
            serde_json::from_value(all).unwrap()
        };
        let ledge = serde_json::json!({ "name": "ledge", "nodes": [[0, 600, 1], [800, 600, 1], [800, 900, 1], [0, 900, 1]], "z": 120 });
        for (what, j) in [
            ("a ledge and a ramp", serde_json::json!({ "regions": [ledge], "paths": [{ "name": "ramp", "nodes": [[400, 200], [400, 700]], "width": 120 }] })),
            ("a pool and a pit", serde_json::json!({ "regions": [
                { "name": "pool", "nodes": [[100, 100, 1], [400, 100, 1], [400, 400, 1], [100, 400, 1]], "z": -80, "kind": "water", "surface": -20 },
                { "name": "pit", "nodes": [[500, 500, 1], [700, 500, 1], [700, 700, 1], [500, 700, 1]], "z": -300, "kind": "pit" }] })),
            ("storeys", serde_json::json!({ "outline": { "nodes": [[0, 0, 1], [800, 0, 1], [800, 900, 1], [0, 900, 1]] }, "storeys": [
                { "name": "up", "z": 300, "ceiling": { "kind": "closed", "height": 250 }, "regions": [{ "name": "hole", "nodes": [[200, 200, 1], [600, 200, 1], [600, 600, 1], [200, 600, 1]], "z": 0, "kind": "open" }] }] })),
            ("round", serde_json::json!({ "outline": { "nodes": [[0, 0], [800, 0], [800, 900], [0, 900]], "ceiling": { "kind": "closed", "height": 300, "rise": 100 } }, "settings": { "detail": "low" } })),
        ] {
            let d = doc(j);
            let theme = Theme::kokiri();
            let drawn = crate::build(&d, &theme).unwrap();
            let c = crate::build::carve(&d, &theme).unwrap();
            let k = c.carved.as_ref().unwrap();
            assert_eq!(k.open(), Vec::<[usize; 2]>::new(), "{what}");
            let l = crate::build(&c, &theme).unwrap();
            assert_eq!(l.problems, [""; 0], "{what}");
            assert!(l.mesh.triangles() <= drawn.mesh.triangles() * 5 / 4, "{what}: {} triangles were {}", l.mesh.triangles(), drawn.mesh.triangles());
            // the same floors, and the same water over them
            for p in [[60.0, 60.0], [250.0, 250.0], [600.0, 600.0], [400.0, 480.0], [700.0, 800.0]] {
                let floors = |l: &crate::Level| {
                    let mut z: Vec<f64> = vec![];
                    for o in l.mesh.objects.iter().filter(|o| !o.collision_only) {
                        for t in &o.tris {
                            let q = t.map(|v| o.verts[v]);
                            let n = unit(cross3(sub(q[1], q[0]), sub(q[2], q[0])));
                            if n[2] > 0.5 && inside(p, &q.map(|q| [q[0], q[1]])) {
                                z.push(((q[0][2] - ((p[0] - q[0][0]) * n[0] + (p[1] - q[0][1]) * n[1]) / n[2]) * 2.0).round() / 2.0);
                            }
                        }
                    }
                    z.sort_by(f64::total_cmp);
                    z.dedup();
                    z
                };
                assert_eq!(floors(&l), floors(&drawn), "{what} at {p:?}");
            }
            assert!(crate::build::carve(&c, &theme).is_err());
        }
        assert!(crate::build::carve(&doc(serde_json::json!({ "outline": { "nodes": [[0, 0, 1], [800, 0, 1], [800, 900, 1]] } })), &Theme::kokiri()).is_err());
    }

    #[test]
    fn what_cant_be_is_refused_and_changes_nothing() {
        let mut c = room();
        let p = panel(&mut c, [200.0, 300.0], [50.0, 150.0]);
        let was = c.clone();
        let f = west(&c);
        assert!(c.draw(f, &[[0.0, 100.0, 50.0], [0.0, 250.0, 100.0]], false).is_err());
        assert!(c.draw(f, &[[0.0, 100.0, 40.0], [0.0, 400.0, 40.0], [0.0, 400.0, 100.0], [0.0, 100.0, 100.0]], true).is_err());
        assert!(c.through(p, &looks()).is_err());
        let whole = room();
        let mut r = whole.clone();
        let w = west(&r);
        assert!(r.push(&[w], 500.0, &looks()).is_err());
        assert_eq!((c, r), (was, whole));
    }

    /// Cut, pushed and pulled at random it stays closed, or says no.
    #[test]
    fn it_stays_closed_whatever_is_done() {
        let looks = looks();
        let mut x = 12345u64;
        let mut roll = |n: usize| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) as usize % n
        };
        let (mut done, mut refused) = (0, 0);
        for _ in 0..60 {
            let mut c = room();
            for _ in 0..12 {
                let f = roll(c.faces.len());
                let (m, n) = (c.middle(f), c.normal(f));
                let (r, u) = axes(n);
                let by = (roll(9) as f64 - 4.0) * 20.0;
                let ok = match roll(10) {
                    0 | 1 => c.push(&[f], by, &looks).is_ok(),
                    2 => c.slice(f, along(m, r, by), [r, u][roll(2)]).is_ok(),
                    3 => {
                        let (w, h) = (10.0 + roll(5) as f64 * 10.0, 10.0 + roll(5) as f64 * 10.0);
                        let at = |a: f64, b: f64| along(along(m, r, a * w), u, b * h);
                        c.draw(f, &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], true).is_ok()
                    }
                    4 => c.through(f, &looks).is_ok(),
                    9 => c.across(f, &looks).is_ok(),
                    5 => {
                        let e = c.faces[f].edges().nth(roll(c.faces[f].ring.len())).unwrap();
                        let g = c.sides()[&[e[1], e[0]]];
                        c.push(&[f, g], by, &looks).is_ok()
                    }
                    6 => {
                        let k = c.faces[f].ring[roll(c.faces[f].ring.len())];
                        c.drag(&[k], along([0.0; 3], [r, u, n][roll(3)], by)).is_ok()
                    }
                    7 => c.resize(f, 0.5 + roll(6) as f64 * 0.2, 0.0).is_ok(),
                    _ => c.peak(f, m, by / 2.0).is_ok(),
                };
                if ok {
                    done += 1;
                } else {
                    refused += 1;
                }
                assert_eq!(c.open(), Vec::<[usize; 2]>::new(), "after {done} done and {refused} refused");
                assert_eq!(c.bent(), Vec::<usize>::new(), "after {done} done and {refused} refused");
                assert!(c.faces.iter().all(|f| f.ring.len() > 2));
            }
        }
        assert!(done > 300, "{done} done, {refused} refused");
    }
}
