//! `Door_Shutter` (`ovl_Door_Shutter/z_door_shutter.c`): the dungeons' sliding doors.
//!
//! The door waits for Player: standing within 50 through it, inside its sides, and facing it, Player can
//! open it (`doorType` `PLAYER_DOORTYPE_SLIDING`). Player's A press (`Player_ActionHandler_1`) sets
//! `isActive`, and the door slides up 200, changes the camera (`Camera_ChangeDoorCam`), and slides
//! down once Link is past it: the old room goes (`Room_FinishRoomChange`), and a door barred on Link's
//! side slams shut faster and holds him a moment (`Player_SetCsActionWithHaltedActors` 2, then 7).
//!
//! Drawn as `DoorShutter_Draw` draws it: the door's list (only when the view's eye is on Link's side of
//! it), the bars sliding down over it, the living door's eight sections, the boss door's texture (a bake
//! each), and a locked door's chains (`Actor_DrawDoorLock`).
//!
//! In the original a door is one of nine types, each with its own rules for its front and its back; which
//! it looks like is its scene's to say, and which rooms it's between; what opens it is a switch flag
//! or its room's clear flag. Here each rule is a setting, what it looks like is which thing it is, and
//! what opens it is a condition. How the door looks from a side with nothing special to it, and from
//! the others, stays the original's (`gfxType1`, `gfxType2`).

use std::f32::consts::PI;
use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use kit_project::{CLEARED, Condition, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_DOOR, ActorImpl, DOORLOCK_BOSS, DOORLOCK_NORMAL, DOORLOCK_NORMAL_SPIRIT, actor_draw_door_lock, actor_spawn_floor_dust_ring, audio_play_actor_sfx2};
use kit_world::audio::sfx::*;
use kit_world::camera::CAM_ID_MAIN;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::quake::QUAKE_TYPE_3;
use kit_world::sys_matrix::MtxF;
use kit_world::things::{Thing, ThingKind};

use crate::player::{PLAYER_DOORTYPE_SLIDING, Player, STATE1_6, STATE1_7, STATE1_10, STATE1_11, STATE1_28};

/// `ACTOR_DOOR_SHUTTER` (`actor_table.h`: 0x002E).
pub const ACTOR_DOOR_SHUTTER: i16 = 0x002E;

const OPENS: Setting = Setting::new("opens_when", Kind::When, "seen from the front it's barred until this holds, and again when it stops (left out: never barred)");
const BEHIND: Setting = Setting::new("opens_behind_when", Kind::When, "the same seen from behind");
const LOCKED: Setting = Setting::new("needs_key", Kind::YesNo(false), "it's chained until Link opens it with a small key");
const ONE_WAY: Setting = Setting::new("one_way", Kind::YesNo(false), "it only opens from behind");

const FACTS: &[Fact] = &[Fact::new("unlocked", "Link has opened its lock")];

const fn kind(name: &'static str, about: &'static str, object: &'static str, look: usize) -> ThingKind {
    door(name, about, &[OPENS, BEHIND, LOCKED, ONE_WAY, REMEMBERED], object, look)
}

const fn door(name: &'static str, about: &'static str, settings: &'static [Setting], object: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: FACTS, acts: &[] },
        id: ACTOR_DOOR_SHUTTER,
        category: ACTORCAT_DOOR,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object,
        needs: &[],
        look,
        init: DoorShutter::init,
    }
}

/// The looks are `LOOKS`' numbers.
pub static KINDS: [ThingKind; 14] = [
    kind("sliding_doors/plain", "a stone door that slides up, as in the Forest Temple", "gameplay_keep", 0),
    kind("sliding_doors/deku_tree", "the Deku Tree's sliding door", "object_ydan_objects", 1),
    kind("sliding_doors/cavern", "Dodongo's Cavern's sliding door", "object_ddan_objects", 2),
    kind("sliding_doors/belly", "the living door in Jabu-Jabu's Belly", "object_bdan_objects", LOOK_LIVING),
    kind("sliding_doors/ice", "the Ice Cavern's sliding door", "object_ice_objects", 4),
    kind("sliding_doors/fire", "the Fire Temple's sliding door", "object_hidan_objects", 5),
    kind("sliding_doors/water", "the Water Temple's sliding door", "object_mizu_objects", 6),
    kind("sliding_doors/shadow", "the Shadow Temple's sliding door", "object_haka_door", 7),
    kind("sliding_doors/spirit", "the Spirit Temple's sliding door", "object_jya_door", LOOK_SPIRIT),
    kind("sliding_doors/tomb", "the sliding door of the royal family's tomb", "object_ouke_haka", 9),
    kind("sliding_doors/training", "the Gerudo Training Ground's sliding door", "object_menkuri_objects", 10),
    kind("sliding_doors/castle", "Ganon's Castle's sliding door", "object_demo_kekkai", 11),
    kind("sliding_doors/tower", "Ganon's Tower's sliding door", "object_ganon_objects", 12),
    door(
        "sliding_doors/boss",
        "the great door before a boss: chained until Link opens it with the boss key, and only from its front",
        &[Setting::new("sign", Kind::Choice(&["eye", "fire", "water", "shadow", "ganon", "forest", "spirit"]), "whose sign is on it"), REMEMBERED],
        "object_bdoor",
        LOOK_BOSS,
    ),
];

