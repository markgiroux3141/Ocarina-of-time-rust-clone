//! Rooms and the scene's draw state, as `z_room.c` / `z_scene_table.c` / `z_play.c` set it up.
//!
//! - Room files are mapped to segment 3; their header (layer-selected like the scene's)
//!   carries the room shape (`SCENE_CMD_ID_ROOM_SHAPE`): type 0 (normal: OPA/XLU display-list
//!   pairs), 1 (image: one pair plus prerendered backgrounds) or 2 (cullable: pairs with a
//!   bounding sphere, z-sorted and depth-culled every frame by `Room_DrawCullable`).
//! - Segments while drawing: 0 = a RAM image of `code` (some DLs hold raw KSEG0 pointers),
//!   2 = scene, 3 = room, 4 = `gameplay_keep`, 5 = the keep object from
//!   `SCENE_CMD_ID_SPECIAL_FILES`, 8..0xD = whatever the scene's draw config binds.
//! - The draw config (`Scene_DrawConfig*` in `z_scene_table.c`) is run by
//!   [`crate::drawcfg`]. Display lists it allocates (`Gfx_TwoTexScroll` and friends) are
//!   bound as *dynamic* segments: the meshes are built once, and each frame the draw config is
//!   run again to get new tile sizes and colours ([`SceneDraw::segment_values`]).
//!
//! The segment binder here was the extractor's (`oot_extract::scenes`), moved into the core in
//! spike 04 so the game and the extractor share it.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use eng_gbi::gbi::{DrawList, Interpreter, Segment, SegmentValues};
use glam::Vec3;

use crate::csrc::{define_rows, define_rows_nested, parse_enum, parse_int};
use crate::drawcfg;
use crate::project::Project;
use crate::background::RawBackground;
use crate::scene::{self, ActorEntry, Scene, SceneCommand};
pub use oot_game::scene::{EntranceInfo, RoomBackground, ShapeKind};
pub use oot_game::skybox::RoomSkybox;

// ---------------------------------------------------------------------------------------------
// Decomp tables
// ---------------------------------------------------------------------------------------------

/// A `DEFINE_SCENE` row of `include/tables/scene_table.h`.
#[derive(Debug, Clone)]
pub struct SceneDef {
    pub id: usize,
    pub file: String,
    pub enum_name: String,
    pub draw_config: String,
    /// The title card's file (`g_pn_06`), empty for `none`.
    pub title_file: String,
}

/// The tables a scene load needs, read from the decomp.
pub struct SceneTables {
    pub scenes: Vec<SceneDef>,
    pub scene_ids: HashMap<String, i64>,
    /// Object id → file name ("" for `DEFINE_OBJECT_UNSET`), from `object_table.h`.
    pub objects: Vec<String>,
    /// `SDC_*` → draw config function, from `sSceneDrawConfigs`.
    pub sdc_funcs: HashMap<String, String>,
    pub drawcfg: drawcfg::Program,
    /// `gEntranceTable`, from `entrance_table.h`.
    pub entrances: Vec<EntranceInfo>,
    /// `Skybox_Setup`'s room skyboxes, from `z_vr_box.c`.
    pub room_skyboxes: Vec<RoomSkybox>,
}

/// A `TRANS_TYPE_*` of the entrance table: an enum member, or `TRANS_TYPE_CIRCLE(appearance,
/// color, speed)` (`transition.h`: `(1 << 5) | ((color & 3) << 3) | ((appearance & 3) << 1) | (speed & 1)`).
fn trans_type(arg: &str, names: &HashMap<String, i64>) -> Result<u8> {
    let arg = arg.trim();
    if let Some(inner) = arg.strip_prefix("TRANS_TYPE_CIRCLE(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<i64> = inner.split(',').map(|a| names.get(a.trim()).copied().with_context(|| format!("unknown {a}"))).collect::<Result<_>>()?;
        let [appearance, color, speed] = v[..] else { anyhow::bail!("TRANS_TYPE_CIRCLE wants 3 arguments: {arg}") };
        return Ok(((1 << 5) | ((color & 3) << 3) | ((appearance & 3) << 1) | (speed & 1)) as u8);
    }
    names.get(arg).map(|&v| v as u8).with_context(|| format!("unknown transition type {arg}"))
}

