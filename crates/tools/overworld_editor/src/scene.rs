//! The plan view: a camera looking straight down (x east, y north), and the built level drawn
//! from above, textured with its baked lighting or coloured by height. Triangles are drawn
//! lowest first, so a bridge covers the river under it.

use eframe::egui::{self, epaint, Color32, Pos2, Rect, TextureId};
use overworld::geom::{P2, dist_to_loop, point_in_poly};
use overworld::textures::{Library, TexInfo};
use overworld::{Level, Theme};

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub center: P2,
    /// Pixels per unit.
    pub scale: f64,
    pub rect: Rect,
}

impl View {
    pub fn to_screen(&self, p: P2) -> Pos2 {
        let c = self.rect.center();
        Pos2::new(c.x + ((p[0] - self.center[0]) * self.scale) as f32, c.y - ((p[1] - self.center[1]) * self.scale) as f32)
    }

    pub fn to_world(&self, s: Pos2) -> P2 {
        let c = self.rect.center();
        [self.center[0] + (s.x - c.x) as f64 / self.scale, self.center[1] - (s.y - c.y) as f64 / self.scale]
    }

    /// Zoom by `f` keeping the world point under `s` where it is.
    pub fn zoom_at(&mut self, s: Pos2, f: f64) {
        let before = self.to_world(s);
        self.scale = (self.scale * f).clamp(0.005, 20.0);
        let after = self.to_world(s);
        self.center[0] += before[0] - after[0];
        self.center[1] += before[1] - after[1];
    }

