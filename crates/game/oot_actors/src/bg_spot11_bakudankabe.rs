//! `Bg_Spot11_Bakudankabe` (`ovl_Bg_Spot11_Bakudankabe/z_bg_spot11_bakudankabe.c`): the Desert
//! Colossus's bombable wall, before the great fairy's: `object_spot11_obj`'s
//! `gDesertColossusBombableWallCol`, `gDesertColossusBombableWallDL`.
//!
//! An explosion breaks it (20 pieces, dust) and sets its switch flag; set at init, it's gone. Its model
//! has the place in it: it's meant to stand at the scene's origin.
//!
//! The whole overlay is ported. @bug (game): the hidden layer 5 places a second at (2259, 108, -1550),
//! so twice as far off.
//!
//! The original's: the Desert Colossus, 0x001D.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_collision::math3d::Cylinder16;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_WALL_BROKEN, NA_SE_SY_CORRECT_CHIME};
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};

/// `ACTOR_BG_SPOT11_BAKUDANKABE` (`actor_table.h`: 0x019F).
pub const ACTOR_BG_SPOT11_BAKUDANKABE: i16 = 0x019F;
/// `OBJECT_SPOT11_OBJ` (0x016F).
pub const OBJECT: &str = "object_spot11_obj";
/// `OBJECT_GAMEPLAY_FIELD_KEEP` (`object_table.h`: 2).
const OBJECT_GAMEPLAY_FIELD_KEEP: i16 = 2;

/// `Bg_Spot11_Bakudankabe_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_SPOT11_BAKUDANKABE,
    name: "Bg_Spot11_Bakudankabe",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set as it breaks");
pub const UNUSED: Field = Field::params("unused", 6, 10, Kind::Unused, "bits 6 and 7 set in the cutscenes' layers; read by nothing");

/// Bg_Spot11_Bakudankabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it breaks; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0008, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 40, height: 80, y_shift: 0, pos: [2259, 108, -1580] },
};

/// `D_808B272C`, `D_808B2738`: the wall's middle.
const WALL: Vec3 = Vec3::new(2259.0, 108.0, -1550.0);

pub struct BgSpot11Bakudankabe {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub collider: ColliderCylinder,
}

impl BgSpot11Bakudankabe {
    /// `BgSpot11Bakudankabe_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.kill();
            return Box::new(BgSpot11Bakudankabe { actor, bg: BG_ACTOR_MAX, collider });
        }
        // func_808B2180.
        let p = actor.world_pos;
        for (d, w) in collider.dim.pos.iter_mut().zip([p.x, p.y, p.z]) {
            *d = d.wrapping_add(w as i16);
        }
        let bg = set_bg_actor(play, &actor, OBJECT, "gDesertColossusBombableWallCol", 0);
        actor.scale = Vec3::ONE;
        Box::new(BgSpot11Bakudankabe { actor, bg, collider })
    }

    /// `func_808B2218`: it bursts.
    fn func_808b2218(&self, play: &mut PlayState) {
        let at = self.actor.world_pos + WALL;
        play.with_ss(|ss| {
            for i in 0..20 {
                let x = (ss.rand.zero_one() - 0.5) * 120.0;
                let z = (ss.rand.zero_one() - 0.5) * 20.0;
                let pos = at + Vec3::new(x, 30.0 + (i as f32 * 6.5), z);
                let velocity = Vec3::new(0.0, (ss.rand.zero_one() - 0.2) * 12.0, 0.0);
                let scale = ((ss.rand.zero_one() * 55.0) + 8.0) as i16;
                let gravity = if scale < 20 {
                    -300
                } else if scale < 35 {
                    -360
                } else {
                    -420
                };
                let arg5 = if ss.rand.zero_one() < 0.4 { 65 } else { 33 };
                ss.kakera_spawn(pos, velocity, pos, gravity, arg5, 0x1E, 4, 0, scale, 1, 3, 80, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_FIELD_KEEP, Some(("gameplay_field_keep", "gFieldKakeraDL")));
            }
        });
        for (up, n) in [(0.0, 4), (40.0, 5), (80.0, 4)] {
            func_80033480(play, at + Vec3::Y * up, 70.0, n, 110, 160, 1);
        }
    }
}

impl ActorImpl for BgSpot11Bakudankabe {
    actor_base!();
    dyna_base!();

    /// `BgSpot11Bakudankabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.func_808b2218(play);
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            play.sfx_source_play_sfx_at_fixed_world_pos(WALL, 40, NA_SE_EV_WALL_BROKEN);
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.actor.kill();
            return;
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// `BgSpot11Bakudankabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gDesertColossusBombableWallDL", rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