/// `entrance_table.h` rows, with the scene ids from `scene_ids`.
fn load_entrances(decomp: &Path, scene_ids: &HashMap<String, i64>) -> Result<Vec<EntranceInfo>> {
    let transitions = crate::csrc::read_c(decomp, "include/transition.h")? + &crate::csrc::read_c(decomp, "include/transition_circle.h")?;
    let mut names: HashMap<String, i64> = HashMap::new();
    for m in ["TRANS_TYPE_WIPE", "TCA_NORMAL", "TCC_BLACK", "TCS_FAST"] {
        names.extend(parse_enum(&transitions, m).into_iter().map(|(v, n)| (n, v)));
    }
    // Scene ids `scene.h` defines past the table: `SCENE_UNUSED_6E 0x6E` (the unused scene's
    // entrances point one past it), or as `SCENE_ID_MAX`.
    let scene_h = crate::csrc::read_c(decomp, "include/scene.h")?;
    let mut scene_ids = scene_ids.clone();
    let max = scene_ids.values().filter(|&&v| v >= 0).count() as i64;
    for l in scene_h.lines() {
        if let Some(rest) = l.trim().strip_prefix("#define ")
            && let [name, value] = rest.split_whitespace().collect::<Vec<_>>()[..]
            && name.starts_with("SCENE_")
            && let Some(v) = if value == "SCENE_ID_MAX" { Some(max) } else { parse_int(value) }
        {
            scene_ids.insert(name.to_string(), v);
        }
    }
    let mut out = Vec::new();
    for (mac, a) in define_rows_nested(&crate::csrc::read_c(decomp, "include/tables/entrance_table.h")?) {
        if mac != "DEFINE_ENTRANCE" {
            continue;
        }
        let [name, scene, spawn, bgm, title, end, start] = &a[..] else { anyhow::bail!("entrance row {a:?}") };
        out.push(EntranceInfo {
            name: name.clone(),
            scene: *scene_ids.get(scene).with_context(|| format!("{name}: unknown {scene}"))? as u16,
            spawn: parse_int(spawn).with_context(|| format!("{name}: spawn {spawn}"))? as u8,
            continue_bgm: bgm == "true",
            title_card: title == "true",
            end_trans_type: trans_type(end, &names)?,
            start_trans_type: trans_type(start, &names)?,
        });
    }
    Ok(out)
}

/// `Skybox_Setup`'s cases that set `skyboxCtx->drawType` (the room skyboxes): each case's
/// `SKYBOX_*` (its value from `skybox.h`), `drawType` (a `SKYBOX_DRAW_*`), and the first
/// `_vr_*_staticSegmentRomStart` and `_vr_*_pal_staticSegmentRomStart` it loads.
pub fn load_room_skyboxes(decomp: &Path) -> Result<Vec<RoomSkybox>> {
    let read = |p: &Path| std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()));
    let ids = parse_enum(&read(&decomp.join("include/skybox.h"))?, "SKYBOX_NONE");
    let macros = crate::csrc::Macros::read(decomp, &["include/skybox.h"])?;
    let src = crate::csrc::prepare(&read(&decomp.join("src/code/z_vr_box.c"))?);
    let body = src.split("void Skybox_Setup(").nth(1).context("z_vr_box.c: no Skybox_Setup")?;
    let body = body.split("
void ").next().unwrap_or(body);
    let mut out = Vec::new();
    for case in body.split("case ").skip(1) {
        let Some((name, rest)) = case.split_once(':') else { continue };
        let name = name.trim();
        let Some(unk) = rest.split("drawType = ").nth(1).and_then(|r| r.split(';').next()).and_then(|v| macros.eval(v)) else { continue };
        let file = |suffix: &str| -> Option<String> {
            let marker = format!("_{suffix}SegmentRomStart");
            rest.split("_vr_").skip(1).find_map(|s| {
                let (n, tail) = s.split_once(&marker)?;
                (!n.contains(|c: char| !c.is_ascii_alphanumeric() && c != '_') && !tail.is_empty()).then(|| n.to_string())
            })
        };
        let (Some(st), Some(pal)) = (file("static"), file("pal_static")) else { anyhow::bail!("Skybox_Setup {name}: no files") };
        // `file("static")` also matches the palette's `_pal_static`: take the texture's name.
        let st = st.strip_suffix("_pal").unwrap_or(&st).to_string();
        let id = ids.iter().find(|(_, n)| n.as_str() == name).map(|(v, _)| *v).with_context(|| format!("no {name} in skybox.h"))?;
        out.push(RoomSkybox { id: id as u8, name: name.to_string(), draw_type: unk as u8, static_file: format!("vr_{st}_static"), pal_file: format!("vr_{pal}_pal_static") });
    }
    anyhow::ensure!(!out.is_empty(), "Skybox_Setup: no room skyboxes");
    Ok(out)
}

impl SceneTables {
    pub fn load(decomp: &Path, version: crate::symbols::Version) -> Result<SceneTables> {
        let read = |p: &Path| std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()));
        let mut scenes = Vec::new();
        let mut scene_ids = HashMap::new();
        for (i, (_, a)) in define_rows(&crate::csrc::read_c(decomp, "include/tables/scene_table.h")?).into_iter().enumerate() {
            let g = |k: usize| a.get(k).cloned().unwrap_or_default();
            scene_ids.insert(g(2), i as i64);
            let title = g(1);
            let title_file = if title == "none" { String::new() } else { title };
            scenes.push(SceneDef { id: i, file: g(0), enum_name: g(2), draw_config: g(3), title_file });
        }
        let objects = define_rows(&crate::csrc::read_c(decomp, "include/tables/object_table.h")?)
            .into_iter()
            .map(|(mac, a)| if mac == "DEFINE_OBJECT_UNSET" { String::new() } else { a.first().cloned().unwrap_or_default() })
            .collect();
        let sdc_enum = parse_enum(&read(&decomp.join("include/scene.h"))?, "SDC_DEFAULT");
        // As the version compiles it (`#if !OOT_MQ` picks some scenes' textures).
        let program = drawcfg::Program::parse(&crate::csrc::read_c_for(version, decomp, "src/code/z_scene_table.c")?);
        let mut sdc_funcs = HashMap::new();
        if let Some(list) = program.arrays.get("sSceneDrawConfigs") {
            for (i, f) in list.names.iter().enumerate() {
                if let Some(sdc) = sdc_enum.get(&(i as i64)) {
                    sdc_funcs.insert(sdc.clone(), f.clone());
                }
            }
        }
        let entrances = load_entrances(decomp, &scene_ids)?;
        let room_skyboxes = load_room_skyboxes(decomp)?;
        Ok(SceneTables { scenes, scene_ids, objects, sdc_funcs, drawcfg: program, entrances, room_skyboxes })
    }

    pub fn scene(&self, file: &str) -> Option<&SceneDef> {
        self.scenes.iter().find(|s| s.file == file)
    }

    pub fn draw_config_fn(&self, sd: &SceneDef) -> String {
        self.sdc_funcs.get(&sd.draw_config).cloned().unwrap_or_else(|| "Scene_DrawConfigDefault".into())
    }
}

// ---------------------------------------------------------------------------------------------
// Rooms
// ---------------------------------------------------------------------------------------------

/// One display-list pair of a room shape (`RoomShapeDListsEntry` / `RoomShapeCullableEntry`).
#[derive(Debug, Clone, Copy)]
pub struct ShapeEntry {
    /// Cullable entries: bounding sphere centre and radius.
    pub bounds: Option<([i16; 3], i16)>,
    pub opa: u32,
    pub xlu: u32,
}

#[derive(Debug, Clone)]
pub struct RoomShape {
    pub kind: ShapeKind,
    pub entries: Vec<ShapeEntry>,
    /// Image shapes: the prerendered backgrounds (`crate::background`).
    pub backgrounds: Vec<RawBackground>,
}

impl RoomShape {
    /// Decodes each background (`crate::background::decode`) into its mesh. The image and TLUT
    /// addresses are in the scene (2) or the room (3).
    pub fn background_meshes(&self, scene: &[u8], room: &[u8]) -> Result<Vec<RoomBackground>> {
        self.backgrounds
            .iter()
            .map(|b| {
                let (d, o) = resolve(scene, room, b.source).with_context(|| format!("background at {:08X}", b.source))?;
                let tlut = resolve(scene, room, b.tlut).map(|(t, to)| &t[to..]);
                let img = crate::background::decode(b, &d[o..], tlut).with_context(|| format!("background at {:08X}", b.source))?;
                Ok(RoomBackground { bg_cam_index: b.bg_cam_index, mesh: crate::background::mesh(img, b.fmt, b.siz) })
            })
            .collect()
    }
}

fn be16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*d.get(o)?, *d.get(o + 1)?]))
}
fn be32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*d.get(o)?, *d.get(o + 1)?, *d.get(o + 2)?, *d.get(o + 3)?]))
}

/// Resolves a segment 2 / 3 address to (file, offset).
fn resolve<'a>(scene: &'a [u8], room: &'a [u8], addr: u32) -> Option<(&'a [u8], usize)> {
    let off = (addr & 0xFF_FFFF) as usize;
    let d = match addr >> 24 {
        2 => scene,
        3 => room,
        _ => return None,
    };
    (off < d.len()).then_some((d, off))
}

