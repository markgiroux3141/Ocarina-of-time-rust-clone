//! Openings between two rooms: a way through the wall of each, as wide and as high as it's asked for,
//! that meet where the door stands.
//!
//! - **The original's are alike:** 60 wide, 100 high and 40 deep, the door in the middle, for every
//!   ordinary door; 120 by 160 for the great ones. So rooms go 40 apart (`GAP`), and a doorway between
//!   two that are further apart is a passage.
//! - **Each room has its half,** from its own wall to the door: a room is drawn without its neighbour,
//!   and what's seen through the open door is there as soon as that room is.
//! - **It's cut out of finished rooms** and asks nothing but their walls and floors: what a room was
//!   made with doesn't matter. The sides carry on the wall's texture and the floor that of the floor
//!   before it, and it gets darker towards the door.
//! - **A door stops nobody by itself:** in the original an unseen wall of the place's stands a little
//!   before it on either side, and going through is the door's doing. A passage has none.
//! - **Its sill** is at the door's height, or a hair over the higher of the two floors (`SILL`): a
//!   wall's lowest edge stays whole, as at a tunnel's mouth.

use crate::geom::{P2, P3};
use crate::mesh::Mesh;
use crate::openings::{punch_with, span, survey};

/// How far apart two rooms are, wall to wall, for a doorway like the original's.
pub const GAP: f64 = 40.0;
/// How far from the door a room's wall may be.
pub const REACH: f64 = 800.0;
/// The sill over the floor before it.
pub const SILL: f64 = 1.0;
/// The most a wall may be turned from square on to the way through, in degrees.
const MAX_SKEW: f64 = 50.0;
/// How far a wall may stray from flat across the opening.
const BEND: f64 = 12.0;
/// How much of the light is left at the door.
const DARK: f64 = 0.6;
/// How much wall there has to be over it and beside it.
const ROUND: f64 = 4.0;

/// An opening between two rooms.
#[derive(Debug, Clone, PartialEq)]
pub struct Doorway {
    /// What to call it when it can't be made.
    pub name: String,
    /// Where the door stands: x east, y north, z up.
    pub at: P3,
    /// Which way it faces, as a prop does (degrees counter-clockwise from north).
    pub yaw: f64,
    /// The room behind it and the one before it.
    pub rooms: [u8; 2],
    pub width: f64,
    pub height: f64,
    /// How far before and behind it nobody gets any further but by the door: none at a passage.
    pub stop: Option<f64>,
}

/// A room's wall where the opening goes through it.
struct Side {
    obj: usize,
    /// On the wall, straight ahead of the door, and which way the wall looks: into the room.
    base: P2,
    n: P2,
    /// The wall's triangle there, with its texture, material and light.
    wall: Face,
    floor: Face,
    /// The floor's height before the wall.
    z: f64,
}

/// A triangle of a room's, to carry on from.
#[derive(Clone)]
struct Face {
    p: [P3; 3],
    uv: [[f64; 2]; 3],
    colors: [[u8; 3]; 3],
    mat: String,
    surface: String,
}

fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn normal(p: &[P3; 3]) -> P3 {
    let (e, f) = ([p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]], [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]]);
    [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]]
}

/// The weights of `q`'s corners in the triangle `t`, in the plane.
fn weights(t: [P2; 3], q: P2) -> Option<[f64; 3]> {
    let d = crate::geom::cross(t[0], t[1], t[2]);
    if d.abs() < 1e-9 {
        return None;
    }
    let a = crate::geom::cross(q, t[1], t[2]) / d;
    let b = crate::geom::cross(t[0], q, t[2]) / d;
    Some([a, b, 1.0 - a - b])
}

impl Face {
    fn of(mesh: &Mesh, obj: usize, t: usize) -> Face {
        let o = &mesh.objects[obj];
        let tri = o.tris[t];
        let surface = usize::try_from(o.surf[t]).ok().and_then(|s| mesh.surfaces.get(s)).cloned().unwrap_or_default();
        Face { p: tri.map(|v| o.verts[v]), uv: o.uvs[t], colors: tri.map(|v| o.colors.get(v).copied().unwrap_or([255; 3])), mat: mesh.materials[o.mat[t]].clone(), surface }
    }

    /// Its texture carried on to where the plane's point `q` is, `flat` laying the triangle out in it.
    fn uv(&self, flat: impl Fn(P3) -> P2, q: P2) -> [f64; 2] {
        let Some(w) = weights(self.p.map(flat), q) else { return self.uv[0] };
        [0, 1].map(|k| (0..3).map(|i| self.uv[i][k] * w[i]).sum())
    }

