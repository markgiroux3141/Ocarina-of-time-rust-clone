//! Sets of rupees: `Obj_Mure3` (`ovl_Obj_Mure3/z_obj_mure3.c`), there while the camera is near.
//!
//! - **Its sets**: a tower of five blue rupees (`func_80B9A9D0`), 20 apart upwards; a row of five
//!   green ones (`func_80B9AA90`), 20 apart along its facing, the middle one on it; a ring of six
//!   green ones 40 round a red one (`func_80B9ABA0`). Each hangs where it is.
//! - **Waiting** (`func_80B9AF64`): once its `projectedPos` is within 1,150 across the view's x and
//!   z, it spawns its set but for those gone for good.
//! - **Out** (`func_80B9AFFC`, `func_80B9ADCC`): a rupee taken is gone. Past 1,450 the rest are taken
//!   back (`func_80B9ACE4`) and it waits again. (The original has a flag for a rupee carried off
//!   (`Actor_HasParent`), which never happens to a rupee.)

use std::sync::Arc;

use glam::Vec3;
use kit_project::Prefab;
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorHandle, ActorImpl};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

use crate::en_item00::{ITEM00_RUPEE_BLUE, ITEM00_RUPEE_GREEN, ITEM00_RUPEE_RED, item_drop_collectible2};

/// `ACTOR_OBJ_MURE3` (`actor_table.h`: 0x01AB).
pub const ACTOR_OBJ_MURE3: i16 = 0x01AB;

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab {
            name,
            about,
            settings: &[],
            facts: &[],
            acts: &[],
        },
        id: ACTOR_OBJ_MURE3,
        category: ACTORCAT_BG,
        flags: 0,
        object: "gameplay_keep",
        needs: &[],
        look,
        init: ObjMure3::init,
    }
}

pub static KINDS: [ThingKind; 3] = [
    kind("pickups/rupee_tower", "five blue rupees one above the other", 0),
    kind("pickups/rupee_row", "five green rupees in a row, the way it faces", 1),
    kind("pickups/rupee_ring", "six green rupees round a red one", 2),
];

