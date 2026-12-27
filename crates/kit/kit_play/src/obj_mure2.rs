//! Rings and patches of bushes or rocks: `Obj_Mure2` (`ovl_Obj_Mure2/z_obj_mure2.c`), there while the
//! camera is near.
//!
//! Waiting, it spawns its members once its `projectedPos` (`Actor_DrawAll`'s) is within 1,600 across
//! the view's x and z (four times that in a cutscene); with them out, it takes back what's left when
//! that passes 1,705. A member lifted (`Actor_HasParent`) or destroyed stays gone.

use std::sync::Arc;

use glam::Vec3;
use kit_project::Prefab;
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

use crate::loot;

/// `ACTOR_OBJ_MURE2` (`actor_table.h`: 0x0151).
pub const ACTOR_OBJ_MURE2: i16 = 0x0151;

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: &[loot::DROPS], facts: &[loot::TAKEN], acts: &[] },
        id: ACTOR_OBJ_MURE2,
        category: ACTORCAT_PROP,
        flags: 0,
        object: "gameplay_keep",
        needs: &["gameplay_field_keep"],
        look,
        init: ObjMure2::init,
    }
}

pub static KINDS: [ThingKind; 3] = [
    kind("plants/bush_ring", "nine bushes, one in the middle of the others", 0),
    kind("plants/bush_patch", "twelve bushes scattered about", 1),
    kind("rocks/ring", "a ring of eight small rocks", 2),
];

/// `sDistSquared1`, `sDistSquared2`: the squared distances to spawn within and to take back past.
const DIST_SQUARED1: [f32; 3] = [1600.0 * 1600.0; 3];
const DIST_SQUARED2: [f32; 3] = [1705.0 * 1705.0; 3];
/// `D_80B9A818`: how many of each kind.
const COUNTS: [usize; 3] = [9, 12, 8];
/// `sScatteredShrubInfo`: (radius, angle) of the scattered bushes.
const SCATTERED: [(i16, u16); 12] =
    [(40, 0x0666), (40, 0x2CCC), (40, 0x5999), (40, 0x8666), (20, 0xC000), (80, 0x1333), (80, 0x4000), (80, 0x6CCC), (80, 0x9333), (80, 0xACCC), (80, 0xC666), (60, 0xE000)];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `ObjMure2_Wait`.
    Wait,
    /// `func_80B9A668`: waiting for the camera to come near.
    WaitNear,
    /// `func_80B9A6F8`: the group out, waiting for the camera to leave.
    WaitFar,
}

pub struct ObjMure2 {
    pub actor: Actor,
    /// What each of its members is.
    member: Arc<Thing>,
    pub action: Action,
    /// `actorSpawnPtrList`.
    pub spawned: [Option<ActorHandle>; 12],
    /// `currentActorNum`: the members gone for good, by bit.
    pub current_actor_num: u16,
    /// `unk_184`: 1, or 4 in a cutscene.
    pub unk_184: f32,
    kind: usize,
}

impl ObjMure2 {
    fn kind(&self) -> usize {
        self.kind
    }

