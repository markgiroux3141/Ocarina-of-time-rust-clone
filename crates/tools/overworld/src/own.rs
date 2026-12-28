//! A world's own textures (docs/engine/TEXTURES.md, 6): the pictures in its `textures` folder, brought to the
//! console's size and colours, and ones drawn from a few settings. Nothing of the game's is in them, so a world can
//! be shared with them inside. A document calls one `own:<name>`, as it calls another theme's `<theme>:<name>`.
//!
//! `textures/<name>.png` is a picture; `textures/<name>.json` says how it's used (`Texture`), or how it's drawn.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::grow::Picture;
use crate::textures::{TexInfo, decode_png};

/// The folder in a world's.
pub const FOLDER: &str = "textures";

/// As a theme's name goes before its styles, this goes before these.
pub const OWN: &str = "own";

/// The most a side may be, in texels; and how many there may be with more than 16 colours.
const SIDE: u32 = 64;
const FULL: u32 = 2048;

/// One of a world's own textures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Texture {
    /// How far one repeat goes across, in units. Up, it's as much as keeps its shape.
    pub across: f64,
    /// What a floor of it is to walk on: a surface's name.
    pub surface: String,
    /// Its longer side, in texels: 0 is as large as the picture is, up to what the console holds.
    pub size: u32,
    /// Every other repeat turned over, so that a picture that wasn't made to repeat shows no edge.
    pub mirrored: bool,
    /// How it's drawn, if there's no picture of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drawn: Option<Drawing>,
    /// As the console has it.
    #[serde(skip)]
    pub picture: Picture,
}

