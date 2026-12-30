//! Scene draw configs (`Scene_DrawConfig*` in `z_scene_table.c`), ported: what each scene's
//! draw config puts in the dynamic segments every frame (texture scroll tile sizes, env and
//! prim colours), which the renderer applies to the room meshes' dynamic materials.
//!
//! The meshes themselves are built at import time with the draw config's output for the
//! layer (segment bindings to static data, and the geometry of any display list it calls).
//! At runtime only the per-frame values matter; `segment_values` returns them for the ported
//! configs, and `None` for the others, whose materials then keep their import-time (frame 0)
//! values. `oot_import`'s tests check each port against the C interpreter (`drawcfg`).
//!
//! The display lists are built with the `z_rcp.c` helpers the configs call (`Gfx_TexScroll`,
//! `Gfx_TwoTexScroll`) and read back with `SegmentValues::read`, the same way the import-time
//! values were.
//!
//! Some configs point a segment at one of two textures by the time of day
//! (`gSPSegment(.., SEGMENTED_TO_VIRTUAL(sKakarikoWindowTextures[nightFlag]))`). The meshes are
//! baked with the layer's choice (day for the day layers, night for the night ones), but the C
//! changes it on the frame `nightFlag` does, inside the layer: `segment_textures` says which
//! texture each such segment holds this frame, and the room draw puts it in place of what the
//! mesh loaded from that segment (`DrawParams::texture_images`, by the load's source address).

use std::collections::BTreeMap;

use eng_gfx::SegmentValues;
use eng_math::{cos_s, sin_s, step_to_s};

use crate::env::clock_time;

/// What a draw config reads: the frame counter and save state, and `roomCtx.drawParams`, which
/// some configs keep their own state in across frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawConfigState {
    /// `play->gameplayFrames`.
    pub gameplay_frames: u32,
    /// `LINK_IS_CHILD`.
    pub child: bool,
    /// `gSaveContext.save.nightFlag`.
    pub night: bool,
    /// `gSaveContext.sceneLayer`.
    pub scene_layer: usize,
    /// `gSaveContext.save.dayTime`.
    pub day_time: u16,
    /// `play->roomCtx.drawParams` ("context-specific data used by the current scene draw config",
    /// `z64.h`). Zeroed on scene load (`Room_Init` clears the room context).
    pub room_draw_params: [i16; 2],
    /// `GET_EVENTCHKINF(EVENTCHKINF_07)`.
    pub event_chk_inf_07: bool,
    /// `GET_EVENTCHKINF(EVENTCHKINF_RESTORED_LAKE_HYLIA)`.
    pub restored_lake_hylia: bool,
    /// `INV_CONTENT(ITEM_COJIRO) == ITEM_COJIRO`.
    pub cojiro: bool,
    /// Out: the Lost Woods' config asked for `Player_PlaySfx(NA_SE_EV_CHICKEN_CRY_M)` this
    /// frame (the caller plays it and clears this).
    pub chicken_cry: bool,
    /// `play->sceneId`.
    pub scene_id: u16,
    /// Out: the Temple of Time's config on layer 5 turned the custom lens flare on
    /// (`gCustomLensFlareOn`, `gCustomLensFlarePos`, `gLensFlareScale`,
    /// `gLensFlareColorIntensity`, `gLensFlareGlareStrength`), taken by the play state
    /// (`EnvStatics::custom_lens_flare`).
    pub custom_lens_flare: Option<CustomLensFlare>,
    /// `play->roomCtx.curRoom.num`.
    pub cur_room: i8,
    /// `Scene_DrawConfigJabuJabu`'s statics: the code segment's, so they carry over scene
    /// changes.
    pub jabu: JabuStatics,
    /// Out: the view's distortion the config set this frame (`View_SetDistortionOrientation`,
    /// `_Scale`, `_Speed` on `play->view`), if it did.
    pub distortion: Option<DistortionSet>,
    /// Out: the matrix the config put on segment 0x0D of the OPA buffer this frame
    /// (`MATRIX_FINALIZE`), which the rooms' lists multiply onto theirs (their site matrices,
    /// `eng_gfx::DrawList::site_bases`).
    pub segment_matrix: Option<glam::Mat4>,
}

/// `Scene_DrawConfigJabuJabu`'s statics (`z_scene_table.c`): `D_8012A39C` and `D_8012A3A0`, the
/// breathing's two phases, and `D_8012A398`, the walls' pulse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JabuStatics {
    pub d_8012a39c: i16,
    pub d_8012a3a0: i16,
    pub d_8012a398: f32,
}

impl Default for JabuStatics {
    fn default() -> JabuStatics {
        JabuStatics { d_8012a39c: 538, d_8012a3a0: 4272, d_8012a398: 0.0 }
    }
}

/// The view's distortion a draw config sets (`View_SetDistortionOrientation`, `_Scale`,
/// `_Speed`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistortionSet {
    pub orientation: [f32; 3],
    pub scale: [f32; 3],
    pub speed: f32,
}

/// The custom lens flare's globals (`z_kankyo.c`), as a draw config sets them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomLensFlare {
    pub pos: [f32; 3],
    pub scale: i16,
    pub color_intensity: f32,
    pub glare_strength: i16,
}

/// `SCENE_CASTLE_COURTYARD_GUARDS_DAY` (`scene_table.h`).
const SCENE_CASTLE_COURTYARD_GUARDS_DAY: u16 = 0x45;

impl DrawConfigState {
    /// `IS_CUTSCENE_LAYER` (`macros.h`): `gSaveContext.sceneLayer > 3`.
    fn is_cutscene_layer(&self) -> bool {
        self.scene_layer > 3
    }
}

/// A display list under construction (`Graph_Alloc`'d `Gfx`s).
type Dl = Vec<(u32, u32)>;

/// The segments a draw config set in the OPA and XLU buffers to display lists it built.
/// (Segments set to pointers into the scene's data don't change per frame and aren't here.)
#[derive(Default)]
struct Buffers {
    opa: BTreeMap<u8, Dl>,
    xlu: BTreeMap<u8, Dl>,
}

impl Buffers {
    fn values(&self) -> [SegmentValues; 2] {
        [&self.opa, &self.xlu].map(|b| {
            let mut v = SegmentValues::default();
            for (&s, dl) in b {
                v.read(s, dl);
            }
            v
        })
    }
}

const G_TX_RENDERTILE: u32 = 0;

fn g_dp_pipe_sync() -> (u32, u32) {
    (0xE700_0000, 0)
}
pub(crate) fn g_dp_tile_sync() -> (u32, u32) {
    (0xE800_0000, 0)
}
pub(crate) fn g_sp_end_display_list() -> (u32, u32) {
    (0xDF00_0000, 0)
}
/// `gDPSetTileSize` (`gbi.h`: `G_SETTILESIZE`, 12-bit fields).
pub(crate) fn g_dp_set_tile_size(tile: u32, uls: u32, ult: u32, lrs: u32, lrt: u32) -> (u32, u32) {
    (0xF200_0000 | ((uls & 0xFFF) << 12) | (ult & 0xFFF), ((tile & 7) << 24) | ((lrs & 0xFFF) << 12) | (lrt & 0xFFF))
}
/// `gDPSetEnvColor`: each component through `_SHIFTL(v, s, 8)`, i.e. `(u32)v & 0xFF`.
fn g_dp_set_env_color(r: u32, g: u32, b: u32, a: u32) -> (u32, u32) {
    (0xFB00_0000, ((r & 0xFF) << 24) | ((g & 0xFF) << 16) | ((b & 0xFF) << 8) | (a & 0xFF))
}
/// `gDPSetPrimColor(pkt, m, l, r, g, b, a)`.
fn g_dp_set_prim_color(m: u32, l: u32, r: u32, g: u32, b: u32, a: u32) -> (u32, u32) {
    (0xFA00_0000 | ((m & 0xFF) << 8) | (l & 0xFF), ((r & 0xFF) << 24) | ((g & 0xFF) << 16) | ((b & 0xFF) << 8) | (a & 0xFF))
}

/// `Gfx_TexScroll` (`z_rcp.c`).
pub fn gfx_tex_scroll(x: u32, y: u32, width: i32, height: i32) -> Dl {
    let (x, y) = (x % (512 << 2), y % (512 << 2));
    vec![
        g_dp_tile_sync(),
        g_dp_set_tile_size(G_TX_RENDERTILE, x, y, x.wrapping_add(((width - 1) << 2) as u32), y.wrapping_add(((height - 1) << 2) as u32)),
        g_sp_end_display_list(),
    ]
}

