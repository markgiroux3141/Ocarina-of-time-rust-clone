//! A world's own models (docs/engine/MODELS.md): a file in its `models` folder that puts together simple solids,
//! a box, an outline turned round, a chain that hangs. Each is two things: a mesh with its collision for things that
//! scripts move (`own/<name>`), and a kit piece that stands in places as any other does (`own:<name>`).
//!
//! `models/<name>.json` is the source, in the builder's axes (x east, y north, z up), its origin where it's put.
//! What's made of it, `models/<name>/`, is as a place's model: `level.json` and `textures/`.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::geom::P3;
use crate::own::{self, OWN, Set};
use crate::pieces::{Kit, Piece, PieceMaterial, Scale, hull};
use crate::textures::Library;
use crate::theme::Light;
use crate::{Doc, Level, Theme, mesh::Mesh};

/// The folder in a world's.
pub const FOLDER: &str = "models";

/// The light it's painted with, once: from above and a little from the south-west, as the original's
/// dungeons paint theirs.
const AMBIENT: f64 = 0.7;
const LIGHTS: [([f64; 3], f64); 2] = [([-0.25, -0.45, 0.85], 0.32), ([0.6, 0.3, 0.1], 0.12)];

/// How far across one repeat is, where nothing says.
const ACROSS: f64 = 100.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Model {
    pub about: String,
    /// The theme whose styles its materials are, when they don't say.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub theme: String,
    /// How much darker its foot is than its top, 0 to 1: the floor's shadow on it.
    #[serde(skip_serializing_if = "is_zero")]
    pub grounded: f64,
    pub parts: Vec<Part>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// One solid: `box`, `round` or `cross`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Part {
    /// How wide, deep and high a box is. It stands on `at`.
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    pub cuboid: Option<[f64; 3]>,
    /// An outline turned round `at`: [how far out, how high], from one end to the other. Going up
    /// it's seen from outside, going down from inside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<Vec<[f64; 2]>>,
    pub sides: u32,
    /// Two flat pictures across each other, seen from both sides: how wide and how high. A chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross: Option<[f64; 2]>,
    pub at: P3,
    /// Degrees about its x, then its y, then its z, at `at`.
    pub turn: P3,
    /// So many of it, spread evenly round the model's middle.
    pub around: u32,
    /// A wall or a floor style's name, a texture of the world's own (`own:bronze`), or one of the library's.
    pub material: String,
    /// How often its picture goes over a face, across and up, whatever the face's size: `[1, 1]` for one
    /// painted for it, `[2, 1]` for half of one that's mirrored. 0 is as often as keeps its shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<[f64; 2]>,
    /// What's different about one face: `front` (north), `back`, `left`, `right`, `top`, `bottom`, `sides` (all
    /// round) and `ends` (left and right).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub faces: BTreeMap<String, Look>,
    /// How far across one repeat of it is, if not as the style says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across: Option<f64>,
    /// A colour over it: `#rrggbb`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Whether Link bumps into it, and what it is to walk on: a surface's name.
    pub solid: bool,
    pub surface: String,
}

/// What one face of a part has instead of the part's own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub material: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
}

/// The faces there are, and which names mean each: the nearest first.
const FACES: [(&str, &[&str]); 7] = [
    ("front", &["front", "sides"]),
    ("back", &["back", "sides"]),
    ("left", &["left", "ends", "sides"]),
    ("right", &["right", "ends", "sides"]),
    ("top", &["top"]),
    ("bottom", &["bottom"]),
    ("side", &["sides"]),
];

impl Default for Part {
    fn default() -> Part {
        Part { cuboid: None, round: None, sides: 12, cross: None, at: [0.0; 3], turn: [0.0; 3], around: 1, material: String::new(), fit: None, faces: BTreeMap::new(), across: None, color: String::new(), solid: true, surface: "stone".into() }
    }
}

/// A face as it's made: corners counter-clockwise from outside, how it's lit at each, and where they are on it.
struct Face {
    p: Vec<P3>,
    n: Vec<P3>,
    /// In units, across and up, from where a repeat begins; and as parts of the whole face.
    uv: Vec<[f64; 2]>,
    of: Vec<[f64; 2]>,
    /// How large the whole face is, and its name.
    size: [f64; 2],
    side: &'static str,
}

