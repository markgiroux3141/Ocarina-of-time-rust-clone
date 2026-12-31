//! A place's shape as the level builder exports it (`level.json` and its `textures/`): its rooms and
//! their collision. Started as a copy of the port's reader (`oot_import::level`).
//!
//! The export is engine-neutral: x east, y north, z up, triangles counter-clockwise from the
//! front, per-corner UVs with v up, baked vertex colours (0-255) and, per triangle, a material
//! (a texture with its wrap, alpha and culling) and a collision surface role. Here:
//! - Positions become the game's (x, z, -y): a rotation, so windings stay counter-clockwise.
//! - Each material becomes a `Material` drawing TEXEL0 x SHADE (colour and alpha): unlit, the
//!   baked colours as shade, as the game's own rooms draw. Opaque and cutout materials go in
//!   the room's OPA list, translucent ones (water, at their opacity) in the XLU list.
//! - Surface roles become Kokiri Forest's own surface types (`ROLES`). Water surfaces are not
//!   collision: each pond becomes a water box at its surface.
//! - Objects marked `"render": false` (kit pieces' collision meshes) are collision only, and
//!   materials marked `"decal"` (door shadows) draw in the decal depth mode, as spot04's do.
//! - Scene cameras (`cameras`): a crawlspace's line becomes a `CAM_SET_CRAWLSPACE` bg camera
//!   after a `CAM_SET_NORMAL0` one at index 0 (every other floor's), and a surface role
//!   `<role>#k` calls for bg camera k from its floor, as spot04's crawlspace floor does.
//! - A material with a second texture (`file2`, the ground under a dirt path) blends it in by the
//!   vertices' weights (the object's `alpha`), two cycles as Kokiri's own ground:
//!   (TEXEL1 - TEXEL0) x SHADE_ALPHA + TEXEL0, then x SHADE.
//! - A material with `"scroll": [u, v]` flows: so many 256ths of its picture an update, right and
//!   down. Up to eight different ones, on segments 8 to 15 as the original's scenes have theirs.
//!
//! - `flames` are its fires and what smokes (`crate::flames`): each `{"at": [x, y, z], "high": 40}`,
//!   with `wide`, `tongues`, `inner` and `outer` (colours), `room`, and `"kind": "smoke"` with `thick` and `drift`.
//!
//! - A place of several rooms has them all here, each object with its `room` (0 left out). Each
//!   becomes a room of its own with only the textures it uses; their collision is one, as the
//!   original's scenes have it, and their ponds are only there for whoever is in that room.
//!
//! The game's collision has at most 8192 vertices (13 bits); a place of one's own may have 65536
//! (`eng_collision::collision`), and as many triangles. More are refused.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use eng_collision::collision::{CollisionBuilder, CollisionHeader};
use eng_gfx::combiner::{self, Combiner};
use eng_gfx::texture::{DecodedImage, WrapMode};
use eng_gfx::{Batch, BlendMode, CullMode, DrawList, Material, NO_BONE, TextureImage, TextureSlot, Vertex};
use glam::{Vec2, Vec3};
use serde_json::Value;

use crate::scene::{EntryMesh, RoomData, ShapeKind};

