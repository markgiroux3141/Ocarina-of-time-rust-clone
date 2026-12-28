//! A texture library: a folder of PNGs plus `textures.json` saying how each is drawn (wrap per
//! axis, alpha, culling). `overworld kit-textures` (`kit.rs`) writes the Kokiri one from the
//! clone's extracted scene.
//! The builder copies the textures a level uses next to its OBJ and writes the MTL from this.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TexInfo {
    pub file: String,
    #[serde(default)]
    pub size: Vec<u32>,
    /// "repeat", "clamp" or "mirror".
    #[serde(default = "repeat")]
    pub wrap_u: String,
    #[serde(default = "repeat")]
    pub wrap_v: String,
    /// "opaque", "cutout" (alpha tested) or "blend" (translucent, at `opacity`).
    #[serde(default = "opaque")]
    pub alpha: String,
    #[serde(default = "one")]
    pub opacity: f64,
    /// "back" or "none" (double-sided).
    #[serde(default = "back")]
    pub cull: String,
    /// Drawn on a surface it lies on (N64 decal depth mode), such as a door's shadow.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub decal: bool,
    /// Two of the original's textures in one picture (`Mix`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mix: Option<Mix>,
}

/// The original draws much of its ground and walls with two textures at once, the second several
/// times finer (grain) or several times larger (blotches that hide the repeats). The library has
/// them mixed in one picture (`kit::mix_layers`), as large as it has to be before both repeat.
/// `TexInfo::size` stays the first texture's own, and texture coordinates count its repeats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mix {
    /// How many of the first texture's repeats the picture covers, across and up.
    pub cover: [u32; 2],
    /// The picture's own size.
    pub size: [u32; 2],
}

fn repeat() -> String {
    "repeat".into()
}
fn opaque() -> String {
    "opaque".into()
}
fn back() -> String {
    "back".into()
}
fn one() -> f64 {
    1.0
}

impl TexInfo {
    pub fn plain(name: &str) -> TexInfo {
        TexInfo { file: format!("{name}.png"), size: vec![], wrap_u: repeat(), wrap_v: repeat(), alpha: opaque(), opacity: 1.0, cull: back(), decal: false, mix: None }
    }

    /// How many repeats its picture covers, across and up.
    pub fn cover(&self) -> [u32; 2] {
        self.mix.as_ref().map_or([1, 1], |m| m.cover)
    }

    /// Where a texture coordinate (v up) falls in its picture.
    pub fn uv(&self, uv: [f64; 2]) -> [f64; 2] {
        match self.cover() {
            [1, 1] => uv,
            [cu, cv] => [uv[0] / cu as f64, 1.0 - (1.0 - uv[1]) / cv as f64],
        }
    }

    /// How many of its picture's rows are one of its own.
    fn finer(&self) -> u32 {
        match (&self.mix, self.size.get(1)) {
            (Some(m), Some(&h)) if h > 0 => (m.size[1] / (h * m.cover[1])).max(1),
            _ => 1,
        }
    }

    /// Flags in the GE64 OBJ dialect's material names, which pd-walk reads: per-axis clamp and
    /// mirror, Cutout (alpha-tested, drawn with the opaque geometry so it sorts by depth: tree
    /// cards, roots), Transparent (alpha-blended: water), CullBoth (double-sided).
    /// Whether there's more of it to be had by growing it: it's one opaque picture that repeats, and
    /// it's smaller than the console could hold.
    pub fn grows(&self) -> bool {
        let side = crate::grow::SIDE as u32;
        self.mix.is_none() && self.alpha == "opaque" && self.wrap_u != "clamp" && self.wrap_v != "clamp" && self.size.len() == 2 && self.size.iter().all(|&s| s > 0 && s <= side && side.is_multiple_of(s)) && self.size.iter().any(|&s| s < side)
    }

