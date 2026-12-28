//! What lies on a carved room (`carve.rs`): the strips along its walls' tops and feet, and what grows there.
//! Both are worked out anew from the faces each time it's built, so they follow whatever is carved.

use crate::build::triangulate_full;
use crate::carve::{Carved, Looks, along, cross3, dot3, sub, unit};
use crate::doc::Doc;
use crate::geom::{P2, P3, SegIndex, lerp, point_in_poly};
use crate::growth::{self, Layer, Start, Starts};
use crate::mesh::Mesh;
use crate::theme::{Along, NONE, Theme};

/// Points of a floor this far apart show where what grows on it ends.
const SPACING: f64 = 150.0;

/// The room's faces into `mesh`, with all that lies on them.
pub fn build(c: &Carved, doc: &Doc, theme: &Theme, mesh: &mut Mesh, problems: &mut Vec<String>) {
    let starts = starts(c);
    let layers = growth::layers(&doc.outline.growth, theme, &starts, doc.settings.seed, problems);
    if layers.is_empty() {
        c.build(mesh);
    } else {
        for f in 0..c.faces.len() {
            let n = c.normal(f);
            match n[2] {
                z if z > 0.99 => floor(c, f, &layers, mesh),
                z if z.abs() <= 0.5 => wall(c, f, &layers, mesh),
                _ => c.build_face(f, mesh),
            }
        }
        growth::on_floors(mesh, "ground", &layers, theme);
    }
    let chosen = |name: &Option<String>, what: &str, of: &dyn Fn(&str) -> Option<Along>, problems: &mut Vec<String>| {
        let n = name.as_ref().filter(|n| *n != NONE)?;
        let s = of(n);
        if s.is_none() {
            problems.push(format!("theme {} has no wall {what} {n:?}, so there's none", theme.name));
        }
        s
    };
    let edge = chosen(&doc.outline.wall_edge, "edge", &|n| theme.edge(n), problems);
    let foot = chosen(&doc.outline.wall_foot, "foot", &|n| theme.footing(n), problems);
    if edge.is_some() || foot.is_some() {
        strips(c, theme, edge, foot, mesh);
    }
}

/// What's beyond an edge of a wall that runs along: another face, and whether the wall is over the edge.
fn level(c: &Carved, f: usize, [a, b]: [usize; 2]) -> Option<bool> {
    let d = unit(sub(c.corners[b], c.corners[a]));
    // a face is on the left of its edges
    let up = cross3(c.normal(f), d)[2];
    (up.abs() > 0.7).then_some(up > 0.0)
}

/// The strips on every wall, but those that are a foot or a trim themselves.
fn strips(c: &Carved, theme: &Theme, edge: Option<Along>, foot: Option<Along>, mesh: &mut Mesh) {
    let looks = Looks::of(theme);
    let sides = c.sides();
    for f in 0..c.faces.len() {
        let n = c.normal(f);
        if n[2].abs() > 0.5 || looks.strips.contains(&c.faces[f].material) {
            continue;
        }
        let t = unit([-n[1], n[0], 0.0]);
        let tris: Vec<[P3; 3]> = c.triangles(f).into_iter().map(|t| t.map(|v| c.corners[v])).collect();
        for e in c.faces[f].edges() {
            let Some(over) = level(c, f, e) else { continue };
            let next = sides.get(&[e[1], e[0]]).map_or([0.0; 3], |&g| c.normal(g));
            // the foot on a floor; the edge under a ceiling, or round the top of a ledge
            let strip = if over { foot.as_ref().filter(|_| next[2] > 0.5) } else { edge.as_ref().filter(|_| next[2].abs() > 0.5) };
            let Some(s) = strip else { continue };
            let (a, b) = (c.corners[e[0]], c.corners[e[1]]);
            // up the wall itself, should it lean
            let up = unit(cross3(n, t));
            let up = if up[2] < 0.0 { up.map(|x| -x) } else { up };
            let (lo, hi) = if over { (0.0, s.height) } else { (-s.height, 0.0) };
            let quad = [along(a, up, lo), along(b, up, lo), along(b, up, hi), along(a, up, hi)];
            for tri in &tris {
                let part = clip(&quad, tri, n);
                // how far along it is, and how far up from the strip's foot
                let d = sub(b, a);
                let len = dot3(d, t);
                let uv = |p: P3| {
                    let x = dot3(sub(p, a), t);
                    let z = a[2] + d[2] * if len.abs() > 1e-6 { x / len } else { 0.0 };
                    [dot3(p, t) / s.tile, ((p[2] - z) / up[2].max(0.1) - lo) / s.height]
                };
                for i in 2..part.len() {
                    let p = [part[0], part[i - 1], part[i]];
                    let p = if dot3(cross3(sub(p[1], p[0]), sub(p[2], p[0])), n) > 0.0 { p } else { [p[0], p[2], p[1]] };
                    mesh.tri("overlays", p, p.map(uv), &s.material, "");
                }
            }
        }
    }
}

/// What of `quad` is on `tri`, in the plane that looks along `n`.
fn clip(quad: &[P3], tri: &[P3; 3], n: P3) -> Vec<P3> {
    let mut poly = quad.to_vec();
    for k in 0..3 {
        let (a, b) = (tri[k], tri[(k + 1) % 3]);
        let side = |p: P3| dot3(cross3(sub(b, a), sub(p, a)), n);
        poly = cut(&poly, &side);
        if poly.len() < 3 {
            return vec![];
        }
    }
    poly
}