/// Collision surface roles -> surface type words, from Kokiri Forest (spot04's collision,
/// with the bg camera index cleared: custom levels have no bg cameras). Word 1's low nibble is
/// the footstep sound (SURFACE_SFX_TYPE: 0 dirt, 2 stone, 8 grass, 9 bridge, 10 wood); bit 17
/// lets the hookshot hold.
pub const ROLES: [(&str, u32, u32); 19] = [
    // spot04 surface 10: grass footsteps
    ("ground", 0x0000_0000, 0x0000_0FC8),
    // ledges Link may grab
    ("wall", 0x0000_0000, 0x0000_0FC8),
    // spot04 surface 14: WALL_TYPE 1, no ledge grab (the edge of the world's cliffs)
    ("wall_nograb", 0x0020_0000, 0x0000_0FC8),
    // spot04 surface 15: WALL_TYPE 4, climbable vines
    ("vines", 0x0080_0000, 0x0000_0FCA),
    // kit pieces (crates/tools/overworld/kit/kokiri.json maps spot04's types to these)
    // spot04 13: the dirt path, dirt footsteps
    ("dirt", 0x0000_0000, 0x0000_0FC0),
    // 27: the stepping stones
    ("stone", 0x0000_0000, 0x0000_0FC2),
    // sand footsteps (the desert's, Gerudo's): kit pieces from those regions
    ("sand", 0x0000_0000, 0x0000_0FC1),
    // 20: the floor inside the hedge's tall grass (tall-grass footsteps)
    ("tall_grass", 0x0000_0000, 0x0000_0FC6),
    // 28: the log walkways' planks
    ("planks", 0x0000_0000, 0x0000_0FC9),
    // 0, 23: houses and stumps
    ("wood", 0x0000_0000, 0x0000_0FCA),
    // 29: the training ground's fences (the hookshot holds)
    ("fence", 0x0000_0000, 0x0002_0FCA),
    // 26 and 25: Link's ladder (WALL_TYPE 2) and its top (3)
    ("ladder", 0x0040_0000, 0x0002_0FCA),
    ("ladder_top", 0x0060_0000, 0x0000_0FCA),
    // ground round a hole one is meant to go down: floor property 9, so that Link neither jumps
    // across it nor catches hold of its edge, however fast he comes
    ("brink", 0x2400_0000, 0x0000_0FC8),
    // 32: the crawlspace's mouths (WALL_TYPE 5)
    ("crawl", 0x00A0_0000, 0x0000_0FCA),
    // 44: the crawlspace's floor (its bg camera, the crawlspace's line, comes from `#k`)
    ("crawl_floor", 0x0000_0000, 0x0000_0FCA),
    // doorways (spot04 1 to 7) and exits (22, 24): plain floor until levels load through
    // Play_Init, as an exit in the spikes' view stops on a black screen
    ("door", 0x0000_0000, 0x0000_0FC8),
    ("exit", 0x0000_0000, 0x0000_0FCA),
    // a pit's floor: FLOOR_PROPERTY_12, the void (Player_HandleExitsAndVoids voids Link out as he
    // falls onto it), as the game's bottomless pits
    ("void", 0x3000_0000, 0x0000_0FC8),
];

/// And as many triangles: a triangle's number is 16 bits.
pub const MAX_COLLISION_VERTICES: usize = 1 << 16;

/// A place's shape.
pub struct Model {
    pub name: String,
    /// By number. One that was taken out of the middle is there with nothing in it.
    pub rooms: Vec<RoomData>,
    pub collision: CollisionHeader,
    /// Where Link starts unless the place says: feet position and facing (the game's angle).
    pub start: (Vec3, i16),
    pub triangles: usize,
    pub notes: Vec<String>,
    /// The original's scene its theme was cut from (`spot07`), and how the level says it plays:
    /// what the place is like when it doesn't say.
    pub theme: Option<String>,
    pub plays: Dynamics,
    /// How its flowing materials flow: 256ths of a picture an update, by segment from 8.
    pub scrolls: Vec<[i32; 2]>,
    /// Its fires and what smokes (`crate::flames`).
    pub flames: Vec<crate::flames::Flame>,
    /// What stands in it many times over (`crate::copies`).
    pub copies: Vec<crate::copies::Copies>,
    /// Each copy of it has a colour of its own.
    pub tinted: bool,
}

/// How many ways of flowing a place's materials can have between them (segments 8 to 15).
const MAX_SCROLLS: usize = 8;

/// How a level plays (`level.json`'s `game`, the editor's Level settings), for what its place
/// leaves out: the scene it starts from, and changes to that.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dynamics {
    /// The scene file (spot17) it starts from; its theme's scene if `None`.
    pub start_from: Option<String>,
    /// Another scene's music and nature ambience, or "none" for silence.
    pub music: Option<String>,
    /// A hot room (`ROOM_ENV_HOT`: the heat timer), or not.
    pub hot: Option<bool>,
    /// The sky drawn (the room's skybox on), or not.
    pub sky: Option<bool>,
    /// The clock running (the room's time speed), or stopped.
    pub clock: Option<bool>,
}