    /// Fit a box (x0, y0, x1, y1) in the view, with a margin.
    pub fn fit(&mut self, bb: [f64; 4]) {
        let (w, h) = ((bb[2] - bb[0]).max(1.0), (bb[3] - bb[1]).max(1.0));
        self.center = [0.5 * (bb[0] + bb[2]), 0.5 * (bb[1] + bb[3])];
        self.scale = ((self.rect.width() as f64 / w).min(self.rect.height() as f64 / h) * 0.9).clamp(0.005, 20.0);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shading {
    Textured,
    Height,
    Off,
}

struct Tri {
    p: [[f32; 3]; 3],
    uv: [[f32; 2]; 3],
    c: [[u8; 3]; 3],
    mat: u16,
    bb: [f32; 4],
}

pub struct Mat {
    pub role: String,
    /// The texture's name in the library (derived ones too: a wall's middle rows).
    pub name: String,
    pub info: TexInfo,
    /// A blend material's second texture (the ground with dirt over it), drawn by vertex weight.
    pub overlay: Option<String>,
}

/// The mean colour of a library texture (0-1).
fn mean_colour(lib: &Library, name: &str) -> Option<[f64; 3]> {
    let (_, _, px) = lib.rgba(name)?;
    let n = (px.len() / 4).max(1) as f64;
    let mut c = [0.0; 3];
    for q in px.chunks(4) {
        for k in 0..3 {
            c[k] += q[k] as f64 / 255.0;
        }
    }
    Some(c.map(|x| x / n))
}

pub struct Scene {
    tris: Vec<Tri>,
    pub mats: Vec<Mat>,
    zr: (f32, f32),
    /// Collision floors (up-facing), for heights under the cursor: triangles in grid cells.
    floors: Vec<Floor>,
    /// The walls and cliffs (drawn, vertical), for putting wall pieces on them in 3D.
    walls: Vec<[[f64; 3]; 3]>,
    cells: std::collections::HashMap<(i32, i32), Vec<u32>>,
    pub bounds: [f64; 4],
    pub triangles: usize,
    pub rim: (f64, f64),
}

struct Floor {
    p: [[f64; 3]; 3],
    room: u8,
    /// It's of the way through a wall to the next room (`overworld::doorways`).
    doorway: bool,
}

const CELL: f64 = 256.0;

impl Scene {
    /// Of the rooms `of` says (`Object::room`). With `band`, only what lies in it: one storey of
    /// several (`Level::storeys`).
    pub fn new(lvl: &Level, theme: &Theme, lib: Option<&Library>, band: Option<(f64, f64)>, of: &dyn Fn(u8) -> bool) -> Scene {
        let mats: Vec<Mat> = lvl
            .mesh
            .materials
            .iter()
            .map(|role| {
                let name = theme.texture_name(role);
                let info = lib.map(|l| l.get(&name)).unwrap_or_else(|| TexInfo::plain(&name));
                Mat { role: role.clone(), name, info, overlay: theme.overlay_texture(role) }
            })
            .collect();
        // seen from above, a blend shows its second texture as a tint of the first: their mean
        // colours' ratio, by each vertex's weight
        let tints: Vec<Option<[f64; 3]>> = mats
            .iter()
            .map(|m| {
                let (o, l) = (m.overlay.as_ref()?, lib?);
                let (a, b) = (mean_colour(l, &m.name)?, mean_colour(l, o)?);
                Some([0, 1, 2].map(|k| b[k] / a[k].max(1e-3)))
            })
            .collect();
        let (mut tris, mut floors, mut walls) = (vec![], vec![], vec![]);
        let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        let mut zr = (f32::INFINITY, f32::NEG_INFINITY);
        // the plan shows what's under ceilings and roofs (`ceilings.rs`): the floors you edit
        for o in lvl.mesh.objects.iter().filter(|o| o.name != "ceilings" && o.name != "roofs" && of(o.room)) {
            let doorway = o.name == "doorways";
            for (t, tri) in o.tris.iter().enumerate() {
                let p = tri.map(|v| o.verts[v]);
                if let Some((lo, hi)) = band {
                    let z = (p[0][2] + p[1][2] + p[2][2]) / 3.0;
                    if z <= lo + 0.5 || z >= hi + 0.5 {
                        continue;
                    }
                }
                let a = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
                let b = [p[2][0] - p[0][0], p[2][1] - p[0][1]];
                let up = a[0] * b[1] - a[1] * b[0];
                for q in &p {
                    bounds = [bounds[0].min(q[0]), bounds[1].min(q[1]), bounds[2].max(q[0]), bounds[3].max(q[1])];
                }
                if up.abs() < 1e-3 {
                    if !o.collision_only && (o.name == "walls" || o.name == "cliffs") {
                        walls.push(p);
                    }
                    continue; // vertical: nothing to see from above
                }
                // collision floors (props' too, though their collision isn't drawn)
                if o.surf[t] >= 0 && up > 0.0 {
                    floors.push(Floor { p, room: o.room, doorway });
                }
                if o.collision_only || doorway && up < 0.0 {
                    continue;
                }
                let mut c = tri.map(|v| o.colors.get(v).copied().unwrap_or([255, 255, 255]));
                if let (Some(Some(r)), false) = (tints.get(o.mat[t]), o.blend.is_empty()) {
                    for (k, &v) in tri.iter().enumerate() {
                        let w = o.blend[v];
                        c[k] = [0, 1, 2].map(|j| (c[k][j] as f64 * (1.0 + (r[j] - 1.0) * w)).round().clamp(0.0, 255.0) as u8);
                    }
                }
                let pf = p.map(|q| [q[0] as f32, q[1] as f32, q[2] as f32]);
                if o.name == "ground" {
                    for q in &pf {
                        zr = (zr.0.min(q[2]), zr.1.max(q[2]));
                    }
                }
                let bb = [
                    pf.iter().map(|q| q[0]).fold(f32::INFINITY, f32::min),
                    pf.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min),
                    pf.iter().map(|q| q[0]).fold(f32::NEG_INFINITY, f32::max),
                    pf.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max),
                ];
                tris.push(Tri { p: pf, uv: o.uvs[t].map(|u| mats[o.mat[t]].info.uv(u).map(|x| x as f32)), c, mat: o.mat[t] as u16, bb });
            }
        }
        // lowest first; on ties keep the builder's order
        tris.sort_by(|a, b| {
            let z = |t: &Tri| t.p.iter().map(|q| q[2]).sum::<f32>();
            z(a).total_cmp(&z(b))
        });
        // heights are coloured over the floors' range (the bank and rim above it are the top colour)
        if !zr.0.is_finite() || zr.1 - zr.0 < 1.0 {
            let b = if zr.0.is_finite() { zr.0 } else { 0.0 };
            zr = (b, b + 100.0);
        }
        let mut s = Scene { tris, mats, zr, floors: vec![], walls, cells: Default::default(), bounds, triangles: lvl.mesh.triangles(), rim: lvl.rim };
        for f in floors {
            s.add_floor(f);
        }
        s
    }

