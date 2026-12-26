//! `Boss_Sst` (`ovl_Boss_Sst/z_boss_sst.c`): Bongo Bongo, the Shadow Temple's boss: a head upside down
//! on its neck, seen only through the Lens of Truth, and two hands that beat the drum Link fights on
//! (`bg_sst_floor`). Three actors of the one kind, whose `params` say which: the scene places the
//! head, which spawns the drum and the hands. The hands' actions are in `boss_sst_hands`, the ice,
//! the shock wave and the shadow in `boss_sst_effects`; here the shared parts and the head.
//!
//! - **The intro** (`HeadLurk`, `HeadIntro`): once Link is under 1000 up (he falls in from the door,
//!   1680 up) he's dropped on the drum's middle, bounces, and the hands beat round him faster and
//!   faster, the camera going from one to the other; the head comes up, closes its eye and vanishes.
//!   611 frames, or 178 from the second bounce on a second try.
//! - **Unhurt** (`HeadNeutral`, `HeadWait`): the head turns to keep Link's side of the room opposite,
//!   the right hand beating every 28 frames and the left every 7, for 127; then one hand (or both)
//!   attacks, and it waits for them.
//! - **A hand hit** (`HeadDamagedHand`): it opens its eye. One frozen (an ice arrow), it can be shot
//!   until the other hand breaks the ice (`HeadFrozenHand`); both hurt, it charges across the
//!   room at Link with them (`HeadReadyCharge`, `HeadCharge`, `HeadEndCharge`), and its eye is open to
//!   an arrow.
//! - **Hit in the eye**: it falls (`HeadStunned`), for 50 frames is struck with the sword or a stick
//!   (`HeadVulnerable`, `HeadDamage`: 36 health; the hookshot pulls Link to it, and holds it there),
//!   and gets up (`HeadRecover`).
//! - **The death** (`HeadDeath` to `HeadFinish`): it thrashes with its hands, darkens, falls and melts
//!   into a shadow that fades; the blue warp and the heart container, then the room's clear flag.
//!
//! The head is hidden by `vVanish` (`actionVar` here): then it's drawn only with the lens on, by
//! `ACTOR_FLAG_REACT_TO_LENS`, in the translucent buffer; its limbs are still placed, so its eye and
//! spheres are where they'd be. The draws also place what the updates read: the head's focus and
//! eye's cylinder (limb 8), every sphere, and `center`, where its cries sound from (its focus on the
//! screen): `draw_update` here, with the thrashing's random shakes.
//!
//! **@bug (game)**s, kept: the intro is shortened on a second try only if Link's second bounce comes
//! before the timer has gone from 611 to 546 (the C's own note: a jump slash on the way in puts it
//! off); a clap that missed marks its arrows or magic in a static (`dropFlag`), which a hit on
//! either hand before they're dropped leaves set, for the next clap to drop whether it caught Link
//! or not.
//!
//! Placed once: the Shadow Temple's boss room (`SCENE_SHADOW_TEMPLE_BOSS`), room 1, params 0xFFFF.
//!
//! **Params**: -1 (`BONGO_HEAD`) the head, what's placed; 0 (`BONGO_LEFT_HAND`) and 1
//! (`BONGO_RIGHT_HAND`) the hands, which it spawns and which aren't to be placed.
//! **Flags**: sets switch 0x14; reads the room's clear flag (set: beaten, the warp and the heart
//! container at once) and sets it at the death; reads and sets
//! `EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE` (0x77: a second try has the short intro, without the name).

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::{Cylinder16, Sphere16};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, approach_s, cos_s, f2s, sin_s, smooth_step_to_f, smooth_step_to_s, step_to_f, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, PLAYER_STATE1_DEAD, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx_at, enemy_start_finishing_blow, player_play_sfx,
};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::arms_hook::{ACTOR_FLAG_HOOKSHOT_ATTACHED, ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER};
use crate::bg_mori::actor_base;
use crate::bg_sst_floor::{ACTOR_BG_SST_FLOOR, BONGOFLOOR_HIT, BONGOFLOOR_REST};
use crate::boss_fd::{PLAYER_CSACTION_7, add_rot, limb_matrices};
use crate::boss_ganondrof::player_pos;
use crate::boss_goma::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::boss_sst_effects::{BOSS_SST_EFFECT_COUNT, BossSstEffect, EffectMode, draw_effects, env, ice_shatter, prim};
use crate::door_warp1::WARP_DUNGEON_ADULT;
use crate::player::{Player, STATE1_13, STATE1_14};

/// `ACTOR_BOSS_SST` (`actor_table.h`).
pub const ACTOR_BOSS_SST: i16 = 0x00E9;
pub const OBJECT: &str = "object_sst";
pub const OVERLAY: &str = "ovl_Boss_Sst";

/// `BossSstType`.
pub const BONGO_HEAD: i16 = -1;
pub const BONGO_LEFT_HAND: i16 = 0;
pub const BONGO_RIGHT_HAND: i16 = 1;
/// `LEFT`, `RIGHT`: `sHands[]`'s.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;

/// `ROOM_CENTER_X`, `ROOM_CENTER_Y`, `ROOM_CENTER_Z` (`sRoomCenter`).
pub const ROOM_CENTER: Vec3 = Vec3::new(-50.0, 0.0, 0.0);

/// `NAVI_ENEMY_BONGO_BONGO` (`actor.h`).
pub const NAVI_ENEMY_BONGO_BONGO: u8 = 0x29;
/// `EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE: u16 = 0x77;
/// The switch set by every init.
const SWITCH_ENTERED: i32 = 0x14;
/// `PLAYER_CSACTION_8` (`player.h`).
const PLAYER_CSACTION_8: u8 = 8;
/// `PLAYER_STATE1_5` (`player.h`): no input.
pub const PLAYER_STATE1_5: u32 = 1 << 5;

/// `NA_SE_EN_SHADEST_*` (`enemybank_table.h`).
pub const NA_SE_EN_SHADEST_TAIKO_LOW: u16 = 0x3950;
pub const NA_SE_EN_SHADEST_TAIKO_HIGH: u16 = 0x3951;
pub const NA_SE_EN_SHADEST_CLAP: u16 = 0x3952;
pub const NA_SE_EN_SHADEST_FLY_ATTACK: u16 = 0x3953;
pub const NA_SE_EN_SHADEST_HAND_WAVE: u16 = 0x3964;
pub const NA_SE_EN_SHADEST_CATCH: u16 = 0x3965;
pub const NA_SE_EN_SHADEST_LAND: u16 = 0x3966;
pub const NA_SE_EN_SHADEST_HAND_FLY: u16 = 0x3967;
pub const NA_SE_EN_SHADEST_SHAKEHAND: u16 = 0x3968;
pub const NA_SE_EN_SHADEST_DAMAGE: u16 = 0x3969;
pub const NA_SE_EN_SHADEST_DAMAGE_HAND: u16 = 0x396A;
pub const NA_SE_EN_SHADEST_DISAPPEAR: u16 = 0x396B;
pub const NA_SE_EN_SHADEST_FREEZE: u16 = 0x396E;
pub const NA_SE_EN_SHADEST_DEAD: u16 = 0x396F;
pub const NA_SE_EN_SHADEST_LAST: u16 = 0x398C;
pub const NA_SE_EN_SHADEST_MOVE: u16 = 0x398D;
pub const NA_SE_EN_SHADEST_PRAY: u16 = 0x398E;

/// `BossSstHandState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HandState {
    #[default]
    Wait,
    Beat,
    Retreat,
    Slam,
    Sweep,
    Punch,
    Clap,
    Grab,
    Damaged,
    Frozen,
    BreakIce,
    Death,
}

/// `sSubCamAtPoints`, `sSubCamEyePoints`: the death's shots, from the head.
const SUB_CAM_AT_POINTS: [Vec3; 8] = [
    Vec3::new(-100.0, 300.0, 0.0),
    Vec3::new(100.0, 300.0, 100.0),
    Vec3::new(-50.0, 600.0, 100.0),
    Vec3::new(0.0, 400.0, 200.0),
    Vec3::new(0.0, 200.0, 200.0),
    Vec3::new(-100.0, 0.0, 200.0),
    Vec3::new(-200.0, 0.0, 100.0),
    Vec3::new(-110.0, 180.0, 730.0),
];
const SUB_CAM_EYE_POINTS: [Vec3; 8] = [
    Vec3::new(200.0, 800.0, 800.0),
    Vec3::new(-200.0, 700.0, 1400.0),
    Vec3::new(200.0, 100.0, 750.0),
    Vec3::new(0.0, 200.0, 900.0),
    Vec3::new(0.0, 200.0, 900.0),
    Vec3::new(300.0, 400.0, 1200.0),
    Vec3::new(-100.0, 200.0, 800.0),
    Vec3::new(-100.0, 200.0, 800.0),
];