impl Face {
    /// Where its corners are on a picture that repeats every `unit`, or goes over it `fit` times.
    fn on(&self, unit: [f64; 2], fit: Option<[f64; 2]>) -> Vec<[f64; 2]> {
        let Some(fit) = fit else { return self.uv.iter().map(|q| [q[0] / unit[0], q[1] / unit[1]]).collect() };
        let mut times = fit;
        for k in 0..2 {
            if fit[k] == 0.0 {
                // as large as the other way has it
                let other = if fit[1 - k] == 0.0 { 1.0 } else { self.size[1 - k] / fit[1 - k] / unit[1 - k] };
                times[k] = (self.size[k] / (unit[k] * other)).round().max(1.0);
            }
        }
        self.of.iter().map(|q| [q[0] * times[0], q[1] * times[1]]).collect()
    }
}

impl Part {
    /// What the face called `side` is made of.
    fn look(&self, side: &str) -> Look {
        let names = FACES.iter().find(|f| f.0 == side).map_or(&[][..], |f| f.1);
        let its = names.iter().find_map(|n| self.faces.get(*n)).cloned().unwrap_or_default();
        let whole = its.material.is_empty();
        Look {
            material: if whole { self.material.clone() } else { its.material },
            fit: its.fit.or(self.fit),
            across: its.across.or(self.across.filter(|_| whole)),
            color: if its.color.is_empty() { self.color.clone() } else { its.color },
        }
    }

