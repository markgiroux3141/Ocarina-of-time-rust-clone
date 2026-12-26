//! `Bg_Mori_Rakkatenjo` (`ovl_Bg_Mori_Rakkatenjo/z_bg_mori_rakkatenjo.c`): the Forest Temple's falling
//! checkerboard ceiling, a DynaPoly actor of `object_mori_objects` (`gMoriRakkatenjoCol`,
//! `DYNA_TRANSFORM_POS`; `gMoriRakkatenjoDL`, its textures `object_mori_tex`'s) that crushes Link
//! unless he stands under one of its holes.
//!
//! At 683 it waits: the first time 21 frames after Link comes near the room's floor (z -3360 to
//! -1840, x 1791 to 2191), later 100 after he's under it (z from -3300); once the last 20 have begun
//! it falls whatever he does, with `NA_SE_EV_BLOCKSINK`. It falls (gravity -1, at most 11) to 403,
//! bounces four times (4, 1.5, 0.4, 0.1), each with a quake, lies 20 frames and rises again. While
//! Link is under it the camera is `CAM_SET_FOREST_BIRDS_EYE`.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple's room 15: 0xFFFF at (1991, 683, -2520), turned round.
//!
//! Params: none read.
//! Flags: none.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::smooth_step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_RAKKATENJO` (`actor_table.h`: 0x0089).
pub const ACTOR_BG_MORI_RAKKATENJO: i16 = 0x0089;
pub const COLLISION: &str = "gMoriRakkatenjoCol";
pub const DL: &str = "gMoriRakkatenjoDL";
const BAKE: &str = "Bg_Mori_Rakkatenjo/ceiling";
/// `NA_SE_EV_BLOCKSINK`, `NA_SE_EV_STONE_BOUND` (`environmentbank_table.h`: 0x285C, 0x281D).
pub const NA_SE_EV_BLOCKSINK: u16 = 0x285C;
pub const NA_SE_EV_STONE_BOUND: u16 = 0x281D;
/// `CAM_SET_NONE`, `CAM_SET_DUNGEON1`, `CAM_SET_FOREST_BIRDS_EYE` (`camera.h`).
const CAM_SET_NONE: i16 = 0x00;
const CAM_SET_DUNGEON1: i16 = 0x04;
pub const CAM_SET_FOREST_BIRDS_EYE: i16 = 0x27;
/// Up, and down.
pub const UP_Y: f32 = 683.0;
pub const DOWN_Y: f32 = 403.0;
/// `BgMoriRakkatenjo_Fall`'s `bounceVel`.
pub const BOUNCE_VEL: [f32; 4] = [4.0, 1.5, 0.4, 0.1];

/// `Bg_Mori_Rakkatenjo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_RAKKATENJO,
    name: "Bg_Mori_Rakkatenjo",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params: nothing reads them (-1 as placed).
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Bg_Mori_Rakkatenjo's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    Wait,
    Fall,
    Rest,
    Rise,
}

pub struct BgMoriRakkatenjo {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i32,
    pub bounce_count: usize,
    pub fall_count: i32,
    pub mori_tex_object_slot: Option<usize>,
    /// `sCamSetting`, the overlay's static, which its init clears: the setting it changed from.
    pub cam_setting: i16,
    pub drawn: bool,
}

/// `BgMoriRakkatenjo`'s mesh.
pub fn bakes() -> Vec<MeshBake> {
    vec![bg_mori::bake(BAKE, OBJECT, &[DL], vec![])]
}

/// `BgMoriRakkatenjo_IsLinkUnder`, `BgMoriRakkatenjo_IsLinkClose` (`min_z` -3300, -3360).
fn is_link_in(play: &PlayState, min_z: f32) -> bool {
    let pos = bg_mori::player_pos(play);
    min_z < pos.z && pos.z < -1840.0 && 1791.0 < pos.x && pos.x < 2191.0
}