    pub fn flags(&self) -> Vec<&'static str> {
        let mut f = vec![];
        match self.wrap_u.as_str() {
            "clamp" => f.push("ClampS"),
            "mirror" => f.push("MirrorS"),
            _ => {}
        }
        match self.wrap_v.as_str() {
            "clamp" => f.push("ClampT"),
            "mirror" => f.push("MirrorT"),
            _ => {}
        }
        match self.alpha.as_str() {
            "cutout" => f.push("Cutout"),
            "blend" => f.push("Transparent"),
            _ => {}
        }
        if self.cull == "none" {
            f.push("CullBoth");
        }
        f
    }
}

/// A floor texture with a decal drawn over it, for blending in by vertex weight (the ground under a
/// dirt path): `base` with `over` on top, `repeats` times across each way, its columns `cols`
/// (the strip's middle) mirrored across so it tiles, multiplied by `tint`, at `opacity` times its
/// own alpha. At least 128 texels across (four times Kokiri's 32-texel camo), so the overlay keeps
/// its detail.
pub fn composite_name(base: &str, over: &str, tint: [f64; 3], opacity: f64, repeats: u32, cols: [u32; 2]) -> String {
    let t = tint.map(|x| x.round().clamp(0.0, 255.0) as u8);
    format!("{base}+{over}@{:02x}{:02x}{:02x}-{}-{repeats}-{}-{}", t[0], t[1], t[2], (opacity * 100.0).round() as u32, cols[0], cols[1])
}

struct Composite<'a> {
    base: &'a str,
    over: &'a str,
    tint: [u8; 3],
    opacity: f64,
    repeats: u32,
    cols: [u32; 2],
}

fn parse_composite(name: &str) -> Option<Composite<'_>> {
    let (pair, rest) = name.rsplit_once('@')?;
    let (base, over) = pair.split_once('+')?;
    let mut it = rest.split('-');
    let hex = it.next()?;
    if hex.len() != 6 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let tint = [c(0)?, c(2)?, c(4)?];
    let opacity = it.next()?.parse::<f64>().ok()? / 100.0;
    let repeats = it.next()?.parse().ok()?;
    let cols = [it.next()?.parse().ok()?, it.next()?.parse().ok()?];
    Some(Composite { base, over, tint, opacity, repeats, cols })
}

/// Bilinear sample of an RGBA8 image at texel coordinates (repeating).
fn bilinear(w: u32, h: u32, px: &[u8], x: f64, y: f64) -> [f64; 4] {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |i: i64, j: i64| {
        let (i, j) = (i.rem_euclid(w as i64) as usize, j.rem_euclid(h as i64) as usize);
        let k = (j * w as usize + i) * 4;
        [px[k] as f64, px[k + 1] as f64, px[k + 2] as f64, px[k + 3] as f64]
    };
    let (a, b, c, d) = (at(x0 as i64, y0 as i64), at(x0 as i64 + 1, y0 as i64), at(x0 as i64, y0 as i64 + 1), at(x0 as i64 + 1, y0 as i64 + 1));
    [0, 1, 2, 3].map(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
}

/// A texture made of rows `r0..r1` (from the top) of texture `base`, mirror-repeating
/// vertically if `mirror`: a capped wall's middle, so one band can repeat it as often as needed.
pub fn derived_name(base: &str, r0: u32, r1: u32, mirror: bool) -> String {
    format!("{base}@{r0}-{r1}{}", if mirror { "m" } else { "" })
}

/// A part of a wall's texture (`grow.rs`), named `<base>@<part>`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// `body<r0>-<r1>`: those rows, grown to a square that repeats both ways.
    Body(u32, u32),
    /// `laid<r0>-<n>`: `n` rows from `r0`, made to repeat: a wall laid in courses.
    Laid(u32, u32),
    /// `edge<cap>-<n>`: the first `n` rows, cut out below the first `cap`, to lie on another's.
    Edge(u32, u32),
    /// `foot<cap>-<n>`: the last `n` rows, cut out above the last `cap`.
    Foot(u32, u32),
    /// `strip`: all of it, to lie on another's.
    Strip,
    /// `grown`: a floor's or a ceiling's, grown to a square that's more than one repeat of it.
    Grown,
}