impl Dynamics {
    fn read(j: &Value) -> Dynamics {
        let s = |k: &str| j[k].as_str().filter(|s| !s.is_empty()).map(str::to_string);
        Dynamics { start_from: s("start_from"), music: s("music"), hot: j["hot"].as_bool(), sky: j["sky"].as_bool(), clock: j["clock"].as_bool() }
    }
}

/// `ROOM_ENV_HOT` (`room.h`): a hot room's `environmentType` (`behaviorType2`).
pub const ROOM_ENV_HOT: u8 = 3;

/// The time speed a running clock gets where its start's stands still: the overworld's
/// (Kokiri Forest's room header, `SCENE_CMD_TIME_SETTINGS(0xFF, 0xFF, 10)`).
pub const CLOCK_SPEED: u8 = 10;

fn game(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

fn wrap(s: &str) -> WrapMode {
    match s {
        "clamp" => WrapMode::Clamp,
        "mirror" => WrapMode::Mirror,
        _ => WrapMode::Repeat,
    }
}

/// TEXEL0 x SHADE, colour and alpha, one cycle; with a second texture, TEXEL1 blended over TEXEL0
/// by SHADE_ALPHA, then x SHADE, alpha one (two cycles).
pub(crate) fn material(texture: usize, texture2: Option<usize>, wrap_s: WrapMode, wrap_t: WrapMode, blend: BlendMode, cull: CullMode, decal: bool) -> Material {
    // GBI selectors: colour TEXEL0 1, TEXEL1 2, SHADE 4, SHADE_ALPHA 11, COMBINED 0, zero 15 (a, b),
    // 31 (c), 7 (d); alpha TEXEL0 1, SHADE 4, ONE 6, COMBINED 0, zero 7
    let (cc, two_cycle) = match texture2 {
        None => (combiner::encode([1, 15, 4, 7, 1, 7, 4, 7], [1, 15, 4, 7, 1, 7, 4, 7]), false),
        Some(_) => (combiner::encode([2, 1, 11, 1, 7, 7, 7, 6], [0, 15, 4, 7, 7, 7, 7, 0]), true),
    };
    let translucent = blend == BlendMode::Translucent;
    Material {
        combiner: Combiner::decode(cc),
        two_cycle,
        prim: [255; 4],
        prim_lod_frac: 0,
        lod_frac: 0,
        env: [255; 4],
        fog: [0; 4],
        blend_color: [0; 4],
        geometry_mode: eng_gfx::G_AFAR,
        othermode_h: 0,
        othermode_l: 0,
        textures: [Some(TextureSlot { image: texture, wrap_s, wrap_t }), texture2.map(|image| TextureSlot { image, wrap_s, wrap_t })],
        blend,
        cull,
        depth_test: true,
        depth_write: !translucent,
        decal,
        lit: false,
        texgen: false,
        bilinear: true,
        uv_dyn: [None, None],
        env_dyn: None,
        prim_dyn: None,
        // the scene's fog, without taking over the vertex alpha
        fog_blend: true,
    }
}

/// The segment a see-through model's prim colour comes from: its alpha is how much of it there is.
pub const FADE_SEGMENT: usize = 7;

/// See-through materials that can be faded: their alpha times the prim colour's as well, in a second cycle.
pub(crate) fn fades(mut d: DrawList) -> DrawList {
    for m in &mut d.materials {
        // PRIMITIVE is 3 as the alpha's c
        m.combiner = Combiner::decode(combiner::encode([1, 15, 4, 7, 1, 7, 4, 7], [15, 15, 31, 0, 0, 7, 3, 7]));
        (m.two_cycle, m.prim_dyn) = (true, Some(FADE_SEGMENT as u8));
    }
    d
}

/// Materials whose colour is times the prim colour's as well, in a second cycle: for copies (`crate::copies`).
pub(crate) fn tinted(mut d: DrawList) -> DrawList {
    for m in &mut d.materials {
        // PRIMITIVE is 3 as the colour's c
        m.combiner = Combiner::decode(combiner::encode([1, 15, 4, 7, 1, 7, 4, 7], [0, 15, 3, 7, 7, 7, 7, 0]));
        (m.two_cycle, m.prim_dyn) = (true, Some(FADE_SEGMENT as u8));
        m.geometry_mode |= eng_gfx::G_GIVES_WAY;
    }
    d
}

/// A picture as a mesh has it.
pub(crate) fn picture(img: image::RgbaImage) -> TextureImage {
    let h = hash(img.as_raw()) ^ (img.width() as u64) << 48;
    let (width, height) = img.dimensions();
    TextureImage { image: DecodedImage { width, height, rgba: img.into_raw() }, fmt: 0, siz: 3, hash: h, source_segments: 0, source_addr: None }
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

fn floats(v: &Value, key: &str) -> Vec<f32> {
    v[key].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect()).unwrap_or_default()
}

fn ints(v: &Value, key: &str) -> Vec<i64> {
    v[key].as_array().map(|a| a.iter().map(|x| x.as_i64().unwrap_or(-1)).collect()).unwrap_or_default()
}

/// What a material is before it's in a room's list: its pictures, and how it's drawn.
struct Mat {
    images: [Option<TextureImage>; 2],
    wrap: [WrapMode; 2],
    blend: BlendMode,
    cull: CullMode,
    decal: bool,
    alpha: u8,
    /// Which of the model's `scrolls` moves it.
    scroll: Option<usize>,
}

impl Mat {
    fn xlu(&self) -> bool {
        self.blend == BlendMode::Translucent
    }

    /// Puts it in `d`, with its pictures.
    fn list(&self, d: &mut DrawList) -> usize {
        let [a, b] = [0, 1].map(|k| self.images[k].as_ref().map(|i| d.intern_texture(i.hash, || i.clone())));
        let mut m = material(a.unwrap_or(0), b, self.wrap[0], self.wrap[1], self.blend, self.cull, self.decal);
        m.uv_dyn[0] = self.scroll.map(|i| eng_gfx::DynTile { segment: 8 + i as u8, tile: 0, uls: 0, ult: 0, width: 64, height: 64 });
        d.intern_material(m)
    }
}

/// `WATERBOX_ROOM_ALL`: a water box that's there in every room. No room has this number.
const EVERY_ROOM: u8 = 0x3F;

/// Which room of the level in `dir` somebody at `at` is in: the one whose floor is the first below.
pub fn room_at(dir: &Path, at: Vec3) -> Option<u8> {
    let j: Value = serde_json::from_slice(&std::fs::read(dir.join("level.json")).ok()?).ok()?;
    let water = j["surfaces"].as_array().and_then(|a| a.iter().position(|s| s == "water")).map_or(-1, |i| i as i64);
    let mut floor = Floor { at, best: None };
    for o in j["objects"].as_array()? {
        let (verts, tris, surf) = (floats(o, "verts"), ints(o, "tris"), ints(o, "surface"));
        let room = o["room"].as_u64().unwrap_or(0) as u8;
        for (t, i) in tris.chunks_exact(3).enumerate() {
            if surf.get(t).is_none_or(|&s| s < 0 || s == water) {
                continue;
            }
            let corner = |i: i64| Some(game(verts.get(3 * i as usize..)?.first_chunk().copied()?));
            let (Some(a), Some(b), Some(c)) = (corner(i[0]), corner(i[1]), corner(i[2])) else { continue };
            floor.see([a, b, c], room);
        }
    }
    floor.best.map(|b| b.1)
}

/// The same of the original's `place`, by what's drawn of its rooms.
pub fn original_room_at(pack: &crate::pack::GamePack, place: &str, at: Vec3) -> Option<u8> {
    let mut floor = Floor { at, best: None };
    let table = pack.scene_table().ok()?;
    for (n, key) in pack.scene(&crate::places::like(&table, place)?.file).ok()?.layers.first()?.rooms.iter().enumerate() {
        let room = pack.room(key).ok()?;
        for b in room.entries.iter().filter_map(|e| e.opa.as_ref()).flat_map(|d| &d.batches) {
            b.vertices.chunks_exact(3).for_each(|v| floor.see([v[0].pos, v[1].pos, v[2].pos], n as u8));
        }
    }
    floor.best.map(|b| b.1)
}

/// The first floor below `at`, and whose room it is.
struct Floor {
    at: Vec3,
    best: Option<(f32, u8)>,
}

impl Floor {
    fn see(&mut self, [a, b, c]: [Vec3; 3], room: u8) {
        /// How far into a floor he may be.
        const IN: f32 = 20.0;
        let n = (b - a).cross(c - a);
        if n.y <= 0.5 * n.length() {
            return;
        }
        let y = a.y - (n.x * (self.at.x - a.x) + n.z * (self.at.z - a.z)) / n.y;
        let q = Vec3::new(self.at.x, y, self.at.z);
        let within = [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(q - *u).y >= -1e-3);
        if within && y <= self.at.y + IN && self.best.is_none_or(|b| y > b.0) {
            self.best = Some((y, room));
        }
    }
}

/// Reads the level the builder exported into `dir`.
pub fn read(dir: &Path) -> Result<Model> {
    let path = dir.join("level.json");
    let j: Value = serde_json::from_slice(&std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?)
        .with_context(|| format!("parsing {}", path.display()))?;
    let name = j["name"].as_str().unwrap_or("custom level").to_string();
    let mut notes = vec![];

    // materials: textures, how they wrap and blend
    let mut mats: Vec<Mat> = vec![];
    let mut scrolls: Vec<[i32; 2]> = vec![];
    let mut open_image = |key: &str, m: &Value| {
        let file = dir.join(m[key].as_str().unwrap_or(""));
        match image::open(&file) {
            Ok(i) => i.to_rgba8(),
            Err(e) => {
                notes.push(format!("{}: {e}; drawn white", file.display()));
                image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4]))
            }
        }
    };
    for m in j["materials"].as_array().context("level.json: no materials")? {
        let img = open_image("file", m);
        let img2 = m.get("file2").and_then(|f| f.as_str()).map(|_| open_image("file2", m));
        let (blend, alpha) = match m["alpha"].as_str() {
            Some("cutout") => (BlendMode::Cutout(128), 255),
            Some("blend") => (BlendMode::Translucent, (m["opacity"].as_f64().unwrap_or(1.0) * 255.0).round() as u8),
            _ => (BlendMode::Opaque, 255),
        };
        let cull = if m["cull"].as_str() == Some("none") { CullMode::None } else { CullMode::Back };
        let scroll = m["scroll"].as_array().map(|a| [0, 1].map(|k| a.get(k).and_then(Value::as_i64).unwrap_or(0) as i32));
        let scroll = scroll.map(|s| {
            scrolls.iter().position(|&t| t == s).unwrap_or_else(|| {
                scrolls.push(s);
                scrolls.len() - 1
            })
        });
        mats.push(Mat {
            images: [Some(picture(img)), img2.map(picture)],
            wrap: ["wrap_u", "wrap_v"].map(|k| wrap(m[k].as_str().unwrap_or(""))),
            blend,
            cull,
            decal: m["decal"].as_bool() == Some(true),
            alpha,
            scroll,
        });
    }
    ensure!(scrolls.len() <= MAX_SCROLLS, "{name}: {} different scrolls, and a place has at most {MAX_SCROLLS}", scrolls.len());
    let roles: Vec<String> = j["surfaces"].as_array().map(|a| a.iter().map(|s| s.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();

    // geometry, collision and ponds
    let mut col = CollisionBuilder::new();
    let mut surfaces: HashMap<usize, Option<u16>> = HashMap::new();
    // by room and material
    let mut batches: BTreeMap<(u8, usize), Vec<Vertex>> = BTreeMap::new();
    let mut water: BTreeMap<u8, Vec<[Vec3; 3]>> = BTreeMap::new();
    let mut last = ints(&j, "rooms").into_iter().max().unwrap_or(0).max(0) as u64;
    let mut triangles = 0;
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for o in j["objects"].as_array().context("level.json: no objects")? {
        let (verts, tris, uvs, colors) = (floats(o, "verts"), ints(o, "tris"), floats(o, "uvs"), ints(o, "colors"));
        let weights = ints(o, "alpha");
        let (mat, surf) = (ints(o, "material"), ints(o, "surface"));
        let render = o["render"].as_bool() != Some(false);
        let room = o["room"].as_u64().unwrap_or(0);
        last = last.max(room);
        ensure!(last < EVERY_ROOM as u64, "{name}: room {last}: a place's rooms are numbered 0 to {}", EVERY_ROOM - 1);
        let room = room as u8;
        ensure!(verts.len() % 3 == 0 && tris.len() % 3 == 0 && uvs.len() == tris.len() * 2, "{name}: object {} is malformed", o["name"]);
        for t in 0..tris.len() / 3 {
            let idx = [tris[3 * t] as usize, tris[3 * t + 1] as usize, tris[3 * t + 2] as usize];
            let p = idx.map(|i| game([verts[3 * i], verts[3 * i + 1], verts[3 * i + 2]]));
            let drawn = render && mat.get(t).is_some_and(|&m| m >= 0);
            for (c, &i) in idx.iter().enumerate().filter(|_| drawn) {
                let m = &mats[mat[t] as usize];
                let rgb = if colors.len() >= 3 * (i + 1) { [colors[3 * i] as u8, colors[3 * i + 1] as u8, colors[3 * i + 2] as u8] } else { [255; 3] };
                let uv = Vec2::new(uvs[6 * t + 2 * c], 1.0 - uvs[6 * t + 2 * c + 1]);
                // a blend material's vertex alpha is how much of its second texture shows
                let a = if m.images[1].is_some() { weights.get(i).map_or(0, |&w| w.clamp(0, 255) as u8) } else { m.alpha };
                batches.entry((room, mat[t] as usize)).or_default().push(Vertex {
                    bone: NO_BONE,
                    pos: p[c],
                    normal: Vec3::Y,
                    color: [rgb[0], rgb[1], rgb[2], a],
                    uv: [uv, uv],
                });
            }
            for q in p {
                lo = lo.min(q);
                hi = hi.max(q);
            }
            if drawn {
                triangles += 1;
            }
            let s = surf.get(t).copied().unwrap_or(-1);
            if s < 0 {
                continue;
            }
            let role = roles.get(s as usize).map(String::as_str).unwrap_or("");
            if role == "water" {
                water.entry(room).or_default().push(p);
                continue;
            }
            // `<role>#k`: the role's words with bg camera k
            let (role, cam) = match role.split_once('#') {
                Some((r, k)) => (r, k.parse::<u32>().unwrap_or(0).min(0xFF)),
                None => (role, 0),
            };
            let ty = *surfaces.entry(s as usize).or_insert_with(|| match ROLES.iter().find(|r| r.0 == role) {
                Some(&(_, w0, w1)) => Some(col.surface(w0 | cam, w1)),
                None if role.is_empty() => None,
                None => {
                    notes.push(format!("surface role {role:?} unknown: collides as ground"));
                    Some(col.surface(ROLES[0].1, ROLES[0].2))
                }
            });
            if let Some(ty) = ty {
                col.tri(p[0], p[1], p[2], ty);
            }
        }
    }
    let mut lists: Vec<[DrawList; 2]> = (0..=last).map(|_| Default::default()).collect();
    for ((room, m), vertices) in batches {
        let d = &mut lists[room as usize][mats[m].xlu() as usize];
        let material = mats[m].list(d);
        d.stats.triangles += vertices.len() / 3;
        // two of the level's materials can be the same one
        match d.batches.iter_mut().find(|b| b.material == material) {
            Some(b) => b.vertices.extend(vertices),
            None => d.batches.push(Batch { material, vertices, sources: Vec::new() }),
        }
    }
    // ponds: each connected patch of water surface is a water box at its height
    for (room, water) in water {
        let of = if last == 0 { EVERY_ROOM } else { room };
        for (bl, bh, y) in water_patches(&water) {
            let (x0, z0) = (bl.x.floor(), bl.y.floor());
            col.water_box(x0 as i16, z0 as i16, (bh.x.ceil() - x0) as i16, (bh.y.ceil() - z0) as i16, y.round() as i16, of.into());
        }
    }
    let mut collision = col.finish();
    // scene cameras: the normal one every floor calls for (index 0), then the level's
    let cams = j["cameras"].as_array().cloned().unwrap_or_default();
    if !cams.is_empty() {
        collision.bg_cams.push(eng_collision::collision::BgCamInfo { setting: 0x01, count: 0, data: vec![] });
        for c in &cams {
            let pts: Vec<[i16; 3]> = c["points"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|p| {
                            let q = game([0, 1, 2].map(|k| p[k].as_f64().unwrap_or(0.0) as f32));
                            [q.x.round() as i16, q.y.round() as i16, q.z.round() as i16]
                        })
                        .collect()
                })
                .unwrap_or_default();
            match c["setting"].as_str() {
                // CAM_SET_CRAWLSPACE's data: each end three times, as spot04's
                Some("crawlspace") if pts.len() == 2 => {
                    let data = vec![pts[0], pts[0], pts[0], pts[1], pts[1], pts[1]];
                    collision.bg_cams.push(eng_collision::collision::BgCamInfo { setting: 0x1E, count: data.len() as i16, data });
                }
                s => {
                    notes.push(format!("camera {s:?}: not a crawlspace line; the normal camera instead"));
                    collision.bg_cams.push(eng_collision::collision::BgCamInfo { setting: 0x01, count: 0, data: vec![] });
                }
            }
        }
    }
    if collision.vertices.len().max(collision.polys.len()) > MAX_COLLISION_VERTICES {
        bail!(
            "{name}: its collision has {} vertices and {} triangles, and a place has at most {MAX_COLLISION_VERTICES} of each: build it at a lower detail (Level settings: Medium or Low)",
            collision.vertices.len(),
            collision.polys.len()
        );
    }
    let flames = crate::flames::read(&j["flames"], game).with_context(|| name.clone())?;
    let copies = crate::copies::read(&j["copies"], game).with_context(|| name.clone())?;
    let tinted = j["tinted"].as_bool() == Some(true);
    // a model that's nothing but a fire is as large as its flames
    if !lo.is_finite() {
        for f in &flames {
            lo = lo.min(f.at - Vec3::new(f.wide, 0.0, f.wide) * 0.5);
            hi = hi.max(f.at + Vec3::new(f.wide * 0.5, f.high, f.wide * 0.5));
        }
    }
    for v in [lo, hi] {
        ensure!(v.abs().max_element() < 32000.0, "{name}: reaches {v}, past the game's 16-bit coordinates");
    }

    // Link starts at the middle, on the highest floor there, facing north (-z); or, where there's
    // none (a level of separate areas, with the void between them), on the floor nearest it
    let mut mid = (lo + hi) * 0.5;
    let reach = (hi - lo).max_element();
    let found = floor_at(&collision, mid.x, mid.z).or_else(|| {
        let mut r = 50.0;
        while r < reach {
            for k in 0..32 {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                let (x, z) = (mid.x + r * a.cos(), mid.z + r * a.sin());
                if let Some(y) = floor_at(&collision, x, z) {
                    (mid.x, mid.z) = (x, z);
                    return Some(y);
                }
            }
            r += 50.0;
        }
        None
    });
    let y = found.unwrap_or_else(|| {
        notes.push("no floor under the middle: starting above it".into());
        hi.y
    });
    let room = |(n, [opa, xlu]): (usize, [DrawList; 2])| RoomData {
        file: format!("{name}_room_{n}"),
        index: n,
        behavior: [0, 0],
        lens_mode: 0,
        disable_warp_songs: false,
        echo: 0,
        time: None,
        wind: None,
        skybox_disabled: false,
        sun_moon_disabled: false,
        actors: vec![],
        objects: vec![],
        shape: Some(ShapeKind::Normal),
        entries: vec![EntryMesh {
            bounds: None,
            opa: (!opa.batches.is_empty()).then_some(opa),
            xlu: (!xlu.batches.is_empty()).then_some(xlu),
        }],
        backgrounds: vec![],
    };
    let rooms = lists.into_iter().enumerate().map(room).collect();
    let theme = j["scene"].as_str().map(str::to_string);
    let plays = Dynamics::read(&j["game"]);
    for (key, what) in [("actors", "of the original's actors"), ("texts", "texts")] {
        let n = j[key].as_array().map_or(0, Vec::len);
        if n > 0 {
            notes.push(format!("{n} {what} placed in the level are left out: a place has things of its own"));
        }
    }
    // where the editor says Link starts (a level of several storeys starts on the one being edited)
    let start = floats(&j, "start");
    let spawn = match start.as_slice() {
        [x, y, z] => Vec3::new(*x, *z, -*y),
        _ => Vec3::new(mid.x, y, mid.z),
    };
    Ok(Model { name, rooms, collision, start: (spawn, -0x8000), triangles, notes, theme, plays, scrolls, flames, copies, tinted })
}

