//! Shade in a closed room (docs/adr/0114). No sun gets in, so nothing there is lit by where it faces:
//! as in the original's dungeons it's painted, light where a wall is open and dark towards its corners.
//!
//! Measured in ten of the original's rooms: a corner's shade follows how open it is within about 120
//! units, from next to nothing in the corners to all of it out in the open; floors are lighter than
//! walls, and those than ceilings.
//!
//! The game only has light at a triangle's corners. So that a wall can be light in its middle, it's cut
//! into smaller triangles where the shade needs them, and nowhere else. An edge is cut the same way in
//! every triangle that has it, so no gaps open.

use crate::carve::{along, axes, cross3, dot3, sub, unit};
use crate::geom::P3;
use crate::mesh::Mesh;
use std::collections::{HashMap, HashSet};

/// How far off something still takes light away.
const REACH: f64 = 120.0;
/// The openness at which it's as dark as it gets, and at which it's all light.
const SHUT: f64 = 0.3;
const OPEN: f64 = 0.92;
/// What's left in the darkest corner.
const LEAST: f64 = 0.12;
/// An edge is cut where its middle would be this much off.
const OFF: f64 = 0.3;
/// The shortest edge that is.
const SHORT: f64 = 120.0;
/// How many times it goes over them.
const ROUNDS: usize = 3;
/// How many ways it looks from a spot.
const RAYS: usize = 40;

type Key = [i64; 3];

fn key(p: P3) -> Key {
    p.map(|x| (x * 10.0).round() as i64)
}

/// What stands round a spot.
struct Around {
    tris: Vec<[P3; 3]>,
    cells: HashMap<Key, Vec<usize>>,
    rays: Vec<P3>,
    seen: HashMap<(Key, Key), f64>,
}

impl Around {
    fn new(mesh: &Mesh) -> Around {
        let mut tris = vec![];
        for o in mesh.objects.iter().filter(|o| built(o)) {
            tris.extend(o.tris.iter().zip(&o.surf).filter(|(_, s)| **s >= 0).map(|(t, _)| t.map(|v| o.verts[v])));
        }
        let mut cells: HashMap<Key, Vec<usize>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            let at = |k: usize, f: fn(f64, f64) -> f64, d: f64| ((t.iter().map(|p| p[k]).reduce(f).unwrap() + d) / REACH).floor() as i64;
            let (lo, hi) = ([0, 1, 2].map(|k| at(k, f64::min, -REACH)), [0, 1, 2].map(|k| at(k, f64::max, REACH)));
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        cells.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        // more of them straight ahead than to the side, as light falls
        let rays = (0..RAYS)
            .map(|i| {
                let r = ((i as f64 + 0.5) / RAYS as f64).sqrt();
                let (s, c) = (i as f64 * 2.399_963_229_728_653).sin_cos();
                [r * c, r * s, (1.0 - r * r).sqrt()]
            })
            .collect();
        Around { tris, cells, rays, seen: HashMap::new() }
    }

    /// How light it is at `p`, on a face that looks along `n` and goes on towards `on`: 0 to 1. It has been
    /// asked for (`look`).
    fn light(&self, p: P3, n: P3, on: P3) -> f64 {
        self.seen.get(&spot(p, n, on).1).copied().unwrap_or(1.0)
    }

    /// Finds how light it is at each of these, on as many hands as there are.
    fn look(&mut self, at: impl Iterator<Item = (P3, P3, P3)>) {
        let mut new: HashMap<(Key, Key), (P3, P3)> = HashMap::new();
        for (p, n, on) in at {
            let (o, k) = spot(p, n, on);
            if !self.seen.contains_key(&k) {
                new.insert(k, (o, n));
            }
        }
        let new: Vec<_> = new.into_iter().collect();
        let hands = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 12);
        let me = &*self;
        let found: Vec<Vec<((Key, Key), f64)>> = std::thread::scope(|s| {
            let work: Vec<_> = new.chunks(new.len().div_ceil(hands).max(64)).map(|c| s.spawn(move || c.iter().map(|&(k, (o, n))| (k, me.open(o, n))).collect())).collect();
            work.into_iter().map(|h| h.join().unwrap_or_default()).collect()
        });
        self.seen.extend(found.into_iter().flatten());
    }

    /// The light at `o`, a hair before a face that looks along `n`.
    fn open(&self, o: P3, n: P3) -> f64 {
        let (r, u) = axes(n);
        // most of what's near is the face's own plane, or behind it, or not that near
        let near = self.cells.get(&o.map(|x| (x / REACH).floor() as i64)).map_or(&[][..], |v| v);
        let ahead: Vec<&[P3; 3]> = near
            .iter()
            .map(|&i| &self.tris[i])
            .filter(|t| t.iter().map(|p| dot3(sub(*p, o), n)).fold(f64::MIN, f64::max) > 0.01 && (0..3).all(|k| t.iter().any(|p| p[k] > o[k] - REACH) && t.iter().any(|p| p[k] < o[k] + REACH)))
            .collect();
        let mut open = 0.0;
        for d in &self.rays {
            let d = along(along(along([0.0; 3], r, d[0]), u, d[1]), n, d[2]);
            open += ahead.iter().filter_map(|t| ray(o, d, t)).fold(REACH, f64::min) / REACH;
        }
        let k = ((open / self.rays.len() as f64 - SHUT) / (OPEN - SHUT)).clamp(0.0, 1.0);
        let most = if n[2] > 0.5 { 1.0 } else if n[2] < -0.5 { 0.75 } else { 0.9 };
        (LEAST + (1.0 - LEAST) * k) * most
    }
}