/// `Gfx_TwoTexScroll` (`z_rcp.c`).
#[allow(clippy::too_many_arguments)]
pub fn gfx_two_tex_scroll(tile1: u32, x1: u32, y1: u32, width1: i32, height1: i32, tile2: u32, x2: u32, y2: u32, width2: i32, height2: i32) -> Dl {
    let (x1, y1, x2, y2) = (x1 % (512 << 2), y1 % (512 << 2), x2 % (512 << 2), y2 % (512 << 2));
    vec![
        g_dp_tile_sync(),
        g_dp_set_tile_size(tile1, x1, y1, x1.wrapping_add(((width1 - 1) << 2) as u32), y1.wrapping_add(((height1 - 1) << 2) as u32)),
        g_dp_tile_sync(),
        g_dp_set_tile_size(tile2, x2, y2, x2.wrapping_add(((width2 - 1) << 2) as u32), y2.wrapping_add(((height2 - 1) << 2) as u32)),
        g_sp_end_display_list(),
    ]
}

/// `Gfx_TwoTexScrollEnvColor` (`z_rcp.c`): `Gfx_TwoTexScroll`'s tile sizes, then
/// `gDPSetEnvColor(r, g, b, a)`.
#[allow(clippy::too_many_arguments)]
pub fn gfx_two_tex_scroll_env_color(tile1: u32, x1: u32, y1: u32, width1: i32, height1: i32, tile2: u32, x2: u32, y2: u32, width2: i32, height2: i32, r: u32, g: u32, b: u32, a: u32) -> Dl {
    let mut dl = gfx_two_tex_scroll(tile1, x1, y1, width1, height1, tile2, x2, y2, width2, height2);
    let end = dl.pop();
    dl.push(g_dp_set_env_color(r, g, b, a));
    dl.extend(end);
    dl
}

/// `Gfx_TwoTexScrollPrimColor` (`z_rcp.c`): `Gfx_TwoTexScroll`'s tile sizes, then
/// `gDPSetPrimColor(0, 0, r, g, b, a)`.
#[allow(clippy::too_many_arguments)]
pub fn gfx_two_tex_scroll_prim_color(tile1: u32, x1: u32, y1: u32, width1: i32, height1: i32, tile2: u32, x2: u32, y2: u32, width2: i32, height2: i32, r: u32, g: u32, b: u32, a: u32) -> Dl {
    let mut dl = gfx_two_tex_scroll(tile1, x1, y1, width1, height1, tile2, x2, y2, width2, height2);
    let end = dl.pop();
    dl.push(g_dp_set_prim_color(0, 0, r, g, b, a));
    dl.extend(end);
    dl
}

/// What the draw config of a place with flowing materials of its own starts with. After it, how
/// each of segments 8 to 15 scrolls: `3,-12;0,40`, in 256ths of the picture an update.
pub const OWN_SCROLLS: &str = "own:";

/// The draw config's name for a place's own `scrolls` (`place_model::Model::scrolls`).
pub fn own_scrolls_name(scrolls: &[[i32; 2]]) -> String {
    let each: Vec<String> = scrolls.iter().map(|[u, v]| format!("{u},{v}")).collect();
    format!("{OWN_SCROLLS}{}", each.join(";"))
}

/// The segments' values for `own_scrolls_name`'s scrolls: a tile 64 wide has 256 quarter texels, so
/// one repeat of the picture is 256 whatever its size is.
fn own_scrolls(s: &str, frames: u32) -> [SegmentValues; 2] {
    let v = own_scroll_values(s, frames);
    [v.clone(), v]
}

/// The same for one of the project's models: `name` is `own_scrolls_name`'s.
pub fn own_scroll_values(name: &str, frames: u32) -> SegmentValues {
    let s = name.strip_prefix(OWN_SCROLLS).unwrap_or(name);
    let mut v = SegmentValues::default();
    if s.is_empty() {
        return v;
    }
    for (i, one) in s.split(';').enumerate().take(8) {
        let mut at = one.split(',').map(|n| (n.parse::<i64>().unwrap_or(0) * frames as i64).rem_euclid(256) as u16);
        v.tiles[8 + i][0] = Some((at.next().unwrap_or(0), at.next().unwrap_or(0)));
    }
    v
}

/// `Scene_DrawConfigDefault`: `sDefaultDisplayList` into both buffers, no segments.
fn draw_config_default(_st: &mut DrawConfigState, _b: &mut Buffers) {}

/// `Scene_DrawConfigHyruleField` (Hyrule Field): the river's scrolling textures on segments 8 and
/// 9, and at night a display list on segment 0xA that fades the lit-window overlay
/// (`spot00_room_0DL_012B20`) in with `roomCtx.drawParams[0]` as its prim alpha.
fn draw_config_spot00(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 128, 32, 32, 1, f % 128, f.wrapping_mul(3) % 128, 32, 32));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(10) % 128, 32, 32, 1, f % 128, f.wrapping_mul(10) % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
    let t = st.day_time as i32;
    let dl = if t > clock_time(7, 0) && t <= clock_time(18, 30) {
        vec![g_sp_end_display_list()]
    } else {
        if t > clock_time(18, 30) {
            if st.room_draw_params[0] != 255 {
                step_to_s(&mut st.room_draw_params[0], 255, 5);
            }
        } else if t >= clock_time(6, 0) && st.room_draw_params[0] != 0 {
            step_to_s(&mut st.room_draw_params[0], 0, 10);
        }
        // The gSPDisplayList(spot00_room_0DL_012B20) between them draws geometry that is in
        // the meshes; SegmentValues::read skips it.
        vec![g_dp_set_prim_color(0, 0, 255, 255, 255, st.room_draw_params[0] as u32), (0xDE00_0000, 0), g_sp_end_display_list()]
    };
    b.xlu.insert(0x0A, dl);
}

/// `Scene_DrawConfigKokiriForest` (Kokiri Forest): the stream and waterfall scroll on segments 8
/// and 9, env colours on 0xA (alpha `spA3`) and 0xB (alpha `spA0 * 0.1`), and a scroll by
/// `roomCtx.drawParams[0]` on 0xC.
fn draw_config_spot04(st: &mut DrawConfigState, b: &mut Buffers) {
    let mut sp_a3: u8 = 128;
    let mut sp_a0: u16 = 500;
    let f = st.gameplay_frames;
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(10) % 128, 32, 32, 1, f % 128, f.wrapping_mul(10) % 128, 32, 32));
    if st.scene_layer == 4 {
        sp_a3 = 255u8.wrapping_sub(st.room_draw_params[0] as u8);
    } else if st.scene_layer == 6 {
        sp_a0 = (st.room_draw_params[0] as i32 + 500) as u16;
    } else if (!st.is_cutscene_layer() || !st.child) && st.event_chk_inf_07 {
        sp_a0 = 2150;
    }
    let seg_a = vec![g_dp_pipe_sync(), g_dp_set_env_color(128, 128, 128, sp_a3 as u32), g_sp_end_display_list()];
    // The float `spA0 * 0.1f` goes through `_SHIFTL`'s `(u32)` cast.
    let seg_b = vec![g_dp_pipe_sync(), g_dp_set_env_color(128, 128, 128, (sp_a0 as f32 * 0.1) as u32), g_sp_end_display_list()];
    b.opa.insert(0x0A, seg_a);
    b.xlu.insert(0x0B, seg_b.clone());
    b.opa.insert(0x0B, seg_b);
    let scroll = (-(st.room_draw_params[0] as f32) * 0.02) as i16 as u32;
    b.opa.insert(0x0C, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, scroll, 32, 16, 1, 0, scroll, 32, 16));
}

/// `Scene_DrawConfigDekuTree` (the Deku Tree): a scroll on segment 9. Segment 8 points at the
/// day or night texture (`sDekuTreeEntranceTextures[nightFlag]`), which is static data in the meshes.
fn draw_config_ydan(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - (f % 128), f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
}