/// `Boss_Sst_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_SST,
    name: "Boss_Sst",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`: the head or a hand.
pub const PART: Field = Field::whole(
    "params",
    Kind::Named(&[(BONGO_HEAD as i32, "BONGO_HEAD"), (BONGO_LEFT_HAND as i32, "BONGO_LEFT_HAND"), (BONGO_RIGHT_HAND as i32, "BONGO_RIGHT_HAND")]),
    "the head (what's placed), or a hand, which the head spawns",
);

/// Boss_Sst's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PART],
    flags: &[
        FlagUse::new(Flag::Clear).reads().sets().note("beaten: the warp and the heart container at once"),
        FlagUse::new(Flag::Switch("0x14")).sets().note("set by each of the three's init"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE)).reads().sets().note("the fight begun: a second try has the short intro"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0629).cond("C-Up while it's targeted").note("Navi: Bongo Bongo: the eye of truth"),
    ],
};

const fn sphere(limb: u8, center: [i16; 3], radius: i16, damage: u8) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK1,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_ON,
        },
        limb,
        model_sphere: Sphere16 { center, radius },
        scale: 100,
    }
}

/// `sJntSphElementsInitHand`: the palm and the fingers.
pub const JNT_SPH_ELEMENTS_INIT_HAND: [ColliderJntSphElementInit; 11] = [
    sphere(2, [2000, -1500, 250], 65, 0),
    sphere(10, [0, 0, 0], 22, 0),
    sphere(11, [500, 0, 0], 22, 0),
    sphere(15, [-250, -250, 0], 25, 0),
    sphere(16, [500, -250, 0], 25, 0),
    sphere(20, [250, -250, 0], 25, 0),
    sphere(21, [500, -250, 0], 25, 0),
    sphere(25, [0, 0, 0], 27, 0),
    sphere(26, [750, 0, 0], 26, 0),
    sphere(5, [750, -150, 0], 21, 0),
    sphere(6, [750, 0, 0], 20, 0),
];

/// `sJntSphElementsInitHead`: the last, on the eye, for the hookshot alone and off until it's down.
pub const JNT_SPH_ELEMENTS_INIT_HEAD: [ColliderJntSphElementInit; 11] = [
    sphere(7, [1500, 0, 0], 70, 0x30),
    sphere(6, [0, 0, 0], 75, 0x30),
    sphere(4, [5000, 0, 0], 120, 0x30),
    sphere(3, [-2500, 0, 0], 150, 0x30),
    sphere(43, [1500, 0, 0], 80, 0x30),
    sphere(43, [7500, 0, 0], 70, 0x30),
    sphere(44, [3000, 0, 0], 60, 0x30),
    sphere(40, [1500, 0, 0], 80, 0x30),
    sphere(40, [7500, 0, 0], 70, 0x30),
    sphere(41, [3000, 0, 0], 60, 0x30),
    {
        let mut s = sphere(8, [1500, 0, 0], 70, 0x30);
        s.info.ac_dmg_info.dmg_flags = DMG_HOOKSHOT;
        s.info.ac_elem_flags = ACELEM_NONE;
        s
    },
];

/// `sJntSphInitHand`'s and `sJntSphInitHead`'s bases.
pub const JNT_SPH_INIT_HAND: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };
pub const JNT_SPH_INIT_HEAD: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_HARD, at_flags: AT_TYPE_ENEMY, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };

/// `sCylinderInitHead`: the eye.
pub const CYLINDER_INIT_HEAD: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_NONE | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 85, height: 100, y_shift: -50, pos: [0, 0, 0] },
};

/// `sCylinderInitHand`: a slam's shock wave.
pub const CYLINDER_INIT_HAND: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_KNOCKBACK, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 85, height: 1, y_shift: 0, pos: [0, 0, 0] },
};

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 36, cyl_radius: 100, cyl_height: 100, mass: 200 };

/// The damage reactions: 3 an ice arrow or Nayru's Love's magic (`HandFrozen`), 4 the light magic
/// (as any other).
pub const REACTION_ICE: u8 = 3;

/// `sDamageTable`.
const DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(2, 0x0), // Deku stick
        dmg_entry(1, 0x0), // Slingshot
        dmg_entry(2, 0x0), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(2, 0x0), // Normal arrow
        dmg_entry(2, 0x0), // Hammer swing
        dmg_entry(2, 0x0), // Hookshot
        dmg_entry(1, 0x0), // Kokiri sword
        dmg_entry(2, 0x0), // Master sword
        dmg_entry(4, 0x0), // Giant's Knife
        dmg_entry(2, 0x0), // Fire arrow
        dmg_entry(4, 0x3), // Ice arrow
        dmg_entry(2, 0x0), // Light arrow
        dmg_entry(4, 0x0), // Unk arrow 1
        dmg_entry(2, 0x0), // Unk arrow 2
        dmg_entry(2, 0x0), // Unk arrow 3
        dmg_entry(0, 0x0), // Fire magic
        dmg_entry(4, 0x3), // Ice magic
        dmg_entry(4, 0x4), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0x0), // Kokiri spin
        dmg_entry(4, 0x0), // Giant spin
        dmg_entry(2, 0x0), // Master spin
        dmg_entry(2, 0x0), // Kokiri jump
        dmg_entry(8, 0x0), // Giant jump
        dmg_entry(4, 0x0), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sSubCamAt`, `sSubCamEye`, `sSubCamAtVel`, `sSubCamEyeVel`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cam {
    pub at: Vec3,
    pub eye: Vec3,
    pub at_vel: Vec3,
    pub eye_vel: Vec3,
}

impl Cam {
    /// `BossSst_SetCameraTargets`: from the shot before (the first, from where it is) to shot
    /// `target_index`, by `factor` of the way a frame.
    fn set_targets(&mut self, factor: f32, target_index: usize) {
        if target_index != 0 {
            self.at = SUB_CAM_AT_POINTS[target_index - 1];
            self.eye = SUB_CAM_EYE_POINTS[target_index - 1];
        }
        self.at_vel = (SUB_CAM_AT_POINTS[target_index] - self.at) * factor;
        self.eye_vel = (SUB_CAM_EYE_POINTS[target_index] - self.eye) * factor;
    }
}

/// The overlay's statics (`sHandState` is each hand's own `hand_state` here).
#[derive(Debug)]
pub struct Statics {
    pub head: Option<ActorHandle>,
    pub hands: [Option<ActorHandle>; 2],
    pub floor: Option<ActorHandle>,
    pub hand_offsets: [Vec3; 2],
    pub hand_yaw_offsets: [i16; 2],
    pub sub_cam_id: i16,
    pub cam: Cam,
    pub body_static: bool,
    pub body_color: [u8; 4],
    pub static_color: [u8; 4],
    /// `BossSst_HandClap`'s `dropFlag`.
    pub drop_flag: bool,
}

impl Default for Statics {
    fn default() -> Statics {
        Statics {
            head: None,
            hands: [None; 2],
            floor: None,
            hand_offsets: [Vec3::ZERO; 2],
            hand_yaw_offsets: [0; 2],
            sub_cam_id: 0,
            cam: Cam { at: Vec3::ZERO, eye: Vec3::new(100.0, 100.0, 0.0), at_vel: Vec3::ZERO, eye_vel: Vec3::ZERO },
            body_static: false,
            body_color: [255; 4],
            static_color: [0, 0, 0, 255],
            drop_flag: false,
        }
    }
}

/// The statics, as they come with the overlay's first instance.
pub fn st(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BOSS_SST)
}

/// `f` with Player.
pub(crate) fn with_player<R>(play: &mut PlayState, f: impl FnOnce(&mut Player) -> R) -> Option<R> {
    play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)).map(f)
}

/// `f` with one of the others (not the one updating).
pub(crate) fn with_sst<R>(play: &mut PlayState, h: Option<ActorHandle>, f: impl FnOnce(&mut BossSst) -> R) -> Option<R> {
    h.and_then(|h| play.actors.downcast_mut::<BossSst>(h)).map(f)
}

/// `Player_PlaySfx(GET_PLAYER(play), id)`.
pub(crate) fn player_sfx(play: &mut PlayState, id: u16) {
    if let Some(h) = play.player {
        player_play_sfx(play, h, id);
    }
}

/// `sFloor->dyna.actor.params = BONGOFLOOR_HIT`.
pub(crate) fn strike_floor(play: &mut PlayState) {
    if let Some(f) = st(play).floor.and_then(|h| play.actors.actor_mut(h)) {
        f.params = BONGOFLOOR_HIT;
    }
}

/// `(player->actor.world.pos.y > -50.0f) && !(player->stateFlags1 & (DEAD | 13 | 14))`: Link's up on
/// the drum, alive.
pub(crate) fn player_ready(play: &mut PlayState) -> bool {
    with_player(play, |p| p.actor.world_pos.y > -50.0 && p.state1 & (PLAYER_STATE1_DEAD | STATE1_13 | STATE1_14) == 0).unwrap_or(false)
}

/// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
fn player_cs(play: &mut PlayState, mode: u8) {
    let me = play.cur_actor;
    play.player_set_cs_action_with_halted_actors(me, mode);
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    HeadLurk,
    HeadIntro,
    HeadNeutral,
    HeadWait,
    HeadDamagedHand,
    HeadReadyCharge,
    HeadCharge,
    HeadEndCharge,
    HeadFrozenHand,
    HeadUnfreezeHand,
    HeadStunned,
    HeadVulnerable,
    HeadDamage,
    HeadRecover,
    HeadDeath,
    HeadThrash,
    HeadDarken,
    HeadFall,
    HeadMelt,
    HeadFinish,
    HandWait,
    HandDownbeat,
    HandDownbeatEnd,
    HandOffbeat,
    HandOffbeatEnd,
    HandReadySlam,
    HandSlam,
    HandEndSlam,
    HandReadySweep,
    HandSweep,
    HandReadyPunch,
    HandPunch,
    HandReadyClap,
    HandClap,
    HandEndClap,
    HandReadyGrab,
    HandGrab,
    HandCrush,
    HandEndCrush,
    HandSwing,
    HandRetreat,
    HandReel,
    HandReadyShake,
    HandShake,
    HandReadyCharge,
    HandFrozen,
    HandReadyBreakIce,
    HandBreakIce,
    HandStunned,
    HandDamage,
    HandRecover,
    HandThrash,
    HandDarken,
    HandFall,
    HandMelt,
    HandFinish,
}

/// `actor.draw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawFn {
    /// `NULL`.
    None,
    /// `BossSst_DrawHead`, `BossSst_DrawHand`.
    Body,
    /// `BossSst_DrawEffects`.
    Effects,
}

/// `BossSstHandTrail`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HandTrail {
    pub pos: Vec3,
    pub rot: [i16; 3],
    pub z_pos_mod: f32,
    pub y_rot_mod: i16,
}

/// The hands' poses, by `params`.
pub(crate) const HAND_IDLE_ANIMS: [&str; 2] = ["gBongoLeftHandIdleAnim", "gBongoRightHandIdleAnim"];
pub(crate) const HAND_FLAT_POSES: [&str; 2] = ["gBongoLeftHandFlatPoseAnim", "gBongoRightHandFlatPoseAnim"];
pub(crate) const HAND_OPEN_POSES: [&str; 2] = ["gBongoLeftHandOpenPoseAnim", "gBongoRightHandOpenPoseAnim"];
pub(crate) const HAND_FIST_POSES: [&str; 2] = ["gBongoLeftHandFistPoseAnim", "gBongoRightHandFistPoseAnim"];
pub(crate) const HAND_CLENCH_ANIMS: [&str; 2] = ["gBongoLeftHandClenchAnim", "gBongoRightHandClenchAnim"];
pub(crate) const HAND_DAMAGE_POSES: [&str; 2] = ["gBongoLeftHandDamagePoseAnim", "gBongoRightHandDamagePoseAnim"];
pub(crate) const HAND_PUSHOFF_POSES: [&str; 2] = ["gBongoLeftHandPushoffPoseAnim", "gBongoRightHandPushoffPoseAnim"];
pub(crate) const HAND_HANG_POSES: [&str; 2] = ["gBongoLeftHandHangPoseAnim", "gBongoRightHandHangPoseAnim"];
const HAND_ANIMS: [&[&str; 2]; 8] =
    [&HAND_IDLE_ANIMS, &HAND_FLAT_POSES, &HAND_OPEN_POSES, &HAND_FIST_POSES, &HAND_CLENCH_ANIMS, &HAND_DAMAGE_POSES, &HAND_PUSHOFF_POSES, &HAND_HANG_POSES];

