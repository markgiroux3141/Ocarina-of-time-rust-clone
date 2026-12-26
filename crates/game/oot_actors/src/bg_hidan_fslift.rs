//! `Bg_Hidan_Fslift` (`ovl_Bg_Hidan_Fslift/z_bg_hidan_fslift.c`): the Fire Temple's lift with a
//! hookshot target on it: a DynaPoly actor of `object_hidan_objects`
//! (`gFireTempleHookshotElevatorCol`, `gFireTempleHookshotElevatorDL`) that carries an
//! `Obj_Hsblock` (type 2, the target alone) 40 up and 28 behind.
//!
//! With Link on or above it, it rises 4 a frame to 790 up; without him it stops there, waits 40
//! frames and comes down; at the top it waits 40 and comes down as well. `NA_SE_EV_ELEVATOR_MOVE3`
//! as it moves, `NA_SE_EV_BLOCK_BOUND` where it stops. The camera is `CAM_SET_ELEVATOR_PLATFORM` while
//! Link stands on it.
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple's room 5 at (1580, 3190, -790).
//!
//! Params: none.
//! Flags: none.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, NA_SE_EV_BLOCK_BOUND, NA_SE_EV_ELEVATOR_MOVE3, OBJECT, dyna_base};
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::obj_hsblock::ACTOR_OBJ_HSBLOCK;

/// `ACTOR_BG_HIDAN_FSLIFT` (`actor_table.h`: 0x004E).
pub const ACTOR_BG_HIDAN_FSLIFT: i16 = 0x004E;

/// `Bg_Hidan_Fslift_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HIDAN_FSLIFT, name: "Bg_Hidan_Fslift", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "not read");

/// Bg_Hidan_Fslift's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[ObjectNeed::new(crate::obj_hsblock::OBJECT).note("the hookshot target it carries")], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Descend,
    Ascend,
}

pub struct BgHidanFslift {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i16,
    pub camera_setting: i16,
}

/// Where the hookshot target is on it.
const TARGET_OFFSET: Vec3 = Vec3::new(0.0, 40.0, -28.0);

impl BgHidanFslift {
    /// `BgHidanFslift_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_scale = 300.0;
        actor.culling_volume_downward = 350.0;
        actor.culling_volume_distance = 2000.0;
        let bg = set_bg_actor(play, &actor, OBJECT, "gFireTempleHookshotElevatorCol", DYNA_TRANSFORM_POS);
        let pos = actor.world_pos + TARGET_OFFSET;
        if play.actor_spawn_as_child(&mut actor, ACTOR_OBJ_HSBLOCK, pos, [0, 0, 0], 2).is_err() {
            actor.kill();
        }
        Box::new(BgHidanFslift { actor, bg, action: Action::Idle, timer: 0, camera_setting: 0 })
    }

    /// `BgHidanFslift_SetHookshotTargetPos`.
    fn set_hookshot_target_pos(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos + TARGET_OFFSET;
        match self.actor.child.and_then(|h| play.actors.actor_mut(h)).filter(|c| !c.killed) {
            Some(c) => {
                c.world_pos = pos;
                let src = source(c);
                if let Some(bg) = self.actor.child.and_then(|h| play.actors.get(h)).and_then(|c| c.dyna_bg_id()) {
                    play.col.dyna.set_source(bg, src);
                }
            }
            None => self.actor.child = None,
        }
    }

    /// `BgHidanFslift_SetupIdle`.
    fn setup_idle(&mut self) {
        self.timer = 40;
        self.action = Action::Idle;
    }

    /// `BgHidanFslift_Idle`.
    fn idle(&mut self, play: &PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            let near_home_pos = (self.actor.world_pos.y - self.actor.home_pos.y) < 0.5;
            if bg_hidan::player_above(play, self.bg) && near_home_pos {
                self.action = Action::Ascend;
            } else if !near_home_pos {
                self.action = Action::Descend;
            }
        }
    }

    /// `BgHidanFslift_Descend` and `BgHidanFslift_Ascend`'s step to `y`.
    fn move_to(&mut self, play: &mut PlayState, y: f32) {
        if step_to_f(&mut self.actor.world_pos.y, y, 4.0) {
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            self.setup_idle();
        } else {
            self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE3 - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgHidanFslift {
    actor_base!();
    dyna_base!();

    /// `BgHidanFslift_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            Action::Descend => {
                self.move_to(play, self.actor.home_pos.y);
                self.set_hookshot_target_pos(play);
            }
            Action::Ascend => {
                if bg_hidan::player_above(play, self.bg) {
                    self.move_to(play, self.actor.home_pos.y + 790.0);
                } else {
                    self.setup_idle();
                }
                self.set_hookshot_target_pos(play);
            }
        }
        bg_hidan::elevator_camera(play, self.bg, &mut self.camera_setting);
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHidanFslift_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, "gFireTempleHookshotElevatorDL", rs);
    }
}