    /// Its light there, kept within its corners'.
    fn color(&self, flat: impl Fn(P3) -> P2, q: P2) -> [f64; 3] {
        let w = weights(self.p.map(flat), q).unwrap_or([1.0, 0.0, 0.0]).map(|w| w.max(0.0));
        let sum: f64 = w.iter().sum();
        [0, 1, 2].map(|k| (0..3).map(|i| self.colors[i][k] as f64 * w[i]).sum::<f64>() / sum.max(1e-9))
    }
}

/// The wall of `mesh` ahead of `from` along `dir`, that looks away from it; its object, its triangle,
/// and how far it is.
fn wall_ahead(mesh: &Mesh, from: P3, dir: P2) -> Option<(usize, usize, f64)> {
    let mut best: Option<(usize, usize, f64)> = None;
    for (oi, o) in mesh.objects.iter().enumerate().filter(|(_, o)| !o.collision_only && ["walls", "cliffs"].contains(&o.name.as_str())) {
        for (t, tri) in o.tris.iter().enumerate() {
            let p = tri.map(|v| o.verts[v]);
            let n = normal(&p);
            let l = n[0].hypot(n[1]);
            if l < 1e-6 || dot([n[0], n[1]], dir) / l < MAX_SKEW.to_radians().cos() {
                continue;
            }
            let d = n[0] * dir[0] + n[1] * dir[1];
            let far = ((p[0][0] - from[0]) * n[0] + (p[0][1] - from[1]) * n[1] + (p[0][2] - from[2]) * n[2]) / d;
            // (the door may stand a little way into the room)
            if !(-GAP..=REACH).contains(&far) || best.is_some_and(|b| b.2 <= far) {
                continue;
            }
            // the triangle and the ray, laid out in the wall
            let along = [-n[1] / l, n[0] / l];
            let flat = |q: P3| [dot([q[0], q[1]], along), q[2]];
            let hit = flat([from[0] + dir[0] * far, from[1] + dir[1] * far, from[2]]);
            if weights(p.map(flat), hit).is_some_and(|w| w.iter().all(|w| *w >= -1e-6)) {
                best = Some((oi, t, far));
            }
        }
    }
    best
}

/// The floor of `mesh` at `p` that's nearest to `z`: its height, object and triangle.
fn floor_near(mesh: &Mesh, p: P2, z: f64) -> Option<(f64, usize, usize)> {
    let water = mesh.surfaces.iter().position(|s| s == "water").map(|i| i as i64);
    let mut best: Option<(f64, usize, usize)> = None;
    for (oi, o) in mesh.objects.iter().enumerate().filter(|(_, o)| !o.collision_only) {
        for (t, tri) in o.tris.iter().enumerate() {
            if o.surf[t] < 0 || Some(o.surf[t]) == water {
                continue;
            }
            let q = tri.map(|v| o.verts[v]);
            let n = normal(&q);
            if n[2] <= 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() {
                continue;
            }
            let Some(w) = weights(q.map(|v| [v[0], v[1]]), p).filter(|w| w.iter().all(|w| *w >= -1e-6)) else { continue };
            let h: f64 = (0..3).map(|i| q[i][2] * w[i]).sum();
            if best.is_none_or(|b| (h - z).abs() < (b.0 - z).abs()) {
                best = Some((h, oi, t));
            }
        }
    }
    best
}

/// The room's wall ahead of the door along `dir`.
fn side(d: &Doorway, mesh: &Mesh, dir: P2, label: &str) -> Result<Side, String> {
    // a little over the sill, so a step before the door doesn't hide the wall over it
    let from = [d.at[0], d.at[1], d.at[2] + 0.4 * d.height];
    let (obj, t, far) = wall_ahead(mesh, from, dir).ok_or_else(|| format!("no wall of {label} within {REACH:.0} of it on that side: turn it to face straight through the wall between the rooms"))?;
    let wall = Face::of(mesh, obj, t);
    let n = normal(&wall.p);
    let l = n[0].hypot(n[1]);
    let n = [n[0] / l, n[1] / l];
    let base = [d.at[0] + dir[0] * far, d.at[1] + dir[1] * far];
    let (z, fo, ft) = floor_near(mesh, [base[0] + n[0] * 12.0, base[1] + n[1] * 12.0], d.at[2]).ok_or_else(|| format!("{label} has no floor before it"))?;
    Ok(Side { obj, base, n, floor: Face::of(mesh, fo, ft), wall, z })
}