impl Part {
    pub fn of(self, base: &str) -> String {
        match self {
            Part::Body(a, b) => format!("{base}@body{a}-{b}"),
            Part::Laid(a, b) => format!("{base}@laid{a}-{b}"),
            Part::Edge(a, b) => format!("{base}@edge{a}-{b}"),
            Part::Foot(a, b) => format!("{base}@foot{a}-{b}"),
            Part::Strip => format!("{base}@strip"),
            Part::Grown => format!("{base}@grown"),
        }
    }
}

fn parse_part(name: &str) -> Option<(&str, Part)> {
    let (base, rest) = name.rsplit_once('@')?;
    if rest == "strip" {
        return Some((base, Part::Strip));
    }
    if rest == "grown" {
        return Some((base, Part::Grown));
    }
    let (kind, rows) = rest.split_at_checked(4)?;
    let (a, b) = rows.split_once('-')?;
    let (a, b) = (a.parse().ok()?, b.parse().ok()?);
    let part = match kind {
        "body" if b > a => Part::Body(a, b),
        "laid" if b > 0 => Part::Laid(a, b),
        "edge" if b > a => Part::Edge(a, b),
        "foot" if b > a => Part::Foot(a, b),
        _ => return None,
    };
    Some((base, part))
}

/// A texture transformed whole: `<base>@swap` has u and v swapped (a texture whose stripes run
/// along v, laid sideways as a wall: the desert's canyon walls), `<base>@t<nx>x<ny>` repeats it
/// nx times across and ny down (a 2:1 texture made square, for a `Surface`'s single tile).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Transform {
    Swap,
    Tile(u32, u32),
}

fn parse_transform(name: &str) -> Option<(&str, Transform)> {
    let (base, rest) = name.rsplit_once('@')?;
    if rest == "swap" {
        return Some((base, Transform::Swap));
    }
    let (a, b) = rest.strip_prefix('t')?.split_once('x')?;
    let (a, b) = (a.parse().ok()?, b.parse().ok()?);
    ((1..=8).contains(&a) && (1..=8).contains(&b)).then_some((base, Transform::Tile(a, b)))
}

/// `base` in the colours of `like` (`colours.rs`). (A part of a texture has the whole's.)
pub fn coloured_name(base: &str, like: &str) -> String {
    format!("{base}@in-{}", like.split('@').next().unwrap_or(like))
}

fn parse_coloured(name: &str) -> Option<(&str, &str)> {
    let (base, rest) = name.rsplit_once('@')?;
    Some((base, rest.strip_prefix("in-")?))
}

/// A texture to blend over another by the corners' weights (`growth.rs`): `over`, repeated as often as makes
/// its texels as big as they are on its own. One repeat of `base` is `x` and `y` hundredths of one of `over`.
pub fn over_name(base: &str, over: &str, x: u32, y: u32) -> String {
    format!("{base}&{over}@x{x}x{y}")
}

fn parse_over(name: &str) -> Option<(&str, &str, [u32; 2])> {
    let (pair, rest) = name.rsplit_once('@')?;
    let (x, y) = rest.strip_prefix('x')?.split_once('x')?;
    let (base, over) = pair.split_once('&')?;
    Some((base, over, [x.parse().ok()?, y.parse().ok()?]))
}

fn parse_derived(name: &str) -> Option<(&str, u32, u32, bool)> {
    let (base, rest) = name.rsplit_once('@')?;
    let mirror = rest.ends_with('m');
    let (a, b) = rest.trim_end_matches('m').split_once('-')?;
    Some((base, a.parse().ok()?, b.parse().ok()?, mirror))
}

/// A picture laid `nx` times across and `ny` down.
fn repeated((w, h, px): &(u32, u32, Vec<u8>), nx: u32, ny: u32) -> (u32, u32, Vec<u8>) {
    let line = |y: u32| &px[(y * w * 4) as usize..((y + 1) * w * 4) as usize];
    (w * nx, h * ny, (0..h * ny).flat_map(|y| (0..nx).flat_map(move |_| line(y % h).iter().copied())).collect())
}

