//! `Bg_Hidan_Hamstep` (`ovl_Bg_Hidan_Hamstep/z_bg_hidan_hamstep.c`): the Fire Temple's staircase the
//! hammer drives down: a platform (step 0) and the five steps it spawns, each the child of the one
//! before: DynaPoly actors of `object_hidan_objects` (`gFireTempleStoneStep1Col`/`DL`,
//! `gFireTempleStoneStep2Col`/`DL`).
//!
//! The steps start 100 under the platform, 160 apart behind it. The hammer on the platform (two
//! triangles, 0x40000040) sets its switch flag, starts one-point cutscene 3310 and drops it: it
//! bounces to 20 under its home and stops at the seventh bounce, a quake and dust under every step at
//! the first. The steps go down with it (step 1 stuck 100 under it); once the one before is on its way
//! or down, each falls on alone to 120, 220, 320 and 420 under its own home, bouncing with a quake, a
//! block's sound and dust; the last one rings `NA_SE_SY_CORRECT_CHIME`. With the flag set at init the
//! stairs are down.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`). @bug (game): steps 2 to 5 never
//! reach the action that does nothing (`func_80888A58` ends in itself): they go on falling and being
//! put back.
//!
//! The original's: the Fire Temple's room 14 at (-1884, 4200, -892).
//!
//! Params: `step` bits 0 to 7 (0 the platform; 1 to 5 its steps, which it spawns); `switchFlag` bits 8
//! to 15.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::{UPDATE_SCALE, cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;

use crate::bg_hidan::{self, NA_SE_EV_BLOCK_BOUND, OBJECT, dyna_base, target_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HIDAN_HAMSTEP` (`actor_table.h`: 0x0071).
pub const ACTOR_BG_HIDAN_HAMSTEP: i16 = 0x0071;
/// `NA_SE_EV_HAMMER_SWITCH` (`environmentbank_table.h`: 0x283A).
pub const NA_SE_EV_HAMMER_SWITCH: u16 = 0x283A;
pub const ONEPOINT_STAIRS: i16 = 3310;

/// `Bg_Hidan_Hamstep_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_HAMSTEP, name: "Bg_Hidan_Hamstep", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const STEP: Field = Field::params("step", 0, 8, Kind::Named(&[(0, "the platform, with its five steps"), (1, "step 1"), (2, "step 2"), (3, "step 3"), (4, "step 4"), (5, "step 5")]), "0 in a scene: the platform spawns the rest");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set when it's driven down; set at init, the stairs are down");

/// Bg_Hidan_Hamstep's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[STEP, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as the platform's struck; set at init, the stairs are down")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sYPosOffsets`: where steps 1 to 5 stop, from their homes.
pub const S_Y_POS_OFFSETS: [f32; 5] = [-20.0, -120.0, -220.0, -320.0, -420.0];
/// `sEffectPositions`: the dust's points under a step (across, behind).
pub const S_EFFECT_POSITIONS: [[f32; 2]; 11] = [
    [-100.0, 40.0],
    [100.0, 40.0],
    [-100.0, 0.0],
    [100.0, 0.0],
    [-100.0, -40.0],
    [100.0, 40.0],
    [-100.0, -80.0],
    [-50.0, -80.0],
    [0.0, -80.0],
    [50.0, -80.0],
    [100.0, -80.0],
];

const fn element(vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    ColliderTrisElementInit { info: target_element(0x4000_0040, ACELEM_ON), vtx }
}
/// `sTrisElementsInit` (world units, from its home, not turned).
pub const TRIS_ELEMENTS: [ColliderTrisElementInit; 2] =
    [element([Vec3::new(-20.0, 3.0, -20.0), Vec3::new(-20.0, 3.0, 20.0), Vec3::new(20.0, 3.0, 20.0)]), element([Vec3::new(20.0, 3.0, 20.0), Vec3::new(20.0, 3.0, -20.0), Vec3::new(-20.0, 3.0, -20.0)])];
/// `sTrisInit`.
const TRIS_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_TRIS };

/// `action` (`sActionFuncs`' index).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// 0, `func_808887C4`: the platform, waiting for the hammer.
    Wait,
    /// 1, `func_80888860`: the platform, falling.
    PlatformFall,
    /// 2, `func_808889B8`: a step, following the one before.
    Follow,
    /// 3, `func_80888A58`: a step, falling.
    StepFall,
    /// 4, `BgHidanHamstep_DoNothing`.
    DoNothing,
}

