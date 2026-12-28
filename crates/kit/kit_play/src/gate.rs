//! Gates that a condition opens and that close again when it stops holding.
//!
//! Four of the original's, each moving as it does there, one behaviour here:
//!
//! - **Bars** (`Bg_Mizu_Shutter`, the Water Temple's): up 100 or 140 at 4 an update, 30 updates after
//!   the camera looks, and down faster and faster, by 3 an update up to 20, to a thud.
//! - **Great gate** (`Bg_Spot12_Gate`, the Gerudo Fortress's): up 200, 40 updates after the camera
//!   looks, faster by 0.03 up to 1.6, and the ground shakes as it stops.
//! - **Fences** (`Bg_Hidan_Kousi`, the Fire Temple's): 120 or 150 to the side, once the camera is on it
//!   (200 updates at most), faster by 0.2 up to 2.
//! - **Slab** (`Door_Shutter`'s `SHUTTER_GOHMA_BLOCK`, Queen Gohma's room's): it falls 140 out of
//!   nowhere, faster by 2 an update, to a thud, and the ground shakes. In the original it isn't there
//!   before, and never goes up again: here it does, 4 an update, and then it's gone.
//!
//! If its condition holds as Link comes in, it's open already.
//!
//! In the original each reads its own switch flag, and the last two never close: here they go back
//! the way they came. There the bars keep the speed they closed with, so that a second time they drop
//! at once; here they start slow every time.

use std::sync::Arc;

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_TRANSFORM_POS};
use eng_math::{cos_s, sin_s, smooth_step_to_f, step_to_f};
use glam::Vec3;
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_2};
use kit_world::actor_ctx::{ACTORCAT_BG, ACTORCAT_DOOR, ACTORCAT_PROP, ActorImpl, actor_spawn_floor_dust_ring, audio_play_actor_sfx2};
use kit_world::audio::sfx::*;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::quake::QUAKE_TYPE_3;
use kit_world::things::{Thing, ThingKind};

use crate::helpers::{dyna_base, gfx_draw_dlist_opa, set_bg_actor, source};

const OPENS_WHEN: Setting = Setting::new("opens_when", Kind::When, "it's open while this holds, such as \"switch.on\"").needed();
const CAMERA: Setting = Setting::new("camera", Kind::YesNo(true), "the camera looks at it as it opens");
const QUIET_WHEN: Setting = Setting::new("quiet_when", Kind::When, "it lands without a sound or a shake if this holds, such as \"gohma.met\"");
const SETTINGS: &[Setting] = &[OPENS_WHEN, CAMERA];
const SLABS: &[Setting] = &[OPENS_WHEN, CAMERA, QUIET_WHEN];

/// How one moves.
#[derive(Debug, Clone, Copy, PartialEq)]
enum How {
    Bars {
        up: f32,
    },
    Great {
        up: f32,
    },
    Slab {
        up: f32,
    },
    /// To the side: which way from its facing, and how far.
    Fence {
        yaw: i16,
        by: f32,
    },
}

struct Look {
    object: &'static str,
    dl: &'static str,
    collision: &'static str,
    how: How,
}

const MIZU: &str = "object_mizu_objects";
const SPOT12: &str = "object_spot12_obj";
const HIDAN: &str = "object_hidan_objects";

const LOOKS: [Look; 7] = [
    Look { object: MIZU, dl: "gObjectMizuObjectsShutterDL_007130", collision: "gObjectMizuObjectsShutterCol_007250", how: How::Bars { up: 100.0 } },
    Look { object: MIZU, dl: "gObjectMizuObjectsShutterDL_0072D0", collision: "gObjectMizuObjectsShutterCol_0073F0", how: How::Bars { up: 140.0 } },
    Look { object: SPOT12, dl: "gGerudoFortressWastelandGateDL", collision: "gGerudoFortressWastelandGateCol", how: How::Great { up: 200.0 } },
    Look { object: HIDAN, dl: "gFireTempleMetalFenceWithSlantDL", collision: "gFireTempleMetalFenceWithSlantCol", how: How::Fence { yaw: 0x4000, by: 120.0 } },
    Look { object: HIDAN, dl: "gFireTempleMetalFenceDL", collision: "gFireTempleMetalFenceCol", how: How::Fence { yaw: -0x4000, by: 150.0 } },
    Look { object: HIDAN, dl: "gFireTempleMetalFence2DL", collision: "gFireTempleMetalFence2Col", how: How::Fence { yaw: -0x4000, by: 150.0 } },
    Look { object: "object_goma", dl: "gGohmaDoorDL", collision: "gGohmaDoorCol", how: How::Slab { up: 140.0 } },
];