/// RGBA8 pixels from PNG bytes, row 0 at the top.
pub fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((w, h, rgba))
}

pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().expect("png header");
        wr.write_image_data(rgba).expect("png data");
    }
    out
}

/// Textures by name: one folder's (`load`), or several themes' folders merged (`load_all`), each
/// texture read from the folder it came from.
#[derive(Clone)]
pub struct Library {
    /// The first folder: where textures not listed in any `textures.json` are looked for.
    pub dir: PathBuf,
    pub info: BTreeMap<String, TexInfo>,
    /// The folder each listed texture came from, when there are several.
    from: BTreeMap<String, PathBuf>,
    /// The world's own (`own.rs`).
    own: std::sync::Arc<crate::own::Set>,
}

impl Library {
    /// `dir/textures.json` if there is one; otherwise every texture is `<name>.png`, plain.
    pub fn load(dir: &Path) -> Result<Library, String> {
        let meta = dir.join("textures.json");
        let info = if meta.exists() {
            let s = std::fs::read_to_string(&meta).map_err(|e| format!("{}: {e}", meta.display()))?;
            serde_json::from_str(&s).map_err(|e| format!("{}: {e}", meta.display()))?
        } else {
            BTreeMap::new()
        };
        Ok(Library { dir: dir.to_path_buf(), info, from: BTreeMap::new(), own: Default::default() })
    }

    /// Several folders' libraries as one (the themes' `kf_`, `kak_`...). A name in more than one
    /// is the first folder's.
    pub fn load_all(dirs: &[PathBuf]) -> Result<Library, String> {
        let first = dirs.first().ok_or("no texture folders")?;
        let mut lib = Library::load(first)?;
        for d in &dirs[1..] {
            let other = Library::load(d)?;
            for (name, info) in other.info {
                if !lib.info.contains_key(&name) {
                    lib.from.insert(name.clone(), d.clone());
                    lib.info.insert(name, info);
                }
            }
        }
        Ok(lib)
    }

    /// The world's own there are in it.
    pub fn own(&self) -> &std::sync::Arc<crate::own::Set> {
        &self.own
    }

    /// The same, with a world's own textures.
    pub fn with_own(&self, own: std::sync::Arc<crate::own::Set>) -> Library {
        Library { own, ..self.clone() }
    }

    /// Where a library texture's file is (not for derived or composite names, which are made).
    pub fn path(&self, name: &str) -> PathBuf {
        self.from.get(name).unwrap_or(&self.dir).join(&self.get(name).file)
    }

    /// How often `over` goes into a picture of `base`'s, across and down.
    fn times(&self, base: &str, over: &str, of: [u32; 2]) -> [u32; 2] {
        let (b, o) = (self.get(base).cover(), self.get(over).cover());
        [0, 1].map(|k| ((of[k] * b[k]) as f64 / (100 * o[k]) as f64).round().clamp(1.0, 8.0) as u32)
    }

    /// To make a tile of `n` repeats of `base`: how often its picture is laid, and how many such tiles that
    /// covers. (One that holds two repeats already is a tile of two.)
    fn tiled(&self, base: &str, n: [u32; 2]) -> [[u32; 2]; 2] {
        let c = self.get(base).cover();
        let least = |a: u32, b: u32| (1..=b).map(|k| k * a).find(|m| m % b == 0).unwrap();
        let all = [0, 1].map(|k| least(c[k].max(1), n[k]));
        [[all[0] / c[0].max(1), all[1] / c[1].max(1)], [all[0] / n[0], all[1] / n[1]]]
    }