/// Cuts `d` through both rooms' walls: the one behind it and the one before it, with what they're
/// called. If either can't be cut, neither is.
pub fn cut(d: &Doorway, rooms: [&mut Mesh; 2], labels: [&str; 2]) -> Result<(), String> {
    let (s, c) = d.yaw.to_radians().sin_cos();
    let front = [-s, c];
    let dirs = [[-front[0], -front[1]], front];
    let sides = [side(d, rooms[0], dirs[0], labels[0])?, side(d, rooms[1], dirs[1], labels[1])?];
    let sill = d.at[2].max(sides[0].z + SILL).max(sides[1].z + SILL);
    let mut cuts = vec![];
    for k in 0..2 {
        cuts.push(mouth(d, &sides[k], rooms[k], dirs[k], sill, labels[k])?);
    }
    let before: Vec<_> = (0..2).map(|k| rooms[k].objects.clone()).collect();
    for k in 0..2 {
        let (s, m) = (&sides[k], &cuts[k]);
        let extent = [[m[0][0], sill - 5.0], m[2]];
        if let Err(e) = punch_with(rooms[k], s.obj, s.base, s.n, &extent, &|_| Ok(m.clone())) {
            for (j, was) in before.into_iter().enumerate() {
                rooms[j].objects = was;
            }
            return Err(format!("the wall of {}: {e}", labels[k]));
        }
    }
    for (k, mesh) in rooms.into_iter().enumerate() {
        lining(d, &sides[k], dirs[k], sill, mesh);
        if let Some(far) = d.stop {
            stop(d, dirs[k], far, sill, mesh);
        }
    }
    Ok(())
}

/// The opening in the wall of `s`, laid out in it: (along it from its base, height), counter-clockwise.
fn mouth(d: &Doorway, s: &Side, mesh: &Mesh, dir: P2, sill: f64, label: &str) -> Result<Vec<P2>, String> {
    let along = [-s.n[1], s.n[0]];
    let across = [-dir[1], dir[0]];
    let ends = [-0.5, 0.5].map(|e| {
        let off = [across[0] * e * d.width, across[1] * e * d.width];
        // where the side of the way through meets the wall's plane
        let t = -dot(off, s.n) / dot(dir, s.n);
        dot([off[0] + dir[0] * t, off[1] + dir[1] * t], along)
    });
    let (x0, x1) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    let top = sill + d.height;
    let (_, tall) = survey(mesh, s.obj, s.base, s.n, 0.5 * (x1 - x0) + ROUND, top);
    if tall < top + ROUND {
        return Err(format!("the wall of {label} is {:.0} high there: it needs {:.0}", tall - s.z, top + ROUND - s.z));
    }
    let (lo, hi) = span(mesh, s.obj, s.base, s.n, sill, top, BEND);
    let short = (lo + ROUND - x0).max(x1 + ROUND - hi);
    if short > 0.0 {
        return Err(format!("it's {short:.0} too near a corner of {label}"));
    }
    Ok(vec![[x0, sill], [x1, sill], [x1, top], [x0, top]])
}

/// The unseen wall `far` from the door along `dir`, that looks away from it.
fn stop(d: &Doorway, dir: P2, far: f64, sill: f64, mesh: &mut Mesh) {
    let across = [-dir[1], dir[0]];
    let at = |e: f64, z: f64| [d.at[0] + dir[0] * far + across[0] * e * d.width, d.at[1] + dir[1] * far + across[1] * e * d.width, z];
    let q = [at(-0.5, sill), at(0.5, sill), at(0.5, sill + d.height), at(-0.5, sill + d.height)];
    for t in [[0, 1, 2], [0, 2, 3]] {
        mesh.col_tri("stops", t.map(|i| q[i]), "wall_nograb");
    }
}