/// `sRupeeCounts`: how many rupees each set has.
const RUPEE_COUNTS: [usize; 3] = [5, 5, 7];
/// `func_80B9AF64`'s and `func_80B9AFFC`'s squared distances: spawn within 1,150, take back past
/// 1,450.
const SPAWN_DIST_SQ: f32 = 1150.0 * 1150.0;
const DESPAWN_DIST_SQ: f32 = 1450.0 * 1450.0;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80B9AF34`.
    Start,
    /// `func_80B9AF64`: waiting for the camera to come near.
    WaitNear,
    /// `func_80B9AFFC`: the set out, waiting for the camera to leave.
    WaitFar,
}

pub struct ObjMure3 {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub action: Action,
    /// `unk_150`: the rupees out.
    pub rupees: [Option<ActorHandle>; 7],
    /// `unk_16C`: the rupees gone for good, by bit.
    pub unk_16c: u16,
}

impl ObjMure3 {
    /// `ObjMure3_Init`: its culling volume (`sInitChain`: 100, 1800, 100), waiting (`func_80B9AF24`).
    pub fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.culling_volume_distance = 100.0;
        actor.culling_volume_scale = 1800.0;
        actor.culling_volume_downward = 100.0;
        Box::new(ObjMure3 { actor, thing, action: Action::Start, rupees: [None; 7], unk_16c: 0 })
    }

    fn set_type(&self) -> usize {
        self.thing.kind.look
    }

    fn gone(&self, i: usize) -> bool {
        (self.unk_16c >> i) & 1 != 0
    }

    /// One rupee (`0x4000 | item`) at `pos`, in its room, kept in slot `i`.
    fn drop(&mut self, play: &mut PlayState, i: usize, pos: Vec3, item: i16) {
        self.rupees[i] = item_drop_collectible2(play, pos, 0x4000 | item);
        if let Some(h) = self.rupees[i]
            && let Some(a) = play.actors.actor_mut(h)
        {
            a.room = self.actor.room;
        }
    }

    /// `func_80B9A9D0`: the tower, five blue rupees 20 apart upwards.
    fn func_80b9a9d0(&mut self, play: &mut PlayState) {
        let mut pos = self.actor.world_pos;
        for i in 0..5 {
            if !self.gone(i) {
                self.drop(play, i, pos, ITEM00_RUPEE_BLUE);
            }
            pos.y += 20.0;
        }
    }

    /// `func_80B9AA90`: the row, five green rupees 20 apart along its facing from -40.
    fn func_80b9aa90(&mut self, play: &mut PlayState) {
        let sn = eng_math::sin_s(self.actor.world_rot.y);
        let cos = eng_math::cos_s(self.actor.world_rot.y);
        let mut radius = -40.0;
        for i in 0..5 {
            if !self.gone(i) {
                let p = self.actor.world_pos;
                self.drop(play, i, Vec3::new(p.x + sn * radius, p.y, p.z + cos * radius), ITEM00_RUPEE_GREEN);
            }
            radius += 20.0;
        }
    }

    /// `func_80B9ABA0`: the ring, six green rupees 40 round it (0x2AAA apart from its facing), and
    /// a red one in the middle.
    fn func_80b9aba0(&mut self, play: &mut PlayState) {
        let p = self.actor.world_pos;
        let mut y_rot = self.actor.world_rot.y;
        for i in 0..6 {
            if !self.gone(i) {
                let pos = Vec3::new(eng_math::sin_s(y_rot) * 40.0 + p.x, p.y, eng_math::cos_s(y_rot) * 40.0 + p.z);
                self.drop(play, i, pos, ITEM00_RUPEE_GREEN);
            }
            y_rot = y_rot.wrapping_add(0x2AAA);
        }
        if !self.gone(6) {
            self.drop(play, 6, p, ITEM00_RUPEE_RED);
        }
    }

    /// `func_80B9ACE4`: the rupees still out taken back (one with a parent, or gone, stays gone).
    fn func_80b9ace4(&mut self, play: &mut PlayState) {
        let count = RUPEE_COUNTS[self.set_type()];
        for i in 0..count {
            if !self.gone(i)
                && let Some(h) = self.rupees[i]
            {
                match play.actors.actor_mut(h) {
                    Some(a) if !a.killed && !kit_world::get_item::actor_has_parent(a) => a.kill(),
                    _ => self.unk_16c |= 1 << i,
                }
            }
            self.rupees[i] = None;
        }
    }

    /// `func_80B9ADCC`: a rupee taken (its update gone) is gone for good.
    fn func_80b9adcc(&mut self, play: &mut PlayState) {
        let count = RUPEE_COUNTS[self.set_type()];
        for i in 0..count {
            let Some(h) = self.rupees[i] else { continue };
            if self.gone(i) {
                continue;
            }
            let a = play.actors.actor(h);
            if a.is_none_or(|a| a.killed) {
                self.unk_16c |= 1 << i;
                self.rupees[i] = None;
            }
        }
    }

    /// `Math3D_Dist1DSq(projectedPos.x, projectedPos.z)`.
    fn dist_sq(&self) -> f32 {
        let p = self.actor.projected_pos;
        p.x * p.x + p.z * p.z
    }
}

impl ActorImpl for ObjMure3 {
    fn name(&self) -> &'static str {
        "Obj_Mure3"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ObjMure3_Update`: `actionFunc`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            // func_80B9AF34: func_80B9AF54.
            Action::Start => self.action = Action::WaitNear,
            Action::WaitNear => {
                if self.dist_sq() < SPAWN_DIST_SQ {
                    self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    match self.set_type() {
                        0 => self.func_80b9a9d0(play),
                        1 => self.func_80b9aa90(play),
                        _ => self.func_80b9aba0(play),
                    }
                    // func_80B9AFEC.
                    self.action = Action::WaitFar;
                }
            }
            Action::WaitFar => {
                self.func_80b9adcc(play);
                if self.dist_sq() >= DESPAWN_DIST_SQ {
                    self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    self.func_80b9ace4(play);
                    // func_80B9AF54.
                    self.action = Action::WaitNear;
                }
            }
        }
    }

    /// No draw.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
