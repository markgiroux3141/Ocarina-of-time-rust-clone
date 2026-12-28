//! What grows where (docs/engine/TEXTURES.md, 5): moss up from a wet foot, sand against a wall, wear along
//! a drop, patches of something else, or what's been painted by hand. Each is a second material,
//! blended in by the corners' own weights, as the dirt paths are (`lines.rs`): a floor gets points where
//! a layer ends, a wall is cut there, and in between the console does the blending.
//!
//! A triangle holds two materials at most, so where layers meet the first in the list wins, and the
//! next one ends at its edge.

use crate::doc::{Growth, On, Where};
use crate::geom::{P2, P3, dist, dist_to_seg, lerp};
use crate::mesh::Mesh;
use crate::noise::relief;
use crate::terrain::Terrain;
use crate::theme::{Surface, Theme};
use std::collections::HashSet;

/// How much of its reach a layer's end wanders by.
const WANDER: f64 = 0.35;
/// A layer on a floor starts at walls and drops of its own height: not at those this far off.
const STOREY: f64 = 100.0;

/// Where a layer starts: along the floor's edge from `a` to `b`, the floor on the side `n` points to.
#[derive(Clone, Debug)]
pub struct Start {
    pub a: P3,
    pub b: P3,
    pub n: P2,
}

/// The edges of a level's floors, by what's on their other side.
#[derive(Clone, Debug, Default)]
pub struct Starts {
    pub water: Vec<Start>,
    pub walls: Vec<Start>,
    pub drops: Vec<Start>,
}

pub struct Layer {
    /// What it's drawn with: a floor of the theme's, or the dirt of its paths.
    pub cover: Surface,
    at: Where,
    on: On,
    reach: f64,
    amount: f64,
    seed: u32,
    starts: Vec<Start>,
    painted: Option<Terrain>,
}

/// The document's layers, for a level whose floors' edges are `starts`. What the theme hasn't got is
/// left out, and said.
pub fn layers(all: &[Growth], theme: &Theme, starts: &Starts, seed: u32, problems: &mut Vec<String>) -> Vec<Layer> {
    let mut out = vec![];
    for (i, g) in all.iter().enumerate() {
        let cover = match g.what.as_str() {
            "path" => theme.dirt.as_ref().map(|d| Surface { material: "dirt".into(), tile: 0.0, surface: d.surface.clone() }),
            "" | "floor" => Some(theme.floor.clone()),
            f => theme.floors.get(f).cloned(),
        };
        let Some(cover) = cover else {
            problems.push(format!("growth {}: theme {} has no floor {:?}, so nothing grows there", i + 1, theme.name, g.what));
            continue;
        };
        out.push(Layer {
            cover,
            at: g.at,
            on: g.on,
            reach: g.reach.max(10.0),
            amount: g.amount.clamp(0.0, 1.0),
            seed: seed ^ (i as u32 + 1).wrapping_mul(0x9E37_79B9),
            starts: match g.at {
                Where::Water => starts.water.clone(),
                Where::Walls => starts.walls.clone(),
                Where::Drops => starts.drops.clone(),
                Where::Patches | Where::Painted => vec![],
            },
            painted: g.painted.clone().filter(|_| g.at == Where::Painted),
        });
    }
    out
}

impl Layer {
    /// How far it reaches at `p`.
    fn far(&self, p: P2) -> f64 {
        self.reach * (1.0 + WANDER * relief([p[0] / (self.reach * 1.5), p[1] / (self.reach * 1.5)], self.seed))
    }

    /// How far `p`, `z` high, is from where the layer starts.
    fn off_start(&self, p: P2, z: f64) -> f64 {
        let near = self.reach * (1.0 + WANDER) + 1.0;
        let mut best = f64::INFINITY;
        for s in &self.starts {
            let (a, b) = ([s.a[0], s.a[1]], [s.b[0], s.b[1]]);
            let out = |k: usize| p[k] < a[k].min(b[k]) - near || p[k] > a[k].max(b[k]) + near;
            if out(0) || out(1) || (p[0] - a[0]) * s.n[0] + (p[1] - a[1]) * s.n[1] < -1.0 {
                continue;
            }
            let (d, t) = dist_to_seg(p, a, b);
            if d < best && (s.a[2] + (s.b[2] - s.a[2]) * t - z).abs() < STOREY {
                best = d;
            }
        }
        best
    }

