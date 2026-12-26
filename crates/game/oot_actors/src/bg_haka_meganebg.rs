//! `Bg_Haka_MeganeBG` (`ovl_Bg_Haka_MeganeBG/z_bg_haka_megane_bg.c`): the Shadow Temple's moving
//! platforms and its rising metal gate, DynaPoly actors of `object_haka_objects`.
//!
//! - **0, a hidden platform** (`gShadowTempleHiddenBlockPlatform`): seen only through the Lens, 320
//!   to the side and back, 40 frames each way, 20 still between.
//! - **1, an elevator on a chain** (`gShadowTempleChainedElevatorPlatform`): down 640 in 80 frames
//!   (gathering speed to 20), up in 120.
//! - **2, a platform on a screw** (`gShadowTempleBlackPlatformWithScrewColumn`): always turning, 384
//!   binary degrees a frame.
//! - **3, a gate** (`gShadowTempleMetalGate`): up 100 when its switch flag is set
//!   (`OnePointCutscene_Attention`), up already if it was at init.
//!
//! The whole overlay is ported. **@bug (game)**: the hidden platform's first trip turns it round
//! before it has gone anywhere, so it jumps 320 to the side.
//!
//! The original's: the Shadow Temple: rooms 5 (0x0103), 9 (0x0903, 0x0001, 0x0000), 12 (2) and 16
//! (0x0303).
//!
//! Params: `type` bits 0 to 7; `switchFlag` bits 8 to 15 (type 3).
//! Flags: type 3 reads switch flag `switchFlag`.

use eng_collision::dyna::{DPM_ROTATE, DYNA_TRANSFORM_POS};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BRIDGE_CLOSE, NA_SE_EV_METALDOOR_OPEN, SFX_FLAG};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mizu::NA_SE_EV_ELEVATOR_MOVE;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_MEGANEBG` (`actor_table.h`: 0x00AF).
pub const ACTOR_BG_HAKA_MEGANEBG: i16 = 0x00AF;

/// `Bg_Haka_MeganeBG_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HAKA_MEGANEBG, name: "Bg_Haka_MeganeBG", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `BgHakaMeganeBGType`.
pub const HIDDEN_MOVING_PLATFORM: usize = 0;
pub const ELEVATOR_PLATFORM: usize = 1;
pub const ROTATING_PLATFORM: usize = 2;
pub const METAL_GATE: usize = 3;

pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[(0, "a hidden platform, to and fro"), (1, "an elevator on a chain"), (2, "a turning platform"), (3, "a metal gate, raised by its flag")]),
    "which",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "raises the gate").when("type", &[3]);
pub const UNUSED: Field = Field::params("unused", 8, 8, Kind::Unused, "read only by the gate").when("type", &[0, 1, 2]);

/// Bg_Haka_MeganeBG's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("type 3: the gate goes up; up at init if it's set")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sDLists` and the collisions, by type.
pub const MODELS: [(&str, &str); 4] = [
    ("gShadowTempleHiddenBlockPlatformDL", "gShadowTempleHiddenBlockPlatformCol"),
    ("gShadowTempleChainedElevatorPlatformDL", "gShadowTempleChainedElevatorPlatformCol"),
    ("gShadowTempleBlackPlatformWithScrewColumnDL", "gShadowTempleBlackPlatformWithScrewColumnCol"),
    ("gShadowTempleMetalGateDL", "gShadowTempleMetalGateCol"),
];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaMeganeBG_HiddenMovingPlatform_Idle`, `_Move`.
    HiddenIdle,
    HiddenMove,
    /// `BgHakaMeganeBG_ElevatorPlatform_Drop`, `_Raise`.
    ElevatorDrop,
    ElevatorRaise,
    /// `BgHakaMeganeBG_RotatingPlatform_Spin`.
    Spin,
    /// `BgHakaMeganeBG_Gate_WaitForSwitchFlag`, `_Open`.
    GateWait,
    GateOpen,
    /// `BgHakaMeganeBG_DoNothing`.
    DoNothing,
}

pub struct BgHakaMeganeBG {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params` past the init.
    pub ty: usize,
    pub switch_flag: i32,
    pub timer: i16,
}

