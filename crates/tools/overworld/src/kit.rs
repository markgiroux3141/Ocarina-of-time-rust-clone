//! The texture libraries, one per region, made from the clone's extracted scenes
//! (`extracted/scenes/overworld/<scene>/<scene>.glb`, written by `oot_extract`): each render
//! material's image as `<prefix><role>.png`, and `textures.json` with its wrap per axis (the glb's
//! samplers), alpha (`n64_blend`), translucent opacity (`baseColorFactor[3]`) and culling
//! (`n64_cull`). The decomp's scene XMLs name no textures, so the glb is the only source. Each
//! region has its own prefix (Kokiri Forest `kf_`, Kakariko `kak_`...), so the libraries never
//! clash and a level can draw from several.
//!
//! The regions (`REGIONS`) are the overworld scenes, each described by its kit manifest
//! (`kit/<region>.json`): its label, its source, its pieces (`pieces.rs`) and its `textures`:
//! materials are named `room_<r>_<opa|xlu>_mat<N>`; N picks the role from `roles`, which were read
//! off the textures and where the scene uses them (a material without one is `mat<N>`). N follows
//! the extractor's order, so the roles a theme uses are `checked` against their known size and
//! wrap: if a new extraction reorders them, the export fails instead of mixing textures up.
//! The Market Entrance (`entra`) has no region: it's drawn from prerendered backgrounds.

use crate::textures::TexInfo;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The overworld regions, in the order the editor lists them: each a kit manifest
/// `kit/<region>.json` (its scene is the manifest's source).
pub const REGIONS: [&str; 36] = [
    "kokiri",
    "lost_woods",
    "sacred_meadow",
    "hyrule_field",
    "lon_lon",
    "lon_lon_buildings",
    "hyrule_castle",
    "kakariko",
    "graveyard",
    "dm_trail",
    "dm_crater",
    "goron_city",
    "zora_river",
    "zora_domain",
    "zora_fountain",
    "lake_hylia",
    "gerudo_valley",
    "gerudo_fortress",
    "wasteland",
    "colossus",
    "deku_tree",
    "dodongos_cavern",
    "jabu_jabu",
    "forest_temple",
    "fire_temple",
    "water_temple",
    "shadow_temple",
    "spirit_temple",
    "well",
    "ice_cavern",
    "training_ground",
    "ganons_castle",
    "royal_tomb",
    "grotto",
    "temple_of_time",
    "fairy_fountain",
];

/// Where the kit manifests are.
pub fn manifest_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("kit")
}

/// A region's kit manifest.
pub fn manifest_path(region: &str) -> PathBuf {
    manifest_dir().join(format!("{region}.json"))
}

/// A region's texture library: where it comes from, its prefix, its material roles, the roles its
/// theme draws with (role, width, height, wrap u, wrap v), checked on every export.
#[derive(Debug, Clone)]
pub struct SceneTextures {
    /// The region (and its theme's name).
    pub theme: String,
    pub label: String,
    pub glb: String,
    pub prefix: String,
    pub roles: Vec<String>,
    pub checked: Vec<(String, u32, u32, String, String)>,
    /// Roles drawn opaque whatever the scene's blend says: intensity-alpha textures whose alpha
    /// is their brightness, which the extract marks cut-out (Hyrule Castle's bricks).
    pub opaque: Vec<String>,
}

#[derive(Deserialize)]
struct ManifestHead {
    name: String,
    label: String,
    source: crate::pieces::Source,
    textures: TexturesDef,
}

/// A manifest's `textures`.
#[derive(Debug, Clone, Deserialize)]
pub struct TexturesDef {
    pub prefix: String,
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub checked: Vec<(String, u32, u32, String, String)>,
    #[serde(default)]
    pub opaque: Vec<String>,
}

impl SceneTextures {
    /// Material N's role: its name in `roles`, or `mat<N>`.
    pub fn role(&self, n: usize) -> String {
        match self.roles.get(n).filter(|r| !r.is_empty()) {
            Some(r) => r.clone(),
            None => format!("mat{n}"),
        }
    }