    pub fn get(&self, name: &str) -> TexInfo {
        if let Some((base, over, of)) = parse_over(name) {
            let (b, o, [nx, ny]) = (self.get(base), self.get(over), self.times(base, over, of));
            let stem = |f: &str| f.strip_suffix(".png").unwrap_or(f).to_string();
            let px = o.mix.as_ref().map_or(o.size.clone(), |m| m.size.to_vec());
            // laid as its base is, whose texture coordinates it's drawn by
            return TexInfo { file: format!("{}-{nx}x{ny}-on-{}.png", stem(&o.file), stem(&b.file)), size: px.iter().zip([nx, ny]).map(|(s, n)| s * n).collect(), decal: false, mix: None, wrap_u: b.wrap_u, wrap_v: b.wrap_v, ..o };
        }
        if let Some((base, like)) = parse_coloured(name) {
            let b = self.get(base);
            return TexInfo { file: format!("{}-in-{like}.png", b.file.strip_suffix(".png").unwrap_or(&b.file)), ..b };
        }
        if let Some(c) = parse_composite(name) {
            let b = self.get(c.base);
            let o = self.get(c.over);
            let stem = |f: &str| f.strip_suffix(".png").unwrap_or(f).to_string();
            let tag = name.rsplit_once('@').map_or("", |x| x.1);
            return TexInfo {
                file: format!("{}+{}-{tag}.png", stem(&b.file), stem(&o.file)),
                size: b.size.iter().map(|x| x * 128u32.div_ceil(*x.max(&1)).max(1)).collect(),
                mix: b.mix.as_ref().map(|m| Mix { cover: m.cover, size: m.size.map(|x| x * 128u32.div_ceil(m.size[0].max(1)).max(1)) }),
                decal: false,
                ..b
            };
        }
        if let Some((base, tr)) = parse_transform(name) {
            let b = self.get(base);
            let stem = b.file.strip_suffix(".png").unwrap_or(&b.file).to_string();
            let tag = name.rsplit_once('@').map_or("", |x| x.1);
            let (w, h) = (b.size.first().copied().unwrap_or(0), b.size.get(1).copied().unwrap_or(0));
            return match tr {
                Transform::Swap => TexInfo { file: format!("{stem}-{tag}.png"), size: vec![h, w], wrap_u: b.wrap_v.clone(), wrap_v: b.wrap_u.clone(), mix: b.mix.as_ref().map(|m| Mix { cover: [m.cover[1], m.cover[0]], size: [m.size[1], m.size[0]] }), ..b },
                Transform::Tile(nx, ny) => {
                    let [laid, cover] = self.tiled(base, [nx, ny]);
                    TexInfo { file: format!("{stem}-{tag}.png"), size: vec![w * nx, h * ny], mix: b.mix.as_ref().map(|m| Mix { cover, size: [m.size[0] * laid[0], m.size[1] * laid[1]] }), ..b }
                }
            };
        }
        if let Some((base, part)) = parse_part(name) {
            let b = self.get(base);
            let file = format!("{}-{}.png", b.file.strip_suffix(".png").unwrap_or(&b.file), name.rsplit_once('@').map_or("", |x| x.1));
            let (w, side) = (b.size.first().copied().unwrap_or(0), crate::grow::SIDE as u32);
            let clamp = || "clamp".to_string();
            return match part {
                // as wide as the console holds, it's twice across a texture half as wide
                Part::Body(..) => TexInfo { file, size: vec![w, side], wrap_u: repeat(), wrap_v: repeat(), alpha: opaque(), mix: Some(Mix { cover: [(side / w.max(1)).max(1), 1], size: [side, side] }), ..b },
                Part::Laid(_, n) => TexInfo { file, size: vec![w, n], wrap_v: repeat(), alpha: opaque(), mix: None, ..b },
                Part::Edge(_, n) | Part::Foot(_, n) => TexInfo { file, size: vec![w, n], wrap_v: clamp(), alpha: "cutout".into(), decal: true, mix: None, ..b },
                Part::Strip => TexInfo { file, wrap_v: clamp(), decal: true, ..b },
                Part::Grown if !b.grows() => b,
                Part::Grown => {
                    let cover = [0, 1].map(|k| (side / b.size[k]).max(1));
                    TexInfo { file, wrap_u: repeat(), wrap_v: repeat(), mix: Some(Mix { cover, size: [side, side] }), ..b }
                }
            };
        }
        if let Some((base, r0, r1, mirror)) = parse_derived(name) {
            let b = self.get(base);
            let stem = b.file.strip_suffix(".png").unwrap_or(&b.file).to_string();
            return TexInfo {
                file: format!("{stem}-rows{r0}-{r1}.png"),
                size: b.size.first().map(|&w| vec![w, r1.saturating_sub(r0)]).unwrap_or_default(),
                wrap_v: if mirror { "mirror".into() } else { "repeat".into() },
                mix: b.mix.as_ref().map(|m| Mix { cover: [m.cover[0], 1], size: [m.size[0], r1.saturating_sub(r0) * b.finer()] }),
                ..b
            };
        }
        self.own.info(name).or_else(|| self.info.get(name).cloned()).unwrap_or_else(|| TexInfo::plain(name))
    }

