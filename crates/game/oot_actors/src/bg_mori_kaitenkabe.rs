//! `Bg_Mori_Kaitenkabe` (`ovl_Bg_Mori_Kaitenkabe/z_bg_mori_kaitenkabe.c`): the Forest Temple's
//! basement's turning walls round its middle, a DynaPoly actor of `object_mori_objects`
//! (`gMoriKaitenkabeCol`, `gMoriKaitenkabeDL`, its textures `object_mori_tex`'s) that Link pushes.
//!
//! Pushed (not pulled) for 29 frames running, it takes Link into a cutscene mode
//! (`PLAYER_CSACTION_8`), holds him where he stands and turns an eighth of a turn, the way his push
//! acts about its middle: 0.02 of a degree a frame faster up to 0.6, with `NA_SE_EV_WALL_SLIDE`, then
//! `NA_SE_EV_STONEDOOR_STOP` and Link is let go (`PLAYER_CSACTION_7`).
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple's basement, room 17: 0xFFFF at (119, -779, -1566), turned round.
//!
//! Params: none read.
//! Flags: none.

use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_KAITENKABE` (`actor_table.h`: 0x0088).
pub const ACTOR_BG_MORI_KAITENKABE: i16 = 0x0088;
pub const COLLISION: &str = "gMoriKaitenkabeCol";
pub const DL: &str = "gMoriKaitenkabeDL";
const BAKE: &str = "Bg_Mori_Kaitenkabe/walls";
/// `NA_SE_EV_WALL_SLIDE`, `NA_SE_EV_STONEDOOR_STOP` (`environmentbank_table.h`: 0x2883, 0x2893).
pub const NA_SE_EV_WALL_SLIDE: u16 = 0x2883;
pub const NA_SE_EV_STONEDOOR_STOP: u16 = 0x2893;
/// `PLAYER_CSACTION_8`, `PLAYER_CSACTION_7` (`player.h`): Link held, and let go.
const PLAYER_CSACTION_8: u8 = 8;
const PLAYER_CSACTION_7: u8 = 7;

/// `Bg_Mori_Kaitenkabe_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_MORI_KAITENKABE, name: "Bg_Mori_Kaitenkabe", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// The whole params: nothing reads them (-1 as placed).
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Bg_Mori_Kaitenkabe's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    Wait,
    Rotate,
}

pub struct BgMoriKaitenkabe {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i32,
    pub rot_direction: f32,
    pub rot_speed: f32,
    pub rot_ydeg: f32,
    pub locked_player_pos: Vec3,
    pub mori_tex_object_slot: Option<usize>,
    pub drawn: bool,
}

/// `BgMoriKaitenkabe`'s mesh.
pub fn bakes() -> Vec<MeshBake> {
    vec![bg_mori::bake(BAKE, OBJECT, &[DL], vec![])]
}

impl BgMoriKaitenkabe {
    /// `BgMoriKaitenkabe_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        actor.scale = Vec3::ONE;
        let bg = bg_mori::set_bg_actor(play, &actor, OBJECT, COLLISION, 0);
        let mori_tex_object_slot = bg_mori::mori_tex_slot(play);
        if mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Kaitenkabe: [Rotating wall] Bank danger!");
            actor.kill();
        }
        Box::new(BgMoriKaitenkabe {
            actor,
            bg,
            action: Action::WaitForMoriTex,
            timer: 0,
            rot_direction: 0.0,
            rot_speed: 0.0,
            rot_ydeg: 0.0,
            locked_player_pos: Vec3::ZERO,
            mori_tex_object_slot,
            drawn: false,
        })
    }

    /// `BgMoriKaitenkabe_SetupWait`.
    fn setup_wait(&mut self) {
        self.action = Action::Wait;
        self.timer = 0;
    }

    /// The push taken (`dyna.unk_150` 0, Player's `PLAYER_STATE2_4` cleared).
    fn take_push(&self, play: &mut PlayState) {
        if play.col.dyna.unk_150(self.bg).abs() > 0.001 {
            play.col.dyna.set_unk_150(self.bg, 0.0);
            crate::obj_oshihiki::clear_player_state2_4(play);
        }
    }

    /// `BgMoriKaitenkabe_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        if play.col.dyna.unk_150(self.bg) > 0.001 {
            self.timer += 1;
            if self.timer > 28 && !play.player_in_cs_mode() {
                // BgMoriKaitenkabe_SetupRotate.
                self.action = Action::Rotate;
                self.rot_speed = 0.0;
                self.rot_ydeg = 0.0;
                play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_8);
                self.locked_player_pos = bg_mori::player_pos(play);
                let unk_158 = play.col.dyna.unk_158(self.bg);
                let push = Vec3::new(sin_s(unk_158), 0.0, cos_s(unk_158));
                let mut lever_arm = self.actor.world_pos - self.locked_player_pos;
                lever_arm.y = 0.0;
                // BgMoriKaitenkabe_CrossProduct(&torque, &push, &leverArm).
                let torque_y = (push.z * lever_arm.x) - (push.x * lever_arm.z);
                self.rot_direction = if torque_y > 0.0 { 1.0 } else { -1.0 };
            }
        } else {
            self.timer = 0;
        }
        self.take_push(play);
    }

    /// `BgMoriKaitenkabe_Rotate`.
    fn rotate(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.rot_speed, 0.6, 0.02);
        if step_to_f(&mut self.rot_ydeg, self.rot_direction * 45.0, self.rot_speed) {
            self.setup_wait();
            play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
            let step = if self.rot_direction > 0.0 { 0x2000 } else { -0x2000 };
            self.actor.home_rot.y = self.actor.home_rot.y.wrapping_add(step);
            self.actor.shape_rot.y = self.actor.home_rot.y;
            play.audio.play_sfx_centered2(NA_SE_EV_STONEDOOR_STOP);
        } else {
            // DEG_TO_BINANG(this->rotYdeg).
            let rot_y = (self.rot_ydeg * (0x8000 as f32 / 180.0)) as i32 as i16;
            self.actor.shape_rot.y = self.actor.home_rot.y.wrapping_add(rot_y);
            play.audio.play_sfx_centered2(NA_SE_EV_WALL_SLIDE - SFX_FLAG);
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.take_push(play);
        if let Some(a) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            a.world_pos = self.locked_player_pos;
        }
    }
}

impl ActorImpl for BgMoriKaitenkabe {
    actor_base!();

    /// `BgMoriKaitenkabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForMoriTex => {
                if self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                    self.setup_wait();
                    self.drawn = true;
                }
            }
            Action::Wait => self.wait(play),
            Action::Rotate => self.rotate(play),
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriKaitenkabe_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriKaitenkabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            bg_mori::draw_opa(out, BAKE, rs);
        }
    }
}