    /// The library's name for a role.
    pub fn texture(&self, role: &str) -> String {
        format!("{}{role}", self.prefix)
    }

    /// The game's scene it was cut from (its glb's name: spot07 for Zora's Domain).
    pub fn game_scene(&self) -> Option<String> {
        Path::new(&self.glb).file_stem().map(|s| s.to_string_lossy().into_owned())
    }
}

/// A region's texture library, read from its manifest now (`scenes` reads them once).
pub fn load_scene(region: &str) -> Result<SceneTextures, String> {
    let p = manifest_path(region);
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let m: ManifestHead = serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))?;
    if m.name != region {
        return Err(format!("{}: its name is {:?}", p.display(), m.name));
    }
    let mut seen = std::collections::BTreeSet::new();
    for r in m.textures.roles.iter().filter(|r| !r.is_empty()) {
        if !seen.insert(r) {
            return Err(format!("{}: role {r:?} is given to two materials", p.display()));
        }
    }
    Ok(SceneTextures {
        theme: m.name,
        label: m.label,
        glb: m.source.glb,
        prefix: m.textures.prefix,
        roles: m.textures.roles,
        checked: m.textures.checked,
        opaque: m.textures.opaque,
    })
}

/// Every region whose manifest reads, in `REGIONS` order (read once; one that doesn't read is
/// left out, with a message on stderr).
pub fn scenes() -> &'static [SceneTextures] {
    static SCENES: OnceLock<Vec<SceneTextures>> = OnceLock::new();
    SCENES.get_or_init(|| {
        REGIONS
            .iter()
            .filter_map(|r| match load_scene(r) {
                Ok(sc) => Some(sc),
                Err(e) => {
                    eprintln!("warning: region {r}: {e}");
                    None
                }
            })
            .collect()
    })
}

/// The region whose library a theme draws from.
pub fn scene(theme: &str) -> Option<&'static SceneTextures> {
    scenes().iter().find(|s| s.theme == theme)
}

/// A region's label ("Kakariko Village"), or the region's own name if its manifest doesn't read.
pub fn label(region: &str) -> String {
    if region == crate::own::OWN {
        return "Your own".into();
    }
    scene(region).map_or(region.to_string(), |s| s.label.clone())
}

/// The collision role a scene's surface type has unless its manifest says otherwise: an exit
/// (doorways too: a manifest calls a house's `door`), a wall type's (ladders, vines, crawlspaces,
/// ledges Link may not grab), a pit (FLOOR_PROPERTY_12), else its footstep sound's.
pub fn default_role(st: &Value) -> &'static str {
    let n = |k: &str| st[k].as_u64().unwrap_or(0);
    if n("exit_index") > 0 {
        return "exit";
    }
    match n("wall_type") {
        1 => return "wall_nograb",
        2 => return "ladder",
        3 => return "ladder_top",
        4 => return "vines",
        5 => return "crawl",
        _ => {}
    }
    if n("floor_property") == 12 {
        return "void";
    }
    // SURFACE_SFX_OFFSET_*: dirt, sand, stone, jabu, shallow water, deep water, tall grass, lava,
    // grass, bridge, wood, soft dirt, ice, carpet
    match n("sfx_type") {
        0 | 7 | 11 => "dirt",
        1 => "sand",
        2 | 3 | 12 => "stone",
        6 => "tall_grass",
        9 => "planks",
        10 | 13 => "wood",
        _ => "ground",
    }
}