    pub fn on_ground(&self) -> bool {
        self.on != On::Walls || matches!(self.at, Where::Patches | Where::Painted)
    }

    /// How much of it there is on a floor at `p`.
    pub fn weight(&self, p: P2, z: f64) -> f64 {
        match self.at {
            Where::Patches => {
                // its size is that of a patch, its amount how much of the floor they take
                let r = relief([p[0] / self.reach, p[1] / self.reach], self.seed);
                ((r - (1.0 - 2.0 * self.amount)) / 0.4 + 0.5).clamp(0.0, 1.0)
            }
            Where::Painted => self.painted.as_ref().map_or(0.0, |t| (t.at(p) / 100.0).clamp(0.0, 1.0)) * self.amount,
            _ => {
                let d = self.off_start(p, z);
                if d.is_finite() { self.amount * (1.0 - d / self.far(p)).clamp(0.0, 1.0) } else { 0.0 }
            }
        }
    }

    /// Where a floor needs points to show it: runs of them, to be joined up, for a floor within `bb`.
    pub fn points(&self, bb: [f64; 4], spacing: f64, z: &dyn Fn(P2) -> f64) -> Vec<Vec<P2>> {
        let mut runs = vec![];
        let mut grid = |d: f64, busy: &dyn Fn(P2) -> bool| {
            let (mut y, x0) = ((bb[1] / d).ceil() * d, (bb[0] / d).ceil() * d);
            while y < bb[3] {
                let mut x = x0;
                while x < bb[2] {
                    if busy([x, y]) {
                        runs.push(vec![[x, y]]);
                    }
                    x += d;
                }
                y += d;
            }
        };
        match self.at {
            Where::Patches => {
                // every other point has the lie of it, and those between only come where that's far off;
                // where it's all there or none of it, there's nothing to show
                let d = (self.reach * 0.35).clamp(spacing * 0.5, 400.0);
                let at = |i: f64, j: f64| self.weight([i * d, j * d], 0.0);
                grid(d, &|p| {
                    let (i, j) = ((p[0] / d).round(), (p[1] / d).round());
                    let (a, b) = (i.rem_euclid(2.0), j.rem_euclid(2.0));
                    let w = at(i, j);
                    if a + b == 0.0 {
                        return [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]].iter().any(|n| (at(i + n[0], j + n[1]) - w).abs() > 0.02);
                    }
                    let round = [[-a, -b], [a, -b], [-a, b], [a, b]].map(|n| at(i + n[0], j + n[1]));
                    (w - round.iter().sum::<f64>() / 4.0).abs() > 0.2
                });
            }
            Where::Painted => {
                if let Some(t) = &self.painted {
                    let d = t.detail.max(spacing * 0.8);
                    grid(d, &|p| t.busy(p, d));
                }
            }
            _ => {
                let every = self.reach.clamp(spacing * 0.6, spacing * 2.0);
                let mut run: Vec<P2> = vec![];
                for s in &self.starts {
                    let (a, b) = ([s.a[0], s.a[1]], [s.b[0], s.b[1]]);
                    let n = (dist(a, b) / every).ceil().max(1.0) as usize;
                    for k in 0..=n {
                        let from = lerp(a, b, k as f64 / n as f64);
                        // where it ends, straight out from there: its reach is what it is over there
                        let mut far = self.reach;
                        for _ in 0..3 {
                            far = self.far([from[0] + s.n[0] * far, from[1] + s.n[1] * far]);
                        }
                        let q = [from[0] + s.n[0] * far, from[1] + s.n[1] * far];
                        let ends = q[0] >= bb[0] && q[0] <= bb[2] && q[1] >= bb[1] && q[1] <= bb[3] && self.off_start(q, z(q)) > 0.9 * far;
                        let on = run.last().is_none_or(|l| dist(*l, q) < 2.5 * every);
                        if (!ends || !on) && !run.is_empty() {
                            runs.push(std::mem::take(&mut run));
                        }
                        if ends && run.last().is_none_or(|l| dist(*l, q) > 0.35 * every) {
                            run.push(q);
                        }
                    }
                }
                if !run.is_empty() {
                    runs.push(run);
                }
            }
        }
        runs
    }

    /// Whether it's on a wall that stands in water, or doesn't: from its top down, or from its foot up.
    pub fn on_wall(&self, wet: bool) -> bool {
        self.on != On::Ground && self.cover.tile > 0.0 && match self.at {
            Where::Water => wet,
            Where::Walls => !wet,
            Where::Drops => true,
            _ => false,
        }
    }

    /// The height on a wall over `p` where it's all there, and the one where it ends: from `foot` (the
    /// water, for one that stands in it) or from `top`.
    pub fn band(&self, p: P2, foot: f64, top: f64) -> [f64; 2] {
        if self.at == Where::Drops { [top, top - self.far(p)] } else { [foot, foot + self.far(p)] }
    }

    /// How much of it there is on a wall at height `z`, between the two of `band`.
    pub fn up(&self, [all, none]: [f64; 2], z: f64) -> f64 {
        self.amount * ((z - none) / (all - none)).clamp(0.0, 1.0)
    }

    /// The material of what's made of `base` with this over it, one repeat of `base` being this big.
    pub fn over(&self, base: &str, tile: [f64; 2]) -> String {
        if self.cover.tile <= 0.0 {
            return format!("{base}+dirt");
        }
        let [x, y] = tile.map(|t| (100.0 * t / self.cover.tile).round().max(1.0) as u32);
        format!("{base}+{}*{x}x{y}", self.cover.material)
    }
}