pub struct BgHidanHamstep {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_244`: the bounces.
    pub unk_244: i32,
    pub collider: ColliderTris,
}

impl BgHidanHamstep {
    /// `PARAMS_GET_U(params, 0, 8)`.
    pub fn step(&self) -> usize {
        STEP.get(self.actor.params) as usize
    }

    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// Where it stops: 20 under its home, or its step's.
    fn down_y(&self) -> f32 {
        self.actor.home_pos.y + S_Y_POS_OFFSETS[self.step().saturating_sub(1).min(4)]
    }

    /// `BgHidanHamstep_SpawnChildren`: each step the child of the one before; false where one
    /// doesn't come.
    fn spawn_children(&mut self, play: &mut PlayState) -> bool {
        let home = self.actor.home_pos;
        let back = self.actor.shape_rot.y.wrapping_add(i16::MIN);
        let (s, c) = (sin_s(back), cos_s(back));
        let r = self.actor.world_rot;
        let mut parent: Option<ActorHandle> = None;
        for i in 0..5 {
            let d = (i as f32 * 160.0) + 60.0;
            let pos = Vec3::new((d * s) + home.x, home.y - 100.0, (d * c) + home.z);
            let params = SWITCH_FLAG.put(STEP.put(0, i + 1), self.switch_flag());
            let rot = [r.x, r.y, r.z];
            let h = match parent {
                None => play.actor_spawn_as_child(&mut self.actor, ACTOR_BG_HIDAN_HAMSTEP, pos, rot, params),
                // Actor_SpawnAsChild of the step before.
                Some(p) => play.actor_spawn(ACTOR_BG_HIDAN_HAMSTEP, pos, rot, params).inspect(|&h| {
                    let room = play.actors.actor(p).map(|a| a.room).unwrap_or(-1);
                    if let Some(a) = play.actors.actor_mut(p) {
                        a.child = Some(h);
                    }
                    if let Some(a) = play.actors.actor_mut(h) {
                        a.parent = Some(p);
                        if a.room >= 0 {
                            a.room = room;
                        }
                    }
                }),
            };
            match h {
                Ok(h) => parent = Some(h),
                Err(_) => return false,
            }
        }
        true
    }

    /// `BgHidanHamstep_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let mut this = BgHidanHamstep { actor, bg: 0, action: Action::Wait, unk_244: 0, collider: ColliderTris::default() };
        let step = this.step();
        if step == 0 {
            this.collider = ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS);
            for (i, e) in TRIS_ELEMENTS.iter().enumerate() {
                let v = e.vtx.map(|v| v + this.actor.home_pos);
                this.collider.set_vertices(i, v[0], v[1], v[2]);
            }
        }
        this.bg = set_bg_actor(play, &this.actor, OBJECT, if step == 0 { "gFireTempleStoneStep1Col" } else { "gFireTempleStoneStep2Col" }, DYNA_TRANSFORM_POS);
        if play.flags.get_switch(this.switch_flag()) {
            this.actor.world_pos.y = this.down_y();
            this.action = Action::DoNothing;
        } else {
            this.action = if step == 0 { Action::Wait } else { Action::Follow };
        }
        this.actor.gravity = -1.2;
        this.actor.min_velocity_y = -12.0;
        play.col.dyna.set_source(this.bg, source(&this.actor));
        if step == 0 && !this.spawn_children(play) {
            log::error!("[Hammer Step] I can't create a step!!");
            this.actor.kill();
            let mut child = this.actor.child;
            while let Some(a) = child.and_then(|h| play.actors.actor_mut(h)) {
                a.kill();
                child = a.child;
            }
        }
        Box::new(this)
    }

    /// `func_808884C8`: the dust under a step at `world_pos`.
    fn func_808884c8(play: &mut PlayState, world_pos: Vec3, shape_yaw: i16) {
        func_80033480(play, world_pos - Vec3::Y * 20.0, 0.0, 0, 600, 300, 0);
        let back = shape_yaw.wrapping_add(i16::MIN);
        let (s, c) = (sin_s(back), cos_s(back));
        for [a, b] in S_EFFECT_POSITIONS {
            let pos = Vec3::new((b * s) + (a * c) + world_pos.x, world_pos.y, ((b * c) - (a * s)) + world_pos.z);
            func_80033480(play, pos, 0.0, 0, 150, 150, 0);
        }
    }

    /// The steps under this one, nearest first (`child` after `child`).
    fn children(&self, play: &PlayState) -> Vec<ActorHandle> {
        let mut v = Vec::new();
        let mut next = self.actor.child;
        while let Some(h) = next {
            let Some(c) = play.actors.downcast::<BgHidanHamstep>(h) else { break };
            v.push(h);
            next = c.actor.child;
        }
        v
    }

    /// `func_80888638`: the dust under every step.
    fn func_80888638(&self, play: &mut PlayState) {
        for h in self.children(play) {
            let Some(c) = play.actors.downcast::<BgHidanHamstep>(h) else { continue };
            if c.step() != 0 {
                let (p, y) = (c.actor.world_pos, c.actor.shape_rot.y);
                Self::func_808884c8(play, p, y);
            }
        }
    }

    /// `func_80888694`: a step no higher than the one before and no more than 100 under it; those
    /// after it no higher than it.
    fn func_80888694(&mut self, play: &mut PlayState, parent_y: f32) {
        let y = &mut self.actor.world_pos.y;
        if STEP.get(self.actor.params) >= 2 {
            if parent_y < *y {
                *y = parent_y;
            } else if (*y - parent_y) < -100.0 {
                *y = parent_y - 100.0;
            }
        }
        let y = self.actor.world_pos.y;
        for h in self.children(play) {
            let Some(c) = play.actors.downcast_mut::<BgHidanHamstep>(h) else { continue };
            if y < c.actor.world_pos.y {
                c.actor.world_pos.y = y;
                let (bg, src) = (c.bg, source(&c.actor));
                play.col.dyna.set_source(bg, src);
            }
        }
    }

    /// The step before this one: its action, bounces, speed and height.
    fn parent(&self, play: &PlayState) -> Option<(Action, i32, f32, f32)> {
        let p = play.actors.downcast::<BgHidanHamstep>(self.actor.parent?)?;
        Some((p.action, p.unk_244, p.actor.velocity.y, p.actor.world_pos.y))
    }

    /// `func_808887C4`.
    fn wait(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(ONEPOINT_STAIRS, 100, me, CAM_ID_MAIN);
            audio_play_actor_sfx2(play, NA_SE_EV_HAMMER_SWITCH);
            // @bug (game): AC_ON and the type go too (it's done with).
            self.collider.base.ac_flags = AC_NONE;
            self.action = Action::PlatformFall;
            play.flags.set_switch(self.switch_flag());
        } else {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }

    /// A quake (type 3) on the active camera at speed -15536.
    fn quake(play: &mut PlayState, y: i16, x: i16, fov: i16, duration: i16) {
        let i = play.quake_request(CAM_ID_NONE, QUAKE_TYPE_3);
        play.quake_set_speed(i, -15536);
        play.quake_set_perturbations(i, y, x, fov, 0);
        play.quake_set_duration(i, duration);
    }

    /// `func_80888860`.
    fn platform_fall(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        let a = &mut self.actor;
        if (a.world_pos.y - a.home_pos.y) < (-20.0 - a.min_velocity_y) && a.velocity.y <= 0.0 {
            self.unk_244 += 1;
            if self.unk_244 >= 7 {
                self.actor.world_pos.y = self.down_y();
                self.action = Action::DoNothing;
            } else {
                a.velocity.y *= -0.24;
                if self.unk_244 == 1 {
                    Self::quake(play, 0, 0, 500, 20);
                    audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
                    // not ported: Rumble_Request(xyzDistToPlayerSq, 255, 20, 150).
                    self.func_80888638(play);
                }
            }
        }
    }

    /// `func_808889B8` (and `func_80888734`, going down with the one before).
    fn follow(&mut self, play: &mut PlayState) {
        let Some((action, bounces, velocity_y, y)) = self.parent(play) else { return };
        self.actor.velocity.y = velocity_y;
        if self.step() == 1 {
            self.actor.world_pos.y = y - 100.0;
        } else {
            self.actor.world_pos.y += velocity_y * UPDATE_SCALE;
        }
        self.func_80888694(play, y);
        if action == Action::DoNothing || (action == Action::StepFall && bounces >= 5) {
            if self.step() == 1 {
                self.actor.world_pos.y = self.down_y();
                self.action = Action::DoNothing;
            } else {
                self.action = Action::StepFall;
            }
        }
    }

    /// `func_80888A58`.
    fn step_fall(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        if let Some((_, _, _, y)) = self.parent(play) {
            self.func_80888694(play, y);
        }
        let down = self.down_y() - self.actor.home_pos.y;
        if (self.actor.world_pos.y - self.actor.home_pos.y) <= down && self.actor.velocity.y <= 0.0 {
            self.unk_244 += 1;
            if self.unk_244 >= 7 {
                self.actor.world_pos.y = self.down_y();
                // @bug (game): this action again, not 4.
                self.action = Action::StepFall;
            } else {
                self.actor.velocity.y *= -0.24;
                if self.unk_244 == 1 {
                    Self::quake(play, 20, 1, 0, 7);
                    audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
                    // not ported: Rumble_Request(SQ(100.0f), 255, 20, 150).
                    Self::func_808884c8(play, self.actor.world_pos, self.actor.shape_rot.y);
                    // OOT_VERSION >= PAL_1_0.
                    if self.step() == 5 {
                        play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
                    }
                }
            }
        }
    }
}

impl ActorImpl for BgHidanHamstep {
    actor_base!();
    dyna_base!();

    /// `BgHidanHamstep_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::PlatformFall => self.platform_fall(play),
            Action::Follow => self.follow(play),
            Action::StepFall => self.step_fall(play),
            Action::DoNothing => {}
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHidanHamstep_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, if self.step() == 0 { "gFireTempleStoneStep1DL" } else { "gFireTempleStoneStep2DL" }, rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0 && self.step() == 0).then_some(ColliderMut::Tris(&mut self.collider))
    }
}
