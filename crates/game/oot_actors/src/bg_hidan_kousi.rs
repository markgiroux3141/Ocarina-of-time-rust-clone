//! `Bg_Hidan_Kousi` (`ovl_Bg_Hidan_Kousi/z_bg_hidan_kousi.c`): the Fire Temple's metal fences that
//! slide aside for a switch: DynaPoly actors of `object_hidan_objects` (`gFireTempleMetalFence*Col`,
//! `gFireTempleMetalFence*DL`).
//!
//! With its switch flag set at init it stands open (120 or 150 to the side: type 0 a quarter turn to
//! its left, the others to its right); set later, the camera shows it (`OnePointCutscene_Attention`),
//! and once that camera is on it (or after 200 frames) it slides, faster by 0.2 a frame up to 2, with
//! `NA_SE_EV_METALDOOR_SLIDE` and at the end `NA_SE_EV_METALDOOR_STOP`.
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple: the Gorons' cells' and passages' fences of rooms 2, 4, 5, 11,
//! 17, 20, 22 and 23.
//!
//! Params: `type` bits 0 to 7 (0 to 2: the fence); `switchFlag` bits 8 to 15 (opens it).
//! Flags: reads switch flag `switchFlag`.

use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, OBJECT, dyna_base};
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::bg_spot06_objects::{NA_SE_EV_METALDOOR_SLIDE, NA_SE_EV_METALDOOR_STOP};

/// `ACTOR_BG_HIDAN_KOUSI` (`actor_table.h`: 0x006F).
pub const ACTOR_BG_HIDAN_KOUSI: i16 = 0x006F;

/// `Bg_Hidan_Kousi_Profile`: `ACTORCAT_PROP`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HIDAN_KOUSI, name: "Bg_Hidan_Kousi", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "the fence with a slant, to its left"), (1, "the fence, to its right"), (2, "the second fence, to its right")]), "which fence");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "opens it");

/// Bg_Hidan_Kousi's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("opens it; set at init, it stands open")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `D_80889E40`: how far it slides; `D_80889E7C`: which way, from its facing.
pub const D_80889E40: [f32; 3] = [120.0, 150.0, 150.0];
pub const D_80889E7C: [i16; 4] = [0x4000, 0xC000u16 as i16, 0xC000u16 as i16, 0x0000];
/// `sMetalFencesCollisions`, `sMetalFencesDLs`.
const COLLISIONS: [&str; 3] = ["gFireTempleMetalFenceWithSlantCol", "gFireTempleMetalFenceCol", "gFireTempleMetalFence2Col"];
const DLS: [&str; 3] = ["gFireTempleMetalFenceWithSlantDL", "gFireTempleMetalFenceDL", "gFireTempleMetalFence2DL"];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80889B5C`: shut.
    Shut,
    /// `func_80889BC0`: waiting for its camera.
    WaitForCamera,
    /// `func_80889C18`: starting to slide.
    Start,
    /// `func_80889C90`: sliding.
    Slide,
    /// `func_80889D28`: open.
    Open,
}

pub struct BgHidanKousi {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_168`: the frames it waits for its camera at most.
    pub unk_168: i16,
}

impl BgHidanKousi {
    /// `PARAMS_GET_U(params, 0, 8)`: past 2 the C reads past its tables (a debug message); 2 here.
    fn ty(&self) -> usize {
        (TYPE.get(self.actor.params) as usize).min(2)
    }

    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgHidanKousi_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.set_focus(50.0);
        actor.scale = Vec3::splat(0.1);
        let mut this = BgHidanKousi { actor, bg: 0, action: Action::Shut, unk_168: 0 };
        let ty = this.ty();
        this.bg = set_bg_actor(play, &this.actor, OBJECT, COLLISIONS[ty], 0);
        this.actor.world_rot.y = D_80889E7C[ty].wrapping_add(this.actor.shape_rot.y);
        if play.flags.get_switch(this.switch_flag()) {
            this.func_80889acc();
            this.action = Action::Open;
            play.col.dyna.set_source(this.bg, source(&this.actor));
        }
        Box::new(this)
    }

    /// `func_80889ACC`: open.
    fn func_80889acc(&mut self) {
        let d = D_80889E40[self.ty()];
        self.actor.world_pos.x = self.actor.home_pos.x + d * sin_s(self.actor.world_rot.y);
        self.actor.world_pos.z = self.actor.home_pos.z + d * cos_s(self.actor.world_rot.y);
    }
}

impl ActorImpl for BgHidanKousi {
    actor_base!();
    dyna_base!();

    /// `BgHidanKousi_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Shut => {
                if play.flags.get_switch(self.switch_flag()) {
                    self.action = Action::WaitForCamera;
                    if let Some(h) = play.cur_actor {
                        let me = play.cam_actor_of(h, &self.actor);
                        play.onepoint_attention(me);
                    }
                    self.unk_168 = 0xC8;
                }
            }
            Action::WaitForCamera => {
                self.unk_168 -= 1;
                if self.actor.category as i32 == play.func_8005b198() || self.unk_168 <= 0 {
                    self.action = Action::Start;
                }
            }
            Action::Start => {
                self.actor.speed_xz += 0.2;
                if self.actor.speed_xz > 2.0 {
                    self.actor.speed_xz = 2.0;
                    self.action = Action::Slide;
                }
                self.actor.move_forward();
                self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
            }
            Action::Slide => {
                self.actor.update_pos();
                if D_80889E40[self.ty()] < self.actor.home_pos.distance(self.actor.world_pos) {
                    self.func_80889acc();
                    self.action = Action::Open;
                    audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_STOP);
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
                }
            }
            Action::Open => {}
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHidanKousi_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, DLS[self.ty()], rs);
    }
}
