//! How near a room that was made again comes to the original's (docs/engine/GEOMETRY.md, "The test"):
//! points spread over the ground, walls and ceilings of the one, each measured to the nearest place of
//! the other that looks the same way, and back again. It's compared by what's seen of it and by what Link
//! walks on and into, which the original often makes simpler.

use std::path::Path;

use anyhow::{Context, Result, ensure};
use glam::Vec3;
use kit_world::pack::{GamePack, keys};
use kit_world::place_model;
use kit_world::places::place_name;

/// How far apart the points are, about.
const APART: f32 = 25.0;
/// No further than this is looked: what's this far off is missing.
const FAR: f32 = 200.0;

pub type Tri = [Vec3; 3];

#[derive(Default)]
pub struct Shape {
    /// What there is to walk on or into.
    pub solid: Vec<Tri>,
    /// What's drawn of it, but for what's seen through: webs, water, light.
    pub drawn: Vec<Tri>,
    /// How many triangles that is with those.
    pub triangles: usize,
}

impl Shape {
    /// Only what's higher up than `y`.
    pub fn over(mut self, y: f32) -> Shape {
        for t in [&mut self.solid, &mut self.drawn] {
            t.retain(|t| (t[0].y + t[1].y + t[2].y) / 3.0 > y);
        }
        self
    }
}

fn drawn<'a>(lists: impl Iterator<Item = &'a eng_gfx::DrawList>) -> Vec<Tri> {
    lists.flat_map(|d| &d.batches).flat_map(|b| b.vertices.chunks_exact(3)).map(|v| [v[0].pos, v[1].pos, v[2].pos]).collect()
}

fn normal(t: &Tri) -> Vec3 {
    (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero()
}

/// Room `n` of the original's `place`: of the place's collision, what lies along the room's own drawing.
pub fn original(pack: &GamePack, place: &str, n: usize) -> Result<Shape> {
    let table = pack.scene_table()?;
    let e = table.scenes.iter().find(|s| place_name(s) == place).with_context(|| format!("the original has no place {place}"))?;
    let scene = pack.scene(&e.file)?;
    let room = pack.room(scene.layers[0].rooms.get(n).with_context(|| format!("{place} has no room {n}"))?)?;
    let all = drawn(room.entries.iter().flat_map(|e| [&e.opa, &e.xlu]).flatten());
    ensure!(!all.is_empty(), "{place}'s room {n} has no shape");
    let col = pack.collision(&keys::scene_collision(&e.file, 0))?;
    let near = Near::new(&all);
    let solid = col.polys.iter().map(|p| col.triangle(p)).filter(|t| near.far((t[0] + t[1] + t[2]) / 3.0, None) < 30.0).collect();
    Ok(Shape { solid, drawn: drawn(room.entries.iter().filter_map(|e| e.opa.as_ref())), triangles: all.len() })
}

/// The place the builder wrote into `dir`.
pub fn built(dir: &Path) -> Result<Shape> {
    let m = place_model::read(dir)?;
    Ok(Shape { solid: m.collision.polys.iter().map(|p| m.collision.triangle(p)).collect(), drawn: drawn(m.rooms.iter().flat_map(|r| &r.entries).filter_map(|e| e.opa.as_ref())), triangles: m.triangles })
}

/// Triangles to find the nearest of.
struct Near<'a> {
    tris: &'a [Tri],
    cells: std::collections::HashMap<[i32; 3], Vec<usize>>,
}