const LOOK_LIVING: usize = 3;
const LOOK_SPIRIT: usize = 8;
const LOOK_BOSS: usize = 13;

/// How each looks from a side with nothing special to it, and from the others (`S_GFX_INFO`'s numbers).
const LOOKS: [[u8; 2]; 14] = [[GENERIC; 2], [0, 1], [2; 2], [LIVING; 2], [14; 2], [7, 8], [10, 11], [12, 13], [SPIRIT; 2], [17; 2], [15; 2], [16; 2], [9; 2], [5; 2]];

const LIVING: u8 = 3;
const SPIRIT: u8 = 4;
const GENERIC: u8 = 6;

/// `RESPAWN_MODE_DOWN`.
const RESPAWN_MODE_DOWN: usize = 0;
/// `PLAYER_PARAMS(PLAYER_START_MODE_MOVE_FORWARD_SLOW, PLAYER_START_BG_CAM_DEFAULT)`.
const RESPAWN_PARAMS: i16 = 0x0DFF;
/// `PLAYER_CSACTION_2` and `PLAYER_CSACTION_7`: Link held, surprised, and let go.
const PLAYER_CSACTION_2: u8 = 2;
const PLAYER_CSACTION_7: u8 = 7;
/// `DUNGEON_BOSS_KEY` (`item.h`): the boss key's bit in `dungeonItems`.
const DUNGEON_BOSS_KEY: u32 = 0;

/// `DoorShutterGfxInfo`: the door's and the bars' lists (`(file, symbol)`), how far up the
/// bars open, the bars' z offset, and how far to the sides and up or down Player can be to
/// open the door.
#[derive(Debug, Clone, Copy)]
pub struct GfxInfo {
    pub door_dl: (&'static str, &'static str),
    pub bars_dl: Option<(&'static str, &'static str)>,
    pub bars_open_offset_y: u8,
    pub bars_offset_z: u8,
    pub range_sides: u8,
    pub range_y: u8,
}

const fn gfx(door_dl: (&'static str, &'static str), bars_dl: Option<(&'static str, &'static str)>, bars_open_offset_y: u8, bars_offset_z: u8, range_sides: u8, range_y: u8) -> GfxInfo {
    GfxInfo { door_dl, bars_dl, bars_open_offset_y, bars_offset_z, range_sides, range_y }
}

const BARS: Option<(&str, &str)> = Some(("gameplay_keep", "gDoorMetalBarsDL"));

/// `sGfxInfo`, but for the two that aren't doors.
pub const S_GFX_INFO: [GfxInfo; 18] = [
    gfx(("object_ydan_objects", "gDTDungeonDoor1DL"), BARS, 130, 12, 20, 15),
    gfx(("object_ydan_objects", "gDTDungeonDoor2DL"), BARS, 130, 12, 20, 15),
    gfx(("object_ddan_objects", "gDodongoDoorDL"), Some(("object_ddan_objects", "gDodongoBarsDL")), 240, 14, 70, 15),
    gfx(("object_bdan_objects", "gJabuDoorSection1DL"), Some(("object_bdan_objects", "gJabuWebDoorDL")), 0, 110, 50, 15),
    gfx(("object_jya_door", "gSpiritDoorDL"), Some(("object_jya_door", "gJyaDoorMetalBarsDL")), 240, 14, 50, 15),
    gfx(("object_bdoor", "gBossDoorDL"), None, 130, 12, 50, 15),
    gfx(("gameplay_keep", "gDungeonDoorDL"), BARS, 130, 12, 20, 15),
    gfx(("object_hidan_objects", "gFireTempleDoorFrontDL"), BARS, 130, 12, 20, 15),
    gfx(("object_hidan_objects", "gFireTempleDoorBackDL"), BARS, 130, 12, 20, 15),
    gfx(("object_ganon_objects", "object_ganon_objects_DL_0000C0"), BARS, 130, 12, 20, 15),
    gfx(("object_mizu_objects", "gObjectMizuObjectsDoorShutterDL_005D90"), BARS, 130, 12, 20, 15),
    gfx(("object_mizu_objects", "gObjectMizuObjectsDoorShutterDL_007000"), BARS, 130, 12, 20, 15),
    gfx(("object_haka_door", "object_haka_door_DL_002620"), BARS, 130, 12, 20, 15),
    gfx(("object_haka_door", "object_haka_door_DL_003890"), BARS, 130, 12, 20, 15),
    gfx(("object_ice_objects", "object_ice_objects_DL_001D10"), BARS, 130, 12, 20, 15),
    gfx(("object_menkuri_objects", "gGTGDoorDL"), BARS, 130, 12, 20, 15),
    gfx(("object_demo_kekkai", "gGanonsCastleDoorDL"), BARS, 130, 12, 20, 15),
    gfx(("object_ouke_haka", "object_ouke_haka_DL_0000C0"), BARS, 130, 12, 20, 15),
];

