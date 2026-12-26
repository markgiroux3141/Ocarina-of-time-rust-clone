//! `Bg_Spot12_Saku` (`ovl_Bg_Spot12_Saku/z_bg_spot12_saku.c`): the shutter over the Gerudo Training
//! Ground's door at the fortress: `object_spot12_obj`'s `gGerudoFortressGTGShutterCol`,
//! `gGerudoFortressGTGShutterDL`. Its switch flag (paid for) folds it to one side, narrower and narrower,
//! 20 frames into its one-point (4170); set at init, it's folded.
//!
//! The whole overlay is ported. @bug (game): `func_808B35E4` is where its 20 frames would be waited for,
//! but it's called before `timer` is set, so the shutter moves at once under the camera.
//!
//! The original's: the fortress, 0x0002 (a child's layer 0) and 0x003A (an adult's).
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_math::{cos_s, sin_s, smooth_step_to_f};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BRIDGE_OPEN_STOP, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_spot12_gate::OBJECT;
use crate::bg_spot15_saku::NA_SE_EV_METALGATE_OPEN;
use crate::jya_objects::me;

/// `ACTOR_BG_SPOT12_SAKU` (`actor_table.h`: 0x0191).
pub const ACTOR_BG_SPOT12_SAKU: i16 = 0x0191;

/// `Bg_Spot12_Saku_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_SPOT12_SAKU, name: "Bg_Spot12_Saku", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "folds it aside");
pub const UNUSED: Field = Field::params("unused", 6, 10, Kind::Unused, "bits 6 and 7 set in the cutscenes' layers; read by nothing");

/// Bg_Spot12_Saku's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("it folds as it's set; set at init, it's folded")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808B357C`: until its flag's set.
    Shut,
    /// `func_808B3604`.
    Fold,
    /// `func_808B37AC`.
    Open,
}

/// Its x scale folded: `0.001f / 0.14f`.
const FOLDED: f32 = 0.001 / 0.14;

pub struct BgSpot12Saku {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i16,
}

impl BgSpot12Saku {
    /// `BgSpot12Saku_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gGerudoFortressGTGShutterCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1200.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        let open = play.flags.get_switch(SWITCH_FLAG.value(actor.params));
        let mut this = BgSpot12Saku { actor, bg, action: Action::Shut, timer: 0 };
        if open {
            this.func_808b3714();
        }
        Box::new(this)
    }

    /// Its middle `by` to its side of where it hangs.
    fn aside(&mut self, by: f32) {
        let yaw = self.actor.shape_rot.y.wrapping_add(0x4000);
        self.actor.world_pos.x = self.actor.home_pos.x - (sin_s(yaw) * by);
        self.actor.world_pos.z = self.actor.home_pos.z - (cos_s(yaw) * by);
    }

    /// `func_808B3714`.
    fn func_808b3714(&mut self) {
        self.action = Action::Open;
        self.actor.scale.x = FOLDED;
        self.aside(78.0);
    }
}

impl ActorImpl for BgSpot12Saku {
    actor_base!();
    dyna_base!();

    /// `BgSpot12Saku_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        }
        match self.action {
            Action::Shut => {
                if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) {
                    // func_808B35E4.
                    if self.timer == 0 {
                        self.action = Action::Fold;
                    }
                    self.timer = 20;
                    let me = me(play, &self.actor);
                    play.onepoint_cutscene_init(4170, -99, me, CAM_ID_MAIN);
                }
            }
            Action::Fold => {
                let left = smooth_step_to_f(&mut self.actor.scale.x, FOLDED, 0.16, 0.0022, 0.001);
                self.aside((0.1 - self.actor.scale.x) * 840.0);
                if left.abs() < 0.0001 {
                    self.func_808b3714();
                    audio_play_actor_sfx2(play, NA_SE_EV_BRIDGE_OPEN_STOP);
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALGATE_OPEN - SFX_FLAG);
                }
            }
            Action::Open => {}
        }
    }

    /// `BgSpot12Saku_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gGerudoFortressGTGShutterDL", rs);
    }
}
