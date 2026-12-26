//! What the Spirit Temple's set pieces (`ovl_Bg_Jya_*`) share: `object_jya_obj` and
//! `object_jya_iron`, their draws, their sounds, and the light their targets answer to.

use eng_gfx::{DrawCmd, MeshKey};
use oot_game::actor::Actor;
use eng_collision::math3d::Sphere16;
use oot_game::camera::CamActor;
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, actor_draw_matrix};

/// `OBJECT_JYA_OBJ` (`object_table.h`: 0x00F1).
pub const OBJECT: &str = "object_jya_obj";
pub const OBJECT_JYA_OBJ: i16 = 0x00F1;
/// `OBJECT_JYA_IRON` (0x016C): the Iron Knuckles' pillars and throne.
pub const OBJECT_IRON: &str = "object_jya_iron";
pub const OBJECT_JYA_IRON: i16 = 0x016C;

/// `environmentbank_table.h`'s: the goddess's face.
pub const NA_SE_EV_FACE_BREAKDOWN: u16 = 0x28CF;
pub const NA_SE_EV_FACE_EXPLOSION: u16 = 0x28D0;
pub const NA_SE_EV_FACE_CRUMBLE_SLOW: u16 = 0x28D1;
/// `enemybank_table.h`'s: what the Iron Knuckle breaks.
pub const NA_SE_EN_IRONNACK_BREAK_PILLAR2: u16 = 0x39AC;
pub const NA_SE_EN_IRONNACK_BREAK_PILLAR: u16 = 0x39AD;

/// `Gfx_DrawDListOpa` of `dl`.
pub fn draw_opa(out: &mut DrawOut, dl: &str, rs: &RenderState) {
    crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
}

/// `Gfx_DrawDListXlu` of `dl`.
pub fn draw_xlu(out: &mut DrawOut, dl: &str, rs: &RenderState) {
    out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), actor_draw_matrix(rs)));
}

/// A one-sphere collider's base that Link's side hits, pushing as `oc_flags1` and `2` say.
pub const fn target_base(oc_flags1: u8, oc_flags2: u8) -> ColliderInit {
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1, oc_flags2, shape: COLSHAPE_JNTSPH }
}

/// Its element: only `dmg_flags` hits it.
pub const fn target_sphere(dmg_flags: u32, oc_elem_flags: u8, center: [i16; 3], radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags,
        },
        limb: 0,
        model_sphere: Sphere16 { center, radius },
        scale: 100,
    }
}

/// The updating actor, for a one-point cutscene.
pub fn me(play: &PlayState, actor: &Actor) -> Option<CamActor> {
    play.cur_actor.map(|h| play.cam_actor_of(h, actor))
}