impl RoomShape {
    /// `RoomShape*` structs (`scene.h`): `{ u8 type, u8 numEntries, pad, entries*, entriesEnd* }`
    /// for types 0 and 2 (entries of 8 / 16 bytes), `{ u8 type, u8 amountType, pad, entry* , ... }`
    /// for type 1.
    pub fn parse(scene: &[u8], room: &[u8], ptr: u32) -> Option<RoomShape> {
        let (d, o) = resolve(scene, room, ptr)?;
        let ty = *d.get(o)?;
        let mut entries = Vec::new();
        let mut backgrounds = Vec::new();
        let kind = match ty {
            0 | 2 => {
                let n = *d.get(o + 1)? as usize;
                let (ed, eo) = resolve(scene, room, be32(d, o + 4)?)?;
                for i in 0..n {
                    if ty == 0 {
                        let b = eo + i * 8;
                        entries.push(ShapeEntry { bounds: None, opa: be32(ed, b)?, xlu: be32(ed, b + 4)? });
                    } else {
                        let b = eo + i * 16;
                        let c = [be16(ed, b)? as i16, be16(ed, b + 2)? as i16, be16(ed, b + 4)? as i16];
                        entries.push(ShapeEntry { bounds: Some((c, be16(ed, b + 6)? as i16)), opa: be32(ed, b + 8)?, xlu: be32(ed, b + 12)? });
                    }
                }
                if ty == 0 { ShapeKind::Normal } else { ShapeKind::Cullable }
            }
            1 => {
                if let Some((ed, eo)) = resolve(scene, room, be32(d, o + 4)?) {
                    entries.push(ShapeEntry { bounds: None, opa: be32(ed, eo)?, xlu: be32(ed, eo + 4)? });
                }
                // RoomShapeImageSingle (amountType 1): the image at 0x08; RoomShapeImageMulti
                // (2): numBackgrounds at 0x08, RoomShapeImageMultiBgEntry[] (0x1C each) at 0x0C.
                let bg = |d: &[u8], b: usize, cam: Option<u8>| -> Option<RawBackground> {
                    Some(RawBackground {
                        bg_cam_index: cam,
                        source: be32(d, b)?,
                        tlut: be32(d, b + 8)?,
                        width: be16(d, b + 0xC)?,
                        height: be16(d, b + 0xE)?,
                        fmt: *d.get(b + 0x10)?,
                        siz: *d.get(b + 0x11)?,
                        tlut_mode: be16(d, b + 0x12)?,
                        tlut_count: be16(d, b + 0x14)?,
                    })
                };
                match *d.get(o + 1)? {
                    1 => backgrounds.extend(bg(d, o + 8, None)),
                    2 => {
                        let n = *d.get(o + 8)? as usize;
                        let (bd, bo) = resolve(scene, room, be32(d, o + 0xC)?)?;
                        for i in 0..n {
                            let b = bo + i * 0x1C;
                            backgrounds.extend(bg(bd, b + 4, Some(*bd.get(b + 2)?)));
                        }
                    }
                    _ => {}
                }
                ShapeKind::Image
            }
            _ => return None,
        };
        Some(RoomShape { kind, entries, backgrounds })
    }
}

pub struct Room {
    pub index: usize,
    pub file_name: String,
    pub data: Arc<[u8]>,
    pub header: Vec<SceneCommand>,
    pub shape: Option<RoomShape>,
    /// `SCENE_CMD_ID_ROOM_BEHAVIOR`: behaviorType1, behaviorType2.
    pub behavior: [u8; 2],
    /// Its `lensMode` (`gpFlag2` bit 8: 1, the Lens hides actors here) and `disableWarpSongs` (bit 10).
    pub lens_mode: u8,
    pub disable_warp_songs: bool,
    pub echo: u8,
    /// `SCENE_CMD_ID_TIME_SETTINGS`: hour, minute, time speed (0xFF = keep).
    pub time: Option<[u8; 3]>,
    /// `SCENE_CMD_ID_WIND_SETTINGS`: the direction's x, y, z (`s8`) and the speed.
    pub wind: Option<([i8; 3], u8)>,
    pub skybox_disabled: bool,
    pub sun_moon_disabled: bool,
    pub actors: Vec<ActorEntry>,
    /// `SCENE_CMD_ID_OBJECT_LIST`.
    pub objects: Vec<i16>,
}

impl Room {
    /// Loads room `index` of `scene` for the scene's layer.
    pub fn load(p: &Project, scene: &Scene, index: usize) -> Result<Room> {
        let r = scene.rooms.get(index).with_context(|| format!("{}: no room {index}", scene.name))?;
        let fi = p.rom.file_containing_vrom(r.vrom_start).with_context(|| format!("room {index}: vrom {:08X} not in dmadata", r.vrom_start))?;
        let file_name = p.rom.name_of(fi).map(|s| s.to_string()).unwrap_or_else(|| format!("file_{fi}"));
        let data = p.rom.file(fi)?;
        // ZAPD HackMode="syotes_room": the file starts with a room shape, not a header.
        let headerless = p.symbols.file(&file_name).and_then(|f| f.symbols.iter().find(|s| s.offset == 0)).and_then(|s| s.attr("HackMode")) == Some("syotes_room");
        let header = if headerless { Vec::new() } else { scene::layer_commands(&data, scene::ROOM_SEGMENT, scene.layer)?.1 };
        let find = |code: u8| header.iter().find(|c| c.code == code).copied();
        let shape_ptr = if headerless { Some(0x0300_0000) } else { find(scene::CMD_ROOM_SHAPE).map(|c| c.data2) };
        let shape = shape_ptr.and_then(|ptr| RoomShape::parse(&scene.file, &data, ptr));
        let gp_flag2 = find(scene::CMD_ROOM_BEHAVIOR).map_or(0, |c| c.data2);
        let behavior = find(scene::CMD_ROOM_BEHAVIOR).map(|c| [c.data1, (c.data2 & 0xFF) as u8]).unwrap_or([0, 0]);
        let echo = find(scene::CMD_ECHO_SETTINGS).map(|c| (c.data2 & 0xFF) as u8).unwrap_or(0);
        let time = find(scene::CMD_TIME_SETTINGS).map(|c| {
            let b = c.data2.to_be_bytes();
            [b[0], b[1], b[2]]
        });
        // SCENE_CMD_WIND_SETTINGS(xDir, yDir, zDir, strength): CMD_BBBB in the second word.
        let wind = find(scene::CMD_WIND_SETTINGS).map(|c| {
            let b = c.data2.to_be_bytes();
            ([b[0] as i8, b[1] as i8, b[2] as i8], b[3])
        });
        let (skybox_disabled, sun_moon_disabled) = find(scene::CMD_SKYBOX_DISABLES)
            .map(|c| {
                let b = c.data2.to_be_bytes();
                (b[0] != 0, b[1] != 0)
            })
            .unwrap_or((false, false));
        let actors = find(scene::CMD_ACTOR_LIST).map(|c| scene::actor_entries(&data, (c.data2 & 0xFF_FFFF) as usize, c.data1 as usize)).unwrap_or_default();
        let objects = find(scene::CMD_OBJECT_LIST)
            .map(|c| {
                let o = (c.data2 & 0xFF_FFFF) as usize;
                (0..c.data1 as usize).filter_map(|i| be16(&data, o + i * 2).map(|v| v as i16)).collect()
            })
            .unwrap_or_default();
        let lens_mode = ((gp_flag2 >> 8) & 1) as u8;
        let disable_warp_songs = (gp_flag2 >> 0xA) & 1 != 0;
        Ok(Room { index, file_name, data, header, shape, behavior, lens_mode, disable_warp_songs, echo, time, wind, skybox_disabled, sun_moon_disabled, actors, objects })
    }
}

