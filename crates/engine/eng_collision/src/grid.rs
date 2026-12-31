//! A quicker way to the static mesh's polys than one after another, with the same answers.
//!
//! The game divides a scene into subdivisions with lists of their own; `bgcheck` has one list of
//! floors, one of walls and one of ceilings for all of it. This is a grid seen from above whose cells
//! each hold the part of those lists that lies over them, `MARGIN` round them included, **in the
//! lists' own order**, which the answers depend on. What a search stops at counts too: it ends at the first poly wholly
//! above it. The lists are only nearly sorted by height, so `before` says how high the polys before
//! one in its list start: a search that may have ended among those goes through the whole list after all.

use glam::Vec3;

/// How far round a cell its lists reach.
const MARGIN: f32 = 64.0;
const CELL: f32 = 128.0;
/// Cells along one side at most.
const SIDE: usize = 160;
/// Fewer polys are looked through as quickly without.
const FEW: usize = 96;
/// A search over more cells than this goes through the whole list.
const MANY: usize = 400;

pub(crate) const FLOOR: usize = 0;
pub(crate) const WALL: usize = 1;
pub(crate) const CEILING: usize = 2;

#[derive(Default)]
struct Cells {
    /// Where each cell's part of `ids` starts, and the end.
    starts: Vec<u32>,
    ids: Vec<u16>,
}

pub(crate) struct Grid {
    x: f32,
    z: f32,
    cell: f32,
    nx: usize,
    nz: usize,
    lists: [Cells; 3],
    /// By poly: its place in its list.
    rank: Vec<u16>,
    /// By poly: the highest that any poly before it in its list starts, by its lowest vertex.
    before: Vec<f32>,
    /// The same by `CollisionPoly_GetMinY`, which the line tests stop by.
    before_min_y: Vec<f32>,
}

/// The polys that can matter anywhere in a box, in their list's order.
pub(crate) enum Part<'a> {
    Cell(&'a [u16]),
    Cells(Vec<u16>),
}

/// What a `Part` is good for, seen from above.
#[derive(Clone, Copy)]
pub(crate) struct Reach {
    x: [f32; 2],
    z: [f32; 2],
}

impl Part<'_> {
    pub(crate) fn ids(&self) -> &[u16] {
        match self {
            Part::Cell(s) => s,
            Part::Cells(v) => v,
        }
    }
}

impl Reach {
    /// Whether it's good for all within `r` of a point.
    pub(crate) fn covers(&self, x: f32, z: f32, r: f32) -> bool {
        x - r >= self.x[0] && x + r <= self.x[1] && z - r >= self.z[0] && z + r <= self.z[1]
    }
}

/// A poly for `Grid::new`: its vertices, and its `CollisionPoly_GetMinY`.
pub(crate) type Poly = ([Vec3; 3], f32);