    /// Its faces before it's turned and put anywhere.
    fn faces(&self) -> Result<Vec<Face>, String> {
        let of = [self.cuboid.is_some(), self.round.is_some(), self.cross.is_some()].iter().filter(|x| **x).count();
        if of != 1 {
            return Err("it wants one of box, round and cross".into());
        }
        let mut out = vec![];
        if let Some(s) = self.cuboid {
            if s.iter().any(|c| *c <= 0.0) {
                return Err(format!("a box can't be {} by {} by {}", s[0], s[1], s[2]));
            }
            let (x, y, z) = (s[0] / 2.0, s[1] / 2.0, s[2]);
            // which way it looks, and which way is along it
            for (side, n, along) in [("front", [0.0, 1.0], [-1.0, 0.0]), ("back", [0.0, -1.0], [1.0, 0.0]), ("right", [1.0, 0.0], [0.0, 1.0]), ("left", [-1.0, 0.0], [0.0, -1.0])] {
                let at = |a: f64, h: f64| [(n[0] + a * along[0]) * x, (n[1] + a * along[1]) * y, h];
                let half = (along[0] * x).abs() + (along[1] * y).abs();
                let c = [(-1.0, 0.0), (1.0, 0.0), (1.0, z), (-1.0, z)];
                out.push(Face { p: c.map(|(a, h)| at(a, h)).to_vec(), n: vec![[n[0], n[1], 0.0]; 4], uv: c.map(|(a, h)| [a * half, h]).to_vec(), of: c.map(|(a, h)| [(a + 1.0) / 2.0, h / z]).to_vec(), size: [2.0 * half, z], side });
            }
            let c = [[-x, -y], [x, -y], [x, y], [-x, y]];
            let part = |q: [f64; 2]| [(q[0] / x + 1.0) / 2.0, (q[1] / y + 1.0) / 2.0];
            out.push(Face { p: c.map(|q| [q[0], q[1], z]).to_vec(), n: vec![[0.0, 0.0, 1.0]; 4], uv: c.to_vec(), of: c.map(part).to_vec(), size: [2.0 * x, 2.0 * y], side: "top" });
            let c = [c[3], c[2], c[1], c[0]];
            out.push(Face { p: c.map(|q| [q[0], q[1], 0.0]).to_vec(), n: vec![[0.0, 0.0, -1.0]; 4], uv: c.to_vec(), of: c.map(part).to_vec(), size: [2.0 * x, 2.0 * y], side: "bottom" });
        }
        if let Some(o) = &self.round {
            if o.len() < 2 || o.iter().any(|q| q[0] < 0.0) {
                return Err("an outline wants two points or more, none of them nearer than its middle".into());
            }
            if !(3..=48).contains(&self.sides) {
                return Err(format!("it can't have {} sides: 3 to 48", self.sides));
            }
            let n = self.sides as usize;
            // (a side of an even number faces north)
            let dir = |k: f64| (std::f64::consts::TAU * (k - 0.5) / n as f64 + std::f64::consts::FRAC_PI_2).sin_cos();
            let widest = o.iter().map(|q| q[0]).fold(0.0, f64::max);
            let round_it = std::f64::consts::TAU * widest;
            // how much of the outline is its side, and how far up that each point of it is
            let whole: f64 = o.windows(2).map(|w| (w[1][0] - w[0][0], w[1][1] - w[0][1])).filter(|(r, z)| r.abs() <= 0.7 * r.hypot(*z)).map(|(r, z)| r.hypot(z)).sum();
            let mut up = 0.0;
            let mut along = 0.0;
            for w in o.windows(2) {
                let ([r0, z0], [r1, z1]) = (w[0], w[1]);
                let (dr, dz) = (r1 - r0, z1 - z0);
                let l = dr.hypot(dz);
                if l < 1e-6 {
                    continue;
                }
                // out of it: to the right of the way the outline goes
                let (out_r, out_z) = (dz / l, -dr / l);
                let lies = out_z.abs() > 0.7;
                for k in 0..n {
                    let at = |k: f64, r: f64, z: f64| { let (s, c) = dir(k); [r * c, r * s, z] };
                    let (a, b) = (k as f64, k as f64 + 1.0);
                    // few sides are meant to be seen
                    let lit = |k: f64| { let (s, c) = dir(if n > 8 { k } else { a + 0.5 }); [out_r * c, out_r * s, out_z] };
                    let c = [(a, r0, z0, 0.0), (b, r0, z0, 0.0), (b, r1, z1, l), (a, r1, z1, l)];
                    let side = match lies { true if out_z > 0.0 => "top", true => "bottom", _ => "side" };
                    let size = if lies { [2.0 * widest; 2] } else { [round_it, whole] };
                    let mut f = Face { p: vec![], n: vec![], uv: vec![], of: vec![], size, side };
                    for (i, (k, r, z, v)) in c.into_iter().enumerate() {
                        // a point in the middle is one corner
                        if r < 1e-6 && (i == 1 || i == 3) {
                            continue;
                        }
                        let q = at(k, r, z);
                        f.p.push(q);
                        f.n.push(lit(k));
                        f.uv.push(if lies { [q[0], q[1]] } else { [k / n as f64 * round_it, along + v] });
                        f.of.push(if lies { [q[0] / widest / 2.0 + 0.5, q[1] / widest / 2.0 + 0.5] } else { [k / n as f64, (up + v) / whole.max(1e-9)] });
                    }
                    out.push(f);
                }
                along += l;
                if !lies {
                    up += l;
                }
            }
        }
        if let Some([w, h]) = self.cross {
            if w <= 0.0 || h <= 0.0 {
                return Err(format!("a cross can't be {w} by {h}"));
            }
            for d in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
                let c = [(-0.5, 0.0), (0.5, 0.0), (0.5, h), (-0.5, h)];
                // from its top, so that what hangs from something hangs whole
                let uv = c.map(|(a, z)| [a * w, z - h]);
                out.push(Face { p: c.map(|(a, z)| [a * w * d[0], a * w * d[1], z]).to_vec(), n: vec![[0.0, 0.0, 1.0]; 4], uv: uv.to_vec(), of: c.map(|(a, z)| [a + 0.5, z / h]).to_vec(), size: [w, h], side: "side" });
            }
        }
        Ok(out)
    }
}

/// A material's texture, by the library's name, and how far one repeat of it goes across and up.
fn material(theme: &Theme, name: &str) -> (String, [f64; 2]) {
    if let Some(w) = theme.wall_styles.get(name) {
        return (theme.texture_name(&w.material), [w.tile_u, w.band.unwrap_or(w.tile_u)]);
    }
    if let Some(f) = theme.floors.get(name) {
        return (theme.texture_name(&f.material), [f.tile; 2]);
    }
    if let Some(s) = theme.edge(name) {
        return (theme.texture_name(name), [s.tile, s.height]);
    }
    (theme.texture_name(name), [ACROSS; 2])
}