// ---------------------------------------------------------------------------------------------
// Segment binding (shared with the extractor)
// ---------------------------------------------------------------------------------------------

/// VRAM start of `code` in both debug ROMs. Room DLs sometimes hold raw KSEG0 pointers into
/// `code` (Jabu-Jabu loads `gIdentityMtx`); the interpreter maps 0x80xxxxxx to
/// segment 0, so segment 0 gets a RAM image of `code`.
const CODE_VRAM: u32 = 0x8001_CE60;

/// RAM image of `code` from 0x80000000, with ENDDL bytes below it so stray segment-0
/// references stop immediately. None unless gIdentityMtx is where this ROM layout expects it.
pub fn code_ram_image(p: &Project) -> Option<Arc<[u8]>> {
    let code = p.rom.file_by_name("code").ok()?;
    let at = (crate::version::VersionConfig::load(&p.config.decomp, p.version).ok()?.variable("gIdentityMtx").ok()?.checked_sub(CODE_VRAM)?) as usize;
    let m = code.get(at..at + 64)?;
    let ident = m[..32].chunks(2).enumerate().all(|(i, c)| u16::from_be_bytes([c[0], c[1]]) == if i % 5 == 0 { 1 } else { 0 }) && m[32..].iter().all(|&b| b == 0);
    if !ident {
        log::warn!("scenes: gIdentityMtx isn't where config.yml has it; KSEG0 pointers stay unresolved");
        return None;
    }
    let pad = (CODE_VRAM & 0x00FF_FFFF) as usize;
    let mut img = Vec::with_capacity(pad + code.len());
    for i in 0..pad {
        img.push(if i % 8 == 0 { 0xDF } else { 0 });
    }
    img.extend_from_slice(&code);
    Some(img.into())
}

pub fn identity_mtx() -> Arc<[u8]> {
    let mut b = vec![0u8; 64];
    for i in 0..4 {
        b[(i * 4 + i) * 2 + 1] = 1;
    }
    b.into()
}

pub fn cmds_to_bytes(cmds: &[(u32, u32)]) -> Vec<u8> {
    let mut b = Vec::with_capacity(cmds.len() * 8 + 8);
    for (w0, w1) in cmds {
        b.extend_from_slice(&w0.to_be_bytes());
        b.extend_from_slice(&w1.to_be_bytes());
    }
    if cmds.last().is_none_or(|c| c.0 >> 24 != 0xDF) {
        b.extend_from_slice(&0xDF00_0000u32.to_be_bytes());
        b.extend_from_slice(&0u32.to_be_bytes());
    }
    b
}

/// Files bound to fixed segments: `code` (0), `gameplay_keep` (4) and the scene's keep (5).
#[derive(Clone, Default)]
pub struct Keeps {
    pub code: Option<Arc<[u8]>>,
    pub gameplay_keep: Option<Arc<[u8]>>,
    pub scene_keep: Option<Arc<[u8]>>,
}

/// Resolves draw-config symbols and builds interpreter segments for one scene.
pub struct SceneCtx<'a> {
    pub p: &'a Project,
    pub scene_file: String,
    pub scene_buf: Arc<[u8]>,
    pub room_files: Vec<String>,
    pub room_bufs: Vec<Arc<[u8]>>,
}

/// Interpreter segments for one draw buffer, the commands the draw config wrote straight
/// into that buffer, and which segments hold per-frame display lists.
pub struct BufferSegments {
    pub segments: [Option<Segment>; 16],
    pub pre: Vec<(u32, u32)>,
    pub dynamic: u16,
}