/// The head's animations.
const EYE_OPEN_IDLE: &str = "gBongoHeadEyeOpenIdleAnim";
const EYE_CLOSE_IDLE: &str = "gBongoHeadEyeCloseIdleAnim";
const EYE_OPEN: &str = "gBongoHeadEyeOpenAnim";
const EYE_CLOSE: &str = "gBongoHeadEyeCloseAnim";
const DAMAGED_HAND: &str = "gBongoHeadDamagedHandAnim";
const CHARGE: &str = "gBongoHeadChargeAnim";
pub(crate) const KNOCKOUT: &str = "gBongoHeadKnockoutAnim";
const STUNNED: &str = "gBongoHeadStunnedAnim";
const DAMAGE: &str = "gBongoHeadDamageAnim";
const RECOVER: &str = "gBongoHeadRecoverAnim";
const HEAD_ANIMS: [&str; 10] = [EYE_OPEN_IDLE, EYE_CLOSE_IDLE, EYE_OPEN, EYE_CLOSE, DAMAGED_HAND, CHARGE, KNOCKOUT, STUNNED, DAMAGE, RECOVER];

const HEAD_SKEL: &str = "gBongoHeadSkel";
const HAND_SKELS: [&str; 2] = ["gBongoLeftHandSkel", "gBongoRightHandSkel"];

/// The colliders' ids.
pub const COL_JNT_SPH: u8 = 0;
pub const COL_CYLINDER: u8 = 1;

pub struct BossSst {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub anims: HashMap<&'static str, Anim>,
    pub action: Action,
    /// `actor.draw`.
    pub draw_fn: DrawFn,
    /// `sHandState[params]`.
    pub hand_state: HandState,
    /// `actionVar`: the head's `vVanish` (1: seen only with the lens), a hand's `vParity` (1 the
    /// right one, -1 the left).
    pub action_var: i8,
    pub ready: bool,
    pub effect_mode: EffectMode,
    pub timer: i16,
    pub hand_ang_speed: i16,
    pub hand_max_speed: i16,
    pub hand_z_pos_mod: i16,
    pub hand_y_rot_mod: i16,
    pub amplitude: i16,
    pub target_yaw: i16,
    pub target_roll: i16,
    pub radius: f32,
    /// The head's focus on the screen, for its cries; a hand's place to swing or shake round.
    pub center: Vec3,
    pub collider_jnt_sph: ColliderJntSph,
    pub collider_cylinder: ColliderCylinder,
    pub effects: [BossSstEffect; BOSS_SST_EFFECT_COUNT],
    pub trail_index: i16,
    pub trail_count: i16,
    pub hand_trails: [HandTrail; 7],
    /// The head's joints as `BossSst_OverrideHeadDraw` left them in the last draw, and
    /// `BossSst_DrawHead`'s shake of the whole (`HeadThrash`), its 3x3.
    drawn_joints: Vec<[i16; 3]>,
    drawn_shake: [f32; 9],
    /// What the draw reads of the play state: `sBodyStatic`, `sBodyColor`, `sStaticColor` and
    /// `gameplayFrames`.
    drawn_body: (bool, [u8; 4], [u8; 4]),
    drawn_frames: u32,
}

const NO_SHAKE: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

