//! `Bg_Ice_Objects` (`ovl_Bg_Ice_Objects/z_bg_ice_objects.c`): the Ice Cavern's block of ice that
//! slides once pushed until a wall stops it: a DynaPoly actor of `object_ice_objects`
//! (`object_ice_objects_Col_0003F0`, `object_ice_objects_DL_000190`).
//!
//! Its stops are the cavern's room 5's own, from tables (seven x, seven z). Up to 10 a frame, Link
//! held (`PLAYER_CSACTION_8`), snow flying off it past 6 (`NA_SE_PL_SLIP_ICE_LEVEL`),
//! `NA_SE_EV_BLOCK_BOUND` as it stops; over one of the four pits it falls, and comes up at its
//! home; at (-1387, -260), against the ledge to the silver rupee, it stays for good.
//!
//! The whole overlay is ported.
//!
//! The original's: the Ice Cavern's room 5: 0x0000 at (-1060, 0, -900).
//!
//! Params: none (its own memory: whether Link is held).
//! Flags: none.

use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{dyna_base, release_player};
use crate::bg_ice::{self, GRAY, NA_SE_EV_BLOCK_BOUND, NA_SE_PL_SLIP_ICE_LEVEL, OBJECT, WHITE};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_ICE_OBJECTS` (`actor_table.h`: 0x00D6).
pub const ACTOR_BG_ICE_OBJECTS: i16 = 0x00D6;
/// `PLAYER_CSACTION_7`, `PLAYER_CSACTION_8` (`player.h`): let go, held.
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;

/// `Bg_Ice_Objects_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_ICE_OBJECTS, name: "Bg_Ice_Objects", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "cleared at init");

/// Bg_Ice_Objects's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sXStarts`, `sZStarts`: where it may stand; `sZStops`, `sXStops`: where it stops from each,
/// pushed one way and the other.
pub const X_STARTS: [i16; 7] = [-1060, -1200, -1240, -1387, -1580, -1680, -1780];
pub const Z_STARTS: [i16; 7] = [-580, -660, -780, -820, -860, -900, -1087];
pub const Z_STOPS: [[i16; 2]; 7] = [[-580, -1087], [-780, -1260], [-340, -820], [-260, -1260], [-340, -860], [-660, -1260], [-340, -740]];
pub const X_STOPS: [[i16; 2]; 7] = [[-860, -1580], [-1240, -1780], [-860, -1680], [-860, -1680], [-1387, -1680], [-860, -1200], [-860, -1800]];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Slide,
    Reset,
    Stuck,
}

