//! `Bg_Hidan_Syoku` (`ovl_Bg_Hidan_Syoku/z_bg_hidan_syoku.c`): the Flare Dancer's round platform, the
//! Fire Temple's lift up to the next room once he's beaten: a DynaPoly actor of
//! `object_hidan_objects` (`gFireTempleFlareDancerPlatformCol`, `gFireTempleFlareDancerPlatformDL`).
//!
//! It waits for the room's clear flag and Link on it, then goes up 1080 and down again for good:
//! 140 frames each way (a cosine), 60 at each end; `NA_SE_EV_ELEVATOR_MOVE3`,
//! `NA_SE_EV_BLOCK_BOUND` at the ends; the camera `CAM_SET_ELEVATOR_PLATFORM` while Link stands on it.
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple's room 24 at (-2928, 2840, 139).
//!
//! Params: none.
//! Flags: reads the room's clear flag.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, NA_SE_EV_BLOCK_BOUND, NA_SE_EV_ELEVATOR_MOVE3, OBJECT, dyna_base};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HIDAN_SYOKU` (`actor_table.h`: 0x0047).
pub const ACTOR_BG_HIDAN_SYOKU: i16 = 0x0047;

/// `Bg_Hidan_Syoku_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HIDAN_SYOKU, name: "Bg_Hidan_Syoku", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "not read");

/// Bg_Hidan_Syoku's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema =
    ActorSchema { fields: &[UNUSED], flags: &[FlagUse::new(Flag::Clear).reads().note("the room clear, it starts with Link on it")], todo: false, objects: &[], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8088F4B8`: down, waiting for the room to be clear and Link on it.
    Wait,
    /// `func_8088F514`: up.
    Rise,
    /// `func_8088F5A0`: down.
    Sink,
    /// `func_8088F62C`: at an end.
    Stop,
}

pub struct BgHidanSyoku {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_168`: the camera's setting.
    pub unk_168: i16,
    pub timer: i16,
}

impl BgHidanSyoku {
    /// `BgHidanSyoku_Init`: its home is the middle of its rise.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "gFireTempleFlareDancerPlatformCol", DYNA_TRANSFORM_POS);
        actor.home_pos.y += 540.0;
        Box::new(BgHidanSyoku { actor, bg, action: Action::Wait, unk_168: 0, timer: 0 })
    }

    /// `func_8088F514` (`sign` 1) and `func_8088F5A0` (-1).
    fn ride(&mut self, play: &mut PlayState, sign: f32) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.actor.world_pos.y = self.actor.home_pos.y + sign * ((self.timer as f32 * (std::f32::consts::PI / 140.0)).cos() * 540.0);
        if self.timer == 0 {
            // func_8088F47C.
            self.timer = 60;
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            self.action = Action::Stop;
        } else {
            self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE3 - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgHidanSyoku {
    actor_base!();
    dyna_base!();

    /// `BgHidanSyoku_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => {
                if play.flags.get_clear(self.actor.room) && bg_hidan::player_on_top(play, self.bg) {
                    self.timer = 140;
                    self.action = Action::Rise;
                }
            }
            Action::Rise => self.ride(play, 1.0),
            Action::Sink => self.ride(play, -1.0),
            Action::Stop => {
                if self.timer != 0 {
                    self.timer -= 1;
                }
                if self.timer == 0 {
                    self.timer = 140;
                    self.action = if self.actor.world_pos.y < self.actor.home_pos.y { Action::Rise } else { Action::Sink };
                }
            }
        }
        bg_hidan::elevator_camera(play, self.bg, &mut self.unk_168);
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHidanSyoku_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, "gFireTempleFlareDancerPlatformDL", rs);
    }
}