/// The ids are the original's actors'.
const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    let (id, category) = match LOOKS[look].how {
        How::Bars { .. } => (0x01BB, ACTORCAT_PROP),
        How::Great { .. } => (0x0190, ACTORCAT_BG),
        How::Fence { .. } => (0x006F, ACTORCAT_PROP),
        How::Slab { .. } => (0x002E, ACTORCAT_DOOR),
    };
    ThingKind {
        prefab: Prefab { name, about, settings: if matches!(LOOKS[look].how, How::Slab { .. }) { SLABS } else { SETTINGS }, facts: &[], acts: &[] },
        id,
        category,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: LOOKS[look].object,
        needs: &[],
        look,
        init: Gate::init,
    }
}

pub static KINDS: [ThingKind; 7] = [
    kind("gates/bars_small", "bars that rise 100", 0),
    kind("gates/bars_large", "bars that rise 140", 1),
    kind("gates/great", "a fortress's great gate, which rises 200", 2),
    kind("gates/fence_slanted", "a metal fence with a slanted side, which slides 120 to its left", 3),
    kind("gates/fence", "a metal fence, which slides 150 to its right", 4),
    kind("gates/fence_tall", "another metal fence, which slides 150 to its right", 5),
    kind("gates/slab", "a stone slab, which falls 140 out of nowhere: a boss's, to shut the way in behind Link", 6),
];