/// Where to look from for the light at `p`, and what that's known by.
fn spot(p: P3, n: P3, on: P3) -> (P3, (Key, Key)) {
    let o = along(along(p, unit(sub(on, p)), 2.0), n, 0.5);
    (o, (key(o), key([n[0] * 10.0, n[1] * 10.0, n[2] * 10.0])))
}

/// The triangles of what's built, each with the way it looks and its middle.
fn triangles(mesh: &Mesh) -> impl Iterator<Item = ([P3; 3], P3, P3)> + '_ {
    mesh.objects.iter().filter(|o| built(o)).flat_map(|o| o.tris.iter().map(|t| t.map(|v| o.verts[v]))).map(|p| (p, unit(cross3(sub(p[1], p[0]), sub(p[2], p[0]))), middle(p)))
}

/// How far along `d` the ray from `o` meets the triangle.
fn ray(o: P3, d: P3, t: &[P3; 3]) -> Option<f64> {
    let (e, f) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let h = cross3(d, f);
    let det = dot3(e, h);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = sub(o, t[0]);
    let u = dot3(s, h) / det;
    let q = cross3(s, e);
    let v = dot3(d, q) / det;
    let far = dot3(f, q) / det;
    (u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 && far > 0.05).then_some(far)
}

/// What the builder made, not a piece that stands in it.
fn built(o: &crate::mesh::Object) -> bool {
    !o.collision_only && o.normals.is_empty() && !["water", "foliage", "trunks"].contains(&o.name.as_str())
}

/// Paints the shade of a closed room on all of it that was built. Water there is lit all over: it's
/// thin, and as dark as the floor under it nobody would see it.
pub fn paint(mesh: &mut Mesh, tint: [f64; 3]) {
    for o in mesh.objects.iter_mut().filter(|o| o.name == "water") {
        o.fixed = vec![Some([1.0; 3]); o.verts.len()];
    }
    let mut round = Around::new(mesh);
    for _ in 0..ROUNDS {
        if !refine(mesh, &mut round) {
            break;
        }
    }
    round.look(triangles(mesh).flat_map(|(p, n, m)| p.map(|q| (q, n, m))));
    for o in mesh.objects.iter_mut().filter(|o| built(o)) {
        let mut sum = vec![(0.0, 0.0); o.verts.len()];
        for t in &o.tris {
            let p = t.map(|v| o.verts[v]);
            let n = unit(cross3(sub(p[1], p[0]), sub(p[2], p[0])));
            let m = middle(p);
            for k in 0..3 {
                let l = round.light(p[k], n, m);
                (sum[t[k]].0, sum[t[k]].1) = (sum[t[k]].0 + l, sum[t[k]].1 + 1.0);
            }
        }
        o.fixed = sum.into_iter().map(|(l, n)| Some(tint.map(|t| t * if n > 0.0 { l / n } else { 1.0 }))).collect();
    }
}

fn middle(p: [P3; 3]) -> P3 {
    [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0)
}