impl BgHakaMeganeBG {
    /// `BgHakaMeganeBG_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        actor.scale = Vec3::splat(0.1);
        let ty = TYPE.get(actor.params) as usize;
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let mut timer = 0;
        let mut transform = DYNA_TRANSFORM_POS;
        let action = match ty {
            ROTATING_PLATFORM => {
                transform |= DPM_ROTATE;
                actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                Action::Spin
            }
            HIDDEN_MOVING_PLATFORM => {
                actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
                timer = 20;
                Action::HiddenIdle
            }
            METAL_GATE => {
                actor.home_pos.y += 100.0;
                if play.flags.get_switch(switch_flag) {
                    actor.world_pos.y = actor.home_pos.y;
                    Action::DoNothing
                } else {
                    actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    Action::GateWait
                }
            }
            _ => {
                timer = 80;
                actor.culling_volume_scale = 3000.0;
                actor.culling_volume_downward = 3000.0;
                Action::ElevatorDrop
            }
        };
        let bg = set_bg_actor(play, &actor, OBJECT, MODELS[ty.min(3)].1, transform);
        Box::new(BgHakaMeganeBG { actor, bg, action, ty, switch_flag, timer })
    }

    /// `DECR(timer)`.
    fn decr(&mut self) -> i16 {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.timer
    }

    /// `BgHakaMeganeBG_HiddenMovingPlatform_Move`: eased by a sine from -1 to 1 over the 40 frames.
    fn hidden_move(&mut self) {
        let t = self.decr();
        let mut x_sub = ((((t as f32 * (1.0 / 40.0)) + 0.5) * std::f32::consts::PI).sin() + 1.0) * (320.0 / 2.0);
        if self.actor.world_rot.y != self.actor.shape_rot.y {
            x_sub = 320.0 - x_sub;
        }
        self.actor.world_pos.x = self.actor.home_pos.x - x_sub;
        if t == 0 {
            self.timer = 20;
            self.action = Action::HiddenIdle;
        }
    }
}

impl ActorImpl for BgHakaMeganeBG {
    actor_base!();
    dyna_base!();

    /// `BgHakaMeganeBG_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::HiddenIdle => {
                if self.decr() == 0 {
                    self.timer = 40;
                    // @bug (game): turned before the first trip too (see the module's docs).
                    self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(i16::MIN);
                    self.action = Action::HiddenMove;
                }
            }
            Action::HiddenMove => self.hidden_move(),
            Action::ElevatorDrop => {
                self.actor.velocity.y = (self.actor.velocity.y + 1.0).min(20.0);
                let t = self.decr();
                if !step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 640.0, self.actor.velocity.y) {
                    self.actor.play_sfx_flagged(NA_SE_EV_CHINETRAP_DOWN - SFX_FLAG);
                }
                if t == 0 {
                    self.timer = 120;
                    self.action = Action::ElevatorRaise;
                    self.actor.velocity.y = 0.0;
                }
            }
            Action::ElevatorRaise => {
                step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 16.0 / 3.0);
                self.actor.play_sfx_flagged(NA_SE_EV_BRIDGE_CLOSE - SFX_FLAG);
                if self.decr() == 0 {
                    self.timer = 80;
                    self.action = Action::ElevatorDrop;
                }
            }
            Action::Spin => {
                self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x180);
                self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
            }
            Action::GateWait => {
                if play.flags.get_switch(self.switch_flag) {
                    if let Some(h) = play.cur_actor {
                        play.onepoint_attention(play.cam_actor_of(h, &self.actor));
                    }
                    self.action = Action::GateOpen;
                }
            }
            Action::GateOpen => {
                step_to_f(&mut self.actor.speed_xz, 30.0, 2.0);
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, self.actor.speed_xz) {
                    self.actor.set_focus(50.0);
                    self.action = Action::DoNothing;
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_OPEN);
                }
            }
            Action::DoNothing => {}
        }
    }

    /// `BgHakaMeganeBG_Draw`: the hidden one in the translucent list.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let dl = MODELS[self.ty.min(3)].0;
        if self.ty == HIDDEN_MOVING_PLATFORM {
            draw_xlu(out, OBJECT, dl, rs);
        } else {
            draw_opa(out, OBJECT, dl, rs);
        }
    }
}