fn turned(p: P3, turn: P3) -> P3 {
    let mut p = p;
    for (k, d) in turn.iter().enumerate().filter(|(_, d)| **d != 0.0) {
        let (s, c) = d.to_radians().sin_cos();
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        (p[i], p[j]) = (p[i] * c - p[j] * s, p[i] * s + p[j] * c);
    }
    p
}

fn shade(n: P3) -> f64 {
    let along = |d: [f64; 3]| {
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        ((n[0] * d[0] + n[1] * d[1] + n[2] * d[2]) / l).max(0.0)
    };
    (AMBIENT + LIGHTS.iter().map(|(d, k)| along(*d) * k).sum::<f64>()).min(1.0)
}

impl Model {
    /// As a kit piece called `own:<name>`.
    pub fn piece(&self, name: &str, theme: &Theme) -> Result<Piece, String> {
        let mut out = Piece { name: format!("{OWN}:{name}"), label: name.replace('_', " "), kind: "structure".into(), region: OWN.into(), about: self.about.clone(), ..Default::default() };
        out.scale = Scale { min: [0.1; 3], max: [10.0; 3], uniform: true };
        let round = |p: P3| p.map(|c| (c * 1000.0).round() as i64);
        let mut corners: HashMap<([i64; 3], [i64; 3], [i64; 3]), u32> = HashMap::new();
        let mut feet: HashMap<[i64; 3], u32> = HashMap::new();
        for (i, part) in self.parts.iter().enumerate() {
            let wrong = |e: String| format!("part {}: {e}", i + 1);
            if let Some(f) = part.faces.keys().find(|k| !FACES.iter().any(|f| f.1.contains(&k.as_str()))) {
                return Err(wrong(format!("there's no face \"{f}\": front, back, left, right, top, bottom, sides, ends")));
            }
            let mut looks: BTreeMap<&str, (usize, [f64; 2], Option<[f64; 2]>)> = BTreeMap::new();
            let s = out.surfaces.iter().position(|x| *x == part.surface).unwrap_or_else(|| { out.surfaces.push(part.surface.clone()); out.surfaces.len() - 1 });
            let mut faces = part.faces().map_err(wrong)?;
            let round_it = part.round.is_some();
            for f in &mut faces {
                if !looks.contains_key(f.side) {
                    let l = part.look(f.side);
                    if l.material.is_empty() {
                        return Err(wrong("it wants a material".into()));
                    }
                    let (texture, mut unit) = material(theme, &l.material);
                    if let Some(a) = l.across {
                        if a <= 0.0 {
                            return Err(wrong(format!("it can't be {a} across")));
                        }
                        unit = [a, unit[1] * a / unit[0]];
                    }
                    if l.fit.is_some_and(|f| f.iter().any(|t| *t < 0.0)) {
                        return Err(wrong("it can't fit less than 0 times".into()));
                    }
                    // round a thing it goes a whole number of times, and a chain is as wide as it's drawn
                    match f.side {
                        "side" if round_it => unit[0] = f.size[0] / (f.size[0] / unit[0]).round().max(1.0),
                        "side" => unit[0] = f.size[0],
                        _ => {}
                    }
                    let tint = match l.color.as_str() {
                        "" => [1.0; 3],
                        c => own::colour(c).ok_or_else(|| wrong(format!("\"{c}\" isn't a colour: #rrggbb")))?.map(|c| c as f64 / 255.0),
                    };
                    let m = PieceMaterial { texture, tint, vertex_colors: true };
                    let m = out.materials.iter().position(|x| *x == m).unwrap_or_else(|| { out.materials.push(m); out.materials.len() - 1 });
                    looks.insert(f.side, (m, unit, l.fit));
                }
                let (_, unit, fit) = looks[f.side];
                f.uv = f.on(unit, fit);
                if part.cross.is_some() && fit.is_none() {
                    f.uv.iter_mut().for_each(|q| q[0] += 0.5);
                }
            }
            for k in 0..part.around.max(1) {
                let round_about = [0.0, 0.0, 360.0 * k as f64 / part.around.max(1) as f64];
                for f in &faces {
                    let m = looks[f.side].0;
                    let p: Vec<P3> = f.p.iter().map(|&q| { let q = turned(q, part.turn); turned([0, 1, 2].map(|k| q[k] + part.at[k]), round_about) }).collect();
                    let n: Vec<P3> = f.n.iter().map(|&q| turned(turned(q, part.turn), round_about)).collect();
                    let ids: Vec<u32> = p.iter().zip(&n).map(|(&p, &n)| {
                        let c = [shade(n); 3];
                        *corners.entry((round(p), round(n), round(c))).or_insert_with(|| {
                            out.verts.push(p);
                            out.normals.push(n);
                            out.colors.push(c);
                            out.verts.len() as u32 - 1
                        })
                    }).collect();
                    for t in 1..p.len() - 1 {
                        out.tris.push([ids[0], ids[t], ids[t + 1]]);
                        out.uvs.push([f.uv[0], f.uv[t], f.uv[t + 1]]);
                        out.mat.push(m as u32);
                    }
                    if !part.solid || part.cross.is_some() {
                        continue;
                    }
                    let ids: Vec<u32> = p.iter().map(|&p| *feet.entry(round(p)).or_insert_with(|| { out.col_verts.push(p); out.col_verts.len() as u32 - 1 })).collect();
                    for t in 1..p.len() - 1 {
                        out.col_tris.push([ids[0], ids[t], ids[t + 1]]);
                        out.col_surf.push(s as u32);
                    }
                }
            }
        }
        if out.tris.is_empty() {
            return Err("it has no parts".into());
        }
        if self.grounded != 0.0 {
            let (low, high) = out.verts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v[2]), b.max(v[2])));
            for (v, c) in out.verts.iter().zip(&mut out.colors) {
                // most of it is near the floor
                let up = ((v[2] - low) / (high - low).clamp(1.0, 80.0)).min(1.0);
                *c = c.map(|c| c * (1.0 - self.grounded.clamp(0.0, 1.0) * (1.0 - up)));
            }
        }
        let ends = |f: fn(f64, f64) -> f64, from: f64| [0, 1, 2].map(|k| out.verts.iter().map(|v| v[k]).fold(from, f));
        out.bounds = [ends(f64::min, f64::INFINITY), ends(f64::max, f64::NEG_INFINITY)];
        out.footprint = hull(out.verts.iter().map(|v| [v[0], v[1]]).collect());
        Ok(out)
    }
}