impl BossSst {
    /// `BossSst_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let is_head = PART.get(actor.params) == BONGO_HEAD;
        let side = if PART.get(actor.params) == BONGO_LEFT_HAND { LEFT } else { RIGHT };
        let Some(assets) = play.assets.clone() else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let loaded = (|| -> anyhow::Result<_> {
            // A hand's colour filter lasts as long as the head's gBongoHeadKnockoutAnim.
            let names: Vec<&'static str> = if is_head { HEAD_ANIMS.to_vec() } else { HAND_ANIMS.iter().map(|a| a[side]).chain([KNOCKOUT]).collect() };
            let anims = names.into_iter().map(|n| Ok((n, assets.animation(OBJECT, n)?))).collect::<anyhow::Result<HashMap<_, _>>>()?;
            Ok((assets.skeleton(OBJECT, if is_head { HEAD_SKEL } else { HAND_SKELS[side] })?, anims))
        })();
        let (skeleton, anims) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("Boss_Sst: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_BONGO_BONGO;
        actor.target_mode = 5;
        actor.scale = Vec3::splat(0.02);
        actor.col_chk_info.set_info(Some(&DAMAGE_TABLE), &COL_CHK_INFO_INIT);
        play.flags.set_switch(SWITCH_ENTERED);
        let skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anims[if is_head { EYE_OPEN_IDLE } else { HAND_IDLE_ANIMS[side] }].clone()));
        let (jnt_sph, cylinder) = if is_head {
            (ColliderJntSph::new(&JNT_SPH_INIT_HEAD, &JNT_SPH_ELEMENTS_INIT_HEAD), ColliderCylinder::new(&CYLINDER_INIT_HEAD))
        } else {
            (ColliderJntSph::new(&JNT_SPH_INIT_HAND, &JNT_SPH_ELEMENTS_INIT_HAND), ColliderCylinder::new(&CYLINDER_INIT_HAND))
        };
        let mut this = BossSst {
            actor,
            drawn_joints: skel.joint_table.clone(),
            skel,
            skeleton,
            anims,
            action: if is_head { Action::HeadLurk } else { Action::HandWait },
            draw_fn: DrawFn::Body,
            hand_state: HandState::Wait,
            action_var: 0,
            ready: false,
            effect_mode: EffectMode::Null,
            timer: 0,
            hand_ang_speed: 0,
            hand_max_speed: 0,
            hand_z_pos_mod: 0,
            hand_y_rot_mod: 0,
            amplitude: 0,
            target_yaw: 0,
            target_roll: 0,
            radius: 0.0,
            center: Vec3::ZERO,
            collider_jnt_sph: jnt_sph,
            collider_cylinder: cylinder,
            effects: [BossSstEffect::default(); BOSS_SST_EFFECT_COUNT],
            trail_index: 0,
            trail_count: 0,
            hand_trails: [HandTrail::default(); 7],
            drawn_shake: NO_SHAKE,
            drawn_body: (false, [255; 4], [0, 0, 0, 255]),
            drawn_frames: 0,
        };
        if is_head {
            this.init_head(play);
        } else {
            if side == LEFT {
                this.action_var = -1;
                this.collider_jnt_sph.elements[0].dim.model_sphere.center[2] *= -1;
            } else {
                this.action_var = 1;
            }
            this.actor.shape_init(0.0, ShadowDraw::Circle, 95.0);
            this.hand_z_pos_mod = -3500;
            this.actor.target_arrow_offset = 5000.0;
            this.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            this.hand_setup_wait();
        }
        Box::new(this)
    }

    fn init_head(&mut self, play: &mut PlayState) {
        let floor = Self::spawn(play, ACTOR_BG_SST_FLOOR, ROOM_CENTER, BONGOFLOOR_REST);
        st(play).floor = floor;
        self.actor.shape_init(70000.0, ShadowDraw::Circle, 95.0);
        // sHead: at its first update, as it has no handle yet.
        self.actor.world_pos = ROOM_CENTER + Vec3::new(50.0, 0.0, -650.0);
        self.actor.home_pos = self.actor.world_pos;
        self.actor.shape_rot.y = 0;
        if play.flags.get_clear(play.room_ctx.cur.num) {
            Self::spawn(play, ACTOR_DOOR_WARP1, ROOM_CENTER + Vec3::Z * 400.0, WARP_DUNGEON_ADULT);
            Self::spawn(play, ACTOR_ITEM_B_HEART, ROOM_CENTER - Vec3::Z * 200.0, 0);
            self.actor.kill();
            return;
        }
        let at = self.actor.world_pos;
        let left = Self::spawn(play, ACTOR_BOSS_SST, at + Vec3::new(200.0, 0.0, 400.0), BONGO_LEFT_HAND);
        let right = Self::spawn(play, ACTOR_BOSS_SST, at + Vec3::new(-200.0, 0.0, 400.0), BONGO_RIGHT_HAND);
        st(play).hands = [left, right];
        for (h, other) in [(left, right), (right, left)] {
            with_sst(play, h, |s| s.actor.child = other);
        }
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.radius = -650.0;
        self.actor.target_arrow_offset = 4000.0;
        // BossSst_HeadSetupLurk.
        self.draw_fn = DrawFn::None;
        for h in [left, right] {
            with_sst(play, h, |s| s.draw_fn = DrawFn::None);
        }
        self.action_var = 0;
        self.action = Action::HeadLurk;
        // Actor_ChangeCategory(ACTORCAT_BOSS), where it is already, puts it at the list's head, before
        // the hands: at its first update here (it isn't in the list yet).
    }

    /// `Actor_Spawn` with no rotation.
    fn spawn(play: &mut PlayState, id: i16, pos: Vec3, params: i16) -> Option<ActorHandle> {
        play.actor_spawn(id, pos, [0; 3], params).map_err(|e| log::warn!("Boss_Sst: actor {id:#x} not spawned: {e:?}")).ok()
    }

    /// `vVanish`.
    pub fn vanished(&self) -> bool {
        self.action_var != 0
    }

    /// `this->actor.params`, as an index.
    pub(crate) fn side(&self) -> usize {
        if PART.get(self.actor.params) == BONGO_LEFT_HAND { LEFT } else { RIGHT }
    }

    /// `Animation_GetLastFrame`.
    pub(crate) fn last_frame(&self, name: &str) -> f32 {
        self.anims[name].last_frame()
    }

    /// `Animation_MorphToLoop`.
    pub(crate) fn morph_to_loop(&mut self, name: &str, morph: f32) {
        self.skel.change(self.anims[name].clone(), 1.0, 0.0, 0.0, ANIMMODE_LOOP, morph);
    }

    /// `Animation_MorphToPlayOnce`.
    pub(crate) fn morph_to_play_once(&mut self, name: &str, morph: f32) {
        let a = self.anims[name].clone();
        let last = a.last_frame();
        self.skel.change(a, 1.0, 0.0, last, ANIMMODE_ONCE, morph);
    }

    /// `Actor_SetColorFilter(.., 255, COLORFILTER_BUFFLAG_OPA, duration)`.
    pub(crate) fn color_filter(&mut self, color: u16, duration: f32) {
        self.actor.set_color_filter(color, 255, COLORFILTER_BUFFLAG_OPA, duration as u16);
    }

    /// `colliderJntSph.base.atFlags &= ~(AT_ON | AT_HIT)`.
    pub(crate) fn at_off(&mut self) {
        self.collider_jnt_sph.base.at_flags &= !(AT_ON | AT_HIT);
    }

    /// `SkinMatrix_Vec3fMtxFMultXYZ(&play->viewProjectionMtxF, &this->actor.focus.pos, &this->center)`.
    pub(crate) fn set_center(&mut self, play: &PlayState) {
        self.center = (play.view_proj * self.actor.focus_pos.extend(1.0)).truncate();
    }

    /// `BossSst_HeadSfx`: at the head's `center`.
    pub(crate) fn head_sfx(&self, play: &mut PlayState, id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), id);
        }
    }

    /// `f` with each hand.
    fn with_hands(play: &mut PlayState, mut f: impl FnMut(&mut BossSst)) {
        for h in st(play).hands {
            with_sst(play, h, &mut f);
        }
    }

    /// `HAND_STATE(sHands[LEFT])`, `HAND_STATE(sHands[RIGHT])`.
    fn hand_states(play: &mut PlayState) -> [HandState; 2] {
        st(play).hands.map(|h| with_sst(play, h, |s| s.hand_state).unwrap_or_default())
    }

    /// `BossSst_HeadLurk`.
    fn head_lurk(&mut self, play: &mut PlayState) {
        if self.actor.y_dist_to_player < 1000.0 {
            self.head_setup_intro(play);
        }
    }

    fn head_setup_intro(&mut self, play: &mut PlayState) {
        self.timer = 611;
        self.ready = false;
        with_player(play, |p| {
            p.actor.world_pos = ROOM_CENTER + Vec3::Y * 1000.0;
            p.linear_velocity = 0.0;
            p.actor.shape_rot.y = i16::MIN;
            p.target_yaw = i16::MIN;
            p.current_yaw = i16::MIN;
            p.actor.velocity.y = 0.0;
            p.fall_start_height = 0;
            p.state1 |= PLAYER_STATE1_5;
        });
        play.start_manual();
        player_cs(play, PLAYER_CSACTION_8);
        let id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(id, CAM_STAT_ACTIVE);
        let at = player_pos(play);
        let begun = play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE);
        let s = st(play);
        s.sub_cam_id = id;
        s.cam.at = at;
        if begun {
            s.cam.eye.z = ROOM_CENTER.z - 100.0;
        }
        self.set_camera(play);
        play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
        self.action = Action::HeadIntro;
    }

    /// `Play_SetCameraAtEye(play, sSubCamId, &sSubCamAt, &sSubCamEye)`.
    fn set_camera(&self, play: &mut PlayState) {
        let (id, cam) = (st(play).sub_cam_id, st(play).cam);
        play.camera_set_at_eye(id, cam.at, cam.eye);
    }

    /// The main camera back, from where the sub camera is.
    fn end_camera(&self, play: &mut PlayState) {
        let id = st(play).sub_cam_id;
        play.copy_camera(CAM_ID_MAIN, id);
        play.change_camera_status(id, CAM_STAT_WAIT);
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_ACTIVE);
        play.clear_camera(id);
    }

    /// The three shown.
    fn show_all(&mut self, play: &mut PlayState) {
        Self::with_hands(play, |h| h.draw_fn = DrawFn::Body);
        self.draw_fn = DrawFn::Body;
    }

    /// `BossSst_HeadIntro`.
    fn head_intro(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.skel.update() {
            self.morph_to_loop(EYE_CLOSE_IDLE, -3.0);
        }
        let hands = st(play).hands;
        let home = hands.map(|h| h.and_then(|h| play.actors.actor(h)).map_or(Vec3::ZERO, |a| a.home_pos));
        let begun = play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE);
        let mut cam = st(play).cam;
        // A shot: at and eye, from a place.
        let shot = |cam: &mut Cam, from: Vec3, at: [f32; 3], eye: [f32; 3]| (cam.at, cam.eye) = (from + Vec3::from(at), from + Vec3::from(eye));
        if self.timer == 0 {
            self.end_intro(play);
            return;
        } else if self.timer >= 546 {
            let (pos, touch) = with_player(play, |p| {
                if p.actor.world_pos.y > 100.0 {
                    p.actor.world_pos.x = ROOM_CENTER.x;
                    p.actor.world_pos.z = ROOM_CENTER.z;
                    p.linear_velocity = 0.0;
                    p.actor.shape_rot.y = i16::MIN;
                    p.target_yaw = i16::MIN;
                    p.current_yaw = i16::MIN;
                }
                (p.actor.world_pos, p.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0)
            })
            .unwrap_or_default();
            cam.at = pos;
            if touch {
                if !self.ready {
                    strike_floor(play);
                    self.ready = true;
                    play.rumble.request(self.actor.xyz_dist_to_player_sq, 255, 20, 150);
                    if let Some(f) = st(play).floor {
                        audio_play_actor_sfx_at(play, f, NA_SE_EN_SHADEST_TAIKO_HIGH);
                    }
                } else if begun {
                    // @bug (game): only if the second bounce comes before the timer's 545.
                    self.show_all(play);
                    self.timer = 178;
                    cam.at = Vec3::new(ROOM_CENTER.x - 23.0, 0.0, 0.0);
                } else {
                    self.timer = 546;
                }
            }
        } else if self.timer >= 478 {
            cam.eye += Vec3::new(10.0, 10.0, -10.0);
        } else if self.timer >= 448 {
            if self.timer == 460 {
                self.show_all(play);
                with_player(play, |p| {
                    p.actor.world_pos.x = ROOM_CENTER.x;
                    p.actor.world_pos.z = ROOM_CENTER.z;
                });
                with_sst(play, hands[RIGHT], |h| h.hand_setup_downbeat());
                shot(&mut cam, home[RIGHT], [0.0, -20.0, 10.0], [150.0, 100.0, 80.0]);
            } else if self.timer > 460 {
                cam.eye += Vec3::new(-40.0, -40.0, 20.0);
            }
        } else {
            let t = self.timer;
            let (intro_state_timer, tempo) = match t {
                372.. => (t - 372, 6),
                304.. => (t - 304, 5),
                244.. => (t - 244, 4),
                192.. => (t - 192, 3),
                148.. => (t - 148, 2),
                112.. => (t - 112, 1),
                _ => (t % 28, 0),
            };
            match (tempo, intro_state_timer) {
                (6, _) if t == 447 => {
                    cam.at = player_pos(play);
                    cam.eye = ROOM_CENTER + Vec3::new(-200.0, 160.0, -190.0);
                }
                (6, 11) => shot(&mut cam, home[RIGHT], [30.0, 0.0, 20.0], [100.0, 10.0, -210.0]),
                (6, 62) => shot(&mut cam, home[LEFT], [0.0, 50.0, 100.0], [110.0, 180.0, -70.0]),
                (5, 11) => shot(&mut cam, home[RIGHT], [40.0, -90.0, -40.0], [-20.0, 210.0, 170.0]),
                (5, _) if t == 368 => shot(&mut cam, home[LEFT], [-20.0, 0.0, 0.0], [-70.0, 170.0, 150.0]),
                (4, 11) => shot(&mut cam, home[RIGHT], [30.0, 70.0, 40.0], [110.0, -140.0, -10.0]),
                (4, _) if t == 300 => shot(&mut cam, home[LEFT], [-20.0, -80.0, 320.0], [-130.0, 130.0, -150.0]),
                (3, _) if t == 240 => shot(&mut cam, home[LEFT], [-190.0, -110.0, 40.0], [120.0, 130.0, 50.0]),
                (3, 12) => shot(&mut cam, ROOM_CENTER, [50.0, -90.0, -200.0], [50.0, 350.0, 150.0]),
                _ => {}
            }
            if t <= 198 {
                self.reveal(play, &mut cam, begun);
            }
            if intro_state_timer == 12 {
                with_sst(play, hands[RIGHT], |h| h.hand_setup_downbeat());
            }
            if intro_state_timer != 5 && intro_state_timer % ((tempo * 2) + 7) == 5 {
                with_sst(play, hands[LEFT], |h| h.hand_setup_offbeat());
            }
        }
        st(play).cam = cam;
        self.set_camera(play);
    }

    /// `BossSst_HeadIntro` at 0: the fight.
    fn end_intro(&mut self, play: &mut PlayState) {
        Self::with_hands(play, |h| h.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED);
        with_player(play, |p| p.state1 &= !PLAYER_STATE1_5);
        play.stop_manual();
        player_cs(play, PLAYER_CSACTION_7);
        st(play).cam.at += Vec3::new(0.0, 30.0, 300.0);
        self.set_camera(play);
        self.end_camera(play);
        play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE);
        self.head_setup_neutral();
        self.collider_jnt_sph.base.oc_flags1 |= OC1_ON;
        Self::with_hands(play, |h| h.collider_jnt_sph.base.oc_flags1 |= OC1_ON);
        self.timer = 112;
    }

    /// `BossSst_HeadIntro`'s last 198 frames: the camera up at the head, its name and the music at 113,
    /// and its vanishing at 20.
    fn reveal(&mut self, play: &mut PlayState, cam: &mut Cam, begun: bool) {
        let reveal_state_timer = 198 - self.timer;
        if begun && reveal_state_timer <= 44 {
            cam.at += Vec3::new(492.0 * 0.01, 200.0 * 0.01, 0.0);
            cam.eye += Vec3::new(-80.0 * 0.01, -360.0 * 0.01, 1000.0 * 0.01);
        } else if self.timer <= 20 {
            cam.at += Vec3::new(0.0, -700.0 * 0.01, 900.0 * 0.01);
            cam.eye += Vec3::new(650.0 * 0.01, 400.0 * 0.01, 1550.0 * 0.01);
            self.action_var = 1;
            self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        } else if reveal_state_timer < 40 {
            cam.at += Vec3::new(125.0 * 0.01, 350.0 * 0.01, 500.0 * 0.01);
            cam.eye += Vec3::new(200.0 * 0.01, -850.0 * 0.01, 0.0);
        } else if (45..85).contains(&reveal_state_timer) {
            cam.at += Vec3::new(-250.0 * 0.01, 425.0 * 0.01, -1200.0 * 0.01);
            cam.eye += Vec3::new(-650.0 * 0.01, 125.0 * 0.01, -350.0 * 0.01);
        } else if reveal_state_timer == 85 {
            if !begun && let Some(&(object, offset, w, h)) = oot_game::title_card::BOSS_NAMES.iter().find(|n| n.0 == OBJECT) {
                // TitleCard_InitBossName(gBongoTitleCardTex, 160, 180, 128, 40).
                play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
            }
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS));
            self.morph_to_play_once(EYE_CLOSE, -5.0);
            self.head_sfx(play, NA_SE_EN_SHADEST_DISAPPEAR);
        }
    }

    fn head_setup_wait(&mut self) {
        if !self.skel.is(EYE_CLOSE_IDLE) {
            self.morph_to_loop(EYE_CLOSE_IDLE, -5.0);
        }
        self.action = Action::HeadWait;
    }

    /// `BossSst_HeadWait`: until both hands are done.
    fn head_wait(&mut self, play: &mut PlayState) {
        self.skel.update();
        if Self::hand_states(play) == [HandState::Wait; 2] {
            self.head_setup_neutral();
        }
    }

    fn head_setup_neutral(&mut self) {
        self.timer = 127;
        self.ready = false;
        self.action = Action::HeadNeutral;
    }

    /// `BossSst_HeadNeutral`.
    fn head_neutral(&mut self, play: &mut PlayState) {
        self.skel.update();
        if !self.ready && Self::hand_states(play).iter().all(|s| matches!(s, HandState::Beat | HandState::Wait)) {
            self.ready = true;
        }
        if self.ready && self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            if player_ready(play) {
                let side = (play.rand.zero_one() <= 0.5) as usize;
                let h = st(play).hands[side];
                with_sst(play, h, |s| s.ready = true);
                self.head_setup_wait();
            } else {
                self.timer = 28;
            }
        } else {
            let yaw = vec3f_yaw(player_pos(play), ROOM_CENTER).wrapping_add(i16::MIN);
            approach_s(&mut self.actor.shape_rot.y, yaw, 4, 0x400);
            if self.timer == 28 || self.timer == 84 {
                self.head_sfx(play, NA_SE_EN_SHADEST_PRAY);
            }
        }
    }

    pub(crate) fn head_setup_damaged_hand(&mut self, both_hands: bool) {
        self.morph_to_play_once(if both_hands { EYE_OPEN } else { DAMAGED_HAND }, -5.0);
        self.action = Action::HeadDamagedHand;
    }

    /// `BossSst_HeadDamagedHand`.
    fn head_damaged_hand(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            let states = Self::hand_states(play);
            if states == [HandState::Damaged; 2] {
                // BossSst_HeadSetupReadyCharge.
                self.morph_to_loop(EYE_OPEN_IDLE, -5.0);
                self.actor.speed_xz = 0.0;
                self.collider_cylinder.base.ac_flags |= AC_ON;
                self.action = Action::HeadReadyCharge;
            } else if states.contains(&HandState::Frozen) {
                // BossSst_HeadSetupFrozenHand.
                self.morph_to_loop(EYE_OPEN_IDLE, -5.0);
                self.ready = false;
                self.collider_cylinder.base.ac_flags |= AC_ON;
                self.action = Action::HeadFrozenHand;
            } else if self.skel.is(EYE_OPEN) {
                self.head_setup_unfreeze_hand();
            } else {
                self.head_setup_wait();
            }
        }
    }

    /// `BossSst_HeadReadyCharge`: turning to Link until both hands are ready.
    fn head_ready_charge(&mut self, play: &mut PlayState) {
        self.skel.update();
        if st(play).hands.into_iter().all(|h| with_sst(play, h, |s| s.ready && s.action == Action::HandReadyCharge).unwrap_or(false)) {
            // BossSst_HeadSetupCharge.
            let a = self.anims[CHARGE].clone();
            let last = a.last_frame();
            self.skel.change(a, 0.5, 0.0, last, ANIMMODE_ONCE_INTERP, -5.0);
            Self::with_hands(play, |h| h.hand_set_damage(0x20));
            self.collider_jnt_sph.base.at_flags |= AT_ON;
            self.actor.speed_xz = 3.0;
            self.radius = -650.0;
            self.ready = false;
            self.action = Action::HeadCharge;
        } else {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 4, 0x800, 0x400);
        }
    }

    /// `BossSst_HeadCharge`: back, then across the room 180 down, up again over the last 60.
    fn head_charge(&mut self, play: &mut PlayState) {
        let anim_finish = self.skel.update();
        if !self.ready && self.skel.on_frame(6.0) {
            self.ready = true;
            self.actor.speed_xz = 0.25;
            self.skel.play_speed = 0.2;
        }
        self.actor.speed_xz = (self.actor.speed_xz * 1.25).min(45.0);
        if self.ready {
            if smooth_step_to_f(&mut self.radius, 650.0, 0.4, self.actor.speed_xz, 1.0) < 10.0 {
                self.radius = 650.0;
                // BossSst_HeadSetupEndCharge.
                self.morph_to_loop(EYE_CLOSE_IDLE, -20.0);
                self.target_yaw = vec3f_yaw(self.actor.world_pos, ROOM_CENTER);
                self.at_off();
                self.collider_cylinder.base.ac_flags &= !AC_ON;
                self.radius *= -1.0;
                self.action = Action::HeadEndCharge;
            } else {
                self.actor.world_pos.y = self.actor.home_pos.y - ((650.0 - self.radius) * 3.0).min(180.0);
            }
            if !anim_finish {
                st(play).hand_offsets.iter_mut().for_each(|o| o.z += 5.0);
            }
        } else {
            approach_f(&mut self.radius, -700.0, 0.4, self.actor.speed_xz);
            step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 180.0, 20.0);
            st(play).hand_offsets.iter_mut().for_each(|o| o.y += 5.0);
        }
        if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            self.at_off();
            Self::with_hands(play, |h| h.at_off());
            actor_set_player_knockback_large_no_damage(play, 10.0, self.actor.shape_rot.y, 5.0);
            player_sfx(play, NA_SE_PL_BODY_HIT);
        }
    }

    /// `BossSst_HeadEndCharge`: turned round, at the room's other side.
    fn head_end_charge(&mut self, play: &mut PlayState) {
        self.skel.update();
        if smooth_step_to_s(&mut self.actor.shape_rot.y, self.target_yaw, 4, 0x800, 0x100) == 0 {
            Self::with_hands(play, |h| h.hand_setup_retreat());
            self.head_setup_neutral();
        }
    }

    /// `BossSst_HeadFrozenHand`: until the ice is broken.
    fn head_frozen_hand(&mut self) {
        self.skel.update();
        if self.ready {
            self.head_setup_unfreeze_hand();
        }
    }

    fn head_setup_unfreeze_hand(&mut self) {
        self.morph_to_play_once(EYE_CLOSE, -5.0);
        self.collider_cylinder.base.ac_flags &= !AC_ON;
        self.action = Action::HeadUnfreezeHand;
    }

    /// `BossSst_HeadUnfreezeHand`.
    fn head_unfreeze_hand(&mut self) {
        if self.skel.update() {
            self.head_setup_wait();
        }
    }

    fn head_setup_stunned(&mut self, play: &mut PlayState) {
        self.morph_to_play_once(KNOCKOUT, -5.0);
        self.color_filter(COLORFILTER_COLORFLAG_BLUE, self.last_frame(KNOCKOUT));
        self.at_off();
        self.collider_cylinder.base.ac_flags &= !AC_ON;
        self.action_var = 0;
        self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
        self.head_sfx(play, NA_SE_EN_SHADEST_FREEZE);
        self.action = Action::HeadStunned;
    }

    /// `Math_StepToF` of the hands' places to 600 ahead, 200 to each side.
    fn spread_hands(play: &mut PlayState) {
        let o = &mut st(play).hand_offsets;
        step_to_f(&mut o[LEFT].z, 600.0, 20.0);
        step_to_f(&mut o[RIGHT].z, 600.0, 20.0);
        step_to_f(&mut o[LEFT].x, 200.0, 20.0);
        step_to_f(&mut o[RIGHT].x, -200.0, 20.0);
    }

    /// `BossSst_HeadStunned`: thrown up and down again by its animation's frame.
    fn head_stunned(&mut self, play: &mut PlayState) {
        Self::spread_hands(play);
        self.actor.velocity.y += self.actor.gravity;
        let anim_finish = self.skel.update();
        let current_frame = self.skel.cur_frame;
        let home = self.actor.home_pos.y;
        if current_frame <= 6.0 {
            let bounce = (((PI / 11.0) * current_frame).sin() * 100.0) + (home - 180.0);
            if self.actor.world_pos.y < bounce {
                self.actor.world_pos.y = bounce;
            }
        } else if current_frame <= 11.0 {
            self.actor.world_pos.y = (((PI / 11.0) * current_frame).sin() * 170.0) + (home - 250.0);
        } else {
            self.actor.world_pos.y = (((current_frame - 11.0) * (PI / 5.0)).sin() * 50.0) + (home - 250.0);
        }
        if anim_finish || self.skel.on_frame(11.0) {
            self.head_sfx(play, NA_SE_EN_SHADEST_LAND);
        }
        if self.radius < -500.0 {
            smooth_step_to_f(&mut self.radius, -500.0, 1.0, 50.0, 5.0);
        } else {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.5, 15.0, 3.0);
            self.radius += self.actor.speed_xz;
        }
        self.radius = self.radius.min(400.0);
        self.actor.world_pos.y += self.actor.velocity.y;
        if anim_finish {
            self.head_setup_vulnerable();
        }
    }

    fn head_setup_vulnerable(&mut self) {
        self.morph_to_loop(STUNNED, -5.0);
        self.collider_cylinder.base.ac_flags |= AC_ON;
        self.collider_cylinder.info.ac_dmg_info.dmg_flags = DMG_SWORD | DMG_DEKU_STICK;
        self.actor.speed_xz = 0.0;
        self.collider_jnt_sph.elements[10].info.ac_elem_flags |= ACELEM_ON | ACELEM_HOOKABLE;
        self.collider_jnt_sph.elements[0].info.ac_elem_flags &= !ACELEM_ON;
        if self.action != Action::HeadDamage {
            self.timer = 50;
        }
        self.action = Action::HeadVulnerable;
    }

    /// `BossSst_HeadVulnerable`: 50 frames (won back two a frame while Link's hooked to it).
    fn head_vulnerable(&mut self, play: &mut PlayState) {
        self.skel.update();
        Self::spread_hands(play);
        if self.actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED != 0 {
            self.timer = (self.timer + 2).min(50);
        } else {
            if self.timer != 0 {
                self.timer -= 1;
            }
            if self.timer == 0 {
                Self::with_hands(play, |h| h.hand_setup_recover());
                // BossSst_HeadSetupRecover.
                self.morph_to_play_once(RECOVER, -5.0);
                self.collider_cylinder.base.ac_flags &= !AC_ON;
                self.collider_cylinder.info.ac_dmg_info.dmg_flags = DMG_DEFAULT;
                self.collider_jnt_sph.elements[10].info.ac_elem_flags &= !(ACELEM_ON | ACELEM_HOOKABLE);
                self.collider_jnt_sph.elements[0].info.ac_elem_flags |= ACELEM_ON;
                self.action_var = 1;
                self.actor.speed_xz = 5.0;
                self.action = Action::HeadRecover;
            }
        }
    }

    fn head_setup_damage(&mut self, play: &mut PlayState) {
        self.morph_to_play_once(DAMAGE, -3.0);
        let last = self.last_frame(DAMAGE);
        self.color_filter(COLORFILTER_COLORFLAG_RED, last);
        Self::with_hands(play, |h| h.color_filter(COLORFILTER_COLORFLAG_RED, last));
        self.collider_cylinder.base.ac_flags &= !AC_ON;
        self.head_sfx(play, NA_SE_EN_SHADEST_DAMAGE);
        self.action = Action::HeadDamage;
    }

    /// `BossSst_HeadDamage`: the vulnerable time running on.
    fn head_damage(&mut self) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.skel.update() {
            self.head_setup_vulnerable();
        }
    }

    /// `BossSst_HeadRecover`.
    fn head_recover(&mut self, play: &mut PlayState) {
        let anim_finish = self.skel.update();
        // Unset in the C before frame 10 (and not read: the animation isn't over).
        let mut diff = f32::MAX;
        if self.skel.cur_frame < 10.0 {
            self.actor.world_pos.y += 10.0;
            st(play).hand_offsets.iter_mut().for_each(|o| o.y -= 10.0);
            smooth_step_to_f(&mut self.radius, -750.0, 1.0, self.actor.speed_xz, 2.0);
        } else {
            self.actor.speed_xz = (self.actor.speed_xz * 1.25).min(50.0);
            diff = smooth_step_to_f(&mut self.radius, -650.0, 1.0, self.actor.speed_xz, 2.0);
            diff += smooth_step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 0.5, 30.0, 3.0);
        }
        if anim_finish && diff < 10.0 {
            self.actor.world_pos.y = self.actor.home_pos.y;
            self.radius = -650.0;
            Self::with_hands(play, |h| h.hand_setup_retreat());
            self.head_setup_neutral();
        }
    }

    /// `BossSst_UpdateDeathCamera`: on, the shots turned as the head is and set where it is, 140 under
    /// its home.
    fn update_death_camera(&self, play: &mut PlayState) {
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let (at, base) = (self.actor.world_pos, self.actor.home_pos.y - 140.0);
        let turned = |v: Vec3| Vec3::new(at.x + (v.z * sn) + (v.x * cs), base + v.y, at.z + (v.z * cs) - (v.x * sn));
        let s = st(play);
        s.cam.at += s.cam.at_vel;
        s.cam.eye += s.cam.eye_vel;
        let (id, cam) = (s.sub_cam_id, s.cam);
        play.camera_set_at_eye(id, turned(cam.at), turned(cam.eye));
    }

    fn head_setup_death(&mut self, play: &mut PlayState) {
        self.morph_to_loop(EYE_OPEN_IDLE, -5.0);
        self.head_sfx(play, NA_SE_EN_SHADEST_DEAD);
        self.color_filter(COLORFILTER_COLORFLAG_RED, 60.0);
        self.timer = 60;
        self.collider_cylinder.base.ac_flags &= !AC_ON;
        self.collider_jnt_sph.base.oc_flags1 &= !OC1_ON;
        Self::with_hands(play, |h| {
            h.color_filter(COLORFILTER_COLORFLAG_RED, 60.0);
            h.collider_jnt_sph.base.oc_flags1 &= !OC1_ON;
        });
        play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
        let id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(id, CAM_STAT_ACTIVE);
        play.copy_camera(id, CAM_ID_MAIN);
        let player = play.player;
        play.player_set_cs_action_with_halted_actors(player, PLAYER_CSACTION_8);
        play.start_manual();
        let eye = play.active_camera().eye;
        let s = st(play);
        s.sub_cam_id = id;
        s.cam.eye = eye;
        self.action = Action::HeadDeath;
    }

    /// `BossSst_HeadDeath`: 60 frames: the camera on it, and from 48 over it, Link put opposite.
    fn head_death(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 140.0, 20.0);
        if self.timer == 0 {
            Self::with_hands(play, |h| h.hand_setup_thrash());
            // BossSst_HeadSetupThrash.
            self.morph_to_play_once(EYE_OPEN_IDLE, -5.0);
            self.timer = 160;
            self.target_yaw = self.actor.shape_rot.y;
            st(play).cam.set_targets(1.0 / 80.0, 1);
            self.action = Action::HeadThrash;
        } else if self.timer > 48 {
            let (id, eye) = (st(play).sub_cam_id, st(play).cam.eye);
            play.camera_set_at_eye(id, self.actor.focus_pos, eye);
            step_to_f(&mut self.radius, -350.0, 10.0);
        } else if self.timer == 48 {
            let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
            with_player(play, |p| {
                p.actor.world_pos.x = ROOM_CENTER.x + (400.0 * sn) + (cs * -120.0);
                p.actor.world_pos.z = ROOM_CENTER.z + (400.0 * cs) - (sn * -120.0);
                p.actor.shape_rot.y = vec3f_yaw(p.actor.world_pos, ROOM_CENTER);
            });
            let (eye, at) = (play.active_camera().eye, play.active_camera().at);
            let cam = &mut st(play).cam;
            cam.eye = self.actor.world_to_actor_coords(eye);
            cam.at = self.actor.world_to_actor_coords(at);
            self.radius = -350.0;
            self.actor.world_pos.x = ROOM_CENTER.x - (sn * 350.0);
            self.actor.world_pos.z = ROOM_CENTER.z - (cs * 350.0);
            cam.set_targets(1.0 / 48.0, 0);
            self.update_death_camera(play);
        } else {
            self.update_death_camera(play);
        }
    }

    /// `BossSst_HeadThrash`: 160 frames of shaking (its draw's).
    fn head_thrash(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 && self.actor.shape_rot.y == self.target_yaw {
            // BossSst_HeadSetupDarken.
            self.timer = 160;
            st(play).cam.set_targets(1.0 / 80.0, 2);
            self.action = Action::HeadDarken;
        } else if self.timer >= 80 {
            self.update_death_camera(play);
        }
    }

    /// `BossSst_HeadDarken`: 80 frames to black, then 80 to a dark blue of static.
    fn head_darken(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer >= 80 {
            if self.timer == 80 {
                st(play).body_static = true;
            }
            self.update_death_camera(play);
            let s = st(play);
            s.body_color[..3].fill(((self.timer * 3) - 240) as u8);
            if self.timer == 80 {
                s.cam.set_targets(1.0 / 80.0, 3);
            }
        } else {
            let s = st(play);
            s.body_color[2] = (80 - self.timer) as u8;
            let c = ((80 - self.timer) as f32 / 8.0) as u8;
            s.body_color[..2].fill(c);
            s.static_color[..3].fill(c);
            self.update_death_camera(play);
            if self.timer == 0 {
                // BossSst_HeadSetupFall.
                self.actor.speed_xz = 1.0;
                st(play).cam = Cam { at: SUB_CAM_AT_POINTS[3], eye: SUB_CAM_EYE_POINTS[3], at_vel: Vec3::new(0.0, -50.0, 0.0), eye_vel: Vec3::ZERO };
                self.action = Action::HeadFall;
            }
        }
    }

    /// `BossSst_HeadFall`: to 230 under its home.
    fn head_fall(&mut self, play: &mut PlayState) {
        self.actor.speed_xz *= 1.5;
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 230.0, self.actor.speed_xz) {
            // BossSst_HeadSetupMelt.
            self.spawn_head_shadow();
            self.timer = 80;
            st(play).cam.set_targets(1.0 / 60.0, 5);
            self.action = Action::HeadMelt;
        }
        if st(play).cam.at.y > 200.0 {
            self.update_death_camera(play);
        }
    }

    /// `BossSst_HeadMelt`: flat in 80 frames.
    fn head_melt(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.actor.scale.y -= 0.00025;
        self.actor.scale.x += 0.000075;
        self.actor.scale.z += 0.000075;
        self.actor.world_pos.y = self.actor.home_pos.y - 11500.0 * self.actor.scale.y;
        if self.timer == 0 {
            // BossSst_HeadSetupFinish.
            self.draw_fn = DrawFn::Effects;
            self.timer = 40;
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR));
            st(play).cam.set_targets(1.0 / 40.0, 6);
            self.action = Action::HeadFinish;
        } else if self.timer >= 20 {
            self.update_death_camera(play);
        }
    }

    /// `BossSst_HeadFinish`: the shadow spreading for 40 frames, then fading; the warp and the heart
    /// as it's gone, and at -171 the end. Splashes of indigo all along.
    fn head_finish(&mut self, play: &mut PlayState) {
        self.timer -= 1;
        if self.effect_mode == EffectMode::Null {
            if self.timer < -170 {
                self.update_death_camera(play);
                self.end_camera(play);
                let player = play.player;
                play.player_set_cs_action_with_halted_actors(player, PLAYER_CSACTION_7);
                play.stop_manual();
                self.actor.kill();
                Self::with_hands(play, |h| h.actor.kill());
                play.flags.set_clear(play.room_ctx.cur.num);
            }
        } else if self.effects[0].alpha == 0 {
            Self::spawn(play, ACTOR_DOOR_WARP1, ROOM_CENTER, WARP_DUNGEON_ADULT);
            let yaw = self.actor.shape_rot.y;
            Self::spawn(play, ACTOR_ITEM_B_HEART, Vec3::new((sin_s(yaw) * 200.0) + ROOM_CENTER.x, ROOM_CENTER.y, cos_s(yaw) * 200.0 + ROOM_CENTER.z), 0);
            st(play).cam.set_targets(1.0, 7);
            self.effect_mode = EffectMode::Null;
        } else if self.timer == 0 {
            self.effects[0].status = 0;
            self.effects[1].status = -1;
            self.effects[2].status = -1;
        } else if self.timer > 0 {
            self.effects[0].status += 5;
            self.update_death_camera(play);
        }
        // colorIndigo, colorDarkIndigo.
        let alpha = self.effects[0].alpha;
        for _ in 0..5 {
            let x = ROOM_CENTER.x + play.rand.centered_float(800.0);
            let y = (ROOM_CENTER.y - 28.0) + (play.rand.zero_one() * 5.0);
            let z = ROOM_CENTER.z + play.rand.centered_float(800.0);
            play.with_ss(|ss| ss.g_splash_spawn(Vec3::new(x, y, z), Some([80, 80, 150, alpha]), Some([40, 40, 80, alpha]), 0, 0x3E8));
        }
    }

    /// `BossSst_MoveAround`: the head on its circle round the room, the hands where they are from it.
    fn move_around(&mut self, play: &mut PlayState) {
        let yaw = self.actor.shape_rot.y;
        let (sn, cs) = (sin_s(yaw), cos_s(yaw));
        if self.action != Action::HeadEndCharge {
            self.actor.world_pos.x = ROOM_CENTER.x + (self.radius * sn);
            self.actor.world_pos.z = ROOM_CENTER.z + (self.radius * cs);
        }
        let (hands, offsets, yaws) = {
            let s = st(play);
            (s.hands, s.hand_offsets, s.hand_yaw_offsets)
        };
        let at = self.actor.world_pos;
        let turned = |v: Vec3| Vec3::new(at.x + (v.z * sn) + (v.x * cs), at.y + v.y, at.z + (v.z * cs) - (v.x * sn));
        for i in [LEFT, RIGHT] {
            with_sst(play, hands[i], |hand| {
                let a = &mut hand.actor;
                a.world_pos = turned(offsets[i]);
                a.home_pos = turned(Vec3::new(-200.0 * hand.action_var as f32, 0.0, 400.0));
                a.home_rot.y = yaw;
                a.shape_rot.y = yaws[i].wrapping_add(yaw);
                if a.world_pos.y < a.floor_height {
                    a.world_pos.y = a.floor_height;
                }
            });
        }
    }

    /// `BossSst_HeadCollisionCheck`.
    fn head_collision_check(&mut self, play: &mut PlayState) {
        if self.collider_cylinder.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider_cylinder.base.ac_flags &= !AC_HIT;
        if self.actor.col_chk_info.damage_reaction == 0 && self.actor.col_chk_info.damage == 0 {
            return;
        }
        if self.action == Action::HeadVulnerable {
            if self.actor.apply_damage() == 0 {
                enemy_start_finishing_blow(play, &self.actor);
                self.head_setup_death(play);
            } else {
                self.head_setup_damage(play);
            }
            Self::with_hands(play, |h| h.hand_setup_damage());
        } else {
            self.head_setup_stunned(play);
            let states = Self::hand_states(play);
            let hands = st(play).hands;
            if states[RIGHT] == HandState::Frozen {
                ice_shatter(play, hands[RIGHT]);
            } else if states[LEFT] == HandState::Frozen {
                ice_shatter(play, hands[LEFT]);
            }
            Self::with_hands(play, |h| h.hand_setup_stunned());
        }
    }

    /// `BossSst_UpdateHead`.
    fn update_head(&mut self, play: &mut PlayState) {
        let me = play.cur_actor;
        if st(play).head != me {
            st(play).head = me;
            if let Some(h) = me {
                play.actors.change_category(h, ACTORCAT_BOSS);
            }
        }
        let hands = st(play).hands;
        for i in [RIGHT, LEFT] {
            if let Some((pos, yaw)) = hands[i].and_then(|h| play.actors.actor(h)).map(|a| (a.world_pos, a.shape_rot.y)) {
                let s = st(play);
                s.hand_offsets[i] = self.actor.world_to_actor_coords(pos);
                s.hand_yaw_offsets[i] = yaw.wrapping_sub(self.actor.shape_rot.y);
            }
        }
        self.head_collision_check(play);
        match self.action {
            Action::HeadLurk => self.head_lurk(play),
            Action::HeadIntro => self.head_intro(play),
            Action::HeadNeutral => self.head_neutral(play),
            Action::HeadWait => self.head_wait(play),
            Action::HeadDamagedHand => self.head_damaged_hand(play),
            Action::HeadReadyCharge => self.head_ready_charge(play),
            Action::HeadCharge => self.head_charge(play),
            Action::HeadEndCharge => self.head_end_charge(play),
            Action::HeadFrozenHand => self.head_frozen_hand(),
            Action::HeadUnfreezeHand => self.head_unfreeze_hand(),
            Action::HeadStunned => self.head_stunned(play),
            Action::HeadVulnerable => self.head_vulnerable(play),
            Action::HeadDamage => self.head_damage(),
            Action::HeadRecover => self.head_recover(play),
            Action::HeadDeath => self.head_death(play),
            Action::HeadThrash => self.head_thrash(play),
            Action::HeadDarken => self.head_darken(play),
            Action::HeadFall => self.head_fall(play),
            Action::HeadMelt => self.head_melt(play),
            Action::HeadFinish => self.head_finish(play),
            _ => {}
        }
        if self.vanished() {
            if !play.actors.lens_active || self.actor.color_filter_timer != 0 {
                self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
            } else {
                self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
            }
        }
        if self.collider_jnt_sph.base.at_flags & AT_ON != 0 {
            play.collision_check_set_at(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        if !matches!(self.action, Action::HeadLurk | Action::HeadIntro) {
            if self.collider_cylinder.base.ac_flags & AC_ON != 0 {
                play.collision_check_set_ac(&self.actor, COL_CYLINDER, &mut self.collider_cylinder);
            }
            play.collision_check_set_ac(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        if self.collider_jnt_sph.base.oc_flags1 & OC1_ON != 0 {
            play.collision_check_set_oc(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        self.move_around(play);
        if (!self.vanished() || self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0)
            && matches!(self.action, Action::HeadReadyCharge | Action::HeadCharge | Action::HeadFrozenHand | Action::HeadStunned | Action::HeadVulnerable | Action::HeadDamage)
        {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        }
        if self.action == Action::HeadCharge {
            self.head_sfx(play, NA_SE_EN_SHADEST_MOVE - SFX_FLAG);
        }
        self.update_effects(play);
    }

    /// `BossSst_OverrideHeadDraw`'s turns: the shakes of the death.
    fn override_head_draw(&self, play: &mut PlayState) -> Vec<[i16; 3]> {
        let mut joints = self.skel.joint_table.clone();
        // Limbs 3, 39 and 42; 5 and 6; 2.
        let bend = |joints: &mut Vec<[i16; 3]>, amounts: [f32; 3]| {
            for limb in [2, 3, 5, 6, 39, 42] {
                let a = amounts[match limb {
                    5 | 6 => 1,
                    2 => 2,
                    _ => 0,
                }];
                add_rot(&mut joints[limb][2], -a);
            }
        };
        match self.action {
            _ if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS == 0 && self.vanished() => {}
            Action::HeadThrash => {
                let t = self.timer;
                let shake_amp = ((t / 10) + 1) as f32;
                let (whole, fifth) = ((t as f32 * (PI / 5.0)).sin(), ((t % 5) as f32 * (PI / 5.0)).sin());
                let shake = |play: &mut PlayState, spread: f32| ((spread * play.rand.zero_one() + spread * 2.0) / 16.0) * shake_amp;
                for &l in &self.skeleton.draw_order {
                    let limb = l as usize + 1;
                    let rot = &mut joints[limb];
                    match limb {
                        3 | 39 | 42 => {
                            add_rot(&mut rot[0], shake(play, 1280.0) * whole);
                            add_rot(&mut rot[2], -(shake(play, 2048.0) * fifth + 4096.0));
                            if limb == 3 {
                                add_rot(&mut rot[1], shake(play, 1280.0) * whole);
                            }
                        }
                        5 | 6 => {
                            add_rot(&mut rot[2], -(shake(play, 640.0) * fifth + 1280.0));
                            if limb == 5 {
                                add_rot(&mut rot[0], shake(play, 1280.0) * whole);
                                add_rot(&mut rot[1], shake(play, 1280.0) * whole);
                            }
                        }
                        2 => {
                            add_rot(&mut rot[0], shake(play, 512.0) * whole);
                            add_rot(&mut rot[1], shake(play, 512.0) * whole);
                            add_rot(&mut rot[2], -(shake(play, 256.0) * fifth + 512.0));
                        }
                        _ => {}
                    }
                }
            }
            Action::HeadDeath => {
                let timer12 = if self.timer > 48 { self.timer - 36 } else { self.timer.min(6) * 2 };
                let s = (timer12 as f32 * (PI / 24.0)).sin();
                bend(&mut joints, [8192.0 * s, 2560.0 * s, 1024.0 * s]);
            }
            Action::HeadDarken | Action::HeadFall | Action::HeadMelt => bend(&mut joints, [4096.0, 1280.0, 512.0]),
            _ => {}
        }
        joints
    }

    /// `Actor_Draw`'s matrix.
    fn model_matrix(&self) -> MtxF {
        let a = &self.actor;
        let mut m = MtxF::set_translate_rotate_yxz(a.world_pos.x, a.world_pos.y + a.shape_y_offset * a.scale.y, a.world_pos.z, [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z]);
        m.scale(a.scale.x, a.scale.y, a.scale.z);
        m
    }

    /// `BossSst_DrawHead`'s and `BossSst_PostHeadDraw`'s effects on the game.
    fn place_head(&mut self, play: &mut PlayState) {
        let mut model = self.model_matrix();
        self.drawn_shake = NO_SHAKE;
        if self.action == Action::HeadThrash {
            let rand_pitch = play.rand.zero_one() * (2.0 * PI);
            let rand_yaw = play.rand.zero_one() * (2.0 * PI);
            let t = self.timer as f32;
            let shake = |m: &mut MtxF| {
                m.rotate_y(rand_yaw);
                m.rotate_x(rand_pitch);
                m.scale((t * 0.000375) + 1.0, 1.0 - (t * 0.00075), (t * 0.000375) + 1.0);
                m.rotate_x(-rand_pitch);
                m.rotate_y(-rand_yaw);
            };
            shake(&mut model);
            let mut alone = MtxF::IDENTITY;
            shake(&mut alone);
            self.drawn_shake = glam::Mat3::from_mat4(alone.to_mat4()).to_cols_array();
        }
        self.drawn_joints = self.override_head_draw(play);
        let limbs = limb_matrices(&self.skeleton, &self.drawn_joints, model);
        self.place_spheres(&limbs);
        // Limb 8, the eye: zeroVec, headVec.
        if let Some(m) = limbs.get(8 - 1) {
            self.actor.focus_pos = m.mult_vec3f(Vec3::ZERO);
            let p = m.mult_vec3f(Vec3::new(1000.0, 0.0, 0.0));
            self.collider_cylinder.dim.pos = [f2s(p.x), f2s(p.y), f2s(p.z)];
        }
        self.set_center(play);
    }

    /// `Collider_UpdateSpheres` for every limb.
    fn place_spheres(&mut self, limbs: &[MtxF]) {
        for (l, m) in limbs.iter().enumerate() {
            self.collider_jnt_sph.update_spheres(l as u8 + 1, &m.to_mat4());
        }
    }

    /// The hand's trails its draw shows: up to three of the last seven places, each if the hand moved
    /// over 30 in the two frames before it.
    fn drawn_trails(&self) -> [Option<HandTrail>; 3] {
        let mut out = [None; 3];
        if self.trail_count >= 2 {
            let end = (self.trail_count >> 1) as usize;
            let mut idx = (self.trail_index as usize + 4) % 7;
            let mut trail2 = &self.hand_trails[(idx + 2) % 7];
            for o in out.iter_mut().take(end) {
                let trail = &self.hand_trails[idx];
                if trail2.pos.distance_squared(trail.pos) > 30.0 * 30.0 {
                    *o = Some(*trail);
                }
                idx = (idx + 5) % 7;
                trail2 = trail;
            }
        }
        out
    }
}

/// `render_state`'s switches: flags, the colours, then the effects' words.
mod rs {
    /// `BossSst_DrawHead`, `BossSst_DrawHand` (else `BossSst_DrawEffects` alone).
    pub const BODY: u32 = 1;
    /// `sBodyStatic`.
    pub const STATIC: u32 = 2;
    /// The head's: `ACTOR_FLAG_REACT_TO_LENS` (translucent), its limbs' lists NULL, the intro's mask.
    pub const LENS: u32 = 4;
    pub const HIDDEN: u32 = 8;
    pub const MASK: u32 = 0x10;
    /// The hand's trails, a bit each.
    pub const TRAIL: u32 = 0x20;
    /// The words before the effects': the flags, `sBodyColor`, `sStaticColor`.
    pub const HEADER: usize = 3;
}

/// The segments: 8 the limbs' (the setup, or the static's combiner), the colours' own, the
/// billboard's.
const SEG_08: u8 = 0x08;
const SEG_PRIM: u8 = 0x0A;
const SEG_ENV: u8 = 0x0B;
const SEG_BILLBOARD: u8 = 0x01;

const BAKE_MASK: &str = "Boss_Sst/intro_vanish";

/// A part's mesh: the head, the left hand, the right hand.
fn part_name(part: i16) -> &'static str {
    match part {
        BONGO_HEAD => "head",
        BONGO_LEFT_HAND => "left_hand",
        _ => "right_hand",
    }
}

/// A part, or as it dies (`sBodyStaticDL`).
pub fn body_bake(part: i16, body_static: bool) -> String {
    format!("Boss_Sst/{}{}", part_name(part), if body_static { "_static" } else { "" })
}

/// A hand's trail (`sHandTrailDL`).
pub fn trail_bake(part: i16) -> String {
    format!("Boss_Sst/{}_trail", part_name(part))
}

/// `sBodyStaticDL`, `sHandTrailDL` (the overlay's): the lists on segment 8, their commands
/// as they're in the ROM.
const BODY_STATIC_DL: [(u32, u32); 3] = [(0xE700_0000, 0), (0xFC71_FE04, 0x5FFE_FDF8), (0xDF00_0000, 0)];
const HAND_TRAIL_DL: [(u32, u32); 4] = [(0xE700_0000, 0), (0xFCFF_FE04, 0xFFFD_F7F8), (0xE200_001C, 0x0C18_49F8), (0xDF00_0000, 0)];

/// The meshes: each part, plain and static; the hands' trails; the mask the head comes up from
/// behind in the intro; the effects'.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    let body = |part: i16| BakeBody::Skeleton { file: OBJECT.into(), symbol: if part == BONGO_HEAD { HEAD_SKEL } else { HAND_SKELS[part as usize] }.into(), limbs: Vec::new() };
    for part in [BONGO_HEAD, BONGO_LEFT_HAND, BONGO_RIGHT_HAND] {
        // ACTOR_SETUP_OPA_DL: an empty list.
        v.push(MeshBake {
            name: body_bake(part, false),
            object: OBJECT.into(),
            segments: vec![(SEG_08, BakeSegment::Commands(vec![(0xDF00_0000, 0)])), prim(SEG_PRIM, 0x80)],
            prelude: vec![SEG_PRIM],
            body: body(part),
        });
        v.push(MeshBake {
            name: body_bake(part, true),
            object: OBJECT.into(),
            segments: vec![(SEG_08, BakeSegment::Commands(BODY_STATIC_DL.to_vec())), prim(SEG_PRIM, 0x80), env(SEG_ENV)],
            prelude: vec![SEG_PRIM, SEG_ENV],
            body: body(part),
        });
        if part != BONGO_HEAD {
            v.push(MeshBake {
                name: trail_bake(part),
                object: OBJECT.into(),
                segments: vec![(SEG_08, BakeSegment::Commands(HAND_TRAIL_DL.to_vec())), prim(SEG_PRIM, 0)],
                prelude: vec![SEG_PRIM],
                body: body(part),
            });
        }
    }
    v.push(MeshBake {
        name: BAKE_MASK.into(),
        object: OBJECT.into(),
        // Segment 1 (play->billboardMtx): the identity, the draw's matrix facing the camera.
        segments: vec![(SEG_BILLBOARD, BakeSegment::Bytes(crate::en_item00::identity_mtx())), (SEG_PRIM, BakeSegment::Commands(vec![(0xFA00_0000, 0x0000_12FF), (0xDF00_0000, 0)]))],
        prelude: vec![SEG_PRIM],
        body: BakeBody::DLists(vec![(OVERLAY.into(), "sIntroVanishDL".into())]),
    });
    v.extend(crate::boss_sst_effects::bakes());
    v
}

fn cmd(bake: String, transform: Mat4, bones: Vec<Mat4>, prim: Option<[u8; 4]>, env: Option<[u8; 4]>) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = prim;
    sv.env[SEG_ENV as usize] = env;
    DrawCmd { mesh: MeshKey::named(keys::bake(&bake)), transform, bones, params: DrawParams { segments: Some(sv), ..Default::default() } }
}

impl ActorImpl for BossSst {
    actor_base!();

    /// `BossSst_UpdateHead`, `BossSst_UpdateHand`.
    fn update(&mut self, play: &mut PlayState) {
        if PART.get(self.actor.params) == BONGO_HEAD { self.update_head(play) } else { self.update_hand(play) }
    }

    /// `BossSst_Destroy`; then, the last instance gone, the overlay's unload (`Actor_FreeOverlay`).
    fn destroy(&mut self, play: &mut PlayState) {
        if let Some(h) = play.cur_actor {
            play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, 0));
        }
        if !play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_SST)) {
            play.overlay_statics.remove(&ACTOR_BOSS_SST);
        }
    }

    /// The draws' effects on the game, and what they read of it.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        let s = st(play);
        self.drawn_body = (s.body_static, s.body_color, s.static_color);
        self.drawn_frames = play.gameplay_frames;
        if self.draw_fn != DrawFn::Body {
            return;
        }
        if PART.get(self.actor.params) == BONGO_HEAD {
            self.place_head(play);
        } else {
            // BossSst_OverrideHandDraw, BossSst_PostHandDraw.
            let joints = hand_joints(&self.skel.joint_table, self.hand_z_pos_mod as f32, self.hand_y_rot_mod);
            let limbs = limb_matrices(&self.skeleton, &joints, self.model_matrix());
            self.place_spheres(&limbs);
        }
    }

    fn has_draw(&self) -> bool {
        self.draw_fn != DrawFn::None
    }

    /// `center`.
    fn sfx_pos(&self, _i: u8) -> Vec3 {
        self.center
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        let is_head = PART.get(self.actor.params) == BONGO_HEAD;
        let (body_static, body_color, static_color) = self.drawn_body;
        let mut flags = 0;
        if self.draw_fn == DrawFn::Body {
            flags |= rs::BODY;
        }
        if body_static {
            flags |= rs::STATIC;
        }
        if is_head {
            let lens = self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0;
            if lens {
                flags |= rs::LENS;
            } else if self.vanished() {
                flags |= rs::HIDDEN;
            }
            if self.action == Action::HeadIntro && self.timer <= 113 && self.timer > 20 {
                flags |= rs::MASK;
            }
            r.joints = Some(JointTable { rot: self.drawn_joints.clone(), face: 0 });
            r.values = self.drawn_shake.to_vec();
            r.values.push((ROOM_CENTER.y - 250.0 + (113 * 8 - self.timer as i32 * 8) as f32).min(450.0));
        } else {
            r.joints = Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 });
            r.values = vec![self.hand_z_pos_mod as f32];
            r.angles = vec![self.hand_y_rot_mod];
            for (i, t) in self.drawn_trails().into_iter().enumerate() {
                if t.is_some() {
                    flags |= rs::TRAIL << i;
                }
                let t = t.unwrap_or_default();
                r.values.extend([t.pos.x, t.pos.y, t.pos.z, t.z_pos_mod]);
                r.angles.extend(t.rot);
                r.angles.push(t.y_rot_mod);
            }
        }
        r.switches = vec![flags, u32::from_be_bytes(body_color), u32::from_be_bytes(static_color)];
        r.switches.extend(self.effect_words(self.drawn_frames));
        r
    }

    /// `BossSst_DrawHead`, `BossSst_DrawHand`, `BossSst_DrawEffects`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let &[flags, body_color, static_color, ..] = &rs.switches[..] else { return };
        if flags & rs::BODY != 0 {
            let part = PART.get(self.actor.params);
            let body_static = flags & rs::STATIC != 0;
            let bodily = |transform: Mat4, bones: Vec<Mat4>| {
                let [r, g, b, _] = body_color.to_be_bytes();
                let [er, eg, eb, _] = static_color.to_be_bytes();
                cmd(body_bake(part, body_static), transform, bones, Some([r, g, b, 255]), body_static.then_some([er, eg, eb, 0]))
            };
            if part == BONGO_HEAD {
                self.draw_head(rs, flags, view, out, bodily);
            } else {
                self.draw_hand(rs, flags, out, bodily);
            }
        }
        draw_effects(&rs.switches[rs::HEADER..], rs.pos, out);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        Some(if id == COL_JNT_SPH { ColliderMut::JntSph(&mut self.collider_jnt_sph) } else { ColliderMut::Cylinder(&mut self.collider_cylinder) })
    }
}