/// `sJabuDoorDLists`, in `object_bdan_objects`.
const S_LIVING_DOOR_DLISTS: [&str; 8] =
    ["gJabuDoorSection1DL", "gJabuDoorSection2DL", "gJabuDoorSection7DL", "gJabuDoorSection4DL", "gJabuDoorSection5DL", "gJabuDoorSection4DL", "gJabuDoorSection3DL", "gJabuDoorSection2DL"];

/// The bake of the boss door with the sign `index` on it.
fn boss_door_bake_name(index: usize) -> String {
    format!("Door_Shutter/boss/{index}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `DoorShutter_WaitForObject`: its first update.
    Start,
    /// `DoorShutter_Unopenable`.
    Unopenable,
    /// `DoorShutter_Idle`.
    Idle,
    /// `DoorShutter_BarAndWaitSwitchFlag`.
    Barred,
    /// `DoorShutter_UnbarredCheckSwitchFlag`.
    Unbarred,
    /// `DoorShutter_Open`.
    Open,
    /// `DoorShutter_Unbar`.
    Unbar,
    /// `DoorShutter_Close`.
    Close,
    /// `DoorShutter_JabuDoorClose`.
    LivingDoorClose,
    /// `DoorShutter_WaitPlayerSurprised`.
    WaitPlayerSurprised,
}

pub struct DoorShutter {
    pub actor: Actor,
    /// `SLIDING_DOOR_ACTOR_BASE`'s `isActive`: Player set it opening the door.
    pub is_active: bool,
    /// `jabuDoorClosedAmount`: 0 open to 100 closed.
    pub living_door_closed_amount: i16,
    pub gfx_type: u8,
    /// `unlockTimer`: non-zero while the door is locked, counting down as it unlocks.
    pub unlock_timer: i8,
    pub action_timer: i8,
    /// `barsClosedAmount`: 0 unbarred to 1 barred.
    pub bars_closed_amount: f32,
    pub action: Action,
    /// Link is before it, not behind it, as `setup_door` last found.
    from_front: bool,
    thing: Arc<Thing>,
}

impl DoorShutter {
    /// `DoorShutter_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: scale 1; cullingVolumeDistance 4000, cullingVolumeScale 100,
        // cullingVolumeDownward 400.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 100.0;
        actor.culling_volume_downward = 400.0;
        // Unused: shape.yOffset is still 0 here.
        actor.home_pos.z = actor.shape_y_offset;
        let mut d = DoorShutter {
            actor,
            is_active: false,
            living_door_closed_amount: 0,
            gfx_type: 0,
            unlock_timer: 0,
            action_timer: 0,
            bars_closed_amount: 0.0,
            action: Action::Start,
            from_front: false,
            thing,
        };
        let locked = d.is_locked(play);
        if locked {
            d.unlock_timer = 10;
        }
        if d.thing.kind.look == LOOK_LIVING {
            // Actor_SetScale(0.1); cullingVolumeScale 200.
            d.actor.scale = Vec3::splat(0.1);
            d.actor.culling_volume_scale = 200.0;
            d.living_door_closed_amount = 100;
            d.actor.set_focus(0.0);
        } else {
            d.actor.set_focus(60.0);
        }
        Box::new(d)
    }

    fn is_boss(&self) -> bool {
        self.thing.kind.look == LOOK_BOSS
    }

    fn is_locked(&self, play: &PlayState) -> bool {
        (self.is_boss() || self.thing.settings.yes("needs_key")) && !play.thing_fact(&self.thing, "unlocked")
    }

    /// The rooms behind it and before it. In a place of one room, that one.
    fn rooms(&self) -> [i8; 2] {
        self.thing.between().unwrap_or([self.actor.room; 2])
    }

    /// What it opens for, from Link's side.
    fn condition(&self) -> Option<&Condition> {
        self.thing.settings.when(if self.from_front { OPENS.name } else { BEHIND.name })
    }

    fn is_open(&self, play: &PlayState) -> bool {
        self.condition().is_none_or(|c| play.holds(Some(c)))
    }

    /// It opens for a room being cleared.
    fn by_clearing(&self) -> bool {
        matches!(self.condition(), Some(Condition::Fact(f, None)) if f.rsplit('.').next() == Some(CLEARED.name))
    }

    /// `DoorShutter_SetupAction`.
    fn setup_action(&mut self, action: Action) {
        self.action = action;
        self.action_timer = 0;
    }

    /// `DoorShutter_SetupDoor`: the action for the side Player is on; true if the door is barred.
    pub fn setup_door(&mut self, play: &mut PlayState) -> bool {
        let [behind, front] = self.rooms();
        self.from_front = if behind == front {
            let d = self.actor.shape_rot.y.wrapping_sub(self.actor.yaw_towards_player);
            (d as i32).abs() < 0x4000
        } else {
            behind != self.actor.room
        };
        let one_way = if self.is_boss() { !self.from_front } else { self.from_front && self.thing.settings.yes(ONE_WAY.name) };
        let barred = self.condition().is_some();
        let plain = !(one_way || barred || self.is_boss() || self.thing.settings.yes(LOCKED.name));
        self.gfx_type = LOOKS[self.thing.kind.look][!plain as usize];
        if one_way {
            self.setup_action(Action::Unopenable);
        } else if barred && !self.is_open(play) {
            self.setup_action(Action::Barred);
            self.bars_closed_amount = 1.0;
            return true;
        } else {
            self.setup_action(if barred { Action::Unbarred } else { Action::Idle });
        }
        false
    }

    /// `DoorShutter_GetPlayerDistance`: Player's distance forwards from the door (negative
    /// behind it), or `MAXFLOAT` when he's beyond `max_dist_sides` to a side or `max_dist_y`
    /// above or below.
    fn get_player_distance(&self, player_pos: Vec3, offset_y: f32, max_dist_sides: f32, max_dist_y: f32) -> f32 {
        let rel = self.actor.world_to_actor_coords(Vec3::new(player_pos.x, player_pos.y + offset_y, player_pos.z));
        if rel.x.abs() > max_dist_sides || rel.y.abs() > max_dist_y { f32::MAX } else { rel.z }
    }

    /// `DoorShutter_GetPlayerSide`: 1 when Player is near and facing the door's front, -1 its
    /// back, else 0.
    fn get_player_side(&self, play: &PlayState) -> i8 {
        if play.player_in_cs_mode() {
            return 0;
        }
        let Some(p) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) else { return 0 };
        let g = S_GFX_INFO[self.gfx_type as usize];
        let offset_y = if self.gfx_type != LIVING { 0.0 } else { 80.0 };
        let dist = self.get_player_distance(p.actor.world_pos, offset_y, g.range_sides as f32, g.range_y as f32);
        if dist.abs() < 50.0 {
            let mut yaw_diff = p.actor.shape_rot.y.wrapping_sub(self.actor.shape_rot.y);
            // In front, facing the door is facing the opposite way to it: centre on 0.
            if dist > 0.0 {
                yaw_diff = (-0x8000i32 as i16).wrapping_sub(yaw_diff);
            }
            if (yaw_diff as i32).abs() < 0x3000 {
                return if dist >= 0.0 { 1 } else { -1 };
            }
        }
        0
    }

    /// `player->naviTextId = id`.
    fn set_navi_text_id(play: &mut PlayState, id: i32) {
        if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
            p.navi_text_id = id;
        }
    }

    /// `OnePointCutscene_Attention` on the door (out of the arena: it passes itself).
    fn attention_on_self(&self, play: &mut PlayState) {
        if let Some(me) = play.cur_actor {
            let a = play.cam_actor_of(me, &self.actor);
            play.onepoint_attention(a);
        }
    }

    /// `DoorShutter_Idle`: Player may open the door; a locked door takes a small key (or needs
    /// the boss key), and its switch flag is set when it opens.
    fn idle(&mut self, play: &mut PlayState) {
        if self.unlock_timer != 0 && !self.is_locked(play) {
            // A script's doing.
            self.unlock_timer = 0;
        }
        if self.is_active {
            self.setup_action(Action::Open);
            self.actor.velocity.y = 0.0;
            if self.unlock_timer != 0 {
                play.set_thing_fact(&self.thing, "unlocked", true);
                if !self.is_boss() {
                    let m = play.save.map_index as usize;
                    if let Some(k) = play.save.inventory.dungeon_keys.get_mut(m) {
                        *k -= 1;
                    }
                    audio_play_actor_sfx2(play, NA_SE_EV_CHAIN_KEY_UNLOCK);
                } else {
                    audio_play_actor_sfx2(play, NA_SE_EV_CHAIN_KEY_UNLOCK_B);
                }
            }
        } else {
            let door_direction = self.get_player_side(play);
            if door_direction != 0 {
                let m = play.save.map_index as usize;
                if self.unlock_timer != 0 {
                    if self.is_boss() {
                        // CHECK_DUNGEON_ITEM(DUNGEON_BOSS_KEY, mapIndex).
                        let items = play.save.inventory.dungeon_items.get(m).copied().unwrap_or(0) as u32;
                        if items & (1 << DUNGEON_BOSS_KEY) == 0 {
                            Self::set_navi_text_id(play, -0x204);
                            return;
                        }
                    } else if play.save.inventory.dungeon_keys.get(m).copied().unwrap_or(0) <= 0 {
                        Self::set_navi_text_id(play, -0x203);
                        return;
                    }
                }
                let me = play.cur_actor;
                let unlocking = self.unlock_timer != 0;
                if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
                    if unlocking {
                        p.door_timer = 10;
                    }
                    p.door_type = PLAYER_DOORTYPE_SLIDING;
                    p.door_direction = door_direction;
                    p.door_actor = me;
                }
            }
        }
    }

    /// `DoorShutter_InitOpeningDoorCam`: the door camera, held longer when the door will bar
    /// behind Player.
    fn init_opening_door_cam(&mut self, play: &mut PlayState) {
        let saved_gfx_type = self.gfx_type;
        let mut door_cam_timer2 = 15;
        if self.setup_door(play) {
            door_cam_timer2 = 32;
        }
        // The action, gfxType and barsClosedAmount back as they were.
        self.setup_action(Action::Open);
        self.gfx_type = saved_gfx_type;
        self.bars_closed_amount = 0.0;
        let bg_cam_index = play.player.and_then(|h| play.actors.downcast::<Player>(h)).map(|p| p.sliding_door_bg_cam_index).unwrap_or(0);
        let data = play.data.clone();
        let me = play.cur_actor;
        play.game_camera.change_door_cam(&data.camera, &play.col, me, bg_cam_index, 12, door_cam_timer2, 10);
    }

    /// `DoorShutter_UpdateOpening`: the door slides up 200 (the living door shrinks open);
    /// the first frame plays the sound and changes the camera. True once open.
    fn update_opening(&mut self, play: &mut PlayState) -> bool {
        if self.gfx_type != LIVING {
            if self.actor.velocity.y == 0.0 {
                audio_play_actor_sfx2(play, NA_SE_EV_SLIDE_DOOR_OPEN);
                self.init_opening_door_cam(play);
            }
            eng_math::step_to_f(&mut self.actor.velocity.y, 15.0, 3.0);
            let target = self.actor.home_pos.y + 200.0;
            let step = self.actor.velocity.y;
            if eng_math::step_to_f(&mut self.actor.world_pos.y, target, step) {
                return true;
            }
        } else {
            if self.living_door_closed_amount == 100 {
                audio_play_actor_sfx2(play, NA_SE_EV_BUYODOOR_OPEN);
                self.init_opening_door_cam(play);
            }
            if eng_math::step_to_s(&mut self.living_door_closed_amount, 0, 10) {
                return true;
            }
        }
        false
    }

    /// `DoorShutter_UpdateBarsClosed`: the bars towards `target` (1 barred, 0 unbarred) by 0.2
    /// a frame, the sound as they start. True when there.
    fn update_bars_closed(&mut self, play: &mut PlayState, target: f32) -> bool {
        if self.bars_closed_amount == 1.0 - target {
            let sfx = match (self.gfx_type != LIVING, target == 1.0) {
                (true, true) => NA_SE_EV_METALDOOR_CLOSE,
                (true, false) => NA_SE_EV_METALDOOR_OPEN,
                (false, true) => NA_SE_EV_BUYOSHUTTER_CLOSE,
                (false, false) => NA_SE_EV_BUYOSHUTTER_OPEN,
            };
            audio_play_actor_sfx2(play, sfx);
        }
        eng_math::step_to_f(&mut self.bars_closed_amount, target, 0.2)
    }

    /// `DoorShutter_BarAndWaitSwitchFlag`, and `DoorShutter_WaitClear`: barred until its condition
    /// holds. Once a room is cleared the camera turns back to Link too.
    fn barred(&mut self, play: &mut PlayState) {
        if self.update_bars_closed(play, 1.0) {
            if self.is_open(play) {
                self.setup_action(Action::Unbar);
                self.attention_on_self(play);
                if self.by_clearing()
                    && let Some(a) = play.player.and_then(|h| play.cam_actor(h))
                {
                    play.onepoint_attention(a);
                }
                self.action_timer = -100;
            } else if self.get_player_side(play) != 0 {
                // "Solve the puzzle in this room", or "strong iron bars block the door".
                let puzzle = self.thing.kind.look == LOOK_LIVING && !self.by_clearing();
                Self::set_navi_text_id(play, if puzzle { -0x20B } else { -0x202 });
            }
        }
    }

    /// `DoorShutter_UnbarredCheckSwitchFlag`: unbarred, its condition is asked again.
    fn unbarred(&mut self, play: &mut PlayState) {
        if !self.is_active && !self.is_open(play) {
            self.setup_action(Action::Barred);
        } else {
            self.idle(play);
        }
    }

    /// `DoorShutter_Open`: once unlocked and the room behind it loaded, it opens; once Player is
    /// more than 50 away (20 for the boss door), it closes.
    fn open(&mut self, play: &mut PlayState) {
        // DECR(unlockTimer) == 0.
        if self.unlock_timer != 0 {
            self.unlock_timer -= 1;
        }
        if self.unlock_timer == 0 && play.room_ctx.status == 0 && self.update_opening(play) {
            let dist = if self.is_boss() { 20.0 } else { 50.0 };
            if self.actor.xz_dist_to_player > dist {
                if self.setup_door(play) {
                    // Barred behind Player: closes faster.
                    self.actor.velocity.y = 30.0;
                }
                if self.gfx_type != LIVING {
                    audio_play_actor_sfx2(play, NA_SE_EV_SLIDE_DOOR_CLOSE);
                    self.setup_action(Action::Close);
                } else {
                    audio_play_actor_sfx2(play, NA_SE_EV_BUYODOOR_CLOSE);
                    if self.action == Action::Barred && !self.by_clearing() {
                        audio_play_actor_sfx2(play, NA_SE_EV_BUYOSHUTTER_CLOSE);
                    }
                    self.setup_action(Action::LivingDoorClose);
                }
            }
        }
    }

    /// `DoorShutter_Unbar`: after the attention camera has turned to the door (or 100 odd
    /// frames), the bars slide away.
    fn unbar(&mut self, play: &mut PlayState) {
        if self.action_timer != 0 {
            if self.action_timer < 0 {
                if play.state_frames % 2 != 0 {
                    self.action_timer += 1;
                }
                // func_8005B198: the category the attention camera attended.
                if self.actor.category as i32 == play.onepoint.d_8011d3ac || self.action_timer == 0 {
                    self.action_timer = 5;
                }
            } else {
                self.action_timer -= 1;
            }
        } else if self.update_bars_closed(play, 0.0) {
            self.setup_action(Action::Unbarred);
            play.audio.func_800f5b58();
        }
    }

    /// `DoorShutter_SetupClosed`: the door is shut. The room behind Player goes, the respawn
    /// point is set, and a door barred on his side holds him a moment.
    fn setup_closed(&mut self, play: &mut PlayState) {
        let room = self.actor.room;
        let player_pos = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos);
        if self.actor.room >= 0 {
            if let Some(pp) = player_pos {
                let rel = self.actor.world_to_actor_coords(pp);
                self.actor.room = self.rooms()[if rel.z < 0.0 { 0 } else { 1 }];
            }
            if room != self.actor.room {
                // Player went back: the rooms swap.
                std::mem::swap(&mut play.room_ctx.cur, &mut play.room_ctx.prev);
                play.room_ctx.active_buf_page ^= 1;
            }
            play.room_change_done();
            play.setup_respawn_point(RESPAWN_MODE_DOWN, RESPAWN_PARAMS);
        }
        self.is_active = false;
        self.actor.velocity.y = 0.0;
        let carrying = play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.state1 & STATE1_11 != 0);
        if self.setup_door(play) && !carrying {
            // Barred behind Player.
            self.setup_action(Action::WaitPlayerSurprised);
            play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_2);
        }
    }

    /// `DoorShutter_Close`: the door slides down to its home; landing, it thuds (with dust when
    /// it slammed), shakes the camera, and is shut.
    fn close(&mut self, play: &mut PlayState) {
        if self.actor.velocity.y < 20.0 {
            eng_math::step_to_f(&mut self.actor.velocity.y, 20.0, 8.0);
        }
        let (home_y, step) = (self.actor.home_pos.y, self.actor.velocity.y);
        if eng_math::step_to_f(&mut self.actor.world_pos.y, home_y, step) {
            if self.actor.velocity.y > 20.0 {
                self.actor.floor_height = self.actor.home_pos.y;
                let (a, pos) = (self.actor.clone(), self.actor.world_pos);
                actor_spawn_floor_dust_ring(play, &a, pos, 45.0, 10, 8.0, 500, 10, false);
            }
            audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
            quake(play, CAM_ID_MAIN, QUAKE_TYPE_3, -32536, 2, 10);
            play.rumble.request(self.actor.xyz_dist_to_player_sq, 180, 20, 100);
            self.setup_closed(play);
        }
    }

    /// `DoorShutter_JabuDoorClose`.
    fn living_door_close(&mut self, play: &mut PlayState) {
        if eng_math::step_to_s(&mut self.living_door_closed_amount, 100, 10) {
            self.setup_closed(play);
        }
    }

    /// `DoorShutter_WaitPlayerSurprised`: 32 frames, then Player is let go.
    fn wait_player_surprised(&mut self, play: &mut PlayState) {
        let t = self.action_timer;
        self.action_timer = t.wrapping_add(1);
        if t > 30 {
            play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_7);
            self.setup_door(play);
        }
    }

    /// `DoorShutter_DrawJabuJabuDoor`: the eight sections round the door's centre.
    fn draw_living_door(base: &MtxF, closed_amount: f32, out: &mut DrawOut) {
        let mut angle = 0.0f32;
        let y_scale = closed_amount * 0.01;
        for (i, dl) in S_LIVING_DOOR_DLISTS.iter().enumerate() {
            let mut m = *base;
            m.rotate_z(angle);
            if i % 2 == 0 {
                m.translate(0.0, 800.0, 0.0);
            } else if i == 1 || i == 7 {
                m.translate(0.0, 848.52, 0.0);
            } else {
                m.translate(0.0, 989.94, 0.0);
            }
            if closed_amount != 100.0 {
                m.scale(1.0, y_scale, 1.0);
            }
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh("object_bdan_objects", dl)), m.to_mat4()));
            angle -= 2.0 * PI / S_LIVING_DOOR_DLISTS.len() as f32;
        }
    }
}