impl Default for Texture {
    fn default() -> Texture {
        Texture { across: 100.0, surface: "stone".into(), size: 0, mirrored: false, drawn: None, picture: (0, 0, vec![]) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Courses, every other one half a brick along.
    #[default]
    Bricks,
    /// Courses with their joints in line: blocks, tiles.
    Blocks,
    /// Boards that stand upright, with their grain.
    Planks,
    /// Layers of rock, one on another.
    Layers,
    /// Stones as they were found.
    Cobbles,
    /// The links of a chain, with nothing round them: one seen flat, the next from its side.
    Chain,
}

/// A texture drawn by rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawing {
    pub kind: Kind,
    /// How many side by side, and how many one on another.
    pub across: u32,
    pub up: u32,
    /// How wide the joints are, in texels.
    pub joint: f64,
    /// How rough each one is, and how much one differs from the next: 0 to 1.
    pub rough: f64,
    pub uneven: f64,
    /// The joints' colour, and the lightest there is: `#rrggbb`.
    pub dark: String,
    pub light: String,
    pub seed: u32,
}

impl Default for Drawing {
    fn default() -> Drawing {
        Drawing { kind: Kind::Bricks, across: 2, up: 4, joint: 1.0, rough: 0.5, uneven: 0.5, dark: "#2a241c".into(), light: "#a89878".into(), seed: 0 }
    }
}

impl Drawing {
    /// One of `kind`, as it usually is.
    pub fn of(kind: Kind) -> Drawing {
        let d = Drawing { kind, ..Drawing::default() };
        match kind {
            Kind::Bricks => d,
            Kind::Blocks => Drawing { across: 2, up: 2, rough: 0.4, uneven: 0.3, dark: "#303038".into(), light: "#a8a8b0".into(), ..d },
            Kind::Planks => Drawing { across: 4, up: 1, rough: 0.6, uneven: 0.5, dark: "#20140a".into(), light: "#a87848".into(), ..d },
            Kind::Layers => Drawing { across: 1, up: 5, rough: 0.7, uneven: 0.7, dark: "#3a2818".into(), light: "#c09060".into(), ..d },
            Kind::Cobbles => Drawing { across: 4, up: 4, joint: 1.5, rough: 0.4, uneven: 0.6, dark: "#1c1e18".into(), light: "#98a088".into(), ..d },
            Kind::Chain => Drawing { across: 1, up: 1, joint: 0.0, rough: 0.3, uneven: 0.0, dark: "#201c18".into(), light: "#b0a890".into(), ..d },
        }
    }
}

pub fn colour(hex: &str) -> Option<[u8; 3]> {
    let n = u32::from_str_radix(hex.strip_prefix('#').filter(|h| h.len() == 6)?, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// The console's colours have five bits each.
fn five(v: f64) -> u8 {
    let v = (v.clamp(0.0, 255.0) / 255.0 * 31.0).round() as u8;
    v << 3 | v >> 2
}

/// A side of `n` texels as the console has it: a power of two.
fn power(n: f64) -> u32 {
    2u32.pow(n.max(1.0).log2().round().clamp(3.0, 6.0) as u32)
}

/// A picture of any size as the console could have had it: no side over 64 texels, five bits a colour,
/// and 16 colours when it's the largest there is. What's half see-through is there or isn't.
pub fn bring(src: &Picture, size: u32) -> Picture {
    let (w, h) = (src.0.max(1) as f64, src.1.max(1) as f64);
    let longest = if size > 0 { power(size as f64) as f64 } else { (power(w.max(h)) as f64).min(SIDE as f64) };
    let k = longest / w.max(h);
    let (nw, nh) = (power(w * k), power(h * k));
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    for y in 0..nh {
        for x in 0..nw {
            // all of it that's under this texel, by how much of each is
            let (x0, x1) = (x as f64 * w / nw as f64, (x + 1) as f64 * w / nw as f64);
            let (y0, y1) = (y as f64 * h / nh as f64, (y + 1) as f64 * h / nh as f64);
            let (mut c, mut a, mut all) = ([0.0; 3], 0.0, 0.0);
            for j in y0 as u32..(y1.ceil() as u32).min(src.1) {
                for i in x0 as u32..(x1.ceil() as u32).min(src.0) {
                    let part = (x1.min(i as f64 + 1.0) - x0.max(i as f64)) * (y1.min(j as f64 + 1.0) - y0.max(j as f64));
                    let p = &src.2[((j * src.0 + i) * 4) as usize..][..4];
                    let there = part * p[3] as f64 / 255.0;
                    (0..3).for_each(|k| c[k] += p[k] as f64 * there);
                    a += there;
                    all += part;
                }
            }
            let [r, g, b] = c.map(|v| five(v / a.max(1e-9)));
            out.extend(if a * 2.0 >= all { [r, g, b, 255] } else { [0; 4] });
        }
    }
    if nw * nh > FULL {
        sixteen(&mut out);
    }
    (nw, nh, out)
}

/// The nearest a picture comes with 16 colours: those in the middle of 16 lots of its own.
fn sixteen(px: &mut [u8]) {
    let mut lots: Vec<Vec<[u8; 3]>> = vec![px.chunks(4).filter(|c| c[3] > 0).map(|c| [c[0], c[1], c[2]]).collect()];
    let wide = |l: &Vec<[u8; 3]>| (0..3).map(|k| (l.iter().map(|c| c[k]).max().unwrap_or(0) - l.iter().map(|c| c[k]).min().unwrap_or(0), k)).max().unwrap();
    while lots.len() < 16 {
        let Some((i, (d, k))) = lots.iter().map(wide).enumerate().max_by_key(|(i, (d, _))| *d as usize * lots[*i].len()) else { break };
        if d == 0 {
            break;
        }
        let mut l = lots.swap_remove(i);
        l.sort_by_key(|c| c[k]);
        // between two that differ, as near the middle as there are
        let mid = l[l.len() / 2][k];
        let at = match l.partition_point(|c| c[k] < mid) {
            0 => l.partition_point(|c| c[k] <= mid),
            n => n,
        };
        let rest = l.split_off(at);
        lots.extend([l, rest]);
    }
    let middle = |l: &Vec<[u8; 3]>| [0, 1, 2].map(|k| five(l.iter().map(|c| c[k] as f64).sum::<f64>() / l.len().max(1) as f64));
    let all: Vec<[u8; 3]> = lots.iter().filter(|l| !l.is_empty()).map(middle).collect();
    for c in px.chunks_mut(4).filter(|c| c[3] > 0) {
        let far = |a: &[u8; 3]| (0..3).map(|k| (a[k] as i32 - c[k] as i32).pow(2)).sum::<i32>();
        if let Some(best) = all.iter().min_by_key(|a| far(a)) {
            c[..3].copy_from_slice(best);
        }
    }
}

fn dice(a: i64, b: i64, seed: u32) -> f64 {
    let mut h = DefaultHasher::new();
    (a, b, seed).hash(&mut h);
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth noise, 0 to 1, that repeats: `n` lumps across and `m` up. `u` and `v` go from 0 to 1.
fn lumps(u: f64, v: f64, n: i64, m: i64, seed: u32) -> f64 {
    let (x, y) = (u * n as f64, v * m as f64);
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (s, t) = (ease(x - x.floor()), ease(y - y.floor()));
    let at = |a: i64, b: i64| dice((i + a).rem_euclid(n), (j + b).rem_euclid(m), seed);
    (at(0, 0) * (1.0 - s) + at(1, 0) * s) * (1.0 - t) + (at(0, 1) * (1.0 - s) + at(1, 1) * s) * t
}

/// Two links of a chain to each of its squares, hanging.
fn chain(d: &Drawing, side: u32) -> Picture {
    let (a, b) = (side as f64 / d.across.clamp(1, 16) as f64, side as f64 / d.up.clamp(1, 16) as f64);
    let (dark, light) = (colour(&d.dark).unwrap_or([40; 3]), colour(&d.light).unwrap_or([170; 3]));
    // how thick its iron is, and how long a link is from its middle, of the square's height
    const THICK: f64 = 0.075;
    const LONG: f64 = 0.33;
    let iron = THICK * b;
    let mut px = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let i = (x as f64 + 0.5) % a - a / 2.0;
            // how far a link that's `wide` from its middle is from here, and where across its iron that is
            let link = |middle: f64, wide: f64| {
                let j = ((y as f64 + 0.5) % b - middle * b + 1.5 * b) % b - b / 2.0;
                let straight = (LONG * b - wide - iron).max(0.0);
                let over = (j.abs() - straight).max(0.0) * j.signum();
                let l = i.hypot(over);
                (l - wide, if l > 1e-9 { -(i + over) / l } else { 0.0 })
            };
            // the one seen from its side goes through the other
            let (flat, side_on) = (link(0.25, 0.24 * a.min(b)), link(0.75, 0.0));
            let (off, lit) = if side_on.0.abs() < iron { side_on } else { flat };
            let there = off.abs() < iron;
            let grain = lumps(x as f64 / side as f64, y as f64 / side as f64, side as i64 / 2, side as i64 / 2, d.seed + 1) - 0.5;
            let tone = (0.55 + 0.35 * (1.0 - off.abs() / iron) * 0.8 + 0.2 * lit + grain * d.rough).clamp(0.0, 1.0);
            px.extend([0, 1, 2].map(|k| if there { five(dark[k] as f64 + (light[k] as f64 - dark[k] as f64) * tone) } else { dark[k] }));
            px.push(if there { 255 } else { 0 });
        }
    }
    (side, side, px)
}

/// `d` drawn with sides of `size` texels.
pub fn draw(d: &Drawing, size: u32) -> Picture {
    let side = if size > 0 { power(size as f64) } else { 32 };
    if d.kind == Kind::Chain {
        return chain(d, side);
    }
    let n = side as f64;
    let (across, up) = (d.across.clamp(1, 16), d.up.clamp(1, 16));
    // bricks have to be an even number high to repeat
    let up = if d.kind == Kind::Bricks { up.div_ceil(2) * 2 } else { up };
    let (a, b) = (n / across as f64, n / up as f64);
    let (rough, uneven, joint) = (d.rough.clamp(0.0, 1.0), d.uneven.clamp(0.0, 1.0), d.joint.clamp(0.0, 8.0));
    let grain = |u: f64, v: f64| (lumps(u, v, 8, 8, d.seed + 1) + lumps(u, v, side as i64 / 2, side as i64 / 2, d.seed + 2) + 0.7 * lumps(u, v, side as i64, side as i64, d.seed + 3)) / 2.7;
    // where the stones are, and those beside this picture's: one to a square, somewhere in it
    let stones: Vec<([f64; 2], [i64; 2])> = (-1..=up as i64)
        .flat_map(|j| (-1..=across as i64).map(move |i| [i, j]))
        .map(|[i, j]| {
            let id = [i.rem_euclid(across as i64), j.rem_euclid(up as i64)];
            let odd = if up % 2 == 0 && id[1] % 2 == 1 { 0.5 } else { 0.0 };
            let off = |s: u32| 0.5 + 0.6 * uneven * (dice(id[0], id[1], d.seed + s) - 0.5);
            ([(i as f64 + off(11) + odd - 0.25) * a, (j as f64 + off(12)) * b], id)
        })
        .collect();
    let (dark, light) = (colour(&d.dark).unwrap_or([40; 3]), colour(&d.light).unwrap_or([170; 3]));
    let mut px = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            // (a joint one texel wide is one texel, not two halves)
            let (px_, py) = (x as f64, y as f64);
            let (u, v) = (px_ / n, py / n);
            // which one it's on, how far in from its joints, and whether it's nearer the light (up and to the left)
            let (id, gap, lit) = match d.kind {
                Kind::Bricks | Kind::Blocks => {
                    let row = (py / b) as i64;
                    let along = if d.kind == Kind::Bricks && row % 2 == 1 { (px_ + a / 2.0) % n } else { px_ };
                    let col = (along / a) as i64;
                    let (i, j) = (along - col as f64 * a, py - row as f64 * b);
                    let (l, r, t, f) = (i, a - i, j, b - j);
                    ([col, row], l.min(r).min(t).min(f), if l.min(t) < r.min(f) { 1.0 } else { -1.0 })
                }
                Kind::Planks => {
                    let col = (px_ / a) as i64;
                    let i = px_ - col as f64 * a;
                    // each board ends somewhere else
                    let j = (py + dice(col, 0, d.seed + 5) * b) % n;
                    let row = (j / b) as i64;
                    let end = j - row as f64 * b;
                    let ends = if up > 1 { end.min(b - end) } else { f64::MAX };
                    ([col, row], i.min(a - i).min(ends), if i < a / 2.0 { 1.0 } else { -1.0 })
                }
                Kind::Layers => {
                    let wave = (lumps(u, v, 3, 2, d.seed + 6) - 0.5) * b * 1.4 * (0.3 + rough);
                    let j = (py + wave).rem_euclid(n);
                    // each as thick as it happens to be
                    let edges: Vec<f64> = (0..=up).map(|k| if k == 0 || k == up { k as f64 * b } else { (k as f64 + (dice(k as i64, 1, d.seed + 7) - 0.5) * 0.9 * uneven) * b }).collect();
                    let row = edges.iter().rposition(|&e| e <= j).unwrap_or(0).min(up as usize - 1);
                    ([0, row as i64], (j - edges[row]).min(edges[row + 1] - j), if j - edges[row] < edges[row + 1] - j { 1.0 } else { -1.0 })
                }
                Kind::Chain => unreachable!("drawn by `chain`"),
                Kind::Cobbles => {
                    let mut near: Vec<(f64, usize)> = stones.iter().enumerate().map(|(k, (c, _))| ((px_ - c[0]).hypot(py - c[1]), k)).collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let (c, id) = stones[near[0].1];
                    (id, (near[1].0 - near[0].0) / 2.0 + 0.5, ((c[0] - px_) + (c[1] - py)) / a.max(b))
                }
            };
            let own = (dice(id[0], id[1], d.seed + 9) - 0.5) * uneven;
            let g = match d.kind {
                // along the board
                Kind::Planks => (lumps(u, v, side as i64 / 2, 2, d.seed + 1 + id[0] as u32 * 7) * 1.4 + 0.6 * lumps(u, v, side as i64, 5, d.seed + 2)) / 2.0,
                // along the layer
                Kind::Layers => (lumps(u, v, 6, side as i64 / 3, d.seed + 1) + grain(u, v)) / 2.0,
                _ => grain(u, v),
            } - 0.5;
            // the joints wander where it's rough
            let gap = gap - (lumps(u, v, side as i64 / 4, side as i64 / 4, d.seed + 8) - 0.5) * 1.4 * rough;
            let open = if joint > 0.0 { (joint / 2.0 - gap + 0.5).clamp(0.0, 1.0) } else { 0.0 };
            let rim = match d.kind {
                Kind::Cobbles => 0.16 * lit,
                _ if gap < joint / 2.0 + 1.0 => 0.13 * lit,
                _ => 0.0,
            };
            let tone = 0.62 + own * 0.45 + g * rough * 1.1 + rim;
            let tone = (0.06 + g * 0.12).max(0.0) * open + tone.clamp(0.2, 1.0) * (1.0 - open);
            px.extend([0, 1, 2].map(|k| five(dark[k] as f64 + (light[k] as f64 - dark[k] as f64) * tone)));
            px.push(255);
        }
    }
    if side * side > FULL {
        sixteen(&mut px);
    }
    (side, side, px)
}