/// `Scene_DrawConfigGerudoValley` (Gerudo Valley): the river and the waterfalls' scrolls on
/// segments 8 to 0xD (0xB in the OPA buffer).
fn draw_config_spot09(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f.wrapping_mul(3) % 1024, 32, 256, 1, 0, f.wrapping_mul(3) % 1024, 32, 256));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 256, 64, 64, 1, 0, f % 256, 64, 64));
    b.xlu.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f.wrapping_mul(2) % 128, 32, 32, 1, 0, f.wrapping_mul(2) % 128, 32, 32));
    b.opa.insert(0x0B, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 32, 32, 1, 0, 127 - f.wrapping_mul(3) % 128, 32, 32));
    b.xlu.insert(0x0C, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 128, 32, 32, 1, 0, f % 128, 32, 32));
    b.xlu.insert(0x0D, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 64, 16, 16, 1, 0, f % 64, 16, 16));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigLostWoods` (the Lost Woods): the water's scrolls on segments 8 and 9; with
/// Cojiro owned, once, 50 frames in, his cry (`roomCtx.drawParams[0]` set when it's done,
/// `drawParams[1]` the frames).
fn draw_config_spot10(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, f % 128, 0, 32, 16, 1, f % 128, 0, 32, 16));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    // gDPSetEnvColor(POLY_XLU_DISP / POLY_OPA_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
    if st.room_draw_params[0] == 0 && st.cojiro {
        if st.room_draw_params[1] == 50 {
            st.chicken_cry = true;
            st.room_draw_params[0] = 1;
        }
        st.room_draw_params[1] = st.room_draw_params[1].wrapping_add(1);
    }
}

/// `Scene_DrawConfigDeathMountainTrail` (Death Mountain Trail): at night (from 18:00 to 7:00)
/// a display list on segment 8 that fades the lit overlay (`spot16_room_0DL_00AA48`) in with
/// `roomCtx.drawParams[0]` as its prim alpha (out again from 6:00).
fn draw_config_spot16(st: &mut DrawConfigState, b: &mut Buffers) {
    let t = st.day_time as i32;
    let dl = if t > clock_time(7, 0) && t <= clock_time(18, 0) {
        vec![g_sp_end_display_list()]
    } else {
        if t > clock_time(18, 0) {
            if st.room_draw_params[0] != 255 {
                step_to_s(&mut st.room_draw_params[0], 255, 5);
            }
        } else if t >= clock_time(6, 0) && st.room_draw_params[0] != 0 {
            step_to_s(&mut st.room_draw_params[0], 0, 10);
        }
        // The gSPDisplayList(spot16_room_0DL_00AA48) draws geometry that is in the meshes.
        vec![g_dp_set_prim_color(0, 0, 255, 255, 255, st.room_draw_params[0] as u32), (0xDE00_0000, 0), g_sp_end_display_list()]
    };
    b.xlu.insert(0x08, dl);
}

/// `Scene_DrawConfigHyruleCastle` (Hyrule Castle's grounds): the moat's and the drain's
/// waterfall's scrolls on segments 8 and 9.
fn draw_config_spot15(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(10) % 128, 32, 32, 1, f % 128, f.wrapping_mul(10) % 128, 32, 32));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 128, 32, 32, 1, f % 128, f.wrapping_mul(3) % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `(u8)(f)` of a float: MIPS `trunc.w.s`, then the low byte (Rust's `as u8` saturates).
fn u8_of(f: f32) -> u32 {
    (f as i32) as u8 as u32
}

/// `Scene_DrawConfigTempleOfTime` (the Temple of Time): prim and env colours on segments 8 to
/// 0xD in both buffers, faded by `roomCtx.drawParams[0]` (the light from the Door of Time,
/// `CS_MISC_*` cues) and `drawParams[1]` (the Triforce's flash, `CS_MISC_TRIFORCE_FLASH`); on
/// layer 5 the custom lens flare at the window.
fn draw_config_tokinoma(st: &mut DrawConfigState, b: &mut Buffers) {
    let temp = st.room_draw_params[0] as f32 / 255.0;
    let p0 = st.room_draw_params[0] as u32;
    let p1 = st.room_draw_params[1] as u32;
    // Each component is an int expression; gDPSetPrimColor's _SHIFTL keeps its low byte.
    let seg8 = vec![g_dp_set_prim_color(0, 0, 255 - u8_of(185.0 * temp), 255 - u8_of(145.0 * temp), 255 - u8_of(105.0 * temp), 255), g_sp_end_display_list()];
    let seg9 = vec![g_dp_set_prim_color(0, 0, 76 + u8_of(6.0 * temp), 76 + u8_of(34.0 * temp), 76 + u8_of(74.0 * temp), 255), g_sp_end_display_list()];
    let seg_a = vec![g_dp_pipe_sync(), g_dp_set_env_color(0, 0, 0, p0), g_sp_end_display_list()];
    let grey = 89 + u8_of(166.0 * temp);
    let seg_b = vec![g_dp_set_prim_color(0, 0, grey, grey, grey, 255), g_dp_pipe_sync(), g_dp_set_env_color(0, 0, 0, p0), g_sp_end_display_list()];
    let white = 255 + u8_of(179.0 * temp);
    let seg_c = vec![g_dp_set_prim_color(0, 0, white, white, white, 255), g_dp_pipe_sync(), g_dp_set_env_color(0, 0, 0, p0), g_sp_end_display_list()];
    let seg_d = vec![g_dp_pipe_sync(), g_dp_set_env_color(0, 0, 0, p1), g_sp_end_display_list()];
    for (s, dl) in [(0x08, seg8), (0x09, seg9), (0x0A, seg_a), (0x0B, seg_b), (0x0C, seg_c), (0x0D, seg_d)] {
        b.opa.insert(s, dl.clone());
        b.xlu.insert(s, dl);
    }
    if st.scene_layer == 5 {
        st.custom_lens_flare = Some(CustomLensFlare { pos: [-20.0, 1220.0, -684.0], scale: 10, color_intensity: 8.0, glare_strength: 200 });
    }
}

/// `Scene_DrawConfigCastleCourtyardGuards` (the guards' courtyard, by day and by night): the
/// water's scroll on segment 8, and by day the fountain's on 9.
fn draw_config_hairal_niwa(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 128, 32, 32, 1, f % 128, f.wrapping_mul(3) % 128, 32, 32));
    if st.scene_id == SCENE_CASTLE_COURTYARD_GUARDS_DAY {
        b.xlu.insert(0x09, gfx_tex_scroll(0, f.wrapping_mul(10) % 256, 32, 64));
    }
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigCalmWater` (Zelda's courtyard and other still water): the water's slow
/// scroll on segment 8.
fn draw_config_calm_water(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigFishingPond`: the water's scroll on segment 8 in the XLU buffer, with
/// `roomCtx.drawParams[0]` plus 127 as its prim alpha (`Fishing` sets it: 40, or 90 in fog).
fn draw_config_fishing_pond(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let alpha = (st.room_draw_params[0] as i32 + 127) as u32;
    b.xlu.insert(0x08, gfx_two_tex_scroll_prim_color(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32, 255, 255, 255, alpha));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigGrottos` (the grottos): scrolls on segments 8, 9 and 0xC in the XLU buffer,
/// and 0xA, 0xB and 0xD in the OPA buffer.
fn draw_config_kakusiana(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_tex_scroll(0, f % 64, 256, 16));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - (f % 128), f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    b.opa.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 32, 32, 1, 0, 127 - f % 128, 32, 32));
    b.opa.insert(0x0B, gfx_tex_scroll(0, f % 128, 32, 32));
    b.xlu.insert(0x0C, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f.wrapping_mul(50) % 2048, 8, 512, 1, 0, f.wrapping_mul(60) % 2048, 8, 512));
    b.opa.insert(0x0D, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 32, 64, 1, 0, f % 128, 32, 32));
    // gDPSetEnvColor(POLY_XLU_DISP / POLY_OPA_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigGraveExitLightShining` (the ReDead grave, the windmill and Dampé's grave):
/// the exit's light, a scroll on segment 8 in the XLU buffer.
fn draw_config_grave_exit_light_shining(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_tex_scroll(0, f % 64, 256, 16));
    // gDPSetEnvColor(POLY_XLU_DISP / POLY_OPA_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigFairysFountain` (the fairy fountains, the shield grave): the water's scroll