    /// `ObjMure2_Init`: its culling volume (100, 2100, 100; 1200 further in a cutscene), waiting.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.culling_volume_distance = 100.0;
        actor.culling_volume_scale = 2100.0;
        actor.culling_volume_downward = 100.0;
        if play.cs_ctx.state != kit_world::cutscene::CS_STATE_IDLE {
            actor.culling_volume_distance += 1200.0;
        }
        // ObjMure2_SetupWait.
        let kind = thing.kind.look;
        let member = thing.member(if kind == 2 { &crate::en_ishi::KINDS[0] } else { &crate::en_kusa::KINDS[0] }, actor.room);
        Box::new(ObjMure2 { actor, member, action: Action::Wait, spawned: [None; 12], current_actor_num: 0, unk_184: 0.0, kind })
    }

    /// `ObjMure2_SetPosShrubCircle`, `ObjMure2_SetPosShrubScattered`, `ObjMure2_SetPosRockCircle`.
    fn positions(&self) -> Vec<Vec3> {
        let p = self.actor.world_pos;
        let n = COUNTS.get(self.kind()).copied().unwrap_or(0);
        match self.kind() {
            0 => (0..n)
                .map(|i| if i == 0 { p } else { p + Vec3::new(80.0 * eng_math::sin_s(((i - 1) * 0x2000) as u16 as i16), 0.0, 80.0 * eng_math::cos_s(((i - 1) * 0x2000) as u16 as i16)) })
                .collect(),
            1 => (0..n)
                .map(|i| {
                    let (r, a) = SCATTERED[i];
                    Vec3::new(p.x + r as f32 * eng_math::cos_s(a as i16), p.y, p.z - r as f32 * eng_math::sin_s(a as i16))
                })
                .collect(),
            _ => (0..n).map(|i| p + Vec3::new(80.0 * eng_math::sin_s((i * 0x2000) as u16 as i16), 0.0, 80.0 * eng_math::cos_s((i * 0x2000) as u16 as i16))).collect(),
        }
    }

    /// `ObjMure2_SpawnActors`: each member not already out and not gone for good, in its place
    /// and the group's room.
    fn spawn_actors(&mut self, play: &mut PlayState) {
        let pos = self.positions();
        for (i, p) in pos.iter().enumerate() {
            if self.spawned[i].is_some() {
                continue;
            }
            if (self.current_actor_num >> i) & 1 == 0 {
                match play.spawn_thing(&self.member, *p, [0; 3]) {
                    Ok(h) => self.spawned[i] = Some(h),
                    Err(e) => log::debug!("Obj_Mure2: member {i}: {e:?}"),
                }
            }
        }
    }

    /// `ObjMure2_CleanupAndDie`: the members still out are taken back (a lifted one stays gone).
    fn cleanup_and_die(&mut self, play: &mut PlayState) {
        for i in 0..COUNTS[self.kind()] {
            if (self.current_actor_num >> i) & 1 == 0 {
                if let Some(h) = self.spawned[i].take() {
                    let lifted = play.actors.actor(h).is_some_and(kit_world::get_item::actor_has_parent);
                    if lifted {
                        self.current_actor_num |= 1 << i;
                    } else if let Some(a) = play.actors.actor_mut(h) {
                        a.kill();
                    }
                }
            } else {
                self.spawned[i] = None;
            }
        }
    }

    /// `func_80B9A534`: a member whose update is gone (destroyed) is gone for good.
    fn func_80b9a534(&mut self, play: &PlayState) {
        for i in 0..COUNTS[self.kind()] {
            if let Some(h) = self.spawned[i]
                && (self.current_actor_num >> i) & 1 == 0
                && play.actors.actor(h).is_none_or(|a| a.killed)
            {
                self.current_actor_num |= 1 << i;
                self.spawned[i] = None;
            }
        }
    }

    /// `Math3D_Dist1DSq(projectedPos.x, projectedPos.z)`.
    fn dist_sq(&self) -> f32 {
        let p = self.actor.projected_pos;
        p.x * p.x + p.z * p.z
    }
}

impl ActorImpl for ObjMure2 {
    fn name(&self) -> &'static str {
        "Obj_Mure2"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ObjMure2_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.unk_184 = if play.cs_ctx.state == kit_world::cutscene::CS_STATE_IDLE { 1.0 } else { 4.0 };
        let kind = self.kind();
        match self.action {
            // ObjMure2_Wait: func_80B9A658.
            Action::Wait => self.action = Action::WaitNear,
            Action::WaitNear => {
                if self.dist_sq() < DIST_SQUARED1[kind] * self.unk_184 {
                    self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    self.spawn_actors(play);
                    self.action = Action::WaitFar;
                }
            }
            Action::WaitFar => {
                self.func_80b9a534(play);
                if DIST_SQUARED2[kind] * self.unk_184 <= self.dist_sq() {
                    self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    self.cleanup_and_die(play);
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
