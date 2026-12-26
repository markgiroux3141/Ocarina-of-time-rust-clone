//! What the Shadow Temple's and the Bottom of the Well's set pieces (`ovl_Bg_Haka_*`) share:
//! `object_haka_objects` and `object_hakach_objects`, their draws, and the explosions' target their
//! breakable ones carry.

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::cos_s;
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, RenderState, actor_draw_matrix};

/// `OBJECT_HAKA_OBJECTS` (`object_table.h`: 0x0069): the Shadow Temple's.
pub const OBJECT: &str = "object_haka_objects";
pub const OBJECT_HAKA_OBJECTS: i16 = 0x0069;
/// `OBJECT_HAKACH_OBJECTS` (0x008D): the Bottom of the Well's.
pub const OBJECT_WELL: &str = "object_hakach_objects";
pub const OBJECT_HAKACH_OBJECTS: i16 = 0x008D;

/// `environmentbank_table.h`'s, the temple's own.
pub const NA_SE_EV_GUILLOTINE_UP: u16 = 0x284A;
pub const NA_SE_EV_GUILLOTINE_BOUND: u16 = 0x284B;
pub const NA_SE_EV_CHINETRAP_DOWN: u16 = 0x284D;
pub const NA_SE_EV_SHIP_BELL: u16 = 0x284F;
pub const NA_SE_EV_TRAP_BOUND: u16 = 0x2851;
pub const NA_SE_EV_COFFIN_CAP_OPEN: u16 = 0x2855;
pub const NA_SE_EV_WIND_TRAP: u16 = 0x2857;
pub const NA_SE_EV_GROUND_GATE_OPEN: u16 = 0x28CE;

/// `Gfx_DrawDListOpa` of `dl`.
pub fn draw_opa(out: &mut DrawOut, object: &str, dl: &str, rs: &RenderState) {
    crate::gfx_draw_dlist_opa(out, object, dl, rs);
}

/// `Gfx_DrawDListXlu` of `dl`: `Gfx_SetupDL_25Xlu`, the same setup into the translucent list.
pub fn draw_xlu(out: &mut DrawOut, object: &str, dl: &str, rs: &RenderState) {
    out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(object, dl)), actor_draw_matrix(rs)));
}

/// `func_80026230(play, &black, arg2, 40)`: black fog from 0 to `|cos| * 3000 + 1500`.
pub fn black_fog(arg2: i16) -> eng_gfx::FogOverride {
    let cos = cos_s(((0x8000 / 40) * arg2 as i32) as i16);
    oot_game::gbi::sp_fog_position([0; 4], 0, (cos.abs() * 3000.0) as i16 as i32 + 1500)
}

/// The base of a cylinder only Link's weapons hit, and nothing pushes.
pub const TARGET_BASE: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER };
