//! What the Ice Cavern's set pieces (`ovl_Bg_Ice_*`) share: `object_ice_objects`, their sounds and
//! the steam's colours.

use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::play::{DrawOut, PlayState, RenderState};

/// `OBJECT_ICE_OBJECTS` (`object_table.h`: 0x006B).
pub const OBJECT: &str = "object_ice_objects";

/// `NA_SE_EV_SLIDE_DOOR_OPEN`, `NA_SE_EV_BLOCK_BOUND`, `NA_SE_EV_ICE_BROKEN`, `NA_SE_EV_ICE_SWING`
/// (`environmentbank_table.h`: 0x2814, 0x2835, 0x28CB, 0x28D4), `NA_SE_PL_SLIP_ICE_LEVEL`
/// (`playerbank_table.h`: 0x8DF).
pub const NA_SE_EV_SLIDE_DOOR_OPEN: u16 = 0x2814;
pub const NA_SE_EV_BLOCK_BOUND: u16 = 0x2835;
pub const NA_SE_EV_ICE_BROKEN: u16 = 0x28CB;
pub const NA_SE_EV_ICE_SWING: u16 = 0x28D4;
pub const NA_SE_PL_SLIP_ICE_LEVEL: u16 = 0x08DF;

/// The steam's and the sliding block's snow's colours (`sSteamPrimColor`, `sWhite`;
/// `sSteamEnvColor`, `sGray`).
pub const WHITE: [u8; 4] = [250, 250, 250, 255];
pub const GRAY: [u8; 4] = [180, 180, 180, 255];

/// `Gfx_DrawDListOpa` of `dl` of the object.
pub fn draw_opa(out: &mut DrawOut, dl: &str, rs: &RenderState) {
    crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
}

/// The two puffs of snow a sliding block at `p` throws behind it (`BgIceObjects_Slide`,
/// `BgGndIceblock_Slide`; `bg` its DynaPoly actor, pushed along `unk_158`).
pub fn slide_snow(play: &mut PlayState, p: Vec3, bg: u16) {
    let yaw = play.col.dyna.unk_158(bg);
    let (sin, cos) = (sin_s(yaw), cos_s(yaw));
    let spread = play.rand.centered_float(120.0);
    let vx = -(1.5 + play.rand.zero_one()) * sin;
    let vy = play.rand.zero_one() + 1.0;
    let vz = -(1.5 + play.rand.zero_one()) * cos;
    let velocity = Vec3::new(vx, vy, vz);
    let life = play.rand.s16_offset(40, 15);
    let pos = Vec3::new(p.x - (60.0 * sin) - (cos * spread), p.y, p.z - (60.0 * cos) + (sin * spread));
    play.with_ss(|ss| ss.func_8002829c(pos, velocity, Vec3::ZERO, WHITE, GRAY, 250, life));
    let spread = play.rand.centered_float(120.0);
    let life = play.rand.s16_offset(40, 15);
    let pos = Vec3::new(p.x - (60.0 * sin) + (cos * spread), p.y, p.z - (60.0 * cos) - (sin * spread));
    play.with_ss(|ss| ss.func_8002829c(pos, velocity, Vec3::ZERO, WHITE, GRAY, 250, life));
}