impl BossSst {
    fn draw_head(&self, rs: &RenderState, flags: u32, view: &ViewInfo, out: &mut DrawOut, bodily: impl Fn(Mat4, Vec<Mat4>) -> DrawCmd) {
        let (Some(joints), &[ref shake @ .., mask_y]) = (&rs.joints, &rs.values[..]) else { return };
        if flags & rs::HIDDEN == 0 {
            let Ok(shake) = <&[f32; 9]>::try_from(shake) else { return };
            let transform = actor_draw_matrix(rs) * Mat4::from_mat3(glam::Mat3::from_cols_array(shake));
            let bones = self.skeleton.pose(joints);
            if flags & rs::LENS == 0 {
                out.opa.push(bodily(transform, bones));
            } else {
                out.xlu.push(cmd(body_bake(BONGO_HEAD, false), transform, bones, Some([255; 4]), None));
            }
        }
        if flags & rs::MASK != 0 {
            let vanish_mask_pos = Vec3::new(ROOM_CENTER.x + 85.0, mask_y, ROOM_CENTER.z + 190.0);
            let at = rs.pos + view.billboard.transform_vector3(vanish_mask_pos);
            out.xlu.push(cmd(BAKE_MASK.into(), Mat4::from_translation(at) * view.billboard, Vec::new(), None, None));
        }
    }