/// `Quake_Request(Play_GetCamera(play, cam_id), ty)`, then `Quake_SetSpeed(i, speed)`,
/// `Quake_SetPerturbations(i, y, 0, 0, 0)` and `Quake_SetDuration(i, duration)`.
fn quake(play: &mut PlayState, cam_id: i16, ty: u32, speed: i16, y: i16, duration: i16) {
    let i = play.quake_request(cam_id, ty);
    play.quake_set_speed(i, speed);
    play.quake_set_perturbations(i, y, 0, 0, 0);
    play.quake_set_duration(i, duration);
}

/// `DoorShutter_ShouldDraw`: the view's eye on Player's side of the door (always in a
/// cutscene).
pub fn seen_from(rs: &RenderState, to_player: i16, play: &PlayState, view: &ViewInfo) -> bool {
    if play.player_in_cs_mode() {
        return true;
    }
    let yaw = rs.rot[1];
    let to_eye = eng_math::atan2_s(view.eye.z - rs.pos.z, view.eye.x - rs.pos.x);
    let rel_eye = (to_eye.wrapping_sub(yaw) as i32).abs();
    let rel_player = (to_player.wrapping_sub(yaw) as i32).abs();
    !((rel_player < 0x4000 && rel_eye > 0x4000) || (rel_player > 0x4000 && rel_eye < 0x4000))
}