/// A glb's JSON and binary chunk.
pub fn read_glb(bytes: &[u8]) -> Result<(Value, &[u8]), String> {
    let u32_at = |i: usize| -> Result<usize, String> {
        bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("glb: truncated".to_string())
    };
    if bytes.get(0..4) != Some(b"glTF") {
        return Err("not a glb".into());
    }
    let jlen = u32_at(12)?;
    if bytes.get(16..20) != Some(b"JSON") {
        return Err("glb: the first chunk isn't JSON".into());
    }
    let json: Value = serde_json::from_slice(bytes.get(20..20 + jlen).ok_or("glb: truncated JSON")?).map_err(|e| format!("glb JSON: {e}"))?;
    let b0 = 20 + jlen;
    let blen = u32_at(b0)?;
    if bytes.get(b0 + 4..b0 + 8) != Some(b"BIN\0") {
        return Err("glb: no binary chunk".into());
    }
    Ok((json, bytes.get(b0 + 8..b0 + 8 + blen).ok_or("glb: truncated binary chunk")?))
}

fn wrap(code: Option<u64>) -> &'static str {
    match code {
        Some(33648) => "mirror",
        Some(33071) => "clamp",
        _ => "repeat",
    }
}

/// Writes a scene's library into `out` from its glb. Returns the number of textures.
pub fn export(sc: &SceneTextures, glb: &Path, out: &Path) -> Result<usize, String> {
    let bytes = std::fs::read(glb).map_err(|e| format!("{}: {e}", glb.display()))?;
    let (j, bin) = read_glb(&bytes)?;
    let arr = |k: &str| j[k].as_array().cloned().unwrap_or_default();
    let (mats, texs, samplers, images, views) = (arr("materials"), arr("textures"), arr("samplers"), arr("images"), arr("bufferViews"));
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut lib: BTreeMap<String, TexInfo> = BTreeMap::new();
    let mut own = BTreeMap::new(); // each before its second texture is mixed in
    for (mi, m) in mats.iter().enumerate() {
        let ex = &m["extras"];
        let Some(blend) = ex["n64_blend"].as_str() else { continue }; // collision materials have none
        let name = m["name"].as_str().unwrap_or("");
        let Some(n) = name.rsplit("mat").next().and_then(|s| s.parse::<usize>().ok()) else { continue };
        let role = sc.role(n);
        let pbr = &m["pbrMetallicRoughness"];
        let Some(ti) = pbr["baseColorTexture"]["index"].as_u64() else { continue };
        // a texture's PNG, and how it wraps
        let texture = |ti: usize| -> Result<(&[u8], [String; 2]), String> {
            let t = texs.get(ti).ok_or(format!("{name}: no texture {ti}"))?;
            let s = t["sampler"].as_u64().map(|i| &samplers[i as usize]);
            let img = &images[t["source"].as_u64().ok_or(format!("{name}: texture without an image"))? as usize];
            let v = &views[img["bufferView"].as_u64().ok_or(format!("{name}: image without a buffer view"))? as usize];
            let (off, len) = (v["byteOffset"].as_u64().unwrap_or(0) as usize, v["byteLength"].as_u64().unwrap_or(0) as usize);
            let png = bin.get(off..off + len).ok_or(format!("{name}: image outside the binary chunk"))?;
            Ok((png, ["wrapS", "wrapT"].map(|k| wrap(s.and_then(|s| s[k].as_u64())).into())))
        };
        let (png, wraps) = texture(ti as usize)?;
        if png.get(1..4) != Some(b"PNG") {
            return Err(format!("{name}: image isn't a PNG"));
        }
        let (w, h) = (u32::from_be_bytes([png[16], png[17], png[18], png[19]]), u32::from_be_bytes([png[20], png[21], png[22], png[23]]));
        let forced = sc.opaque.contains(&role);
        let alpha = if forced {
            "opaque"
        } else if blend.starts_with("Cutout") {
            "cutout"
        } else if blend == "Translucent" {
            "blend"
        } else {
            "opaque"
        };
        let opacity = if alpha == "blend" { pbr["baseColorFactor"][3].as_f64().unwrap_or(1.0) } else { 1.0 };
        let mut info = TexInfo {
            file: format!("{}{role}.png", sc.prefix),
            size: vec![w, h],
            wrap_u: wraps[0].clone(),
            wrap_v: wraps[1].clone(),
            alpha: alpha.into(),
            opacity: (opacity * 10000.0).round() / 10000.0,
            cull: if ex["n64_cull"].as_str() == Some("None") { "none".into() } else { "back".into() },
            decal: ex["n64_decal"].as_bool() == Some(true),
            mix: None,
        };
        own.insert(role.to_string(), info.clone());
        // with its second texture mixed in, as the original draws it
        let mut made = None;
        if mixes(ex) {
            let second = ex["n64_texture1"].as_u64().ok_or(format!("{}: {name} doesn't say what its second texture is: extract the scenes again (ootx extract --only scenes)", sc.glb))?;
            let share = u8::from_str_radix(ex["n64_env"].as_str().and_then(|e| e.get(7..9)).unwrap_or("80"), 16).unwrap_or(0x80) as f64 / 255.0;
            if let Some(lay) = lay_of(&j, bin, mi)? {
                let layer = |(png, wrap): (&[u8], [String; 2])| crate::textures::decode_png(png).map(|(w, h, px)| Layer { w, h, px, wrap }).ok_or(format!("{name}: bad PNG"));
                let alpha = ex["n64_combiner"].as_str().and_then(|c| c.split(" | ").nth(1)).is_some_and(|a| a.starts_with("(Texel1 - Texel0)"));
                let (mix, wraps, px) = mix_layers(&layer((png, wraps))?, &layer(texture(second as usize)?)?, lay, share, alpha);
                made = Some((mix.size[0], mix.size[1], px));
                [info.wrap_u, info.wrap_v] = wraps.map(String::from);
                info.mix = Some(mix);
            }
        }
        // forced opaque: the alpha goes too, so nothing that reads the PNG cuts it out
        if forced {
            made = made.or_else(|| crate::textures::decode_png(png));
            made.iter_mut().for_each(|(_, _, px)| px.chunks_mut(4).for_each(|c| c[3] = 255));
        }
        let bytes = match made {
            Some((w, h, px)) => crate::textures::encode_png(w, h, &px),
            None => png.to_vec(),
        };
        std::fs::write(out.join(&info.file), bytes).map_err(|e| format!("{}: {e}", out.display()))?;
        lib.insert(format!("{}{role}", sc.prefix), info);
    }
    for (role, w, h, wu, wv) in &sc.checked {
        let (role, w, h) = (role.as_str(), *w, *h);
        let p = &sc.prefix;
        let t = own.get(role).ok_or(format!("{} has no material for {role}: has the extraction changed?", sc.glb))?;
        if t.size != [w, h] || &t.wrap_u != wu || &t.wrap_v != wv {
            return Err(format!(
                "{p}{role} is {:?} {}/{}, expected [{w}, {h}] {wu}/{wv}: the extraction's material order changed, so the {} roles need updating",
                t.size, t.wrap_u, t.wrap_v, sc.theme
            ));
        }
    }
    let json = serde_json::to_string_pretty(&lib).map_err(|e| e.to_string())?;
    std::fs::write(out.join("textures.json"), json).map_err(|e| format!("{}: {e}", out.display()))?;
    // textures of roles since renamed
    let files: std::collections::BTreeSet<&str> = lib.values().map(|t| t.file.as_str()).collect();
    for e in std::fs::read_dir(out).map_err(|e| format!("{}: {e}", out.display()))?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with(sc.prefix.as_str()) && name.ends_with(".png") && !files.contains(name.as_str()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    Ok(lib.len())
}

/// How many repeats a mixed picture may cover, and how large it may be.
const MAX_COVER: u32 = 16;
const MAX_PICTURE: u32 = 1024;

/// Whether a material mixes its two textures by a fixed share: (TEXEL1 - TEXEL0) x ENV_ALPHA + TEXEL0.
fn mixes(extras: &Value) -> bool {
    extras["n64_combiner"].as_str().is_some_and(|c| c.starts_with("(Texel1 - Texel0) * EnvAlpha + Texel0")) && extras["n64_texture1_used"].as_bool() == Some(true)
}

/// How a material's second texture lies on its first: repeats of it for one of the first's, as a
/// power of two (3: eight times finer; -2: four times larger), and where it starts, across and down.
type Lay = [(i32, f64); 2];

/// Reads a `Lay` from the corners of the triangles drawn with material `mi`: both textures have
/// their own coordinates there. The one most of the surface has, as a few materials are laid by hand.
fn lay_of(j: &Value, bin: &[u8], mi: usize) -> Result<Option<Lay>, String> {
    let mut seen: [BTreeMap<(i32, i64), f64>; 2] = Default::default();
    for prim in j["meshes"].as_array().into_iter().flatten().flat_map(|m| m["primitives"].as_array().into_iter().flatten()) {
        if prim["material"].as_u64() != Some(mi as u64) {
            continue;
        }
        let at = |k: &str| prim["attributes"][k].as_u64().map(|a| a as usize);
        let (Some(pos), Some(a0), Some(a1)) = (at("POSITION"), at("TEXCOORD_0"), at("TEXCOORD_1")) else { continue };
        let (pos, u0, u1) = (crate::pieces::accessor(j, bin, pos, 3)?, crate::pieces::accessor(j, bin, a0, 2)?, crate::pieces::accessor(j, bin, a1, 2)?);
        let corners: Vec<usize> = match prim["indices"].as_u64() {
            Some(i) => crate::pieces::accessor(j, bin, i as usize, 1)?.iter().map(|&x| x as usize).collect(),
            None => (0..pos.len() / 3).collect(),
        };
        for t in corners.chunks_exact(3) {
            let p = |k: usize, c: usize| pos[3 * t[k] + c];
            let (e, f) = ([0, 1, 2].map(|c| p(1, c) - p(0, c)), [0, 1, 2].map(|c| p(2, c) - p(0, c)));
            let area = (e[1] * f[2] - e[2] * f[1]).hypot(e[2] * f[0] - e[0] * f[2]).hypot(e[0] * f[1] - e[1] * f[0]);
            for (c, seen) in seen.iter_mut().enumerate() {
                let span = |u: &[f64]| {
                    let x = [0, 1, 2].map(|k| u[2 * t[k] + c]);
                    x.iter().cloned().fold(f64::MIN, f64::max) - x.iter().cloned().fold(f64::MAX, f64::min)
                };
                let (s0, s1) = (span(&u0), span(&u1));
                if s0 < 1e-4 || s1 < 1e-5 {
                    continue;
                }
                let k = (s1 / s0).log2().round().clamp(-4.0, 5.0) as i32;
                let from = (u1[2 * t[0] + c] - 2f64.powi(k) * u0[2 * t[0] + c]).rem_euclid(1.0);
                // to the 64th: no texture here is finer
                *seen.entry((k, (from * 64.0).round() as i64 % 64)).or_default() += area;
            }
        }
    }
    let most = |m: &BTreeMap<(i32, i64), f64>| m.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(&(k, from), _)| (k, from as f64 / 64.0));
    Ok(most(&seen[0]).zip(most(&seen[1])).map(|(a, b)| [a, b]))
}