impl Grid {
    /// `lists`: the floors, walls and ceilings, in order. `None` for a mesh too small to need it.
    pub(crate) fn new(lists: [&[u16]; 3], polys: &[Poly]) -> Option<Grid> {
        if polys.len() < FEW {
            return None;
        }
        let all = || polys.iter().flat_map(|p| p.0);
        let (lo, hi) = (all().fold(Vec3::INFINITY, Vec3::min), all().fold(Vec3::NEG_INFINITY, Vec3::max));
        let cell = ((hi - lo).max_element() / SIDE as f32).max(CELL);
        let many = |d: f32| ((d / cell) as usize + 1).min(SIDE + 1);
        let mut g = Grid { x: lo.x, z: lo.z, cell, nx: many(hi.x - lo.x), nz: many(hi.z - lo.z), lists: Default::default(), rank: vec![0; polys.len()], before: vec![0.0; polys.len()], before_min_y: vec![0.0; polys.len()] };
        for (which, list) in lists.into_iter().enumerate() {
            let (mut high, mut high_min_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            let mut held: Vec<Vec<u16>> = vec![Vec::new(); g.nx * g.nz];
            for (k, &id) in list.iter().enumerate() {
                let ([a, b, c], min_y) = polys[id as usize];
                g.rank[id as usize] = k as u16;
                g.before[id as usize] = high;
                g.before_min_y[id as usize] = high_min_y;
                high = high.max(a.y.min(b.y).min(c.y));
                high_min_y = high_min_y.max(min_y);
                let (lo, hi) = (a.min(b).min(c) - MARGIN, a.max(b).max(c) + MARGIN);
                let ([x0, z0], [x1, z1]) = (g.at(lo.x, lo.z), g.at(hi.x, hi.z));
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        held[z * g.nx + x].push(id);
                    }
                }
            }
            let cells = &mut g.lists[which];
            for h in held {
                cells.starts.push(cells.ids.len() as u32);
                cells.ids.extend(h);
            }
            cells.starts.push(cells.ids.len() as u32);
        }
        Some(g)
    }

    /// The cell a point is over, or the nearest to it.
    fn at(&self, x: f32, z: f32) -> [usize; 2] {
        // `as` takes what's below 0 as 0.
        [(((x - self.x) / self.cell) as usize).min(self.nx - 1), (((z - self.z) / self.cell) as usize).min(self.nz - 1)]
    }

    /// What the lists of the cells from `[x0, z0]` to `[x1, z1]` are good for. There's nothing beyond the
    /// outermost ones, so they're good for all that's out there.
    fn reach(&self, [x0, z0]: [usize; 2], [x1, z1]: [usize; 2]) -> Reach {
        let span = |from: f32, a: usize, b: usize, n: usize| {
            let lo = if a == 0 { f32::NEG_INFINITY } else { from + a as f32 * self.cell - MARGIN };
            let hi = if b == n - 1 { f32::INFINITY } else { from + (b + 1) as f32 * self.cell + MARGIN };
            [lo, hi]
        };
        Reach { x: span(self.x, x0, x1, self.nx), z: span(self.z, z0, z1, self.nz) }
    }

    fn list(&self, which: usize, x: usize, z: usize) -> &[u16] {
        let c = &self.lists[which];
        let i = z * self.nx + x;
        &c.ids[c.starts[i] as usize..c.starts[i + 1] as usize]
    }

    /// The polys that can matter within `r` of a point.
    pub(crate) fn round(&self, which: usize, x: f32, z: f32, r: f32) -> Option<(Part<'_>, Reach)> {
        let c = self.at(x, z);
        let reach = self.reach(c, c);
        if reach.covers(x, z, r) {
            return Some((Part::Cell(self.list(which, c[0], c[1])), reach));
        }
        let (lo, hi) = (self.at(x - r, z - r), self.at(x + r, z + r));
        let reach = self.reach(lo, hi);
        if !reach.covers(x, z, r) {
            return None;
        }
        self.gather(which, lo, hi, |_, _| true).map(|p| (p, reach))
    }

    /// The polys that can matter within `r` (at most `MARGIN`) of the line from `a` to `b`.
    pub(crate) fn along(&self, which: usize, a: Vec3, b: Vec3, r: f32) -> Option<Part<'_>> {
        let c = self.at(a.x, a.z);
        let reach = self.reach(c, c);
        if reach.covers(a.x, a.z, r) && reach.covers(b.x, b.z, r) {
            return Some(Part::Cell(self.list(which, c[0], c[1])));
        }
        let (lo, hi) = (a.min(b), a.max(b));
        let (lo, hi) = (self.at(lo.x, lo.z), self.at(hi.x, hi.z));
        let reach = self.reach(lo, hi);
        // Written so that a line to nowhere (NaN) isn't covered either.
        if !(r <= MARGIN - 1.0 && reach.covers(a.x, a.z, r) && reach.covers(b.x, b.z, r)) {
            return None;
        }
        // Cells whose middle is further from the line than their corners aren't crossed by it.
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let length = dx * dx + dz * dz;
        let near = self.cell * 0.75 + 1.0;
        // Ends beyond the outermost cells count for the cells they're nearest to.
        let edge = |i: usize, n: usize| i == 0 || i == n - 1;
        self.gather(which, lo, hi, |x, z| {
            if edge(x, self.nx) || edge(z, self.nz) {
                return true;
            }
            let (px, pz) = (self.x + (x as f32 + 0.5) * self.cell - a.x, self.z + (z as f32 + 0.5) * self.cell - a.z);
            let t = if length > 0.0 { ((px * dx + pz * dz) / length).clamp(0.0, 1.0) } else { 0.0 };
            let (ex, ez) = (px - t * dx, pz - t * dz);
            ex * ex + ez * ez <= near * near
        })
    }

    fn gather(&self, which: usize, [x0, z0]: [usize; 2], [x1, z1]: [usize; 2], wanted: impl Fn(usize, usize) -> bool) -> Option<Part<'_>> {
        if (x1 - x0 + 1) * (z1 - z0 + 1) > MANY {
            return None;
        }
        let mut ids: Vec<u16> = Vec::new();
        for z in z0..=z1 {
            for x in (x0..=x1).filter(|&x| wanted(x, z)) {
                ids.extend(self.list(which, x, z));
            }
        }
        ids.sort_unstable_by_key(|&id| self.rank[id as usize]);
        ids.dedup();
        Some(Part::Cells(ids))
    }

    /// Whether a search as high as `y` may have ended at a poly before `id` in its list.
    pub(crate) fn may_have_ended(&self, id: u16, y: f32) -> bool {
        y < self.before[id as usize]
    }

    /// The same for the line tests.
    pub(crate) fn line_may_have_ended(&self, id: u16, y: f32) -> bool {
        y < self.before_min_y[id as usize]
    }
}