    /// A scene of the game's, or a level read back: its collision, seen from above by its heights
    /// (there's no texture), its ponds over it.
    pub fn of_collision(col: &eng_collision::collision::CollisionHeader) -> Scene {
        let mats = ["ground", "water"].map(|role| Mat { role: role.into(), name: String::new(), info: TexInfo::plain(role), overlay: None }).into();
        let mut s = Scene { tris: vec![], mats, zr: (f32::INFINITY, f32::NEG_INFINITY), floors: vec![], walls: vec![], cells: Default::default(), bounds: [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], triangles: col.polys.len(), rim: (0.0, 0.0) };
        // the game's x east, y up, z south
        let at = |v: glam::Vec3| [v.x as f64, -v.z as f64, v.y as f64];
        for poly in &col.polys {
            let up = poly.normal[1] as f32 / 32767.0;
            let p = col.triangle(poly).map(at);
            for q in &p {
                s.bounds = [s.bounds[0].min(q[0]), s.bounds[1].min(q[1]), s.bounds[2].max(q[0]), s.bounds[3].max(q[1])];
            }
            // `COLPOLY_IS_FLOOR`'s and the walls' slopes
            if up > 0.5 {
                s.add_floor(Floor { p, room: 0, doorway: false });
                for q in &p {
                    s.zr = (s.zr.0.min(q[2] as f32), s.zr.1.max(q[2] as f32));
                }
                let shade = [(200.0 * up) as u8; 3];
                s.add_tri(p, shade, 0);
            } else if up > -0.8 {
                s.walls.push(p);
            }
        }
        for w in &col.water_boxes {
            let (x, z, y) = (w.x_min as f64, w.z_min as f64, w.y_surface as f64);
            let c = [[x, -z, y], [x + w.x_length as f64, -z, y], [x + w.x_length as f64, -z - w.z_length as f64, y], [x, -z - w.z_length as f64, y]];
            s.add_tri([c[0], c[3], c[2]], [160; 3], 1);
            s.add_tri([c[0], c[2], c[1]], [160; 3], 1);
        }
        if s.zr.1 - s.zr.0 < 1.0 || !s.zr.0.is_finite() {
            let b = if s.zr.0.is_finite() { s.zr.0 } else { 0.0 };
            s.zr = (b, b + 100.0);
        }
        if !s.bounds[0].is_finite() {
            s.bounds = [-500.0, -500.0, 500.0, 500.0];
        }
        let z = |t: &Tri| t.p.iter().map(|q| q[2]).sum::<f32>();
        s.tris.sort_by(|a, b| z(a).total_cmp(&z(b)));
        s
    }

    /// Colours the heights as if there were more over the highest: `by` as much again.
    pub fn widen_heights(&mut self, by: f32) {
        self.zr.1 += (self.zr.1 - self.zr.0) * by;
    }

    fn add_tri(&mut self, p: [[f64; 3]; 3], shade: [u8; 3], mat: u16) {
        let p = p.map(|q| q.map(|v| v as f32));
        let (low, high) = (|k: usize| p.iter().map(|q| q[k]).fold(f32::INFINITY, f32::min), |k: usize| p.iter().map(|q| q[k]).fold(f32::NEG_INFINITY, f32::max));
        self.tris.push(Tri { p, uv: [[0.0; 2]; 3], c: [shade; 3], mat, bb: [low(0), low(1), high(0), high(1)] });
    }

