//! `En_Door` (`ovl_En_Door/z_en_door.c`): doors with handles. Player opens one
//! (`Player_ActionHandler_1`), which leads him to another place or only to its other side.
//!
//! Idle, with Player within 20 across and 50 through it, and facing it within 0x3000, it
//! tells Player it can be opened (`doorType`, `doorDirection`, `doorActor`). Player sets
//! `playerIsOpening` and `openAnim`, and the door plays the opening animation for its side
//! and Link's age.
//!
//! Drawn as `EnDoor_Draw` draws it: `gDoorSkel` with limb 4 replaced by the side facing the
//! camera, from meshes baked per door list and side (docs/adr/0012-actor-bakes.md).
//!
//! One that doesn't open just then can say why (`EnDoor_WaitForCheck` offers to talk within 40;
//! `EnDoor_Check` waits for the box to close).
//!
//! A locked door's chains and lock are drawn (`Actor_DrawDoorLock`); opened underwater (the slow
//! animation, Player swimming) it lets out 50 to 79 bubbles (`EffectSsBubble`). A small key opens
//! it; without one, Navi has text about it.
//!
//! In the original which door it looks like is its scene's to say (the Fire, Water and Shadow Temples'
//! and the well's are written into it), where it leads is written into the ground behind it, and one
//! kind only opens from 18:00 to 21:00. Here each is a setting, and `opens_when` is asked all the time,
//! where there it was once, as Link came in. Not here yet: the one that stands ajar and slams.

use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use kit_project::{Board, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_LOCK_ON_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_DOOR, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::sfx::{NA_SE_EV_CHAIN_KEY_UNLOCK, NA_SE_EV_DOOR_CLOSE, NA_SE_EV_IRON_DOOR_CLOSE, NA_SE_EV_IRON_DOOR_OPEN, NA_SE_OC_DOOR_OPEN};
use kit_world::pack::keys;
use kit_world::play_scene::EXIT_NOWHERE;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::skelanime_std::{Anim, SkelAnimeStd};
use kit_world::surface::SurfaceType;
use kit_world::things::{Thing, ThingKind};

use crate::player::{PLAYER_DOORTYPE_HANDLE, Player, STATE1_27};

pub const ACTOR_EN_DOOR: i16 = 0x0009;

const SETTINGS: &[Setting] = &[
    Setting::new("leads_to", Kind::Way, "the place behind it: a place, or place.spawn (left out: only its other side, or where the original's ground behind it leads)"),
    Setting::new("needs_key", Kind::YesNo(false), "it's chained until Link opens it with a small key"),
    Setting::new("opens_when", Kind::When, "it opens only while this holds"),
    Setting::new("says", Kind::Text(Board::Talk), "what Link reads while it doesn't open (one that says something and has no \"opens_when\" never opens)"),
    Setting::new("double", Kind::YesNo(false), "two doors side by side, their middle on its spot"),
    REMEMBERED,
];

const FACTS: &[Fact] = &[Fact::new("unlocked", "Link has opened its lock")];

const fn kind(name: &'static str, about: &'static str, object: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: SETTINGS, facts: FACTS, acts: &[] },
        id: ACTOR_EN_DOOR,
        category: ACTORCAT_DOOR,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object,
        needs: &[],
        look,
        init: EnDoor::init,
    }
}

/// The looks are `EnDoorDListIndex`: the bakes' numbers.
pub static KINDS: [ThingKind; 5] = [
    kind("doors/plain", "a wooden door with a handle, as in houses and dungeons", "gameplay_keep", 0),
    kind("doors/field", "a wooden door with a handle, as on the houses outside", "gameplay_field_keep", 4),
    kind("doors/fire", "the Fire Temple's iron door with a handle", "object_hidan_objects", DOOR_DL_FIRE_TEMPLE),
    kind("doors/water", "the Water Temple's door with a handle", "object_mizu_objects", 2),
    kind("doors/shadow", "the Shadow Temple's iron door with a handle", "object_haka_door", DOOR_DL_SHADOW),
];

/// The two that sound of iron.
const DOOR_DL_FIRE_TEMPLE: usize = 1;
const DOOR_DL_SHADOW: usize = 3;