impl SceneCtx<'_> {
    /// (file name, offset) of a C symbol: decomp XML first (this scene's files, then all),
    /// then ZAPD's generated `<file>DL_XXXXXX` / `<file>Tex_XXXXXX` names.
    pub fn find_symbol(&self, name: &str) -> Option<(String, u32)> {
        let own: Vec<&str> = std::iter::once(self.scene_file.as_str()).chain(self.room_files.iter().map(|s| s.as_str())).collect();
        for f in &self.p.symbols.files {
            if own.contains(&f.name.as_str())
                && let Some(s) = f.find(name)
            {
                return Some((f.name.clone(), s.offset));
            }
        }
        for f in &self.p.symbols.files {
            if let Some(s) = f.find(name) {
                return Some((f.name.clone(), s.offset));
            }
        }
        for f in own {
            if let Some(rest) = name.strip_prefix(f) {
                let hexpart = rest.rsplit('_').next().unwrap_or("");
                if hexpart.len() == 6
                    && let Ok(off) = u32::from_str_radix(hexpart, 16)
                {
                    return Some((f.to_string(), off));
                }
            }
        }
        None
    }

    pub fn file_buf(&self, file: &str) -> Option<Arc<[u8]>> {
        if file == self.scene_file {
            return Some(self.scene_buf.clone());
        }
        if let Some(i) = self.room_files.iter().position(|r| r == file) {
            return Some(self.room_bufs[i].clone());
        }
        self.p.rom.file_by_name(file).ok()
    }

    /// Segment address of a symbol as seen while drawing a room.
    pub fn seg_addr(&self, name: &str) -> Option<u32> {
        let (file, off) = self.find_symbol(name)?;
        if file == self.scene_file {
            Some(0x0200_0000 | off)
        } else if self.room_files.contains(&file) {
            Some(0x0300_0000 | off)
        } else {
            None
        }
    }

    pub fn materialize(&self, cmds: &[drawcfg::Cmd], notes: &mut BTreeSet<String>) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for c in cmds {
            match c {
                drawcfg::Cmd::Raw(a, b) => out.push((*a, *b)),
                drawcfg::Cmd::CallSym(s) if s == "gEmptyDL" => {}
                drawcfg::Cmd::CallSym(s) => match self.seg_addr(s) {
                    Some(addr) => out.push((0xDE00_0000, addr)),
                    None => {
                        notes.insert(format!("unresolved symbol {s}"));
                    }
                },
            }
        }
        out
    }

    /// Interpreter segments for one draw buffer: 0 code, 2 scene, 3 room, 4 gameplay_keep,
    /// 5 keep, 8..D draw config.
    pub fn segments(&self, room: usize, keeps: &Keeps, buf: &drawcfg::Buf, notes: &mut BTreeSet<String>) -> BufferSegments {
        let mut segs: [Option<Segment>; 16] = Default::default();
        if let Some(c) = &keeps.code {
            segs[0] = Some(Segment::Data { buf: c.clone(), base: 0 });
        }
        segs[2] = Some(Segment::Data { buf: self.scene_buf.clone(), base: 0 });
        segs[3] = Some(Segment::Data { buf: self.room_bufs[room].clone(), base: 0 });
        if let Some(k) = &keeps.gameplay_keep {
            segs[4] = Some(Segment::Data { buf: k.clone(), base: 0 });
        }
        if let Some(k) = &keeps.scene_keep {
            segs[5] = Some(Segment::Data { buf: k.clone(), base: 0 });
        }
        let mut dynamic = 0u16;
        for (&s, b) in &buf.segments {
            let seg = match &b.bind {
                drawcfg::Bind::Sym(name) if name == "gEmptyDL" => Some(Segment::Data { buf: cmds_to_bytes(&[]).into(), base: 0 }),
                drawcfg::Bind::Sym(name) => match self.find_symbol(name).and_then(|(f, o)| Some((self.file_buf(&f)?, o))) {
                    Some((fb, off)) => Some(Segment::Data { buf: fb, base: off as usize }),
                    None => {
                        notes.insert(format!("segment 0x{s:02X}: symbol {name} not found"));
                        None
                    }
                },
                drawcfg::Bind::Dl(cmds) => {
                    dynamic |= 1 << (s & 0xF);
                    Some(Segment::Data { buf: cmds_to_bytes(&self.materialize(cmds, notes)).into(), base: 0 })
                }
                // A matrix the config computes every frame (Jabu-Jabu's pulsing walls): the
                // vertices under it get a bone of their own, which the room draw poses.
                drawcfg::Bind::Mtx => Some(Segment::SiteMatrix),
                drawcfg::Bind::Unknown(_) => None,
            };
            if seg.is_some() {
                segs[s as usize & 0xF] = seg;
            }
        }
        let pre = self.materialize(&buf.pre, notes);
        BufferSegments { segments: segs, pre, dynamic }
    }
}

/// The segment a draw config's direct commands run from (no config uses it).
const PRE_SEGMENT: u8 = oot_game::scene_table::PRE_SEGMENT;