    /// A texture's pixels (RGBA8, row 0 at the top), derived ones cut from their base.
    pub fn rgba(&self, name: &str) -> Option<(u32, u32, Vec<u8>)> {
        if let Some((base, over, of)) = parse_over(name) {
            let [nx, ny] = self.times(base, over, of);
            return Some(repeated(&self.rgba(over)?, nx, ny));
        }
        if let Some((base, like)) = parse_coloured(name) {
            return Some(crate::colours::recolour(&self.rgba(base)?, &self.rgba(like)?));
        }
        if let Some(c) = parse_composite(name) {
            let (bw, bh, bpx) = self.rgba(c.base)?;
            let (ow, oh, opx) = self.rgba(c.over)?;
            let k = 128u32.div_ceil(bw).max(1);
            let (w, h) = (bw * k, bh * k);
            let (c0, c1) = (c.cols[0].min(ow - 1) as f64, c.cols[1].min(ow) as f64);
            let cover = self.get(c.base).cover();
            let period = [w / (c.repeats.max(1) * cover[0]), h / (c.repeats.max(1) * cover[1])].map(|p| p.max(1) as f64);
            let mut out = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    let g = bilinear(bw, bh, &bpx, (x as f64 + 0.5) / k as f64 - 0.5, (y as f64 + 0.5) / k as f64 - 0.5);
                    // across: the strip's middle columns, there and back; along: its rows, repeating
                    let u = ((x as f64 + 0.5) % period[0]) / period[0] * 2.0;
                    let u = if u < 1.0 { u } else { 2.0 - u };
                    let ox = c0 + u * (c1 - 1.0 - c0);
                    let oy = ((y as f64 + 0.5) % period[1]) / period[1] * oh as f64 - 0.5;
                    let o = bilinear(ow, oh, &opx, ox, oy);
                    let a = (o[3] / 255.0 * c.opacity).clamp(0.0, 1.0);
                    for k in 0..3 {
                        let over = o[k] * c.tint[k] as f64 / 255.0;
                        out.push((g[k] * (1.0 - a) + over * a).round().clamp(0.0, 255.0) as u8);
                    }
                    out.push(255);
                }
            }
            return Some((w, h, out));
        }
        if let Some((base, tr)) = parse_transform(name) {
            let p = self.rgba(base)?;
            return Some(match tr {
                Transform::Swap => {
                    let (w, h, px) = p;
                    let out = (0..w).flat_map(|y| (0..h).map(move |x| ((x * w + y) * 4) as usize)).flat_map(|i| px[i..i + 4].to_vec());
                    (h, w, out.collect())
                }
                Transform::Tile(nx, ny) => {
                    let [[x, y], _] = self.tiled(base, [nx, ny]);
                    repeated(&p, x, y)
                }
            });
        }
        if let Some((base, part)) = parse_part(name) {
            let p = self.rgba(base)?;
            let h = p.1;
            let fits = |n: u32| (n <= h).then_some(n as usize);
            return Some(match part {
                Part::Body(r0, r1) => crate::grow::body(&p, r0 as usize, fits(r1)?),
                Part::Laid(r0, n) => crate::grow::laid(&p, r0 as usize, fits(r0 + n)? - r0 as usize),
                Part::Edge(cap, n) => crate::grow::strip(&p, cap as usize, fits(n)?, false),
                Part::Foot(cap, n) => crate::grow::strip(&p, cap as usize, fits(n)?, true),
                Part::Strip => p,
                Part::Grown => {
                    let b = self.get(base);
                    if !b.grows() {
                        return Some(p);
                    }
                    // two repeats of it down, so that a patch may be taken from over the join
                    let turned = |wrap: &str, i: usize, n: usize| if wrap == "mirror" && (i / n) % 2 == 1 { n - 1 - i % n } else { i % n };
                    let (w, h) = (p.0 as usize, p.1 as usize);
                    let (across, down) = (if b.wrap_u == "mirror" { 2 * w } else { w }, 2 * h);
                    let px = (0..down).flat_map(|y| (0..across).map(move |x| (x, y))).flat_map(|(x, y)| {
                        let i = (turned(&b.wrap_v, y, h) * w + turned(&b.wrap_u, x, w)) * 4;
                        [p.2[i], p.2[i + 1], p.2[i + 2], p.2[i + 3]]
                    });
                    crate::grow::ground(&(across as u32, down as u32, px.collect()), [across, if b.wrap_v == "mirror" { down } else { h }])
                }
            });
        }
        if let Some((base, r0, r1, _)) = parse_derived(name) {
            let (w, h, px) = self.rgba(base)?;
            let k = self.get(base).finer();
            let (r0, r1) = ((r0 * k).min(h), (r1 * k).min(h));
            if r1 <= r0 {
                return None;
            }
            return Some((w, r1 - r0, px[(r0 * w * 4) as usize..(r1 * w * 4) as usize].to_vec()));
        }
        if let Some(p) = self.own.picture(name) {
            return Some(p.clone());
        }
        decode_png(&std::fs::read(self.path(name)).ok()?)
    }

    /// A texture as PNG bytes, to go next to a level: the library's file, or a derived one made.
    pub fn png(&self, name: &str) -> Option<Vec<u8>> {
        if self.own.picture(name).is_some() || parse_over(name).is_some() || parse_coloured(name).is_some() || parse_composite(name).is_some() || parse_transform(name).is_some() || parse_part(name).is_some() || parse_derived(name).is_some() {
            let (w, h, px) = self.rgba(name)?;
            return Some(encode_png(w, h, &px));
        }
        std::fs::read(self.path(name)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mixed_picture_covers_several_repeats() {
        let dir = std::env::temp_dir().join(format!("ow_tex_mix_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // two repeats across of a 1 x 2 texture, drawn twice as fine down
        let px: Vec<u8> = (0..4u8).flat_map(|y| [0, 1u8].map(|x| [x * 100, y * 10, 0, 255])).flatten().collect();
        std::fs::write(dir.join("m.png"), encode_png(2, 4, &px)).unwrap();
        let info = r#"{"m": {"file": "m.png", "size": [1, 2], "wrap_u": "repeat", "wrap_v": "repeat", "alpha": "opaque", "opacity": 1.0, "cull": "back", "mix": {"cover": [2, 1], "size": [2, 4]}}}"#;
        std::fs::write(dir.join("textures.json"), info).unwrap();
        let lib = Library::load(&dir).unwrap();
        let t = lib.get("m");
        assert_eq!((t.uv([1.0, 1.0]), t.uv([2.0, 0.0])), ([0.5, 1.0], [1.0, 0.0]));
        // its second row is the picture's lower two
        let (w, h, px) = lib.rgba("m@1-2").unwrap();
        assert_eq!((w, h, px[1], px[5 + 4 * 2]), (2, 2, 20, 30));
        assert_eq!(lib.get("m@1-2").cover(), [2, 1]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn transforms_swap_and_tile_whole_textures() {
        let dir = std::env::temp_dir().join(format!("ow_tex_tr_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 2 wide, 1 tall: red then green; clamped across, repeating down
        std::fs::write(dir.join("s.png"), encode_png(2, 1, &[255, 0, 0, 255, 0, 255, 0, 255])).unwrap();
        let info = r#"{"s": {"file": "s.png", "size": [2, 1], "wrap_u": "clamp", "wrap_v": "repeat", "alpha": "opaque", "opacity": 1.0, "cull": "back"}}"#;
        std::fs::write(dir.join("textures.json"), info).unwrap();
        let lib = Library::load(&dir).unwrap();
        let (w, h, px) = lib.rgba("s@swap").unwrap();
        assert_eq!((w, h), (1, 2));
        assert_eq!((&px[0..3], &px[4..7]), (&[255u8, 0, 0][..], &[0u8, 255, 0][..]), "red above green");
        let i = lib.get("s@swap");
        assert_eq!((i.size.clone(), i.wrap_u.as_str(), i.wrap_v.as_str()), (vec![1, 2], "repeat", "clamp"));
        let (w, h, px) = lib.rgba("s@t1x2").unwrap();
        assert_eq!((w, h, px.len()), (2, 2, 16));
        assert_eq!(&px[8..11], &[255, 0, 0], "the second row repeats the first");
        assert_eq!(lib.get("s@t1x2").file, "s-t1x2.png");
        // a wall's middle rows of a swapped texture
        assert_eq!(lib.rgba("s@swap@1-2").unwrap().1, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn composites_are_the_base_with_the_overlay_drawn_over_it() {
        let dir = std::env::temp_dir().join(format!("ow_tex_comp_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a 2 x 2 grey base, and a 4 x 2 white overlay opaque in its middle two columns only
        std::fs::write(dir.join("g.png"), encode_png(2, 2, &[100u8, 100, 100, 255].repeat(4))).unwrap();
        let over: Vec<u8> = (0..2).flat_map(|_| (0..4).flat_map(|c| [255, 255, 255, if c == 1 || c == 2 { 255 } else { 0 }])).collect();
        std::fs::write(dir.join("o.png"), encode_png(4, 2, &over)).unwrap();
        let lib = Library::load(&dir).unwrap();
        let name = composite_name("g", "o", [200.0, 100.0, 0.0], 0.5, 1, [1, 3]);
        assert_eq!(name, "g+o@c86400-50-1-1-3");
        let (w, h, px) = lib.rgba(&name).unwrap();
        assert_eq!((w, h), (128, 128), "at least 128 across");
        // the middle columns, tinted, half over the grey: (100 + 200) / 2, (100 + 100) / 2, 100 / 2
        assert_eq!(&px[0..4], &[150, 100, 50, 255]);
        assert!(px.chunks(4).all(|c| c == [150, 100, 50, 255]), "the opaque middle covers the tile");
        assert_eq!(lib.get(&name).file, "g+o-c86400-50-1-1-3.png");
        assert!(lib.png(&name).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn derived_textures_are_rows_of_their_base() {
        let dir = std::env::temp_dir().join(format!("ow_tex_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 2 x 4, each row its own grey
        let px: Vec<u8> = (0..4u8).flat_map(|r| [r * 60, r * 60, r * 60, 255, r * 60, r * 60, r * 60, 255]).collect();
        std::fs::write(dir.join("t.png"), encode_png(2, 4, &px)).unwrap();
        let lib = Library::load(&dir).unwrap();
        assert_eq!(lib.rgba("t").unwrap(), (2, 4, px.clone()));
        let name = derived_name("t", 1, 3, true);
        let info = lib.get(&name);
        assert_eq!((info.file.as_str(), info.wrap_v.as_str()), ("t-rows1-3.png", "mirror"));
        let (w, h, mid) = lib.rgba(&name).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(mid, px[8..24].to_vec());
        assert_eq!(decode_png(&lib.png(&name).unwrap()).unwrap(), (2, 2, mid));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