impl BgMoriRakkatenjo {
    /// `BgMoriRakkatenjo_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mori_tex_object_slot = bg_mori::mori_tex_slot(play);
        // sInitChain.
        actor.gravity = -1.0;
        actor.min_velocity_y = -11.0;
        actor.scale = Vec3::ONE;
        let bg = if mori_tex_object_slot.is_some() {
            bg_mori::set_bg_actor(play, &actor, OBJECT, COLLISION, DYNA_TRANSFORM_POS)
        } else {
            log::error!("Bg_Mori_Rakkatenjo: Error : Forest Temple obj Falling Ceiling Bank danger!");
            actor.kill();
            eng_collision::dyna::BG_ACTOR_MAX
        };
        Box::new(BgMoriRakkatenjo { actor, bg, action: Action::WaitForMoriTex, timer: 0, bounce_count: 0, fall_count: 0, mori_tex_object_slot, cam_setting: CAM_SET_NONE, drawn: false })
    }

    /// `BgMoriRakkatenjo_SetupWait`.
    fn setup_wait(&mut self) {
        self.timer = if self.fall_count > 0 { 100 } else { 21 };
        self.actor.world_pos.y = UP_Y;
        self.action = Action::Wait;
    }

    /// `BgMoriRakkatenjo_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        let (min_z, timer) = if self.fall_count == 0 { (-3360.0, 21) } else { (-3300.0, 100) };
        if is_link_in(play, min_z) || self.timer < 20 {
            if self.timer <= 0 {
                // BgMoriRakkatenjo_SetupFall.
                self.action = Action::Fall;
                self.bounce_count = 0;
                self.actor.velocity.y = 0.0;
            }
        } else {
            self.timer = timer;
        }
        if self.timer < 20 {
            play.audio.play_sfx_centered2(NA_SE_EV_BLOCKSINK - SFX_FLAG);
        }
    }

    /// `BgMoriRakkatenjo_Fall`.
    fn fall(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        if self.actor.velocity.y < 0.0 && self.actor.world_pos.y <= DOWN_Y {
            let Some(&bounce_vel) = BOUNCE_VEL.get(self.bounce_count) else {
                // BgMoriRakkatenjo_SetupRest.
                self.action = Action::Rest;
                self.actor.world_pos.y = DOWN_Y;
                self.timer = 20;
                return;
            };
            if self.bounce_count == 0 {
                self.fall_count += 1;
                play.audio.play_sfx_centered2(NA_SE_EV_STONE_BOUND);
                play.rumble.request(self.actor.y_dist_to_player * self.actor.y_dist_to_player, 255, 20, 150);
            }
            self.actor.world_pos.y = DOWN_Y - (self.actor.world_pos.y - DOWN_Y) * bounce_vel / self.actor.velocity.y.abs();
            self.actor.velocity.y = bounce_vel;
            self.bounce_count += 1;

            let quake_index = play.quake_request(play.active_cam_id, QUAKE_TYPE_3);
            // Quake_SetSpeed's s16: 50000 is -15536.
            play.quake_set_speed(quake_index, 50000u16 as i16);
            play.quake_set_perturbations(quake_index, 5, 0, 0, 0);
            play.quake_set_duration(quake_index, 5);
        }
    }
}

impl ActorImpl for BgMoriRakkatenjo {
    actor_base!();

    /// `BgMoriRakkatenjo_Update`: the action; the camera from above while Link's under it.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        }
        match self.action {
            Action::WaitForMoriTex => {
                if self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                    self.setup_wait();
                    self.drawn = true;
                }
            }
            Action::Wait => self.wait(play),
            Action::Fall => self.fall(play),
            // BgMoriRakkatenjo_Rest, BgMoriRakkatenjo_SetupRise.
            Action::Rest => {
                if self.timer <= 0 {
                    self.action = Action::Rise;
                    self.actor.velocity.y = -0.1;
                }
            }
            // BgMoriRakkatenjo_Rise.
            Action::Rise => {
                smooth_step_to_f(&mut self.actor.velocity.y, 5.0, 0.06, 0.1, 0.0);
                self.actor.world_pos.y += self.actor.velocity.y;
                if self.actor.world_pos.y >= UP_Y {
                    self.setup_wait();
                }
            }
        }
        if is_link_in(play, -3300.0) {
            if self.cam_setting == CAM_SET_NONE {
                self.cam_setting = play.game_camera.setting;
                // (Camera_SetCameraData(.., CAM_DATA_SET_0, this, ..): data0, which nothing reads.)
                play.camera_change_setting(CAM_ID_MAIN, CAM_SET_FOREST_BIRDS_EYE);
            }
        } else if self.cam_setting != CAM_SET_NONE {
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DUNGEON1);
            self.cam_setting = CAM_SET_NONE;
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriRakkatenjo_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriRakkatenjo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            bg_mori::draw_opa(out, BAKE, rs);
        }
    }
}