/// Runs `dls` the way `Room_Draw*` does for one buffer: the draw config's direct commands,
/// `Gfx_SetupDL_25Opa`/`Xlu` (`sSetupDL[SETUPDL_25]`), then the room's display lists.
pub fn run_dls(segs: &BufferSegments, dls: &[u32]) -> DrawList {
    let mut it = Interpreter::new();
    it.segments = segs.segments.clone();
    it.dynamic_segments = segs.dynamic;
    if !segs.pre.is_empty() {
        it.segments[PRE_SEGMENT as usize] = Some(Segment::Data { buf: cmds_to_bytes(&segs.pre).into(), base: 0 });
        it.run((PRE_SEGMENT as u32) << 24);
        it.segments[PRE_SEGMENT as usize] = None;
    }
    it.apply_setup_dl_25();
    for &dl in dls {
        if dl != 0 {
            it.run(dl);
        }
    }
    it.draw
}

// ---------------------------------------------------------------------------------------------
// A scene ready to draw
// ---------------------------------------------------------------------------------------------

/// One entry of a room shape, interpreted.
pub struct EntryMesh {
    pub bounds: Option<(Vec3, f32)>,
    pub opa: Option<DrawList>,
    pub xlu: Option<DrawList>,
}

pub struct RoomMesh {
    pub index: usize,
    pub kind: ShapeKind,
    pub entries: Vec<EntryMesh>,
}

/// A scene with its rooms, keeps and draw config.
pub struct SceneDraw {
    pub scene: Scene,
    pub def: SceneDef,
    pub draw_fn: String,
    pub rooms: Vec<Room>,
    pub keeps: Keeps,
    pub keep_file: Option<String>,
}

impl SceneDraw {
    pub fn load(p: &Project, tables: &SceneTables, name: &str, layer: usize) -> Result<SceneDraw> {
        let scene = Scene::load_layer(&p.rom, name, layer)?;
        let def = tables.scene(&scene.name).cloned().with_context(|| format!("{} is not in scene_table.h", scene.name))?;
        let draw_fn = tables.draw_config_fn(&def);
        let rooms = (0..scene.rooms.len()).map(|i| Room::load(p, &scene, i)).collect::<Result<Vec<_>>>()?;
        let keep_file = scene.keep_object.and_then(|k| tables.objects.get(k as usize).cloned()).filter(|f| !f.is_empty());
        let keeps = Keeps {
            code: code_ram_image(p),
            gameplay_keep: p.rom.file_by_name("gameplay_keep").ok(),
            scene_keep: keep_file.as_ref().and_then(|f| p.rom.file_by_name(f).ok()),
        };
        Ok(SceneDraw { scene, def, draw_fn, rooms, keeps, keep_file })
    }

    fn ctx<'a>(&self, p: &'a Project) -> SceneCtx<'a> {
        SceneCtx {
            p,
            scene_file: self.scene.name.clone(),
            scene_buf: self.scene.file.clone(),
            room_files: self.rooms.iter().map(|r| r.file_name.clone()).collect(),
            room_bufs: self.rooms.iter().map(|r| r.data.clone()).collect(),
        }
    }

    pub fn run_draw_config(&self, tables: &SceneTables, state: &drawcfg::State) -> drawcfg::Output {
        tables.drawcfg.run_with(&self.draw_fn, self.def.id as i64, &tables.scene_ids, state)
    }

    /// Interprets every room entry with the draw config's bindings for `state`. Each entry
    /// runs in a fresh interpreter (setup DL 25 plus the draw config's direct commands),
    /// since `Room_DrawCullable` draws entries in a per-frame order.
    pub fn build(&self, p: &Project, tables: &SceneTables, state: &drawcfg::State, notes: &mut BTreeSet<String>) -> Vec<RoomMesh> {
        let cfg = self.run_draw_config(tables, state);
        notes.extend(cfg.errors.iter().cloned());
        let ctx = self.ctx(p);
        let mut out = Vec::new();
        let moving = self.moving_pre(tables, state);
        for (ri, r) in self.rooms.iter().enumerate() {
            let Some(shape) = &r.shape else { continue };
            let mut opa = ctx.segments(ri, &self.keeps, &cfg.opa, notes);
            let mut xlu = ctx.segments(ri, &self.keeps, &cfg.xlu, notes);
            for (b, moving) in [&mut opa, &mut xlu].into_iter().zip(moving) {
                b.dynamic |= (moving as u16) << PRE_SEGMENT;
            }
            let entries = shape
                .entries
                .iter()
                .map(|e| EntryMesh {
                    bounds: e.bounds.map(|(c, rad)| (Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32), rad as f32)),
                    opa: (e.opa != 0).then(|| run_dls(&opa, &[e.opa])),
                    xlu: (e.xlu != 0).then(|| run_dls(&xlu, &[e.xlu])),
                })
                .collect();
            out.push(RoomMesh { index: ri, kind: shape.kind, entries });
        }
        out
    }

    /// Whether the config's direct commands (the colours it sets straight in the OPA and XLU
    /// buffers) change from frame to frame, as Death Mountain Crater's env colour does, or by
    /// `roomCtx.drawParams`, as Morpha's room's: then they're the draw's, on segment
    /// `PRE_SEGMENT`, rather than the mesh's.
    fn moving_pre(&self, tables: &SceneTables, state: &drawcfg::State) -> [bool; 2] {
        let at = |gameplay_frames, room_draw_params| self.run_draw_config(tables, &drawcfg::State { gameplay_frames, room_draw_params, ..state.clone() });
        let (a, b) = (at(0, [0; 2]), at(21, [87; 2]));
        [a.opa.pre != b.opa.pre, a.xlu.pre != b.xlu.pre]
    }

    /// This frame's contents of the dynamic segments, for the OPA and XLU buffers.
    pub fn segment_values(&self, p: &Project, tables: &SceneTables, state: &drawcfg::State) -> [SegmentValues; 2] {
        let cfg = self.run_draw_config(tables, state);
        let ctx = self.ctx(p);
        let mut notes = BTreeSet::new();
        let moving = self.moving_pre(tables, state);
        [(&cfg.opa, moving[0]), (&cfg.xlu, moving[1])].map(|(buf, moving)| {
            let mut v = SegmentValues::default();
            if moving {
                v.read(PRE_SEGMENT, &ctx.materialize(&buf.pre, &mut notes));
            }
            for (&s, b) in &buf.segments {
                if let drawcfg::Bind::Dl(cmds) = &b.bind {
                    v.read(s, &ctx.materialize(cmds, &mut notes));
                }
            }
            v
        })
    }
}