/// Puts the layers on the finished floors of `obj`, whose materials are the theme's `floors`: a triangle takes
/// the first that shows on it. One that has two materials already (a dirt path) keeps those.
pub fn on_floors(mesh: &mut Mesh, obj: &str, layers: &[Layer], theme: &Theme) {
    let Some(oi) = mesh.objects.iter().position(|o| o.name == obj) else { return };
    let floors: Vec<&Surface> = theme.floors.values().chain([&theme.floor, &theme.bank, &theme.water.bed]).collect();
    let tile_of = |m: &str| floors.iter().find(|f| f.material == m).map(|f| f.tile);
    let n = mesh.objects[oi].verts.len();
    mesh.objects[oi].blend.resize(n, 0.0);
    // the corners of triangles that have their two
    let mut taken: HashSet<usize> = HashSet::new();
    for (t, &m) in mesh.objects[oi].tris.iter().zip(&mesh.objects[oi].mat) {
        if mesh.materials[m].contains('+') {
            taken.extend(t);
        }
    }
    for l in layers.iter().filter(|l| l.on_ground()) {
        let o = &mesh.objects[oi];
        let w: Vec<f64> = o.verts.iter().enumerate().map(|(i, v)| if taken.contains(&i) { 0.0 } else { l.weight([v[0], v[1]], v[2]) }).collect();
        let mut here = HashSet::new();
        for t in 0..mesh.objects[oi].tris.len() {
            let (tri, m) = (mesh.objects[oi].tris[t], mesh.objects[oi].mat[t]);
            let base = mesh.materials[m].clone();
            let Some(tile) = tile_of(&base).filter(|_| base != l.cover.material && tri.iter().any(|&v| w[v] > 0.01)) else { continue };
            let mat = mesh.material_id(&l.over(&base, [tile; 2]));
            let surface = (!l.cover.surface.is_empty()).then(|| mesh.surface_id(&l.cover.surface));
            let o = &mut mesh.objects[oi];
            o.mat[t] = mat;
            if let Some(s) = surface.filter(|_| o.surf[t] >= 0 && tri.iter().map(|&v| w[v]).sum::<f64>() >= 1.5) {
                o.surf[t] = s;
            }
            here.extend(tri);
        }
        for &v in here.iter().filter(|v| !taken.contains(v)) {
            mesh.objects[oi].blend[v] = w[v];
        }
        taken.extend(here);
    }
}