/// Where the gate `prefab` is while it's open: so far to its right, up, and ahead.
pub fn opens(prefab: &str) -> Option<[f32; 3]> {
    let k = KINDS.iter().find(|k| k.prefab.name == prefab)?;
    Some(match LOOKS[k.look].how {
        How::Bars { up } | How::Great { up } | How::Slab { up } => [0.0, up, 0.0],
        // (a quarter turn up from its facing is its left)
        How::Fence { yaw, by } => [if yaw > 0 { -by } else { by }, 0.0, 0.0],
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Shut,
    /// For its camera.
    Wait,
    Opening,
    Open,
    Closing,
}

pub struct Gate {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i32,
    /// How fast the bars drop.
    pub speed: f32,
    pub shut_pos: Vec3,
    pub open_pos: Vec3,
    thing: Arc<Thing>,
}

impl Gate {
    fn look(&self) -> &'static Look {
        &LOOKS[self.thing.kind.look]
    }

    fn wanted_open(&self, play: &PlayState) -> bool {
        play.holds(self.thing.settings.when("opens_when"))
    }

    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let look = &LOOKS[thing.kind.look];
        actor.scale = Vec3::splat(0.1);
        let shut_pos = actor.world_pos;
        let mut transform = 0;
        let by = match look.how {
            How::Bars { up } => {
                actor.culling_volume_scale = 1500.0;
                actor.culling_volume_downward = 1100.0;
                actor.culling_volume_distance = 1000.0;
                transform = DYNA_TRANSFORM_POS;
                Vec3::Y * up
            }
            How::Slab { up } => {
                actor.scale = Vec3::ONE;
                actor.culling_volume_distance = 4000.0;
                actor.culling_volume_scale = 100.0;
                actor.set_focus(60.0);
                Vec3::Y * up
            }
            How::Great { up } => {
                actor.culling_volume_distance = 2500.0;
                actor.culling_volume_scale = 500.0;
                actor.culling_volume_downward = 1200.0;
                Vec3::Y * up
            }
            How::Fence { yaw, by } => {
                actor.set_focus(50.0);
                actor.world_rot.y = yaw.wrapping_add(actor.shape_rot.y);
                Vec3::new(by * sin_s(actor.world_rot.y), 0.0, by * cos_s(actor.world_rot.y))
            }
        };
        let bg = set_bg_actor(play, &actor, look.object, look.collision, transform);
        let mut this = Gate { actor, bg, action: Action::Shut, timer: 0, speed: 0.0, shut_pos, open_pos: shut_pos + by, thing };
        if this.wanted_open(play) {
            this.actor.world_pos = this.open_pos;
            this.action = Action::Open;
            this.be_gone(play);
            play.col.dyna.set_source(this.bg, source(&this.actor));
        }
        Box::new(this)
    }

    /// A slab that's up isn't there.
    fn gone(&self) -> bool {
        self.action == Action::Open && matches!(self.look().how, How::Slab { .. })
    }

    /// Nothing runs into it either.
    fn be_gone(&mut self, play: &mut PlayState) {
        if self.gone() {
            play.col.dyna.delete_bg_actor(self.bg);
            self.bg = BG_ACTOR_MAX;
        }
    }

    /// It's to open: the camera looks at it, and it waits for that.
    fn start(&mut self, play: &mut PlayState) {
        self.action = Action::Wait;
        self.timer = 0;
        if self.thing.settings.yes("camera")
            && let Some(h) = play.cur_actor
        {
            let me = play.cam_actor_of(h, &self.actor);
            play.onepoint_attention(me);
            self.timer = match self.look().how {
                How::Bars { .. } => 31,
                How::Great { .. } | How::Slab { .. } => 40,
                How::Fence { .. } => 200,
            };
        }
    }

    fn wait(&mut self, play: &mut PlayState) {
        self.timer -= 1;
        let seen = matches!(self.look().how, How::Fence { .. }) && self.actor.category as i32 == play.func_8005b198();
        if self.timer <= 0 || seen {
            self.set_off(play, Action::Opening);
        }
    }

    /// Opening or closing, from standing still.
    fn set_off(&mut self, play: &mut PlayState, action: Action) {
        self.action = action;
        self.speed = 0.0;
        match self.look().how {
            How::Bars { .. } => audio_play_actor_sfx2(play, if action == Action::Opening { NA_SE_EV_METALDOOR_OPEN } else { NA_SE_EV_METALDOOR_CLOSE }),
            How::Great { .. } => self.actor.velocity.y = 0.0,
            How::Slab { .. } => {
                if self.bg == BG_ACTOR_MAX {
                    let look = self.look();
                    self.bg = set_bg_actor(play, &self.actor, look.object, look.collision, 0);
                }
                self.actor.velocity.y = 0.0;
                self.actor.gravity = -2.0;
                self.actor.shape_y_offset = 0.0;
                self.timer = 0;
                audio_play_actor_sfx2(play, NA_SE_EV_SLIDE_DOOR_CLOSE);
            }
            How::Fence { yaw, .. } => {
                let back = if action == Action::Opening { 0 } else { i16::MIN };
                self.actor.speed_xz = 0.0;
                self.actor.world_rot.y = yaw.wrapping_add(self.actor.shape_rot.y).wrapping_add(back);
            }
        }
    }

    /// One update's way towards `to`, from `from`.
    fn go(&mut self, play: &mut PlayState, from: Vec3, to: Vec3) {
        let opening = self.action == Action::Opening;
        let there = match self.look().how {
            How::Bars { .. } => {
                let max = if opening {
                    4.0
                } else {
                    smooth_step_to_f(&mut self.speed, 20.0, 1.0, 3.0, 0.1);
                    self.speed
                };
                let p = &mut self.actor.world_pos;
                smooth_step_to_f(&mut p.x, to.x, 1.0, max, 0.1);
                smooth_step_to_f(&mut p.y, to.y, 1.0, max, 0.1);
                smooth_step_to_f(&mut p.z, to.z, 1.0, max, 0.1);
                let there = *p == to;
                if there && !opening {
                    play.rumble.request(self.actor.xyz_dist_to_player_sq, 120, 20, 10);
                    audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
                }
                there
            }
            How::Great { .. } => {
                step_to_f(&mut self.actor.velocity.y, 1.6, 0.03);
                let speed = self.actor.velocity.y;
                let there = step_to_f(&mut self.actor.world_pos.y, to.y, speed);
                if there {
                    let cam = play.active_cam_id;
                    let i = play.quake_request(cam, QUAKE_TYPE_3);
                    play.quake_set_speed(i, -0x3CB0);
                    play.quake_set_perturbations(i, 3, 0, 0, 0);
                    play.quake_set_duration(i, 12);
                    audio_play_actor_sfx2(play, NA_SE_EV_BRIDGE_OPEN_STOP);
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALGATE_OPEN - SFX_FLAG);
                }
                there
            }
            // `DoorShutter_GohmaBlockFall`.
            How::Slab { .. } if !opening => {
                self.actor.move_forward();
                self.actor.update_bg_check_info_of(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2, Some(self.bg));
                let there = self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 || self.actor.world_pos.y <= to.y;
                if there && !play.holds(self.thing.settings.when(QUIET_WHEN.name)) {
                    self.timer = 10;
                    audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
                    play.rumble.set_override(0.0, 180, 20, 100);
                    let cam = play.active_cam_id;
                    let i = play.quake_request(cam, QUAKE_TYPE_3);
                    play.quake_set_speed(i, 20000);
                    play.quake_set_perturbations(i, 2, 0, 0, 0);
                    play.quake_set_duration(i, 10);
                    actor_spawn_floor_dust_ring(play, &self.actor.clone(), to, 70.0, 20, 8.0, 500, 10, true);
                }
                there
            }
            How::Slab { .. } => {
                self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
                step_to_f(&mut self.actor.world_pos.y, to.y, 4.0)
            }
            How::Fence { by, .. } => {
                // Up to speed first; how far it's come counts from there on.
                let mut there = false;
                if self.actor.speed_xz < 2.0 {
                    self.actor.speed_xz = (self.actor.speed_xz + 0.2).min(2.0);
                    self.actor.move_forward();
                } else {
                    self.actor.update_pos();
                    there = true;
                }
                there = there && by < from.distance(self.actor.world_pos);
                if there {
                    audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_STOP);
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
                }
                there
            }
        };
        if there {
            self.actor.world_pos = to;
            self.action = if opening { Action::Open } else { Action::Shut };
            self.be_gone(play);
        }
    }
}

