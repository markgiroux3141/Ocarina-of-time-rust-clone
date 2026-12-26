//! `Bg_Ice_Shutter` (`ovl_Bg_Ice_Shutter/z_bg_ice_shutter.c`): the Ice Cavern's bars of ice across a
//! way: a DynaPoly actor of `object_ice_objects` (`object_ice_objects_Col_002854`,
//! `object_ice_objects_DL_002740`).
//!
//! They slide up 210 (up to 30 a frame) and go, once the room's enemies are beaten (types 0 and 2:
//! the room's clear flag set) or a switch flag is set (type 1), with `NA_SE_EV_SLIDE_DOOR_OPEN`
//! and the attention camera. Type 2 lies flat, over a hole, and slides aside without the camera.
//!
//! The whole overlay is ported.
//!
//! The original's: the Ice Cavern's rooms 1 (0x0100), 3 (0x0801), 5 (0x0901) and 7 (0xFF02).
//!
//! Params: `type` bits 0 to 7; `switchFlag` bits 8 to 15 (type 1's).
//! Flags: reads switch flag `switchFlag` (type 1); reads the room's temporary clear flag, and reads
//! and sets its clear flag (types 0 and 2).

use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_ice::{self, NA_SE_EV_SLIDE_DOOR_OPEN, OBJECT};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_ICE_SHUTTER` (`actor_table.h`: 0x01C8).
pub const ACTOR_BG_ICE_SHUTTER: i16 = 0x01C8;

/// `Bg_Ice_Shutter_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_ICE_SHUTTER, name: "Bg_Ice_Shutter", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "opened by the room clear"), (1, "opened by a switch flag"), (2, "opened by the room clear, lying flat")]), "what opens it");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "opens it").when("type", &[1]);

pub const UNUSED: Field = Field::params("unused", 8, 8, Kind::Unused, "read by nothing").when("type", &[0, 2]);
pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "its pitch (-0x4000: lying flat)");

/// Bg_Ice_Shutter's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, UNUSED, ROT_X],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("type 1: opens it; set at init, it's gone"),
        FlagUse::new(Flag::Clear).reads().sets().note("types 0 and 2: set as it opens; set at init, it's gone"),
        FlagUse::new(Flag::TempClear).reads().note("types 0 and 2: opens it"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80891CF4`: until the room is clear.
    WaitForClear,
    /// `func_80891D6C`: until the switch flag is set.
    WaitForSwitch,
    /// `func_80891DD4`: sliding away.
    Open,
}

pub struct BgIceShutter {
    /// `dyna.actor`, `dyna.bgId`. `velocity.y` is how far it has slid.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
}

impl BgIceShutter {
    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `func_80891AC0`: along its own up.
    fn func_80891ac0(&mut self) {
        let a = &mut self.actor;
        let d = sin_s(a.shape_rot.x) * a.velocity.y;
        a.world_pos.y = (cos_s(a.shape_rot.x) * a.velocity.y) + a.home_pos.y;
        a.world_pos.x = (sin_s(a.shape_rot.y) * d) + a.home_pos.x;
        a.world_pos.z = (cos_s(a.shape_rot.y) * d) + a.home_pos.z;
    }

    /// `BgIceShutter_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let ty = TYPE.get(actor.params);
        // The C registers the bars before it lays type 2 flat; DynaPoly reads the actor afterwards.
        let bg = set_bg_actor(play, &actor, OBJECT, "object_ice_objects_Col_002854", 0);
        let mut this = BgIceShutter { actor, bg, action: Action::WaitForClear };
        if ty == 2 {
            this.actor.shape_rot.x = -0x4000;
            play.col.dyna.set_source(bg, source(&this.actor));
        }
        if ty != 1 {
            if play.flags.get_clear(this.actor.room) {
                this.actor.kill();
            }
        } else if play.flags.get_switch(this.switch_flag()) {
            this.actor.kill();
        } else {
            this.action = Action::WaitForSwitch;
        }
        if ty == 2 {
            let (a, d) = (&mut this.actor, sin_s(-0x4000) * 50.0);
            a.focus_pos = Vec3::new((sin_s(a.shape_rot.y) * d) + a.home_pos.x, a.home_pos.y, a.home_pos.z + (cos_s(a.shape_rot.y) * d));
        } else {
            this.actor.set_focus(50.0);
        }
        Box::new(this)
    }

    fn open(&mut self, play: &mut PlayState) {
        play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 30, NA_SE_EV_SLIDE_DOOR_OPEN);
        self.action = Action::Open;
    }

    fn attention(&self, play: &mut PlayState) {
        if let Some(h) = play.cur_actor {
            play.onepoint_attention(play.cam_actor_of(h, &self.actor));
        }
    }
}

impl ActorImpl for BgIceShutter {
    actor_base!();
    dyna_base!();

    /// `BgIceShutter_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForClear => {
                if play.flags.get_temp_clear(self.actor.room) {
                    play.flags.set_clear(self.actor.room);
                    self.open(play);
                    if self.actor.shape_rot.x == 0 {
                        self.attention(play);
                    }
                }
            }
            Action::WaitForSwitch => {
                if play.flags.get_switch(self.switch_flag()) {
                    self.open(play);
                    self.attention(play);
                }
            }
            Action::Open => {
                step_to_f(&mut self.actor.speed_xz, 30.0, 2.0);
                if step_to_f(&mut self.actor.velocity.y, 210.0, self.actor.speed_xz) {
                    self.actor.kill();
                    return;
                }
                self.func_80891ac0();
            }
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgIceShutter_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_ice::draw_opa(out, "object_ice_objects_DL_002740", rs);
    }
}
