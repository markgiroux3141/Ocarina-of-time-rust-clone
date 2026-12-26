//! `Bg_Spot12_Gate` (`ovl_Bg_Spot12_Gate/z_bg_spot12_gate.c`): the Gerudo Fortress's great gate to the
//! Haunted Wasteland: `object_spot12_obj`'s `gGerudoFortressWastelandGateCol`,
//! `gGerudoFortressWastelandGateDL`. Its switch flag raises it 200, after a one-point (4160) and 40
//! frames; set at init, it's up.
//!
//! The whole overlay is ported.
//!
//! The original's: the fortress's west side, 0x0003 (`En_Ge1`'s gatekeeper sets the flag).
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BRIDGE_OPEN_STOP, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_spot15_saku::NA_SE_EV_METALGATE_OPEN;
use crate::jya_objects::me;

/// `ACTOR_BG_SPOT12_GATE` (`actor_table.h`: 0x0190).
pub const ACTOR_BG_SPOT12_GATE: i16 = 0x0190;
/// `OBJECT_SPOT12_OBJ` (0x0162).
pub const OBJECT: &str = "object_spot12_obj";

/// `Bg_Spot12_Gate_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_SPOT12_GATE, name: "Bg_Spot12_Gate", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "raises it");
pub const UNUSED: Field = Field::params("unused", 6, 10, Kind::Unused, "bits 6 and 7 set in the cutscenes' layers; read by nothing");

/// Bg_Spot12_Gate's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("up it goes as it's set; set at init, it's up")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808B30D8`: until its flag's set.
    Shut,
    /// `func_808B314C`: 40 frames.
    Pause,
    /// `func_808B318C`.
    Rise,
    /// `func_808B3298`.
    Open,
}

pub struct BgSpot12Gate {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_168`.
    pub unk_168: i16,
}

impl BgSpot12Gate {
    /// `BgSpot12Gate_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gGerudoFortressWastelandGateCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 2500.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1200.0;
        let open = play.flags.get_switch(SWITCH_FLAG.value(actor.params));
        let mut this = BgSpot12Gate { actor, bg, action: Action::Shut, unk_168: 0 };
        if open {
            this.func_808b3274();
        } else {
            // func_808B30C0.
            this.actor.world_pos.y = this.actor.home_pos.y;
        }
        Box::new(this)
    }

    /// `func_808B3274`.
    fn func_808b3274(&mut self) {
        self.action = Action::Open;
        self.actor.world_pos.y = self.actor.home_pos.y + 200.0;
    }
}

impl ActorImpl for BgSpot12Gate {
    actor_base!();
    dyna_base!();

    /// `BgSpot12Gate_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.unk_168 > 0 {
            self.unk_168 -= 1;
        }
        match self.action {
            Action::Shut => {
                if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) {
                    // func_808B3134.
                    self.action = Action::Pause;
                    self.unk_168 = 40;
                    let me = me(play, &self.actor);
                    play.onepoint_cutscene_init(4160, -99, me, CAM_ID_MAIN);
                }
            }
            Action::Pause => {
                if self.unk_168 <= 0 {
                    self.action = Action::Rise;
                }
            }
            Action::Rise => {
                step_to_f(&mut self.actor.velocity.y, 1.6, 0.03);
                let (target, step) = (self.actor.home_pos.y + 200.0, self.actor.velocity.y);
                if step_to_f(&mut self.actor.world_pos.y, target, step) {
                    self.func_808b3274();
                    let cam = play.active_cam_id;
                    let i = play.quake_request(cam, QUAKE_TYPE_3);
                    play.quake_set_speed(i, -0x3CB0);
                    play.quake_set_perturbations(i, 3, 0, 0, 0);
                    play.quake_set_duration(i, 12);
                    audio_play_actor_sfx2(play, NA_SE_EV_BRIDGE_OPEN_STOP);
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALGATE_OPEN - SFX_FLAG);
                }
            }
            Action::Open => {}
        }
    }

    /// `BgSpot12Gate_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gGerudoFortressWastelandGateDL", rs);
    }
}