/// All of a world's own models, as their files say.
#[derive(Debug, Clone, Default)]
pub struct Models {
    pub all: BTreeMap<String, Model>,
    pub problems: Vec<String>,
}

/// Where the file of the model `name` is.
pub fn source(world: &Path, name: &str) -> PathBuf {
    world.join(FOLDER).join(format!("{name}.json"))
}

impl Models {
    /// What's in a world's folder. A file that can't be read is left out, and said.
    pub fn read(world: &Path) -> Models {
        let mut out = Models::default();
        let mut files: Vec<PathBuf> = std::fs::read_dir(world.join(FOLDER)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json")).collect();
        files.sort();
        for f in files {
            let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let one = || {
                if !own::good_name(&name) {
                    return Err("only small letters, digits and _ can be in its name".to_string());
                }
                serde_json::from_str(&std::fs::read_to_string(&f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
            };
            match one() {
                Ok(m) => drop(out.all.insert(name, m)),
                Err(e) => out.problems.push(format!("{FOLDER}/{name}: {e}")),
            }
        }
        out
    }

    /// As pieces, by name; and what's wrong with those that can't be made.
    pub fn pieces(&self, own: &Set) -> (Vec<Piece>, Vec<String>) {
        let (mut out, mut problems) = (vec![], self.problems.clone());
        for (name, m) in &self.all {
            match theme(m, own).and_then(|t| m.piece(name, &t)) {
                Ok(p) => out.push(p),
                Err(e) => problems.push(format!("{FOLDER}/{name}: {e}")),
            }
        }
        (out, problems)
    }

    /// `kit`, and these with it.
    pub fn with(&self, kit: Option<&Arc<Kit>>, own: &Set) -> Option<Arc<Kit>> {
        let mine = self.pieces(own).0;
        if mine.is_empty() && kit.is_none_or(|k| k.pieces.iter().all(|p| p.region != OWN)) {
            return kit.cloned();
        }
        let mut k = kit.map(|k| (**k).clone()).unwrap_or_default();
        k.pieces.retain(|p| p.region != OWN);
        k.pieces.extend(mine);
        Some(Arc::new(k))
    }
}

fn doc(m: &Model) -> Doc {
    let mut d: Doc = serde_json::from_value(serde_json::json!({ "outline": { "nodes": [] } })).expect("a document with nothing in it");
    if !m.theme.is_empty() {
        d.settings.theme = m.theme.clone();
    }
    d
}

fn theme(m: &Model, own: &Set) -> Result<Theme, String> {
    let mut t = Theme::for_world(&doc(m), None, own)?;
    for n in m.parts.iter().flat_map(|p| std::iter::once(&p.material).chain(p.faces.values().map(|l| &l.material))).filter(|n| n.contains('^')) {
        t.add_coloured(n);
    }
    Ok(t)
}

/// Writes what the game reads of `piece` into `out`, and says what's wrong with it. It looks north when the thing that
/// is it does.
pub fn write(m: &Model, piece: &Piece, own: &Set, lib: Option<&Library>, out: &Path) -> Result<Vec<String>, String> {
    // A thing's model looks the other way from the kit's: south.
    let south = |p: P3| [-p[0], -p[1], p[2]];
    let mut mesh = Mesh::default();
    for (t, tri) in piece.tris.iter().enumerate() {
        let mat = &piece.materials[piece.mat[t] as usize];
        let of = |a: &[P3]| tri.map(|v| a[v as usize]);
        mesh.tri_shaded("model", of(&piece.verts).map(south), of(&piece.normals).map(south), Some(of(&piece.colors)), piece.uvs[t], &mat.texture, mat.tint);
    }
    for (t, tri) in piece.col_tris.iter().enumerate() {
        mesh.col_tri("collision", tri.map(|v| south(piece.col_verts[v as usize])), &piece.surfaces[piece.col_surf[t] as usize]);
    }
    // (its corners have their colours; this only bakes them)
    mesh.shade_with(&Light { ambient: [255.0; 3], lights: vec![] }, None, &[]);
    let level = Level { faces: 0, collision_vertices: mesh.collision_vertices(), mesh, problems: vec![], rim: (0.0, 0.0), props: vec![], tunnels: vec![], storeys: vec![], stairwells: vec![], rooms: vec![] };
    let wrong = crate::export::write(&doc(m), &theme(m, own)?, &level, lib, out)?;
    // For other programs: a world has no use for them.
    for f in ["level.obj", "level.mtl"] {
        let _ = std::fs::remove_file(out.join(f));
    }
    Ok(wrong)
}

/// The world's own textures that `m` is made with, by name.
pub fn textures(m: &Model) -> impl Iterator<Item = &str> {
    m.parts.iter().flat_map(|p| std::iter::once(&p.material).chain(p.faces.values().map(|l| &l.material))).filter_map(|n| n.strip_prefix(OWN)?.strip_prefix(':')).map(|n| n.split(['~', '.', '^']).next().unwrap_or(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(j: serde_json::Value) -> Model {
        serde_json::from_value(j).unwrap()
    }

    fn cross(a: P3, b: P3) -> P3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    /// Six times what's inside a closed shape: less than nothing if it's inside out.
    fn volume(p: &Piece) -> f64 {
        p.tris.iter().map(|t| t.map(|v| p.verts[v as usize])).map(|[a, b, c]| { let n = cross(b, c); a[0] * n[0] + a[1] * n[1] + a[2] * n[2] }).sum::<f64>() / 6.0
    }

    #[test]
    fn solids_are_closed_and_the_right_way_out() {
        let t = Theme::kokiri();
        let of = |parts: serde_json::Value| model(serde_json::json!({ "parts": parts })).piece("it", &t).unwrap();
        let b = of(serde_json::json!([{ "box": [10, 20, 30], "at": [5, 0, 0], "turn": [0, 0, 30], "material": "stone" }]));
        assert!((volume(&b) - 6000.0).abs() < 1e-6, "{}", volume(&b));
        assert_eq!((b.tris.len(), b.col_verts.len(), b.col_tris.len()), (12, 8, 12));
        // a cylinder with a floor in it, half as high
        let r = of(serde_json::json!([{ "round": [[0, 0], [100, 0], [100, 40], [80, 40], [80, 20], [0, 20]], "sides": 48, "material": "stone" }]));
        let disc = |r: f64| 24.0 * r * r * (std::f64::consts::TAU / 48.0).sin();
        assert!((volume(&r) - (disc(100.0) * 40.0 - disc(80.0) * 20.0)).abs() < 1.0, "{}", volume(&r));
        // what lies on a side stands as it's turned
        let l = of(serde_json::json!([{ "round": [[0, 0], [5, 0], [5, 90], [0, 90]], "turn": [0, 90, 0], "material": "stone" }]));
        assert!((l.bounds[1][0] - 90.0).abs() < 1e-6 && l.bounds[1][2] < 5.1, "{:?}", l.bounds);
        // and four of it go round
        let a = of(serde_json::json!([{ "box": [2, 2, 2], "at": [0, 50, 0], "around": 4, "material": "stone", "solid": false }]));
        assert_eq!((a.tris.len(), a.col_tris.len(), a.bounds), (48, 0, [[-51.0, -51.0, 0.0], [51.0, 51.0, 2.0]]));
    }

    #[test]
    fn a_style_is_in_the_colours_it_asks_for() {
        let m = model(serde_json::json!({ "theme": "lon_lon_buildings", "parts": [{ "box": [10, 10, 10], "material": "lon_lon_buildings:wall^spirit_temple" }] }));
        let p = m.piece("a", &theme(&m, &Set::default()).unwrap()).unwrap();
        assert!(!p.materials[0].texture.contains(':'), "{}", p.materials[0].texture);
    }

    #[test]
    fn a_picture_fits_the_face_it_is_for() {
        let t = Theme::kokiri();
        let m = model(serde_json::json!({ "grounded": 0.5, "parts": [
            { "box": [80, 40, 30], "material": "a", "fit": [1, 1], "faces": { "front": { "material": "b", "fit": [2, 1] }, "ends": { "material": "c" } } },
            { "round": [[10, 0], [10, 20], [0, 20]], "at": [200, 0, 0], "material": "d", "fit": [3, 1] }
        ]}));
        let p = m.piece("a", &t).unwrap();
        let of = |name: &str| -> Vec<(P3, [f64; 2])> {
            p.tris.iter().zip(&p.uvs).zip(&p.mat).filter(|(_, m)| p.materials[**m as usize].texture == name).flat_map(|((t, uv), _)| (0..3).map(|k| (p.verts[t[k] as usize], uv[k])).collect::<Vec<_>>()).collect()
        };
        // seen from the north its left is east
        for (q, uv) in of("b") {
            assert_eq!(uv, [if q[0] > 0.0 { 0.0 } else { 2.0 }, q[2] / 30.0], "{q:?}");
        }
        assert_eq!(of("c").len(), 12, "both ends");
        assert!(of("a").iter().chain(&of("c")).all(|(_, uv)| uv.iter().all(|c| *c == 0.0 || *c == 1.0)));
        let round: Vec<_> = of("d").into_iter().filter(|(q, _)| q[2] < 19.0).collect();
        assert!(round.iter().all(|(_, uv)| uv[1] == 0.0 && uv[0] >= 0.0 && uv[0] <= 3.0));
        let dark = |z: f64| p.verts.iter().zip(&p.colors).find(|(v, _)| v[2] == z && v[0] == 40.0).unwrap().1[0];
        assert!(dark(0.0) < dark(30.0) * 0.8);
        let wrong = |j| model(j).piece("a", &t).unwrap_err();
        assert!(wrong(serde_json::json!({ "parts": [{ "box": [1, 1, 1], "material": "a", "faces": { "fornt": {} } }] })).contains("no face"));
    }

    #[test]
    fn what_is_wrong_is_said() {
        let t = Theme::kokiri();
        let wrong = |parts: serde_json::Value| model(serde_json::json!({ "parts": parts })).piece("it", &t).unwrap_err();
        assert_eq!(wrong(serde_json::json!([])), "it has no parts");
        assert_eq!(wrong(serde_json::json!([{ "material": "stone" }])), "part 1: it wants one of box, round and cross");
        assert_eq!(wrong(serde_json::json!([{ "box": [1, 1, 1] }])), "part 1: it wants a material");
        assert_eq!(wrong(serde_json::json!([{ "box": [1, 1, 1], "material": "stone", "color": "red" }])), "part 1: \"red\" isn't a colour: #rrggbb");
    }
}