/// Cuts the edges whose middle the shade at their ends says nothing of. Whether there were any.
fn refine(mesh: &mut Mesh, round: &mut Around) -> bool {
    let of = |a: P3, b: P3| {
        let (a, b) = (key(a), key(b));
        [a.min(b), a.max(b)]
    };
    let long = |p: &[P3; 3], k: usize| {
        let d = sub(p[(k + 1) % 3], p[k]);
        dot3(d, d) >= SHORT * SHORT
    };
    let half = |p: &[P3; 3], k: usize| along(p[k], sub(p[(k + 1) % 3], p[k]), 0.5);
    round.look(triangles(mesh).filter(|(p, _, _)| (0..3).any(|k| long(p, k))).flat_map(|(p, n, m)| [p[0], p[1], p[2], half(&p, 0), half(&p, 1), half(&p, 2)].map(|q| (q, n, m))));
    let mut cut: HashSet<[Key; 2]> = HashSet::new();
    for (p, n, m) in triangles(mesh) {
        for k in (0..3).filter(|&k| long(&p, k)) {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            if (round.light(half(&p, k), n, m) - 0.5 * (round.light(a, n, m) + round.light(b, n, m))).abs() > OFF {
                cut.insert(of(a, b));
            }
        }
    }
    if cut.is_empty() {
        return false;
    }
    for o in mesh.objects.iter_mut().filter(|o| built(o)) {
        let mut new: HashMap<[usize; 2], usize> = HashMap::new();
        let old = std::mem::take(&mut o.tris);
        let (uvs, mat, surf) = (std::mem::take(&mut o.uvs), std::mem::take(&mut o.mat), std::mem::take(&mut o.surf));
        for (i, t) in old.into_iter().enumerate() {
            let halves: [Option<usize>; 3] = std::array::from_fn(|k| {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if !cut.contains(&of(o.verts[a], o.verts[b])) {
                    return None;
                }
                Some(*new.entry([a.min(b), a.max(b)]).or_insert_with(|| {
                    let (p, q) = (o.verts[a], o.verts[b]);
                    o.verts.push(along(p, sub(q, p), 0.5));
                    if o.tints.len() == o.verts.len() - 1 {
                        o.tints.push([0, 1, 2].map(|c| 0.5 * (o.tints[a][c] + o.tints[b][c])));
                    }
                    if o.blend.len() == o.verts.len() - 1 {
                        o.blend.push(0.5 * (o.blend[a] + o.blend[b]));
                    }
                    o.verts.len() - 1
                }))
            });
            // its corners and the cuts between them, in order, each with where it is in the texture
            let uv = uvs[i];
            let half = |k: usize| [0, 1].map(|c| 0.5 * (uv[k][c] + uv[(k + 1) % 3][c]));
            let n = halves.iter().flatten().count();
            let mut put = |v: [(usize, [f64; 2]); 3]| {
                o.tris.push(v.map(|x| x.0));
                o.uvs.push(v.map(|x| x.1));
                o.mat.push(mat[i]);
                o.surf.push(surf[i]);
            };
            let c = |k: usize| (t[k % 3], uv[k % 3]);
            let h = |k: usize| (halves[k % 3].unwrap(), half(k % 3));
            match n {
                0 => put([c(0), c(1), c(2)]),
                1 => {
                    let k = halves.iter().position(Option::is_some).unwrap();
                    put([c(k), h(k), c(k + 2)]);
                    put([h(k), c(k + 1), c(k + 2)]);
                }
                2 => {
                    // k is the edge that's whole
                    let k = halves.iter().position(Option::is_none).unwrap();
                    put([h(k + 1), c(k + 2), h(k + 2)]);
                    put([c(k), c(k + 1), h(k + 1)]);
                    put([c(k), h(k + 1), h(k + 2)]);
                }
                _ => {
                    put([c(0), h(0), h(2)]);
                    put([h(0), c(1), h(1)]);
                    put([h(2), h(1), c(2)]);
                    put([h(0), h(1), h(2)]);
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carve::{Carved, Looks};
    use crate::{Doc, Theme, build};

    #[test]
    fn corners_are_dark_and_nothing_opens() {
        let doc: Doc = serde_json::from_value(serde_json::json!({
            "outline": { "nodes": [[0, 0, 1], [600, 0, 1], [600, 600, 1], [0, 600, 1]], "ceiling": { "kind": "closed", "height": 300 } },
            "settings": { "detail": "low", "edges": "hard", "wall_texture": "stretched" }
        }))
        .unwrap();
        let l = build(&doc, &Theme::kokiri()).unwrap();
        let mut n = 0;
        for o in l.mesh.objects.iter().filter(|o| built(o)) {
            assert_eq!(o.colors.len(), o.verts.len());
            for (v, c) in o.verts.iter().zip(&o.colors) {
                let walls = [v[0], 600.0 - v[0], v[1], 600.0 - v[1], v[2], 300.0 - v[2]].iter().filter(|d| **d < 1.0).count();
                match walls {
                    3 => assert!(c[0] < 60, "{v:?} is {c:?}"),
                    1 if v.iter().enumerate().all(|(k, x)| *x < 1.0 || (100.0..=[500.0, 500.0, 200.0][k]).contains(x) || *x > [599.0, 599.0, 299.0][k]) => {
                        n += 1;
                        assert!(c[0] > 120, "{v:?} is {c:?}");
                    }
                    _ => {}
                }
            }
        }
        assert!(n > 4, "nothing in the middle of a wall");
        // few triangles, and no gaps between them
        assert!((12..400).contains(&l.mesh.triangles()), "{} triangles", l.mesh.triangles());
        let mut e: HashMap<[Key; 2], i32> = HashMap::new();
        for o in l.mesh.objects.iter().filter(|o| built(o)) {
            for t in &o.tris {
                for k in 0..3 {
                    let (a, b) = (key(o.verts[t[k]]), key(o.verts[t[(k + 1) % 3]]));
                    *e.entry([a.min(b), a.max(b)]).or_default() += if a < b { 1 } else { -1 };
                }
            }
        }
        assert!(e.values().all(|n| *n == 0));
        // carved, it's still six faces: the shade's cuts are no edges of its
        assert_eq!(Carved::of(&l.mesh, &Looks::of(&Theme::kokiri())).faces.len(), 6);
    }
}