impl Texture {
    /// Makes its picture anew: of the PNG, if there's one, or as it says it's drawn.
    pub fn make(&mut self, name: &str, png: Option<&Path>) -> Result<(), String> {
        if !(1.0..=100000.0).contains(&self.across) {
            return Err(format!("it can't be {} across", self.across));
        }
        self.picture = match (png, &self.drawn) {
            (Some(p), _) => bring(&decode_png(&std::fs::read(p).map_err(|e| e.to_string())?).ok_or("it isn't a PNG that can be read")?, self.size),
            (None, Some(d)) => draw(d, self.size),
            (None, None) => return Err(format!("there's no {name}.png, and it doesn't say how it's drawn")),
        };
        Ok(())
    }

    /// Whether some of it isn't there: it's a strip for a wall's edge or its foot, then, not a wall.
    pub fn cut_out(&self) -> bool {
        self.picture.2.chunks(4).any(|c| c[3] == 0)
    }

    /// How far a repeat goes up.
    pub fn high(&self) -> f64 {
        self.across * self.picture.1 as f64 / self.picture.0.max(1) as f64
    }

    fn info(&self, name: &str) -> TexInfo {
        let wrap = || if self.mirrored { "mirror".to_string() } else { "repeat".to_string() };
        TexInfo {
            file: format!("{name}.png"),
            size: vec![self.picture.0, self.picture.1],
            wrap_u: wrap(),
            wrap_v: wrap(),
            alpha: if self.cut_out() { "cutout".into() } else { "opaque".into() },
            ..TexInfo::plain(name)
        }
    }
}