impl ActorImpl for Gate {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    dyna_base!();

    fn update(&mut self, play: &mut PlayState) {
        let open = self.wanted_open(play);
        match self.action {
            Action::Shut if open => self.start(play),
            Action::Wait if open => self.wait(play),
            Action::Wait => self.action = Action::Shut,
            Action::Opening if !open => self.set_off(play, Action::Closing),
            Action::Closing if open => self.set_off(play, Action::Opening),
            Action::Open if !open => self.set_off(play, Action::Closing),
            Action::Opening => self.go(play, self.shut_pos, self.open_pos),
            Action::Closing => self.go(play, self.open_pos, self.shut_pos),
            // `DoorShutter_GohmaBlockBounce`: a bounce too small to see.
            Action::Shut if self.timer > 0 && matches!(self.look().how, How::Slab { .. }) => {
                self.timer -= 1;
                let bounce_factor = (self.timer as f32 * 250.0 / 100.0).sin();
                self.actor.shape_y_offset = self.timer as f32 * 3.0 / 10.0 * bounce_factor;
            }
            Action::Shut | Action::Open => {}
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let look = self.look();
        if matches!(look.how, How::Slab { .. }) && (self.gone() || !crate::door_shutter::seen_from(rs, self.actor.yaw_towards_player, play, view)) {
            return;
        }
        gfx_draw_dlist_opa(out, look.object, look.dl, rs);
    }
}