/// Indices into the render state's extras.
mod rs {
    /// `angles`: `yawTowardsPlayer`.
    pub const YAW_TOWARDS_PLAYER: usize = 0;
    /// `values`: `barsClosedAmount`, `jabuDoorClosedAmount`.
    pub const BARS_CLOSED_AMOUNT: usize = 0;
    pub const LIVING_DOOR_CLOSED_AMOUNT: usize = 1;
    /// `switches`: `gfxType`, `unlockTimer`, and the room the door was in.
    pub const GFX_TYPE: usize = 0;
    pub const UNLOCK_TIMER: usize = 1;
    pub const ROOM: usize = 2;
}

impl ActorImpl for DoorShutter {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `DoorShutter_Update`: nothing while Player talks, is dead, gets an item or is held
    /// (`PLAYER_STATE1_28`), but for its first.
    fn update(&mut self, play: &mut PlayState) {
        let state1 = play.player.and_then(|h| play.actors.downcast::<Player>(h)).map(|p| p.state1).unwrap_or(0);
        if state1 & (STATE1_6 | STATE1_7 | STATE1_10 | STATE1_28) == 0 || self.action == Action::Start {
            match self.action {
                Action::Start => {
                    self.setup_door(play);
                }
                Action::Unopenable => {}
                Action::Idle => self.idle(play),
                Action::Barred => self.barred(play),
                Action::Unbarred => self.unbarred(play),
                Action::Open => self.open(play),
                Action::Unbar => self.unbar(play),
                Action::Close => self.close(play),
                Action::LivingDoorClose => self.living_door_close(play),
                Action::WaitPlayerSurprised => self.wait_player_surprised(play),
            }
        }
    }
    fn slid_open_by_link(&mut self) {
        self.is_active = true;
    }
    fn render_state(&self) -> RenderState {
        let mut s = RenderState::of(&self.actor);
        s.angles = vec![self.actor.yaw_towards_player];
        s.values = vec![self.bars_closed_amount, self.living_door_closed_amount as f32];
        s.switches = vec![self.gfx_type as u32, self.unlock_timer as u8 as u32, self.actor.room as u8 as u32];
        s
    }
    /// `DoorShutter_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if self.action == Action::Start || !seen_from(rs, rs.angles.get(rs::YAW_TOWARDS_PLAYER).copied().unwrap_or(0), play, view) {
            return;
        }
        let gfx_type = rs.switches[rs::GFX_TYPE] as u8;
        let unlock_timer = rs.switches[rs::UNLOCK_TIMER] as u8 as i8;
        let room = rs.switches[rs::ROOM] as u8 as i8;
        let bars_closed_amount = rs.values[rs::BARS_CLOSED_AMOUNT];
        let living_closed_amount = rs.values[rs::LIVING_DOOR_CLOSED_AMOUNT];
        let g = S_GFX_INFO[gfx_type as usize];
        let mut m = MtxF::from_mat4(actor_draw_matrix(rs));
        if gfx_type == LIVING {
            Self::draw_living_door(&m, living_closed_amount, out);
            if bars_closed_amount != 0.0 {
                let scale = (living_closed_amount * 0.01) * bars_closed_amount;
                // (gDPSetEnvColor alpha 255 * scale: no purpose.)
                m.translate(0.0, 0.0, g.bars_offset_z as f32);
                m.scale(scale, scale, scale);
                if let Some((file, sym)) = g.bars_dl {
                    out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(file, sym)), m.to_mat4()));
                }
            }
        } else {
            let mut door_mesh = keys::mesh(g.door_dl.0, g.door_dl.1);
            if g.bars_dl.is_some() {
                let [behind, front] = self.rooms();
                if play.room_ctx.prev.num >= 0 || behind == front {
                    let yaw = eng_math::atan2_s(rs.pos.z - view.eye.z, rs.pos.x - view.eye.x);
                    if (rs.rot[1].wrapping_sub(yaw) as i32).abs() < 0x4000 {
                        m.rotate_y(PI);
                    }
                } else if room == behind {
                    m.rotate_y(PI);
                }
            } else if self.is_boss() {
                door_mesh = keys::bake(&boss_door_bake_name(self.thing.settings.choice("sign")));
            }
            out.opa.push(DrawCmd::new(MeshKey::named(door_mesh), m.to_mat4()));
            if bars_closed_amount != 0.0
                && let Some((file, sym)) = g.bars_dl
            {
                m.translate(0.0, g.bars_open_offset_y as f32 * (1.0 - bars_closed_amount), g.bars_offset_z as f32);
                out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(file, sym)), m.to_mat4()));
            }
        }
        if unlock_timer != 0 {
            m.scale(0.01, 0.01, 0.025);
            let ty = if self.is_boss() {
                DOORLOCK_BOSS
            } else if gfx_type == SPIRIT {
                DOORLOCK_NORMAL_SPIRIT
            } else {
                DOORLOCK_NORMAL
            };
            actor_draw_door_lock(out, &m, unlock_timer as i32, ty);
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
