//! `Bg_Mori_Elevator` (`ovl_Bg_Mori_Elevator/z_bg_mori_elevator.c`): the Forest Temple's lift between
//! the lobby (room 2) and the basement (room 17), a DynaPoly actor of `object_mori_objects`
//! (`gMoriElevatorCol`, `DYNA_TRANSFORM_POS`: it carries Link; `gMoriElevatorDL`, its textures
//! `object_mori_tex`'s).
//!
//! Both rooms place it; the first to load is the one there is (`sIsSpawned`), in no room (`room` -1),
//! so it goes on living as Link rides from one room into the other. It waits at a floor
//! (`BgMoriElevator_SetPosition`): Link stepping on (on it now, not the frame before, less than 80
//! above it) sends it to the basement's -779 from room 2, to the lobby's 233 from room 17; left at
//! the other floor it comes to the room Link is in (past -275 between them). It speeds up to 12 a
//! frame and slows into place (`func_808A1800`), whirring by its speed.
//!
//! **Its switch flag** is the Poe sisters' (`En_Po_Sisters`' and `Bg_Po_Syokudai`'s 0x1B): set in the
//! lobby (the sisters steal the flames), it sinks to 73, into the floor; cleared (the four torches
//! lit again), it rises to 233 with one-points 3230 (70 frames) and 1020. Loaded with the flag set
//! it's in the floor already.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple: room 2's 0x001B at (119, 233, -1566), room 17's 0x001B at
//! (119, -779, -1566).
//!
//! Params: `switchFlag` bits 0 to 5 (set: sunk into the lobby's floor; cleared: it rises).
//! Flags: reads switch flag `switchFlag`.

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_INTERACT_PLAYER_ON_TOP, DYNA_TRANSFORM_POS};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::{SFX_FLAG, SfxPos};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_ELEVATOR` (`actor_table.h`: 0x0087).
pub const ACTOR_BG_MORI_ELEVATOR: i16 = 0x0087;
pub const COLLISION: &str = "gMoriElevatorCol";
pub const DL: &str = "gMoriElevatorDL";
const BAKE: &str = "Bg_Mori_Elevator/lift";

/// `NA_SE_EV_ELEVATOR_MOVE2`, `NA_SE_EV_ELEVATOR_STOP` (`environmentbank_table.h`: 0x2879, 0x287A).
pub const NA_SE_EV_ELEVATOR_MOVE2: u16 = 0x2879;
pub const NA_SE_EV_ELEVATOR_STOP: u16 = 0x287A;

/// Its places: the lobby's floor, sunk into it, the basement's; and the height between that tells
/// which floor it's at.
pub const LOBBY_Y: f32 = 233.0;
pub const SUNK_Y: f32 = 73.0;
pub const BASEMENT_Y: f32 = -779.0;
pub const MIDDLE_Y: f32 = -275.0;
/// The lobby and the basement (`roomCtx.curRoom.num`).
pub const ROOM_LOBBY: i8 = 2;
pub const ROOM_BASEMENT: i8 = 17;
/// `OnePointCutscene_Init(play, 3230, 70, ..)`, `(play, 1020, 15, ..)`.
pub const ONEPOINT_RISE: i16 = 3230;
pub const ONEPOINT_RETURN: i16 = 1020;

/// `Bg_Mori_Elevator_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_ELEVATOR,
    name: "Bg_Mori_Elevator",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 6)`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: sunk into room 2's floor (the Poe sisters'); cleared: it rises");

/// Bg_Mori_Elevator's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("set in room 2: it sinks; cleared: it rises, one-point 3230")],
    todo: false,
    objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")],
    texts: &[],
};

/// The overlay's static: `sIsSpawned`.
#[derive(Debug, Default)]
pub struct Statics {
    pub is_spawned: bool,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitAfterInit,
    SetPosition,
    MoveIntoGround,
    MoveAboveGround,
    /// `func_808A2008`: to `targetY`.
    Move,
}

pub struct BgMoriElevator {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub target_y: f32,
    /// The switch flag last frame.
    pub unk_16c: bool,
    /// `dyna.interactFlags & DYNA_INTERACT_PLAYER_ON_TOP` last frame.
    pub unk_170: bool,
    /// `sIsSpawned` as it was made: this one is a second, killed.
    pub unk_172: bool,
    pub mori_tex_object_slot: Option<usize>,
    pub drawn: bool,
}

/// `BgMoriElevator`'s mesh.
pub fn bakes() -> Vec<MeshBake> {
    vec![bg_mori::bake(BAKE, OBJECT, &[DL], vec![])]
}

/// `func_808A1800`: a step of `*value` to `target`, `scale` of the way, at least `min_step` and at
/// most `max_step`, not past it. Returns the step (0 at the target).
pub fn func_808a1800(value: &mut f32, target: f32, scale: f32, max_step: f32, min_step: f32) -> f32 {
    let mut var = (target - *value) * scale;
    if *value < target {
        if max_step < var {
            var = max_step;
        } else if var < min_step {
            var = min_step;
        }
        *value += var;
        if target < *value {
            *value = target;
        }
    } else if target < *value {
        if var < -max_step {
            var = -max_step;
        } else if -min_step < var {
            var = -min_step;
        }
        *value += var;
        if *value < target {
            *value = target;
        }
    } else {
        var = 0.0;
    }
    var
}

impl BgMoriElevator {
    /// `BgMoriElevator_Init`: a second one is killed; the first in no room, waiting for its textures.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let is_spawned = play.overlay_static::<Statics>(ACTOR_BG_MORI_ELEVATOR).is_spawned;
        let slot = bg_mori::mori_tex_slot(play);
        if slot.is_none() || is_spawned {
            if slot.is_none() {
                log::error!("Bg_Mori_Elevator: Error : Forest Temple obj elevator bank danger!");
            }
            actor.kill();
            // Destroyed, the C's would clear sIsSpawned after a missing object (unk_172 0) with no
            // other lift about: it's clear then already.
            return Box::new(BgMoriElevator { actor, bg: BG_ACTOR_MAX, action: Action::WaitAfterInit, target_y: 0.0, unk_16c: false, unk_170: false, unk_172: is_spawned, mori_tex_object_slot: slot, drawn: false });
        }
        play.overlay_static::<Statics>(ACTOR_BG_MORI_ELEVATOR).is_spawned = true;
        actor.room = -1;
        // sInitChain.
        actor.culling_volume_distance = 2000.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 3000.0;
        actor.scale = Vec3::ONE;
        let bg = bg_mori::set_bg_actor(play, &actor, OBJECT, COLLISION, DYNA_TRANSFORM_POS);
        Box::new(BgMoriElevator { actor, bg, action: Action::WaitAfterInit, target_y: 0.0, unk_16c: false, unk_170: false, unk_172: false, mori_tex_object_slot: slot, drawn: false })
    }

    /// `PARAMS_GET_U(this->dyna.actor.params, 0, 6)`.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `func_808A18FC`: the whirr, louder with the step.
    fn func_808a18fc(&self, play: &mut PlayState, dist_to: f32) {
        let temp = dist_to.abs() * 0.09;
        if let Some(h) = play.cur_actor {
            play.audio.func_800f436c(SfxPos::Actor(h), NA_SE_EV_ELEVATOR_MOVE2 - SFX_FLAG, temp.clamp(0.0, 1.0));
        }
    }

    /// `BgMoriElevator_IsPlayerRiding`: Link just stepped on.
    fn is_player_riding(&self, play: &PlayState) -> bool {
        play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ON_TOP) && !self.unk_170 && bg_mori::player_pos(play).y - self.actor.world_pos.y < 80.0
    }

    /// `BgMoriElevator_WaitAfterInit`: with the flag set in room 2, sunk; in another room with the
    /// flag set it goes on waiting (the C's "room setting is dangerous").
    fn wait_after_init(&mut self, play: &mut PlayState) {
        if !self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            return;
        }
        if play.flags.get_switch(self.switch_flag()) {
            if play.room_ctx.cur.num == ROOM_LOBBY {
                self.actor.world_pos.y = SUNK_Y;
                self.action = Action::SetPosition;
            } else {
                log::warn!("Bg_Mori_Elevator: Error : Forest Temple obj elevator room setting is dangerous");
            }
        } else {
            self.action = Action::SetPosition;
        }
        self.drawn = true;
    }

    /// `BgMoriElevator_MoveIntoGround`, `BgMoriElevator_MoveAboveGround` (to 73, to 233) and
    /// `func_808A2008` (to `targetY`): the speed up to `max_speed`, a step, the stop's sound there.
    fn step(&mut self, play: &mut PlayState, target: f32, (max_speed, speed_scale): (f32, f32), (scale, min_step): (f32, f32)) {
        func_808a1800(&mut self.actor.velocity.y, max_speed, speed_scale, 1.0, 0.0);
        let dist_to_target = func_808a1800(&mut self.actor.world_pos.y, target, scale, self.actor.velocity.y, min_step);
        if dist_to_target.abs() < 0.001 {
            self.action = Action::SetPosition;
            audio_play_actor_sfx2(play, NA_SE_EV_ELEVATOR_STOP);
        } else {
            self.func_808a18fc(play, dist_to_target);
        }
    }

    /// `BgMoriElevator_SetPosition`.
    fn set_position(&mut self, play: &mut PlayState) {
        let room = play.room_ctx.cur.num;
        let y = self.actor.world_pos.y;
        let switch = play.flags.get_switch(self.switch_flag());
        if self.is_player_riding(play) {
            match room {
                ROOM_LOBBY => self.stop_movement(BASEMENT_Y),
                ROOM_BASEMENT => self.stop_movement(LOBBY_Y),
                _ => log::warn!("Bg_Mori_Elevator: Error : Forest Temple obj elevator room setting is dangerous"),
            }
        } else if room == ROOM_LOBBY && y < MIDDLE_Y {
            self.stop_movement(LOBBY_Y);
        } else if room == ROOM_BASEMENT && MIDDLE_Y < y {
            self.stop_movement(BASEMENT_Y);
        } else if room == ROOM_LOBBY && switch && !self.unk_16c {
            self.target_y = SUNK_Y;
            self.action = Action::MoveIntoGround;
        } else if room == ROOM_LOBBY && !switch && self.unk_16c {
            self.target_y = LOBBY_Y;
            self.func_808a1cf4(play);
        }
    }

    /// `func_808A1CF4`: rising, with the cameras.
    fn func_808a1cf4(&mut self, play: &mut PlayState) {
        self.action = Action::MoveAboveGround;
        for (cs_id, timer) in [(ONEPOINT_RISE, 70), (ONEPOINT_RETURN, 15)] {
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(cs_id, timer, me, CAM_ID_MAIN);
        }
    }

    /// `BgMoriElevator_StopMovement` (it starts it), to `target_y`.
    fn stop_movement(&mut self, target_y: f32) {
        self.target_y = target_y;
        self.action = Action::Move;
        self.actor.velocity.y = 0.0;
    }
}

impl ActorImpl for BgMoriElevator {
    actor_base!();

    /// `BgMoriElevator_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitAfterInit => self.wait_after_init(play),
            Action::SetPosition => self.set_position(play),
            Action::MoveIntoGround => self.step(play, SUNK_Y, (2.0, 0.05), (0.08, 1.5)),
            Action::MoveAboveGround => self.step(play, LOBBY_Y, (2.0, 0.05), (0.08, 1.5)),
            Action::Move => self.step(play, self.target_y, (12.0, 0.1), (0.1, 0.3)),
        }
        self.unk_170 = play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ON_TOP);
        self.unk_16c = play.flags.get_switch(self.switch_flag());
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriElevator_Destroy`: the first one's collision, and the way clear for another.
    fn destroy(&mut self, play: &mut PlayState) {
        if !self.unk_172 {
            play.col.dyna.delete_bg_actor(self.bg);
            play.overlay_static::<Statics>(ACTOR_BG_MORI_ELEVATOR).is_spawned = false;
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriElevator_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            bg_mori::draw_opa(out, BAKE, rs);
        }
    }
}
