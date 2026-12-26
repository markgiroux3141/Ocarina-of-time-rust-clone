//! `Bg_Mizu_Shutter` (`ovl_Bg_Mizu_Shutter/z_bg_mizu_shutter.c`): the Water Temple's gates, small and
//! large: DynaPoly actors of `object_mizu_objects`.
//!
//! Their switch flag set, the camera shows them (one-point 4510 for one lying flat, else the
//! attention camera), and after 30 frames they slide open along their own up, 100 or 140 at 4 a
//! frame (`NA_SE_EV_METALDOOR_OPEN`). With a time (in twenties of a frame; 0x3F for good), they
//! tick, and at its end clear the flag and close (`NA_SE_EV_METALDOOR_CLOSE`,
//! `NA_SE_EV_STONE_BOUND`).
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`, BACKLOG #115).
//!
//! The original's: the Water Temple's rooms 0 (0x1153), 2 (0x0FCE, 0x0FFC), 3 (0x1FE7), 8 (0x129B)
//! and 21 (0x117A).
//!
//! Params: `size` bits 12 to 15; `time` bits 6 to 11; `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`, and clears it at init and as its time ends (with a time).

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::{binang_to_rad, smooth_step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mizu::{NA_SE_EV_METALDOOR_CLOSE, NA_SE_EV_METALDOOR_OPEN, NA_SE_EV_STONE_BOUND, OBJECT};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_MIZU_SHUTTER` (`actor_table.h`: 0x01BB).
pub const ACTOR_BG_MIZU_SHUTTER: i16 = 0x01BB;
pub const ONEPOINT_FLAT: i16 = 4510;

/// `Bg_Mizu_Shutter_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_MIZU_SHUTTER, name: "Bg_Mizu_Shutter", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `BGMIZUSHUTTER_GET_SIZE`, `BGMIZUSHUTTER_GET_TIMER`, `BGMIZUSHUTTER_GET_SWITCH`.
pub const SIZE: Field = Field::params("size", 12, 4, Kind::Named(&[(0, "small"), (1, "large")]), "which gate");
pub const TIME: Field = Field::params("time", 6, 6, Kind::Range(0, 0x3F), "how long it stays open, in 20 frames (0x3F: for good)");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "opens it");

pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "its pitch (-0x4000: lying flat)");

/// Bg_Mizu_Shutter's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SIZE, TIME, SWITCH_FLAG, ROT_X],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().clears().note("set: open; with a time, cleared at init and as the time ends")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sDisplayLists`, `sCollisionHeaders`, `sDisplacements`.
const DLS: [&str; 2] = ["gObjectMizuObjectsShutterDL_007130", "gObjectMizuObjectsShutterDL_0072D0"];
const COLLISIONS: [&str; 2] = ["gObjectMizuObjectsShutterCol_007250", "gObjectMizuObjectsShutterCol_0073F0"];
pub const DISPLACEMENTS: [Vec3; 2] = [Vec3::new(0.0, 100.0, 0.0), Vec3::new(0.0, 140.0, 0.0)];
/// `timerMax` of a gate that stays open.
const FOR_GOOD: i32 = 0x3F * 20;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForSwitch,
    WaitForCutscene,
    Move,
    WaitForTimer,
}

pub struct BgMizuShutter {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i32,
    pub timer_max: i32,
    /// The closing speed's; never set back, so a second closing starts at 20.
    pub max_speed: f32,
    pub closed_pos: Vec3,
    pub open_pos: Vec3,
}

impl BgMizuShutter {
    /// `BGMIZUSHUTTER_GET_SIZE`: past 1 the C reads past its tables; 1 here.
    fn size(&self) -> usize {
        (SIZE.get(self.actor.params) as usize).min(1)
    }
    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgMizuShutter_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1500.0;
        actor.culling_volume_downward = 1100.0;
        actor.culling_volume_distance = 1000.0;
        actor.scale = Vec3::splat(0.1);
        let closed_pos = actor.world_pos;
        let timer_max = TIME.value(actor.params) * 20;
        let mut this = BgMizuShutter { actor, bg: 0, action: Action::WaitForSwitch, timer: 0, timer_max, max_speed: 0.0, closed_pos, open_pos: closed_pos };
        let size = this.size();
        this.bg = set_bg_actor(play, &this.actor, OBJECT, COLLISIONS[size], DYNA_TRANSFORM_POS);
        let r = this.actor.world_rot;
        let m = Mat4::from_rotation_y(binang_to_rad(r.y)) * Mat4::from_rotation_x(binang_to_rad(r.x)) * Mat4::from_rotation_z(binang_to_rad(r.z));
        this.open_pos = m.transform_vector3(DISPLACEMENTS[size]) + closed_pos;
        if timer_max != FOR_GOOD {
            play.flags.unset_switch(this.switch_flag());
        }
        if play.flags.get_switch(this.switch_flag()) {
            this.actor.world_pos = this.open_pos;
            this.action = Action::WaitForTimer;
            play.col.dyna.set_source(this.bg, source(&this.actor));
        }
        Box::new(this)
    }

    /// Up to `max` towards `to` on each axis; whether it's there.
    fn step(&mut self, to: Vec3, max: f32) -> bool {
        let p = &mut self.actor.world_pos;
        smooth_step_to_f(&mut p.x, to.x, 1.0, max, 0.1);
        smooth_step_to_f(&mut p.y, to.y, 1.0, max, 0.1);
        smooth_step_to_f(&mut p.z, to.z, 1.0, max, 0.1);
        *p == to
    }

    /// `BgMizuShutter_WaitForSwitch`.
    fn wait_for_switch(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag()) {
            if let Some(me) = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor)) {
                if (self.actor.world_rot.x as i32).abs() > 0x2C60 {
                    play.onepoint_cutscene_init(ONEPOINT_FLAT, -99, Some(me), CAM_ID_MAIN);
                } else {
                    play.onepoint_attention(me);
                }
            }
            self.action = Action::WaitForCutscene;
            self.timer = 30;
        }
    }

    /// `BgMizuShutter_Move`.
    fn move_(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag()) {
            if self.step(self.open_pos, 4.0) {
                self.timer = self.timer_max;
                self.action = Action::WaitForTimer;
            }
        } else {
            smooth_step_to_f(&mut self.max_speed, 20.0, 1.0, 3.0, 0.1);
            if self.step(self.closed_pos, self.max_speed) {
                // not ported: Rumble_Request(xyzDistToPlayerSq, 120, 20, 10).
                audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
                self.action = Action::WaitForSwitch;
            }
        }
    }

    /// `BgMizuShutter_WaitForTimer`.
    fn wait_for_timer(&mut self, play: &mut PlayState) {
        if self.timer_max != FOR_GOOD {
            self.timer -= 1;
            self.actor.play_sfx_flagged_timer(self.timer);
            if self.timer == 0 {
                audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_CLOSE);
                play.flags.unset_switch(self.switch_flag());
                self.action = Action::Move;
            }
        }
    }
}

impl ActorImpl for BgMizuShutter {
    actor_base!();
    dyna_base!();

    /// `BgMizuShutter_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForSwitch => self.wait_for_switch(play),
            // BgMizuShutter_WaitForCutscene: `timer-- == 0`.
            Action::WaitForCutscene => {
                if self.timer == 0 {
                    audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_OPEN);
                    self.action = Action::Move;
                }
                self.timer -= 1;
            }
            Action::Move => self.move_(play),
            Action::WaitForTimer => self.wait_for_timer(play),
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgMizuShutter_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, DLS[self.size()], rs);
    }
}
