//! `Bg_Ice_Turara` (`ovl_Bg_Ice_Turara/z_bg_ice_turara.c`): the Ice Cavern's icicles: a DynaPoly
//! actor of `object_ice_objects` (`object_ice_objects_Col_002594`, `object_ice_objects_DL_0023D0`).
//!
//! On the floor (type 0) one breaks at a blow. On the ceiling (types 1 and 2) one shivers
//! (`NA_SE_EV_ICE_SWING`) for 10 frames once Link comes within 60 of it, and falls, hurting him 4;
//! landed or having hit, it breaks (`NA_SE_EV_ICE_BROKEN`, 20 shards), type 2 growing again from
//! 120 up at 1 a frame.
//!
//! The whole overlay is ported.
//!
//! The original's: the Ice Cavern's rooms 0 to 4, 6, 8 and 11.
//!
//! Params: `type` (the whole word).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{Actor, BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_ice::{self, NA_SE_EV_ICE_BROKEN, NA_SE_EV_ICE_SWING, OBJECT};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_ICE_TURARA` (`actor_table.h`: 0x01C7).
pub const ACTOR_BG_ICE_TURARA: i16 = 0x01C7;

/// `Bg_Ice_Turara_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_ICE_TURARA, name: "Bg_Ice_Turara", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `BgIceTuraraType`.
pub const TURARA_STALAGMITE: i16 = 0;
pub const TURARA_STALACTITE: i16 = 1;
pub const TURARA_STALACTITE_REGROW: i16 = 2;

pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "on the floor"), (1, "on the ceiling, falls once"), (2, "on the ceiling, grows again")]), "which icicle");

/// Bg_Ice_Turara's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x4FC0_07CA, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 13, height: 120, y_shift: 0, pos: [0, 0, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Stalagmite,
    Wait,
    Shiver,
    Fall,
    Regrow,
}

pub struct BgIceTurara {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub shiver_timer: i16,
    pub collider: ColliderCylinder,
}

impl BgIceTurara {
    /// `BgIceTurara_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 600.0;
        actor.gravity = -3.0;
        actor.min_velocity_y = -30.0;
        actor.scale = Vec3::splat(0.1);
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        collider.update(&actor);
        let action = if TYPE.get(actor.params) == TURARA_STALAGMITE {
            Action::Stalagmite
        } else {
            actor.shape_rot.x = i16::MIN;
            actor.shape_y_offset = 1200.0;
            Action::Wait
        };
        let bg = set_bg_actor(play, &actor, OBJECT, "object_ice_objects_Col_002594", 0);
        Box::new(BgIceTurara { actor, bg, action, shiver_timer: 0, collider })
    }

    /// `BgIceTurara_Break`: two rounds of ten shards, `height` each.
    fn break_(&mut self, play: &mut PlayState, height: f32) {
        let p = self.actor.world_pos;
        play.sfx_source_play_sfx_at_fixed_world_pos(p, 30, NA_SE_EV_ICE_BROKEN);
        for i in 0..2 {
            for _ in 0..10 {
                let x = p.x + play.rand.centered_float(8.0);
                let y = p.y + (play.rand.zero_one() * height) + (i as f32 * height);
                let z = p.z + play.rand.centered_float(8.0);
                let vx = play.rand.centered_float(7.0);
                let vz = play.rand.centered_float(7.0);
                let vy = (play.rand.zero_one() * 4.0) + 8.0;
                let scale = (play.rand.zero_one() * 0.2) + 0.1;
                play.with_ss(|ss| ss.en_ice_spawn(Vec3::new(x, y, z), scale, Vec3::new(vx, vy, vz), Vec3::new(0.0, -1.0, 0.0), [170, 255, 255, 255], [0, 50, 100, 255], 30));
            }
        }
    }

    /// `BgIceTurara_Stalagmite`.
    fn stalagmite(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.break_(play, 50.0);
            self.actor.kill();
            return;
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// `(Rand_ZeroOne() < 0.5f ? -1 : 1) * ((0.5f * r) + 0.5f)`, `r` drawn first.
    fn shake(play: &mut PlayState) -> f32 {
        let r = play.rand.zero_one();
        let sign = if play.rand.zero_one() < 0.5 { -1.0 } else { 1.0 };
        sign * ((0.5 * r) + 0.5)
    }

    /// `BgIceTurara_Shiver`.
    fn shiver(&mut self, play: &mut PlayState) {
        if self.shiver_timer != 0 {
            self.shiver_timer -= 1;
        }
        if self.shiver_timer % 4 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EV_ICE_SWING);
        }
        if self.shiver_timer == 0 {
            self.actor.world_pos.x = self.actor.home_pos.x;
            self.actor.world_pos.z = self.actor.home_pos.z;
            self.collider.update(&self.actor);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.col.dyna.set_collision_disabled(self.bg, true);
            self.action = Action::Fall;
        } else {
            self.actor.world_pos.x = Self::shake(play) + self.actor.home_pos.x;
            self.actor.world_pos.z = Self::shake(play) + self.actor.home_pos.z;
        }
    }

    /// `BgIceTurara_Fall`.
    fn fall(&mut self, play: &mut PlayState) {
        if self.collider.base.at_flags & AT_HIT != 0 || self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            if self.actor.world_pos.y < self.actor.floor_height {
                self.actor.world_pos.y = self.actor.floor_height;
            }
            self.break_(play, 40.0);
            if TYPE.get(self.actor.params) == TURARA_STALACTITE_REGROW {
                self.actor.world_pos.y = self.actor.home_pos.y + 120.0;
                play.col.dyna.set_collision_disabled(self.bg, false);
                self.action = Action::Regrow;
            } else {
                self.actor.kill();
            }
        } else {
            self.actor.move_forward();
            self.actor.world_pos.y += 40.0;
            self.actor.update_bg_check_info_of(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2, Some(self.bg));
            self.actor.world_pos.y -= 40.0;
            self.collider.update(&self.actor);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
    }
}

impl ActorImpl for BgIceTurara {
    actor_base!();
    dyna_base!();

    /// `BgIceTurara_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Stalagmite => self.stalagmite(play),
            // BgIceTurara_Wait.
            Action::Wait => {
                if self.actor.xz_dist_to_player < 60.0 {
                    self.shiver_timer = 10;
                    self.action = Action::Shiver;
                }
            }
            Action::Shiver => self.shiver(play),
            Action::Fall => self.fall(play),
            // BgIceTurara_Regrow.
            Action::Regrow => {
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 1.0) {
                    self.action = Action::Wait;
                    self.actor.velocity.y = 0.0;
                }
            }
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    /// `BgIceTurara_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_ice::draw_opa(out, "object_ice_objects_DL_0023D0", rs);
    }
}