/// A decoded texture, sampled as the console filters it.
struct Layer {
    w: u32,
    h: u32,
    px: Vec<u8>,
    wrap: [String; 2],
}

impl Layer {
    /// At (u, v) in its own repeats, v down.
    fn at(&self, u: f64, v: f64) -> [f64; 4] {
        let texel = |i: i64, n: u32, wrap: &str| {
            let n = n as i64;
            match wrap {
                "clamp" => i.clamp(0, n - 1),
                "mirror" => {
                    let k = i.rem_euclid(2 * n);
                    if k < n { k } else { 2 * n - 1 - k }
                }
                _ => i.rem_euclid(n),
            }
        };
        let (x, y) = (u * self.w as f64 - 0.5, v * self.h as f64 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let get = |dx: i64, dy: i64| {
            let k = ((texel(y0 as i64 + dy, self.h, &self.wrap[1]) * self.w as i64 + texel(x0 as i64 + dx, self.w, &self.wrap[0])) * 4) as usize;
            [0, 1, 2, 3].map(|c| self.px[k + c] as f64)
        };
        let (a, b, c, d) = (get(0, 0), get(1, 0), get(0, 1), get(1, 1));
        [0, 1, 2, 3].map(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }
}

/// How many of the first texture's repeats it takes before both are back where they began, along
/// one side, and how that side of the picture wraps.
fn cover(first: &str, second: &str, (k, from): (i32, f64)) -> (u32, &'static str) {
    if first == "clamp" {
        return (1, "clamp"); // it never comes to a second repeat
    }
    if first == "mirror" && second == "mirror" && k == 0 && from == 0.0 {
        return (1, "mirror");
    }
    let whole = |p: u32| {
        let q = p as f64 * 2f64.powi(k);
        q.fract() == 0.0 && (second != "mirror" || q % 2.0 == 0.0)
    };
    let p = [1, 2, 4, 8, MAX_COVER].into_iter().find(|&p| whole(p) && (first != "mirror" || p % 2 == 0));
    (p.unwrap_or(MAX_COVER), "repeat")
}

/// The two in one picture, `share` of the second over the first (its alpha too if `alpha`), and how
/// it covers and wraps.
fn mix_layers(first: &Layer, second: &Layer, lay: Lay, share: f64, alpha: bool) -> (crate::textures::Mix, [&'static str; 2], Vec<u8>) {
    let sides = [0, 1].map(|c| cover(&first.wrap[c], &second.wrap[c], lay[c]));
    // texels for a repeat of the first: as fine as the finer of the two
    let side = |c: usize, a: u32, b: u32| {
        let mut n = a.max((b as f64 * 2f64.powi(lay[c].0)) as u32);
        while n * sides[c].0 > MAX_PICTURE && n > a {
            n /= 2;
        }
        n
    };
    let each = [side(0, first.w, second.w), side(1, first.h, second.h)];
    let size = [each[0] * sides[0].0, each[1] * sides[1].0];
    let mut px = Vec::with_capacity((size[0] * size[1] * 4) as usize);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let (u, v) = ((x as f64 + 0.5) / each[0] as f64, (y as f64 + 0.5) / each[1] as f64);
            let a = first.at(u, v);
            let b = second.at(u * 2f64.powi(lay[0].0) + lay[0].1, v * 2f64.powi(lay[1].0) + lay[1].1);
            for c in 0..4 {
                let s = if c < 3 || alpha { share } else { 0.0 };
                px.push((a[c] + (b[c] - a[c]) * s).round().clamp(0.0, 255.0) as u8);
            }
        }
    }
    (crate::textures::Mix { cover: [sides[0].0, sides[1].0], size }, [sides[0].1, sides[1].1], px)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the clone's extract (git-ignored ROM data): skipped without it.
    #[test]
    fn every_region_manifest_reads() {
        for r in REGIONS {
            let sc = load_scene(r).unwrap_or_else(|e| panic!("{e}"));
            assert!(sc.prefix.ends_with('_') && !sc.label.is_empty(), "{r}");
        }
        let prefixes: std::collections::BTreeSet<&str> = scenes().iter().map(|s| s.prefix.as_str()).collect();
        assert_eq!(prefixes.len(), REGIONS.len(), "two regions share a prefix");
    }

    #[test]
    fn the_kokiri_library_comes_out_of_the_extracted_scene() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let glb = root.join("extracted/scenes/overworld/spot04/spot04.glb");
        if !glb.exists() {
            eprintln!("skipping: no {}", glb.display());
            return;
        }
        let out = std::env::temp_dir().join(format!("ow_kit_test_{}", std::process::id()));
        let sc = load_scene("kokiri").unwrap();
        let n = export(&sc, &glb, &out).unwrap();
        assert_eq!(n, sc.roles.len());
        let lib = crate::textures::Library::load(&out).unwrap();
        assert_eq!(lib.get("kf_water").alpha, "blend");
        assert!((lib.get("kf_water").opacity - 0.3882).abs() < 1e-3);
        assert_eq!(lib.get("kf_forest_foliage").alpha, "cutout");
        // the old Blender export read these as clamp; the glb says mirror
        assert_eq!((lib.get("kf_stone_top").wrap_u.as_str(), lib.get("kf_stone_top").wrap_v.as_str()), ("mirror", "mirror"));
        assert_eq!(lib.rgba("kf_cliff").unwrap().0, 32);
        // the ground is its camo with the detail texture, eight times finer, mixed in
        let (g, w) = (lib.get("kf_ground"), lib.rgba("kf_ground").unwrap().0);
        assert_eq!((g.size.clone(), g.mix.as_ref().unwrap().cover, w), (vec![32, 32], [1, 1], 256));
        // the dirt path's decals and the door shadows are drawn as decals; the ground isn't
        assert!(lib.get("kf_dirt_strip").decal && lib.get("kf_shadow").decal && !lib.get("kf_ground").decal);
        let _ = std::fs::remove_dir_all(&out);
    }