/// Connected patches of water triangles (sharing corners): their (x, z) bounds and surface height.
fn water_patches(tris: &[[Vec3; 3]]) -> Vec<(Vec2, Vec2, f32)> {
    let key = |p: Vec3| ((p.x * 10.0).round() as i64, (p.z * 10.0).round() as i64);
    let mut parent: Vec<usize> = (0..tris.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut owner: HashMap<(i64, i64), usize> = HashMap::new();
    for (t, tri) in tris.iter().enumerate() {
        for &p in tri {
            if let Some(&o) = owner.get(&key(p)) {
                let (a, b) = (find(&mut parent, o), find(&mut parent, t));
                parent[a] = b;
            } else {
                owner.insert(key(p), t);
            }
        }
    }
    let mut out: HashMap<usize, (Vec2, Vec2, f32)> = HashMap::new();
    for (t, tri) in tris.iter().enumerate() {
        let r = find(&mut parent, t);
        let e = out.entry(r).or_insert((Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY), tri[0].y));
        for p in tri {
            e.0 = e.0.min(Vec2::new(p.x, p.z));
            e.1 = e.1.max(Vec2::new(p.x, p.z));
        }
    }
    let mut v: Vec<_> = out.into_values().collect();
    v.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    v
}

/// The highest collision floor at (x, z): polys less than 60 degrees from level, the
/// ones the game sorts as floors (`StaticLookup_AddPoly`: normal y over 0.5).
fn floor_at(h: &CollisionHeader, x: f32, z: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for p in &h.polys {
        if p.normal[1] <= 0x3FFF {
            continue;
        }
        let [a, b, c] = [0, 1, 2].map(|k| h.vertex((p.vtx[k] & eng_collision::collision::VTX_INDEX_MASK) as usize));
        let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
        if d.abs() < 1e-6 {
            continue;
        }
        let l1 = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
        let l2 = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
        let l3 = 1.0 - l1 - l2;
        if l1 >= -1e-4 && l2 >= -1e-4 && l3 >= -1e-4 {
            let y = l1 * a.y + l2 * b.y + l3 * c.y;
            best = Some(best.map_or(y, |m: f32| m.max(y)));
        }
    }
    best
}
