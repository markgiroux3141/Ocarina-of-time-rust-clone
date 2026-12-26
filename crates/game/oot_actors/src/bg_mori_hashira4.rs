//! `Bg_Mori_Hashira4` (`ovl_Bg_Mori_Hashira4/z_bg_mori_hashira4.c`): the Forest Temple's four turning
//! platforms round a pillar (type 0) and the basement's gates (type 1), DynaPoly actors of
//! `object_mori_objects` (`gMoriHashira1Col`, `gMoriHashiraPlatformsDL`; `gMoriHashira2Col`,
//! `gMoriHashiraGateDL`; textures `object_mori_tex`'s).
//!
//! The platforms turn 0x96 a frame, carrying Link (`DYNA_TRANSFORM_POS | DYNA_TRANSFORM_ROT_Y`), with
//! `NA_SE_EV_ROLL_STAND_2`. A gate waits for its switch flag, then 30 frames more, and rises 10 a frame
//! (`NA_SE_EV_METALDOOR_OPEN`, one-point 6010 for 20 frames), gone 120 up; with its flag set at init
//! it isn't there.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple: the platforms 0xFF00 at (1999, 1058, -1322) (room 14);
//! the basement's gates 0x1001 at (119, -779, -1029), 0x1101 at (119, -779, -2103) and 0x1201 at
//! (657, -779, -1566).
//!
//! Params: `type` bits 0 to 7 (0 the platforms, 1 a gate); `switchFlag` bits 8 to 13 (opens the gate).
//! Flags: reads switch flag `switchFlag` (the gates).

use eng_collision::dyna::{DPM_ROTATE, DYNA_TRANSFORM_POS};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_HASHIRA4` (`actor_table.h`: 0x00E3).
pub const ACTOR_BG_MORI_HASHIRA4: i16 = 0x00E3;
/// `sDisplayLists`, by type, and their bakes.
pub const DLS: [&str; 2] = ["gMoriHashiraPlatformsDL", "gMoriHashiraGateDL"];
const BAKES: [&str; 2] = ["Bg_Mori_Hashira4/platforms", "Bg_Mori_Hashira4/gate"];
/// `NA_SE_EV_ROLL_STAND_2`, `NA_SE_EV_METALDOOR_OPEN` (`environmentbank_table.h`: 0x2882, 0x2859).
pub const NA_SE_EV_ROLL_STAND_2: u16 = 0x2882;
pub const NA_SE_EV_METALDOOR_OPEN: u16 = 0x2859;
pub const ONEPOINT_GATE: i16 = 6010;

/// `Bg_Mori_Hashira4_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_HASHIRA4,
    name: "Bg_Mori_Hashira4",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `params & 0xFF`, `PARAMS_GET_U(params, 8, 6)`.
pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "the turning platforms"), (1, "a gate")]), "what it is");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "opens the gate (read, and not used, by the platforms)");
/// Bits 14 and 15: not read (set on the platforms).
pub const UNUSED: Field = Field::params("unused", 14, 2, Kind::Unused, "not read");

/// Bg_Mori_Hashira4's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("the gate rises; not there with it set at init")],
    todo: false,
    objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    PillarsRotate,
    GateWait,
    GateOpen,
}

pub struct BgMoriHashira4 {
    /// `dyna.actor`, `dyna.bgId`. `actor.params` is the type.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub switch_flag: i32,
    pub gate_timer: i16,
    pub mori_tex_object_slot: Option<usize>,
    pub drawn: bool,
}

/// The platforms and the gate.
pub fn bakes() -> Vec<MeshBake> {
    BAKES.iter().zip(DLS).map(|(b, dl)| bg_mori::bake(b, OBJECT, &[dl], vec![])).collect()
}

impl BgMoriHashira4 {
    /// `BgMoriHashira4_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let ty = TYPE.get(actor.params);
        actor.params = ty;
        // sInitChain.
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 700.0;
        actor.culling_volume_downward = 1000.0;
        actor.scale = Vec3::ONE;
        let (col, transform) = if ty == 0 { ("gMoriHashira1Col", DYNA_TRANSFORM_POS | DPM_ROTATE) } else { ("gMoriHashira2Col", 0) };
        let bg = bg_mori::set_bg_actor(play, &actor, OBJECT, col, transform);
        let mut this = BgMoriHashira4 { actor, bg, action: Action::WaitForMoriTex, switch_flag, gate_timer: 0, mori_tex_object_slot: bg_mori::mori_tex_slot(play), drawn: false };
        if this.mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Hashira4: Error : Bank danger!");
            this.actor.kill();
        } else if ty != 0 && play.flags.get_switch(switch_flag) {
            this.actor.kill();
        } else {
            this.actor.set_focus(50.0);
        }
        Box::new(this)
    }

    /// `actor.params` as `BgMoriHashira4_Init` leaves them: the type.
    pub fn ty(&self) -> i16 {
        // schema: `type`, written over the params at init.
        self.actor.params
    }

    /// `BgMoriHashira4_GateWait`: 30 frames after its flag (and on, should it be cleared).
    fn gate_wait(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag) || self.gate_timer != 0 {
            self.gate_timer += 1;
            if self.gate_timer > 30 {
                audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_OPEN);
                self.action = Action::GateOpen;
                let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
                play.onepoint_cutscene_init(ONEPOINT_GATE, 20, me, CAM_ID_MAIN);
            }
        }
    }
}

impl ActorImpl for BgMoriHashira4 {
    actor_base!();

    /// `BgMoriHashira4_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForMoriTex => {
                if self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                    self.gate_timer = 0;
                    self.action = if self.ty() == 0 { Action::PillarsRotate } else { Action::GateWait };
                    self.drawn = true;
                }
            }
            // BgMoriHashira4_PillarsRotate.
            Action::PillarsRotate => {
                self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(0x96);
                self.actor.shape_rot.y = self.actor.world_rot.y;
                audio_play_actor_sfx2(play, NA_SE_EV_ROLL_STAND_2 - SFX_FLAG);
            }
            Action::GateWait => self.gate_wait(play),
            // BgMoriHashira4_GateOpen.
            Action::GateOpen => {
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y + 120.0, 10.0) {
                    self.actor.kill();
                }
            }
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriHashira4_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriHashira4_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn
            && let Some(bake) = BAKES.get(self.ty() as usize)
        {
            bg_mori::draw_opa(out, bake, rs);
        }
    }
}
