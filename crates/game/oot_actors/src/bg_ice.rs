//! What the Ice Cavern's set pieces (`ovl_Bg_Ice_*`) share: `object_ice_objects`, their sounds and
//! the steam's colours.

use oot_game::play::{DrawOut, RenderState};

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