/// Which of a world's own textures a document uses, by name.
pub fn used(doc: &crate::Doc) -> std::collections::BTreeSet<String> {
    fn walk(v: &serde_json::Value, out: &mut std::collections::BTreeSet<String>) {
        match v {
            serde_json::Value::String(s) => out.extend(s.split(['~', '+', '^', '*', '.']).filter_map(|p| p.strip_prefix("own:")).map(|n| n.to_string())),
            serde_json::Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            serde_json::Value::Object(o) => o.values().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Default::default();
    walk(&serde_json::to_value(doc).unwrap_or_default(), &mut out);
    out
}

/// A document that calls the texture `from` by another name.
pub fn renamed(doc: &crate::Doc, from: &str, to: &str) -> crate::Doc {
    fn walk(v: &mut serde_json::Value, from: &str, to: &str) {
        match v {
            // (whole, or before what says which part of it is meant, or in what colours)
            serde_json::Value::String(s) if s.contains(from) => {
                let mut out = String::new();
                let mut rest = s.as_str();
                while let Some(i) = rest.find(from) {
                    let after = &rest[i + from.len()..];
                    let whole = !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
                    out += &rest[..i];
                    out += if whole { to } else { from };
                    rest = after;
                }
                *s = out + rest;
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(|v| walk(v, from, to)),
            serde_json::Value::Object(o) => o.values_mut().for_each(|v| walk(v, from, to)),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(doc).unwrap_or_default();
    walk(&mut v, &format!("{OWN}:{from}"), &format!("{OWN}:{to}"));
    serde_json::from_value(v).unwrap_or_else(|_| doc.clone())
}

/// All of a world's own.
#[derive(Debug, Clone, Default)]
pub struct Set {
    /// By name, as a document has it after `own:`.
    pub all: BTreeMap<String, Texture>,
    /// By the name the library has for it, which changes as the picture does.
    called: BTreeMap<String, String>,
    pub problems: Vec<String>,
}

/// Whether a file or a texture may be called this: it's part of other names.
pub fn good_name(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Set {
    /// What's in a world's folder. A file that can't be read is left out, and said.
    pub fn read(world: &Path) -> Set {
        let mut set = Set::default();
        let mut files: Vec<PathBuf> = std::fs::read_dir(world.join(FOLDER)).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        let named = |ext: &str| files.iter().filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext))).map(|p| (p.file_stem().unwrap_or_default().to_string_lossy().into_owned(), p.clone())).collect::<BTreeMap<_, _>>();
        let (pictures, words) = (named("png"), named("json"));
        for name in pictures.keys().chain(words.keys().filter(|n| !pictures.contains_key(*n))) {
            let one = || {
                if !good_name(name) {
                    return Err("only small letters, digits and _ can be in its name".to_string());
                }
                let mut t: Texture = match words.get(name) {
                    Some(p) => serde_json::from_str(&std::fs::read_to_string(p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?,
                    None => Texture::default(),
                };
                t.make(name, pictures.get(name).map(|p| p.as_path()))?;
                Ok(t)
            };
            match one() {
                Ok(t) => set.put(name, t),
                Err(e) => set.problems.push(format!("{FOLDER}/{name}: {e}")),
            }
        }
        set
    }

    pub fn put(&mut self, name: &str, t: Texture) {
        self.called.retain(|_, n| n != name);
        let mut h = DefaultHasher::new();
        (&t.picture, t.mirrored).hash(&mut h);
        self.called.insert(format!("{OWN}-{name}-{:08x}", h.finish() as u32), name.to_string());
        self.all.insert(name.to_string(), t);
    }

    pub fn remove(&mut self, name: &str) {
        self.called.retain(|_, n| n != name);
        self.all.remove(name);
    }

    /// What the library calls `name`.
    pub fn called(&self, name: &str) -> Option<&String> {
        self.called.iter().find(|(_, n)| *n == name).map(|(c, _)| c)
    }

    fn by(&self, texture: &str) -> Option<&Texture> {
        self.all.get(self.called.get(texture)?)
    }

    pub fn info(&self, texture: &str) -> Option<TexInfo> {
        Some(self.by(texture)?.info(texture))
    }

    pub fn picture(&self, texture: &str) -> Option<&Picture> {
        Some(&self.by(texture)?.picture)
    }

    /// Differs from another's whenever what a place looks like would.
    pub fn mark(&self) -> String {
        self.called.iter().map(|(c, n)| format!("{c}/{}/{}", self.all[n].across, self.all[n].surface)).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn few(p: &Picture) -> usize {
        p.2.chunks(4).collect::<std::collections::BTreeSet<_>>().len()
    }

    #[test]
    fn a_picture_is_brought_to_the_consoles_size_and_colours() {
        let of = |w: u32, h: u32, c: &dyn Fn(u32, u32) -> [u8; 4]| (w, h, (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| c(x, y)).collect::<Vec<u8>>());
        let big = of(500, 260, &|x, y| [(x / 2) as u8, y as u8, 90, 255]);
        let (w, h, px) = bring(&big, 0);
        assert_eq!((w, h), (64, 32));
        assert!(px.iter().enumerate().all(|(i, &v)| i % 4 == 3 || v == five(v as f64)));
        assert!(px[0] < 10 && px[63 * 4] > 230, "the same way round");
        assert_eq!((bring(&big, 16).0, bring(&big, 16).1), (16, 8));
        let square = bring(&of(200, 200, &|x, y| [x as u8, y as u8, (x ^ y) as u8, 255]), 0);
        assert_eq!((square.0, square.1), (64, 64));
        assert!(few(&square) <= 16, "{}", few(&square));
        // one of the console's own stays as it is
        let own = of(32, 32, &|x, y| [five(x as f64 * 8.0), five(y as f64 * 8.0), 0, if x < 8 { 0 } else { 255 }]);
        let same = bring(&own, 0);
        assert!(own.2.chunks(4).zip(same.2.chunks(4)).all(|(a, b)| a[3] == b[3] && (a[3] == 0 || a == b)));
    }

    #[test]
    fn what_is_drawn_repeats() {
        for kind in [Kind::Bricks, Kind::Blocks, Kind::Planks, Kind::Layers, Kind::Cobbles] {
            let d = Drawing::of(kind);
            let (w, h, px) = draw(&d, 0);
            assert_eq!((w, h), (32, 32));
            assert_eq!(draw(&d, 0).2, px);
            assert_ne!(draw(&Drawing { seed: 1, ..d.clone() }, 0).2, px, "{kind:?}");
            // over the join, it changes no more than it does elsewhere
            let at = |x: usize, y: usize| px[(y % 32 * 32 + x % 32) * 4 + 1] as f64;
            let step = |x: usize| (0..32).map(|y| (at(x, y) - at(x + 1, y)).abs()).sum::<f64>();
            let most = (0..31).map(step).fold(0.0, f64::max);
            assert!(step(31) <= most * 1.05, "{kind:?}: {} over the join, {most} at most elsewhere", step(31));
            assert!(few(&draw(&d, 64)) <= 16);
            if let Ok(out) = std::env::var("OWN_OUT") {
                for size in [32, 64] {
                    let (w, h, px) = draw(&d, size);
                    std::fs::write(format!("{out}/{kind:?}{size}.png"), crate::textures::encode_png(w, h, &px)).unwrap();
                }
            }
            let tones: Vec<f64> = px.chunks(4).map(|c| c[1] as f64).collect();
            assert!(tones.iter().cloned().fold(0.0, f64::max) - tones.iter().cloned().fold(255.0, f64::min) > 60.0, "{kind:?} has light and dark");
        }
    }

    #[test]
    fn a_document_follows_a_new_name() {
        let doc: crate::Doc = serde_json::from_value(serde_json::json!({"outline": {"nodes": [], "floor": "own:brick", "wall_foot": "own:brick_2"}, "regions": [{"nodes": [], "edge": "own:brick^fire_temple"}, {"nodes": [], "edge": "brick"}]})).unwrap();
        assert_eq!(used(&doc).into_iter().collect::<Vec<_>>(), ["brick", "brick_2"]);
        let d = renamed(&doc, "brick", "stone");
        assert_eq!((d.outline.floor.as_deref(), d.outline.wall_foot.as_deref()), (Some("own:stone"), Some("own:brick_2")));
        assert_eq!((d.regions[0].edge.as_deref(), d.regions[1].edge.as_deref()), (Some("own:stone^fire_temple"), Some("brick")));
    }

    #[test]
    fn a_worlds_folder_is_read() {
        let world = std::env::temp_dir().join(format!("ow_own_{}", std::process::id()));
        let dir = world.join(FOLDER);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mine.png"), crate::textures::encode_png(8, 8, &[200; 256])).unwrap();
        std::fs::write(dir.join("wall.json"), r#"{"across": 160, "drawn": {"kind": "bricks"}}"#).unwrap();
        std::fs::write(dir.join("Not Good.png"), "").unwrap();
        std::fs::write(dir.join("empty.json"), "{}").unwrap();
        let s = Set::read(&world);
        assert_eq!(s.all.keys().collect::<Vec<_>>(), ["mine", "wall"]);
        assert_eq!(s.problems.len(), 2, "{:?}", s.problems);
        let n = s.called("wall").unwrap().clone();
        assert_eq!((s.info(&n).unwrap().size, s.picture(&n).unwrap().0, s.all["wall"].high()), (vec![32, 32], 32, 160.0));
        // another picture has another name
        std::fs::write(dir.join("wall.json"), r#"{"across": 160, "drawn": {"kind": "bricks", "seed": 4}}"#).unwrap();
        assert_ne!(Set::read(&world).called("wall").unwrap(), &n);
        assert_eq!(Set::read(&world.join("none")).mark(), "");
        let _ = std::fs::remove_dir_all(&world);
    }
}