/// on segment 8 and the exit's light on segment 9, both in the XLU buffer.
fn draw_config_fairys_fountain(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 128, 32, 32, 1, f % 128, f.wrapping_mul(3) % 128, 32, 32));
    b.xlu.insert(0x09, gfx_tex_scroll(0, f % 64, 256, 16));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigGreatFairyFountain` (`SDC_GREAT_FAIRYS_FOUNTAIN`: the Great Fairies'
/// fountains): two scrolls of the water and the light, on segments 8 (32 by 64) and 9 (32 by
/// 32), both in the XLU buffer.
fn draw_config_great_fairys_fountain(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 256, 32, 64, 1, f % 128, f.wrapping_mul(3) % 256, 32, 64));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f.wrapping_mul(3) % 128, 32, 32, 1, f % 128, f.wrapping_mul(3) % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigChamberOfTheSages` (`SDC_CHAMBER_OF_THE_SAGES`, `z_scene_table.c:408`: the
/// Chamber of the Sages): the light's scroll on segment 8 (64 by 64, XLU), the floor's two
/// scrolls on segment 0xA (OPA) and the falling light's on 9 (32 by 64 over 32 by 128, XLU).
fn draw_config_chamber_of_the_sages(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_tex_scroll(0, f.wrapping_mul(2) % 256, 64, 64));
    b.opa.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 256, 32, 64, 1, 0, 0, 32, 128));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigRoyalFamilysTomb` (the royal tomb): the exit's light on segment 8, two tall
/// scrolls on segments 9 and 0xB (XLU), and the water's on segment 0xA (OPA).
fn draw_config_royal_familys_tomb(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_tex_scroll(0, f % 64, 256, 16));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f.wrapping_mul(60) % 2048, 8, 512, 1, 0, f.wrapping_mul(50) % 2048, 8, 512));
    b.opa.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, 0, 32, 32, 1, f % 128, 0, 32, 32));
    b.xlu.insert(0x0B, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 1023 - f.wrapping_mul(6) % 1024, 16, 256, 1, 0, 1023 - f.wrapping_mul(3) % 1024, 16, 256));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigMarketGuardHouse` (the market's guard house): its two window views on
/// segments 8 and 9 (`segment_textures`); no display lists.
fn draw_config_miharigoya(_st: &mut DrawConfigState, _b: &mut Buffers) {
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigKakarikoVillage` (Kakariko): its windows on segment 8
/// (`segment_textures`); no display lists.
fn draw_config_spot01(_st: &mut DrawConfigState, _b: &mut Buffers) {
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigLonLonRanch` (Lon Lon Ranch): its windows on segment 8 (`segment_textures`);
/// no display lists.
fn draw_config_spot20(_st: &mut DrawConfigState, _b: &mut Buffers) {
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigLonLonBuildings` (Talon's house, `souko`): its entrance on segment 8
/// (`segment_textures`); no display lists.
fn draw_config_souko(_st: &mut DrawConfigState, _b: &mut Buffers) {
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigLakesideLaboratory` (the lakeside laboratory): scrolls on segment 8 in the
/// OPA buffer, 0xA and 9 in the XLU one (the tank's water).
fn draw_config_hylia_labo(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 32, 32, 1, 0, f % 128, 32, 32));
    b.xlu.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    b.xlu.insert(0x09, gfx_tex_scroll(0, 255 - f.wrapping_mul(10) % 256, 32, 64));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigLakeHylia` (Lake Hylia): in a cutscene layer, or for an adult before the Water
/// Temple (`EVENTCHKINF_RESTORED_LAKE_HYLIA`), `roomCtx.drawParams[0]` becomes 87 (and stays);
/// scrolls on segments 8 and 9 in the OPA buffer with the env colour's alpha `drawParams[0] + 168`
/// (`Gfx_TwoTexScrollEnvColor`): 168 for a child's lake, 255 (87 + 168) for the drained one.
fn draw_config_spot06(st: &mut DrawConfigState, b: &mut Buffers) {
    if st.is_cutscene_layer() || (!st.child && !st.restored_lake_hylia) {
        st.room_draw_params[0] = 87;
    }
    let f = st.gameplay_frames;
    // The alpha through _SHIFTL(a, 0, 8): the s32's low byte.
    let a = (st.room_draw_params[0] as i32 + 168) as u32;
    b.opa.insert(0x08, gfx_two_tex_scroll_env_color(G_TX_RENDERTILE, f, f, 32, 32, 1, 0, 0, 32, 32, 0, 0, 0, a));
    b.opa.insert(0x09, gfx_two_tex_scroll_env_color(G_TX_RENDERTILE, f.wrapping_neg(), f.wrapping_neg(), 32, 32, 1, 0, 0, 16, 64, 0, 0, 0, a));
    // gDPSetEnvColor(POLY_OPA_DISP, 255, 255, 255, 128): straight into the buffer, so already in
    // the meshes.
}

/// `Scene_DrawConfigGoronCity` (Goron City): a scroll on segment 8 in the OPA buffer, and its
/// entrance on segment 8 in the XLU buffer (`segment_textures`).
fn draw_config_spot18(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 127 - f % 128, 32, 32, 1, f % 128, 0, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigZorasDomain` (Zora's Domain): a scroll on segment 0xC in the OPA buffer (its
/// second tile down by `127 - gameplayFrames % 128`, still for an adult: the ice), and its
/// entrance on segment 8 in the XLU buffer (`segment_textures`).
fn draw_config_spot07(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let var = if !st.child { 0 } else { 127 - f % 128 };
    b.opa.insert(0x0C, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 64, 32, 1, 0, var, 64, 32));
    // gDPSetEnvColor(POLY_OPA_DISP, 128, 128, 128, 128): straight into the buffer, so already in
    // the meshes.
}

/// `Scene_DrawConfigDodongosCavern` (Dodongo's Cavern): a scroll on segment 9 in the XLU buffer
/// and on 0xA in the OPA one; the skull's eyes' env colours on 0xB and 0xC, their alpha
/// `roomCtx.drawParams[BGDODOAGO_EYE_LEFT]` and `[BGDODOAGO_EYE_RIGHT]` (which `Bg_Dodoago`
/// raises as each eye lights). The entrance by `nightFlag` on segment 8 and the lava floor's
/// eight frames on segment 9 (OPA) are `segment_textures`'.
fn draw_config_ddan(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, f % 256, 0, 64, 32, 1, 0, f % 128, 64, 32));
    b.opa.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 128, 32, 32, 1, 0, f.wrapping_mul(2) % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
    for (seg, eye) in [(0x0B, BGDODOAGO_EYE_LEFT), (0x0C, BGDODOAGO_EYE_RIGHT)] {
        // gDPSetEnvColor's alpha through _SHIFTL(a, 0, 8): the s16's low byte.
        b.opa.insert(seg, vec![g_dp_pipe_sync(), g_dp_set_env_color(255, 255, 255, st.room_draw_params[eye] as u32), g_sp_end_display_list()]);
    }
}