    fn draw_hand(&self, rs: &RenderState, flags: u32, out: &mut DrawOut, bodily: impl Fn(Mat4, Vec<Mat4>) -> DrawCmd) {
        let (Some(joints), &[z_pos_mod, ref places @ ..], &[y_rot_mod, ref turns @ ..]) = (&rs.joints, &rs.values[..], &rs.angles[..]) else { return };
        let pose = |z: f32, y: i16| self.skeleton.pose(&JointTable { rot: hand_joints(&joints.rot, z, y), face: 0 });
        out.opa.push(bodily(actor_draw_matrix(rs), pose(z_pos_mod, y_rot_mod)));
        for (i, (p, t)) in places.chunks_exact(4).zip(turns.chunks_exact(4)).enumerate() {
            if flags & (rs::TRAIL << i) == 0 {
                continue;
            }
            // Matrix_SetTranslateRotateYXZ, Matrix_Scale(0.02).
            let mut m = MtxF::set_translate_rotate_yxz(p[0], p[1], p[2], [t[0], t[1], t[2]]);
            m.scale(0.02, 0.02, 0.02);
            let k = 3 - i as u8;
            let color = [k * 10 + 20, 0, k * 20 + 50, k * 30 + 70];
            out.xlu.push(cmd(trail_bake(PART.get(self.actor.params)), m.to_mat4(), pose(p[3], t[3]), Some(color), None));
        }
    }
}

/// `BossSst_OverrideHandDraw`, `BossSst_OverrideHandTrailDraw`: the root (limb 1) moved along z and
/// turned.
fn hand_joints(joints: &[[i16; 3]], z_pos_mod: f32, y_rot_mod: i16) -> Vec<[i16; 3]> {
    let mut j = joints.to_vec();
    if let [root, turn, ..] = &mut j[..] {
        root[2] = f2s(root[2] as f32 + z_pos_mod);
        turn[1] = turn[1].wrapping_add(y_rot_mod);
    }
    j
}