/// The way through from the wall of `s` to the door: floor, sides and top, in the room's own mesh.
fn lining(d: &Doorway, s: &Side, dir: P2, sill: f64, mesh: &mut Mesh) {
    let across = [-dir[1], dir[0]];
    let along = [-s.n[1], s.n[0]];
    let top = sill + d.height;
    // each side's line at the door and at the wall, seen from above
    let line = |e: f64| {
        let door = [d.at[0] + across[0] * e * d.width, d.at[1] + across[1] * e * d.width];
        let t = dot([s.base[0] - door[0], s.base[1] - door[1]], s.n) / dot(dir, s.n);
        (door, [door[0] + dir[0] * t, door[1] + dir[1] * t], t)
    };
    let (l, r) = (line(-0.5), line(0.5));
    if l.2.max(r.2) < 0.5 {
        return; // the door stands in the wall itself
    }
    let middle = [0.25 * (l.0[0] + l.1[0] + r.0[0] + r.1[0]), 0.25 * (l.0[1] + l.1[1] + r.0[1] + r.1[1]), 0.5 * (sill + top)];
    let on_wall = |q: P3| [dot([q[0] - s.base[0], q[1] - s.base[1]], along), q[2]];
    let above = |q: P3| [q[0], q[1]];
    let at = |p: P2, z: f64| [p[0], p[1], z];
    let shade = |c: [f64; 3], dark: bool| c.map(|c| (c * if dark { DARK } else { 1.0 }).round().clamp(0.0, 255.0) as u8);
    // a face from the wall (the first two) to the door (the last two)
    let mut face = |q: [P3; 4], uv: [[f64; 2]; 4], light: [[f64; 3]; 4], mat: &str, surface: &str| {
        for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
            let n = normal(&[q[a], q[b], q[c]]);
            let to = [0, 1, 2].map(|k| middle[k] - (q[a][k] + q[b][k] + q[c][k]) / 3.0);
            let [a, b, c] = if n[0] * to[0] + n[1] * to[1] + n[2] * to[2] >= 0.0 { [a, b, c] } else { [a, c, b] };
            mesh.tri_coloured("doorways", [q[a], q[b], q[c]], [uv[a], uv[b], uv[c]], mat, surface, [a, b, c].map(|i| shade(light[i], i > 1)));
        }
    };
    // the floor carries on the one before it
    let q = [at(l.1, sill), at(r.1, sill), at(r.0, sill), at(l.0, sill)];
    let edge = [l.1, r.1, r.1, l.1].map(|p| s.floor.color(above, p));
    face(q, q.map(|p| s.floor.uv(above, [p[0], p[1]])), edge, &s.floor.mat, &s.floor.surface);
    // the sides and the top fold the wall's texture in, so that it stays within what the wall shows of it
    let middle_s = 0.5 * (on_wall(at(l.1, 0.0))[0] + on_wall(at(r.1, 0.0))[0]);
    for (door, wall, deep) in [l, r] {
        let x = on_wall(at(wall, 0.0))[0];
        let inner = x + deep * (middle_s - x).signum();
        let uv = [[x, sill], [x, top], [inner, top], [inner, sill]].map(|p| s.wall.uv(on_wall, p));
        let light = [[x, sill], [x, top], [x, top], [x, sill]].map(|p| s.wall.color(on_wall, p));
        face([at(wall, sill), at(wall, top), at(door, top), at(door, sill)], uv, light, &s.wall.mat, "wall_nograb");
    }
    let (x0, x1) = (on_wall(at(l.1, 0.0))[0], on_wall(at(r.1, 0.0))[0]);
    let uv = [[x0, top], [x1, top], [x1, top - r.2], [x0, top - l.2]].map(|p| s.wall.uv(on_wall, p));
    let light = [[x0, top], [x1, top], [x1, top], [x0, top]].map(|p| s.wall.color(on_wall, p));
    face([at(l.1, top), at(r.1, top), at(r.0, top), at(l.0, top)], uv, light, &s.wall.mat, "wall_nograb");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Doc, Level, Theme, build};

    /// Two rooms side by side, 40 apart, the second's floor `up` higher, and a doorway through the walls between.
    fn two(up: f64, edit: impl Fn(&mut Doc)) -> Level {
        let room = |x0: f64, x1: f64, z: f64| serde_json::json!({"nodes": [[x0, -300, 1], [x1, -300, 1], [x1, 300, 1], [x0, 300, 1]], "z": z, "ceiling": {"kind": "closed", "height": 300}});
        let mut d: Doc = serde_json::from_value(serde_json::json!({
            "name": "two", "outline": room(-600.0, 0.0, 0.0),
            "rooms": [{"room": 1, "name": "hall", "outline": room(40.0, 640.0, up)}],
            "settings": {"detail": "low", "edges": "hard", "wall_texture": "stretched"}
        }))
        .unwrap();
        d.doorways = vec![Doorway { name: "door".into(), at: [20.0, 50.0, up], yaw: -90.0, rooms: [0, 1], width: 60.0, height: 100.0, stop: None }];
        edit(&mut d);
        build(&d, &Theme::kokiri()).unwrap()
    }

    /// How many surfaces a line from `a` to `b` goes through, in the rooms `of`.
    fn crossed(l: &Level, of: &[u8], a: P3, b: P3) -> usize {
        let mut n = 0;
        for o in l.mesh.objects.iter().filter(|o| !o.collision_only && of.contains(&o.room)) {
            for t in &o.tris {
                let p = t.map(|v| o.verts[v]);
                let nn = normal(&p);
                let side = |q: P3| (0..3).map(|k| (q[k] - p[0][k]) * nn[k]).sum::<f64>();
                let (x, y) = (side(a), side(b));
                if x * y >= 0.0 {
                    continue;
                }
                let q = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * x / (x - y));
                let within = |i: usize| {
                    let (u, v) = (p[i], p[(i + 1) % 3]);
                    let c = [(v[1] - u[1]) * (q[2] - u[2]) - (v[2] - u[2]) * (q[1] - u[1]), (v[2] - u[2]) * (q[0] - u[0]) - (v[0] - u[0]) * (q[2] - u[2]), (v[0] - u[0]) * (q[1] - u[1]) - (v[1] - u[1]) * (q[0] - u[0])];
                    (0..3).map(|k| c[k] * nn[k]).sum::<f64>() >= 0.0
                };
                n += (0..3).all(within) as usize;
            }
        }
        n
    }

    /// The way is clear through the opening, walled on every side, and only there.
    #[test]
    fn a_doorway_leads_through_both_walls() {
        let l = two(0.0, |_| {});
        assert_eq!(l.problems, [""; 0]);
        assert_eq!(l.rooms, [0, 1]);
        let both = [0, 1];
        for (y, z) in [(50.0, 50.0), (22.0, 3.0), (78.0, 99.0)] {
            assert_eq!(crossed(&l, &both, [-100.0, y, z], [140.0, y, z]), 0, "({y}, {z}) is in the way");
        }
        for (y, z) in [(18.0, 50.0), (82.0, 50.0), (50.0, 103.0)] {
            assert_eq!(crossed(&l, &both, [-100.0, y, z], [140.0, y, z]), 2, "({y}, {z}) is open");
        }
        // each room has the half on its side, all round
        for (room, x) in [(0, 10.0), (1, 30.0)] {
            let from = [x, 50.0, 50.0];
            for to in [[x, 150.0, 50.0], [x, -50.0, 50.0], [x, 50.0, -40.0], [x, 50.0, 140.0]] {
                assert_eq!(crossed(&l, &[room], from, to), 1, "room {room} is open towards {to:?}");
                assert_eq!(crossed(&l, &[1 - room], from, to), 0, "room {room}'s half is the other's too");
            }
        }
        // every point has its light, and the door's the darkest
        for o in l.mesh.objects.iter().filter(|o| !o.collision_only) {
            assert_eq!(o.colors.len(), o.verts.len(), "{}", o.name);
        }
        let o = l.mesh.objects.iter().find(|o| o.name == "doorways").unwrap();
        let at = |x: f64| o.verts.iter().zip(&o.colors).filter(|(v, _)| (v[0] - x).abs() < 0.01).map(|(_, c)| c[0] as u32).max().unwrap();
        assert!(at(20.0) < at(0.0), "{} at the door, {} at the wall", at(20.0), at(0.0));
    }

    /// A door has an unseen wall on either side of it, that looks away from it.
    /// The strips along a wall stop at its openings, and lie on what's left of it.
    #[test]
    fn a_doorway_goes_through_a_walls_strips() {
        let l = two(0.0, |d| {
            d.settings.wall_texture = "parts".into();
            d.outline.wall_foot = Some("cliff".into());
            d.rooms[0].outline.wall_edge = Some("none".into());
        });
        assert_eq!(l.problems, [""; 0]);
        for (y, z) in [(50.0, 50.0), (22.0, 3.0), (78.0, 99.0)] {
            assert_eq!(crossed(&l, &[0, 1], [-100.0, y, z], [140.0, y, z]), 0, "({y}, {z}) is in the way");
        }
        // beside it: both walls and the foot of each; above it the walls and the first one's edge
        assert_eq!(crossed(&l, &[0, 1], [-100.0, 10.0, 5.0], [140.0, 10.0, 5.0]), 4);
        assert_eq!(crossed(&l, &[0, 1], [-100.0, 50.0, 298.0], [140.0, 50.0, 298.0]), 3);
        for o in l.mesh.objects.iter().filter(|o| o.name == "overlays") {
            assert_eq!(o.colors.len(), o.verts.len());
            assert!(o.tris.len() == o.uvs.len() && o.tris.len() == o.mat.len() && o.tris.len() == o.surf.len());
        }
    }

    #[test]
    fn a_door_stops_whoever_doesnt_open_it() {
        let stops = |l: &Level| -> Vec<(u8, P3, [P3; 3])> {
            let of = l.mesh.objects.iter().filter(|o| o.name == "stops");
            of.flat_map(|o| o.tris.iter().map(|t| t.map(|v| o.verts[v])).map(|p| (o.room, normal(&p), p))).collect()
        };
        assert!(stops(&two(0.0, |_| {})).is_empty());
        let l = two(40.0, |d| d.doorways[0].stop = Some(10.0));
        assert_eq!(l.problems, [""; 0]);
        let s = stops(&l);
        assert_eq!(s.len(), 4);
        for (room, n, p) in s {
            let (x, way) = if room == 0 { (10.0, -1.0) } else { (30.0, 1.0) };
            assert!(n[0] * way > 0.0 && n[1].abs() < 1e-6, "room {room}'s looks towards {n:?}");
            assert!(p.iter().all(|q| (q[0] - x).abs() < 1e-6 && (q[1] - 50.0).abs() < 30.1 && (41.0..=141.0).contains(&q[2])), "{p:?}");
        }
        assert!(l.mesh.objects.iter().filter(|o| o.name == "stops").all(|o| o.collision_only));
    }

    /// Whichever room is being edited, the place is the same.
    #[test]
    fn any_room_can_be_the_one_in_front() {
        let count = |l: &Level| {
            let mut c: Vec<_> = l.mesh.objects.iter().map(|o| (o.room, o.name.clone(), o.tris.len())).collect();
            c.sort();
            c
        };
        let (a, b) = (two(0.0, |_| {}), two(0.0, |d| d.swap_room(0)));
        assert_eq!(count(&a), count(&b));
        assert_eq!(a.rooms, b.rooms);
        // and its file says the same
        let mut d: Doc = serde_json::from_value(serde_json::json!({ "outline": { "nodes": [] }, "rooms": [{"room": 1, "outline": { "nodes": [] }}, {"room": 4, "name": "hall", "outline": { "nodes": [] }}] })).unwrap();
        let was = d.clone();
        for i in [1, 0, 1] {
            d.swap_room(i);
            assert_eq!(d.in_order(), was);
        }
        // one that's left keeps its number
        (d.rooms, d.room) = (vec![], 4);
        assert!(d.has_rooms() && d.room_numbers() == [(4, None)] && d.room_at(4) == Some(None) && d.room_at(0).is_none());
    }

    /// Where the floors differ the sill is on the higher; what can't be cut leaves both walls whole and says why.
    #[test]
    fn a_doorway_says_why_it_cant_be() {
        let l = two(40.0, |_| {});
        assert_eq!(l.problems, [""; 0]);
        assert_eq!(crossed(&l, &[0, 1], [-100.0, 50.0, 45.0], [140.0, 50.0, 45.0]), 0);
        assert_eq!(crossed(&l, &[0, 1], [-100.0, 50.0, 30.0], [-10.0, 50.0, 30.0]), 0);
        assert!(crossed(&l, &[0], [-100.0, 50.0, 30.0], [10.0, 50.0, 30.0]) > 0);
        let whole = |l: &Level| assert_eq!(crossed(l, &[0, 1], [-100.0, 51.3, 47.7], [140.0, 51.3, 47.7]), 2, "{:?}", l.problems);
        for (edit, why) in [
            (Box::new(|d: &mut Doc| d.doorways[0].height = 320.0) as Box<dyn Fn(&mut Doc)>, "high there"),
            (Box::new(|d: &mut Doc| d.doorways[0].at[1] = 290.0), "too near a corner"),
            (Box::new(|d: &mut Doc| d.doorways[0].yaw = 0.0), "no wall of"),
        ] {
            let l = two(0.0, edit);
            assert!(l.problems.len() == 1 && l.problems[0].contains(why), "{:?}", l.problems);
            whole(&l);
        }
    }
}