/// Kakariko's windows: what segment 8 holds there (`sKakarikoWindowTextures`), the only thing the
/// village's rooms load from it.
const KAKARIKO_WINDOW_SOURCE: u32 = 0x0800_0000;

/// A departure from the game's data (the user's call, 2026-10-13): Kakariko's window panels stand
/// 6 to 10 units in front of their walls in its rooms, which looks like a window
/// floating off the house. Each panel (the triangles textured from segment 8, grouped by their
/// plane) is moved towards the wall right behind it by half the gap: near enough not to float,
/// far enough not to fight the wall for depth. Panels with no wall behind them stay put.
pub fn kakariko_windows_halfway(file: &str, meshes: &mut [RoomMesh]) {
    if file != "spot01_scene" {
        return;
    }
    let is_window = |d: &DrawList, material: usize| d.materials[material].textures.iter().flatten().any(|t| d.textures[t.image].source_addr == Some(KAKARIKO_WINDOW_SOURCE));
    // The walls: every other triangle of the scene's rooms.
    let mut walls: Vec<[Vec3; 3]> = Vec::new();
    for m in meshes.iter() {
        for d in m.entries.iter().flat_map(|e| [e.opa.as_ref(), e.xlu.as_ref()]).flatten() {
            for b in d.batches.iter().filter(|b| !is_window(d, b.material)) {
                walls.extend(b.vertices.chunks_exact(3).map(|t| [t[0].pos, t[1].pos, t[2].pos]));
            }
        }
    }
    let normal = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    // The gap from a point on a panel facing `n` to the wall behind it: the nearest wall triangle
    // facing the same way, under the point.
    let gap = |p: Vec3, n: Vec3| -> Option<f32> {
        let mut best: Option<f32> = None;
        for w in &walls {
            let wn = normal(w);
            if wn.dot(n) < 0.95 {
                continue;
            }
            let d = (p - w[0]).dot(wn);
            if !(0.5..30.0).contains(&d) {
                continue;
            }
            let q = p - wn * d;
            let inside = (0..3).all(|i| (w[(i + 1) % 3] - w[i]).cross(q - w[i]).dot(wn) >= -0.01);
            if inside && best.is_none_or(|b| d < b) {
                best = Some(d);
            }
        }
        best
    };
    for e in meshes.iter_mut().flat_map(|m| m.entries.iter_mut()) {
        for d in [e.opa.as_mut(), e.xlu.as_mut()].into_iter().flatten() {
            for bi in 0..d.batches.len() {
                if !is_window(d, d.batches[bi].material) {
                    continue;
                }
                // The batch's panels by plane (the normal and the plane's offset, rounded).
                let tris: Vec<[Vec3; 3]> = d.batches[bi].vertices.chunks_exact(3).map(|t| [t[0].pos, t[1].pos, t[2].pos]).collect();
                let mut panels: HashMap<(i32, i32, i32, i32), Vec<usize>> = HashMap::new();
                for (i, t) in tris.iter().enumerate() {
                    let n = normal(t);
                    let key = ((n.x * 100.0).round() as i32, (n.y * 100.0).round() as i32, (n.z * 100.0).round() as i32, n.dot(t[0]).round() as i32);
                    panels.entry(key).or_default().push(i);
                }
                for idx in panels.values() {
                    let n = normal(&tris[idx[0]]);
                    let gaps: Vec<f32> = idx.iter().filter_map(|&i| gap((tris[i][0] + tris[i][1] + tris[i][2]) / 3.0, n)).collect();
                    let Some(g) = gaps.iter().copied().reduce(f32::min) else { continue };
                    for &i in idx {
                        for v in &mut d.batches[bi].vertices[i * 3..i * 3 + 3] {
                            v.pos -= n * (g * 0.5);
                        }
                    }
                }
            }
        }
    }
}
