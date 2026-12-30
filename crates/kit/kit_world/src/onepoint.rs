//! One-point cutscenes (`z_onepointdemo.c`): short camera shots that actors and Player start
//! (`OnePointCutscene_Init`), each on a sub camera queued in front of the camera it interrupts.
//!
//! A one-point cutscene's camera is a sub camera (`Play_CreateSubCamera`) with a `csId`, a timer
//! and a target. `OnePointCutscene_SetInfo` picks its setting and data by `csId`: most play a
//! list of `OnePointCsFull` keyframes on `CAM_SET_CS_C` (`Camera_Unique9`), the crawlspace's
//! exits a spline on `CAM_SET_CS_3` (`Camera_Demo9`), the attention cutscenes start on
//! `CAM_SET_CS_ATTENTION` (`Camera_Demo5`, which picks keyframes by where the target is), and a
//! few hold a fixed shot (`CAM_SET_FREE2`, `Camera_Unique6`). The cameras form a queue through
//! `parentCamId` and `childCamId`: the camera a cutscene interrupts is its parent, and a
//! cutscene already in front of it becomes its child and waits. When a camera's timer runs out
//! (`Camera_Finish`, at the end of `Play_Draw`), its parent becomes active again; back at the
//! main camera, Player's cutscene mode ends.
//!
//! The keyframe and spline tables are statics the game writes into as it runs (a case's
//! timer, the targets it computes from the view), so the play state keeps them
//! (`OnePointStatics`) from the pack's copy of the ROM's (`CameraData::onepoint`), and they
//! carry over scene changes, as the code segment's statics do.

use glam::Vec3;

use crate::actor_ctx::{ACTORCAT_DOOR, ActorHandle};
use crate::camera::{
    CAM_ID_MAIN, CAM_ID_NONE, CAM_ID_SUB_FIRST, CAM_MODE_FOLLOW_BOOMERANG, CAM_MODE_NORMAL, CAM_SET_CS_ATTENTION, CAM_SET_FIRE_STAIRCASE, CAM_SET_PIVOT_VERTICAL, CAM_STAT_ACTIVE, CAM_STAT_UNK3, CAM_STAT_WAIT, CamActor, CamRequest, KeyFramesRef,
    OnePointCsFull, OnePointData, VecSphGeo, cam_binang_to_deg, camera_xz_angle, diff_to_sph_geo, sph_geo_add, sph_geo_to_vec3,
};
use crate::cutscene::CutsceneCameraPoint;
use crate::play::PlayState;

// CAM_SET_* (camera.h) the one-point cutscenes use (the pack's test checks them against
// the enum).
pub const CAM_SET_FREE2: i16 = 0x22;
pub const CAM_SET_FOREST_DEFEAT_POE: i16 = 0x33;
pub const CAM_SET_CS_3: i16 = 0x2A;
pub const CAM_SET_CS_C: i16 = 0x3C;
pub const CAM_SET_TURN_AROUND: i16 = crate::camera::CAM_SET_TURN_AROUND;

/// `PLAYER_STATE1_29`, `PLAYER_STATE1_27` (`player.h`).
const PLAYER_STATE1_27: u32 = 1 << 27;
const PLAYER_STATE1_29: u32 = 1 << 29;

/// `watch`'s number, of which there's no other: as urgent as the original's gates and lifts.
pub const WATCH: i16 = 3999;

/// The one-point cutscenes' statics: `z_onepointdemo.c`'s (its data file's tables,
/// `sDisableAttention`, `sUnused`, `sPrevFrameCs1100`) and the ones `Camera_Unique9` and
/// `Camera_Demo5` keep in `z_camera_data.inc.c` (`D_8011D3AC`, `sDemo5PrevAction12Frame`,
/// `sDemo5PrevSfxFrame`, `Camera_Demo5`'s keyframe tables).
#[derive(Debug, Clone, PartialEq)]
pub struct OnePointStatics {
    pub keyframes: Vec<Vec<OnePointCsFull>>,
    pub keyframe_names: Vec<String>,
    pub points: Vec<Vec<CutsceneCameraPoint>>,
    pub point_names: Vec<String>,
    pub shorts: Vec<(String, i16)>,
    /// `sDisableAttention`, `sUnused`, `sPrevFrameCs1100`.
    pub disable_attention: bool,
    pub unused: i16,
    pub prev_frame_cs1100: i32,
    /// `D_8011D3AC` (`func_8005B198`): the category the attention camera last attended, or a
    /// keyframe's `0x8X`.
    pub d_8011d3ac: i32,
    /// `sDemo5PrevAction12Frame`, `sDemo5PrevSfxFrame`.
    pub demo5_prev_action12_frame: i32,
    pub demo5_prev_sfx_frame: i32,
    /// Where a write to a missing row goes (`kf`).
    scratch: OnePointCsFull,
}

impl OnePointStatics {
    /// The statics as the ROM starts them.
    pub fn new(d: &OnePointData) -> OnePointStatics {
        OnePointStatics {
            keyframes: d.keyframes.iter().map(|(_, v)| v.clone()).collect(),
            keyframe_names: d.keyframes.iter().map(|(n, _)| n.clone()).collect(),
            points: d.points.iter().map(|(_, v)| v.clone()).collect(),
            point_names: d.points.iter().map(|(n, _)| n.clone()).collect(),
            shorts: d.shorts.clone(),
            disable_attention: false,
            unused: -1,
            prev_frame_cs1100: -4096,
            d_8011d3ac: -1,
            demo5_prev_action12_frame: -16,
            demo5_prev_sfx_frame: -200,
            scratch: OnePointCsFull::default(),
        }
    }

    /// The keyframe table `name` (`D_801208EC`); `usize::MAX` (no rows) for a name the pack
    /// doesn't have.
    pub fn table(&self, name: &str) -> usize {
        self.keyframe_names.iter().position(|n| n == name).unwrap_or(usize::MAX)
    }

    /// The point list `name` (`sCrawlspaceAtPoints`).
    pub fn point_list(&self, name: &str) -> Option<usize> {
        self.point_names.iter().position(|n| n == name)
    }

    /// The `s16` `name` (`sCrawlspaceTimer`).
    pub fn short(&self, name: &str) -> i16 {
        self.shorts.iter().find(|(n, _)| n == name).map(|(_, v)| *v).unwrap_or(0)
    }

    /// The row a keyframe pointer points at (zeros past the table, where the C would read on).
    pub fn key_frame(&self, r: KeyFramesRef) -> OnePointCsFull {
        self.keyframes.get(r.table).and_then(|t| t.get(r.start)).copied().unwrap_or_default()
    }

    /// Row `i` of table `t`, to write (a missing row is an import error, logged; the write
    /// then goes to a scratch row nothing reads).
    pub fn kf(&mut self, t: usize, i: usize) -> &mut OnePointCsFull {
        if self.keyframes.get(t).is_some_and(|v| i < v.len()) {
            return &mut self.keyframes[t][i];
        }
        log::error!("onepoint: no keyframe table {t} row {i}");
        &mut self.scratch
    }

    /// The number of rows of table `t` (`ARRAY_COUNT`).
    pub fn len(&self, t: usize) -> i32 {
        self.keyframes.get(t).map(|v| v.len() as i32).unwrap_or(0)
    }