    /// Needs the clone's extract: skipped without it.
    #[test]
    fn the_kakariko_library_comes_out_of_the_extracted_scene() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let sc = load_scene("kakariko").unwrap();
        let glb = root.join(&sc.glb);
        if !glb.exists() {
            eprintln!("skipping: no {}", glb.display());
            return;
        }
        let out = std::env::temp_dir().join(format!("ow_kit_kak_test_{}", std::process::id()));
        let n = export(&sc, &glb, &out).unwrap();
        assert_eq!(n, sc.roles.len());
        let lib = crate::textures::Library::load(&out).unwrap();
        // the mountain wall's grassy top is cut out: the skyline
        assert_eq!(lib.get("kak_mountain").alpha, "cutout");
        assert_eq!(lib.get("kak_brick").alpha, "opaque");
        // both grounds have their detail mixed in, finer than the camo
        for g in ["kak_ground", "kak_ground_light"] {
            assert!(lib.get(g).mix.as_ref().is_some_and(|m| m.size[0] > 32), "{g}: {:?}", lib.get(g).mix);
        }
        assert_ne!(lib.rgba("kak_ground").unwrap().2, lib.rgba("kak_ground_light").unwrap().2);
        let _ = std::fs::remove_dir_all(&out);
    }

    fn flat(w: u32, h: u32, wrap: &str, of: impl Fn(u32, u32) -> u8) -> Layer {
        let px = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| [of(x, y), of(x, y), of(x, y), 255]).collect();
        Layer { w, h, px, wrap: [wrap.into(), wrap.into()] }
    }

    #[test]
    fn a_second_texture_four_times_larger_covers_four_repeats() {
        let brick = flat(8, 8, "repeat", |x, _| if x == 0 { 0 } else { 200 });
        let stain = flat(16, 16, "repeat", |x, _| if x < 8 { 0 } else { 100 });
        let (mix, wraps, px) = mix_layers(&brick, &stain, [(-2, 0.0), (0, 0.0)], 0.5, false);
        assert_eq!((mix.cover, mix.size, wraps), ([4, 1], [32, 16], ["repeat", "repeat"]));
        // the same column of the brick in its first repeat and its third: lit differently
        let red = |x: usize| px[(3 * 32 + x) * 4];
        assert_eq!((red(4), red(20)), (100, 150));
        // a finer one needs no more than one; a mirrored one comes back after two
        assert_eq!(cover("repeat", "repeat", (3, 0.25)), (1, "repeat"));
        assert_eq!(cover("mirror", "repeat", (0, 0.0)), (2, "repeat"));
        assert_eq!(cover("mirror", "mirror", (0, 0.0)), (1, "mirror"));
        assert_eq!(cover("repeat", "mirror", (0, 0.0)), (2, "repeat"));
        assert_eq!(cover("clamp", "repeat", (-3, 0.0)), (1, "clamp"));
    }
}
