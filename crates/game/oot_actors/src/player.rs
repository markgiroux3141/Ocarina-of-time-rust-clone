//! Player movement, ported from `ovl_player_actor/z_player.c` (the decomp commit in use still
//! calls most of these `func_808xxxxx`; each port names its original).
//!
//! Not ported: the debug fly mode (`Player_UpdateNoclip`).
//!
//! Naming: fields keep the decomp's `unk_XXX` names where the decomp has no name yet, so the
//! port can be diffed against the C. File-scope statics (`sControlStickMagnitude` ...) live in
//! `PlayerStatics`.
//!
//! Params (`PLAYER_PARAMS`, the scene's spawn list or a respawn's `playerParams`): `startBgCamIndex`
//! bits 0 to 7 (`PLAYER_GET_START_BG_CAM_INDEX`: the scene's camera setting to start with, read by
//! `Play_Init`; 0xFF none); `startMode` bits 8 to 11 (`PLAYER_GET_START_MODE`, `PlayerStartMode`:
//! 0 nothing, 1 time travel, 2 blue warp, 3 a door, 4 a grotto, 5 a warp song, 6 Farore's Wind,
//! 7 knocked over, 8 to 12 as 14, 13 idle, 14 a few slow steps, 15 a few steps at the exit's
//! speed); bits 12 to 15 unused (0xF in the debug `depth_test_scene`). Init sets
//! `respawn[RESPAWN_MODE_DOWN].playerParams` to idle with the same camera.
//! Flags: `Player_Init` sets the scene's bit in `infTable[INFTABLE_INDEX_1AX]` (the
//! dungeons visited, for the minimap's entrance marks) and reads EVENTCHKINF_B0 and EVENTCHKINF_25 for
//! the title card (all ported in `oot_game::play_scene`); dismounting reads EVENTCHKINF_EPONA_OBTAINED;
//! the debug fly mode's L and D-left sets the room's temp clear flag (not ported).

#![allow(non_snake_case)] // fields keep the decomp's unk_XXX names

use eng_collision::bgcheck::{BGCHECK_Y_MIN, CollisionContext, PolyId, udist_plane_to_pos};
use eng_collision::dyna::BGCHECK_SCENE;
use eng_input::pad::{BTN_A, BTN_Z, Input, stick_to_mag_angle};
use eng_math::*;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTOR_PLAYER, ACTORCAT_NPC, ACTORCAT_PLAYER, ActorContext, ActorHandle, ActorImpl, PLAYER_BODYPART_WAIST, PlayerIface};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::camera::CAM_ID_MAIN;
use crate::bg_heavy_block::ACTOR_BG_HEAVY_BLOCK;
use oot_game::cutscene::CsCmdActorCue;
use oot_game::play_scene::{PlayIo, SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR, SCENE_SHADOW_TEMPLE, SCENE_KOKIRI_FOREST};
/// `SCENE_LAKE_HYLIA`, `SCENE_CHAMBER_OF_THE_SAGES` (`scene_table.h`).
const SCENE_LAKE_HYLIA: u16 = 0x57;
const SCENE_CHAMBER_OF_THE_SAGES: u16 = 0x44;
use oot_game::save::{RESPAWN_MODE_DOWN, RESPAWN_MODE_RETURN, RESPAWN_MODE_TOP};
use oot_game::scene::EntranceInfo;
use oot_game::transition::{TRANS_TRIGGER_OFF, TRANS_TRIGGER_START, TRANS_TYPE_FADE_BLACK, TRANS_TYPE_FADE_BLACK_FAST, TRANS_TYPE_FADE_WHITE, TRANS_TYPE_SANDSTORM_END};
use std::cell::RefCell;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::data::{AgeProperties, AnimId, GameData, Regs};
use oot_game::player_lib::Blinker;
use oot_game::skelanime::{ANIMMODE_LOOP, ANIMMODE_ONCE, SkelAnime};
use oot_game::surface::{SurfaceType, WALL_FLAG_0, WALL_FLAG_1, WALL_FLAG_2, WALL_FLAG_3, WALL_FLAG_CRAWLSPACE_1, WALL_FLAG_CRAWLSPACE_2, WALL_FLAG_6};
use oot_game::target::{ACTOR_FLAG_LOCK_ON_DISABLED, TargetView};
use oot_game::collision_check::{self as cc, ColliderCylinder, ColliderCylinderInit, ColliderElementInit, ColliderInit, ColliderMut, ColliderQuad, ColliderQuadInit, ColliderElementDamageInfoAT, ColliderElementDamageInfoACInit};
use eng_collision::math3d::Cylinder16;

// stateFlags1
pub const STATE1_0: u32 = 1 << 0; // going through an exit
/// `PLAYER_STATE1_SWINGING_BOTTLE`: the bottle swung, catching (`Player_Action_SwingBottle`'s first 8 frames).
pub const STATE1_1: u32 = 1 << 1;
pub const STATE1_2: u32 = 1 << 2;
pub const STATE1_3: u32 = 1 << 3;
/// `PLAYER_STATE1_9`: the bow's or slingshot's string drawn back (`func_8083442C`, `func_808351D4`).
pub const STATE1_9: u32 = 1 << 9;
pub const STATE1_8: u32 = 1 << 8; // item change pending
/// `sItemButtons`: B, C-Left, C-Down, C-Right (`Player_GetItemOnButton`'s 0 to 3).
const S_ITEM_BUTTONS: [u16; 4] = [eng_input::pad::BTN_B, eng_input::pad::BTN_CLEFT, eng_input::pad::BTN_CDOWN, eng_input::pad::BTN_CRIGHT];
/// `PLAYER_MASK_NONE` (`player.h`).
const PLAYER_MASK_NONE: u8 = 0;
/// `PLAYER_ITEM_CHG_13` (`z_player.c`'s `ItemChangeType`): the bottle's and boomerang's change.
const PLAYER_ITEM_CHG_13: i32 = 13;
pub const STATE1_10: u32 = 1 << 10; // getting an item
pub const STATE1_24: u32 = 1 << 24;
pub const STATE1_4: u32 = 1 << 4; // locked on (Player_CheckHostileLockOn)
pub const STATE1_7: u32 = 1 << 7; // dead
pub const STATE1_15: u32 = 1 << 15; // Z pressed this lock-on
pub const STATE1_23: u32 = 1 << 23; // riding
pub const STATE1_25: u32 = 1 << 25; // boomerang in flight
pub const STATE1_6: u32 = 1 << 6;
pub const STATE1_11: u32 = 1 << 11; // holding an actor
pub const STATE1_12: u32 = 1 << 12;
pub const STATE1_13: u32 = 1 << 13;
pub const STATE1_14: u32 = 1 << 14;
pub const STATE1_16: u32 = 1 << 16;
pub const STATE1_17: u32 = 1 << 17;
pub const STATE1_18: u32 = 1 << 18; // jumping
pub const STATE1_19: u32 = 1 << 19; // freefall
pub const STATE1_20: u32 = 1 << 20;
pub const STATE1_21: u32 = 1 << 21;
pub const STATE1_22: u32 = 1 << 22; // shielding
pub const STATE1_26: u32 = 1 << 26;
pub const STATE1_27: u32 = 1 << 27; // swimming
pub const STATE1_28: u32 = 1 << 28;
pub const STATE1_29: u32 = 1 << 29;
pub const STATE1_30: u32 = 1 << 30;
pub const STATE1_31: u32 = 1 << 31;
// stateFlags2
pub const STATE2_0: u32 = 1 << 0;
pub const STATE2_10: u32 = 1 << 10; // under the water surface
pub const STATE2_11: u32 = 1 << 11; // diving from the surface
pub const STATE2_1: u32 = 1 << 1;
pub const STATE2_13: u32 = 1 << 13; // keep the target (Switch Z-targeting)
pub const STATE2_21: u32 = 1 << 21;
pub const STATE2_2: u32 = 1 << 2;
pub const STATE2_3: u32 = 1 << 3;
/// `PLAYER_STATE2_4`: pushing or pulling a block that takes it (the block clears it when it stops).
pub const STATE2_4: u32 = 1 << 4;
pub const STATE2_5: u32 = 1 << 5; // facing follows currentYaw
pub const STATE2_6: u32 = 1 << 6;
pub const STATE2_8: u32 = 1 << 8;
pub const STATE2_9: u32 = 1 << 9;
pub const STATE2_12: u32 = 1 << 12;
pub const STATE2_14: u32 = 1 << 14;
pub const STATE2_15: u32 = 1 << 15; // held still (Boss_Tw's ice)
pub const STATE2_16: u32 = 1 << 16;
pub const STATE2_18: u32 = 1 << 18;
pub const STATE2_19: u32 = 1 << 19; // side hop / backflip
pub const STATE2_22: u32 = 1 << 22;
/// `PLAYER_STATE2_23`: an ocarina listener is near (an actor sets it each frame it'd hear
/// the ocarina), `_24`: the ocarina is out for it (the listener starts the song's check),
/// `_25`: the ocarina's turned to `unk_6A8` (`player.h`).
pub const STATE2_23: u32 = 1 << 23;
pub const STATE2_24: u32 = 1 << 24;
pub const STATE2_25: u32 = 1 << 25;
pub const STATE2_26: u32 = 1 << 26;
pub const STATE2_27: u32 = 1 << 27;
pub const STATE2_28: u32 = 1 << 28; // idle fidget
pub const STATE2_17: u32 = 1 << 17; // spin attack
pub const STATE2_30: u32 = 1 << 30; // stab lunge
pub const STATE2_7: u32 = 1 << 7;
pub const STATE2_31: u32 = 1 << 31;
/// `PLAYER_STATE2_29`: not drawn (`Player_Draw`), while Link browses a shop's shelves
/// (`En_Ossan`).
pub const STATE2_29: u32 = 1 << 29;
// stateFlags3
pub const STATE3_1: u32 = 1 << 1;
pub const STATE3_3: u32 = 1 << 3;
pub const STATE3_4: u32 = 1 << 4;
/// `PLAYER_STATE3_5`: the ocarina out as soon as the talk ends (`En_Skj` sets it).
pub const STATE3_5: u32 = 1 << 5;
/// `PLAYER_STATE3_RESTORE_NAYRUS_LOVE`: Nayru's Love to come back once the magic is idle.
pub const STATE3_6: u32 = 1 << 6;
pub const STATE3_7: u32 = 1 << 7;

// PlayerDoorType.
pub const PLAYER_DOORTYPE_AJAR: i8 = -1;
pub const PLAYER_DOORTYPE_NONE: i8 = 0;
pub const PLAYER_DOORTYPE_HANDLE: i8 = 1;
pub const PLAYER_DOORTYPE_SLIDING: i8 = 2;
pub const PLAYER_DOORTYPE_FAKE: i8 = 3;

/// What Player does to the play state, the camera and other actors during its update, applied
/// in order right after it (Player is out of the actor context while it updates; the C calls
/// these in place).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlayRequest {
    /// `Player_RequestRumble`: `Rumble_Request` at distance 0.
    Rumble { source_strength: u8, duration: u8, decrease_rate: u8 },
    /// `Player_RequestCameraSetting`: `Camera_RequestSetting` on the main camera, unless the scene's camera
    /// is fixed (`Play_CamIsNotFixed`), where `CAM_SET_SCENE_TRANSITION` only changes the
    /// interface alpha.
    CamSetting(i16),
    /// `Camera_RequestSetting(Play_GetCamera(play, CAM_ID_MAIN), setting)`.
    ChangeSetting(i16),
    /// `Camera_ChangeDoorCam(mainCam, door, bgCamIndex, 0, timer1, timer2, timer3)`.
    DoorCam { door: ActorHandle, bg_cam_index: i16, timers: [i16; 3] },
    /// `Camera_SetFinishedFlag(mainCam)`.
    CamDone,
    /// `interfaceCtx.hbaAmmo--` (`func_808350A4`): what's left.
    HbaAmmo(u16),
    /// `play->shootingGalleryStatus` as Player leaves it (`func_808350A4`, `Player_Action_8084FA54`).
    ShootingGalleryStatus(i8),
    /// `Room_RequestNewRoom`: load a room.
    RoomLoad(i8),
    /// `Room_FinishRoomChange`: the previous room goes.
    RoomChangeDone,
    /// The door's `openAnim` and `playerIsOpening = true`.
    OpenDoor { door: ActorHandle, open_anim: u8 },
    /// `slidingDoor->isActive = true`: Player opens a sliding door (`Door_Shutter`).
    SlidingDoorActive(ActorHandle),
    /// `doorActor->room = play->roomCtx.curRoom.num`, and its double's.
    DoorRoom { door: ActorHandle },
    /// `actor->flags |= ACTOR_FLAG_TALK`: Player accepted the actor's talk offer (the actor's
    /// `Actor_TalkOfferAccepted` sees it in its update this frame).
    TalkRequest(ActorHandle),
    /// `actor->textId = text_id` (an ajar door's 0xD0).
    SetTextId { actor: ActorHandle, text_id: u16 },
    /// `Message_StartTextbox(play, textId, actor)`.
    StartTextbox { text_id: u16, actor: Option<ActorHandle> },
    /// `Interface_SetDoAction(play, action)`.
    DoAction(u16),
    /// `interactedActor->parent = &this->actor` (`Player_ActionHandler_2`): Player took the actor's
    /// item (its `Actor_HasParent` is true from now).
    SetParent(ActorHandle),
    /// `chest->unk_1F4 = v`: Player opens the chest, with the long (1) or short (-1) animation.
    ChestOpen { chest: ActorHandle, unk_1f4: i16 },
    /// Player_Action_Roll's bonk: a tree's `home.rot.y = 1` (`En_Wood02`: drop and sway), or a
    /// large crate's `home.rot.z = 1` (`Obj_Kibako2`: break).
    Bonk { actor: ActorHandle, rot_z: bool },
    /// `Camera_SetCameraData(Play_GetCamera(play, CAM_ID_MAIN), 4, NULL, NULL, data2, 0, 0)`.
    SetCameraData { data2: i16 },
    /// `Environment_ChangeLightSetting(play, lightSetting)`: the floor's light setting.
    ChangeLightSetting(u32),
    /// `Item_DropCollectible(play, &pos, params)` (`func_8083E4C4`).
    DropCollectible { pos: Vec3, params: i16 },
    /// `Item_Give(play, item)`, in its place among the requests (after `Message_StartTextbox`,
    /// whose heart piece text counts the pieces before this one).
    ItemGive(u8),
    /// `Interface_SetNaviCall(play, naviCallState)`.
    NaviCall(u16),
    /// `func_8084DFF4`'s sound for item `get_item_id`, after its `Item_Give` (a heart piece's
    /// fanfare counts the pieces with this one): `Audio_PlayFanfare`, or a sound effect for a
    /// rupee or a heart.
    GetItemFanfare(i16),
    /// `func_800F6964(arg)`: every player fades out (the secret hole's exit).
    FadeOutAllSeq(u16),
    /// A sound, in its order among Player's calls.
    Sfx(PlayerSfx),
    /// `OnePointCutscene_Init(play, cs_id, timer, actor, parent)`, the actor Player himself
    /// (`player`) or NULL.
    OnePointCutscene { cs_id: i16, timer: i16, player: bool, parent: i16 },
    /// `play->gameOverCtx.state = state` (`func_80836448`, `func_80843AE8`).
    GameOverState(u16),
    /// `Letterbox_SetSizeTarget(size)`.
    LetterboxSizeTarget(i32),
    /// `Player_SpawnFairy(play, this, &pos, &offset, FAIRY_REVIVE_DEATH)`: the bottled fairy that
    /// revives Link, at `pos` (the offset applied).
    SpawnReviveFairy(Vec3),
    /// `func_8083819C`'s burnt Deku Shield: `Actor_Spawn(ACTOR_ITEM_SHIELD, pos, params 1)` and
    /// `Message_StartTextbox(play, 0x305F, NULL)` (`Inventory_DeleteEquipment` ran in place).
    BurnDekuShield(Vec3),
    /// The death's and the revival's audio calls.
    Audio(PlayerAudio),
    /// `CollisionCheck_SpawnShieldParticles` (`metal`: with its light) or the particles of
    /// `CollisionCheck_SpawnShieldParticlesWood` (its sound is a `Sfx`): the sword on a wall
    /// (`func_80842DF4`).
    ShieldParticles { pos: Vec3, metal: bool },
    /// `func_80832630`: a hit's freeze, `actorCtx.freezeFlashTimer` 1 unless one runs.
    FreezeFlash,
    /// `sBloodFuncs[kind]` at `pos` (`func_8002F9EC`'s `CollisionCheck_BlueBlood`).
    Blood { kind: u8, pos: Vec3 },
    /// `func_8002F9EC`'s `play->roomCtx.drawParams[0] = 1` (Jabu-Jabu's draw config quickens its
    /// pulse).
    RoomDrawParam0,
    /// `func_80842A28`'s `play->actorCtx.unk_02 = 4`: the hammer's shock wave.
    HammerShock,
    /// `Player_UseItem`'s Lens of Truth: on or off (`Magic_RequestChange(play, 0,
    /// MAGIC_CONSUME_LENS)`), or the error.
    UseLens,
    /// `Actor_DisableLens(play)`.
    DisableLens,
    /// `Player_RequestQuake(play, speed, y, duration)`: a decaying quake (type 3) on the main
    /// camera (`crate::quake`).
    Quake { speed: i32, y: i32, duration: i32 },
    /// `TitleCard_Clear(play, &play->actorCtx.titleCtx)` (`Player_UseItem`'s cutscene items).
    TitleCardClear,
    /// `play->haltAllActors = true` (`func_808382DC`'s void out).
    HaltAllActors,
    /// `this->heldActor = Actor_SpawnAsChild(&play->actorCtx, &this->actor, play, ACTOR_EN_ARROW,
    /// world.pos, 0, shape.rot.y, 0, params)` (`func_8083442C`): the seed or arrow held, Player's
    /// child. Applied by Player's update, which sets `heldActor`.
    SpawnHeldArrow { pos: Vec3, yaw: i16, params: i16 },
    /// `Player_SpawnMagicSpell(play, this, spell)` (`Player_Action_808507F4`): Farore's Wind (0),
    /// Nayru's Love (1) or Din's Fire (2). Player holds (`PLAYER_STATE1_28`, `_29`) and the meter is
    /// set to go down as if it spawned; applied by Player's update, which undoes both if it didn't
    /// (`Magic_Reset`).
    SpawnMagicSpell { spell: usize, pos: Vec3 },
    /// `this->subCamId = OnePointCutscene_Init(play, 1100, -101, NULL, CAM_ID_MAIN)` (Din's Fire,
    /// `func_8083AF44`). Applied by Player's update.
    SpellCamera,
    /// `func_80832340`'s end of that camera, if it's still the 1100's. Applied by Player's update.
    EndSpellCamera,
    /// `Interface_SetSubTimerToFinalSecond(play)`.
    SubTimerToFinalSecond,
    /// `Player_SpawnMagicSpell(play, this, 1)` for `PLAYER_STATE3_RESTORE_NAYRUS_LOVE`.
    RestoreNayrusLove(Vec3),
    /// `Player_InitExplosiveIA`'s `Actor_SpawnAsChild(&play->actorCtx, &this->actor, play,
    /// explosiveInfo->actorId, world.pos, 0, shape.rot.y, 0, 0)` and what follows it: the bomb (or
    /// Bombchu) in hand, Player's child, `Inventory_ChangeAmmo(explosiveInfo->itemId, -1)`.
    /// Player holds `expected` (the handle the spawn gives, `ActorContext::next_handle`) from the
    /// call on, as the C holds the actor; applied by Player's update, which puts the real handle
    /// in its place, or undoes the hold if the spawn failed (the C's NULL).
    SpawnHeldExplosive { id: i16, item: u8, pos: Vec3, yaw: i16, expected: ActorHandle },
    /// `func_808359FC`'s `Actor_Spawn(ACTOR_EN_BOOM, ...)`, its `moveTo` and `returnTimer` 20.
    SpawnBoomerang { pos: Vec3, rot: [i16; 3], move_to: Option<ActorHandle> },
    /// `Player_InitHookshotIA`'s `this->heldActor = Actor_SpawnAsChild(&play->actorCtx,
    /// &this->actor, play, ACTOR_ARMS_HOOK, world.pos, 0, shape.rot.y, 0, 0)`: the hook on the
    /// hookshot, Player's child. Applied by Player's update, which sets `heldActor`.
    SpawnHeldHook { pos: Vec3, yaw: i16 },
    /// `Actor_Kill(heldActor)` (`Player_DestroyHookshot`): the hook gone.
    KillHeld(ActorHandle),
    /// `heldActor->parent = NULL`: Player lets go of what he held (`Player_DetachHeldActor`,
    /// `func_808350A4`'s shot).
    ReleaseHeld(ActorHandle),
    /// `Player_Action_80846050` (and `_80846260`) on the lift's frame: `interactRangeActor->parent =
    /// &this->actor`, and for the plain lift its floor, wall, ceiling and water flags cleared
    /// (`bg_check_clear`).
    Lift { actor: ActorHandle, bg_check_clear: u16 },
    /// `func_8084409C` and `Player_Action_80846358`: what Player carried is thrown: `world.rot.y`,
    /// `speed` and `velocity.y` set before he lets go.
    Throw { actor: ActorHandle, yaw: i16, speed: f32, velocity_y: f32 },
    /// `Player_Action_808464B0`: what Player carried is put down: `velocity.y` and `speed` 0.
    PutDown(ActorHandle),
    /// `Player_Action_80846120`: `Actor_WorldToActorCoords(heavyBlock, &heavyBlock->unk_164,
    /// &this->leftHandPos)`: where the left hand has the heavy block.
    HoldHeavyBlock { actor: ActorHandle, hand: Vec3 },
    /// `Player_Action_80846120`: the heavy block thrown: `speed`, `velocity.y`, `gravity` and
    /// `minVelocityY` set before Player lets go.
    Launch { actor: ActorHandle, speed: f32, velocity_y: f32, gravity: f32, min_velocity_y: f32 },
    /// `Actor_Spawn(&play->actorCtx, play, ACTOR_EN_ARROW, pos, rot, params)`: a Deku nut thrown
    /// (`Player_Action_8084E604`).
    SpawnArrow { pos: Vec3, rot: [i16; 3], params: i16 },
    /// `Camera_RequestMode(Play_GetCamera(play, CAM_ID_MAIN), mode)` made inside Player's update
    /// (`func_8083AD4C`), which used its result already (`Player::camera_request_mode`).
    CamRequestMode(i16),
    /// `AudioOcarina_SetInstrument(instrument)` (`Player_SetupAction` putting the ocarina away).
    OcarinaSetInstrument(u8),
    /// `Message_StartOcarina(play, action)`.
    StartOcarina(u16),
    /// `Camera_SetViewParam(Play_GetCamera(play, CAM_ID_MAIN), CAM_VIEW_TARGET, actor)`.
    CamViewTarget(ActorHandle),
    /// `play->mainCamera.stateFlags &= ~CAM_STATE_EXTERNAL_FINISHED`.
    CamClearFinished,
    /// `Actor_Spawn(ACTOR_DEMO_KANKYO, 0, 0, 0, params)`: the warp songs' sparkles, out
    /// (`DEMOKANKYO_WARP_OUT`, `Environment_WarpSongLeave` if it can't spawn) or in.
    WarpSparkles(i16),
    /// `func_80837530`'s `Actor_Spawn(ACTOR_EN_M_THUNDER, bodyPartsPos[PLAYER_BODYPART_WAIST], 0, 0,
    /// 0, Player_GetMeleeWeaponHeld(this) | arg2)`: the spin attack's effect. Its init reads
    /// Player as he was at the call (`waist`, `shape_yaw`, `state2`: he's out of the arena when
    /// the request runs, `crate::en_m_thunder::spawn_from_player`), and its write to his
    /// `stateFlags2` (`PLAYER_STATE2_17` off) is applied by Player's update after the spawn.
    SpawnMThunder { waist: Vec3, params: i16, shape_yaw: i16, state2: u32 },
    /// `Player_UpdateBottleHeld`'s inventory half: `Inventory_UpdateBottleItem(play, item,
    /// heldItemButton)` and the pause menu's cursor item (Player's half runs in his update).
    UpdateBottleItem { item: u8, button: i8 },
    /// `Player_SpawnFairy(play, this, &leftHandPos, &D_80854A1C, FAIRY_REVIVE_BOTTLE)`: a bottled
    /// fairy let out, at `pos`.
    SpawnBottleFairy(Vec3),
    /// `Player_Action_8084EFC0`'s `Actor_Spawn(dropInfo->actorId, ..., dropInfo->actorParams)`:
    /// what a bottle lets out (a fish, blue fire, bugs).
    SpawnBottleDrop { id: i16, pos: Vec3, rot: [i16; 3], params: i16 },
    /// `Health_ChangeBy(play, amount)`.
    HealthChangeBy(i16),
    /// The horse's `child`: Player (`Actor_MountHorse`, `mounted`) or none (`func_8084C9BC`'s
    /// `rideActor->actor.child = NULL`).
    HorseChild { horse: ActorHandle, mounted: bool },
    /// `rideActor->stateFlags &= ~ENHORSE_FLAG_8`: the lash over.
    HorseClearFlag8(ActorHandle),
    /// `Actor_RequestHorseCameraSetting(play, this)`.
    HorseCameraSetting,
}

/// `sMagicArrowCosts`: the Fire, Ice and Light Arrows'.
pub const MAGIC_ARROW_COSTS: [i16; 3] = [4, 4, 8];
/// `sMagicSpellCosts`: three unused spells', Farore's Wind's, Nayru's Love's, Din's Fire's.
pub const MAGIC_SPELL_COSTS: [i16; 6] = [12, 24, 24, 12, 24, 12];

/// What `Player_UseItem` reads of the save for a spell: `respawn[RESPAWN_MODE_TOP].data`,
/// `magicCapacity`, `magicState`, `playerData.magic`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MagicView {
    pub respawn_top_data: i8,
    pub capacity: i16,
    pub state: i16,
    pub magic: i8,
}

impl MagicView {
    fn of(save: &oot_game::save::SaveContext) -> Self {
        MagicView { respawn_top_data: save.respawn[RESPAWN_MODE_TOP].data, capacity: save.magic_capacity, state: save.magic_state, magic: save.magic }
    }
}

/// `Player_SpawnMagicSpell`: the actor of `spell` (0 Farore's Wind, 1 Nayru's Love, 2 Din's Fire) at
/// `pos`. False if it didn't spawn.
fn player_spawn_magic_spell(play: &mut PlayState, pos: Vec3, spell: usize) -> bool {
    const MAGIC_SPELL_ACTOR_IDS: [i16; 3] = [crate::magic_wind::ACTOR_MAGIC_WIND, crate::magic_dark::ACTOR_MAGIC_DARK, crate::magic_fire::ACTOR_MAGIC_FIRE];
    match play.actor_spawn(MAGIC_SPELL_ACTOR_IDS[spell], pos, [0; 3], 0) {
        Ok(_) => true,
        Err(e) => {
            log::warn!("Player_SpawnMagicSpell({spell}): {e:?}");
            false
        }
    }
}

/// `Player_UpdateBottleHeld` (`z_player_lib.c`): the bottle on the button Link used holds `item`
/// (`Inventory_UpdateBottleItem`, with the pause menu's cursor item), and Player's item in hand
/// and item action follow (an emptied bottle stays the one in hand).
pub fn player_update_bottle_held(play: &mut PlayState, item: u8, item_action: i32) {
    let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) else { return };
    let button = p.update_bottle_held(item, item_action);
    if !(1..=3).contains(&button) {
        // cButtonSlots[button - 1]: the C reads out of the array for B.
        log::warn!("Player_UpdateBottleHeld: heldItemButton {button} isn't a C button");
        return;
    }
    let set = oot_game::item::inventory_update_bottle_item(&mut play.save, item, button as u8);
    play.pause_ctx.cursor_item[oot_game::kaleido::PAUSE_ITEM as usize] = set as u16;
}

/// The audio calls of Player's death and revival.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlayerAudio {
    /// `Audio_SetBgmVolumeOffDuringFanfare`.
    BgmVolumeOffDuringFanfare,
    /// `Audio_SetBgmVolumeOnDuringFanfare`.
    BgmVolumeOnDuringFanfare,
    /// `Audio_StopBgmAndFanfare(fadeOutDuration)`.
    StopBgmAndFanfare(u16),
    /// `Audio_PlayFanfare(seqId)`.
    PlayFanfare(u16),
}

/// `PlayerHitResponseType` (`player.h`): `func_80837C0C`'s reactions.
pub const PLAYER_HIT_RESPONSE_NONE: i32 = 0;
pub const PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE: i32 = 1;
pub const PLAYER_HIT_RESPONSE_KNOCKBACK_SMALL: i32 = 2;
pub const PLAYER_HIT_RESPONSE_FROZEN: i32 = 3;
pub const PLAYER_HIT_RESPONSE_ELECTRIFIED: i32 = 4;

/// `PlayerKnockbackType` (`player.h`): what `Actor_SetPlayerKnockback` asks for.
pub const PLAYER_KNOCKBACK_NONE: u8 = 0;
pub const PLAYER_KNOCKBACK_SMALL: u8 = 1;
pub const PLAYER_KNOCKBACK_LARGE: u8 = 2;
pub const PLAYER_KNOCKBACK_LARGE_ELECTRIFIED: u8 = 3;

/// `PLAYER_TUNIC_GORON`, `PLAYER_SHIELD_DEKU` (`player.h`).
const PLAYER_TUNIC_GORON: u8 = 1;
const PLAYER_SHIELD_DEKU: u8 = 1;
const PLAYER_SHIELD_HYLIAN: u8 = 2;
/// `ROOM_ENV_HOT` (`room.h`): a hot room's `environmentType` (`behaviorType2`).
const ROOM_ENV_HOT: u8 = 3;
/// `SCENE_SPIRIT_TEMPLE_BOSS` (`scene_table.h`).
const SCENE_SPIRIT_TEMPLE_BOSS: u16 = 0x17;

/// `D_80854398`: the string drawn back, by `unk_860`: `NA_SE_IT_BOW_DRAW`, `NA_SE_IT_SLING_DRAW`,
/// `NA_SE_IT_HOOKSHOT_READY` (`itembank_table.h`: 0x1807, 0x1821, 0x1827).
const D_80854398: [u16; 3] = [0x1807, 0x1821, 0x1827];
/// `D_808543DC`: let go with nothing loaded: `NA_SE_IT_BOW_FLICK`, `NA_SE_IT_SLING_FLICK` (0x1830,
/// 0x1835).
const D_808543DC: [u16; 2] = [0x1830, 0x1835];
/// `NA_SE_IT_HOOKSHOT_RECEIVE` (`itembank_table.h`: 0x1828).
const NA_SE_IT_HOOKSHOT_RECEIVE: u16 = 0x1828;
/// `NA_SE_IT_BOOMERANG_THROW` (`itembank_table.h`: 0x1805).
const NA_SE_IT_BOOMERANG_THROW: u16 = 0x1805;
/// `NA_SE_PL_CATCH_BOOMERANG` (`playerbank_table.h`: 0x836).
pub(crate) const NA_SE_PL_CATCH_BOOMERANG: u16 = 0x836;
/// `D_808543CC` and `D_808543D4`: the bow's and the hookshot's raise from walking, and their wait.
const D_808543CC: [&str; 2] = ["link_bow_walk2ready", "link_hook_walk2ready"];
const D_808543D4: [&str; 2] = ["link_bow_bow_wait", "link_hook_wait"];
/// `ACTOR_EN_ARROW` (`actor_table.h`: 0x0016).
pub const ACTOR_EN_ARROW: i16 = 0x0016;
/// `ArrowType` (`z_en_arrow.h`).
pub const ARROW_NORMAL_HORSE: i16 = 1;
pub const ARROW_NORMAL: i16 = 2;
pub const ARROW_FIRE: i16 = 3;
pub const ARROW_SEED: i16 = 9;
pub const ARROW_NUT: i16 = 10;
/// `ROOM_TYPE_INDOORS` (`room.h`): `roomCtx.curRoom.type` (the room's `behaviorType1`).
const ROOM_TYPE_INDOORS: u8 = 2;
/// `UNK6AE_ROT_*` (`player.h`).
const UNK6AE_ROT_FOCUS_X: u16 = 1 << 0;
const UNK6AE_ROT_FOCUS_Y: u16 = 1 << 1;
const UNK6AE_ROT_UPPER_X: u16 = 1 << 6;
const UNK6AE_ROT_UPPER_Z: u16 = 1 << 8;
const UNK6AE_ROT_UPPER_Y: u16 = 1 << 7;
/// `D_80854578`: the mount's animation and Link's offset from the horse's `riderPos` (from its
/// left, from its right).
const D_80854578: [(&str, f32, f32); 2] = [("link_uma_left_up", 35.17, 6.609_999_7), ("link_uma_right_up", -34.16, 7.91)];
/// `D_808548FC`, `D_80854914`, `D_8085492C`: where `func_8084C89C` tests for getting off (the
/// floor; the walls 20 up and 20 down), by side.
const D_808548FC: [Vec3; 2] = [Vec3::new(40.0, 0.0, 0.0), Vec3::new(-40.0, 0.0, 0.0)];
const D_80854914: [Vec3; 2] = [Vec3::new(60.0, 20.0, 0.0), Vec3::new(-60.0, 20.0, 0.0)];
const D_8085492C: [Vec3; 2] = [Vec3::new(60.0, -20.0, 0.0), Vec3::new(-60.0, -20.0, 0.0)];
/// `D_80854944`: Link's animation for the horse's (`ENHORSE_ANIM_*` less 2).
const D_80854944: [Option<&str>; 9] = [
    Some("link_uma_anim_stop"),
    Some("link_uma_anim_stand"),
    Some("link_uma_anim_walk"),
    Some("link_uma_anim_slowrun"),
    Some("link_uma_anim_fastrun"),
    Some("link_uma_anim_jump100"),
    Some("link_uma_anim_jump200"),
    None,
    None,
];
/// `D_80854968`: the lash, by the horse's animation (less 2).
const D_80854968: [Option<&str>; 9] = [
    Some("link_uma_anim_walk_muti"),
    Some("link_uma_anim_walk_muti"),
    Some("link_uma_anim_walk_muti"),
    Some("link_uma_anim_slowrun_muti"),
    Some("link_uma_anim_fastrun_muti"),
    Some("link_uma_anim_fastrun_muti"),
    Some("link_uma_anim_fastrun_muti"),
    None,
    None,
];
/// `D_8085498C`: standing on the horse.
const D_8085498C: [&str; 3] = ["link_uma_wait_3", "link_uma_wait_1", "link_uma_wait_2"];
/// `D_80854998`: the mount's climb and sitting frames, by side.
const D_80854998: [[u8; 2]; 2] = [[32, 58], [25, 42]];
/// `D_8085499C`: the riding animations' `prevTransl`.
const D_8085499C: [i16; 3] = [-69, 7146, -266];
/// `D_808549A4`: the pats of `link_uma_wait_1` (`ANIMSFX_DATA(ANIMSFX_TYPE_GENERAL, frame)`).
const D_808549A4: [(u16, i16); 8] = [
    (NA_SE_PL_CALM_HIT, 0x800 | 48),
    (NA_SE_PL_CALM_HIT, 0x800 | 58),
    (NA_SE_PL_CALM_HIT, 0x800 | 68),
    (NA_SE_PL_CALM_PAT, 0x800 | 92),
    (NA_SE_PL_CALM_PAT, 0x800 | 110),
    (NA_SE_PL_CALM_PAT, 0x800 | 126),
    (NA_SE_PL_CALM_PAT, 0x800 | 132),
    (NA_SE_PL_CALM_PAT, -(0x800 | 136)),
];
/// `CAM_STATE_LOCK_MODE` (`camera.h`): the main camera takes no mode request.
const CAM_STATE_LOCK_MODE: i16 = 1 << 5;
/// `BowSlingshotStringData` (`Player_PostLimbDrawGameplay`, `sBowSlingshotStringData`): the
/// adult's bow string and the child's slingshot string, and where they hang from the right hand.
const BOW_SLINGSHOT_STRING: [(&str, &str, Vec3); 2] =
    [("object_link_boy", "gLinkAdultBowStringDL", Vec3::new(0.0, -360.4, 0.0)), ("object_link_child", "gLinkChildSlingshotStringDL", Vec3::new(606.0, 236.0, 0.0))];

/// The ice round frozen Link (`Player_Draw` under `PLAYER_STATE2_14`): `gEffIceFragment3DL` with
/// `Gfx_TwoTexScroll` on segment 8 and `gDPSetEnvColor(0, 50, 100, 255)`.
const ICE_BAKE: &str = "Player/ice";
const SEG_ICE_SCROLL: u8 = 0x08;
const SEG_ICE_ENV: u8 = 0x0C;

/// `Player_Draw`'s ice scroll at `gameplay_frames`: `Gfx_TwoTexScroll(G_TX_RENDERTILE, 0,
/// (0 - gameplayFrames) % 128, 32, 32, 1, 0, (gameplayFrames * -2) % 128, 32, 32)` (u32 arithmetic).
fn ice_scroll(gameplay_frames: u32) -> Vec<(u32, u32)> {
    let y1 = 0u32.wrapping_sub(gameplay_frames) % 128;
    let y2 = gameplay_frames.wrapping_mul((-2i32) as u32) % 128;
    oot_game::scene_table::gfx_two_tex_scroll(0, 0, y1, 32, 32, 1, 0, y2, 32, 32)
}

/// `gHoverBootsCircleDL` under the hover boots (`Player_DrawGameplay`): segment 8 its scroll,
/// `SEG_HOVER_COLOR` a colour list of the bake's for the prim's alpha and the env.
const HOVER_BAKE: &str = "Player/hover_circle";
const SEG_HOVER_SCROLL: u8 = 8;
const SEG_HOVER_COLOR: u8 = 9;
fn hover_scroll(gameplay_frames: u32) -> Vec<(u32, u32)> {
    let y2 = gameplay_frames.wrapping_mul((-15i32) as u32) % 128;
    oot_game::scene_table::gfx_two_tex_scroll(0, 0, 0, 16, 32, 1, 0, y2, 16, 32)
}

// Player_DrawImpl's bakes, shared with the pause menu's Link.
use oot_game::player_lib::{BOOT_BAKES, BRACELET_BAKE, GAUNTLET_BAKES, GAUNTLET_COLORS, SEG_GAUNTLET_COLOR};

/// `sMaskDlists` by `currentMask - 1`: each on the head's matrix (segment 0x0D); the Bunny Hood's two
/// ears each on its own, multiplied onto the head's (segment 0x0B: bones `EAR_BONES`).
const MASK_BAKES: [(&str, &str); 8] = [
    ("Player/mask_keaton", "gLinkChildKeatonMaskDL"),
    ("Player/mask_skull", "gLinkChildSkullMaskDL"),
    ("Player/mask_spooky", "gLinkChildSpookyMaskDL"),
    ("Player/mask_bunny", "gLinkChildBunnyHoodDL"),
    ("Player/mask_goron", "gLinkChildGoronMaskDL"),
    ("Player/mask_zora", "gLinkChildZoraMaskDL"),
    ("Player/mask_gerudo", "gLinkChildGerudoMaskDL"),
    ("Player/mask_truth", "gLinkChildMaskOfTruthDL"),
];
/// The ears' bones, right then left: after the skeleton's 21 limbs.
const EAR_BONES: [eng_gfx::BoneId; 2] = [21, 22];

/// `BunnyEarKinematics` (`sBunnyEarKinematics`): the Bunny Hood's ears' swing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BunnyEarKinematics {
    pub rot: [i16; 3],
    pub ang_vel: [i16; 3],
}

impl BunnyEarKinematics {
    /// `Player_UpdateBunnyEars`: damped, pulled back upright, pushed by `force` (his motion as his
    /// body sees it), each at most 6000 a frame; bent backwards, they swivel outwards.
    pub fn update(&mut self, force: [i16; 2]) {
        for i in 0..2 {
            let v = &mut self.ang_vel[i];
            *v = v.wrapping_sub(*v >> 3);
            *v = v.wrapping_add((-(self.rot[i] as i32) >> 2) as i16);
            *v = v.wrapping_add(force[i] >> 2).clamp(-6000, 6000);
            self.rot[i] = self.rot[i].wrapping_add(*v);
        }
        self.rot[2] = if self.rot[0] < 0 { self.rot[0] >> 1 } else { 0 };
    }
}

/// The Bunny Hood's ears' matrices, right then left, on the head's `head` with the kinematics' `rot`
/// (0: standing still, as `EnMm_Draw`'s).
fn bunny_ears(head: glam::Mat4, rot: [i16; 3]) -> [glam::Mat4; 2] {
    let right = [rot[1].wrapping_add(0x3E2), rot[2].wrapping_add(0xDBE), rot[0].wrapping_sub(0x348A)];
    let left = [rot[1].wrapping_sub(0x3E2), rot[2].wrapping_neg().wrapping_sub(0xDBE), rot[0].wrapping_sub(0x348A)];
    [(-240.0, right), (240.0, left)].map(|(z, rot)| head * oot_game::sys_matrix::MtxF::set_translate_rotate_yxz(97.0, -1203.0, z, rot).to_mat4())
}

/// `gLinkChildBunnyHoodDL` on someone else's head (`En_Mm`'s, once it's sold to him): `head` under
/// `root`, the ears still.
pub fn bunny_hood_draw(play: &PlayState, root: glam::Mat4, head: glam::Mat4) -> eng_gfx::DrawCmd {
    let mut bones = vec![glam::Mat4::IDENTITY; EAR_BONES[0] as usize];
    bones[play.data.limb("HEAD")] = head;
    bones.extend(bunny_ears(head, [0; 3]));
    let mesh = eng_gfx::MeshKey::named(oot_game::pack::keys::bake(MASK_BAKES[oot_game::face_reaction::PLAYER_MASK_BUNNY as usize - 1].0));
    eng_gfx::DrawCmd { mesh, transform: root, bones, params: Default::default() }
}

/// `entrance_table.h`: the desert's side of the colossus, its cutscenes' entrance.
const ENTR_DESERT_COLOSSUS_0: u16 = 0x123;

/// `gLinkAdultHookshotReticleDL` (`Player_DrawHookshotReticle`).
const RETICLE_BAKE: &str = "Player/hookshot_reticle";
/// The reticle bake's setup segment (`SETUPDL_7`), one the list doesn't use.
const SEG_RETICLE_SETUP: u8 = 0x0C;

/// Player's own bakes (docs/adr/0012-actor-bakes.md): the frozen ice, the child's bracelet and masks, the
/// adult's gauntlet plates and boots, the bottle in hand (`sBottleDLists`, its colour dynamic).
pub fn bakes() -> Vec<oot_game::pack::MeshBake> {
    use oot_game::pack::{BakeBody, BakeSegment, MeshBake};
    let skel = || BakeSegment::SkeletonMatrices { file: "object_link_boy".into(), symbol: "gLinkAdultSkel".into() };
    let boy = |s: &str| ("object_link_boy".to_string(), s.to_string());
    let gauntlets = GAUNTLET_BAKES.iter().enumerate().map(|(i, name)| {
        let (l, r) = (if i & 2 == 0 { "2" } else { "3" }, if i & 1 == 0 { "2" } else { "3" });
        MeshBake {
            name: (*name).into(),
            object: "object_link_boy".into(),
            segments: vec![(0x0D, skel()), (SEG_GAUNTLET_COLOR, BakeSegment::DynamicColor { env: true, prim: false })],
            prelude: vec![SEG_GAUNTLET_COLOR],
            body: BakeBody::DLists(vec![
                boy("gLinkAdultLeftGauntletPlate1DL"),
                boy("gLinkAdultRightGauntletPlate1DL"),
                boy(&format!("gLinkAdultLeftGauntletPlate{l}DL")),
                boy(&format!("gLinkAdultRightGauntletPlate{r}DL")),
            ]),
        }
    });
    let boots = BOOT_BAKES.iter().zip(["Iron", "Hover"]).map(|(name, kind)| MeshBake {
        name: (*name).into(),
        object: "object_link_boy".into(),
        segments: vec![(0x0D, skel())],
        prelude: vec![],
        body: BakeBody::DLists(vec![boy(&format!("gLinkAdultLeft{kind}BootDL")), boy(&format!("gLinkAdultRight{kind}BootDL"))]),
    });
    let masks = MASK_BAKES.iter().map(|&(name, dl)| MeshBake {
        name: name.into(),
        object: "object_link_child".into(),
        segments: vec![(0x0D, BakeSegment::SkeletonMatrices { file: "object_link_child".into(), symbol: "gLinkChildSkel".into() }), (0x0B, BakeSegment::Matrices(EAR_BONES.to_vec()))],
        prelude: vec![],
        body: BakeBody::DLists(vec![("object_link_child".into(), dl.into())]),
    });
    gauntlets.chain(boots).chain(masks).chain(vec![
        MeshBake {
            name: HOVER_BAKE.into(),
            object: "gameplay_keep".into(),
            segments: vec![
                (SEG_HOVER_SCROLL, BakeSegment::Dynamic(hover_scroll(0))),
                // gDPSetPrimColor(0x80, 0x80, 255, 255, 255, alpha), gDPSetEnvColor(120, 90, 30, 128).
                (SEG_HOVER_COLOR, BakeSegment::Dynamic(vec![(0xFA00_8080, 0xFFFF_FFFF), (0xFB00_0000, 0x785A_1E80), (0xDF00_0000, 0)])),
            ],
            prelude: vec![SEG_HOVER_COLOR],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gHoverBootsCircleDL".into())]),
        },
        MeshBake {
            name: ICE_BAKE.into(),
            object: "gameplay_keep".into(),
            segments: vec![(SEG_ICE_ENV, BakeSegment::Commands(vec![(0xFB00_0000, 0x0032_64FF), (0xDF00_0000, 0)])), (SEG_ICE_SCROLL, BakeSegment::Dynamic(ice_scroll(0)))],
            prelude: vec![SEG_ICE_ENV],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffIceFragment3DL".into())]),
        },
        MeshBake {
            name: BRACELET_BAKE.into(),
            object: "object_link_child".into(),
            segments: vec![(0x0D, BakeSegment::SkeletonMatrices { file: "object_link_child".into(), symbol: "gLinkChildSkel".into() })],
            prelude: vec![],
            body: BakeBody::DLists(vec![("object_link_child".into(), "gLinkChildGoronBraceletDL".into())]),
        },
        MeshBake {
            name: RETICLE_BAKE.into(),
            object: "object_link_boy".into(),
            // SETUPDL_7 first; the list's own gSPMatrix(0x01000000): the billboard (bone 0).
            segments: vec![(SEG_RETICLE_SETUP, oot_game::pack::BakeSegment::Commands({
                let mut d = oot_game::gbi::setup_dl::setup_dl_7();
                d.end();
                d.0
            })), (0x01, oot_game::pack::BakeSegment::Matrix(0))],
            prelude: vec![SEG_RETICLE_SETUP],
            body: BakeBody::DLists(vec![boy("gLinkAdultHookshotReticleDL")]),
        },
        MeshBake {
            name: BOTTLE_BAKES[0].into(),
            object: "object_link_boy".into(),
            segments: vec![(SEG_BOTTLE_COLOR, BakeSegment::DynamicColor { env: true, prim: false })],
            prelude: vec![SEG_BOTTLE_COLOR],
            body: BakeBody::DLists(vec![("object_link_boy".into(), "gLinkAdultBottleDL".into())]),
        },
        MeshBake {
            name: BOTTLE_BAKES[1].into(),
            object: "object_link_child".into(),
            segments: vec![(SEG_BOTTLE_COLOR, BakeSegment::DynamicColor { env: true, prim: false })],
            prelude: vec![SEG_BOTTLE_COLOR],
            body: BakeBody::DLists(vec![("object_link_child".into(), "gLinkChildBottleDL".into())]),
        },
    ])
    .collect()
}

/// The left hand's lists a cutscene puts in `leftHandDLists` over the model group's
/// (`func_80851A50`, the Master Sword's pedestal; `func_80852648`, Ganon's knock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftHandDLists {
    /// `gPlayerLeftHandBgsDLs` (the child's: holding the Master Sword).
    Bgs,
    /// `gPlayerLeftHandClosedDLs`.
    Closed,
    /// `gPlayerLeftHandOpenDLs` (the sword knocked out of it, `func_80852648`).
    Open,
}

impl LeftHandDLists {
    /// The model type whose lists these are (`PLAYER_MODELTYPE_*`), as the render state's switch
    /// (0 for none).
    pub fn switch(v: Option<LeftHandDLists>) -> u32 {
        match v {
            None => 0,
            Some(LeftHandDLists::Bgs) => 1,
            Some(LeftHandDLists::Closed) => 2,
            Some(LeftHandDLists::Open) => 3,
        }
    }
}

/// Player's sounds: what its `Player_PlaySfx`-style calls ask the audio for, at Player
/// (`&this->actor.projectedPos`) unless said.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlayerSfx {
    /// `Sfx_PlaySfxCentered`: no position.
    NoPos(u16),
    /// `Player_PlaySfx`: `Audio_PlaySfxGeneral` at Player, the default scales.
    Actor(u16),
    /// `func_800F4010`: a footstep at speed `f32`.
    Footstep(u16, f32),
    /// `func_800F4138`, `func_800F4190`.
    F4138(u16, f32),
    F4190(u16),
    /// `Audio_SetCodeReverb`: the floor's echo.
    CodeReverb(i8),
    /// `Audio_StopSfxById`.
    StopById(u16),
    /// `Audio_SetBaseFilter`: the underwater filter (and the bubbling).
    BaseFilter(u8),
    /// `Actor_PlaySfx(actor, sfxId)` on another actor (the held one).
    AtActor(ActorHandle, u16),
    /// `Sfx_PlaySfxAtPos(&gSaveContext.respawn[RESPAWN_MODE_TOP].pos, sfxId)`: Farore's Wind's point.
    AtFaroresWind(u16),
}

/// `SurfaceMaterial` (`bgcheck.h`): the ones Player names.
const SURFACE_MATERIAL_SAND: u16 = 1;
/// `SURFACE_MATERIAL_WOOD`, `SURFACE_MATERIAL_DIRT_SOFT` (`bgcheck.h`).
const SURFACE_MATERIAL_WOOD: u16 = 10;
const SURFACE_MATERIAL_DIRT_SOFT: u16 = 11;
const SURFACE_MATERIAL_WATER_SHALLOW: u16 = 4;
const SURFACE_MATERIAL_WATER_DEEP: u16 = 5;
/// `PLAYER_BOOTS_IRON` (`player.h`).
pub const PLAYER_BOOTS_IRON: u8 = 1;
/// `PLAYER_BOOTS_HOVER` (`player.h`).
pub const PLAYER_BOOTS_HOVER: u8 = 2;
use oot_game::audio::sfx::*;

// floor properties (FLOOR_PROPERTY_*)
const FLOOR_PROPERTY_5: u32 = 5;
const FLOOR_PROPERTY_12: u32 = 12;
const FLOOR_TYPE_4: u32 = 4;
/// `FLOOR_TYPE_5`: ice.
const FLOOR_TYPE_5: u32 = 5;
const FLOOR_TYPE_10: u32 = 10;
const FLOOR_TYPE_11: u32 = 11;
const FLOOR_TYPE_12: u32 = 12;
/// `FLOOR_EFFECT_1` (`z64bgcheck.h`): slippery.
const FLOOR_EFFECT_1: u32 = 1;
const FLOOR_EFFECT_2: u32 = 2;
/// `NA_SE_PL_SLIP_LEVEL` (`playerbank_table.h`: 0x8D0).
const NA_SE_PL_SLIP_LEVEL: u16 = 0x8D0;
/// `ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS`, `ENTR_RETURN_GROTTO` (`scene.h`).
const ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS: u16 = 0x7FF9;
const ENTR_RETURN_GROTTO: u16 = 0x7FFF;
/// `sReturnEntranceGroupData`: the "return entrances" an exit of `ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS`
/// to `ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_MAGIC` (0x7FF9 to 0x7FFE) leads by, each group indexed by
/// `play->spawn` (the spawn the scene was entered at: the way back to where Link came from).
/// The values are `entrance_table.h`'s (`tests::return_entrances` checks each by name).
pub const RETURN_ENTRANCE_GROUP_DATA: [u16; 14] = [
    // ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_MAGIC
    0x45B, // 0: ENTR_DEATH_MOUNTAIN_TRAIL_4, from the magic fairy's fountain
    0x482, // 1: ENTR_DEATH_MOUNTAIN_CRATER_3, from the double magic fairy's fountain
    0x340, // 2: ENTR_HYRULE_CASTLE_2, from the double defence fairy's fountain (an adult)
    // ENTR_RETURN_2
    0x44B, // 3: ENTR_KAKARIKO_VILLAGE_9, from Kakariko's potion shop
    0x2A2, // 4: ENTR_MARKET_DAY_5, from the market's potion shop
    // ENTR_RETURN_BAZAAR
    0x201, // 5: ENTR_KAKARIKO_VILLAGE_3
    0x3B8, // 6: ENTR_MARKET_DAY_6
    // ENTR_RETURN_4
    0x4EE, // 7: ENTR_KAKARIKO_VILLAGE_11, from the House of Skulltula
    0x3C0, // 8: ENTR_BACK_ALLEY_DAY_2, from the Bombchu shop
    // ENTR_RETURN_SHOOTING_GALLERY
    0x463, // 9: ENTR_KAKARIKO_VILLAGE_10
    0x1CD, // 10: ENTR_MARKET_DAY_8
    // ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS
    0x394, // 11: ENTR_ZORAS_FOUNTAIN_5, from Farore's Wind's fountain
    0x340, // 12: ENTR_HYRULE_CASTLE_2, from Din's Fire's fountain (a child)
    0x57C, // 13: ENTR_DESERT_COLOSSUS_7, from Nayru's Love's fountain
];
/// `sReturnEntranceGroupIndices`: where each group starts in `RETURN_ENTRANCE_GROUP_DATA`, by
/// `nextEntranceIndex - ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS` (the spell fountains, the
/// shooting gallery, `ENTR_RETURN_2`, the bazaar, `ENTR_RETURN_4`, the magic fountains).
pub const RETURN_ENTRANCE_GROUP_INDICES: [u8; 6] = [11, 9, 3, 5, 7, 0];

/// `Player_HandleExitsAndVoids`' return entrance: `sReturnEntranceGroupData` by the exit's group
/// and `play->spawn`. Out of the table (a spawn past its group, read on into the next group or
/// past the table in the C) it's `None`.
pub fn return_entrance(next_entrance_index: u16, spawn: usize) -> Option<u16> {
    let group = *RETURN_ENTRANCE_GROUP_INDICES.get(next_entrance_index.checked_sub(ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS)? as usize)? as usize;
    RETURN_ENTRANCE_GROUP_DATA.get(group + spawn).copied()
}
const FLOOR_PROPERTY_6: u32 = 6;
const FLOOR_PROPERTY_7: u32 = 7;
const FLOOR_PROPERTY_8: u32 = 8;
const FLOOR_PROPERTY_9: u32 = 9;
/// `FLOOR_PROPERTY_11`: a diving board (running off it over deep water dives).
const FLOOR_PROPERTY_11: u32 = 11;
const FLOOR_TYPE_6: u32 = 6;
const FLOOR_TYPE_8: u32 = 8;
const FLOOR_TYPE_7: u32 = 7;
const FLOOR_TYPE_9: u32 = 9;
const FLOOR_TYPE_2: u32 = 2;
const FLOOR_TYPE_3: u32 = 3;
/// `SCENE_FOREST_TEMPLE` (`scene_table.h`): the Forest Temple.
const SCENE_FOREST_TEMPLE: u16 = 0x03;

/// `PLAYER_ANIMGROUP_*` indices used here (group 0 = wait, 1 = walk, 2 = run, ...).
pub mod group {
    pub const WAIT: usize = 0;
    /// `PLAYER_ANIMGROUP_defense`, `_defense_wait`, `_defense_end` (`player.h`).
    pub const DEFENSE: usize = 0x14;
    pub const DEFENSE_WAIT: usize = 0x15;
    pub const DEFENSE_END: usize = 0x16;
    /// `PLAYER_ANIMGROUP_pull_start`, `_pulling`, `_pull_end` (`player.h`).
    pub const PULL_START: usize = 0x23;
    pub const PULLING: usize = 0x24;
    /// `PLAYER_ANIMGROUP_down_slope_slip_end`, `_up_slope_slip_end` (`player.h`).
    pub const DOWN_SLOPE_SLIP_END: usize = 0x2A;
    pub const UP_SLOPE_SLIP_END: usize = 0x2B;
    pub const PULL_END: usize = 0x25;
    pub const WALK: usize = 1;
    /// `PLAYER_ANIMGROUP_carryB`, `_throw`, `_put` (`player.h`: 0x0D, 0x1D, 0x1E).
    pub const CARRY_B: usize = 0x0D;
    pub const THROW: usize = 0x1D;
    pub const PUT: usize = 0x1E;
    pub const RUN: usize = 2;
    pub const DAMAGE_RUN: usize = 3;
    pub const HEAVY_RUN: usize = 4;
    pub const LANDING: usize = 14;
    pub const SHORT_LANDING: usize = 15;
    pub const ROLL: usize = 16;
    pub const ROLL_BONK: usize = 17;
    pub const END_WALK_A: usize = 18;
    pub const END_WALK_B: usize = 19;
    pub const TURN: usize = 26;
    /// `PLAYER_ANIMGROUP_check`, `_check_wait`, `_check_end` (`player.h`: 0x20 to 0x22).
    pub const CHECK: usize = 0x20;
    pub const CHECK_WAIT: usize = 0x21;
    pub const CHECK_END: usize = 0x22;
    pub const TARGET_EXIT_R: usize = 27;
    pub const TARGET_EXIT_L: usize = 28;
    pub const PARALLEL_BACKWALK: usize = 31;
    pub const TARGET_WAIT_L: usize = 5;
    pub const TARGET_WAIT_R: usize = 6;
    pub const TARGET_ENTER: usize = 7;
    pub const SHORT_LANDING_: usize = 15;
    pub const PARALLEL_SIDEWALK: usize = 23;
    pub const SIDESTEP_R: usize = 24;
    pub const SIDESTEP_L: usize = 25;
    /// Climb up from a hang (`av1.actionVar1` > 0).
    pub const HANG_CLIMB_UP: usize = 38;
    /// Mid-air ledge grab.
    pub const HANG_GRAB: usize = 39;
    /// Hanging loop after a mid-air grab.
    pub const HANG_WAIT: usize = 40;
    /// Climb up after a mid-air grab (`av1.actionVar1` < 0).
    pub const HANG_GRAB_CLIMB_UP: usize = 41;
}

/// The action function in `this->func_674`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `Player_Action_Idle`: standing (idle, landing, end of roll).
    StandingStill,
    /// `Player_Action_80842180`: walking and running.
    Run,
    /// `Player_Action_TurnInPlace`: turning in place.
    Turn,
    /// `Player_Action_Roll`: rolling.
    Roll,
    /// `Player_Action_SlideOnSlope`: sliding down a slope too steep to stand on (`FLOOR_EFFECT_1`).
    SlideOnSlope,
    /// `Player_Action_8084411C`: in the air (jumping or falling).
    Midair,
    /// `Player_Action_80844AF4`: a jump slash, in the air and landing.
    JumpSlash,
    /// `Player_Action_BlueWarpArrive`: arriving by blue warp, falling from 800 up.
    BlueWarpArrive,
    /// `Player_Action_TimeTravelEnd`: arriving by time travel, on the Master Sword's pedestal.
    TimeTravelEnd,
    /// `Player_Action_8084CC98`: riding a horse (`rideActor`).
    Ride,
    /// `Player_Action_HookshotFly`: pulled through the air to the hookshot's hook.
    HookshotFly,
    /// `Player_Action_8084D3E4`: getting off the horse.
    Dismount,
    /// `Player_Action_8084E3C4`: the ocarina out and played.
    Ocarina,
    /// `Player_Action_StartWarpSongArrive`: the warp song's arrival's first frame.
    StartWarpSongArrive,
    /// `Player_Action_WaitForCutscene`: invisible after a warp song, until the warp-in's script.
    WaitForCutscene,
    /// `Player_Action_ExitGrotto`: launched up out of a grotto's hole.
    ExitGrotto,
    /// `Player_Action_8084BBE4`: hanging from a ledge.
    Hang,
    /// `Player_Action_8084BDFC`: climbing up from a hang.
    ClimbUp,
    /// `Player_Action_80845668`: stepping or jumping up onto a ledge from the ground.
    ClimbLedge,
    /// `Player_Action_80840450`: standing locked on to a target.
    TargetIdle,
    /// `Player_Action_808407CC`: standing in parallel mode (Z with nothing to target).
    ParallelIdle,
    /// `Player_Action_8084227C`: running forward while targeting.
    TargetRun,
    /// `Player_Action_8084193C`: sidestepping around a target.
    Sidestep,
    /// `Player_Action_808423EC`: stepping back from a locked target.
    TargetBackwalk,
    /// `Player_Action_8084251C`: braking after the step back.
    TargetBackBrake,
    /// `Player_Action_80840DE4`: walking sideways in parallel mode.
    ParallelWalk,
    /// `Player_Action_808414F8`: walking/running backwards in parallel mode.
    ParallelBackwalk,
    /// `Player_Action_8084170C`: braking out of a parallel back run.
    ParallelBackBrake,
    /// `Player_Action_808417FC`: end of that brake.
    ParallelBackBrakeEnd,
    /// `Player_Action_808502D0`: a melee attack (sword slash).
    Attack,
    /// `Player_Action_8084D610`: treading water.
    Swim,
    /// `Player_Action_8084D84C`: swimming forward.
    SwimMove,
    /// `Player_Action_8084DAB4`: swimming while targeting.
    SwimTarget,
    /// `Player_Action_8084DC48`: diving.
    Dive,
    /// `Player_Action_80844A44`: run off a diving board (`FLOOR_PROPERTY_11`) over deep water: the
    /// dive's jump, falling (`link_normal_run_jump_water_fall_wait`); into the water it dives.
    DiveJump,
    /// `Player_Action_8084E1EC`: surfacing after a dive.
    Surface,
    /// `Player_Action_8084D7C4`: swimming in from an entrance in deep water.
    SwimIn,
    /// `Player_Action_SwingBottle`: the empty bottle swung (B), catching what's offered.
    SwingBottle,
    /// `Player_Action_80850C68`: the fishing rod cast, held and reeled.
    Fishing,
    /// `Player_Action_80850E84`: a caught fish held up at the end of the line.
    FishCaught,
    /// `Player_Action_8084EAC0`: drinking a potion, milk or a Poe.
    Drink,
    /// `Player_Action_8084EED8`: a bottled fairy let out.
    FairyRelease,
    /// `Player_Action_8084EFC0`: a fish, blue fire or bugs let out of the bottle.
    BottleDrop,
    /// `Player_Action_80845CA4`: walking through an exit, or in from an entrance.
    ExitWalk,
    /// `Player_Action_8084F88C`: falling into a void.
    VoidFall,
    /// `Player_Action_WaitForPutAway`: putting the held item away, then the pending action (`func_A74`).
    ItemPutAway,
    /// `Player_Action_8084BF1C`: on a ladder or a climbable wall.
    Climb,
    /// `Player_Action_8084C5F8`: stepping off a ladder at its top or bottom.
    ClimbEnd,
    /// `Player_Action_80845EF8`: opening a door and walking through it.
    DoorOpen,
    /// `Player_Action_Talk`: talking, until the message box closes.
    Talk,
    /// `Player_Action_8084E6D4`: getting an item: a chest's opening, then the item held up over Link's
    /// head with its text.
    GetItem,
    /// `Player_Action_8084C760`: in a crawlspace, crawling.
    Crawl,
    /// `Player_Action_8084C81C`: climbing out of a crawlspace.
    CrawlExit,
    /// `Player_Action_8084370C`: staggering from a hit.
    Damaged,
    /// `Player_Action_8084377C`: knocked down, in the air until the landing.
    KnockedDown,
    /// `Player_Action_80843954`: lying on the ground after a knockdown.
    Down,
    /// `Player_Action_80843A38`: getting up.
    GetUp,
    /// `Player_Action_CsAction`: in a cutscene mode (`csMode`).
    Cutscene,
    /// `Player_Action_8084FB10`: frozen in ice (`PLAYER_HIT_RESPONSE_FROZEN`), then the thaw.
    Frozen,
    /// `Player_Action_8084FBF4`: electrified (`PLAYER_HIT_RESPONSE_ELECTRIFIED`).
    Electrified,
    /// `Player_Action_8084F308`: held by a ReDead (`play->grabPlayer`), struggling free.
    Grabbed,
    /// `Player_Action_8084E30C`: hit while swimming.
    SwimDamaged,
    /// `Player_Action_808507F4`: casting a spell.
    CastSpell,
    /// `Player_Action_8085063C`: Farore's Wind's question, to go back or let the point go.
    FaroresWindAsk,
    /// `Player_Action_FaroresWindArrive`: arriving at Farore's Wind's point.
    FaroresWindArrive,
    /// `Player_Action_TryOpeningDoor`: starting at a door, opening it.
    TryOpeningDoor,
    /// `Player_Action_80843CEC`: dying (or revived) on the ground.
    Dying,
    /// `Player_Action_8084E368`: dying (or revived) while swimming.
    DyingInWater,
    /// `Player_Action_80843188`: guarding with the shield (R), the shield aimed with the stick.
    Guard,
    /// `Player_Action_808435C4`: pushed back by a hit on the shield.
    GuardHit,
    /// `Player_Action_808505DC`: the sword's rebound off something hard (`func_80842D20`).
    Rebound,
    /// `Player_Action_8084B78C`: holding on to a wall to push or pull (A at a `WALL_FLAG_6` wall).
    PushWait,
    /// `Player_Action_8084B898`: pushing.
    Push,
    /// `Player_Action_8084B9E4`: pulling.
    Pull,
    /// `Player_Action_8084B1D8`: first person: C-Up's look (`unk_6AD` 1) or aiming an item
    /// (`unk_6AD` 2).
    FirstPerson,
    /// `Player_Action_8084FA54`: the shooting gallery's game.
    ShootingGallery,
    /// `Player_Action_8084E604`: throwing a Deku nut.
    ThrowNut,
    /// `Player_Action_ExchangeItem`: an item shown (a trade item, a bottle's contents), its text.
    ExchangeItem,
    /// `Player_Action_8084279C`: the Magic Bean held over its soil, then Player's items again.
    BeanCheckWait,
    /// `Player_Action_80846050`: lifting what `interactRangeActor` is (`PLAYER_ANIMGROUP_carryB`),
    /// taking it on frame 4.
    Lift,
    /// `Player_Action_80846120`: lifting and throwing a `Bg_Heavy_Block` (the gold gauntlets).
    HeavyLift,
    /// `Player_Action_80846260`: lifting a silver rock (`En_Ishi` type 1, the silver gauntlets).
    SilverLift,
    /// `Player_Action_80846358`: throwing the silver rock.
    SilverThrow,
    /// `Player_Action_80846408`: tugging at a bush or a Bomb Flower too heavy to pull up.
    NoCarry,
    /// `Player_Action_808464B0`: putting down what Player carries.
    PutDown,
    /// `Player_Action_80846578`: throwing what Player carries.
    Throw,
    // ---- The charged spin attack (GAME-09 m6, spin attack) ----
    /// `Player_Action_80844E68`: charging the spin attack (B held after a slash), standing.
    ChargeSpin,
    /// `Player_Action_80845000`: walking forward or back while charging.
    ChargeSpinWalk,
    /// `Player_Action_80845308`: walking sideways while charging.
    ChargeSpinSideWalk,
    // ---- end of the charged spin attack ----
}

/// `D_80854870`: the push's slips (`ANIMSFX_DATA(ANIMSFX_TYPE_FLOOR, 3)`, `-(.., 21)`).
const D_80854870: [(u16, i16); 2] = [(NA_SE_PL_SLIP, 0x1000 | 3), (NA_SE_PL_SLIP, -(0x1000 | 21))];
/// `D_80854878`: the pull's (frames 4 and 24).
const D_80854878: [(u16, i16); 2] = [(NA_SE_PL_SLIP, 0x1000 | 4), (NA_SE_PL_SLIP, -(0x1000 | 24))];
/// `D_80854880`: where the pull looks for the floor behind Link: 26 up, 40 back.
const D_80854880: Vec3 = Vec3::new(0.0, 26.0, -40.0);
/// `D_80854A40`: where the hammer's blow looks for the floor ahead of Link: 40 up, 45 on.
const D_80854A40: Vec3 = Vec3::new(0.0, 40.0, 45.0);
/// `D_80854528`: each exchange item's get-item (`GI_*`, `item.h`), by `EXCH_ITEM_*` less one.
const D_80854528: [i16; 29] = [
    0x0B, // GI_ZELDAS_LETTER
    0x47, // GI_WEIRD_EGG
    0x19, // GI_CHICKEN
    0x16, // GI_MAGIC_BEAN
    0x1D, // GI_POCKET_EGG
    0x1E, // GI_POCKET_CUCCO
    0x0E, // GI_COJIRO
    0x1F, // GI_ODD_MUSHROOM
    0x20, // GI_ODD_POTION
    0x21, // GI_POACHERS_SAW
    0x22, // GI_BROKEN_GORONS_SWORD
    0x23, // GI_PRESCRIPTION
    0x24, // GI_EYEBALL_FROG
    0x25, // GI_EYE_DROPS
    0x26, // GI_CLAIM_CHECK
    0x17, // GI_MASK_SKULL
    0x18, // GI_MASK_SPOOKY
    0x1A, // GI_MASK_KEATON
    0x1B, // GI_MASK_BUNNY_HOOD
    0x1C, // GI_MASK_TRUTH
    0x51, // GI_MASK_GORON
    0x52, // GI_MASK_ZORA
    0x53, // GI_MASK_GERUDO
    0x15, 0x15, 0x15, 0x15, 0x15, 0x15, // GI_BOTTLE_RUTOS_LETTER (the bottles)
];
/// `EXCH_ITEM_*` (`item.h`).
const EXCH_ITEM_MAGIC_BEAN: u8 = 0x04;
const EXCH_ITEM_BOTTLE_BLUE_FIRE: u8 = 0x19;
const EXCH_ITEM_BOTTLE_POE: u8 = 0x1B;
const EXCH_ITEM_BOTTLE_RUTOS_LETTER: u8 = 0x1D;
/// `NA_SE_PL_PUT_OUT_ITEM` (`playerbank_table.h`: 0x0877).
const NA_SE_PL_PUT_OUT_ITEM: u16 = 0x0877;
/// `SPEED_MODE_LINEAR` (`Player_GetMovementSpeedAndYaw`'s `speedMode`).
const SPEED_MODE_LINEAR: f32 = 0.0;
/// `SPEED_MODE_CURVED`.
const SPEED_MODE_CURVED: f32 = 0.018;
/// `ACTOR_*` (`actor_table.h`) that Player's lift tells apart, and the explosives he spawns.
const ACTOR_EN_BOM: i16 = 0x0010;
const ACTOR_EN_NIW: i16 = 0x0019;
const ACTOR_EN_BOMBF: i16 = 0x004C;
const ACTOR_BG_TOKI_SWD: i16 = 0x006C;
const ACTOR_EN_RU1: i16 = 0x00A1;
/// `NA_SE_VO_RT_FALL` (`sfx/voicebank.h`: 0x6862): Ruto's cry, held, as Link falls.
const NA_SE_VO_RT_FALL: u16 = 0x6862;
use crate::en_bom_chu::ACTOR_EN_BOM_CHU;
const ACTOR_EN_KUSA: i16 = 0x0125;
const ACTOR_EN_ISHI: i16 = 0x014E;
/// `NA_SE_PL_THROW` (`playerbank_table.h`: 0x83A).
const NA_SE_PL_THROW: u16 = 0x083A;
/// The buttons that throw or put down what Player carries (`Player_ActionHandler_9`, the
/// cucco's throw in the air): A, B, C-Left, C-Down, C-Right.
const CARRY_RELEASE_BUTTONS: u16 = BTN_A | eng_input::pad::BTN_B | eng_input::pad::BTN_CLEFT | eng_input::pad::BTN_CDOWN | eng_input::pad::BTN_CRIGHT;
/// The floor, wall, ceiling and water flags a lifted actor loses (`Player_Action_80846050`).
const LIFT_BGCHECK_CLEAR: u16 = BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH | BGCHECKFLAG_GROUND_LEAVE | BGCHECKFLAG_WALL | BGCHECKFLAG_CEILING | BGCHECKFLAG_WATER | BGCHECKFLAG_WATER_TOUCH | BGCHECKFLAG_GROUND_STRICT;

/// `func_A74`: what `Player_Action_WaitForPutAway` runs once the item is away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A74 {
    /// `func_8083A3B0`: start climbing.
    ClimbStart,
    /// `Player_SetupTalk`: start talking.
    Talk,
    /// `func_8083A434`: the get-item action.
    GetItem,
    /// `func_8083A40C`: the crawl.
    Crawl,
    /// `func_8083A388`: holding on to the wall to push or pull (`Player_Action_8084B78C`).
    PushWait,
    /// `func_8083A0F4`: lifting `interactRangeActor`.
    Lift,
    /// `func_8083A360`: riding (`Player_ActionHandler_3`'s mount).
    Ride,
}

/// Player's upper-body action (`this->upperActionFunc`), run from `Player_UpdateUpperBody`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpperAction {
    /// `func_8083485C`: nothing in hand (only the shield check).
    Default,
    /// `Player_UpperAction_Sword`: a sword in hand (shield check, pending item change).
    Sword,
    /// `Player_UpperAction_ChangeHeldItem`: an item change playing on `skelAnime2`.
    Change,
    /// `func_80834B5C`: the shield held up while Z-targeting, until R is let go.
    ShieldUp,
    /// `func_80834BD4`: the shield's recoil from a blocked hit, back to up.
    ShieldHit,
    /// `func_80834C74`: the shield coming down.
    ShieldDown,
    /// `func_8083501C`: the bow, the slingshot or the hookshot in hand, lowered.
    Bow,
    /// `func_808351D4`: raised, the string drawn back.
    BowDrawn,
    /// `func_808353D8`: just shot, the next shot or lowering.
    BowShot,
    /// `func_80835588`: lowering (`link_bow_bow_shoot_end`).
    BowLower,
    /// `Player_UpperAction_CarryActor`: carrying an actor overhead (`link_normal_carryB_wait`).
    Carry,
    /// `func_80835800` (`sItemActionUpdateFuncs` for the boomerang): in hand; the shield, the
    /// catch's wait while thrown, or raised.
    Boomerang,
    /// `func_80835884`: raising it (`link_boom_throw_wait2waitR`).
    BoomerangRaise,
    /// `func_808358F0`: raised (`link_boom_throw_waitR`), thrown when the button is let go.
    BoomerangAim,
    /// `func_808359FC`: the throw (`link_boom_throwR` / `L`), the boomerang spawned on frame 6.
    BoomerangThrow,
    /// `func_80835B60`: thrown, waiting for it.
    BoomerangThrown,
    /// `func_80835C08`: caught (`link_boom_catch`).
    BoomerangCatch,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::StandingStill => "Player_Action_Idle",
            Action::Run => "Player_Action_80842180",
            Action::Turn => "Player_Action_TurnInPlace",
            Action::Roll => "Player_Action_Roll",
            Action::SlideOnSlope => "Player_Action_SlideOnSlope",
            Action::Midair => "Player_Action_8084411C",
            Action::JumpSlash => "Player_Action_80844AF4",
            Action::BlueWarpArrive => "Player_Action_BlueWarpArrive",
            Action::TimeTravelEnd => "Player_Action_TimeTravelEnd",
            Action::Ride => "Player_Action_8084CC98",
            Action::HookshotFly => "Player_Action_HookshotFly",
            Action::Dismount => "Player_Action_8084D3E4",
            Action::Ocarina => "Player_Action_8084E3C4",
            Action::CastSpell => "Player_Action_808507F4",
            Action::FaroresWindAsk => "Player_Action_8085063C",
            Action::FaroresWindArrive => "Player_Action_FaroresWindArrive",
            Action::TryOpeningDoor => "Player_Action_TryOpeningDoor",
            Action::StartWarpSongArrive => "Player_Action_StartWarpSongArrive",
            Action::WaitForCutscene => "Player_Action_WaitForCutscene",
            Action::ExitGrotto => "Player_Action_ExitGrotto",
            Action::Hang => "Player_Action_8084BBE4",
            Action::ClimbUp => "Player_Action_8084BDFC",
            Action::ClimbLedge => "Player_Action_80845668",
            Action::TargetIdle => "Player_Action_80840450",
            Action::ParallelIdle => "Player_Action_808407CC",
            Action::TargetRun => "Player_Action_8084227C",
            Action::Sidestep => "Player_Action_8084193C",
            Action::TargetBackwalk => "Player_Action_808423EC",
            Action::TargetBackBrake => "Player_Action_8084251C",
            Action::ParallelWalk => "Player_Action_80840DE4",
            Action::ParallelBackwalk => "Player_Action_808414F8",
            Action::ParallelBackBrake => "Player_Action_8084170C",
            Action::ParallelBackBrakeEnd => "Player_Action_808417FC",
            Action::Attack => "Player_Action_808502D0",
            Action::Swim => "Player_Action_8084D610",
            Action::SwimMove => "Player_Action_8084D84C",
            Action::SwimTarget => "Player_Action_8084DAB4",
            Action::Dive => "Player_Action_8084DC48",
            Action::DiveJump => "Player_Action_80844A44",
            Action::Surface => "Player_Action_8084E1EC",
            Action::SwimIn => "Player_Action_8084D7C4",
            Action::SwingBottle => "Player_Action_SwingBottle",
            Action::Fishing => "Player_Action_80850C68",
            Action::FishCaught => "Player_Action_80850E84",
            Action::Drink => "Player_Action_8084EAC0",
            Action::FairyRelease => "Player_Action_8084EED8",
            Action::BottleDrop => "Player_Action_8084EFC0",
            Action::ExitWalk => "Player_Action_80845CA4",
            Action::VoidFall => "Player_Action_8084F88C",
            Action::ItemPutAway => "Player_Action_WaitForPutAway",
            Action::Climb => "Player_Action_8084BF1C",
            Action::ClimbEnd => "Player_Action_8084C5F8",
            Action::DoorOpen => "Player_Action_80845EF8",
            Action::Talk => "Player_Action_Talk",
            Action::GetItem => "Player_Action_8084E6D4",
            Action::Crawl => "Player_Action_8084C760",
            Action::CrawlExit => "Player_Action_8084C81C",
            Action::Damaged => "Player_Action_8084370C",
            Action::KnockedDown => "Player_Action_8084377C",
            Action::Down => "Player_Action_80843954",
            Action::GetUp => "Player_Action_80843A38",
            Action::Cutscene => "Player_Action_CsAction",
            Action::Frozen => "Player_Action_8084FB10",
            Action::Grabbed => "Player_Action_8084F308",
            Action::Electrified => "Player_Action_8084FBF4",
            Action::SwimDamaged => "Player_Action_8084E30C",
            Action::Dying => "Player_Action_80843CEC",
            Action::DyingInWater => "Player_Action_8084E368",
            Action::Guard => "Player_Action_80843188",
            Action::GuardHit => "Player_Action_808435C4",
            Action::Rebound => "Player_Action_808505DC",
            Action::PushWait => "Player_Action_8084B78C",
            Action::Push => "Player_Action_8084B898",
            Action::Pull => "Player_Action_8084B9E4",
            Action::FirstPerson => "Player_Action_8084B1D8",
            Action::ShootingGallery => "Player_Action_8084FA54",
            Action::ThrowNut => "Player_Action_8084E604",
            Action::ExchangeItem => "Player_Action_ExchangeItem",
            Action::BeanCheckWait => "Player_Action_8084279C",
            Action::Lift => "Player_Action_80846050",
            Action::HeavyLift => "Player_Action_80846120",
            Action::SilverLift => "Player_Action_80846260",
            Action::SilverThrow => "Player_Action_80846358",
            Action::NoCarry => "Player_Action_80846408",
            Action::PutDown => "Player_Action_808464B0",
            Action::Throw => "Player_Action_80846578",
            // The charged spin attack.
            Action::ChargeSpin => "Player_Action_80844E68",
            Action::ChargeSpinWalk => "Player_Action_80845000",
            Action::ChargeSpinSideWalk => "Player_Action_80845308",
        }
    }
}

/// File-scope statics of `z_player.c` that Player's update shares between functions.
#[derive(Debug, Clone, Default)]
pub struct PlayerStatics {
    /// `sControlStickMagnitude`: stick magnitude 0..60 (`Lib_GetControlStickData`).
    pub stick_mag: f32,
    /// `sControlStickAngle`: stick angle relative to up.
    pub stick_angle: i16,
    /// `sControlStickWorldYaw`: stick direction in world space (camera input yaw + stick angle).
    pub stick_world_yaw: i16,
    /// `sUpperBodyIsBusy`: upper-body item action result (always 0 without items).
    pub item_action: i32,
    /// `sFloorType`: floor type under Player.
    pub floor_type: u32,
    /// `sWaterSpeedFactor`: animation/speed scale, 0.5 underwater and 1 otherwise.
    pub speed_scale: f32,
    /// `sTouchedWallFlags`: wall flags of the touched wall.
    pub wall_flags: u32,
    /// `sYDistToFloor`: height above the floor.
    pub floor_dist: f32,
    /// `sPrevFloorProperty`: floor property.
    pub floor_property: u32,
    /// `sShapeYawToTouchedWall`: |facing - wall normal|.
    pub wall_facing_diff: i32,
    /// `sWorldYawToTouchedWall`: |movement yaw - wall normal|.
    pub wall_move_diff: i32,
    /// `sFloorShapePitch`: floor slope along the facing direction.
    pub facing_slope: i16,
    /// `sUseHeldItem` / `sHeldItemButtonIsHeldDown`: B pressed / held with the weapon already in hand this frame.
    pub use_held_item: bool,
    pub held_item_button_is_held_down: bool,
    /// `D_80858AA0`: the animation's `moveFlags` when a cutscene mode starts.
    pub d_80858aa0: i32,
    /// `sConveyorSpeed` (`CONVEYOR_SPEED_*`, 0 disabled), `sConveyorYaw` and `sIsFloorConveyor`:
    /// the floor's current or conveyor, from `Player_ProcessSceneCollision`.
    pub conveyor_speed: u32,
    pub conveyor_yaw: i16,
    pub is_floor_conveyor: bool,
    /// The main camera's mode after Player's own `Camera_RequestMode` calls this update (they're
    /// made on the camera after it, `PlayRequest::CamRequestMode`); `None` before any.
    pub cam_mode: Option<i16>,
}

/// Per-frame environment the update needs.
pub struct Env<'a> {
    pub data: &'a GameData,
    pub col: &'a CollisionContext,
    /// `Camera_GetInputDirYaw(GET_ACTIVE_CAM(play))`.
    pub cam_input_yaw: i16,
    /// `play->gameplayFrames` (face alternation).
    pub gameplay_frames: u32,
    /// The other actors (Player is taken out of the actor context while it updates), and last
    /// frame's target context.
    pub actors: &'a ActorContext,
    pub target: TargetView,
    /// What Player writes to the play state and the save (exits, voids, respawn points).
    pub io: &'a RefCell<PlayIo>,
    /// `play->exitList`, and `gEntranceTable`.
    pub exits: &'a [u16],
    pub entrances: &'a [EntranceInfo],
    /// `transiActorCtx.list`, and `roomCtx.prevRoom.num`.
    pub transi_actors: &'a [oot_game::scene::TransitionActorEntry],
    pub prev_room: i8,
    /// `Play_GetCamera(play, CAM_ID_MAIN)->stateFlags`, as the last camera update left it.
    pub cam_state_flags: i16,
    /// `Message_GetState(&play->msgCtx)`, as the last `Message_Update` left it.
    pub msg_state: u8,
    /// `play->roomCtx.curRoom.behaviorType1`.
    pub room_behavior_type1: u8,
    /// Player's own handle (`&this->actor`; Player is out of `actors` while it updates).
    pub me: Option<ActorHandle>,
    /// `GET_PLAYER(play)` (Dark Link's lock-on; for Player himself, `me`).
    pub link: Option<ActorHandle>,
    /// `Camera_GetCamDirYaw(GET_ACTIVE_CAM(play))`, as the last camera update left it.
    pub cam_dir_yaw: i16,
    /// `sGetItemTable` (`table/items`; empty without the pack).
    pub items: &'a oot_game::item::ItemTables,
    /// The game's audio tables (`sSurfaceMaterialToSfxOffset` for the floor's footsteps).
    pub audio: &'a oot_game::audio::AudioGameTables,
    /// `play->csCtx`'s `state`, `frames` and `linkAction`, and `play->sceneId`.
    pub cs_state: u8,
    pub cs_frames: u16,
    pub cs_link_action: Option<CsCmdActorCue>,
    /// `gSaveContext.zTargetSetting` (the file select's options): not 0, "Hold".
    pub hold_targeting: bool,
    /// `gSaveContext.minigameState` 1: `interfaceCtx.hbaAmmo`.
    pub hba_ammo: Option<u16>,
    /// `play->shootingGalleryStatus`, `play->bombchuBowlingStatus`.
    pub shooting_gallery_status: i8,
    pub bombchu_bowling_status: i8,
    pub scene_id: u16,
    /// `play->spawn`: the spawn the scene was entered at (the return entrances).
    pub cur_spawn: usize,
    /// `play->gameOverCtx.state`, and `play->roomCtx.curRoom.environmentType` (`behaviorType2`).
    pub game_over_state: u16,
    pub room_behavior_type2: u8,
    /// `play->activeCamId`.
    pub active_cam_id: i16,
    /// The main camera as this update began: its setting's modes (`sCameraSettings[setting]`'s
    /// `validModes`, `unk_00`) and its mode, for `Camera_CheckValidMode` and `Camera_RequestMode`.
    pub main_cam_valid_modes: u32,
    pub main_cam_mode: i16,
    /// `R_SCENE_CAM_TYPE`.
    pub scene_cam_type: u8,
    /// `play->actorCtx.titleCtx.delayTimer == 0 && titleCtx.alpha == 0`: no place name showing.
    pub title_card_clear: bool,
    /// `play->msgCtx.choiceIndex`.
    pub choice_index: u8,
    /// `play->msgCtx.ocarinaMode`, `lastPlayedSong`.
    pub ocarina_mode: u16,
    pub last_played_song: u16,
}

impl<'a> Env<'a> {
    /// The environment from the play state, `io` taken out of it (`play.take_io()`), and its
    /// assets and audio tables (cloned out so `play` stays shared).
    pub fn of(play: &'a PlayState, io: &'a RefCell<PlayIo>, assets: &'a Option<std::sync::Arc<oot_game::play_scene::GameAssets>>, audio_tables: &'a std::sync::Arc<oot_game::audio::AudioGameTables>) -> Self {
        Env {
            data: &play.data,
            col: &play.col,
            cam_input_yaw: play.input_dir_yaw(),
            gameplay_frames: play.gameplay_frames,
            actors: &play.actors,
            target: play.target_ctx.view(),
            io: &io,
            exits: play.exit_list(),
            entrances: assets.as_ref().map(|a| a.scenes.entrances.as_slice()).unwrap_or(&[]),
            transi_actors: &play.transi_actors,
            prev_room: play.room_ctx.prev.num,
            cam_state_flags: play.game_camera.state_flags,
            msg_state: play.message_state(),
            room_behavior_type1: play.room_ctx.cur.behavior_type1,
            me: play.player,
            link: play.player,
            cam_dir_yaw: play.cam_dir_yaw(),
            items: assets.as_ref().map(|a| &a.items).unwrap_or(&NO_ITEMS),
            audio: &audio_tables,
            cs_state: play.cs_ctx.state,
            cs_frames: play.cs_ctx.frames,
            cs_link_action: play.cs_ctx.link_action,
            // (The save is in `io` while Player updates.)
            hold_targeting: io.borrow().save.z_target_setting != 0,
            hba_ammo: (io.borrow().save.minigame_state == 1).then_some(play.interface_ctx.hba_ammo),
            shooting_gallery_status: play.shooting_gallery_status,
            bombchu_bowling_status: play.bombchu_bowling_status,
            scene_id: play.scene_id,
            cur_spawn: play.cur_spawn,
            game_over_state: play.game_over_ctx.state,
            room_behavior_type2: play.room_ctx.cur.behavior_type2,
            active_cam_id: play.active_cam_id,
            main_cam_valid_modes: play.data.camera.setting_flags(play.game_camera.setting),
            main_cam_mode: play.game_camera.mode,
            scene_cam_type: play.scene_cam_type,
            title_card_clear: play.title_ctx.delay_timer == 0 && play.title_ctx.alpha == 0,
            choice_index: play.msg_ctx.choice_index,
            ocarina_mode: play.msg_ctx.ocarina_mode,
            last_played_song: play.msg_ctx.last_played_song,
        }
    }
}

impl Env<'_> {
    /// An actor by handle (what `focusActor` holds).
    pub fn target(&self, h: ActorHandle) -> Option<&Actor> {
        self.actors.actor(h)
    }
}

/// `canTalkToLockOnWithCUp` (`Player_ActionHandler_Talk`, `Player_ActionHandler_0`): C-Up asks Navi
/// about this target.
fn can_talk_with_c_up(a: &Actor) -> bool {
    const FLAGS: u32 = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_TALK_WITH_C_UP;
    a.flags & FLAGS == FLAGS || a.navi_enemy_id != oot_game::actor::NAVI_ENEMY_NONE
}

#[derive(Debug, Clone)]
pub struct Player {
    pub actor: Actor,
    pub skel: SkelAnime,
    pub action: Action,
    pub regs: Regs,
    pub age: AgeProperties,
    pub adult: bool,
    /// `modelAnimType` (0: nothing in hand).
    pub model_anim_type: usize,
    pub state1: u32,
    pub state2: u32,
    pub state3: u32,
    pub linear_velocity: f32,
    pub current_yaw: i16,
    pub target_yaw: i16,
    pub action_var1: i8,
    /// `underwaterTimer`: the frames spent under water (to 300).
    pub underwater_timer: i16,
    /// Multipurpose timer.
    pub action_var2: i16,
    /// Rolling index into the stick history below.
    pub control_stick_data_index: u8,
    /// Stick direction history (8 sectors), -1 when the stick is below 55.
    pub control_stick_spin_angles: [i8; 4],
    /// Stick direction relative to facing (0 forward, 1 left, 2 back, 3 right), -1 below 55.
    pub control_stick_directions: [i8; 4],
    pub prev_control_stick_magnitude: f32,
    pub prev_control_stick_angle: i16,
    /// Walk start blend (0 → 1).
    pub unk_864: f32,
    /// Walk/run cycle phase in walk-animation frames (0..29).
    pub unk_868: f32,
    pub unk_870: f32,
    /// `unk_86C`: the guard's lock-on weight (1 locked on to an enemy as the guard starts).
    pub unk_86c: f32,
    /// `rightHandType == PLAYER_MODELTYPE_RH_SHIELD` through `Player_SetModelsForHoldingShield`:
    /// the shield in the right hand (the sheath without it), until the models are set again.
    pub holding_shield: bool,
    pub unk_874: f32,
    /// Current run speed limit (`R_RUN_SPEED_LIMIT`, reduced when running into walls).
    pub unk_880: f32,
    /// Floor slope along `currentYaw` and across it.
    pub floor_pitch: i16,
    pub floor_pitch_alt: i16,
    /// Walk climb/descend blend.
    pub unk_89C: i16,
    pub unk_6C2: i16,
    pub unk_6C4: f32,
    /// `unk_854`: how far the waist has moved in shallow water since the last ripple.
    pub unk_854: f32,
    /// `unk_A88`: the waist (`bodyPartsPos[PLAYER_BODYPART_WAIST]`) at the end of the last update.
    pub unk_a88: Vec3,
    /// Which of the look/lean rotations were driven this frame (`func_80847298` decays the rest).
    pub unk_6AE_rot_flags: u16,
    pub idle_type: i8,
    pub unk_6AD: u8,
    /// `unk_6A8`: the actor the ocarina is played to (`En_Okarina_Tag`'s spots, `En_Ma1`), kept
    /// while `PLAYER_STATE2_25`.
    pub unk_6a8: Option<ActorHandle>,
    /// `closestSecretDistSq`: how near the nearest secret is this frame (`Actor_SetClosestSecretDistance`).
    pub closest_secret_dist_sq: f32,
    /// `unk_6A0`: the Stone of Agony's, up to its next rumble.
    pub unk_6a0: f32,
    /// Head: z (headLimbRot.x), y (headLimbRot.y), x (headLimbRot.z). Upper body: x (upperLimbRot.x), y (upperLimbRot.y), z (upperLimbRot.z).
    pub upper_limb_yaw_secondary: i16,
    pub head_limb_rot_x: i16,
    pub head_limb_rot_y: i16,
    pub head_limb_rot_z: i16,
    pub upper_limb_rot_x: i16,
    pub upper_limb_rot_y: i16,
    pub upper_limb_rot_z: i16,
    pub unk_87C: i16,
    pub turn_rate: i16,
    pub unk_890: u8,
    pub floor_property: u32,
    pub floor_type_timer: u8,
    pub prev_floor_type: u32,
    pub fall_start_height: i16,
    pub fall_distance: i16,
    pub wall_height: f32,
    pub wall_distance: f32,
    pub ledge_climb_type: u8,
    pub ledge_climb_delay_timer: u8,
    pub hover_boots_timer: u8,
    pub pushed_speed: f32,
    pub pushed_yaw: i16,
    pub melee_weapon_state: i8,
    /// `focusActor`: the targeted actor.
    pub focus_actor: Option<ActorHandle>,
    /// `autoLockOnActor`: an actor that locked Link on to itself this frame
    /// (`Player_SetAutoLockOnActor`: a ReDead's scream), kept while it's set and cleared at the
    /// end of every update.
    pub auto_lock_on_actor: Option<ActorHandle>,
    /// What `Player_UpdateCamAndSeqModes` asked of the camera this update (applied by
    /// `ActorImpl::update`, which has the play state).
    pub cam_request: Option<(i16, Option<ActorHandle>)>,
    /// `zTargetActiveTimer`: Z-target timer.
    pub z_target_active_timer: i16,
    /// `bodyPartsPos[PLAYER_BODYPART_HEAD]` from the last draw (also `actor.focus.pos`).
    pub head_pos: Vec3,
    /// `skelAnime2`: the upper-body animation (item changes), merged into `skel` by `Player_UpdateUpperBody`.
    pub skel2: SkelAnime,
    /// `func_82C`.
    pub upper: UpperAction,
    /// `heldItemAction`, `itemAction` (`PLAYER_IA_*`), `heldItemId` (the item in hand or being
    /// changed to, `ITEM_*`), `heldItemButton` (the button it was used from: 0 B, 1 to 3 the C
    /// buttons).
    pub held_item_ap: i32,
    pub item_ap: i32,
    pub held_item_id: u8,
    pub held_item_button: i8,
    /// `currentMask` (`PLAYER_MASK_*`): set by `Player_UseItem`'s mask branch.
    pub current_mask: u8,
    /// `sSavedCurrentMask`: the mask before this frame's action, which a talk that starts in it puts
    /// back (the text offered is from the frame before).
    saved_current_mask: u8,
    /// `sBunnyEarKinematics`.
    pub bunny_ears: BunnyEarKinematics,
    /// `modelGroup`, `nextModelGroup` (PLAYER_MODELGROUP_*).
    pub model_group: usize,
    pub next_model_group: usize,
    /// The hands and sheath `Player_SetModels` last set when it was given another group than
    /// `modelGroup` (a cutscene's ocarina in hand, `func_80851D2C`); the next
    /// `Player_SetModelGroup` puts `modelGroup`'s back.
    pub models_group: Option<usize>,
    /// `rightHandType == PLAYER_MODELTYPE_RH_FF` (a cutscene's: the shield collider off, the right
    /// hand's matrix kept), set by `func_808526EC`, cleared with the models.
    pub right_hand_ff: bool,
    /// `leftHandDLists` set over the model group's by a cutscene (`func_80851A50`: the
    /// pedestal), until `Player_SetModels` puts the group's back.
    pub left_hand_dlists: Option<LeftHandDLists>,
    /// `currentShield` (`PLAYER_SHIELD_*`: 0 none, 1 Deku, 2 Hylian, 3 Mirror), `currentTunic`,
    /// `currentBoots`, `currentSwordItemId` (`B_BTN_ITEM`): from the save's equipment
    /// (`Player_SetEquipmentData`).
    pub current_shield: u8,
    pub current_tunic: u8,
    pub current_boots: u8,
    /// `prevBoots`: `currentBoots` as the last update left it.
    pub prev_boots: u8,
    /// `floorSfxOffset`: the floor's footstep sound (`SurfaceType_GetSfxOffset`, an offset from
    /// `NA_SE_PL_WALK_GROUND`), and `prevFloorSfxOffset`, the last frame's.
    pub floor_sfx_offset: u16,
    pub prev_floor_sfx_offset: u16,
    pub current_sword_item_id: u8,
    /// `getItemId`: what `interactRangeActor` offers this frame (`Actor_OfferGetItem`): positive to
    /// take at once, negative a chest's (opened on A), `GI_NONE` something to pick up. While
    /// getting an item, what's being got.
    pub get_item_id: i16,
    /// `interactRangeActor`, `getItemDirection`: the actor offering, and how squarely (reset to
    /// 0x6000 each update).
    pub interact_range_actor: Option<ActorHandle>,
    pub get_item_direction: i16,
    /// `unk_862`: the draw id plus one of the item held up (0: none; `Player_DrawGetItem`).
    pub unk_862: i16,
    /// `unk_860`: the burning Deku Stick's timer (210 lit at a torch, `Obj_Syokudai`), among
    /// other things (the bow's -1, the slingshot's -2, the hookshot's -3, the fishing rod's);
    /// `Player_InitItemAction` zeroes it. `En_St`, `Obj_Syokudai` and `Bg_Ydan_Sp` read it.
    pub unk_860: i16,
    /// `unk_85C`: the Deku Stick's length (1 whole, 0.5 broken, shrinking to 0 as it burns out;
    /// `Player_InitDekuStickIA`), and `unk_858` (the bow string's and the fishing rod's).
    pub unk_85c: f32,
    pub unk_858: f32,
    /// `unk_834`: the bow's and slingshot's timer, zeroed when the item change ends.
    pub unk_834: i16,
    /// The save's `AMMO()` and the explosives out (`actorLists[ACTORCAT_EXPLOSIVE].length`) as
    /// `Player_UseItem` reads them, refreshed at the start of Player's update (see `ammo`).
    pub ammo_view: [i8; 16],
    /// What `Player_UseItem` reads of the save for a spell, as this frame began.
    pub magic_view: MagicView,
    /// `subCamId`: Din's Fire's camera.
    pub sub_cam_id: i16,
    /// `interfaceCtx.hbaAmmo` in horseback archery (`minigameState` 1), as of this frame's start.
    pub hba_ammo_view: Option<u16>,
    /// `play->shootingGalleryStatus` and `play->bombchuBowlingStatus`, as of this frame's start (the
    /// first with Player's own changes, sent on by `PlayRequest::ShootingGalleryStatus`).
    pub shooting_gallery_status: i8,
    pub bombchu_bowling_status: i8,
    pub explosive_count: usize,
    /// `leftHandPos`: the left hand limb's origin in the last draw.
    pub left_hand_pos: Vec3,
    /// `play->gameplayFrames` at the last update (the held-up item's spin when drawn).
    pub gameplay_frames: u32,
    pub item_change_type: usize,
    pub upper_anim_interp_weight: f32,
    pub unk_844: i8,
    pub unk_845: i8,
    /// `meleeWeaponAnimation` (PLAYER_MWA_*).
    pub melee_weapon_animation: usize,
    /// `cylinder`: the body (OC against everything, AC from enemies). Collider id 0.
    pub cylinder: ColliderCylinder,
    /// `meleeWeaponQuads`: the sword's two AT quads, set from the draw. Collider ids 1 and 2.
    pub melee_weapon_quads: [ColliderQuad; 2],
    /// `shieldQuad`: collider id 3, registered while shielding (`Player_UpdateShieldCollider`).
    pub shield_quad: ColliderQuad,
    /// `shieldMf`: the shield's matrix from the last draw, in the right hand or on the back.
    pub shield_mf: glam::Mat4,
    /// `mf_9E0`: the left hand's (the sword's) matrix from the last draw, while Player holds no
    /// actor (`Player_PostLimbDrawGameplay`, `PLAYER_LIMB_L_HAND`): where `En_M_Thunder`'s
    /// charge and `Eff_Dust`'s sparkles are drawn (the spin attack).
    pub mf_9e0: glam::Mat4,
    /// `meleeWeaponInfo`: the sword's tip and base last frame, for the blur and the two quads.
    pub melee_weapon_info: [WeaponInfo; 3],
    /// `meleeWeaponEffectIndex`: the sword's trail (`Effect_Add(EFFECT_BLURE2, &D_8085470C)` in
    /// `Player_InitCommon`; `TOTAL_EFFECT_COUNT` with none).
    pub melee_weapon_effect_index: usize,
    /// `bodyPartsPos` (`PLAYER_BODYPART_*`), from the last draw. (`actor.shape.feetPos`, the feet
    /// from the last draw, is `actor.shape_feet_pos`: `Actor_SetFeetPos` in
    /// `Player_PostLimbDrawGameplay`.)
    pub body_parts_pos: [Vec3; BODYPART_MAX],
    /// `targetActor`, `targetActorDistance`, `exchangeItemId`: who offered to talk this frame
    /// (`Actor_OfferTalkExchange`). Accepting it (the talk interrupt) comes with the message box.
    pub target_actor: Option<ActorHandle>,
    pub target_actor_distance: f32,
    pub exchange_item_id: u8,
    pub s: PlayerStatics,
    pub input: Input,
    /// `faceChange.face` blink timer; `actor.shape.face`.
    pub blinker: Blinker,
    pub face: usize,
    rng: u32,
    /// Diagnostics: things the port saw but does not implement (ledge grab, climbing...).
    pub notes: Vec<String>,
    /// The last frame's foot IK per leg (left, right), when it ran.
    pub legs: Option<[oot_game::footik::LegResult; 2]>,
    pub frame: u32,
    /// `unk_450`: where an exit or entrance walk heads; `unk_45C`: a door's second target.
    pub unk_450: Vec3,
    pub unk_45C: Vec3,
    pub door_timer: i16,
    /// `doorType` (`PLAYER_DOORTYPE_*`), `doorDirection` (1 in front, -1 behind) and
    /// `doorActor`: the door that offered to open this frame (`EnDoor_Idle`), reset at the end
    /// of every update.
    pub door_type: i8,
    pub door_direction: i8,
    pub door_actor: Option<ActorHandle>,
    /// `unk_447`: the door type of the sliding door being walked through (set, never read).
    pub unk_447: i8,
    /// `cv.slidingDoorBgCamIndex`: the bg camera of the room a sliding door leads into
    /// (`Door_Shutter` hands it to `Camera_ChangeDoorCam` as it opens).
    pub sliding_door_bg_cam_index: i16,
    /// What the update asks of the play state (`PlayRequest`).
    pub play_requests: Vec<PlayRequest>,
    /// `unk_A84`: the height the void check measures falls from.
    pub unk_A84: i16,
    /// `csMode`, `prevCsMode`: the cutscene mode (`Player_SetCsActionWithHaltedActors`) and the one whose start ran.
    pub cs_mode: u8,
    pub prev_cs_mode: u8,
    /// `cueId`: the `linkAction` cue being followed; `csActor`: the actor a mode is about;
    /// `doorBgCamIndex`: 1 when `Player_SetCsActionWithHaltedActors` set the mode (Link is then held).
    pub cue_id: u16,
    pub cs_actor: Option<ActorHandle>,
    pub door_bg_cam_index: i16,
    /// `func_A74`.
    pub func_a74: Option<A74>,
    /// `unk_3C4`: the DynaPoly actor whose wall Link holds on to (`Player_ActionHandler_5`), or
    /// none for the scene's own wall.
    pub unk_3c4: Option<ActorHandle>,
    /// Start mode 0 (`Player_StartMode_Nothing`): `update` is a no-op and `draw` is NULL.
    pub inert: bool,
    /// `actor.draw` NULL (not `Player_Draw`): a warp song's white-out (`Demo_Kankyo`'s warp-out)
    /// and arrival (start mode 5) until its script's first cutscene action (`func_80852280`).
    pub hidden: bool,
    /// `naviTextId`: what Navi says when C-Up talks to her (her update sets it; negative: she
    /// speaks at once), cleared at the end of every update.
    pub navi_text_id: i16,
    /// `naviActor`: Navi (`Player_SpawnFairy`).
    pub navi_actor: Option<ActorHandle>,
    /// `textboxBtnCooldownTimer`: frames after a talk that A, B and C-Up are ignored.
    pub textbox_btn_cooldown_timer: u8,
    /// `putAwayCooldownTimer`: frames before "Put Away" shows on the A button.
    pub put_away_cooldown_timer: u8,
    /// `invincibilityTimer`: no damage while non-zero; positive counts down after a hit (and
    /// is visible), negative counts up (the roll's, when Link's cylinder is also AT).
    pub invincibility_timer: i8,
    /// `damageFlickerAnimCounter`: the hit flash's phase (`Player_Draw` steps it while the
    /// invincibility is visible; `Player_SetIntangibility` resets it).
    pub damage_flicker_anim_counter: u8,
    /// The hit flash's red fog this frame (`Player_Draw`'s `Gfx_SetFog2` far plane), or none.
    pub damage_flash_far: Option<i32>,
    /// `bodyShockTimer`, `unk_892`: the electric shock's sparks (`Player_UpdateBodyShock`).
    pub body_shock_timer: u8,
    pub unk_892: u8,
    /// `bodyIsBurning`, `bodyFlameTimers`: each body part's flame (`Player_UpdateBodyBurn`).
    pub body_is_burning: bool,
    pub body_flame_timers: [u8; BODYPART_MAX],
    /// `knockbackDamage` .. `knockbackYVelocity`: the knockback an actor asked for this frame (`Actor_SetPlayerKnockback`):
    /// the extra damage, the kind (1 a push, 2 a knockdown, 3 a shock), the yaw, the speed and
    /// the upward speed. `knockbackType` is cleared at the end of every update.
    pub knockback_damage: u8,
    pub knockback_type: u8,
    pub knockback_rot: i16,
    pub knockback_speed: f32,
    pub knockback_y_velocity: f32,
    /// `unk_A86` (a void out's damage, one heart: -2 at the respawn, 1 two frames later, taken by
    /// `func_808382DC`), `unk_A87` (frames without damage).
    pub unk_A86: i8,
    pub unk_A87: u8,
    /// `unk_A73`: 4 on a shot (`func_808350A4`) or a boomerang's throw, counted down by
    /// `Player_UpdateCommon`; `EnArrow_Shoot` lets a seed or an arrow fly only while it's set.
    pub unk_A73: u8,
    /// `heldActor`: the seed or arrow in hand (`En_Arrow`, Player's child), the hookshot's hook
    /// (`Arms_Hook`), or what he carries.
    pub held_actor: Option<ActorHandle>,
    /// `unk_3C8`: the hookshot's point in the right hand (`D_80126184` in the hand's space), set
    /// at draw time while it's in hand: where `Arms_Hook`'s chain starts and it comes back to.
    pub unk_3c8: Vec3,
    /// The hookshot's reticle: where the aim's line meets a surface (`Player_DrawHookshotReticle`,
    /// in first person), from the last draw.
    pub hookshot_reticle: Option<Vec3>,
    /// `boomerangActor`: the boomerang thrown (`En_Boom`), the camera's target while it flies.
    pub boomerang_actor: Option<ActorHandle>,
    /// `func_808358F0`'s `AnimTaskQueue_AddCopy` this update: the upper skeleton takes the whole
    /// body's pose at the frame's end (locked on or side-walking with the boomerang raised).
    upper_copies_body: bool,
    /// The handle the next spawn gets, as this update began (`ActorContext::next_handle`): what
    /// Player holds from `Player_InitExplosiveIA` until its spawn runs at the update's end.
    next_spawn_handle: Option<ActorHandle>,
    /// `unk_3BC`: with nothing held, the left hand's rotation (`Player_PostLimbDrawGameplay`);
    /// carrying, the carried actor's yaw from Link's (`.y`, set at the lift) or its pitch from the
    /// hand's (`.x`, `ACTOR_FLAG_CARRY_X_ROT_INFLUENCE`).
    pub unk_3bc: [i16; 3],
    /// `unk_836`: the bow's and slingshot's upper-body state (`func_808351D4`), zeroed with each
    /// upper-body action.
    pub unk_836: i8,
    /// `play->roomCtx.curRoom.type` as this update began (`func_8083C61C` reads it from
    /// `Player_UseItem`, which the item change reaches without the play state).
    pub room_type_view: u8,
    /// `rideActor`: the horse offering itself this frame (`Actor_SetRideActor`, cleared at the
    /// update's end while Link isn't on it) or the one he rides (`actor.parent`).
    pub ride_actor: Option<ActorHandle>,
    /// `mountSide`: the horse's side Link mounts from or gets off on (-1 its left, 1 its right).
    pub mount_side: i32,
    /// `unk_878`: the height left to ease Link up or down by while mounting or getting off
    /// (`func_8084CBF4`).
    pub unk_878: f32,
}

/// `sSkeletonBaseTransl`: the root translation Link's animations are authored around.
const BASE_TRANSL: [i16; 3] = [-57, 3377, 0];
/// `D_8085456C`: head-look floor probe offset.
const HEAD_PROBE: Vec3 = Vec3::new(0.0, 100.0, 40.0);

/// `sCueToCsActionMap`: each `linkAction` cue's cutscene mode (negative: without moving Link to the
/// cue's start). A cue past the table reads as 0 (the C reads past it).
#[rustfmt::skip]
const S_CUE_TO_CS_ACTION_MAP: [i8; 78] = [
    0,  3,  3,  5,   4,   8,   9,   13, 14, 15, 16, 17, 18, -22, 23, 24, 25,  26, 27,  28,  29, 31, 32, 33, 34, -35,
    30, 36, 38, -39, -40, -41, 42,  43, 45, 46, 0,  0,  0,  67,  48, 47, -50, 51, -52, -53, 54, 55, 56, 57, 58, 59,
    60, 61, 62, 63,  64,  -65, -66, 68, 11, 69, 70, 71, 8,  8,   72, 73, 78,  79, 80,  89,  90, 91, 92, 77, 19, 94,
];

pub fn s_cue_to_cs_action_map(action: u16) -> i8 {
    S_CUE_TO_CS_ACTION_MAP.get(action as usize).copied().unwrap_or(0)
}

fn abs16(v: i16) -> i32 {
    (v as i32).abs()
}

/// `func_800355E4` (`z_actor.c`): Link's hit on `collider` is the hammer brought down in front of
/// him (`PLAYER_MWA_HAMMER_FORWARD`): what it hits is flattened.
pub fn func_800355e4(play: &PlayState, collider: &cc::ColliderBase) -> bool {
    let Some(p) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) else { return false };
    collider.ac_flags & cc::AC_TYPE_PLAYER != 0 && p.melee_weapon_state != 0 && p.melee_weapon_animation == play.data.items.mwa("HAMMER_FORWARD")
}

impl Player {
    /// `Player_Init` / `Player_InitCommon` for a plain spawn standing at `pos`.
    pub fn new(data: &GameData, adult: bool, pos: Vec3, yaw: i16) -> Player {
        let age = data.ages[if adult { 0 } else { 1 }];
        let regs = data.boot_regs(0, adult, false, false);
        let model_anim_type = 0;
        let skel = SkelAnime::new_link(data, data.player_anim(group::WAIT, model_anim_type), BASE_TRANSL);
        let mut actor = Actor::new(pos, yaw);
        PROFILE.apply(&mut actor);
        actor.gravity = regs.reg(68) as f32 / 100.0;
        let mut p = Player {
            actor,
            skel,
            action: Action::StandingStill,
            unk_880: regs.run_speed_limit(),
            regs,
            age,
            adult,
            model_anim_type,
            state1: 0,
            state2: 0,
            state3: 0,
            linear_velocity: 0.0,
            current_yaw: yaw,
            target_yaw: 0,
            action_var1: 0,
            underwater_timer: 0,
            action_var2: 0,
            control_stick_data_index: 0,
            control_stick_spin_angles: [-1; 4],
            control_stick_directions: [-1; 4],
            prev_control_stick_magnitude: 0.0,
            prev_control_stick_angle: 0,
            unk_864: 0.0,
            unk_868: 0.0,
            unk_870: 0.0,
            unk_86c: 0.0,
            holding_shield: false,
            unk_874: 0.0,
            floor_pitch: 0,
            floor_pitch_alt: 0,
            unk_89C: 0,
            unk_6C2: 0,
            unk_6C4: 0.0,
            unk_854: 0.0,
            unk_a88: Vec3::ZERO,
            unk_6AE_rot_flags: 0,
            idle_type: 0,
            unk_6AD: 0,
            unk_6a8: None,
            closest_secret_dist_sq: f32::MAX,
            unk_6a0: 0.0,
            upper_limb_yaw_secondary: 0,
            head_limb_rot_x: 0,
            head_limb_rot_y: 0,
            head_limb_rot_z: 0,
            upper_limb_rot_x: 0,
            upper_limb_rot_y: 0,
            upper_limb_rot_z: 0,
            unk_87C: 0,
            turn_rate: 0,
            unk_890: 0,
            floor_property: 0,
            floor_type_timer: 0,
            prev_floor_type: 0,
            fall_start_height: pos.y as i16,
            fall_distance: 0,
            wall_height: 0.0,
            wall_distance: 0.0,
            ledge_climb_type: 0,
            ledge_climb_delay_timer: 0,
            hover_boots_timer: 0,
            pushed_speed: 0.0,
            pushed_yaw: 0,
            melee_weapon_state: 0,
            focus_actor: None,
            auto_lock_on_actor: None,
            cam_request: None,
            legs: None,
            z_target_active_timer: 0,
            head_pos: pos + Vec3::Y * 50.0,
            skel2: SkelAnime::new_link(data, data.player_anim(group::WAIT, 0), BASE_TRANSL),
            upper: UpperAction::Default,
            held_item_ap: 0,
            item_ap: 0,
            // Player_Init: heldItemId = ITEM_NONE, then Player_UseItem(ITEM_NONE) leaves no item
            // in hand (PLAYER_IA_NONE, the default model group).
            held_item_id: oot_game::item::ITEM_NONE,
            held_item_button: 0,
            current_mask: 0,
            saved_current_mask: 0,
            bunny_ears: BunnyEarKinematics::default(),
            model_group: data.items.model_group("DEFAULT"),
            next_model_group: data.items.model_group("DEFAULT"),
            models_group: None,
            left_hand_dlists: None,
            right_hand_ff: false,
            // A plain start is the map select's file's (SaveContext::debug): the Kokiri Sword and
            // the Deku Shield for the child, the Master Sword and the Hylian Shield for the adult,
            // the Kokiri tunic and boots. Player_Init takes the save's (set_equipment_data).
            current_shield: if adult { 2 } else { 1 },
            current_tunic: 0,
            current_boots: 0,
            prev_boots: 0,
            floor_sfx_offset: 0,
            prev_floor_sfx_offset: 0,
            current_sword_item_id: if adult { oot_game::item::ITEM_SWORD_MASTER } else { oot_game::item::ITEM_SWORD_KOKIRI },
            get_item_id: 0,
            interact_range_actor: None,
            get_item_direction: 0x6000,
            unk_862: 0,
            unk_860: 0,
            unk_85c: 0.0,
            unk_858: 0.0,
            unk_834: 0,
            ammo_view: [0; 16],
            magic_view: MagicView::default(),
            sub_cam_id: oot_game::camera::CAM_ID_NONE,
            hba_ammo_view: None,
            shooting_gallery_status: 0,
            bombchu_bowling_status: 0,
            explosive_count: 0,
            left_hand_pos: pos,
            gameplay_frames: 0,
            item_change_type: 0,
            upper_anim_interp_weight: 0.0,
            unk_844: 0,
            unk_845: 0,
            melee_weapon_animation: 0,
            cylinder: ColliderCylinder::new(&D_80854624),
            melee_weapon_quads: [ColliderQuad::new(&D_80854650), ColliderQuad::new(&D_80854650)],
            shield_quad: ColliderQuad::new(&D_808546A0),
            shield_mf: glam::Mat4::IDENTITY,
            mf_9e0: glam::Mat4::IDENTITY,
            melee_weapon_info: [WeaponInfo::default(); 3],
            melee_weapon_effect_index: oot_game::effect::SPARK_COUNT + oot_game::effect::BLURE_COUNT + oot_game::effect::SHIELD_PARTICLE_COUNT,
            body_parts_pos: [pos; BODYPART_MAX],
            target_actor: None,
            target_actor_distance: f32::MAX,
            exchange_item_id: 0,
            s: PlayerStatics { speed_scale: 1.0, ..Default::default() },
            input: Input::default(),
            blinker: Blinker::default(),
            face: 0,
            rng: 0x1234_5678,
            notes: Vec::new(),
            frame: 0,
            unk_450: Vec3::ZERO,
            unk_45C: Vec3::ZERO,
            door_timer: 0,
            door_type: PLAYER_DOORTYPE_NONE,
            unk_447: 0,
            sliding_door_bg_cam_index: 0,
            door_direction: 0,
            door_actor: None,
            play_requests: Vec::new(),
            unk_A84: pos.y as i16,
            cs_mode: 0,
            prev_cs_mode: 0,
            cue_id: 0,
            cs_actor: None,
            door_bg_cam_index: 0,
            func_a74: None,
            unk_3c4: None,
            inert: false,
            hidden: false,
            navi_text_id: 0,
            navi_actor: None,
            textbox_btn_cooldown_timer: 0,
            put_away_cooldown_timer: 0,
            invincibility_timer: 0,
            damage_flicker_anim_counter: 0,
            damage_flash_far: None,
            body_shock_timer: 0,
            unk_892: 0,
            body_is_burning: false,
            body_flame_timers: [0; BODYPART_MAX],
            knockback_damage: 0,
            knockback_type: 0,
            knockback_rot: 0,
            knockback_speed: 0.0,
            knockback_y_velocity: 0.0,
            unk_A86: 0,
            unk_A87: 0,
            unk_A73: 0,
            held_actor: None,
            unk_3c8: Vec3::ZERO,
            hookshot_reticle: None,
            boomerang_actor: None,
            upper_copies_body: false,
            next_spawn_handle: None,
            unk_3bc: [0; 3],
            unk_836: 0,
            room_type_view: 0,
            ride_actor: None,
            mount_side: 0,
            unk_878: 0.0,
        };
        // Player_InitCommon: ActorShape_Init(&shape, 0, ActorShadow_DrawFeet, ageProperties->unk_04).
        p.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Feet, p.age.shadow_scale);
        // A plain start (the tests' and the sandbox's): standing still (`func_80853080`).
        p.func_80853080(data);
        p
    }

    /// `Player_Init` for a spawn from the scene's spawn list: the respawn point, then the
    /// start mode in `params` bits 8..11 (`sStartModeFuncs`).
    pub fn init(base: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // Player_Init: play->shootingGalleryStatus = play->bombchuBowlingStatus = 0, and
        // play->damagePlayer = Player_InflictDamage.
        play.shooting_gallery_status = 0;
        play.bombchu_bowling_status = 0;
        play.damage_player = Some(play_damage_player);
        let adult = play.save.adult;
        let data = play.data.clone();
        let mut p = Player::new(&data, adult, base.world_pos, base.shape_rot.y);
        // Player_InitCommon: the sword's trail.
        p.melee_weapon_effect_index = play.effect_add(oot_game::effect::EffectInit::Blure(oot_game::effect::blure::EffectBlureInit::Two(D_8085470C)));
        p.room_type_view = play.room_ctx.cur.behavior_type1;
        p.set_equipment_data(&data, &play.save);
        p.prev_boots = p.current_boots;
        let flags = p.actor.flags;
        p.actor = Actor { flags, gravity: p.actor.gravity, ..base };
        // Player_InitCommon's ActorShape_Init again (the spawn's actor replaced the one `new` set up).
        p.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Feet, p.age.shadow_scale);
        // thisx->room = -1: Player belongs to no room.
        p.actor.room = -1;
        p.current_yaw = p.actor.world_rot.y;
        let respawn_flag = play.save.respawn_flag;
        if respawn_flag != 0 {
            if respawn_flag == -3 {
                p.actor.params = play.save.respawn[RESPAWN_MODE_RETURN].player_params;
            } else {
                if respawn_flag == 1 || respawn_flag == -1 {
                    p.unk_A86 = -2;
                }
                let mode = if respawn_flag < 0 { RESPAWN_MODE_DOWN } else { respawn_flag as usize - 1 };
                if respawn_flag > 0 {
                    let r = play.save.respawn[mode];
                    p.actor.world_pos = r.pos;
                    p.actor.home_pos = r.pos;
                    p.actor.prev_pos = r.pos;
                    p.fall_start_height = r.pos.y as i16;
                    p.actor.shape_rot.y = r.yaw;
                    p.current_yaw = r.yaw;
                    p.actor.params = r.player_params;
                }
                play.flags.temp_swch = play.save.respawn[mode].temp_swch_flags & 0xFF_FFFF;
                play.flags.temp_collect = play.save.respawn[mode].temp_collect_flags;
            }
        }
        // func_80845C68(play, respawnFlag == 2): the void-out respawn point is here.
        if respawn_flag != 2 {
            let (pos, yaw) = (p.actor.world_pos, p.actor.shape_rot.y);
            let mut io = play.take_io();
            io.setup_respawn_point(RESPAWN_MODE_DOWN, 0xDFF, pos, yaw);
            io.save.respawn[RESPAWN_MODE_DOWN].data = 0;
            io.save.respawn[RESPAWN_MODE_DOWN].player_params = START_MODE.put(START_BG_CAM_INDEX.get(p.actor.params), 13);
            play.put_io(io);
        } else {
            play.save.respawn[RESPAWN_MODE_DOWN].data = 0;
        }
        play.save.respawn[RESPAWN_MODE_DOWN].data = 1;
        p.unk_A84 = p.actor.world_pos.y as i16;
        let mut init_mode = START_MODE.get(p.actor.params) as u8;
        // The warp songs' and blue warps' starts are mode 13 in a cutscene layer.
        if (init_mode == 5 || init_mode == 6) && play.save.cutscene_index >= 0xFFF0 {
            init_mode = 13;
        }
        p.start_mode(play, init_mode);
        // GAMEMODE_NORMAL or GAMEMODE_END_CREDITS (3).
        if init_mode != 0 && (play.save.game_mode == oot_game::save::GAMEMODE_NORMAL || play.save.game_mode == 3) {
            // Player_SpawnFairy(play, this, &world.pos, &sNaviSpawnPosOffset, FAIRY_NAVI): Navi.
            let pos = p.get_relative_position(p.actor.world_pos, Vec3::new(0.0, 50.0, 0.0));
            match play.actor_spawn(crate::en_elf::ACTOR_EN_ELF, pos, [0; 3], crate::en_elf::FAIRY_NAVI) {
                Ok(h) => p.navi_actor = Some(h),
                Err(e) => log::debug!("Navi: {e:?}"),
            }
            // A dog following Link comes along: Player_Update spawns it behind him.
            if play.save.dog_params != 0 {
                play.save.dog_params |= 0x8000u16 as i16;
            }
        }
        // Nayru's Love comes along.
        if play.save.nayrus_love_timer != 0 {
            play.save.magic_state = oot_game::magic::MAGIC_STATE_METER_FLASH_1;
            player_spawn_magic_spell(play, p.actor.world_pos, 1);
            p.state3 &= !STATE3_6;
        }
        Box::new(p)
    }

    /// `Player_SetEquipmentData`: the shield, tunic and boots worn, and B's item, from the save;
    /// then the model group again for the item in hand (`Player_SetModelGroup`, which takes the
    /// shield into account), and the boots' registers (`Player_SetBootData`).
    pub fn set_equipment_data(&mut self, data: &GameData, save: &oot_game::save::SaveContext) {
        use oot_game::item::{EQUIP_TYPE_BOOTS, EQUIP_TYPE_SHIELD, EQUIP_TYPE_TUNIC};
        // PLAYER_CSACTION_86: Ganon has just knocked the Master Sword away.
        if self.cs_mode == 86 {
            return;
        }
        self.current_shield = save.cur_equip_value(EQUIP_TYPE_SHIELD) as u8;
        self.current_tunic = (save.cur_equip_value(EQUIP_TYPE_TUNIC) as u8).wrapping_sub(1);
        self.current_boots = (save.cur_equip_value(EQUIP_TYPE_BOOTS) as u8).wrapping_sub(1);
        self.current_sword_item_id = save.b_btn_item();
        let g = self.action_to_model_group(data, self.held_item_ap);
        self.player_set_model_group(data, g);
        self.set_boot_data(data);
    }

    /// `Player_SetBootData`: the registers for the boots worn, the age, being in water and the
    /// room's type (`GameData::boot_regs`).
    fn set_boot_data(&mut self, data: &GameData) {
        self.regs = data.boot_regs(self.current_boots, self.adult, self.state1 & STATE1_27 != 0, self.room_type_view == ROOM_TYPE_INDOORS);
    }

    /// `sStartModeFuncs[initMode]`.
    fn start_mode(&mut self, play: &mut PlayState, mode: u8) {
        let data = play.data.clone();
        match mode {
            // Player_StartMode_Nothing: no update, no draw.
            0 => self.inert = true,
            // Player_StartMode_Idle.
            13 => {
                if self.set_starting_movement(&data, &play.col, 180.0) {
                    self.action_var2 = -20;
                }
            }
            // Player_StartMode_MoveForwardSlow.
            8..=12 | 14 => {
                self.linear_velocity = 2.0;
                play.save.entrance_speed = 2.0;
                if self.set_starting_movement(&data, &play.col, 120.0) {
                    self.action_var2 = -15;
                }
            }
            // Player_StartMode_MoveForward.
            15 => {
                if play.save.entrance_speed < 0.1 {
                    play.save.entrance_speed = 0.1;
                }
                self.linear_velocity = play.save.entrance_speed;
                if self.set_starting_movement(&data, &play.col, 800.0) {
                    self.action_var2 = (-80.0 / self.linear_velocity) as i16;
                    if self.action_var2 < -20 {
                        self.action_var2 = -20;
                    }
                }
            }
            // Player_StartMode_BlueWarp: falling from 800 up, the warp's arrival pose (its first 24
            // frames at two thirds), held (PLAYER_STATE1_29); in Lake Hylia's cutscene layer
            // (the Water Temple's warp) he waits for its frame 305.
            2 => {
                self.setup_action(&data, Action::BlueWarpArrive, 0);
                if play.scene_id == SCENE_LAKE_HYLIA && play.save.scene_layer > 3 {
                    // av1.isLakeHyliaCs.
                    self.action_var1 = 1;
                }
                self.state1 |= STATE1_29;
                let a = data.anim("link_okarina_warp_goal");
                self.skel.change(&data, a, 2.0 / 3.0, 0.0, 24.0, ANIMMODE_ONCE, 0.0);
                self.actor.world_pos.y += 800.0;
            }
            // Player_StartMode_Grotto: out of a grotto's hole, the jump at 12 (func_808389E8), held
            // (PLAYER_STATE1_29), the fall measured from here, one-point cutscene 5110 for 40.
            4 => {
                let a = data.anim("link_normal_jump");
                self.func_80838940(&data, Some(a), 12.0, NA_SE_VO_LI_SWORD_N);
                self.setup_action(&data, Action::ExitGrotto, 0);
                self.state1 |= STATE1_29;
                self.fall_start_height = self.actor.world_pos.y as i16;
                self.play_requests.push(PlayRequest::OnePointCutscene { cs_id: 5110, timer: 40, player: true, parent: CAM_ID_MAIN });
            }
            // Player_StartMode_WarpSong: arriving by a warp song, held (PLAYER_STATE1_29) and
            // invisible (actor.draw = NULL).
            5 => {
                self.setup_action(&data, Action::StartWarpSongArrive, 0);
                self.hidden = true;
                self.state1 |= STATE1_29;
            }
            // Player_StartMode_KnockedOver: thrown down backwards (the courtyard guards' catch,
            // ENTR_HYRULE_CASTLE_3), func_80837C0C's large knockback at 2 and 2 from behind.
            7 => {
                let io = RefCell::new(play.take_io());
                let assets = play.assets.clone();
                let audio_tables = play.audio.tables.clone();
                let env = Env::of(play, &io, &assets, &audio_tables);
                let yaw = self.actor.shape_rot.y.wrapping_add(0x8000u16 as i16);
                self.func_80837C0C(&env, PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE, 2.0, 2.0, yaw, 0);
                play.put_io(io.into_inner());
            }
            // Player_StartMode_TimeTravel: on the pedestal (sPedestalPos) facing -z, held
            // (PLAYER_STATE1_29), the age's timeTravelEndAnim frozen on its first frame (start
            // and end frame 0) with moveFlags 0x28F; the adult has the Master Sword in hand
            // (Player_PutSwordInHand, silently); av2.animDelayTimer 20.
            1 => {
                self.setup_action(&data, Action::TimeTravelEnd, 0);
                self.state1 |= STATE1_29;
                self.actor.world_pos = Vec3::new(-1.0, 69.0, 20.0);
                self.current_yaw = i16::MIN;
                self.actor.shape_rot.y = i16::MIN;
                let a = self.age.climb.time_travel_end_anim;
                self.skel.change(&data, a, 2.0 / 3.0, 0.0, 0.0, ANIMMODE_ONCE, 0.0);
                self.start_anim_movement(0x28F);
                if self.adult {
                    self.put_sword_in_hand(&data, false);
                }
                self.action_var2 = 20;
            }
            // Player_StartMode_Door: the door in front of him opened (ANIM_FLAG_UPDATE_XZ | _Y |
            // _ENABLE_MOVEMENT | _ADJUST_STARTING_POS | _OVERRIDE_MOVEMENT).
            3 => {
                self.setup_action(&data, Action::TryOpeningDoor, 0);
                self.start_anim_movement(0x9B);
            }
            // Player_StartMode_FaroresWind: invisible (actor.draw = NULL), held.
            6 => {
                self.hidden = true;
                self.setup_action(&data, Action::FaroresWindArrive, 0);
                self.state1 |= STATE1_29;
            }
            // (PLAYER_GET_START_MODE is 4 bits.)
            m => unreachable!("start mode {m}"),
        }
    }

    /// `Player_SetStartingMovement`: the entrance walk `dist` ahead, or swimming if the spawn is in deep
    /// water. True for the walk.
    fn set_starting_movement(&mut self, data: &GameData, col: &CollisionContext, dist: f32) -> bool {
        if let Some(y) = col.water_surface_all_hack(self.actor.world_pos.x, self.actor.world_pos.y, self.actor.world_pos.z, col.water_room)
            && y - self.actor.world_pos.y >= self.age.unk_24
        {
            // Swimming in (Player_Action_8084D7C4) for 20 frames at 2.
            self.setup_action(data, Action::SwimIn, 0);
            let a = data.anim("link_swimer_swim");
            self.anim_change_loop_slow_morph(data, a);
            self.state1 |= STATE1_27 | STATE1_29;
            self.action_var2 = 20;
            self.linear_velocity = 2.0;
            self.set_boot_data(data);
            return false;
        }
        let yaw = self.actor.shape_rot.y;
        self.func_80838E70(data, dist, yaw);
        self.state1 |= STATE1_29;
        true
    }

    /// `func_80838E70`: walk `dist` towards `yaw` (`Player_Action_80845CA4`).
    fn func_80838E70(&mut self, data: &GameData, dist: f32, yaw: i16) {
        self.setup_action(data, Action::ExitWalk, 0);
        self.func_80832440();
        self.action_var1 = 1;
        self.action_var2 = 1;
        self.unk_450.x = sin_s(yaw) * dist + self.actor.world_pos.x;
        self.unk_450.z = cos_s(yaw) * dist + self.actor.world_pos.z;
        // Player_AnimPlayOnce(play, this, Player_GetIdleAnim(this)): LinkAnimation_PlayOnce.
        let a = self.anim(data, group::WAIT);
        self.skel.play_once(data, a);
    }

    fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        if self.notes.last() != Some(&s) {
            log::debug!("player: {s}");
            self.notes.push(s);
        }
    }

    /// `Rand_ZeroOne` (`qrand.c`).
    fn rand_zero_one(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f32::from_bits((self.rng >> 9) | 0x3F80_0000) - 1.0
    }

    fn anim(&self, data: &GameData, g: usize) -> AnimId {
        data.player_anim(g, self.model_anim_type)
    }

    /// `this->actor.category == ACTORCAT_PLAYER`: Link, not Dark Link (`crate::en_torch2`, who runs on
    /// the same functions).
    pub fn is_link(&self) -> bool {
        self.actor.category == ACTORCAT_PLAYER
    }

    pub fn grounded(&self) -> bool {
        self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0
    }

    // ================================================================================
    // Per-frame update

    /// `Player_Update` → `Player_UpdateCommon`, movement path. Call once per game frame
    /// with the frame's input; then `finish_frame` (the AnimTaskQueue update).
    pub fn update(&mut self, env: &Env, input: Input) {
        self.frame += 1;
        self.gameplay_frames = env.gameplay_frames;
        self.input = input;
        self.ammo_view = env.io.borrow().save.inventory.ammo;
        self.magic_view = MagicView::of(&env.io.borrow().save);
        self.hba_ammo_view = env.hba_ammo;
        self.shooting_gallery_status = env.shooting_gallery_status;
        self.bombchu_bowling_status = env.bombchu_bowling_status;
        self.explosive_count = env.actors.category(oot_game::actor_ctx::ACTORCAT_EXPLOSIVE).len();
        // The handle an explosive spawned in hand this update gets (Player_InitExplosiveIA).
        self.next_spawn_handle = Some(env.actors.next_handle());
        self.room_type_view = env.room_behavior_type1;
        self.s.cam_mode = None;
        let data = env.data;
        // Player_Update: what Player held is gone (update == NULL): Player_DetachHeldActor.
        if self.held_actor.is_some_and(|h| env.target(h).is_none_or(|a| a.killed)) {
            self.detach_held_actor(data);
        }
        if self.unk_A86 < 0 {
            self.unk_A86 += 1;
            if self.unk_A86 == 0 {
                self.unk_A86 = 1;
                self.sfx(PlayerSfx::NoPos(NA_SE_OC_REVENGE));
            }
        }
        self.actor.prev_pos = self.actor.home_pos;

        // An offering actor that went (update == NULL) offers nothing.
        if self.interact_range_actor.is_some_and(|h| Some(h) != env.me && env.target(h).is_none_or(|a| a.killed)) {
            self.interact_range_actor = None;
        }
        if self.unk_A73 != 0 {
            self.unk_A73 -= 1;
        }
        if self.textbox_btn_cooldown_timer != 0 {
            self.textbox_btn_cooldown_timer -= 1;
        }
        if self.unk_A87 != 0 {
            self.unk_A87 -= 1;
        }
        if self.invincibility_timer < 0 {
            self.invincibility_timer += 1;
        } else if self.invincibility_timer > 0 {
            self.invincibility_timer -= 1;
        }
        if self.unk_890 != 0 {
            self.unk_890 -= 1;
        }
        self.update_interface(env);
        self.update_z_targeting(env);
        if self.held_item_ap == env.data.items.ap("DEKU_STICK") && self.unk_860 != 0 {
            self.update_burning_deku_stick(env);
        } else if self.held_item_ap == env.data.items.ap("FISHING_POLE") && self.unk_860 < 0 {
            self.unk_860 += 1;
        }
        if self.body_shock_timer != 0 {
            self.update_body_shock(env);
        }
        if self.body_is_burning {
            self.update_body_burn(env);
        }
        // Nayru's Love back after a song.
        if self.state3 & STATE3_6 != 0 {
            let mut io = env.io.borrow_mut();
            if io.save.nayrus_love_timer != 0 && io.save.magic_state == oot_game::magic::MAGIC_STATE_IDLE {
                io.save.magic_state = oot_game::magic::MAGIC_STATE_METER_FLASH_1;
                self.play_requests.push(PlayRequest::RestoreNayrusLove(self.actor.world_pos));
                self.state3 &= !STATE3_6;
            }
        }

        // Held still (Boss_Tw's ice): none of the rest of the update but the collision.
        if self.state2 & STATE2_15 != 0 {
            if !self.grounded() {
                self.zero_speed_xz();
                // Actor_MoveXZGravity.
                self.actor.update_velocity();
                self.actor.update_pos();
            }
            self.process_scene_collision(env);
            self.actor.home_pos = self.actor.world_pos;
            self.unk_a88 = self.body_parts_pos[PLAYER_BODYPART_WAIST];
            return;
        }

        // Other boots than last frame's: the iron boots put on in water sink him, taken off he
        // swims again.
        if self.current_boots != self.prev_boots {
            if self.current_boots == PLAYER_BOOTS_IRON {
                if self.state1 & STATE1_27 != 0 {
                    self.func_80832340();
                    if self.age.unk_2C < self.actor.y_dist_to_water {
                        self.state2 |= STATE2_10;
                    }
                }
            } else if self.state1 & STATE1_27 != 0 && (self.prev_boots == PLAYER_BOOTS_IRON || self.grounded()) {
                self.func_8083D36C(env);
                self.state2 &= !STATE2_10;
            }
            self.prev_boots = self.current_boots;
        }

        // On a horse z_horse.c spawned under Link at the scene's start (Actor_MountHorse), not yet
        // riding it: riding (link_uma_wait_1 at its end).
        if self.actor.parent.is_none() && self.state1 & STATE1_23 != 0 {
            self.actor.parent = self.ride_actor;
            self.func_8083a360(data);
            self.state1 |= STATE1_23;
            self.skel.play_once(data, data.anim("link_uma_wait_1"));
            // ANIM_FLAG_UPDATE_XZ | _UPDATE_Y | _ENABLE_MOVEMENT | _ADJUST_STARTING_POS |
            // _OVERRIDE_MOVEMENT.
            self.start_anim_movement(0x9B);
            self.action_var2 = 99;
        }

        // The spin attack's countdown (in the C's !PLAYER_STATE2_15 branch): a slash's unk_844 (8)
        // to 0, through 1 while B is held (the charge's moment, Player_ActionHandler_8), from -8 up
        // once B is let go (func_8083C50C); at 0 the combo count (unk_845) is reset.
        if self.unk_844 == 0 {
            self.unk_845 = 0;
        } else if self.unk_844 < 0 {
            self.unk_844 += 1;
        } else {
            self.unk_844 -= 1;
        }
        scaled_step_to_s(&mut self.unk_6C2, 0, 400);
        // FaceChange_UpdateBlinking(this->faceChange.face, 20, 80, 6) and the face alternation.
        let blink = self.blinker.step();
        self.face = blink + if env.gameplay_frames & 32 != 0 { 0 } else { 3 };
        if self.current_mask == oot_game::face_reaction::PLAYER_MASK_BUNNY {
            self.update_bunny_ears(env);
        }
        if self.func_8002dd6c() {
            self.func_8084ff7c();
        }

        if self.skel.move_flags & 0x80 == 0 {
            if (self.grounded() && self.s.floor_type == FLOOR_TYPE_5 && self.current_boots != PLAYER_BOOTS_IRON)
                || (self.current_boots == PLAYER_BOOTS_HOVER && self.state1 & (STATE1_27 | STATE1_29) == 0)
            {
                // On ice (not in the iron boots), or in the hover boots: the actor's speed and
                // heading follow Player's slowly, sliding to a stop before turning back.
                let mut speed_target = self.linear_velocity;
                let mut yaw_target = self.current_yaw;
                let yaw_diff = self.actor.world_rot.y.wrapping_sub(yaw_target);
                if abs16(yaw_diff) > 0x6000 && self.actor.speed_xz != 0.0 {
                    speed_target = 0.0;
                    yaw_target = yaw_target.wrapping_add(i16::MIN);
                }
                if step_to_f(&mut self.actor.speed_xz, speed_target, 0.35) && speed_target == 0.0 {
                    self.actor.world_rot.y = self.current_yaw;
                }
                if self.linear_velocity != 0.0 {
                    let step = (((self.linear_velocity.abs() * 700.0) - (self.actor.speed_xz.abs() * 100.0)) as i32).clamp(0, 1350);
                    scaled_step_to_s(&mut self.actor.world_rot.y, yaw_target, step as i16);
                }
                if self.linear_velocity == 0.0 && self.actor.speed_xz != 0.0 {
                    // NA_SE_PL_SLIP_LEVEL - SFX_FLAG.
                    self.sfx(PlayerSfx::F4138(NA_SE_PL_SLIP_LEVEL - 0x800, self.actor.speed_xz));
                }
            } else {
                // Speed and direction come straight from Player.
                self.actor.speed_xz = self.linear_velocity;
                self.actor.world_rot.y = self.current_yaw;
            }
            self.actor.update_velocity();
            // Not in a cutscene mode, on a ledge, a wall or a ladder, climbing up a ledge, or
            // casting a spell.
            if self.pushed_speed != 0.0 && !self.player_in_cs_mode(env) && self.state1 & (STATE1_13 | STATE1_14 | STATE1_21) == 0 && !matches!(self.action, Action::ClimbLedge | Action::CastSpell) {
                self.actor.velocity.x += self.pushed_speed * sin_s(self.pushed_yaw);
                self.actor.velocity.z += self.pushed_speed * cos_s(self.pushed_yaw);
            }
            self.actor.update_pos();
            self.process_scene_collision(env);
        } else {
            // The animation moves Link (ANIM_FLAG_OVERRIDE_MOVEMENT): no floor type or property,
            // no current. Riding, the exits are the horse's floor's (its own, or 200 ahead while
            // it's in the air): through one, the next scene starts him on her
            // (R_EXITED_SCENE_RIDING_HORSE; DREG(25), a debug register, stays 0).
            self.s.floor_type = 0;
            self.floor_property = 0;
            if self.state1 & STATE1_0 == 0
                && self.state1 & STATE1_23 != 0
                && let Some(horse) = self.ride_actor.and_then(|h| crate::en_horse::ridden(env.actors, h))
            {
                let poly = if horse.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
                    // func_808396F4(play, this, &D_80854814, ..): 200 ahead.
                    let p = self.get_relative_position(self.actor.world_pos, Vec3::new(0.0, 0.0, 200.0));
                    env.col.entity_raycast_down(p).1
                } else {
                    horse.actor.floor_poly
                };
                if poly.is_some() && self.handle_exits_and_voids(env, poly) {
                    env.io.borrow_mut().save.r_exited_scene_riding_horse = true;
                }
            }
            self.s.conveyor_speed = 0;
            self.pushed_speed = 0.0;
        }
        // The current pushes (pushedSpeed): water's (CONVEYOR_SPEED_* 1 to 3: sWaterConveyorSpeeds,
        // a quarter out of the water) or a conveyor floor's (sFloorConveyorSpeeds), a tenth of
        // the way a frame, turning 400 (swimming) or 800 a frame per unit; without one it eases off.
        if self.s.conveyor_speed != 0 && self.current_boots != PLAYER_BOOTS_IRON {
            const S_WATER_CONVEYOR_SPEEDS: [f32; 3] = [2.0, 4.0, 7.0];
            const S_FLOOR_CONVEYOR_SPEEDS: [f32; 3] = [0.5, 1.0, 3.0];
            let i = (self.s.conveyor_speed - 1) as usize;
            let speed = if !self.s.is_floor_conveyor {
                let s = S_WATER_CONVEYOR_SPEEDS[i];
                if self.state1 & STATE1_27 == 0 { s * 0.25 } else { s }
            } else {
                S_FLOOR_CONVEYOR_SPEEDS[i]
            };
            step_to_f(&mut self.pushed_speed, speed, speed * 0.1);
            let turn = if self.state1 & STATE1_27 != 0 { 400.0 } else { 800.0 } * speed;
            scaled_step_to_s(&mut self.pushed_yaw, self.s.conveyor_yaw, turn as i16);
        } else if self.pushed_speed != 0.0 {
            step_to_f(&mut self.pushed_speed, 0.0, if self.state1 & STATE1_27 != 0 { 0.5 } else { 1.0 });
        }

        if !self.in_blocking_cs_mode(env) && self.state2 & STATE2_18 == 0 {
            self.func_8083D53C(env);
            if self.actor.category == ACTORCAT_PLAYER && env.io.borrow().save.health == 0 {
                // Out of health: let go of a ledge or a wall, else die once on the ground or in
                // the water.
                if self.state1 & (STATE1_13 | STATE1_14 | STATE1_21) != 0 {
                    self.func_80832440();
                    self.func_80837B9C(data);
                } else if self.grounded() || self.state1 & STATE1_27 != 0 {
                    let anim = if self.func_808332B8() {
                        data.anim("link_swimer_swim_down")
                    } else if self.body_shock_timer != 0 {
                        data.anim("link_normal_electric_shock_end")
                    } else {
                        data.anim("link_derth_rebirth")
                    };
                    self.func_80836448(env, anim);
                }
            } else {
                let trigger_start = env.io.borrow().transition.trigger == TRANS_TRIGGER_START;
                if self.actor.parent.is_none() && (trigger_start || self.unk_A87 != 0 || !self.func_808382DC(env)) {
                    self.func_8083AA10(env);
                } else {
                    self.fall_start_height = self.actor.world_pos.y as i16;
                }
                self.detect_rumble_secrets(env);
            }
        }

        // A script running: its cue's mode (6) or held still (0x31), unless riding, grabbed or
        // under water.
        if self.is_link() && env.cs_state != oot_game::cutscene::CS_STATE_IDLE && self.cs_mode != 6 && self.state1 & STATE1_23 == 0 && self.state2 & STATE2_7 == 0 {
            if env.cs_link_action.is_some_and(|l| s_cue_to_cs_action_map(l.action) != 0) {
                self.set_cs_action_with_halted_actors(6);
                self.zero_speed_xz();
            } else if self.cs_mode == 0 && self.state2 & STATE2_10 == 0 && env.cs_state != oot_game::cutscene::CS_STATE_STOP {
                self.set_cs_action_with_halted_actors(0x31);
                self.zero_speed_xz();
            }
        }
        if self.cs_mode != 0 {
            if self.cs_mode != 7 || self.state1 & (STATE1_13 | STATE1_14 | STATE1_21 | STATE1_26) == 0 {
                self.unk_6AD = 3;
            } else if self.action != Action::Cutscene {
                self.func_80852944(env);
            }
        } else {
            self.prev_cs_mode = 0;
        }

        self.func_8083D6EC(env);

        if self.focus_actor.is_none() && self.navi_text_id == 0 {
            self.state2 &= !(STATE2_1 | STATE2_21);
        }

        self.state1 &= !(STATE1_12 | STATE1_22 | (1 << 1) | (1 << 9));
        self.state2 &= !(STATE2_0 | STATE2_2 | STATE2_3 | STATE2_5 | STATE2_6 | STATE2_8 | (1 << 9) | STATE2_12 | STATE2_14 | STATE2_16 | STATE2_22 | STATE2_26);
        self.state3 &= !STATE3_4;

        self.func_80847298();
        self.process_control_stick(env);

        // sWaterSpeedFactor: 0.5 while swimming.
        self.s.speed_scale = if self.state1 & STATE1_27 != 0 { 0.5 } else { 1.0 };

        self.s.use_held_item = false;
        self.s.held_item_button_is_held_down = false;
        self.saved_current_mask = self.current_mask;
        if self.state3 & (1 << 2) == 0 {
            self.run_action(env);
        }

        self.cam_request = if self.is_link() { self.update_cam_and_seq_modes() } else { None };
        if self.skel.move_flags & 8 != 0 {
            let s = if self.skel.move_flags & 4 != 0 { 1.0 } else { self.age.translation_scale };
            self.skel.request_move_actor(s);
        }
        self.update_shape_yaw(env);
        let _ = data;
        self.actor.home_pos = self.actor.world_pos;
        self.unk_a88 = self.body_parts_pos[PLAYER_BODYPART_WAIST];
    }

    /// `Player_UpdateCamAndSeqModes`'s camera half: the mode Player asks the main camera for
    /// (`Camera_RequestMode`), with the actor it passes to `Camera_SetViewParam(camera, 8, ...)`,
    /// or `None` in first person (`PLAYER_STATE1_20`); `seq_mode` is its sequence half.
    pub fn update_cam_and_seq_modes(&self) -> Option<(i16, Option<ActorHandle>)> {
        use oot_game::camera::*;
        if self.cs_mode != 0 {
            return Some((CAM_MODE_NORMAL, None));
        }
        if self.state1 & STATE1_20 != 0 {
            return None;
        }
        let mut target = None;
        let mode = if self.actor.parent.is_some() && self.state3 & STATE3_7 != 0 {
            // Flying with the hookshot: the camera at the hook (CAM_VIEW_TARGET).
            target = self.actor.parent;
            CAM_MODE_HOOKSHOT_FLY
        } else if self.action == Action::KnockedDown {
            CAM_MODE_STILL
        } else if self.state2 & STATE2_8 != 0 {
            CAM_MODE_PUSH_PULL
        } else if let Some(t) = self.focus_actor {
            target = Some(t);
            if self.actor.flags & ACTOR_FLAG_TALK == ACTOR_FLAG_TALK {
                CAM_MODE_TALK
            } else if self.state1 & STATE1_16 != 0 {
                if self.state1 & STATE1_25 != 0 { CAM_MODE_FOLLOW_BOOMERANG } else { CAM_MODE_Z_TARGET_FRIENDLY }
            } else {
                CAM_MODE_Z_TARGET_UNFRIENDLY
            }
        } else if self.state1 & STATE1_12 != 0 {
            CAM_MODE_CHARGE
        } else if self.state1 & STATE1_25 != 0 {
            target = self.boomerang_actor;
            CAM_MODE_FOLLOW_BOOMERANG
        } else if self.state1 & (STATE1_13 | STATE1_14) != 0 {
            // Player_FriendlyLockOnOrParallel.
            if self.state1 & (STATE1_16 | STATE1_17 | STATE1_30) != 0 { CAM_MODE_Z_LEDGE_HANG } else { CAM_MODE_LEDGE_HANG }
        } else if self.state1 & (STATE1_17 | STATE1_30) != 0 {
            if self.func_8002dd78() || self.func_808334b4() {
                CAM_MODE_Z_AIM
            } else if self.state1 & STATE1_21 != 0 {
                CAM_MODE_Z_WALL_CLIMB
            } else {
                CAM_MODE_Z_PARALLEL
            }
        } else if self.state1 & (STATE1_18 | STATE1_21) != 0 {
            if self.action == Action::ClimbLedge || self.state1 & STATE1_21 != 0 { CAM_MODE_WALL_CLIMB } else { CAM_MODE_JUMP }
        } else if self.state1 & STATE1_19 != 0 {
            CAM_MODE_FREE_FALL
        } else if self.melee_weapon_state != 0
            // PLAYER_MWA_FORWARD_SLASH_1H (0) .. PLAYER_MWA_SPIN_ATTACK_1H (24).
            && self.melee_weapon_animation < 24
        {
            CAM_MODE_STILL
        } else {
            CAM_MODE_NORMAL
        };
        Some((mode, target))
    }

    /// `Player_UpdateCamAndSeqModes`' sequence half: `SEQ_MODE_STILL` standing still in the
    /// normal camera mode (riding, the horse standing still too: `ride_speed`) or in first person,
    /// else `SEQ_MODE_DEFAULT`. (`SEQ_MODE_ENEMY`, with an enemy near, is the caller's.)
    pub fn seq_mode(&self, ride_speed: f32) -> u8 {
        use oot_game::audio::{SEQ_MODE_DEFAULT, SEQ_MODE_STILL};
        if self.cs_mode != 0 {
            return SEQ_MODE_DEFAULT;
        }
        match self.update_cam_and_seq_modes() {
            None => SEQ_MODE_STILL,
            Some((oot_game::camera::CAM_MODE_NORMAL, _)) if self.linear_velocity == 0.0 && (self.state1 & STATE1_23 == 0 || ride_speed == 0.0) => SEQ_MODE_STILL,
            Some(_) => SEQ_MODE_DEFAULT,
        }
    }

    /// `AnimTaskQueue_Update`, run after all actors (only Player here) have updated.
    pub fn finish_frame(&mut self) {
        self.skel.run_queue(&mut self.actor);
        // func_808358F0's AnimTaskQueue_AddCopy (queued before Player_UpdateUpperBody's copy back,
        // which so changes nothing).
        if std::mem::take(&mut self.upper_copies_body) {
            self.skel2.joint = self.skel.joint;
        }
    }

    /// The draw-time part of Player that changes its joint table: `func_8008F87C` (foot IK) for
    /// both legs, as `Player_OverrideLimbDrawGameplayCommon` runs it for `PLAYER_LIMB_L_THIGH`
    /// and `PLAYER_LIMB_R_THIGH`: not dead (`PLAYER_STATE1_DEAD`), nor casting a spell. Call after
    /// `finish_frame` (Player_Draw follows every update).
    pub fn apply_foot_ik(&mut self, data: &GameData, col: &CollisionContext) -> Option<[oot_game::footik::LegResult; 2]> {
        // Player_OverrideLimbDrawGameplayCommon, PLAYER_LIMB_ROOT: child root scaling, minus unk_6C4.
        let j0 = self.skel.joint[0];
        let mut root = glam::Vec3::new(j0[0] as f32, j0[1] as f32, j0[2] as f32);
        if !self.adult {
            let mf = self.skel.move_flags;
            if mf & 4 == 0 || mf & 1 != 0 {
                root.x *= 0.64;
                root.z *= 0.64;
            }
            if mf & 4 == 0 || mf & 2 != 0 {
                root.y *= 0.64;
            }
        }
        root.y -= self.unk_6C4;
        let r = self.actor.shape_rot;
        let mut actor = oot_game::footik::actor_matrix(self.actor.world_pos, self.actor.shape_y_offset, [r.x, r.y, r.z]);
        if self.unk_6C2 != 0 {
            // T(pos.x, (cos(unk_6C2) - 1) * 200 + pos.y, pos.z) * RotX(unk_6C2), and pos zeroed.
            actor *= glam::Mat4::from_translation(glam::Vec3::new(root.x, (cos_s(self.unk_6C2) - 1.0) * 200.0 + root.y, root.z)) * glam::Mat4::from_rotation_x(eng_math::binang_to_rad(self.unk_6C2));
            root = glam::Vec3::ZERO;
        }
        let rig = &data.rigs[if self.adult { 0 } else { 1 }];
        let legs = [("L_THIGH", "L_SHIN", "L_FOOT"), ("R_THIGH", "R_SHIN", "R_FOOT")];
        let solves = self.actor.scale.y >= 0.0 && self.state1 & STATE1_7 == 0 && Self::action_to_magic_spell(data, self.item_ap) < 0;
        let legs = solves.then(|| legs.map(|(t, s, f)| {
            oot_game::footik::solve_leg(&data.foot_ik, rig, col, self.adult, actor, root, &mut self.skel.joint, self.unk_6C4, data.limb(t), data.limb(s), data.limb(f))
        }));
        // Player_PostLimbDraw's bodyPartsPos[PLAYER_BODYPART_HEAD]: the head limb's origin (the
        // look rotations of the upper body are left out here).
        let head = oot_game::footik::limb_matrix(rig, actor, root, &self.skel.joint, data.limb("HEAD"));
        self.head_pos = head.transform_point3(Vec3::ZERO);
        legs
    }

    /// `Player_UpdateBunnyEars`: the force from his motion relative to his body.
    fn update_bunny_ears(&mut self, env: &Env) {
        let angle = self.actor.world_rot.y.wrapping_sub(self.actor.shape_rot.y);
        let mut io = env.io.borrow_mut();
        let x = self.actor.speed_xz * -200.0 * cos_s(angle) * (io.rand.centered_float(2.0) + 10.0);
        let y = self.actor.speed_xz * 100.0 * sin_s(angle) * (io.rand.centered_float(2.0) + 10.0);
        self.bunny_ears.update([x as i32 as i16, y as i32 as i16]);
    }

    fn run_action(&mut self, env: &Env) {
        match self.action {
            Action::StandingStill => self.action_idle(env),
            Action::Cutscene => self.action_cs_action(env),
            Action::Run => self.action_80842180(env),
            Action::Turn => self.action_turn_in_place(env),
            Action::Roll => self.action_roll(env),
            Action::SlideOnSlope => self.action_slide_on_slope(env),
            Action::Midair => self.action_8084411c(env),
            Action::JumpSlash => self.action_80844af4(env),
            Action::BlueWarpArrive => self.action_blue_warp_arrive(env),
            Action::TimeTravelEnd => self.action_time_travel_end(env),
            Action::Ride => self.action_8084cc98(env),
            Action::HookshotFly => self.action_hookshot_fly(env),
            Action::Dismount => self.action_8084d3e4(env),
            Action::Ocarina => self.action_8084e3c4(env),
            Action::CastSpell => self.action_808507f4(env),
            Action::FaroresWindAsk => self.action_8085063c(env),
            Action::FaroresWindArrive => self.action_farores_wind_arrive(env),
            Action::TryOpeningDoor => {
                self.action_handler_1(env);
            }
            Action::StartWarpSongArrive => self.action_start_warp_song_arrive(env),
            Action::WaitForCutscene => self.action_wait_for_cutscene(env),
            Action::ExitGrotto => self.action_exit_grotto(env),
            Action::Hang => self.action_8084bbe4(env),
            Action::ClimbUp => self.action_8084bdfc(env),
            Action::ClimbLedge => self.action_80845668(env),
            Action::TargetIdle => self.action_80840450(env),
            Action::ParallelIdle => self.action_808407cc(env),
            Action::TargetRun => self.action_8084227c(env),
            Action::Sidestep => self.action_8084193c(env),
            Action::TargetBackwalk => self.action_808423ec(env),
            Action::TargetBackBrake => self.action_8084251c(env),
            Action::ParallelWalk => self.action_80840de4(env),
            Action::ParallelBackwalk => self.action_808414f8(env),
            Action::ParallelBackBrake => self.action_8084170c(env),
            Action::ParallelBackBrakeEnd => self.action_808417fc(env),
            Action::Attack => self.action_808502d0(env),
            Action::Swim => self.action_8084d610(env),
            Action::SwimMove => self.action_8084d84c(env),
            Action::SwimTarget => self.action_8084dab4(env),
            Action::Dive => self.action_8084dc48(env),
            Action::DiveJump => self.action_80844a44(env),
            Action::Surface => self.action_8084e1ec(env),
            Action::SwimIn => self.action_8084d7c4(env),
            Action::SwingBottle => self.action_swing_bottle(env),
            Action::Fishing => self.action_80850c68(env),
            Action::FishCaught => self.action_80850e84(env),
            Action::Drink => self.action_8084eac0(env),
            Action::FairyRelease => self.action_8084eed8(env),
            Action::BottleDrop => self.action_8084efc0(env),
            Action::ExitWalk => self.action_80845ca4(env),
            Action::VoidFall => self.action_8084f88c(env),
            Action::ItemPutAway => self.action_wait_for_put_away(env),
            Action::Climb => self.action_8084bf1c(env),
            Action::ClimbEnd => self.action_8084c5f8(env),
            Action::DoorOpen => self.action_80845ef8(env),
            Action::Talk => self.action_talk(env),
            Action::GetItem => self.action_8084e6d4(env),
            Action::Crawl => self.action_8084c760(env),
            Action::CrawlExit => self.action_8084c81c(env),
            Action::Damaged => self.action_8084370c(env),
            Action::KnockedDown => self.action_8084377c(env),
            Action::Down => self.action_80843954(env),
            Action::GetUp => self.action_80843a38(env),
            Action::Frozen => self.action_8084fb10(env),
            Action::Grabbed => self.action_8084f308(env),
            Action::Electrified => self.action_8084fbf4(env),
            Action::SwimDamaged => self.action_8084e30c(env),
            Action::Dying => self.action_80843cec(env),
            Action::DyingInWater => self.action_8084e368(env),
            Action::Guard => self.action_80843188(env),
            Action::GuardHit => self.action_808435c4(env),
            Action::Rebound => self.action_808505dc(env),
            Action::PushWait => self.action_8084b78c(env),
            Action::Push => self.action_8084b898(env),
            Action::Pull => self.action_8084b9e4(env),
            Action::FirstPerson => self.action_8084b1d8(env),
            Action::ShootingGallery => self.action_8084fa54(env),
            Action::ThrowNut => self.action_8084e604(env),
            Action::ExchangeItem => self.action_exchange_item(env),
            Action::BeanCheckWait => self.action_8084279c(env),
            Action::Lift => self.action_80846050(env),
            Action::HeavyLift => self.action_80846120(env),
            Action::SilverLift => self.action_80846260(env),
            Action::SilverThrow => self.action_80846358(env),
            Action::NoCarry => self.action_80846408(env),
            Action::PutDown => self.action_808464b0(env),
            Action::Throw => self.action_80846578(env),
            // The charged spin attack.
            Action::ChargeSpin => self.action_80844e68(env),
            Action::ChargeSpinWalk => self.action_80845000(env),
            Action::ChargeSpinSideWalk => self.action_80845308(env),
        }
    }

    /// `func_8083D6EC`: gravity and terminal velocity, sinking into sand, and the ripples and bubbles.
    fn func_8083D6EC(&mut self, env: &Env) {
        self.actor.min_velocity_y = -20.0;
        self.actor.gravity = self.regs.reg(68) as f32 / 100.0;
        // Sinking into sand or quicksand (func_8083816C's floors: FLOOR_TYPE_4, 7, 12): unk_6C4 the
        // depth, down by twice the speed's (the hover boots' doubling the other way round on
        // quicksand, the iron boots' 0.3), up towards its limit (FLOOR_TYPE_4's: at least 1300,
        // else 20000) by a fiftieth of what's left (at most 300; twice in the iron boots); pulling
        // Link down.
        if func_8083816C(self.s.floor_type) {
            let mut temp1 = self.linear_velocity.abs() * 20.0;
            let mut temp3 = 0.0f32;
            let temp2;
            if self.s.floor_type == FLOOR_TYPE_4 {
                temp2 = if self.unk_6C4 > 1300.0 { self.unk_6C4 } else { 1300.0 };
                if self.current_boots == PLAYER_BOOTS_HOVER {
                    temp1 += temp1;
                } else if self.current_boots == PLAYER_BOOTS_IRON {
                    temp1 *= 0.3;
                }
            } else {
                temp2 = 20000.0;
                if self.current_boots != PLAYER_BOOTS_HOVER {
                    temp1 += temp1;
                } else if self.s.floor_type == FLOOR_TYPE_7 || self.current_boots == PLAYER_BOOTS_IRON {
                    temp1 = 0.0;
                }
            }
            if self.current_boots != PLAYER_BOOTS_HOVER {
                temp3 = ((temp2 - self.unk_6C4) * 0.02).clamp(0.0, 300.0);
                if self.current_boots == PLAYER_BOOTS_IRON {
                    temp3 += temp3;
                }
            }
            self.unk_6C4 += temp3 - temp1;
            self.unk_6C4 = self.unk_6C4.clamp(0.0, temp2);
            self.actor.gravity -= self.unk_6C4 * 0.004;
        } else {
            self.unk_6C4 = 0.0;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_WATER != 0 {
            // Wading (less than 50 deep): a ripple each 15 the waist moves (at most 4 a frame), a
            // splash too running faster than 4 with the waist above the water.
            if self.actor.y_dist_to_water < 50.0 {
                let w = self.body_parts_pos[PLAYER_BODYPART_WAIST];
                let temp4 = ((w.x - self.unk_a88.x).abs() + (w.y - self.unk_a88.y).abs() + (w.z - self.unk_a88.z).abs()).min(4.0);
                self.unk_854 += temp4;
                if self.unk_854 > 15.0 {
                    self.unk_854 = 0.0;
                    {
                        let mut io = env.io.borrow_mut();
                        let x = io.rand.zero_one() * 10.0 + self.actor.world_pos.x;
                        let y = self.actor.world_pos.y + self.actor.y_dist_to_water;
                        let z = io.rand.zero_one() * 10.0 + self.actor.world_pos.z;
                        io.ss_col(env.col).g_ripple_spawn(Vec3::new(x, y, z), 100, 500, 0);
                    }
                    if self.linear_velocity > 4.0 && !self.func_808332B8() && self.actor.world_pos.y + self.actor.y_dist_to_water < w.y {
                        let scale = (self.linear_velocity.abs() * 50.0 + self.actor.y_dist_to_water * 5.0) as i32;
                        self.func_8083CFA8(env, 20.0, scale);
                    }
                }
            }
            // Deeper than 40: a bubble now and then (one in five frames still or rising), more
            // sinking fast (twice the fall's speed).
            if self.actor.y_dist_to_water > 40.0 {
                let mut io = env.io.borrow_mut();
                let mut num_bubbles = 0;
                if self.actor.velocity.y > -1.0 || self.grounded() {
                    if io.rand.zero_one() < 0.2 {
                        num_bubbles = 1;
                    }
                } else {
                    num_bubbles = (self.actor.velocity.y * -2.0) as i32;
                }
                for _ in 0..num_bubbles {
                    io.ss_col(env.col).bubble_spawn(self.actor.world_pos, 20.0, 10.0, 20.0, 0.13);
                }
            }
        }
    }

    /// `Player_ProcessControlStick`: stick processing, once per frame.
    fn process_control_stick(&mut self, env: &Env) {
        self.prev_control_stick_magnitude = self.s.stick_mag;
        self.prev_control_stick_angle = self.s.stick_angle;
        let (mag, ang) = stick_to_mag_angle(&self.input);
        self.s.stick_mag = mag;
        self.s.stick_angle = ang;
        self.s.stick_world_yaw = env.cam_input_yaw.wrapping_add(ang);
        self.control_stick_data_index = (self.control_stick_data_index + 1) % 4;
        let (v1, v0) = if self.s.stick_mag < 55.0 {
            (-1i8, -1i8)
        } else {
            (
                ((self.s.stick_angle.wrapping_add(0x2000) as u16) >> 9) as i8,
                (((self.s.stick_world_yaw.wrapping_sub(self.actor.shape_rot.y)).wrapping_add(0x2000) as u16) >> 14) as i8,
            )
        };
        self.control_stick_spin_angles[self.control_stick_data_index as usize] = v1;
        self.control_stick_directions[self.control_stick_data_index as usize] = v0;
    }

    fn stick_dir(&self) -> i8 {
        self.control_stick_directions[self.control_stick_data_index as usize]
    }

    // ================================================================================
    // Collision (Player_ProcessSceneCollision)

    /// `Player_PosVsWallLineTest`: line from Player's position (raised by `off.y`) to a point `off`
    /// ahead in facing space; walls only, one-sided.
    fn pos_vs_wall_line_test(&self, env: &Env, off: Vec3) -> Option<(Vec3, PolyId)> {
        let a = Vec3::new(self.actor.world_pos.x, self.actor.world_pos.y + off.y, self.actor.world_pos.z);
        let b = self.get_relative_position(self.actor.world_pos, off);
        env.col.entity_line_test(a, b, true, false, false, true)
    }

    /// `Player_GetRelativePosition`: `base` + `off` rotated by the facing yaw.
    fn get_relative_position(&self, base: Vec3, off: Vec3) -> Vec3 {
        let (c, s) = (cos_s(self.actor.shape_rot.y), sin_s(self.actor.shape_rot.y));
        Vec3::new(base.x + (off.x * c + off.z * s), base.y + off.y, base.z + (off.z * c - off.x * s))
    }

    /// `Player_ProcessSceneCollision`: Player's bg check and everything derived from the floor and wall.
    fn process_scene_collision(&mut self, env: &Env) {
        let col = env.col;
        let mut spc7 = 0u8;
        self.s.floor_property = self.floor_property;
        let (radius, wall_h, ceil_h) = if self.state2 & STATE2_18 != 0 {
            (10.0, 15.0, 30.0)
        } else {
            (self.age.wall_radius, 26.0, self.age.ceiling_check_height)
        };
        let all = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4 | UPDBGCHECKINFO_FLAG_5;
        let mut flags = if self.state1 & (STATE1_29 | STATE1_31) != 0 {
            if self.state1 & STATE1_31 != 0 {
                self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
                UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4 | UPDBGCHECKINFO_FLAG_5
            } else if self.state1 & STATE1_0 != 0 && (self.unk_A84 as i32 - self.actor.world_pos.y as i32) >= 100 {
                UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4 | UPDBGCHECKINFO_FLAG_5
            } else if self.state1 & STATE1_0 == 0 && matches!(self.action, Action::DoorOpen | Action::ExitWalk) {
                // Through a door (Player_Action_80845EF8, Player_Action_80845CA4): no walls.
                self.actor.bg_check_flags &= !(BGCHECKFLAG_WALL | BGCHECKFLAG_PLAYER_WALL_INTERACT);
                UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4 | UPDBGCHECKINFO_FLAG_5
            } else {
                all
            }
        } else {
            all
        };
        // PLAYER_STATE3_0.
        if self.state3 & (1 << 0) != 0 {
            flags &= !(UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2);
        }
        if flags & UPDBGCHECKINFO_FLAG_2 != 0 {
            self.state3 |= STATE3_4;
        }
        self.actor.update_bg_check_info(col, wall_h, radius, ceil_h, flags);
        // DynaPolyActor_UpdateCarriedActorRotY: a rotating platform turns Player's currentYaw too.
        self.current_yaw = self.current_yaw.wrapping_add(self.actor.carried_yaw);
        if self.actor.bg_check_flags & BGCHECKFLAG_CEILING != 0 {
            self.actor.velocity.y = 0.0;
        }
        self.s.floor_dist = self.actor.world_pos.y - self.actor.floor_height;
        self.s.conveyor_speed = 0;
        if let Some(fp) = self.actor.floor_poly {
            self.floor_property = col.floor_property(fp);
            self.prev_floor_sfx_offset = self.floor_sfx_offset;
            if self.actor.bg_check_flags & BGCHECKFLAG_WATER != 0 {
                self.floor_sfx_offset = if self.actor.y_dist_to_water < 20.0 { SURFACE_MATERIAL_WATER_SHALLOW } else { SURFACE_MATERIAL_WATER_DEEP };
            } else if self.state2 & STATE2_9 != 0 {
                self.floor_sfx_offset = SURFACE_MATERIAL_SAND;
            } else {
                // floorSfxOffset is a sfxType, but SurfaceType_GetSfxOffset returns a sfxId (the decomp's
                // note): NA_SE_PL_WALK_* - SFX_FLAG, the offset from NA_SE_PL_WALK_GROUND.
                self.floor_sfx_offset = env.audio.surface_sfx_id(col.sfx_type(fp));
            }
            if self.actor.category == ACTORCAT_PLAYER {
                self.sfx(PlayerSfx::CodeReverb(col.echo(fp) as i8));
                if self.actor.floor_bg_id == eng_collision::bgcheck::BGCHECK_SCENE {
                    // Environment_ChangeLightSetting(play, SurfaceType_GetLightSetting(..)).
                    self.play_requests.push(PlayRequest::ChangeLightSetting(col.light_setting(fp)));
                } else {
                    col.dyna.set_interact_flag(self.actor.floor_bg_id, eng_collision::dyna::DYNA_INTERACT_PLAYER_ABOVE);
                }
            }
            // The floor's current: water's while more than 20 deep (not in iron boots), a
            // conveyor floor's while standing on it (CONVEYOR_DIRECTION_TO_BINANG: 0x10000 / 64 a
            // step).
            self.s.conveyor_speed = col.conveyor_speed(fp);
            if self.s.conveyor_speed != 0 {
                self.s.is_floor_conveyor = col.is_floor_conveyor(fp);
                if (!self.s.is_floor_conveyor && self.actor.y_dist_to_water > 20.0 && self.current_boots != PLAYER_BOOTS_IRON) || (self.s.is_floor_conveyor && self.grounded()) {
                    self.s.conveyor_yaw = (col.conveyor_direction(fp) * (0x10000 / 64)) as u16 as i16;
                } else {
                    self.s.conveyor_speed = 0;
                }
            }
        }
        let floor = self.actor.floor_poly;
        self.handle_exits_and_voids(env, floor);

        self.actor.bg_check_flags &= !BGCHECKFLAG_PLAYER_WALL_INTERACT;
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            let probe = Vec3::new(0.0, 18.0, self.age.wall_radius + 10.0);
            if self.state2 & STATE2_18 == 0 {
                if let Some((_, poly)) = self.pos_vs_wall_line_test(env, probe) {
                    self.actor.bg_check_flags |= BGCHECKFLAG_PLAYER_WALL_INTERACT;
                    if self.actor.wall_poly != Some(poly) {
                        self.actor.wall_poly = Some(poly);
                        let n = col.poly(poly).normal;
                        self.actor.wall_yaw = atan2_s(n[2] as f32, n[0] as f32);
                    }
                }
            }
            let wall_back = self.actor.wall_yaw.wrapping_add(-0x8000i32 as i16);
            let sp9a = self.actor.shape_rot.y.wrapping_sub(wall_back);
            self.s.wall_flags = self.actor.wall_poly.map(|w| col.wall_flags(w)).unwrap_or(0);
            self.s.wall_facing_diff = abs16(sp9a);
            let sp9a = self.current_yaw.wrapping_sub(wall_back);
            self.s.wall_move_diff = abs16(sp9a);
            let k = self.s.wall_move_diff as f32 * 0.00008;
            let rsl = self.regs.run_speed_limit();
            if !self.grounded() || k >= 1.0 {
                self.unk_880 = rsl;
            } else {
                self.unk_880 = (rsl * k).max(0.1);
            }
            if self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && self.s.wall_facing_diff < 0x3000 {
                if let Some(wp) = self.actor.wall_poly {
                    spc7 = self.wall_height_class(env, wp, probe);
                }
            }
        } else {
            self.unk_880 = self.regs.run_speed_limit();
            self.ledge_climb_delay_timer = 0;
            self.wall_height = 0.0;
        }
        if spc7 == self.ledge_climb_type {
            if self.linear_velocity != 0.0 && self.ledge_climb_delay_timer < 100 {
                self.ledge_climb_delay_timer += 1;
            }
        } else {
            self.ledge_climb_type = spc7;
            self.ledge_climb_delay_timer = 0;
        }

        if self.grounded() {
            self.s.floor_type = self.actor.floor_poly.map(|p| col.floor_type(p)).unwrap_or(0);
            if !self.update_hover_boots() {
                if self.actor.floor_bg_id != eng_collision::bgcheck::BGCHECK_SCENE {
                    // DynaPoly_SetPlayerOnTop.
                    col.dyna.set_interact_flag(self.actor.floor_bg_id, eng_collision::dyna::DYNA_INTERACT_PLAYER_ON_TOP);
                }
                if let Some(fp) = self.actor.floor_poly {
                    let n = col.poly_normal(fp);
                    let inv_ny = 1.0 / n.y;
                    let (s, c) = (sin_s(self.current_yaw), cos_s(self.current_yaw));
                    self.floor_pitch = atan2_s(1.0, (-(n.x * s) - (n.z * c)) * inv_ny);
                    self.floor_pitch_alt = atan2_s(1.0, (-(n.x * c) - (n.z * s)) * inv_ny);
                    let (s, c) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
                    self.s.facing_slope = atan2_s(1.0, (-(n.x * s) - (n.z * c)) * inv_ny);
                    self.handle_slopes(env, fp);
                }
            }
        } else {
            self.update_hover_boots();
        }
        if self.prev_floor_type == self.s.floor_type {
            self.floor_type_timer = self.floor_type_timer.saturating_add(1);
        } else {
            self.prev_floor_type = self.s.floor_type;
            self.floor_type_timer = 0;
        }
    }

    /// The wall-top probe in `Player_ProcessSceneCollision`: sets `wallHeight` and returns the climb class
    /// (`spC7`: 1 step, 2..4 increasingly tall ledges).
    fn wall_height_class(&mut self, env: &Env, wp: PolyId, probe: Vec3) -> u8 {
        let col = env.col;
        let wall = col.poly(wp);
        if abs16(wall.normal[1]) >= 600 {
            return 0;
        }
        let n = col.poly_normal(wp);
        self.wall_distance = udist_plane_to_pos(n, wall.dist as f32, self.actor.world_pos);
        let k = self.wall_distance + 10.0;
        let top_probe = Vec3::new(self.actor.world_pos.x - k * n.x, self.actor.world_pos.y + self.age.wall_probe_height, self.actor.world_pos.z - k * n.z);
        let (top, ground) = col.entity_raycast_down(top_probe);
        self.wall_height = top - self.actor.world_pos.y;
        let ceiling = col
            .check_ceiling(eng_collision::bgcheck::IGNORE_ENTITY, self.actor.world_pos, (top - self.actor.world_pos.y) + 20.0)
            .is_some();
        if self.wall_height < 18.0 || ceiling {
            self.wall_height = 399.96002;
            return 0;
        }
        let probe2 = Vec3::new(probe.x, (top + 5.0) - self.actor.world_pos.y, probe.z);
        if let Some((_, p2)) = self.pos_vs_wall_line_test(env, probe2) {
            let n2 = col.poly(p2).normal;
            let d = self.actor.wall_yaw.wrapping_sub(atan2_s(n2[2] as f32, n2[0] as f32));
            if abs16(d) < 0x4000 && col.wall_flags(p2) & WALL_FLAG_1 == 0 {
                self.wall_height = 399.96002;
                return 0;
            }
        }
        if col.wall_flags(wp) & WALL_FLAG_0 != 0 {
            return 0;
        }
        if self.age.unk_1C <= self.wall_height {
            let steep = ground.map(|g| abs16(col.poly(g).normal[1]) > 28000).unwrap_or(false);
            if steep {
                if self.age.unk_14 <= self.wall_height {
                    4
                } else if self.age.unk_18 <= self.wall_height {
                    3
                } else {
                    2
                }
            } else {
                0
            }
        } else {
            1
        }
    }

    /// `Player_UpdateHoverBoots`: hover boots bookkeeping; returns true when airborne.
    fn update_hover_boots(&mut self) -> bool {
        if self.current_boots == PLAYER_BOOTS_HOVER && self.hover_boots_timer != 0 {
            self.hover_boots_timer -= 1;
        } else {
            self.hover_boots_timer = 0;
        }
        let can_hover_on_ground = self.current_boots == PLAYER_BOOTS_HOVER
            && (self.actor.y_dist_to_water >= 0.0 || (2..=3).contains(&self.s.floor_type) || func_8083816C(self.s.floor_type));
        if can_hover_on_ground && self.grounded() && self.hover_boots_timer != 0 {
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        }
        if self.grounded() {
            if !can_hover_on_ground {
                self.hover_boots_timer = 19;
            }
            return false;
        }
        self.s.floor_type = 0;
        self.floor_pitch = 0;
        self.floor_pitch_alt = 0;
        self.s.facing_slope = 0;
        true
    }

    /// `func_8083AA10`: leaving the ground. Starts an auto-jump off a ledge when running
    /// forward fast, otherwise a fall or a ledge grab.
    fn func_8083AA10(&mut self, env: &Env) {
        let data = env.data;
        self.fall_distance = self.fall_start_height.wrapping_sub(self.actor.world_pos.y as i32 as i16);
        if self.state1 & (STATE1_27 | STATE1_29) == 0 && !self.grounded() {
            if self.func_80838FB8(env) {
                return;
            }
            if self.s.floor_property == FLOOR_PROPERTY_8 {
                self.actor.world_pos.x = self.actor.prev_pos.x;
                self.actor.world_pos.z = self.actor.prev_pos.z;
                return;
            }
            if self.state3 & STATE3_1 == 0 && self.skel.move_flags & 0x80 == 0 && self.action != Action::Midair && self.action != Action::DiveJump {
                if self.s.floor_property == FLOOR_PROPERTY_7 || self.melee_weapon_state != 0 {
                    self.actor.world_pos = self.actor.prev_pos;
                    self.zero_speed_xz();
                    return;
                }
                if self.hover_boots_timer != 0 {
                    self.actor.velocity.y = 1.0;
                    self.s.floor_property = FLOOR_PROPERTY_9;
                    return;
                }
                let sp5c = self.current_yaw.wrapping_sub(self.actor.shape_rot.y);
                self.setup_action(data, Action::Midair, 1);
                self.func_80832440();
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_LEAVE != 0
                    && self.state1 & STATE1_27 == 0
                    && self.s.floor_property != FLOOR_PROPERTY_6
                    && self.s.floor_property != FLOOR_PROPERTY_9
                    && self.s.floor_dist > 20.0
                    && self.melee_weapon_state == 0
                    && abs16(sp5c) < 0x2000
                    && self.linear_velocity > 3.0
                {
                    // A diving board over water more than 50 deeper than the floor 100 ahead.
                    if self.s.floor_property == FLOOR_PROPERTY_11 && self.state1 & STATE1_11 == 0 {
                        let ahead = self.get_relative_position(self.actor.world_pos, Vec3::new(0.0, 0.0, 100.0));
                        let sp40 = self.func_8083973C(env, Vec3::new(0.0, 0.0, 100.0));
                        if let Some(water_surface_y) = env.col.water_surface_all_hack(ahead.x, self.actor.world_pos.y, ahead.z, env.col.water_room)
                            && water_surface_y - sp40 > 50.0
                        {
                            // func_808389E8.
                            let a = data.anim("link_normal_run_jump_water_fall");
                            self.func_80838940(data, Some(a), 6.0, NA_SE_VO_LI_SWORD_N);
                            self.setup_action(data, Action::DiveJump, 0);
                            return;
                        }
                    }
                    self.func_8083A4A8(data);
                    return;
                }
                if self.s.floor_property == FLOOR_PROPERTY_9 || self.s.floor_dist <= self.age.ledge_grab_min_drop || !self.func_8083A6AC(env) {
                    let a = data.anim("link_normal_landing_wait");
                    self.skel.play_loop(data, a);
                }
            }
        } else {
            self.fall_start_height = self.actor.world_pos.y as i32 as i16;
        }
    }

    /// `func_8083A6AC`: grab the ledge Player just walked off: a line back towards the previous
    /// position finds the cliff face, and Player hangs from its top (`func_8083A5C4`).
    fn func_8083A6AC(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.actor.y_dist_to_water < -80.0 && abs16(self.floor_pitch) < 2730 && abs16(self.floor_pitch_alt) < 2730 {
            let d = Vec3::new(self.actor.prev_pos.x - self.actor.world_pos.x, 0.0, self.actor.prev_pos.z - self.actor.world_pos.z);
            let len = (d.x * d.x + d.z * d.z).sqrt();
            let k = if len != 0.0 { 5.0 / len } else { 0.0 };
            let b = Vec3::new(self.actor.prev_pos.x + d.x * k, self.actor.world_pos.y, self.actor.prev_pos.z + d.z * k);
            if let Some((_, poly)) = env.col.entity_line_test(self.actor.world_pos, b, true, false, false, true)
                && abs16(env.col.poly(poly).normal[1]) < 600
            {
                let n = env.col.poly_normal(poly);
                let sp54 = udist_plane_to_pos(n, env.col.poly(poly).dist as f32, self.actor.world_pos);
                let climbable = self.s.floor_property == FLOOR_PROPERTY_6 || env.col.wall_flags(poly) & WALL_FLAG_3 != 0;
                let anim = if climbable { data.anim("link_normal_Fclimb_startB") } else { data.anim("link_normal_fall") };
                self.func_8083A5C4(data, env, poly, sp54, anim);
                if climbable {
                    // Down onto a climbable wall below the edge.
                    self.setup_wait_for_put_away(data, env, A74::ClimbStart);
                    self.current_yaw = self.current_yaw.wrapping_add(i16::MIN);
                    self.actor.shape_rot.y = self.current_yaw;
                    self.state1 |= STATE1_21;
                    self.start_anim_movement(0x9F);
                    self.action_var2 = -1;
                    self.action_var1 = 1;
                } else {
                    self.state1 |= STATE1_13;
                    self.state1 &= !STATE1_17;
                }
                self.play_sfx(NA_SE_PL_SLIPDOWN);
                self.play_voice_sfx(NA_SE_VO_LI_HANG);
                return true;
            }
        }
        false
    }

    /// `func_8083A5C4`: start hanging from the top edge of `wall`, `dist` away from its plane.
    fn func_8083A5C4(&mut self, data: &GameData, env: &Env, wall: PolyId, dist: f32, anim: AnimId) {
        let n = env.col.poly_normal(wall);
        self.setup_action(data, Action::Hang, 0);
        self.func_80832564(data);
        self.skel.play_once(data, anim);
        self.actor.world_pos.x -= (dist + 1.0) * n.x;
        self.actor.world_pos.z -= (dist + 1.0) * n.z;
        self.current_yaw = atan2_s(n.z, n.x);
        self.actor.shape_rot.y = self.current_yaw;
        self.func_80832224();
        self.reset_anim_movement();
    }

    /// `func_80832224`.
    fn func_80832224(&mut self) {
        self.zero_speed_xz();
        self.unk_6AD = 0;
    }

    /// `Player_ApplyAnimMovementScaledByAge`: apply the root motion accumulated so far to the actor (`flags` 1: x/z,
    /// 2: y, 4: y unscaled), then fold the root yaw into the facing.
    fn apply_anim_movement_scaled_by_age(&mut self, flags: u16) {
        self.skel.move_flags = flags;
        self.skel.prev_transl = self.skel.base_transl;
        let mut pos = self.skel.update_translation(self.actor.shape_rot.y);
        if flags & 1 != 0 {
            if !self.adult {
                pos.x *= 0.64;
                pos.z *= 0.64;
            }
            self.actor.world_pos.x += pos.x * self.actor.scale.x;
            self.actor.world_pos.z += pos.z * self.actor.scale.z;
        }
        if flags & 2 != 0 {
            if flags & 4 == 0 {
                pos.y *= self.age.translation_scale;
            }
            self.actor.world_pos.y += pos.y * self.actor.scale.y;
        }
        self.apply_yaw_from_anim();
    }

    /// `func_80837B60`: bake the whole root offset (the hanging body) into the position.
    fn func_80837B60(&mut self) {
        self.skel.prev_transl = self.skel.joint[0];
        self.apply_anim_movement_scaled_by_age(3);
    }

    /// `func_80837B9C`: let go and fall.
    fn func_80837B9C(&mut self, data: &GameData) {
        self.setup_action(data, Action::Midair, 0);
        let a = data.anim("link_normal_landing_wait");
        self.skel.play_loop(data, a);
        self.action_var2 = 1;
        if self.unk_6AD != 3 {
            self.unk_6AD = 0;
        }
    }

    /// `Player_Action_8084BBE4`: hanging from a ledge. Any stick direction climbs up; A lets go.
    fn action_8084bbe4(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_6;
        let fall = data.anim("link_normal_fall");
        if self.skel.update(data) {
            let anim = if self.action_var1 > 0 { data.anim("link_normal_fall_wait") } else { self.anim(data, group::HANG_WAIT) };
            self.skel.play_loop(data, anim);
        } else if self.action_var1 == 0 {
            let f = if self.skel.animation == fall { 11.0 } else { 1.0 };
            if self.skel.on_frame(f) {
                self.play_floor_sfx(NA_SE_PL_WALK_GROUND);
                self.action_var1 = if self.skel.animation == fall { 1 } else { -1 };
            }
        }
        scaled_step_to_s(&mut self.actor.shape_rot.y, self.current_yaw, 0x800);
        if self.action_var1 != 0 {
            if self.control_stick_spin_angles[self.control_stick_data_index as usize] >= 0 {
                let anim = if self.action_var1 > 0 { self.anim(data, group::HANG_CLIMB_UP) } else { self.anim(data, group::HANG_GRAB_CLIMB_UP) };
                self.func_8083A9B8(data, anim);
                return;
            }
            // Feet touching a floor let go too.
            if self.input.cur.held(BTN_A) || self.actor.shape_feet_floor_flag != 0 {
                self.func_80837B60();
                self.linear_velocity = if self.action_var1 < 0 { -0.8 } else { 0.8 };
                self.func_80837B9C(data);
                self.state1 &= !(STATE1_13 | STATE1_14);
            }
        }
    }

    /// `func_8083A9B8`: start climbing up from the hang.
    fn func_8083A9B8(&mut self, data: &GameData, anim: AnimId) {
        self.setup_action(data, Action::ClimbUp, 0);
        self.skel.play_once_set_speed(data, anim, 1.3);
    }

    /// `Player_Action_8084BDFC`: climbing up; at the end the animation's x/z root motion is applied
    /// and Player stands on the ledge.
    fn action_8084bdfc(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_6;
        if self.skel.update(data) {
            self.apply_anim_movement_scaled_by_age(1);
            self.func_8083C0E8(data);
            return;
        }
        if self.skel.on_frame(self.skel.end_frame - 6.0) {
            self.play_landing_sfx();
        } else if self.skel.on_frame(self.skel.end_frame - 34.0) {
            self.state1 &= !(STATE1_13 | STATE1_14);
            self.play_sfx(NA_SE_PL_CLIMB_CLIFF);
            self.play_voice_sfx(NA_SE_VO_LI_CLIMB_END);
        }
    }

    /// `Player_ActionHandler_12` (interrupt 12): climb onto the wall in front when it's ledge height
    /// (`ledgeClimbType` ≥ 2) after pushing into it for 6 frames or on A; hop up a low step
    /// (`ledgeClimbType` = 1) after 3 frames.
    fn action_handler_12(&mut self, env: &Env) -> bool {
        let data = env.data;
        let swimming = self.state1 & STATE1_27 != 0;
        if self.state1 & STATE1_11 == 0 && self.ledge_climb_type >= 2 && (!swimming || self.age.unk_14 > self.wall_height) {
            if self.func_808332B8() {
                // (The C also tests currentBoots here, which func_808332B8 has ruled out.)
                if self.actor.y_dist_to_water < 50.0 {
                    if self.ledge_climb_type < 2 || self.wall_height > self.age.unk_10 {
                        return false;
                    }
                } else {
                    return false;
                }
            } else if !self.grounded() || (self.age.unk_14 <= self.wall_height && swimming) {
                return false;
            }
            // The WALL_FLAG_6 prompt case applies to dynamic collision only (wallBgId != BGCHECK_SCENE).
            if self.ledge_climb_delay_timer >= 6 || self.input.press.held(BTN_A) {
                self.setup_action(data, Action::ClimbLedge, 0);
                self.state1 |= STATE1_18;
                let mut sp34 = self.wall_height;
                let anim;
                if self.age.unk_14 <= sp34 {
                    anim = data.anim("link_normal_250jump_start");
                    self.linear_velocity = 1.0;
                } else {
                    let n = self.actor.wall_poly.map(|w| env.col.poly_normal(w)).unwrap_or(Vec3::ZERO);
                    let sp24 = self.wall_distance + 0.5;
                    self.state1 |= STATE1_14;
                    let k = self.age.translation_scale;
                    if self.func_808332B8() {
                        anim = data.anim("link_swimer_swim_15step_up");
                        sp34 -= 60.0 * k;
                        self.state1 &= !STATE1_27;
                    } else if self.age.unk_18 <= sp34 {
                        anim = data.anim("link_normal_150step_up");
                        sp34 -= 59.0 * k;
                    } else {
                        anim = data.anim("link_normal_100step_up");
                        sp34 -= 41.0 * k;
                    }
                    self.actor.shape_y_offset -= sp34 * 100.0;
                    self.actor.world_pos.x -= sp24 * n.x;
                    self.actor.world_pos.y += self.wall_height;
                    self.actor.world_pos.z -= sp24 * n.z;
                    self.func_80832224();
                }
                self.actor.bg_check_flags |= BGCHECKFLAG_GROUND;
                self.skel.play_once_set_speed(data, anim, 1.3);
                self.skel.disable_queue();
                self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
                self.actor.shape_rot.y = self.current_yaw;
                return true;
            }
        } else if self.grounded() && self.ledge_climb_type == 1 && self.ledge_climb_delay_timer >= 3 {
            // func_808389E8: hop up a low step.
            let vy = self.wall_height * 0.08 + 5.5;
            let a = data.anim("link_normal_jump");
            self.func_80838940(data, Some(a), vy, NA_SE_VO_LI_SWORD_N);
            self.linear_velocity = 2.5;
            return true;
        }
        false
    }

    // ================================================================================
    // Climbing (ladders, vines and climbable walls)

    /// `Player_SetupWaitForPutAway`: the action `f` once the held item is put away (`Player_Action_WaitForPutAway`).
    fn setup_wait_for_put_away(&mut self, data: &GameData, env: &Env, f: A74) -> bool {
        let _ = env;
        self.func_a74 = Some(f);
        self.setup_action(data, Action::ItemPutAway, 0);
        self.state2 |= STATE2_6;
        self.put_away_held_item(data)
    }

    /// `Player_PutAwayHeldItem`: put a held item away (`Player_UseItem(ITEM_NONE)`).
    pub(crate) fn put_away_held_item(&mut self, data: &GameData) -> bool {
        if self.held_item_ap >= data.items.ap("FISHING_POLE") {
            self.use_item(data, oot_game::item::ITEM_NONE);
            true
        } else {
            false
        }
    }

    /// `Player_Action_WaitForPutAway`: the item change plays; when it's done (or there was none), the
    /// pending action.
    fn action_wait_for_put_away(&mut self, env: &Env) {
        self.state2 |= STATE2_5 | STATE2_6;
        self.skel.update(env.data);
        // Carrying an actor with no item to get runs the pending action at once: the carry's
        // upper action always returns true while it holds the actor.
        if (self.state1 & STATE1_11 != 0 && self.held_actor.is_some() && self.get_item_id == oot_game::item::GI_NONE) || !self.update_upper_body(env) {
            match self.func_a74 {
                Some(A74::ClimbStart) => self.func_8083A3B0(env.data),
                Some(A74::Talk) => self.setup_talk(env.data),
                Some(A74::GetItem) => self.func_8083A434(env.data),
                Some(A74::Crawl) => self.func_8083A40C(env.data),
                Some(A74::PushWait) => self.func_8083A388(env.data),
                Some(A74::Lift) => self.func_8083a0f4(env),
                Some(A74::Ride) => self.func_8083a360(env.data),
                None => {}
            }
        }
    }

    // ================================================================================
    // Riding a horse (`Player_ActionHandler_3`, `Player_Action_8084CC98`, `Player_Action_8084D3E4`)

    /// `func_8083A360`: riding (`Player_Action_8084CC98`), keeping the animation's movement.
    fn func_8083a360(&mut self, data: &GameData) {
        self.setup_action_preserve_anim_movement(data, Action::Ride, 0);
    }

    /// `Player_ActionHandler_3` (interrupt 3): with a horse offering itself (`rideActor`,
    /// `Actor_SetRideActor`), A mounts it from its side (`D_80854578`'s offsets from its
    /// `riderPos`): `Actor_MountHorse`, `link_uma_left_up` or `_right_up` moving Link up
    /// (`unk_878` eased in), riding once anything in hand is put away.
    fn action_handler_3(&mut self, env: &Env) -> bool {
        let Some(h) = self.ride_actor else { return false };
        if !self.input.press.held(BTN_A) {
            return false;
        }
        let Some(horse) = crate::en_horse::ridden(env.actors, h) else { return false };
        let (hpos, hyaw, rider) = (horse.actor.world_pos, horse.actor.shape_rot.y, horse.rider_pos);
        let data = env.data;
        let sp38 = cos_s(hyaw);
        let sp34 = sin_s(hyaw);
        self.setup_wait_for_put_away(data, env, A74::Ride);
        self.state1 |= STATE1_23;
        self.actor.bg_check_flags &= !BGCHECKFLAG_WATER;
        let (anim, unk_04, unk_08) = D_80854578[if self.mount_side < 0 { 0 } else { 1 }];
        self.actor.world_pos.x = hpos.x + rider.x + ((unk_04 * sp38) + (unk_08 * sp34));
        self.actor.world_pos.z = hpos.z + rider.z + ((unk_08 * sp38) - (unk_04 * sp34));
        self.unk_878 = hpos.y - self.actor.world_pos.y;
        self.current_yaw = hyaw;
        self.actor.shape_rot.y = hyaw;
        // Actor_MountHorse: rideActor, PLAYER_STATE1_23 (above), the horse's child.
        self.play_requests.push(PlayRequest::HorseChild { horse: h, mounted: true });
        self.skel.play_once(data, data.anim(anim));
        // ANIM_FLAG_UPDATE_XZ | _UPDATE_Y | _ENABLE_MOVEMENT | _ADJUST_STARTING_POS |
        // _OVERRIDE_MOVEMENT.
        self.start_anim_movement(0x9B);
        self.actor.parent = Some(h);
        self.func_80832224();
        self.play_requests.push(PlayRequest::DisableLens);
        true
    }

    /// `func_8084C89C`: whether Link can get off on side `side` (0 the horse's left, 1 its right):
    /// the floor 40 out within 20 of the horse's height, and no wall 60 out 20 up or 20 down. With
    /// the floor's height.
    fn func_8084c89c(&self, env: &Env, horse_y: f32, side: usize) -> (bool, f32) {
        let sp50 = horse_y + 20.0;
        let sp4c = horse_y - 20.0;
        let y = self.func_8083973C(env, D_808548FC[side]);
        let ok = sp4c < y && y < sp50 && self.pos_vs_wall_line_test(env, D_80854914[side]).is_none() && self.pos_vs_wall_line_test(env, D_8085492C[side]).is_none();
        (ok, y)
    }

    /// `func_8084C9BC`: getting off. On his side, else the other (`mountSide` turned), where he
    /// can (`func_8084C89C`); the horse standing (`EN_HORSE_CHECK_4`, "Down" on A,
    /// `PLAYER_STATE2_22`) or asking him off (`EN_HORSE_CHECK_1`, `ENHORSE_FLAG_6`): the horse's
    /// `child` cleared and `Player_Action_8084D3E4` with `link_uma_left_down` or `_right_down`.
    fn func_8084c9bc(&mut self, env: &Env) -> bool {
        let Some(h) = self.ride_actor else { return false };
        let Some(horse) = crate::en_horse::ridden(env.actors, h) else { return false };
        let (hy, check1, check4) = (horse.actor.world_pos.y, horse.state_flags & crate::en_horse::ENHORSE_FLAG_6 != 0, horse.check_4());
        let data = env.data;
        if self.action_var2 < 0 {
            self.action_var2 = 99;
            return false;
        }
        let mut sp38 = if self.mount_side < 0 { 0 } else { 1 };
        let (ok, mut sp34) = self.func_8084c89c(env, hy, sp38);
        if !ok {
            sp38 ^= 1;
            let (ok2, y2) = self.func_8084c89c(env, hy, sp38);
            sp34 = y2;
            if !ok2 {
                return false;
            }
            self.mount_side = -self.mount_side;
        }
        let transition_off = env.io.borrow().transition.mode == oot_game::transition::TRANS_MODE_OFF;
        if env.cs_state == oot_game::cutscene::CS_STATE_IDLE && transition_off && (check1 || check4) {
            self.state2 |= STATE2_22;
            if check1 || (check4 && self.input.press.held(BTN_A)) {
                self.play_requests.push(PlayRequest::HorseChild { horse: h, mounted: false });
                self.setup_action_preserve_anim_movement(data, Action::Dismount, 0);
                self.unk_878 = sp34 - hy;
                let a = if self.mount_side < 0 { "link_uma_left_down" } else { "link_uma_right_down" };
                self.skel.play_once(data, data.anim(a));
                return true;
            }
        }
        false
    }

    /// `func_8084CBF4`: from frame `arg2` on, `unk_878` eased into Link's height, `arg1` a frame.
    fn func_8084cbf4(&mut self, arg1: f32, arg2: f32) {
        if self.unk_878 != 0.0 && arg2 <= self.skel.cur_frame {
            let temp = if arg1 < self.unk_878.abs() { (if self.unk_878 >= 0.0 { 1.0 } else { -1.0 }) * arg1 } else { self.unk_878 };
            self.actor.world_pos.y += temp;
            self.unk_878 -= temp;
        }
    }

    /// `Player_Action_HookshotFly`: `link_hook_fly_start`, then `_wait` looping; Link moved by his
    /// velocity (the hook sets it each frame: the step to it). Once the hook is back on the
    /// hookshot (`func_80834FBC`), he lands: the floor's collision, down to the floor by at most
    /// 20, level, a speed of 1, `func_80837B9C` (standing or falling on), `PLAYER_STATE1_2`. Until
    /// then, past the start's fourth frame, no gravity and his pitch turned to the flight's (0x800
    /// a frame).
    fn action_hookshot_fly(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        if self.skel.update(data) {
            self.skel.play_loop(data, data.anim("link_hook_fly_wait"));
        }
        self.actor.world_pos += self.actor.velocity;
        if self.func_80834fbc() {
            self.actor.prev_pos = self.actor.world_pos;
            self.process_scene_collision(env);
            let temp = (self.actor.world_pos.y - self.actor.floor_height).min(20.0);
            self.actor.world_rot.x = 0;
            self.actor.shape_rot.x = 0;
            self.actor.world_pos.y -= temp;
            self.linear_velocity = 1.0;
            self.actor.velocity.y = 0.0;
            self.func_80837B9C(data);
            self.state2 &= !STATE2_10;
            self.actor.bg_check_flags |= BGCHECKFLAG_GROUND;
            self.state1 |= STATE1_2;
        } else if self.skel.animation != data.anim("link_hook_fly_start") || 4.0 <= self.skel.cur_frame {
            self.actor.gravity = 0.0;
            scaled_step_to_s(&mut self.actor.shape_rot.x, self.actor.world_rot.x, 0x800);
            self.request_rumble(100, 2, 100);
        }
    }

    /// `Player_Action_8084CC98`: riding. The mount plays (`av2.actionVar2` 0: the climb's and the
    /// sitting's sounds, the horse camera on its frame), then Link follows the horse:
    /// - his animation by the horse's (`D_80854944`: stop, stand, walk, slow run, fast run, the
    ///   jumps, at the horse's frame; standing, `link_uma_wait_1` to `_3` at random, the pats);
    /// - at its `riderPos` 27 down, facing its way, the horse camera asked for each frame;
    /// - the lash (`av1.actionVar1`) when the horse is spurred (`ENHORSE_FLAG_8`: the run's
    ///   `_muti` on the upper body) or brought to a stop from standing (`ENHORSE_FLAG_9`:
    ///   `link_uma_stop_muti` on the whole body);
    /// - talking (standing), the upper body's items (the bow's aim), first person, getting off
    ///   (`func_8084C9BC`), the C buttons (`Player_ActionHandler_13`).
    fn action_8084cc98(&mut self, env: &Env) {
        let data = env.data;
        let Some(h) = self.ride_actor else { return };
        let Some(horse) = crate::en_horse::ridden(env.actors, h) else { return };
        let (h_anim, h_frame, h_pos, h_rider, h_yaw, h_speed, h_flags) =
            (horse.animation_idx, horse.cur_frame, horse.actor.world_pos, horse.rider_pos, horse.actor.shape_rot.y, horse.actor.speed_xz, horse.state_flags);
        self.state2 |= STATE2_6;
        self.func_8084cbf4(1.0, 10.0);
        if self.action_var2 == 0 {
            if self.skel.update(data) {
                self.skel.animation = data.anim("link_uma_wait_1");
                self.action_var2 = 99;
                return;
            }
            let arr = D_80854998[if self.mount_side < 0 { 0 } else { 1 }];
            if self.skel.on_frame(arr[0] as f32) {
                self.play_sfx(NA_SE_PL_CLIMB_CLIFF);
                return;
            }
            if self.skel.on_frame(arr[1] as f32) {
                self.play_requests.push(PlayRequest::HorseCameraSetting);
                self.play_sfx(NA_SE_PL_SIT_ON_HORSE);
            }
            return;
        }
        self.play_requests.push(PlayRequest::HorseCameraSetting);
        self.skel.prev_transl = D_8085499C;
        if h_anim != self.action_var2 as i32 && (h_anim >= 2 || self.action_var2 >= 2) {
            self.action_var2 = h_anim as i16;
            if self.action_var2 < 2 {
                let rand = self.rand_zero_one();
                self.action_var2 = 1;
                let temp = if rand < 0.1 {
                    2
                } else if rand < 0.2 {
                    1
                } else {
                    0
                };
                self.skel.play_once(data, data.anim(D_8085498C[temp]));
            } else {
                if let Some(a) = D_80854944[(self.action_var2 - 2) as usize] {
                    self.skel.animation = data.anim(a);
                }
                self.skel.set_morph(8.0);
                if self.action_var2 < 4 {
                    self.func_80834644(data);
                    self.action_var1 = 0;
                }
            }
        }
        if self.action_var2 == 1 {
            if self.s.item_action != 0 || self.is_talking() {
                self.skel.play_once(data, data.anim("link_uma_wait_3"));
            } else if self.skel.update(data) {
                self.action_var2 = 99;
            } else if self.skel.animation == data.anim("link_uma_wait_1") {
                self.process_anim_sfx_list(&D_808549A4);
            }
        } else {
            self.skel.cur_frame = h_frame;
            self.skel.animate_frame(data);
        }
        // AnimTaskQueue_AddCopy(play, limbCount, morphTable, jointTable).
        self.skel.copy_joint_to_morph();

        if env.cs_state != oot_game::cutscene::CS_STATE_IDLE || self.cs_mode != 0 {
            // PLAYER_CSACTION_7.
            if self.cs_mode == 7 {
                self.cs_mode = 0;
            }
            self.unk_6AD = 0;
            self.action_var1 = 0;
        } else if self.action_var2 < 2 || self.action_var2 >= 4 {
            self.s.item_action = self.update_upper_body(env) as i32;
            if self.s.item_action != 0 {
                self.action_var1 = 0;
            }
        }

        self.actor.world_pos.x = h_pos.x + h_rider.x;
        self.actor.world_pos.y = (h_pos.y + h_rider.y) - 27.0;
        self.actor.world_pos.z = h_pos.z + h_rider.z;
        self.current_yaw = h_yaw;
        self.actor.shape_rot.y = h_yaw;

        if self.cs_mode != 0 || (!self.is_talking() && (h_speed != 0.0 || !self.action_handler_talk(env)) && !self.action_handler_roll(env)) {
            if self.s.item_action == 0 {
                if self.action_var1 != 0 {
                    if self.skel2.update(data) {
                        self.play_requests.push(PlayRequest::HorseClearFlag8(h));
                        self.action_var1 = 0;
                    }
                    let stop = self.skel2.animation == data.anim("link_uma_stop_muti");
                    let lash_frame = if stop { 23.0 } else { 10.0 };
                    if self.skel2.on_frame(lash_frame) {
                        self.play_sfx(NA_SE_IT_LASH);
                        self.play_voice_sfx(NA_SE_VO_LI_LASH);
                    }
                    let src = self.skel2.joint;
                    if stop {
                        // AnimTaskQueue_AddCopy: the whole body.
                        self.skel.request_copy_external(&src, None);
                    } else {
                        // AnimTaskQueue_AddCopyUsingMap(.., sUpperBodyLimbCopyMap).
                        self.skel.request_copy_external(&src, Some(data.items.upper_body));
                    }
                } else {
                    let mut anim = None;
                    if h_flags & crate::en_horse::ENHORSE_FLAG_9 != 0 {
                        anim = Some("link_uma_stop_muti");
                    } else if h_flags & crate::en_horse::ENHORSE_FLAG_8 != 0 && self.action_var2 >= 2 && self.action_var2 != 99 {
                        anim = D_80854968[(self.action_var2 - 2) as usize];
                    }
                    if let Some(a) = anim {
                        self.skel2.play_once(data, data.anim(a));
                        self.action_var1 = 1;
                    }
                }
            }

            if self.state1 & STATE1_20 != 0 {
                if self.func_8083ad4c(env) == oot_game::camera::CAM_MODE_NORMAL as i32 || self.input.press.held(BTN_A) || self.is_z_targeting() {
                    self.unk_6AD = 0;
                    self.state1 &= !STATE1_20;
                } else {
                    self.upper_limb_rot_y = self.func_8084abd8(true, -5000).wrapping_sub(self.actor.shape_rot.y);
                    self.upper_limb_rot_y = self.upper_limb_rot_y.wrapping_add(5000);
                    self.upper_limb_yaw_secondary = -5000;
                }
                return;
            }

            if self.cs_mode != 0 || (!self.func_8084c9bc(env) && !self.action_handler_13(env)) {
                if self.focus_actor.is_some() {
                    if self.func_8002dd78() {
                        self.upper_limb_rot_y = self.func_8083DB98(env, true).wrapping_sub(self.actor.shape_rot.y);
                        self.upper_limb_rot_y = self.upper_limb_rot_y.clamp(-0x4AAA, 0x4AAA);
                        self.actor.focus_rot.y = self.actor.shape_rot.y.wrapping_add(self.upper_limb_rot_y);
                        self.upper_limb_rot_y = self.upper_limb_rot_y.wrapping_add(5000);
                        self.unk_6AE_rot_flags |= UNK6AE_ROT_UPPER_Y;
                    } else {
                        self.func_8083DB98(env, false);
                    }
                } else if self.func_8002dd78() {
                    self.upper_limb_rot_y = self.func_8084abd8(true, -5000).wrapping_sub(self.actor.shape_rot.y);
                    self.upper_limb_rot_y = self.upper_limb_rot_y.wrapping_add(5000);
                    self.upper_limb_yaw_secondary = -5000;
                }
            }
        }
    }

    /// `Player_Action_8084D3E4`: getting off, `unk_878` eased in from frame 10, the sounds
    /// (`D_808549C4`: the landing on the side's frame, `NA_SE_PL_GET_OFF_HORSE`,
    /// `NA_SE_PL_SLIPDOWN`), `CAM_SET_NORMAL0`. At its end: standing (`func_8083C0E8`), off the
    /// horse, and with Epona had, where she was left (`horseData`).
    fn action_8084d3e4(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_6;
        self.func_8084cbf4(1.0, 10.0);
        if self.skel.update(data) {
            let horse = self.ride_actor.and_then(|h| crate::en_horse::ridden(env.actors, h)).map(|h| (h.actor.world_pos, h.actor.shape_rot.y));
            self.func_8083C0E8(data);
            self.state1 &= !STATE1_23;
            self.actor.parent = None;
            let mut io = env.io.borrow_mut();
            io.save.r_exited_scene_riding_horse = false;
            use oot_game::horse::{EVENTCHKINF_EPONA_OBTAINED, R_DEBUG_FORCE_EPONA_OBTAINED};
            if io.save.get_event_chk_inf(EVENTCHKINF_EPONA_OBTAINED) || R_DEBUG_FORCE_EPONA_OBTAINED != 0 {
                if let Some((p, yaw)) = horse {
                    io.save.horse_data.pos = [p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16];
                    io.save.horse_data.angle = yaw;
                }
            }
        } else {
            self.play_requests.push(PlayRequest::ChangeSetting(oot_game::camera::CAM_SET_NORMAL0));
            // ANIMSFX_DATA(ANIMSFX_TYPE_LANDING, 40 or 29), (GENERAL, 10), -(GENERAL, 25).
            let landing: i16 = 0x2800 | if self.mount_side < 0 { 40 } else { 29 };
            self.process_anim_sfx_list(&[(0, landing), (NA_SE_PL_GET_OFF_HORSE, 0x800 | 10), (NA_SE_PL_SLIPDOWN, -(0x800 | 25))]);
        }
    }

    /// `func_8083A3B0`: climbing, keeping `av2.actionVar2` and `av1.actionVar1`.
    fn func_8083A3B0(&mut self, data: &GameData) {
        let (sp1c, sp18) = (self.action_var2, self.action_var1);
        self.setup_action_preserve_anim_movement(data, Action::Climb, 0);
        self.actor.velocity.y = 0.0;
        self.action_var2 = sp1c;
        self.action_var1 = sp18;
    }

    /// `Player_ActionHandler_5` (interrupt 5): at a wall Link faces: climbing it (`func_8083EC18`),
    /// entering a crawlspace (`Player_TryEnteringCrawlspace`), or, standing on the ground at a
    /// `WALL_FLAG_6` wall 39 or more high, "Grab" (`PLAYER_STATE2_0`) and on A holding on to it to
    /// push or pull (`func_8083F72C`), `unk_3C4` the wall's DynaPoly actor (none for the scene's).
    /// A `Bg_Heavy_Block`'s wall needs the gold gauntlets (`Player_GetStrength`) and is lifted
    /// (`func_8083A0F4`).
    fn action_handler_5(&mut self, env: &Env) -> bool {
        if self.state1 & STATE1_11 == 0 && self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && self.s.wall_facing_diff < 0x3000 {
            let flags = self.s.wall_flags;
            if (self.linear_velocity > 0.0 && self.func_8083EC18(env, flags)) || self.try_entering_crawlspace(env, flags) {
                return true;
            }
            if !self.func_808332B8() && (self.linear_velocity == 0.0 || self.state2 & STATE2_2 == 0) && flags & WALL_FLAG_6 != 0 && self.grounded() && self.wall_height >= 39.0 {
                self.state2 |= STATE2_0;
                if self.input.cur.held(BTN_A) {
                    let wall_bg = self.wall_bg_id();
                    let wall_poly_actor = if wall_bg != BGCHECK_SCENE { oot_game::actor_ctx::dyna_poly_get_actor(env.actors, env.col, wall_bg) } else { None };
                    if wall_bg != BGCHECK_SCENE && wall_poly_actor.is_some() {
                        let h = wall_poly_actor.unwrap();
                        if env.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_HEAVY_BLOCK) {
                            if oot_game::player_lib::player_get_strength(&env.io.borrow().save) < oot_game::player_lib::PLAYER_STR_GOLD_G {
                                return false;
                            }
                            self.setup_wait_for_put_away(env.data, env, A74::Lift);
                            self.state1 |= STATE1_11;
                            self.interact_range_actor = Some(h);
                            self.get_item_id = oot_game::item::GI_NONE;
                            self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
                            self.func_80832224();
                            return true;
                        }
                        self.unk_3c4 = wall_poly_actor;
                    } else {
                        self.unk_3c4 = None;
                    }
                    let anim = env.data.anim("link_normal_push_wait");
                    self.func_8083F72C(env, anim);
                    return true;
                }
            }
        }
        false
    }

    /// `this->actor.wallBgId`: the bg id of the wall Link last touched (`BGCHECK_SCENE` for the
    /// scene's own).
    fn wall_bg_id(&self) -> u16 {
        self.actor.wall_poly.map_or(BGCHECK_SCENE, |p| p.bg)
    }

    /// `func_8083F72C`: holding on to the wall (`Player_Action_8084B78C`, after the held item is
    /// put away: `func_8083A388`), `anim` played once, still, facing the wall.
    fn func_8083F72C(&mut self, env: &Env, anim: AnimId) {
        let data = env.data;
        if !self.setup_wait_for_put_away(data, env, A74::PushWait) {
            self.setup_action(data, Action::PushWait, 0);
        }
        self.skel.play_once(data, anim);
        self.func_80832224();
        self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
        self.actor.shape_rot.y = self.current_yaw;
    }

    /// `func_8083A388`.
    fn func_8083A388(&mut self, data: &GameData) {
        self.setup_action(data, Action::PushWait, 0);
    }

    /// `func_8083F524`: kept at the wall, 26 up, `wallCheckRadius` + 5 off it, looking 30 ahead
    /// (`func_8083F360`).
    fn func_8083F524(&mut self, env: &Env) -> bool {
        let r = self.age.wall_radius + 5.0;
        self.func_8083F360(env, 26.0, r, 30.0, 0.0)
    }

    /// `func_8083F9D0`: still holding on? At a wall, with the block taking the push
    /// (`PLAYER_STATE2_4`) or A held, and the wall still `unk_3C4`'s (the scene's for none): true
    /// while the block takes it (nothing to decide), false to read the stick. Otherwise Link lets
    /// go (`gPlayerAnim_link_normal_push_wait_end`, standing) and it's true.
    fn func_8083F9D0(&mut self, env: &Env) -> bool {
        if self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && (self.state2 & STATE2_4 != 0 || self.input.cur.held(BTN_A)) {
            let wall_bg = self.wall_bg_id();
            let wall_poly_actor = if wall_bg != BGCHECK_SCENE { oot_game::actor_ctx::dyna_poly_get_actor(env.actors, env.col, wall_bg) } else { None };
            // &wallPolyActor->actor == this->unk_3C4 (NULL's actor is NULL).
            if wall_poly_actor == self.unk_3c4 {
                return self.state2 & STATE2_4 != 0;
            }
        }
        let data = env.data;
        self.func_80839FFC(data);
        self.skel.play_once(data, data.anim("link_normal_push_wait_end"));
        self.state2 &= !STATE2_4;
        true
    }

    /// `func_8083FAB8`: pushing (`Player_Action_8084B898`), `gPlayerAnim_link_normal_push_start`.
    fn func_8083FAB8(&mut self, data: &GameData) {
        self.setup_action(data, Action::Push, 0);
        self.state2 |= STATE2_4;
        self.skel.play_once(data, data.anim("link_normal_push_start"));
    }

    /// `func_8083FB14`: pulling (`Player_Action_8084B9E4`), `PLAYER_ANIMGROUP_pull_start`.
    fn func_8083FB14(&mut self, data: &GameData) {
        self.setup_action(data, Action::Pull, 0);
        self.state2 |= STATE2_4;
        self.skel.play_once(data, data.player_anim(group::PULL_START, self.model_anim_type));
    }

    /// `func_8083FFB8`: the stick along Link's facing: its speed times the cosine of its angle
    /// off his yaw; 1 forwards (push), -1 backwards (pull), 0 with the stick still or square
    /// across.
    fn func_8083FFB8(&self, arg1: &mut f32, arg2: i16) -> i32 {
        let temp1 = arg2.wrapping_sub(self.actor.shape_rot.y);
        // ABS(temp1) as a u16, then Math_CosS's s16.
        let temp2 = (temp1 as i32).unsigned_abs() as u16;
        let temp3 = cos_s(temp2 as i16);
        *arg1 *= temp3;
        if *arg1 != 0.0 {
            if temp3 > 0.0 { 1 } else { -1 }
        } else {
            0
        }
    }

    /// `func_8084B840`: the push (`arg2` 2) or pull (-2) on the wall's DynaPoly actor
    /// (`func_8002DFA4`: added to its `unk_150`, `unk_158` Link's `world.rot.y`).
    fn func_8084B840(&self, env: &Env, arg2: f32) {
        let wall_bg = self.wall_bg_id();
        if wall_bg != BGCHECK_SCENE {
            // DynaPoly_GetActor, then func_8002DFA4 (nothing for a bg id not in use).
            env.col.dyna.func_8002DFA4(wall_bg, arg2, self.actor.world_rot.y);
        }
    }

    /// `Player_Action_8084B78C`: holding on to the wall (`PLAYER_STATE2_0`, `_6`, `_8`: the push
    /// camera, `CAM_MODE_PUSH_PULL`). Once the animation is done, unless he lets go
    /// (`func_8083F9D0`), the stick along his facing pushes (`func_8083FAB8`) or pulls
    /// (`func_8083FB14`).
    fn action_8084b78c(&mut self, env: &Env) {
        self.state2 |= STATE2_0 | STATE2_6 | STATE2_8;
        self.func_8083F524(env);
        if self.skel.update(env.data) && !self.func_8083F9D0(env) {
            let (_, mut speed_target, yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
            let temp = self.func_8083FFB8(&mut speed_target, yaw_target);
            if temp > 0 {
                self.func_8083FAB8(env.data);
            } else if temp < 0 {
                self.func_8083FB14(env.data);
            }
        }
    }

    /// `Player_Action_8084B898`: pushing: `gPlayerAnim_link_normal_push_start`, then
    /// `gPlayerAnim_link_normal_pushing` looped (`av2.actionVar2` 1); `NA_SE_VO_LI_PUSH` on the start's
    /// frame 11, the floor's slips on frames 3 and 21 (`D_80854870`). Unless he lets go: the stick
    /// back pulls, still ends (`gPlayerAnim_link_normal_push_end`), forwards pushes on
    /// (`PLAYER_STATE2_4`). While the push is taken, 2 on the block (`func_8084B840`) and Link
    /// moving at 2.
    fn action_8084b898(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_0 | STATE2_6 | STATE2_8;
        // func_80832CB0.
        if self.skel.update(data) {
            self.skel.play_loop(data, data.anim("link_normal_pushing"));
            self.action_var2 = 1;
        } else if self.action_var2 == 0 && self.skel.on_frame(11.0) {
            self.play_voice_sfx(NA_SE_VO_LI_PUSH);
        }
        self.process_anim_sfx_list(&D_80854870);
        self.func_8083F524(env);
        if !self.func_8083F9D0(env) {
            let (_, mut speed_target, yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
            let temp = self.func_8083FFB8(&mut speed_target, yaw_target);
            if temp < 0 {
                self.func_8083FB14(data);
            } else if temp == 0 {
                let anim = data.anim("link_normal_push_end");
                self.func_8083F72C(env, anim);
            } else {
                self.state2 |= STATE2_4;
            }
        }
        if self.state2 & STATE2_4 != 0 {
            self.func_8084B840(env, 2.0);
            self.linear_velocity = 2.0;
        }
    }

    /// `Player_Action_8084B9E4`: pulling: `PLAYER_ANIMGROUP_pull_start`, then `_pulling` looped
    /// (`av2.actionVar2` 1); `NA_SE_VO_LI_PUSH` on the start's frame 11, then the floor's slips on
    /// the loop's frames 4 and 24 (`D_80854878`). Unless he lets go: the stick forwards pushes,
    /// still ends (`PLAYER_ANIMGROUP_pull_end`), back pulls on (`PLAYER_STATE2_4`). While the pull
    /// is taken: with a floor 40 behind him within 20 of his feet (`func_8083973C` at 26 up) and
    /// no wall between (`BgCheck_EntityLineTest1` 26 up), -2 on the block (`func_8084B840`); else
    /// the pull stops (`PLAYER_STATE2_4` cleared).
    fn action_8084b9e4(&mut self, env: &Env) {
        let data = env.data;
        let anim = data.player_anim(group::PULLING, self.model_anim_type);
        self.state2 |= STATE2_0 | STATE2_6 | STATE2_8;
        // func_80832CB0.
        if self.skel.update(data) {
            self.skel.play_loop(data, anim);
            self.action_var2 = 1;
        } else if self.action_var2 == 0 {
            if self.skel.on_frame(11.0) {
                self.play_voice_sfx(NA_SE_VO_LI_PUSH);
            }
        } else {
            self.process_anim_sfx_list(&D_80854878);
        }
        self.func_8083F524(env);
        if !self.func_8083F9D0(env) {
            let (_, mut speed_target, yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
            let temp1 = self.func_8083FFB8(&mut speed_target, yaw_target);
            if temp1 > 0 {
                self.func_8083FAB8(data);
            } else if temp1 == 0 {
                let anim = data.player_anim(group::PULL_END, self.model_anim_type);
                self.func_8083F72C(env, anim);
            } else {
                self.state2 |= STATE2_4;
            }
        }
        if self.state2 & STATE2_4 != 0 {
            // func_8083973C: the point behind (sp5C) and the floor under it.
            let sp5c = self.get_relative_position(self.actor.world_pos, D_80854880);
            let temp2 = env.col.entity_raycast_down(sp5c).0 - self.actor.world_pos.y;
            if temp2.abs() < 20.0 {
                let sp44 = Vec3::new(self.actor.world_pos.x, sp5c.y, self.actor.world_pos.z);
                if env.col.entity_line_test(sp44, sp5c, true, false, false, true).is_none() {
                    self.func_8084B840(env, -2.0);
                    return;
                }
            }
            self.state2 &= !STATE2_4;
        }
    }

    /// `Player_TryEnteringCrawlspace`: a child at a crawlspace's wall (`WALL_FLAG_CRAWLSPACE_1`, `_5`), within 8 of the
    /// line through the middle of its triangle: A says "Enter" (`PLAYER_STATE2_DO_ACTION_ENTER`). On A,
    /// into the crawlspace (`PLAYER_STATE2_CRAWLING`): Link lined up with the triangle's middle at
    /// his distance from the wall, facing it, `gPlayerAnim_link_child_tunnel_start` moving him
    /// in (`moveFlags` 0x9D), and the crawl once the item is away (`func_8083A40C`).
    fn try_entering_crawlspace(&mut self, env: &Env, arg2: u32) -> bool {
        if self.adult || self.state1 & STATE1_27 != 0 || arg2 & (WALL_FLAG_CRAWLSPACE_1 | WALL_FLAG_CRAWLSPACE_2) == 0 {
            return false;
        }
        let Some(wall) = self.actor.wall_poly else { return false };
        let col = env.col;
        let v = col.poly_vertices(wall);
        let (mut sp4c, mut phi_f2, mut sp44, mut phi_f12) = (v[0].x, v[0].x, v[0].z, v[0].z);
        for p in &v[1..] {
            if sp4c > p.x {
                sp4c = p.x;
            } else if phi_f2 < p.x {
                phi_f2 = p.x;
            }
            if sp44 > p.z {
                sp44 = p.z;
            } else if phi_f12 < p.z {
                phi_f12 = p.z;
            }
        }
        let sp4c = (sp4c + phi_f2) * 0.5;
        let sp44 = (sp44 + phi_f12) * 0.5;
        let n = col.poly_normal(wall);
        let d = ((self.actor.world_pos.x - sp4c) * n.z) - ((self.actor.world_pos.z - sp44) * n.x);
        if d.abs() < 8.0 {
            self.state2 |= STATE2_16;
            if self.input.press.held(BTN_A) {
                let data = env.data;
                let sp30 = self.wall_distance;
                self.setup_wait_for_put_away(data, env, A74::Crawl);
                self.state2 |= STATE2_18;
                self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
                self.actor.shape_rot.y = self.current_yaw;
                self.actor.world_pos.x = sp4c + sp30 * n.x;
                self.actor.world_pos.z = sp44 + sp30 * n.z;
                self.func_80832224();
                self.actor.prev_pos = self.actor.world_pos;
                self.skel.play_once(data, data.anim("link_child_tunnel_start"));
                self.start_anim_movement(0x9D);
                return true;
            }
        }
        false
    }

    /// `func_8083A40C`: the crawl (`Player_Action_8084C760`).
    fn func_8083A40C(&mut self, data: &GameData) {
        self.setup_action_preserve_anim_movement(data, Action::Crawl, 0);
    }

    /// `Player_Action_8084C760`: in a crawlspace. `tunnel_start` plays out first, its root motion moving
    /// Link in; then the stick's forward tilt is the speed (`rel.stick_y` × 0.03, backwards
    /// too) along `currentYaw`, and `Camera_Subj4` keeps Link on the crawlspace's line. At
    /// either end's wall, the way out (`Player_TryLeavingCrawlspace`). The crawl's sounds: `D_808548B4`
    /// (`Player_ProcessAnimSfxList`).
    fn action_8084c760(&mut self, env: &Env) {
        self.state2 |= STATE2_6;
        if self.skel.update(env.data) {
            if self.state1 & STATE1_0 == 0 {
                if self.skel.move_flags != 0 {
                    self.skel.move_flags = 0;
                    return;
                }
                if !self.try_leaving_crawlspace(env) {
                    self.linear_velocity = self.input.rel.stick_y as f32 * 0.03;
                }
            }
            return;
        }
        self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808548B4"));
    }

    /// `Player_TryLeavingCrawlspace`: crawling into a crawlspace's wall (`WALL_FLAG_CRAWLSPACE_1`, `_5`) head first
    /// (backwards, feet first): out, with `tunnel_end` facing away from the wall, or
    /// `tunnel_start` played backwards, each with its one-point cutscene (9601, 9602: the
    /// camera's spline up and out of the crawlspace).
    fn try_leaving_crawlspace(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.linear_velocity != 0.0 && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && self.s.wall_flags & (WALL_FLAG_CRAWLSPACE_1 | WALL_FLAG_CRAWLSPACE_2) != 0 {
            let mut temp = self.actor.shape_rot.y.wrapping_sub(self.actor.wall_yaw);
            if self.linear_velocity < 0.0 {
                temp = temp.wrapping_add(i16::MIN);
            }
            if abs16(temp) > 0x4000 {
                self.setup_action(data, Action::CrawlExit, 0);
                if self.linear_velocity > 0.0 {
                    self.actor.shape_rot.y = self.actor.wall_yaw.wrapping_add(i16::MIN);
                    self.skel.play_once(data, data.anim("link_child_tunnel_end"));
                    self.start_anim_movement(0x9D);
                    self.play_requests.push(PlayRequest::OnePointCutscene { cs_id: 9601, timer: 999, player: false, parent: CAM_ID_MAIN });
                } else {
                    self.actor.shape_rot.y = self.actor.wall_yaw;
                    self.play_backwards(data, data.anim("link_child_tunnel_start"));
                    self.start_anim_movement(0x9D);
                    self.play_requests.push(PlayRequest::OnePointCutscene { cs_id: 9602, timer: 999, player: false, parent: CAM_ID_MAIN });
                }
                self.current_yaw = self.actor.shape_rot.y;
                self.zero_speed_xz();
                return true;
            }
        }
        false
    }

    /// `Player_Action_8084C81C`: out of the crawlspace; standing once the animation ends
    /// (`func_8083C0E8`). Its sounds: `D_808548D8`.
    fn action_8084c81c(&mut self, env: &Env) {
        self.state2 |= STATE2_6;
        if self.skel.update(env.data) {
            self.func_8083C0E8(env.data);
            self.state2 &= !STATE2_18;
            return;
        }
        self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808548D8"));
    }

    // ================================================================================
    // Damage (func_808382DC) and the knockdown

    /// `Player_InCsMode`: `Player_InBlockingCsMode`, or a cutscene item's action (`unk_6AD` 4).
    fn player_in_cs_mode(&self, env: &Env) -> bool {
        self.in_blocking_cs_mode(env) || self.unk_6AD == 4
    }

    /// `Player_InBlockingCsMode`: dead or in a transition's walk, a cutscene action, a transition
    /// starting, an exit's, the hookshot's flight, or a spell cast with the meter busy.
    fn in_blocking_cs_mode(&self, env: &Env) -> bool {
        let io = env.io.borrow();
        self.state1 & (STATE1_7 | STATE1_29) != 0
            || self.cs_mode != 0
            || io.transition.trigger == TRANS_TRIGGER_START
            || self.state1 & STATE1_0 != 0
            || self.state3 & STATE3_7 != 0
            || (io.save.magic_state != oot_game::magic::MAGIC_STATE_IDLE && Self::action_to_magic_spell(env.data, self.item_ap) >= 0)
    }

    /// `Player_SetIntangibility`: `timer` frames of invincibility, unless the roll's is running.
    fn set_intangibility(&mut self, timer: i8) {
        if self.invincibility_timer >= 0 {
            self.invincibility_timer = timer;
            self.damage_flicker_anim_counter = 0;
        }
    }

    /// `Player_SetInvulnerability`: at most `timer`.
    fn set_invulnerability(&mut self, timer: i8) {
        if self.invincibility_timer > timer {
            self.invincibility_timer = timer;
        }
        self.damage_flicker_anim_counter = 0;
    }

    /// `func_80837B18`: `Health_ChangeBy(damage)` unless invincible; false once Link is out of
    /// health.
    fn func_80837B18(&mut self, env: &Env, damage: i32) -> bool {
        if self.invincibility_timer != 0 || self.actor.category != ACTORCAT_PLAYER {
            return true;
        }
        // Health_ChangeBy's recovery sound (for a gain), through Player's requests.
        if damage > 0 {
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_HP_RECOVER));
        }
        oot_game::item::health_change_by(&mut env.io.borrow_mut().save, None, damage as i16)
    }

    /// `Player_InflictDamage`: true when it took the last of Link's health.
    fn player_inflict_damage(&mut self, env: &Env, damage: i32) -> bool {
        if !self.in_blocking_cs_mode(env) && !self.func_80837B18(env, damage) {
            self.state2 &= !STATE2_7;
            return true;
        }
        false
    }

    /// `func_808382BC`: at least 20 frames of invincibility.
    fn func_808382BC(&mut self) {
        if self.invincibility_timer >= 0 && self.invincibility_timer < 20 {
            self.invincibility_timer = 20;
        }
    }

    /// `func_808382DC`: what hurts Link this frame; true when something did (then there's no
    /// ledge check, `func_8083AA10`):
    /// - being crushed, a void floor (`FLOOR_TYPE_9`) or `PLAYER_STATE2_31`: the respawn or
    ///   the void-out;
    /// - the knockback an actor asked for (`knockbackType`, `Actor_SetPlayerKnockback`), even while invincible
    ///   for kind 2 and up;
    /// - a hit on the body cylinder (`AC_HIT`);
    /// - a hurting wall or floor (`func_80042108`, the hot floors `FLOOR_TYPE_2`, `_3`).
    ///
    /// A hit on the shield (its quad `AC_BOUNCED`) is blocked instead: Link is pushed back at 18
    /// with the guard's recoil (`Player_Action_808435C4`; on the upper body outside the guard,
    /// `func_80834BD4`), and a fire hit burns a Deku Shield away (`func_8083819C`).
    ///
    /// A void out's damage (`unk_A86`) comes first.
    fn func_808382DC(&mut self, env: &Env) -> bool {
        use oot_game::actor::BGCHECKFLAG_CRUSHED;
        if self.unk_A86 != 0 {
            if !self.in_blocking_cs_mode(env) {
                self.player_inflict_damage(env, -16);
                self.unk_A86 = 0;
            }
            return true;
        }
        // Player_GetHeight (not riding).
        let height = if self.adult { 68.0 } else { 44.0 };
        let sp68 = (height - 8.0) < self.unk_6C4 * self.actor.scale.y;
        if sp68 || self.actor.bg_check_flags & BGCHECKFLAG_CRUSHED != 0 || self.s.floor_type == FLOOR_TYPE_9 || self.state2 & STATE2_31 != 0 {
            self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
            let mut io = env.io.borrow_mut();
            if sp68 {
                let (pos, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                io.trigger_respawn(pos, yaw);
                io.set_transition_for_next_entrance(env.entrances);
            } else {
                // The Forest Temple's checkerboard ceiling room and the Shadow Temple's falling
                // spikes respawn Link at a set place.
                let special = match (io.scene_id, io.room) {
                    (SCENE_FOREST_TEMPLE, 15) => Some(Vec3::new(1992.0, 403.0, -3432.0)),
                    (SCENE_SHADOW_TEMPLE, 10) => Some(Vec3::new(1200.0, -1343.0, 3850.0)),
                    _ => None,
                };
                if let Some(pos) = special {
                    let (p, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                    io.setup_respawn_point(RESPAWN_MODE_DOWN, 0xDFF, p, yaw);
                    io.save.respawn[RESPAWN_MODE_DOWN].pos = pos;
                    io.save.respawn[RESPAWN_MODE_DOWN].yaw = 0;
                }
                io.trigger_void_out();
            }
            drop(io);
            self.play_voice_sfx(NA_SE_VO_LI_TAKEN_AWAY);
            self.play_requests.push(PlayRequest::HaltAllActors);
            self.sfx(PlayerSfx::NoPos(NA_SE_OC_ABYSS));
            return true;
        }
        if self.knockback_type != PLAYER_KNOCKBACK_NONE && (self.knockback_type >= PLAYER_KNOCKBACK_LARGE || self.invincibility_timer == 0) {
            // knockbackResponse, by knockbackType.
            const KNOCKBACK_RESPONSE: [i32; 3] = [PLAYER_HIT_RESPONSE_KNOCKBACK_SMALL, PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE, PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE];
            self.func_80838280(env);
            if self.knockback_type == PLAYER_KNOCKBACK_LARGE_ELECTRIFIED {
                self.body_shock_timer = 40;
            }
            self.actor.col_chk_info.damage = self.actor.col_chk_info.damage.wrapping_add(self.knockback_damage);
            let (kind, speed, vy, yaw) = (KNOCKBACK_RESPONSE[self.knockback_type as usize - 1], self.knockback_speed, self.knockback_y_velocity, self.knockback_rot);
            self.func_80837C0C(env, kind, speed, vy, yaw, 20);
            return true;
        }
        // sp64: the shield's AC_BOUNCED, or the roll's block. @bug (game): that one tests the
        // attacking collider's u8 atFlags against 0x20000000, so it never holds.
        let sp64 = self.shield_quad.base.ac_flags & cc::AC_BOUNCED != 0;
        if sp64 {
            let data = env.data;
            self.request_rumble(180, 20, 100);
            if !self.is_child_with_hylian_shield() {
                if self.invincibility_timer >= 0 {
                    let sp54 = self.action == Action::Guard;
                    if !self.func_808332B8() {
                        self.setup_action(data, Action::GuardHit, 0);
                    }
                    self.action_var1 = sp54 as _;
                    let two = self.holds_two_handed_weapon(data) as usize;
                    if !sp54 {
                        self.set_upper_action_func(UpperAction::ShieldHit);
                        // D_808543BC, D_808543B4.
                        let anim = if self.unk_870 < 0.5 { ["link_anchor_defense_hit", "link_anchor_defense_long_hitR"][two] } else { ["link_anchor_defense_hit", "link_anchor_defense_long_hitL"][two] };
                        let a = data.anim(anim);
                        self.skel2.play_once(data, a);
                    } else {
                        // D_808543C4.
                        let a = data.anim(["link_normal_defense_hit", "link_fighter_defense_long_hit"][two]);
                        self.skel.play_once(data, a);
                    }
                }
                if self.state1 & (STATE1_13 | STATE1_14 | STATE1_21) == 0 {
                    self.linear_velocity = -18.0;
                    self.current_yaw = self.actor.shape_rot.y;
                }
            }
            if self.shield_quad.info.ac_hit_elem.is_some_and(|h| h.at_dmg_info.hit_special_effect == cc::HIT_SPECIAL_EFFECT_FIRE) {
                self.func_8083819C(env);
            }
            return false;
        }
        if self.unk_A87 != 0
            || self.invincibility_timer > 0
            || self.state1 & STATE1_26 != 0
            || self.cs_mode != 0
            || self.melee_weapon_quads[0].base.at_flags & cc::AT_HIT != 0
            || self.melee_weapon_quads[1].base.at_flags & cc::AT_HIT != 0
        {
            return false;
        }
        if self.cylinder.base.ac_flags & cc::AC_HIT != 0 {
            if self.cylinder.base.ac.and_then(|h| env.target(h)).is_some_and(|a| a.flags & ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT != 0) {
                self.play_sfx(NA_SE_PL_BODY_HIT);
            }
            let ac_pos = self.cylinder.base.ac.and_then(|h| env.target(h)).map(|a| a.world_pos).unwrap_or(self.actor.world_pos);
            let effect = self.actor.col_chk_info.ac_hit_special_effect;
            let sp4c = if self.state1 & STATE1_27 != 0 {
                PLAYER_HIT_RESPONSE_NONE
            } else {
                match effect {
                    cc::HIT_SPECIAL_EFFECT_ICE => PLAYER_HIT_RESPONSE_FROZEN,
                    cc::HIT_SPECIAL_EFFECT_ELECTRIC => PLAYER_HIT_RESPONSE_ELECTRIFIED,
                    cc::HIT_SPECIAL_EFFECT_KNOCKBACK => PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE,
                    _ => {
                        self.func_80838280(env);
                        PLAYER_HIT_RESPONSE_NONE
                    }
                }
            };
            // Actor_WorldYawTowardActor(ac, &this->actor).
            let yaw = vec3f_yaw(ac_pos, self.actor.world_pos);
            self.func_80837C0C(env, sp4c, 4.0, 5.0, yaw, 20);
            return true;
        }
        if self.invincibility_timer != 0 {
            return false;
        }
        // D_808544F4: in the Goron tunic, the frames on a hot floor (FLOOR_TYPE_2, _3) before it
        // hurts; without it, it hurts at once.
        const D_808544F4: [u8; 2] = [120, 60];
        let sp48 = self.s.floor_type.wrapping_sub(FLOOR_TYPE_2);
        let sp48 = (sp48 <= FLOOR_TYPE_3 - FLOOR_TYPE_2).then_some(sp48 as usize);
        let col = env.col;
        let wall_hurts = self.actor.wall_poly.is_some_and(|w| col.flag27(w));
        let floor_hurts = self.actor.floor_poly.is_some_and(|f| col.flag27(f));
        // PLAYER_TUNIC_GORON is 1.
        if wall_hurts
            || sp48.is_some_and(|i| floor_hurts && self.floor_type_timer >= D_808544F4[i])
            || sp48.is_some_and(|i| self.current_tunic != 1 || self.floor_type_timer >= D_808544F4[i])
        {
            self.floor_type_timer = 0;
            self.actor.col_chk_info.damage = 4;
            let yaw = self.actor.shape_rot.y;
            self.func_80837C0C(env, 0, 4.0, 5.0, yaw, 20);
            return true;
        }
        false
    }

    /// `D_808544B0`: the staggers, by (strong hit) × 4 + (from behind) × 2 + (locked on).
    const D_808544B0: [&'static str; 8] = [
        "link_normal_front_shit",
        "link_normal_front_shitR",
        "link_normal_back_shit",
        "link_normal_back_shitR",
        "link_normal_front_hit",
        "link_anchor_front_hitR",
        "link_normal_back_hit",
        "link_anchor_back_hitR",
    ];

    /// `func_80837C0C`: hurt by `colChkInfo.damage`, `arg6` frames of invincibility, and the
    /// reaction (`arg2`, `PLAYER_HIT_RESPONSE_*`):
    /// - frozen (`Player_Action_8084FB10`) or electrified (`Player_Action_8084FBF4`);
    /// - swimming, the swimming hit (`Player_Action_8084E30C`);
    /// - knocked down (`Player_Action_8084377C`) for the knockbacks, in the air, hanging or
    ///   climbing, at `arg3` and `arg4` from `arg5` (the small knockback with its own);
    /// - otherwise a stagger (`Player_Action_8084370C`), or only a flinch when running fast
    ///   (`unk_890`).
    ///
    /// Out of health it takes no reaction (a fall in the air).
    fn func_80837C0C(&mut self, env: &Env, arg2: i32, arg3: f32, arg4: f32, mut arg5: i16, arg6: i8) {
        let data = env.data;
        let mut sp2c = None;
        if self.state1 & STATE1_13 != 0 {
            self.func_80837B60();
        }
        self.unk_890 = 0;
        self.play_sfx(NA_SE_PL_DAMAGE);
        let damage = self.actor.col_chk_info.damage as i32;
        if !self.func_80837B18(env, -damage) {
            self.state2 &= !STATE2_7;
            if !self.grounded() && self.state1 & STATE1_27 == 0 {
                self.func_80837B9C(data);
            }
            return;
        }
        self.set_intangibility(arg6);
        if arg2 == PLAYER_HIT_RESPONSE_FROZEN {
            self.setup_action(data, Action::Frozen, 0);
            sp2c = Some(data.anim("link_normal_ice_down"));
            self.func_80832224();
            self.request_rumble(255, 10, 40);
            self.play_sfx(NA_SE_PL_FREEZE_S);
            self.play_voice_sfx(NA_SE_VO_LI_FREEZE);
        } else if arg2 == PLAYER_HIT_RESPONSE_ELECTRIFIED {
            self.setup_action(data, Action::Electrified, 0);
            self.request_rumble(255, 80, 150);
            // Player_AnimPlayLoopAdjusted.
            let a = data.anim("link_normal_electric_shock");
            self.skel.play_loop_set_speed(data, a, 2.0 / 3.0);
            self.func_80832224();
            self.action_var2 = 20;
        } else {
            if !self.func_80837C0C_hit(env, arg2, arg3, arg4, &mut arg5, &mut sp2c) {
                // The running flinch: no reaction.
                return;
            }
        }
        self.func_80832564(env.data);
        self.state1 |= STATE1_26;
        if let Some(a) = sp2c {
            // Player_AnimPlayOnceAdjusted.
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
        }
    }

    /// `func_80837C0C`'s reactions other than frozen and electrified: the swimming hit, the
    /// knockdown or the stagger, then the facing. False for the running flinch (`unk_890` 20 and
    /// nothing else: the C returns there).
    fn func_80837C0C_hit(&mut self, env: &Env, arg2: i32, arg3: f32, arg4: f32, arg5: &mut i16, sp2c: &mut Option<AnimId>) -> bool {
        let data = env.data;
        *arg5 = arg5.wrapping_sub(self.actor.shape_rot.y);
        let arg5 = *arg5;
        if self.state1 & STATE1_27 != 0 {
            self.setup_action(data, Action::SwimDamaged, 0);
            self.request_rumble(180, 20, 50);
            self.linear_velocity = 4.0;
            self.actor.velocity.y = 0.0;
            *sp2c = Some(data.anim("link_swimer_swim_hit"));
            self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
        } else if arg2 == PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE || arg2 == PLAYER_HIT_RESPONSE_KNOCKBACK_SMALL || !self.grounded() || self.state1 & (STATE1_13 | STATE1_14 | STATE1_21) != 0 {
            self.setup_action(data, Action::KnockedDown, 0);
            self.state3 |= STATE3_1;
            self.request_rumble(255, 20, 150);
            self.func_80832224();
            if arg2 == PLAYER_HIT_RESPONSE_KNOCKBACK_SMALL {
                self.action_var2 = 4;
                self.actor.speed_xz = 3.0;
                self.linear_velocity = 3.0;
                self.actor.velocity.y = 6.0;
                // Player_AnimChangeFreeze.
                let a = self.anim(data, group::DAMAGE_RUN);
                self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_ONCE, 0.0);
                self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
            } else {
                self.actor.speed_xz = arg3;
                self.linear_velocity = arg3;
                self.actor.velocity.y = arg4;
                *sp2c = Some(if abs16(arg5) > 0x4000 { data.anim("link_normal_front_downA") } else { data.anim("link_normal_back_downA") });
                // Dark Link dying has a cry of his own.
                let dead = !self.is_link() && self.actor.col_chk_info.health == 0;
                self.play_voice_sfx(if dead { NA_SE_VO_BL_DOWN } else { NA_SE_VO_LI_FALL_L });
            }
            self.hover_boots_timer = 0;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        } else {
            if self.linear_velocity > 4.0 && self.state1 & STATE1_4 == 0 {
                self.unk_890 = 20;
                self.request_rumble(120, 20, 10);
                self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
                return false;
            }
            self.setup_action(data, Action::Damaged, 0);
            self.func_80833C3C();
            let mut i = 0;
            if self.actor.col_chk_info.damage < 5 {
                self.request_rumble(120, 20, 10);
            } else {
                self.request_rumble(180, 20, 100);
                self.linear_velocity = 23.0;
                i += 4;
            }
            if abs16(arg5) <= 0x4000 {
                i += 2;
            }
            if self.state1 & STATE1_4 != 0 {
                i += 1;
            }
            *sp2c = Some(data.anim(Self::D_808544B0[i]));
            self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(arg5);
        self.current_yaw = self.actor.shape_rot.y;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        if abs16(arg5) > 0x4000 {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(i16::MIN);
        }
        true
    }

    /// `Player_Action_8084370C`: staggering; standing again at the end (`func_80839F90`).
    fn action_8084370c(&mut self, env: &Env) {
        self.decelerate_to_zero();
        let sp1c = self.try_action_interrupt(env, 16.0);
        if sp1c != 0 && (self.skel.update(env.data) || sp1c > 0) {
            self.func_80839F90(env.data);
        }
    }

    /// `Player_Action_8084377C`: knocked down. While another knockback comes in the air (`knockbackType`),
    /// it takes its yaw and speed. On the ground at the animation's end: after kind 2's
    /// four frames, standing (`func_80853080`); else, once nothing hits any more, lying down
    /// (`Player_Action_80843954`) with `front_downB` or `back_downB`; the bounce's sound on touching down.
    fn action_8084377c(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5 | STATE2_6;
        self.func_808382BC();
        if self.state1 & STATE1_29 == 0 && self.action_var2 == 0 && self.knockback_type != 0 {
            let temp = self.actor.shape_rot.y.wrapping_sub(self.knockback_rot);
            self.actor.shape_rot.y = self.knockback_rot;
            self.current_yaw = self.knockback_rot;
            self.linear_velocity = self.knockback_speed;
            if abs16(temp) > 0x4000 {
                self.actor.shape_rot.y = self.knockback_rot.wrapping_add(i16::MIN);
            }
            if self.actor.velocity.y < 0.0 {
                self.actor.gravity = 0.0;
                self.actor.velocity.y = 0.0;
            }
        }
        if self.skel.update(data) && self.grounded() {
            if self.action_var2 != 0 {
                self.action_var2 -= 1;
                if self.action_var2 == 0 {
                    self.func_80853080(data);
                }
            } else if self.state1 & STATE1_29 != 0 || (self.cylinder.base.ac_flags & cc::AC_HIT == 0 && self.knockback_type == 0) {
                if self.state1 & STATE1_29 != 0 {
                    self.action_var2 += 1;
                } else {
                    self.setup_action(data, Action::Down, 0);
                    self.state1 |= STATE1_26;
                }
                let a = if self.current_yaw != self.actor.shape_rot.y { data.anim("link_normal_front_downB") } else { data.anim("link_normal_back_downB") };
                self.skel.play_once(data, a);
                self.play_voice_sfx(NA_SE_VO_LI_FREEZE);
            }
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.play_floor_sfx(NA_SE_PL_BOUND);
        }
    }

    /// `Player_Action_80843954`: lying down until the slide stops, then getting up (`Player_Action_80843A38`)
    /// with `front_down_wake` or `back_down_wake`.
    fn action_80843954(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5 | STATE2_6;
        self.func_808382BC();
        self.decelerate_to_zero();
        if self.skel.update(data) && self.linear_velocity == 0.0 {
            if self.state1 & STATE1_29 != 0 {
                self.action_var2 += 1;
            } else {
                self.setup_action(data, Action::GetUp, 0);
                self.state1 |= STATE1_26;
            }
            let a = if self.current_yaw != self.actor.shape_rot.y { data.anim("link_normal_front_down_wake") } else { data.anim("link_normal_back_down_wake") };
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
            self.current_yaw = self.actor.shape_rot.y;
        }
    }

    /// `Player_Action_80843A38`: getting up; standing at the end (`func_80839F90`), with
    /// `D_808545DC`'s sounds.
    fn action_80843a38(&mut self, env: &Env) {
        self.state2 |= STATE2_5;
        self.func_808382BC();
        if self.state1 & STATE1_29 != 0 {
            self.skel.update(env.data);
        } else {
            let sp24 = self.try_action_interrupt(env, 16.0);
            if sp24 != 0 && (self.skel.update(env.data) || sp24 > 0) {
                self.func_80839F90(env.data);
            }
        }
        self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808545DC"));
    }

    // ================================================================================
    // Burning and the shock (Player_UpdateBodyBurn, Player_UpdateBodyShock)

    /// `func_80838280`: a fire hit sets Link burning; Link cries out.
    fn func_80838280(&mut self, env: &Env) {
        if self.actor.col_chk_info.ac_hit_special_effect == cc::HIT_SPECIAL_EFFECT_FIRE {
            self.func_8083821C(env);
        }
        self.play_voice_sfx(NA_SE_VO_LI_FALL_L);
    }

    /// `func_8083821C`: every body part catches fire, for 0 to 199 (`Rand_S16Offset(0, 200)`).
    fn func_8083821C(&mut self, env: &Env) {
        let mut io = env.io.borrow_mut();
        for t in self.body_flame_timers.iter_mut() {
            *t = io.rand.s16_offset(0, 200) as u8;
        }
        self.body_is_burning = true;
    }

    /// `func_8083819C`: a Deku Shield worn burns away: thrown off as `Item_Shield`, out of the
    /// equipment (`Inventory_DeleteEquipment`, which runs `Player_SetEquipmentData`), with its
    /// text.
    fn func_8083819C(&mut self, env: &Env) {
        if self.current_shield == PLAYER_SHIELD_DEKU {
            self.play_requests.push(PlayRequest::BurnDekuShield(self.actor.world_pos));
            let mut io = env.io.borrow_mut();
            oot_game::item::inventory_delete_equipment(&mut io.save, oot_game::item::EQUIP_TYPE_SHIELD);
            let save = io.save.clone();
            drop(io);
            self.set_equipment_data(env.data, &save);
        }
    }

    /// `Player_UpdateBodyShock`: the shock's sparks (`EffectSsFhgFlash_SpawnShock`, which then
    /// jump about Link's body parts themselves), every so often, each with its crackle
    /// (`NA_SE_PL_SPARK`).
    fn update_body_shock(&mut self, env: &Env) {
        self.body_shock_timer -= 1;
        self.unk_892 = self.unk_892.wrapping_add(self.body_shock_timer);
        if self.unk_892 > 20 {
            let mut shock_scale = self.body_shock_timer as i32 * 2;
            self.unk_892 -= 20;
            if shock_scale > 40 {
                shock_scale = 40;
            }
            let mut io = env.io.borrow_mut();
            let part = io.rand.zero_float(BODYPART_MAX as f32 - 0.1) as usize;
            let bp = self.body_parts_pos[part];
            let p = self.actor.world_pos;
            let x = (io.rand.centered_float(5.0) + bp.x) - p.x;
            let y = (io.rand.centered_float(5.0) + bp.y) - p.y;
            let z = (io.rand.centered_float(5.0) + bp.z) - p.z;
            io.ss().fhg_flash_spawn_shock(env.me, Vec3::new(x, y, z), shock_scale as i16, oot_game::effect::fhg_flash::FHGFLASH_SHOCK_PLAYER);
            drop(io);
            self.actor.play_sfx_flagged2(NA_SE_PL_SPARK - SFX_FLAG);
        }
    }

    /// `Player_UpdateBodyBurn`: the flames burn down (faster running, slowly in the Goron Tunic,
    /// at once with `PLAYER_STATE2_3`), with the torch's roar and half a heart's quarter off
    /// every 8 frames while any burns (every frame in Twinrova's room). A Deku Shield burns away
    /// first (`func_8083819C`). Each burning part has its flame this frame
    /// (`EffectSsFireTail_SpawnFlameOnPlayer`), as big and bright as its timer.
    fn update_body_burn(&mut self, env: &Env) {
        let sp54 = if self.current_tunic == PLAYER_TUNIC_GORON { 20 } else { (self.linear_velocity * 0.4) as i32 + 1 };
        let sp58 = if self.state2 & STATE2_3 != 0 { 100 } else { 0 };
        let mut spawned_flame = false;
        self.func_8083819C(env);
        for (i, t) in self.body_flame_timers.iter_mut().enumerate() {
            let timer_step = sp58 + sp54;
            if *t as i32 <= timer_step {
                *t = 0;
            } else {
                spawned_flame = true;
                *t = (*t as i32 - timer_step) as u8;
                let flame_scale = if *t as f32 > 20.0 { ((*t as f32 - 20.0) * 0.01).clamp(0.199_999_99, 0.2) } else { *t as f32 * 0.01 };
                let flame_intensity = ((*t as f32 - 25.0) * 0.02).clamp(0.0, 1.0);
                if let Some(me) = env.me {
                    let pos = self.body_parts_pos[i];
                    env.io.borrow_mut().ss().fire_tail_spawn_flame(me, self.actor.velocity, pos, flame_scale, i as i16, flame_intensity);
                }
            }
        }
        if spawned_flame {
            self.play_sfx(NA_SE_EV_TORCH - SFX_FLAG);
            let dmg_cooldown = if env.scene_id == SCENE_SPIRIT_TEMPLE_BOSS { 0 } else { 7 };
            if dmg_cooldown & env.gameplay_frames == 0 {
                self.player_inflict_damage(env, -1);
            }
        } else {
            self.body_is_burning = false;
        }
    }

    /// `Player_UpdateBurningDekuStick`: a burning stick (`unk_860` counting down from 210). Burnt
    /// away (`unk_85C` 0), it's put away. At 0: one stick less, the stick gone (`unk_85C` 0, and
    /// `unk_860` 1 so the next frame puts it away); over 200 the flame grows over 10 frames;
    /// under 20 the stick shrinks with it. The flame is a dust puff at the tip each frame
    /// (`func_8002836C`: rising at 0.5 a frame, yellow in red, up to 200 big, 8 frames).
    fn update_burning_deku_stick(&mut self, env: &Env) {
        // D_808547A4, D_808547B0, D_808547BC, D_808547C0.
        const VELOCITY: Vec3 = Vec3::new(0.0, 0.5, 0.0);
        const ACCEL: Vec3 = Vec3::new(0.0, 0.5, 0.0);
        const PRIM: [u8; 4] = [255, 255, 100, 255];
        const ENV: [u8; 4] = [255, 50, 0, 0];
        if self.unk_85c == 0.0 {
            self.use_item(env.data, oot_game::item::ITEM_NONE);
            return;
        }
        let mut temp = 1.0f32;
        // DECR(unk_860): the new value, held at 0.
        if self.unk_860 != 0 {
            self.unk_860 -= 1;
        }
        if self.unk_860 == 0 {
            self.change_ammo(env, oot_game::item::ITEM_DEKU_STICK, -1);
            self.unk_860 = 1;
            temp = 0.0;
            self.unk_85c = temp;
        } else if self.unk_860 > 200 {
            temp = (210 - self.unk_860) as f32 / 10.0;
        } else if self.unk_860 < 20 {
            temp = self.unk_860 as f32 / 20.0;
            self.unk_85c = temp;
        }
        let tip = self.melee_weapon_info[0].tip;
        env.io.borrow_mut().ss().func_8002836c(tip, VELOCITY, ACCEL, PRIM, ENV, (temp * 200.0) as i16, 0, 8);
    }

    // ================================================================================
    // Frozen, electrified, the swimming hit

    /// `func_80832594`: struggling out of the ice: `actionVar2` grows with the stick's spin and
    /// 5 per A or B; true once past `arg2`.
    fn func_80832594(&mut self, arg1: i32, arg2: i32) -> bool {
        let control_stick_angle_diff = self.prev_control_stick_angle.wrapping_sub(self.s.stick_angle);
        let k = ((control_stick_angle_diff as i32).abs() as f32 * self.s.stick_mag.abs() * 2.541_580_2e-6) as i16;
        self.action_var2 = self.action_var2.wrapping_add((arg1 as i16).wrapping_add(k));
        if self.input.press.held(BTN_A) || self.input.press.held(eng_input::pad::BTN_B) {
            self.action_var2 = self.action_var2.wrapping_add(5);
        }
        self.action_var2 as i32 > arg2
    }

    /// `Player_Action_8084FB10`: frozen. A quarter heart off every 4 frames until Link struggles
    /// free (`func_80832594`), shattering the ice (`EffectSsIcePiece_SpawnBurst`, an effect, not
    /// ported); then standing at the animation's end, invulnerable for 20 frames.
    fn action_8084fb10(&mut self, env: &Env) {
        if self.action_var1 >= 0 {
            if self.action_var1 < 6 {
                self.action_var1 += 1;
            }
            if self.func_80832594(1, 100) {
                self.action_var1 = -1;
                self.play_sfx(NA_SE_PL_ICE_BROKEN);
            } else {
                self.state2 |= STATE2_14;
            }
            if env.gameplay_frames % 4 == 0 {
                self.player_inflict_damage(env, -1);
            }
        } else if self.skel.update(env.data) {
            self.func_80839F90(env.data);
            self.set_invulnerability(-20);
        }
    }

    /// `Player_Action_8084F308`: held by a ReDead. The grab's loop after its start, until Link
    /// struggles free (`func_80832594`: the stick's spin and A or B, past 100), then standing
    /// (`func_80839F90`) with `PLAYER_STATE2_7` off.
    fn action_8084f308(&mut self, env: &Env) {
        self.state2 |= STATE2_5 | STATE2_6;
        if self.skel.update(env.data) {
            self.skel.play_loop(env.data, env.data.anim("link_normal_re_dead_attack_wait"));
        }
        if self.func_80832594(0, 100) {
            self.func_80839F90(env.data);
            self.state2 &= !STATE2_7;
        }
    }

    /// `func_80852F38` (`play->grabPlayer`, set by `Player_Init`): unless in a blocking
    /// cutscene mode, invincible from a roll (`invincibilityTimer` < 0), holding the hookshot with
    /// no hook out (`func_8008F128`) or flying with it (`PLAYER_STATE3_FLYING_WITH_HOOKSHOT`),
    /// Link is held: `Player_Action_8084F308` with the grab's start, his
    /// cry. True when he's held.
    fn func_80852f38(&mut self, data: &GameData, trigger_start: bool) -> bool {
        let blocking = self.state1 & (STATE1_7 | STATE1_29) != 0 || self.cs_mode != 0 || trigger_start || self.state1 & STATE1_0 != 0 || self.state3 & STATE3_7 != 0;
        if !blocking && self.invincibility_timer >= 0 && !self.func_8008f128(data) {
            self.func_80832564(data);
            self.setup_action(data, Action::Grabbed, 0);
            self.skel.play_once(data, data.anim("link_normal_re_dead_attack"));
            self.state2 |= STATE2_7;
            self.func_80832224();
            self.play_voice_sfx(NA_SE_VO_LI_HELD);
            return true;
        }
        false
    }

    /// `Player_Action_8084FBF4`: electrified for 20 frames, a quarter heart off at the start of
    /// each 25 (`func_80837B18`: out of health, the count stops), the sparks going and the cry.
    fn action_8084fbf4(&mut self, env: &Env) {
        self.skel.update(env.data);
        self.func_808382BC();
        if self.action_var2 % 25 != 0 || self.func_80837B18(env, -1) {
            // DECR(this->av2.actionVar2) == 0.
            if self.action_var2 != 0 {
                self.action_var2 -= 1;
            }
            if self.action_var2 == 0 {
                self.func_80839F90(env.data);
            }
        }
        self.body_shock_timer = 40;
        self.actor.play_sfx_flagged2((NA_SE_VO_LI_TAKEN_AWAY - SFX_FLAG).wrapping_add(self.age.climb.unk_92));
    }

    /// `Player_Action_8084E30C`: hit while swimming; treading water again at the animation's end.
    fn action_8084e30c(&mut self, env: &Env) {
        self.func_8084B000();
        if self.skel.update(env.data) {
            self.func_80838F18(env.data);
        }
        let yaw = self.actor.shape_rot.y;
        self.linear_velocity = self.func_8084AEEC(self.linear_velocity, 0.0, yaw);
    }

    // ================================================================================
    // Death and the revival

    /// `func_80836448`: Link dies with `anim` (swimming: `Player_Action_8084E368`, else
    /// `Player_Action_80843CEC`; `PLAYER_STATE1_DEAD`). The music goes; a bottled fairy is used up
    /// and revives him (`GAMEOVER_REVIVE_START`), else it's the game over
    /// (`GAMEOVER_DEATH_START`, its fanfare). The camera's one-point cutscene 9806 and the
    /// letterbox follow.
    fn func_80836448(&mut self, env: &Env, anim: AnimId) {
        use oot_game::game_over::{GAMEOVER_DEATH_START, GAMEOVER_REVIVE_START};
        let data = env.data;
        let cond = self.func_808332B8();
        self.func_80832564(data);
        self.setup_action(data, if cond { Action::DyingInWater } else { Action::Dying }, 0);
        self.state1 |= STATE1_7;
        self.skel.play_once(data, anim);
        if anim == data.anim("link_derth_rebirth") {
            self.skel.end_frame = 84.0;
        }
        self.func_80832224();
        self.play_voice_sfx(NA_SE_VO_LI_DOWN);
        if self.actor.category == ACTORCAT_PLAYER {
            self.play_requests.push(PlayRequest::Audio(PlayerAudio::BgmVolumeOffDuringFanfare));
            let mut io = env.io.borrow_mut();
            if oot_game::item::inventory_consume_fairy(&mut io.save) {
                drop(io);
                self.play_requests.push(PlayRequest::GameOverState(GAMEOVER_REVIVE_START));
                self.action_var1 = 1;
            } else {
                io.save.seq_id = oot_game::audio::NA_BGM_DISABLED as u8;
                io.save.nature_ambience_id = oot_game::audio::NATURE_ID_DISABLED;
                drop(io);
                self.play_requests.push(PlayRequest::GameOverState(GAMEOVER_DEATH_START));
                self.play_requests.push(PlayRequest::Audio(PlayerAudio::StopBgmAndFanfare(0)));
                self.play_requests.push(PlayRequest::Audio(PlayerAudio::PlayFanfare(oot_game::audio::NA_BGM_GAME_OVER)));
            }
            self.play_requests.push(PlayRequest::OnePointCutscene { cs_id: 9806, timer: if cond { 120 } else { 60 }, player: true, parent: CAM_ID_MAIN });
            self.play_requests.push(PlayRequest::LetterboxSizeTarget(32));
        }
    }

    /// `func_80843AE8`, once the death's animation has ended:
    /// - reviving (`actionVar1`): the fairy comes out (`Player_SpawnFairy`, `FAIRY_REVIVE_DEATH`)
    ///   with its sound and the camera's one-point cutscene 9908; 60 frames later Link gets up
    ///   (`gPlayerAnim_link_derth_rebirth` from frame 99) with 20 hearts' worth to count in
    ///   (`healthAccumulator` 0x140), and once counted he stands, invulnerable for 20 frames;
    /// - dead: the game over waits a second for its menu (`GAMEOVER_DEATH_DELAY_MENU`).
    fn func_80843AE8(&mut self, env: &Env) {
        use oot_game::game_over::{GAMEOVER_DEATH_DELAY_MENU, GAMEOVER_DEATH_WAIT_GROUND};
        let data = env.data;
        if self.action_var2 != 0 {
            if self.action_var2 > 0 {
                self.action_var2 -= 1;
                if self.action_var2 == 0 {
                    if self.state1 & STATE1_27 != 0 {
                        let a = data.anim("link_swimer_swim_wait");
                        let last = data.anims[a].last_frame();
                        self.skel.change(data, a, 1.0, 0.0, last, ANIMMODE_ONCE, -16.0);
                    } else {
                        let a = data.anim("link_derth_rebirth");
                        let last = data.anims[a].last_frame();
                        self.skel.change(data, a, 1.0, 99.0, last, ANIMMODE_ONCE, 0.0);
                    }
                    env.io.borrow_mut().save.health_accumulator = 0x140;
                    self.action_var2 = -1;
                }
            } else if env.io.borrow().save.health_accumulator == 0 {
                self.state1 &= !STATE1_7;
                if self.state1 & STATE1_27 != 0 {
                    self.func_80838F18(data);
                } else {
                    self.func_80853080(data);
                }
                self.unk_A87 = 20;
                self.set_invulnerability(-20);
                self.play_requests.push(PlayRequest::Audio(PlayerAudio::BgmVolumeOnDuringFanfare));
            }
        } else if self.action_var1 != 0 {
            self.action_var2 = 60;
            // D_808545E4: 5 in front.
            let pos = self.get_relative_position(self.actor.world_pos, Vec3::new(0.0, 0.0, 5.0));
            self.play_requests.push(PlayRequest::SpawnReviveFairy(pos));
            self.play_sfx(NA_SE_EV_FIATY_HEAL - SFX_FLAG);
            self.play_requests.push(PlayRequest::OnePointCutscene { cs_id: 9908, timer: 125, player: true, parent: CAM_ID_MAIN });
        } else if env.game_over_state == GAMEOVER_DEATH_WAIT_GROUND {
            self.play_requests.push(PlayRequest::GameOverState(GAMEOVER_DEATH_DELAY_MENU));
        }
    }

    /// `Player_Action_80843CEC`: dying on the ground. Without the Goron Tunic, a hot room, a
    /// void floor or a hot floor set Link burning again. At the animation's end, `func_80843AE8`;
    /// before it, the fall's sounds (`D_808545F0`, or the shock's bound at frame 88).
    fn action_80843cec(&mut self, env: &Env) {
        if self.current_tunic != PLAYER_TUNIC_GORON {
            let hot_floor = self.s.floor_type.wrapping_sub(FLOOR_TYPE_2) <= FLOOR_TYPE_3 - FLOOR_TYPE_2;
            let floor_hurts = self.actor.floor_poly.is_some_and(|f| env.col.flag27(f));
            if env.room_behavior_type2 == ROOM_ENV_HOT || self.s.floor_type == FLOOR_TYPE_9 || (hot_floor && !floor_hurts) {
                self.func_8083821C(env);
            }
        }
        self.decelerate_to_zero();
        if self.skel.update(env.data) {
            if self.actor.category == ACTORCAT_PLAYER {
                self.func_80843AE8(env);
            }
            return;
        }
        if self.skel.animation == env.data.anim("link_derth_rebirth") {
            self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808545F0"));
        } else if self.skel.animation == env.data.anim("link_normal_electric_shock_end") && self.skel.on_frame(88.0) {
            self.play_floor_sfx(NA_SE_PL_BOUND);
        }
    }

    /// `Player_Action_8084E368`: dying while swimming; `func_80843AE8` at the animation's end.
    fn action_8084e368(&mut self, env: &Env) {
        self.func_8084B000();
        if self.skel.update(env.data) {
            self.func_80843AE8(env);
        }
        let yaw = self.actor.shape_rot.y;
        self.linear_velocity = self.func_8084AEEC(self.linear_velocity, 0.0, yaw);
    }

    /// `func_8083EC18`: onto the wall in front if it's 79 tall and climbable: vines and
    /// climbable walls (`WALL_FLAG_3`) from where Link is, a ladder (`WALL_FLAG_1`) lined up to
    /// its rungs, or a ladder's top (`WALL_FLAG_2`) turning round to climb down.
    fn func_8083EC18(&mut self, env: &Env, arg2: u32) -> bool {
        let data = env.data;
        let col = env.col;
        if self.wall_height < 79.0 {
            return false;
        }
        if !(self.state1 & STATE1_27 == 0 || self.current_boots == PLAYER_BOOTS_IRON || self.actor.y_dist_to_water < self.age.unk_2C) {
            return false;
        }
        let Some(wall) = self.actor.wall_poly else { return false };
        let sp8c: i8 = if arg2 & WALL_FLAG_3 != 0 { 2 } else { 0 };
        if !(sp8c != 0 || arg2 & WALL_FLAG_1 != 0 || col.wall_flags(wall) & WALL_FLAG_2 != 0) {
            return false;
        }
        let (mut phi_f20, mut phi_f12) = (0.0f32, 0.0f32);
        let (sp80, sp7c);
        if sp8c != 0 {
            sp80 = self.actor.world_pos.x;
            sp7c = self.actor.world_pos.z;
        } else {
            // The wall triangle's horizontal middle, and its lowest point.
            let v = col.poly_vertices(wall);
            let (mut x0, mut x1, mut z0, mut z1) = (v[0].x, v[0].x, v[0].z, v[0].z);
            phi_f20 = v[0].y;
            for p in &v[1..] {
                if x0 > p.x {
                    x0 = p.x;
                } else if x1 < p.x {
                    x1 = p.x;
                }
                if z0 > p.z {
                    z0 = p.z;
                } else if z1 < p.z {
                    z1 = p.z;
                }
                if phi_f20 > p.y {
                    phi_f20 = p.y;
                }
            }
            sp80 = (x0 + x1) * 0.5;
            sp7c = (z0 + z1) * 0.5;
            let n = col.poly_normal(wall);
            phi_f12 = ((self.actor.world_pos.x - sp80) * n.z) - ((self.actor.world_pos.z - sp7c) * n.x);
            let sp48 = self.actor.world_pos.y - phi_f20;
            // The height to the next rung, 15 apart, in double precision as written.
            const RUNG: f64 = 15.000000223517418;
            phi_f20 = ((((sp48 as f64 / RUNG) + 0.5) as i32 as f32) as f64 * RUNG - sp48 as f64) as f32;
            phi_f12 = phi_f12.abs();
        }
        if phi_f12 >= 8.0 {
            return false;
        }
        let n = col.poly_normal(wall);
        let mut sp34 = self.wall_distance;
        self.setup_wait_for_put_away(data, env, A74::ClimbStart);
        self.state1 |= STATE1_21;
        self.state1 &= !STATE1_27;
        let anim;
        if sp8c != 0 || arg2 & WALL_FLAG_1 != 0 {
            self.action_var1 = sp8c;
            if sp8c != 0 {
                anim = if self.grounded() { data.anim("link_normal_Fclimb_startA") } else { data.anim("link_normal_Fclimb_hold2upL") };
                sp34 = (self.age.wall_radius - 1.0) - sp34;
            } else {
                anim = self.age.climb.unk_A4;
                sp34 -= 1.0;
            }
            self.action_var2 = -2;
            self.actor.world_pos.y += phi_f20;
            self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
            self.actor.shape_rot.y = self.current_yaw;
        } else {
            anim = self.age.climb.unk_A8;
            self.action_var2 = -4;
            self.current_yaw = self.actor.wall_yaw;
            self.actor.shape_rot.y = self.current_yaw;
        }
        self.actor.world_pos.x = (sp34 * n.x) + sp80;
        self.actor.world_pos.z = (sp34 * n.z) + sp7c;
        self.func_80832224();
        self.actor.prev_pos = self.actor.world_pos;
        self.skel.play_once(data, anim);
        self.start_anim_movement(0x9F);
        true
    }

    /// `func_8083F360`: keep to the wall: a line from `arg4` to `arg3` ahead at height `arg1`;
    /// on the wall, face it and stand `arg2` off it. True while there's a wall.
    fn func_8083F360(&mut self, env: &Env, arg1: f32, arg2: f32, arg3: f32, arg4: f32) -> bool {
        let (c, s) = (cos_s(self.actor.shape_rot.y), sin_s(self.actor.shape_rot.y));
        let y = self.actor.world_pos.y + arg1;
        let a = Vec3::new(self.actor.world_pos.x + arg4 * s, y, self.actor.world_pos.z + arg4 * c);
        let b = Vec3::new(self.actor.world_pos.x + arg3 * s, y, self.actor.world_pos.z + arg3 * c);
        let hit = env.col.entity_line_test(a, b, true, false, false, true);
        self.actor.wall_poly = hit.map(|h| h.1);
        if let Some((p, poly)) = hit {
            self.actor.bg_check_flags |= BGCHECKFLAG_PLAYER_WALL_INTERACT;
            self.s.wall_flags = env.col.wall_flags(poly);
            let n = env.col.poly_normal(poly);
            let t = atan2_s(-n.z, -n.x);
            scaled_step_to_s(&mut self.actor.shape_rot.y, t, 800);
            self.current_yaw = self.actor.shape_rot.y;
            self.actor.world_pos.x = p.x - sin_s(self.actor.shape_rot.y) * arg2;
            self.actor.world_pos.z = p.z - cos_s(self.actor.shape_rot.y) * arg2;
            return true;
        }
        self.actor.bg_check_flags &= !BGCHECKFLAG_PLAYER_WALL_INTERACT;
        false
    }

    /// `func_8083FBC0`: let go on A, or when the wall isn't climbable any more.
    fn func_8083FBC0(&mut self, env: &Env) -> bool {
        let f = self.s.wall_flags;
        let flag2 = self.actor.wall_poly.is_some_and(|w| env.col.wall_flags(w) & WALL_FLAG_2 != 0);
        if !self.input.press.held(BTN_A) && self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && (f & WALL_FLAG_3 != 0 || f & WALL_FLAG_1 != 0 || flag2) {
            return false;
        }
        self.func_8083FB7C(env.data);
        self.play_voice_sfx(NA_SE_VO_LI_AUTO_JUMP);
        true
    }

    /// `func_8083FB7C`: off the wall, falling.
    fn func_8083FB7C(&mut self, data: &GameData) {
        self.state1 &= !(STATE1_21 | STATE1_27);
        self.func_80837B9C(data);
        self.linear_velocity = -0.4;
    }

    /// `func_8083973C`: the floor below a point `off` ahead of Link (`Player_GetRelativePosition`,
    /// `BgCheck_EntityRaycastDown3`).
    fn func_8083973C(&self, env: &Env, off: Vec3) -> f32 {
        let p = self.get_relative_position(self.actor.world_pos, off);
        env.col.entity_raycast_down(p).0
    }

    /// `func_8083F070`: step off the ladder (`Player_Action_8084C5F8`).
    fn func_8083F070(&mut self, data: &GameData, anim: AnimId) {
        self.setup_action_preserve_anim_movement(data, Action::ClimbEnd, 0);
        self.skel.play_once_set_speed(data, anim, 4.0 / 3.0);
    }

    /// `LinkAnimation_Change(anim, -1, lastFrame, 0, ANIMMODE_ONCE, 0)`: an animation played
    /// backwards (climbing down).
    fn play_backwards(&mut self, data: &GameData, anim: AnimId) {
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, -1.0, last, 0.0, ANIMMODE_ONCE, 0.0);
    }

    /// `Player_Action_8084BF1C`: climbing. Up and down one rung per animation (sideways on vines), at a
    /// speed from the stick; off the top onto the ledge (vines) or the ladder's top step, off
    /// the bottom near the floor.
    fn action_8084bf1c(&mut self, env: &Env) {
        let data = env.data;
        let mut sp84 = self.input.rel.stick_y as i32;
        let mut sp80 = self.input.rel.stick_x as i32;
        self.fall_start_height = self.actor.world_pos.y as i32 as i16;
        self.state2 |= STATE2_6;
        let mut phi_f0 = if self.action_var1 != 0 && sp84.abs() < sp80.abs() {
            sp84 = 0;
            sp80.abs() as f32 * 0.0325
        } else {
            sp80 = 0;
            sp84.abs() as f32 * 0.05
        };
        phi_f0 = phi_f0.clamp(1.0, 3.35);
        let phi_f2 = if self.skel.play_speed >= 0.0 { 1.0 } else { -1.0 };
        self.skel.play_speed = phi_f2 * phi_f0;
        if self.action_var2 >= 0 {
            // (A DynaPoly wall carries Link along: no climbable dyna walls are ported.)
            self.actor.update_bg_check_info(env.col, 26.0, 6.0, self.age.ceiling_check_height, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2);
            let r = self.age.unk_3C;
            self.func_8083F360(env, 26.0, r, 50.0, -20.0);
        }
        if (self.action_var2 < 0 || !self.func_8083FBC0(env)) && self.skel.update(data) {
            if self.action_var2 < 0 {
                self.action_var2 = (self.action_var2 as i32).abs() as i16 & 1;
                return;
            }
            let c = self.age.climb;
            if sp84 != 0 {
                let mut sp68 = (self.action_var1 as i32 + self.action_var2 as i32) as usize;
                if sp84 > 0 {
                    // D_8085488C = { 0, unk_40, 26 }: the ledge above.
                    let temp_f0 = self.func_8083973C(env, Vec3::new(0.0, self.age.unk_40, 26.0));
                    if self.actor.world_pos.y < temp_f0 {
                        if self.action_var1 != 0 {
                            self.actor.world_pos.y = temp_f0;
                            self.state1 &= !STATE1_21;
                            if let Some(w) = self.actor.wall_poly {
                                let r = self.age.unk_3C;
                                self.func_8083A5C4(data, env, w, r, data.anim("link_normal_jump_climb_up_free"));
                            }
                            self.current_yaw = self.current_yaw.wrapping_add(i16::MIN);
                            self.actor.shape_rot.y = self.current_yaw;
                            self.func_8083A9B8(data, data.anim("link_normal_jump_climb_up_free"));
                            self.state1 |= STATE1_14;
                        } else {
                            let a = c.unk_CC[self.action_var2 as usize & 1];
                            self.func_8083F070(data, a);
                        }
                    } else {
                        self.skel.prev_transl = c.unk_4A[sp68.min(3)];
                        self.skel.play_once(data, c.unk_AC[sp68.min(3)]);
                    }
                } else if (self.actor.world_pos.y - self.actor.floor_height) < 15.0 {
                    if self.action_var1 != 0 {
                        self.func_8083FB7C(data);
                    } else {
                        if self.action_var2 != 0 {
                            self.skel.prev_transl = c.unk_44;
                        }
                        let a = c.unk_C4[self.action_var2 as usize & 1];
                        self.func_8083F070(data, a);
                        self.action_var2 = 1;
                    }
                } else {
                    sp68 ^= 1;
                    self.skel.prev_transl = c.unk_62[sp68.min(3)];
                    let a1 = c.unk_AC[sp68.min(3)];
                    self.play_backwards(data, a1);
                }
                self.action_var2 ^= 1;
            } else if self.action_var1 != 0 && sp80 != 0 {
                let a2 = c.unk_BC[self.action_var2 as usize & 1];
                if sp80 > 0 {
                    self.skel.prev_transl = c.unk_7A[self.action_var2 as usize & 1];
                    self.skel.play_once(data, a2);
                } else {
                    self.skel.prev_transl = c.unk_86[self.action_var2 as usize & 1];
                    self.play_backwards(data, a2);
                }
            } else {
                self.state2 |= STATE2_12;
            }
            return;
        }
        if self.action_var2 < 0 {
            let f = |p: &Self, frames: &[f32]| frames.iter().any(|&fr| p.skel.on_frame(fr));
            if (self.action_var2 == -2 && f(self, &[14.0, 29.0])) || (self.action_var2 == -4 && f(self, &[22.0, 35.0, 49.0, 55.0])) {
                self.func_8084BEE4();
            }
            return;
        }
        if self.skel.on_frame(if self.skel.play_speed > 0.0 { 20.0 } else { 0.0 }) {
            self.func_8084BEE4();
        }
    }

    /// `func_8084BEE4`: a hand or foot on the ladder, or on the wall.
    fn func_8084BEE4(&mut self) {
        self.play_sfx(if self.action_var1 != 0 { NA_SE_PL_WALK_WALL } else { NA_SE_PL_WALK_LADDER });
    }

    /// `Player_Action_8084C5F8`: the step off a ladder, standing at its end.
    fn action_8084c5f8(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_6;
        let temp = self.try_action_interrupt(env, 4.0);
        if temp == 0 {
            self.state1 &= !STATE1_21;
            return;
        }
        if temp > 0 || self.skel.update(data) {
            self.func_8083C0E8(data);
            self.state1 &= !STATE1_21;
            return;
        }
        // D_80854898, D_808548A0: the steps' frames.
        let mut sp38 = [10.0, 20.0];
        if self.action_var2 != 0 {
            self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808548A8"));
            sp38 = [40.0, 50.0];
        }
        if self.skel.on_frame(sp38[0]) || self.skel.on_frame(sp38[1]) {
            let p = self.actor.world_pos + Vec3::new(0.0, 20.0, 0.0);
            let (h, poly) = env.col.entity_raycast_down(p);
            if h != 0.0 {
                // SurfaceType_GetMaterial: the floor's type, not its sound's id.
                self.floor_sfx_offset = poly.map(|g| env.col.sfx_type(g) as u16).unwrap_or(0);
                self.play_landing_sfx();
            }
        }
    }

    /// `Player_Action_80845668`: stepping up onto a ledge (100/150 step-up animations, the model
    /// offset `shape.yOffset` easing back to 0), or the tall-ledge jump that ends in a mid-air grab.
    fn action_80845668(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        let sp3c = self.skel.update(data);
        if self.skel.animation == data.anim("link_normal_250jump_start") {
            self.linear_velocity = 1.0;
            if self.skel.on_frame(8.0) {
                let mut t = self.wall_height.min(self.age.wall_probe_height);
                t *= if self.state1 & STATE1_27 != 0 { 0.085 } else { 0.072 };
                if !self.adult {
                    t += 1.0;
                }
                self.func_80838940(data, None, t, NA_SE_VO_LI_AUTO_JUMP);
                self.action_var2 = -1;
            }
        } else {
            let temp2 = self.try_action_interrupt(env, 4.0);
            if temp2 == 0 {
                self.state1 &= !(STATE1_14 | STATE1_18);
                return;
            }
            if sp3c || temp2 > 0 {
                self.func_8083C0E8(data);
                self.state1 &= !(STATE1_14 | STATE1_18);
                return;
            }
            let a = self.skel.animation;
            let temp3 = if a == data.anim("link_swimer_swim_15step_up") {
                if self.skel.on_frame(30.0) {
                    self.func_8083D0A8(env, 10.0);
                }
                50.0
            } else if a == data.anim("link_normal_150step_up") {
                30.0
            } else if a == data.anim("link_normal_100step_up") {
                16.0
            } else {
                0.0
            };
            if self.skel.on_frame(temp3) {
                self.play_landing_sfx();
                self.play_voice_sfx(NA_SE_VO_LI_CLIMB_END);
            }
            if a == data.anim("link_normal_100step_up") || self.skel.cur_frame > 5.0 {
                if self.action_var2 == 0 {
                    self.play_jumping_sfx();
                    self.action_var2 = 1;
                }
                step_to_f(&mut self.actor.shape_y_offset, 0.0, 150.0);
            }
        }
    }

    /// `func_8083A4A8`: the automatic jump off a ledge.
    fn func_8083A4A8(&mut self, data: &GameData) {
        let yaw_diff = self.current_yaw.wrapping_sub(self.actor.shape_rot.y);
        let anim = if abs16(yaw_diff) < 0x1000 && self.linear_velocity > 4.0 {
            data.anim("link_normal_run_jump")
        } else {
            data.anim("link_normal_jump")
        };
        let r = &self.regs;
        let vy = if self.linear_velocity > r.ireg(66) as f32 / 100.0 {
            r.ireg(67) as f32 / 100.0
        } else {
            (r.ireg(68) as f32 / 100.0) + ((r.ireg(69) as f32 * self.linear_velocity) / 1000.0)
        };
        self.func_80838940(data, Some(anim), vy, NA_SE_VO_LI_AUTO_JUMP);
        self.action_var2 = 1;
    }

    /// `func_80838940`: start a jump with vertical speed `vy`: the jump's sound and Link's
    /// voice `sfx_id`.
    fn func_80838940(&mut self, data: &GameData, anim: Option<AnimId>, vy: f32, sfx_id: u16) {
        self.setup_action(data, Action::Midair, 1);
        if let Some(a) = anim {
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
        }
        self.actor.velocity.y = vy * self.s.speed_scale;
        self.hover_boots_timer = 0;
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.play_jumping_sfx();
        self.play_voice_sfx(sfx_id);
        self.state1 |= STATE1_18;
    }

    // ================================================================================
    // Action setup and shared helpers

    /// `Player_SetupAction`: switch action function. A change of item (the shield held, `itemAction`
    /// -1) goes back to the held item's models (`func_8008EC70`) unless `flags` 1 keeps the
    /// shield; without `flags` 1 the upper body goes back to the held item's action
    /// (`func_80834644`) and the shield down.
    fn setup_action(&mut self, data: &GameData, action: Action, flags: i32) -> bool {
        if self.action == action {
            return false;
        }
        // Leaving the ocarina: it stops; leaving a spell's casting, its camera ends.
        if self.action == Action::CastSpell {
            self.func_80832340();
        } else if self.action == Action::Ocarina {
            self.play_requests.push(PlayRequest::OcarinaSetInstrument(oot_game::audio::ocarina::OCARINA_INSTRUMENT_OFF));
            self.state2 &= !(STATE2_24 | STATE2_25);
        }
        self.action = action;
        if self.item_ap != self.held_item_ap && (flags & 1 == 0 || self.state1 & STATE1_22 == 0) {
            self.func_8008ec70(data);
        }
        if flags & 1 == 0 && self.state1 & STATE1_11 == 0 {
            self.func_80834644(data);
            self.state1 &= !STATE1_22;
        }
        self.finish_anim_movement();
        self.state1 &= !(STATE1_2 | STATE1_6 | STATE1_26 | STATE1_28 | STATE1_29 | STATE1_31);
        self.state2 &= !(STATE2_19 | STATE2_27 | STATE2_28);
        self.state3 &= !(STATE3_1 | STATE3_3 | STATE3_7);
        self.action_var1 = 0;
        self.action_var2 = 0;
        self.idle_type = 0;
        self.func_808326F0();
        true
    }

    /// `func_80834644`: the upper body back to the held item's action (an item change in progress
    /// finished: `Player_FinishItemChange`), nothing held up (`Player_DetachHeldActor`), no change
    /// pending.
    fn func_80834644(&mut self, data: &GameData) {
        if self.upper == UpperAction::Change {
            self.finish_item_change(data);
        }
        let f = self.upper_for(data, self.held_item_ap);
        self.set_upper_action_func(f);
        self.unk_834 = 0;
        self.idle_type = 0;
        self.detach_held_actor(data);
        self.state1 &= !STATE1_8;
    }

    /// `Player_IsChildWithHylianShield`.
    fn is_child_with_hylian_shield(&self) -> bool {
        !self.adult && self.current_shield == PLAYER_SHIELD_HYLIAN
    }

    /// `Player_HoldsTwoHandedWeapon`: the Biggoron's Sword through the hammer.
    fn holds_two_handed_weapon(&self, data: &GameData) -> bool {
        let it = &data.items;
        (it.ap("SWORD_BIGGORON")..=it.ap("HAMMER")).contains(&self.held_item_ap)
    }

    /// `Player_CheckHostileLockOn`.
    fn check_hostile_lock_on(&self) -> bool {
        self.state1 & STATE1_4 != 0
    }

    /// `Player_SetModelsForHoldingShield`: guarding with nothing else in hand (or the item in
    /// hand being the one held), the shield goes into the right hand (`PLAYER_MODELTYPE_RH_SHIELD`,
    /// the sheath without it: `SHEATH_18` to `_16`, `_19` to `_17`), with the guard's animation
    /// type (`PLAYER_ANIMTYPE_2`) and no item action (-1).
    fn set_models_for_holding_shield(&mut self, data: &GameData) {
        if self.state1 & STATE1_22 != 0 && (self.item_ap < 0 || self.item_ap == self.held_item_ap) && !self.holds_two_handed_weapon(data) && !self.is_child_with_hylian_shield() {
            self.holding_shield = true;
            self.model_anim_type = 2;
            self.item_ap = -1;
        }
    }

    /// `func_8008EC70`: back to the held item's action and models.
    fn func_8008ec70(&mut self, data: &GameData) {
        self.item_ap = self.held_item_ap;
        let g = self.action_to_model_group(data, self.held_item_ap);
        self.player_set_model_group(data, g);
        self.unk_6AD = 0;
    }

    /// `func_808346C4`: the shield's upper-body action (`func_80834B5C`); the animation raising it
    /// from the stance's lead foot (`unk_870`: `D_808543A4`, `D_808543AC`).
    fn func_808346c4(&mut self, data: &GameData) -> AnimId {
        self.set_upper_action_func(UpperAction::ShieldUp);
        self.detach_held_actor(data);
        let two = self.holds_two_handed_weapon(data);
        let name = match (self.unk_870 < 0.5, two) {
            (true, false) => "link_anchor_waitR2defense",
            (true, true) => "link_anchor_waitR2defense_long",
            (false, false) => "link_anchor_waitL2defense",
            (false, true) => "link_anchor_waitL2defense_long",
        };
        data.anim(name)
    }

    /// `func_80834758`: R while Z-targeting raises the shield on the upper body (not riding, not
    /// in a cutscene's hold, nothing being changed, a shield worn and not the child's Hylian
    /// Shield): its animation at its last frame, `NA_SE_IT_SHIELD_POSTURE`.
    fn func_80834758(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.state1 & (STATE1_22 | STATE1_23 | STATE1_29) == 0
            && self.shooting_gallery_status == 0
            && self.held_item_ap == self.item_ap
            && self.current_shield != 0
            && !self.is_child_with_hylian_shield()
            && self.is_z_targeting()
            && self.input.cur.held(eng_input::pad::BTN_R)
        {
            let anim = self.func_808346c4(data);
            let frame = data.anims[anim].last_frame();
            self.skel2.change(data, anim, 1.0, frame, frame, ANIMMODE_ONCE, 0.0);
            self.play_sfx(NA_SE_IT_SHIELD_POSTURE);
            return true;
        }
        false
    }

    /// `func_80834894`: lowering the shield: the raise played backwards (`func_80834C74`), the
    /// held item's models back, `NA_SE_IT_SHIELD_REMOVE`.
    fn func_80834894(&mut self, data: &GameData) {
        self.set_upper_action_func(UpperAction::ShieldDown);
        if self.item_ap < 0 {
            self.func_8008ec70(data);
        }
        self.skel2.reverse();
        self.play_sfx(NA_SE_IT_SHIELD_REMOVE);
    }

    /// `func_80834B5C`: the shield up while R is held, else coming down.
    fn func_80834b5c(&mut self, env: &Env) -> bool {
        let data = env.data;
        self.skel2.update(data);
        if !self.input.cur.held(eng_input::pad::BTN_R) {
            self.func_80834894(data);
        } else {
            self.state1 |= STATE1_22;
            self.set_models_for_holding_shield(data);
        }
        true
    }

    /// `func_80834BD4`: the hit's recoil on the upper body; once played, the shield up again.
    fn func_80834bd4(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.skel2.update(data) {
            let anim = self.func_808346c4(data);
            let frame = data.anims[anim].last_frame();
            self.skel2.change(data, anim, 1.0, frame, frame, ANIMMODE_ONCE, 0.0);
        }
        self.state1 |= STATE1_22;
        self.set_models_for_holding_shield(data);
        true
    }

    /// `func_80834C74`: the shield coming down; once down (or with B pressed), the held item's
    /// upper-body action again, on the wait loop.
    fn func_80834c74(&mut self, env: &Env) -> bool {
        let data = env.data;
        self.s.use_held_item = self.s.held_item_button_is_held_down;
        if self.s.use_held_item || self.skel2.update(data) {
            let f = self.upper_for(data, self.held_item_ap);
            self.set_upper_action_func(f);
            let a = self.anim(data, group::WAIT);
            self.skel2.play_loop(data, a);
            self.idle_type = 0;
            self.run_upper(env);
            return false;
        }
        true
    }

    /// `Player_ActionHandler_11`: R guards (a shield worn; the child's Hylian Shield always,
    /// another only when not Z-targeting): the guard's first frame (its animation at the end),
    /// `NA_SE_IT_SHIELD_POSTURE`; the lock-on weight `unk_86C` set as it starts.
    fn action_handler_11(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.shooting_gallery_status == 0
            && self.current_shield != 0
            && self.input.cur.held(eng_input::pad::BTN_R)
            && (self.is_child_with_hylian_shield() || (!self.friendly_lock_on_or_parallel() && self.focus_actor.is_none()))
        {
            self.func_80832318();
            self.detach_held_actor(data);
            if self.setup_action(data, Action::Guard, 0) {
                self.state1 |= STATE1_22;
                let anim = if !self.is_child_with_hylian_shield() {
                    self.set_models_for_holding_shield(data);
                    self.anim(data, group::DEFENSE)
                } else {
                    data.anim("clink_normal_defense_ALL")
                };
                if anim != self.skel.animation {
                    if self.check_hostile_lock_on() {
                        self.unk_86c = 1.0;
                    } else {
                        self.unk_86c = 0.0;
                        self.func_80833C3C();
                    }
                    self.upper_limb_rot_x = 0;
                    self.upper_limb_rot_y = 0;
                    self.upper_limb_rot_z = 0;
                }
                let frame = data.anims[anim].last_frame();
                self.skel.change(data, anim, 1.0, frame, frame, ANIMMODE_ONCE, 0.0);
                if self.is_child_with_hylian_shield() {
                    // ANIM_FLAG_DISABLE_CHILD_ROOT_ADJUSTMENT.
                    self.start_anim_movement(4);
                }
                self.play_sfx(NA_SE_IT_SHIELD_POSTURE);
            }
            return true;
        }
        false
    }

    /// `Player_Action_80843188`: guarding. Once the guard's animation is up, the defence's wait
    /// loops; the stick tilts the shield (the focus's pitch up to 3500, the upper body's yaw),
    /// relative to the camera. B stabs from behind it (`func_808428D8`), the stab's sword active
    /// until its frame 2 with the walls' recoil (`func_80842DF4`). Climbing, talking or picking
    /// up interrupts it (`func_80842964`); letting go of R ends it: the guard's end, the held
    /// item's models back, `NA_SE_IT_SHIELD_REMOVE`.
    fn action_80843188(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            if !self.is_child_with_hylian_shield() {
                let a = self.anim(data, group::DEFENSE_WAIT);
                self.skel.play_loop(data, a);
            }
            self.action_var2 = 1;
            self.action_var1 = 0;
        }
        if !self.is_child_with_hylian_shield() {
            self.state1 |= STATE1_22;
            self.update_upper_body(env);
            self.state1 &= !STATE1_22;
        }
        self.decelerate_to_zero();
        if self.action_var2 != 0 {
            let sp54 = self.input.rel.stick_y as f32 * 100.0;
            let sp50 = self.input.rel.stick_x as f32 * -120.0;
            let sp4e = self.actor.shape_rot.y.wrapping_sub(env.cam_input_yaw);
            let sp40 = cos_s(sp4e);
            let mut sp4c = ((sin_s(sp4e) * sp50) + (sp54 * sp40)) as i32 as i16;
            let sp40 = cos_s(sp4e);
            let sp4a = ((sp50 * sp40) - (sin_s(sp4e) * sp54)) as i32 as i16;
            if sp4c > 3500 {
                sp4c = 3500;
            }
            let mut sp48 = ((sp4c as i32 - self.actor.focus_rot.x as i32).abs() as f32 * 0.25) as i32 as i16;
            if sp48 < 100 {
                sp48 = 100;
            }
            let mut sp46 = ((sp4a as i32 - self.upper_limb_rot_y as i32).abs() as f32 * 0.25) as i32 as i16;
            if sp46 < 50 {
                sp46 = 50;
            }
            scaled_step_to_s(&mut self.actor.focus_rot.x, sp4c, sp48);
            self.upper_limb_rot_x = self.actor.focus_rot.x;
            scaled_step_to_s(&mut self.upper_limb_rot_y, sp4a, sp46);
            if self.action_var1 != 0 {
                if !self.func_80842df4(env) {
                    if self.skel.cur_frame < 2.0 {
                        self.func_80833A20(env, 1);
                    }
                } else {
                    self.action_var2 = 1;
                    self.action_var1 = 0;
                }
            } else if !self.func_80842964(env) {
                if self.action_handler_11(env) {
                    self.func_808428d8(env);
                } else {
                    self.state1 &= !STATE1_22;
                    self.func_80832318();
                    if self.is_child_with_hylian_shield() {
                        self.func_8083A060(data);
                        let a = data.anim("clink_normal_defense_ALL");
                        let last = data.anims[a].last_frame();
                        self.skel.change(data, a, 1.0, last, 0.0, ANIMMODE_ONCE, 0.0);
                        self.start_anim_movement(4);
                    } else {
                        if self.item_ap < 0 {
                            self.func_8008ec70(data);
                        }
                        let a = self.anim(data, group::DEFENSE_END);
                        self.func_8083A098(data, a);
                    }
                    self.play_sfx(NA_SE_IT_SHIELD_REMOVE);
                    return;
                }
            } else {
                return;
            }
        }
        self.state1 |= STATE1_22;
        self.set_models_for_holding_shield(data);
        // UNK6AE_ROT_FOCUS_X | UNK6AE_ROT_UPPER_X | UNK6AE_ROT_UPPER_Y.
        self.unk_6AE_rot_flags |= 0x01 | 0x40 | 0x80;
    }

    /// `func_80842964`: climbing on (`Player_ActionHandler_13`), talking or picking up
    /// (`Player_ActionHandler_2`) interrupts the guard.
    fn func_80842964(&mut self, env: &Env) -> bool {
        self.action_handler_13(env) || self.action_handler_talk(env) || self.action_handler_2(env)
    }

    /// `func_808428D8`: B with a sword stabs from the guard (`link_normal_defense_kiru`,
    /// `PLAYER_MWA_STAB_1H`), towards where the upper body aims.
    fn func_808428d8(&mut self, env: &Env) -> bool {
        let data = env.data;
        if !self.is_child_with_hylian_shield() && Self::melee_weapon(self.held_item_ap) != 0 && self.s.use_held_item {
            let a = data.anim("link_normal_defense_kiru");
            self.skel.play_once(data, a);
            self.action_var1 = 1;
            self.melee_weapon_animation = data.items.mwa("STAB_1H");
            self.current_yaw = self.actor.shape_rot.y.wrapping_add(self.upper_limb_rot_y);
            return true;
        }
        false
    }

    /// `Player_Action_808435C4`: pushed back by a hit on the shield. Outside the guard, the
    /// upper body's recoil (`func_80834BD4`) plays to the shield up again, or to an interrupt,
    /// then the targeting stance; in the guard, the body's recoil, then the guard again at its
    /// end.
    fn action_808435c4(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.action_var1 == 0 {
            self.s.item_action = self.update_upper_body(env) as i32;
            if self.upper == UpperAction::ShieldUp || self.try_action_interrupt_upper(env, 4.0) >= 1 {
                self.setup_action(data, Action::TargetIdle, 1);
            }
        } else {
            let r = self.try_action_interrupt(env, 4.0);
            if r != 0 && (r >= 1 || self.skel.update(data)) {
                self.setup_action(data, Action::Guard, 1);
                self.state1 |= STATE1_22;
                self.set_models_for_holding_shield(data);
                let anim = self.anim(data, group::DEFENSE);
                let frames = data.anims[anim].last_frame();
                self.skel.change(data, anim, 1.0, frames, frames, ANIMMODE_ONCE, 0.0);
            }
        }
    }

    /// `Player_TryActionInterrupt` on the upper body's animation (`upperSkelAnime`).
    fn try_action_interrupt_upper(&mut self, env: &Env, arg3: f32) -> i32 {
        if (self.skel2.end_frame - arg3) <= self.skel2.cur_frame {
            if self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST_IDLE, true) {
                return 0;
            }
            if self.get_movement_speed_and_yaw(env, 0.018).0 {
                return 1;
            }
        }
        -1
    }

    /// `func_80842D20`: the sword's rebound (`Player_Action_808505DC`; not out of the guard):
    /// `D_808545CC`'s rebound by the weapon's length and the lock-on; pushed back at 18.
    fn func_80842d20(&mut self, env: &Env) {
        let data = env.data;
        if self.action != Action::Guard {
            self.func_80832440();
            self.setup_action(data, Action::Rebound, 0);
            let sp28 = if self.check_hostile_lock_on() { 2 } else { 0 };
            let names = ["link_fighter_rebound", "link_fighter_rebound_long", "link_fighter_reboundR", "link_fighter_rebound_longR"];
            let a = data.anim(names[self.holds_two_handed_weapon(data) as usize + sp28]);
            // Player_AnimPlayOnceAdjusted.
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
        }
        self.request_rumble(180, 20, 100);
        self.linear_velocity = -18.0;
        self.func_80842cf0(env);
    }

    /// `Player_RequestRumble` (every caller at distance 0): Link's own only.
    fn request_rumble(&mut self, source_strength: u8, duration: u8, decrease_rate: u8) {
        if self.is_link() {
            self.play_requests.push(PlayRequest::Rumble { source_strength, duration, decrease_rate });
        }
    }

    /// `Player_DetectRumbleSecrets`: with the Stone of Agony, a rumble the more often the nearer a
    /// secret is, from 200 away.
    fn detect_rumble_secrets(&mut self, env: &Env) {
        if env.io.borrow().save.check_quest_item(oot_game::item::QUEST_STONE_OF_AGONY) {
            self.unk_6a0 += (200000.0 - self.closest_secret_dist_sq * 5.0).max(0.0);
            if self.unk_6a0 > 4000000.0 {
                self.unk_6a0 = 0.0;
                self.request_rumble(120, 20, 10);
            }
        }
    }

    /// `func_80842A28`: the hammer strikes: the quake (27767, 7 high, 20 frames),
    /// `actorCtx.unk_02` 4 (what enemies and rusted switches near read as its shock wave),
    /// the rumble and `NA_SE_IT_HAMMER_HIT`.
    fn func_80842a28(&mut self) {
        self.play_requests.push(PlayRequest::Quake { speed: 27767, y: 7, duration: 20 });
        self.play_requests.push(PlayRequest::HammerShock);
        self.request_rumble(255, 20, 150);
        self.play_sfx(NA_SE_IT_HAMMER_HIT);
    }

    /// `func_80842A88`: one Deku Stick less, and what's left of it put away.
    fn func_80842a88(&mut self, env: &Env) {
        self.change_ammo(env, oot_game::item::ITEM_DEKU_STICK, -1);
        self.use_item(env.data, oot_game::item::ITEM_NONE);
    }

    /// `func_80842AC4`: a Deku Stick longer than half breaks on a hit: with sticks left, its far
    /// half flies off backwards from the right hand (`EffectSsStick_Spawn`), half of it stays
    /// (`unk_85C` 0.5) as it's put away, one stick less, `NA_SE_IT_WOODSTICK_BROKEN`. True for any
    /// such stick.
    fn func_80842ac4(&mut self, env: &Env) -> bool {
        if self.held_item_ap == env.data.items.ap("DEKU_STICK") && self.unk_85c > 0.5 {
            if env.io.borrow().save.ammo(oot_game::item::ITEM_DEKU_STICK) != 0 {
                let (pos, yaw) = (self.body_parts_pos[BODYPART_R_HAND], self.actor.shape_rot.y.wrapping_add(0x8000u16 as i16));
                env.io.borrow_mut().ss().stick_spawn(pos, yaw, self.adult);
                self.unk_85c = 0.5;
                self.func_80842a88(env);
                self.play_sfx(NA_SE_IT_WOODSTICK_BROKEN);
            }
            return true;
        }
        false
    }

    /// `func_80842B7C`: the Biggoron's Sword wears down a point a hit (`swordHealth`) unless it's
    /// the unbreakable one (`bgsFlag`); at 0 the blade flies off (`EffectSsStick_Spawn`), the
    /// knife's broken in the save (`func_800849EC`) and `NA_SE_IT_MAJIN_SWORD_BROKEN` sounds. True
    /// for the Biggoron's Sword.
    fn func_80842b7c(&mut self, env: &Env) -> bool {
        if self.held_item_ap != env.data.items.ap("SWORD_BIGGORON") {
            return false;
        }
        let broke = {
            let mut io = env.io.borrow_mut();
            if !io.save.bgs_flag && io.save.sword_health > 0 {
                io.save.sword_health -= 1;
                io.save.sword_health == 0
            } else {
                false
            }
        };
        if broke {
            let (pos, yaw) = (self.body_parts_pos[BODYPART_R_HAND], self.actor.shape_rot.y.wrapping_add(0x8000u16 as i16));
            let mut io = env.io.borrow_mut();
            io.ss().stick_spawn(pos, yaw, self.adult);
            oot_game::item::func_800849ec(&mut io.save);
            drop(io);
            self.play_sfx(NA_SE_IT_MAJIN_SWORD_BROKEN);
        }
        true
    }

    /// `func_80842CF0`: a stick breaks or the Biggoron's Sword wears (a wall struck, a rebound).
    fn func_80842cf0(&mut self, env: &Env) {
        self.func_80842ac4(env);
        self.func_80842b7c(env);
    }

    /// `func_80842DF4`: the swing's contact. A swing bounced off something hard (`AT_BOUNCED`)
    /// rebounds (`func_80842D20`) with the hit's freeze; from frame 2, the sword's tip 10 beyond
    /// the blade meeting a wall (`BgCheck_EntityLineTest1`) strikes sparks (wood's, or the shield
    /// particles with a soft or hard wall's sound) and pushes Link back at 14 (unless he's going
    /// backwards); the hammer's shakes the ground (`func_80842A28`) and rebounds. A hit on an actor freezes play a frame (not a sign's), and an electric
    /// backlash shocks Link (half a heart). True when the swing was cut short.
    fn func_80842df4(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.melee_weapon_state <= 0 {
            return false;
        }
        let spin = data.items.mwa("SPIN_ATTACK_1H");
        let q = &self.melee_weapon_quads;
        if self.melee_weapon_animation < spin {
            if q[0].base.at_flags & cc::AT_BOUNCED == 0 && q[1].base.at_flags & cc::AT_BOUNCED == 0 {
                if self.skel.cur_frame >= 2.0 {
                    let tip = self.melee_weapon_info[0].tip;
                    let base_to_tip = self.melee_weapon_info[0].base - tip;
                    let mut phi = base_to_tip.length();
                    if phi != 0.0 {
                        phi = (phi + 10.0) / phi;
                    }
                    let sp68 = tip + base_to_tip * phi;
                    // (SurfaceType_IsIgnoredByEntities: the entity line test skips those polys already.)
                    if let Some((sp5c, poly)) = env.col.entity_line_test(sp68, tip, true, false, false, true)
                        && env.col.floor_type(poly) != FLOOR_TYPE_6
                        && !self.func_8002f9ec(env, poly, sp5c)
                    {
                        // The hammer: the hit's freeze, its shock, the rebound.
                        if self.held_item_ap == data.items.ap("HAMMER") {
                            self.play_requests.push(PlayRequest::FreezeFlash);
                            self.func_80842a28();
                            self.func_80842d20(env);
                            return true;
                        }
                        if self.linear_velocity >= 0.0 {
                            let material = env.col.sfx_type(poly) as u16;
                            if material == SURFACE_MATERIAL_WOOD {
                                self.play_requests.push(PlayRequest::ShieldParticles { pos: sp5c, metal: false });
                                self.sfx(PlayerSfx::Actor(NA_SE_IT_REFLECTION_WOOD));
                            } else {
                                self.play_requests.push(PlayRequest::ShieldParticles { pos: sp5c, metal: true });
                                self.play_sfx(if material == SURFACE_MATERIAL_DIRT_SOFT { NA_SE_IT_WALL_HIT_SOFT } else { NA_SE_IT_WALL_HIT_HARD });
                            }
                            self.func_80842cf0(env);
                            self.linear_velocity = -14.0;
                            self.request_rumble(180, 20, 100);
                        }
                    }
                }
            } else {
                self.func_80842d20(env);
                self.play_requests.push(PlayRequest::FreezeFlash);
                return true;
            }
        }
        let q = &self.melee_weapon_quads;
        let temp1 = q[0].base.at_flags & cc::AT_HIT != 0 || q[1].base.at_flags & cc::AT_HIT != 0;
        if temp1 {
            if self.melee_weapon_animation < spin {
                // @bug (game): meleeWeaponQuads[temp1 ? 1 : 0] with temp1 a boolean is always the
                // second quad, whichever one hit.
                let at = self.melee_weapon_quads[1].base.at;
                if at.and_then(|h| env.target(h)).is_some_and(|a| a.id != crate::en_kanban::ACTOR_EN_KANBAN) {
                    self.play_requests.push(PlayRequest::FreezeFlash);
                }
            }
            if !self.func_80842ac4(env) && self.held_item_ap != data.items.ap("HAMMER") {
                self.func_80842b7c(env);
                if self.actor.col_chk_info.at_hit_backlash == cc::HIT_BACKLASH_ELECTRIC {
                    self.actor.col_chk_info.damage = 8;
                    let yaw = self.actor.shape_rot.y;
                    self.func_80837C0C(env, PLAYER_HIT_RESPONSE_ELECTRIFIED, 0.0, 0.0, yaw, 20);
                    return true;
                }
            }
        }
        false
    }

    /// `func_8002F9EC` (`z_actor.c`): the sword on a `FLOOR_TYPE_8` surface (Jabu-Jabu's
    /// flesh): `roomCtx.drawParams[0]` 1, blue blood and `NA_SE_IT_WALL_HIT_BUYO`.
    fn func_8002f9ec(&mut self, env: &Env, poly: eng_collision::bgcheck::PolyId, pos: Vec3) -> bool {
        if env.col.floor_type(poly) == FLOOR_TYPE_8 {
            self.play_requests.push(PlayRequest::RoomDrawParam0);
            self.play_requests.push(PlayRequest::Blood { kind: cc::BLOOD_BLUE, pos });
            self.play_sfx(NA_SE_IT_WALL_HIT_BUYO);
            return true;
        }
        false
    }

    /// `Player_Action_808505DC`: the rebound; from frame 6, standing.
    fn action_808505dc(&mut self, env: &Env) {
        let data = env.data;
        self.skel.update(data);
        self.decelerate_to_zero();
        if self.skel.cur_frame >= 6.0 {
            self.func_80839FFC(data);
        }
    }

    /// `Player_ZeroSpeedXZ`.
    fn zero_speed_xz(&mut self) {
        self.actor.speed_xz = 0.0;
        self.linear_velocity = 0.0;
    }

    /// `Player_ApplyYawFromAnim`: fold the root limb's yaw into the facing.
    fn apply_yaw_from_anim(&mut self) {
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.skel.joint[1][1]);
        self.skel.joint[1][1] = 0;
    }

    /// `Player_ResetAnimMovement`.
    fn reset_anim_movement(&mut self) {
        self.skel.prev_transl = self.skel.base_transl;
        self.skel.prev_rot = self.actor.shape_rot.y;
    }

    /// `Player_FinishAnimMovement`: end animation-driven movement.
    fn finish_anim_movement(&mut self) {
        if self.skel.move_flags != 0 {
            self.apply_yaw_from_anim();
            self.skel.joint[0][0] = self.skel.base_transl[0];
            self.skel.joint[0][2] = self.skel.base_transl[2];
            if self.skel.move_flags & 8 != 0 {
                if self.skel.move_flags & 2 != 0 {
                    self.skel.joint[0][1] = self.skel.prev_transl[1];
                }
            } else {
                self.skel.joint[0][1] = self.skel.base_transl[1];
            }
            self.reset_anim_movement();
            self.skel.move_flags = 0;
        }
    }

    /// `func_80832440`: drop interaction state when an action is interrupted. Carrying with
    /// nothing in hand (a lift that hadn't taken its actor yet) ends, and the offer goes with it
    /// unless it's an item to get.
    fn func_80832440(&mut self) {
        if self.state1 & STATE1_11 != 0 && self.held_actor.is_none() {
            if self.interact_range_actor.is_some() {
                if self.get_item_id == oot_game::item::GI_NONE {
                    self.state1 &= !STATE1_11;
                    self.interact_range_actor = None;
                }
            } else {
                self.state1 &= !STATE1_11;
            }
        }
        // func_80832318: the weapon inactive, PLAYER_STATE2_17 (the spin's) off.
        self.func_80832318();
        self.unk_6AD = 0;
        self.state1 &= !(STATE1_13 | STATE1_14 | STATE1_20 | STATE1_21);
        self.state2 &= !(STATE2_4 | (1 << 7) | STATE2_18);
        self.actor.shape_rot.x = 0;
        // The spin attack's countdown and the combo count.
        self.unk_845 = 0;
        self.unk_844 = 0;
    }

    /// `func_80833C3C`.
    fn func_80833C3C(&mut self) {
        self.unk_870 = 0.0;
        self.unk_874 = 0.0;
    }

    /// `Player_DecelerateToZero`: decelerate by `REG(43) / 100`.
    fn decelerate_to_zero(&mut self) -> bool {
        step_to_f(&mut self.linear_velocity, 0.0, self.regs.reg(43) as f32 / 100.0)
    }

    /// `Player_CalcSpeedAndYawFromControlStick`: target speed and yaw from the stick. `arg4` selects the curve used
    /// when starting from rest (0.018) versus the linear one (0).
    fn calc_speed_and_yaw_from_control_stick(&self, arg4: f32) -> (bool, f32, i16) {
        if self.unk_6AD != 0 || self.state1 & 1 != 0 {
            return (false, 0.0, self.actor.shape_rot.y);
        }
        let mut speed = self.s.stick_mag;
        let yaw = self.s.stick_angle;
        if arg4 != 0.0 {
            speed -= 20.0;
            if speed < 0.0 {
                speed = 0.0;
            } else {
                let t = 1.0 - cos_s(f2s(speed * 450.0));
                speed = (t * t) * 30.0 + 7.0;
            }
        } else {
            speed *= 0.8;
        }
        if self.s.stick_mag != 0.0 {
            let slope = sin_s(self.floor_pitch).clamp(0.0, 0.6);
            let mut limit = self.unk_880;
            if self.unk_6C4 != 0.0 {
                limit = (limit - self.unk_6C4 * 0.008).max(2.0);
            }
            speed = speed * 0.14 - 8.0 * slope * slope;
            speed = speed.clamp(0.0, limit);
            return (true, speed, yaw);
        }
        (false, speed, yaw)
    }

    /// `Player_GetMovementSpeedAndYaw`: target speed and world yaw. Returns false (and a yaw that keeps the
    /// current facing) when the stick is idle.
    fn get_movement_speed_and_yaw(&self, env: &Env, arg3: f32) -> (bool, f32, i16) {
        let (moving, speed, yaw) = self.calc_speed_and_yaw_from_control_stick(arg3);
        if !moving {
            let mut yaw = self.actor.shape_rot.y;
            if let Some(t) = self.focus_actor {
                if env.target.reticle_locked && self.state2 & STATE2_6 == 0 {
                    yaw = oot_game::target::yaw_to(self.actor.world_pos, env.target(t).expect("the locked-on actor").focus_pos);
                }
            } else if self.friendly_lock_on_or_parallel() {
                yaw = self.target_yaw;
            }
            (false, speed, yaw)
        } else {
            (true, speed, yaw.wrapping_add(env.cam_input_yaw))
        }
    }

    /// `Player_TryActionHandlerList`: the per-action list of interrupts (`sActionHandlerFuncs`). Ported: 0, 1,
    /// 2, 4 (talking), 5, 6 (`Player_ActionHandler_Roll`, roll / put the sword away on A), 7
    /// (`Player_ActionHandler_7`, B attacks), 8 (`Player_ActionHandler_8`, B held: the charged spin), 9 (`Player_ActionHandler_9`, throwing or putting down
    /// what Player carries), 10 (`Player_ActionHandler_10`, hops while targeting), 11
    /// (`Player_ActionHandler_11`, the guard on R), 12 (`Player_ActionHandler_12`, climbing onto ledges) and 13;
    /// the others need other items and report "not taken".
    fn try_action_handler_list(&mut self, env: &Env, list: &[i8], arg3: bool) -> bool {
        if self.state1 & (1 | (1 << 7) | STATE1_29) != 0 {
            return false;
        }
        if arg3 {
            // sUpperBodyIsBusy = Player_UpdateUpperBody(): the upper-body item action.
            self.s.item_action = self.update_upper_body(env) as i32;
        }
        // No interrupts while an item change is pending or playing.
        if self.state1 & STATE1_8 != 0 || self.upper == UpperAction::Change {
            return false;
        }
        let mut i = 0;
        loop {
            let e = list[i];
            let idx = e.unsigned_abs() as usize;
            if idx == 0 && self.action_handler_0(env) {
                return true;
            }
            if idx == 1 && self.action_handler_1(env) {
                return true;
            }
            if idx == 2 && self.action_handler_2(env) {
                return true;
            }
            if idx == 3 && self.action_handler_3(env) {
                return true;
            }
            if idx == 11 && self.action_handler_11(env) {
                return true;
            }
            if idx == 4 && self.action_handler_talk(env) {
                return true;
            }
            if idx == 5 && self.action_handler_5(env) {
                return true;
            }
            if idx == 6 && self.action_handler_roll(env) {
                return true;
            }
            if idx == 12 && self.action_handler_12(env) {
                return true;
            }
            if idx == 10 && self.action_handler_10(env) {
                return true;
            }
            if idx == 7 && self.action_handler_7(env) {
                return true;
            }
            // The charged spin attack: Player_ActionHandler_8.
            if idx == 8 && self.action_handler_8(env) {
                return true;
            }
            if idx == 13 && self.action_handler_13(env) {
                return true;
            }
            if idx == 9 && self.action_handler_9(env) {
                return true;
            }
            if e < 0 {
                break;
            }
            i += 1;
        }
        false
    }

    // Interrupt lists (`sActionHandlerList1` ...) as indices into sActionHandlerFuncs.
    const S_ACTION_HANDLER_LIST_IDLE: &'static [i8] = &[0, 11, 1, 2, 3, 5, 4, 9, 8, 7, -6];
    const S_ACTION_HANDLER_LIST8: &'static [i8] = &[0, 11, 1, 2, 3, 12, 5, 4, 9, 8, 7, -6];
    const S_ACTION_HANDLER_LIST_TURN_IN_PLACE: &'static [i8] = &[-7];
    const S_ACTION_HANDLER_LIST1: &'static [i8] = &[13, 2, 4, 9, 10, 11, 8, -7];
    const S_ACTION_HANDLER_LIST2: &'static [i8] = &[13, 1, 2, 5, 3, 4, 9, 10, 11, 7, 8, -6];
    const S_ACTION_HANDLER_LIST3: &'static [i8] = &[13, 1, 2, 3, 4, 9, 10, 11, 8, 7, -6];
    const S_ACTION_HANDLER_LIST4: &'static [i8] = &[13, 2, 4, 9, 10, 11, 8, -7];
    const S_ACTION_HANDLER_LIST5: &'static [i8] = &[13, 2, 4, 9, 10, 11, 12, 8, -7];
    const S_ACTION_HANDLER_LIST9: &'static [i8] = &[13, 1, 2, 3, 12, 5, 4, 9, 10, 11, 8, 7, -6];
    const S_ACTION_HANDLER_LIST10: &'static [i8] = &[10, 8, -7];
    const S_ACTION_HANDLER_LIST11: &'static [i8] = &[0, 12, 5, -4];

    /// `Player_ActionHandler_Roll`: A pressed → roll if the stick points forward.
    fn action_handler_roll(&mut self, env: &Env) -> bool {
        if !self.player_update_hostile_lock_on_env(env) && self.s.item_action == 0 && self.state1 & (1 << 23) == 0 && self.input.press.held(BTN_A) {
            if self.try_roll(env) {
                return true;
            }
            if self.put_away_cooldown_timer == 0 && self.held_item_ap >= env.data.items.ap("SWORD_MASTER") {
                self.use_item(env.data, oot_game::item::ITEM_NONE);
            } else {
                self.state2 ^= 1 << 20;
            }
        }
        false
    }

    /// `Player_TryRoll`.
    fn try_roll(&mut self, env: &Env) -> bool {
        if self.stick_dir() == 0 && self.s.floor_type != FLOOR_TYPE_7 {
            self.setup_roll(env.data);
            return true;
        }
        false
    }

    /// `Player_GetSlopeDirection`: the floor's normal, and the way down it.
    fn get_slope_direction(env: &Env, floor: PolyId) -> (Vec3, i16) {
        let n = env.col.poly_normal(floor);
        (n, atan2_s(n.z, n.x))
    }

    /// `Player_HandleSlopes`: on a slippery slope (`FLOOR_EFFECT_1`), going along it or up it Link
    /// is slowed (pushed down it); going down it, he slides.
    fn handle_slopes(&mut self, env: &Env, floor: PolyId) -> bool {
        if !self.in_blocking_cs_mode(env) && self.action != Action::SlideOnSlope && env.col.floor_effect(floor) == FLOOR_EFFECT_1 {
            // The way Link moves against the way down the slope.
            let player_vel_yaw = atan2_s(self.actor.velocity.z, self.actor.velocity.x);
            let (normal, downward_slope_yaw) = Self::get_slope_direction(env, floor);
            let vel_yaw_to_downward_slope = downward_slope_yaw.wrapping_sub(player_vel_yaw);
            if (vel_yaw_to_downward_slope as i32).abs() > 0x3E80 {
                // 87.9 degrees: along it or up it.
                let speed = (1.0 - normal.y) * 40.0;
                let step = (speed * speed * 0.015).max(1.2);
                self.pushed_yaw = downward_slope_yaw;
                step_to_f(&mut self.pushed_speed, speed, step);
            } else {
                self.setup_action(env.data, Action::SlideOnSlope, 0);
                self.func_80832564(env.data);
                if self.s.facing_slope >= 0 {
                    self.action_var1 = 1;
                }
                let a = env.data.anim(if self.action_var1 != 0 { "link_normal_up_slope_slip" } else { "link_normal_down_slope_slip" });
                self.skel.change(env.data, a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -6.0);
                let v = self.actor.velocity;
                self.linear_velocity = (v.x * v.x + v.z * v.z).sqrt();
                self.current_yaw = player_vel_yaw;
                return true;
            }
        }
        false
    }

    /// `Player_Action_SlideOnSlope`: sliding, the way he faces kept to the slope's (or its opposite),
    /// faster the steeper it is, dust and a hiss as he goes; off the slippery floor he slows to a stop
    /// and gets his balance back.
    fn action_slide_on_slope(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5 | STATE2_6;
        self.skel.update(data);
        self.func_8084269c(env);
        // NA_SE_PL_SLIP_LEVEL - SFX_FLAG.
        self.sfx(PlayerSfx::F4138(NA_SE_PL_SLIP_LEVEL - 0x800, self.actor.speed_xz));
        if self.action_handler_13(env) {
            return;
        }
        let Some(floor) = self.actor.floor_poly else {
            self.func_80837B9C(data);
            return;
        };
        let (normal, mut downward_slope_yaw) = Self::get_slope_direction(env, floor);
        let facing_up_slope = self.action_var1 != 0;
        let shape_yaw_target = if facing_up_slope { downward_slope_yaw.wrapping_add(i16::MIN) } else { downward_slope_yaw };
        if self.linear_velocity < 0.0 {
            downward_slope_yaw = downward_slope_yaw.wrapping_add(i16::MIN);
        }
        let mut speed_target = ((1.0 - normal.y) * 40.0).clamp(0.0, 10.0);
        let incr = (speed_target * speed_target * 0.015).max(1.0);
        let mut decr = normal.y * 0.01;
        if env.col.floor_effect(floor) != FLOOR_EFFECT_1 {
            speed_target = 0.0;
            decr = normal.y * 10.0;
        }
        if asym_step_to_f(&mut self.linear_velocity, speed_target, incr, decr) && speed_target == 0.0 {
            let a = self.anim(data, if facing_up_slope { group::UP_SLOPE_SLIP_END } else { group::DOWN_SLOPE_SLIP_END });
            self.func_8083A098(data, a);
        }
        smooth_step_to_s(&mut self.current_yaw, downward_slope_yaw, 10, 4000, 800);
        scaled_step_to_s(&mut self.actor.shape_rot.y, shape_yaw_target, 2000);
    }

    /// `Player_SetupRoll`: start a roll.
    fn setup_roll(&mut self, data: &GameData) {
        self.setup_action(data, Action::Roll, 0);
        let a = self.anim(data, group::ROLL);
        self.skel.play_once_set_speed(data, a, 1.25 * self.s.speed_scale);
    }

    /// `Player_UpdateHostileLockOn`: locked on to a hostile target (sets `PLAYER_STATE1_HOSTILE_LOCK_ON`).
    fn player_update_hostile_lock_on_env(&mut self, env: &Env) -> bool {
        if let Some(t) = self.focus_actor
            && env.target(t).is_some_and(|a| a.is_hostile())
        {
            self.state1 |= STATE1_4;
            return true;
        }
        self.update_hostile_lock_on()
    }

    /// The "not locked on" half of `Player_UpdateHostileLockOn` (clears `PLAYER_STATE1_HOSTILE_LOCK_ON`);
    /// only `player_update_hostile_lock_on_env`'s. Called alone it drops a hostile lock-on: raising the
    /// slingshot while locked on then took the first-person aim, which the lock ended at once, every
    /// other frame (the camera flipping between `CAM_MODE_Z_TARGET_UNFRIENDLY` and `_AIM_CHILD`).
    fn update_hostile_lock_on(&mut self) -> bool {
        if self.state1 & STATE1_4 != 0 {
            self.state1 &= !STATE1_4;
            if self.linear_velocity == 0.0 {
                self.current_yaw = self.actor.shape_rot.y;
            }
        }
        false
    }

    /// `func_8083DF68`: accelerate towards `speed` (`REG(19)`, 1.5) and turn (`REG(27)`).
    fn func_8083DF68(&mut self, speed: f32, yaw: i16) {
        asym_step_to_f(&mut self.linear_velocity, speed, self.regs.reg(19) as f32 / 100.0, 1.5);
        scaled_step_to_s(&mut self.current_yaw, yaw, self.regs.reg(27));
    }

    /// `func_8083DFE0`: air control.
    fn func_8083DFE0(&mut self, speed: f32, yaw: i16) {
        let yaw_diff = self.current_yaw.wrapping_sub(yaw);
        if self.melee_weapon_state == 0 {
            let rsl = self.regs.run_speed_limit();
            self.linear_velocity = self.linear_velocity.clamp(-rsl, rsl);
        }
        if abs16(yaw_diff) > 0x6000 {
            if step_to_f(&mut self.linear_velocity, 0.0, 1.0) {
                self.current_yaw = yaw;
            }
        } else {
            asym_step_to_f(&mut self.linear_velocity, speed, 0.05, 0.1);
            scaled_step_to_s(&mut self.current_yaw, yaw, 200);
        }
    }

    /// `func_8083C484`: sharp reversal while running → brake first.
    fn func_8083C484(&mut self, speed: &mut f32, yaw: &mut i16) -> bool {
        let d = self.current_yaw.wrapping_sub(*yaw);
        if abs16(d) > 0x6000 {
            if self.decelerate_to_zero() {
                *speed = 0.0;
                *yaw = self.current_yaw;
            } else {
                return true;
            }
        }
        false
    }

    // ================================================================================
    // Transitions

    /// `func_80853080`: stand still, playing the wait animation.
    /// Stands Player still where it is, out of any action (a test or sandbox placing it):
    /// `func_80832440`'s interruption, then `func_80853080`.
    pub fn stand_still(&mut self, data: &GameData) {
        self.func_80832440();
        self.zero_speed_xz();
        self.state1 &= !(STATE1_29 | STATE1_0);
        self.func_80853080(data);
    }

    pub(crate) fn func_80853080(&mut self, data: &GameData) {
        self.setup_action(data, Action::StandingStill, 1);
        let a = self.anim(data, group::WAIT);
        self.anim_change_once_morph(data, a);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `Player_AnimChangeOnceMorph`: play once, blending in over 6 frames.
    fn anim_change_once_morph(&mut self, data: &GameData, a: AnimId) {
        let last = data.anims[a].last_frame();
        self.skel.change(data, a, 1.0, 0.0, last, ANIMMODE_ONCE, -6.0);
    }

    /// `func_80839FFC`: switch to the standing action (locked-on, parallel or plain) without
    /// touching the animation.
    fn func_80839FFC(&mut self, data: &GameData) {
        let action = if self.state1 & STATE1_4 != 0 {
            Action::TargetIdle
        } else if self.friendly_lock_on_or_parallel() {
            Action::ParallelIdle
        } else {
            Action::StandingStill
        };
        self.setup_action(data, action, 1);
    }

    /// `func_8083A060`.
    fn func_8083A060(&mut self, data: &GameData) {
        self.func_80839FFC(data);
        if self.state1 & STATE1_4 != 0 {
            self.action_var2 = 1;
        }
    }

    /// `func_8083A098`: stand, playing `anim` once (landing animations).
    fn func_8083A098(&mut self, data: &GameData, anim: AnimId) {
        self.func_8083A060(data);
        self.skel.play_once_set_speed(data, anim, self.s.speed_scale);
    }

    /// `func_8083C858`: start walking/running (the targeting run while targeting).
    fn func_8083C858(&mut self, data: &GameData) {
        let action = if self.is_z_targeting() { Action::TargetRun } else { Action::Run };
        self.setup_action(data, action, 1);
        let a = self.anim(data, group::RUN);
        self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -6.0);
        self.unk_89C = 0;
        self.unk_864 = 0.0;
        self.unk_868 = 0.0;
    }

    /// `func_8083C8DC`: face `yaw` and start running.
    fn func_8083C8DC(&mut self, data: &GameData, yaw: i16) {
        self.actor.shape_rot.y = yaw;
        self.current_yaw = yaw;
        self.func_8083C858(data);
    }

    /// `Player_SetupTurnInPlace`: turn in place towards `yaw`.
    fn setup_turn_in_place(&mut self, data: &GameData, yaw: i16) {
        self.current_yaw = yaw;
        self.setup_action(data, Action::Turn, 1);
        self.turn_rate = (1200.0 * self.s.speed_scale) as i16;
        let a = self.anim(data, group::TURN);
        self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -6.0);
    }

    /// `func_8083C0E8`: finish a turn.
    fn func_8083C0E8(&mut self, data: &GameData) {
        self.setup_action(data, Action::StandingStill, 1);
        let a = self.anim(data, group::WAIT);
        self.skel.play_once(data, a);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_8083BF50`: the stop animation, picked by the walk phase so the feet match.
    fn func_8083BF50(&mut self, data: &GameData) {
        let mut sp30 = self.unk_868 - 3.0;
        if sp30 < 0.0 {
            sp30 += 29.0;
        }
        let anim;
        if sp30 < 14.0 {
            anim = self.anim(data, group::END_WALK_A);
            sp30 = 11.0 - sp30;
            if sp30 < 0.0 {
                sp30 = 1.375 * -sp30;
            }
            sp30 /= 11.0;
        } else {
            anim = self.anim(data, group::END_WALK_B);
            sp30 = 26.0 - sp30;
            if sp30 < 0.0 {
                sp30 = 2.0 * -sp30;
            }
            sp30 /= 12.0;
        }
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, 1.0, 0.0, last, ANIMMODE_ONCE, 4.0 * sp30);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_8083C0B8`: stop running.
    fn func_8083C0B8(&mut self, data: &GameData) {
        self.func_80839FFC(data);
        self.func_8083BF50(data);
    }

    /// `Player_ChooseNextIdleAnim`: the next idle animation: the plain wait every other time, otherwise
    /// a random fidget from `sFidgetAnimations`.
    fn choose_next_idle_anim(&mut self, data: &GameData, room_environment_type: u8) {
        self.idle_type = (self.idle_type + 1) & 1;
        let anim = if self.idle_type != 0 {
            self.state2 &= !STATE2_28;
            self.anim(data, group::WAIT)
        } else if self.state1 & STATE1_11 != 0 {
            // Carrying: the plain wait, still marked a fidget.
            self.state2 |= STATE2_28;
            self.anim(data, group::WAIT)
        } else {
            self.state2 |= STATE2_28;
            // fidgetType: the room's environmentType (FIDGET_COLD, _WARM, _HOT, _STRETCH_1 to 3 by
            // ROOM_ENV_*: Goron City's rooms are ROOM_ENV_UNK_STRETCH_1), unless a common one is
            // taken below. Health not critical.
            let mut sp38 = room_environment_type as usize;
            let sp34 = (self.rand_zero_one() * 5.0) as i32;
            // Right hand is open (nothing held), so only variants 1 and 2 qualify.
            if sp34 < 4 && sp34 != 0 && sp34 != 3 {
                sp38 = sp34 as usize + 9;
            }
            let pair = data.idle_variants[sp38];
            if self.model_anim_type != 1 { pair[1] } else { pair[0] }
        };
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, (2.0 / 3.0) * self.s.speed_scale, 0.0, last, ANIMMODE_ONCE, -6.0);
    }

    // ================================================================================
    // Look and lean (head/upper body rotations applied at draw time)

    /// `Player_ScaledStepBinangClamped`.
    fn scaled_step_binang_clamped(v: &mut i16, arg1: i16, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> i16 {
        let t1 = arg4.wrapping_sub(*v);
        let t2 = t1.clamp(arg5.wrapping_neg().min(arg5), arg5.max(arg5.wrapping_neg()));
        *v = v.wrapping_add(t1.wrapping_sub(t2));
        scaled_step_to_s(v, arg1, arg2);
        let t3 = *v;
        if *v < -arg3 {
            *v = -arg3;
        } else if *v > arg3 {
            *v = arg3;
        }
        t3.wrapping_sub(*v)
    }

    /// `func_80836AB8(this, arg1)`: spread the focus rotation over head and torso (`arg1`:
    /// aiming, the whole upper body follows the focus).
    fn func_80836AB8_arg(&mut self, arg1: bool) -> i16 {
        if arg1 {
            self.upper_limb_rot_x = self.actor.focus_rot.x;
            self.unk_6AE_rot_flags |= 0x41;
            return self.actor.focus_rot.y;
        }
        self.func_80836AB8()
    }

    /// `func_80836AB8(this, 0)`.
    fn func_80836AB8(&mut self) -> i16 {
        let mut var = self.actor.shape_rot.y;
        let fx = self.actor.focus_rot.x;
        let inner = Self::scaled_step_binang_clamped(&mut self.head_limb_rot_x, fx, 600, 10000, fx, 0);
        let b6 = self.head_limb_rot_x;
        Self::scaled_step_binang_clamped(&mut self.upper_limb_rot_x, inner, 200, 4000, b6, 10000);
        let mut sp36 = self.actor.focus_rot.y.wrapping_sub(var);
        let be = self.upper_limb_rot_y;
        Self::scaled_step_binang_clamped(&mut sp36, 0, 200, 24000, be, 8000);
        var = self.actor.focus_rot.y.wrapping_sub(sp36);
        let be = self.upper_limb_rot_y;
        Self::scaled_step_binang_clamped(&mut self.head_limb_rot_y, sp36.wrapping_sub(be), 200, 8000, sp36, 8000);
        let b8 = self.head_limb_rot_y;
        Self::scaled_step_binang_clamped(&mut self.upper_limb_rot_y, sp36, 200, 8000, b8, 8000);
        self.unk_6AE_rot_flags |= 0xD9;
        var
    }

    /// `func_8083DC54`: look at the target (aiming, with the upper body), or at the ground ahead
    /// (steeply down on `FLOOR_TYPE_11`).
    fn func_8083DC54(&mut self, env: &Env) {
        let aiming = self.func_8002dd78() || self.func_808334b4();
        if self.focus_actor.is_some() {
            self.func_8083DB98(env, aiming);
            return;
        }
        if self.s.floor_type == FLOOR_TYPE_11 {
            smooth_step_to_s(&mut self.actor.focus_rot.x, -20000, 10, 4000, 800);
            self.func_80836AB8_arg(aiming);
            return;
        }
        let mut sp46 = 0i16;
        let p = self.get_relative_position(self.actor.world_pos, HEAD_PROBE);
        let (floor, _) = env.col.entity_raycast_down(p);
        if floor > BGCHECK_Y_MIN {
            let t = atan2_s(40.0, self.actor.world_pos.y - floor);
            sp46 = t.clamp(-4000, 4000);
        }
        self.actor.focus_rot.y = self.actor.shape_rot.y;
        smooth_step_to_s(&mut self.actor.focus_rot.x, sp46, 14, 4000, 30);
        self.func_80836AB8_arg(aiming);
    }

    /// `func_8083DDC8`: lean into turns when running fast (not aiming).
    fn func_8083DDC8(&mut self, env: &Env) {
        if !self.func_8002dd78() && !self.func_808334b4() && self.linear_velocity > 5.0 {
            let t1 = f2s(self.linear_velocity * 200.0).clamp(-4000, 4000);
            let t2 = f2s(self.current_yaw.wrapping_sub(self.actor.shape_rot.y) as f32 * self.linear_velocity * 0.1);
            let t2 = t2.wrapping_neg().clamp(-4000, 4000);
            scaled_step_to_s(&mut self.upper_limb_rot_x, t1, 900);
            self.head_limb_rot_x = f2s(-(self.upper_limb_rot_x as f32) * 0.5);
            scaled_step_to_s(&mut self.head_limb_rot_z, t2, 300);
            scaled_step_to_s(&mut self.upper_limb_rot_z, t2, 200);
            self.unk_6AE_rot_flags |= 0x168;
        } else {
            self.func_8083DC54(env);
        }
    }

    /// `Player_ApproachZeroBinang`.
    fn approach_zero_binang(v: &mut i16) {
        let step = f2s((abs16(*v) as f32 * 100.0) / 1000.0).clamp(400, 4000);
        scaled_step_to_s(v, 0, step);
    }

    /// `func_80847298`: relax whichever look/lean rotations were not driven last frame.
    fn func_80847298(&mut self) {
        let f = self.unk_6AE_rot_flags;
        if f & 2 == 0 {
            let mut d = self.actor.focus_rot.y.wrapping_sub(self.actor.shape_rot.y);
            Self::approach_zero_binang(&mut d);
            self.actor.focus_rot.y = self.actor.shape_rot.y.wrapping_add(d);
        }
        if f & 1 == 0 {
            Self::approach_zero_binang(&mut self.actor.focus_rot.x);
        }
        if f & 8 == 0 {
            Self::approach_zero_binang(&mut self.head_limb_rot_x);
        }
        if f & 0x40 == 0 {
            Self::approach_zero_binang(&mut self.upper_limb_rot_x);
        }
        if f & 4 == 0 {
            Self::approach_zero_binang(&mut self.actor.focus_rot.z);
        }
        if f & 0x10 == 0 {
            Self::approach_zero_binang(&mut self.head_limb_rot_y);
        }
        if f & 0x20 == 0 {
            Self::approach_zero_binang(&mut self.head_limb_rot_z);
        }
        if f & 0x80 == 0 {
            if self.upper_limb_yaw_secondary != 0 {
                Self::approach_zero_binang(&mut self.upper_limb_yaw_secondary);
            } else {
                Self::approach_zero_binang(&mut self.upper_limb_rot_y);
            }
        }
        if f & 0x100 == 0 {
            Self::approach_zero_binang(&mut self.upper_limb_rot_z);
        }
        self.unk_6AE_rot_flags = 0;
    }

    /// `Player_UpdateShapeYaw`: the facing. Standing, it turns towards a locked target (once the reticle
    /// has locked) or to `targetYaw` in parallel mode; running/rolling it follows `currentYaw`.
    fn update_shape_yaw(&mut self, env: &Env) {
        let prev = self.actor.shape_rot.y;
        if self.state2 & (STATE2_5 | STATE2_6) == 0 {
            if let Some(t) = self.focus_actor.and_then(|t| env.target(t))
                && (env.target.reticle_locked || !self.is_link())
            {
                let y = oot_game::target::yaw_to(self.actor.world_pos, t.focus_pos);
                scaled_step_to_s(&mut self.actor.shape_rot.y, y, 4000);
            } else if self.state1 & STATE1_17 != 0 {
                let y = self.target_yaw;
                scaled_step_to_s(&mut self.actor.shape_rot.y, y, 4000);
            }
        } else if self.state2 & STATE2_6 == 0 {
            scaled_step_to_s(&mut self.actor.shape_rot.y, self.current_yaw, 2000);
        }
        self.unk_87C = self.actor.shape_rot.y.wrapping_sub(prev);
    }

    // ================================================================================
    // Walk / run animation

    /// A sound request (`PlayRequest::Sfx`).
    fn sfx(&mut self, s: PlayerSfx) {
        self.play_requests.push(PlayRequest::Sfx(s));
    }

    /// `Player_PlaySfx(&this->actor, sfxId)`.
    fn play_sfx(&mut self, sfx_id: u16) {
        self.sfx(PlayerSfx::Actor(sfx_id));
    }

    /// `Player_PlayVoiceSfx`: Link's voice (the age's voice bank, `ageProperties->unk_92`).
    fn play_voice_sfx(&mut self, sfx_id: u16) {
        if self.actor.category == ACTORCAT_PLAYER {
            self.play_sfx(sfx_id.wrapping_add(self.age.climb.unk_92));
        } else {
            self.sfx(PlayerSfx::F4190(sfx_id));
        }
    }

    /// `Player_ApplyFloorSfxOffset`: a sound for the floor (`floorSfxOffset`).
    fn apply_floor_sfx_offset(&self, sfx_id: u16) -> u16 {
        sfx_id.wrapping_add(self.floor_sfx_offset)
    }

    /// `Player_PlayFloorSfx`.
    fn play_floor_sfx(&mut self, sfx_id: u16) {
        let id = self.apply_floor_sfx_offset(sfx_id);
        self.play_sfx(id);
    }

    /// `Player_ApplyFloorAndAgeSfxOffsets`: a sound for the floor and the age (`ageProperties->unk_94`).
    fn apply_floor_and_age_sfx_offsets(&self, sfx_id: u16) -> u16 {
        sfx_id.wrapping_add(self.floor_sfx_offset).wrapping_add(self.age.climb.unk_94)
    }

    /// `Player_PlayFloorSfxByAge`.
    fn play_floor_sfx_by_age(&mut self, sfx_id: u16) {
        let id = self.apply_floor_and_age_sfx_offsets(sfx_id);
        self.play_sfx(id);
    }

    /// `Player_PlaySteppingSfx`: a footstep at speed `arg1`.
    fn play_stepping_sfx(&mut self, arg1: f32) {
        let sfx_id = if self.current_boots == PLAYER_BOOTS_IRON { NA_SE_PL_WALK_HEAVYBOOTS } else { self.apply_floor_and_age_sfx_offsets(NA_SE_PL_WALK_GROUND) };
        self.sfx(PlayerSfx::Footstep(sfx_id, arg1));
    }

    /// `Player_PlayJumpingSfx`: the jump.
    fn play_jumping_sfx(&mut self) {
        let sfx_id = if self.current_boots == PLAYER_BOOTS_IRON { NA_SE_PL_JUMP_HEAVYBOOTS } else { self.apply_floor_and_age_sfx_offsets(NA_SE_PL_JUMP) };
        self.play_sfx(sfx_id);
    }

    /// `Player_PlayLandingSfx`: the landing.
    fn play_landing_sfx(&mut self) {
        let sfx_id = if self.current_boots == PLAYER_BOOTS_IRON { NA_SE_PL_LAND_HEAVYBOOTS } else { self.apply_floor_and_age_sfx_offsets(NA_SE_PL_LAND) };
        self.play_sfx(sfx_id);
    }

    /// `Player_ProcessAnimSfxList`: the sounds of a `AnimSfxEntry` table on this frame of the animation:
    /// each row's frame is `field`'s low 11 bits, its kind the next four (0x800 at Player,
    /// 0x1000 for the floor, 0x1800 for the floor and the age, 0x2000 the voice, 0x2800 the
    /// landing, 0x3000 a running step, 0x3800 the jump, 0x4000 a step, 0x4800 the ladder); the
    /// last row's `field` is negative.
    fn process_anim_sfx_list(&mut self, entries: &[(u16, i16)]) {
        use oot_game::audio::sfx::NA_SE_PL_WALK_LADDER;
        for &(sfx_id, field) in entries {
            let data = (field as i32).abs();
            let flags = data & 0x7800;
            if self.skel.on_frame((data & 0x7FF) as f32) {
                match flags {
                    0x800 => self.play_sfx(sfx_id),
                    0x1000 => self.play_floor_sfx(sfx_id),
                    0x1800 => self.play_floor_sfx_by_age(sfx_id),
                    0x2000 => self.play_voice_sfx(sfx_id),
                    0x2800 => self.play_landing_sfx(),
                    0x3000 => self.play_stepping_sfx(6.0),
                    0x3800 => self.play_jumping_sfx(),
                    0x4000 => self.play_stepping_sfx(0.0),
                    0x4800 => self.sfx(PlayerSfx::Footstep(self.age.climb.unk_94.wrapping_add(NA_SE_PL_WALK_LADDER), 0.0)),
                    _ => {}
                }
            }
            if field < 0 {
                break;
            }
        }
    }

    /// `func_808328EC`: a sound that marks the frame (`PLAYER_STATE2_3`).
    fn func_808328EC(&mut self, sfx_id: u16) {
        self.play_sfx(sfx_id);
        self.state2 |= STATE2_3;
    }

    /// `func_8084021C`: did the phase cross `arg2`/`arg3` this step (footstep timing)?
    fn func_8084021C(arg0: f32, arg1: f32, arg2: f32, mut arg3: f32) -> bool {
        if arg3 == 0.0 && arg1 > 0.0 {
            arg3 = arg2;
        }
        let t = (arg0 + arg1) - arg3;
        t * arg1 >= 0.0 && (t - arg1) * arg1 < 0.0
    }

    /// `func_8084029C`: advance the walk phase `unk_868` (29-frame cycle).
    fn func_8084029C(&mut self, arg1: f32) {
        let arg1 = (arg1 * UPDATE_SCALE).clamp(-7.25, 7.25);
        if self.current_boots == PLAYER_BOOTS_HOVER && !self.grounded() && self.hover_boots_timer != 0 {
            // NA_SE_PL_HOBBERBOOTS_LV - SFX_FLAG (Actor_PlaySfx_Flagged2).
            self.actor.play_sfx_flagged2(0x8C9 - 0x800);
        } else if Self::func_8084021C(self.unk_868, arg1, 29.0, 10.0) || Self::func_8084021C(self.unk_868, arg1, 29.0, 24.0) {
            let v = self.linear_velocity;
            self.play_stepping_sfx(v);
            if self.linear_velocity > 4.0 {
                self.state2 |= STATE2_3;
            }
        }
        self.unk_868 += arg1;
        if self.unk_868 < 0.0 {
            self.unk_868 += 29.0;
        } else if self.unk_868 >= 29.0 {
            self.unk_868 -= 29.0;
        }
    }

    /// `func_80833438`: which run animation (damage, iron boots, normal).
    fn func_80833438(&self, data: &GameData) -> AnimId {
        if self.unk_890 != 0 {
            self.anim(data, group::DAMAGE_RUN)
        } else if self.state1 & (STATE1_27 | STATE1_29) == 0 && self.current_boots == PLAYER_BOOTS_IRON {
            self.anim(data, group::HEAVY_RUN)
        } else {
            self.anim(data, group::RUN)
        }
    }

    /// `func_80841CC4`: walk animation, blended towards climbing up/down on slopes.
    fn func_80841CC4(&mut self, data: &GameData, to_morph: bool) {
        let target = if abs16(self.s.facing_slope) < 3640 { 0 } else { self.s.facing_slope.clamp(-10922, 10922) };
        scaled_step_to_s(&mut self.unk_89C, target, 400);
        let walk = self.anim(data, group::WALK);
        if self.model_anim_type == 3 || (self.unk_89C == 0 && self.unk_6C4 <= 0.0) {
            if to_morph {
                self.skel.load_to_morph(data, walk, self.unk_868);
            } else {
                self.skel.load_to_joint(data, walk, self.unk_868);
            }
            return;
        }
        let mut rate = if self.unk_89C != 0 { self.unk_89C as f32 / 10922.0 } else { self.unk_6C4 * 0.0006 };
        rate *= self.linear_velocity.abs() * 0.5;
        if rate > 1.0 {
            rate = 1.0;
        }
        let anim = if rate < 0.0 {
            rate = -rate;
            data.anim("link_normal_climb_down")
        } else {
            data.anim("link_normal_climb_up")
        };
        if to_morph {
            self.skel.blend_to_morph(data, walk, self.unk_868, anim, self.unk_868, rate);
        } else {
            self.skel.blend_to_joint(data, walk, self.unk_868, anim, self.unk_868, rate);
        }
    }

    /// `func_80841EE4`: the walk→run blend by speed (`REG(35..38)`, `REG(48)`).
    fn func_80841EE4(&mut self, data: &GameData) {
        let r = |n| self.regs.reg(n) as f32 / 1000.0;
        let temp1;
        if self.unk_864 < 1.0 {
            self.func_8084029C(r(35));
            let walk = self.anim(data, group::WALK);
            self.skel.load_to_joint(data, walk, self.unk_868);
            self.unk_864 = (self.unk_864 + UPDATE_SCALE).min(1.0);
            temp1 = self.unk_864;
        } else {
            let temp2 = self.linear_velocity - (self.regs.reg(48) as f32 / 100.0);
            if temp2 < 0.0 {
                temp1 = 1.0;
                self.func_8084029C(r(35) + r(36) * self.linear_velocity);
                self.func_80841CC4(data, false);
            } else {
                let mut t = r(37) * temp2;
                if t < 1.0 {
                    self.func_8084029C(r(35) + r(36) * self.linear_velocity);
                } else {
                    t = 1.0;
                    self.func_8084029C(1.2 + r(38) * temp2);
                }
                temp1 = t;
                self.func_80841CC4(data, true);
                let run = self.func_80833438(data);
                self.skel.load_to_joint(data, run, self.unk_868 * (20.0 / 29.0));
            }
        }
        if temp1 < 1.0 {
            self.skel.interp_joint_morph(1.0 - temp1);
        }
    }

    // ================================================================================
    // Actions

    /// `Player_Action_Idle`: standing still. Plays idle animations, turns in place towards the
    /// stick, and starts running once the stick gives a speed.
    fn action_idle(&mut self, env: &Env) {
        let data = env.data;
        let done = self.skel.update(data);
        if done {
            if self.action_var2 != 0 {
                // DECR(this->av2.actionVar2)
                if self.action_var2 != 0 {
                    self.action_var2 -= 1;
                    if self.action_var2 == 0 {
                        self.skel.end_frame = self.skel.anim_length - 1.0;
                    }
                }
                // Fall-damage stagger: the root bobs by ±0x28.
                self.skel.joint[0][1] = self.skel.joint[0][1].wrapping_add(((self.action_var2 & 1) * 0x50) - 0x28);
            } else {
                self.finish_anim_movement();
                self.choose_next_idle_anim(data, env.room_behavior_type2);
            }
        }
        self.decelerate_to_zero();
        if self.action_var2 == 0 && !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST_IDLE, true) {
            if self.player_update_hostile_lock_on_env(env) {
                self.func_8083CEAC(data);
                return;
            }
            if self.friendly_lock_on_or_parallel() {
                self.func_80839F30(data);
                return;
            }
            let (_, speed, yaw) = self.get_movement_speed_and_yaw(env, 0.018);
            if speed != 0.0 {
                self.func_8083C8DC(data, yaw);
                return;
            }
            let d = yaw.wrapping_sub(self.actor.shape_rot.y);
            if abs16(d) > 800 {
                self.setup_turn_in_place(data, yaw);
                return;
            }
            scaled_step_to_s(&mut self.actor.shape_rot.y, yaw, 1200);
            self.current_yaw = self.actor.shape_rot.y;
            if self.anim(data, group::WAIT) == self.skel.animation {
                self.func_8083DC54(env);
            }
        }
    }

    /// `Player_Action_TurnInPlace`: turning in place.
    fn action_turn_in_place(&mut self, env: &Env) {
        let data = env.data;
        self.skel.update(data);
        let (_, speed, yaw) = self.get_movement_speed_and_yaw(env, 0.018);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST_TURN_IN_PLACE, true) {
            if speed != 0.0 {
                self.actor.shape_rot.y = yaw;
                self.func_8083C858(data);
            } else if scaled_step_to_s(&mut self.actor.shape_rot.y, yaw, self.turn_rate) {
                self.func_8083C0E8(data);
            }
            self.current_yaw = self.actor.shape_rot.y;
        }
    }

    /// `Player_Action_80842180`: walking and running.
    fn action_80842180(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        self.func_80841EE4(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST8, true) {
            if self.is_z_targeting_with_hostile_update(env) {
                self.func_8083C858(data);
                return;
            }
            let (_, mut speed, mut yaw) = self.get_movement_speed_and_yaw(env, 0.018);
            if !self.func_8083C484(&mut speed, &mut yaw) {
                self.func_8083DF68(speed, yaw);
                self.func_8083DDC8(env);
                if self.linear_velocity == 0.0 && speed == 0.0 {
                    self.func_8083C0B8(data);
                }
            }
        }
    }

    /// `Player_Action_Roll`: rolling.
    fn action_roll(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        let done = self.skel.update(data);
        if self.skel.on_frame(8.0) {
            self.set_invulnerability(-10);
        }
        // func_80842964 (first person, items, grabbing): not taken.
        if self.action_var2 != 0 {
            step_to_f(&mut self.linear_velocity, 0.0, 2.0);
            let temp = self.try_action_interrupt(env, 5.0);
            if temp != 0 && (temp > 0 || done) {
                self.func_8083A060(data);
            }
        } else {
            // Must have a speed of 7 or above to bonk into something: a wall faced, or a tree
            // (En_Wood02) its cylinder touched head on.
            let wall = self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && self.s.wall_move_diff < 0x2000;
            let tree = (!wall && self.cylinder.base.oc_flags1 & cc::OC1_HIT != 0)
                .then_some(self.cylinder.base.oc)
                .flatten()
                .filter(|&h| env.actors.actor(h).is_some_and(|a| a.id == crate::en_wood02::ACTOR_EN_WOOD02 && (self.actor.world_rot.y.wrapping_sub(a.yaw_towards_player) as i32).abs() > 0x6000));
            if self.linear_velocity >= 7.0 && (wall || tree.is_some()) {
                if let Some(t) = tree {
                    // En_Wood02 takes home.rot.y as the bonk: it tries to drop.
                    self.play_requests.push(PlayRequest::Bonk { actor: t, rot_z: false });
                } else if let Some(bg) = self.actor.wall_poly.map(|p| p.bg).filter(|&bg| bg != eng_collision::bgcheck::BGCHECK_SCENE)
                    && let Some(h) = oot_game::actor_ctx::dyna_poly_get_actor(env.actors, env.col, bg)
                    && env.actors.actor(h).is_some_and(|a| a.id == crate::obj_kibako2::ACTOR_OBJ_KIBAKO2)
                {
                    // Obj_Kibako2 takes home.rot.z as the bonk: it breaks.
                    self.play_requests.push(PlayRequest::Bonk { actor: h, rot_z: true });
                }
                let a = self.anim(data, group::ROLL_BONK);
                self.skel.play_once(data, a);
                self.linear_velocity = -self.linear_velocity;
                self.play_requests.push(PlayRequest::Quake { speed: 33267, y: 3, duration: 12 });
                self.request_rumble(255, 20, 150);
                self.play_sfx(NA_SE_PL_BODY_HIT);
                self.play_voice_sfx(NA_SE_VO_LI_CLIMB_END);
                self.action_var2 = 1;
                self.note("roll bonk");
                return;
            }
            // Past frame 15 Player_ActionHandler_7 could chain into a sword attack: no sword.
            if self.skel.cur_frame >= 20.0 {
                self.func_8083A060(data);
                return;
            }
            let (_, mut speed, _) = self.get_movement_speed_and_yaw(env, 0.018);
            speed *= 1.5;
            if speed < 3.0 || self.stick_dir() != 0 {
                speed = 3.0;
            }
            let yaw = self.actor.shape_rot.y;
            self.func_8083DF68(speed, yaw);
            if self.func_8084269c(env) {
                self.actor.play_sfx_flagged2(NA_SE_PL_ROLL_DUST - SFX_FLAG);
            }
            self.process_anim_sfx_list(env.audio.player_anim_sfx("sRollAnimSfxList"));
        }
    }

    /// `func_8084269C`: on a dirt or sand floor, a puff of dust at each foot (`func_800286CC`),
    /// each at a point scattered by `func_8084260C` from the floor under the foot. True when there
    /// was dust.
    ///
    /// @bug (game): the right foot's puff is at the foot itself; its scattered point is drawn
    /// and not used.
    fn func_8084269c(&mut self, env: &Env) -> bool {
        if self.floor_sfx_offset == 0 || self.floor_sfx_offset == SURFACE_MATERIAL_SAND {
            let mut io = env.io.borrow_mut();
            let [l, r] = self.actor.shape_feet_pos;
            let floor = self.actor.floor_height;
            let p = func_8084260c(&mut io.rand, l, floor - l.y, 7.0, 5.0);
            io.ss().func_800286cc(p, Vec3::ZERO, Vec3::ZERO, 50, 30);
            let _ = func_8084260c(&mut io.rand, r, floor - r.y, 7.0, 5.0);
            io.ss().func_800286cc(r, Vec3::ZERO, Vec3::ZERO, 50, 30);
            return true;
        }
        false
    }

    /// `Player_TryActionInterrupt`: near the end of an animation, allow interrupts or restarting to run.
    /// Returns 1 to move on, 0 if an interrupt took over, -1 to keep playing.
    fn try_action_interrupt(&mut self, env: &Env, arg3: f32) -> i32 {
        if (self.skel.end_frame - arg3) <= self.skel.cur_frame {
            if self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST_IDLE, true) {
                return 0;
            }
            if self.get_movement_speed_and_yaw(env, 0.018).0 {
                return 1;
            }
        }
        -1
    }

    /// `func_80843E64`: landing. Returns 1/2 for a damaging fall (≥ 400 / 800: `D_80854600`'s
    /// half heart and heart, then 40 frames of invincibility, the body's and the voice's
    /// sounds), -1 when that was the last of Link's health, 0 otherwise with the landing's sound.
    fn func_80843E64(&mut self, env: &Env) -> i32 {
        let sp34 = if self.s.floor_type == FLOOR_TYPE_6 || self.s.floor_type == FLOOR_TYPE_9 { 0 } else { self.fall_distance as i32 };
        step_to_f(&mut self.linear_velocity, 0.0, 1.0);
        self.state1 &= !(STATE1_18 | STATE1_19);
        if sp34 >= 400 {
            let idx = if self.fall_distance < 800 { 0 } else { 1 };
            // D_80854600[impactIndex].damage.
            let damage = if idx == 0 { -8 } else { -16 };
            if self.player_inflict_damage(env, damage) {
                return -1;
            }
            self.set_intangibility(40);
            self.play_requests.push(PlayRequest::Quake { speed: 32967, y: 2, duration: 30 });
            // D_80854600[impactIndex]'s rumble.
            if idx == 0 {
                self.request_rumble(180, 40, 100);
            } else {
                self.request_rumble(255, 140, 150);
            }
            self.play_sfx(NA_SE_PL_BODY_HIT);
            // D_80854600[impactIndex].sfxId (both rows).
            self.play_voice_sfx(NA_SE_VO_LI_LAND_DAMAGE_S);
            return idx + 1;
        }
        if sp34 > 200 {
            let d = (sp34 * 2).min(255);
            self.request_rumble(d as u8, (d as f32 * 0.1) as u8, d as u8);
            if self.s.floor_type == FLOOR_TYPE_6 {
                self.play_voice_sfx(NA_SE_VO_LI_CLIMB_END);
            }
        }
        self.play_landing_sfx();
        0
    }

    /// `func_80843E14`: a fall's voice, and Ruto's cry when she's the one held
    /// (`Actor_PlaySfx(this->heldActor, NA_SE_VO_RT_FALL)`).
    fn func_80843E14(&mut self, env: &Env, sfx_id: u16) {
        self.play_voice_sfx(sfx_id);
        if let Some(h) = self.held_actor.filter(|&h| env.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_RU1)) {
            self.sfx(PlayerSfx::AtActor(h, NA_SE_VO_RT_FALL));
        }
    }

    /// `Player_Action_8084411C`: in the air.
    fn action_8084411c(&mut self, env: &Env) {
        let data = env.data;
        // Farore's Wind's light still gathering: he hangs in the air.
        if env.io.borrow().save.respawn[RESPAWN_MODE_TOP].data > 40 {
            self.actor.gravity = 0.0;
        } else if self.state1 & STATE1_4 != 0 {
            self.actor.gravity = -1.2;
        }
        let (_, speed, yaw) = self.get_movement_speed_and_yaw(env, 0.0);
        if !self.grounded() {
            // A cucco carried can be thrown in the air (no other carried actor can).
            if self.state1 & STATE1_11 != 0 {
                let held = self.held_actor;
                if !self.func_80835644(env, held)
                    && held.and_then(|h| env.target(h)).is_some_and(|a| a.id == ACTOR_EN_NIW)
                    && self.input.press.button & CARRY_RELEASE_BUTTONS != 0
                {
                    self.func_8084409c(env, self.linear_velocity + 2.0, self.actor.velocity.y + 2.0);
                }
            }
            self.skel.update(data);
            if self.state2 & STATE2_19 == 0 {
                self.func_8083DFE0(speed, yaw);
            }
            self.update_upper_body(env);
            // The jump slash from the air (func_8083BBA0), but in a backflip.
            if !((self.state2 & STATE2_19 != 0 && self.action_var1 == 2) || !self.func_8083BBA0(env)) {
                return;
            }
            if self.actor.velocity.y < 0.0 {
                if self.action_var2 >= 0 {
                    if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 || self.action_var2 == 0 || self.fall_distance > 0 {
                        if self.s.floor_dist > 800.0 || self.state1 & STATE1_2 != 0 {
                            self.func_80843E14(env, NA_SE_VO_LI_FALL_S);
                            self.state1 &= !STATE1_2;
                        }
                        let a = data.anim("link_normal_landing");
                        self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_ONCE, 8.0);
                        self.action_var2 = -1;
                    }
                } else {
                    if self.action_var2 == -1 && self.fall_distance > 120 && self.s.floor_dist > 280.0 {
                        self.action_var2 = -2;
                        self.func_80843E14(env, NA_SE_VO_LI_FALL_L);
                    }
                    if self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0
                        && self.state2 & STATE2_19 == 0
                        && self.state1 & (STATE1_11 | STATE1_27) == 0
                        && self.linear_velocity > 0.0
                    {
                        if self.wall_height >= 150.0 && self.stick_dir() == 0 {
                            // Onto a climbable wall from the air.
                            self.func_8083EC18(env, self.s.wall_flags);
                        } else if self.ledge_climb_type >= 2
                            && self.wall_height < 150.0
                            && ((self.actor.world_pos.y - self.actor.floor_height) + self.wall_height) > 70.0 * self.age.translation_scale
                            && let Some(wp) = self.actor.wall_poly
                        {
                            self.skel.disable_queue();
                            self.play_voice_sfx(if self.state1 & STATE1_2 != 0 { NA_SE_VO_LI_HOOKSHOT_HANG } else { NA_SE_VO_LI_HANG });
                            self.actor.world_pos.y += self.wall_height;
                            let a = self.anim(data, group::HANG_GRAB);
                            let dist = self.wall_distance;
                            self.func_8083A5C4(data, env, wp, dist, a);
                            self.current_yaw = self.current_yaw.wrapping_add(i16::MIN);
                            self.actor.shape_rot.y = self.current_yaw;
                            self.state1 |= STATE1_13;
                            return;
                        }
                    }
                }
            }
        } else {
            let mut anim = self.anim(data, group::LANDING);
            if self.state2 & STATE2_19 != 0 {
                let row = data.side_hop_anims[self.action_var1.clamp(0, 3) as usize];
                anim = if self.state1 & STATE1_4 != 0 { row[2] } else { row[1] };
            } else if self.skel.animation == data.anim("link_normal_run_jump") {
                anim = data.anim("link_normal_run_jump_end");
            } else if self.state1 & STATE1_4 != 0 {
                anim = data.anim("link_anchor_landingR");
                self.func_80833C3C();
            } else if self.fall_distance <= 80 {
                anim = self.anim(data, group::SHORT_LANDING);
            } else if self.fall_distance < 800 && self.stick_dir() == 0 && self.state1 & STATE1_11 == 0 {
                self.setup_roll(data);
                return;
            }
            let sp3c = self.func_80843E64(env);
            if sp3c > 0 {
                let a = self.anim(data, group::LANDING);
                self.func_8083A098(data, a);
                self.skel.end_frame = 8.0;
                self.action_var2 = if sp3c == 1 { 10 } else { 20 };
            } else if sp3c == 0 {
                self.func_8083A098(data, anim);
            }
        }
    }

    // ================================================================================
    // Z-targeting (Player_UpdateZTargeting) and the targeting actions

    /// `Player_FriendlyLockOnOrParallel`: parallel mode or a non-hostile target.
    fn friendly_lock_on_or_parallel(&self) -> bool {
        self.state1 & (STATE1_16 | STATE1_17 | STATE1_30) != 0
    }

    /// `Player_IsZTargeting`: locked on or in parallel mode.
    fn is_z_targeting(&self) -> bool {
        self.state1 & STATE1_4 != 0 || self.friendly_lock_on_or_parallel()
    }

    /// `Player_IsZTargetingWithHostileUpdate`.
    fn is_z_targeting_with_hostile_update(&mut self, env: &Env) -> bool {
        self.player_update_hostile_lock_on_env(env) || self.friendly_lock_on_or_parallel()
    }

    /// `Player_ReleaseLockOn`: drop the target.
    fn release_lock_on(&mut self) {
        self.focus_actor = None;
        self.state2 &= !STATE2_13;
    }

    /// `Player_ClearZTargeting`: leave targeting (or, in the air, remember to after landing).
    fn clear_z_targeting(&mut self) {
        if self.grounded()
            || self.state1 & ((1 << 21) | STATE1_23 | STATE1_27) != 0
            || (self.state1 & (STATE1_18 | STATE1_19) == 0 && (self.actor.world_pos.y - self.actor.floor_height) < 100.0)
        {
            self.state1 &= !(STATE1_15 | STATE1_16 | STATE1_17 | STATE1_18 | STATE1_19 | STATE1_30);
        } else if self.state1 & (STATE1_18 | STATE1_19 | (1 << 21)) == 0 {
            self.state1 |= STATE1_19;
        }
        self.release_lock_on();
    }

    /// `Player_SetParallel`: enter parallel mode, squaring up to a wall in front.
    fn set_parallel(&mut self) {
        self.state1 |= STATE1_17;
        if self.skel.move_flags & 0x80 == 0 && self.actor.bg_check_flags & BGCHECKFLAG_PLAYER_WALL_INTERACT != 0 && self.s.wall_facing_diff < 0x2000 {
            self.current_yaw = self.actor.wall_yaw.wrapping_add(i16::MIN);
            self.actor.shape_rot.y = self.current_yaw;
        }
        self.target_yaw = self.actor.shape_rot.y;
    }

    /// `Player_UpdateZTargeting`: the Z button. With the default "Switch" setting (`zTargetSetting` 0) a
    /// press locks on to `arrowPointedActor` (or the next candidate if it's already locked) and
    /// keeps it (`PLAYER_STATE2_LOCK_ON_WITH_SWITCH`) until pressed again; with "Hold", only while Z is held.
    /// With nothing to target, parallel mode.
    fn update_z_targeting(&mut self, env: &Env) {
        let z = self.input.cur.held(BTN_Z);
        if !z {
            self.state1 &= !STATE1_30;
        }
        if self.state1 & (STATE1_7 | STATE1_29) != 0 || self.state3 & STATE3_7 != 0 {
            self.z_target_active_timer = 0;
        } else if z || self.state2 & STATE2_13 != 0 || self.auto_lock_on_actor.is_some() {
            if self.z_target_active_timer <= 5 {
                self.z_target_active_timer = 5;
            } else {
                self.z_target_active_timer -= 1;
            }
        } else if self.state1 & STATE1_17 != 0 {
            self.z_target_active_timer = 0;
        } else if self.z_target_active_timer != 0 {
            self.z_target_active_timer -= 1;
        }
        let sp1c = self.z_target_active_timer >= 6;
        // Player_IsTalking: talking (ACTOR_FLAG_TALK) keeps the target as it is.
        let cond = self.actor.flags & ACTOR_FLAG_TALK == ACTOR_FLAG_TALK;
        if cond || self.z_target_active_timer != 0 || self.state1 & (STATE1_12 | STATE1_25) != 0 {
            if !cond {
                // With the fishing rod's line out (unk_860), Z does nothing.
                let rod_out = self.held_item_ap == env.data.items.ap("FISHING_POLE") && self.unk_860 != 0;
                if self.state1 & STATE1_25 == 0 && !rod_out && self.input.press.held(BTN_Z) {
                    // usingHoldTargeting; Dark Link's always, and he only ever locks on to Link.
                    let hold = env.hold_targeting || !self.is_link();
                    let next = if self.is_link() { env.target.arrow_pointed } else { env.link };
                    self.state1 |= STATE1_15;
                    match next.filter(|&t| env.target(t).is_some_and(|a| a.flags & ACTOR_FLAG_LOCK_ON_DISABLED == 0)) {
                        Some(t) => {
                            let mut to = Some(t);
                            if to == self.focus_actor && self.is_link() {
                                to = env.target.arrow_hover_actor;
                            }
                            if to != self.focus_actor {
                                if !hold {
                                    self.state2 |= STATE2_13;
                                }
                                self.focus_actor = to;
                                self.z_target_active_timer = 15;
                                self.state2 &= !(STATE2_1 | STATE2_21);
                            } else if !hold {
                                self.release_lock_on();
                            }
                            self.state1 &= !STATE1_30;
                        }
                        None => {
                            if self.state1 & (STATE1_17 | STATE1_30) == 0 {
                                self.set_parallel();
                            }
                        }
                    }
                }
                if let Some(t) = self.focus_actor {
                    // The actor that locked Link on to itself isn't let go by its distance.
                    if self.is_link()
                        && Some(t) != self.auto_lock_on_actor
                        && env.target(t).is_none_or(|a| oot_game::target::lost(&env.data.target_ranges, a, true, self.actor.shape_rot.y, sp1c))
                    {
                        self.release_lock_on();
                        self.state1 |= STATE1_30;
                    }
                } else if let Some(t) = self.auto_lock_on_actor {
                    // Set by Player_SetAutoLockOnActor, which released any lock-on first.
                    self.focus_actor = Some(t);
                }
            }
            if let Some(t) = self.focus_actor {
                self.state1 &= !(STATE1_16 | STATE1_17);
                if self.state1 & STATE1_11 != 0 || !env.target(t).is_some_and(|a| a.is_hostile()) {
                    self.state1 |= STATE1_16;
                }
            } else if self.state1 & STATE1_17 != 0 {
                self.state2 &= !STATE2_13;
            } else {
                self.clear_z_targeting();
            }
        } else {
            self.clear_z_targeting();
        }
    }

    /// `func_8083DB98`: turn the head (and torso) towards the target's focus.
    fn func_8083DB98(&mut self, env: &Env, arg1: bool) -> i16 {
        let Some(t) = self.focus_actor.and_then(|t| env.target(t)) else { return self.actor.shape_rot.y };
        let from = Vec3::new(self.actor.world_pos.x, self.head_pos.y + 3.0, self.actor.world_pos.z);
        let pitch = oot_game::target::pitch_to(from, t.focus_pos);
        let yaw = oot_game::target::yaw_to(from, t.focus_pos);
        smooth_step_to_s(&mut self.actor.focus_rot.y, yaw, 4, 10000, 0);
        smooth_step_to_s(&mut self.actor.focus_rot.x, pitch, 4, 10000, 0);
        self.unk_6AE_rot_flags |= 2;
        self.func_80836AB8_arg(arg1)
    }

    /// `func_808334E4` / `func_80833528`: the locked-on wait animations (right / left foot forward),
    /// the boomerang's raised (`func_808334B4`).
    fn func_808334E4(&self, data: &GameData) -> AnimId {
        if self.func_808334b4() { data.anim("link_boom_throw_waitR") } else { self.anim(data, group::TARGET_WAIT_R) }
    }
    fn func_80833528(&self, data: &GameData) -> AnimId {
        if self.func_808334b4() { data.anim("link_boom_throw_waitL") } else { self.anim(data, group::TARGET_WAIT_L) }
    }

    /// `func_808335B0` / `func_808335F4`: the side walks (`PLAYER_ANIMGROUP_side_walkR` / `L`), the
    /// boomerang's raised.
    fn func_808335b0(&self, data: &GameData) -> AnimId {
        if self.func_808334b4() { data.anim("link_boom_throw_side_walkR") } else { self.anim(data, group::SIDESTEP_L) }
    }
    fn func_808335f4(&self, data: &GameData) -> AnimId {
        if self.func_808334b4() { data.anim("link_boom_throw_side_walkL") } else { self.anim(data, group::SIDESTEP_R) }
    }

    /// `func_808401B0`: blend the two target waits by `unk_870`.
    fn func_808401B0(&mut self, data: &GameData) {
        let (a, b) = (self.func_808334E4(data), self.func_80833528(data));
        self.skel.blend_to_joint(data, a, self.unk_868, b, self.unk_868, self.unk_870);
    }

    /// `func_80840138`: which foot leads (`unk_874`), eased into `unk_870`.
    fn func_80840138(&mut self, speed: f32, yaw: i16) {
        let d = yaw.wrapping_sub(self.actor.shape_rot.y);
        if speed > 0.0 {
            self.unk_874 = if d < 0 { 0.0 } else { 1.0 };
        }
        step_to_f(&mut self.unk_870, self.unk_874, 0.3);
    }

    /// `func_8083FC68`: locked on, classify the stick: 1 run forward, -1 step back, 0 sidestep/stay.
    fn func_8083FC68(&mut self, env: &Env, speed: f32, yaw: i16) -> i32 {
        let sp1c = yaw.wrapping_sub(self.actor.shape_rot.y) as f32;
        if self.focus_actor.is_some() {
            let aiming = self.func_8002dd78() || self.func_808334b4();
            self.func_8083DB98(env, aiming);
        }
        let t = sp1c.abs() / 32768.0;
        if speed > (t * t) * 50.0 + 6.0 {
            1
        } else if speed > (1.0 - t) * 10.0 + 6.8 {
            -1
        } else {
            0
        }
    }

    /// `func_8083FD78`: the same for parallel mode (relative to `targetYaw`).
    fn func_8083FD78(&mut self, env: &Env, speed: &mut f32, yaw: &mut i16) -> i32 {
        let sp2e = yaw.wrapping_sub(self.target_yaw);
        let sp2c = (sp2e as i32).unsigned_abs() as u16;
        if (self.func_8002dd78() || self.func_808334b4()) && self.focus_actor.is_none() {
            // Aiming in parallel: only sideways, the focus pitched by the stick.
            *speed *= sin_s(sp2c as i16);
            if *speed != 0.0 {
                *yaw = ((if sp2e >= 0 { 1i32 } else { -1 }) << 0xE).wrapping_add(self.actor.shape_rot.y as i32) as i16;
            } else {
                *yaw = self.actor.shape_rot.y;
            }
            if self.focus_actor.is_some() {
                self.func_8083DB98(env, true);
            } else {
                let t = (self.input.rel.stick_y as f32 * 240.0) as i32 as i16;
                smooth_step_to_s(&mut self.actor.focus_rot.x, t, 14, 4000, 30);
                self.func_80836AB8_arg(true);
            }
        } else if self.focus_actor.is_some() {
            return self.func_8083FC68(env, *speed, *yaw);
        } else {
            self.func_8083DC54(env);
            if *speed != 0.0 && sp2c < 6000 {
                return 1;
            } else if *speed > sin_s((0x4000u16.wrapping_sub(sp2c >> 1)) as i16) * 200.0 {
                return -1;
            }
        }
        0
    }

    /// `func_8083CEAC`: lock on (standing).
    fn func_8083CEAC(&mut self, data: &GameData) {
        self.setup_action(data, Action::TargetIdle, 1);
        let a = self.anim(data, group::TARGET_ENTER);
        self.anim_change_once_morph(data, a);
        self.action_var2 = 1;
    }

    /// `func_80839F30`: parallel mode (standing).
    fn func_80839F30(&mut self, data: &GameData) {
        self.setup_action(data, Action::ParallelIdle, 1);
        let a = self.anim(data, group::WAIT);
        self.anim_change_once_morph(data, a);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_80839E88`: back to the locked-on wait, keeping the leading foot.
    fn func_80839E88(&mut self, data: &GameData) {
        self.setup_action(data, Action::TargetIdle, 1);
        let anim = if self.unk_870 < 0.5 {
            self.unk_870 = 0.0;
            self.func_808334E4(data)
        } else {
            self.unk_870 = 1.0;
            self.func_80833528(data)
        };
        self.unk_874 = self.unk_870;
        self.skel.play_loop(data, anim);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_80839F90`.
    fn func_80839F90(&mut self, data: &GameData) {
        if self.state1 & STATE1_4 != 0 {
            self.func_80839E88(data);
        } else if self.friendly_lock_on_or_parallel() {
            self.func_80839F30(data);
        } else {
            self.func_80853080(data);
        }
    }

    /// `func_8083CF10`: target lost while standing.
    fn func_8083CF10(&mut self, data: &GameData) {
        if self.linear_velocity != 0.0 {
            self.func_8083C858(data);
        } else {
            self.func_8083CE0C(data);
        }
    }

    /// `func_8083CE0C`: end the lock-on stance.
    fn func_8083CE0C(&mut self, data: &GameData) {
        self.setup_action(data, Action::StandingStill, 1);
        let a = if self.unk_870 < 0.5 { self.anim(data, group::TARGET_EXIT_L) } else { self.anim(data, group::TARGET_EXIT_R) };
        self.skel.play_once(data, a);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_8083CBF0`: step back from the target.
    fn func_8083CBF0(&mut self, data: &GameData, yaw: i16) {
        self.setup_action(data, Action::TargetBackwalk, 1);
        let a = data.anim("link_anchor_back_walk");
        let last = data.anims[a].last_frame();
        self.skel.change(data, a, 2.2, 0.0, last, ANIMMODE_ONCE, -6.0);
        self.linear_velocity = 8.0;
        self.current_yaw = yaw;
    }

    /// `func_8083CC9C`: start sidestepping.
    fn func_8083CC9C(&mut self, data: &GameData) {
        self.setup_action(data, Action::Sidestep, 1);
        let a = self.anim(data, group::SIDESTEP_L);
        self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -6.0);
        self.unk_868 = 0.0;
    }

    /// `func_8083CB2C`: start walking backwards in parallel mode.
    fn func_8083CB2C(&mut self, data: &GameData, yaw: i16) {
        self.setup_action(data, Action::ParallelBackwalk, 1);
        self.skel.copy_joint_to_morph();
        self.unk_864 = 0.0;
        self.unk_868 = 0.0;
        self.current_yaw = yaw;
    }

    /// `func_8083CB94`: start walking sideways in parallel mode.
    fn func_8083CB94(&mut self, data: &GameData) {
        self.setup_action(data, Action::ParallelWalk, 1);
        let a = self.anim(data, group::WALK);
        self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -6.0);
    }

    /// `Player_SetupActionPreserveAnimMovement`: switch action keeping the animation-driven movement flags.
    fn setup_action_preserve_anim_movement(&mut self, data: &GameData, action: Action, flags: i32) {
        let t = self.skel.move_flags;
        self.skel.move_flags = 0;
        self.setup_action(data, action, flags);
        self.skel.move_flags = t;
    }

    /// `Player_Action_80840450`: locked on, standing (and turning to face the target).
    fn action_80840450(&mut self, env: &Env) {
        let data = env.data;
        // PLAYER_STATE3_3 (sword swing recovery): no melee weapon in hand yet.
        self.state3 &= !STATE3_3;
        if self.action_var2 != 0 {
            if self.skel.update(data) {
                self.finish_anim_movement();
                let a = self.func_808334E4(data);
                self.skel.play_loop(data, a);
                self.action_var2 = 0;
                self.state3 &= !STATE3_3;
            }
            self.func_80833C3C();
        } else {
            self.func_808401B0(data);
        }
        self.decelerate_to_zero();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST1, true) {
            // func_80834B5C (shield up) is never the upper-body action here.
            if !self.player_update_hostile_lock_on_env(env) && !self.friendly_lock_on_or_parallel() {
                self.func_8083CF10(data);
                return;
            }
            let (_, sp44, sp42) = self.get_movement_speed_and_yaw(env, 0.0);
            let t1 = self.func_8083FC68(env, sp44, sp42);
            if t1 > 0 {
                self.func_8083C8DC(data, sp42);
                return;
            }
            if t1 < 0 {
                self.func_8083CBF0(data, sp42);
                return;
            }
            if sp44 > 4.0 {
                self.func_8083CC9C(data);
                return;
            }
            self.func_8084029C(self.linear_velocity * 0.3 + 1.0);
            self.func_80840138(sp44, sp42);
            let t2 = self.unk_868 as u32;
            if t2 < 6 || t2.wrapping_sub(0xE) < 6 {
                step_to_f(&mut self.linear_velocity, 0.0, 1.5);
                return;
            }
            let t3 = sp42.wrapping_sub(self.current_yaw);
            let t4 = abs16(t3);
            if t4 > 0x4000 {
                if step_to_f(&mut self.linear_velocity, 0.0, 1.5) {
                    self.current_yaw = sp42;
                }
                return;
            }
            asym_step_to_f(&mut self.linear_velocity, sp44 * 0.3, 2.0, 1.5);
            if self.state3 & STATE3_3 == 0 {
                scaled_step_to_s(&mut self.current_yaw, sp42, (t4 as f32 * 0.1) as i16);
            }
        }
    }

    /// `Player_Action_808407CC`: parallel mode, standing.
    fn action_808407cc(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            self.finish_anim_movement();
            let a = self.anim(data, group::WAIT);
            self.skel.play_once(data, a);
        }
        self.decelerate_to_zero();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST2, true) {
            if self.player_update_hostile_lock_on_env(env) {
                self.func_8083CEAC(data);
                return;
            }
            if !self.friendly_lock_on_or_parallel() {
                self.setup_action_preserve_anim_movement(data, Action::StandingStill, 1);
                self.current_yaw = self.actor.shape_rot.y;
                return;
            }
            let (_, mut sp3c, mut sp3a) = self.get_movement_speed_and_yaw(env, 0.0);
            let t1 = self.func_8083FD78(env, &mut sp3c, &mut sp3a);
            if t1 > 0 {
                self.func_8083C8DC(data, sp3a);
                return;
            }
            if t1 < 0 {
                self.func_8083CB2C(data, sp3a);
                return;
            }
            if sp3c > 4.9 {
                self.func_8083CC9C(data);
                self.func_80833C3C();
                return;
            }
            if sp3c != 0.0 {
                self.func_8083CB94(data);
                return;
            }
            let t2 = sp3a.wrapping_sub(self.actor.shape_rot.y);
            if abs16(t2) > 800 {
                self.setup_turn_in_place(data, sp3a);
            }
        }
    }

    /// `Player_Action_8084227C`: running forward while targeting.
    fn action_8084227c(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        self.func_80841EE4(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST9, true) {
            if !self.is_z_targeting_with_hostile_update(env) {
                self.func_8083C858(data);
                return;
            }
            let (_, mut sp2c, mut sp2a) = self.get_movement_speed_and_yaw(env, 0.0);
            if !self.func_8083C484(&mut sp2c, &mut sp2a) {
                let stop = if self.friendly_lock_on_or_parallel() {
                    sp2c != 0.0 && self.func_8083FD78(env, &mut sp2c, &mut sp2a) <= 0
                } else {
                    self.func_8083FC68(env, sp2c, sp2a) <= 0
                };
                if stop {
                    self.func_80839F90(data);
                    return;
                }
                self.func_8083DF68(sp2c, sp2a);
                self.func_8083DDC8(env);
                if self.linear_velocity == 0.0 && sp2c == 0.0 {
                    self.func_80839F90(data);
                }
            }
        }
    }

    /// `func_80841860`: sidestep animation, the two sidestep cycles blended by `unk_870`.
    fn func_80841860(&mut self, data: &GameData) {
        let a = self.anim(data, group::SIDESTEP_R);
        let b = self.anim(data, group::SIDESTEP_L);
        self.skel.animation = a;
        let r = |n| self.regs.reg(n) as f32 / 1000.0;
        self.func_8084029C(r(30) + r(32) * self.linear_velocity);
        let frame = self.unk_868 * (16.0 / 29.0);
        self.skel.blend_to_joint(data, b, frame, a, frame, self.unk_870);
    }

    /// `Player_Action_8084193C`: sidestepping.
    fn action_8084193c(&mut self, env: &Env) {
        let data = env.data;
        self.func_80841860(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST5, true) {
            if !self.is_z_targeting_with_hostile_update(env) {
                self.func_8083C858(data);
                return;
            }
            let (_, mut sp3c, mut sp3a) = self.get_movement_speed_and_yaw(env, 0.0);
            let t1 = if self.friendly_lock_on_or_parallel() { self.func_8083FD78(env, &mut sp3c, &mut sp3a) } else { self.func_8083FC68(env, sp3c, sp3a) };
            if t1 > 0 {
                self.func_8083C858(data);
                return;
            }
            if t1 < 0 {
                if self.friendly_lock_on_or_parallel() {
                    self.func_8083CB2C(data, sp3a);
                } else {
                    self.func_8083CBF0(data, sp3a);
                }
                return;
            }
            if self.linear_velocity < 3.6 && sp3c < 4.0 {
                if self.state1 & STATE1_4 == 0 && self.friendly_lock_on_or_parallel() {
                    self.func_8083CB94(data);
                } else {
                    self.func_80839F90(data);
                }
                return;
            }
            self.func_80840138(sp3c, sp3a);
            let t2 = sp3a.wrapping_sub(self.current_yaw);
            let t3 = abs16(t2);
            if t3 > 0x4000 {
                if step_to_f(&mut self.linear_velocity, 0.0, 3.0) {
                    self.current_yaw = sp3a;
                }
                return;
            }
            asym_step_to_f(&mut self.linear_velocity, sp3c * 0.9, 2.0, 3.0);
            scaled_step_to_s(&mut self.current_yaw, sp3a, (t3 as f32 * 0.1) as i16);
        }
    }

    /// `Player_Action_808423EC`: the step back from a locked target.
    fn action_808423ec(&mut self, env: &Env) {
        let data = env.data;
        let sp34 = self.skel.update(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST5, true) {
            if !self.is_z_targeting_with_hostile_update(env) {
                self.func_8083C858(data);
                return;
            }
            let (_, sp30, sp2e) = self.get_movement_speed_and_yaw(env, 0.0);
            if self.skel.morph_weight == 0.0 && self.skel.cur_frame > 5.0 {
                self.decelerate_to_zero();
                if self.skel.cur_frame > 10.0 && self.func_8083FC68(env, sp30, sp2e) < 0 {
                    self.func_8083CBF0(data, sp2e);
                    return;
                }
                if sp34 {
                    // func_8083CD00.
                    self.setup_action(data, Action::TargetBackBrake, 1);
                    let a = data.anim("link_anchor_back_brake");
                    self.skel.play_once_set_speed(data, a, 2.0);
                }
            }
        }
    }

    /// `Player_Action_8084251C`: braking after the step back.
    fn action_8084251c(&mut self, env: &Env) {
        let data = env.data;
        let sp34 = self.skel.update(data);
        self.decelerate_to_zero();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST10, true) {
            let (_, sp30, sp2e) = self.get_movement_speed_and_yaw(env, 0.0);
            if self.linear_velocity == 0.0 {
                self.current_yaw = self.actor.shape_rot.y;
                if self.func_8083FC68(env, sp30, sp2e) > 0 {
                    self.func_8083C858(data);
                    return;
                }
                if sp30 != 0.0 || sp34 {
                    self.func_80839F90(data);
                }
            }
        }
    }

    /// `Player_Action_80840DE4`: walking sideways in parallel mode. The side-walk cycle plays at a speed set
    /// by `linearVelocity × MREG(95) / 100`, signed by which way Player moves.
    fn action_80840de4(&mut self, env: &Env) {
        let data = env.data;
        self.skel.mode = ANIMMODE_LOOP;
        self.skel.animation = self.func_8083356c(data);
        let (frames, coeff) = (29.0, self.regs.mreg(95) as f32 / 100.0);
        self.skel.anim_length = frames;
        self.skel.end_frame = frames - 1.0;
        let dir = if self.current_yaw.wrapping_sub(self.actor.shape_rot.y) >= 0 { 1.0 } else { -1.0 };
        self.skel.play_speed = dir * (self.linear_velocity * coeff);
        self.skel.update(data);
        if self.skel.on_frame(0.0) || self.skel.on_frame(frames * 0.5) {
            let v = self.linear_velocity;
            self.play_stepping_sfx(v);
        }
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST3, true) {
            if self.player_update_hostile_lock_on_env(env) {
                self.func_8083CEAC(data);
                return;
            }
            if !self.friendly_lock_on_or_parallel() {
                self.func_80853080(data);
                return;
            }
            let (_, mut sp44, mut sp42) = self.get_movement_speed_and_yaw(env, 0.0);
            let t1 = self.func_8083FD78(env, &mut sp44, &mut sp42);
            if t1 > 0 {
                self.func_8083C8DC(data, sp42);
                return;
            }
            if t1 < 0 {
                self.func_8083CB2C(data, sp42);
                return;
            }
            if sp44 > 4.9 {
                self.func_8083CC9C(data);
                self.func_80833C3C();
                return;
            }
            if sp44 == 0.0 && self.linear_velocity == 0.0 {
                self.func_80839F30(data);
                return;
            }
            let t2 = sp42.wrapping_sub(self.current_yaw);
            let t3 = abs16(t2);
            if t3 > 0x4000 {
                if step_to_f(&mut self.linear_velocity, 0.0, 1.5) {
                    self.current_yaw = sp42;
                }
                return;
            }
            asym_step_to_f(&mut self.linear_velocity, sp44 * 0.4, 1.5, 1.5);
            scaled_step_to_s(&mut self.current_yaw, sp42, (t3 as f32 * 0.1) as i16);
        }
    }

    /// `func_80841138`: parallel back walk/run animation (like `func_80841EE4` with the back cycles).
    fn func_80841138(&mut self, data: &GameData) {
        let r = |n| self.regs.reg(n) as f32 / 1000.0;
        let back = self.anim(data, group::PARALLEL_BACKWALK);
        let temp1;
        if self.unk_864 < 1.0 {
            self.func_8084029C(r(35));
            self.skel.load_to_joint(data, back, self.unk_868);
            self.unk_864 = (self.unk_864 + UPDATE_SCALE).min(1.0);
            temp1 = self.unk_864;
        } else {
            let temp2 = self.linear_velocity - (self.regs.reg(48) as f32 / 100.0);
            if temp2 < 0.0 {
                temp1 = 1.0;
                self.func_8084029C(r(35) + r(36) * self.linear_velocity);
                self.skel.load_to_joint(data, back, self.unk_868);
            } else {
                let mut t = r(37) * temp2;
                if t < 1.0 {
                    self.func_8084029C(r(35) + r(36) * self.linear_velocity);
                } else {
                    t = 1.0;
                    self.func_8084029C(1.2 + r(38) * temp2);
                }
                temp1 = t;
                self.skel.load_to_morph(data, back, self.unk_868);
                let run = data.anim("link_normal_back_run");
                self.skel.load_to_joint(data, run, self.unk_868 * (16.0 / 29.0));
            }
        }
        if temp1 < 1.0 {
            self.skel.interp_joint_morph(1.0 - temp1);
        }
    }

    /// `Player_Action_808414F8`: walking/running backwards in parallel mode.
    fn action_808414f8(&mut self, env: &Env) {
        let data = env.data;
        self.func_80841138(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST4, true) {
            if !self.is_z_targeting_with_hostile_update(env) {
                let y = self.current_yaw;
                self.func_8083C8DC(data, y);
                return;
            }
            let (_, mut sp34, mut sp32) = self.get_movement_speed_and_yaw(env, 0.0);
            let sp2c = self.func_8083FD78(env, &mut sp34, &mut sp32);
            if sp2c >= 0 {
                // func_80841458.
                let handled = if self.linear_velocity > 6.0 {
                    // func_8084140C.
                    self.setup_action(data, Action::ParallelBackBrake, 1);
                    let a = data.anim("link_normal_back_brake");
                    self.anim_change_once_morph(data, a);
                    true
                } else if sp34 != 0.0 {
                    if self.decelerate_to_zero() {
                        // func_80841458 also resets *arg2 to currentYaw; it isn't read again.
                        sp34 = 0.0;
                        false
                    } else {
                        true
                    }
                } else {
                    false
                };
                if !handled {
                    if sp2c != 0 {
                        self.func_8083C858(data);
                    } else if sp34 > 4.9 {
                        self.func_8083CC9C(data);
                    } else {
                        self.func_8083CB94(data);
                    }
                }
            } else {
                let sp2a = sp32.wrapping_sub(self.current_yaw);
                asym_step_to_f(&mut self.linear_velocity, sp34 * 1.5, 1.5, 2.0);
                scaled_step_to_s(&mut self.current_yaw, sp32, (sp2a as f32 * 0.1) as i16);
                if sp34 == 0.0 && self.linear_velocity == 0.0 {
                    self.func_80839F30(data);
                }
            }
        }
    }

    /// `Player_Action_8084170C`: braking out of a parallel back run.
    fn action_8084170c(&mut self, env: &Env) {
        let data = env.data;
        let sp34 = self.skel.update(data);
        self.decelerate_to_zero();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST4, true) {
            let (_, mut sp30, mut sp2e) = self.get_movement_speed_and_yaw(env, 0.0);
            if self.linear_velocity == 0.0 {
                self.current_yaw = self.actor.shape_rot.y;
                if self.func_8083FD78(env, &mut sp30, &mut sp2e) > 0 {
                    self.func_8083C858(data);
                } else if sp30 != 0.0 || sp34 {
                    // func_808416C0.
                    self.setup_action(data, Action::ParallelBackBrakeEnd, 1);
                    let a = data.anim("link_normal_back_brake_end");
                    self.skel.play_once(data, a);
                }
            }
        }
    }

    /// `Player_Action_808417FC`: end of the parallel back brake.
    fn action_808417fc(&mut self, env: &Env) {
        let data = env.data;
        let sp1c = self.skel.update(data);
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST4, true) && sp1c {
            self.func_80839F30(data);
        }
    }

    /// `Player_ActionHandler_10` (interrupt 10): A while targeting: a side hop or backflip away from the
    /// stick's forward; with the stick forward or let go, a jump slash with a sword in hand that
    /// can be used, else a roll.
    fn action_handler_10(&mut self, env: &Env) -> bool {
        let floor_effect = self.actor.floor_poly.map(|p| env.col.floor_effect(p)).unwrap_or(0);
        // Room behaviour type 1 is 0 here (not ROOM_TYPE_INDOORS).
        if self.input.press.held(BTN_A) && self.s.floor_type != FLOOR_TYPE_7 && floor_effect != 1 {
            let sp2c = self.stick_dir();
            if sp2c <= 0 {
                if self.is_z_targeting() {
                    if !self.is_link() {
                        // Dark Link: straight up (REG(69)), or a roll with the stick forward.
                        if sp2c < 0 {
                            let a = env.data.anim("link_normal_jump");
                            let vy = self.regs.reg(69) as f32 / 100.0;
                            self.func_80838940(env.data, Some(a), vy, NA_SE_VO_LI_SWORD_N);
                        } else {
                            self.setup_roll(env.data);
                        }
                    } else if Self::melee_weapon(self.held_item_ap) != 0 && self.can_update_items(env.data) {
                        let start = env.data.items.mwa("JUMPSLASH_START");
                        self.func_8083BA90(env.data, start, 5.0, 5.0);
                    } else {
                        self.setup_roll(env.data);
                    }
                    return true;
                }
            } else {
                self.func_8083BCD0(env.data, sp2c);
                return true;
            }
        }
        false
    }

    /// `func_8083BA90`: a jump slash (`arg2`, its start) off the ground at `xz_speed` and
    /// `y_velocity`, `NA_SE_VO_LI_SWORD_L`.
    fn func_8083BA90(&mut self, data: &GameData, arg2: usize, xz_speed: f32, y_velocity: f32) {
        self.func_80837948(data, arg2);
        self.setup_action(data, Action::JumpSlash, 0);
        self.state3 |= STATE3_1;
        self.current_yaw = self.actor.shape_rot.y;
        self.linear_velocity = xz_speed;
        self.actor.velocity.y = y_velocity;
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.hover_boots_timer = 0;
        self.play_jumping_sfx();
        self.play_voice_sfx(NA_SE_VO_LI_SWORD_L);
    }

    /// `func_8083BBA0`: the jump slash from the air (at 3 across and 4.5 up), off a floor that
    /// allows it.
    fn func_8083BBA0(&mut self, env: &Env) -> bool {
        if self.func_8083BB20() && self.s.floor_type != FLOOR_TYPE_7 {
            let start = env.data.items.mwa("JUMPSLASH_START");
            self.func_8083BA90(env.data, start, 3.0, 4.5);
            return true;
        }
        false
    }

    /// `Player_Action_80844AF4`: the jump slash: falling at -1.2 with the slash's swing
    /// (`func_80842DF4`, cut short against a wall); in the air steered as a jump is, then on
    /// landing (`func_80843E64`, unless the fall killed him) its finish (the start's attack + 2),
    /// `unk_845` 3, the landing's sound.
    fn action_80844af4(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        self.actor.gravity = -1.2;
        self.skel.update(data);
        if !self.func_80842df4(env) {
            self.func_8084285C(env, 6.0, 7.0, 99.0);
            if !self.grounded() {
                let (_, speed, _) = self.get_movement_speed_and_yaw(env, 0.0);
                let yaw = self.current_yaw;
                self.func_8083DFE0(speed, yaw);
                return;
            }
            if self.func_80843E64(env) >= 0 {
                self.melee_weapon_animation += 2;
                let a = self.melee_weapon_animation;
                self.func_80837948(data, a);
                self.unk_845 = 3;
                self.play_landing_sfx();
            }
        }
    }

    /// `Player_Action_ExitGrotto`: rising out of the hole (gravity -1); falling, it's the fall
    /// (`func_80837B9C`); under 6 up, the speed eases to 3.
    fn action_exit_grotto(&mut self, env: &Env) {
        let data = env.data;
        self.actor.gravity = -1.0;
        self.skel.update(data);
        if self.actor.velocity.y < 0.0 {
            self.func_80837B9C(data);
        } else if self.actor.velocity.y < 6.0 {
            step_to_f(&mut self.linear_velocity, 3.0, 0.5);
        }
    }

    /// `Player_PutSwordInHand`: the age's sword (`sSwordItemIds[linkAge]`: the Master Sword for
    /// the adult, the Kokiri Sword for the child) in hand at once, no animation (a cutscene's
    /// plays): the hook gone (`Player_DestroyHookshot`), what's held let go
    /// (`Player_DetachHeldActor`), the item's action and models (`Player_InitItemAction`), the
    /// upper body back to it (`func_80834644`); with `play_sfx`, `NA_SE_IT_SWORD_PICKOUT`.
    pub(crate) fn put_sword_in_hand(&mut self, data: &GameData, play_sfx: bool) {
        use oot_game::item::{ITEM_SWORD_KOKIRI, ITEM_SWORD_MASTER};
        let sword = if self.adult { ITEM_SWORD_MASTER } else { ITEM_SWORD_KOKIRI };
        // sItemActions[swordItemId].
        let ap = data.items.item_action_params[sword as usize];
        self.destroy_hookshot(data);
        self.detach_held_actor(data);
        self.held_item_id = sword;
        self.next_model_group = self.action_to_model_group(data, ap);
        self.init_item_action(data, ap);
        self.func_80834644(data);
        if play_sfx {
            self.play_sfx(NA_SE_IT_SWORD_PICKOUT);
        }
    }

    /// `Player_Action_TimeTravelEnd`: on the pedestal after time travel (start mode 1). The
    /// animation stays on its first frame for `av2.animDelayTimer` (20) frames, then plays to its
    /// end (`endFrame` set back) and Link stands (`func_8083C0E8`). Meanwhile the adult cries on
    /// frame 158 (past `link_demo_return_to_past`'s 89: never heard, in the C too) and swings the
    /// sword (`func_8084E988`: `D_808549F0`, frame 60); the child jumps off with a cry and lands
    /// (`sJumpOffPedestalAnimSfxList`, PAL 1.0 and later).
    fn action_time_travel_end(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            // av1.startedAnim.
            if self.action_var1 == 0 {
                // DECR(av2.animDelayTimer) == 0.
                if self.action_var2 != 0 {
                    self.action_var2 -= 1;
                }
                if self.action_var2 == 0 {
                    self.action_var1 = 1;
                    self.skel.end_frame = self.skel.anim_length - 1.0;
                }
            } else {
                self.func_8083C0E8(data);
            }
        } else {
            if self.adult && self.skel.on_frame(158.0) {
                self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
                return;
            }
            let name = if !self.adult { "sJumpOffPedestalAnimSfxList" } else { "D_808549F0" };
            let t = env.audio.player_anim_sfx(name).to_vec();
            self.process_anim_sfx_list(&t);
        }
    }

    /// `Player_Action_BlueWarpArrive`: falling from the blue warp (held still in Lake Hylia's
    /// cutscene until its frame 305); within 150 of the floor the pose plays, slowing the fall
    /// towards 2 up; landed, the landing's sound and the pose to its end; then in Kokiri Forest a
    /// pending cutscene mode takes over, else standing. In the Chamber of the Sages a pending mode
    /// takes over at once. While a script gives Link a cue, he stays over its start (his height
    /// his own).
    fn action_blue_warp_arrive(&mut self, env: &Env) {
        let data = env.data;
        if self.action_var1 != 0 && env.cs_frames < 305 {
            self.actor.gravity = 0.0;
            self.actor.velocity.y = 0.0;
        } else if self.s.floor_dist < 150.0 {
            if self.skel.update(data) {
                // av2.playedLandingSfx.
                if self.action_var2 == 0 {
                    if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                        self.skel.end_frame = self.skel.anim_length - 1.0;
                        self.play_landing_sfx();
                        self.action_var2 = 1;
                    }
                } else {
                    if env.scene_id == SCENE_KOKIRI_FOREST && self.start_cs_action(data) {
                        return;
                    }
                    self.func_80853080(data);
                }
            }
            smooth_step_to_f(&mut self.actor.velocity.y, 2.0, 0.3, 8.0, 0.5);
        }
        if env.scene_id == SCENE_CHAMBER_OF_THE_SAGES && self.start_cs_action(data) {
            return;
        }
        if env.cs_state != oot_game::cutscene::CS_STATE_IDLE
            && let Some(cue) = env.cs_link_action
        {
            let saved_y = self.actor.world_pos.y;
            let (x, z, teleported) = (self.actor.world_pos.x, self.actor.world_pos.z, self.actor.teleported);
            self.func_808529D0(env, &cue);
            self.actor.world_pos.y = saved_y;
            // Held over the cue's start: blended as he falls unless he's moved across.
            if (self.actor.world_pos.x, self.actor.world_pos.z) == (x, z) {
                self.actor.teleported = teleported;
            }
        }
    }

    /// `func_8083BCD0`: hop in direction `arg2` (1 left, 2 back = backflip, 3 right).
    fn func_8083BCD0(&mut self, data: &GameData, arg2: i8) {
        let side = arg2 & 1 != 0;
        let a = data.side_hop_anims[arg2 as usize][0];
        self.func_80838940(data, Some(a), if !side { 5.8 } else { 3.5 }, NA_SE_VO_LI_SWORD_N);
        self.action_var2 = 1;
        self.action_var1 = arg2;
        self.current_yaw = self.actor.shape_rot.y.wrapping_add(((arg2 as i32) << 14) as i16);
        self.linear_velocity = if !side { 6.0 } else { 8.5 };
        self.state2 |= STATE2_19;
        self.play_sfx(if ((arg2 as i32) << 0xE) == 0x8000 { NA_SE_PL_ROLL } else { NA_SE_PL_SKIP });
    }

    // ================================================================================
    // Items and the sword (Player_UpdateUpperBody, Player_UseItem, Player_Action_808502D0)

    /// `Player_CheckForIdleAnim`: -1 if playing the wait, 1 + index if an idle fidget (`sFidgetAnimations`), else 0.
    fn check_for_idle_anim(&self, data: &GameData) -> i32 {
        if self.anim(data, group::WAIT) == self.skel.animation {
            return -1;
        }
        for (i, a) in data.idle_variants.iter().flat_map(|p| p.iter()).enumerate() {
            if *a == self.skel.animation {
                return i as i32 + 1;
            }
        }
        0
    }

    /// `Player_UpdateUpperBody`: run the upper-body action; while it's active, its animation replaces the
    /// upper body (`sUpperBodyLimbCopyMap`), or the whole body when standing on the wait/fidget.
    fn update_upper_body(&mut self, env: &Env) -> bool {
        let data = env.data;
        // Hookshot has just connected with something Player can fly to (the hook his parent):
        // the flight.
        if self.state1 & STATE1_23 == 0 && self.actor.parent.is_some() && self.holds_hookshot(data) {
            self.setup_action(data, Action::HookshotFly, 1);
            self.state3 |= STATE3_7;
            self.skel.play_once(data, data.anim("link_hook_fly_start"));
            // ANIM_FLAG_UPDATE_XZ | _UPDATE_Y | _ENABLE_MOVEMENT | _ADJUST_STARTING_POS |
            // _OVERRIDE_MOVEMENT.
            self.start_anim_movement(0x9B);
            self.func_80832224();
            self.current_yaw = self.actor.shape_rot.y;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            self.hover_boots_timer = 0;
            self.unk_6AE_rot_flags |= UNK6AE_ROT_FOCUS_X | UNK6AE_ROT_FOCUS_Y | UNK6AE_ROT_UPPER_X;
            self.play_voice_sfx(NA_SE_VO_LI_LASH);
            return true;
        }
        if self.can_update_items(data) {
            self.update_items(env);
            if self.action == Action::ThrowNut {
                return true;
            }
        }
        if !self.run_upper(env) {
            return false;
        }
        // upperAnimInterpWeight (blend back out of skelAnime2) is only ever set to 0 in this decomp.
        if self.upper_copies_body {
            // func_808358F0 copied the body into the upper skeleton: the copy back is the same pose.
        } else if self.check_for_idle_anim(data) == 0 || self.linear_velocity != 0.0 {
            let mask = data.items.upper_body;
            let src = self.skel2.joint;
            self.skel.request_copy_external(&src, Some(mask));
        } else {
            let src = self.skel2.joint;
            self.skel.request_copy_external(&src, None);
        }
        true
    }

    /// `Player_CanUpdateItems`: the item system may run: not waiting for an item to be put away
    /// (unless a change to the cutscene's sword or to nothing is starting), and no change playing
    /// to an item not yet in hand.
    fn can_update_items(&self, data: &GameData) -> bool {
        use oot_game::item::ITEM_NONE;
        /// `ITEM_SWORD_CS` (`item.h`).
        const ITEM_SWORD_CS: u8 = 0xFC;
        (self.action != Action::ItemPutAway || (self.state1 & STATE1_8 != 0 && (self.held_item_id == ITEM_SWORD_CS || self.held_item_id == ITEM_NONE)))
            && (self.upper != UpperAction::Change || data.items.item_to_action_param(self.held_item_id) == self.held_item_ap)
    }

    fn run_upper(&mut self, env: &Env) -> bool {
        match self.upper {
            // func_8083485C.
            UpperAction::Default => self.func_80834758(env),
            // Player_UpperAction_Sword: func_80834758, then func_8083499C.
            UpperAction::Sword => {
                if self.func_80834758(env) {
                    true
                } else if self.state1 & STATE1_8 != 0 {
                    self.start_changing_held_item(env.data);
                    true
                } else {
                    false
                }
            }
            UpperAction::Change => self.upper_action_change_held_item(env),
            UpperAction::ShieldUp => self.func_80834b5c(env),
            UpperAction::ShieldHit => self.func_80834bd4(env),
            UpperAction::ShieldDown => self.func_80834c74(env),
            UpperAction::Bow => self.func_8083501c(env),
            UpperAction::BowDrawn => self.func_808351d4(env),
            UpperAction::BowShot => self.func_808353d8(env),
            UpperAction::BowLower => self.func_80835588(env),
            UpperAction::Carry => self.upper_action_carry_actor(env),
            UpperAction::Boomerang => self.func_80835800(env),
            UpperAction::BoomerangRaise => self.func_80835884(env),
            UpperAction::BoomerangAim => self.func_808358f0(env),
            UpperAction::BoomerangThrow => self.func_808359fc(env),
            UpperAction::BoomerangThrown => self.func_80835b60(env),
            UpperAction::BoomerangCatch => self.func_80835c08(env),
        }
    }

    /// `sItemActionUpdateFuncs[actionParam]`: the upper-body action for a held item.
    fn upper_for(&self, data: &GameData, ap: i32) -> UpperAction {
        let it = &data.items;
        if (it.ap("SWORD_MASTER")..=it.ap("SWORD_BIGGORON")).contains(&ap) {
            UpperAction::Sword
        } else if (it.ap("BOW")..=it.ap("LONGSHOT")).contains(&ap) {
            UpperAction::Bow
        } else if ap == it.ap("BOMB") || ap == it.ap("BOMBCHU") {
            UpperAction::Carry
        } else if ap == it.ap("BOOMERANG") {
            UpperAction::Boomerang
        } else {
            UpperAction::Default
        }
    }

    /// `Player_SetUpperActionFunc`.
    fn set_upper_action_func(&mut self, f: UpperAction) {
        self.upper = f;
        self.unk_836 = 0;
        self.upper_anim_interp_weight = 0.0;
        self.func_808326F0();
    }

    /// `func_808326F0`: the idle fidgets' voices stop (`D_8085361C`, the age's bank).
    fn func_808326F0(&mut self) {
        for id in [NA_SE_VO_LI_SWEAT, NA_SE_VO_LI_SNEEZE, NA_SE_VO_LI_RELAX, NA_SE_VO_LI_FALL_L] {
            self.sfx(PlayerSfx::StopById(id.wrapping_add(self.age.climb.unk_92)));
        }
    }

    /// `Player_UpdateItems`: the item buttons (`Player_ProcessItemButtons`) while Player may use
    /// them: Player's own category, no change starting, the held item the one in use (or the
    /// shield up), alive, no cutscene, no cutscene action, the main camera active, no exit
    /// starting, the timer not just run out (`TIMER_STATE_STOP`), no shooting gallery's game; then a
    /// change pending starts.
    fn update_items(&mut self, env: &Env) {
        let (health, trigger, timer_state) = {
            let io = env.io.borrow();
            (io.save.health, io.transition.trigger, io.save.timer_state)
        };
        if self.actor.category == ACTORCAT_PLAYER
            && self.state1 & STATE1_8 == 0
            && (self.held_item_ap == self.item_ap || self.state1 & STATE1_22 != 0)
            && health != 0
            && env.cs_state == oot_game::cutscene::CS_STATE_IDLE
            && self.cs_mode == 0
            && self.shooting_gallery_status == 0
            && env.active_cam_id == CAM_ID_MAIN
            && trigger != TRANS_TRIGGER_START
            && timer_state != oot_game::save::TIMER_STATE_STOP
        {
            self.process_item_buttons(env);
        }
        if self.state1 & STATE1_8 != 0 {
            self.start_changing_held_item(env.data);
        }
    }

    /// `Player_ItemIsInUse`: `item` is the one in use (`itemAction`).
    fn item_is_in_use(&self, data: &GameData, item: u8) -> bool {
        item < oot_game::item::ITEM_NONE_FE && data.items.item_to_action_param(item) == self.item_ap
    }

    /// `Player_ItemIsItemAction`.
    fn item_is_item_action(data: &GameData, item1: u8, item_action: i32) -> bool {
        item1 < oot_game::item::ITEM_NONE_FE && data.items.item_to_action_param(item1) == item_action
    }

    /// `Player_GetItemOnButton`: B's item and the three C buttons' (`B_BTN_ITEM`, `C_BTN_ITEM`),
    /// `ITEM_NONE` past them (no button pressed). In the bowling alley's game each is a Bombchu, or
    /// nothing with none left.
    fn get_item_on_button(&self, buttons: &[u8; 4], index: usize) -> u8 {
        if index < 4 && self.bombchu_bowling_status != 0 {
            return if self.bombchu_bowling_status > 0 { oot_game::item::ITEM_BOMBCHU } else { oot_game::item::ITEM_NONE };
        }
        buttons.get(index).copied().unwrap_or(oot_game::item::ITEM_NONE)
    }

    /// `Player_ProcessItemButtons`: a mask no C button has any more comes off; an item in use
    /// (from the fishing rod on) that no button has is put away; then the first of B, C-Left,
    /// C-Down and C-Right pressed (`sItemButtons`) uses its item, or with none pressed, a button
    /// held down with the item in hand marks it held (`sHeldItemButtonIsHeldDown`).
    fn process_item_buttons(&mut self, env: &Env) {
        use oot_game::item::{ITEM_NONE, ITEM_NONE_FE};
        let data = env.data;
        let buttons = {
            let io = env.io.borrow();
            [io.save.b_btn_item(), io.save.c_btn_item(0), io.save.c_btn_item(1), io.save.c_btn_item(2)]
        };
        if self.current_mask != PLAYER_MASK_NONE {
            let mask_item_action = self.current_mask as i32 - 1 + data.items.ap("MASK_KEATON");
            if !buttons[1..].iter().any(|&b| Self::item_is_item_action(data, b, mask_item_action)) {
                self.current_mask = PLAYER_MASK_NONE;
            }
        }
        if self.state1 & (STATE1_11 | STATE1_29) != 0 || self.func_8008f128(data) {
            return;
        }
        if self.item_ap >= data.items.ap("FISHING_POLE") && !buttons.iter().any(|&b| self.item_is_in_use(data, b)) {
            self.use_item(data, ITEM_NONE);
            return;
        }
        let i = S_ITEM_BUTTONS.iter().position(|&b| self.input.press.held(b)).unwrap_or(S_ITEM_BUTTONS.len());
        let item = self.get_item_on_button(&buttons, i);
        if item >= ITEM_NONE_FE {
            let i = S_ITEM_BUTTONS.iter().position(|&b| self.input.cur.held(b)).unwrap_or(S_ITEM_BUTTONS.len());
            let item = self.get_item_on_button(&buttons, i);
            if item < ITEM_NONE_FE && data.items.item_to_action_param(item) == self.held_item_ap {
                self.s.held_item_button_is_held_down = true;
            }
        } else {
            self.held_item_button = i as i8;
            self.use_item(data, item);
        }
    }

    // ================================================================================
    // The bow and the slingshot (func_80834D2C to func_80835588), first person
    // (func_8083B8F4, func_8083AD4C, Player_Action_8084B1D8), the Deku nut (func_8083C61C,
    // Player_Action_8084E604)

    /// `func_8002DD6C` (`z_actor.c`): the bow, the slingshot or the hookshot in hand
    /// (`PLAYER_STATE1_3`, from `Player_InitBowOrSlingshotIA` or `Player_InitHookshotIA`).
    fn func_8002dd6c(&self) -> bool {
        self.state1 & STATE1_3 != 0
    }

    /// `func_8002DD78` (`z_actor.c`): and raised (`unk_834`).
    fn func_8002dd78(&self) -> bool {
        self.func_8002dd6c() && self.unk_834 != 0
    }

    /// `func_808332E4`: the boomerang in hand (`PLAYER_STATE1_USING_BOOMERANG`).
    fn func_808332e4(&self) -> bool {
        self.state1 & STATE1_24 != 0
    }

    /// `func_808334B4`: and raised.
    fn func_808334b4(&self) -> bool {
        self.func_808332e4() && self.unk_834 != 0
    }

    /// `func_8083356C`: walking sideways in parallel mode, the bow's side walk while aiming.
    fn func_8083356c(&self, data: &GameData) -> AnimId {
        if self.func_8002dd78() { data.anim("link_bow_side_walk") } else { self.anim(data, group::PARALLEL_SIDEWALK) }
    }

    /// `func_80832564`: `func_80832440`, and `Player_DetachHeldActor`.
    fn func_80832564(&mut self, data: &GameData) {
        self.func_80832440();
        self.detach_held_actor(data);
    }

    /// `func_8084FF7C` (`Player_UpdateCommon`, with the bow, slingshot or hookshot in hand): the
    /// string's spring after a shot: `unk_858` its stretch, `unk_85C` its speed, damped by 0.3.
    fn func_8084ff7c(&mut self) {
        self.unk_858 += self.unk_85c;
        self.unk_85c -= self.unk_858 * 5.0;
        self.unk_85c *= 0.3;
        if self.unk_85c.abs() < 0.00001 {
            self.unk_85c = 0.0;
            if self.unk_858.abs() < 0.00001 {
                self.unk_858 = 0.0;
            }
        }
    }

    /// `Camera_CheckValidMode(Play_GetCamera(play, CAM_ID_MAIN), mode)`: 0 if the main camera's
    /// setting has no such mode, -1 if it's already in it, else `mode | 0x80000000`. (The camera
    /// as this update began, with Player's own requests this update made.)
    fn camera_check_valid_mode(&self, env: &Env, mode: i16) -> i32 {
        let cur = self.s.cam_mode.unwrap_or(env.main_cam_mode);
        if env.main_cam_valid_modes & (1u32 << mode) == 0 {
            0
        } else if mode == cur {
            -1
        } else {
            (0x8000_0000u32 | mode as u32) as i32
        }
    }

    /// `Camera_RequestMode(Play_GetCamera(play, CAM_ID_MAIN), mode)`: what
    /// `Camera_RequestModeImpl` returns (-1 locked or unchanged; refused, `CAM_MODE_NORMAL` or,
    /// from another mode, `0xC0000000 | mode` with the camera forced to normal; else
    /// `0x80000000 | mode`). The request itself is made on the camera after Player's update, in
    /// its place among his requests (`PlayRequest::CamRequestMode`), with the camera's sounds.
    fn camera_request_mode(&mut self, env: &Env, mode: i16) -> i32 {
        use oot_game::camera::CAM_MODE_NORMAL;
        let cur = self.s.cam_mode.unwrap_or(env.main_cam_mode);
        self.play_requests.push(PlayRequest::CamRequestMode(mode));
        if env.cam_state_flags & CAM_STATE_LOCK_MODE != 0 {
            return -1;
        }
        if (env.main_cam_valid_modes & 0x3FFF_FFFF) & (1u32 << mode) == 0 {
            if cur != CAM_MODE_NORMAL {
                self.s.cam_mode = Some(CAM_MODE_NORMAL);
                return (0xC000_0000u32 | mode as u32) as i32;
            }
            return CAM_MODE_NORMAL as i32;
        }
        if mode == cur {
            return -1;
        }
        self.s.cam_mode = Some(mode);
        (0x8000_0000u32 | mode as u32) as i32
    }

    /// `func_80834D2C`: the item raised: the bow's (or hookshot's) ready on the upper body, if
    /// `func_8083442C` draws it; the boomerang's raise (`func_80835884`). Standing, the body waits
    /// (riding: `link_uma_anim_walk`).
    fn func_80834d2c(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.held_item_ap != data.items.ap("BOOMERANG") {
            if !self.func_8083442c(env) {
                return false;
            }
            let anim = data.anim(if !self.holds_hookshot(data) { "link_bow_bow_ready" } else { "link_hook_shot_ready" });
            self.skel2.play_once(data, anim);
        } else {
            self.set_upper_action_func(UpperAction::BoomerangRaise);
            self.unk_834 = 10;
            let a = data.anim("link_boom_throw_wait2waitR");
            self.skel2.play_once(data, a);
        }
        if self.state1 & STATE1_23 != 0 {
            let a = data.anim("link_uma_anim_walk");
            self.skel.play_loop(data, a);
        } else if self.grounded() && !self.player_update_hostile_lock_on_env(env) {
            let a = self.anim(data, group::WAIT);
            self.skel.play_loop(data, a);
        }
        true
    }

    /// `func_80834E44`: B pressed in the shooting gallery's game (`shootingGalleryStatus > 0`).
    fn func_80834e44(&self) -> bool {
        self.shooting_gallery_status > 0 && self.input.press.held(eng_input::pad::BTN_B)
    }

    /// `func_80834E7C`: A, B or a C button held in the shooting gallery's game, or it's ending.
    fn func_80834e7c(&self) -> bool {
        use eng_input::pad::{BTN_A, BTN_B, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, BTN_CUP};
        self.shooting_gallery_status != 0 && (self.shooting_gallery_status < 0 || self.input.cur.button & (BTN_A | BTN_B | BTN_CUP | BTN_CDOWN | BTN_CLEFT | BTN_CRIGHT) != 0)
    }

    /// `func_80834EB8`: raised, stay in third person while Z-targeting (or where the main
    /// camera's setting has no aim, `CAM_MODE_AIM_ADULT` for either age); else first person
    /// (`unk_6AD` 2). Returns whether it stays in third person.
    fn func_80834eb8(&mut self, env: &Env) -> bool {
        if self.unk_6AD == 0 || self.unk_6AD == 2 {
            if self.is_z_targeting() || self.camera_check_valid_mode(env, oot_game::camera::CAM_MODE_AIM_ADULT) == 0 {
                return true;
            }
            self.unk_6AD = 2;
        }
        false
    }

    /// `func_80834F2C`: the item's button pressed again (`sUseHeldItem`), no door ahead and no
    /// boomerang in flight: raise it (`func_80834D2C`), then `func_80834EB8`.
    fn func_80834f2c(&mut self, env: &Env) -> bool {
        if self.door_type == PLAYER_DOORTYPE_NONE && self.state1 & STATE1_25 == 0 && (self.s.use_held_item || self.func_80834e44()) && self.func_80834d2c(env) {
            return self.func_80834eb8(env);
        }
        false
    }

    /// `func_80835800` (`sItemActionUpdateFuncs` for the boomerang): the shield first; thrown, wait
    /// for it (`func_80835B60`); else raised by the button (`func_80834F2C`).
    fn func_80835800(&mut self, env: &Env) -> bool {
        if self.func_80834758(env) {
            return true;
        }
        if self.state1 & STATE1_25 != 0 {
            self.set_upper_action_func(UpperAction::BoomerangThrown);
        } else if self.func_80834f2c(env) {
            return true;
        }
        false
    }

    /// `func_80835884`: raising it; at its end the raised loop (`link_boom_throw_waitR`).
    fn func_80835884(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.skel2.update(data) {
            self.set_upper_action_func(UpperAction::BoomerangAim);
            let a = data.anim("link_boom_throw_waitR");
            self.skel2.play_loop(data, a);
        }
        self.func_80834eb8(env);
        true
    }

    /// `func_808358F0`: raised. Locked on or side-walking (the body on one of `func_808334E4`,
    /// `func_80833528`, `func_808335B0`, `func_808335F4`'s animations), the upper body takes the
    /// body's pose (`AnimTaskQueue_AddCopy`); else its own loop. The button let go throws it:
    /// `link_boom_throwR`, or `L` with the left foot forward (`unk_870`).
    fn func_808358f0(&mut self, env: &Env) -> bool {
        let data = env.data;
        let anim_seg = self.skel.animation;
        if self.func_808334E4(data) == anim_seg || self.func_80833528(data) == anim_seg || self.func_808335b0(data) == anim_seg || self.func_808335f4(data) == anim_seg {
            self.upper_copies_body = true;
        } else {
            self.skel2.update(data);
        }
        self.func_80834eb8(env);
        if !self.s.held_item_button_is_held_down {
            self.set_upper_action_func(UpperAction::BoomerangThrow);
            let a = data.anim(if self.unk_870 < 0.5 { "link_boom_throwR" } else { "link_boom_throwL" });
            self.skel2.play_once(data, a);
        }
        true
    }

    /// `func_808359FC`: the throw. On frame 6 `En_Boom` is spawned 10 ahead and 30 up, pitched as
    /// Player's focus, turned 14000 right when locked on; it flies to the actor locked on
    /// (`moveTo`) and turns back after 20 frames (`PlayRequest::SpawnBoomerang`). Thrown, parallel
    /// unless locked on to an enemy, `unk_A73` 4, the throw's sound and voice. At the end, lowered.
    fn func_808359fc(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.skel2.update(data) {
            self.set_upper_action_func(UpperAction::BoomerangThrown);
            self.unk_834 = 0;
        } else if self.skel2.on_frame(6.0) {
            let pos_x = sin_s(self.actor.shape_rot.y) * 10.0 + self.actor.world_pos.x;
            let pos_z = cos_s(self.actor.shape_rot.y) * 10.0 + self.actor.world_pos.z;
            // s32 yaw, passed on as the spawn's s16.
            let yaw = if self.focus_actor.is_some() { (self.actor.shape_rot.y as i32 + 14000) as i16 } else { self.actor.shape_rot.y };
            let pos = Vec3::new(pos_x, self.actor.world_pos.y + 30.0, pos_z);
            self.play_requests.push(PlayRequest::SpawnBoomerang { pos, rot: [self.actor.focus_rot.x, yaw, 0], move_to: self.focus_actor });
            // The spawn's success assumed (the request undoes the flag on NULL).
            self.state1 |= STATE1_25;
            if !self.check_hostile_lock_on() {
                self.set_parallel();
            }
            self.unk_A73 = 4;
            self.play_sfx(NA_SE_IT_BOOMERANG_THROW);
            self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
        }
        true
    }

    /// `func_80835B60`: thrown. The shield first; back (no longer thrown): caught
    /// (`link_boom_catch`, the boomerang back in the left hand: `func_808357E8`), with its sound.
    fn func_80835b60(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.func_80834758(env) {
            return true;
        }
        if self.state1 & STATE1_25 == 0 {
            self.set_upper_action_func(UpperAction::BoomerangCatch);
            let a = data.anim("link_boom_catch");
            self.skel2.play_once(data, a);
            // func_808357E8(this, gPlayerLeftHandBoomerangDLs): the boomerang group's left hand,
            // which the draw opens only while thrown.
            self.play_sfx(NA_SE_PL_CATCH_BOOMERANG);
            self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
            return true;
        }
        false
    }

    /// `func_80835C08`: the catch, unless `func_80835800` takes over; at its end, in hand.
    fn func_80835c08(&mut self, env: &Env) -> bool {
        if !self.func_80835800(env) && self.skel2.update(env.data) {
            self.set_upper_action_func(UpperAction::Boomerang);
        }
        true
    }

    /// `func_80834FBC`: the hookshot's hook back on it (`actor.child`): held again, with its sound.
    fn func_80834fbc(&mut self) -> bool {
        if self.actor.child.is_some() {
            if self.held_actor.is_none() {
                self.held_actor = self.actor.child;
                self.request_rumble(255, 10, 250);
                self.play_sfx(NA_SE_IT_HOOKSHOT_RECEIVE);
            }
            return true;
        }
        false
    }

    /// `func_8083501C` (`sItemActionUpdateFuncs` for the bow, the slingshot and the hookshot):
    /// lowered; the shield (`func_80834758`) or the item raised (`func_80834F2C`) takes the upper
    /// body. `unk_860` is made positive (a new shot may draw).
    fn func_8083501c(&mut self, env: &Env) -> bool {
        if self.unk_860 >= 0 {
            self.unk_860 = -self.unk_860;
        }
        if (!self.holds_hookshot(env.data) || self.func_80834fbc()) && !self.func_80834758(env) && !self.func_80834f2c(env) {
            return false;
        }
        true
    }

    /// `func_80834380`: the ammo's item and the arrow type for what's in hand (the adult's bow, by
    /// its arrows' kind, a plain arrow on a horse; the child's slingshot, a seed), and the ammo
    /// left (`hbaAmmo` in horseback archery, `shootingGalleryStatus` itself in the gallery).
    fn func_80834380(&self, data: &GameData) -> (i32, u8, i16) {
        use oot_game::item::{ITEM_BOW, ITEM_SLINGSHOT};
        let (item, ty) = if self.adult {
            (ITEM_BOW, if self.state1 & STATE1_23 != 0 { ARROW_NORMAL_HORSE } else { ARROW_NORMAL + (self.held_item_ap - data.items.ap("BOW")) as i16 })
        } else {
            (ITEM_SLINGSHOT, ARROW_SEED)
        };
        let ammo = match self.hba_ammo_view {
            Some(n) => n as i32,
            None if self.shooting_gallery_status != 0 => self.shooting_gallery_status as i32,
            None => self.ammo(item) as i32,
        };
        (ammo, item, ty)
    }

    /// `func_8083442C`: draw the string (`func_808351D4`, `PLAYER_STATE1_9`, `unk_834` 14) with its
    /// sound (`D_80854398`), a seed or arrow in hand if there's ammo (`En_Arrow`, Player's child:
    /// `PlayRequest::SpawnHeldArrow`). A magic arrow with the magic busy gives the error instead,
    /// false; one costs its magic now (`Magic_RequestChange`, `sMagicArrowCosts`), a plain arrow if
    /// there isn't enough.
    fn func_8083442c(&mut self, env: &Env) -> bool {
        let data = env.data;
        // PLAYER_IA_BOW_FIRE to PLAYER_IA_BOW_0E: 1 to 6 past the bow's.
        if (1..=6).contains(&(self.held_item_ap - data.items.ap("BOW"))) && env.io.borrow().save.magic_state != oot_game::magic::MAGIC_STATE_IDLE {
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
            return false;
        }
        self.set_upper_action_func(UpperAction::BowDrawn);
        self.state1 |= STATE1_9;
        self.unk_834 = 14;
        if self.unk_860 >= 0 {
            self.play_sfx(D_80854398[(self.unk_860.unsigned_abs() as usize).saturating_sub(1).min(2)]);
            let (ammo, _item, mut arrow_type) = self.func_80834380(data);
            if !self.holds_hookshot(data) && ammo > 0 {
                let magic_arrow_type = arrow_type - ARROW_FIRE;
                if self.unk_860 >= 0 {
                    if (0..=2).contains(&magic_arrow_type) && !self.magic_request_change(env, MAGIC_ARROW_COSTS[magic_arrow_type as usize], oot_game::magic::MAGIC_CONSUME_NOW) {
                        arrow_type = ARROW_NORMAL;
                    }
                    self.play_requests.push(PlayRequest::SpawnHeldArrow { pos: self.actor.world_pos, yaw: self.actor.shape_rot.y, params: arrow_type });
                }
            }
        }
        true
    }

    /// `func_808350A4`: the shot: the seed or arrow in hand let go (`unk_A73` 4, its parent
    /// cleared), one less (`Inventory_ChangeAmmo`), and the rumble. False with nothing in
    /// hand.
    fn func_808350a4(&mut self, env: &Env) -> bool {
        let Some(h) = self.held_actor else { return false };
        if !self.holds_hookshot(env.data) {
            let (_, item, _) = self.func_80834380(env.data);
            if let Some(n) = &mut self.hba_ammo_view {
                *n = n.wrapping_sub(1);
                self.play_requests.push(PlayRequest::HbaAmmo(*n));
            } else if self.shooting_gallery_status != 0 {
                self.set_shooting_gallery_status(self.shooting_gallery_status.wrapping_sub(1));
            } else {
                self.change_ammo(env, item, -1);
            }
            if self.shooting_gallery_status == 1 {
                // The gallery's last: its end in ten frames.
                self.set_shooting_gallery_status(-10);
            }
            self.request_rumble(150, 10, 150);
        } else {
            self.request_rumble(255, 20, 150);
        }
        self.unk_A73 = 4;
        self.play_requests.push(PlayRequest::ReleaseHeld(h));
        self.actor.child = None;
        self.held_actor = None;
        true
    }

    /// `play->shootingGalleryStatus` written.
    fn set_shooting_gallery_status(&mut self, status: i8) {
        self.shooting_gallery_status = status;
        self.play_requests.push(PlayRequest::ShootingGalleryStatus(status));
    }

    /// `func_808351D4`: raised and drawn: the upper body rolls to 1200; the raise from the side
    /// walk, then the wait loop (`unk_836` 1, then 2). Let go (the button up, or `unk_860`
    /// negative) once in the wait: the shot (`func_808353D8`; nothing in hand, the flick's sound).
    fn func_808351d4(&mut self, env: &Env) -> bool {
        let data = env.data;
        let sp2c = if !self.holds_hookshot(data) { 0 } else { 1 };
        scaled_step_to_s(&mut self.upper_limb_rot_z, 1200, 400);
        self.unk_6AE_rot_flags |= UNK6AE_ROT_UPPER_Z;
        if self.unk_836 == 0 && self.check_for_idle_anim(data) == 0 && self.skel.animation == data.anim("link_bow_side_walk") {
            let a = data.anim(D_808543CC[sp2c]);
            self.skel2.play_once(data, a);
            self.unk_836 = -1;
        } else if self.skel2.update(data) {
            let a = data.anim(D_808543D4[sp2c]);
            self.skel2.play_loop(data, a);
            self.unk_836 = 1;
        } else if self.unk_836 == 1 {
            self.unk_836 = 2;
        }
        if self.unk_834 > 10 {
            self.unk_834 -= 1;
        }
        self.func_80834eb8(env);
        if self.unk_836 > 0 && (self.unk_860 < 0 || (!self.s.held_item_button_is_held_down && !self.func_80834e7c())) {
            self.set_upper_action_func(UpperAction::BowShot);
            if self.unk_860 >= 0 {
                if sp2c == 0 {
                    if !self.func_808350a4(env) {
                        self.play_sfx(D_808543DC[(self.unk_860.unsigned_abs() as usize).saturating_sub(1).min(1)]);
                    }
                } else if self.grounded() {
                    self.func_808350a4(env);
                }
            }
            self.unk_834 = 10;
            self.zero_speed_xz();
        } else {
            self.state1 |= STATE1_9;
        }
        true
    }

    /// `func_808353D8`: after the shot: the button again draws the next (`func_8083442C`,
    /// `link_bow_bow_shoot_next`); else, after `unk_834`'s frames and out of Z-targeting and first
    /// person, lowered (`func_80835588`, `link_bow_bow_shoot_end`).
    fn func_808353d8(&mut self, env: &Env) -> bool {
        let data = env.data;
        self.skel2.update(data);
        if self.holds_hookshot(data) && !self.func_80834fbc() {
            return true;
        }
        if !self.func_80834758(env) && (self.s.use_held_item || (self.unk_860 < 0 && self.s.held_item_button_is_held_down) || self.func_80834e44()) {
            self.unk_860 = self.unk_860.abs();
            if self.func_8083442c(env) {
                if self.holds_hookshot(data) {
                    self.unk_836 = 1;
                } else {
                    let a = data.anim("link_bow_bow_shoot_next");
                    self.skel2.play_once(data, a);
                }
            }
        } else {
            if self.unk_834 != 0 {
                self.unk_834 -= 1;
            }
            if self.is_z_targeting() || self.unk_6AD != 0 || self.state1 & STATE1_20 != 0 {
                if self.unk_834 == 0 {
                    self.unk_834 += 1;
                }
                return true;
            }
            if self.holds_hookshot(data) {
                self.set_upper_action_func(UpperAction::Bow);
            } else {
                self.set_upper_action_func(UpperAction::BowLower);
                let a = data.anim("link_bow_bow_shoot_end");
                self.skel2.play_once(data, a);
            }
            self.unk_834 = 0;
        }
        true
    }

    /// `func_80835588`: lowering, back to `func_8083501C` when it ends (at once in the air).
    fn func_80835588(&mut self, env: &Env) -> bool {
        if !self.grounded() || self.skel2.update(env.data) {
            self.set_upper_action_func(UpperAction::Bow);
        }
        true
    }

    /// `func_8083B8F4`: C-Up's look (`unk_6AD` 1), not carrying or riding, where the main
    /// camera's setting has first person, on the ground or swimming shallow.
    fn func_8083b8f4(&mut self, env: &Env) -> bool {
        if self.state1 & (STATE1_11 | STATE1_23) == 0 && self.camera_check_valid_mode(env, oot_game::camera::CAM_MODE_FIRST_PERSON) != 0 && (self.grounded() || (self.func_808332B8() && self.actor.y_dist_to_water < self.age.unk_2C)) {
            self.unk_6AD = 1;
            return true;
        }
        false
    }

    /// `func_8083AD4C`: the main camera's first-person mode: aiming (`unk_6AD` 2) the bow's
    /// (`CAM_MODE_AIM_ADULT`), the slingshot's (`_AIM_CHILD`) or the boomerang's; else the look
    /// (`CAM_MODE_FIRST_PERSON`). Returns `Camera_RequestMode`'s result.
    fn func_8083ad4c(&mut self, env: &Env) -> i32 {
        use oot_game::camera::{CAM_MODE_AIM_ADULT, CAM_MODE_AIM_BOOMERANG, CAM_MODE_AIM_CHILD, CAM_MODE_FIRST_PERSON};
        let cam_mode = if self.unk_6AD == 2 {
            if self.func_8002dd6c() {
                if self.adult { CAM_MODE_AIM_ADULT } else { CAM_MODE_AIM_CHILD }
            } else {
                CAM_MODE_AIM_BOOMERANG
            }
        } else {
            CAM_MODE_FIRST_PERSON
        };
        self.camera_request_mode(env, cam_mode)
    }

    /// `Player_Action_8084B1D8`: first person. Swimming, Link floats (`func_8084B000`); else he
    /// stops. Aiming, the item's upper body runs. A cutscene, a lock-on, the camera refusing, or
    /// a button (aiming: A, B or R, Z-targeting, or the item lowered; the look: those or a C
    /// button) end it (`func_8083C148`, `NA_SE_SY_CAMERA_ZOOM_UP`); else after 13 frames (at once
    /// in the look) the stick turns the view (`func_8084ABD8`).
    fn action_8084b1d8(&mut self, env: &Env) {
        use eng_input::pad::{BTN_B, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, BTN_CUP, BTN_R};
        let data = env.data;
        if self.state1 & STATE1_27 != 0 {
            self.func_8084B000();
            self.linear_velocity = self.func_8084AEEC(self.linear_velocity, 0.0, self.actor.shape_rot.y);
        } else {
            self.decelerate_to_zero();
        }
        if self.unk_6AD == 2 && (self.func_8002dd6c() || self.func_808332e4()) {
            self.update_upper_body(env);
        }
        let press = self.input.press.button;
        if self.cs_mode != 0
            || self.unk_6AD == 0
            || self.unk_6AD >= 4
            || self.player_update_hostile_lock_on_env(env)
            || self.focus_actor.is_some()
            || self.func_8083ad4c(env) == oot_game::camera::CAM_MODE_NORMAL as i32
            || (self.unk_6AD == 2 && (press & (BTN_A | BTN_B | BTN_R) != 0 || self.friendly_lock_on_or_parallel() || (!self.func_8002dd78() && !self.func_808334b4())))
            || (self.unk_6AD == 1 && press & (BTN_A | BTN_B | BTN_R | BTN_CUP | BTN_CDOWN | BTN_CLEFT | BTN_CRIGHT) != 0)
        {
            self.func_8083C148(data);
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_CAMERA_ZOOM_UP));
        } else {
            // DECR(this->av2.actionVar2).
            if self.action_var2 != 0 {
                self.action_var2 -= 1;
            }
            if self.action_var2 == 0 || self.unk_6AD != 2 {
                if self.func_8008f128(data) {
                    self.unk_6AE_rot_flags |= UNK6AE_ROT_FOCUS_X | UNK6AE_ROT_FOCUS_Y | UNK6AE_ROT_UPPER_X;
                } else {
                    self.actor.shape_rot.y = self.func_8084abd8(false, 0);
                }
            }
        }
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_8084ABD8`: first person's turn. In the look the stick pitches the focus (to 240 per
    /// unit, eased) and turns it (16 per unit, at most 3000 a frame); aiming (or `arg2`) the
    /// focus moves by `1 - cos` of the stick (riding, pitched at most 3500, else 14000), turned
    /// at most 19114 off the body. Returns the body's yaw less `arg3` (`func_80836AB8`).
    fn func_8084abd8(&mut self, arg2: bool, arg3: i16) -> i16 {
        let (sx, sy) = (self.input.rel.stick_x as i32, self.input.rel.stick_y as i32);
        if !self.func_8002dd78() && !self.func_808334b4() && !arg2 {
            let temp2 = (sy as f32 * 240.0) as i32 as i16;
            smooth_step_to_s(&mut self.actor.focus_rot.x, temp2, 14, 4000, 30);
            let temp2 = ((sx as f32 * -16.0) as i32 as i16).clamp(-3000, 3000);
            self.actor.focus_rot.y = self.actor.focus_rot.y.wrapping_add(temp2);
        } else {
            let temp1: i32 = if self.state1 & STATE1_23 != 0 { 3500 } else { 14000 };
            let temp3 = ((if sy >= 0 { 1 } else { -1 }) * ((1.0 - cos_s((sy * 200) as i16)) * 1500.0) as i32) as i16;
            self.actor.focus_rot.x = self.actor.focus_rot.x.wrapping_add(temp3);
            self.actor.focus_rot.x = (self.actor.focus_rot.x as i32).clamp(-temp1, temp1) as i16;
            let temp1: i32 = 19114;
            let mut temp2 = self.actor.focus_rot.y.wrapping_sub(self.actor.shape_rot.y);
            let temp3 = ((if sx >= 0 { 1 } else { -1 }) * ((1.0 - cos_s((sx * 200) as i16)) * -1500.0) as i32) as i16;
            temp2 = temp2.wrapping_add(temp3);
            self.actor.focus_rot.y = ((temp2 as i32).clamp(-temp1, temp1) as i16).wrapping_add(self.actor.shape_rot.y);
        }
        self.unk_6AE_rot_flags |= UNK6AE_ROT_FOCUS_Y;
        let aiming = self.shooting_gallery_status != 0 || self.func_8002dd78() || self.func_808334b4();
        self.func_80836AB8_arg(aiming).wrapping_sub(arg3)
    }

    /// `func_8084B3CC`: in the shooting gallery's game (`shootingGalleryStatus` not 0), Link stands
    /// and aims (`Player_Action_8084FA54`, `PLAYER_STATE1_20`), the bow (a child's slingshot) in hand.
    fn func_8084b3cc(&mut self, env: &Env) -> bool {
        if self.shooting_gallery_status == 0 {
            return false;
        }
        let data = env.data;
        self.func_80832564(data);
        self.setup_action(data, Action::ShootingGallery, 0);
        if !self.func_8002dd6c() || self.holds_hookshot(data) {
            self.use_item(data, oot_game::item::ITEM_BOW);
        }
        self.state1 |= STATE1_20;
        // Player_GetIdleAnim.
        let a = self.anim(data, group::WAIT);
        self.skel.play_once(data, a);
        self.zero_speed_xz();
        self.func_8083B010();
        true
    }

    /// `Player_Action_8084FA54`: aiming in the shooting gallery, the upper body turned by the stick;
    /// the last shot gone, ten frames to standing again.
    fn action_8084fa54(&mut self, env: &Env) {
        let data = env.data;
        self.unk_6AD = 2;
        self.func_8083ad4c(env);
        self.skel.update(data);
        self.update_upper_body(env);
        self.upper_limb_rot_y = self.func_8084abd8(true, 0).wrapping_sub(self.actor.shape_rot.y);
        self.unk_6AE_rot_flags |= UNK6AE_ROT_UPPER_Y;
        if self.shooting_gallery_status < 0 {
            self.set_shooting_gallery_status(self.shooting_gallery_status + 1);
            if self.shooting_gallery_status == 0 {
                self.func_8083C148(data);
            }
        }
    }

    /// `func_8083C61C`: a Deku nut thrown (`Player_Action_8084E604`, `link_normal_light_bom`), not
    /// in an indoors room, on the ground, with nuts left.
    fn func_8083c61c(&mut self, data: &GameData) -> bool {
        if self.room_type_view != ROOM_TYPE_INDOORS && self.grounded() && self.ammo(oot_game::item::ITEM_DEKU_NUT) != 0 {
            self.setup_action(data, Action::ThrowNut, 0);
            let a = data.anim("link_normal_light_bom");
            self.skel.play_once(data, a);
            self.unk_6AD = 0;
            return true;
        }
        false
    }

    /// `Player_Action_8084E604`: the nut's throw: on frame 3 one nut less and `En_Arrow`
    /// (`ARROW_NUT`) from the right hand, pitched 4000 along Link's facing, with
    /// `NA_SE_VO_LI_SWORD_N`; at the end, `link_normal_light_bom_end` back to standing
    /// (`func_8083A098`). Link slows to a stop.
    fn action_8084e604(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            let a = data.anim("link_normal_light_bom_end");
            self.func_8083A098(data, a);
        } else if self.skel.on_frame(3.0) {
            self.change_ammo(env, oot_game::item::ITEM_DEKU_NUT, -1);
            let pos = self.body_parts_pos[BODYPART_R_HAND];
            self.play_requests.push(PlayRequest::SpawnArrow { pos, rot: [4000, self.actor.shape_rot.y, 0], params: ARROW_NUT });
            self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
        }
        self.decelerate_to_zero();
    }

    /// `Player_ActionToMeleeWeapon`.
    fn melee_weapon(ap: i32) -> i32 {
        let m = ap - 2;
        if m > 0 && m < 6 { m } else { 0 }
    }

    /// `Player_ActionToModelGroup`: the item's model group (`sActionModelGroups`), the child's
    /// sword alone when he wears the Hylian Shield.
    fn action_to_model_group(&self, data: &GameData, item_action: i32) -> usize {
        let it = &data.items;
        let model_group = it.action_model_group[item_action.max(0) as usize];
        if model_group == it.model_group("SWORD_AND_SHIELD") && self.is_child_with_hylian_shield() { it.model_group("CHILD_HYLIAN_SHIELD") } else { model_group }
    }

    /// `Player_ActionToMagicSpell`: 0 to 5 for the spells (`PLAYER_IA_MAGIC_SPELL_15` on), else -1.
    fn action_to_magic_spell(data: &GameData, item_action: i32) -> i32 {
        let magic_spell = item_action - data.items.ap("MAGIC_SPELL_15");
        if (0..6).contains(&magic_spell) { magic_spell } else { -1 }
    }

    /// `Player_ActionToExplosive`: 0 a bomb, 1 a bombchu, else -1.
    fn action_to_explosive(data: &GameData, item_action: i32) -> i32 {
        let explosive = item_action - data.items.ap("BOMB");
        if (0..2).contains(&explosive) { explosive } else { -1 }
    }

    /// `Player_HoldsHookshot`.
    fn holds_hookshot(&self, data: &GameData) -> bool {
        self.held_item_ap == data.items.ap("HOOKSHOT") || self.held_item_ap == data.items.ap("LONGSHOT")
    }

    /// `func_8008F128`: the hookshot in hand with no hook (`heldActor`) on it.
    fn func_8008f128(&self, data: &GameData) -> bool {
        self.holds_hookshot(data) && self.held_actor.is_none()
    }

    /// `Player_HoldsHookshot` without the data at hand (`PLAYER_IA_HOOKSHOT` or `_LONGSHOT`).
    pub(crate) fn holds_hookshot_ap(&self) -> bool {
        self.held_item_ap == PLAYER_IA_HOOKSHOT || self.held_item_ap == PLAYER_IA_LONGSHOT
    }

    /// `PLAYER_IA_HOOKSHOT`.
    pub(crate) fn ia_hookshot(&self) -> i32 {
        PLAYER_IA_HOOKSHOT
    }

    /// `Player_DestroyHookshot`: with the hookshot in hand, its hook killed and let go.
    fn destroy_hookshot(&mut self, data: &GameData) {
        if self.holds_hookshot(data)
            && let Some(h) = self.held_actor
        {
            self.play_requests.push(PlayRequest::KillHeld(h));
            self.actor.child = None;
            self.held_actor = None;
        }
    }

    /// `func_8008F2BC`: 0 to 2 for the swords (the cutscene's sword is 0), else -1.
    fn func_8008f2bc(data: &GameData, item_action: i32) -> i32 {
        let it = &data.items;
        if item_action == it.ap("SWORD_CS") {
            return 0;
        }
        let sword = item_action - it.ap("SWORD_MASTER");
        if (0..3).contains(&sword) { sword } else { -1 }
    }

    /// `Player_DetachHeldActor`: what Player holds (the seed or arrow in hand, what he carries) is
    /// let go, unless it's the hookshot's hook: no child, no `heldActor`, its
    /// `parent` cleared (`PlayRequest::ReleaseHeld`), `PLAYER_STATE1_CARRYING_ACTOR` off. And an
    /// explosive in hand goes: no item action, `heldItemId` `ITEM_NONE_FE` (the NTSC 1.1 and
    /// later order, as the debug ROM has it).
    fn detach_held_actor(&mut self, data: &GameData) {
        if let Some(h) = self.held_actor
            && !self.holds_hookshot(data)
        {
            self.actor.child = None;
            self.held_actor = None;
            self.interact_range_actor = None;
            self.play_requests.push(PlayRequest::ReleaseHeld(h));
            self.state1 &= !STATE1_11;
        }
        if Self::action_to_explosive(data, self.held_item_ap) >= 0 {
            self.next_model_group = self.action_to_model_group(data, 0);
            self.init_item_action(data, 0);
            self.held_item_id = oot_game::item::ITEM_NONE_FE;
        }
    }

    /// `AMMO(item)` as Player sees it this frame: the save's, refreshed at the start of its update
    /// and after its own `Inventory_ChangeAmmo` (`Player_SetupAction` reaches `Player_UseItem`
    /// through `Player_FinishItemChange` without the save at hand).
    fn ammo(&self, item: u8) -> i8 {
        self.ammo_view.get(oot_game::item::slot(item)).copied().unwrap_or(0)
    }

    /// `Inventory_ChangeAmmo(item, change)`, with Player's view of the ammo brought up to date.
    fn change_ammo(&mut self, env: &Env, item: u8, change: i16) {
        let mut io = env.io.borrow_mut();
        oot_game::item::inventory_change_ammo(&mut io.save, item, change);
        self.ammo_view = io.save.inventory.ammo;
    }

    /// `Player_UseItem`: use `item` (`ITEM_NONE`: put away what's in hand), from a button or the
    /// change animation's swap. Only with the item in hand in use (or the shield up and a melee
    /// weapon or nothing asked for, or no item action at all), and not swimming (but nothing, or
    /// the hookshot on the ground):
    /// - no stick, bean or explosive left (or three explosives out): `NA_SE_SY_ERROR`;
    /// - nuts thrown (`func_8083C61C`); the lens turned on or off (`PlayState::player_use_lens`); masks,
    ///   the ocarina and the bottles their own ways; a spell (its cost in `sMagicSpellCosts`, the
    ///   magic idle; Farore's Wind with a point set always) becomes the item in use
    ///   (`func_8083AF44` casts it), or gives the error;
    /// - another item: the change animation (`PLAYER_STATE1_START_CHANGING_HELD_ITEM`), or the
    ///   item at once when the two hold alike;
    /// - the item in hand: used (`sUseHeldItem`).
    fn use_item(&mut self, data: &GameData, item: u8) {
        use oot_game::item::{ITEM_BOMB, ITEM_BOMBCHU, ITEM_DEKU_NUT, ITEM_DEKU_STICK, ITEM_MAGIC_BEAN};
        let it = &data.items;
        let item_action = it.item_to_action_param(item);
        let none = it.ap("NONE");
        if !((self.held_item_ap == self.item_ap && (self.state1 & STATE1_22 == 0 || Self::melee_weapon(item_action) != 0 || item_action == none))
            || (self.item_ap < 0 && (Self::melee_weapon(item_action) != 0 || item_action == none)))
        {
            return;
        }
        if !(item_action == none || self.state1 & STATE1_27 == 0 || (self.grounded() && (item_action == it.ap("HOOKSHOT") || item_action == it.ap("LONGSHOT")))) {
            return;
        }
        let explosive = Self::action_to_explosive(data, item_action);
        const EXPLOSIVE_ITEMS: [u8; 2] = [ITEM_BOMB, ITEM_BOMBCHU];
        if self.bombchu_bowling_status == 0
            && ((item_action == it.ap("DEKU_STICK") && self.ammo(ITEM_DEKU_STICK) == 0)
                || (item_action == it.ap("MAGIC_BEAN") && self.ammo(ITEM_MAGIC_BEAN) == 0)
                || (explosive >= 0 && (self.ammo(EXPLOSIVE_ITEMS[explosive as usize]) == 0 || self.explosive_count >= 3)))
        {
            // Out of ammo, or three explosives out already (outside the bowling alley's game).
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
        } else if item_action == it.ap("LENS_OF_TRUTH") {
            self.play_requests.push(PlayRequest::UseLens);
        } else if item_action == it.ap("DEKU_NUT") {
            if self.ammo(ITEM_DEKU_NUT) != 0 {
                self.func_8083c61c(data);
            } else {
                self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
            }
        } else if Self::action_to_magic_spell(data, item_action) >= 0 {
            let spell = Self::action_to_magic_spell(data, item_action);
            let m = self.magic_view;
            if (item_action == it.ap("FARORES_WIND") && m.respawn_top_data > 0)
                || (m.capacity != 0 && m.state == oot_game::magic::MAGIC_STATE_IDLE && m.magic as i16 >= MAGIC_SPELL_COSTS[spell as usize])
            {
                self.item_ap = item_action;
                self.unk_6AD = 4;
            } else {
                self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
            }
        } else if item_action >= it.ap("MASK_KEATON") {
            self.current_mask = if self.current_mask != PLAYER_MASK_NONE { PLAYER_MASK_NONE } else { (item_action - it.ap("MASK_KEATON") + 1) as u8 };
            self.func_808328EC(NA_SE_PL_CHANGE_ARMS);
        } else if (item_action >= it.ap("OCARINA_FAIRY") && item_action <= it.ap("OCARINA_OF_TIME")) || item_action >= it.ap("BOTTLE_FISH") {
            // The cutscene items: Player_ActionHandler_13 with unk_6AD 4.
            if !self.check_hostile_lock_on() || (item_action >= it.ap("BOTTLE_POTION_RED") && item_action <= it.ap("BOTTLE_FAIRY")) {
                self.play_requests.push(PlayRequest::TitleCardClear);
                self.unk_6AD = 4;
                self.item_ap = item_action;
            }
        } else if item_action != self.held_item_ap || explosive >= 0 {
            // A new item in hand (an explosive with none held: Player holds no actor here).
            self.next_model_group = self.action_to_model_group(data, item_action);
            let next_anim_type = it.model_group_anim_type[self.next_model_group];
            if self.held_item_ap >= 0 && Self::action_to_magic_spell(data, item_action) < 0 && item != self.held_item_id && it.change_matrix[it.model_group_anim_type[self.model_group]][next_anim_type] != 0 {
                self.held_item_id = item;
                self.state1 |= STATE1_8;
            } else {
                // Init new held item for use.
                self.destroy_hookshot(data);
                self.detach_held_actor(data);
                self.init_item_action_with_anim(data, item_action);
            }
        } else {
            self.s.use_held_item = true;
            self.s.held_item_button_is_held_down = true;
        }
    }

    /// `Player_InitItemActionWithAnim`: swap the item now, keeping the animation group.
    fn init_item_action_with_anim(&mut self, data: &GameData, ap: i32) {
        let cur = self.skel.animation;
        let groups = data.anim_group_names.len();
        let found = (0..groups).find(|&g| data.player_anim(g, self.model_anim_type) == cur);
        self.state1 &= !(STATE1_3 | STATE1_24);
        self.init_item_action(data, ap);
        if let Some(g) = found {
            self.skel.animation = data.player_anim(g, self.model_anim_type);
        }
    }

    /// `Player_InitItemAction`: the item is in hand: `unk_85C`, `unk_858` and `unk_860` zeroed,
    /// the item's init (`sItemActionInitFuncs`), the model group.
    fn init_item_action(&mut self, data: &GameData, ap: i32) {
        self.unk_85c = 0.0;
        self.unk_858 = 0.0;
        self.unk_860 = 0;
        self.held_item_ap = ap;
        self.item_ap = ap;
        self.model_group = self.next_model_group;
        self.state1 &= !(STATE1_3 | STATE1_24);
        let it = &data.items;
        if ap == it.ap("DEKU_STICK") {
            // Player_InitDekuStickIA: the stick whole.
            self.unk_85c = 1.0;
        } else if ap >= it.ap("BOW") && ap <= it.ap("SLINGSHOT") {
            // Player_InitBowOrSlingshotIA.
            self.state1 |= STATE1_3;
            self.unk_860 = if ap != it.ap("SLINGSHOT") { -1 } else { -2 };
        } else if ap == it.ap("HOOKSHOT") || ap == it.ap("LONGSHOT") {
            // Player_InitHookshotIA: the hook (Arms_Hook), Player's child, held.
            self.state1 |= STATE1_3;
            self.unk_860 = -3;
            self.play_requests.push(PlayRequest::SpawnHeldHook { pos: self.actor.world_pos, yaw: self.actor.shape_rot.y });
        } else if ap == it.ap("BOMB") || ap == it.ap("BOMBCHU") {
            self.init_explosive_ia(data);
        } else if ap == it.ap("BOOMERANG") {
            // Player_InitBoomerangIA.
            self.state1 |= STATE1_24;
        }
        // Player_InitDefaultIA and Player_InitHammerIA: nothing.
        self.player_set_model_group(data, self.model_group);
    }

    /// `Player_InitExplosiveIA`: carrying something, the item goes back (`Player_PutAwayHeldItem`);
    /// else the explosive in hand (`sExplosiveInfos[Player_GetExplosiveHeld]`: `En_Bom` for a bomb,
    /// `En_Bom_Chu` for a Bombchu) spawned as Player's child at his feet facing his way
    /// (`PlayRequest::SpawnHeldExplosive`, which spends its ammo, or one of the bowling alley's
    /// `play->bombchuBowlingStatus`), held (`interactRangeActor`, `heldActor`), nothing to
    /// get, its yaw from Link's 0 (`unk_3BC.y`: it's spawned at his), carrying.
    fn init_explosive_ia(&mut self, data: &GameData) {
        use oot_game::item::{ITEM_BOMB, ITEM_BOMBCHU};
        if self.state1 & STATE1_11 != 0 {
            self.put_away_held_item(data);
            return;
        }
        // sExplosiveInfos.
        const EXPLOSIVE_INFOS: [(u8, i16); 2] = [(ITEM_BOMB, ACTOR_EN_BOM), (ITEM_BOMBCHU, ACTOR_EN_BOM_CHU)];
        let (item, id) = EXPLOSIVE_INFOS[Self::action_to_explosive(data, self.held_item_ap) as usize];
        let Some(expected) = self.next_spawn_handle else { return };
        self.play_requests.push(PlayRequest::SpawnHeldExplosive { id, item, pos: self.actor.world_pos, yaw: self.actor.shape_rot.y, expected });
        self.interact_range_actor = Some(expected);
        self.held_actor = Some(expected);
        self.get_item_id = oot_game::item::GI_NONE;
        self.unk_3bc[1] = 0;
        self.state1 |= STATE1_11;
    }

    /// `Player_SetModelGroup`: the model group decides the animation type.
    pub(crate) fn player_set_model_group(&mut self, data: &GameData, mg: usize) {
        self.model_group = mg;
        self.models_group = None;
        self.right_hand_ff = false;
        self.left_hand_dlists = None;
        let it = &data.items;
        let mut t = if mg == it.model_group("CHILD_HYLIAN_SHIELD") { 0 } else { it.model_group_anim_type[mg] };
        if t < 3 && self.current_shield == 0 {
            t = 0;
        }
        self.model_anim_type = t;
        // Player_SetModels: the group's hands and sheath, then Player_SetModelsForHoldingShield.
        self.holding_shield = false;
        self.set_models_for_holding_shield(data);
    }

    /// `Player_StartChangingHeldItem`: start the change animation on `skelAnime2` (the bottle's and
    /// the boomerang's own, `PLAYER_ITEM_CHG_13`, in either direction), twice as fast when an
    /// item comes out.
    fn start_changing_held_item(&mut self, data: &GameData) {
        let it = &data.items;
        let held_item_action = it.item_to_action_param(self.held_item_id);
        self.set_upper_action_func(UpperAction::Change);
        let next_type = it.model_group_anim_type[self.next_model_group];
        let mut item_change_type = it.change_matrix[it.model_group_anim_type[self.model_group]][next_type];
        let (bottle, boomerang) = (it.ap("BOTTLE"), it.ap("BOOMERANG"));
        if held_item_action == bottle || held_item_action == boomerang || (held_item_action == it.ap("NONE") && (self.held_item_ap == bottle || self.held_item_ap == boomerang)) {
            item_change_type = if held_item_action == it.ap("NONE") { -PLAYER_ITEM_CHG_13 } else { PLAYER_ITEM_CHG_13 };
        }
        self.item_change_type = item_change_type.unsigned_abs() as usize;
        let mut anim = it.change_anims[self.item_change_type].0;
        if anim == data.anim("link_normal_fighter2free") && self.current_shield == 0 {
            anim = data.anim("link_normal_free2fighter_free");
        }
        let last = data.anims[anim].last_frame();
        let (mut speed, start, end) = if item_change_type >= 0 { (1.2, 0.0, last) } else { (-1.2, last, 0.0) };
        if held_item_action != it.ap("NONE") {
            speed *= 2.0;
        }
        self.skel2.change(data, anim, speed, start, end, ANIMMODE_ONCE, 0.0);
        self.state1 &= !STATE1_8;
    }

    /// `Player_UpperAction_ChangeHeldItem`: the change playing. On its swap frame the item goes
    /// into the hand; once it's in hand, a press (any for an item not held like a sword,
    /// `PLAYER_ANIMTYPE_3`) ends the change.
    fn upper_action_change_held_item(&mut self, env: &Env) -> bool {
        let data = env.data;
        let done = self.skel2.update(data);
        let in_hand = data.items.item_to_action_param(self.held_item_id) == self.held_item_ap && {
            self.s.use_held_item = self.s.use_held_item || (self.model_anim_type != 3 && self.shooting_gallery_status == 0);
            self.s.use_held_item
        };
        if done || in_hand {
            let f = self.upper_for(data, self.held_item_ap);
            self.set_upper_action_func(f);
            self.unk_834 = 0;
            self.idle_type = 0;
            self.s.held_item_button_is_held_down = self.s.use_held_item;
            return self.run_upper(env);
        }
        if self.check_for_idle_anim(data) != 0 {
            self.wait_to_finish_item_change(env);
            let a = self.anim(data, group::WAIT);
            self.skel.play_once(data, a);
            self.idle_type = 0;
        } else {
            self.wait_to_finish_item_change(env);
        }
        true
    }

    /// `Player_WaitToFinishItemChange`: swap the item on the change animation's swap frame
    /// (`sItemChangeInfo`'s, a frame earlier played backwards).
    fn wait_to_finish_item_change(&mut self, env: &Env) {
        let mut t = env.data.items.change_anims[self.item_change_type].1;
        if self.skel2.play_speed < 0.0 {
            t -= 1.0;
        }
        if self.skel2.on_frame(t) {
            self.finish_item_change(env.data);
        }
        self.player_update_hostile_lock_on_env(env);
    }

    /// `Player_FinishItemChange`: the item in hand goes (a sword back in its sheath, anything else
    /// with `NA_SE_PL_CHANGE_ARMS`), `Player_UseItem(heldItemId)`, and the new one comes out the
    /// same way.
    fn finish_item_change(&mut self, data: &GameData) {
        let none = data.items.ap("NONE");
        if self.held_item_ap != none {
            self.func_808328EC(if Self::func_8008f2bc(data, self.held_item_ap) >= 0 { NA_SE_IT_SWORD_PUTAWAY } else { NA_SE_PL_CHANGE_ARMS });
        }
        let item = self.held_item_id;
        self.use_item(data, item);
        if Self::func_8008f2bc(data, self.held_item_ap) >= 0 {
            self.func_808328EC(NA_SE_IT_SWORD_PICKOUT);
        } else if self.held_item_ap != none {
            self.func_808328EC(NA_SE_PL_CHANGE_ARMS);
        }
    }

    /// `Player_ActionHandler_7` (interrupt 7): B swings a bottle in hand (`func_8083C6B8`), or
    /// with a melee weapon in hand attacks.
    fn action_handler_7(&mut self, env: &Env) -> bool {
        if self.func_8083C6B8(env) {
            return true;
        }
        if self.func_8083BB20() {
            let sp24 = self.func_80837818(env);
            self.func_80837948(env.data, sp24);
            if sp24 >= env.data.items.mwa("SPIN_ATTACK_1H") {
                self.state2 |= STATE2_17;
                // The quick spin's effect (En_M_Thunder, no magic asked).
                self.func_80837530(0);
            }
            return true;
        }
        false
    }

    /// `func_8083BB20`.
    fn func_8083BB20(&self) -> bool {
        self.state1 & STATE1_22 == 0 && Self::melee_weapon(self.held_item_ap) != 0 && (self.s.use_held_item || (!self.is_link() && self.input.press.held(eng_input::pad::BTN_B)))
    }

    /// `Player_CanSpinAttack`: the stick spun a quarter-turn each of the last 3 frames (a quick spin);
    /// never with a Deku Stick or the broken knife.
    fn can_spin_attack(&self, data: &GameData, sword_health: u16) -> bool {
        if self.held_item_ap == data.items.ap("DEKU_STICK") || self.holds_broken_knife(data, sword_health) {
            return false;
        }
        let mut sp = [0i32; 4];
        for (i, v) in self.control_stick_spin_angles.iter().enumerate() {
            if *v < 0 {
                return false;
            }
            sp[i] = (*v as i32 * 2) as i8 as i32;
        }
        let t1 = (sp[0] - sp[1]) as i8 as i32;
        if t1.abs() < 10 {
            return false;
        }
        for i in 1..3 {
            let t2 = (sp[i] - sp[i + 1]) as i8 as i32;
            if t2.abs() < 10 || t2 * t1 < 0 {
                return false;
            }
        }
        true
    }

    /// `Player_HoldsBrokenKnife`: the Biggoron's Sword with no health left.
    fn holds_broken_knife(&self, data: &GameData, sword_health: u16) -> bool {
        self.held_item_ap == data.items.ap("SWORD_BIGGORON") && sword_health == 0
    }

    /// `func_80837818`: which attack: the hammer's by the stick's direction (`D_80854484`); else a
    /// spin, or by the stick's direction (`D_80854480`: a stab only locked on), a Deku Stick
    /// always the forward slash; a two-handed weapon (the Biggoron's Sword, the stick, the
    /// hammer) its two-handed version, the next.
    fn func_80837818(&mut self, env: &Env) -> usize {
        let it = &env.data.items;
        let mut sp1c = self.stick_dir();
        let mut sp18;
        if self.held_item_ap == it.ap("HAMMER") {
            if sp1c <= -1 {
                sp1c = 0;
            }
            // D_80854484.
            sp18 = [it.mwa("HAMMER_FORWARD"), it.mwa("HAMMER_SIDE"), it.mwa("HAMMER_FORWARD"), it.mwa("HAMMER_SIDE")][sp1c as usize];
            self.unk_845 = 0;
        } else {
            let sword_health = env.io.borrow().save.sword_health;
            if self.can_spin_attack(env.data, sword_health) {
                sp18 = it.mwa("SPIN_ATTACK_1H");
            } else {
                if sp1c <= -1 {
                    sp18 = if self.is_z_targeting() { it.mwa("FORWARD_SLASH_1H") } else { it.mwa("RIGHT_SLASH_1H") };
                } else {
                    sp18 = it.attack_by_dir[sp1c as usize];
                    if sp18 == it.mwa("STAB_1H") {
                        self.state2 |= STATE2_30;
                        if !self.is_z_targeting() {
                            sp18 = it.mwa("FORWARD_SLASH_1H");
                        }
                    }
                }
                if self.held_item_ap == it.ap("DEKU_STICK") {
                    sp18 = it.mwa("FORWARD_SLASH_1H");
                }
            }
            if self.holds_two_handed_weapon(env.data) {
                sp18 += 1;
            }
        }
        sp18
    }

    /// `func_80837948`: start attack `arg2`; the third of the same attack in a row is its combo.
    fn func_80837948(&mut self, data: &GameData, mut arg2: usize) {
        let it = &data.items;
        let (flip0, jump1) = (it.mwa("FLIPSLASH_START"), it.mwa("JUMPSLASH_FINISH"));
        self.setup_action(data, Action::Attack, 0);
        self.unk_844 = 8;
        if !(arg2 >= it.mwa("FLIPSLASH_FINISH") && arg2 <= jump1) {
            self.func_80832318();
        }
        if arg2 != self.melee_weapon_animation || self.unk_845 >= 3 {
            self.unk_845 = 0;
        }
        self.unk_845 += 1;
        if self.unk_845 >= 3 {
            arg2 += 2;
        }
        self.melee_weapon_animation = arg2;
        let a = it.attacks[arg2].anim;
        self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
        if arg2 != flip0 && arg2 != it.mwa("JUMPSLASH_START") {
            self.start_anim_movement(0x209);
        }
        self.current_yaw = self.actor.shape_rot.y;
        // Player_HoldsBrokenKnife: the Biggoron's Sword isn't held.
        let row = (Self::melee_weapon(self.held_item_ap) - 1).clamp(0, 4) as usize;
        let jump = arg2 >= flip0 && arg2 <= jump1;
        let dmg_flags = D_80854488[row][usize::from(jump)];
        self.func_80837918(0, dmg_flags);
        self.func_80837918(1, dmg_flags);
    }

    /// `func_80837918`: the sword quad's damage type for this attack.
    fn func_80837918(&mut self, quad: usize, dmg_flags: u32) {
        let q = &mut self.melee_weapon_quads[quad];
        q.info.at_dmg_info.dmg_flags = dmg_flags;
        q.info.at_elem_flags = if dmg_flags == cc::DMG_DEKU_STICK { cc::ATELEM_ON | cc::ATELEM_NEAREST | cc::ATELEM_SFX_WOOD } else { cc::ATELEM_ON | cc::ATELEM_NEAREST };
    }

    /// `func_80832318`: weapon inactive.
    fn func_80832318(&mut self) {
        self.state2 &= !STATE2_17;
        self.melee_weapon_state = 0;
        for w in &mut self.melee_weapon_info {
            w.active = false;
        }
    }

    /// `Player_StartAnimMovement`: animation-driven movement with `flags` (`ANIM_FLAG_*`, 0x200 scales
    /// the start translation by `ageProperties->unk_08`).
    fn start_anim_movement(&mut self, flags: u16) {
        if flags & 0x200 != 0 {
            // Player_ResetAnimMovementScaledByAge.
            self.reset_anim_movement();
            let k = self.age.translation_scale;
            self.skel.prev_transl = self.skel.prev_transl.map(|v| (v as f32 * k) as i16);
        } else if flags & 0x100 != 0 || self.skel.move_flags != 0 {
            self.reset_anim_movement();
        } else {
            self.skel.prev_transl = self.skel.joint[0];
            self.skel.prev_rot = self.actor.shape_rot.y;
        }
        self.skel.move_flags = flags;
        self.zero_speed_xz();
        self.skel.disable_queue();
    }

    /// `func_8084285C`: the weapon is active from `arg1` to `arg3` (`func_80833A20`).
    fn func_8084285C(&mut self, env: &Env, arg1: f32, arg2: f32, arg3: f32) -> bool {
        let f = self.skel.cur_frame;
        if arg1 <= f && f <= arg3 {
            self.func_80833A20(env, if arg2 <= f { 1 } else { -1 });
            return true;
        }
        self.func_80832318();
        false
    }

    /// `func_80833A20`: the weapon's state; as a swing starts, its sound (the swing, the hard
    /// swing from the fourth chained, the hammer, none for a spin) and Link's voice (not for
    /// the flip and jump slashes).
    fn func_80833A20(&mut self, env: &Env, new_melee_weapon_state: i8) {
        if self.melee_weapon_state == 0 {
            let items = &env.data.items;
            let ap = self.held_item_ap;
            let sword_health = env.io.borrow().save.sword_health;
            let mut item_sfx = if ap == items.ap("SWORD_BIGGORON") && sword_health > 0 { NA_SE_IT_HAMMER_SWING } else { NA_SE_IT_SWORD_SWING };
            let mut voice_sfx = NA_SE_VO_LI_SWORD_N;
            // PLAYER_MWA_SPIN_ATTACK_1H (24), PLAYER_MWA_FLIPSLASH_START (16) to
            // PLAYER_MWA_JUMPSLASH_FINISH (19) (player.h).
            if ap == items.ap("HAMMER") {
                item_sfx = NA_SE_IT_HAMMER_SWING;
            } else if self.melee_weapon_animation >= 24 {
                item_sfx = 0;
                voice_sfx = NA_SE_VO_LI_SWORD_L;
            } else if self.unk_845 >= 3 {
                item_sfx = NA_SE_IT_SWORD_SWING_HARD;
                voice_sfx = NA_SE_VO_LI_SWORD_L;
            }
            if item_sfx != 0 {
                self.func_808328EC(item_sfx);
            }
            if !(16..=19).contains(&self.melee_weapon_animation) {
                self.play_voice_sfx(voice_sfx);
            }
        }
        self.melee_weapon_state = new_melee_weapon_state;
    }

    /// `func_8083C50C`: B released during the attack.
    fn func_8083C50C(&mut self) {
        if self.unk_844 > 0 && !self.input.cur.held(eng_input::pad::BTN_B) {
            self.unk_844 = -self.unk_844;
        }
    }

    // ================================================================================
    // The charged spin attack (GAME-09 m6, spin attack): Player_ActionHandler_8, func_808377DC,
    // func_80837704, func_80837530, func_80844BE4 to func_80844E3C, func_80840058,
    // Player_Action_80844E68, _80845000, _80845308 and their animations (D_80854350 to
    // D_80854384).

    /// `D_80854350`: the charge's start after any other attack, one-handed and two-handed.
    const D_80854350: [&'static str; 2] = ["link_fighter_power_kiru_start", "link_fighter_Lpower_kiru_start"];
    /// `D_80854358`: after a right slash or its combo (`PLAYER_MWA_RIGHT_SLASH_1H` to
    /// `PLAYER_MWA_RIGHT_COMBO_2H`).
    const D_80854358: [&'static str; 2] = ["link_fighter_power_kiru_startL", "link_fighter_Lpower_kiru_start"];
    /// `D_80854360`: charging, standing.
    const D_80854360: [&'static str; 2] = ["link_fighter_power_kiru_wait", "link_fighter_Lpower_kiru_wait"];
    /// `D_80854368`: the charge let go of too early.
    const D_80854368: [&'static str; 2] = ["link_fighter_power_kiru_wait_end", "link_fighter_Lpower_kiru_wait_end"];
    /// `D_80854370`: walking while charging.
    const D_80854370: [&'static str; 2] = ["link_fighter_power_kiru_walk", "link_fighter_Lpower_kiru_walk"];
    /// `D_80854378`: walking sideways while charging.
    const D_80854378: [&'static str; 2] = ["link_fighter_power_kiru_side_walk", "link_fighter_Lpower_kiru_side_walk"];

    /// `Player_ActionHandler_8` (interrupt 8): B still held as a slash's `unk_844` counts down
    /// to 1 (not shielding, a melee weapon but the Deku Stick in hand, the Biggoron's Sword
    /// unbroken) starts the charge; B let go negates the countdown (`func_8083C50C`).
    fn action_handler_8(&mut self, env: &Env) -> bool {
        let it = &env.data.items;
        if self.input.cur.held(eng_input::pad::BTN_B) {
            // Player_GetMeleeWeaponHeld2 (Player_GetMeleeWeaponHeld from NTSC 1.1 on).
            if self.state1 & STATE1_22 == 0 && Self::melee_weapon(self.held_item_ap) != 0 && self.unk_844 == 1 && self.held_item_ap != it.ap("DEKU_STICK") {
                let sword_health = env.io.borrow().save.sword_health;
                if self.held_item_ap != it.ap("SWORD_BIGGORON") || sword_health > 0 {
                    self.func_808377DC(env.data);
                    return true;
                }
            }
        } else {
            self.func_8083C50C();
        }
        false
    }

    /// `func_808377DC`: the charge (`Player_Action_80844E68`) from its start.
    fn func_808377DC(&mut self, data: &GameData) {
        self.setup_action(data, Action::ChargeSpin, 1);
        self.func_80837704(data);
    }

    /// `func_80837704`: the charge's start animation (`D_80854358` after a right slash, else
    /// `D_80854350`) from frame 8 to its end, blended in over 9 frames, the weapon inactive, and
    /// the effect spawned with the charge's magic (2: `func_80837530(play, this, 0x200)`).
    fn func_80837704(&mut self, data: &GameData) {
        let it = &data.items;
        let two = self.holds_two_handed_weapon(data) as usize;
        let name = if (it.mwa("RIGHT_SLASH_1H")..=it.mwa("RIGHT_COMBO_2H")).contains(&self.melee_weapon_animation) { Self::D_80854358[two] } else { Self::D_80854350[two] };
        let anim = data.anim(name);
        self.func_80832318();
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, 1.0, 8.0, last, ANIMMODE_ONCE, -9.0);
        self.func_80837530(0x200);
    }

    /// `func_80837530`: the spin's charge (`unk_858`) from 0 for a charged spin (`arg2` the
    /// magic it asks for, in the params' high byte) or 0.5 for the quick one,
    /// `PLAYER_STATE1_CHARGING_SPIN_ATTACK`, and for Link himself (not Dark Link) the effect,
    /// `En_M_Thunder` at his waist with `Player_GetMeleeWeaponHeld(this) | arg2`
    /// (`PlayRequest::SpawnMThunder`, after his update: it updates this frame among the item
    /// actions, after him, as in the C).
    fn func_80837530(&mut self, arg2: i16) {
        self.unk_858 = if arg2 != 0 { 0.0 } else { 0.5 };
        self.state1 |= STATE1_12;
        if self.actor.category == ACTORCAT_PLAYER {
            let params = Self::melee_weapon(self.held_item_ap) as i16 | arg2;
            self.play_requests.push(PlayRequest::SpawnMThunder { waist: self.body_parts_pos[PLAYER_BODYPART_WAIST], params, shape_yaw: self.actor.shape_rot.y, state2: self.state2 });
        }
    }

    /// `func_80844BE4`: the charge's end. A cutscene's action takes over (`PLAYER_STATE2_17`
    /// still set), or B let go releases the spin: the big one (`D_80854384`) at 0.85 charge or
    /// with the stick spun (`Player_CanSpinAttack`), else the plain one (`D_80854380`),
    /// invulnerable for 8 frames, `PLAYER_STATE2_17`, and lunging (`PLAYER_STATE2_30`) with the
    /// stick forward. False while B stays held.
    fn func_80844BE4(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.start_cs_action(data) {
            self.state2 |= STATE2_17;
        } else if !self.input.cur.held(eng_input::pad::BTN_B) {
            let it = &data.items;
            let two = self.holds_two_handed_weapon(data) as usize;
            let sword_health = env.io.borrow().save.sword_health;
            // D_80854384 (PLAYER_MWA_BIG_SPIN_1H, _2H), D_80854380 (PLAYER_MWA_SPIN_ATTACK_1H, _2H).
            let temp = if self.unk_858 >= 0.85 || self.can_spin_attack(data, sword_health) {
                [it.mwa("BIG_SPIN_1H"), it.mwa("BIG_SPIN_2H")][two]
            } else {
                [it.mwa("SPIN_ATTACK_1H"), it.mwa("SPIN_ATTACK_2H")][two]
            };
            self.func_80837948(data, temp);
            self.set_invulnerability(-8);
            self.state2 |= STATE2_17;
            // PLAYER_STICK_DIR_FORWARD.
            if self.stick_dir() == 0 {
                self.state2 |= STATE2_30;
            }
        } else {
            return false;
        }
        true
    }

    /// `func_80844CF8`: walking forward or back while charging.
    fn func_80844CF8(&mut self, data: &GameData) {
        self.setup_action(data, Action::ChargeSpinWalk, 1);
    }

    /// `func_80844D30`: walking sideways while charging.
    fn func_80844D30(&mut self, data: &GameData) {
        self.setup_action(data, Action::ChargeSpinSideWalk, 1);
    }

    /// `func_80844D68`: the charge given up (B let go below 0.1): standing, the end animation.
    fn func_80844D68(&mut self, data: &GameData) {
        self.func_80839FFC(data);
        self.func_80832318();
        let two = self.holds_two_handed_weapon(data) as usize;
        self.anim_change_once_morph(data, data.anim(Self::D_80854368[two]));
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_80844DC8`: charging standing again (from walking), the charge already on
    /// (`av2.actionVar2` 1).
    fn func_80844DC8(&mut self, data: &GameData) {
        self.setup_action(data, Action::ChargeSpin, 1);
        self.unk_868 = 0.0;
        let two = self.holds_two_handed_weapon(data) as usize;
        self.skel.play_loop(data, data.anim(Self::D_80854360[two]));
        self.action_var2 = 1;
    }

    /// `func_80844E3C`: the charge, by 0.02 a frame to 1.
    fn func_80844E3C(&mut self) {
        step_to_f(&mut self.unk_858, 1.0, 0.02);
    }

    /// `func_80840058`: which way the stick moves Link while charging (or locked on): 0 not at
    /// all (no speed and no turn over 400), -1 sideways (`yaw_target` 0x2000 to 0x6000 off the
    /// camera's input yaw, or turning), else 1 (forward or back). Looks ahead
    /// (`func_8083DC54`) first.
    fn func_80840058(&mut self, env: &Env, speed_target: f32, yaw_target: i16) -> i32 {
        self.func_8083DC54(env);
        if speed_target != 0.0 || abs16(self.unk_87C) > 400 {
            // (u16)Camera_GetInputDirYaw(GET_ACTIVE_CAM(play)).
            let temp1 = yaw_target.wrapping_sub(env.cam_input_yaw as u16 as i16);
            let temp2 = (abs16(temp1) - 0x2000) as u16;
            if temp2 < 0x4000 || self.unk_87C != 0 {
                return -1;
            }
            return 1;
        }
        0
    }

    /// `Player_Action_80844E68`: charging, standing. The start animation plays out (no charge
    /// meanwhile, `av2.actionVar2` 0), then the charge loop (-1); from 0.1 charge (`av2` 1) B
    /// let go releases the spin and the stick walks (`func_80840058`); B let go before 0.1
    /// gives it up.
    fn action_80844e68(&mut self, env: &Env) {
        let data = env.data;
        self.state1 |= STATE1_12;
        if self.skel.update(data) {
            self.finish_anim_movement();
            self.set_parallel();
            // PLAYER_STATE1_PARALLEL off again (Player_SetParallel's turn to a touched wall kept).
            self.state1 &= !STATE1_17;
            let two = self.holds_two_handed_weapon(data) as usize;
            self.skel.play_loop(data, data.anim(Self::D_80854360[two]));
            self.action_var2 = -1;
        }
        self.decelerate_to_zero();
        if !self.func_80842964(env) && self.action_var2 != 0 {
            self.func_80844E3C();
            if self.action_var2 < 0 {
                if self.unk_858 >= 0.1 {
                    self.unk_845 = 0;
                    self.action_var2 = 1;
                } else if !self.input.cur.held(eng_input::pad::BTN_B) {
                    self.func_80844D68(data);
                }
            } else if !self.func_80844BE4(env) {
                let (_, speed_target, yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
                let temp = self.func_80840058(env, speed_target, yaw_target);
                if temp > 0 {
                    self.func_80844CF8(data);
                } else if temp < 0 {
                    self.func_80844D30(data);
                }
            }
        }
    }

    /// `Player_Action_80845000`: walking forward or back while charging, at a fifth of the
    /// stick's speed: the charge loop blended with the walk (`D_80854370`, its phase `unk_868`
    /// stepped backwards while facing the way he goes), turning by a tenth; a turn over a
    /// quarter stops first; stopped, charging standing again.
    fn action_80845000(&mut self, env: &Env) {
        let data = env.data;
        let temp1 = self.current_yaw.wrapping_sub(self.actor.shape_rot.y);
        let temp2 = abs16(temp1);
        let sp5c = self.linear_velocity.abs();
        let mut sp58 = sp5c * 1.5;
        self.state1 |= STATE1_12;
        if sp58 < 1.5 {
            sp58 = 1.5;
        }
        sp58 *= if temp2 < 0x4000 { -1.0 } else { 1.0 };
        self.func_8084029C(sp58);
        let sp58 = (sp5c * 0.5).clamp(0.5, 1.0);
        let two = self.holds_two_handed_weapon(data) as usize;
        let frame = self.unk_868 * (21.0 / 29.0);
        self.skel.blend_to_joint(data, data.anim(Self::D_80854360[two]), 0.0, data.anim(Self::D_80854370[two]), frame, sp58);
        if !self.func_80842964(env) && !self.func_80844BE4(env) {
            self.func_80844E3C();
            let (_, mut speed_target, mut yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
            let temp4 = self.func_80840058(env, speed_target, yaw_target);
            if temp4 < 0 {
                self.func_80844D30(data);
                return;
            }
            if temp4 == 0 {
                speed_target = 0.0;
                yaw_target = self.current_yaw;
            }
            if self.func_80845000_tail(speed_target, yaw_target) && speed_target == 0.0 && self.linear_velocity == 0.0 {
                self.func_80844DC8(data);
            }
        }
    }

    /// `Player_Action_80845000`'s and `_80845308`'s shared tail: a turn over a quarter brakes
    /// by 1 (taking the new yaw once stopped) and returns false; else the speed to a fifth of
    /// the target (up by 1, down by 0.5) and the yaw by a tenth of the turn, true.
    fn func_80845000_tail(&mut self, speed_target: f32, yaw_target: i16) -> bool {
        let temp5 = yaw_target.wrapping_sub(self.current_yaw);
        let sp44 = abs16(temp5);
        if sp44 > 0x4000 {
            if step_to_f(&mut self.linear_velocity, 0.0, 1.0) {
                self.current_yaw = yaw_target;
            }
            return false;
        }
        asym_step_to_f(&mut self.linear_velocity, speed_target * 0.2, 1.0, 0.5);
        scaled_step_to_s(&mut self.current_yaw, yaw_target, (sp44 as f32 * 0.1) as i16);
        true
    }

    /// `Player_Action_80845308`: walking sideways while charging (`D_80854378`), as
    /// `Player_Action_80845000`; the stick forward or back walks again, stopped (and not
    /// turning) charges standing.
    ///
    /// @bug (game), kept: standing (no speed), the phase's step is meant to follow the turn
    /// (`ABS(unk_87C) * 0.0015`), but it's dropped under 400, which an `s16`'s never reaches: 0.
    fn action_80845308(&mut self, env: &Env) {
        let data = env.data;
        let mut sp5c = self.linear_velocity.abs();
        self.state1 |= STATE1_12;
        if sp5c == 0.0 {
            sp5c = abs16(self.unk_87C) as f32 * 0.0015;
            if sp5c < 400.0 {
                sp5c = 0.0;
            }
            self.func_8084029C(if self.unk_87C >= 0 { 1.0 } else { -1.0 } * sp5c);
        } else {
            let mut sp58 = sp5c * 1.5;
            if sp58 < 1.5 {
                sp58 = 1.5;
            }
            self.func_8084029C(sp58);
        }
        let sp58 = (sp5c * 0.5).clamp(0.5, 1.0);
        let two = self.holds_two_handed_weapon(data) as usize;
        let frame = self.unk_868 * (21.0 / 29.0);
        self.skel.blend_to_joint(data, data.anim(Self::D_80854360[two]), 0.0, data.anim(Self::D_80854378[two]), frame, sp58);
        if !self.func_80842964(env) && !self.func_80844BE4(env) {
            self.func_80844E3C();
            let (_, mut speed_target, mut yaw_target) = self.get_movement_speed_and_yaw(env, SPEED_MODE_LINEAR);
            let temp4 = self.func_80840058(env, speed_target, yaw_target);
            if temp4 > 0 {
                self.func_80844CF8(data);
                return;
            }
            if temp4 == 0 {
                speed_target = 0.0;
                yaw_target = self.current_yaw;
            }
            if self.func_80845000_tail(speed_target, yaw_target) && speed_target == 0.0 && self.linear_velocity == 0.0 && sp5c == 0.0 {
                self.func_80844DC8(data);
            }
        }
    }

    // ---- end of the charged spin attack ----

    /// `Player_Action_808502D0`: attacking. At the end another B press chains (`Player_ActionHandler_7`);
    /// otherwise the end animation plays into the (targeting) stance.
    fn action_808502d0(&mut self, env: &Env) {
        let data = env.data;
        let a = data.items.attacks[self.melee_weapon_animation];
        self.state2 |= STATE2_5;
        if !self.func_80842df4(env) {
            self.func_8084285C(env, 0.0, a.active_start, a.active_end);
            if self.state2 & STATE2_30 != 0 && self.held_item_ap != data.items.ap("HAMMER") && self.skel.on_frame(0.0) {
                self.linear_velocity = 15.0;
                self.state2 &= !STATE2_30;
            }
            if self.linear_velocity > 12.0 {
                self.func_8084269c(env);
            }
            step_to_f(&mut self.linear_velocity, 0.0, 5.0);
            self.func_8083C50C();
            if self.skel.update(data) {
                if !self.action_handler_7(env) {
                    let mf = self.skel.move_flags;
                    let end = if self.state1 & STATE1_4 != 0 { a.end_locked } else { a.end };
                    self.func_80832318();
                    self.skel.move_flags = 0;
                    self.func_8083A098(data, end);
                    self.skel.move_flags = mf;
                    self.state3 |= STATE3_3;
                }
            } else if self.held_item_ap == data.items.ap("HAMMER") {
                self.hammer_down(env);
            }
        }
    }

    /// `Player_Action_808502D0`'s hammer: brought down in front (`PLAYER_MWA_HAMMER_FORWARD`) or
    /// from a jump (`_JUMPSLASH_FINISH`), Link looks at the floor 45 ahead, and on the blow's frame
    /// (7, a jump's 2), that floor within 40 of his feet, it shakes the ground (`func_80842A28`)
    /// with a white shock wave there.
    fn hammer_down(&mut self, env: &Env) {
        let (forward, finish) = (env.data.items.mwa("HAMMER_FORWARD"), env.data.items.mwa("JUMPSLASH_FINISH"));
        let mwa = self.melee_weapon_animation;
        if mwa != forward && mwa != finish {
            return;
        }
        // func_8083973C: the point D_80854A40 from him, the floor under it.
        let mut shockwave_pos = self.get_relative_position(self.actor.world_pos, D_80854A40);
        shockwave_pos.y = env.col.entity_raycast_down(shockwave_pos).0;
        let sp2c = self.actor.world_pos.y - shockwave_pos.y;
        scaled_step_to_s(&mut self.actor.focus_rot.x, atan2_s(45.0, sp2c), 800);
        self.func_80836AB8_arg(true);
        if (mwa == forward && self.skel.on_frame(7.0) || mwa == finish && self.skel.on_frame(2.0)) && sp2c > -40.0 && sp2c < 40.0 {
            self.func_80842a28();
            env.io.borrow_mut().ss().blast_spawn_white_shockwave(shockwave_pos, Vec3::ZERO, Vec3::ZERO);
        }
    }

    // ================================================================================
    // Water (func_8083D53C) and swimming

    /// `func_8083D53C`: the underwater filter, then entering and leaving water.
    fn func_8083D53C(&mut self, env: &Env) {
        if self.actor.y_dist_to_water < self.age.unk_2C {
            self.sfx(PlayerSfx::BaseFilter(0));
            self.underwater_timer = 0;
        } else {
            self.sfx(PlayerSfx::BaseFilter(0x20));
            if self.underwater_timer < 300 {
                self.underwater_timer += 1;
            }
        }
        let a = self.action;
        if a == Action::ClimbLedge || a == Action::ClimbUp {
            return;
        }
        let swim_actions = matches!(a, Action::SwimDamaged | Action::DyingInWater | Action::Swim | Action::SwimMove | Action::SwimTarget | Action::Dive | Action::Surface | Action::SwimIn);
        if self.age.unk_2C < self.actor.y_dist_to_water {
            if self.state1 & STATE1_27 == 0 || !(self.current_boots == PLAYER_BOOTS_IRON && self.grounded()) && !swim_actions {
                self.func_8083D36C(env);
            }
        } else if self.state1 & STATE1_27 != 0 && self.actor.y_dist_to_water < self.age.unk_24 {
            if self.skel.move_flags == 0 && self.current_boots != PLAYER_BOOTS_IRON {
                let y = self.actor.shape_rot.y;
                self.setup_turn_in_place(env.data, y);
            }
            let vy = self.actor.velocity.y;
            self.func_8083D0A8(env, vy);
        }
    }

    /// `func_8083CFA8`: at more than 2 of vertical speed `arg2`, a splash at the waist where it
    /// meets a water surface less than 100 above Link (`BgCheck_GetWaterSurfaceAllHack`; the PAL
    /// 1.0 and later value): `EffectSsGSplash` of kind 0 up to 10 of speed and 1 above, at
    /// `splash_scale` (as the C's `s16` argument). True if there is one.
    fn func_8083CFA8(&mut self, env: &Env, arg2: f32, splash_scale: i32) -> bool {
        let sp3c = arg2.abs();
        if sp3c > 2.0 {
            let waist = self.body_parts_pos[PLAYER_BODYPART_WAIST];
            if let Some(sp34) = env.col.water_surface_all_hack(waist.x, self.actor.world_pos.y, waist.z, env.col.water_room)
                && (sp34 - self.actor.world_pos.y) < 100.0
            {
                let splash_type = if sp3c <= 10.0 { 0 } else { 1 };
                env.io.borrow_mut().ss_col(env.col).g_splash_spawn(Vec3::new(waist.x, sp34, waist.z), None, None, splash_type, splash_scale as i16);
                return true;
            }
        }
        false
    }

    /// `func_8083D36C`: start swimming.
    fn func_8083D36C(&mut self, env: &Env) {
        let data = env.data;
        let iron = self.current_boots == PLAYER_BOOTS_IRON;
        if !iron || !self.grounded() {
            self.func_80832564(data);
            if !iron && self.state2 & STATE2_10 != 0 {
                self.state2 &= !STATE2_10;
                self.func_8083D12C(env, false);
                self.action_var1 = 1;
            } else if self.action == Action::DiveJump {
                self.setup_action(data, Action::Dive, 0);
                self.func_8083D330(data);
            } else {
                self.setup_action(data, Action::Swim, 1);
                let a = if self.grounded() { data.anim("link_swimer_wait2swim_wait") } else { data.anim("link_swimer_land2swim_wait") };
                self.anim_change_once_morph(data, a);
            }
        }
        if self.state1 & STATE1_27 == 0 || self.actor.y_dist_to_water < self.age.unk_2C {
            let vy = self.actor.velocity.y;
            if self.func_8083CFA8(env, vy, 500) {
                self.play_sfx(NA_SE_EV_DIVE_INTO_WATER);
                if self.fall_distance > 800 {
                    self.play_voice_sfx(NA_SE_VO_LI_CLIMB_END);
                }
            }
        }
        self.state1 |= STATE1_27;
        self.state2 |= STATE2_10;
        self.state1 &= !(STATE1_18 | STATE1_19);
        self.unk_854 = 0.0;
        self.set_boot_data(data);
    }

    /// `func_8083D0A8`: out of the water, with a splash's sound if there's one.
    fn func_8083D0A8(&mut self, env: &Env, vy: f32) {
        self.state1 |= STATE1_18;
        self.state1 &= !STATE1_27;
        self.func_80832340();
        if self.func_8083CFA8(env, vy, 500) {
            self.play_sfx(NA_SE_EV_JUMP_OUT_WATER);
        }
        self.set_boot_data(env.data);
    }

    /// `func_80832340`: Din's Fire's camera over, and the dive's flags off.
    fn func_80832340(&mut self) {
        self.play_requests.push(PlayRequest::EndSpellCamera);
        self.state2 &= !(STATE2_10 | STATE2_11);
    }

    /// `func_8083D12C`: dive on A from the surface (`input`), or surface when rising close to it.
    fn func_8083D12C(&mut self, env: &Env, input: bool) -> bool {
        let data = env.data;
        if self.state1 & STATE1_10 == 0 && self.state2 & STATE2_10 == 0 && (!input || (self.input.press.held(BTN_A) && abs16(self.unk_6C2) < 12000 && self.current_boots != PLAYER_BOOTS_IRON)) {
            self.setup_action(data, Action::Dive, 0);
            let a = data.anim("link_swimer_swim_deep_start");
            self.skel.play_once(data, a);
            self.unk_6C2 = 0;
            self.state2 |= STATE2_10;
            self.actor.velocity.y = 0.0;
            if input {
                self.state2 |= STATE2_11;
                self.play_sfx(NA_SE_PL_DIVE_BUBBLE);
            }
            return true;
        }
        if (self.state1 & STATE1_10 != 0 || self.state2 & STATE2_10 != 0) && self.actor.velocity.y > 0.0 && self.actor.y_dist_to_water < self.age.unk_30 {
            self.state2 &= !STATE2_10;
            if input {
                self.setup_action(data, Action::Surface, 1);
                if self.state1 & STATE1_10 != 0 {
                    self.state1 |= STATE1_10 | STATE1_11 | STATE1_29;
                }
                self.action_var2 = 2;
            }
            self.func_80832340();
            let a = data.anim(if self.state1 & STATE1_11 != 0 { "link_swimer_swim_get" } else { "link_swimer_swim_deep_end" });
            self.anim_change_once_morph(data, a);
            let vy = self.actor.velocity.y;
            if self.func_8083CFA8(env, vy, 500) {
                self.play_sfx(NA_SE_PL_FACE_UP);
            }
            return true;
        }
        false
    }

    /// `func_8084B000`: buoyancy. Floats up to `unk_28` below the surface; sinks slowly when
    /// deeper than 100 (and flags `PLAYER_STATE2_10`). The iron boots pull him down instead,
    /// unless he already sinks faster than 3 a frame or is dead.
    fn func_8084B000(&mut self) {
        let mut phi_f14 = -5.0f32;
        let mut phi_f16 = self.age.unk_28;
        if self.actor.velocity.y < 0.0 {
            phi_f16 += 1.0;
        }
        let phi_f18;
        if self.actor.y_dist_to_water < phi_f16 {
            phi_f16 = if self.actor.velocity.y <= 0.0 { 0.0 } else { self.actor.velocity.y * 0.5 };
            phi_f18 = -0.1 - phi_f16;
        } else {
            if self.state1 & STATE1_7 == 0 && self.current_boots == PLAYER_BOOTS_IRON && self.actor.velocity.y >= -3.0 {
                phi_f18 = -0.2;
            } else {
                phi_f14 = 2.0;
                phi_f16 = if self.actor.velocity.y >= 0.0 { 0.0 } else { self.actor.velocity.y * -0.3 };
                phi_f18 = phi_f16 + 0.1;
            }
            if self.actor.y_dist_to_water > 100.0 {
                self.state2 |= STATE2_10;
            }
        }
        self.actor.velocity.y += phi_f18;
        if (self.actor.velocity.y - phi_f14) * phi_f18 > 0.0 {
            self.actor.velocity.y = phi_f14;
        }
        self.actor.gravity = 0.0;
    }

    /// `func_8084AEEC`: swim acceleration, only in frames 10..20 of the stroke; turn at 1600.
    fn func_8084AEEC(&mut self, v: f32, mut arg2: f32, arg3: i16) -> f32 {
        let mut v = v;
        let mut t = self.skel.cur_frame - 10.0;
        let limit = self.regs.run_speed_limit() * 0.8;
        if v > limit {
            v = limit;
        }
        if 0.0 < t && t < 10.0 {
            t *= 6.0;
        } else {
            t = 0.0;
            arg2 = 0.0;
        }
        let dec = v.abs() * 0.02 + 0.05;
        asym_step_to_f(&mut v, arg2 * 0.8, t, dec);
        scaled_step_to_s(&mut self.current_yaw, arg3, 1600);
        v
    }

    /// `func_8084D530`: `func_8084AEEC`, and the strokes' sound (`D_808549D0`).
    fn func_8084D530(&mut self, env: &Env, v: f32, arg2: f32, arg3: i16) -> f32 {
        let v = self.func_8084AEEC(v, arg2, arg3);
        self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808549D0"));
        v
    }

    /// `func_8084B158`: stroke animation speed from the swim speed (doubled on A/B).
    fn func_8084B158(&mut self, data: &GameData, input: bool, arg3: f32) {
        let k = if input && (self.input.press.held(BTN_A) || self.input.press.held(eng_input::pad::BTN_B)) { 1.0 } else { 0.5 };
        self.skel.play_speed = (k * arg3).max(1.0);
        self.skel.update(data);
    }

    /// `Player_AnimChangeLoopSlowMorph`: loop `anim`, blending over 16 frames.
    fn anim_change_loop_slow_morph(&mut self, data: &GameData, anim: AnimId) {
        self.skel.change(data, anim, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -16.0);
    }

    /// `func_8084D574` / `func_8084D5CC` / `func_80838F18`: swim forward, swim targeting, tread.
    fn func_8084D574(&mut self, data: &GameData, yaw: i16) {
        self.setup_action(data, Action::SwimMove, 0);
        self.current_yaw = yaw;
        self.actor.shape_rot.y = yaw;
        let a = data.anim("link_swimer_swim");
        self.anim_change_loop_slow_morph(data, a);
    }
    fn func_8084D5CC(&mut self, data: &GameData) {
        self.setup_action(data, Action::SwimTarget, 0);
        let a = data.anim("link_swimer_swim");
        self.anim_change_loop_slow_morph(data, a);
    }
    fn func_80838F18(&mut self, data: &GameData) {
        self.setup_action(data, Action::Swim, 0);
        let a = data.anim("link_swimer_swim_wait");
        self.anim_change_loop_slow_morph(data, a);
    }

    /// `Player_IsTalking`: Player's `ACTOR_FLAG_TALK`.
    fn is_talking(&self) -> bool {
        self.actor.flags & ACTOR_FLAG_TALK == ACTOR_FLAG_TALK
    }

    /// `Player_Action_8084D610`: treading water (still while talking: `Player_IsTalking`).
    fn action_8084d610(&mut self, env: &Env) {
        let data = env.data;
        // func_80832CB0.
        if self.skel.update(data) {
            let a = data.anim("link_swimer_swim_wait");
            self.skel.play_loop(data, a);
        }
        self.func_8084B000();
        if !self.is_talking() && !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST11, true) && !self.func_8083D12C(env, true) {
            if self.unk_6AD != 1 {
                self.unk_6AD = 0;
            }
            let (sp34, sp32);
            if self.current_boots == PLAYER_BOOTS_IRON {
                // Sinking: no stroke, and onto the bottom he lands.
                (sp34, sp32) = (0.0, self.actor.shape_rot.y);
                if self.grounded() {
                    let a = self.anim(data, group::SHORT_LANDING);
                    self.func_8083A098(data, a);
                    self.play_landing_sfx();
                }
            } else {
                (_, sp34, sp32) = self.get_movement_speed_and_yaw(env, 0.0);
            }
            if sp34 != 0.0 {
                let t = self.actor.shape_rot.y.wrapping_sub(sp32);
                if abs16(t) > 0x6000 && !step_to_f(&mut self.linear_velocity, 0.0, 1.0) {
                    return;
                }
                if self.is_z_targeting_with_hostile_update(env) {
                    self.func_8084D5CC(data);
                } else {
                    self.func_8084D574(data, sp32);
                }
            }
            let v = self.linear_velocity;
            self.linear_velocity = self.func_8084AEEC(v, sp34, sp32);
        }
    }

    /// `Player_Action_8084D84C`: swimming forward.
    fn action_8084d84c(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        let v = self.linear_velocity;
        self.func_8084B158(data, true, v);
        self.func_8084B000();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST11, true) && !self.func_8083D12C(env, true) {
            let (_, sp34, sp32) = self.get_movement_speed_and_yaw(env, 0.0);
            let t = self.actor.shape_rot.y.wrapping_sub(sp32);
            if sp34 == 0.0 || abs16(t) > 0x6000 || self.current_boots == PLAYER_BOOTS_IRON {
                self.func_80838F18(data);
            } else if self.is_z_targeting_with_hostile_update(env) {
                self.func_8084D5CC(data);
            }
            let v = self.linear_velocity;
            self.linear_velocity = self.func_8084D530(env, v, sp34, sp32);
        }
    }

    /// `Player_Action_8084DAB4`: swimming while targeting (forward, back or sideways strokes).
    fn action_8084dab4(&mut self, env: &Env) {
        let data = env.data;
        let v = self.linear_velocity;
        self.func_8084B158(data, true, v);
        self.func_8084B000();
        if !self.try_action_handler_list(env, Self::S_ACTION_HANDLER_LIST11, true) && !self.func_8083D12C(env, true) {
            let (_, mut sp2c, mut sp2a) = self.get_movement_speed_and_yaw(env, 0.0);
            if sp2c == 0.0 {
                self.func_80838F18(data);
            } else if !self.is_z_targeting_with_hostile_update(env) {
                self.func_8084D574(data, sp2a);
            } else {
                self.func_8084D980(env, &mut sp2c, &mut sp2a);
            }
            let v = self.linear_velocity;
            self.linear_velocity = self.func_8084D530(env, v, sp2c, sp2a);
        }
    }

    /// `func_8084D980`: the stroke for the direction while targeting.
    fn func_8084D980(&mut self, env: &Env, speed: &mut f32, yaw: &mut i16) -> bool {
        let data = env.data;
        let t1 = self.current_yaw.wrapping_sub(*yaw);
        let anim = if abs16(t1) > 0x6000 {
            if step_to_f(&mut self.linear_velocity, 0.0, 1.0) {
                self.current_yaw = *yaw;
            } else {
                *speed = 0.0;
                *yaw = self.current_yaw;
            }
            data.anim("link_swimer_swim_wait")
        } else {
            let t2 = self.func_8083FD78(env, speed, yaw);
            if t2 > 0 {
                data.anim("link_swimer_swim")
            } else if t2 < 0 {
                data.anim("link_swimer_back_swim")
            } else if self.actor.shape_rot.y.wrapping_sub(*yaw) > 0 {
                data.anim("link_swimer_Rside_swim")
            } else {
                data.anim("link_swimer_Lside_swim")
            }
        };
        if anim != self.skel.animation {
            self.anim_change_loop_slow_morph(data, anim);
            return true;
        }
        false
    }

    /// `Player_Action_80844A44`: the dive's jump; landing on the ground knocks Link down
    /// (`PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE`, damage 0x10).
    fn action_80844a44(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        if self.skel.update(data) {
            let a = data.anim("link_normal_run_jump_water_fall_wait");
            self.skel.play_loop(data, a);
        }
        step_to_f(&mut self.linear_velocity, 0.0, 0.05);
        // Onto the ground instead of the water: knocked down.
        if self.grounded() {
            self.actor.col_chk_info.damage = 0x10;
            let yaw = self.actor.shape_rot.y;
            self.func_80837C0C(env, PLAYER_HIT_RESPONSE_KNOCKBACK_LARGE, 4.0, 5.0, yaw, 20);
        }
    }

    /// `func_8083D330`.
    fn func_8083D330(&mut self, data: &GameData) {
        let a = data.anim("link_swimer_swim");
        self.skel.play_loop(data, a);
        self.unk_6C2 = 16000;
        self.action_var2 = 1;
    }

    /// `func_8084DBC4`: move under water (horizontal and vertical swim speeds).
    fn func_8084DBC4(&mut self, env: &Env, arg2: f32) {
        let (_, sp2c, sp2a) = self.get_movement_speed_and_yaw(env, 0.0);
        let v = self.linear_velocity;
        self.linear_velocity = self.func_8084AEEC(v, sp2c * 0.5, sp2a);
        let vy = self.actor.velocity.y;
        let cy = self.current_yaw;
        self.actor.velocity.y = self.func_8084AEEC(vy, arg2, cy);
    }

    /// `D_80854784`, by the scale (`CUR_UPG_VALUE(UPG_SCALE)`: none, silver, gold): how deep a
    /// dive goes below the surface.
    const D_80854784: [f32; 3] = [120.0, 240.0, 360.0];

    /// `D_80854784[CUR_UPG_VALUE(UPG_SCALE)]`.
    fn dive_depth(env: &Env) -> f32 {
        let scale = env.io.borrow().save.cur_upg_value(oot_game::item::UPG_SCALE) as usize;
        Self::D_80854784[scale.min(2)]
    }

    /// `Player_Action_8084D7C4`: swimming in from an entrance in deep water (`Player_SetStartingMovement`):
    /// the stroke at the entrance's speed with no input, 20 frames, then treading.
    fn action_8084d7c4(&mut self, env: &Env) {
        if !self.action_handler_13(env) {
            self.state2 |= STATE2_5;
            let v = self.linear_velocity;
            self.func_8084B158(env.data, false, v);
            self.func_8084B000();
            // DECR(av2.actionVar2) == 0.
            if self.action_var2 != 0 {
                self.action_var2 -= 1;
            }
            if self.action_var2 == 0 {
                self.func_80838F18(env.data);
            }
        }
    }

    /// `Player_Action_8084DC48`: diving: the dive start, holding A to go deeper (to
    /// `D_80854784` below the surface by the scale: 120, 240, 360), picking up what's offered on
    /// the way (`Player_ActionHandler_2`: an item from the bottom, held up as he surfaces), then
    /// pitching back up and rising (with no input while carrying). In the iron boots he treads
    /// (`func_80838F18`) and sinks.
    fn action_8084dc48(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        self.actor.gravity = 0.0;
        self.update_upper_body(env);
        if self.action_handler_13(env) {
            return;
        }
        if self.current_boots == PLAYER_BOOTS_IRON {
            self.func_80838F18(data);
            return;
        }
        if self.action_var1 == 0 {
            if self.action_var2 == 0 {
                if self.skel.update(data) || (self.skel.cur_frame >= 22.0 && !self.input.cur.held(BTN_A)) {
                    self.func_8083D330(data);
                } else if self.skel.on_frame(20.0) {
                    self.actor.velocity.y = -2.0;
                }
                self.decelerate_to_zero();
                return;
            }
            let vy = self.actor.velocity.y;
            self.func_8084B158(data, true, vy);
            self.unk_6C2 = 16000;
            if self.input.cur.held(BTN_A) && !self.action_handler_2(env) && !self.grounded() && self.actor.y_dist_to_water < Self::dive_depth(env) {
                self.func_8084DBC4(env, -2.0);
            } else {
                self.action_var1 += 1;
                let a = data.anim("link_swimer_swim_wait");
                self.anim_change_loop_slow_morph(data, a);
            }
        } else if self.action_var1 == 1 {
            self.skel.update(data);
            self.func_8084B000();
            if self.unk_6C2 < 10000 {
                self.action_var1 += 1;
                self.action_var2 = self.actor.y_dist_to_water as i16;
                let a = data.anim("link_swimer_swim");
                self.anim_change_loop_slow_morph(data, a);
            }
        } else if !self.func_8083D12C(env, true) {
            let sp2c = (self.action_var2 as f32 * 0.018 + 4.0).min(8.0);
            // Carrying (an item from the bottom), sControlInput is NULL from here on: the stroke
            // reads no buttons.
            let input = self.state1 & STATE1_11 == 0;
            let vy = self.actor.velocity.y.abs();
            self.func_8084B158(data, input, vy);
            scaled_step_to_s(&mut self.unk_6C2, -10000, 800);
            self.func_8084DBC4(env, sp2c);
        }
    }

    /// `Player_Action_8084E1EC`: surfacing. With an item from the bottom (`PLAYER_STATE1_10`), it
    /// appears over his head on frame 10 with the turn-around camera (`CAM_ITEM_TYPE_8`), and at
    /// the animation's end its text and `Item_Give` (`func_8084DFF4`) until the text closes; then
    /// the item is put away (`func_8084DF6C`) and he treads.
    fn action_8084e1ec(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        if self.skel.update(data) {
            if self.state1 & STATE1_10 == 0 || self.func_8084DFF4(env) {
                self.func_8084DF6C();
                self.func_80838F18(data);
                self.func_80832340();
            }
        } else if self.state1 & STATE1_10 != 0 && self.skel.on_frame(10.0) {
            self.func_808332F4(env);
            self.func_80832340();
            self.set_turn_around_camera(8);
        } else if self.skel.on_frame(5.0) {
            self.play_voice_sfx(NA_SE_VO_LI_BREATH_DRINK);
        }
        self.func_8084B000();
        let y = self.actor.shape_rot.y;
        let v = self.linear_velocity;
        self.linear_velocity = self.func_8084AEEC(v, 0.0, y);
    }

    // ================================================================================
    // Exits, entrances and voids

    /// `Player_HandleExitsAndVoids`: the floor's exit (or a void floor) starts the scene transition and the
    /// walk out; otherwise the fall-into-the-void check.
    fn handle_exits_and_voids(&mut self, env: &Env, poly: Option<PolyId>) -> bool {
        if !self.is_link() {
            return false;
        }
        let col = env.col;
        let mut io = env.io.borrow_mut();
        let mut exit_index = 0;
        let exiting = self.state1 & STATE1_7 == 0
            && io.transition.trigger == TRANS_TRIGGER_OFF
            && self.cs_mode == 0
            && self.state1 & STATE1_0 == 0
            && ({
                exit_index = poly.map(|p| col.exit_index(p)).unwrap_or(0);
                exit_index != 0
            } || (func_8083816C(self.s.floor_type) && self.floor_property == FLOOR_PROPERTY_12));
        if exiting {
            let sp34 = self.unk_A84 as i32 - self.actor.world_pos.y as i32;
            if self.state1 & (STATE1_23 | STATE1_27 | STATE1_29) == 0 && !self.grounded() && sp34 < 100 && self.s.floor_dist > 100.0 {
                return false;
            }
            if exit_index == 0 {
                io.trigger_void_out();
                io.set_transition_for_next_entrance(env.entrances);
            } else {
                let Some(&next) = env.exits.get(exit_index as usize - 1) else {
                    drop(io);
                    self.note(format!("exit {exit_index} is past the exit list ({})", env.exits.len()));
                    return false;
                };
                io.transition.next_entrance_index = next;
                if next == ENTR_RETURN_GROTTO {
                    io.save.respawn_flag = 2;
                    io.transition.next_entrance_index = io.save.respawn[RESPAWN_MODE_RETURN].entrance_index;
                    io.transition.ty = TRANS_TYPE_FADE_WHITE;
                    io.save.next_transition_type = TRANS_TYPE_FADE_WHITE;
                } else if next >= ENTR_RETURN_GREAT_FAIRYS_FOUNTAIN_SPELLS {
                    // The fountains' and the shops' way back (sReturnEntranceGroupData by
                    // play->spawn). @bug (game): a spawn past its group reads on into the next
                    // group (or past the table); the placed exits never do.
                    match return_entrance(next, env.cur_spawn) {
                        Some(e) => io.transition.next_entrance_index = e,
                        None => {
                            drop(io);
                            self.note(format!("return entrance {next:#x} with spawn {} is past sReturnEntranceGroupData", env.cur_spawn));
                            return false;
                        }
                    }
                    io.set_transition_for_next_entrance(env.entrances);
                } else {
                    if poly.is_some_and(|p| col.floor_effect(p) == FLOOR_EFFECT_2) {
                        io.save.respawn[RESPAWN_MODE_DOWN].entrance_index = next;
                        io.trigger_void_out();
                        io.save.respawn_flag = -2;
                    }
                    io.save.retain_weather_mode = true;
                    io.set_transition_for_next_entrance(env.entrances);
                }
                io.transition.trigger = TRANS_TRIGGER_START;
            }
            let temp = poly.map(|p| col.floor_type(p)).unwrap_or(0);
            if self.state1 & (STATE1_23 | STATE1_29) == 0
                && self.state2 & STATE2_18 == 0
                && !self.func_808332B8()
                && temp != FLOOR_TYPE_10
                && (sp34 < 100 || self.grounded())
            {
                if temp != FLOOR_TYPE_11 {
                    let mut v = self.linear_velocity;
                    if v < 0.0 {
                        self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(-0x8000i32 as i16);
                        v = -v;
                    }
                    let limit = self.regs.run_speed_limit();
                    io.save.entrance_speed = if v > limit { limit } else { v };
                    let yaw = if self.s.conveyor_speed != 0 { self.s.conveyor_yaw } else { self.actor.world_rot.y };
                    drop(io);
                    self.func_80838E70(env.data, 400.0, yaw);
                } else {
                    // FLOOR_TYPE_11 (a secret hole): its sound, and the music fades.
                    self.sfx(PlayerSfx::NoPos(NA_SE_OC_SECRET_HOLE_OUT));
                    self.play_requests.push(PlayRequest::FadeOutAllSeq(5));
                    io.save.seq_id = oot_game::audio::NA_BGM_DISABLED as u8;
                    io.save.nature_ambience_id = oot_game::audio::NATURE_ID_DISABLED;
                }
            } else if !self.grounded() {
                self.zero_speed_xz();
            }
            self.state1 |= STATE1_0 | STATE1_29;
            self.play_requests.push(PlayRequest::CamSetting(oot_game::camera::CAM_SET_SCENE_TRANSITION));
            return true;
        }
        if io.transition.trigger == TRANS_TRIGGER_OFF {
            let fall = self.fall_distance;
            let scene = io.scene_id;
            if self.actor.world_pos.y < -4000.0
                || ((self.floor_property == FLOOR_PROPERTY_5 || self.floor_property == FLOOR_PROPERTY_12)
                    && (self.s.floor_dist < 100.0 || fall > 400 || (scene != SCENE_SHADOW_TEMPLE && fall > 200)))
                || (scene == SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR && fall > 320)
            {
                if self.grounded() {
                    if self.floor_property == FLOOR_PROPERTY_5 {
                        let (pos, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                        io.trigger_respawn(pos, yaw);
                    } else {
                        io.trigger_void_out();
                    }
                    io.transition.ty = TRANS_TYPE_FADE_BLACK_FAST;
                    self.sfx(PlayerSfx::NoPos(NA_SE_OC_ABYSS));
                } else {
                    drop(io);
                    self.func_80838F5C(env.data);
                    self.action_var2 = 9999;
                    self.action_var1 = if self.floor_property == FLOOR_PROPERTY_5 { -1 } else { 1 };
                    self.unk_A84 = self.actor.world_pos.y as i16;
                    return false;
                }
            }
            self.unk_A84 = self.actor.world_pos.y as i16;
        }
        false
    }

    /// `func_808332B8`: swimming without iron boots.
    fn func_808332B8(&self) -> bool {
        self.state1 & STATE1_27 != 0 && self.current_boots != PLAYER_BOOTS_IRON
    }

    /// `func_80838F5C`: start falling into the void (`Player_Action_8084F88C`).
    fn func_80838F5C(&mut self, data: &GameData) {
        self.setup_action(data, Action::VoidFall, 0);
        self.state1 |= STATE1_29 | STATE1_31;
        self.play_requests.push(PlayRequest::ChangeSetting(oot_game::camera::CAM_SET_FREE0));
    }

    /// `func_80838FB8`: falling off an edge while `func_80838F5C` is pending.
    fn func_80838FB8(&mut self, env: &Env) -> bool {
        if env.io.borrow().transition.trigger == TRANS_TRIGGER_OFF && self.state1 & STATE1_31 != 0 {
            self.func_80838F5C(env.data);
            // Player_AnimPlayLoop: LinkAnimation_PlayLoop.
            let a = env.data.anim("link_normal_landing_wait");
            self.skel.play_loop(env.data, a);
            self.play_voice_sfx(NA_SE_VO_LI_FALL_S);
            self.sfx(PlayerSfx::NoPos(NA_SE_OC_SECRET_WARP_IN));
            return true;
        }
        false
    }

    /// `Player_Action_8084F88C`: after 9 frames of falling, the void out (or respawn) starts.
    fn action_8084f88c(&mut self, env: &Env) {
        self.skel.update(env.data);
        let n = self.action_var2;
        self.action_var2 = self.action_var2.wrapping_add(1);
        let mut io = env.io.borrow_mut();
        if n > 8 && io.transition.trigger == TRANS_TRIGGER_OFF {
            if self.action_var1 != 0 {
                if self.action_var1 < 0 {
                    let (pos, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                    io.trigger_respawn(pos, yaw);
                } else {
                    io.trigger_void_out();
                }
                io.transition.ty = TRANS_TYPE_FADE_BLACK_FAST;
                self.sfx(PlayerSfx::NoPos(NA_SE_OC_ABYSS));
            } else {
                // Into a grotto (Door_Ana): the fade, and nothing recorded as playing.
                io.transition.ty = TRANS_TYPE_FADE_BLACK;
                io.save.next_transition_type = TRANS_TYPE_FADE_BLACK;
                io.save.seq_id = oot_game::audio::NA_BGM_DISABLED as u8;
                io.save.nature_ambience_id = 0xFF;
            }
            io.transition.trigger = TRANS_TRIGGER_START;
        }
    }

    /// `Player_Action_80845CA4`: the walk through an exit (towards `unk_450` at the entrance speed) or
    /// in from an entrance (`av2.actionVar2` < 0 counts it down), then standing or running on.
    fn action_80845ca4(&mut self, env: &Env) {
        let data = env.data;
        if !self.action_handler_13(env) {
            if self.action_var2 == 0 {
                self.skel.update(data);
                self.door_timer -= 1;
                if self.door_timer <= 0 {
                    self.door_timer = 0;
                    self.linear_velocity = 0.1;
                    self.action_var2 = 1;
                }
            } else if self.action_var1 == 0 {
                let mut sp3c = 5.0 * self.s.speed_scale;
                if self.func_80845BA0(env, &mut sp3c, -1) < 30 {
                    self.action_var1 = 1;
                    self.state1 |= STATE1_29;
                    self.unk_450.x = self.unk_45C.x;
                    self.unk_450.z = self.unk_45C.z;
                }
            } else {
                let mut sp34 = 5.0;
                let mut sp30 = 20;
                if self.state1 & STATE1_0 != 0 {
                    sp34 = env.io.borrow().save.entrance_speed;
                } else if self.action_var2 < 0 {
                    self.action_var2 += 1;
                    sp34 = env.io.borrow().save.entrance_speed;
                    sp30 = -1;
                }
                let temp = self.func_80845BA0(env, &mut sp34, sp30);
                if self.action_var2 == 0 || (temp == 0 && self.linear_velocity == 0.0 && env.cam_state_flags & 0x10 != 0) {
                    self.play_requests.push(PlayRequest::CamDone);
                    // func_80845C68(play, respawn[DOWN].data):
                    let mut io = env.io.borrow_mut();
                    if io.save.respawn[RESPAWN_MODE_DOWN].data == 0 {
                        let (pos, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                        io.setup_respawn_point(RESPAWN_MODE_DOWN, 0xDFF, pos, yaw);
                    }
                    io.save.respawn[RESPAWN_MODE_DOWN].data = 0;
                    drop(io);
                    if !self.action_handler_talk(env) {
                        self.func_8083CF5C(data);
                    }
                }
            }
        }
        if self.state1 & STATE1_11 != 0 {
            self.update_upper_body(env);
        }
    }

    /// `Player_ActionHandler_1`: A pressed with a door offering to open (`doorType`, set by `EnDoor_Idle`
    /// last frame): Link lines up at the door, 22 in front, and plays the opening animation
    /// for his side and age (`PLAYER_ANIMGROUP_doorA_free` .. `_12`), moved by it (`Player_StartAnimMovement`,
    /// 0x28F). A scene-exit door starts the exit under its far side (`Player_HandleExitsAndVoids`, entrance
    /// speed 2); any other gets the door camera and loads the room behind it.
    ///
    /// An ajar door (`PLAYER_DOORTYPE_AJAR`) shows text 0xD0 instead. A sliding door
    /// (`Door_Shutter`, `PLAYER_DOORTYPE_SLIDING`) is walked through instead
    /// (`Player_Action_80845CA4`), its camera index kept for the door (`cv.slidingDoorBgCamIndex`).
    ///
    /// Nothing carried, or Ruto (`ACTOR_EN_RU1`): Link opens doors with her in his arms.
    ///
    /// A false door (`Door_Killer`, `PLAYER_DOORTYPE_FAKE`) is opened as one with a handle, but nothing
    /// is behind it: no exit, no door camera, no room.
    ///
    /// A start at a door (`Player_Action_TryOpeningDoor`) opens it without A.
    fn action_handler_1(&mut self, env: &Env) -> bool {
        if self.door_type == PLAYER_DOORTYPE_NONE {
            return false;
        }
        if self.state1 & STATE1_11 != 0 && !self.held_actor.and_then(|h| env.actors.actor(h)).is_some_and(|a| a.id == ACTOR_EN_RU1) {
            return false;
        }
        if !self.input.press.held(BTN_A) && self.action != Action::TryOpeningDoor {
            return false;
        }
        let Some(dh) = self.door_actor else { return false };
        let Some(door) = env.actors.actor(dh) else { return false };
        if self.door_type <= PLAYER_DOORTYPE_AJAR {
            // doorActor->textId = 0xD0, then talking to it (and 0: no interrupt taken).
            self.play_requests.push(PlayRequest::SetTextId { actor: dh, text_id: 0xD0 });
            self.start_talking(env, dh, 0xD0);
            return false;
        }
        let mut door_direction = self.door_direction as i32;
        let (sp78, sp74) = (cos_s(door.shape_rot.y), sin_s(door.shape_rot.y));
        // schema: the transition actor's index, put in the params' top bits at spawn
        let (door_params, door_category) = (door.params, door.category);
        let entry = env.transi_actors.get((door_params as u16 >> oot_game::scene::TRANSITION_ACTOR_PARAMS_INDEX_SHIFT) as usize).copied();
        if self.door_type == PLAYER_DOORTYPE_SLIDING {
            // A Door_Shutter: Link walks up to it, 20 on, and through, to 120 past it
            // (Player_Action_80845CA4), facing the way it leads.
            let data = env.data;
            self.current_yaw = door.home_rot.y;
            if door_direction > 0 {
                self.current_yaw = self.current_yaw.wrapping_sub(-0x8000i32 as i16);
            }
            self.actor.shape_rot.y = self.current_yaw;
            if self.linear_velocity <= 0.0 {
                self.linear_velocity = 0.1;
            }
            let yaw = self.actor.shape_rot.y;
            self.func_80838E70(data, 50.0, yaw);
            self.action_var1 = 0;
            self.unk_447 = self.door_type;
            self.state1 |= STATE1_29;
            let pos = self.actor.world_pos;
            self.unk_450.x = pos.x + (door_direction as f32 * 20.0) * sp74;
            self.unk_450.z = pos.z + (door_direction as f32 * 20.0) * sp78;
            self.unk_45C.x = pos.x + (door_direction as f32 * -120.0) * sp74;
            self.unk_45C.z = pos.z + (door_direction as f32 * -120.0) * sp78;
            self.play_requests.push(PlayRequest::SlidingDoorActive(dh));
            self.func_80832224();
            if self.door_timer != 0 {
                // Unlocking first: Link stands until the door's timer runs out.
                self.action_var2 = 0;
                let a = self.anim(data, group::WAIT);
                self.anim_change_once_morph(data, a);
                self.skel.end_frame = 0.0;
            } else {
                self.linear_velocity = 0.1;
            }
            if door_category == oot_game::actor_ctx::ACTORCAT_DOOR
                && let Some(t) = entry
            {
                self.sliding_door_bg_cam_index = t.sides[if door_direction > 0 { 0 } else { 1 }].1 as i16;
                self.play_requests.push(PlayRequest::DisableLens);
            }
        } else {
            self.open_door_with_handle(env, dh, &mut door_direction, sp78, sp74, entry);
        }
        let side = if door_direction > 0 { 0 } else { 1 };
        if self.door_type != PLAYER_DOORTYPE_FAKE
            && door_category == oot_game::actor_ctx::ACTORCAT_DOOR
            && let Some(t) = entry
        {
            let front_room = t.sides[side].0;
            if front_room >= 0 && front_room != env.io.borrow().room {
                self.play_requests.push(PlayRequest::RoomLoad(front_room));
            }
        }
        self.play_requests.push(PlayRequest::DoorRoom { door: dh });
        true
    }

    /// `Player_ActionHandler_1`'s door with a handle (`En_Door`, or the false `Door_Killer`):
    /// Link lines up 22 in front and plays the opening for his side and age.
    fn open_door_with_handle(&mut self, env: &Env, dh: ActorHandle, door_direction_out: &mut i32, sp78: f32, sp74: f32, entry: Option<oot_game::scene::TransitionActorEntry>) {
        let Some(door) = env.actors.actor(dh) else { return };
        use crate::en_door::{DOOR_OPEN_ANIM_ADULT_L, DOOR_OPEN_ANIM_ADULT_R, DOOR_OPEN_ANIM_CHILD_L, DOOR_OPEN_ANIM_CHILD_R, DOOR_SCENEEXIT};
        let door_direction = *door_direction_out;
        let open_anim = match (door_direction < 0, self.adult) {
            (true, true) => DOOR_OPEN_ANIM_ADULT_L,
            (true, false) => DOOR_OPEN_ANIM_CHILD_L,
            (false, true) => DOOR_OPEN_ANIM_ADULT_R,
            (false, false) => DOOR_OPEN_ANIM_CHILD_R,
        };
        let group = match open_anim {
            DOOR_OPEN_ANIM_ADULT_L => 9,
            DOOR_OPEN_ANIM_CHILD_L => 10,
            DOOR_OPEN_ANIM_ADULT_R => 11,
            _ => 12,
        };
        let data = env.data;
        let anim = self.anim(data, group);
        // schema: En_Door's params, read through its type field below
        let (door_pos, door_yaw, door_parent, door_params) = (door.world_pos, door.shape_rot.y, door.parent, door.params);
        self.setup_action(data, Action::DoorOpen, 0);
        self.put_away_held_item(data);
        self.actor.shape_rot.y = if door_direction < 0 { door_yaw } else { door_yaw.wrapping_add(-0x8000i32 as i16) };
        self.current_yaw = self.actor.shape_rot.y;
        let sp6c = door_direction as f32 * 22.0;
        self.actor.world_pos.x = door_pos.x + sp6c * sp74;
        self.actor.world_pos.z = door_pos.z + sp6c * sp78;
        // func_8083328C: LinkAnimation_PlayOnceSetSpeed at sWaterSpeedFactor.
        self.skel.play_once_set_speed(data, anim, self.s.speed_scale);
        if self.door_timer != 0 {
            self.skel.end_frame = 0.0;
        }
        self.func_80832224();
        self.start_anim_movement(0x28F);
        let mut door_direction = door_direction;
        // The second half of a double door (spawned as a child).
        if door_parent.is_some() {
            door_direction = -door_direction;
        }
        self.play_requests.push(PlayRequest::OpenDoor { door: dh, open_anim });
        // A Door_Killer: nothing behind it (its params aren't an EnDoor's).
        if self.door_type == PLAYER_DOORTYPE_FAKE {
            *door_direction_out = door_direction;
            return;
        }
        self.state1 |= STATE1_29;
        self.play_requests.push(PlayRequest::DisableLens);
        let side = if door_direction > 0 { 0 } else { 1 };
        if crate::en_door::TYPE.get(door_params) as u16 == DOOR_SCENEEXIT {
            let check = Vec3::new(door_pos.x - sp6c * sp74, door_pos.y + 10.0, door_pos.z - sp6c * sp78);
            // BgCheck_EntityRaycastDown1. @bug (game): the poly's bgId is taken as BGCHECK_SCENE.
            let (_, ground_poly) = env.col.entity_raycast_down(check);
            if self.handle_exits_and_voids(env, ground_poly) {
                env.io.borrow_mut().save.entrance_speed = 2.0;
                env.io.borrow_mut().save.entrance_sound = NA_SE_OC_DOOR_OPEN;
            }
        } else if let Some(t) = entry {
            // 38, 26 and 10 frames times sInvWaterSpeedFactor (1).
            self.play_requests.push(PlayRequest::DoorCam { door: dh, bg_cam_index: t.sides[side].1 as i16, timers: [38, 26, 10] });
        }
        *door_direction_out = door_direction;
    }

    /// `Player_Action_80845EF8`: the door animation, then standing; the old room goes, the door camera
    /// is told Player is through, and the void-out point moves here.
    fn action_80845ef8(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        let done = self.skel.update(data);
        self.update_upper_body(env);
        if done {
            if self.action_var2 == 0 {
                // DECR(doorTimer) == 0.
                if self.door_timer != 0 {
                    self.door_timer -= 1;
                }
                if self.door_timer == 0 {
                    self.action_var2 = 1;
                    self.skel.end_frame = self.skel.anim_length - 1.0;
                }
            } else {
                self.func_8083C0E8(data);
                if env.prev_room >= 0 {
                    self.play_requests.push(PlayRequest::RoomChangeDone);
                }
                self.play_requests.push(PlayRequest::CamDone);
                let (pos, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
                env.io.borrow_mut().setup_respawn_point(RESPAWN_MODE_DOWN, 0xDFF, pos, yaw);
            }
            return;
        }
        if self.state1 & STATE1_29 == 0 && self.skel.on_frame(15.0) {
            // play->func_11D54 (func_80853080): only a Door_Killer's opening gets here.
            self.func_80853080(data);
        }
    }

    /// `func_80845BA0`: walk towards `unk_450` at `speed`, stopping within `arg3`. Returns the
    /// distance left (0 while the animation holds Player in place).
    fn func_80845BA0(&mut self, env: &Env, speed: &mut f32, arg3: i32) -> i32 {
        let dx = self.unk_450.x - self.actor.world_pos.x;
        let dz = self.unk_450.z - self.actor.world_pos.z;
        let sp2c = (dx * dx + dz * dz).sqrt() as i32;
        let mut yaw = atan2_s(dz, dx);
        if sp2c < arg3 {
            *speed = 0.0;
            yaw = self.actor.shape_rot.y;
        }
        if self.func_80845964(env, *speed, yaw) {
            return 0;
        }
        sp2c
    }

    /// `func_80845964(play, this, NULL, speed, yaw, 2)`: the walk without a cutscene's
    /// positions. Standing still, it only plays the animation (true when it ends).
    fn func_80845964(&mut self, env: &Env, speed: f32, yaw: i16) -> bool {
        let data = env.data;
        if self.linear_velocity == 0.0 {
            return self.skel.update(data);
        }
        self.state2 |= STATE2_5;
        self.func_80841EE4(data);
        self.func_8083DF68(speed, yaw);
        if speed == 0.0 && self.linear_velocity == 0.0 {
            self.func_8083BF50(data);
        }
        false
    }

    /// `func_8083CF5C`: after an entrance, run on or stand.
    fn func_8083CF5C(&mut self, data: &GameData) {
        if self.linear_velocity != 0.0 {
            self.func_8083C858(data);
        } else {
            self.func_80839F90(data);
        }
    }

    /// `Player_StartCsAction`: with a cutscene mode pending (`unk_6AD` 3), Player's action becomes the
    /// cutscene's (`Player_Action_CsAction`), held (`PLAYER_STATE1_29`) when `Player_SetCsActionWithHaltedActors` set it.
    fn start_cs_action(&mut self, data: &GameData) -> bool {
        if self.unk_6AD == 3 {
            self.setup_action(data, Action::Cutscene, 0);
            if self.door_bg_cam_index != 0 {
                self.state1 |= STATE1_29;
            }
            self.func_80832318();
            return true;
        }
        false
    }

    /// `Player_ActionHandler_13` (interrupt 13, and the actions that check it first): with `unk_6AD` set
    /// and Link on the ground, swimming or riding, a cutscene mode takes over
    /// (`Player_StartCsAction`); else first person (`unk_6AD` 1 the look, 2 the aim) if the main
    /// camera takes its mode (`func_8083AD4C`), with `NA_SE_SY_CAMERA_ZOOM_UP`, or the error.
    /// `unk_6AD` 4 is a cutscene item: a trade item, or a bottle's contents to show (the big Poe and
    /// Ruto's letter always; a Poe to whoever wants one, any to whoever wants blue fire), is shown
    /// (`Player_Action_ExchangeItem`); a bottle's own use: a fairy let out
    /// (`Player_Action_8084EED8`), a fish, blue fire or bugs let out (`Player_Action_8084EFC0`),
    /// anything else drunk (`Player_Action_8084EAC0`); the ocarina is taken out
    /// (`Player_Action_8084E3C4`, the turn-around camera's ocarina kind, 91 when it's played to
    /// `unk_6A8`). A spell is cast (`func_8083AF44`), but Farore's Wind with its point set asks what to
    /// do with it (`Player_Action_8085063C`).
    fn action_handler_13(&mut self, env: &Env) -> bool {
        if self.unk_6AD != 0 && (self.func_808332B8() || self.grounded() || self.state1 & STATE1_23 != 0) {
            if !self.start_cs_action(env.data) {
                if self.unk_6AD == 4 {
                    let it = &env.data.items;
                    let item_action = self.item_ap;
                    let spell = Self::action_to_magic_spell(env.data, item_action);
                    if spell >= 0 {
                        if spell != 3 || env.io.borrow().save.respawn[RESPAWN_MODE_TOP].data <= 0 {
                            self.func_8083af44(env, spell);
                        } else {
                            self.setup_action(env.data, Action::FaroresWindAsk, 1);
                            self.state1 |= STATE1_28 | STATE1_29;
                            let a = self.anim(env.data, group::WAIT);
                            self.skel.play_once(env.data, a);
                            self.set_turn_around_camera(4);
                        }
                        self.func_80832224();
                        return true;
                    }
                    let sp2c = item_action - it.ap("ZELDAS_LETTER");
                    let mut sp28 = -1;
                    let shown = sp2c >= 0 || {
                        sp28 = Self::action_to_bottle(env.data, item_action) - 1;
                        (0..6).contains(&sp28)
                            && (item_action > it.ap("BOTTLE_POE")
                                || (self.target_actor.is_some()
                                    && ((item_action == it.ap("BOTTLE_POE") && self.exchange_item_id == EXCH_ITEM_BOTTLE_POE) || self.exchange_item_id == EXCH_ITEM_BOTTLE_BLUE_FIRE)))
                    };
                    if shown {
                        if env.title_card_clear {
                            self.start_exchange_item(env, sp2c, sp28);
                        }
                        return true;
                    }
                    let bottle = Self::action_to_bottle(env.data, item_action);
                    if bottle >= 0 {
                        let data = env.data;
                        if bottle == 0xC {
                            // The fairy.
                            self.setup_action_preserve_item_action(data, Action::FairyRelease, 0);
                            self.skel.play_once_set_speed(data, data.anim("link_bottle_bug_out"), 2.0 / 3.0);
                            self.set_turn_around_camera(3);
                        } else if bottle > 0 && bottle < 4 {
                            // A fish, blue fire, bugs.
                            self.setup_action_preserve_item_action(data, Action::BottleDrop, 0);
                            self.skel.play_once_set_speed(data, data.anim("link_bottle_fish_out"), 2.0 / 3.0);
                            self.set_turn_around_camera(if bottle == 1 { 1 } else { 5 });
                        } else {
                            // A potion, milk, a Poe.
                            self.setup_action_preserve_item_action(data, Action::Drink, 0);
                            let a = data.anim("link_bottle_drink_demo_start");
                            self.anim_change_once_morph_adjusted(data, a);
                            self.set_turn_around_camera(2);
                        }
                        self.state1 |= STATE1_28 | STATE1_29;
                        self.func_80832224();
                        return true;
                    }
                    self.setup_action_preserve_item_action(env.data, Action::Ocarina, 0);
                    self.skel.play_once_set_speed(env.data, env.data.anim("link_normal_okarina_start"), 2.0 / 3.0);
                    self.state2 |= STATE2_27;
                    // CAM_ITEM_TYPE_91 played to unk_6A8, else CAM_ITEM_TYPE_90.
                    self.set_turn_around_camera(if self.unk_6a8.is_some() { 91 } else { 90 });
                    if let Some(t) = self.unk_6a8 {
                        self.state2 |= STATE2_25;
                        self.play_requests.push(PlayRequest::CamViewTarget(t));
                    }
                } else if self.func_8083ad4c(env) != oot_game::camera::CAM_MODE_NORMAL as i32 {
                    if self.state1 & STATE1_23 == 0 {
                        self.setup_action(env.data, Action::FirstPerson, 1);
                        self.action_var2 = 13;
                        self.func_8083B010();
                    }
                    self.state1 |= STATE1_20;
                    self.sfx(PlayerSfx::NoPos(NA_SE_SY_CAMERA_ZOOM_UP));
                    self.zero_speed_xz();
                    return true;
                } else {
                    self.unk_6AD = 0;
                    self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
                    return false;
                }
                self.state1 |= STATE1_28 | STATE1_29;
            }
            self.func_80832224();
            return true;
        }
        false
    }

    /// `Magic_RequestChange(play, amount, type)` for Player's costs, the error with it. (The lens is
    /// off: these need the magic idle, or they fail.)
    fn magic_request_change(&mut self, env: &Env, amount: i16, ty: i16) -> bool {
        let (ok, error) = oot_game::magic::magic_request_change_silent(&mut env.io.borrow_mut().save, &mut false, &mut 0, amount, ty);
        if error {
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
        }
        ok
    }

    /// `func_8083AF44`: a spell's casting begins (`Player_Action_808507F4`, `actionVar1` 0 Farore's
    /// Wind, 1 Nayru's Love, 2 Din's Fire): `link_magic_tame` at 0.83, the cost shown on the meter
    /// (`MAGIC_CONSUME_WAIT_PREVIEW`), and the camera, Din's Fire's own one-point cutscene (1100) or
    /// the turn-around camera's.
    /// `@bug (game)`: the request's result isn't checked ("if the magic state change request fails,
    /// gSaveContext.magicTarget will never be set correctly").
    fn func_8083af44(&mut self, env: &Env, spell: i32) {
        let data = env.data;
        self.setup_action_preserve_item_action(data, Action::CastSpell, 0);
        self.action_var1 = spell as _;
        self.action_var1 -= 3;
        self.magic_request_change(env, MAGIC_SPELL_COSTS[spell as usize], oot_game::magic::MAGIC_CONSUME_WAIT_PREVIEW);
        self.skel.play_once_set_speed(data, data.anim("link_magic_tame"), 0.83);
        if spell == 5 {
            self.play_requests.push(PlayRequest::SpellCamera);
        } else {
            self.set_turn_around_camera(10);
        }
    }

    /// `Player_Action_808507F4`: casting. The wind-up (`link_magic_tame`), then the spell itself with
    /// its actor (`Player_SpawnMagicSpell`) and the magic taken (`link_magic_kaze1`, `_honoo1`,
    /// `_tamashii1`), its loop (`..2`) for 70 frames (Farore's Wind) or 10, the end (`..3`), and he
    /// stands once the meter's idle (Nayru's Love keeps it busy, and doesn't wait). Farore's Wind sets
    /// its point ten frames into its loop: `respawn[RESPAWN_MODE_TOP]` here (Player's place and the
    /// scene's temporary flags), its light starting (`data` 1), and the save's `fw`, which
    /// `@bug (game)` takes everything from `respawn[RESPAWN_MODE_DOWN]` (the last entrance or
    /// door), so a file loaded again has the point there. Din's Fire lets him go at frame 30.
    fn action_808507f4(&mut self, env: &Env) {
        use oot_game::magic::{MAGIC_STATE_CONSUME_SETUP, MAGIC_STATE_IDLE};
        // The spells' animations (D_80854A58, D_80854A64, D_80854A70) and loops (D_80854A7C). The names
        // and the order are the table's: Nayru's Love (1) has honoo's, Din's Fire (2) tamashii's.
        const D_80854A58: [&str; 3] = ["link_magic_kaze1", "link_magic_honoo1", "link_magic_tamashii1"];
        const D_80854A64: [&str; 3] = ["link_magic_kaze2", "link_magic_honoo2", "link_magic_tamashii2"];
        const D_80854A70: [&str; 3] = ["link_magic_kaze3", "link_magic_honoo3", "link_magic_tamashii3"];
        const D_80854A7C: [i32; 3] = [70, 10, 10];
        const D_80854A80: [(u16, i16); 3] = [(NA_SE_PL_SKIP, 0x800 | 20), (NA_SE_VO_LI_SWORD_N, 0x2000 | 20), (0, -(0x3000 | 26))];
        const D_80854A8C: [[(u16, i16); 2]; 3] = [
            [(0, 0x4000 | 20), (NA_SE_VO_LI_MAGIC_FROL, -(0x2000 | 30))],
            [(0, 0x4000 | 20), (NA_SE_VO_LI_MAGIC_NALE, -(0x2000 | 44))],
            [(NA_SE_VO_LI_MAGIC_ATTACK, 0x2000 | 20), (NA_SE_IT_SWORD_SWING_HARD, -(0x800 | 20))],
        ];
        let data = env.data;
        let spell = self.action_var1 as i32;
        if self.skel.update(data) {
            if spell < 0 {
                if self.item_ap == data.items.ap("NAYRUS_LOVE") || env.io.borrow().save.magic_state == MAGIC_STATE_IDLE {
                    self.func_80839FFC(data);
                    self.play_requests.push(PlayRequest::CamDone);
                }
            } else {
                let spell = spell as usize;
                if self.action_var2 == 0 {
                    self.skel.play_once_set_speed(data, data.anim(D_80854A58[spell]), 0.83);
                    self.play_requests.push(PlayRequest::SpawnMagicSpell { spell, pos: self.actor.world_pos });
                    self.state1 |= STATE1_28 | STATE1_29;
                    let mut io = env.io.borrow_mut();
                    if spell != 0 || io.save.respawn[RESPAWN_MODE_TOP].data <= 0 {
                        io.save.magic_state = MAGIC_STATE_CONSUME_SETUP;
                    }
                } else {
                    self.skel.play_loop_set_speed(data, data.anim(D_80854A64[spell]), 0.83);
                    if spell == 0 {
                        self.action_var2 = -10;
                    }
                }
                self.action_var2 += 1;
            }
        } else if self.action_var2 < 0 {
            self.action_var2 += 1;
            if self.action_var2 == 0 {
                /// `PLAYER_PARAMS(PLAYER_START_MODE_FARORES_WIND, PLAYER_START_BG_CAM_DEFAULT)`.
                const PARAMS: i16 = oot_game::farores_wind::FARORES_WIND_PLAYER_PARAMS;
                let mut io = env.io.borrow_mut();
                io.save.respawn[RESPAWN_MODE_TOP].data = 1;
                io.setup_respawn_point(RESPAWN_MODE_TOP, PARAMS, self.actor.world_pos, self.actor.shape_rot.y);
                let down = io.save.respawn[RESPAWN_MODE_DOWN];
                io.save.fw = oot_game::save::FaroresWindData {
                    set: 1,
                    pos: [down.pos.x as i32, down.pos.y as i32, down.pos.z as i32],
                    yaw: down.yaw as i32,
                    player_params: PARAMS as i32,
                    entrance_index: down.entrance_index as i32,
                    room_index: down.room_index as i32,
                    temp_swch_flags: down.temp_swch_flags as i32,
                    temp_collect_flags: down.temp_collect_flags as i32,
                };
                self.action_var2 = 2;
            }
        } else if spell >= 0 {
            let spell = spell as usize;
            if self.action_var2 == 0 {
                self.process_anim_sfx_list(&D_80854A80);
            } else if self.action_var2 == 1 {
                self.process_anim_sfx_list(&D_80854A8C[spell]);
                if spell == 2 && self.skel.on_frame(30.0) {
                    self.state1 &= !(STATE1_28 | STATE1_29);
                }
            } else {
                let var2 = self.action_var2 as i32;
                self.action_var2 += 1;
                if D_80854A7C[spell] < var2 {
                    self.skel.play_once_set_speed(data, data.anim(D_80854A70[spell]), 0.83);
                    self.current_yaw = self.actor.shape_rot.y;
                    self.action_var1 = -1;
                }
            }
        }
        self.decelerate_to_zero();
    }

    /// `Player_Action_8085063C`: Farore's Wind used with its point set: the question (text 0x3B). The
    /// first answer goes back to the point (`respawnFlag` 3, a fast white fade, the sub timer to its
    /// last second); the second lets it go (its light flies to him: `data` negative), and he stands.
    fn action_8085063c(&mut self, env: &Env) {
        self.state2 |= STATE2_5;
        self.skel.update(env.data);
        self.update_upper_body(env);
        if self.action_var2 == 0 {
            self.play_requests.push(PlayRequest::StartTextbox { text_id: 0x3B, actor: env.me });
            self.action_var2 = 1;
            return;
        }
        if env.msg_state == oot_game::message::TEXT_STATE_CLOSING {
            let mut io = env.io.borrow_mut();
            let respawn_data = io.save.respawn[RESPAWN_MODE_TOP].data;
            if env.choice_index == 0 {
                io.save.respawn_flag = 3;
                io.transition.trigger = TRANS_TRIGGER_START;
                io.transition.next_entrance_index = io.save.respawn[RESPAWN_MODE_TOP].entrance_index;
                io.transition.ty = oot_game::transition::TRANS_TYPE_FADE_WHITE_FAST;
                self.play_requests.push(PlayRequest::SubTimerToFinalSecond);
                return;
            }
            if env.choice_index == 1 {
                io.save.respawn[RESPAWN_MODE_TOP].data = -respawn_data;
                io.save.fw.set = 0;
                self.sfx(PlayerSfx::AtFaroresWind(NA_SE_PL_MAGIC_WIND_VANISH));
            }
            drop(io);
            self.func_80853080(env.data);
            self.play_requests.push(PlayRequest::CamDone);
        }
    }

    /// `Player_Action_FaroresWindArrive`: 21 frames unseen, the point's light opening
    /// (`NA_SE_PL_MAGIC_WIND_WARP`, `data` 41), then he appears 60 up in the air and hangs there
    /// (`Player_Action_8084411C`) until the light has gone.
    fn action_farores_wind_arrive(&mut self, env: &Env) {
        if self.action_var2 > 20 {
            self.hidden = false;
            self.actor.world_pos.y += 60.0;
            self.func_80837B9C(env.data);
            return;
        }
        let timer = self.action_var2;
        self.action_var2 += 1;
        if timer == 20 {
            let mut io = env.io.borrow_mut();
            let data = io.save.respawn[RESPAWN_MODE_TOP].data;
            io.save.respawn[RESPAWN_MODE_TOP].data = data.wrapping_add(1);
            drop(io);
            self.sfx(PlayerSfx::AtFaroresWind(NA_SE_PL_MAGIC_WIND_WARP));
        }
    }

    /// `func_8083C6B8`: B with a bottle in hand (`sUseHeldItem`, `Player_GetBottleHeld`) swings it
    /// (`Player_Action_SwingBottle`): the water's swing deeper than 12 (`av2.inWater`), else the
    /// land's, with the sword's swish and Link's voice. With the fishing rod it's cast
    /// (`Player_Action_80850C68`, `unk_860` 1), but in the air, near the pond's door (z over 1300)
    /// or against a wall it gives the error's sound.
    fn func_8083C6B8(&mut self, env: &Env) -> bool {
        if !self.s.use_held_item {
            return false;
        }
        let data = env.data;
        if Self::action_to_bottle(data, self.held_item_ap) >= 0 {
            self.setup_action(data, Action::SwingBottle, 0);
            if self.actor.y_dist_to_water > 12.0 {
                self.action_var2 = 1;
            }
            let a = data.anim(S_BOTTLE_SWING_INFO[self.action_var2 as usize].miss);
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
            self.play_sfx(NA_SE_IT_SWORD_SWING);
            self.play_voice_sfx(NA_SE_VO_LI_AUTO_JUMP);
            return true;
        }
        if self.held_item_ap == data.items.ap("FISHING_POLE") {
            let mut rod_check_pos = self.actor.world_pos;
            rod_check_pos.y += 50.0;
            if !self.grounded() || self.actor.world_pos.z > 1300.0 || env.col.sph_vs_first_poly(rod_check_pos, 20.0) {
                self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
                return false;
            }
            self.setup_action(data, Action::Fishing, 0);
            self.unk_860 = 1;
            self.zero_speed_xz();
            self.skel.play_once(data, data.anim("link_fishing_throw"));
            return true;
        }
        false
    }

    /// `Player_Action_80850C68`: the fishing rod's cast (`unk_860` 1), then its wait (2, which lets
    /// the A button reel), the rod turned by what the pond's owner makes of the stick (`unk_858`
    /// left and right, `unk_85C` up and down: the reel animations' frame 5 blended in). The owner
    /// ends it: `unk_860` 0 stands, 3 holds the caught fish up.
    fn action_80850c68(&mut self, env: &Env) {
        let data = env.data;
        if self.action_var2 != 0 && (self.unk_858 != 0.0 || self.unk_85c != 0.0) {
            self.skel.cur_frame += self.skel.play_speed * (oot_game::play_scene::R_UPDATE_RATE as f32 * 0.5);
            if self.skel.cur_frame >= self.skel.anim_length {
                self.skel.cur_frame -= self.skel.anim_length;
            }
            let (wait, frame) = (data.anim("link_fishing_wait"), self.skel.cur_frame);
            let x = data.anim(if self.unk_858 < 0.0 { "link_fishing_reel_left" } else { "link_fishing_reel_right" });
            self.skel.blend_to_joint(data, wait, frame, x, 5.0, self.unk_858.abs());
            let y = data.anim(if self.unk_85c < 0.0 { "link_fishing_reel_up" } else { "link_fishing_reel_down" });
            self.skel.blend_to_morph(data, wait, frame, y, 5.0, self.unk_85c.abs());
            self.skel.interp_joint_morph(0.5);
        } else if self.skel.update(data) {
            self.unk_860 = 2;
            self.skel.play_loop(data, data.anim("link_fishing_wait"));
            self.action_var2 = 1;
        }
        self.decelerate_to_zero();
        if self.unk_860 == 0 {
            self.func_80853080(data);
        } else if self.unk_860 == 3 {
            self.setup_action(data, Action::FishCaught, 0);
            self.anim_change_once_morph(data, data.anim("link_fishing_fish_catch"));
        }
    }

    /// `Player_Action_80850E84`: the caught fish held up, until the pond's owner clears `unk_860`;
    /// then the end's animation, standing.
    fn action_80850e84(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) && self.unk_860 == 0 {
            self.func_8083A098(data, data.anim("link_fishing_fish_catch_end"));
        }
    }

    /// `Player_UpdateBottleHeld`: Player's half now (the item in hand, unless emptied, and the item
    /// action), the inventory's at the request.
    fn player_update_bottle_held(&mut self, item: u8, item_action: i32) {
        let button = self.update_bottle_held(item, item_action);
        self.play_requests.push(PlayRequest::UpdateBottleItem { item, button });
    }

    /// `Player_Action_SwingBottle`: the swing (`av2.inWater` picks `sBottleSwingInfo`'s row each
    /// frame). In its active frames (from `firstActiveFrame`, `numActiveFrames` more; the scoop's
    /// sound on the first in water) an `interactRangeActor` that `sBottleCatchInfo` lists (a
    /// fairy, a fish, blue fire, bugs: what offers itself with `GI_MAX`) is caught: Player its
    /// parent, the bottle holds it (`Player_UpdateBottleHeld`), the catch's animation and the
    /// turn-around camera (`CAM_ITEM_TYPE_4`). At the animation's end its text with the item
    /// fanfare, until the text closes; with nothing caught, Link stands. The first 8 frames set
    /// `PLAYER_STATE1_SWINGING_BOTTLE`. @bug (game): a changed animation's frame 0 sets it for a
    /// frame too.
    fn action_swing_bottle(&mut self, env: &Env) {
        let data = env.data;
        let swing = &S_BOTTLE_SWING_INFO[(self.action_var2 != 0) as usize];
        self.decelerate_to_zero();
        if self.skel.update(data) {
            if self.action_var1 != 0 {
                if self.action_var2 == 0 {
                    let text = S_BOTTLE_CATCH_INFO[self.action_var1 as usize - 1].3;
                    self.play_requests.push(PlayRequest::StartTextbox { text_id: text, actor: env.me });
                    self.play_requests.push(PlayRequest::Audio(PlayerAudio::PlayFanfare(oot_game::audio::NA_BGM_ITEM_GET | 0x900)));
                    self.action_var2 = 1;
                } else if env.msg_state == oot_game::message::TEXT_STATE_CLOSING {
                    self.action_var1 = 0;
                    self.play_requests.push(PlayRequest::CamDone);
                }
            } else {
                self.func_8083C0E8(data);
            }
        } else if self.action_var1 == 0 {
            // s32 activeFrame = curFrame - firstActiveFrame: truncated.
            let active = (self.skel.cur_frame - swing.first_active as f32) as i32;
            if active >= 0 && active <= swing.num_active as i32 {
                if self.action_var2 != 0 && active == 0 {
                    self.play_sfx(NA_SE_IT_SCOOP_UP_WATER);
                }
                if let Some(ih) = self.interact_range_actor
                    && let Some(id) = env.target(ih).map(|a| a.id)
                    && let Some(i) = S_BOTTLE_CATCH_INFO.iter().position(|c| c.0 == id)
                {
                    let (_, item, item_action, _) = S_BOTTLE_CATCH_INFO[i];
                    self.action_var1 = i as i8 + 1;
                    self.action_var2 = 0;
                    self.state1 |= STATE1_28 | STATE1_29;
                    self.play_requests.push(PlayRequest::SetParent(ih));
                    self.player_update_bottle_held(item, item_action.abs());
                    let a = data.anim(swing.catch);
                    self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
                    self.set_turn_around_camera(4);
                }
            }
        }
        if self.skel.cur_frame <= 7.0 {
            self.state1 |= STATE1_1;
        }
    }

    /// `Player_Action_8084EAC0`: drinking. At the start animation's end what it does (`D_808549FC`
    /// by the potion: red 0x140 health, blue 0x140 and `Magic_Fill`, green `Magic_Fill`, milk 0x50;
    /// a Poe by `Rand_S16Offset(-1, 3)`: -1 a quarter heart off (but at a heart or less: 3), 0 as 3,
    /// else that many hearts) and the drink's loop; once the hearts have counted in and the meter
    /// isn't filling, the end (`link_bottle_drink_demo_end`), the bottle emptied (half the milk);
    /// the drink's voice meanwhile, the breath on frame 29 of the end. At its end, Link stands.
    fn action_8084eac0(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            if self.action_var2 == 0 {
                if self.item_ap == data.items.ap("BOTTLE_POE") {
                    let mut io = env.io.borrow_mut();
                    let mut rand = io.rand.s16_offset(-1, 3) as i32;
                    if rand == 0 {
                        rand = 3;
                    }
                    if rand < 0 && io.save.health <= 0x10 {
                        rand = 3;
                    }
                    if rand < 0 {
                        drop(io);
                        self.play_requests.push(PlayRequest::HealthChangeBy(-0x10));
                    } else {
                        io.save.health_accumulator = (rand * 0x10) as i16;
                    }
                } else {
                    // D_808549FC, by itemAction - PLAYER_IA_BOTTLE_POTION_RED.
                    const D_808549FC: [u8; 5] = [0x01, 0x03, 0x02, 0x04, 0x04];
                    let sp28 = D_808549FC[(self.item_ap - data.items.ap("BOTTLE_POTION_RED")) as usize];
                    let mut io = env.io.borrow_mut();
                    if sp28 & 1 != 0 {
                        io.save.health_accumulator = 0x140;
                    }
                    if sp28 & 2 != 0 {
                        oot_game::magic::magic_fill(&mut io.save);
                    }
                    if sp28 & 4 != 0 {
                        io.save.health_accumulator = 0x50;
                    }
                }
                let a = data.anim("link_bottle_drink_demo_wait");
                self.skel.play_loop_set_speed(data, a, 2.0 / 3.0);
                self.action_var2 = 1;
            } else {
                self.func_8083C0E8(data);
                self.play_requests.push(PlayRequest::CamDone);
            }
        } else if self.action_var2 == 1 {
            let (accumulator, magic_state) = {
                let io = env.io.borrow();
                (io.save.health_accumulator, io.save.magic_state)
            };
            if accumulator == 0 && magic_state != oot_game::magic::MAGIC_STATE_FILL {
                let a = data.anim("link_bottle_drink_demo_end");
                self.anim_change_once_morph_adjusted(data, a);
                self.action_var2 = 2;
                self.player_update_bottle_held(oot_game::item::ITEM_BOTTLE_EMPTY, data.items.ap("BOTTLE"));
            }
            self.play_voice_sfx(NA_SE_VO_LI_DRINK - SFX_FLAG);
        } else if self.action_var2 == 2 && self.skel.on_frame(29.0) {
            self.play_voice_sfx(NA_SE_VO_LI_BREATH_DRINK);
        }
    }

    /// `Player_AnimChangeOnceMorphAdjusted`: the animation once at 2/3, from frame 0, a 6-frame morph.
    fn anim_change_once_morph_adjusted(&mut self, data: &GameData, anim: AnimId) {
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, 2.0 / 3.0, 0.0, last, ANIMMODE_ONCE, -6.0);
    }

    /// `Player_Action_8084EED8`: a fairy let out: on frame 37 it comes out of the bottle (by the
    /// left hand, 5 ahead: `D_80854A1C`, `FAIRY_REVIVE_BOTTLE`), the bottle empty, the cap's and the
    /// fairy's sounds; on 47, 0x140 health to count in. At the end, Link stands.
    fn action_8084eed8(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            self.func_8083C0E8(data);
            self.play_requests.push(PlayRequest::CamDone);
            return;
        }
        if self.skel.on_frame(37.0) {
            // Player_SpawnFairy: Player_GetRelativePosition(this, &leftHandPos, &D_80854A1C).
            let pos = self.get_relative_position(self.left_hand_pos, Vec3::new(0.0, 0.0, 5.0));
            self.play_requests.push(PlayRequest::SpawnBottleFairy(pos));
            self.player_update_bottle_held(oot_game::item::ITEM_BOTTLE_EMPTY, data.items.ap("BOTTLE"));
            self.play_sfx(NA_SE_EV_BOTTLE_CAP_OPEN);
            self.play_sfx(NA_SE_EV_FIATY_HEAL - SFX_FLAG);
        } else if self.skel.on_frame(47.0) {
            env.io.borrow_mut().save.health_accumulator = 0x140;
        }
    }

    /// `Player_Action_8084EFC0`: a fish, blue fire or bugs let out (`D_80854A28` by the bottle): on
    /// frame 76 it's spawned 5 ahead of the left hand, pitched 0x4000, turned with Link, and the
    /// bottle is empty; before, the voice on 38 and the cap on 40 (`D_80854A34`). At the end, Link
    /// stands. While it plays with the fish, `Player_IsDroppingFish` (Lord Jabu-Jabu's wait).
    fn action_8084efc0(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.skel.update(data) {
            self.func_8083C0E8(data);
            self.play_requests.push(PlayRequest::CamDone);
        } else if self.skel.on_frame(76.0) {
            let (id, params) = D_80854A28[(self.item_ap - data.items.ap("BOTTLE_FISH")) as usize];
            let yaw = self.actor.shape_rot.y;
            let pos = Vec3::new(sin_s(yaw) * 5.0 + self.left_hand_pos.x, self.left_hand_pos.y, cos_s(yaw) * 5.0 + self.left_hand_pos.z);
            self.play_requests.push(PlayRequest::SpawnBottleDrop { id, pos, rot: [0x4000, yaw, 0], params });
            self.player_update_bottle_held(oot_game::item::ITEM_BOTTLE_EMPTY, data.items.ap("BOTTLE"));
        } else {
            self.process_anim_sfx_list(env.audio.player_anim_sfx("D_80854A34"));
        }
    }

    /// `Player_ActionToBottle`: the bottle's index (0 the empty one, to 12 the fairy), else -1.
    fn action_to_bottle(data: &GameData, item_action: i32) -> i32 {
        let bottle = item_action - data.items.ap("BOTTLE");
        if (0..13).contains(&bottle) { bottle } else { -1 }
    }

    /// `Player_SetupActionPreserveItemAction`: `Player_SetupAction` with the item in hand kept
    /// (`itemAction` set to `heldItemAction` over the call, so `func_8008EC70` doesn't run), then
    /// the item's models (`Player_SetModels`).
    fn setup_action_preserve_item_action(&mut self, data: &GameData, action: Action, flags: i32) {
        if self.item_ap >= 0 {
            let saved = self.item_ap;
            self.item_ap = self.held_item_ap;
            self.setup_action(data, action, flags);
            self.item_ap = saved;
            self.models_group = Some(self.action_to_model_group(data, self.item_ap));
            self.left_hand_dlists = None;
        }
    }

    /// `Player_ActionHandler_13`'s showing of an item (`sp2C` the trade item's index from Zelda's
    /// letter, else `sp28` the bottle's less one): the item's object loads (`func_8083AE40`: the pack
    /// has every get-item model), Link talks (`PLAYER_STATE1_TALKING`, held); to the actor offering a
    /// talk for it (or wanting blue fire, or a Poe for a big Poe; the bean only for the bean) it's
    /// handed over, the actor's talk accepted (a bean first waits over its soil); else Link reads
    /// Ruto's letter (0x4005) or looks at the item (0xCF) with the turn-around camera.
    fn start_exchange_item(&mut self, env: &Env, sp2c: i32, sp28: i32) {
        let data = env.data;
        let it = &data.items;
        let item_action = self.item_ap;
        self.setup_action_preserve_item_action(data, Action::ExchangeItem, 0);
        self.state1 |= STATE1_6 | STATE1_28 | STATE1_29;
        let exch = if sp2c >= 0 { sp2c + 1 } else { sp28 + 0x18 } as u8;
        let talk_actor = self.target_actor;
        let x = self.exchange_item_id;
        let wanted = talk_actor.is_some()
            && (x == exch || x == EXCH_ITEM_BOTTLE_BLUE_FIRE || (x == EXCH_ITEM_BOTTLE_POE && item_action == it.ap("BOTTLE_BIG_POE")) || (x == EXCH_ITEM_MAGIC_BEAN && item_action == it.ap("BOTTLE_BUG")))
            && (x != EXCH_ITEM_MAGIC_BEAN || item_action == it.ap("MAGIC_BEAN"));
        if wanted {
            if x == EXCH_ITEM_MAGIC_BEAN {
                self.change_ammo(env, oot_game::item::ITEM_MAGIC_BEAN, -1);
                self.setup_action_preserve_item_action(data, Action::BeanCheckWait, 0);
                self.state1 |= STATE1_29;
                self.action_var2 = 0x50;
                self.action_var1 = -1;
            }
            if let Some(t) = talk_actor {
                self.play_requests.push(PlayRequest::TalkRequest(t));
            }
            self.focus_actor = talk_actor;
        } else if exch == EXCH_ITEM_BOTTLE_RUTOS_LETTER {
            self.action_var1 = 1;
            self.actor.text_id = 0x4005;
            self.set_turn_around_camera(1);
        } else {
            self.action_var1 = 2;
            self.actor.text_id = 0xCF;
            self.set_turn_around_camera(4);
        }
        self.actor.flags |= ACTOR_FLAG_TALK;
        self.exchange_item_id = exch;
        if self.action_var1 < 0 {
            let a = self.anim(data, group::CHECK);
            self.anim_change_once_morph(data, a);
        } else {
            // D_80854548: the hand over, Ruto's letter read, the item taken out.
            const D_80854548: [&str; 3] = ["link_normal_give_other", "link_bottle_read", "link_normal_take_out"];
            self.skel.play_once(data, data.anim(D_80854548[self.action_var1 as usize]));
        }
        self.func_80832224();
    }

    /// `Player_Action_ExchangeItem`: at the animation's end, the item held up (`unk_862`, the trade
    /// items only) and Player's text (`textId`, which the actor set when it took the talk), the
    /// Cucco's crow; when the text closes, Link stands (after rolling Ruto's letter up), the camera
    /// told it's over. With nothing to show (`EXCH_ITEM_NONE`), a talk with the actor. Facing the
    /// actor the item went to.
    fn action_exchange_item(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        if self.skel.update(data) {
            if self.action_var2 < 0 {
                self.func_8083C0E8(data);
            } else if self.exchange_item_id == oot_game::npc::EXCH_ITEM_NONE {
                self.unk_862 = 0;
                if let Some(t) = self.target_actor {
                    let text_id = env.actors.actor(t).map_or(0, |a| a.text_id);
                    if text_id != 0xFFFF {
                        self.actor.flags |= ACTOR_FLAG_TALK;
                    }
                    self.start_talking(env, t, text_id);
                }
            } else {
                let gi = D_80854528[self.exchange_item_id as usize - 1];
                if self.item_ap >= data.items.ap("ZELDAS_LETTER")
                    && let Some(e) = env.items.get_item(gi)
                {
                    self.unk_862 = (e.gi as i16).abs();
                }
                if self.action_var2 == 0 {
                    self.play_requests.push(PlayRequest::StartTextbox { text_id: self.actor.text_id, actor: env.me });
                    if self.item_ap == data.items.ap("CHICKEN") || self.item_ap == data.items.ap("POCKET_CUCCO") {
                        self.sfx(PlayerSfx::Actor(oot_game::audio::sfx::NA_SE_EV_CHICKEN_CRY_M));
                    }
                    self.action_var2 = 1;
                } else if env.msg_state == oot_game::message::TEXT_STATE_CLOSING {
                    self.actor.flags &= !ACTOR_FLAG_TALK;
                    self.unk_862 = 0;
                    if self.action_var1 == 1 {
                        self.skel.play_once(data, data.anim("link_bottle_read_end"));
                        self.action_var2 = -1;
                    } else {
                        self.func_8083C0E8(data);
                    }
                    self.play_requests.push(PlayRequest::CamDone);
                }
            }
        } else if self.action_var2 >= 0 {
            // D_80854A3C: NA_SE_PL_PUT_OUT_ITEM, -ANIMSFX_DATA(ANIMSFX_TYPE_GENERAL, 30).
            self.process_anim_sfx_list(&[(NA_SE_PL_PUT_OUT_ITEM, -(0x800 | 30))]);
        }
        if self.action_var1 == 0 && self.focus_actor.is_some() {
            let y = self.func_8083DB98(env, false);
            self.current_yaw = y;
            self.actor.shape_rot.y = y;
        }
    }

    /// `Player_Action_8084279C`: the bean held over its soil (`check_wait`) for `actionVar2` frames,
    /// then another item's use or `check_end`; the talk and the camera done.
    fn action_8084279c(&mut self, env: &Env) {
        let data = env.data;
        // func_80832CB0.
        if self.skel.update(data) {
            let a = self.anim(data, group::CHECK_WAIT);
            self.skel.play_loop(data, a);
        }
        self.action_var2 -= 1;
        if self.action_var2 == 0 {
            if !self.action_handler_13(env) {
                let a = self.anim(data, group::CHECK_END);
                self.func_8083A098(data, a);
            }
            self.actor.flags &= !ACTOR_FLAG_TALK;
            self.play_requests.push(PlayRequest::CamDone);
        }
    }

    /// `Player_ActionHandler_0` (interrupt 0): a cutscene mode (or an item) waiting (`unk_6AD`) takes
    /// over through `Player_ActionHandler_13`; a target Navi would talk about sets `PLAYER_STATE2_21`;
    /// else C-Up looks in first person (`func_8083B8F4`), or gives the error where it can't (not
    /// in the shops' and houses' fixed views).
    fn action_handler_0(&mut self, env: &Env) -> bool {
        if self.unk_6AD != 0 {
            self.action_handler_13(env);
            return true;
        }
        if self.focus_actor.and_then(|h| env.target(h)).is_some_and(can_talk_with_c_up) {
            self.state2 |= STATE2_21;
        } else if self.navi_text_id == 0
            && !self.check_hostile_lock_on()
            && self.input.press.held(eng_input::pad::BTN_CUP)
            && env.scene_cam_type != oot_game::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT
            && env.scene_cam_type != oot_game::scene::SCENE_CAM_TYPE_FIXED_TOGGLE_VIEWPOINT
            && !self.func_8083b8f4(env)
        {
            self.sfx(PlayerSfx::NoPos(NA_SE_SY_ERROR));
        }
        false
    }

    /// `Player_SetCsActionWithHaltedActors` on Player itself (`z_actor.c`): `csMode`, no actor, `doorBgCamIndex` 1.
    fn set_cs_action_with_halted_actors(&mut self, cs_mode: u8) {
        self.cs_mode = cs_mode;
        self.cs_actor = None;
        self.door_bg_cam_index = 1;
    }

    /// `Player_Action_CsAction`: the cutscene action. A new `csMode` runs its start (`D_80854B18`), and
    /// every frame its update (`D_80854E50`).
    fn action_cs_action(&mut self, env: &Env) {
        if self.cs_mode != self.prev_cs_mode {
            self.s.d_80858aa0 = self.skel.move_flags as i32;
            self.finish_anim_movement();
            self.prev_cs_mode = self.cs_mode;
            log::debug!("DEMO MODE={}", self.cs_mode);
            self.func_80852C0C(env.data, self.cs_mode);
            let m = self.cs_mode;
            self.func_80852B4C(env, None, m, true);
        }
        let m = self.cs_mode;
        self.func_80852B4C(env, None, m, false);
    }

    /// `func_80852B4C` with `D_80854B18[mode]` (`start`) or `D_80854E50[mode]` (the pack's
    /// `GameData::cs_mode_starts`, `cs_mode_updates`): a type's handler (`D_80854AA4`) with the
    /// entry's animation or sound table, or the entry's function.
    fn func_80852B4C(&mut self, env: &Env, cue: Option<CsCmdActorCue>, mode: u8, start: bool) {
        let tab = if start { &env.data.cs_mode_starts } else { &env.data.cs_mode_updates };
        match tab.get(mode as usize).cloned() {
            Some(e) if e.ty > 0 => self.cs_mode_type(env, &e),
            Some(e) if e.ty < 0 => self.cs_mode_func(env, cue, &e.name),
            Some(_) => {}
            None => self.note(format!("cutscene mode {mode} past the tables")),
        }
        if self.s.d_80858aa0 & 4 != 0 && self.skel.move_flags & 4 == 0 {
            self.skel.morph[0][1] = (self.skel.morph[0][1] as f32 / self.age.translation_scale) as i16;
            self.s.d_80858aa0 = 0;
        }
    }

    /// `D_80854AA4[type](play, this, ptr)`: the cutscene modes' typed handlers.
    fn cs_mode_type(&mut self, env: &Env, e: &oot_game::data::CsModeEntry) {
        let data = env.data;
        let a = match e.anim {
            Some(a) => a,
            // Types 1, 11 and 18 take no animation.
            None if matches!(e.ty, 1 | 11 | 18) => 0,
            None => {
                self.note(format!("cutscene mode type {} without an animation", e.ty));
                return;
            }
        };
        match e.ty {
            // func_80851008.
            1 => self.zero_speed_xz(),
            // func_80851030: Player_AnimChangeOnceMorphZeroRootYawSpeed.
            2 => self.anim_change_once_morph_zero_root_yaw_speed(data, a),
            // func_80851094: Player_AnimChangeOnceMorphAdjustedZeroRootYawSpeed.
            3 => self.anim_change_once_morph_adjusted_zero_root_yaw_speed(data, a),
            // func_808510B4: Player_AnimChangeLoopMorphAdjustedZeroRootYawSpeed.
            4 => self.anim_change_loop_morph_adjusted_zero_root_yaw_speed(data, a),
            // func_808510D4: Player_AnimReplaceNormalPlayOnceAdjusted (Player_AnimReplacePlayOnceAdjusted(play, this, anim, 0x1C)).
            5 => self.anim_replace_play_once_adjusted(data, a, 0x1C),
            // func_808510F4: Player_AnimReplacePlayOnce(play, this, anim, 0x9C).
            6 => self.anim_replace_play_once(data, a, 0x9C),
            // func_80851114: Player_AnimReplaceNormalPlayLoopAdjusted (Player_AnimReplacePlayLoopAdjusted(play, this, anim, 0x1C)).
            7 => self.anim_replace_play_loop_adjusted(data, a, 0x1C),
            // func_80851134: Player_AnimReplacePlayLoop(play, this, anim, 0x9C).
            8 => self.anim_replace_play_loop(data, a, 0x9C),
            // func_80851154: Player_AnimPlayOnce (LinkAnimation_PlayOnce).
            9 => self.skel.play_once(data, a),
            // func_80851174: Player_AnimPlayLoop (LinkAnimation_PlayLoop).
            10 => self.skel.play_loop(data, a),
            // func_808511D4: LinkAnimation_Update.
            11 => {
                self.skel.update(data);
            }
            // func_808511FC: at the animation's end, Player_AnimChangeLoopMorphAdjustedZeroRootYawSpeed, av2.actionVar2 1.
            12 => {
                if self.skel.update(data) {
                    self.anim_change_loop_morph_adjusted_zero_root_yaw_speed(data, a);
                    self.action_var2 = 1;
                }
            }
            // func_80851294: at the end, Player_AnimReplaceNormalPlayLoopAdjusted, av2.actionVar2 1.
            13 => self.func_80851294(data, a),
            // func_80851050: Player_ZeroRootLimbYaw, Player_AnimChangeFreeze, Player_ZeroSpeedXZ.
            14 => {
                self.zero_root_limb_yaw();
                self.skel.change(data, a, 1.0, 0.0, 0.0, ANIMMODE_ONCE, 0.0);
                self.zero_speed_xz();
            }
            // func_80851194: Player_AnimPlayOnceAdjusted (LinkAnimation_PlayOnceSetSpeed 2/3).
            15 => self.skel.play_once_set_speed(data, a, 2.0 / 3.0),
            // func_808511B4: Player_AnimPlayLoopAdjusted (LinkAnimation_PlayLoopSetSpeed 2/3).
            16 => self.skel.play_loop_set_speed(data, a, 2.0 / 3.0),
            // func_80851248: at the end, Player_FinishAnimMovement and Player_AnimPlayLoopAdjusted.
            17 => {
                if self.skel.update(data) {
                    self.finish_anim_movement();
                    self.skel.play_loop_set_speed(data, a, 2.0 / 3.0);
                }
            }
            // func_808512E0: LinkAnimation_Update and the sound table.
            18 => {
                self.skel.update(data);
                let t = env.audio.player_anim_sfx(&e.name).to_vec();
                self.process_anim_sfx_list(&t);
            }
            t => self.note(format!("cutscene mode type {t}")),
        }
    }

    /// `Player_AnimChangeOnceMorphAdjustedZeroRootYawSpeed`: the animation once at 2/3, from its last frame's morph, standing.
    fn anim_change_once_morph_adjusted_zero_root_yaw_speed(&mut self, data: &GameData, anim: AnimId) {
        self.zero_root_limb_yaw();
        let last = data.anims[anim].last_frame();
        self.skel.change(data, anim, 2.0 / 3.0, 0.0, last, ANIMMODE_ONCE, -8.0);
        self.zero_speed_xz();
    }

    /// `Player_AnimChangeLoopMorphAdjustedZeroRootYawSpeed`: the animation looped at 2/3, standing.
    fn anim_change_loop_morph_adjusted_zero_root_yaw_speed(&mut self, data: &GameData, anim: AnimId) {
        self.zero_root_limb_yaw();
        self.skel.change(data, anim, 2.0 / 3.0, 0.0, 0.0, ANIMMODE_LOOP, -8.0);
        self.zero_speed_xz();
    }

    /// `Player_AnimReplacePlayOnceAdjusted`: `Player_AnimReplacePlayOnceSetSpeed` at 2/3: the animation once with `moveFlags`.
    fn anim_replace_play_once_adjusted(&mut self, data: &GameData, anim: AnimId, flags: u16) {
        self.skel.play_once_set_speed(data, anim, 2.0 / 3.0);
        self.start_anim_movement(flags);
    }

    /// `Player_AnimReplacePlayLoopAdjusted`: `Player_AnimReplacePlayLoopSetSpeed` at 2/3: the animation looped with `moveFlags`.
    fn anim_replace_play_loop_adjusted(&mut self, data: &GameData, anim: AnimId, flags: u16) {
        self.skel.play_loop_set_speed(data, anim, 2.0 / 3.0);
        self.start_anim_movement(flags);
    }

    /// `func_80851294`: at the animation's end, `Player_AnimReplaceNormalPlayLoopAdjusted`, `av2.actionVar2` 1.
    fn func_80851294(&mut self, data: &GameData, anim: AnimId) {
        if self.skel.update(data) {
            self.anim_replace_play_loop_adjusted(data, anim, 0x1C);
            self.action_var2 = 1;
        }
    }

    /// `func_80851F14`: at the animation's end the next one looped at 2/3; before it, its
    /// sounds.
    fn func_80851F14(&mut self, env: &Env, anim: AnimId, table: &str) {
        let data = env.data;
        if self.skel.update(data) {
            self.skel.play_loop_set_speed(data, anim, 2.0 / 3.0);
            self.action_var2 = 1;
        } else if self.action_var2 == 0 {
            let t = env.audio.player_anim_sfx(table).to_vec();
            self.process_anim_sfx_list(&t);
        }
    }

    /// `func_80852414`: `func_80851294`, and until its end, the sounds.
    fn func_80852414(&mut self, env: &Env, anim: AnimId, table: &str) {
        self.func_80851294(env.data, anim);
        if self.action_var2 == 0 {
            let t = env.audio.player_anim_sfx(table).to_vec();
            self.process_anim_sfx_list(&t);
        }
    }

    /// `func_808520BC`: Link along the cue, from its start to its end by the script's frame.
    fn func_808520BC(&mut self, env: &Env, cue: &CsCmdActorCue) {
        let start = Vec3::new(cue.start_pos.x as f32, cue.start_pos.y as f32, cue.start_pos.z as f32);
        let dist = Vec3::new(cue.end_pos.x as f32, cue.end_pos.y as f32, cue.end_pos.z as f32) - start;
        let sp4 = (env.cs_frames as i32 - cue.start_frame as i32) as f32 / (cue.end_frame as i32 - cue.start_frame as i32) as f32;
        self.actor.world_pos = dist * sp4 + start;
    }

    /// The cutscene modes' functions (`struct_80854B18`'s `func`), by name.
    fn cs_mode_func(&mut self, env: &Env, cue: Option<CsCmdActorCue>, name: &str) {
        let data = env.data;
        match name {
            "func_808515A4" => self.func_808515A4(env),
            "func_80851368" => self.func_80851368(data),
            "func_808513BC" => self.func_808513BC(env),
            "func_808514C0" => self.func_808514C0(env),
            "func_8085157C" | "func_80852234" => {
                self.skel.update(data);
            }
            "func_80851998" => self.func_80851998(env, cue),
            "func_808519C0" => self.func_808519C0(env, cue),
            "func_80852C50" => self.func_80852C50(env),
            "func_80852944" => self.func_80852944(env),
            "func_80851688" => self.func_80851688(env),
            "func_80851750" => {
                self.skel.update(data);
                let t = env.audio.player_anim_sfx("D_80855188").to_vec();
                self.process_anim_sfx_list(&t);
            }
            "func_80851788" => {
                // Walking to unk_450 (func_80851828 after it).
                self.state1 &= !STATE1_25;
                // Math_Vec3f_Yaw.
                let yaw = vec3f_yaw(self.actor.world_pos, self.unk_450);
                self.current_yaw = yaw;
                self.actor.shape_rot.y = yaw;
                self.actor.world_rot.y = yaw;
                if self.linear_velocity <= 0.0 {
                    self.linear_velocity = 0.1;
                } else if self.linear_velocity > 2.5 {
                    self.linear_velocity = 2.5;
                }
            }
            "func_80851828" => {
                let mut sp1c = 2.5;
                self.func_80845BA0(env, &mut sp1c, 10);
                // SCENE_JABU_JABU_BOSS (Jabu-Jabu's boss room): wait on the message box.
                if env.scene_id == 0x12 {
                    let none = env.msg_state == oot_game::message::TEXT_STATE_NONE;
                    if (self.action_var2 == 0 && none) || (self.action_var2 != 0 && !none) {
                        return;
                    }
                }
                self.action_var2 += 1;
                if self.action_var2 > 20 {
                    self.cs_mode = 0xB;
                }
            }
            "func_808518DC" => self.func_8083CEAC(data),
            "func_8085190C" => {
                self.func_80851314(env);
                if self.action_var2 != 0 {
                    if self.skel.update(data) {
                        let a = self.func_808334E4(data);
                        self.skel.play_loop(data, a);
                        self.action_var2 = 0;
                    }
                    self.func_80833C3C();
                } else {
                    self.func_808401B0(data);
                }
            }
            "func_808519EC" => {
                // sPedestalPos, facing -z, the age's timeTravelStartAnim at 2/3, moveFlags 0x28F.
                self.actor.world_pos = Vec3::new(-1.0, 70.0, 20.0);
                self.actor.shape_rot.y = i16::MIN;
                let a = self.age.climb.time_travel_start_anim;
                self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
                self.start_anim_movement(0x28F);
            }
            // Mode 18 (the pedestal): the pull or the putting back. On the adult's frame 70 or the
            // child's 87 the sword is let go of or taken (interactRangeActor's parent Player, so
            // Bg_Toki_Swd draws it or stops), the left hand changes (leftHandDLists:
            // gPlayerLeftHandClosedDLs for the adult, gPlayerLeftHandBgsDLs for the child holding
            // it), and D_808551A4's sounds play (the sword stuck in for the adult; drawn out with a
            // cry for the child); else the adult's cry on frame 66, and the child's steps
            // (D_808551AC, PAL 1.0 and later).
            "func_80851A50" => {
                self.skel.update(data);
                if (self.adult && self.skel.on_frame(70.0)) || (!self.adult && self.skel.on_frame(87.0)) {
                    use oot_game::audio::sfx::{NA_SE_IT_SWORD_PUTAWAY_STN, NA_SE_IT_SWORD_STICK_STN};
                    // D_808551A4[linkAge]: { sfx, voice }, adult first.
                    let (sfx, voice) = if self.adult { (NA_SE_IT_SWORD_PUTAWAY_STN, 0) } else { (NA_SE_IT_SWORD_STICK_STN, NA_SE_VO_LI_SWORD_N) };
                    if let Some(h) = self.interact_range_actor {
                        self.play_requests.push(PlayRequest::SetParent(h));
                    }
                    self.left_hand_dlists = Some(if !self.adult { LeftHandDLists::Bgs } else { LeftHandDLists::Closed });
                    self.play_sfx(sfx);
                    if !self.adult {
                        self.play_voice_sfx(voice);
                    }
                } else if self.adult {
                    if self.skel.on_frame(66.0) {
                        self.play_voice_sfx(NA_SE_VO_LI_SWORD_L);
                    }
                } else {
                    let t = env.audio.player_anim_sfx("D_808551AC").to_vec();
                    self.process_anim_sfx_list(&t);
                }
            }
            // Mode 30: the sword drawn on frame 6 (Player_PutSwordInHand, silently), else
            // D_808551B8's sound (NA_SE_IT_SWORD_PICKOUT on frame 12).
            "func_80851D80" => {
                self.skel.update(data);
                if self.skel.on_frame(6.0) {
                    self.put_sword_in_hand(data, false);
                } else {
                    let t = env.audio.player_anim_sfx("D_808551B8").to_vec();
                    self.process_anim_sfx_list(&t);
                }
            }
            "func_80851B90" => {
                let a = data.anim("link_demo_warp");
                self.skel.change(data, a, -(2.0 / 3.0), 12.0, 12.0, ANIMMODE_ONCE, 0.0);
            }
            "func_80851BE8" => {
                self.skel.update(data);
                self.action_var2 += 1;
                if self.action_var2 >= 180 {
                    if self.action_var2 == 180 {
                        let a = data.anim("link_okarina_warp_goal");
                        let last = data.anims[a].last_frame();
                        self.skel.change(data, a, 2.0 / 3.0, 10.0, last, ANIMMODE_ONCE, -8.0);
                    }
                    let t = env.audio.player_anim_sfx("D_808551B4").to_vec();
                    self.process_anim_sfx_list(&t);
                }
            }
            // The Fairy Ocarina taken out (the Lost Woods' bridge): the start of the ocarina's
            // animation, the ocarina as the item (func_8084B498: the Fairy Ocarina if owned, else
            // the Ocarina of Time) and in hand (Player_SetModels with its group; modelGroup kept).
            "func_80851D2C" => {
                self.anim_change_once_morph_adjusted_zero_root_yaw_speed(data, data.anim("link_normal_okarina_start"));
                let fairy = env.io.borrow().save.inv_content(oot_game::item::ITEM_OCARINA_FAIRY) == oot_game::item::ITEM_OCARINA_FAIRY;
                self.item_ap = if fairy { data.items.ap("OCARINA_FAIRY") } else { data.items.ap("OCARINA_OF_TIME") };
                self.models_group = Some(self.action_to_model_group(data, self.item_ap));
                self.left_hand_dlists = None;
            }
            // The ocarina held up (D_80855208[linkAge]: gPlayerAnim_L_okarina_get an adult's, om_get
            // a child's, LINK_AGE_ADULT being 0), from the second frame with sparkles about the right
            // hand (rightHandType RH_FF: the shield's matrix kept for them).
            "func_808526EC" => {
                let a = if self.adult { data.anim("L_okarina_get") } else { data.anim("om_get") };
                self.func_80851294(data, a);
                if !self.right_hand_ff {
                    self.right_hand_ff = true;
                    return;
                }
                // D_80855210: the middle and the spread of the sparkles in the hand's space.
                let (at, spread) = if self.adult { (Vec3::new(-200.0, 700.0, 100.0), Vec3::new(800.0, 600.0, 800.0)) } else { (Vec3::new(-200.0, 500.0, 0.0), Vec3::new(600.0, 400.0, 600.0)) };
                let mut io = env.io.borrow_mut();
                let mut ss = io.ss();
                let r = &mut ss.rand;
                let p = at + Vec3::new(r.centered_float(spread.x), r.centered_float(spread.y), r.centered_float(spread.z));
                ss.kirakira_spawn_dispersed(self.shield_mf.transform_point3(p), Vec3::ZERO, Vec3::ZERO, [255, 255, 255, 0], [0, 128, 128, 0], 600, -10);
            }
            "func_80851CA4" => {
                if self.skel.update(data) && self.action_var2 == 0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    self.skel.play_once(data, data.anim("link_normal_back_downB"));
                    self.action_var2 = 1;
                }
                if self.action_var2 != 0 {
                    self.decelerate_to_zero();
                }
            }
            "func_80851DEC" | "func_80851E28" => {
                // Math_StepToS(&this->actor.shape.face, 0 or 2, 1).
                self.skel.update(data);
                let target = if name == "func_80851DEC" { 0 } else { 2 };
                if self.face < target {
                    self.face += 1;
                } else if self.face > target {
                    self.face -= 1;
                }
            }
            "func_80851E64" => self.anim_replace_play_once_adjusted(data, data.anim("link_swimer_swim_get"), 0x98),
            "func_80851E90" => self.func_80851E90(data),
            "func_80851ECC" => self.func_80851ECC(data),
            "func_80851F84" => self.func_80851F84(data),
            "func_80851FB0" => self.func_80851FB0(env),
            "func_80852048" => {
                self.skel.update(data);
                let t = env.audio.player_anim_sfx("D_808551C8").to_vec();
                self.process_anim_sfx_list(&t);
            }
            "func_80852080" => {
                self.anim_replace_play_once_adjusted(data, data.anim("clink_demo_futtobi"), 0x9D);
                self.play_voice_sfx(NA_SE_VO_LI_FALL_L);
            }
            "func_80852174" => {
                if let Some(c) = cue {
                    self.func_808520BC(env, &c);
                }
                self.skel.update(data);
                let t = env.audio.player_anim_sfx("D_808551D8").to_vec();
                self.process_anim_sfx_list(&t);
            }
            "func_808521B8" => {
                if let Some(c) = cue {
                    self.func_808520BC(env, &c);
                }
                self.skel.update(data);
            }
            "func_808521F4" => {
                let a = self.anim(data, 44);
                self.anim_change_once_morph(data, a);
                self.zero_speed_xz();
            }
            "func_8085225C" => self.start_anim_movement(0x98),
            // func_80852280: actor.draw = Player_Draw.
            "func_80852280" => self.hidden = false,
            "func_80852544" | "func_80852554" => {}
            // PLAYER_CSACTION_50: stepping back, the sword drawn on frame 10.
            "func_80852298" => {
                if self.skel.update(data) {
                    self.anim_replace_play_loop_adjusted(data, data.anim("clink_demo_koutai_wait"), 0x1C);
                    self.action_var2 = 1;
                } else if self.action_var2 == 0 && self.skel.on_frame(10.0) {
                    self.put_sword_in_hand(data, true);
                }
            }
            "func_80852328" => self.func_80851F14(env, data.anim("link_demo_furimuki2_wait"), "D_808551E0"),
            "func_80852358" => self.func_80851F14(env, data.anim("link_demo_nozokikomi_wait"), "D_808551E8"),
            "func_80852388" => {
                if self.skel.update(data) {
                    self.skel.play_loop_set_speed(data, data.anim("demo_link_twait"), 2.0 / 3.0);
                    self.action_var2 = 1;
                }
                // rightHandType: PLAYER_MODELTYPE_LH_OPEN from frame 900 (the ocarina's Zelda's then,
                // En_Zl2), else RH_FF.
                self.right_hand_ff = !(self.action_var2 != 0 && env.cs_frames >= 900);
            }
            "func_80852450" => self.func_80852414(env, data.anim("clink_demo_koutai_wait"), "D_808551F0"),
            "func_80852480" => self.func_80852414(env, data.anim("link_demo_kakeyori_wait"), "D_808551F8"),
            "func_80852564" => {
                self.state3 |= STATE3_1;
                self.linear_velocity = 2.0;
                self.actor.velocity.y = -1.0;
                self.skel.play_once(data, data.anim("link_normal_back_downA"));
                self.play_voice_sfx(NA_SE_VO_LI_FALL_L);
            }
            "func_808525C0" => match self.action_var2 {
                // D_808551FC: the knockdown's three stages.
                0 => self.action_8084377c(env),
                1 => self.action_80843954(env),
                2 => self.action_80843a38(env),
                _ => {}
            },
            // ---- The charged spin attack (GAME-09 m6, spin attack) ----
            // PLAYER_CSACTION_89's start: the charge's start (func_80837704).
            "func_808524B0" => self.func_80837704(data),
            // PLAYER_CSACTION_89: charging with B pressed (sControlInput->press), then
            // Player_Action_80844E68; PLAYER_CSACTION_90: charging.
            "func_808524D0" => {
                self.input.press.button |= eng_input::pad::BTN_B;
                self.action_80844e68(env);
            }
            "func_80852514" => self.action_80844e68(env),
            // ---- end of the charged spin attack ----
            // ---- Ganon's fight (Boss_Ganon2) ----
            // PLAYER_CSACTION_94's start: the sword drawn silently, the pose of the return from
            // the past.
            "func_80852608" => {
                self.put_sword_in_hand(data, false);
                self.skel.play_once_set_speed(data, data.anim("link_demo_return_to_past"), 2.0 / 3.0);
            }
            // PLAYER_CSACTION_86: the Master Sword knocked out of his hand: on frame 10 nothing in
            // hand, the hand open, the sword no longer his (Inventory_ChangeEquipment to it first,
            // so it's what Inventory_DeleteEquipment takes).
            "func_80852648" => {
                self.skel.update(data);
                if self.skel.on_frame(10.0) {
                    use oot_game::item::{EQUIP_TYPE_SWORD, EQUIP_VALUE_SWORD_MASTER, ITEM_NONE, ITEM_SWORD_MASTER, inventory_delete_equipment};
                    let none = data.items.ap("NONE");
                    self.held_item_ap = none;
                    self.item_ap = none;
                    self.held_item_id = ITEM_NONE;
                    self.next_model_group = self.action_to_model_group(data, none);
                    self.model_group = self.next_model_group;
                    self.left_hand_dlists = Some(LeftHandDLists::Open);
                    let mut io = env.io.borrow_mut();
                    let equips = &mut io.save.equips;
                    equips.equipment = equips.equipment & !(0xF << (EQUIP_TYPE_SWORD * 4)) | EQUIP_VALUE_SWORD_MASTER << (EQUIP_TYPE_SWORD * 4);
                    equips.button_items[0] = ITEM_SWORD_MASTER;
                    inventory_delete_equipment(&mut io.save, EQUIP_TYPE_SWORD);
                }
            }
            // PLAYER_CSACTION_96: he picks it up again.
            // @bug (game): nothing in the mode sets av2.actionVar2, so the sword is given and put
            // in his hand on every frame, and the swing's sound (func_8084E988) is never heard.
            "func_8085283C" => {
                if self.skel.update(data) {
                    self.func_80852944(env);
                } else if self.action_var2 == 0 {
                    oot_game::item::item_give(&mut env.io.borrow_mut().save, None, oot_game::item::ITEM_SWORD_MASTER);
                    self.put_sword_in_hand(data, false);
                } else {
                    let t = env.audio.player_anim_sfx("D_808549F0").to_vec();
                    self.process_anim_sfx_list(&t);
                }
            }
            // PLAYER_CSACTION_97 and _98: the blows that finish Ganon, the sword active at each
            // one's end.
            "func_808528C8" => {
                if self.skel.update(data) {
                    self.func_8084285C(env, 0.0, 99.0, self.skel.end_frame - 8.0);
                }
                if self.held_item_ap != data.items.ap("SWORD_MASTER") {
                    self.put_sword_in_hand(data, true);
                }
            }
            // ---- end of Ganon's fight ----
            n => self.note(format!("cutscene mode function {n} not ported")),
        }
    }

    /// `Player_AnimChangeOnceMorphZeroRootYawSpeed` (type 2): the animation once (`Player_AnimChangeOnceMorph`), standing.
    fn anim_change_once_morph_zero_root_yaw_speed(&mut self, data: &GameData, anim: AnimId) {
        self.zero_root_limb_yaw();
        self.anim_change_once_morph(data, anim);
        self.zero_speed_xz();
    }

    /// `Player_AnimReplacePlayOnce`: `Player_AnimReplacePlayOnceSetSpeed` at speed 1: the animation once with `moveFlags`.
    fn anim_replace_play_once(&mut self, data: &GameData, anim: AnimId, flags: u16) {
        self.skel.play_once_set_speed(data, anim, 1.0);
        self.start_anim_movement(flags);
    }

    /// `Player_AnimReplacePlayLoop`: `Player_AnimReplacePlayLoopSetSpeed` at speed 1: the animation looped with `moveFlags`.
    fn anim_replace_play_loop(&mut self, data: &GameData, anim: AnimId, flags: u16) {
        self.skel.play_loop_set_speed(data, anim, 1.0);
        self.start_anim_movement(flags);
    }

    /// `func_80851F84` (mode 38's start): asleep in bed, no shadow, `clink_op3_wait1` looped
    /// (`func_80851134`: `Player_AnimReplacePlayLoop(play, this, anim, 0x9C)`).
    fn func_80851F84(&mut self, data: &GameData) {
        self.actor.shape_shadow_draw = oot_game::shadow::ShadowDraw::None;
        self.anim_replace_play_loop(data, data.anim("clink_op3_wait1"), 0x9C);
    }

    /// `func_80851E90` (mode 39's start): tossing (`clink_op3_negaeri`), groaning.
    fn func_80851E90(&mut self, data: &GameData) {
        self.anim_replace_play_once(data, data.anim("clink_op3_negaeri"), 0x9C);
        self.play_voice_sfx(NA_SE_VO_LI_GROAN);
    }

    /// `func_80851ECC` (mode 39): after the toss, `clink_op3_wait2` looped.
    fn func_80851ECC(&mut self, data: &GameData) {
        if self.skel.update(data) {
            self.anim_replace_play_loop(data, data.anim("clink_op3_wait2"), 0x9C);
        }
    }

    /// `func_80851FB0` (mode 40): sitting up, with `D_808551BC`'s sounds (the sigh, the slips
    /// off the bed); then `clink_op3_wait3` looped. The shadow comes back on frame 240
    /// (`ActorShadow_DrawFeet`).
    fn func_80851FB0(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            self.anim_replace_play_loop(data, data.anim("clink_op3_wait3"), 0x9C);
            self.action_var2 = 1;
        } else if self.action_var2 == 0 {
            let t = env.audio.player_anim_sfx("D_808551BC").to_vec();
            self.process_anim_sfx_list(&t);
            if self.skel.on_frame(240.0) {
                self.actor.shape_shadow_draw = oot_game::shadow::ShadowDraw::Feet;
            }
        }
    }

    /// `func_80852C0C`: modes other than 1, 8, 0x31 and 7 drop what Link holds
    /// (`Player_DetachHeldActor`).
    fn func_80852C0C(&mut self, data: &GameData, cs_mode: u8) {
        if cs_mode != 1 && cs_mode != 8 && cs_mode != 0x31 && cs_mode != 7 {
            self.detach_held_actor(data);
        }
    }

    /// `func_80852C50` (mode 6): Link follows the script's cues (`linkAction`), each mapped to
    /// a mode by `sCueToCsActionMap`. A cue's start puts him at its start (`func_808529D0`) or, for the
    /// walks (3, 4), only if he's far from it (`func_80852A54`). When the script ends
    /// (`CS_STATE_STOP`), mode 7.
    fn func_80852C50(&mut self, env: &Env) {
        let link = env.cs_link_action;
        if env.cs_state == oot_game::cutscene::CS_STATE_STOP {
            self.set_cs_action_with_halted_actors(7);
            self.cue_id = 0;
            self.zero_speed_xz();
            return;
        }
        let Some(link) = link else {
            self.actor.flags &= !ACTOR_FLAG_INSIDE_CULLING_VOLUME;
            return;
        };
        if self.cue_id != link.action {
            let sp24 = s_cue_to_cs_action_map(link.action);
            if sp24 >= 0 {
                if sp24 == 3 || sp24 == 4 {
                    self.func_80852A54(env, &link);
                } else {
                    self.func_808529D0(env, &link);
                }
            }
            self.s.d_80858aa0 = self.skel.move_flags as i32;
            self.finish_anim_movement();
            log::debug!("TOOL MODE={sp24}");
            let m = sp24.unsigned_abs();
            self.func_80852C0C(env.data, m);
            self.func_80852B4C(env, Some(link), m, true);
            self.action_var2 = 0;
            self.action_var1 = 0;
            self.cue_id = link.action;
        }
        let m = s_cue_to_cs_action_map(self.cue_id).unsigned_abs();
        self.func_80852B4C(env, Some(link), m, false);
    }

    /// `func_808529D0`: Link at the cue's start (a child in Kokiri Forest 1 lower), facing its
    /// rotation.
    fn func_808529D0(&mut self, env: &Env, cue: &CsCmdActorCue) {
        self.actor.world_pos.x = cue.start_pos.x as f32;
        self.actor.world_pos.y = cue.start_pos.y as f32;
        if env.scene_id == SCENE_KOKIRI_FOREST && !self.adult {
            self.actor.world_pos.y -= 1.0;
        }
        self.actor.world_pos.z = cue.start_pos.z as f32;
        self.actor.shape_rot.y = cue.rot[1];
        self.current_yaw = cue.rot[1];
        // Put there at once: the renderer doesn't blend Link across the jump.
        self.actor.teleported = true;
    }

    /// `func_80852A54`: a walk cue moves Link to its start only if he stands more than 50 from
    /// it or facing more than a quarter turn away.
    fn func_80852A54(&mut self, env: &Env, cue: &CsCmdActorCue) {
        let dx = cue.start_pos.x as f32 - self.actor.world_pos.x as i32 as f32;
        let dy = cue.start_pos.y as f32 - self.actor.world_pos.y as i32 as f32;
        let dz = cue.start_pos.z as f32 - self.actor.world_pos.z as i32 as f32;
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        let yaw_diff = cue.rot[1].wrapping_sub(self.actor.shape_rot.y);
        if self.linear_velocity == 0.0 && (dist > 50.0 || abs16(yaw_diff) > 0x4000) {
            self.func_808529D0(env, cue);
        }
        self.skel.move_flags = 0;
        self.zero_root_limb_yaw();
    }

    /// `Player_ZeroRootLimbYaw`.
    fn zero_root_limb_yaw(&mut self) {
        self.skel.joint[1][1] = 0;
    }

    /// `func_808515A4` (the start of modes 1, 8 and 0x31): Link stands in the cutscene's wait
    /// (`PLAYER_ANIMGROUP_nwait`), looping; swimming, he strokes in place (`func_80851368`).
    fn func_808515A4(&mut self, env: &Env) {
        let data = env.data;
        if self.func_808332B8() {
            self.func_80851368(data);
            return;
        }
        let anim = self.anim(data, 44);
        if self.cue_id == 6 || self.cue_id == 0x2E {
            // Player_AnimPlayOnce: LinkAnimation_PlayOnce.
            self.skel.play_once(data, anim);
        } else {
            self.zero_root_limb_yaw();
            let last = data.anims[anim].last_frame();
            self.skel.change(data, anim, 2.0 / 3.0, 0.0, last, ANIMMODE_LOOP, -4.0);
        }
        self.zero_speed_xz();
    }

    /// `func_80851314`: Link faces the actor the mode is about (`csActor`), if it's still there.
    fn func_80851314(&mut self, env: &Env) {
        if self.cs_actor.is_some_and(|h| env.target(h).is_none_or(|a| a.killed)) {
            self.cs_actor = None;
        }
        self.focus_actor = self.cs_actor;
        if self.focus_actor.is_some() {
            self.actor.shape_rot.y = self.func_8083DB98(env, false);
        }
    }

    /// `func_808514C0` (mode 1, talking to an actor with no text): facing it, the animation,
    /// and a picked-up item offer (`textId` 0xFFFF).
    fn func_808514C0(&mut self, env: &Env) {
        self.func_80851314(env);
        if self.func_808332B8() {
            self.func_808513BC(env);
            return;
        }
        self.skel.update(env.data);
        // func_8008F128 (the hookshot or boomerang out) and PLAYER_STATE1_CARRYING_ACTOR: nothing held.
        if self.state1 & STATE1_11 != 0 {
            self.update_upper_body(env);
            return;
        }
        if self.interact_range_actor.and_then(|h| env.target(h)).is_some_and(|a| a.text_id == 0xFFFF) {
            self.action_handler_2(env);
        }
    }

    /// `func_80851688` (modes 8 and 0x31): held still, the wait playing; mode 0x31 ends by
    /// itself once no script runs (mode 7). The shooting gallery's game takes over (`func_8084B3CC`).
    fn func_80851688(&mut self, env: &Env) {
        if self.func_8084b3cc(env) {
            return;
        }
        if self.cs_mode == 0x31 && env.cs_state == oot_game::cutscene::CS_STATE_IDLE {
            self.set_cs_action_with_halted_actors(7);
            return;
        }
        if self.func_808332B8() {
            self.func_808513BC(env);
            return;
        }
        self.skel.update(env.data);
        if self.state1 & STATE1_11 != 0 {
            self.update_upper_body(env);
        }
    }

    /// `func_80851368` (mode 0x22's start, and a held Link in water): swimming, under water
    /// (`PLAYER_STATE2_10`, so `func_808513BC` surfaces him rather than diving), the stroke looping.
    fn func_80851368(&mut self, data: &GameData) {
        self.state1 |= STATE1_27;
        self.state2 |= STATE2_10;
        self.state1 &= !(STATE1_18 | STATE1_19);
        let a = data.anim("link_swimer_swim");
        self.skel.play_loop(data, a);
    }

    /// `func_808513BC` (mode 0x22, and the holds in water): no gravity; first rising (`unk_6C2`
    /// pitching back, 4 up) until `func_8083D12C` surfaces him (with no input: no action change),
    /// then treading (`link_swimer_swim_wait`), afloat, slowing to a stop.
    fn func_808513BC(&mut self, env: &Env) {
        let data = env.data;
        self.actor.gravity = 0.0;
        if self.action_var1 == 0 {
            if self.func_8083D12C(env, false) {
                self.action_var1 = 1;
            } else {
                let vy = self.actor.velocity.y.abs();
                self.func_8084B158(data, false, vy);
                scaled_step_to_s(&mut self.unk_6C2, -10000, 800);
                let (vy, yaw) = (self.actor.velocity.y, self.current_yaw);
                self.actor.velocity.y = self.func_8084AEEC(vy, 4.0, yaw);
            }
            return;
        }
        if self.skel.update(data) {
            let a = data.anim("link_swimer_swim_wait");
            if self.action_var1 == 1 {
                self.anim_change_loop_slow_morph(data, a);
            } else {
                self.skel.play_loop(data, a);
            }
        }
        self.func_8084B000();
        let (v, y) = (self.linear_velocity, self.actor.shape_rot.y);
        self.linear_velocity = self.func_8084AEEC(v, 0.0, y);
    }

    /// `func_80851998` (mode 3): `func_80845964(play, this, arg2, 0.0f, 0, 0)`.
    fn func_80851998(&mut self, env: &Env, cue: Option<CsCmdActorCue>) {
        self.func_80845964_cs(env, cue, 0.0, 0, 0);
    }

    /// `func_808519C0` (mode 4): `func_80845964(play, this, arg2, 0.0f, 0, 1)`.
    fn func_808519C0(&mut self, env: &Env, cue: Option<CsCmdActorCue>) {
        self.func_80845964_cs(env, cue, 0.0, 0, 1);
    }

    /// `func_80845964` with a cue (`arg5` 0 or 1): the walk towards the cue's end, at the speed
    /// that gets there by its end frame (`R_UPDATE_RATE` × 0.5 a unit); with `arg5` 1 it stops
    /// short, leaving four times the cue's own pace for the slow-down, and stands once still.
    fn func_80845964_cs(&mut self, env: &Env, cue: Option<CsCmdActorCue>, mut speed: f32, mut yaw: i16, arg5: i32) -> bool {
        let data = env.data;
        if arg5 != 0 && self.linear_velocity == 0.0 {
            return self.skel.update(data);
        }
        if arg5 != 2
            && let Some(c) = cue
        {
            let sp34 = 3.0 * 0.5;
            let self_dist_x = c.end_pos.x as f32 - self.actor.world_pos.x;
            let self_dist_z = c.end_pos.z as f32 - self.actor.world_pos.z;
            let sp28 = (self_dist_x * self_dist_x + self_dist_z * self_dist_z).sqrt() / sp34;
            let sp24 = (c.end_frame as i32 - env.cs_frames as i32) + 1;
            yaw = atan2_s(self_dist_z, self_dist_x);
            if arg5 == 1 {
                let dist_x = (c.end_pos.x - c.start_pos.x) as f32;
                let dist_z = (c.end_pos.z - c.start_pos.z) as f32;
                let temp = ((((dist_x * dist_x + dist_z * dist_z).sqrt() / sp34) / (c.end_frame as i32 - c.start_frame as i32) as f32) / 1.5 * 4.0) as i32;
                if temp >= sp24 {
                    yaw = self.actor.shape_rot.y;
                    speed = 0.0;
                } else {
                    speed = sp28 / ((sp24 - temp) + 1) as f32;
                }
            } else {
                speed = sp28 / sp24 as f32;
            }
        }
        self.state2 |= STATE2_5;
        self.func_80841EE4(data);
        self.func_8083DF68(speed, yaw);
        if speed == 0.0 && self.linear_velocity == 0.0 {
            self.func_8083BF50(data);
        }
        false
    }

    /// `func_80852944` (mode 7): the cutscene is over: standing (or treading water), then the
    /// talk and pick-up interrupts, and `csMode` 0.
    fn func_80852944(&mut self, env: &Env) {
        let data = env.data;
        if self.func_808332B8() {
            self.func_80838F18(data);
            self.func_80832340();
        } else {
            self.func_8083C148(data);
            if !self.action_handler_talk(env) {
                self.action_handler_2(env);
            }
        }
        self.cs_mode = 0;
        self.unk_6AD = 0;
    }

    /// `func_8083C148`.
    fn func_8083C148(&mut self, data: &GameData) {
        if self.state3 & STATE3_7 == 0 {
            self.func_8083B010();
            if self.state1 & STATE1_27 != 0 {
                self.func_80838F18(data);
            } else {
                self.func_80839F90(data);
            }
            if self.unk_6AD < 4 {
                self.unk_6AD = 0;
            }
        }
        self.state1 &= !(STATE1_13 | STATE1_14 | STATE1_20);
    }

    /// `func_8083B010`: the head and upper body straight, the focus facing Link's way.
    fn func_8083B010(&mut self) {
        self.actor.focus_rot = Rot { x: 0, y: self.actor.shape_rot.y, z: 0 };
        self.head_limb_rot_x = 0;
        self.head_limb_rot_y = 0;
        self.head_limb_rot_z = 0;
        self.upper_limb_rot_x = 0;
        self.upper_limb_rot_y = 0;
        self.upper_limb_rot_z = 0;
    }

    /// `Player_ActionHandler_Talk` (interrupt 4): A talks to the actor that offered this frame
    /// (`targetActor`, from `Actor_OfferTalkExchange`), or C-Up talks to Navi: about the target, or her
    /// own text (`naviTextId`, at once when negative). On the ground (or swimming at the
    /// surface), when nothing else is targeted.
    ///
    /// A target Navi speaks about is an `ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_TALK_WITH_C_UP`
    /// one, or one with a `naviEnemyId` (an enemy: text 0x600 and up, BACKLOG #95).
    fn action_handler_talk(&mut self, env: &Env) -> bool {
        let mut sp34 = self.target_actor;
        let mut sp30 = self.focus_actor;
        let mut sp2c: Option<ActorHandle> = None;
        let navi_actor: Option<ActorHandle> = self.navi_actor;
        let sp24 = sp30.and_then(|h| env.actors.actor(h)).is_some_and(can_talk_with_c_up);
        let mut sp28 = false;
        if sp24 || self.navi_text_id != 0 {
            // schema: 0x200, Navi's 0x2xx texts (the doors') compared, not shown
            sp28 = self.navi_text_id < 0 && ((self.navi_text_id as i32).abs() & 0xFF00) != 0x200;
            if sp28 || !sp24 {
                sp2c = navi_actor;
                if sp28 {
                    sp30 = None;
                    sp34 = None;
                }
            } else {
                sp2c = sp30;
            }
        }
        if sp34.is_none() && sp2c.is_none() {
            return false;
        }
        if !(sp30.is_none() || sp30 == sp34 || sp30 == sp2c) {
            return false;
        }
        // Carrying, only the carried actor (or one that talks at once, or Navi's own text) is
        // talked to.
        if self.state1 & STATE1_11 != 0 {
            let auto = sp34.and_then(|h| env.actors.actor(h)).is_some_and(|a| a.flags & ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED != 0);
            if self.held_actor.is_none() || (!sp28 && sp34 != self.held_actor && sp2c != self.held_actor && (sp34.is_none() || !auto)) {
                return false;
            }
        }
        if !(self.grounded() || self.state1 & STATE1_23 != 0 || (self.func_808332B8() && self.state2 & STATE2_10 == 0)) {
            return false;
        }
        if let Some(t) = sp34 {
            self.state2 |= STATE2_1;
            let flag16 = env.actors.actor(t).is_some_and(|a| a.flags & ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED != 0);
            if self.input.press.held(BTN_A) || flag16 {
                sp2c = None;
            } else if sp2c.is_none() {
                return false;
            }
        }
        let mut text_override = None;
        if let Some(n) = sp2c {
            if !sp28 {
                self.state2 |= STATE2_21;
            }
            if !self.input.press.held(eng_input::pad::BTN_CUP) && !sp28 {
                return false;
            }
            sp34 = Some(n);
            self.target_actor = None;
            if sp28 || !sp24 {
                let id = if self.navi_text_id >= 0 { self.navi_text_id } else { -self.navi_text_id };
                text_override = Some(id as u16);
            } else if let Some(id) = env.actors.actor(n).map(|a| a.navi_enemy_id).filter(|&id| id != oot_game::actor::NAVI_ENEMY_NONE) {
                text_override = Some(id as u16 + 0x600);
            }
        }
        let Some(t) = sp34 else { return false };
        let Some(text_id) = text_override.or_else(|| env.actors.actor(t).map(|a| a.text_id)) else { return false };
        if let Some(id) = text_override {
            self.play_requests.push(PlayRequest::SetTextId { actor: t, text_id: id });
        }
        self.current_mask = self.saved_current_mask;
        self.start_talking(env, t, text_id);
        true
    }

    /// `Player_StartTalking`: start talking with `actor` (whose `textId` is `text_id`). The actor
    /// gets the talk request (`ACTOR_FLAG_TALK`) and Player its text; an NPC is faced after
    /// putting the item away, anything else at once. Link steps back first when closer than
    /// 40.
    fn start_talking(&mut self, env: &Env, h: ActorHandle, text_id: u16) {
        let data = env.data;
        let Some(actor) = env.actors.actor(h) else { return };
        let (category, xz_dist, flags) = (actor.category, actor.xz_dist_to_player, actor.flags);
        let is_navi = self.navi_actor == Some(h);
        if self.target_actor.is_some() || is_navi || flags & (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_TALK_WITH_C_UP) == (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_TALK_WITH_C_UP) {
            self.play_requests.push(PlayRequest::TalkRequest(h));
        }
        self.target_actor = Some(h);
        self.exchange_item_id = 0;
        if text_id == 0xFFFF {
            // Player stands and looks at the actor with no text (Zelda's meeting runs its own):
            // Player_SetCsActionWithHaltedActors(play, actor, PLAYER_CSACTION_1).
            self.cs_mode = 1;
            self.cs_actor = Some(h);
            self.door_bg_cam_index = 1;
            self.play_requests.push(PlayRequest::TalkRequest(h));
            self.put_away_held_item(data);
            return;
        }
        if self.actor.flags & ACTOR_FLAG_TALK != 0 {
            self.actor.text_id = 0;
        } else {
            self.actor.flags |= ACTOR_FLAG_TALK;
            self.actor.text_id = text_id;
        }
        if self.state1 & STATE1_23 != 0 {
            // On a horse: talk without getting off.
            let sp24 = self.action_var2;
            self.put_away_held_item(data);
            self.setup_talk(data);
            self.action_var2 = sp24;
            self.state1 |= STATE1_6 | STATE1_29;
            // schema: 0x02xx, Navi's lines (not a text shown).
            if is_navi && self.target_actor == Some(h) && (text_id & 0xFF00) != 0x200 {
                self.play_requests.push(PlayRequest::TalkRequest(h));
                self.set_turn_around_camera(0xB);
            }
            return;
        }
        let backspace = data.anim("link_normal_backspace");
        if self.func_808332B8() {
            self.setup_wait_for_put_away(data, env, A74::Talk);
            self.anim_change_loop_slow_morph(data, data.anim("link_swimer_swim_wait"));
        } else if category != ACTORCAT_NPC || self.held_item_ap == data.items.ap("FISHING_POLE") {
            self.setup_talk(data);
            if self.state1 & STATE1_4 == 0 {
                if !is_navi && xz_dist < 40.0 {
                    self.skel.play_once_set_speed(data, backspace, 2.0 / 3.0);
                } else {
                    let a = self.anim(data, group::WAIT);
                    self.skel.play_loop(data, a);
                }
            }
        } else {
            self.setup_wait_for_put_away(data, env, A74::Talk);
            let a = if xz_dist < 40.0 { backspace } else { data.anim("link_normal_talk_free") };
            self.skel.play_once_set_speed(data, a, 2.0 / 3.0);
        }
        if self.skel.animation == backspace {
            // schema: 0x19, the anim movement's flags
            self.start_anim_movement(0x19);
        }
        self.func_80832224();
        self.state1 |= STATE1_6 | STATE1_29;
        // Navi's own text (not a 0x2xx one): her talk request, and the camera turns round to
        // her (Player_SetTurnAroundCamera(play, 0xB)).
        // schema: 0x200, Navi's 0x2xx texts (the doors') compared, not shown
        if is_navi && self.target_actor == Some(h) && (text_id & 0xFF00) != 0x200 {
            self.play_requests.push(PlayRequest::TalkRequest(h));
            self.set_turn_around_camera(0xB);
        }
    }

    /// `func_8084B498`: the item action is the ocarina Link has (the fairy's, else the Ocarina of
    /// Time).
    fn func_8084b498(&mut self, env: &Env) {
        let fairy = env.io.borrow().save.inventory.items.get(oot_game::item::SLOT_OCARINA).copied() == Some(oot_game::item::ITEM_OCARINA_FAIRY);
        self.item_ap = if fairy { env.data.items.ap("OCARINA_FAIRY") } else { env.data.items.ap("OCARINA_OF_TIME") };
    }

    /// `func_8084B4D4`: with `PLAYER_STATE3_5` (set by `En_Skj`), the ocarina out as the talk
    /// ends.
    fn func_8084b4d4(&mut self, env: &Env) -> bool {
        if self.state3 & STATE3_5 != 0 {
            self.state3 &= !STATE3_5;
            self.func_8084b498(env);
            self.unk_6AD = 4;
            self.action_handler_13(env);
            return true;
        }
        false
    }

    /// `Player_Action_8084E3C4`: the ocarina out (`link_normal_okarina_start`), then played
    /// (`okarina_swing`): free play (`Message_StartOcarina`), unless a listener asked for it
    /// (`PLAYER_STATE2_23`, `_25`: `PLAYER_STATE2_24` tells it to start its check). When the
    /// ocarina's done (`OCARINA_MODE_04`), the camera's told, and Link talks to `unk_6A8`, or to
    /// Navi (`naviTextId` negative: Saria's Song), or takes out the next cutscene item, or puts
    /// it away (`okarina_end`). A warp song taken (`OCARINA_MODE_02`): the respawn point at its
    /// entrance (`sWarpSongEntrances`), the cutscene action 8, the sparkles (`DEMOKANKYO_WARP_OUT`),
    /// the music off.
    fn action_8084e3c4(&mut self, env: &Env) {
        use oot_game::message::{OCARINA_ACTION_FREE_PLAY, OCARINA_MODE_02, OCARINA_MODE_04};
        let data = env.data;
        if self.skel.update(data) {
            self.skel.play_loop_set_speed(data, data.anim("link_normal_okarina_swing"), 2.0 / 3.0);
            self.action_var2 = 1;
            if self.state2 & (STATE2_23 | STATE2_25) != 0 {
                self.state2 |= STATE2_24;
            } else {
                self.play_requests.push(PlayRequest::StartOcarina(OCARINA_ACTION_FREE_PLAY));
            }
            return;
        }
        if self.action_var2 == 0 {
            return;
        }
        if env.ocarina_mode == OCARINA_MODE_04 {
            self.play_requests.push(PlayRequest::CamDone);
            if self.target_actor.is_some() && self.target_actor == self.unk_6a8 {
                let t = self.target_actor.unwrap();
                let text = env.actors.actor(t).map_or(0, |a| a.text_id);
                self.start_talking(env, t, text);
            } else if self.navi_text_id < 0 {
                if let Some(navi) = self.navi_actor {
                    self.target_actor = Some(navi);
                    let text = self.navi_text_id.wrapping_neg() as u16;
                    self.play_requests.push(PlayRequest::SetTextId { actor: navi, text_id: text });
                    self.start_talking(env, navi, text);
                }
            } else if !self.action_handler_13(env) {
                self.func_8083A098(data, data.anim("link_normal_okarina_end"));
            }
            self.state2 &= !(STATE2_23 | STATE2_24 | STATE2_25);
            self.unk_6a8 = None;
        } else if env.ocarina_mode == OCARINA_MODE_02 {
            /// `sWarpSongEntrances`: `ENTR_SACRED_FOREST_MEADOW_2`, `ENTR_DEATH_MOUNTAIN_CRATER_4`,
            /// `ENTR_LAKE_HYLIA_8`, `ENTR_DESERT_COLOSSUS_5`, `ENTR_GRAVEYARD_7`, `ENTR_TEMPLE_OF_TIME_7`
            /// (`entrance_table.h`).
            const WARP_SONG_ENTRANCES: [u16; 6] = [0x600, 0x4F6, 0x604, 0x1F1, 0x568, 0x5F4];
            /// `PLAYER_PARAMS(PLAYER_START_MODE_WARP_SONG, PLAYER_START_BG_CAM_DEFAULT)`.
            const WARP_SONG_PARAMS: i16 = (5 << 8) | 0xFF;
            let song = env.last_played_song as usize;
            {
                let mut io = env.io.borrow_mut();
                let r = &mut io.save.respawn[RESPAWN_MODE_RETURN];
                // (A song past the table reads on into the next statics; only the six warp songs
                // ask for the warp.)
                r.entrance_index = WARP_SONG_ENTRANCES.get(song).copied().unwrap_or(0);
                r.player_params = WARP_SONG_PARAMS;
                r.data = song as i8;
            }
            self.cs_mode = 0;
            self.state1 &= !STATE1_29;
            self.try_cs_action(env, None, 8);
            self.play_requests.push(PlayRequest::CamClearFinished);
            // Player_TryCsAction's Player_SetupAction cleared them.
            self.state1 |= STATE1_28 | STATE1_29;
            self.state2 |= STATE2_27;
            self.play_requests.push(PlayRequest::WarpSparkles(crate::demo_kankyo::DEMOKANKYO_WARP_OUT));
            let mut io = env.io.borrow_mut();
            io.save.seq_id = oot_game::audio::NA_BGM_DISABLED as u8;
            io.save.nature_ambience_id = oot_game::audio::NATURE_ID_DISABLED;
        }
    }

    /// `Player_TryCsAction`: unless in a blocking cutscene mode, the cutscene action `cs_action`
    /// (about `actor`) starts.
    fn try_cs_action(&mut self, env: &Env, actor: Option<ActorHandle>, cs_action: u8) -> bool {
        if !self.in_blocking_cs_mode(env) {
            self.start_tried_cs_action(env.data, actor, cs_action);
            return true;
        }
        false
    }

    /// What `Player_TryCsAction` does once it may: `Boss_Ganon2`'s `play->tryPlayerCsAction`, which
    /// asks `PlayState::player_in_blocking_cs_mode` itself.
    pub(crate) fn start_tried_cs_action(&mut self, data: &GameData, actor: Option<ActorHandle>, cs_action: u8) {
        self.func_80832564(data);
        self.setup_action(data, Action::Cutscene, 0);
        self.cs_mode = cs_action;
        self.cs_actor = actor;
        self.func_80832224();
    }

    /// `Player_Action_StartWarpSongArrive`: the wait for the warp-in's script (40 frames), and its
    /// sparkles (`DEMOKANKYO_WARP_IN`, which start the script).
    fn action_start_warp_song_arrive(&mut self, env: &Env) {
        self.setup_action(env.data, Action::WaitForCutscene, 0);
        self.action_var2 = 40;
        self.play_requests.push(PlayRequest::WarpSparkles(crate::demo_kankyo::DEMOKANKYO_WARP_IN));
    }

    /// `Player_Action_WaitForCutscene`: once `csDelayTimer` is out and a cutscene mode waits, the
    /// cutscene action (`func_80852280` sets Player's draw back).
    fn action_wait_for_cutscene(&mut self, env: &Env) {
        // DECR(this->av2.csDelayTimer).
        let t = self.action_var2;
        if t != 0 {
            self.action_var2 -= 1;
        }
        if (if t == 0 { 0 } else { t - 1 }) == 0 && self.start_cs_action(env.data) {
            // func_80852280: actor.draw = Player_Draw.
            self.hidden = false;
            self.setup_action(env.data, Action::Cutscene, 0);
            self.action_cs_action(env);
        }
    }

    /// `Player_SetupTalk`: the talking action, and the message box for Player's `textId`.
    fn setup_talk(&mut self, data: &GameData) {
        self.setup_action_preserve_anim_movement(data, Action::Talk, 0);
        self.state1 |= STATE1_6 | STATE1_29;
        if self.actor.text_id != 0 {
            self.play_requests.push(PlayRequest::StartTextbox { text_id: self.actor.text_id, actor: self.target_actor });
            self.focus_actor = self.target_actor;
        }
    }

    /// `Player_Action_Talk`: talking, facing the target, until the box closes; then standing (or
    /// treading water), with A, B and C-Up ignored for 10 frames (`textboxBtnCooldownTimer`).
    fn action_talk(&mut self, env: &Env) {
        let data = env.data;
        self.state2 |= STATE2_5;
        self.update_upper_body(env);
        let target = self.target_actor.and_then(|h| env.actors.actor(h));
        if env.msg_state == oot_game::message::TEXT_STATE_CLOSING {
            self.actor.flags &= !ACTOR_FLAG_TALK;
            if !target.is_some_and(|t| t.flags & (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE) == (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE)) {
                self.state2 &= !STATE2_13;
            }
            self.play_requests.push(PlayRequest::CamDone);
            // func_8084B4D4 (the ocarina after a talk), func_8084B3CC (the shooting gallery),
            // Player_StartCsAction (a cutscene mode waiting), Player_ActionHandler_2 (an item
            // the one he talked to offers).
            if self.func_8084b4d4(env) {
                self.textbox_btn_cooldown_timer = 10;
                return;
            }
            if self.func_8084b3cc(env) || self.start_cs_action(data) {
                self.textbox_btn_cooldown_timer = 10;
                return;
            }
            if self.target_actor.is_some() && self.target_actor == self.interact_range_actor && self.action_handler_2(env) {
                self.textbox_btn_cooldown_timer = 10;
                return;
            }
            if self.state1 & STATE1_23 != 0 {
                // Back to riding, keeping av2.actionVar2.
                let sp24 = self.action_var2;
                self.func_8083a360(data);
                self.action_var2 = sp24;
            } else if self.func_808332B8() {
                self.func_80838F18(data);
            } else {
                self.func_80853080(data);
            }
            self.textbox_btn_cooldown_timer = 10;
            return;
        }
        if self.state1 & STATE1_23 != 0 {
            self.action_8084cc98(env);
        } else if self.func_808332B8() {
            self.action_8084d610(env);
        } else if self.state1 & STATE1_4 == 0 && self.skel.update(data) {
            if self.skel.move_flags != 0 {
                self.finish_anim_movement();
                if target.is_some_and(|t| t.category == ACTORCAT_NPC) && self.held_item_ap != data.items.ap("FISHING_POLE") {
                    self.skel.play_once_set_speed(data, data.anim("link_normal_talk_free"), 2.0 / 3.0);
                } else {
                    let a = self.anim(data, group::WAIT);
                    self.skel.play_loop(data, a);
                }
            } else {
                self.skel.play_loop_set_speed(data, data.anim("link_normal_talk_free_wait"), 2.0 / 3.0);
            }
        }
        if self.focus_actor.is_some() {
            let y = self.func_8083DB98(env, false);
            self.actor.shape_rot.y = y;
            self.current_yaw = y;
        }
    }

    // ================================================================================
    // Getting items (Player_ActionHandler_2 and the get-item action Player_Action_8084E6D4)

    /// `Player_ActionHandler_2` (interrupt 2): take what `interactRangeActor` offers.
    /// - A positive get-item id (a collectible, an NPC's gift): if it would give something new
    ///   (`Item_CheckObtainability`), Link holds it up (`func_8083A434` after the item is put
    ///   away, `link_demo_get_itemB`, the turn-around camera); else it's given at once
    ///   (`func_8083E4C4`).
    /// - A negative one, on A: a chest. Link stands 29.4343 in front of it facing its way. A new
    ///   major item gets the long opening (`ageProperties->unk_98`, the chest's long animation
    ///   and `CAM_SET_SLOW_CHEST_CS`); anything else the kick open (`link_normal_box_kick`).
    ///   Items the table marks (0x40: a blue rupee if not obtainable, 0x20: if had) become a blue
    ///   rupee.
    /// - `GI_NONE` on A: lifting it (`func_8083A0F4` once the item is put away), unless Player
    ///   holds something (the hookshot aside); a silver rock only with the silver gauntlets. The
    ///   adult takes the Master Sword in hand to put it back in its pedestal.
    ///
    /// While a place's name shows, only that is cleared (`TitleCard_Clear`). `iREG(67)`'s debug
    /// item is 0.
    fn action_handler_2(&mut self, env: &Env) -> bool {
        use oot_game::item::*;
        let Some(ih) = self.interact_range_actor else { return false };
        if !env.title_card_clear {
            self.play_requests.push(PlayRequest::TitleCardClear);
            return false;
        }
        if self.get_item_id > GI_NONE {
            if self.get_item_id < GI_MAX {
                let Some(gi) = env.items.get_item(self.get_item_id).copied() else { return false };
                if Some(ih) != env.me {
                    self.play_requests.push(PlayRequest::SetParent(ih));
                }
                /// `SCENE_BOMBCHU_BOWLING_ALLEY`.
                const SCENE_BOMBCHU_BOWLING_ALLEY: u16 = 0x4B;
                let (obtainable, scene) = {
                    let io = env.io.borrow();
                    (item_check_obtainability(&io.save, gi.item_id), io.scene_id)
                };
                if obtainable == ITEM_NONE || scene == SCENE_BOMBCHU_BOWLING_ALLEY {
                    // Player_DetachHeldActor (no held actor or explosive), func_8083AE40 (the item's
                    // object: every get-item model is baked).
                    // PLAYER_STATE2_10 is underwater.
                    if self.state2 & STATE2_10 == 0 || self.current_boots == PLAYER_BOOTS_IRON {
                        self.setup_wait_for_put_away(env.data, env, A74::GetItem);
                        self.skel.play_once_set_speed(env.data, env.data.anim("link_demo_get_itemB"), 2.0 / 3.0);
                        self.set_turn_around_camera(9);
                    }
                    self.state1 |= STATE1_10 | STATE1_11 | STATE1_29;
                    self.func_80832224();
                    return true;
                }
                self.func_8083E4C4(gi);
                self.get_item_id = GI_NONE;
            }
        } else if self.input.press.held(BTN_A) && self.state1 & STATE1_11 == 0 && self.state2 & STATE2_10 == 0 {
            if self.get_item_id != GI_NONE {
                let Some(mut gi) = env.items.get_item(-self.get_item_id).copied() else { return false };
                let Some(chest) = env.target(ih) else { return false };
                let (chest_pos, chest_yaw) = (chest.world_pos, chest.shape_rot.y);
                let obtainable = |id: u8| item_check_obtainability(&env.io.borrow().save, id);
                if gi.item_id != ITEM_NONE && ((obtainable(gi.item_id) == ITEM_NONE && gi.field & 0x40 != 0) || (obtainable(gi.item_id) != ITEM_NONE && gi.field & 0x20 != 0)) {
                    self.get_item_id = -GI_RUPEE_BLUE;
                    gi = env.items.get_item(GI_RUPEE_BLUE).copied().unwrap_or(gi);
                }
                self.setup_wait_for_put_away(env.data, env, A74::GetItem);
                self.state1 |= STATE1_10 | STATE1_11 | STATE1_29;
                self.actor.world_pos.x = chest_pos.x - sin_s(chest_yaw) * 29.4343;
                self.actor.world_pos.z = chest_pos.z - cos_s(chest_yaw) * 29.4343;
                self.current_yaw = chest_yaw;
                self.actor.shape_rot.y = chest_yaw;
                self.func_80832224();
                if gi.item_id != ITEM_NONE && gi.gi >= 0 && obtainable(gi.item_id) == ITEM_NONE {
                    let a = self.age.climb.unk_98;
                    self.skel.play_once_set_speed(env.data, a, 2.0 / 3.0);
                    self.start_anim_movement(0x28F);
                    self.play_requests.push(PlayRequest::ChestOpen { chest: ih, unk_1f4: 1 });
                    self.play_requests.push(PlayRequest::ChangeSetting(oot_game::camera::CAM_SET_SLOW_CHEST_CS));
                } else {
                    self.skel.play_once(env.data, env.data.anim("link_normal_box_kick"));
                    self.play_requests.push(PlayRequest::ChestOpen { chest: ih, unk_1f4: -1 });
                }
                return true;
            }
            // Something to lift (GI_NONE). Not with something in hand, unless it's the hookshot.
            if self.held_actor.is_none() || self.holds_hookshot(env.data) {
                let Some(a) = env.target(ih) else { return false };
                // schema: En_Ishi's params as the C reads them here, PARAMS_GET_U(params, 0, 4) (its own
                // type field is bit 0; bits 1 to 3 are placed 0)
                let (id, params) = (a.id, a.params);
                if id == ACTOR_BG_TOKI_SWD && self.adult {
                    // The Master Sword put back in its pedestal: no item in hand
                    // (PLAYER_ANIMTYPE_0), then the cutscene's sword (PLAYER_IA_SWORD_CS) in hand:
                    // straight away with the Master Sword in hand, else by Player_UseItem.
                    let data = env.data;
                    let sp24 = self.item_ap;
                    self.item_ap = data.items.ap("NONE");
                    self.model_anim_type = 0;
                    self.held_item_ap = self.item_ap;
                    self.setup_wait_for_put_away(data, env, A74::Lift);
                    if sp24 == data.items.ap("SWORD_MASTER") {
                        self.next_model_group = self.action_to_model_group(data, data.items.ap("SWORD_CS"));
                        self.init_item_action(data, data.items.ap("SWORD_CS"));
                    } else {
                        /// `ITEM_SWORD_CS` (`item.h`).
                        const ITEM_SWORD_CS: u8 = 0xFC;
                        self.use_item(data, ITEM_SWORD_CS);
                    }
                    self.func_80832224();
                    self.state1 |= STATE1_11;
                    return true;
                }
                // A silver rock needs the silver gauntlets.
                let strength = oot_game::player_lib::player_get_strength(&env.io.borrow().save);
                if id == ACTOR_EN_ISHI && params & 0xF == 1 && strength < oot_game::player_lib::PLAYER_STR_SILVER_G {
                    return false;
                }
                self.setup_wait_for_put_away(env.data, env, A74::Lift);
                self.func_80832224();
                self.state1 |= STATE1_11;
                return true;
            }
        }
        false
    }

    // ================================================================================
    // Lifting, carrying, throwing and putting down (func_8083A0F4, Player_Action_80846050 to
    // Player_Action_80846578, Player_UpperAction_CarryActor, Player_ActionHandler_9)

    /// `func_8083A0D4`: something offered to lift, and nothing carried.
    fn func_8083a0d4(&self) -> bool {
        self.interact_range_actor.is_some() && self.held_actor.is_none()
    }

    /// `func_80835644`: with no actor (it went), Player's interaction ends (`func_80832564`) and he
    /// stands (`func_80839F90`): true.
    fn func_80835644(&mut self, env: &Env, actor: Option<ActorHandle>) -> bool {
        if actor.is_none() {
            self.func_80832564(env.data);
            self.func_80839F90(env.data);
            return true;
        }
        false
    }

    /// `func_8083A0F4` (after the item is put away): lift `interactRangeActor`. The Master
    /// Sword's pedestal is taken in a cutscene; a `Bg_Heavy_Block` (`link_normal_heavy_carry`) and
    /// a silver rock (`link_silver_carry`) have their own lifts; a bush or a Bomb Flower too heavy
    /// for Link (no strength) is only tugged at, 20 from it; anything else is lifted with
    /// `PLAYER_ANIMGROUP_carryB`. With nothing to lift, Player stands and isn't carrying.
    fn func_8083a0f4(&mut self, env: &Env) {
        let data = env.data;
        let target = if self.func_8083a0d4() { self.interact_range_actor.and_then(|h| env.target(h)) } else { None };
        let Some(a) = target else {
            self.func_80839F90(data);
            self.state1 &= !STATE1_11;
            return;
        };
        // schema: En_Ishi's params as the C reads them here, PARAMS_GET_U(params, 0, 4)
        let (id, params, yaw_to_player, pos) = (a.id, a.params, a.yaw_towards_player, a.world_pos);
        if id == ACTOR_BG_TOKI_SWD {
            if let Some(h) = self.interact_range_actor {
                self.play_requests.push(PlayRequest::SetParent(h));
            }
            self.setup_action(data, Action::WaitForCutscene, 0);
            self.state1 |= STATE1_29;
            return;
        }
        let strength = oot_game::player_lib::player_get_strength(&env.io.borrow().save);
        let anim = if id == ACTOR_BG_HEAVY_BLOCK {
            self.setup_action(data, Action::HeavyLift, 0);
            self.state1 |= STATE1_29;
            data.anim("link_normal_heavy_carry")
        } else if id == ACTOR_EN_ISHI && params & 0xF == 1 {
            self.setup_action(data, Action::SilverLift, 0);
            data.anim("link_silver_carry")
        } else if (id == ACTOR_EN_BOMBF || id == ACTOR_EN_KUSA) && strength <= oot_game::player_lib::PLAYER_STR_NONE {
            self.setup_action(data, Action::NoCarry, 0);
            self.actor.world_pos.x = sin_s(yaw_to_player) * 20.0 + pos.x;
            self.actor.world_pos.z = cos_s(yaw_to_player) * 20.0 + pos.z;
            self.current_yaw = yaw_to_player.wrapping_add(0x8000u16 as i16);
            self.actor.shape_rot.y = self.current_yaw;
            data.anim("link_normal_nocarry_free")
        } else {
            self.setup_action(data, Action::Lift, 0);
            data.player_anim(group::CARRY_B, self.model_anim_type)
        };
        self.skel.play_once(data, anim);
    }

    /// `Player_Action_80846050`: the lift. On frame 4 Player takes `interactRangeActor` (his
    /// child, its parent; its floor, wall, ceiling and water flags cleared), turned to keep its
    /// facing (`unk_3BC.y`, eased back to 0 by 4000 a frame after). At the end he stands
    /// carrying it (`func_80835688`).
    fn action_80846050(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.skel.update(data) {
            self.func_80839F90(data);
            self.func_80835688(env);
        } else if self.skel.on_frame(4.0) {
            let ih = self.interact_range_actor;
            if !self.func_80835644(env, ih) {
                let h = ih.expect("checked by func_80835644");
                self.held_actor = Some(h);
                self.actor.child = Some(h);
                self.play_requests.push(PlayRequest::Lift { actor: h, bg_check_clear: LIFT_BGCHECK_CLEAR });
                let rot_y = env.target(h).map(|a| a.shape_rot.y).unwrap_or(0);
                self.unk_3bc[1] = rot_y.wrapping_sub(self.actor.shape_rot.y);
            }
        } else {
            scaled_step_to_s(&mut self.unk_3bc[1], 0, 4000);
        }
    }

    /// `func_80835688`: carrying (`Player_UpperAction_CarryActor`, `link_normal_carryB_wait` on
    /// the upper body), unless the actor went.
    fn func_80835688(&mut self, env: &Env) {
        let held = self.held_actor;
        if !self.func_80835644(env, held) {
            self.set_upper_action_func(UpperAction::Carry);
            self.skel2.play_loop(env.data, env.data.anim("link_normal_carryB_wait"));
        }
    }

    /// `Player_UpperAction_CarryActor` (the NTSC 1.1 and later order, as the debug ROM has it):
    /// with the actor gone the upper body goes back to the item's action. The shield's check
    /// first; then, carrying, the carry's wait loops, and a cucco held while Link falls slows
    /// him (gravity -0.5, at most 2 a frame, the fall measured from here: no fall damage).
    fn upper_action_carry_actor(&mut self, env: &Env) -> bool {
        let data = env.data;
        if self.held_actor.is_none() {
            self.func_80834644(data);
        }
        if self.func_80834758(env) {
            return true;
        }
        if self.state1 & STATE1_11 != 0 {
            if self.skel2.update(data) {
                self.skel2.play_loop(data, data.anim("link_normal_carryB_wait"));
            }
            let cucco = self.held_actor.and_then(|h| env.target(h)).is_some_and(|a| a.id == ACTOR_EN_NIW);
            if cucco && self.actor.velocity.y <= 0.0 {
                self.actor.min_velocity_y = -2.0;
                self.actor.gravity = -0.5;
                self.fall_start_height = self.actor.world_pos.y as i16;
            }
            return true;
        }
        // func_8083485C.
        self.func_80834758(env)
    }

    /// `Player_CanThrowCarriedActor`: false (put it down) for an actor that isn't throw-only while
    /// Link is slower than 1.1 (a Bombchu is always put down); true otherwise, and with no actor.
    fn can_throw_carried_actor(&self, actor: Option<&Actor>) -> bool {
        if let Some(a) = actor
            && a.flags & ACTOR_FLAG_THROW_ONLY == 0
            && (self.linear_velocity < 1.1 || a.id == ACTOR_EN_BOM_CHU)
        {
            return false;
        }
        true
    }

    /// `Player_ActionHandler_9` (interrupt 9): carrying, A, B, C-Left, C-Down or C-Right puts it
    /// down (`Player_Action_808464B0`, `PLAYER_ANIMGROUP_put`) or throws it (`func_8083EA94`).
    fn action_handler_9(&mut self, env: &Env) -> bool {
        if self.state1 & STATE1_11 != 0 && self.held_actor.is_some() && self.input.press.button & CARRY_RELEASE_BUTTONS != 0 {
            let held = self.held_actor;
            if !self.func_80835644(env, held) {
                let data = env.data;
                if !self.can_throw_carried_actor(held.and_then(|h| env.target(h))) {
                    self.setup_action(data, Action::PutDown, 1);
                    self.skel.play_once(data, data.player_anim(group::PUT, self.model_anim_type));
                } else {
                    self.func_8083ea94(data);
                }
            }
            return true;
        }
        false
    }

    /// `func_8083EA94`: the throw (`Player_Action_80846578`, `PLAYER_ANIMGROUP_throw`).
    fn func_8083ea94(&mut self, data: &GameData) {
        self.setup_action(data, Action::Throw, 1);
        self.skel.play_once(data, data.player_anim(group::THROW, self.model_anim_type));
    }

    /// `func_8084409C`: what Player carries is thrown along his facing at `speed_xz` and
    /// `velocity_y`, and let go (`func_80834644`), with `NA_SE_PL_THROW` and his voice.
    fn func_8084409c(&mut self, env: &Env, speed_xz: f32, velocity_y: f32) {
        let held = self.held_actor;
        if !self.func_80835644(env, held) {
            let h = held.expect("checked by func_80835644");
            self.play_requests.push(PlayRequest::Throw { actor: h, yaw: self.actor.shape_rot.y, speed: speed_xz, velocity_y });
            self.func_80834644(env.data);
            self.play_sfx(NA_SE_PL_THROW);
            self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
        }
    }

    /// `Player_Action_80846578`: the throw: on frame 3 thrown at Link's speed plus 8 and 12 up;
    /// standing again at the end, or from frame 8 once the stick moves.
    fn action_80846578(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.skel.update(data) || (self.skel.cur_frame >= 8.0 && self.get_movement_speed_and_yaw(env, SPEED_MODE_CURVED).0) {
            self.func_80839F90(data);
            return;
        }
        if self.skel.on_frame(3.0) {
            self.func_8084409c(env, self.linear_velocity + 8.0, 12.0);
        }
    }

    /// `Player_Action_808464B0`: putting it down: on frame 4 it stops (no speed, no fall) and is
    /// let go; a Bombchu put down goes on to first person (`func_8083B8F4`).
    fn action_808464b0(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.skel.update(data) {
            self.func_80839F90(data);
            return;
        }
        if self.skel.on_frame(4.0) {
            let held = self.held_actor;
            if !self.func_80835644(env, held) {
                let h = held.expect("checked by func_80835644");
                let bombchu = env.target(h).is_some_and(|a| a.id == ACTOR_EN_BOM_CHU);
                self.play_requests.push(PlayRequest::PutDown(h));
                self.func_80834644(data);
                if bombchu {
                    self.func_8083b8f4(env);
                }
            }
        }
    }

    /// `Player_Action_80846120`: a `Bg_Heavy_Block` lifted (from the 21st frame after the
    /// animation's end, Player's items again, or `link_normal_heavy_carry_end`): taken on frame 41,
    /// thrown on 229 (40 along its pitch, gravity -2, at most 30 a frame).
    fn action_80846120(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) && {
            let v = self.action_var2;
            self.action_var2 += 1;
            v > 20
        } {
            if !self.action_handler_13(env) {
                self.func_8083A098(data, data.anim("link_normal_heavy_carry_end"));
            }
        } else if self.skel.on_frame(41.0) {
            if let Some(h) = self.interact_range_actor {
                self.held_actor = Some(h);
                self.actor.child = Some(h);
                self.play_requests.push(PlayRequest::Lift { actor: h, bg_check_clear: 0 });
                self.play_requests.push(PlayRequest::HoldHeavyBlock { actor: h, hand: self.left_hand_pos });
            }
        } else if self.skel.on_frame(229.0) {
            if let Some(h) = self.held_actor {
                let rot_x = env.target(h).map(|a| a.shape_rot.x).unwrap_or(0);
                self.play_requests.push(PlayRequest::Launch { actor: h, speed: sin_s(rot_x) * 40.0, velocity_y: cos_s(rot_x) * 40.0, gravity: -2.0, min_velocity_y: -30.0 });
            }
            self.detach_held_actor(data);
        } else {
            self.process_anim_sfx_list(env.audio.player_anim_sfx("D_8085461C"));
        }
    }

    /// `Player_Action_80846260`: a silver rock lifted on frame 27 (the voice on 25), then held
    /// (`link_silver_wait`) until A, B, C-Left, C-Down or C-Right throws it.
    fn action_80846260(&mut self, env: &Env) {
        let data = env.data;
        self.decelerate_to_zero();
        if self.skel.update(data) {
            self.skel.play_loop(data, data.anim("link_silver_wait"));
            self.action_var2 = 1;
        } else if self.action_var2 == 0 {
            if self.skel.on_frame(27.0) {
                if let Some(h) = self.interact_range_actor {
                    self.held_actor = Some(h);
                    self.actor.child = Some(h);
                    self.play_requests.push(PlayRequest::Lift { actor: h, bg_check_clear: 0 });
                }
            } else if self.skel.on_frame(25.0) {
                self.play_voice_sfx(NA_SE_VO_LI_SWORD_L);
            }
        } else if self.input.press.button & CARRY_RELEASE_BUTTONS != 0 {
            self.setup_action(data, Action::SilverThrow, 1);
            self.skel.play_once(data, data.anim("link_silver_throw"));
        }
    }

    /// `Player_Action_80846358`: the silver rock thrown on frame 6 (10 along Link's facing, 20 up).
    fn action_80846358(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            self.func_80839F90(data);
            return;
        }
        if self.skel.on_frame(6.0) {
            if let Some(h) = self.held_actor {
                self.play_requests.push(PlayRequest::Throw { actor: h, yaw: self.actor.shape_rot.y, speed: 10.0, velocity_y: 20.0 });
            }
            self.func_80834644(data);
            self.play_sfx(NA_SE_PL_THROW);
            self.play_voice_sfx(NA_SE_VO_LI_SWORD_N);
        }
    }

    /// `Player_Action_80846408`: tugging at what won't come up (`link_normal_nocarry_free_wait` for
    /// 15 frames), then letting go (`link_normal_nocarry_free_end`), not carrying, with a grunt.
    fn action_80846408(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            self.skel.play_loop(data, data.anim("link_normal_nocarry_free_wait"));
            self.action_var2 = 15;
            return;
        }
        if self.action_var2 != 0 {
            self.action_var2 -= 1;
            if self.action_var2 == 0 {
                self.func_8083A098(data, data.anim("link_normal_nocarry_free_end"));
                self.state1 &= !STATE1_11;
                self.play_voice_sfx(NA_SE_VO_LI_DAMAGE_S);
            }
        }
    }

    /// `func_8083E4C4`: an item already had is given without holding it up: a drop over Link's
    /// head (unless the table says 0x80), and `Item_Give` unless the drop gives it itself.
    fn func_8083E4C4(&mut self, gi: oot_game::item::GetItemEntry) {
        use crate::en_item00::*;
        let drop_type = (gi.field & 0x1F) as i16;
        if gi.field & 0x80 == 0 {
            self.play_requests.push(PlayRequest::DropCollectible { pos: self.actor.world_pos, params: drop_type | i16::MIN });
            if !matches!(drop_type, ITEM00_BOMBS_A | ITEM00_ARROWS_SMALL | ITEM00_ARROWS_MEDIUM | ITEM00_ARROWS_LARGE | ITEM00_RUPEE_GREEN | ITEM00_RUPEE_BLUE | ITEM00_RUPEE_RED | ITEM00_RUPEE_PURPLE | ITEM00_RUPEE_ORANGE) {
                self.play_requests.push(PlayRequest::ItemGive(gi.item_id));
            }
        } else {
            self.play_requests.push(PlayRequest::ItemGive(gi.item_id));
        }
        let id = if self.get_item_id < 0 { oot_game::audio::sfx::NA_SE_SY_GET_BOXITEM } else { oot_game::audio::sfx::NA_SE_SY_GET_ITEM };
        self.sfx(PlayerSfx::NoPos(id));
    }

    /// `Player_SetTurnAroundCamera`: the turn-around camera (`Player_RequestCameraSetting(CAM_SET_TURN_AROUND)`), told what
    /// kind of item it's for (`Camera_SetCameraData(4, arg1)`: 9 for a held-up item, 8 when
    /// surfacing with one).
    fn set_turn_around_camera(&mut self, arg1: i16) {
        self.play_requests.push(PlayRequest::CamSetting(oot_game::camera::CAM_SET_TURN_AROUND));
        self.play_requests.push(PlayRequest::SetCameraData { data2: arg1 });
    }

    /// `func_8083A434`: the get-item action, once the item in hand is away. A heart container
    /// holds 20 frames longer; a chest's item (negative) first waits for the opening animation.
    fn func_8083A434(&mut self, data: &GameData) {
        self.setup_action_preserve_anim_movement(data, Action::GetItem, 0);
        self.state1 |= STATE1_10 | STATE1_29;
        if self.get_item_id == oot_game::item::GI_HEART_CONTAINER_2 {
            self.action_var2 = 20;
        } else if self.get_item_id >= 0 {
            self.action_var2 = 1;
        } else {
            self.get_item_id = -self.get_item_id;
        }
    }

    /// `func_808332F4`: the item appears over Link's head (`unk_862`, its draw id plus one).
    fn func_808332F4(&mut self, env: &Env) {
        if let Some(gi) = env.items.get_item(self.get_item_id) {
            self.unk_862 = (gi.gi as i16).abs();
        }
    }

    /// `func_8084DF6C`: the item is put away; the camera is told the get-item is over.
    fn func_8084DF6C(&mut self) {
        self.unk_862 = 0;
        self.state1 &= !(STATE1_10 | STATE1_11);
        self.get_item_id = oot_game::item::GI_NONE;
        self.play_requests.push(PlayRequest::CamDone);
    }

    /// `func_8084DFAC`: and Link stands again.
    fn func_8084DFAC(&mut self, data: &GameData) {
        self.func_8084DF6C();
        self.apply_yaw_from_anim();
        self.func_8083C0E8(data);
        self.current_yaw = self.actor.shape_rot.y;
    }

    /// `func_8084DFF4`: the first time, the item's text (`Message_StartTextbox` with Player as
    /// the talker), `Item_Give` and the item's fanfare; then waiting for the text to close.
    /// True once it has.
    fn func_8084DFF4(&mut self, env: &Env) -> bool {
        use oot_game::item::*;
        if self.get_item_id == GI_NONE {
            return true;
        }
        if self.action_var1 == 0 {
            let Some(gi) = env.items.get_item(self.get_item_id).copied() else { return true };
            self.action_var1 = 1;
            self.play_requests.push(PlayRequest::StartTextbox { text_id: gi.text_id as u16, actor: env.me });
            self.play_requests.push(PlayRequest::ItemGive(gi.item_id));
            self.play_requests.push(PlayRequest::GetItemFanfare(self.get_item_id));
        } else if env.msg_state == oot_game::message::TEXT_STATE_CLOSING {
            if self.get_item_id == GI_SILVER_GAUNTLETS {
                // The Silver Gauntlets: Nabooru's capture (gDesertColossusNabooruCapturedCs).
                {
                    let mut io = env.io.borrow_mut();
                    io.transition.next_entrance_index = ENTR_DESERT_COLOSSUS_0;
                    io.transition.trigger = TRANS_TRIGGER_START;
                    io.save.next_cutscene_index = 0xFFF1;
                    io.transition.ty = TRANS_TYPE_SANDSTORM_END;
                }
                self.state1 &= !STATE1_29;
                self.try_cs_action(env, None, 8);
            }
            self.get_item_id = GI_NONE;
        }
        false
    }

    /// `Player_Action_8084E6D4`: getting an item.
    /// - From a chest (`av2.actionVar2` 0): the opening animation plays (with the child's sounds);
    ///   at its end Link turns to hold the item up (`link_demo_get_itemA`, or `_itemB` after
    ///   the kick) with the turn-around camera.
    /// - Holding up (`get_itemB` turns Link to face the camera): on frame 21 the item appears
    ///   over his head; each time the animation ends the text runs (`func_8084DFF4`), and when
    ///   it's closed and the hearts have counted in, Link stands (`func_8084DFAC`), or talks to
    ///   whoever gave the item.
    ///
    /// An ice trap (`GI_ICE_TRAP`) freezes Link as the opening ends, without hurting him. (The C
    /// checks twice, and the second check's other side, an Arwing `En_Clear_Tag` over his head, is
    /// never reached.)
    fn action_8084e6d4(&mut self, env: &Env) {
        let data = env.data;
        if self.skel.update(data) {
            if self.action_var2 != 0 {
                if self.action_var2 >= 2 {
                    self.action_var2 -= 1;
                }
                if self.func_8084DFF4(env) && self.action_var2 == 1 {
                    let cond = (self.target_actor.is_some() && (self.exchange_item_id as i8) < 0) || self.state3 & STATE3_5 != 0;
                    let health_accumulator = env.io.borrow().save.health_accumulator;
                    if cond || health_accumulator == 0 {
                        if cond {
                            self.func_8084DF6C();
                            self.exchange_item_id = 0;
                            if !self.func_8084b4d4(env)
                                && let Some(t) = self.target_actor
                                && let Some(text) = env.actors.actor(t).map(|a| a.text_id)
                            {
                                self.start_talking(env, t, text);
                            }
                        } else {
                            self.func_8084DFAC(data);
                        }
                    }
                }
            } else {
                self.finish_anim_movement();
                if self.get_item_id == oot_game::item::GI_ICE_TRAP {
                    self.state1 &= !(STATE1_10 | STATE1_11);
                    self.actor.col_chk_info.damage = 0;
                    self.func_80837C0C(env, PLAYER_HIT_RESPONSE_FROZEN, 0.0, 0.0, 0, 20);
                    return;
                }
                let a = if self.skel.animation == data.anim("link_normal_box_kick") { "link_demo_get_itemB" } else { "link_demo_get_itemA" };
                self.skel.play_once_set_speed(data, data.anim(a), 2.0 / 3.0);
                self.action_var2 = 2;
                self.set_turn_around_camera(9);
            }
        } else {
            if self.action_var2 == 0 {
                if !self.adult {
                    self.process_anim_sfx_list(env.audio.player_anim_sfx("D_808549E0"));
                }
                return;
            }
            if self.skel.animation == data.anim("link_demo_get_itemB") {
                scaled_step_to_s(&mut self.actor.shape_rot.y, env.cam_dir_yaw.wrapping_add(i16::MIN), 4000);
            }
            if self.skel.on_frame(21.0) {
                self.func_808332F4(env);
            }
        }
    }

    /// `Player_UpdateInterface`: what the A button would do (`Interface_SetDoAction`), when no message
    /// is open (the crawlspace's "Enter" when `Player_TryEnteringCrawlspace` lines Link up with one;
    /// "Reel" with the fishing line out). The ocarina's action (`Player_Action_8084E3C4`)
    /// never runs, so its exception doesn't apply.
    fn update_interface(&mut self, env: &Env) {
        use oot_game::interface::*;
        if env.msg_state != oot_game::message::TEXT_STATE_NONE || !self.is_link() {
            return;
        }
        let sp20 = self.control_stick_directions[self.control_stick_data_index as usize];
        let sp1c = self.func_808332B8();
        let mut do_action = DO_ACTION_NONE;
        if !self.player_in_cs_mode(env) {
            if self.state1 & STATE1_20 != 0 {
                do_action = DO_ACTION_RETURN;
            } else if self.held_item_ap == env.data.items.ap("FISHING_POLE") && self.unk_860 != 0 {
                if self.unk_860 == 2 {
                    do_action = DO_ACTION_REEL;
                }
            } else if self.state2 & STATE2_18 == 0 {
                let target_category = self.target_actor.and_then(|h| env.actors.actor(h)).map(|a| a.category);
                let held = self.held_actor.and_then(|h| env.actors.actor(h)).map(|a| a.id);
                if self.door_type != PLAYER_DOORTYPE_NONE && (self.state1 & STATE1_11 == 0 || held == Some(ACTOR_EN_RU1)) {
                    do_action = DO_ACTION_OPEN;
                } else if (self.state1 & STATE1_11 == 0 || self.held_actor.is_none())
                    && self.interact_range_actor.is_some()
                    && ((!sp1c && self.get_item_id == oot_game::item::GI_NONE) || (self.get_item_id < 0 && self.state1 & STATE1_27 == 0))
                {
                    // A chest (a negative get-item id), or something to pick up; the Master Sword's
                    // pedestal for the adult.
                    let toki_swd = self.interact_range_actor.and_then(|h| env.actors.actor(h)).is_some_and(|a| a.id == ACTOR_BG_TOKI_SWD);
                    do_action = if self.get_item_id < 0 {
                        DO_ACTION_OPEN
                    } else if toki_swd && self.adult {
                        DO_ACTION_DROP
                    } else {
                        DO_ACTION_GRAB
                    };
                } else if !sp1c && self.state2 & STATE2_0 != 0 {
                    do_action = DO_ACTION_GRAB;
                } else if self.state2 & STATE2_2 != 0 || (self.state1 & STATE1_23 == 0 && self.ride_actor.is_some()) {
                    do_action = DO_ACTION_CLIMB;
                } else if self.state1 & STATE1_23 != 0
                    && !self.ride_actor.and_then(|h| crate::en_horse::ridden(env.actors, h)).is_some_and(|horse| horse.check_4())
                    && self.action != Action::Dismount
                {
                    if self.state2 & STATE2_1 != 0 && target_category.is_some() {
                        do_action = if target_category == Some(ACTORCAT_NPC) { DO_ACTION_SPEAK } else { DO_ACTION_CHECK };
                    } else if !self.func_8002dd78() && self.state1 & STATE1_20 == 0 {
                        do_action = DO_ACTION_FASTER;
                    }
                } else if self.state2 & STATE2_1 != 0 && target_category.is_some() {
                    do_action = if target_category == Some(ACTORCAT_NPC) { DO_ACTION_SPEAK } else { DO_ACTION_CHECK };
                } else if self.state1 & (STATE1_13 | STATE1_21) != 0 || (self.state1 & STATE1_23 != 0 && self.state2 & STATE2_22 != 0) {
                    do_action = DO_ACTION_DOWN;
                } else if self.state2 & STATE2_16 != 0 {
                    do_action = DO_ACTION_ENTER;
                } else if self.state1 & STATE1_11 != 0 && self.get_item_id == oot_game::item::GI_NONE && let Some(h) = self.held_actor {
                    // Carrying: throw or put down, on the ground (a cucco in the air too).
                    if self.grounded() || held == Some(ACTOR_EN_NIW) {
                        do_action = if !self.can_throw_carried_actor(env.actors.actor(h)) { DO_ACTION_DROP } else { DO_ACTION_THROW };
                    }
                } else if self.state1 & STATE1_27 == 0 && self.func_8083a0d4() && self.get_item_id < oot_game::item::GI_MAX {
                    do_action = DO_ACTION_GRAB;
                } else if self.state2 & STATE2_11 != 0 {
                    // D_80854784[CUR_UPG_VALUE(UPG_SCALE)] less the depth, per 40.
                    let sp24 = ((Self::dive_depth(env) - self.actor.y_dist_to_water) / 40.0) as i32;
                    do_action = DO_ACTION_1 + sp24.clamp(0, 7) as u16;
                } else if sp1c && self.state2 & STATE2_10 == 0 {
                    do_action = DO_ACTION_DIVE;
                } else if !sp1c && (self.state1 & STATE1_22 == 0 || self.is_z_targeting() || !(!self.adult && self.current_shield == 2)) {
                    let behavior_2 = env.room_behavior_type1 == 2;
                    if self.state1 & STATE1_14 == 0
                        && sp20 <= 0
                        && (self.state1 & STATE1_4 != 0 || (self.s.floor_type != FLOOR_TYPE_7 && (self.friendly_lock_on_or_parallel() || (!behavior_2 && self.state1 & STATE1_22 == 0 && sp20 == 0))))
                    {
                        do_action = DO_ACTION_ATTACK;
                    } else if !behavior_2 && self.is_z_targeting() && sp20 > 0 {
                        do_action = DO_ACTION_JUMP;
                    } else if self.held_item_ap >= env.data.items.ap("SWORD_MASTER") || (self.state2 & (1 << 20) != 0 && env.target.arrow_pointed.is_none()) {
                        do_action = DO_ACTION_PUTAWAY;
                    }
                }
            }
        }
        if do_action != DO_ACTION_PUTAWAY {
            self.put_away_cooldown_timer = 20;
        } else if self.put_away_cooldown_timer != 0 {
            do_action = DO_ACTION_NONE;
            self.put_away_cooldown_timer -= 1;
        }
        self.play_requests.push(PlayRequest::DoAction(do_action));
        // Interface_SetNaviCall: Navi calls while she has something to say.
        if self.state2 & STATE2_21 != 0 {
            if self.focus_actor.is_some() {
                self.play_requests.push(PlayRequest::NaviCall(0x1E));
            } else {
                self.play_requests.push(PlayRequest::NaviCall(0x1D));
            }
            self.play_requests.push(PlayRequest::NaviCall(0x1E));
        } else {
            self.play_requests.push(PlayRequest::NaviCall(0x1F));
        }
    }

    // ================================================================================
    // Colliders (the end of Player_UpdateCommon, and Player_PostLimbDrawGameplay)

    /// The end of `Player_UpdateCommon`: the body cylinder from the last draw's body parts,
    /// registered for OC and AC.
    fn update_colliders(&mut self, play: &mut PlayState) {
        self.door_type = PLAYER_DOORTYPE_NONE;
        self.knockback_type = 0;
        self.auto_lock_on_actor = None;
        // The talk offers of this frame end here (they're made again next frame), unless one
        // was accepted (ACTOR_FLAG_TALK).
        if self.actor.flags & ACTOR_FLAG_TALK == ACTOR_FLAG_TALK {
            self.target_actor_distance = 0.0;
        } else {
            self.target_actor = None;
            self.target_actor_distance = f32::MAX;
            self.exchange_item_id = 0;
        }
        // The get-item offers too (made again next frame), unless Player holds what offered.
        if self.state1 & STATE1_11 == 0 {
            self.interact_range_actor = None;
            self.get_item_direction = 0x6000;
        }
        self.closest_secret_dist_sq = f32::MAX;
        // rideActor: kept only while Link is on it (a horse offers itself again next frame).
        if self.actor.parent.is_none() {
            self.ride_actor = None;
        }
        // Navi's text is set again by her next update.
        self.navi_text_id = 0;
        // The ocarina's listener: asked for again each frame.
        if self.state2 & STATE2_25 == 0 {
            self.unk_6a8 = None;
        }
        self.state2 &= !STATE2_23;
        let mut temp_f0 = self.actor.world_pos.y - self.actor.prev_pos.y;
        let bp = &self.body_parts_pos;
        let mut phi_f12 = (bp[BODYPART_L_FOOT].y + bp[BODYPART_R_FOOT].y) * 0.5 + temp_f0;
        temp_f0 += bp[BODYPART_HEAD].y + 10.0;
        self.cylinder.dim.height = (temp_f0 - phi_f12) as i16;
        if self.cylinder.dim.height < 0 {
            phi_f12 = temp_f0;
            self.cylinder.dim.height = -self.cylinder.dim.height;
        }
        self.cylinder.dim.y_shift = (phi_f12 - self.actor.world_pos.y) as i16;
        if self.state1 & STATE1_22 != 0 {
            self.cylinder.dim.height = (self.cylinder.dim.height as f32 * 0.8) as i16;
        }
        self.cylinder.update(&self.actor);
        let invincibility_timer = self.invincibility_timer;
        if self.state2 & STATE2_14 == 0 {
            if self.state1 & (STATE1_7 | STATE1_13 | STATE1_14 | STATE1_23) == 0 {
                play.collision_check_set_oc(&self.actor, COLLIDER_CYLINDER, &mut self.cylinder);
            }
            if self.state1 & (STATE1_7 | STATE1_26) == 0 && invincibility_timer <= 0 {
                play.collision_check_set_ac(&self.actor, COLLIDER_CYLINDER, &mut self.cylinder);
                if invincibility_timer < 0 {
                    play.collision_check_set_at(&self.actor, COLLIDER_CYLINDER, &mut self.cylinder);
                }
            }
        }
    }

    /// `Player_UpdateCommon`'s last lines: the mass; then the per-frame resets of the AC and the
    /// sword's AT.
    fn reset_colliders(&mut self) {
        use cc::ColliderShape;
        self.actor.col_chk_info.mass = if self.state1 & (STATE1_7 | STATE1_28 | STATE1_29) != 0 { cc::MASS_IMMOVABLE } else { 50 };
        self.state3 &= !(1 << 2);
        self.cylinder.reset_ac();
        self.melee_weapon_quads[0].reset_at();
        self.melee_weapon_quads[1].reset_at();
        self.shield_quad.reset_ac();
        self.shield_quad.reset_at();
    }

    /// `bodyPartsPos`: each body part's limb origin, as `Player_PostLimbDrawGameplay` records it
    /// from the matrix the limb drew with (after the foot IK and the look rotations). Returns
    /// every limb's world matrix.
    fn update_body_parts(&mut self, data: &GameData) -> Vec<glam::Mat4> {
        let rig = &data.rigs[if self.adult { 0 } else { 1 }];
        let bones = pose(rig, &self.draw_joints(), &self.look_rotations(), data.limb("HEAD"), data.limb("UPPER"));
        let r = self.actor.shape_rot;
        let root = oot_game::footik::actor_matrix(self.actor.world_pos, self.actor.shape_y_offset, [r.x, r.y, r.z]);
        let world: Vec<glam::Mat4> = bones.iter().map(|b| root * *b).collect();
        for (i, name) in BODYPART_LIMBS.iter().enumerate() {
            self.body_parts_pos[i] = world[data.limb(name)].transform_point3(Vec3::ZERO);
        }
        // Player_PostLimbDrawGameplay, PLAYER_LIMB_HEAD: actor.focus.pos is
        // sPlayerFocusOffsetFromHead (1100, -700, 0) in the head limb's space, as drawn (the look
        // rotations in): what Navi's point, the attention system and first person's camera
        // (Camera_Subj3, Actor_GetFocus) read.
        self.actor.focus_pos = world[data.limb("HEAD")].transform_point3(Vec3::new(1100.0, -700.0, 0.0));
        // Actor_SetFeetPos: sLeftRightFootLimbModelFootPos[linkAge] in each foot's space.
        let foot = if self.adult { Vec3::new(200.0, 300.0, 0.0) } else { Vec3::new(200.0, 200.0, 0.0) };
        self.actor.shape_feet_pos = [world[data.limb("L_FOOT")].transform_point3(foot), world[data.limb("R_FOOT")].transform_point3(foot)];
        world
    }

    /// `this->rightHandType == PLAYER_MODELTYPE_RH_SHIELD`: the model group's right hand
    /// (`gPlayerModelTypes`), or the shield held up (`Player_SetModelsForHoldingShield`).
    /// `rightHandType` is `PLAYER_MODELTYPE_RH_BOW_SLINGSHOT` or `_2` (not holding the shield).
    fn right_hand_is_bow_slingshot(&self, play: &PlayState) -> bool {
        if self.holding_shield {
            return false;
        }
        let rules = &play.rules;
        let name = play.data.items.model_group_names.get(self.model_group).map(String::as_str).unwrap_or("");
        rules.model_group(name).is_some_and(|g| {
            let r = rules.model_groups[g].right;
            r == rules.model_type("RH_BOW_SLINGSHOT") || r == rules.model_type("RH_BOW_SLINGSHOT_2")
        })
    }

    /// `this->rightHandType == PLAYER_MODELTYPE_RH_HOOKSHOT` (not holding the shield).
    pub(crate) fn right_hand_is_hookshot(&self, play: &PlayState) -> bool {
        if self.holding_shield {
            return false;
        }
        let rules = &play.rules;
        let name = play.data.items.model_group_names.get(self.model_group).map(String::as_str).unwrap_or("");
        rules.model_group(name).is_some_and(|g| rules.model_groups[g].right == rules.model_type("RH_HOOKSHOT"))
    }

    /// `Player_PostLimbDrawGameplay`, `PLAYER_LIMB_R_HAND`, with the hookshot or longshot in hand:
    /// `unk_3C8` (`D_80126184` in the hand's space); the hook held, at `D_80126190` and turned with
    /// the hand (`Matrix_RotateZYX(0, -0x4000, -0x4000)`); aiming in first person
    /// (`func_8002DD78`), the reticle (`Player_DrawHookshotReticle`: the line from (-500, -100, 0)
    /// to 38,600 ahead, 77,600 for the longshot, against every surface, from 500, 300 along the
    /// hand).
    fn post_limb_draw_r_hand_hookshot(&mut self, play: &mut PlayState, hand: glam::Mat4) {
        self.hookshot_reticle = None;
        if self.actor.scale.y < 0.0 || !self.holds_hookshot_ap() {
            return;
        }
        let mut mf = oot_game::sys_matrix::MtxF::from_mat4(hand);
        self.unk_3c8 = mf.mult_vec3f(Vec3::new(100.0, 1500.0, 0.0));
        let Some(h) = self.held_actor else { return };
        let pos = mf.mult_vec3f(Vec3::new(100.0, 1640.0, 0.0));
        mf.rotate_zyx(0, -0x4000, -0x4000);
        let r = mf.to_yxz_rot_s(false);
        if let Some(a) = play.actors.actor_mut(h) {
            a.world_pos = pos;
            a.world_rot = Rot { x: r[0], y: r[1], z: r[2] };
            a.shape_rot = a.world_rot;
        }
        if self.func_8002dd78() {
            mf.translate(500.0, 300.0, 0.0);
            let far = if self.held_item_ap == PLAYER_IA_HOOKSHOT { 38600.0 } else { 77600.0 };
            let from = mf.mult_vec3f(Vec3::new(-500.0, -100.0, 0.0));
            let to = mf.mult_vec3f(Vec3::new(-500.0, -100.0, far));
            // BgCheck_AnyLineTest3: walls, floors, ceilings, one face.
            self.hookshot_reticle = play.col.any_line_test3(from, to, true, true, true, true).map(|(p, _)| p);
        }
    }

    fn right_hand_is_shield(&self, play: &PlayState) -> bool {
        if self.right_hand_ff {
            return false;
        }
        if self.holding_shield {
            return true;
        }
        let rules = &play.rules;
        let name = play.data.items.model_group_names.get(self.model_group).map(String::as_str).unwrap_or("");
        rules.model_group(name).is_some_and(|g| rules.model_groups[g].right == rules.model_type("RH_SHIELD"))
    }

    /// `Player_UpdateShieldCollider`: while shielding, the shield's quad from the limb's matrix,
    /// its material the shield's (`shieldColMaterials`: the Deku Shield wood, the others metal),
    /// registered for AC and AT.
    fn update_shield_collider(&mut self, play: &mut PlayState, mtx: glam::Mat4, quad_src: &[Vec3; 4]) {
        const SHIELD_COL_MATERIALS: [u8; 4] = [cc::COL_MATERIAL_METAL, cc::COL_MATERIAL_WOOD, cc::COL_MATERIAL_METAL, cc::COL_MATERIAL_METAL];
        if self.state1 & STATE1_22 != 0 {
            self.shield_quad.base.col_type = SHIELD_COL_MATERIALS[self.current_shield as usize];
            let d = quad_src.map(|v| mtx.transform_point3(v));
            self.shield_quad.set_vertices(d[0], d[1], d[2], d[3]);
            play.collision_check_set_ac(&self.actor, COLLIDER_SHIELD, &mut self.shield_quad);
            play.collision_check_set_at(&self.actor, COLLIDER_SHIELD, &mut self.shield_quad);
        }
    }

    /// `Player_PostLimbDrawGameplay`, `PLAYER_LIMB_R_HAND`: `sGetItemRefPos`, where the held-up
    /// item floats: the left hand while an exchange item is shown outside the get-item action,
    /// else between the hands.
    fn get_item_ref_pos(&self) -> Vec3 {
        if self.state1 & STATE1_10 == 0 && self.unk_862 != 0 && self.exchange_item_id != 0 {
            self.left_hand_pos
        } else {
            (self.body_parts_pos[BODYPART_R_HAND] + self.left_hand_pos) * 0.5
        }
    }

    /// `Player_PostLimbDrawGameplay` for `PLAYER_LIMB_L_HAND`, the weapon part. With a Deku Stick
    /// in use, its tip (`unk_85C × 5000` along the hand) is tracked every frame: the weapon info
    /// while it swings, else just the tip (what the torches and webs read); the stick's list is
    /// drawn by `draw`. Otherwise, with a weapon active, its tip and base from the hand's matrix
    /// and the quads.
    fn post_limb_draw_l_hand(&mut self, play: &mut PlayState, hand: glam::Mat4) {
        if self.item_ap == play.data.items.ap("DEKU_STICK") {
            if self.actor.scale.y >= 0.0 {
                let tips = self.calc_melee_weapon_tip_positions(hand, self.unk_85c * 5000.0);
                if self.melee_weapon_state != 0 {
                    self.update_melee_weapon_info(play, hand, tips);
                } else {
                    self.melee_weapon_info[0].tip = tips[0];
                }
            }
        } else if self.actor.scale.y >= 0.0 && self.melee_weapon_state != 0 {
            // Player_HoldsBrokenKnife: never (child Link). sMeleeWeaponLengths[Player_GetMeleeWeaponHeld].
            let len = MELEE_WEAPON_LENGTHS[Self::melee_weapon(self.held_item_ap) as usize];
            let tips = self.calc_melee_weapon_tip_positions(hand, len);
            self.update_melee_weapon_info(play, hand, tips);
        }
        // (A bottle in the left hand, PLAYER_MODELTYPE_LH_BOTTLE: drawn by `draw`.)
        if self.actor.scale.y >= 0.0 {
            if !self.holds_hookshot(&play.data)
                && let Some(h) = self.held_actor
            {
                if self.state1 & STATE1_9 != 0 {
                    // The seed or arrow in hand, drawn back: at D_80126128 from the hand, turned
                    // by Matrix_RotateZYX(0x69E8, -0x5708, 0x458E).
                    let mut mf = oot_game::sys_matrix::MtxF::from_mat4(hand);
                    let pos = mf.mult_vec3f(Vec3::new(398.0, 1419.0, 244.0));
                    mf.rotate_zyx(0x69E8, -0x5708, 0x458E);
                    let r = mf.to_yxz_rot_s(false);
                    if let Some(a) = play.actors.actor_mut(h) {
                        a.world_pos = pos;
                        a.world_rot = Rot { x: r[0], y: r[1], z: r[2] };
                        a.shape_rot = a.world_rot;
                    }
                } else if self.state1 & STATE1_11 != 0 {
                    // Carried: pitched with the hand (ACTOR_FLAG_CARRY_X_ROT_INFLUENCE), else
                    // turned with Link.
                    let r = oot_game::sys_matrix::MtxF::from_mat4(hand).to_yxz_rot_s(false);
                    let (unk_3bc, yaw) = (self.unk_3bc, self.actor.shape_rot.y);
                    if let Some(a) = play.actors.actor_mut(h) {
                        if a.flags & ACTOR_FLAG_CARRY_X_ROT_INFLUENCE != 0 {
                            a.world_rot.x = r[0].wrapping_sub(unk_3bc[0]);
                            a.shape_rot.x = a.world_rot.x;
                        } else {
                            a.world_rot.y = yaw.wrapping_add(unk_3bc[1]);
                            a.shape_rot.y = a.world_rot.y;
                        }
                    }
                }
            } else {
                // Nothing held: the hand's matrix (mf_9E0: the spin attack's effects read it)
                // and its rotation (the carry's unk_3BC).
                self.mf_9e0 = hand;
                self.unk_3bc = oot_game::sys_matrix::MtxF::from_mat4(hand).to_yxz_rot_s(false);
            }
        }
    }

    /// `Player_PostLimbDrawGameplay`, `PLAYER_LIMB_R_HAND`: what Player carries (or holds that
    /// isn't the bow's, slingshot's or hookshot's) is at `sGetItemRefPos`, unless an item is held
    /// up over his head.
    fn post_limb_draw_r_hand_held(&mut self, play: &mut PlayState) {
        if self.actor.scale.y >= 0.0
            && self.unk_862 == 0
            && !self.func_8002dd6c()
            && let Some(h) = self.held_actor
        {
            let pos = self.get_item_ref_pos();
            if let Some(a) = play.actors.actor_mut(h) {
                a.world_pos = pos;
            }
        }
    }

    /// `Player_PostLimbDrawGameplay`'s `PLAYER_LIMB_R_HAND` with the bow or slingshot in the right
    /// hand: drawn back (`PLAYER_STATE1_9`, `unk_860` positive, `unk_834` at most 10), the
    /// string's stretch (`unk_858`) is its point's distance from the hand less 3, by 1.6, at most
    /// 1, and its spring's speed (`unk_85C`) -0.5. Draw-time state.
    fn post_limb_draw_r_hand_string(&mut self, hand: glam::Mat4) {
        if self.state1 & STATE1_9 != 0 && self.unk_860 >= 0 && self.unk_834 <= 10 {
            let pos = BOW_SLINGSHOT_STRING[(!self.adult) as usize].2;
            let sp90 = hand.transform_point3(pos);
            let dist = self.body_parts_pos[BODYPART_R_HAND].distance(sp90);
            self.unk_858 = dist - 3.0;
            if dist < 3.0 {
                self.unk_858 = 0.0;
            } else {
                self.unk_858 *= 1.6;
                if self.unk_858 > 1.0 {
                    self.unk_858 = 1.0;
                }
            }
            self.unk_85c = -0.5;
        }
    }

    /// `Player_CalcMeleeWeaponTipPositions` with `sMeleeWeaponTipOffsetFromLeftHand0.x` = `len`: the
    /// far edge is 1200 longer, and longer still in a combo's third attack.
    fn calc_melee_weapon_tip_positions(&mut self, hand: glam::Mat4, len: f32) -> [Vec3; 3] {
        let melee_weapon_tip_offset_from_left_hand0 = Vec3::new(len, 400.0, 0.0);
        let mut x = len;
        if self.unk_845 >= 3 {
            // As written: drawing advances unk_845 while the combo attack is active.
            self.unk_845 += 1;
            x *= 1.0 + ((9 - self.unk_845) as f32 * 0.1);
        }
        x += 1200.0;
        let melee_weapon_tip_offset_from_left_hand1 = Vec3::new(x, -400.0, 1000.0);
        let melee_weapon_tip_offset_from_left_hand2 = Vec3::new(x, 1400.0, -1000.0);
        [hand.transform_point3(melee_weapon_tip_offset_from_left_hand0), hand.transform_point3(melee_weapon_tip_offset_from_left_hand1), hand.transform_point3(melee_weapon_tip_offset_from_left_hand2)]
    }

    /// `Player_UpdateMeleeWeaponInfo`: the first edge, added to the sword's trail when it moved
    /// (not while shielding), then while the weapon swings (not a spin, unless
    /// `PLAYER_STATE2_17`) the two quads.
    fn update_melee_weapon_info(&mut self, play: &mut PlayState, hand: glam::Mat4, tips: [Vec3; 3]) {
        let bases = S_MELEE_WEAPON_BASE_OFFSET_FROM_LEFT_HAND0.map(|v| hand.transform_point3(v));
        if update_weapon_info(play, &self.actor, None, &mut self.melee_weapon_info[0], tips[0], bases[0])
            && self.state1 & STATE1_22 == 0
            && let Some(b) = play.effect_blure_mut(self.melee_weapon_effect_index)
        {
            b.add_vertex(self.melee_weapon_info[0].tip, self.melee_weapon_info[0].base);
        }
        let spin = play.data.items.mwa("SPIN_ATTACK_1H");
        if self.melee_weapon_state > 0 && (self.melee_weapon_animation < spin || self.state2 & STATE2_17 != 0) {
            let [q0, q1] = &mut self.melee_weapon_quads;
            update_weapon_info(play, &self.actor, Some((COLLIDER_SWORD_0, q0)), &mut self.melee_weapon_info[1], tips[1], bases[1]);
            update_weapon_info(play, &self.actor, Some((COLLIDER_SWORD_1, q1)), &mut self.melee_weapon_info[2], tips[2], bases[2]);
        }
    }

    // ================================================================================
    // Draw-time state

    /// The joint table the skeleton is drawn with, including
    /// `Player_OverrideLimbDrawGameplayCommon`'s child root scaling and the `unk_6C4` sink.
    pub fn draw_joints(&self) -> eng_anim::anim::JointTable {
        let mut rot: Vec<[i16; 3]> = self.skel.joint.to_vec();
        let mut root = [rot[0][0] as f32, rot[0][1] as f32, rot[0][2] as f32];
        if !self.adult {
            let mf = self.skel.move_flags;
            if mf & 4 == 0 || mf & 1 != 0 {
                root[0] *= 0.64;
                root[2] *= 0.64;
            }
            if mf & 4 == 0 || mf & 2 != 0 {
                root[1] *= 0.64;
            }
        }
        root[1] -= self.unk_6C4;
        rot[0] = [root[0] as i16, root[1] as i16, root[2] as i16];
        eng_anim::anim::JointTable { rot, face: self.skel.face }
    }

    /// Head (x, y, z additions) and upper-body (y, x, z pre-rotations) look/lean angles.
    pub fn look_rotations(&self) -> LookRotations {
        LookRotations {
            head: [self.head_limb_rot_z, self.head_limb_rot_y.wrapping_neg(), self.head_limb_rot_x],
            upper_y: self.upper_limb_rot_y,
            upper_x: self.upper_limb_rot_x,
            upper_z: self.upper_limb_rot_z,
            root_pitch: self.unk_6C2,
        }
    }

    pub fn wall_flag_3(&self) -> bool {
        self.s.wall_flags & WALL_FLAG_3 != 0
    }
}

/// Rotations `Player_OverrideLimbDrawGameplayCommon` applies to the head and upper body.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LookRotations {
    /// Added to the head limb's (x, y, z) rotation.
    pub head: [i16; 3],
    /// Applied before the upper body limb's own transform: RotY, then RotX, then RotZ.
    pub upper_y: i16,
    pub upper_x: i16,
    pub upper_z: i16,
    /// `unk_6C2`: the root limb's pitch while diving (`Player_OverrideLimbDrawGameplayCommon`).
    pub root_pitch: i16,
}

// ================================================================================
// The actor system

/// Player's collider ids (`ActorImpl::collider_mut`).
pub const COLLIDER_CYLINDER: u8 = 0;
pub const COLLIDER_SWORD_0: u8 = 1;
pub const COLLIDER_SWORD_1: u8 = 2;
pub const COLLIDER_SHIELD: u8 = 3;

/// `PLAYER_BODYPART_MAX`, and the limbs of `PLAYER_BODYPART_*` in order: every limb after the
/// root that has a display list (`Player_OverrideLimbDrawGameplayCommon`).
pub const BODYPART_MAX: usize = 18;
/// `func_8084260C`: `src` scattered by up to `arg3` across and `arg4` up, from `arg2` above it.
fn func_8084260c(rand: &mut oot_game::play::Rand, src: Vec3, arg2: f32, arg3: f32, arg4: f32) -> Vec3 {
    let x = (rand.zero_one() * arg3) + src.x;
    let y = (rand.zero_one() * arg4) + (src.y + arg2);
    let z = (rand.zero_one() * arg3) + src.z;
    Vec3::new(x, y, z)
}

const BODYPART_LIMBS: [&str; BODYPART_MAX] =
    ["WAIST", "R_THIGH", "R_SHIN", "R_FOOT", "L_THIGH", "L_SHIN", "L_FOOT", "HEAD", "HAT", "COLLAR", "L_SHOULDER", "L_FOREARM", "L_HAND", "R_SHOULDER", "R_FOREARM", "R_HAND", "SHEATH", "TORSO"];
pub const BODYPART_R_FOOT: usize = 3;
pub const BODYPART_L_FOOT: usize = 6;
pub const BODYPART_HEAD: usize = 7;
pub const BODYPART_L_HAND: usize = 12;
pub const BODYPART_R_HAND: usize = 15;

/// `WeaponInfo`: a weapon edge's tip and base as last drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WeaponInfo {
    pub active: bool,
    pub tip: Vec3,
    pub base: Vec3,
}

/// `D_8085470C` (`z_player.c`): the sword's trail, `EFFECT_BLURE2`: calcMode 0, flags 8, white
/// from 255 (the tip) and 64 (the base) to 0 alpha over 4 frames, drawMode 2 (the smooth one).
pub const D_8085470C: oot_game::effect::blure::EffectBlureInit2 = oot_game::effect::blure::EffectBlureInit2 {
    calc_mode: 0,
    flags: 8,
    add_angle_change: 0,
    p1_start_color: [255, 255, 255, 255],
    p2_start_color: [255, 255, 255, 64],
    p1_end_color: [255, 255, 255, 0],
    p2_end_color: [255, 255, 255, 0],
    elem_duration: 4,
    unk_flag: 0,
    draw_mode: 2,
    mode4_param: 0,
    alt_prim_color: [0, 0, 0, 0],
    alt_env_color: [0, 0, 0, 0],
};

/// `sMeleeWeaponLengths` (`z_player_lib.c`), by `Player_ActionToMeleeWeapon`.
const MELEE_WEAPON_LENGTHS: [f32; 6] = [0.0, 4000.0, 3000.0, 5500.0, 0.0, 2500.0];

/// `sMeleeWeaponBaseOffsetFromLeftHand0`: the sword's base points in the left hand's space.
const S_MELEE_WEAPON_BASE_OFFSET_FROM_LEFT_HAND0: [Vec3; 3] = [Vec3::new(0.0, 400.0, 0.0), Vec3::new(0.0, 1400.0, -1000.0), Vec3::new(0.0, -400.0, 1000.0)];

/// `D_80854488`: per melee weapon (`Player_GetMeleeWeaponHeld() - 1`), the damage type of a
/// slash and of a jump attack.
const D_80854488: [[u32; 2]; 5] = [
    [cc::DMG_SLASH_MASTER, cc::DMG_JUMP_MASTER],
    [cc::DMG_SLASH_KOKIRI, cc::DMG_JUMP_KOKIRI],
    [cc::DMG_SLASH_GIANT, cc::DMG_JUMP_GIANT],
    [cc::DMG_DEKU_STICK, cc::DMG_JUMP_MASTER],
    [cc::DMG_HAMMER_SWING, cc::DMG_HAMMER_JUMP],
];

const NO_TOUCH: ColliderElementDamageInfoAT = ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 };

/// `D_80854624`: the body.
const D_80854624: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: cc::COL_MATERIAL_HIT5, at_flags: cc::AT_NONE, ac_flags: cc::AC_ON | cc::AC_TYPE_ENEMY, oc_flags1: cc::OC1_ON | cc::OC1_TYPE_ALL, oc_flags2: cc::OC2_TYPE_PLAYER, shape: cc::COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: cc::ELEM_MATERIAL_UNK1,
        at_dmg_info: NO_TOUCH,
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: cc::ATELEM_NONE,
        ac_elem_flags: cc::ACELEM_ON,
        oc_elem_flags: cc::OCELEM_ON,
    },
    dim: Cylinder16 { radius: 12, height: 60, y_shift: 0, pos: [0; 3] },
};

/// `D_80854650`: a sword quad.
const D_80854650: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: cc::COL_MATERIAL_NONE, at_flags: cc::AT_ON | cc::AT_TYPE_PLAYER, ac_flags: cc::AC_NONE, oc_flags1: cc::OC1_NONE, oc_flags2: cc::OC2_TYPE_PLAYER, shape: cc::COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: cc::ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0100, hit_special_effect: 0, damage: 1 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: cc::ATELEM_ON | cc::ATELEM_SFX_NORMAL,
        ac_elem_flags: cc::ACELEM_NONE,
        oc_elem_flags: cc::OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// `D_808546A0`: the shield.
const D_808546A0: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: cc::COL_MATERIAL_METAL, at_flags: cc::AT_ON | cc::AT_TYPE_PLAYER, ac_flags: cc::AC_ON | cc::AC_HARD | cc::AC_TYPE_ENEMY, oc_flags1: cc::OC1_NONE, oc_flags2: cc::OC2_TYPE_PLAYER, shape: cc::COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: cc::ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0010_0000, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xDFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: cc::ATELEM_ON | cc::ATELEM_SFX_NORMAL,
        ac_elem_flags: cc::ACELEM_ON,
        oc_elem_flags: cc::OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// `Player_UpdateWeaponInfo`: moves a weapon edge to its new tip and base. The first draw only records
/// it; after that, if it moved, the quad spans the old and the new edge and attacks
/// (`CollisionCheck_SetAT`). Returns whether the edge is new or moved.
fn update_weapon_info(play: &mut PlayState, owner: &Actor, collider: Option<(u8, &mut ColliderQuad)>, info: &mut WeaponInfo, new_tip: Vec3, new_base: Vec3) -> bool {
    use cc::ColliderShape;
    if !info.active {
        if let Some((_, c)) = collider {
            c.reset_at();
        }
        info.tip = new_tip;
        info.base = new_base;
        info.active = true;
        true
    } else if info.tip == new_tip && info.base == new_base {
        if let Some((_, c)) = collider {
            c.reset_at();
        }
        false
    } else {
        if let Some((id, c)) = collider {
            c.set_vertices(new_base, new_tip, info.base, info.tip);
            play.collision_check_set_at(owner, id, c);
        }
        info.base = new_base;
        info.tip = new_tip;
        info.active = true;
        true
    }
}

/// `Player_Profile` (`z_player_call.c`).
pub const PROFILE: oot_game::actor_ctx::ActorProfile = oot_game::actor_ctx::ActorProfile {
    id: ACTOR_PLAYER,
    name: "Player",
    category: ACTORCAT_PLAYER,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_UPDATE_DURING_OCARINA | ACTOR_FLAG_CAN_PRESS_SWITCHES,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `PLAYER_GET_START_BG_CAM_INDEX`: `PARAMS_GET_S(params, 0, 8)`.
pub const START_BG_CAM_INDEX: Field =
    Field::params("startBgCamIndex", 0, 8, Kind::Range(0, 0xFF), "the scene's camera setting (bgCamList index) to start with, 0xFF none");
/// `PLAYER_GET_START_MODE`: `PARAMS_GET_S(params, 8, 4)`.
pub const START_MODE: Field = Field::params(
    "startMode",
    8,
    4,
    Kind::Named(&[
        (0, "PLAYER_START_MODE_NOTHING"),
        (1, "PLAYER_START_MODE_TIME_TRAVEL"),
        (2, "PLAYER_START_MODE_BLUE_WARP"),
        (3, "PLAYER_START_MODE_DOOR"),
        (4, "PLAYER_START_MODE_GROTTO"),
        (5, "PLAYER_START_MODE_WARP_SONG"),
        (6, "PLAYER_START_MODE_FARORES_WIND"),
        (7, "PLAYER_START_MODE_KNOCKED_OVER"),
        (8, "PLAYER_START_MODE_UNUSED_8"),
        (9, "PLAYER_START_MODE_UNUSED_9"),
        (10, "PLAYER_START_MODE_UNUSED_10"),
        (11, "PLAYER_START_MODE_UNUSED_11"),
        (12, "PLAYER_START_MODE_UNUSED_12"),
        (13, "PLAYER_START_MODE_IDLE"),
        (14, "PLAYER_START_MODE_MOVE_FORWARD_SLOW"),
        (15, "PLAYER_START_MODE_MOVE_FORWARD"),
    ]),
    "how Link comes in",
);
/// Bits 12 to 15: read by nothing (0xF in the debug `depth_test_scene`'s spawn).
pub const BITS_12_15: Field = Field::params("params bits 12 to 15", 12, 4, Kind::Unused, "read by nothing (0xF in the debug depth_test_scene)");

/// Player's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[START_BG_CAM_INDEX, START_MODE, BITS_12_15],
    flags: &[
        FlagUse::new(Flag::Other("infTable[INFTABLE_INDEX_1AX]")).sets().note("the scene's bit: the dungeons visited, for the minimap's entrance marks").indirect("ported in oot_game::play_scene"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_B0", 0xB0)).reads().note("Dodongo's Cavern's title card").indirect("ported in oot_game::play_scene"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_25", 0x25)).reads().note("the Bombchu Shop's title card").indirect("ported in oot_game::play_scene"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_EPONA_OBTAINED", 0x18)).reads().note("getting off: Epona's place kept (`Player_Action_8084D3E4`)"),
        FlagUse::new(Flag::TempClear).sets().note("debug: the fly mode's L and D-left").indirect("debug, not ported"),
    ],
    todo: false,
    objects: &[],
    // The ones Player itself starts (the item-get texts are the items'; Navi's and the talked-to
    // actors' theirs).
    texts: &[
        TextLine::new(0x305F).cond("the Deku Shield burned").note("your shield is gone!"),
        TextLine::new(0x00D0).cond("A at an ajar door").note("it won't open!"),
        TextLine::new(0x4005).cond("Ruto's Letter shown to no one").note("something already inside this bottle"),
        TextLine::new(0x00CF).cond("another item shown to no one").note("this item doesn't work here"),
        TextLine::new(0x003B).cond("Farore's Wind used with its point set").note("return to the point, or let it go"),
    ],
};

/// Indices into Player's `RenderState` extras.
mod rs {
    /// `angles`: the head's x/y/z additions, the upper body's y/x/z, the root pitch.
    pub const HEAD: usize = 0;
    pub const UPPER_Y: usize = 3;
    pub const UPPER_X: usize = 4;
    pub const UPPER_Z: usize = 5;
    pub const ROOT_PITCH: usize = 6;
    /// `angles`: the held-up item's spin (`gameplayFrames * 1000`).
    pub const GET_ITEM_SPIN: usize = 7;
    /// `values`: `speedXZ`, `shape.yOffset`, `sGetItemRefPos` (x, y, z).
    pub const SPEED_XZ: usize = 0;
    pub const Y_OFFSET: usize = 1;
    pub const GET_ITEM_POS: usize = 2;
    /// `switches`: the blink face, `modelGroup`, `currentShield`, `unk_862`, and whether
    /// `exchangeItemId` is set.
    pub const FACE: usize = 0;
    pub const MODEL_GROUP: usize = 1;
    pub const SHIELD: usize = 2;
    pub const UNK_862: usize = 3;
    pub const EXCHANGE: usize = 4;
    /// `switches`: `PLAYER_STATE2_CRAWLING` (in a crawlspace).
    pub const CRAWLING: usize = 5;
    /// `switches`: `PLAYER_STATE2_29` (not drawn).
    pub const HIDDEN: usize = 6;
    /// `switches`: the hit flash's fog far plane (`Player_Draw`'s `Gfx_SetFog2`), 0 for none.
    pub const DAMAGE_FLASH_FAR: usize = 7;
    /// `switches`: the frozen ice's scale (`PLAYER_STATE2_14`), 0 for none.
    pub const ICE_SCALE: usize = 8;
    /// `switches`: the shield in the right hand (`Player_SetModelsForHoldingShield`).
    pub const HOLDING_SHIELD: usize = 9;
    /// `switches`: a Deku Stick in use (`itemAction == PLAYER_IA_DEKU_STICK`), drawn in the left
    /// hand; `values`: its length (`unk_85C`).
    pub const DEKU_STICK: usize = 10;
    pub const STICK_LENGTH: usize = 5;
    /// `values`: the bow's or slingshot's string stretch (`unk_858`), and `actor.focus.pos`
    /// (x, y, z); `switches`: `unk_6AD` (first person).
    pub const STRING: usize = 6;
    pub const FOCUS: usize = 7;
    pub const UNK_6AD: usize = 11;
    /// `switches`: a bottle in the left hand (`leftHandType == PLAYER_MODELTYPE_LH_BOTTLE`, the
    /// bottle model group): `Player_ActionToBottle(itemAction)` plus 2, 0 for none.
    pub const BOTTLE: usize = 12;
    /// `switches`: `PLAYER_STATE1_BOOMERANG_THROWN` (the boomerang's left hand open).
    pub const BOOMERANG_THROWN: usize = 13;
    /// `switches`: a cutscene's `leftHandDLists` (`super::LeftHandDLists::switch`), 0 for the
    /// group's.
    pub const LEFT_HAND: usize = 14;
    /// `switches`: `currentTunic` and `currentBoots` (`PLAYER_TUNIC_*`, `PLAYER_BOOTS_*`).
    pub const TUNIC: usize = 15;
    pub const BOOTS: usize = 16;
    /// `switches`: the hookshot's reticle drawn; `values`: its point (x, y, z).
    pub const RETICLE_ON: usize = 17;
    pub const RETICLE: usize = 10;
    /// `switches`: his reflection drawn (`PLAYER_STATE2_26`); `values`: `floorHeight`.
    pub const REFLECTION: usize = 18;
    pub const FLOOR_HEIGHT: usize = 13;
    /// `switches`: the hover boots' circle under him (`hoverBootsTimer` plus 1), 0 for none.
    pub const HOVER_CIRCLE: usize = 19;
    /// `switches`: `currentMask`; `angles`: the Bunny Hood's `sBunnyEarKinematics.rot`.
    pub const MASK: usize = 20;
    pub const EARS: usize = 8;
}

impl LookRotations {
    fn from_angles(a: &[i16]) -> LookRotations {
        LookRotations {
            head: [a[rs::HEAD], a[rs::HEAD + 1], a[rs::HEAD + 2]],
            upper_y: a[rs::UPPER_Y],
            upper_x: a[rs::UPPER_X],
            upper_z: a[rs::UPPER_Z],
            root_pitch: a[rs::ROOT_PITCH],
        }
    }
}

/// Poses Link's skeleton like `SkelAnime_DrawFlexLod` with
/// `Player_OverrideLimbDrawGameplayCommon`: the head limb's rotation gets the look offsets,
/// the upper body is pre-rotated (Y, then X, then Z) before its own transform, and while
/// diving the root pitches about a point 200 above it. Returns every limb's matrix in model
/// space.
pub fn pose(rig: &oot_game::footik::Rig, joints: &eng_anim::anim::JointTable, look: &LookRotations, head: usize, upper: usize) -> Vec<glam::Mat4> {
    use glam::Mat4;
    let r = |a: i16| eng_math::binang_to_rad(a);
    let n = rig.parents.len();
    let mut out = vec![Mat4::IDENTITY; n];
    let mut done = vec![false; n];
    // Parents before children (any such order gives the same matrices).
    while done.iter().any(|d| !d) {
        for l in 0..n {
            if done[l] || rig.parents[l].is_some_and(|p| !done[p as usize]) {
                continue;
            }
            let parent = rig.parents[l].map(|p| out[p as usize]).unwrap_or(Mat4::IDENTITY);
            let pos = if l == 0 {
                let t = joints.rot[0];
                Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32)
            } else {
                Vec3::new(rig.joint_pos[l][0] as f32, rig.joint_pos[l][1] as f32, rig.joint_pos[l][2] as f32)
            };
            let mut rot = joints.rot.get(l + 1).copied().unwrap_or([0; 3]);
            let mut pre = Mat4::IDENTITY;
            if l == head {
                rot = [rot[0].wrapping_add(look.head[0]), rot[1].wrapping_add(look.head[1]), rot[2].wrapping_add(look.head[2])];
            } else if l == upper {
                pre = Mat4::from_rotation_y(r(look.upper_y)) * Mat4::from_rotation_x(r(look.upper_x)) * Mat4::from_rotation_z(r(look.upper_z));
            }
            out[l] = if l == 0 && look.root_pitch != 0 {
                // T(pos.x, (cos(unk_6C2) - 1) * 200 + pos.y, pos.z) * RotX(unk_6C2).
                let p = look.root_pitch;
                let t = Vec3::new(pos.x, (eng_math::cos_s(p) - 1.0) * 200.0 + pos.y, pos.z);
                parent * Mat4::from_translation(t) * Mat4::from_rotation_x(r(p)) * eng_anim::skeleton::local_transform(Vec3::ZERO, rot)
            } else {
                parent * pre * eng_anim::skeleton::local_transform(pos, rot)
            };
            done[l] = true;
        }
    }
    out
}

/// `play->damagePlayer(play, damage)` from another actor's update (`Player_Init` sets it to
/// `Player_InflictDamage`), Player in the actor arena: unless in a blocking cutscene mode
/// (`Player_InBlockingCsMode`) or invincible (`func_80837B18`), `Health_ChangeBy(damage)`; true
/// when it took the last of Link's health (`PLAYER_STATE2_7` cleared).
pub fn play_damage_player(play: &mut PlayState, damage: i32) -> bool {
    let trigger_start = play.transition.trigger == TRANS_TRIGGER_START;
    let Some(h) = play.player else { return false };
    let Some(p) = play.actors.downcast::<Player>(h) else { return false };
    // Player_InBlockingCsMode.
    if p.state1 & (STATE1_7 | STATE1_29) != 0 || p.cs_mode != 0 || trigger_start || p.state1 & STATE1_0 != 0 || p.state3 & STATE3_7 != 0 {
        return false;
    }
    // func_80837B18: nothing while invincible; Health_ChangeBy (a gain's sound centred).
    if p.invincibility_timer != 0 || p.actor.category != ACTORCAT_PLAYER {
        return false;
    }
    if oot_game::item::health_change_by(&mut play.save, Some(&mut play.audio), damage as i16) {
        return false;
    }
    if let Some(p) = play.actors.downcast_mut::<Player>(h) {
        p.state2 &= !STATE2_7;
    }
    true
}

/// `play->grabPlayer(play, GET_PLAYER(play))` from another actor's update (a ReDead's,
/// `EnRd_WalkToPlayer`), Player in the actor arena: `func_80852F38`, its calls made in place
/// (Player's requests applied at once). True when Link is held.
pub fn play_grab_player(play: &mut PlayState) -> bool {
    let trigger_start = play.transition.trigger == TRANS_TRIGGER_START;
    let Some(h) = play.player else { return false };
    let data = play.data.clone();
    let Some(p) = play.actors.downcast_mut::<Player>(h) else { return false };
    let held = p.func_80852f38(&data, trigger_start);
    let requests = std::mem::take(&mut p.play_requests);
    for r in requests {
        apply_play_request(play, Some(h), r);
    }
    held
}

/// `play->startPlayerFishing(play)` (`Player_StartFishing`) from the pond's owner's update: what
/// Link holds is let go (`func_80832564`) and the rod used.
pub fn play_start_player_fishing(play: &mut PlayState) {
    let Some(h) = play.player else { return };
    let data = play.data.clone();
    let Some(p) = play.actors.downcast_mut::<Player>(h) else { return };
    p.func_80832564(&data);
    p.use_item(&data, oot_game::item::ITEM_FISHING_POLE);
    let requests = std::mem::take(&mut p.play_requests);
    for r in requests {
        apply_play_request(play, Some(h), r);
    }
}

/// `Player_SetAutoLockOnActor` (`z_player_lib.c`), from another actor's update: Player's
/// Z-targeting cleared (`Player_ClearZTargeting`), `focusActor` and `autoLockOnActor` the actor,
/// `PLAYER_STATE1_FRIENDLY_ACTOR_FOCUS`, and the main camera's target the actor in
/// `CAM_MODE_Z_TARGET_FRIENDLY`.
pub fn player_set_auto_lock_on_actor(play: &mut PlayState, actor: ActorHandle) {
    let Some(h) = play.player else { return };
    let Some(p) = play.actors.downcast_mut::<Player>(h) else { return };
    p.clear_z_targeting();
    p.focus_actor = Some(actor);
    p.auto_lock_on_actor = Some(actor);
    p.state1 |= STATE1_16;
    // Camera_SetViewParam(CAM_VIEW_TARGET), then Camera_RequestMode.
    let d = play.data.clone();
    play.game_camera.set_target(actor);
    play.game_camera.change_mode(&d.camera, oot_game::camera::CAM_MODE_Z_TARGET_FRIENDLY);
    play.camera_sfx();
}

/// `BottleSwingInfo` (`sBottleSwingInfo`): the miss and catch animations and the frames the swing
/// catches in, on land and in water.
struct BottleSwingInfo {
    miss: &'static str,
    catch: &'static str,
    first_active: u8,
    num_active: u8,
}

/// `sBottleSwingInfo`: on land, in water.
const S_BOTTLE_SWING_INFO: [BottleSwingInfo; 2] = [
    BottleSwingInfo { miss: "link_bottle_bug_miss", catch: "link_bottle_bug_in", first_active: 2, num_active: 3 },
    BottleSwingInfo { miss: "link_bottle_fish_miss", catch: "link_bottle_fish_in", first_active: 5, num_active: 3 },
];

/// `sBottleCatchInfo` (`BottleCatchInfo`: the actor, the bottle's item, its item action, the
/// text), by `BottleCatchType` less one: a fairy, a fish, blue fire, bugs. Actor ids from
/// `actor_table.h` (`ACTOR_EN_ELF` 0x0018, `ACTOR_EN_FISH` 0x0021, `ACTOR_EN_ICE_HONO` 0x00F0,
/// `ACTOR_EN_INSECT` 0x0020), item actions from `player.h`.
const S_BOTTLE_CATCH_INFO: [(i16, u8, i32, u16); 4] = [
    (crate::en_elf::ACTOR_EN_ELF, oot_game::item::ITEM_BOTTLE_FAIRY, PLAYER_IA_BOTTLE_FAIRY, 0x46),
    (0x0021, oot_game::item::ITEM_BOTTLE_FISH, PLAYER_IA_BOTTLE_FISH, 0x47),
    (0x00F0, oot_game::item::ITEM_BOTTLE_BLUE_FIRE, PLAYER_IA_BOTTLE_FIRE, 0x5D),
    (0x0020, oot_game::item::ITEM_BOTTLE_BUG, PLAYER_IA_BOTTLE_BUG, 0x7A),
];

/// `D_80854A28` (`BottleDropInfo`), by `itemAction - PLAYER_IA_BOTTLE_FISH`: the fish
/// (`EN_FISH_TYPE_DROPPED`, `z_en_fish.h`: 0), blue fire (0), bugs (`INSECT_TYPE_FIRST_DROPPED`,
/// `z_en_insect.h`: 2).
const D_80854A28: [(i16, i16); 3] = [(0x0021, 0), (0x00F0, 0), (0x0020, 2)];

/// `sBottleColors` (`z_player_lib.c`): the bottle in hand's colour by its contents (empty, fish,
/// fire, bug, Poe, big Poe, letter, red, blue and green potions, milk, half milk, fairy).
const S_BOTTLE_COLORS: [[u8; 3]; 13] = [
    [255, 255, 255],
    [80, 80, 255],
    [255, 100, 255],
    [0, 0, 255],
    [255, 0, 255],
    [255, 0, 255],
    [200, 200, 100],
    [255, 0, 0],
    [0, 0, 255],
    [0, 255, 0],
    [255, 255, 255],
    [255, 255, 255],
    [80, 80, 255],
];

/// `sBottleColors[-1]` (@bug (game): `Player_ActionToBottle` is -1 while the shield's up): the
/// last three bytes of the pointer before the array, `sBottleDLists[1]`, `gLinkChildBottleDL`
/// (0x06018478, `object_link_child.xml`'s offset 0x18478): a dark teal.
const BOTTLE_COLOR_UNDERFLOW: [u8; 3] = [0x01, 0x84, 0x78];

/// `sBottleDLists` by `linkAge` (adult first): the bottle in the left hand, drawn in the XLU list
/// with its colour as the env colour.
const BOTTLE_BAKES: [&str; 2] = ["Player/bottle/adult", "Player/bottle/child"];
const SEG_BOTTLE_COLOR: u8 = 0x0E;

/// `PLAYER_IA_BOTTLE` (`player.h`: 0x1E), `_FISH` (0x1F), `_FIRE` (0x20), `_BUG` (0x21), `_FAIRY`
/// (0x2A).
pub const PLAYER_IA_BOTTLE: i32 = 0x1E;
/// `PLAYER_IA_HOOKSHOT` (`player.h`: 0x10), `PLAYER_IA_LONGSHOT` (0x11).
pub const PLAYER_IA_HOOKSHOT: i32 = 0x10;
pub const PLAYER_IA_LONGSHOT: i32 = 0x11;
pub const PLAYER_IA_BOTTLE_FISH: i32 = 0x1F;
pub const PLAYER_IA_BOTTLE_FIRE: i32 = 0x20;
pub const PLAYER_IA_BOTTLE_BUG: i32 = 0x21;
pub const PLAYER_IA_BOTTLE_FAIRY: i32 = 0x2A;

/// `PLAYER_IA_DEKU_STICK` (`player.h`: 6), as `heldItemAction` (`held_item_ap`).
pub const PLAYER_IA_DEKU_STICK: i32 = 6;

impl Player {
    /// `Player_IsBurningStickInRange` (`z_player_lib.c`): a burning Deku Stick in hand
    /// (`unk_860` its timer) with its tip (`MELEE_WEAPON_INFO_TIP(&meleeWeaponInfo[0])`) within
    /// `xz_range` across of `pos` and 0 to `y_range` above it.
    pub fn is_burning_stick_in_range(&self, pos: Vec3, xz_range: f32, y_range: f32) -> bool {
        if self.held_item_ap == PLAYER_IA_DEKU_STICK && self.unk_860 != 0 {
            // Math_Vec3f_Diff(tip, pos, &diff).
            let diff = self.melee_weapon_info[0].tip - pos;
            ((diff.x * diff.x) + (diff.z * diff.z)) <= (xz_range * xz_range) && 0.0 <= diff.y && diff.y <= y_range
        } else {
            false
        }
    }

    /// `Player_UpdateCommon(this, play, input)` with what it asks of the play state: `Player_Update`'s,
    /// and Dark Link's (`play->playerUpdate`).
    pub(crate) fn player_update_common(&mut self, play: &mut PlayState, input: Input) {
        // The handle of the Player updating (Dark Link's his own).
        let me = if self.is_link() { play.player } else { play.cur_actor };
        let io = RefCell::new(play.take_io());
        let assets = play.assets.clone();
        let audio_tables = play.audio.tables.clone();
        let env = Env { me, ..Env::of(play, &io, &assets, &audio_tables) };
        Player::update(self, &env, input);
        play.put_io(io.into_inner());
        // The requests run where the C's calls are, inside Player's update, with Player in place
        // for the camera (PlayState::player_out_of_arena).
        play.player_out_of_arena = play.player.filter(|_| self.is_link()).and_then(|h| Some((play.player_view_of_impl(self)?, play.cam_actor_of(h, &self.actor))));
        for r in std::mem::take(&mut self.play_requests) {
            if let PlayRequest::SpawnHeldArrow { pos, yaw, params } = r {
                // Actor_SpawnAsChild: Player (the updating actor) its parent, it his child.
                self.held_actor = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ARROW, pos, [0, yaw, 0], params).map_err(|e| log::debug!("En_Arrow: {e:?}")).ok();
                continue;
            }
            match r {
                PlayRequest::SpawnMagicSpell { spell, pos } => {
                    if !player_spawn_magic_spell(play, pos, spell) {
                        self.state1 &= !(STATE1_28 | STATE1_29);
                        play.magic_reset();
                    }
                    continue;
                }
                PlayRequest::SpellCamera => {
                    self.sub_cam_id = play.onepoint_cutscene_init(1100, -101, None, CAM_ID_MAIN);
                    continue;
                }
                PlayRequest::EndSpellCamera => {
                    if self.sub_cam_id != oot_game::camera::CAM_ID_NONE && play.camera_mut(self.sub_cam_id).is_some_and(|c| c.cs_id == 1100) {
                        play.onepoint_end_cutscene(self.sub_cam_id);
                        self.sub_cam_id = oot_game::camera::CAM_ID_NONE;
                    }
                    continue;
                }
                _ => {}
            }
            if let PlayRequest::SpawnHeldHook { pos, yaw } = r {
                // Actor_SpawnAsChild: Player its parent, it his child and held.
                self.held_actor = play.actor_spawn_as_child(&mut self.actor, crate::arms_hook::ACTOR_ARMS_HOOK, pos, [0, yaw, 0], 0).map_err(|e| log::debug!("Arms_Hook: {e:?}")).ok();
                continue;
            }
            if let PlayRequest::SpawnHeldExplosive { id, item, pos, yaw, expected } = r {
                match play.actor_spawn_as_child(&mut self.actor, id, pos, [0, yaw, 0], 0) {
                    Ok(h) => {
                        if id == ACTOR_EN_BOM_CHU && play.bombchu_bowling_status != 0 {
                            play.bombchu_bowling_status -= 1;
                            if play.bombchu_bowling_status == 0 {
                                play.bombchu_bowling_status = -1;
                            }
                        } else {
                            // Inventory_ChangeAmmo(explosiveInfo->itemId, -1).
                            oot_game::item::inventory_change_ammo(&mut play.save, item, -1);
                        }
                        // Then the handle held.
                        self.ammo_view = play.save.inventory.ammo;
                        if self.held_actor == Some(expected) {
                            self.held_actor = Some(h);
                        }
                        if self.interact_range_actor == Some(expected) {
                            self.interact_range_actor = Some(h);
                        }
                    }
                    Err(e) => {
                        // The spawn's NULL: none of Player_InitExplosiveIA's writes.
                        log::debug!("Player_InitExplosiveIA: {e:?}");
                        if self.held_actor == Some(expected) {
                            self.held_actor = None;
                            self.state1 &= !STATE1_11;
                        }
                        if self.interact_range_actor == Some(expected) {
                            self.interact_range_actor = None;
                        }
                    }
                }
                continue;
            }
            if let PlayRequest::SpawnBoomerang { pos, rot, move_to } = r {
                // func_808359FC: boomerangActor set either way; on NULL none of the rest (undone).
                match play.actor_spawn(crate::en_boom::ACTOR_EN_BOOM, pos, rot, 0) {
                    Ok(h) => {
                        if let Some(b) = play.actors.downcast_mut::<crate::en_boom::EnBoom>(h) {
                            b.move_to = move_to;
                            b.return_timer = 20;
                        }
                        self.boomerang_actor = Some(h);
                    }
                    Err(e) => {
                        log::debug!("En_Boom: {e:?}");
                        self.boomerang_actor = None;
                        self.state1 &= !STATE1_25;
                    }
                }
                continue;
            }
            if let PlayRequest::SpawnMThunder { waist, params, shape_yaw, state2 } = r {
                // func_80837530's spawn (the spin attack's effect); its init's PLAYER_STATE2_17
                // write applied here.
                if crate::en_m_thunder::spawn_from_player(play, waist, params, shape_yaw, state2) {
                    self.state2 &= !STATE2_17;
                }
                continue;
            }
            apply_play_request(play, me, r);
        }
        play.player_out_of_arena = None;
        // Player_UpdateCamAndSeqModes' requests, in its order: Camera_SetViewParam, then
        // Camera_RequestMode.
        if let Some((mode, target)) = self.cam_request.take() {
            if let Some(t) = target {
                play.game_camera.set_target(t);
            }
            play.game_camera.change_mode(&play.data.camera, mode);
            play.camera_sfx();
        }
        // Held still, neither the sequence mode nor the body cylinder is set.
        if self.state2 & STATE2_15 != 0 {
            self.reset_colliders();
            return;
        }
        // Then its sequence mode: the enemy music with a hostile enemy near (attention.bgmEnemy,
        // Audio_SetBgmEnemyVolume by its distance), outside the fishing pond.
        if self.actor.category == ACTORCAT_PLAYER {
            let mut m = self.seq_mode(self.ride_actor.and_then(|h| play.actors.actor(h)).map_or(0.0, |a| a.speed_xz));
            if let Some(enemy) = play.target_ctx.bgm_enemy.and_then(|h| play.actors.actor(h)) {
                m = oot_game::audio::SEQ_MODE_ENEMY;
                let dist = enemy.xyz_dist_to_player_sq.sqrt();
                play.audio.set_bgm_enemy_volume(dist);
            }
            if play.scene_id != oot_game::play_scene::SCENE_FISHING_POND {
                play.audio.set_sequence_mode(m);
            }
        }
        self.update_colliders(play);
        self.reset_colliders();
    }
}

impl ActorImpl for Player {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `Player_Destroy`: the sword's trail deleted (the colliders have nothing to free;
    /// `Magic_Reset` ends a spell cast), and
    /// `linkAge = linkAgeOnLoad` (`z_player.c:12362`): a new age from a cutscene destination
    /// becomes the save's as the scene ends.
    fn destroy(&mut self, play: &mut PlayState) {
        play.effect_delete(self.melee_weapon_effect_index);
        play.magic_reset();
        play.save.adult = play.link_age_on_load == oot_game::save::LINK_AGE_ADULT;
    }

    /// `Player_Update` (`Player_DoNothing`, which does nothing, for start mode 0).
    fn update(&mut self, play: &mut PlayState) {
        if self.inert {
            return;
        }
        // Player_Update: a dog following Link (gSaveContext.dogParams, bit 15 set by Player_Init)
        // spawned 30 behind him, if the scene has the dog's object.
        if play.save.dog_params < 0 {
            /// `OBJECT_DOG` (`object_table.h`: 0x016B).
            const OBJECT_DOG: i16 = 0x016B;
            // schema: the dog's object, for a dog following Link from another scene: the dog's need
            if play.object_ctx.get_index(OBJECT_DOG).is_none() {
                play.save.dog_params = 0;
            } else {
                play.save.dog_params &= 0x7FFF;
                let pos = self.get_relative_position(self.actor.world_pos, Vec3::new(0.0, 0.0, -30.0));
                let dog_params = play.save.dog_params;
                match play.actor_spawn(crate::en_dog::ACTOR_EN_DOG, pos, [0, self.actor.shape_rot.y, 0], dog_params | 0x8000u16 as i16) {
                    Ok(h) => {
                        if let Some(a) = play.actors.actor_mut(h) {
                            a.room = 0;
                        }
                    }
                    Err(e) => log::debug!("the following dog: {e:?}"),
                }
            }
        }
        // Player_Update: no input while talking or in a cutscene's hold (PLAYER_STATE1_5,
        // _29), and no A, B or C-Up for textboxBtnCooldownTimer frames after a talk.
        let mut input = play.input;
        if self.state1 & ((1 << 5) | STATE1_29) != 0 {
            input = Input::default();
        } else if self.textbox_btn_cooldown_timer != 0 {
            let mask = !(BTN_A | eng_input::pad::BTN_B | eng_input::pad::BTN_CUP);
            input.cur.button &= mask;
            input.press.button &= mask;
        }
        self.player_update_common(play, input);
    }

    fn animation_update(&mut self) {
        self.finish_frame();
    }

    /// What `Player_Draw` changes: the foot IK (`func_8008F87C`) writes into the joint table,
    /// then the limbs record the body parts, and the left hand places the sword's colliders.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.inert {
            return;
        }
        // Player_Draw (not under PLAYER_STATE2_29): while the invincibility is visible, the red
        // fog's far plane swings between 2000 and 6000 (Gfx_SetFog2(255, 0, 0, 0, 0, far)), by
        // damageFlickerAnimCounter stepped faster as the timer runs out.
        self.damage_flash_far = None;
        if self.state2 & STATE2_29 == 0 && self.invincibility_timer > 0 {
            let step = (50 - self.invincibility_timer as i32).clamp(8, 40);
            self.damage_flicker_anim_counter = self.damage_flicker_anim_counter.wrapping_add(step as u8);
            let far = 4000 - (cos_s((self.damage_flicker_anim_counter as i32 * 256) as i16) * 2000.0) as i32;
            self.damage_flash_far = Some(far);
        }
        if play.debug.foot_ik {
            self.legs = self.apply_foot_ik(&play.data, &play.col);
            for pos in self.legs.iter().flatten().filter_map(|l| l.fire) {
                play.with_ss(|s| s.g_fire_spawn(pos));
            }
        }
        let data = play.data.clone();
        let world = self.update_body_parts(&data);
        // Player_PostLimbDrawGameplay, PLAYER_LIMB_L_HAND: leftHandPos.
        self.left_hand_pos = world[data.limb("L_HAND")].transform_point3(Vec3::ZERO);
        self.post_limb_draw_l_hand(play, world[data.limb("L_HAND")]);
        // PLAYER_LIMB_R_HAND: the bow's or slingshot's string drawn back; what Player carries.
        if self.right_hand_is_bow_slingshot(play) {
            self.post_limb_draw_r_hand_string(world[data.limb("R_HAND")]);
        }
        self.post_limb_draw_r_hand_hookshot(play, world[data.limb("R_HAND")]);
        self.post_limb_draw_r_hand_held(play);
        // PLAYER_LIMB_R_HAND, rightHandType RH_FF: the hand's matrix kept (the ocarina in it).
        if self.right_hand_ff {
            self.shield_mf = world[data.limb("R_HAND")];
        }
        // PLAYER_LIMB_R_HAND: the shield in hand (sRightHandLimbModelShieldQuadVertices).
        let right_hand_is_shield = self.right_hand_is_shield(play);
        if self.actor.scale.y >= 0.0 && right_hand_is_shield {
            const V: [Vec3; 4] = [Vec3::new(-4500.0, -3000.0, -600.0), Vec3::new(1500.0, -3000.0, -600.0), Vec3::new(-4500.0, 3000.0, -600.0), Vec3::new(1500.0, 3000.0, -600.0)];
            self.shield_mf = world[data.limb("R_HAND")];
            self.update_shield_collider(play, world[data.limb("R_HAND")], &V);
        }
        // PLAYER_LIMB_SHEATH, the right hand neither holding the shield nor RH_FF: the child's Hylian Shield guards on his back (sSheathLimbModelShieldQuadVertices),
        // and the shield's matrix is on the back (sSheathLimbModelShieldOnBackPos, ...ZyxRot).
        if self.actor.scale.y >= 0.0 && !right_hand_is_shield && !self.right_hand_ff {
            const V: [Vec3; 4] = [Vec3::new(-3000.0, -3000.0, -900.0), Vec3::new(3000.0, -3000.0, -900.0), Vec3::new(-3000.0, 3000.0, -900.0), Vec3::new(3000.0, 3000.0, -900.0)];
            let sheath = world[data.limb("SHEATH")];
            if self.is_child_with_hylian_shield() {
                self.update_shield_collider(play, sheath, &V);
            }
            let mut mf = oot_game::sys_matrix::MtxF::from_mat4(sheath);
            mf.translate_rotate_zyx(Vec3::new(630.0, 100.0, -30.0), [0, 0, 0x7FFF]);
            self.shield_mf = mf.to_mat4();
        }
    }


    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COLLIDER_CYLINDER => Some(ColliderMut::Cylinder(&mut self.cylinder)),
            COLLIDER_SWORD_0 => Some(ColliderMut::Quad(&mut self.melee_weapon_quads[0])),
            COLLIDER_SWORD_1 => Some(ColliderMut::Quad(&mut self.melee_weapon_quads[1])),
            COLLIDER_SHIELD => Some(ColliderMut::Quad(&mut self.shield_quad)),
            _ => None,
        }
    }

    fn render_state(&self) -> RenderState {
        let look = self.look_rotations();
        let mut angles = vec![0i16; 11];
        angles[rs::EARS..rs::EARS + 3].copy_from_slice(&self.bunny_ears.rot);
        angles[rs::HEAD..rs::HEAD + 3].copy_from_slice(&look.head);
        angles[rs::UPPER_Y] = look.upper_y;
        angles[rs::UPPER_X] = look.upper_x;
        angles[rs::UPPER_Z] = look.upper_z;
        angles[rs::ROOT_PITCH] = look.root_pitch;
        // Matrix_RotateZYX(0, play->gameplayFrames * 1000, 0) (Player_DrawGetItemImpl).
        angles[rs::GET_ITEM_SPIN] = (self.gameplay_frames as i32).wrapping_mul(1000) as i16;
        let mut values = vec![0.0f32; 14];
        values[rs::FLOOR_HEIGHT] = self.actor.floor_height;
        if let Some(p) = self.hookshot_reticle {
            values[rs::RETICLE..rs::RETICLE + 3].copy_from_slice(&[p.x, p.y, p.z]);
        }
        values[rs::SPEED_XZ] = self.actor.speed_xz;
        values[rs::STICK_LENGTH] = self.unk_85c;
        values[rs::STRING] = self.unk_858;
        let f = self.actor.focus_pos;
        values[rs::FOCUS..rs::FOCUS + 3].copy_from_slice(&[f.x, f.y, f.z]);
        values[rs::Y_OFFSET] = self.actor.shape_y_offset;
        let r = self.get_item_ref_pos();
        values[rs::GET_ITEM_POS..rs::GET_ITEM_POS + 3].copy_from_slice(&[r.x, r.y, r.z]);
        let mut switches = vec![0u32; 21];
        switches[rs::MASK] = self.current_mask as u32;
        switches[rs::REFLECTION] = (self.state2 & STATE2_26 != 0) as u32;
        if self.current_boots == PLAYER_BOOTS_HOVER && !self.grounded() && self.state1 & STATE1_23 == 0 && (1..19).contains(&self.hover_boots_timer) {
            switches[rs::HOVER_CIRCLE] = self.hover_boots_timer as u32 + 1;
        }
        switches[rs::RETICLE_ON] = self.hookshot_reticle.is_some() as u32;
        switches[rs::BOOMERANG_THROWN] = (self.state1 & STATE1_25 != 0) as u32;
        switches[rs::LEFT_HAND] = LeftHandDLists::switch(self.left_hand_dlists);
        switches[rs::TUNIC] = self.current_tunic as u32;
        switches[rs::BOOTS] = self.current_boots as u32;
        switches[rs::DEKU_STICK] = (self.item_ap == PLAYER_IA_DEKU_STICK) as u32;
        // Player_ActionToBottle(itemAction): -1 while the shield's up (itemAction -1).
        let bottle = self.item_ap - PLAYER_IA_BOTTLE;
        switches[rs::BOTTLE] = (if (0..13).contains(&bottle) { bottle } else { -1 } + 2) as u32;
        switches[rs::UNK_6AD] = self.unk_6AD as u32;
        switches[rs::FACE] = self.face as u32;
        switches[rs::MODEL_GROUP] = self.models_group.unwrap_or(self.model_group) as u32;
        switches[rs::SHIELD] = self.current_shield as u32;
        switches[rs::UNK_862] = self.unk_862 as u16 as u32;
        switches[rs::EXCHANGE] = (self.exchange_item_id != 0) as u32;
        switches[rs::CRAWLING] = (self.state2 & STATE2_18 != 0) as u32;
        switches[rs::HIDDEN] = (self.state2 & STATE2_29 != 0) as u32;
        switches[rs::DAMAGE_FLASH_FAR] = self.damage_flash_far.map(|f| f as u32).unwrap_or(0);
        // The ice's scale while frozen: (actionVar1 >> 1) * 22.
        switches[rs::ICE_SCALE] = if self.state2 & STATE2_14 != 0 { ((self.action_var1 >> 1) as i32 * 22) as u32 } else { 0 };
        switches[rs::HOLDING_SHIELD] = self.holding_shield as u32;
        RenderState {
            pos: self.actor.world_pos,
            rot: [0, self.actor.shape_rot.y, 0],
            scale: self.actor.scale,
            y_offset: self.actor.shape_y_offset,
            joints: Some(self.draw_joints()),
            angles,
            values,
            switches,
            teleported: self.actor.teleported,
            color_filter: (0, 0),
            // The shape's shadow (none with draw NULL: Actor_Draw isn't called).
            shadow: if self.inert { None } else { RenderState::of(&self.actor).shadow },
        }
    }

    /// `Player_Draw`: Link (`SkelAnime_DrawFlexLod` with the model group's hands and sheath for
    /// the shield worn and, for the child, whether the Kokiri Sword is on B; the face on
    /// segments 8 and 9, running fists) and the item held up (`Player_DrawGetItem`). The feet's
    /// shadow is the shape's (`ActorShape_Init`'s `ActorShadow_DrawFeet`, drawn by `Actor_Draw`).
    fn draw(&self, st: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        use eng_gfx::{DrawCmd, MeshKey};
        use glam::Mat4;
        // Player_Draw draws nothing under PLAYER_STATE2_29.
        if self.inert || st.switches.get(rs::HIDDEN).copied().unwrap_or(0) != 0 {
            return;
        }
        // Player_DrawHookshotReticle: gLinkAdultHookshotReticleDL at the aim's hit, 0.08 big within
        // 200 of the eye along the view (the point's w), larger farther. The C draws it into
        // OVERLAY_DISP (SETUPDL_7) in the 3D view; here it's the XLU list's.
        if st.switches.get(rs::RETICLE_ON).copied().unwrap_or(0) != 0 {
            let p = Vec3::new(st.values[rs::RETICLE], st.values[rs::RETICLE + 1], st.values[rs::RETICLE + 2]);
            let w = -view.billboard.z_axis.truncate().dot(p - view.eye);
            let s = if w < 200.0 { 0.08 } else { (w / 200.0) * 0.08 };
            let mut m = oot_game::sys_matrix::MtxF::set_translate(p.x, p.y, p.z);
            m.scale(s, s, s);
            // The list's gSPMatrix(billboard, G_MTX_MUL): the bone is the model times the billboard.
            out.xlu.push(DrawCmd { mesh: MeshKey::named(oot_game::pack::keys::bake(RETICLE_BAKE)), transform: Mat4::IDENTITY, bones: vec![m.to_mat4() * view.billboard], params: eng_gfx::DrawParams::default() });
        }
        let age = oot_game::player_lib::Age::from_adult(self.adult);
        let Some(joints) = &st.joints else { return };
        let look = LookRotations::from_angles(&st.angles);
        let bones = pose(&play.data.rigs[age as usize], joints, &look, play.data.limb("HEAD"), play.data.limb("UPPER"));
        let root = oot_game::play::actor_matrix(st.pos + Vec3::Y * (st.values[rs::Y_OFFSET] * 0.01), st.rot[1], 0.01);
        // Open hands close into fists above speed 2 (Player_OverrideLimbDrawGameplayDefault).
        let fists = st.values[rs::SPEED_XZ] > 2.0;
        let rules = &play.rules;
        let (eye, mouth) = rules.face_indices(joints.face, st.switches[rs::FACE] as usize);
        let group_name = play.data.items.model_group_names.get(st.switches[rs::MODEL_GROUP] as usize).cloned().unwrap_or_default();
        let default = rules.model_group("DEFAULT").unwrap_or(0);
        let loadout = oot_game::player_lib::Loadout {
            age,
            model_group: rules.model_group(&group_name).unwrap_or(default),
            shield: st.switches[rs::SHIELD] as usize,
            tunic: 0,
            // Player_OverrideLimbDrawGameplayDefault reads the save's B item as it draws.
            child_has_kokiri_sword: play.save.equips.button_items[0] == oot_game::item::ITEM_SWORD_KOKIRI,
            moving_fast: fists,
            holding_shield: st.switches.get(rs::HOLDING_SHIELD).copied().unwrap_or(0) != 0,
            first_person: false,
            boomerang_thrown: st.switches.get(rs::BOOMERANG_THROWN).copied().unwrap_or(0) != 0,
            left_hand: match st.switches.get(rs::LEFT_HAND).copied().unwrap_or(0) {
                1 => Some(rules.model_type("LH_BGS")),
                2 => Some(rules.model_type("LH_CLOSED")),
                3 => Some(rules.model_type("LH_OPEN")),
                _ => None,
            },
            // gSaveContext.save.info.playerData.swordHealth <= 0.0f.
            knife_broken: play.save.sword_health == 0,
        };
        // In first person (unk_6AD), with the head (focus.pos) projected behind -4
        // (SkinMatrix_Vec3fMtxFMultXYZ with viewProjectionMtxF),
        // Player_OverrideLimbDrawGameplayFirstPerson: nothing in the look, only the arms aiming.
        // Else in a crawlspace, with Link behind the near plane (actor.projectedPos.z < 0),
        // Player_OverrideLimbDrawGameplayCrawling draws no limb: the crawl's camera is inside him.
        let unk_6ad = st.switches.get(rs::UNK_6AD).copied().unwrap_or(0);
        let v = &st.values;
        let focus = Vec3::new(v[rs::FOCUS], v[rs::FOCUS + 1], v[rs::FOCUS + 2]);
        let first_person = unk_6ad != 0 && (play.view_proj * focus.extend(1.0)).z < -4.0;
        let loadout = oot_game::player_lib::Loadout { first_person, ..loadout };
        let mesh = MeshKey { name: loadout.variant_key(rules), segment_textures: vec![(8, eye as u16), (9, mouth as u16)] };
        let projected_z = (play.view_proj * st.pos.extend(1.0)).z;
        let limbs_drawn = if unk_6ad != 0 { !first_person || unk_6ad == 2 } else { !(st.switches[rs::CRAWLING] != 0 && projected_z < 0.0) };
        // Player_PostLimbDrawGameplay, PLAYER_LIMB_R_HAND with the bow or slingshot in the right
        // hand (rightHandType BOW_SLINGSHOT): its string (sBowSlingshotStringData), at its point
        // from the hand, stretched along y by unk_858 and for the child turned by unk_858 * -0.2
        // about z, in the XLU list (whatever the limbs draw).
        if self.right_hand_is_bow_slingshot(play) {
            let (file, dl, p) = BOW_SLINGSHOT_STRING[(!self.adult) as usize];
            let hand = root * bones[play.data.limb("R_HAND")];
            let len = st.values[rs::STRING];
            let mut m = hand * Mat4::from_translation(p) * Mat4::from_scale(Vec3::new(1.0, len, 1.0));
            if !self.adult {
                m *= Mat4::from_rotation_z(len * -0.2);
            }
            out.xlu.push(DrawCmd::new(MeshKey::named(oot_game::pack::keys::mesh(file, dl)), m));
        }
        if limbs_drawn {
            // The hit flash: Link's OPA lists in the red fog (Play_SetFog puts the scene's back).
            let flash = st.switches.get(rs::DAMAGE_FLASH_FAR).copied().unwrap_or(0);
            let fog = (flash != 0).then(|| oot_game::gbi::gfx_set_fog(255, 0, 0, 0, 0, flash as i32));
            // Player_PostLimbDrawGameplay, PLAYER_LIMB_L_HAND: a Deku Stick in use,
            // gLinkChildLinkDekuStickDL in the hand (translated, turned, and stretched along its
            // length by unk_85C), in Link's OPA list.
            if st.switches.get(rs::DEKU_STICK).copied().unwrap_or(0) != 0 {
                let hand = root * bones[play.data.limb("L_HAND")];
                let mut mf = oot_game::sys_matrix::MtxF::from_mat4(hand);
                mf.translate_rotate_zyx(Vec3::new(-428.26, 267.2, -33.82), [-0x8000, 0, 0x4000]);
                let m = mf.to_mat4() * Mat4::from_scale(Vec3::new(1.0, st.values[rs::STICK_LENGTH], 1.0));
                let stick = MeshKey::named(oot_game::pack::keys::mesh("object_link_child", "gLinkChildLinkDekuStickDL"));
                out.opa.push(DrawCmd { mesh: stick, transform: m, bones: Vec::new(), params: eng_gfx::DrawParams { fog, ..Default::default() } });
            }
            // Player_PostLimbDrawGameplay, PLAYER_LIMB_L_HAND: a bottle in the left hand (the
            // bottle model group's PLAYER_MODELTYPE_LH_BOTTLE), sBottleDLists[linkAge] at the
            // hand's matrix in the XLU list, its contents' colour (sBottleColors) the env colour.
            if group_name == "BOTTLE" {
                let i = st.switches[rs::BOTTLE] as i32 - 2;
                let c = if i >= 0 { S_BOTTLE_COLORS[i as usize] } else { BOTTLE_COLOR_UNDERFLOW };
                let hand = root * bones[play.data.limb("L_HAND")];
                let mut sv = eng_gfx::SegmentValues::default();
                sv.env[SEG_BOTTLE_COLOR as usize] = Some([c[0], c[1], c[2], 0]);
                let mesh = MeshKey::named(oot_game::pack::keys::bake(BOTTLE_BAKES[(!self.adult) as usize]));
                out.xlu.push(DrawCmd { mesh, transform: hand, bones: Vec::new(), params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } });
            }
            // Player_DrawImpl after the skeleton, with the default limb draw (not first person,
            // nor crawling behind the camera, nor in the credits): a child with
            // strength (Player_GetStrength) wears the Goron's Bracelet, on the limbs' matrices.
            let crawling_behind = unk_6ad == 0 && st.switches[rs::CRAWLING] != 0 && projected_z < 0.0;
            let tail = !first_person && !crawling_behind && play.save.game_mode != oot_game::save::GAMEMODE_END_CREDITS;
            let bracelet = !self.adult && tail && oot_game::player_lib::player_get_strength(&play.save) > oot_game::player_lib::PLAYER_STR_NONE;
            // The adult's tail: the silver or gold gauntlets' plates (CUR_UPG_VALUE(UPG_STRENGTH)
            // 2 or 3, sGauntletColors as the env colour; the second plate open or closed by the
            // hands' types), and the iron or hover boots (sBootDListGroups).
            let strength = play.save.cur_upg_value(oot_game::item::UPG_STRENGTH);
            let gauntlets = (self.adult && tail && strength >= 2).then(|| {
                let (left, right) = rules.hand_types(&loadout);
                let open = (left == rules.model_type("LH_OPEN"), right == rules.model_type("RH_OPEN"));
                (GAUNTLET_BAKES[(!open.0) as usize * 2 + (!open.1) as usize], GAUNTLET_COLORS[(strength - 2).min(1) as usize])
            });
            let boots = st.switches[rs::BOOTS];
            let boots_bake = (self.adult && tail && (PLAYER_BOOTS_IRON as u32..=PLAYER_BOOTS_HOVER as u32).contains(&boots)).then(|| BOOT_BAKES[(boots - PLAYER_BOOTS_IRON as u32) as usize]);
            // PLAYER_STATE2_26: first his reflection, upside down below the floor, wobbling, the
            // front faces culled in place of the back ones (gCullFrontDList).
            let mirror = (st.switches.get(rs::REFLECTION).copied().unwrap_or(0) != 0).then(|| {
                let sp78 = eng_math::binang_to_rad(play.gameplay_frames.wrapping_mul(600) as u16 as i16);
                let sp74 = eng_math::binang_to_rad(play.gameplay_frames.wrapping_mul(1000) as u16 as i16);
                let floor = st.values[rs::FLOOR_HEIGHT];
                // Matrix_SetTranslateRotateYXZ and Matrix_Scale with scale.y negated.
                Mat4::from_translation(Vec3::new(st.pos.x, floor + (floor - st.pos.y) - st.values[rs::Y_OFFSET] * st.scale.y, st.pos.z))
                    * Mat4::from_rotation_y(eng_math::binang_to_rad(st.rot[1]))
                    * Mat4::from_scale(Vec3::new(st.scale.x, -st.scale.y, st.scale.z))
                    * Mat4::from_rotation_x(sp78)
                    * Mat4::from_rotation_y(sp74)
                    * Mat4::from_scale(Vec3::new(1.1, 0.95, 1.05))
                    * Mat4::from_rotation_y(-sp74)
                    * Mat4::from_rotation_x(-sp78)
            });
            let first_opa = out.opa.len();
            // Player_DrawGameplay's: the mask worn, with the default limb draw (the credits' too).
            let mask = (!self.adult && !first_person && !crawling_behind).then(|| st.switches.get(rs::MASK).copied().unwrap_or(0)).filter(|&m| m != 0);
            let mask_bones = mask.map(|_| bones.clone());
            let tail_bones = (bracelet || gauntlets.is_some() || boots_bake.is_some()).then(|| bones.clone());
            // sTunicColors[tunic] (Player_DrawImpl's env colour, SEG_TUNIC).
            // @bug (game): with no tunic worn currentTunic is -1, read before the array; the port
            // draws the Kokiri Tunic's colour.
            let tunic = rules.tunics.get(st.switches[rs::TUNIC] as usize).or(rules.tunics.first()).map(|t| t.1).unwrap_or([30, 105, 27]);
            let mut sv = eng_gfx::SegmentValues::default();
            sv.env[oot_game::player_lib::SEG_TUNIC as usize] = Some([tunic[0], tunic[1], tunic[2], 0]);
            out.opa.push(DrawCmd { mesh, transform: root, bones, params: eng_gfx::DrawParams { fog, segments: Some(sv), ..Default::default() } });
            if let Some(bones) = tail_bones {
                if bracelet {
                    let mesh = MeshKey::named(oot_game::pack::keys::bake(BRACELET_BAKE));
                    out.opa.push(DrawCmd { mesh, transform: root, bones: bones.clone(), params: eng_gfx::DrawParams { fog, ..Default::default() } });
                }
                if let Some((bake, c)) = gauntlets {
                    let mut sv = eng_gfx::SegmentValues::default();
                    sv.env[SEG_GAUNTLET_COLOR as usize] = Some([c[0], c[1], c[2], 0]);
                    let mesh = MeshKey::named(oot_game::pack::keys::bake(bake));
                    out.opa.push(DrawCmd { mesh, transform: root, bones: bones.clone(), params: eng_gfx::DrawParams { fog, segments: Some(sv), ..Default::default() } });
                }
                if let Some(bake) = boots_bake {
                    let mesh = MeshKey::named(oot_game::pack::keys::bake(bake));
                    out.opa.push(DrawCmd { mesh, transform: root, bones, params: eng_gfx::DrawParams { fog, ..Default::default() } });
                }
            }
            if let (Some(mask), Some(mut bones)) = (mask, mask_bones) {
                if mask as u8 == oot_game::face_reaction::PLAYER_MASK_BUNNY {
                    let r = &st.angles[rs::EARS..rs::EARS + 3];
                    let head = bones[play.data.limb("HEAD")];
                    bones.resize(EAR_BONES[0] as usize, Mat4::IDENTITY);
                    bones.extend(bunny_ears(head, [r[0], r[1], r[2]]));
                }
                let mesh = MeshKey::named(oot_game::pack::keys::bake(MASK_BAKES[mask as usize - 1].0));
                out.opa.push(DrawCmd { mesh, transform: root, bones, params: eng_gfx::DrawParams { fog, ..Default::default() } });
            }
            if let Some(m) = mirror {
                // Before him; the hit flash's fog is set only for the second draw.
                let reflected: Vec<DrawCmd> = out.opa[first_opa..]
                    .iter()
                    .map(|c| DrawCmd { transform: m, params: eng_gfx::DrawParams { cull_front: true, ..c.params.clone() }, ..c.clone() })
                    .collect();
                out.opa.splice(first_opa..first_opa, reflected);
            }
        }
        // Player_DrawGameplay's end: the hover boots' circle under his feet, fading in as the timer
        // runs from 18 and out over its last 9 frames.
        let hover = st.switches.get(rs::HOVER_CIRCLE).copied().unwrap_or(0);
        if hover != 0 {
            let timer = hover as i32 - 1;
            let alpha = if timer >= 15 {
                ((19 - timer) as f32 * 51.0) as i32
            } else {
                let sp5c = timer.min(9);
                let a = (-sp5c * 4) + 36;
                let a = ((eng_math::cos_s((a * a) as i16) * 100.0 + 100.0) as i32 as f32 + 55.0) as i32;
                (a as f32 * (sp5c as f32 * (1.0 / 9.0))) as i32
            };
            let mut sv = eng_gfx::SegmentValues::default();
            sv.read(SEG_HOVER_SCROLL, &hover_scroll(play.gameplay_frames));
            sv.prim[SEG_HOVER_COLOR as usize] = Some([255, 255, 255, alpha as u8]);
            let m = Mat4::from_translation(st.pos + Vec3::Y * 2.0) * Mat4::from_scale(Vec3::splat(4.0));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(oot_game::pack::keys::bake(HOVER_BAKE)), transform: m, bones: Vec::new(), params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } });
        }
        // Frozen (PLAYER_STATE2_14): the ice, at Actor_Draw's matrix scaled by
        // (actionVar1 >> 1) * 22, in the XLU list.
        let ice = st.switches.get(rs::ICE_SCALE).copied().unwrap_or(0);
        if ice != 0 {
            let mut sv = eng_gfx::SegmentValues::default();
            sv.read(SEG_ICE_SCROLL, &ice_scroll(play.gameplay_frames));
            let m = root * Mat4::from_scale(Vec3::splat(ice as f32));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(oot_game::pack::keys::bake(ICE_BAKE)), transform: m, bones: Vec::new(), params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } });
        }
        // Player_DrawGetItem (unk_862 > 0): GetItem_Draw at sGetItemRefPos, 3.3 in front and 14
        // up (6 for an exchange item; IREG(90) is 0), spinning, at 0.2.
        let unk_862 = st.switches[rs::UNK_862] as u16 as i16;
        if unk_862 > 0
            && let Some(a) = &play.assets
        {
            let yaw = st.rot[1];
            let height = if st.switches[rs::EXCHANGE] != 0 { 6.0 } else { 14.0 };
            let v = &st.values;
            let r = Vec3::new(v[rs::GET_ITEM_POS], v[rs::GET_ITEM_POS + 1], v[rs::GET_ITEM_POS + 2]);
            let t = Vec3::new(r.x + 3.3 * sin_s(yaw), r.y + height, r.z + 3.3 * cos_s(yaw));
            let m = Mat4::from_translation(t) * Mat4::from_rotation_y(eng_math::binang_to_rad(st.angles[rs::GET_ITEM_SPIN])) * Mat4::from_scale(Vec3::splat(0.2));
            oot_game::draw::get_item_draw(&a.items, unk_862.abs() - 1, m, play.gameplay_frames, view, out);
        }
    }

    fn as_player(&self) -> Option<&dyn PlayerIface> {
        Some(self)
    }
    /// `actor.draw`: NULL for start mode 0 and while a warp song hides Link.
    fn has_draw(&self) -> bool {
        !self.inert && !self.hidden
    }
    fn as_player_mut(&mut self) -> Option<&mut dyn PlayerIface> {
        Some(self)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl PlayerIface for Player {
    fn ride_actor(&self) -> Option<ActorHandle> {
        self.ride_actor
    }
    fn set_ride_actor(&mut self, horse: ActorHandle, mount_side: i32) -> bool {
        // PLAYER_STATE1_DEAD, _CARRYING_ACTOR, _CHARGING_SPIN_ATTACK, _13, _14, _18, _19, _20, _21.
        if self.state1 & (STATE1_7 | STATE1_11 | STATE1_12 | STATE1_13 | STATE1_14 | STATE1_18 | STATE1_19 | STATE1_20 | STATE1_21) == 0 {
            self.ride_actor = Some(horse);
            self.mount_side = mount_side;
            return true;
        }
        false
    }
    fn mount_horse(&mut self, horse: ActorHandle) {
        self.ride_actor = Some(horse);
        self.state1 |= STATE1_23;
    }
    fn func_8002dd78(&self) -> bool {
        Player::func_8002dd78(self)
    }
    fn adult(&self) -> bool {
        self.adult
    }
    fn current_shield(&self) -> u8 {
        self.current_shield
    }
    fn has_mirror_shield_set_to_draw(&self, play: &PlayState) -> bool {
        // PLAYER_SHIELD_MIRROR.
        self.right_hand_is_shield(play) && self.current_shield == 3
    }
    fn melee_weapon_state(&self) -> i8 {
        self.melee_weapon_state as i8
    }
    fn held_item_action(&self) -> i32 {
        self.held_item_ap
    }
    fn melee_weapon_tip(&self) -> Vec3 {
        self.melee_weapon_info[0].tip
    }
    fn shield_mf(&self) -> oot_game::sys_matrix::MtxF {
        oot_game::sys_matrix::MtxF::from_mat4(self.shield_mf)
    }
    fn set_cs_mode(&mut self, cs_mode: u8, actor: Option<ActorHandle>, door_bg_cam_index: i16) {
        self.cs_mode = cs_mode;
        self.cs_actor = actor;
        self.door_bg_cam_index = door_bg_cam_index;
    }
    fn cs_mode(&self) -> u8 {
        self.cs_mode
    }
    fn state_flags1(&self) -> u32 {
        self.state1
    }
    fn state_flags2(&self) -> u32 {
        self.state2
    }
    fn target(&self) -> Option<ActorHandle> {
        self.focus_actor
    }
    fn target_timer(&self) -> i16 {
        self.z_target_active_timer
    }
    fn stick_dir(&self) -> i8 {
        self.control_stick_directions[self.control_stick_data_index as usize]
    }
    fn focus(&self) -> Vec3 {
        self.actor.focus_pos
    }
    fn speed_xz(&self) -> f32 {
        self.actor.speed_xz
    }
    fn talk_target(&self) -> (Option<ActorHandle>, f32) {
        (self.target_actor, self.target_actor_distance)
    }
    fn set_closest_secret(&mut self, dist_sq: f32) {
        if dist_sq < self.closest_secret_dist_sq {
            self.closest_secret_dist_sq = dist_sq;
        }
    }
    fn set_talk_target(&mut self, actor: ActorHandle, distance: f32, exchange_item: u8) {
        self.target_actor = Some(actor);
        self.target_actor_distance = distance;
        self.exchange_item_id = exchange_item;
    }
    fn action_var1(&self) -> i16 {
        self.action_var1 as i16
    }
    fn exchange_item_id(&self) -> u8 {
        self.exchange_item_id
    }
    fn set_exchange_item_id(&mut self, id: u8) {
        self.exchange_item_id = id;
    }
    fn current_mask(&self) -> u8 {
        self.current_mask
    }
    fn unset_mask(&mut self) {
        self.current_mask = PLAYER_MASK_NONE;
    }
    /// `player->yaw = ...` (Player's own heading, which his update puts `world.rot.y` back to).
    fn set_yaw(&mut self, yaw: i16) {
        self.current_yaw = yaw;
    }
    fn player_speed(&self) -> f32 {
        self.linear_velocity
    }
    fn set_player_speed(&mut self, speed: f32) {
        self.linear_velocity = speed;
    }
    fn set_pushed(&mut self, yaw: i16, speed: f32) {
        self.pushed_yaw = yaw;
        self.pushed_speed = speed;
    }
    fn is_dropping_fish(&self) -> bool {
        self.action == Action::BottleDrop && self.item_ap == PLAYER_IA_BOTTLE_FISH
    }
    fn update_bottle_held(&mut self, item: u8, item_action: i32) -> i8 {
        if item != oot_game::item::ITEM_BOTTLE_EMPTY {
            self.held_item_id = item;
            self.held_item_ap = item_action;
        }
        self.item_ap = item_action;
        self.held_item_button
    }
    fn clear_talk_actor(&mut self) {
        self.target_actor = None;
    }
    fn env_hazard_state(&self) -> (i16, u8, u8, bool) {
        (self.underwater_timer, self.current_boots, self.current_tunic, self.grounded())
    }
    /// `Player_InCsMode`'s part: `Player_InBlockingCsMode`'s without `transitionTrigger` and the
    /// spell part (`PlayState::player_in_blocking_cs_mode`), or `unk_6AD == 4`.
    fn in_cs_mode(&self) -> bool {
        self.state1 & (STATE1_7 | STATE1_29) != 0 || self.cs_mode != 0 || self.state1 & STATE1_0 != 0 || self.state3 & STATE3_7 != 0 || self.unk_6AD == 4
    }
    fn in_blocking_cs_mode(&self) -> bool {
        self.state1 & (STATE1_7 | STATE1_29) != 0 || self.cs_mode != 0 || self.state1 & STATE1_0 != 0 || self.state3 & STATE3_7 != 0
    }
    fn spell_in_use(&self) -> bool {
        // Player_ActionToMagicSpell: PLAYER_IA_MAGIC_SPELL_15 to PLAYER_IA_DINS_FIRE.
        (0x15..=0x1A).contains(&self.item_ap)
    }
    fn restore_nayrus_love(&mut self) {
        self.state3 |= STATE3_6;
    }
    fn unk_a73(&self) -> u8 {
        self.unk_A73
    }
    fn holds_actor(&self) -> bool {
        self.held_actor.is_some()
    }
    fn held_actor(&self) -> Option<ActorHandle> {
        self.held_actor
    }
    fn hand_over_held_actor(&mut self, actor: ActorHandle) {
        self.held_actor = Some(actor);
        self.interact_range_actor = Some(actor);
    }
    fn set_draw(&mut self, on: bool) {
        self.hidden = !on;
    }
    fn set_interact_range_actor(&mut self, actor: ActorHandle) {
        self.interact_range_actor = Some(actor);
    }
    fn clear_carried(&mut self) {
        self.actor.child = None;
        self.held_actor = None;
        self.interact_range_actor = None;
        self.state1 &= !STATE1_11;
    }
    fn get_item_direction(&self) -> i16 {
        self.get_item_direction
    }
    fn set_get_item(&mut self, actor: ActorHandle, get_item_id: i16, direction: i16) {
        self.get_item_id = get_item_id;
        self.interact_range_actor = Some(actor);
        self.get_item_direction = direction;
    }
    fn set_knockback(&mut self, damage: u8, kind: u8, yaw: i16, speed: f32, vy: f32) {
        self.knockback_damage = damage;
        self.knockback_type = kind;
        self.knockback_rot = yaw;
        self.knockback_speed = speed;
        self.knockback_y_velocity = vy;
    }
    fn invincibility_timer(&self) -> i8 {
        self.invincibility_timer
    }
    fn set_invincibility_timer(&mut self, timer: i8) {
        self.invincibility_timer = timer;
    }
    fn change_state_flags2(&mut self, set: u32, clear: u32) {
        self.state2 = (self.state2 | set) & !clear;
    }
    fn unk_89e(&self) -> u16 {
        self.floor_sfx_offset
    }
    fn boot_reg(&self, name: &str) -> i16 {
        self.regs.get(name)
    }
    fn set_boot_data(&mut self, data: &GameData, room_type: u8) {
        self.room_type_view = room_type;
        Player::set_boot_data(self, data);
    }
    fn current_boots(&self) -> u8 {
        self.current_boots
    }
    fn change_state_flags1(&mut self, set: u32, clear: u32) {
        self.state1 = (self.state1 | set) & !clear;
    }
    fn set_equipment_data(&mut self, data: &GameData, save: &oot_game::save::SaveContext) {
        Player::set_equipment_data(self, data, save);
    }
    fn body_part(&self, i: usize) -> Vec3 {
        self.body_parts_pos.get(i).copied().unwrap_or(self.actor.world_pos)
    }
    fn navi_text_id(&self) -> i16 {
        self.navi_text_id
    }
    fn set_navi_text_id(&mut self, id: i16) {
        self.navi_text_id = id;
    }
    fn navi_actor(&self) -> Option<ActorHandle> {
        self.navi_actor
    }
    fn set_unk_6a8(&mut self, actor: Option<ActorHandle>) {
        self.unk_6a8 = actor;
    }
}

/// Applies a `PlayRequest` (see there), after the update of `me` (Player, or Dark Link).
fn apply_play_request(play: &mut PlayState, me: Option<ActorHandle>, r: PlayRequest) {
    let d = play.data.clone();
    match r {
        PlayRequest::CamSetting(s) => {
            // !Play_CamIsNotFixed: Interface_ChangeHudVisibilityMode(2) for SCENE_TRANSITION (no interface).
            if play.cam_is_not_fixed() {
                play.game_camera.change_setting(&d.camera, s);
            }
        }
        PlayRequest::ChangeSetting(s) => {
            play.game_camera.change_setting(&d.camera, s);
        }
        PlayRequest::DoorCam { door, bg_cam_index, timers } => {
            play.game_camera.change_door_cam(&d.camera, &play.col, Some(door), bg_cam_index, timers[0], timers[1], timers[2]);
        }
        PlayRequest::CamDone => {
            play.camera_set_finished_flag(oot_game::camera::CAM_ID_MAIN);
        }
        PlayRequest::OcarinaSetInstrument(i) => play.audio.audio_ocarina_set_instrument(i),
        PlayRequest::StartOcarina(a) => play.message_start_ocarina(a),
        PlayRequest::CamViewTarget(t) => play.game_camera.set_target(t),
        PlayRequest::HorseChild { horse, mounted } => {
            if let Some(a) = play.actors.actor_mut(horse) {
                a.child = if mounted { me } else { None };
            }
        }
        PlayRequest::HorseClearFlag8(h) => {
            if let Some(horse) = play.actors.downcast_mut::<crate::en_horse::EnHorse>(h) {
                horse.state_flags &= !crate::en_horse::ENHORSE_FLAG_8;
            }
        }
        PlayRequest::HorseCameraSetting => oot_game::horse::actor_request_horse_camera_setting(play),
        // CAM_STATE_EXTERNAL_FINISHED.
        PlayRequest::CamClearFinished => play.game_camera.state_flags &= !0x8,
        PlayRequest::WarpSparkles(params) => {
            let r = play.actor_spawn(crate::demo_kankyo::ACTOR_DEMO_KANKYO, Vec3::ZERO, [0, 0, 0], params);
            if r.is_err() && params == crate::demo_kankyo::DEMOKANKYO_WARP_OUT {
                crate::demo_kankyo::environment_warp_song_leave(play);
            }
        }
        PlayRequest::RoomLoad(n) => {
            play.room_request(n);
        }
        PlayRequest::RoomChangeDone => play.room_change_done(),
        PlayRequest::OpenDoor { door, open_anim } => {
            if let Some(dr) = play.actors.downcast_mut::<crate::en_door::EnDoor>(door) {
                dr.open_anim = open_anim;
                dr.player_is_opening = true;
            } else if let Some(dr) = play.actors.downcast_mut::<crate::door_killer::DoorKiller>(door) {
                dr.open_anim = open_anim;
                dr.player_is_opening = true;
            }
        }
        PlayRequest::SlidingDoorActive(door) => {
            if let Some(dr) = play.actors.downcast_mut::<crate::door_shutter::DoorShutter>(door) {
                dr.is_active = 1;
            } else if let Some(dr) = play.actors.downcast_mut::<crate::door_gerudo::DoorGerudo>(door) {
                dr.is_active = 1;
            }
        }
        PlayRequest::DoorRoom { door } => {
            let room = play.room_ctx.cur.num;
            let attached = play.actors.actor_mut(door).and_then(|a| {
                a.room = room;
                a.child.or(a.parent)
            });
            if let Some(a) = attached.and_then(|h| play.actors.actor_mut(h)) {
                a.room = room;
            }
        }
        PlayRequest::TalkRequest(h) => {
            if let Some(a) = play.actors.actor_mut(h) {
                a.flags |= ACTOR_FLAG_TALK;
            }
        }
        PlayRequest::SetTextId { actor, text_id } => {
            if let Some(a) = play.actors.actor_mut(actor) {
                a.text_id = text_id;
            }
        }
        PlayRequest::StartTextbox { text_id, actor } => play.start_textbox(text_id, actor),
        PlayRequest::DoAction(action) => play.interface_ctx.set_do_action(action),
        PlayRequest::SetParent(h) => {
            if let Some(a) = play.actors.actor_mut(h) {
                a.parent = me;
            }
        }
        PlayRequest::ChangeLightSetting(s) => play.env_ctx.change_light_setting(s),
        PlayRequest::Bonk { actor, rot_z } => {
            if let Some(a) = play.actors.actor_mut(actor) {
                if rot_z {
                    a.home_rot.z = 1;
                } else {
                    a.home_rot.y = 1;
                }
            }
        }
        PlayRequest::ChestOpen { chest, unk_1f4 } => {
            if let Some(c) = play.actors.downcast_mut::<crate::en_box::EnBox>(chest) {
                c.unk_1f4 = unk_1f4;
            }
        }
        PlayRequest::SetCameraData { data2 } => play.game_camera.set_camera_data(4, data2, 0),
        PlayRequest::OnePointCutscene { cs_id, timer, player, parent } => {
            let actor = if player { play.player.and_then(|h| play.cam_actor(h)) } else { None };
            play.onepoint_cutscene_init(cs_id, timer, actor, parent);
        }
        PlayRequest::DropCollectible { pos, params } => {
            crate::en_item00::item_drop_collectible(play, pos, params);
        }
        PlayRequest::ItemGive(item) => {
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), item);
        }
        PlayRequest::NaviCall(state) => {
            let cs_idle = play.cs_ctx.state == oot_game::cutscene::CS_STATE_IDLE;
            play.interface_ctx.set_navi_call(state, cs_idle, &mut play.audio);
        }
        PlayRequest::GetItemFanfare(gi) => {
            use oot_game::audio::*;
            use oot_game::item::*;
            if (GI_RUPEE_GREEN..=GI_RUPEE_RED).contains(&gi) || (GI_RUPEE_PURPLE..=GI_RUPEE_GOLD).contains(&gi) || (GI_RUPEE_GREEN_LOSE..=GI_RUPEE_PURPLE_LOSE).contains(&gi) || gi == GI_RECOVERY_HEART {
                play.audio.play_sfx_centered(oot_game::audio::sfx::NA_SE_SY_GET_BOXITEM);
            } else {
                let pieces = play.save.inventory.quest_items & 0xF000_0000;
                let temp1 = if gi == GI_HEART_CONTAINER_2 || gi == GI_HEART_CONTAINER || (gi == GI_HEART_PIECE && pieces == 4 << QUEST_HEART_PIECE_COUNT) {
                    NA_BGM_HEART_GET | 0x900
                } else if gi == GI_HEART_PIECE {
                    NA_BGM_SMALL_ITEM_GET
                } else {
                    NA_BGM_ITEM_GET | 0x900
                };
                play.audio.play_fanfare(temp1);
            }
        }
        PlayRequest::FadeOutAllSeq(n) => play.audio.func_800f6964(n),
        PlayRequest::GameOverState(s) => play.game_over_ctx.state = s,
        PlayRequest::LetterboxSizeTarget(t) => play.letterbox.set_size_target(t),
        PlayRequest::UpdateBottleItem { item, button } => {
            if !(1..=3).contains(&button) {
                // cButtonSlots[button - 1]: the C reads out of the array for B.
                log::warn!("Player_UpdateBottleHeld: heldItemButton {button} isn't a C button");
            } else {
                let set = oot_game::item::inventory_update_bottle_item(&mut play.save, item, button as u8);
                play.pause_ctx.cursor_item[oot_game::kaleido::PAUSE_ITEM as usize] = set as u16;
            }
        }
        PlayRequest::SpawnBottleFairy(pos) => {
            if let Err(e) = play.actor_spawn(crate::en_elf::ACTOR_EN_ELF, pos, [0; 3], crate::en_elf::FAIRY_REVIVE_BOTTLE) {
                log::warn!("Player_SpawnFairy (FAIRY_REVIVE_BOTTLE): {e:?}");
            }
        }
        PlayRequest::SpawnBottleDrop { id, pos, rot, params } => {
            if let Err(e) = play.actor_spawn(id, pos, rot, params) {
                log::warn!("Player_Action_8084EFC0: spawning actor {id:#x}: {e:?}");
            }
        }
        PlayRequest::HealthChangeBy(amount) => {
            oot_game::item::health_change_by(&mut play.save, Some(&mut play.audio), amount);
        }
        PlayRequest::SpawnReviveFairy(pos) => {
            if let Err(e) = play.actor_spawn(crate::en_elf::ACTOR_EN_ELF, pos, [0; 3], crate::en_elf::FAIRY_REVIVE_DEATH) {
                log::debug!("the revival's fairy: {e:?}");
            }
        }
        PlayRequest::BurnDekuShield(pos) => {
            // Actor_Spawn(ACTOR_ITEM_SHIELD, params 1): the burning shield thrown off.
            if let Err(e) = play.actor_spawn(crate::item_shield::ACTOR_ITEM_SHIELD, pos, [0; 3], 1) {
                log::debug!("Item_Shield: {e:?}");
            }
            play.start_textbox(0x305F, None);
        }
        PlayRequest::ShieldParticles { pos, metal } => {
            let fx = if metal { cc::HitFx::ShieldParticlesMetal(pos) } else { cc::HitFx::ShieldParticlesWood(pos) };
            play.collision_check_hit_fx(vec![fx]);
        }
        PlayRequest::FreezeFlash => {
            if play.actors.freeze_flash_timer == 0 {
                play.actors.freeze_flash_timer = 1;
            }
        }
        PlayRequest::RoomDrawParam0 => {
            if let Some(s) = &mut play.scene {
                s.draw.room_draw_params[0] = 1;
            }
        }
        PlayRequest::HammerShock => play.actors.unk_02 = 4,
        PlayRequest::Rumble { source_strength, duration, decrease_rate } => play.rumble.request(0.0, source_strength, duration, decrease_rate),
        PlayRequest::SubTimerToFinalSecond => play.interface_set_sub_timer_to_final_second(),
        PlayRequest::RestoreNayrusLove(pos) => {
            player_spawn_magic_spell(play, pos, 1);
        }
        PlayRequest::UseLens => play.player_use_lens(),
        PlayRequest::DisableLens => play.actor_disable_lens(),
        PlayRequest::Blood { kind, pos } => play.collision_check_hit_fx(vec![cc::HitFx::Blood(kind, pos)]),
        PlayRequest::Quake { speed, y, duration } => {
            // Player_RequestQuake: the s32s passed on as the setters' s16s.
            let quake_index = play.quake_request(oot_game::camera::CAM_ID_MAIN, oot_game::quake::QUAKE_TYPE_3);
            play.quake_set_speed(quake_index, speed as i16);
            play.quake_set_perturbations(quake_index, y as i16, 0, 0, 0);
            play.quake_set_duration(quake_index, duration as i16);
        }
        PlayRequest::TitleCardClear => {
            play.title_ctx.clear();
        }
        PlayRequest::HaltAllActors => play.halt_all_actors = true,
        // Handled by Player's update, which keeps the handle.
        PlayRequest::SpawnMagicSpell { .. } | PlayRequest::SpellCamera | PlayRequest::EndSpellCamera | PlayRequest::SpawnHeldArrow { .. } | PlayRequest::SpawnHeldHook { .. } | PlayRequest::SpawnHeldExplosive { .. } | PlayRequest::SpawnMThunder { .. } | PlayRequest::SpawnBoomerang { .. } => {}
        PlayRequest::KillHeld(h) => {
            if let Some(a) = play.actors.actor_mut(h) {
                a.kill();
            }
        }
        PlayRequest::HbaAmmo(n) => play.interface_ctx.hba_ammo = n,
        PlayRequest::ShootingGalleryStatus(n) => play.shooting_gallery_status = n,
        PlayRequest::ReleaseHeld(h) => {
            if let Some(a) = play.actors.actor_mut(h) {
                a.parent = None;
            }
        }
        PlayRequest::Lift { actor, bg_check_clear } => {
            if let Some(a) = play.actors.actor_mut(actor) {
                a.parent = me;
                a.bg_check_flags &= !bg_check_clear;
            }
        }
        PlayRequest::Throw { actor, yaw, speed, velocity_y } => {
            if let Some(a) = play.actors.actor_mut(actor) {
                a.world_rot.y = yaw;
                a.speed_xz = speed;
                a.velocity.y = velocity_y;
            }
        }
        PlayRequest::PutDown(h) => {
            if let Some(a) = play.actors.actor_mut(h) {
                a.velocity.y = 0.0;
                a.speed_xz = 0.0;
            }
        }
        PlayRequest::HoldHeavyBlock { actor, hand } => {
            if let Some(b) = play.actors.get_mut(actor).and_then(|a| a.as_any_mut().downcast_mut::<crate::bg_heavy_block::BgHeavyBlock>()) {
                b.unk_164 = b.actor.world_to_actor_coords(hand);
            }
        }
        PlayRequest::Launch { actor, speed, velocity_y, gravity, min_velocity_y } => {
            if let Some(a) = play.actors.actor_mut(actor) {
                a.speed_xz = speed;
                a.velocity.y = velocity_y;
                a.gravity = gravity;
                a.min_velocity_y = min_velocity_y;
            }
        }
        PlayRequest::SpawnArrow { pos, rot, params } => {
            if let Err(e) = play.actor_spawn(ACTOR_EN_ARROW, pos, rot, params) {
                log::debug!("En_Arrow: {e:?}");
            }
        }
        PlayRequest::CamRequestMode(mode) => {
            play.game_camera.change_mode(&play.data.camera, mode);
            play.camera_sfx();
        }
        PlayRequest::Audio(a) => match a {
            PlayerAudio::BgmVolumeOffDuringFanfare => play.audio.audio_set_bgm_volume_off_during_fanfare(),
            PlayerAudio::BgmVolumeOnDuringFanfare => play.audio.audio_set_bgm_volume_on_during_fanfare(),
            PlayerAudio::StopBgmAndFanfare(d) => play.audio.audio_stop_bgm_and_fanfare(d),
            PlayerAudio::PlayFanfare(id) => play.audio.play_fanfare(id),
        },
        PlayRequest::Sfx(s) => {
            use oot_game::audio::sfx::SfxPos;
            let Some(me) = me else { return };
            let pos = SfxPos::Actor(me);
            let a = &mut play.audio;
            match s {
                PlayerSfx::NoPos(id) => a.play_sfx_centered(id),
                PlayerSfx::Actor(id) => a.play_sfx_at_pos(pos, id),
                PlayerSfx::Footstep(id, v) => a.func_800f4010(pos, id, v),
                PlayerSfx::F4138(id, v) => a.func_800f4138(pos, id, v),
                PlayerSfx::F4190(id) => a.func_800f4190(pos, id),
                PlayerSfx::CodeReverb(r) => a.set_code_reverb(r),
                PlayerSfx::StopById(id) => a.stop_sfx_by_id(id),
                PlayerSfx::BaseFilter(f) => a.set_base_filter(f),
                PlayerSfx::AtActor(h, id) => a.play_sfx_at_pos(SfxPos::Actor(h), id),
                PlayerSfx::AtFaroresWind(id) => a.play_sfx_at_pos(SfxPos::FaroresWind, id),
            }
        }
    }
}

/// `func_8083816C`: floor types that count as a void floor with `FLOOR_PROPERTY_12`.
fn func_8083816C(floor_type: u32) -> bool {
    floor_type == FLOOR_TYPE_4 || floor_type == FLOOR_TYPE_7 || floor_type == FLOOR_TYPE_12
}

/// No item tables (play without the pack).
static NO_ITEMS: oot_game::item::ItemTables = oot_game::item::ItemTables { get_items: Vec::new(), draw_items: Vec::new() };