impl<'a> Near<'a> {
    fn new(tris: &'a [Tri]) -> Near<'a> {
        let mut cells: std::collections::HashMap<[i32; 3], Vec<usize>> = Default::default();
        for (i, t) in tris.iter().enumerate() {
            let (lo, hi) = (t[0].min(t[1]).min(t[2]) - FAR, t[0].max(t[1]).max(t[2]) + FAR);
            let (a, b) = ((lo / FAR).floor().as_ivec3(), (hi / FAR).floor().as_ivec3());
            for x in a.x..=b.x {
                for y in a.y..=b.y {
                    for z in a.z..=b.z {
                        cells.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        Near { tris, cells }
    }

    /// How far `p` is from the nearest, of those that look about along `n`.
    fn far(&self, p: Vec3, n: Option<Vec3>) -> f32 {
        let at = self.cells.get(&(p / FAR).floor().as_ivec3().to_array()).map_or(&[][..], |v| v);
        let fits = at.iter().map(|&i| &self.tris[i]).filter(|t| n.is_none_or(|n| normal(t).dot(n) > 0.6));
        fits.map(|t| (closest(p, t) - p).length()).fold(FAR, f32::min)
    }
}

/// The point of the triangle nearest `p`.
fn closest(p: Vec3, [a, b, c]: &Tri) -> Vec3 {
    let (ab, ac, ap) = (*b - *a, *c - *a, p - *a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return *a;
    }
    let bp = p - *b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return *b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return *a + ab * (d1 / (d1 - d3));
    }
    let cp = p - *c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return *c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return *a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return *b + (*c - *b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let k = 1.0 / (va + vb + vc);
    *a + ab * (vb * k) + ac * (vc * k)
}

/// Points all over `tris`, each with the way it looks.
fn spread(tris: &[Tri]) -> Vec<(Vec3, Vec3)> {
    let mut out = vec![];
    for t in tris {
        let n = normal(t);
        if n == Vec3::ZERO {
            continue;
        }
        let long = [(t[1] - t[0]).length(), (t[2] - t[1]).length(), (t[0] - t[2]).length()].into_iter().fold(0.0, f32::max);
        let k = (long / APART).ceil().max(1.0) as usize;
        for i in 0..k {
            for j in 0..k - i {
                let (u, v) = ((i as f32 + 1.0 / 3.0) / k as f32, (j as f32 + 1.0 / 3.0) / k as f32);
                out.push((t[0] + (t[1] - t[0]) * u + (t[2] - t[0]) * v, n));
            }
        }
    }
    out
}

/// How one shape's surface lies to another's.
pub struct Fit {
    /// Each point's distance, nearest first.
    pub far: Vec<f32>,
    /// The points furthest off, each with its distance.
    pub worst: Vec<(Vec3, Vec3, f32)>,
}

impl Fit {
    pub fn within(&self, d: f32) -> f32 {
        self.far.partition_point(|x| *x <= d) as f32 / self.far.len().max(1) as f32
    }
}

/// How near `of` lies to `to`.
pub fn fit(of: &[Tri], to: &[Tri]) -> Fit {
    let near = Near::new(to);
    let mut all: Vec<(Vec3, Vec3, f32)> = spread(of).into_iter().map(|(p, n)| (p, n, near.far(p, Some(n)))).collect();
    all.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut worst: Vec<(Vec3, Vec3, f32)> = vec![];
    for x in all.iter().rev() {
        if worst.len() < 8 && worst.iter().all(|w| w.0.distance(x.0) > 80.0) {
            worst.push(*x);
        }
    }
    Fit { far: all.iter().map(|x| x.2).collect(), worst }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_is_as_far_as_it_is() {
        let square = |y: f32, x: f32| -> Vec<Tri> {
            let p = [[0.0, y, 0.0], [0.0, y, 100.0], [x, y, 100.0], [x, y, 0.0]].map(Vec3::from);
            vec![[p[0], p[1], p[2]], [p[0], p[2], p[3]]]
        };
        assert_eq!(normal(&square(0.0, 100.0)[0]), Vec3::Y);
        let f = fit(&square(0.0, 100.0), &square(7.0, 100.0));
        assert!(f.within(6.9) == 0.0 && f.within(7.1) == 1.0);
        // half of it is missing
        let f = fit(&square(0.0, 200.0), &square(0.0, 100.0));
        assert!((f.within(0.1) - 0.5).abs() < 0.1, "{}", f.within(0.1));
        assert!((80.0..100.0).contains(&f.worst[0].2));
        // and one that looks the other way is no match
        let down: Vec<Tri> = square(0.0, 100.0).iter().map(|t| [t[0], t[2], t[1]]).collect();
        assert_eq!(fit(&down, &square(0.0, 100.0)).within(100.0), 0.0);
    }
}
