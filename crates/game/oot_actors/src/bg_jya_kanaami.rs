//! `Bg_Jya_Kanaami` (`ovl_Bg_Jya_Kanaami/z_bg_jya_kanaami.c`): the wire mesh of the Spirit Temple's
//! child side that falls into a bridge: `object_jya_obj`'s `gKanaamiCol`, `gKanaamiDL`.
//!
//! It stands on its edge until its switch flag is set; ten frames later it falls forward, faster by
//! 0x20 a frame, onto its face, with a quake. Room 2's (its x over -1000) has one-point 3450. With the
//! flag set at init it lies there.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's rooms 2 (0x0005, the silver rupees') and 3 (0x0003, the
//! crystal's).
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_math::scaled_step_to_s;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::haka_objects::NA_SE_EV_TRAP_BOUND;
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_KANAAMI` (`actor_table.h`: 0x00FD).
pub const ACTOR_BG_JYA_KANAAMI: i16 = 0x00FD;

/// `Bg_Jya_Kanaami_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_KANAAMI, name: "Bg_Jya_Kanaami", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: it falls into a bridge");

/// Bg_Jya_Kanaami's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("it falls; it lies there at init if it's set")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80899894`.
    Wait,
    /// `func_80899950`.
    Fall,
}

pub struct BgJyaKanaami {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Option<Action>,
    /// Its fall's speed.
    pub unk_168: i16,
    /// The frames since the flag was set.
    pub unk_16a: i16,
}

impl BgJyaKanaami {
    /// `BgJyaKanaami_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gKanaamiCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 700.0;
        actor.culling_volume_downward = 1000.0;
        let mut action = Some(Action::Wait);
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            // func_80899A08.
            action = None;
            actor.world_rot.x = 0x4000;
        }
        Box::new(BgJyaKanaami { actor, bg, action, unk_168: 0, unk_16a: 0 })
    }
}

impl ActorImpl for BgJyaKanaami {
    actor_base!();
    dyna_base!();

    /// `BgJyaKanaami_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Some(Action::Wait) => {
                if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) || self.unk_16a > 0 {
                    if self.actor.world_pos.x > -1000.0 && self.unk_16a == 0 {
                        let me = me(play, &self.actor);
                        play.onepoint_cutscene_init(3450, -99, me, CAM_ID_MAIN);
                    }
                    self.unk_16a += 1;
                    if self.unk_16a >= 10 {
                        // func_8089993C.
                        self.action = Some(Action::Fall);
                        self.unk_168 = 0;
                    }
                }
            }
            Some(Action::Fall) => {
                self.unk_168 += 0x20;
                if scaled_step_to_s(&mut self.actor.world_rot.x, 0x4000, self.unk_168) {
                    self.action = None;
                    self.actor.world_rot.x = 0x4000;
                    audio_play_actor_sfx2(play, NA_SE_EV_TRAP_BOUND);
                    let cam = play.active_cam_id;
                    let i = play.quake_request(cam, QUAKE_TYPE_3);
                    play.quake_set_speed(i, 25000);
                    play.quake_set_perturbations(i, 2, 0, 0, 0);
                    play.quake_set_duration(i, 16);
                }
            }
            None => {}
        }
        self.actor.shape_rot.x = self.actor.world_rot.x;
    }

    /// `BgJyaKanaami_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "gKanaamiDL", rs);
    }
}