    fn add_floor(&mut self, f: Floor) {
        let i = self.floors.len() as u32;
        let p = f.p;
        self.floors.push(f);
        let (low, high) = (|k: usize| p.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min), |k: usize| p.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max));
        for cx in (low(0) / CELL).floor() as i32..=(high(0) / CELL).floor() as i32 {
            for cy in (low(1) / CELL).floor() as i32..=(high(1) / CELL).floor() as i32 {
                self.cells.entry((cx, cy)).or_default().push(i);
            }
        }
    }

    /// The highest collision floor at p.
    pub fn floor_z(&self, p: P2) -> Option<f64> {
        self.floors_at(p).into_iter().map(|f| f.0).reduce(f64::max)
    }

    /// The collision floor at p nearest the height `z`: the one something there stands on, with floors
    /// over and under it.
    pub fn floor_near(&self, p: P2, z: f64) -> Option<f64> {
        self.floors_at(p).into_iter().map(|f| f.0).min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }

    /// The same, of the room `room`'s own floors: not of the ways out through its walls.
    pub fn room_floor(&self, p: P2, z: f64, room: u8) -> Option<f64> {
        let own = self.floors_at(p).into_iter().filter(|f| f.1.room == room && !f.1.doorway);
        own.map(|f| f.0).min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }

    /// The rooms with a floor under p from the height `z`, from the highest down.
    pub fn rooms_under(&self, p: P2, z: f64) -> Vec<u8> {
        // From a little higher: what stands on a floor may be a hair under it.
        let mut under: Vec<_> = self.floors_at(p).into_iter().filter(|f| f.0 <= z + 10.0).map(|f| (f.0, f.1.room)).collect();
        under.sort_by(|a, b| b.0.total_cmp(&a.0));
        under.dedup_by_key(|f| f.1);
        under.into_iter().map(|f| f.1).collect()
    }

    /// The room whose floor is nearest to p at the height `z`.
    pub fn room_near(&self, p: P2, z: f64) -> Option<u8> {
        let far = |f: &Floor| {
            let [a, b, c] = f.p.map(|q| [q[0], q[1]]);
            let flat = if point_in_poly(p, &[a, b, c]) { 0.0 } else { dist_to_loop(p, &[a, b, c]) };
            flat.hypot(z - (f.p[0][2] + f.p[1][2] + f.p[2][2]) / 3.0)
        };
        self.floors.iter().map(|f| (far(f), f.room)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1)
    }

    /// Every collision floor at p, with its height there.
    fn floors_at(&self, p: P2) -> Vec<(f64, &Floor)> {
        let key = ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32);
        let mut out = vec![];
        for &i in self.cells.get(&key).into_iter().flatten() {
            let f = &self.floors[i as usize];
            let [a, b, c] = f.p;
            let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if d.abs() < 1e-9 {
                continue;
            }
            let l1 = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / d;
            let l2 = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 >= -1e-6 && l2 >= -1e-6 && l3 >= -1e-6 {
                out.push((l1 * a[2] + l2 * b[2] + l3 * c[2], f));
            }
        }
        out
    }

    /// The nearest collision floor a ray from `o` along `d` hits: (distance along d, point).
    pub fn raycast(&self, o: [f64; 3], d: [f64; 3]) -> Option<(f64, [f64; 3])> {
        let best = self.floors.iter().filter_map(|f| ray_tri(o, d, &f.p)).fold(None, |b: Option<f64>, t| Some(b.map_or(t, |b| b.min(t))));
        best.map(|t| (t, [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t]))
    }

    /// The nearest wall or cliff a ray hits: (distance along d, point, the wall's normal seen from
    /// above, turned to face the ray's origin).
    pub fn raycast_wall(&self, o: [f64; 3], d: [f64; 3]) -> Option<(f64, [f64; 3], P2)> {
        let mut best: Option<(f64, usize)> = None;
        for (i, tri) in self.walls.iter().enumerate() {
            if let Some(t) = ray_tri(o, d, tri) {
                if best.is_none_or(|b| t < b.0) {
                    best = Some((t, i));
                }
            }
        }
        let (t, i) = best?;
        let [a, b, c] = self.walls[i];
        let n = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])];
        let l = n[0].hypot(n[1]).max(1e-9);
        let mut n = [n[0] / l, n[1] / l];
        if n[0] * d[0] + n[1] * d[1] > 0.0 {
            n = [-n[0], -n[1]];
        }
        Some((t, [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t], n))
    }

    /// Draws the level. `tex(mat)` gives a material's texture, if it's loaded.
    pub fn paint(&self, painter: &egui::Painter, view: &View, shading: Shading, tex: &dyn Fn(usize) -> Option<TextureId>) {
        if shading == Shading::Off {
            return;
        }
        let w0 = view.to_world(view.rect.left_bottom());
        let w1 = view.to_world(view.rect.right_top());
        let mut batch: Option<(TextureId, epaint::Mesh)> = None;
        let flush = |b: &mut Option<(TextureId, epaint::Mesh)>| {
            if let Some((_, m)) = b.take() {
                painter.add(egui::Shape::mesh(m));
            }
        };
        let (z0, z1) = self.zr;
        for t in &self.tris {
            if (t.bb[2] as f64) < w0[0] || (t.bb[0] as f64) > w1[0] || (t.bb[3] as f64) < w0[1] || (t.bb[1] as f64) > w1[1] {
                continue;
            }
            let m = &self.mats[t.mat as usize];
            let tid = if shading == Shading::Textured { tex(t.mat as usize) } else { None };
            let id = tid.unwrap_or_default();
            if batch.as_ref().is_none_or(|b| b.0 != id || b.1.vertices.len() > 60_000) {
                flush(&mut batch);
                batch = Some((id, epaint::Mesh::with_texture(id)));
            }
            let mesh = &mut batch.as_mut().unwrap().1;
            let alpha = if m.info.alpha == "blend" { (m.info.opacity * 255.0) as u8 } else { 255 };
            let base = mesh.vertices.len() as u32;
            for k in 0..3 {
                let p = t.p[k];
                let c = t.c[k];
                let h = ((p[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
                let color = match (shading, tid) {
                    (Shading::Textured, Some(_)) => {
                        // from above, every floor is the same grass: higher ground is drawn lighter
                        let f = 0.6 + 0.65 * h;
                        let s = |x: u8| (x as f32 * f).min(255.0) as u8;
                        Color32::from_rgba_unmultiplied(s(c[0]), s(c[1]), s(c[2]), alpha)
                    }
                    _ => {
                        let shade = (c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11) / 160.0;
                        let col = if m.role.contains("water") { [70.0, 120.0, 190.0] } else { height_colour(h) };
                        let s = shade.clamp(0.4, 1.4);
                        Color32::from_rgba_unmultiplied(
                            (col[0] * s).min(255.0) as u8,
                            (col[1] * s).min(255.0) as u8,
                            (col[2] * s).min(255.0) as u8,
                            alpha,
                        )
                    }
                };
                let uv = if tid.is_some() { Pos2::new(t.uv[k][0], 1.0 - t.uv[k][1]) } else { epaint::WHITE_UV };
                mesh.vertices.push(epaint::Vertex { pos: view.to_screen([p[0] as f64, p[1] as f64]), uv, color });
            }
            mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
        }
        flush(&mut batch);
    }
}

/// Where a ray from `o` along `d` meets triangle `tri` (Moller-Trumbore): its distance along d.
fn ray_tri(o: [f64; 3], d: [f64; 3], tri: &[[f64; 3]; 3]) -> Option<f64> {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let [a, b, c] = *tri;
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let t0 = sub(o, a);
    let u = dot(t0, p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(t0, e1);
    let v = dot(d, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, q) / det;
    (t > 0.0).then_some(t)
}

/// Low ground dark green, through grass and sand, to pale rock at the top.
fn height_colour(h: f32) -> [f32; 3] {
    const STOPS: [(f32, [f32; 3]); 5] = [
        (0.0, [38.0, 70.0, 48.0]),
        (0.3, [76.0, 120.0, 62.0]),
        (0.55, [150.0, 160.0, 90.0]),
        (0.8, [176.0, 150.0, 112.0]),
        (1.0, [222.0, 214.0, 200.0]),
    ];
    let h = h.clamp(0.0, 1.0);
    for w in STOPS.windows(2) {
        if h <= w[1].0 {
            let t = (h - w[0].0) / (w[1].0 - w[0].0);
            return [0, 1, 2].map(|i| w[0].1[i] + (w[1].1[i] - w[0].1[i]) * t);
        }
    }
    STOPS[4].1
}

/// A material's texture options: linear, wrapped as the texture library says.
pub fn texture_options(info: &TexInfo) -> egui::TextureOptions {
    let wrap = match (info.wrap_u.as_str(), info.wrap_v.as_str()) {
        ("clamp", _) | (_, "clamp") => egui::TextureWrapMode::ClampToEdge,
        ("mirror", _) | (_, "mirror") => egui::TextureWrapMode::MirroredRepeat,
        _ => egui::TextureWrapMode::Repeat,
    };
    egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: wrap, mipmap_mode: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ray across the level at knee height hits a wall (a region's or the edge's), and the
    /// wall's normal comes back facing where the ray came from; a ray straight down hits no wall.
    #[test]
    fn rays_hit_walls_facing_back() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../overworld/examples/sketch/sketch_plateau.json");
        let doc: overworld::Doc = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let theme = Theme::kokiri();
        let lvl = overworld::build(&doc, &theme).unwrap();
        let s = Scene::new(&lvl, &theme, None, None, &|_| true);
        let pts: Vec<P2> = doc.outline.nodes.iter().map(|n| [n[0], n[1]]).collect();
        let c = [pts.iter().map(|q| q[0]).sum::<f64>() / pts.len() as f64, pts.iter().map(|q| q[1]).sum::<f64>() / pts.len() as f64];
        for a in 0..8 {
            let a = a as f64 / 8.0 * std::f64::consts::TAU;
            let d = [a.cos(), a.sin(), 0.0];
            let (t, q, n) = s.raycast_wall([c[0], c[1], doc.outline.z + 50.0], d).expect("a wall all round");
            assert!(t > 0.0 && (q[2] - doc.outline.z - 50.0).abs() < 1e-6);
            assert!(n[0] * d[0] + n[1] * d[1] < 0.0 && (n[0].hypot(n[1]) - 1.0).abs() < 1e-9);
        }
        assert!(s.raycast_wall([c[0], c[1], 5000.0], [0.0, 0.0, -1.0]).is_none());
    }
}