// `DOOR_OPEN_ANIM_*`.
pub const DOOR_OPEN_ANIM_ADULT_L: u8 = 0;
pub const DOOR_OPEN_ANIM_CHILD_L: u8 = 1;
pub const DOOR_OPEN_ANIM_ADULT_R: u8 = 2;
pub const DOOR_OPEN_ANIM_CHILD_R: u8 = 3;

/// `sDoorAnims`.
const DOOR_ANIMS: [&str; 4] = ["gDoorAdultOpeningLeftAnim", "gDoorChildOpeningLeftAnim", "gDoorAdultOpeningRightAnim", "gDoorChildOpeningRightAnim"];
/// `sDoorAnimOpenFrames`, `sDoorAnimCloseFrames` (where the sounds play).
const DOOR_ANIM_OPEN_FRAMES: [f32; 4] = [25.0, 25.0, 25.0, 25.0];
const DOOR_ANIM_CLOSE_FRAMES: [f32; 4] = [60.0, 70.0, 60.0, 70.0];

/// The bake of list `index`'s side (0 left, 1 right): `gDoorSkel` with limb 4's list replaced.
fn bake_name(index: usize, side: usize) -> String {
    format!("En_Door/{index}/{}", if side == 0 { "left" } else { "right" })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnDoor_Idle`.
    Idle,
    /// `EnDoor_WaitForCheck`.
    WaitForCheck,
    /// `EnDoor_Check`.
    Check,
    /// `EnDoor_Open`.
    Open,
}

/// `EnDoor_SetupType`'s for one that has text.
const CHECKABLE: u32 = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_LOCK_ON_DISABLED;

pub struct EnDoor {
    pub actor: Actor,
    /// `DOOR_ACTOR_BASE`: `skelAnime`, `openAnim`, `playerIsOpening`.
    pub skel: SkelAnimeStd,
    pub open_anim: u8,
    pub player_is_opening: bool,
    pub lock_timer: i16,
    pub action: Action,
    anims: Vec<Anim>,
    /// Where the ground behind it leads, if that's a way out: `Some(None)`, nowhere.
    ground: Option<Option<u16>>,
    thing: Arc<Thing>,
}

impl EnDoor {
    /// `EnDoor_Init`: a double door's half.
    fn half(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> EnDoor {
        // sInitChain: targetMode 0, cullingVolumeDistance 4000.
        actor.target_mode = 0;
        actor.culling_volume_distance = 4000.0;
        let anims: Vec<Anim> = match play.assets.clone() {
            Some(a) => DOOR_ANIMS.iter().filter_map(|n| a.animation("gameplay_keep", n).map_err(|e| log::error!("En_Door: {e:#}")).ok()).collect(),
            None => Vec::new(),
        };
        // SkelAnime_Init(&gDoorSkel, &gDoorAdultOpeningLeftAnim, 5): the skeleton's 4 limbs.
        let skel = SkelAnimeStd::init_flex(4, anims.first().cloned());
        let mut d = EnDoor { actor, skel, open_anim: 0, player_is_opening: false, lock_timer: 0, action: Action::Idle, anims, ground: None, thing };
        d.ground = d.ground_leads(play);
        if d.anims.len() != DOOR_ANIMS.len() {
            d.actor.kill();
            return d;
        }
        // EnDoor_SetupType.
        d.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        d.actor.world_rot.y = 0;
        d.actor.text_id = d.thing.text("says").unwrap_or(0);
        if d.is_locked(play) {
            d.lock_timer = 10;
        }
        d
    }

    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let mut d = EnDoor::half(actor, play, thing);
        // Double doors: the other half, 30 to the side, turned round.
        if d.thing.settings.yes("double") && !play.making_other_half {
            let (c, s) = (eng_math::cos_s(d.actor.shape_rot.y), eng_math::sin_s(d.actor.shape_rot.y));
            let offset = Vec3::new(c * 30.0, 0.0, -s * 30.0);
            let rot = [0, d.actor.shape_rot.y.wrapping_add(i16::MIN), 0];
            let (thing, pos) = (d.thing.clone(), d.actor.world_pos + offset);
            play.making_other_half = true;
            if let Err(e) = play.spawn_thing_as_child(&mut d.actor, &thing, pos, rot) {
                log::debug!("En_Door: the double door's other half: {e:?}");
            }
            play.making_other_half = false;
            d.actor.world_pos -= offset;
        }
        d.actor.focus_pos = d.actor.world_pos + Vec3::Y * 70.0;
        Box::new(d)
    }

    /// The entrance it leads to, if it leads to another place.
    pub fn way(&self) -> Option<u16> {
        self.thing.way("leads_to").or(self.ground.flatten())
    }

    /// In a place with the original's shape a door that leads out has a way out's ground behind it.
    fn ground_leads(&self, play: &PlayState) -> Option<Option<u16>> {
        let through = Vec3::new(eng_math::sin_s(self.actor.shape_rot.y), 0.0, eng_math::cos_s(self.actor.shape_rot.y)) * 22.0;
        let found = [through, -through].into_iter().find_map(|d| {
            let (_, poly) = play.col.entity_raycast_down(self.actor.world_pos + d + Vec3::Y * 10.0);
            poly.map(|p| play.col.exit_index(p) as usize).filter(|&n| n != 0)
        })?;
        Some(play.exit_list().get(found - 1).copied().filter(|&e| e != EXIT_NOWHERE))
    }

    fn is_locked(&self, play: &PlayState) -> bool {
        self.thing.settings.yes("needs_key") && !play.thing_fact(&self.thing, "unlocked")
    }

    /// It opens now, as far as its settings go.
    fn may_open(&self, play: &PlayState) -> bool {
        if self.ground == Some(None) && self.way().is_none() {
            return false;
        }
        match self.thing.settings.when("opens_when") {
            Some(c) => play.holds(Some(c)),
            None => self.actor.text_id == 0,
        }
    }

    /// `Actor_WorldToActorCoords`: `pos` in the door's frame (x across, z through it).
    fn local(&self, pos: Vec3) -> Vec3 {
        let (c, s) = (eng_math::cos_s(self.actor.shape_rot.y), eng_math::sin_s(self.actor.shape_rot.y));
        let d = pos - self.actor.world_pos;
        Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
    }

    /// `EnDoor_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if !self.player_is_opening && !self.may_open(play) {
            if self.actor.text_id != 0 {
                self.action = Action::WaitForCheck;
                self.actor.flags |= CHECKABLE;
            }
            return;
        }
        if self.lock_timer != 0 && !self.is_locked(play) {
            // Its other half's, or a script's, doing.
            self.lock_timer = 0;
        }
        let Some(ph) = play.player else { return };
        let Some((pp, p_yaw, swimming)) = play.actors.downcast::<Player>(ph).map(|p| (p.actor.world_pos, p.actor.shape_rot.y, p.state1 & STATE1_27 != 0)) else { return };
        let rel = self.local(pp);
        if self.player_is_opening {
            self.action = Action::Open;
            let anim = self.anims[self.open_anim as usize & 3].clone();
            // Animation_PlayOnceSetSpeed.
            let last = anim.last_frame();
            self.skel.change(anim, if swimming { 0.75 } else { 1.5 }, 0.0, last, kit_world::skelanime_std::ANIMMODE_ONCE, 0.0);
            if self.lock_timer != 0 {
                let m = play.save.map_index as usize;
                if let Some(k) = play.save.inventory.dungeon_keys.get_mut(m) {
                    *k -= 1;
                }
                play.set_thing_fact(&self.thing, "unlocked", true);
                audio_play_actor_sfx2(play, NA_SE_EV_CHAIN_KEY_UNLOCK);
            }
        } else if !play.player_in_cs_mode() {
            if rel.y.abs() < 20.0 && rel.x.abs() < 20.0 && rel.z.abs() < 50.0 {
                let mut yaw_diff = p_yaw.wrapping_sub(self.actor.shape_rot.y);
                if rel.z > 0.0 {
                    yaw_diff = (-0x8000i32 as i16).wrapping_sub(yaw_diff);
                }
                if (yaw_diff as i32).abs() < 0x3000 {
                    let keys = play.save.inventory.dungeon_keys.get(play.save.map_index as usize).copied().unwrap_or(0);
                    let me = play.cur_actor;
                    if let Some(p) = play.actors.downcast_mut::<Player>(ph) {
                        if self.lock_timer != 0 {
                            if keys <= 0 {
                                p.navi_text_id = -0x203;
                                return;
                            }
                            p.door_timer = 10;
                        }
                        p.door_type = PLAYER_DOORTYPE_HANDLE;
                        p.door_direction = if rel.z >= 0.0 { 1 } else { -1 };
                        p.door_actor = me;
                    }
                }
            }
        }
    }

    /// `EnDoor_Open`.
    fn open(&mut self, play: &mut PlayState) {
        let iron = matches!(self.thing.kind.look, DOOR_DL_FIRE_TEMPLE | DOOR_DL_SHADOW);
        // DECR(lockTimer) == 0.
        if self.lock_timer != 0 {
            self.lock_timer -= 1;
        }
        if self.lock_timer == 0 {
            if self.skel.update() {
                self.action = Action::Idle;
                self.player_is_opening = false;
            } else if self.skel.on_frame(DOOR_ANIM_OPEN_FRAMES[self.open_anim as usize & 3]) {
                audio_play_actor_sfx2(play, if iron { NA_SE_EV_IRON_DOOR_OPEN } else { NA_SE_OC_DOOR_OPEN });
                if self.skel.play_speed < 1.5 {
                    // Opened underwater.
                    let num_effects = (play.rand.zero_one() * 30.0) as i32 + 50;
                    let pos = self.actor.world_pos;
                    play.with_ss(|s| {
                        for _ in 0..num_effects {
                            s.bubble_spawn(pos, 60.0, 100.0, 50.0, 0.15);
                        }
                    });
                }
            } else if self.skel.on_frame(DOOR_ANIM_CLOSE_FRAMES[self.open_anim as usize & 3]) {
                audio_play_actor_sfx2(play, if iron { NA_SE_EV_IRON_DOOR_CLOSE } else { NA_SE_EV_DOOR_CLOSE });
            }
        }
    }
}