/// `Scene_DrawConfigZorasRiver` (Zora's River): the river's and the falls' scrolls on segments 8,
/// 9 and 0xA in the XLU buffer, the same but for their speed down the texture (6, 3 and 1 a
/// frame).
fn draw_config_spot03(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    for (seg, speed) in [(0x08, 6u32), (0x09, 3), (0x0A, 1)] {
        let y = f.wrapping_mul(speed) % 128;
        b.xlu.insert(seg, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, y, 32, 32, 1, f % 128, y, 32, 32));
    }
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigZorasFountain` (Zora's Fountain): a scroll on segment 8 in the OPA buffer, and
/// two on segments 9 (64 by 64) and 0xA (32 by 32) in the XLU buffer.
fn draw_config_spot08(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, f % 128, 0, 32, 32, 1, 0, 0, 32, 32));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 255 - f.wrapping_mul(2) % 256, 64, 64, 1, 0, 255 - f.wrapping_mul(2) % 256, 64, 64));
    b.xlu.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 128, 32, 32, 1, 0, f % 128, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `SCENE_JABU_JABU` (`scene_table.h`: 0x02).
const SCENE_JABU_JABU: u16 = 0x02;

/// `MATRIX_FINALIZE`'s fixed point (`Matrix_ToMtx`: s15.16, the fraction truncated).
fn mtx_fixed(v: f32) -> f32 {
    (v * 65536.0) as i32 as f32 / 65536.0
}

/// `Scene_DrawConfigJabuJabu` (Jabu-Jabu's Belly, and Barinade's room): in Jabu-Jabu two scrolls
/// on segments 8 and 0xB in the OPA buffer, elsewhere one on 8; the view's breathing
/// (`View_SetDistortion*`, its two phases a 36th of a turn on each frame); the pulse quickened
/// after a hit on the flesh (`func_8002F9EC` sets `roomCtx.drawParams[0]` 1: `drawParams[1]` up
/// 200 a frame to 1200, then down 30 a frame to 0) and the walls' pulse on segment 0x0D: a scale
/// of `sin(D_8012A398) × 0.8` up (1.005 across but in room 2), `D_8012A398` 0.15 on each frame
/// plus `drawParams[1]` thousandths. `FrameAdvance_IsEnabled` is never on.
fn draw_config_jabu_jabu(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    if st.scene_id == SCENE_JABU_JABU {
        b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, f % 128, f.wrapping_mul(2) % 128, 32, 32, 1, 127 - f % 128, f.wrapping_mul(2) % 128, 32, 32));
        b.opa.insert(0x0B, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 255 - f.wrapping_mul(4) % 256, 32, 64, 1, 0, 255 - f.wrapping_mul(4) % 256, 32, 64));
    } else {
        b.opa.insert(0x08, gfx_tex_scroll(127u32.wrapping_sub(f) % 128, f % 128, 32, 32));
    }
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
    let j = &mut st.jabu;
    j.d_8012a39c = j.d_8012a39c.wrapping_add(1820);
    j.d_8012a3a0 = j.d_8012a3a0.wrapping_add(1820);
    let temp = 0.020000001f32;
    // (360.00018f / 65535.0f) * (M_PI / 180.0f), M_PI a float (libc/math.h).
    let turn = (360.00018f32 / 65535.0) * (3.14159265358979323846f32 / 180.0);
    let (a, c) = (j.d_8012a39c, j.d_8012a3a0);
    st.distortion = Some(DistortionSet {
        orientation: [turn * temp * cos_s(a), turn * temp * sin_s(a), turn * temp * sin_s(c)],
        scale: [1.0 + 0.79999995 * temp * sin_s(c), 1.0 + 0.39999998 * temp * cos_s(c), 1.0 + 1.0 * temp * cos_s(a)],
        speed: 0.95,
    });
    let dp = &mut st.room_draw_params;
    match dp[0] {
        1 => {
            if dp[1] < 1200 {
                dp[1] += 200;
            } else {
                dp[0] += 1;
            }
        }
        2 => {
            if dp[1] > 0 {
                dp[1] -= 30;
            } else {
                dp[1] = 0;
                dp[0] = 0;
            }
        }
        _ => {}
    }
    st.jabu.d_8012a398 += 0.15 + dp[1] as f32 * 0.001;
    let up = st.jabu.d_8012a398.sin() * 0.8;
    let across = if st.cur_room == 2 { 1.0 } else { 1.005 };
    st.segment_matrix = Some(glam::Mat4::from_scale(glam::Vec3::new(mtx_fixed(across), mtx_fixed(up), mtx_fixed(across))));
}

/// `BgDodoagoEye` (`z_bg_dodoago.h`): the index of each eye's glow in `roomCtx.drawParams`.
pub const BGDODOAGO_EYE_LEFT: usize = 0;
pub const BGDODOAGO_EYE_RIGHT: usize = 1;

/// A texture a draw config points a segment at this frame
/// (`gSPSegment(.., SEGMENTED_TO_VIRTUAL(texture))`): in the OPA buffer, or the XLU one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentTexture {
    pub segment: u8,
    pub xlu: bool,
    /// The texture's file and symbol in the pack (`keys::texture`).
    pub file: &'static str,
    pub symbol: &'static str,
}

/// `sKakarikoWindowTextures` (by `nightFlag`).
const KAKARIKO_WINDOW_TEXTURES: [&str; 2] = ["gKakarikoVillageDayWindowTex", "gKakarikoVillageNightWindowTex"];
/// `sGuardHouseView1Textures`, `sGuardHouseView2Textures` (day, night).
const GUARD_HOUSE_VIEW1_TEXTURES: [&str; 2] = ["gGuardHouseOutSideView1DayTex", "gGuardHouseOutSideView1NightTex"];
const GUARD_HOUSE_VIEW2_TEXTURES: [&str; 2] = ["gGuardHouseOutSideView2DayTex", "gGuardHouseOutSideView2NightTex"];

/// `Scene_DrawConfigKakarikoVillage`'s segment 8: the windows lit by night.
fn textures_spot01(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: false, file: "spot01_scene", symbol: KAKARIKO_WINDOW_TEXTURES[st.night as usize] }]
}

/// `Scene_DrawConfigMarketGuardHouse`'s segments 8 (view 2) and 9 (view 1): the outside by
/// `nightFlag` for a child, always the night's for an adult (Castle Town is ruined).
fn textures_miharigoya(st: &DrawConfigState) -> Vec<SegmentTexture> {
    let var = if !st.child { 1 } else { st.night as usize };
    vec![
        SegmentTexture { segment: 0x08, xlu: false, file: "miharigoya_scene", symbol: GUARD_HOUSE_VIEW2_TEXTURES[var] },
        SegmentTexture { segment: 0x09, xlu: false, file: "miharigoya_scene", symbol: GUARD_HOUSE_VIEW1_TEXTURES[var] },
    ]
}

/// `sLonLonRanchWindowTextures` (by `nightFlag`; the C's names, `Range` and `Windows` theirs).
const LON_LON_RANCH_WINDOW_TEXTURES: [&str; 2] = ["gLonLonRanchDayWindowTex", "gLonLonRangeNightWindowsTex"];
/// `sLonLonHouseEntranceTextures` (by `nightFlag`).
const LON_LON_HOUSE_ENTRANCE_TEXTURES: [&str; 2] = ["gLonLonHouseDayEntranceTex", "gLonLonHouseNightEntranceTex"];

/// `Scene_DrawConfigLonLonRanch`'s segment 8 (OPA): the windows lit by night.
fn textures_spot20(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: false, file: "spot20_scene", symbol: LON_LON_RANCH_WINDOW_TEXTURES[st.night as usize] }]
}

/// `Scene_DrawConfigLonLonBuildings`' segment 8 (XLU): Talon's house's entrance, the light
/// through it by `nightFlag`.
fn textures_souko(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "souko_scene", symbol: LON_LON_HOUSE_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `sGoronCityEntranceTextures` (by `nightFlag`).
const GORON_CITY_ENTRANCE_TEXTURES: [&str; 2] = ["gGoronCityDayEntranceTex", "gGoronCityNightEntranceTex"];

/// `Scene_DrawConfigGoronCity`'s segment 8 (XLU): the city's entrance, the light through it by
/// `nightFlag`.
fn textures_spot18(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "spot18_scene", symbol: GORON_CITY_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `sZorasDomainEntranceTextures` (by `nightFlag`).
const ZORAS_DOMAIN_ENTRANCE_TEXTURES: [&str; 2] = ["gZorasDomainDayEntranceTex", "gZorasDomainNightEntranceTex"];

/// `Scene_DrawConfigZorasDomain`'s segment 8 (XLU): the Domain's entrance, the light through it by
/// `nightFlag`.
fn textures_spot07(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "spot07_scene", symbol: ZORAS_DOMAIN_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `gDCEntranceTextures` (by `nightFlag`).
const DC_ENTRANCE_TEXTURES: [&str; 2] = ["gDCDayEntranceTex", "gDCNightEntranceTex"];
/// `sDCLavaFloorTextures`.
const DC_LAVA_FLOOR_TEXTURES: [&str; 8] =
    ["gDCLavaFloor1Tex", "gDCLavaFloor2Tex", "gDCLavaFloor3Tex", "gDCLavaFloor4Tex", "gDCLavaFloor5Tex", "gDCLavaFloor6Tex", "gDCLavaFloor7Tex", "gDCLavaFloor8Tex"];

/// `Scene_DrawConfigDodongosCavern`'s segment 8 (OPA): the entrance, the light through it by
/// `nightFlag`; segment 9 (OPA): the lava floor, a frame of eight every two
/// (`(gameplayFrames & 14) >> 1`).
fn textures_ddan(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![
        SegmentTexture { segment: 0x08, xlu: false, file: "ddan_scene", symbol: DC_ENTRANCE_TEXTURES[st.night as usize] },
        SegmentTexture { segment: 0x09, xlu: false, file: "ddan_scene", symbol: DC_LAVA_FLOOR_TEXTURES[((st.gameplay_frames & 14) >> 1) as usize] },
    ]
}

/// `sForestTempleEntranceTextures` (by `nightFlag`).
const FOREST_TEMPLE_ENTRANCE_TEXTURES: [&str; 2] = ["gForestTempleDayEntranceTex", "gForestTempleNightEntranceTex"];

/// `Scene_DrawConfigForestTemple`'s segment 8 (XLU): the temple's entrance, the light through it
/// by `nightFlag`.
fn textures_bmori1(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "Bmori1_scene", symbol: FOREST_TEMPLE_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `sWaterTempleEntranceTextures`, `sIceCavernEntranceTextures` (by `nightFlag`).
const WATER_TEMPLE_ENTRANCE_TEXTURES: [&str; 2] = ["gWaterTempleDayEntranceTex", "gWaterTempleNightEntranceTex"];
const ICE_CAVERN_ENTRANCE_TEXTURES: [&str; 2] = ["gIceCavernDayEntranceTex", "gIceCavernNightEntranceTex"];

/// `Scene_DrawConfigWaterTemple`'s segment 6 (XLU; Master Quest's is 8) and
/// `Scene_DrawConfigIceCavern`'s segment 8 (XLU): the way in, the light through it by `nightFlag`.
fn textures_mizusin(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x06, xlu: true, file: "MIZUsin_scene", symbol: WATER_TEMPLE_ENTRANCE_TEXTURES[st.night as usize] }]
}
fn textures_ice_doukutu(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "ice_doukutu_scene", symbol: ICE_CAVERN_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `sThievesHideoutEntranceTextures`, `sSpiritTempleEntranceTextures`,
/// `sGerudoTrainingGroundEntranceTextures` (by `nightFlag`).
const THIEVES_HIDEOUT_ENTRANCE_TEXTURES: [&str; 2] = ["gThievesHideoutDayEntranceTex", "gThievesHideoutNightEntranceTex"];
const SPIRIT_TEMPLE_ENTRANCE_TEXTURES: [&str; 2] = ["gSpiritTempleDayEntranceTex", "gSpiritTempleNightEntranceTex"];
const GTG_ENTRANCE_TEXTURES: [&str; 2] = ["gGTGDayEntranceTex", "gGTGNightEntranceTex"];
/// `sGerudoFortressWallTextures` (by `nightFlag`: the assets' names are the wrong way round, the
/// one called `Night` is the day's).
const GERUDO_FORTRESS_WALL_TEXTURES: [&str; 2] = ["gGerudoFortressNightWallTex", "gGerudoFortressDayWallTex"];

/// `Scene_DrawConfigThievesHideout`'s, `Scene_DrawConfigSpiritTemple`'s and
/// `Scene_DrawConfigGerudoTrainingGround`'s segment 8 (XLU): the way in, the light through it by
/// `nightFlag`.
fn textures_gerudoway(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "gerudoway_scene", symbol: THIEVES_HIDEOUT_ENTRANCE_TEXTURES[st.night as usize] }]
}
fn textures_jyasinzou(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "jyasinzou_scene", symbol: SPIRIT_TEMPLE_ENTRANCE_TEXTURES[st.night as usize] }]
}
fn textures_men(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: true, file: "men_scene", symbol: GTG_ENTRANCE_TEXTURES[st.night as usize] }]
}

/// `Scene_DrawConfigGerudosFortress`' segment 8 (OPA): the walls' windows by `nightFlag`.
fn textures_spot12(st: &DrawConfigState) -> Vec<SegmentTexture> {
    vec![SegmentTexture { segment: 0x08, xlu: false, file: "spot12_scene", symbol: GERUDO_FORTRESS_WALL_TEXTURES[st.night as usize] }]
}

type TexturesFn = fn(&DrawConfigState) -> Vec<SegmentTexture>;

/// The ported draw configs that point segments at textures by state.
const TEXTURES: &[(&str, TexturesFn)] = &[
    ("SDC_KAKARIKO_VILLAGE", textures_spot01),
    ("SDC_MARKET_GUARD_HOUSE", textures_miharigoya),
    ("SDC_LON_LON_RANCH", textures_spot20),
    ("SDC_LON_LON_BUILDINGS", textures_souko),
    ("SDC_GORON_CITY", textures_spot18),
    ("SDC_DODONGOS_CAVERN", textures_ddan),
    ("SDC_ZORAS_DOMAIN", textures_spot07),
    ("SDC_FOREST_TEMPLE", textures_bmori1),
    ("SDC_WATER_TEMPLE", textures_mizusin),
    ("SDC_ICE_CAVERN", textures_ice_doukutu),
    ("SDC_THIEVES_HIDEOUT", textures_gerudoway),
    ("SDC_SPIRIT_TEMPLE", textures_jyasinzou),
    ("SDC_GERUDO_TRAINING_GROUND", textures_men),
    ("SDC_GERUDOS_FORTRESS", textures_spot12),
];

/// The textures the draw config `sdc` points segments at this frame (empty for the others).
pub fn segment_textures(sdc: &str, st: &DrawConfigState) -> Vec<SegmentTexture> {
    TEXTURES.iter().find(|(n, _)| *n == sdc).map(|(_, f)| f(st)).unwrap_or_default()
}

/// `Scene_DrawConfigForestTemple` (the Forest Temple): the water's scroll on segments 9 (XLU) and
/// 0xA (OPA).
fn draw_config_bmori1(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32);
    b.xlu.insert(0x09, scroll.clone());
    b.opa.insert(0x0A, scroll);
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// The segment standing for the colours a config sets straight in a buffer (outside any
/// display list it binds), where they change every frame: the import marks those as the draw's.
pub const PRE_SEGMENT: u8 = 0xF;

/// `Scene_DrawConfigFireTemple`: the lava's scrolls on segments 8 and 9 (OPA).
fn draw_config_hidan(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 127 - f % 128, 32, 32, 1, 127 - f % 128, 0, 32, 32));
    let (f3, f6) = (f.wrapping_mul(3) % 128, f.wrapping_mul(6) % 128);
    b.opa.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, f3, 127 - f6, 32, 32, 1, f6, 127 - f3, 32, 32));
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 64): straight into the buffers,
    // so already in the meshes.
}

/// `Scene_DrawConfigDeathMountainCrater`: the lava's scroll on segment 8 (OPA), and the OPA
/// buffer's own env colour, its red and green swaying (`coss(gameplayFrames * 1500)`).
fn draw_config_spot17(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 128, 32, 32, 1, 0, f % 128, 32, 32));
    let sway = (eng_math::coss(f.wrapping_mul(1500) as u16) >> 8) as i8;
    let sway = ((sway >> 1) as i32 + 192) as u32 & 0xFF;
    b.opa.insert(PRE_SEGMENT, vec![g_dp_pipe_sync(), g_dp_set_env_color(sway, sway, 255, 128)]);
    // gDPSetEnvColor(POLY_XLU_DISP, 128, 128, 128, 128): already in the meshes.
}

/// `Scene_DrawConfigWaterTemple`: the wet walls' scrolls on segments 8 to 0xB (OPA), their alphas by
/// how far `Bg_Mizu_Water` has the water between its floors (`drawParams[1]`: the level, 0 to 3 up
/// from the bottom, in its high byte, how far between in its low); the water's on 0xC and 0xD (XLU).
fn draw_config_mizusin(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let p = st.room_draw_params[1] as i32;
    let (level, part) = ((p >> 8) & 0xFF, p & 0xFF);
    let wall = |x: u32, a: i32| gfx_two_tex_scroll_env_color(G_TX_RENDERTILE, x, 0, 32, 32, 1, 0, 0, 32, 32, 0, 0, 0, a as u32);
    // Under the water 160, above it 255, `part` at it.
    let at = |n: i32| match level.cmp(&n) {
        std::cmp::Ordering::Equal => part,
        std::cmp::Ordering::Less => 255,
        std::cmp::Ordering::Greater => 160,
    };
    b.opa.insert(0x08, wall(f, at(1)));
    b.opa.insert(0x09, wall(f, at(2)));
    if level != 0 {
        b.opa.insert(0x0A, wall(f, 160));
        b.opa.insert(0x0B, wall(f.wrapping_mul(3), 180));
    } else {
        let t = part as f32 / 200.0;
        b.opa.insert(0x0A, wall(f % 128, 160 + (t * 95.0) as i32));
        b.opa.insert(0x0B, wall(f.wrapping_mul(3), 185 + (t * 70.0) as i32));
    }
    b.xlu.insert(0x0C, gfx_two_tex_scroll_env_color(G_TX_RENDERTILE, f, f, 32, 32, 1, 0, 127u32.wrapping_sub(f), 32, 32, 0, 0, 0, 128));
    let f4 = f.wrapping_mul(4);
    b.xlu.insert(0x0D, gfx_two_tex_scroll_env_color(G_TX_RENDERTILE, f4, 0, 32, 32, 1, f4, 0, 32, 32, 0, 0, 0, 128));
}

/// `Scene_DrawConfigIceCavern`: the ice's scroll on segments 9 (OPA) and 0xA (XLU).
fn draw_config_ice_doukutu(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32);
    b.opa.insert(0x09, scroll.clone());
    b.xlu.insert(0x0A, scroll);
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigWaterTempleBoss`: Morpha's room's scroll on segment 8 (OPA), and the OPA
/// buffer's own env alpha, `roomCtx.drawParams[0]`, which `Boss_Mo` sets (0xA0) and brings up as
/// the water drains.
fn draw_config_water_temple_boss(st: &mut DrawConfigState, b: &mut Buffers) {
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, st.gameplay_frames, 0, 32, 32, 1, 0, 0, 32, 32));
    b.opa.insert(PRE_SEGMENT, vec![g_dp_pipe_sync(), g_dp_set_env_color(128, 128, 128, st.room_draw_params[0] as u8 as u32)]);
    // gDPSetEnvColor(POLY_XLU_DISP, 128, 128, 128, 145): already in the meshes.
}