pub struct BgIceObjects {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params != 0`: Link is held.
    pub holds_link: bool,
    pub target_pos: Vec3,
}

impl BgIceObjects {
    /// `BgIceObjects_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let target_pos = actor.home_pos;
        let bg = set_bg_actor(play, &actor, OBJECT, "object_ice_objects_Col_0003F0", 0);
        Box::new(BgIceObjects { actor, bg, action: Action::Idle, holds_link: false, target_pos })
    }

    /// `BgIceObjects_SetNextTarget`: the stop along `yaw` from where it stands; from nowhere in the
    /// tables, the room's far wall.
    fn set_next_target(&mut self, yaw: i16) {
        let p = self.actor.world_pos;
        if yaw == 0 || yaw == i16::MIN {
            let ways = if yaw == 0 { 0 } else { 1 };
            let x = p.x as i16;
            self.target_pos.z = X_STARTS.iter().position(|&s| s == x).map_or([-340, -1260][ways], |i| Z_STOPS[i][ways]) as f32;
        } else {
            let ways = if yaw == 0x4000 { 0 } else { 1 };
            let z = p.z as i16;
            self.target_pos.x = Z_STARTS.iter().position(|&s| s == z).map_or([-860, -1780][ways], |i| X_STOPS[i][ways]) as f32;
        }
    }

    /// `BgIceObjects_CheckPits`.
    fn check_pits(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        let p = a.world_pos;
        if a.velocity.y > 0.0 || (p.x <= -1660.0 && p.z <= -1060.0) || (p.x <= -1580.0 && p.z >= -420.0) || (p.x >= -980.0 && p.z <= -1180.0) || (p.x >= -860.0 && p.z >= -700.0) {
            a.velocity.y += 1.0;
            if step_to_f(&mut a.world_pos.y, -300.0, a.velocity.y) {
                a.velocity.y = 0.0;
                a.world_pos = a.home_pos - Vec3::Y * 60.0;
                if self.holds_link {
                    play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
                }
                self.action = Action::Reset;
            }
        }
    }

    /// `if (dyna.unk_150 != 0.0f)`: Link let go of the push; the push.
    fn take_push(&mut self, play: &mut PlayState) -> f32 {
        let push = play.col.dyna.unk_150(self.bg);
        if push != 0.0 {
            release_player(play);
            play.col.dyna.set_unk_150(self.bg, 0.0);
        }
        push
    }

    /// `BgIceObjects_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.take_push(play) > 0.0 && !play.player_in_cs_mode() {
            self.set_next_target(play.col.dyna.unk_158(self.bg));
            // Actor_WorldDistXZToPoint.
            let d = self.target_pos - self.actor.world_pos;
            if (d.x * d.x + d.z * d.z).sqrt() > 1.0 {
                self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_8);
                self.holds_link = true;
                self.action = Action::Slide;
            }
        }
        if self.actor.velocity.y > 0.0 {
            self.check_pits(play);
        }
    }

    /// `BgIceObjects_Slide`.
    fn slide(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.speed_xz, 10.0, 0.5);
        let speed = self.actor.speed_xz;
        let at_x = step_to_f(&mut self.actor.world_pos.x, self.target_pos.x, speed);
        let at_z = step_to_f(&mut self.actor.world_pos.z, self.target_pos.z, speed);
        if at_x & at_z {
            self.actor.speed_xz = 0.0;
            let p = self.actor.world_pos;
            self.target_pos.x = p.x;
            self.target_pos.z = p.z;
            if self.actor.velocity.y <= 0.0 {
                self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            }
            self.holds_link = false;
            play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            self.action = if (p.x + 1387.0).abs() < 1.0 && (p.z + 260.0).abs() < 1.0 { Action::Stuck } else { Action::Idle };
        } else if speed > 6.0 && self.actor.world_pos.y >= 0.0 {
            let yaw = play.col.dyna.unk_158(self.bg);
            let (sin, cos) = (sin_s(yaw), cos_s(yaw));
            let p = self.actor.world_pos;
            let spread = play.rand.centered_float(120.0);
            let vx = -(1.5 + play.rand.zero_one()) * sin;
            let vy = play.rand.zero_one() + 1.0;
            let vz = -(1.5 + play.rand.zero_one()) * cos;
            let velocity = Vec3::new(vx, vy, vz);
            let life = play.rand.s16_offset(40, 15);
            let pos = Vec3::new(p.x - (60.0 * sin) - (cos * spread), p.y, p.z - (60.0 * cos) + (sin * spread));
            play.with_ss(|ss| ss.func_8002829c(pos, velocity, Vec3::ZERO, WHITE, GRAY, 250, life));
            let spread = play.rand.centered_float(120.0);
            let life = play.rand.s16_offset(40, 15);
            let pos = Vec3::new(p.x - (60.0 * sin) + (cos * spread), p.y, p.z - (60.0 * cos) - (sin * spread));
            play.with_ss(|ss| ss.func_8002829c(pos, velocity, Vec3::ZERO, WHITE, GRAY, 250, life));
            self.actor.play_sfx_flagged(NA_SE_PL_SLIP_ICE_LEVEL - SFX_FLAG);
        }
        self.check_pits(play);
    }

    /// `BgIceObjects_Reset`: up out of the floor at its home.
    fn reset(&mut self, play: &mut PlayState) {
        self.take_push(play);
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 1.0) {
            self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            self.target_pos = self.actor.home_pos;
            self.action = Action::Idle;
            self.actor.speed_xz = 0.0;
        }
    }
}

impl ActorImpl for BgIceObjects {
    actor_base!();
    dyna_base!();

    /// `BgIceObjects_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            Action::Slide => self.slide(play),
            Action::Reset => self.reset(play),
            // BgIceObjects_Stuck.
            Action::Stuck => {
                self.take_push(play);
            }
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgIceObjects_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_ice::draw_opa(out, "object_ice_objects_DL_000190", rs);
    }
}