impl ActorImpl for EnDoor {
    fn name(&self) -> &'static str {
        "En_Door"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn opened_by_link(&mut self, open_anim: u8) {
        self.open_anim = open_anim;
        self.player_is_opening = true;
    }
    /// `EnDoor_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            // EnDoor_WaitForCheck: DOOR_CHECK_RANGE 40.
            Action::WaitForCheck => {
                if kit_world::npc::process_talk_request(&mut self.actor) {
                    self.action = Action::Check;
                } else if self.may_open(play) {
                    self.action = Action::Idle;
                    self.actor.flags &= !CHECKABLE;
                } else {
                    kit_world::npc::offer_talk(play, &self.actor, 40.0);
                }
            }
            // EnDoor_Check.
            Action::Check => {
                if kit_world::npc::textbox_is_closing(play) {
                    self.action = Action::WaitForCheck;
                }
            }
            Action::Open => self.open(play),
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }
    /// `EnDoor_Draw`: the skeleton with the side `EnDoor_OverrideLimbDraw` picks for limb 4, the one
    /// facing the camera.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let Some(skeleton) = play.assets.as_ref().and_then(|a| a.skeleton("gameplay_keep", "gDoorSkel").ok()) else { return };
        let mut side = 0;
        let bones = skeleton.pose_override(&joints.rot, |limb, _pos, rot| {
            if limb == 4 {
                // The side facing the camera.
                let to_door = eng_math::atan2_s(rs.pos.z - view.eye.z, rs.pos.x - view.eye.x);
                let j3 = joints.rot.get(3).map(|r| r[2]).unwrap_or(0);
                let rot_diff = rs.rot[1].wrapping_add(j3).wrapping_add(rot[2]).wrapping_sub(to_door);
                side = if (rot_diff as i32).abs() < 0x4000 { 0 } else { 1 };
            }
            glam::Mat4::IDENTITY
        });
        let m = kit_world::play::actor_draw_matrix(rs);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(self.thing.kind.look, side))), transform: m, bones, params: Default::default() });
        if self.lock_timer != 0 {
            kit_world::actor_ctx::actor_draw_door_lock(out, &kit_world::sys_matrix::MtxF::from_mat4(m), self.lock_timer as i32, kit_world::actor_ctx::DOORLOCK_NORMAL);
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
