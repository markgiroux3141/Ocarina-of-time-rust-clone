//! `Bg_Jya_Lift` (`ovl_Bg_Jya_Lift/z_bg_jya_lift.c`): the platform on chains in the Spirit Temple's
//! great hall, under the ceiling's opening: `object_jya_obj`'s `gLiftCol`, `gLiftDL`.
//!
//! It hangs at 1613 until its switch flag is set; twenty frames later one-point 3430 shows it, and it
//! comes down to 973, slower and slower. With the flag set at init it's down. While Link is over it
//! the camera is `CAM_SET_DIRECTED_YAW`, and `CAM_SET_DUNGEON0` once he's off.
//!
//! The first to load is the one there is (`sIsSpawned`), in no room (`room` -1), and it goes when the
//! room is neither 5 (the hall) nor 25 (above it).
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's rooms 5 and 25, 0x0017.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_INTERACT_PLAYER_ABOVE};
use eng_math::smooth_step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BRIDGE_OPEN, SFX_FLAG};
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_DUNGEON0};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_mori_elevator::NA_SE_EV_ELEVATOR_STOP;
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_LIFT` (`actor_table.h`: 0x0157).
pub const ACTOR_BG_JYA_LIFT: i16 = 0x0157;
/// `CAM_SET_DIRECTED_YAW` (`camera.h`).
pub const CAM_SET_DIRECTED_YAW: i16 = 0x3F;

/// `Bg_Jya_Lift_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_LIFT, name: "Bg_Jya_Lift", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: it comes down");

/// Bg_Jya_Lift's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("it comes down, one-point 3430; down at init if it's set")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The overlay's static: `sIsSpawned`.
#[derive(Debug, Default)]
pub struct Statics {
    pub is_spawned: bool,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    DelayMove,
    Move,
}

pub struct BgJyaLift {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Option<Action>,
    pub move_delay: i16,
    /// `unk_16B`: `DYNA_INTERACT_PLAYER_ABOVE` last frame.
    pub unk_16b: bool,
    /// `isSpawned`: it's the one, not a second.
    pub is_spawned: bool,
}

impl BgJyaLift {
    /// `BgJyaLift_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = BgJyaLift { actor, bg: BG_ACTOR_MAX, action: None, move_delay: 0, unk_16b: false, is_spawned: false };
        if play.overlay_static::<Statics>(ACTOR_BG_JYA_LIFT).is_spawned {
            this.actor.kill();
            return Box::new(this);
        }
        this.bg = set_bg_actor(play, &this.actor, OBJECT, "gLiftCol", 0);
        // sInitChain.
        let actor = &mut this.actor;
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1400.0;
        actor.culling_volume_scale = 1800.0;
        actor.culling_volume_downward = 2500.0;
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            // BgJyaLift_SetFinalPosY.
            actor.world_pos.y = 973.0;
        } else {
            // BgJyaLift_SetInitPosY.
            this.action = Some(Action::DelayMove);
            actor.world_pos.y = 1613.0;
        }
        actor.room = -1;
        play.overlay_static::<Statics>(ACTOR_BG_JYA_LIFT).is_spawned = true;
        this.is_spawned = true;
        Box::new(this)
    }

    /// `BgJyaLift_DelayMove`.
    fn delay_move(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) || self.move_delay > 0 {
            self.move_delay += 1;
            if self.move_delay >= 20 {
                let me = me(play, &self.actor);
                play.onepoint_cutscene_init(3430, -99, me, CAM_ID_MAIN);
                self.action = Some(Action::Move);
            }
        }
    }

    /// `BgJyaLift_Move`.
    fn moving(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.velocity.y, 4.0, 0.1, 1.0, 0.0);
        let velocity = self.actor.velocity.y.max(0.2);
        let dist_from_bottom = smooth_step_to_f(&mut self.actor.world_pos.y, 973.0, 0.1, velocity, 0.2);
        if self.actor.world_pos.y < 1440.0 && 1440.0 <= self.actor.prev_pos.y {
            let cam = play.active_cam_id;
            play.camera_set_finished_flag(cam);
        }
        if dist_from_bottom.abs() < 0.001 {
            // BgJyaLift_SetFinalPosY.
            self.action = None;
            self.actor.world_pos.y = 973.0;
            audio_play_actor_sfx2(play, NA_SE_EV_ELEVATOR_STOP);
        } else {
            self.actor.play_sfx_flagged(NA_SE_EV_BRIDGE_OPEN - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgJyaLift {
    actor_base!();

    /// `BgJyaLift_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.is_spawned {
            play.overlay_static::<Statics>(ACTOR_BG_JYA_LIFT).is_spawned = false;
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgJyaLift_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Some(Action::DelayMove) => self.delay_move(play),
            Some(Action::Move) => self.moving(play),
            None => {}
        }
        let above = play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ABOVE);
        if above && !self.unk_16b {
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DIRECTED_YAW);
        } else if !above && self.unk_16b && play.game_camera.setting == CAM_SET_DIRECTED_YAW {
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DUNGEON0);
        }
        self.unk_16b = above;
        // Room 5 is the hall with the statue, room 25 is straight above it.
        if play.room_ctx.cur.num != 5 && play.room_ctx.cur.num != 25 {
            self.actor.kill();
        }
    }

    /// `BgJyaLift_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "gLiftDL", rs);
    }
}
