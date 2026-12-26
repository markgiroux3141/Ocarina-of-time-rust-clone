//! `Bg_Jya_Bombiwa` (`ovl_Bg_Jya_Bombiwa/z_bg_jya_bombiwa.c`): the rock in the light's way in the Spirit
//! Temple's upper room: `object_jya_obj`'s `gBombiwaCol`, `gBombiwaDL`.
//!
//! An explosion breaks it (16 pieces, dust) and sets its switch flag; set at init, it's gone. The
//! cobras' beams pass it by `Bg_Jya_Bigmirror`'s reading of switch flag 0x29, so it warns if its own
//! isn't that.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 26, 0x0029.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads and sets switch flag `switchFlag`.

use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_EV_WALL_BROKEN;
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{dyna_base, model_matrix};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_BOMBIWA` (`actor_table.h`: 0x015B).
pub const ACTOR_BG_JYA_BOMBIWA: i16 = 0x015B;

/// `Bg_Jya_Bombiwa_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_BOMBIWA, name: "Bg_Jya_Bombiwa", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set when it breaks; the mirrors read 0x29");

/// Bg_Jya_Bombiwa's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it breaks; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

pub struct BgJyaBombiwa {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub collider: ColliderJntSph,
}

impl BgJyaBombiwa {
    /// `BgJyaBombiwa_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let flag = SWITCH_FLAG.value(actor.params);
        if flag != 0x29 {
            log::warn!("Bg_Jya_Bombiwa: Switch Number has been changed (SW {flag})");
        }
        let bg = set_bg_actor(play, &actor, OBJECT, "gBombiwaCol", 0);
        let collider = ColliderJntSph::new(&target_base(OC1_NONE, OC2_NONE), &[target_sphere(0x0000_0008, OCELEM_NONE, [0, 0, 0], 50)]);
        if play.flags.get_switch(flag) {
            actor.kill();
        } else {
            // sInitChain.
            actor.scale = Vec3::splat(0.1);
            actor.culling_volume_distance = 1000.0;
            actor.culling_volume_scale = 500.0;
            actor.culling_volume_downward = 1000.0;
        }
        Box::new(BgJyaBombiwa { actor, bg, collider })
    }

    /// `BgJyaBombiwa_Break`.
    fn break_(&self, play: &mut PlayState) {
        let wp = self.actor.world_pos;
        play.with_ss(|ss| {
            for i in 0..16 {
                let pos = Vec3::new(((ss.rand.zero_one() * 80.0) + wp.x) - 40.0, (ss.rand.zero_one() * 140.0) + wp.y, ((ss.rand.zero_one() * 80.0) + wp.z) - 40.0);
                let velocity = Vec3::new((ss.rand.zero_one() - 0.5) * 10.0, ss.rand.zero_one() * 12.0, (ss.rand.zero_one() - 0.5) * 10.0);
                let scale = (i as f32 * 1.8) as i16 + 3;
                let mut arg5 = if scale > 15 { 5 } else { 1 };
                let (mut arg6, mut arg7) = (0xC, 8);
                if ss.rand.zero_one() < 0.4 {
                    arg5 |= 0x40;
                } else {
                    arg5 |= 0x20;
                    if scale < 10 {
                        (arg6, arg7) = (0x50, 80);
                    }
                }
                ss.kakera_spawn(pos, velocity, pos, -400, arg5, arg6, arg7, 0, scale, 1, 20, 80, KAKERA_COLOR_NONE, OBJECT_JYA_OBJ, Some((OBJECT, "gBombiwaEffectDL")));
            }
        });
        func_80033480(play, wp + Vec3::Y * 70.0, 100.0, 0xA, 0x64, 0xA0, 1);
    }
}

impl ActorImpl for BgJyaBombiwa {
    actor_base!();
    dyna_base!();

    /// `BgJyaBombiwa_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.break_(play);
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EV_WALL_BROKEN);
            self.actor.kill();
        } else {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }

    /// `BgJyaBombiwa_Draw`'s `Collider_UpdateSpheres`.
    fn draw_update(&mut self, _play: &mut PlayState) {
        self.collider.update_spheres(0, &model_matrix(&self.actor));
    }

    /// `BgJyaBombiwa_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "gBombiwaDL", rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