/// `SCENE_SHADOW_TEMPLE_BOSS` (`scene_table.h`).
const SCENE_SHADOW_TEMPLE_BOSS: u16 = 0x18;

/// `Scene_DrawConfigShadowTempleAndWell`: a scroll on segment 8: in Bongo Bongo's room the OPA
/// buffer's, elsewhere (the Shadow Temple, the Bottom of the Well) the XLU's.
fn draw_config_shadow_temple_and_well(st: &mut DrawConfigState, b: &mut Buffers) {
    let f2 = st.gameplay_frames.wrapping_mul(2) % 128;
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, f2, 0, 32, 32, 1, f2, 0, 32, 32);
    if st.scene_id == SCENE_SHADOW_TEMPLE_BOSS {
        b.opa.insert(0x08, scroll);
    } else {
        b.xlu.insert(0x08, scroll);
    }
    // gDPSetEnvColor(POLY_OPA_DISP / POLY_XLU_DISP, 128, 128, 128, 128): straight into the
    // buffers, so already in the meshes.
}

/// `Scene_DrawConfigThievesHideout`: a scroll on segment 9 (OPA).
fn draw_config_gerudoway(st: &mut DrawConfigState, b: &mut Buffers) {
    b.opa.insert(0x09, gfx_tex_scroll(0, st.gameplay_frames.wrapping_mul(3) % 128, 32, 32));
}