    /// The points of list `i` (`Camera_Demo9` reads them through `onePointCamData`'s pointers).
    pub fn points_of(&self, i: Option<usize>) -> &[CutsceneCameraPoint] {
        i.and_then(|i| self.points.get(i)).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

impl PlayState {
    /// What the camera functions read of actor `h` (`CamActor`).
    pub fn cam_actor(&self, h: ActorHandle) -> Option<CamActor> {
        match self.actors.actor(h) {
            Some(a) => Some(self.cam_actor_of(h, a)),
            None => self.player_out_of_arena.as_ref().filter(|_| Some(h) == self.player).map(|(_, c)| *c),
        }
    }

    /// `CamActor` for actor `h` given its base: an actor starting a one-point cutscene from its
    /// own update is out of the arena (docs/adr/0007-actor-ownership.md), so it passes itself.
    pub fn cam_actor_of(&self, h: ActorHandle, a: &crate::actor::Actor) -> CamActor {
        let rot = |r: crate::actor::Rot| [r.x, r.y, r.z];
        let door_yaw = self.func_800c0d34_of(h, a);
        CamActor {
            handle: h,
            category: a.category,
            alive: !a.killed,
            focus_pos: a.focus_pos,
            focus_rot: rot(a.focus_rot),
            world_pos: a.world_pos,
            world_rot: rot(a.world_rot),
            shape_rot: rot(a.shape_rot),
            screen_pos: crate::target::actor_screen_pos(self.view_proj, a),
            door_yaw,
        }
    }

    /// `func_800C0D34` (`z_play.c`): a door's yaw facing its front room, when it's a transition
    /// actor between two rooms.
    pub fn func_800c0d34(&self, h: ActorHandle) -> Option<i16> {
        self.func_800c0d34_of(h, self.actors.actor(h)?)
    }

    fn func_800c0d34_of(&self, h: ActorHandle, a: &crate::actor::Actor) -> Option<i16> {
        if a.category != ACTORCAT_DOOR {
            return None;
        }
        let [behind, front] = crate::things::between(&self.things, h, a)?;
        if behind == front {
            return None;
        }
        Some(if behind == a.room { a.shape_rot.y } else { a.shape_rot.y.wrapping_add(i16::MIN) })
    }

    /// `Play_InitCameraDataUsingPlayer` (`z_play.c`): `Camera_InitDataUsingPlayer` with Player (or the actor given
    /// for him), then `Camera_RequestSetting`.
    pub fn play_init_camera_data_using_player(&mut self, cam_id: i16, player: Option<ActorHandle>, setting: i16) -> i16 {
        let id = if cam_id == CAM_ID_NONE { self.active_cam_id } else { cam_id };
        let pv = player.and_then(|h| self.player_view_of(h));
        let d = self.data.clone();
        let is_main = id == CAM_ID_MAIN;
        let room = self.cam_room();
        let Some(c) = self.camera_mut(id) else { return -99 };
        if let Some(pv) = pv {
            let flags = c.init_player_settings(&d.camera, &pv, is_main, room);
            self.cam_globals.interface_flags = flags;
        }
        self.camera_mut(id).map(|c| c.change_setting(&d.camera, setting)).unwrap_or(-99)
    }

    /// `Play_SetCameraRoll`.
    pub fn play_set_camera_roll(&mut self, cam_id: i16, roll: i16) {
        if let Some(c) = self.camera_mut(cam_id) {
            c.roll = roll;
        }
    }

    /// `Play_ReturnToMainCam` (`z_play.c`): back to the main camera, clearing `cam_id` and any other sub
    /// camera; with a time, through the 1020 cutscene's return.
    pub fn play_return_to_main_cam(&mut self, cam_id: i16, arg2: i16) {
        let id = if cam_id == CAM_ID_NONE { self.active_cam_id } else { cam_id };
        self.clear_camera(id);
        for i in CAM_ID_SUB_FIRST..crate::camera::NUM_CAMS as i16 {
            if self.camera(i).is_some() {
                log::error!("camera control: error: return to main, other camera left. {i} cleared!!");
                self.clear_camera(i);
            }
        }
        if arg2 <= 0 {
            self.change_camera_status(CAM_ID_MAIN, CAM_STAT_ACTIVE);
            self.game_camera.child_cam_id = CAM_ID_MAIN;
            self.game_camera.parent_cam_id = CAM_ID_MAIN;
        } else {
            self.onepoint_cutscene_init(1020, arg2, None, CAM_ID_MAIN);
        }
    }

    /// `play->cameraPtrs[id]->childCamId`.
    pub fn cam_child(&self, id: i16) -> i16 {
        self.camera(id).map(|c| c.child_cam_id).unwrap_or(CAM_ID_MAIN)
    }
    fn cam_parent(&self, id: i16) -> i16 {
        self.camera(id).map(|c| c.parent_cam_id).unwrap_or(CAM_ID_MAIN)
    }

    /// `OnePointCutscene_SetAsChild`: `new` goes in front of `parent`; returns the camera that
    /// was there.
    pub fn onepoint_set_as_child(&mut self, new: i16, parent: i16) -> i16 {
        let prev = self.cam_child(parent);
        if let Some(c) = self.camera_mut(new) {
            c.parent_cam_id = parent;
        }
        if let Some(c) = self.camera_mut(parent) {
            c.child_cam_id = new;
        }
        prev
    }

    /// `OnePointCutscene_RemoveCamera`: takes `sub` out of the queue and clears it; returns its
    /// parent if it was the active camera, else `CAM_ID_NONE`.
    pub fn onepoint_remove_camera(&mut self, sub: i16) -> i16 {
        let (child, parent) = (self.cam_child(sub), self.cam_parent(sub));
        if self.cam_parent(child) == sub
            && let Some(c) = self.camera_mut(child)
        {
            c.parent_cam_id = parent;
        }
        if self.cam_child(parent) == sub
            && let Some(c) = self.camera_mut(parent)
        {
            c.child_cam_id = child;
        }
        let next = if self.active_cam_id == sub { parent } else { CAM_ID_NONE };
        if let Some(c) = self.camera_mut(sub) {
            c.parent_cam_id = CAM_ID_MAIN;
            c.child_cam_id = CAM_ID_MAIN;
            c.timer = -1;
        }
        self.clear_camera(sub);
        next
    }

    /// `OnePointCutscene_Init`: a sub camera for one-point cutscene `cs_id`, lasting `timer`,
    /// about `actor`, in front of `parent` (`CAM_ID_NONE`: the active camera) in the queue; the
    /// lower priority cutscenes (`csId / 100`) in front of it go. Returns the camera, or
    /// `CAM_ID_NONE` when there's none free.
    pub fn onepoint_cutscene_init(&mut self, cs_id: i16, timer: i16, actor: Option<CamActor>, parent: i16) -> i16 {
        let parent = if parent == CAM_ID_NONE { self.active_cam_id } else { parent };
        let sub = self.create_sub_camera();
        if sub == CAM_ID_NONE {
            log::error!("onepoint demo: error: too many cameras ... give up! type={cs_id}");
            return CAM_ID_NONE;
        }
        // Inserts the cutscene camera into the queue in front of the parent.
        let child = self.cam_child(parent);
        let mut sub_status = CAM_STAT_ACTIVE;
        if child >= CAM_ID_SUB_FIRST {
            self.onepoint_set_as_child(child, sub);
            sub_status = CAM_STAT_WAIT;
        } else {
            crate::interface::change_alpha(&mut self.save, 2);
        }
        self.onepoint_set_as_child(sub, parent);
        let view = self.view;
        if let Some(c) = self.camera_mut(sub) {
            c.timer = timer;
            c.target = actor.map(|a| a.handle);
            c.at = view.at;
            c.eye = view.eye;
            c.fov = view.fov;
            c.cs_id = cs_id;
        }
        self.change_camera_status(parent, if parent == CAM_ID_MAIN { CAM_STAT_UNK3 } else { CAM_STAT_WAIT });
        self.onepoint_cutscene_set_info(sub, cs_id, actor, timer);
        self.change_camera_status(sub, sub_status);
        log::debug!("onepoint camera[{sub}]: {cs_id}, timer {timer}, parent {parent}");

        // Removes all lower priority cutscenes in front of this one from the queue.
        let mut cur = sub;
        let mut next = self.cam_child(sub);
        while next >= CAM_ID_SUB_FIRST {
            let next_cs = self.camera(next).map(|c| c.cs_id).unwrap_or(0);
            let this_cs = self.camera(sub).map(|c| c.cs_id).unwrap_or(0);
            if next_cs / 100 < this_cs / 100 {
                log::debug!("onepointdemo camera[{next}]: killed 'coz low priority ({next_cs} < {this_cs})");
                if next_cs != 5010 {
                    next = self.onepoint_remove_camera(next);
                    if next != CAM_ID_NONE {
                        self.change_camera_status(next, CAM_STAT_ACTIVE);
                    }
                } else {
                    cur = next;
                    self.onepoint_end_cutscene(next);
                }
            } else {
                cur = next;
            }
            next = self.cam_child(cur);
        }
        sub
    }

    /// A shot that no table of the original's has: from `eye` towards `at` for `timer` updates, Link held meanwhile
    /// as the original's own hold him, and everything else going on. Whether there was a camera free.
    pub fn watch(&mut self, eye: Vec3, at: Vec3, timer: i16) -> bool {
        // One shot after another: the same camera, so that nothing else shows in between.
        let same = self.camera(self.active_cam_id).is_some_and(|c| c.cs_id == WATCH);
        let sub = if same { self.active_cam_id } else { self.onepoint_cutscene_init(WATCH, timer, None, CAM_ID_NONE) };
        if sub == CAM_ID_NONE {
            return false;
        }
        self.camera_change_setting(sub, CAM_SET_FREE2);
        self.camera_set_at_eye(sub, at, eye);
        if let Some(c) = self.camera_mut(sub) {
            c.timer = timer;
            c.roll = 0;
            c.fov = 60.0;
        }
        self.player_set_cs_action(self.player, 8);
        true
    }

    /// `OnePointCutscene_EndCutscene`: the camera's timer to 0 (5 for an attention cutscene),
    /// so `Camera_Finish` ends it.
    pub fn onepoint_end_cutscene(&mut self, sub: i16) -> i16 {
        let sub = if sub == CAM_ID_NONE { self.active_cam_id } else { sub };
        if let Some(c) = self.camera_mut(sub) {
            log::debug!("onepointdemo camera[{sub}]: delete timer={} next={}", c.timer, c.parent_cam_id);
            c.timer = if c.cs_id == 5010 { 5 } else { 0 };
        }
        sub
    }

    /// `OnePointCutscene_Attention`: an attention cutscene (5010) on `actor`, queued after the
    /// attention cutscenes on actors of higher categories; none for a category already queued.
    pub fn onepoint_attention(&mut self, actor: CamActor) -> i16 {
        if self.onepoint.disable_attention {
            log::debug!("actor attention demo camera: canceled by other camera");
            return CAM_ID_NONE;
        }
        self.onepoint.unused = -1;
        if self.game_camera.mode == CAM_MODE_FOLLOW_BOOMERANG {
            let d = self.data.clone();
            self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
            self.camera_sfx();
        }
        let category = actor.category;
        // The first attention cutscene on an actor of a lower category, or the first other
        // cutscene after at least one attention cutscene.
        let mut parent = CAM_ID_MAIN;
        let mut last_higher_cat: i32 = -1;
        loop {
            let child = self.cam_child(parent);
            if child == CAM_ID_MAIN {
                break;
            }
            let Some(c) = self.camera(child) else {
                // parentCam = NULL: the loop ends with it.
                break;
            };
            parent = child;
            if c.setting != CAM_SET_CS_ATTENTION {
                if last_higher_cat == -1 {
                    continue;
                }
                break;
            }
            let target_cat = c.target.and_then(|t| self.actors.actor(t)).map(|a| a.category as i32).unwrap_or(-1);
            if category as i32 > target_cat {
                break;
            }
            last_higher_cat = target_cat;
        }
        let parent_cam_id = if last_higher_cat == -1 { CAM_ID_MAIN } else { parent };
        use crate::actor_ctx::*;
        let timer = match category {
            ACTORCAT_SWITCH | ACTORCAT_BG | ACTORCAT_PLAYER | ACTORCAT_PROP | ACTORCAT_DOOR => 30,
            ACTORCAT_NPC | ACTORCAT_ITEMACTION | ACTORCAT_CHEST => 100,
            _ => {
                log::debug!("actor attention demo camera: {}: unkown part of actor {category}", self.gameplay_frames);
                30
            }
        };
        if category as i32 == last_higher_cat {
            return CAM_ID_NONE;
        }
        let sub = self.onepoint_cutscene_init(5010, timer, Some(actor), parent_cam_id);
        if sub == CAM_ID_NONE {
            log::error!("actor attention demo: give up!");
            return CAM_ID_NONE;
        }
        if let Some(c) = self.camera_mut(sub) {
            c.data1 = crate::audio::sfx::NA_SE_SY_CORRECT_CHIME;
        }
        sub
    }

    /// `OnePointCutscene_AttentionSetSfx`.
    pub fn onepoint_attention_set_sfx(&mut self, actor: CamActor, sfx_id: u16) -> i16 {
        let sub = self.onepoint_attention(actor);
        if sub != CAM_ID_NONE
            && let Some(c) = self.camera_mut(sub)
        {
            c.data1 = sfx_id;
        }
        sub
    }

    /// `OnePointCutscene_CheckForCategory`: an attention cutscene queued on an actor of
    /// `category`.
    pub fn onepoint_check_for_category(&self, category: usize) -> bool {
        let mut cam = CAM_ID_MAIN;
        loop {
            let child = self.cam_child(cam);
            if child == CAM_ID_MAIN {
                return false;
            }
            let Some(c) = self.camera(child) else { return false };
            if c.setting != CAM_SET_CS_ATTENTION {
                return false;
            }
            if c.target.and_then(|t| self.actors.actor(t)).map(|a| a.category) == Some(category) {
                return true;
            }
            cam = child;
        }
    }

    /// `func_8005B198`: `D_8011D3AC`.
    pub fn func_8005b198(&self) -> i32 {
        self.onepoint.d_8011d3ac
    }

    /// `Camera_Finish` (`z_camera.c`, at the end of `Play_Draw` for the active camera): when the
    /// camera's timer is 0, its parent becomes active again and the camera goes; back at the
    /// main camera, Player's cutscene ends.
    pub fn camera_finish(&mut self, id: i16) {
        let Some(c) = self.camera(id) else { return };
        if c.timer != 0 {
            return;
        }
        let (parent, child, cs_id, cam_id) = (c.parent_cam_id, c.child_cam_id, c.cs_id, c.cam_id);
        self.change_camera_status(parent, CAM_STAT_ACTIVE);
        if parent == CAM_ID_MAIN && cs_id != 0 {
            let cs_mode = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).map(|p| p.cs_mode()).unwrap_or(0);
            if let Some(ph) = self.player {
                if let Some(a) = self.actors.actor_mut(ph) {
                    a.freeze_timer = 0;
                }
                if let Some(p) = self.actors.get_mut(ph).and_then(|p| p.as_player_mut()) {
                    p.change_state_flags1(0, PLAYER_STATE1_29);
                }
                if cs_mode != 0 {
                    self.player_set_cs_action_with_halted_actors(Some(ph), 7);
                    log::debug!("camera: player demo end!!");
                }
            }
            self.game_camera.state_flags |= 8;
        }
        if self.cam_parent(child) == cam_id
            && let Some(c) = self.camera_mut(child)
        {
            c.parent_cam_id = parent;
        }
        if self.cam_child(parent) == cam_id
            && let Some(c) = self.camera_mut(parent)
        {
            c.child_cam_id = child;
        }
        if self.camera(parent).is_some_and(|c| c.cam_id == CAM_ID_MAIN) {
            self.game_camera.reset_anim();
        }
        if let Some(c) = self.camera_mut(id) {
            c.child_cam_id = CAM_ID_MAIN;
            c.parent_cam_id = CAM_ID_MAIN;
            c.timer = -1;
        }
        // play->envCtx.fillScreen = false.
        self.transition.screen_fill = None;
        self.clear_camera(cam_id);
    }

    /// Applies what camera `id`'s update did to the rest of play (`CamRequest`), in order.
    pub fn apply_cam_requests(&mut self, id: i16) {
        let Some(reqs) = self.camera_mut(id).map(|c| std::mem::take(&mut c.requests)) else { return };
        for r in reqs {
            match r {
                CamRequest::PlayerCsMode { actor, mode, door } => {
                    if door {
                        self.player_set_cs_action_with_halted_actors(actor, mode);
                    } else {
                        self.player_set_cs_action(actor, mode);
                    }
                }
                CamRequest::PlayerPos { x, z, y } => {
                    if let Some(a) = self.player.and_then(|h| self.actors.actor_mut(h)) {
                        a.world_pos.x = x;
                        a.world_pos.z = z;
                        if let Some(y) = y {
                            a.world_pos.y = y;
                        }
                    }
                }
                CamRequest::PlayerFreeze { timer } => {
                    if let Some(ph) = self.player {
                        if let Some(p) = self.actors.get_mut(ph).and_then(|p| p.as_player_mut()) {
                            p.change_state_flags1(PLAYER_STATE1_29, 0);
                        }
                        if let Some(a) = self.actors.actor_mut(ph) {
                            a.freeze_timer = timer as u16;
                        }
                    }
                }
                CamRequest::CopyTo { dest, at, eye, fov, roll } => {
                    let (d, player_pos) = (self.data.clone(), self.player.and_then(|h| self.actors.actor(h)).map(|a| a.world_pos).unwrap_or(Vec3::ZERO));
                    if let Some(c) = self.camera_mut(dest) {
                        c.copy_from_values(&d.camera, at, eye, fov, roll, player_pos);
                    }
                }
                CamRequest::ChangeModeFlags { cam, mode, flags } => {
                    let d = self.data.clone();
                    if let Some(c) = self.camera_mut(cam) {
                        c.change_mode_flags(&d.camera, mode, flags);
                    }
                    self.camera_sfx();
                }
                CamRequest::OnePointInit { cs_id, timer, parent } => {
                    self.onepoint_cutscene_init(cs_id, timer, None, parent);
                }
                CamRequest::UnderwaterLights(Some(index)) => self.env_ctx.enable_underwater_lights(&mut self.env_statics, index),
                CamRequest::UnderwaterLights(None) => self.env_ctx.disable_underwater_lights(&self.env_statics),
                CamRequest::ExtraFilter(filter) => self.audio.set_extra_filter(filter),
                CamRequest::ViewDistortion { orientation, scale, speed } => {
                    self.view_distortion.set_orientation(orientation);
                    self.view_distortion.set_scale(scale);
                    self.view_distortion.set_speed(speed);
                }
                CamRequest::ViewClearDistortion => self.view_distortion.clear(),
            }
        }
    }

    /// `player->actor.shape.rot.y = player->actor.world.rot.y = player->yaw = yaw`.
    fn player_face(&mut self, player: Option<ActorHandle>, yaw: i16) {
        let Some(h) = player else { return };
        if let Some(a) = self.actors.actor_mut(h) {
            a.shape_rot.y = yaw;
            a.world_rot.y = yaw;
        }
        if let Some(p) = self.actors.get_mut(h).and_then(|p| p.as_player_mut()) {
            p.set_yaw(yaw);
        }
    }

    /// `OnePointCutscene_SetInfo`: the camera's setting and data for `cs_id`.
    ///
    /// Ported: the cutscenes of the scenes played so far and Phase 6's Deku Tree, and the
    /// generic ones Player, `z_play.c` and the cameras start (1000, 1010, 1020, 1030, 1100, 3010,
    /// 3020, 3040, 3140, 4500, 4510, 5000, 5010, 5110, 5120, 9500, 9601, 9602, 9703, 9704, 9705, 9806, 9908;
    /// Phase 10's 3050, 3060, 3065, 3380, 4180, 4210, 4220, 4221, 8603, 8604; Phase 11's 4100, 4110, 3100, 2260, 2270 and 2280; the Forest Temple's 3150 to 3240, 3260,
    /// 3261 and 6010; the Fire Temple's 3290 and 3310 to 3360, Death Mountain's 4190 and 4200; the Water Temple's 3120 and 3130;
    /// the Shadow Temple's 3390 and 3400, the Well's 6001; the Spirit Temple's 3410 and 3430 to 3450, the desert's 4150 to 4170; Ganon's Castle's 4020 to 4022; the collapsing tower's 4000, 4010 and 4011;
    /// Castle Town's games' 8002 and 8010; the Forest Stage's 2220, 2230, 2340 and 2350). The
    /// others are logged as the C logs an unknown number (the camera keeps `Camera_Init`'s
    /// `CAM_SET_FREE0`).
    pub fn onepoint_cutscene_set_info(&mut self, sub: i16, cs_id: i16, actor: Option<CamActor>, timer: i16) -> i32 {
        let child = self.cam_child(sub);
        let main = self.game_camera.clone();
        let player = self.player;
        let view = self.view;
        let frames = self.gameplay_frames;
        let set_cs_info = |play: &mut PlayState, name: &str, cnt: i32| {
            let t = play.onepoint.table(name);
            if let Some(c) = play.camera_mut(sub) {
                c.cs_info.key_frames = Some(KeyFramesRef { table: t, start: 0 });
                c.cs_info.key_frame_cnt = cnt;
            }
        };
        match cs_id {
            1020 => {
                let timer = timer.max(20);
                let t = self.onepoint.table("D_801208EC");
                {
                    let k = self.onepoint.kf(t, 0);
                    k.at_target_init = view.at;
                    k.eye_target_init = view.eye;
                    k.fov_target_init = view.fov;
                }
                let k = self.onepoint.kf(t, 1);
                k.at_target_init = main.at;
                k.eye_target_init = main.eye;
                k.fov_target_init = main.fov;
                k.timer_init = timer - 1;
                k.lerp_step_scale = 1.0 / (0.5 * timer as f32);
                if let Some(c) = self.camera_mut(sub) {
                    c.timer = timer + 1;
                }
                set_cs_info(self, "D_801208EC", 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            1030 => {
                let t = self.onepoint.table("D_80120964");
                {
                    let k = self.onepoint.kf(t, 0);
                    k.at_target_init = view.at;
                    k.eye_target_init = view.eye;
                    k.fov_target_init = view.fov;
                }
                let sp_d0 = diff_to_sph_geo(main.at, main.eye);
                let k = self.onepoint.kf(t, 1);
                k.eye_target_init.y = cam_binang_to_deg(sp_d0.yaw);
                k.timer_init = timer - 1;
                set_cs_info(self, "D_80120964", 2);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            5000 => {
                let Some(a) = actor.map(|a| a.focus_pos) else { return 0 };
                let t = self.onepoint.table("D_801209B4");
                {
                    self.onepoint.kf(t, 0).at_target_init = view.at;
                    self.onepoint.kf(t, 1).at_target_init = view.at;
                    self.onepoint.kf(t, 0).eye_target_init = view.eye;
                    self.onepoint.kf(t, 0).fov_target_init = view.fov;
                    self.onepoint.kf(t, 2).fov_target_init = view.fov;
                }
                let mut sp_d0 = diff_to_sph_geo(a, main.at);
                sp_d0.r = main.dist;
                let at1 = self.onepoint.kf(t, 1).at_target_init;
                let k = self.onepoint.kf(t, 1);
                k.eye_target_init = sph_geo_add(at1, sp_d0);
                k.at_target_init.y += 20.0;
                set_cs_info(self, "D_801209B4", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            5010 => {
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_ATTENTION);
                self.camera_set_at_eye(sub, main.at, main.eye);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                }
            }
            9500 => {
                set_cs_info(self, "D_80120A54", 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3120 => {
                // The Water Temple's water going to a level (Bg_Mizu_Water): D_80121954's row by the
                // timer (-101 the third floor's, -102 the second's, -103 the first's), 100 frames,
                // Player held (PLAYER_CSACTION_8).
                let t = self.onepoint.table("D_80121954");
                if let Some(c) = self.camera_mut(sub) {
                    c.cs_info.key_frames = Some(KeyFramesRef { table: t, start: (-(timer as i32 + 101)).max(0) as usize * 2 });
                    c.cs_info.key_frame_cnt = 2;
                    c.timer = 100;
                    c.state_flags |= 1 << 1; // CAM_STATE_CHECK_WATER
                }
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3130 => {
                // Ruto in the Water Temple (En_Ru2), Player held, through the water.
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_80121A44", 12);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                if let Some(c) = self.camera_mut(sub) {
                    c.state_flags |= 1 << 1; // CAM_STATE_CHECK_WATER
                }
            }
            4510 => {
                let Some(a) = actor.map(|a| a.world_pos) else { return 0 };
                let py = self.player_view().map(|p| p.pos.y).unwrap_or(0.0);
                let t = self.onepoint.table("D_8012133C");
                let k = self.onepoint.kf(t, 0);
                k.eye_target_init = a;
                k.eye_target_init.y = py + 40.0;
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_8012133C", 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4500 => {
                let Some((focus, focus_rot)) = actor.map(|a| (a.focus_pos, a.focus_rot)) else { return 0 };
                let mut sp_c0 = focus;
                // OnePointCutscene_RaycastDown: BgCheck_EntityRaycastDown3.
                sp_c0.y = self.col.entity_raycast_down(sp_c0).0 + 40.0;
                let sp_d0 = VecSphGeo { r: 150.0, yaw: focus_rot[1], pitch: 0x3E8 };
                let sp_b4 = sph_geo_add(sp_c0, sp_d0);
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                self.player_set_cs_action_with_halted_actors(None, 8);
                let sub_child = if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 50.0;
                    c.child_cam_id
                } else {
                    CAM_ID_MAIN
                };
                if sub_child != CAM_ID_MAIN {
                    self.onepoint_end_cutscene(sub_child);
                }
            }
            1010 => {
                let Some(cc) = self.camera(child).cloned() else { return 0 };
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, cc.at, cc.eye);
                self.camera_set_fov(sub, cc.fov);
                self.play_set_camera_roll(sub, cc.roll);
            }
            // The owl's talk (En_Owl's EnOwl_CheckInitTalk): D_80122E44[timer & 1], its first
            // at raised by the owl's height over Link, its sixth the main camera's at.
            8700 => {
                let Some(a) = actor.map(|a| a.focus_pos) else { return 0 };
                let Some(pf) = self.player_view().map(|p| p.focus_pos) else { return 0 };
                let t = self.onepoint.table("D_80122E44");
                let base = (timer & 1) as usize * 7;
                self.onepoint.kf(t, base).at_target_init.y = ((a.y - pf.y) / 10.0) + 90.0;
                self.onepoint.kf(t, base + 5).at_target_init = main.at;
                if let Some(c) = self.camera_mut(sub) {
                    c.cs_info.key_frames = Some(KeyFramesRef { table: t, start: base });
                    c.cs_info.key_frame_cnt = 7;
                }
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            9601 | 9602 => {
                self.camera_change_setting(sub, CAM_SET_CS_3);
                let prev = main.prev_setting;
                self.camera_change_setting(CAM_ID_MAIN, prev);
                let (at, eye) = if cs_id == 9601 { ("sCrawlspaceAtPoints", "sCrawlspaceForwardsEyePoints") } else { ("sCrawlspaceAtPoints", "sCrawlspaceBackwardsEyePoints") };
                let action = self.onepoint.short("sCrawlspaceActionParam") | 0x1000;
                let init_timer = self.onepoint.short("sCrawlspaceTimer");
                let (at, eye) = (self.onepoint.point_list(at), self.onepoint.point_list(eye));
                if let Some(c) = self.camera_mut(sub) {
                    c.set_cs_cam_points(action, init_timer, at, eye);
                }
            }
            3040 => {
                self.player_set_cs_action_with_halted_actors(None, 8);
                let t = self.onepoint.table("D_8012151C");
                self.onepoint.kf(t, 0).timer_init = timer - 1;
                set_cs_info(self, "D_8012151C", 2);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3020 => {
                let t = self.onepoint.table("D_8012156C");
                self.onepoint.kf(t, 1).timer_init = timer - 1;
                if frames & 1 != 0 {
                    for i in 0..2 {
                        let k = self.onepoint.kf(t, i);
                        k.at_target_init.x = -k.at_target_init.x;
                        k.eye_target_init.x = -k.eye_target_init.x;
                    }
                }
                let temp_rand = self.rand.zero_one() * 15.0;
                self.onepoint.kf(t, 0).eye_target_init.x += temp_rand;
                self.onepoint.kf(t, 1).eye_target_init.x += temp_rand;
                set_cs_info(self, "D_8012156C", 2);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                self.player_set_cs_action_with_halted_actors(None, 8);
            }
            3010 => {
                let t = self.onepoint.table("D_801215BC");
                self.onepoint.kf(t, 0).timer_init = timer;
                set_cs_info(self, "D_801215BC", 1);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            9703 => {
                // Door_Warp1's child warp: from the view, in close round Link, then up with him.
                let t = self.onepoint.table("D_80123894");
                {
                    let k = self.onepoint.kf(t, 0);
                    k.at_target_init = view.at;
                    k.eye_target_init = view.eye;
                    k.fov_target_init = view.fov;
                }
                if self.save.adult {
                    // LINK_IS_ADULT.
                    let k = self.onepoint.kf(t, 1);
                    k.at_target_init.y = 60.0;
                    k.eye_target_init.y = 52.0;
                }
                set_cs_info(self, "D_80123894", 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            9704 => {
                // Door_Warp1's adult warp: from the view to 78 up and 200 in front of it.
                let t = self.onepoint.table("D_8012390C");
                {
                    let k = self.onepoint.kf(t, 0);
                    k.at_target_init = view.at;
                    k.eye_target_init = view.eye;
                    k.fov_target_init = view.fov;
                }
                set_cs_info(self, "D_8012390C", 2);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            9705 => {
                // Door_Warp1's Ruto warp: as 9703's, from the other side (no adult change).
                let t = self.onepoint.table("D_8012395C");
                {
                    let k = self.onepoint.kf(t, 0);
                    k.at_target_init = view.at;
                    k.eye_target_init = view.eye;
                    k.fov_target_init = view.fov;
                }
                set_cs_info(self, "D_8012395C", 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3140 => {
                let t = self.onepoint.table("D_80121C24");
                let k = self.onepoint.kf(t, 0);
                k.at_target_init = view.at;
                k.eye_target_init = view.eye;
                k.fov_target_init = view.fov;
                set_cs_info(self, "D_80121C24", 7);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            1100 => {
                let temp_diff = frames as i32 - self.onepoint.prev_frame_cs1100;
                if !(-3600..=3600).contains(&temp_diff) {
                    set_cs_info(self, "D_80123074", 5);
                } else {
                    if frames & 1 != 0 {
                        let t = self.onepoint.table("D_8012313C");
                        let k = self.onepoint.kf(t, 0);
                        k.roll_target_init = k.roll_target_init.wrapping_neg();
                        k.at_target_init.y = -k.at_target_init.y;
                        k.eye_target_init.y = -k.eye_target_init.y;
                        let k = self.onepoint.kf(t, 1);
                        k.at_target_init.y = -k.at_target_init.y;
                    }
                    set_cs_info(self, "D_8012313C", 3);
                }
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                self.onepoint.prev_frame_cs1100 = frames as i32;
            }
            9806 => {
                if let Some(c) = self.camera_mut(sub) {
                    c.timer = -99;
                }
                if self.cam_is_not_fixed() {
                    self.play_init_camera_data_using_player(sub, player, CAM_SET_TURN_AROUND);
                    if let Some(c) = self.camera_mut(sub) {
                        c.data2 = 0xC;
                    }
                } else {
                    self.copy_camera(sub, CAM_ID_MAIN);
                    self.camera_change_setting(sub, CAM_SET_FREE2);
                }
            }
            9908 => {
                if self.cam_is_not_fixed() {
                    let t = self.onepoint.table("D_801231B4");
                    let z = if !self.save.adult { 100.0 } else { 120.0 };
                    self.onepoint.kf(t, 0).eye_target_init.z = z;
                    self.onepoint.kf(t, 1).eye_target_init.z = z;
                    let state1 = self.player_view().map(|p| p.state1).unwrap_or(0);
                    if state1 & PLAYER_STATE1_27 != 0 {
                        self.onepoint.kf(t, 2).at_target_init.z = 0.0;
                    }
                    let Some((pos, shape_yaw)) = self.player_view().map(|p| (p.pos, p.shape_yaw)) else { return 0 };
                    let mut sp_d0 = diff_to_sph_geo(pos, main.at);
                    sp_d0.yaw = sp_d0.yaw.wrapping_sub(shape_yaw);
                    self.onepoint.kf(t, 3).at_target_init = sph_geo_to_vec3(sp_d0);
                    let mut sp_d0 = diff_to_sph_geo(pos, main.eye);
                    sp_d0.yaw = sp_d0.yaw.wrapping_sub(shape_yaw);
                    let k = self.onepoint.kf(t, 3);
                    k.eye_target_init = sph_geo_to_vec3(sp_d0);
                    k.fov_target_init = main.fov;
                    k.timer_init = timer - 50;
                    set_cs_info(self, "D_801231B4", 4);
                } else {
                    let t = self.onepoint.table("D_80123254");
                    self.onepoint.kf(t, 1).timer_init = timer - 1;
                    self.onepoint.kf(t, 0).fov_target_init = main.fov;
                    for i in 0..2 {
                        let k = self.onepoint.kf(t, i);
                        k.at_target_init = main.at;
                        k.eye_target_init = main.eye;
                    }
                    set_cs_info(self, "D_80123254", 2);
                }
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            1000 => {
                let t = self.onepoint.table("D_801232A4");
                let k = self.onepoint.kf(t, 0);
                k.at_target_init = view.at;
                k.eye_target_init = view.eye;
                k.fov_target_init = view.fov;
                set_cs_info(self, "D_801232A4", 1);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4000 => {
                // The collapsing tower's gates (En_Zl3): four keyframes on Zelda and Link, Player
                // held (PLAYER_CSACTION_1) by their init fields.
                set_cs_info(self, "D_8012345C", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4010 => {
                // The Stalfos come (En_Zl3): Player steps in (PLAYER_CSACTION_5), then is held.
                set_cs_info(self, "D_801234FC", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4011 => {
                // And are beaten (En_Zl3).
                set_cs_info(self, "D_801235C4", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            5110 => {
                let t = self.onepoint.table("D_801239D4");
                self.onepoint.kf(t, 1).timer_init = 10;
                set_cs_info(self, "D_801239D4", 3);
                // Play_InitCameraDataUsingPlayer with the actor as Player.
                self.play_init_camera_data_using_player(sub, actor.map(|a| a.handle), CAM_SET_CS_C);
            }
            2290 => {
                // The cuccos' attack (En_Niw). Player's rideActor's freezeTimer = 180: no horse is
                // ported, so Player rides nothing.
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_80121224", 6);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4140 => {
                // The Lost Woods' target scrub comes up (En_Dnt_Nomal): six keyframes in world
                // space, then the main camera back to normal.
                set_cs_info(self, "D_801227B4", 6);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.camera_sfx();
            }
            2220 | 2340 | 2350 => {
                // The Forest Stage (En_Dnt_Demo): the audience looked over (2220, eight keyframes round
                // a scrub), the leader coming up (2340, three) and their attack (2350, three); a quake
                // on the sub camera (QUAKE_TYPE_5, speed 400) but for the attack.
                let (name, n, quake) = match cs_id {
                    2220 => ("D_80120E64", 8, Some(280)),
                    2340 => ("D_80121094", 3, Some(60)),
                    _ => ("D_8012110C", 3, None),
                };
                set_cs_info(self, name, n);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                if let Some(duration) = quake {
                    let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_5);
                    self.quake_set_speed(i, 400);
                    self.quake_set_perturbations(i, 2, 2, 50, 0);
                    self.quake_set_duration(i, duration);
                }
            }
            2230 => {
                // The scrubs' leader out of the ground to Link (En_Dnt_Jiji): six keyframes, the first
                // and third eyes on Link's other side south of z 1000 (kept turned from then on, the
                // table a static).
                let t = self.onepoint.table("D_80120FA4");
                if self.player_view().is_some_and(|p| p.pos.z < 1000.0) {
                    for i in [0, 2] {
                        let k = self.onepoint.kf(t, i);
                        k.eye_target_init.x = -k.eye_target_init.x;
                    }
                }
                set_cs_info(self, "D_80120FA4", 6);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            2210 => {
                // The rain grows a bean's plant (Obj_Bean): Link seen from the plant's far side, then
                // the plant from his.
                let to = match (self.player_view(), actor) {
                    (Some(p), Some(a)) => diff_to_sph_geo(p.pos, a.world_pos).yaw,
                    _ => 0,
                };
                let t = self.onepoint.table("D_801213B4");
                let yaw = cam_binang_to_deg(to);
                for i in 0..3 {
                    self.onepoint.kf(t, i).eye_target_init.y = yaw;
                }
                self.onepoint.kf(t, 2).at_target_init.y = yaw;
                // @bug (game): meant to look from either side, but never below 0; the call still counts.
                if self.rand.zero_one() < 0.0 {
                    let k = self.onepoint.kf(t, 3);
                    k.eye_target_init.x = -k.eye_target_init.x;
                }
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_801213B4", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4175 => {
                // Talon runs home from the castle (En_Ta): four keyframes, Player held
                // (PLAYER_CSACTION_1, then 8) by their init fields.
                set_cs_info(self, "D_8012147C", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            5120 => {
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_80121314", 1);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4180 => {
                // The Death Mountain Trail boulder (Bg_Spot16_Bombstone): a fixed shot of the
                // cavern's mouth, Player held (PLAYER_CSACTION_8).
                let sp_c0 = Vec3::new(-1881.0, 766.0, -330.0);
                let sp_b4 = Vec3::new(-1979.0, 703.0, -269.0);
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 6;
                    c.fov = 75.0;
                }
                self.player_set_cs_action_with_halted_actors(None, 8);
            }
            4210 => {
                // Goron City's urn spinning wild (Bg_Spot18_Basket): Player frozen for the
                // cutscene, one keyframe, a quake on the sub camera to its last 80 frames.
                if let Some(a) = player.and_then(|h| self.actors.actor_mut(h)) {
                    a.freeze_timer = timer as u16;
                }
                set_cs_info(self, "D_80122C14", 1);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 12000);
                self.quake_set_perturbations(i, 0, 1, 100, 0);
                self.quake_set_duration(i, timer - 80);
            }
            4220 => {
                // Goron City's urn starts turning (Bg_Spot18_Basket): one keyframe from the side
                // Link is on (z < -15: D_80122C3C, else D_80122C64), Player held
                // (PLAYER_CSACTION_1), a quake on the sub camera.
                let z = self.player_view().map(|p| p.pos.z).unwrap_or(0.0);
                set_cs_info(self, if z < -15.0 { "D_80122C3C" } else { "D_80122C64" }, 1);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                self.player_set_cs_action(player, 1);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 12000);
                self.quake_set_perturbations(i, 0, 1, 10, 0);
                self.quake_set_duration(i, timer - 10);
            }
            4221 => {
                // Darunia's door sliding aside for an adult (Bg_Spot18_Shutter): one keyframe,
                // Player held (PLAYER_CSACTION_8).
                set_cs_info(self, "D_80122C8C", 1);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3050 => {
                // Dodongo's Cavern's falling stairs (Bg_Ddan_Kd): a spline down the stairs to
                // the floor by room 2's wall (D_8012013C the at's, D_8012021C the eye's, 14
                // points), D_80120300 (210) frames, action D_80120304 (0) | 0x2000 (1020, the
                // return to Link, after it), Player held (PLAYER_CSACTION_5) with the actors.
                self.camera_change_setting(sub, CAM_SET_CS_3);
                self.player_set_cs_action_with_halted_actors(None, 5);
                let (at, eye) = (self.onepoint.point_list("D_8012013C"), self.onepoint.point_list("D_8012021C"));
                let action = self.onepoint.short("D_80120304") | 0x2000;
                let init_timer = self.onepoint.short("D_80120300");
                if let Some(c) = self.camera_mut(sub) {
                    c.set_cs_cam_points(action, init_timer, at, eye);
                }
                // OOT_VERSION >= PAL_1_0: the chime.
                self.audio.play_sfx_centered(crate::audio::sfx::NA_SE_SY_CORRECT_CHIME);
                // The main camera put at the splines' second-to-last points (D_801202FC 13: index
                // 11), so 1020 returns from there.
                let n = self.onepoint.short("D_801202FC") as usize;
                let v = |p: &CutsceneCameraPoint| Vec3::new(p.pos[0] as f32, p.pos[1] as f32, p.pos[2] as f32);
                if let (Some(a), Some(e)) = (at, eye) {
                    let (pa, pe) = (self.onepoint.points[a][n - 2], self.onepoint.points[e][n - 2]);
                    self.game_camera.at = v(&pa);
                    self.game_camera.eye = v(&pe);
                    // The C moves each list's point n - 3 halfway to point n - 2 in its static
                    // data, every time 3050 plays (s16 maths): the ROM's two points are the same,
                    // so it stays where it is.
                    for l in [a, e] {
                        let (p2, p3) = (self.onepoint.points[l][n - 2].pos, &mut self.onepoint.points[l][n - 3].pos);
                        for k in 0..3 {
                            p3[k] = (p3[k] as i32 + (p2[k] as i32 - p3[k] as i32) / 2) as i16;
                        }
                    }
                }
                // OOT_VERSION >= PAL_1_0: a quake on the main camera for 200 frames.
                let i = self.quake_request(CAM_ID_MAIN, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 30000);
                self.quake_set_perturbations(i, 2, 1, 1, 0);
                self.quake_set_duration(i, 200);
            }
            3380 | 3065 => {
                // Dodongo's Cavern's skull (Bg_Dodoago): an eye lit (3065) or the jaw opening
                // (3380), the same two keyframes, Player held (PLAYER_CSACTION_8), a quake on
                // the sub camera for 160 frames.
                set_cs_info(self, "D_801218B4", 2);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 24000);
                self.quake_set_perturbations(i, 2, 0, 0, 0);
                self.quake_set_duration(i, 160);
            }
            3410 => {
                // The Spirit Temple's rock a bombchu breaks (Bg_Jya_Bombchuiwa).
                set_cs_info(self, "D_801222B4", 5);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 4, 0, 0, 0);
                self.quake_set_duration(i, 20);
            }
            3430 => {
                // Its great lift coming down (Bg_Jya_Lift).
                set_cs_info(self, "D_801224BC", 7);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 1, 0, 10, 0);
                self.quake_set_duration(i, 20);
            }
            3440 => {
                // The goddess's face falling (Bg_Jya_Megami): Player held and frozen 90 frames.
                set_cs_info(self, "D_801223CC", 6);
                self.player_set_cs_action_with_halted_actors(None, 8);
                if let Some(ph) = self.player {
                    if let Some(p) = self.actors.get_mut(ph).and_then(|p| p.as_player_mut()) {
                        p.change_state_flags1(PLAYER_STATE1_29, 0);
                    }
                    if let Some(a) = self.actors.actor_mut(ph) {
                        a.freeze_timer = 90;
                    }
                }
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 2, 0, 0, 0);
                self.quake_set_duration(i, 10);
            }
            3450 => {
                // The wire mesh falling into a bridge (Bg_Jya_Kanaami): Player held, not the actors.
                set_cs_info(self, "D_8012237C", 2);
                self.player_set_cs_action(player, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 2, 0, 0, 0);
                self.quake_set_duration(i, 10);
            }
            4150 => {
                // The Desert Colossus's oasis filling (Bg_Spot11_Oasis): Player held (PLAYER_CSACTION_8) with the actors.
                set_cs_info(self, "D_801228A4", 5);
                self.player_set_cs_action_with_halted_actors(None, 8);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4020 => {
                // The Golden Gauntlets' pillar lifted and thrown (Bg_Heavy_Block): the breakable one's.
                set_cs_info(self, "D_8012368C", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4021 => {
                // The fire trial's.
                set_cs_info(self, "D_8012372C", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4022 => {
                // The one outside Ganon's Castle, its five shots' frames the camera's timer.
                let t = self.onepoint.table("D_801237CC");
                let timer = (0..5).map(|i| self.onepoint.kf(t, i).timer_init).sum();
                if let Some(c) = self.camera_mut(sub) {
                    c.timer = timer;
                }
                set_cs_info(self, "D_801237CC", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4160 => {
                // The fortress's gate going up (Bg_Spot12_Gate): Player held (PLAYER_CSACTION_8) with the actors.
                set_cs_info(self, "D_8012296C", 4);
                self.player_set_cs_action_with_halted_actors(None, 8);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4170 => {
                // The Gerudo Training Ground's grating going up (Bg_Spot12_Saku): Player held (PLAYER_CSACTION_8) with the actors.
                set_cs_info(self, "D_80122A0C", 2);
                self.player_set_cs_action_with_halted_actors(None, 8);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3390 => {
                // The Shadow Temple's ship leaving (Bg_Haka_Ship): Link turned to its bow, nine
                // keyframes (D_80121DB4: the ship from its stern, its deck, then with Link,
                // PLAYER_CSACTION_57 and 56), Player held (PLAYER_CSACTION_8) with the actors.
                self.player_face(player, -0x3FD9);
                set_cs_info(self, "D_80121DB4", 9);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3400 => {
                // The great bird statue falling (Bg_Haka_Zou): two splines (D_801204D4 the at's,
                // D_801205B4 the eye's), D_80120698 (190) frames, action D_8012069C (8) | 0x2000,
                // Player held (PLAYER_CSACTION_8), the main camera at their second-to-last points, a
                // quake on the sub camera all but the last 20.
                self.camera_change_setting(sub, CAM_SET_CS_3);
                self.player_set_cs_action(player, 8);
                let (at, eye) = (self.onepoint.point_list("D_801204D4"), self.onepoint.point_list("D_801205B4"));
                let action = self.onepoint.short("D_8012069C") | 0x2000;
                let init_timer = self.onepoint.short("D_80120698");
                if let Some(c) = self.camera_mut(sub) {
                    c.set_cs_cam_points(action, init_timer, at, eye);
                }
                let n = self.onepoint.short("D_80120694") as usize;
                let v = |p: &CutsceneCameraPoint| Vec3::new(p.pos[0] as f32, p.pos[1] as f32, p.pos[2] as f32);
                if let (Some(a), Some(e)) = (at, eye) {
                    self.game_camera.eye = v(&self.onepoint.points[e][n - 2]);
                    self.game_camera.at = v(&self.onepoint.points[a][n - 2]);
                }
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 0x4E20);
                self.quake_set_perturbations(i, 1, 0, 50, 0);
                self.quake_set_duration(i, init_timer - 20);
            }
            6001 => {
                // A coffin of the Bottom of the Well opening (Bg_Haka_Huta): two splines (D_801206A0
                // the at's; the eye's D_80120820 south of -750, D_80120760 north of it), D_801208E4
                // (90) frames, action D_801208E8 (8), Player held (PLAYER_CSACTION_8) with the
                // actors, a quake on the sub camera all but the last 10.
                self.camera_change_setting(sub, CAM_SET_CS_3);
                self.player_set_cs_action_with_halted_actors(None, 8);
                let south = actor.is_some_and(|a| a.world_pos.z > -750.0);
                let (at, eye) = (self.onepoint.point_list("D_801206A0"), self.onepoint.point_list(if south { "D_80120820" } else { "D_80120760" }));
                let action = self.onepoint.short("D_801208E8");
                let init_timer = self.onepoint.short("D_801208E4");
                if let Some(c) = self.camera_mut(sub) {
                    c.set_cs_cam_points(action, init_timer, at, eye);
                }
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 0, 0, 20, 0);
                self.quake_set_duration(i, init_timer - 10);
            }
            3060 => {
                // Dodongo's Cavern's shortcut pillar rising (Bg_Ddan_Jd): two keyframes, Player
                // held (PLAYER_CSACTION_8).
                set_cs_info(self, "D_80121904", 2);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            8603 | 8604 => {
                // A Great Fairy's revisit (Bg_Dy_Yoseizo): five keyframes, the magic fountain's
                // (D_801232CC) or a spell fountain's (D_80123394): a shot from the fountain's
                // side, then on Link (0x2121) until the camera is told it's done.
                set_cs_info(self, if cs_id == 8603 { "D_801232CC" } else { "D_80123394" }, 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3070 => {
                // Big Octo's platform rising with Ruto (Bg_Bdan_Objects type 0): ten keyframes
                // (D_801215E4: Link held, PLAYER_CSACTION_8, then 1, 9 and 1; the platform from
                // room 6's west, up its rise, round to Ruto), a decaying quake on the sub camera
                // (QUAKE_TYPE_3, speed 22000, y 2, roll 200, 10 frames).
                set_cs_info(self, "D_801215E4", 10);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 22000);
                self.quake_set_perturbations(i, 2, 0, 200, 0);
                self.quake_set_duration(i, 10);
            }
            3080 => {
                // The platform down with Big Octo (Bg_Bdan_Objects type 0): four keyframes
                // (D_80121774: Link held, PLAYER_CSACTION_8, then 1 and 5; on Big Octo, then Link
                // at the room's south side).
                set_cs_info(self, "D_80121774", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3090 => {
                // The platform's lift after Big Octo (Bg_Bdan_Objects type 0): Player held
                // (PLAYER_CSACTION_8) with the actors, then four keyframes (D_80121814: Link's
                // PLAYER_CSACTION_76, the rise from below, on Link at the top).
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_80121814", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3100 => {
                // Jabu-Jabu's falling platform (Bg_Bdan_Objects type 3): the camera at (0, -280,
                // -1400), under room 1's platform, looking at it (Actor_GetFocus), on
                // CAM_SET_PIVOT_VERTICAL (Camera_Special0 follows it down), roll 0, fov 70; Player
                // held (PLAYER_CSACTION_8) with the actors.
                let Some(focus) = actor.map(|a| a.focus_pos) else { return 0 };
                self.play_init_camera_data_using_player(sub, player, CAM_SET_PIVOT_VERTICAL);
                self.camera_set_at_eye(sub, focus, Vec3::new(0.0, -280.0, -1400.0));
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 70.0;
                }
                self.player_set_cs_action_with_halted_actors(None, 8);
            }
            4100 => {
                // Zora's River's waterfall opening (Bg_Spot03_Taki): five keyframes (D_801225D4:
                // Link held, PLAYER_CSACTION_8, then 59, the falls from the east, back on Link),
                // Link turned east first (shape.rot.y, world.rot.y and yaw 0x3FFC), held
                // (PLAYER_CSACTION_8) with the actors.
                set_cs_info(self, "D_801225D4", 5);
                self.player_face(player, 0x3FFC);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                self.player_set_cs_action_with_halted_actors(None, 8);
            }
            4120 => {
                // The Water Temple's lock pulled out of Lake Hylia's bed (Bg_Spot06_Objects): Player
                // held (PLAYER_CSACTION_8) with the actors, then four keyframes (D_80122714: the
                // lock, then the gate rising for 80 frames, and back).
                self.player_set_cs_action_with_halted_actors(None, 8);
                let t = self.onepoint.table("D_80122714");
                self.onepoint.kf(t, 1).timer_init = 80;
                set_cs_info(self, "D_80122714", 4);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            2260 => {
                // A scarecrow's song asked for (En_Kakasi, En_Kakasi3): five keyframes
                // (D_80120ACC: on the scarecrow, Link held by the third's PLAYER_CSACTION_1), the
                // first's and third's at.x and eye.x from the frame's parity and Rand.
                let t = self.onepoint.table("D_80120ACC");
                let at_x = (if frames & 1 != 0 { -10.0 } else { 10.0 }) + self.rand.zero_one() * 8.0;
                self.onepoint.kf(t, 0).at_target_init.x = at_x;
                self.onepoint.kf(t, 2).at_target_init.x = at_x;
                let eye_x = (if frames & 1 != 0 { 20.0 } else { -20.0 }) + self.rand.zero_one() * 5.0;
                self.onepoint.kf(t, 0).eye_target_init.x = eye_x;
                self.onepoint.kf(t, 2).eye_target_init.x = eye_x;
                set_cs_info(self, "D_80120ACC", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            2270 | 2280 => {
                // A scarecrow dancing to its song (2270: En_Kakasi's long song, D_80120B94's eleven
                // keyframes; 2280: En_Kakasi3's spawn song, D_80120D4C's seven): Link held
                // (PLAYER_CSACTION_1), round the scarecrow; all but the last three rows that
                // aren't ONEPOINT_CS_ACTION(ID_15, false, true) (0x8F) get their at's and eye's x
                // and z from Rand; a quake on the sub camera (QUAKE_TYPE_5, speed 400).
                let (name, n, at_x, at_z, eye_x, eye_z) =
                    if cs_id == 2270 { ("D_80120B94", 11, (5.0, 0.0), (30.0, 10.0), (100.0, 20.0), (80.0, 50.0)) } else { ("D_80120D4C", 7, (20.0, 0.0), (40.0, 10.0), (40.0, 60.0), (40.0, 80.0)) };
                let t = self.onepoint.table(name);
                for i in 0..(n - 3) {
                    if self.onepoint.kf(t, i).action_flags != 0x8F {
                        let v = self.rand.zero_one() * at_x.0 + at_x.1;
                        self.onepoint.kf(t, i).at_target_init.x = v;
                        let v = self.rand.zero_one() * at_z.0 + at_z.1;
                        self.onepoint.kf(t, i).at_target_init.z = v;
                        let v = self.rand.zero_one() * eye_x.0 + eye_x.1;
                        self.onepoint.kf(t, i).eye_target_init.x = v;
                        let v = self.rand.zero_one() * eye_z.0 + eye_z.1;
                        self.onepoint.kf(t, i).eye_target_init.z = v;
                    }
                }
                // @bug (game): the row is picked by the sub camera's id (`[subCamId - 1]`), not
                // a keyframe's index.
                let v = (if frames & 1 != 0 { 3.0 } else { -3.0 }) + self.rand.zero_one();
                self.onepoint.kf(t, (sub - 1).max(0) as usize).eye_target_init.y = v;
                set_cs_info(self, name, n as i32);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_5);
                self.quake_set_speed(i, 400);
                if cs_id == 2270 {
                    self.quake_set_perturbations(i, 4, 5, 40, 0x3C);
                    self.quake_set_duration(i, 1600);
                } else {
                    self.quake_set_perturbations(i, 2, 3, 200, 0x32);
                    self.quake_set_duration(i, 9999);
                }
            }
            4110 => {
                // The frogs on Zora's River's log (En_Fr): three keyframes (D_8012269C: from
                // (918, 228, -1228) at the log (975, 225, -1195), then on Link), Player held
                // (Player_SetCsAction, PLAYER_CSACTION_8: not with the actors).
                set_cs_info(self, "D_8012269C", 3);
                self.player_set_cs_action(player, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3150 => {
                // The Forest Temple's painting blocks about to fall (Bg_Po_Event's
                // BlockWait, 45 frames before): a fixed shot, Player held (PLAYER_CSACTION_8).
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, Vec3::new(1890.0, 886.0, -1432.0), Vec3::new(1729.0, 995.0, -1405.0));
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0x50;
                    c.fov = 55.0;
                }
                self.player_set_cs_action(player, 8);
            }
            3160 => {
                // A Poe's painting (Bg_Po_Event): 150 in front of it, Player held
                // (PLAYER_CSACTION_8).
                let Some((pos, yaw)) = actor.map(|a| (a.world_pos, a.world_rot[1])) else { return 0 };
                let sp_b4 = sph_geo_add(pos, VecSphGeo { r: 150.0, yaw, pitch: 0 });
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, pos, sp_b4);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 55.0;
                }
                self.player_set_cs_action(player, 8);
            }
            3170 => {
                // The Poe sister of the blocks coming out (Bg_Po_Event): 250 from her on Link's side,
                // 0x7D0 round, the main camera put there too, Player held (PLAYER_CSACTION_1).
                let Some(a) = actor else { return 0 };
                let Some(p) = self.player_view().map(|p| p.pos) else { return 0 };
                let sp_c0 = a.world_pos + Vec3::Y * 50.0;
                let yaw = camera_xz_angle(sp_c0, p).wrapping_sub(0x7D0);
                let sp_b4 = sph_geo_add(sp_c0, VecSphGeo { r: 250.0, yaw, pitch: -0x5DC });
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                self.copy_camera(CAM_ID_MAIN, sub);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = -1;
                    c.fov = 55.0;
                }
                self.player_set_cs_action(Some(a.handle), 1);
            }
            3180 => {
                // A Poe sister appearing (En_Po_Sisters' func_80AD9DF0): 300 in front of her from above, Player held
                // (PLAYER_CSACTION_1).
                let Some(a) = actor else { return 0 };
                let sp_c0 = a.world_pos + Vec3::Y * 120.0;
                let sp_b4 = sph_geo_add(sp_c0, VecSphGeo { r: 300.0, yaw: a.shape_rot[1], pitch: -0xAF0 });
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 60.0;
                }
                self.player_set_cs_action(Some(a.handle), 1);
            }
            3190 => {
                // A Poe sister beaten (En_Po_Sisters): CAM_SET_FOREST_DEFEAT_POE, the main camera
                // back to normal, Player held (PLAYER_CSACTION_12).
                self.camera_change_setting(sub, CAM_SET_FOREST_DEFEAT_POE);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.camera_sfx();
                self.player_set_cs_action(actor.map(|a| a.handle), 12);
            }
            3220 => {
                // The Forest Temple's falling ceiling (Bg_Mori_Bigst): the camera 400 from its
                // focus on Link's side, 0x3E8 round, at Link's height + 60, on
                // CAM_SET_PIVOT_VERTICAL (Camera_Special0 follows it down), Link turned to it and
                // held (PLAYER_CSACTION_8) with the actors.
                let Some(sp_c0) = actor.map(|a| a.focus_pos) else { return 0 };
                self.play_init_camera_data_using_player(sub, player, CAM_SET_PIVOT_VERTICAL);
                let Some(p) = self.player_view().map(|p| p.pos) else { return 0 };
                let mut sp_d0 = diff_to_sph_geo(sp_c0, p);
                sp_d0.yaw = sp_d0.yaw.wrapping_add(0x3E8);
                sp_d0.r = 400.0;
                let mut sp_b4 = sph_geo_add(sp_c0, sp_d0);
                sp_b4.y = p.y + 60.0;
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 75.0;
                }
                let yaw = sp_d0.yaw.wrapping_add(0x7FFF);
                self.player_face(player, yaw);
                self.player_set_cs_action_with_halted_actors(None, 8);
            }
            3230 => {
                // The Forest Temple's lobby elevator rising (Bg_Mori_Elevator): a fixed shot down
                // on it, Player held (PLAYER_CSACTION_8), the main camera put 120 behind Link's
                // head (from the elevator), a quake on the sub camera.
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, Vec3::new(120.0, 265.0, -1570.0), Vec3::new(80.0, 445.0, -1425.0));
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0x1E;
                    c.fov = 75.0;
                }
                self.player_set_cs_action(player, 8);
                let Some(a) = actor.map(|a| a.world_pos) else { return 0 };
                let Some(focus) = self.player_view().map(|p| p.focus_pos) else { return 0 };
                let sp_c0 = focus + Vec3::Y * 70.0;
                let mut sp_d0 = diff_to_sph_geo(a, focus);
                sp_d0.pitch = 0x5DC;
                sp_d0.r = 120.0;
                self.camera_set_at_eye(CAM_ID_MAIN, sp_c0, sph_geo_add(sp_c0, sp_d0));
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 22000);
                self.quake_set_perturbations(i, 1, 0, 0, 0);
                self.quake_set_duration(i, 90);
            }
            3240 => {
                // The Forest Temple's well water moving (Bg_Mori_Idomizu): three keyframes, the
                // last for the timer less 5, Player held (PLAYER_CSACTION_8) with the actors.
                let t = self.onepoint.table("D_80121D3C");
                self.onepoint.kf(t, 2).timer_init = timer - 5;
                set_cs_info(self, "D_80121D3C", 3);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3260 | 3261 => {
                // A corridor of the Forest Temple twisting or untwisting (Bg_Mori_Hineri): two
                // keyframes down the corridor (3260), and back (3261), the second for the timer
                // less 5 (10), Player held (PLAYER_CSACTION_8) with the actors.
                let (name, less) = if cs_id == 3260 { ("D_80122CB4", 5) } else { ("D_80122D04", 10) };
                self.player_set_cs_action_with_halted_actors(None, 8);
                let t = self.onepoint.table(name);
                self.onepoint.kf(t, 1).timer_init = timer - less;
                set_cs_info(self, name, 2);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            6010 => {
                // A Forest Temple gate rising (Bg_Mori_Hashira4 type 1): 300 behind it, Player held
                // (PLAYER_CSACTION_8).
                let Some((pos, yaw)) = actor.map(|a| (a.world_pos, a.world_rot[1])) else { return 0 };
                let sp_c0 = pos + Vec3::Y * 70.0;
                let sp_b4 = sph_geo_add(sp_c0, VecSphGeo { r: 300.0, yaw: yaw.wrapping_add(0x7FFF), pitch: 0 });
                self.camera_change_setting(sub, CAM_SET_FREE2);
                self.camera_set_at_eye(sub, sp_c0, sp_b4);
                if let Some(c) = self.camera_mut(sub) {
                    c.roll = 0;
                    c.fov = 45.0;
                }
                self.player_set_cs_action(player, 8);
            }
            3290 | 3340 => {
                // The Fire Temple's big flame walls (Bg_Hidan_Fwbig): 3290, the one that chases Link,
                // over his shoulder, turned the way it goes; 3340, the one a switch puts out, on it,
                // with the actors held (PLAYER_CSACTION_8). Four keyframes, the first the view as it
                // is, a jolt of the fov.
                let name = if cs_id == 3290 { "D_80121F1C" } else { "D_80121FBC" };
                let t = self.onepoint.table(name);
                let k = self.onepoint.kf(t, 0);
                k.at_target_init = view.at;
                k.eye_target_init = view.eye;
                k.fov_target_init = view.fov;
                if cs_id == 3290 {
                    let Some(yaw) = actor.map(|a| a.focus_rot[1]) else { return 0 };
                    self.player_face(player, yaw);
                }
                set_cs_info(self, name, 4);
                if cs_id == 3340 {
                    self.player_set_cs_action_with_halted_actors(None, 8);
                }
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_3);
                self.quake_set_speed(i, 12000);
                self.quake_set_perturbations(i, 0, 0, 1000, 0);
                self.quake_set_duration(i, 5);
            }
            3310 => {
                // The Fire Temple's stairs driven down (Bg_Hidan_Hamstep): Camera_Special4 from where
                // the main camera is, trembling all through, the actors held (PLAYER_CSACTION_8).
                self.camera_change_setting(sub, CAM_SET_FIRE_STAIRCASE);
                self.player_set_cs_action_with_halted_actors(None, 8);
                self.copy_camera(sub, CAM_ID_MAIN);
                let i = self.quake_request(sub, crate::quake::QUAKE_TYPE_1);
                self.quake_set_speed(i, 32000);
                self.quake_set_perturbations(i, 2, 0, 0, 0);
                self.quake_set_duration(i, timer);
            }
            3330 | 3360 => {
                // Darunia at the boss's door (En_Du): seven keyframes; a wall of fire put out by its
                // switch (Bg_Hidan_Curtain, 3360): three. Player held (PLAYER_CSACTION_8).
                let (name, n) = if cs_id == 3330 { ("D_8012219C", 7) } else { ("D_8012205C", 3) };
                set_cs_info(self, name, n);
                self.player_set_cs_action(player, 8);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            3350 => {
                // A chest's ring of fire put out (Bg_Hidan_Curtain, the Fire Temple's in rooms 8 and 13):
                // five keyframes, the first the view as it is, the second and third mirrored for the
                // one at x > 0, the actors held
                // (PLAYER_CSACTION_8). @bug (game): the table is a static, so each time there mirrors
                // it again.
                let Some(x) = actor.map(|a| a.world_pos.x) else { return 0 };
                let t = self.onepoint.table("D_801220D4");
                let k = self.onepoint.kf(t, 0);
                k.at_target_init = view.at;
                k.eye_target_init = view.eye;
                k.fov_target_init = view.fov;
                if x > 0.0 {
                    let k = self.onepoint.kf(t, 2);
                    k.roll_target_init = -k.roll_target_init;
                    let k = self.onepoint.kf(t, 1);
                    k.roll_target_init = -k.roll_target_init;
                    k.at_target_init.x = -k.at_target_init.x;
                    k.at_target_init.y = 50.0;
                    k.eye_target_init.y = 80.0;
                    k.eye_target_init.x = -k.eye_target_init.x;
                }
                self.player_set_cs_action_with_halted_actors(None, 8);
                set_cs_info(self, "D_801220D4", 5);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            4190 | 4200 => {
                // Biggoron (En_Go2): 4190 eight keyframes, his eye drops; 4200 three, woken. Player held (PLAYER_CSACTION_8), the main camera back to its normal mode.
                let (name, n) = if cs_id == 4190 { ("D_80122A5C", 8) } else { ("D_80122B9C", 3) };
                set_cs_info(self, name, n);
                self.player_set_cs_action(player, 8);
                let d = self.data.clone();
                self.game_camera.change_mode(&d.camera, CAM_MODE_NORMAL);
                self.camera_sfx();
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            8010 | 8002 => {
                // 8010: the Bombchu Bowling Alley's counter (En_Bom_Bowl_Man); 8002: the shooting gallery's man (En_Syateki_Man).
                set_cs_info(self, if cs_id == 8010 { "D_80122D54" } else { "D_80122DCC" }, 3);
                self.play_init_camera_data_using_player(sub, player, CAM_SET_CS_C);
            }
            WATCH => {}
            _ => log::warn!("onepointdemo camera: demo number not found !! ({cs_id}): not ported"),
        }
        0
    }

    /// Player's `PlayerView`, or the actor's given for him (`Play_InitCameraDataUsingPlayer`'s `Player*`).
    fn player_view_of(&self, h: ActorHandle) -> Option<crate::camera::PlayerView> {
        if Some(h) == self.player {
            return self.player_view();
        }
        let a = self.actors.actor(h)?;
        Some(crate::camera::PlayerView {
            pos: a.world_pos,
            shape_yaw: a.shape_rot.y,
            shape_pitch: a.shape_rot.x,
            world_yaw: a.world_rot.y,
            adult: self.save.adult,
            run_speed_limit: self.data.regs[if self.save.adult { 0 } else { 1 }].reg(45),
            gravity: a.gravity,
            climbing: false,
            state1: 0,
            state2: 0,
            iron_boots: false,
            focus_pos: a.focus_pos,
            focus_rot: [a.focus_rot.x, a.focus_rot.y, a.focus_rot.z],
            ride: None,
        })
    }
}