/// The part of a polygon where `side` isn't less than nothing.
fn cut(poly: &[P3], side: &dyn Fn(P3) -> f64) -> Vec<P3> {
    let mut out = vec![];
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (a, b) = (side(p), side(q));
        if a >= 0.0 {
            out.push(p);
        }
        if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
            // the same spot whichever way the edge is gone along
            let (p, q, a, b) = if p.map(|x| x.to_bits()) < q.map(|x| x.to_bits()) { (p, q, a, b) } else { (q, p, b, a) };
            out.push(along(p, sub(q, p), a / (a - b)));
        }
    }
    out
}

/// Where its floors end, by what's there.
fn starts(c: &Carved) -> Starts {
    let sides = c.sides();
    let mut out = Starts::default();
    for f in (0..c.faces.len()).filter(|&f| c.normal(f)[2] > 0.99) {
        for e in c.faces[f].edges() {
            let (a, b) = (c.corners[e[0]], c.corners[e[1]]);
            let d = unit(sub(b, a));
            let Some(&g) = sides.get(&[e[1], e[0]]) else { continue };
            let start = Start { a, b, n: [-d[1], d[0]] };
            // the next face goes up from here, or down
            if c.normal(g)[2] > 0.99 {
                continue;
            }
            if cross3(c.normal(g), d.map(|x| -x))[2] > 0.0 { out.walls.push(start) } else { out.drops.push(start) }
        }
    }
    for p in &c.water {
        let area: f64 = (0..p.ring.len()).map(|i| { let (a, b) = (p.ring[i], p.ring[(i + 1) % p.ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum();
        for i in 0..p.ring.len() {
            let (a, b) = (p.ring[i], p.ring[(i + 1) % p.ring.len()]);
            let l = crate::geom::dist(a, b).max(1e-9) * area.signum();
            out.water.push(Start { a: [a[0], a[1], p.z], b: [b[0], b[1], p.z], n: [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] });
        }
    }
    out
}

/// A floor, with the points it needs to show what grows on it.
fn floor(c: &Carved, f: usize, layers: &[Layer], mesh: &mut Mesh) {
    let face = &c.faces[f];
    let z = c.corners[face.ring[0]][2];
    let mut rings: Vec<Vec<P2>> = face.rings().map(|r| r.iter().map(|&v| [c.corners[v][0], c.corners[v][1]]).collect()).collect();
    let holes = rings.split_off(1);
    let outer = rings.remove(0);
    let all: Vec<&[P2]> = std::iter::once(outer.as_slice()).chain(holes.iter().map(|h| h.as_slice())).collect();
    let index = SegIndex::new(&all, 200.0);
    let usable = |p: P2| point_in_poly(p, &outer) && !holes.iter().any(|h| point_in_poly(p, h)) && index.dist_within(p, 12.0) > 10.0;
    let bb = outer.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]);
    let (mut extra, mut segs) = (vec![], vec![]);
    for run in layers.iter().filter(|l| l.on_ground()).flat_map(|l| l.points(bb, SPACING, &|_| z)) {
        let mut prev: Option<P2> = None;
        for p in run {
            let ok = usable(p);
            if ok {
                extra.push(p);
                segs.extend(prev.filter(|q| usable(lerp(*q, p, 0.5))).map(|q| [q, p]));
            }
            prev = ok.then_some(p);
        }
    }
    if extra.is_empty() {
        return c.build_face(f, mesh);
    }
    for t in triangulate_full(&outer, &holes, 0.0, &extra, &segs) {
        let p = t.map(|q| [q[0], q[1], z]);
        mesh.tri("ground", p, p.map(|p| face.uv(p)), &face.material, &face.surface);
    }
}

/// A wall, cut where what grows on it ends.
fn wall(c: &Carved, f: usize, layers: &[Layer], mesh: &mut Mesh) {
    let face = &c.faces[f];
    let z = |i: fn(f64, f64) -> f64| face.ring.iter().map(|&v| c.corners[v][2]).reduce(i).unwrap();
    let (lo, hi) = (z(f64::min), z(f64::max));
    // the water it stands in
    let n = c.normal(f);
    let m = c.middle(f);
    let wet = c.water.iter().filter(|p| p.z > lo && point_in_poly([m[0] + n[0] * 5.0, m[1] + n[1] * 5.0], &p.ring)).map(|p| p.z).reduce(f64::max);
    let Some(l) = layers.iter().find(|l| l.on_wall(wet.is_some())) else { return c.build_face(f, mesh) };
    let band = |p: P3| l.band([p[0], p[1]], wet.unwrap_or(lo), hi);
    // more than nothing where it grows
    let side = |p: P3| { let [all, none] = band(p); (none - p[2]) * (none - all).signum() };
    let per = face.lay.map(|l| 1.0 / (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(1e-9));
    let grown = l.over(&face.material, per);
    for t in c.triangles(f) {
        let p = t.map(|v| c.corners[v]);
        let parts = [(cut(&p, &side), &grown), (cut(&p, &|q| -side(q)), &face.material)];
        for (poly, mat) in parts {
            for i in 2..poly.len() {
                let q = [poly[0], poly[i - 1], poly[i]];
                mesh.tri("walls", q, q.map(|p| face.uv(p)), mat, &face.surface);
            }
        }
    }
    let Some(o) = mesh.objects.iter_mut().find(|o| o.name == "walls") else { return };
    o.blend.resize(o.verts.len(), 0.0);
    let grown = mesh.materials.iter().position(|m| *m == grown);
    for (t, _) in o.tris.iter().zip(&o.mat).filter(|(_, m)| Some(**m) == grown) {
        for &v in t {
            let q = o.verts[v];
            if dot3(sub(q, m), n).abs() < 0.5 {
                o.blend[v] = o.blend[v].max(l.up(band(q), q[2]));
            }
        }
    }
}
