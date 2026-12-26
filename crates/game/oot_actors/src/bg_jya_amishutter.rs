//! `Bg_Jya_Amishutter` (`ovl_Bg_Jya_Amishutter/z_bg_jya_amishutter.c`): the grating behind the goddess's
//! face in the Spirit Temple's great hall: `object_jya_obj`'s `gAmishutterCol`, `gAmishutterDL`.
//!
//! With Link within 60 of it (30 up or down) it goes up 100 at 3 a frame, stays there until he's over
//! 300 away, and comes down.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 5.
//!
//! Params: `params` isn't read.
//! Flags: none.

use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_spot06_objects::{NA_SE_EV_METALDOOR_SLIDE, NA_SE_EV_METALDOOR_STOP};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_AMISHUTTER` (`actor_table.h`: 0x015A).
pub const ACTOR_BG_JYA_AMISHUTTER: i16 = 0x015A;

/// `Bg_Jya_Amishutter_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_AMISHUTTER, name: "Bg_Jya_Amishutter", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "0xFFFF in the data; read by nothing");

/// Bg_Jya_Amishutter's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForPlayer,
    /// `func_80893438`: up.
    Up,
    /// `func_808934C0`: until Link's away.
    WaitAway,
    /// `func_8089350C`: down.
    Down,
}

pub struct BgJyaAmishutter {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
}

impl BgJyaAmishutter {
    /// `BgJyaAmishutter_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gAmishutterCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 200.0;
        actor.culling_volume_downward = 1000.0;
        Box::new(BgJyaAmishutter { actor, bg, action: Action::WaitForPlayer })
    }

    /// The step of `func_80893438` and `func_8089350C`: 3 a frame to `target`, then `next`.
    fn slide(&mut self, play: &mut PlayState, target: f32, next: Action) {
        if step_to_f(&mut self.actor.world_pos.y, target, 3.0) {
            self.action = next;
            audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_STOP);
        } else {
            self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgJyaAmishutter {
    actor_base!();
    dyna_base!();

    /// `BgJyaAmishutter_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let home = self.actor.home_pos.y;
        match self.action {
            Action::WaitForPlayer => {
                if self.actor.xz_dist_to_player < 60.0 && self.actor.y_dist_to_player.abs() < 30.0 {
                    self.action = Action::Up;
                }
            }
            Action::Up => self.slide(play, home + 100.0, Action::WaitAway),
            Action::WaitAway => {
                if self.actor.xz_dist_to_player > 300.0 {
                    self.action = Action::Down;
                }
            }
            Action::Down => self.slide(play, home, Action::WaitForPlayer),
        }
    }

    /// `BgJyaAmishutter_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "gAmishutterDL", rs);
    }
}