/// `Scene_DrawConfigSpiritTemple` and `Scene_DrawConfigGerudosFortress`: only the textures above.
fn draw_config_textures_only(_st: &mut DrawConfigState, _b: &mut Buffers) {}

/// `Scene_DrawConfigGerudoTrainingGround`: the lava's and water's scroll on segments 9 (OPA) and
/// 0xA (XLU). (Here and in the two below, both buffers' env colour, 128 four times, is already in
/// the meshes.)
fn draw_config_men(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32);
    b.opa.insert(0x09, scroll.clone());
    b.xlu.insert(0x0A, scroll);
}

/// `Scene_DrawConfigInsideGanonsCastle`: the scrolls on segments 8, 9 (XLU) and 0xA (OPA). (Both
/// buffers' env colour, 128 four times, is already in the meshes.)
fn draw_config_ganontika(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 512, 32, 128, 1, f % 128, f % 512, 32, 128));
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32);
    b.xlu.insert(0x09, scroll.clone());
    b.opa.insert(0x0A, scroll);
}

/// `Scene_DrawConfigOutsideGanonsCastle` (the castle's grounds, and the last fight's): the lava's
/// scroll on segment 0xB (OPA), in the grounds alone the scrolls on 8 and 9 (XLU), and the OPA
/// buffer's own env colour swaying (`coss(gameplayFrames * 1500)`).
fn draw_config_ganon_tou(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    if st.scene_id == SCENE_OUTSIDE_GANONS_CASTLE {
        b.xlu.insert(0x09, gfx_tex_scroll(0, f % 256, 64, 64));
        b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 255 - f % 256, 64, 64, 1, 0, f % 256, 64, 64));
    }
    b.opa.insert(0x0B, gfx_two_tex_scroll(G_TX_RENDERTILE, 255 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32));
    let sway = (eng_math::coss(f.wrapping_mul(1500) as u16) >> 8) as i8;
    let sway = ((sway >> 1) as i32 + 192) as u32 & 0xFF;
    b.opa.insert(PRE_SEGMENT, vec![g_dp_pipe_sync(), g_dp_set_env_color(sway, sway, sway, 128)]);
    // gDPSetEnvColor(POLY_XLU_DISP, 128, 128, 128, 128): already in the meshes.
}

/// `Scene_DrawConfigDesertColossus`: the oasis's stream on segment 8 (OPA).
fn draw_config_spot11(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 0, 32, 32, 1, 0, 127 - f % 128, 32, 32));
}

/// `Scene_DrawConfigHauntedWasteland`: the river of sand's scroll on segments 8 (OPA) and 9 (XLU).
fn draw_config_spot13(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    let scroll = gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 128, 32, 32, 1, 0, f % 128, 32, 32);
    b.opa.insert(0x08, scroll.clone());
    b.xlu.insert(0x09, scroll);
}

/// `Scene_DrawConfigGanonsTowerCollapseExterior`: the scrolls on segments 8 and 9 (OPA) and 0xA
/// (XLU), and the OPA buffer's own env colour swaying as the crater's, all three channels. Its
/// shaking (`func_8009BEEC`) is `PlayState::scene_shake_collapse`'s.
fn draw_config_ganon_final(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 512, 64, 128, 1, 0, 511 - f % 512, 64, 128));
    b.opa.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f % 256, 32, 64, 1, 0, 255 - f % 256, 32, 64));
    b.xlu.insert(0x0A, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, f.wrapping_mul(20) % 2048, 16, 512, 1, 0, f.wrapping_mul(30) % 2048, 16, 512));
    let sway = (eng_math::coss(f.wrapping_mul(1500) as u16) >> 8) as i8;
    let sway = ((sway >> 1) as i32 + 192) as u32 & 0xFF;
    b.opa.insert(PRE_SEGMENT, vec![g_dp_pipe_sync(), g_dp_set_env_color(sway, sway, sway, 128)]);
    // gDPSetEnvColor(POLY_XLU_DISP, 128, 128, 128, 128): already in the meshes.
}

/// `Scene_DrawConfigGanonsTowerCollapseInterior`, `Scene_DrawConfigInsideGanonsCastleCollapse`:
/// nothing but the shaking (`PlayState::scene_shake_collapse`).
fn draw_config_shake_only(_st: &mut DrawConfigState, _b: &mut Buffers) {}

/// The collapse's scenes (`scene_table.h`): `SCENE_GANONS_TOWER_COLLAPSE_INTERIOR`,
/// `SCENE_INSIDE_GANONS_CASTLE_COLLAPSE`, `SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR`,
/// `SCENE_GANON_BOSS`.
pub const SCENE_GANONS_TOWER_COLLAPSE_INTERIOR: u16 = 0x0E;
pub const SCENE_INSIDE_GANONS_CASTLE_COLLAPSE: u16 = 0x0F;
pub const SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR: u16 = 0x1A;
/// `SCENE_OUTSIDE_GANONS_CASTLE`.
pub const SCENE_OUTSIDE_GANONS_CASTLE: u16 = 0x64;
pub const SCENE_GANON_BOSS: u16 = 0x4F;

/// Whether `scene` is one the tower's collapse goes through, or the last fight's (the C's four-way
/// test beside `Flags_GetSwitch(play, 0x37)`).
pub fn is_collapse_scene(scene: u16) -> bool {
    matches!(scene, SCENE_GANON_BOSS | SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR | SCENE_GANONS_TOWER_COLLAPSE_INTERIOR | SCENE_INSIDE_GANONS_CASTLE_COLLAPSE)
}

impl crate::play::PlayState {
    /// `func_8009BEEC`, which the collapse's draw configs call (the exterior's only once the
    /// collapse has begun, switch 0x37): a low rumbling of the camera every 128 frames, and a jolt
    /// now and then.
    pub(crate) fn scene_shake_collapse(&mut self) {
        match self.scene.as_ref().map(|s| s.data.draw_config.as_str()) {
            Some("SDC_GANONS_TOWER_COLLAPSE_INTERIOR" | "SDC_INSIDE_GANONS_CASTLE_COLLAPSE") => {}
            Some("SDC_GANONS_TOWER_COLLAPSE_EXTERIOR") if self.flags.get_switch(0x37) && is_collapse_scene(self.scene_id) => {}
            _ => return,
        }
        let cam = self.active_cam_id;
        if self.gameplay_frames % 128 == 13 {
            let i = self.quake_request(cam, crate::quake::QUAKE_TYPE_2);
            self.quake_set_speed(i, 10000);
            self.quake_set_perturbations(i, 4, 0, 0, 0);
            self.quake_set_duration(i, 127);
        }
        if self.gameplay_frames % 64 == 0 && self.rand.zero_one() > 0.6 {
            let i = self.quake_request(cam, crate::quake::QUAKE_TYPE_3);
            // An s16: past 32767 it wraps to a negative speed, as the C's.
            let speed = (32000.0 + self.rand.zero_one() * 3000.0) as i32 as i16;
            self.quake_set_speed(i, speed);
            let y = (10.0 - self.rand.zero_one() * 9.0) as i32 as i16;
            self.quake_set_perturbations(i, y, 0, 0, 0);
            let duration = (48.0 - self.rand.zero_one() * 15.0) as i32 as i16;
            self.quake_set_duration(i, duration);
        }
    }
}

type DrawConfigFn = fn(&mut DrawConfigState, &mut Buffers);

/// `Scene_DrawConfigDekuTreeBoss` (Gohma's room): the mist's two scrolls on segment 8 (XLU).
fn draw_config_deku_tree_boss(st: &mut DrawConfigState, b: &mut Buffers) {
    let f2 = st.gameplay_frames.wrapping_mul(2);
    b.xlu.insert(0x08, gfx_two_tex_scroll(G_TX_RENDERTILE, f2 % 256, 0, 64, 32, 1, 0, f2 % 128, 64, 32));
}

/// `Scene_DrawConfigShootingGallery`: a scroll on segment 8 (OPA).
fn draw_config_shooting_gallery(st: &mut DrawConfigState, b: &mut Buffers) {
    b.opa.insert(0x08, gfx_tex_scroll(0, st.gameplay_frames % 64, 4, 16));
}

/// `Scene_DrawConfigBombchuBowlingAlley`: the lights' scrolls on segments 9 and 0xA (OPA), 8 and
/// 0xB (XLU).
fn draw_config_bombchu_bowling_alley(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.xlu.insert(0x08, gfx_tex_scroll(127 - f.wrapping_mul(4) % 128, 0, 32, 32));
    b.opa.insert(0x09, gfx_tex_scroll(0, f.wrapping_mul(5) % 64, 16, 16));
    b.opa.insert(0x0A, gfx_tex_scroll(0, 63 - f.wrapping_mul(2) % 64, 16, 16));
    b.xlu.insert(0x0B, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 127 - f.wrapping_mul(3) % 128, 32, 32, 1, 0, 0, 32, 32));
}

/// `Scene_DrawConfigPotionShopGranny`: the pot's scroll on segment 8 (OPA), its steam's two on 9
/// (XLU).
fn draw_config_potion_shop_granny(st: &mut DrawConfigState, b: &mut Buffers) {
    let f = st.gameplay_frames;
    b.opa.insert(0x08, gfx_tex_scroll(0, f.wrapping_mul(3) % 128, 32, 32));
    b.xlu.insert(0x09, gfx_two_tex_scroll(G_TX_RENDERTILE, 0, 1023 - f.wrapping_mul(3) % 1024, 16, 256, 1, 0, 1023 - f.wrapping_mul(6) % 1024, 16, 256));
}

/// `Scene_DrawConfigBesitu` (the treasure chest test map): scrolls on segments 8 and 9 (OPA).
fn draw_config_besitu(st: &mut DrawConfigState, b: &mut Buffers) {
    let f2 = st.gameplay_frames.wrapping_mul(2);
    b.opa.insert(0x08, gfx_tex_scroll(127 - f2 % 128, 0, 32, 64));
    b.opa.insert(0x09, gfx_tex_scroll(0, f2 % 512, 128, 128));
}

/// The ported draw configs, by `SDC_*` name.
const PORTED: &[(&str, DrawConfigFn)] = &[
    ("SDC_DEFAULT", draw_config_default),
    ("SDC_THIEVES_HIDEOUT", draw_config_gerudoway),
    ("SDC_SPIRIT_TEMPLE", draw_config_textures_only),
    ("SDC_GERUDOS_FORTRESS", draw_config_textures_only),
    ("SDC_GERUDO_TRAINING_GROUND", draw_config_men),
    ("SDC_INSIDE_GANONS_CASTLE", draw_config_ganontika),
    ("SDC_OUTSIDE_GANONS_CASTLE", draw_config_ganon_tou),
    ("SDC_DESERT_COLOSSUS", draw_config_spot11),
    ("SDC_HAUNTED_WASTELAND", draw_config_spot13),
    ("SDC_HYRULE_FIELD", draw_config_spot00),
    ("SDC_KOKIRI_FOREST", draw_config_spot04),
    ("SDC_DEKU_TREE", draw_config_ydan),
    ("SDC_GERUDO_VALLEY", draw_config_spot09),
    ("SDC_DEATH_MOUNTAIN_TRAIL", draw_config_spot16),
    ("SDC_LOST_WOODS", draw_config_spot10),
    ("SDC_HYRULE_CASTLE", draw_config_spot15),
    ("SDC_TEMPLE_OF_TIME", draw_config_tokinoma),
    ("SDC_CASTLE_COURTYARD_GUARDS", draw_config_hairal_niwa),
    ("SDC_CALM_WATER", draw_config_calm_water),
    ("SDC_FISHING_POND", draw_config_fishing_pond),
    ("SDC_KAKARIKO_VILLAGE", draw_config_spot01),
    ("SDC_GROTTOS", draw_config_kakusiana),
    ("SDC_MARKET_GUARD_HOUSE", draw_config_miharigoya),
    ("SDC_GRAVE_EXIT_LIGHT_SHINING", draw_config_grave_exit_light_shining),
    ("SDC_FAIRYS_FOUNTAIN", draw_config_fairys_fountain),
    ("SDC_GREAT_FAIRYS_FOUNTAIN", draw_config_great_fairys_fountain),
    ("SDC_ROYAL_FAMILYS_TOMB", draw_config_royal_familys_tomb),
    ("SDC_CHAMBER_OF_THE_SAGES", draw_config_chamber_of_the_sages),
    ("SDC_LON_LON_RANCH", draw_config_spot20),
    ("SDC_LON_LON_BUILDINGS", draw_config_souko),
    ("SDC_GORON_CITY", draw_config_spot18),
    ("SDC_DODONGOS_CAVERN", draw_config_ddan),
    ("SDC_ZORAS_DOMAIN", draw_config_spot07),
    ("SDC_LAKESIDE_LABORATORY", draw_config_hylia_labo),
    ("SDC_LAKE_HYLIA", draw_config_spot06),
    ("SDC_ZORAS_RIVER", draw_config_spot03),
    ("SDC_ZORAS_FOUNTAIN", draw_config_spot08),
    ("SDC_JABU_JABU", draw_config_jabu_jabu),
    ("SDC_FOREST_TEMPLE", draw_config_bmori1),
    ("SDC_FIRE_TEMPLE", draw_config_hidan),
    ("SDC_WATER_TEMPLE", draw_config_mizusin),
    ("SDC_ICE_CAVERN", draw_config_ice_doukutu),
    ("SDC_DEATH_MOUNTAIN_CRATER", draw_config_spot17),
    ("SDC_WATER_TEMPLE_BOSS", draw_config_water_temple_boss),
    ("SDC_SHADOW_TEMPLE_AND_WELL", draw_config_shadow_temple_and_well),
    ("SDC_GANONS_TOWER_COLLAPSE_INTERIOR", draw_config_shake_only),
    ("SDC_INSIDE_GANONS_CASTLE_COLLAPSE", draw_config_shake_only),
    ("SDC_GANONS_TOWER_COLLAPSE_EXTERIOR", draw_config_ganon_final),
    ("SDC_DEKU_TREE_BOSS", draw_config_deku_tree_boss),
    ("SDC_SHOOTING_GALLERY", draw_config_shooting_gallery),
    ("SDC_BOMBCHU_BOWLING_ALLEY", draw_config_bombchu_bowling_alley),
    ("SDC_POTION_SHOP_GRANNY", draw_config_potion_shop_granny),
    ("SDC_BESITU", draw_config_besitu),
];

/// Whether the draw config `sdc` (an `SDC_*` name) is ported.
pub fn is_ported(sdc: &str) -> bool {
    PORTED.iter().any(|(n, _)| *n == sdc)
}

/// The names of the ported draw configs.
pub fn ported() -> impl Iterator<Item = &'static str> {
    PORTED.iter().map(|(n, _)| *n)
}

/// Runs the scene's draw config (`Scene_Draw` → `sSceneDrawConfigs[play->sceneDrawConfig]`)
/// for one frame: this frame's contents of its dynamic segments in the OPA and XLU buffers,
/// or `None` if `sdc` isn't ported. `st.room_unk_74` carries the config's state to the next
/// frame.
pub fn segment_values(sdc: &str, st: &mut DrawConfigState) -> Option<[SegmentValues; 2]> {
    if let Some(s) = sdc.strip_prefix(OWN_SCROLLS) {
        return Some(own_scrolls(s, st.gameplay_frames));
    }
    let f = PORTED.iter().find(|(n, _)| *n == sdc)?.1;
    st.distortion = None;
    st.segment_matrix = None;
    let mut b = Buffers::default();
    f(st, &mut b);
    Some(b.values())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_places_own_water_flows() {
        let name = own_scrolls_name(&[[0, 40], [-3, 0]]);
        assert_eq!(name, "own:0,40;-3,0");
        let mut st = DrawConfigState { gameplay_frames: 7, ..Default::default() };
        let [opa, xlu] = segment_values(&name, &mut st).unwrap();
        assert_eq!(opa, xlu);
        assert_eq!(xlu.tiles[8][0], Some((0, 280 - 256)));
        assert_eq!(xlu.tiles[9][0], Some((256 - 21, 0)));
        assert_eq!(xlu.tiles[10][0], None);
    }
}
