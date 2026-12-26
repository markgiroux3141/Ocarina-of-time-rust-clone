//! `En_Test` (`ovl_En_Test/z_en_test.c`): the Stalfos (GAME-13 milestone 3). Two wait in the ground
//! of the Forest Temple's room 6, and `Bg_Mori_Bigst` drops three more in on its upper floor.
//!
//! - **The types** (`StalfosType`, the params whole): 0 `STALFOS_TYPE_INVISIBLE` (seen, targetable
//!   and with a shadow only while the Lens of Truth is on), 1 `STALFOS_TYPE_1` (never under its
//!   home's height: it stands on a floor that isn't there), 2 `STALFOS_TYPE_2` (without the
//!   mini-boss music), 3 `STALFOS_TYPE_CEILING` (waits unseen 150 above its home until Link is
//!   within 200, drops in, never jumps back and keeps off its floor's edges), 4 `STALFOS_TYPE_4`
//!   (put together again once), 5 `STALFOS_TYPE_5` (put together again as long as another Stalfos
//!   stands). Any other (the placed 0xFFFF) is a plain one: none of the above.
//! - **Its start**: all but the ceiling's wait flat in the ground 15 frames, then for Link within 150
//!   up or down (`EnTest_WaitGround`), start the mini-boss music
//!   (`func_800F5ACC(NA_BGM_MINI_BOSS)`), rise 0.002 of scale a frame (`EnTest_Rise`) and jump back.
//! - **The fighting**: walking at Link behind its shield (`EnTest_WalkAndBlock`), round him
//!   (`func_80860F84`, `func_808628C8`), turning to him (`func_80860C24`), blocking
//!   (`EnTest_StopAndBlock`), a slash down and one up (`EnTest_SlashDown`, `EnTest_SlashUp`: 16), a
//!   jump slash from 170 to 220 (`EnTest_Jumpslash`: 32), a jump back or over Link. What it picks is
//!   `EnTest_ChooseAction`'s: Link's facing, his lock-on, his sword, chance. An arrow or the
//!   hookshot flying at it within 300 makes it block, jump or side-step
//!   (`EnTest_ReactToProjectile`). A slash that bounces off the shield plays back
//!   (`EnTest_Recoil`).
//! - **The upper body** (`upperSkelanime`, `unk_7DE`): the shield raised over the walking legs: 1
//!   starts it, 2 copies its limbs (`sUpperBodyLimbCopyMap`) over the legs' animation, 3 and 4
//!   blend it out in 4 frames, 5 is the whole body's block. Not 0, the shield's cylinder (metal,
//!   hard) follows the shield's limb.
//! - **Hit** (`EnTest_UpdateDamage`, in `unk_7C8` 10 and up, not flashing red): the shield bounces it
//!   off and pushes it back at 4; nuts, the boomerang, the hookshot, ice and light stun it 80 frames;
//!   a seed and fire magic do nothing; other damage flashes it red 8 frames and it flinches forwards
//!   or back. 10 health: 10 hits of the Kokiri Sword.
//! - **Death**: it falls over (`func_80862FA8`, `func_808630F0`), then breaks into its limbs
//!   (`BodyBreak`, `En_Part` of kind 1), a drop from table 13, its parent's `home.rot.z` counted
//!   down. Types 4 and 5 break up at once into kinds 12 and 13, which lie, then fly back and count its
//!   `home.rot.x` down to 0: up again with 10 health. Type 5 is a prop meanwhile, and goes for
//!   good when no other `En_Test` is left among the enemies.
//!
//! The whole overlay is ported. Its draw (`EnTest_Draw`) is `gStalfosSkel`, opaque, the head turned
//! by `headRot`, the eyes' red pulsing (`gStalfosSkullDL`'s env colour, the same for every type).
//! `draw_update` is `EnTest_PostLimbDraw`: the sword's quad and trail (`EFFECT_BLURE1`), the
//! shield's cylinder, the feet, the limbs a body break takes, the frozen body parts and their ice.
//! `func_8002EBCC`'s highlight (segment 7) is called by none of the object's lists. The Lens of
//! Truth isn't ported (`lens_active` stays false), so type 0 is never seen.
//!
//! Placed by the original in the Forest Temple (`Bmori1`) room 6 (two, 0xFFFF, at (273, 467, -3378)
//! and (-38, 467, -3382)), the Spirit Temple (`jyasinzou`) room 3 (0x0003), the Shadow Temple
//! (`HAKAdan`) rooms 9 (0x0003) and 21 (two, 0x0003), Ganon's Tower (`ganon`) room 2 (two, 0xFFFF)
//! and the Gerudo Training Ground (`men`) room 1 (two, 0x0002). `Bg_Mori_Bigst` spawns a type 1 and
//! two of type 5; `En_Zl3` (not ported) type 5s in the tower's collapse.
//!
//! Params: `type`, whole (`StalfosType`): 0 invisible, 1 floating, 2 without the music, 3 from the
//! ceiling, 4 up again once, 5 up again while another stands; -1 (as placed) a plain one. Its death
//! writes 1 over it, type 4's first revival -1.
//! Flags: none. Its death counts its parent's `home.rot.z` down (`Bg_Mori_Bigst`'s count).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, ActorProfile, actor_find_nearby, actor_is_locked_on, actor_other_is_locked_on, actor_spawn_floor_dust_ring, actor_test_floor_in_direction,
    audio_play_actor_sfx2, cur_sfx_pos, enemy_start_finishing_blow,
};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::NA_SE_EN_GOMA_JR_FREEZE;
use oot_game::collision_check::*;
use oot_game::effect::EffectInit;
use oot_game::effect::blure::{EffectBlureInit, EffectBlureInit1};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIM_FLAG_UPDATE_Y, ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, copy_frame_table_true, draw_opa_pose, interp_frame_table};
use oot_game::surface::SurfaceType;

use crate::en_part::{BODYBREAK_OBJECT_SLOT_DEFAULT, BodyBreak};
use crate::en_zf::{NA_BGM_MINI_BOSS, NA_SE_EN_RIZA_DOWN};
use crate::player::{self, Player};

/// `ACTOR_EN_TEST` (`actor_table.h`: 0x0002).
pub const ACTOR_EN_TEST: i16 = 0x0002;
/// `OBJECT_SK2`.
pub const OBJECT: &str = "object_sk2";
const SKEL: &str = "gStalfosSkel";

/// `En_Test_Profile`: `ACTORCAT_ENEMY`, attention-enabled, hostile, always updating.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_TEST,
    name: "En_Test",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`, whole: `StalfosType`.
pub const TYPE: Field = Field::whole(
    "type",
    Kind::Named(&[
        (-1, "plain (as placed)"),
        (0, "STALFOS_TYPE_INVISIBLE"),
        (1, "STALFOS_TYPE_1 (floats at its home's height)"),
        (2, "STALFOS_TYPE_2 (without the mini-boss music)"),
        (3, "STALFOS_TYPE_CEILING"),
        (4, "STALFOS_TYPE_4 (up again once)"),
        (5, "STALFOS_TYPE_5 (up again while another stands)"),
    ]),
    "how it waits, whether it's seen, and whether it gets up again",
);

/// En_Test's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `StalfosType` (`z_en_test.h`).
pub const STALFOS_TYPE_INVISIBLE: i16 = 0;
pub const STALFOS_TYPE_1: i16 = 1;
pub const STALFOS_TYPE_2: i16 = 2;
pub const STALFOS_TYPE_CEILING: i16 = 3;
pub const STALFOS_TYPE_4: i16 = 4;
pub const STALFOS_TYPE_5: i16 = 5;

/// `StalfosDamageReaction`.
pub const STALFOS_DMG_REACT_NORMAL: u8 = 0x0;
pub const STALFOS_DMG_REACT_STUN: u8 = 0x1;
pub const STALFOS_DMG_REACT_FIREMAGIC: u8 = 0x6;
pub const STALFOS_DMG_REACT_SLING: u8 = 0xD;
pub const STALFOS_DMG_REACT_LIGHT: u8 = 0xE;
pub const STALFOS_DMG_REACT_FREEZE: u8 = 0xF;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_STAL_WARAU` (0x3838): its laugh.
pub const NA_SE_EN_STAL_WARAU: u16 = 0x3838;
/// `NA_SE_EN_STAL_SAKEBI` (0x3839).
pub const NA_SE_EN_STAL_SAKEBI: u16 = 0x3839;
/// `NA_SE_EN_STAL_DAMAGE` (0x383A).
pub const NA_SE_EN_STAL_DAMAGE: u16 = 0x383A;
/// `NA_SE_EN_STAL_DEAD` (0x383B).
pub const NA_SE_EN_STAL_DEAD: u16 = 0x383B;
/// `NA_SE_EN_STAL_WALK` (0x383D).
pub const NA_SE_EN_STAL_WALK: u16 = 0x383D;
/// `NA_SE_EN_STAL_JUMP` (0x386C).
pub const NA_SE_EN_STAL_JUMP: u16 = 0x386C;
/// `NA_SE_EN_DODO_M_GND` (0x387B).
pub const NA_SE_EN_DODO_M_GND: u16 = 0x387B;

/// `NAVI_ENEMY_STALFOS` (`actor.h`: 0x1B).
pub const NAVI_ENEMY_STALFOS: u8 = 0x1B;

/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_13, false)` (`z_en_item00.h`: the table
/// × 16).
const DROP_TABLE_13: i16 = 13 * 16;

/// `PLAYER_MWA_JUMPSLASH_START` (`player.h`: 17).
const PLAYER_MWA_JUMPSLASH_START: usize = 17;
/// `PLAYER_IA_NONE` (`player.h`: 0).
const PLAYER_IA_NONE: i32 = 0;

/// `FLOOR_PROPERTY_5`, `FLOOR_PROPERTY_12`, `FLOOR_TYPE_9` (`bgcheck.h`): the floors Link falls out
/// of the world through.
const FLOOR_PROPERTY_5: u32 = 5;
const FLOOR_PROPERTY_12: u32 = 12;
const FLOOR_TYPE_9: u32 = 9;

/// `LENS_MODE_SHOW_ACTORS` (`room.h`: 0): lens actors only seen through the Lens.
const LENS_MODE_SHOW_ACTORS: u8 = 0;

/// `StalfosLimb` (`object_sk2.xml`, 1-based).
pub const STALFOS_LIMB_CORE_UPPER_ROOT: usize = 4;
pub const STALFOS_LIMB_HEAD_ROOT: usize = 6;
pub const STALFOS_LIMB_HEAD: usize = 11;
pub const STALFOS_LIMB_CHEST: usize = 15;
pub const STALFOS_LIMB_SHIELD: usize = 27;
pub const STALFOS_LIMB_UPPERARM_L: usize = 29;
pub const STALFOS_LIMB_SWORD: usize = 34;
pub const STALFOS_LIMB_UPPERARM_R: usize = 37;
pub const STALFOS_LIMB_CORE_LOWER: usize = 38;
pub const STALFOS_LIMB_FOOT_L: usize = 48;
pub const STALFOS_LIMB_ANKLE_R: usize = 55;
pub const STALFOS_LIMB_FOOT_R: usize = 57;
pub const STALFOS_LIMB_WAIST: usize = 60;
pub const STALFOS_LIMB_MAX: usize = 61;

/// `sUpperBodyLimbCopyMap`: the upper core's root to the lower core.
pub const S_UPPER_BODY_LIMB_COPY_MAP: [bool; STALFOS_LIMB_MAX] = {
    let mut m = [false; STALFOS_LIMB_MAX];
    let mut i = STALFOS_LIMB_CORE_UPPER_ROOT;
    while i <= STALFOS_LIMB_CORE_LOWER {
        m[i] = true;
        i += 1;
    }
    m
};

/// The limbs with a list (`gStalfosSkel`; the limb's 1-based index), what a body break takes.
pub const LIMB_DLISTS: [(usize, &str); 24] = [
    (10, "gStalfosJawDL"),
    (11, "gStalfosSkullDL"),
    (12, "gStalfosUpperNeckDL"),
    (13, "gStalfosLowerNeckDL"),
    (14, "gStalfosUpperCoreDL"),
    (15, "gStalfosChestDL"),
    (18, "gStalfosRightShoulderArmorDL"),
    (21, "gStalfosLeftShoulderArmorDL"),
    (26, "gStalfosLeftHandDL"),
    (27, "gStalfosShieldDL"),
    (28, "gStalfosLeftForearmDL"),
    (29, "gStalfosLeftUpperArmDL"),
    (34, "gStalfosSwordDL"),
    (35, "gStalfosRightHandDL"),
    (36, "gStalfosRightForearmDL"),
    (37, "gStalfosRightUpperArmDL"),
    (38, "gStalfosLowerCoreDL"),
    (48, "gStalfosLeftFootDL"),
    (49, "gStalfosLeftLowerLegDL"),
    (50, "gStalfosLeftThighDL"),
    (57, "gStalfosRightFootDL"),
    (58, "gStalfosRightLowerLegDL"),
    (59, "gStalfosRightThighDL"),
    (60, "gStalfosWaistDL"),
];

fn limb_dlist(limb: usize) -> Option<&'static str> {
    LIMB_DLISTS.iter().find(|&&(l, _)| l == limb).map(|&(_, s)| s)
}

/// `sBodyColliderInit`: hit by Player (0xFFCFFFFF); 25 by 65.
const BODY_COLLIDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT5, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 65, y_shift: 0, pos: [0, 0, 0] },
};

/// `sShieldColliderInit`: metal and hard (0xFFC1FFFF: it doesn't stop magic);
/// 20 by 70, 50 down.
const SHIELD_COLLIDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFC1_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 20, height: 70, y_shift: -50, pos: [0, 0, 0] },
};

/// `sSwordColliderQuadInit`: 16 (`EnTest_SetupJumpslash`: 32).
const SWORD_COLLIDER_QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL | ATELEM_UNK7,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// The colliders' ids (`collider_mut`).
const COL_BODY: u8 = 0;
const COL_SWORD: u8 = 1;
const COL_SHIELD: u8 = 2;

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, STALFOS_DMG_REACT_STUN),      // Deku nut
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Deku stick
        dmg_entry(1, STALFOS_DMG_REACT_SLING),     // Slingshot
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Explosive
        dmg_entry(0, STALFOS_DMG_REACT_STUN),      // Boomerang
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Normal arrow
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Hammer swing
        dmg_entry(0, STALFOS_DMG_REACT_STUN),      // Hookshot
        dmg_entry(1, STALFOS_DMG_REACT_NORMAL),    // Kokiri sword
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Master sword
        dmg_entry(4, STALFOS_DMG_REACT_NORMAL),    // Giant's Knife
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Fire arrow
        dmg_entry(4, STALFOS_DMG_REACT_FREEZE),    // Ice arrow
        dmg_entry(2, STALFOS_DMG_REACT_LIGHT),     // Light arrow
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Unk arrow 1
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Unk arrow 2
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Unk arrow 3
        dmg_entry(0, STALFOS_DMG_REACT_FIREMAGIC), // Fire magic
        dmg_entry(3, STALFOS_DMG_REACT_FREEZE),    // Ice magic
        dmg_entry(0, STALFOS_DMG_REACT_LIGHT),     // Light magic
        dmg_entry(0, STALFOS_DMG_REACT_NORMAL),    // Shield
        dmg_entry(0, STALFOS_DMG_REACT_NORMAL),    // Mirror Ray
        dmg_entry(1, STALFOS_DMG_REACT_NORMAL),    // Kokiri spin
        dmg_entry(4, STALFOS_DMG_REACT_NORMAL),    // Giant spin
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Master spin
        dmg_entry(2, STALFOS_DMG_REACT_NORMAL),    // Kokiri jump
        dmg_entry(8, STALFOS_DMG_REACT_NORMAL),    // Giant jump
        dmg_entry(4, STALFOS_DMG_REACT_NORMAL),    // Master jump
        dmg_entry(0, STALFOS_DMG_REACT_NORMAL),    // Unknown 1
        dmg_entry(0, STALFOS_DMG_REACT_NORMAL),    // Unblockable
        dmg_entry(4, STALFOS_DMG_REACT_NORMAL),    // Hammer jump
        dmg_entry(0, STALFOS_DMG_REACT_NORMAL),    // Unknown 2
    ],
};

/// `D_80864658`: a foot's place on its limb.
const D_80864658: Vec3 = Vec3::new(300.0, 0.0, 0.0);
/// `D_80864664`, `D_80864670`: the trail's two points on the sword's limb (the second also the
/// shield's and a frozen body part's place on its limb).
const D_80864664: Vec3 = Vec3::new(3400.0, 0.0, 0.0);
const D_80864670: Vec3 = Vec3::ZERO;
/// `D_8086467C`, `D_80864688`, `D_80864694`, `D_808646A0`: the sword quad's corners 1, 0, 3, 2.
const D_8086467C: Vec3 = Vec3::new(7000.0, 1000.0, 0.0);
const D_80864688: Vec3 = Vec3::new(3000.0, -2000.0, -1000.0);
const D_80864694: Vec3 = Vec3::new(3000.0, -2000.0, 1000.0);
const D_808646A0: Vec3 = Vec3::new(-1300.0, 1100.0, 0.0);

/// `EnTest_OverrideLimbDraw`'s `gDPSetEnvColor` before the head's list, as a dynamic colour the bake
/// runs first (of the skeleton's lists only `gStalfosSkullDL` reads it: the eyes).
const SEG_EYES: u8 = 0x0E;

/// `EnTest_Draw`'s mesh.
pub const BAKE: &str = "En_Test/skel";

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_EYES, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_EYES],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }]
}

/// `EnTest_OverrideLimbDraw`'s red: 80 to 255, pulsing with `gameplayFrames`.
pub fn eye_red(gameplay_frames: u32) -> u8 {
    let s = (sin_s(gameplay_frames.wrapping_mul(2000) as i16) * 175.0) as i32 as i16;
    (80 + (s as i32).abs()) as u8
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitGround,
    WaitAbove,
    Fall,
    Land,
    Rise,
    Idle,
    WalkAndBlock,
    /// `func_80860C24`: turning to Link, side-stepping on the spot.
    Func80860C24,
    /// `func_80860F84`: side-stepping round Link, faster and faster.
    Func80860F84,
    SlashDown,
    SlashDownEnd,
    SlashUp,
    JumpBack,
    Jumpslash,
    JumpUp,
    StopAndBlock,
    IdleFromBlock,
    /// `func_808621D4`: hit from the front.
    Func808621D4,
    /// `func_80862418`: hit from behind.
    Func80862418,
    Stunned,
    /// `func_808628C8`: side-stepping round Link, the shield up.
    Func808628C8,
    /// `func_80862E6C`: types 4 and 5 in pieces.
    Func80862E6C,
    /// `func_80863044`: falling over backwards.
    Func80863044,
    /// `func_8086318C`: falling over forwards.
    Func8086318C,
    Recoil,
    /// `func_808633E8`: breaking up for good.
    Func808633E8,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::WaitGround => "EnTest_WaitGround",
            Action::WaitAbove => "EnTest_WaitAbove",
            Action::Fall => "EnTest_Fall",
            Action::Land => "EnTest_Land",
            Action::Rise => "EnTest_Rise",
            Action::Idle => "EnTest_Idle",
            Action::WalkAndBlock => "EnTest_WalkAndBlock",
            Action::Func80860C24 => "func_80860C24",
            Action::Func80860F84 => "func_80860F84",
            Action::SlashDown => "EnTest_SlashDown",
            Action::SlashDownEnd => "EnTest_SlashDownEnd",
            Action::SlashUp => "EnTest_SlashUp",
            Action::JumpBack => "EnTest_JumpBack",
            Action::Jumpslash => "EnTest_Jumpslash",
            Action::JumpUp => "EnTest_JumpUp",
            Action::StopAndBlock => "EnTest_StopAndBlock",
            Action::IdleFromBlock => "EnTest_IdleFromBlock",
            Action::Func808621D4 => "func_808621D4",
            Action::Func80862418 => "func_80862418",
            Action::Stunned => "EnTest_Stunned",
            Action::Func808628C8 => "func_808628C8",
            Action::Func80862E6C => "func_80862E6C",
            Action::Func80863044 => "func_80863044",
            Action::Func8086318C => "func_8086318C",
            Action::Recoil => "EnTest_Recoil",
            Action::Func808633E8 => "func_808633E8",
        }
    }
}

struct Anims {
    flinch_from_hit_behind: Anim,
    fall_over_backwards: Anim,
    jump_backwards: Anim,
    block_with_shield: Anim,
    fast_advance: Anim,
    middle_guard: Anim,
    slow_advance: Anim,
    flinch_from_hit_front: Anim,
    fall_over_forwards: Anim,
    jump: Anim,
    jumpslash: Anim,
    down_slash: Anim,
    recover_from_down_slash: Anim,
    up_slash: Anim,
    land_from_leap: Anim,
    sidestep: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Test: {e:#}")).ok();
        Some(Anims {
            flinch_from_hit_behind: get("gStalfosFlinchFromHitBehindAnim")?,
            fall_over_backwards: get("gStalfosFallOverBackwardsAnim")?,
            jump_backwards: get("gStalfosJumpBackwardsAnim")?,
            block_with_shield: get("gStalfosBlockWithShieldAnim")?,
            fast_advance: get("gStalfosFastAdvanceAnim")?,
            middle_guard: get("gStalfosMiddleGuardAnim")?,
            slow_advance: get("gStalfosSlowAdvanceAnim")?,
            flinch_from_hit_front: get("gStalfosFlinchFromHitFrontAnim")?,
            fall_over_forwards: get("gStalfosFallOverForwardsAnim")?,
            jump: get("gStalfosJumpAnim")?,
            jumpslash: get("gStalfosJumpslashAnim")?,
            down_slash: get("gStalfosDownSlashAnim")?,
            recover_from_down_slash: get("gStalfosRecoverFromDownSlashAnim")?,
            up_slash: get("gStalfosUpSlashAnim")?,
            land_from_leap: get("gStalfosLandFromLeapAnim")?,
            sidestep: get("gStalfosSidestepAnim")?,
        })
    }
}

/// What it reads of Player (`GET_PLAYER(play)`).
#[derive(Default, Clone, Copy)]
struct PlayerView {
    pos: Vec3,
    rot_y: i16,
    state1: u32,
    melee_weapon_state: i32,
    melee_weapon_animation: usize,
    held_item_action: i32,
    unk_845: i8,
}

fn player_view(play: &PlayState) -> PlayerView {
    play.player
        .and_then(|h| play.actors.downcast::<Player>(h))
        .map(|p| PlayerView {
            pos: p.actor.world_pos,
            rot_y: p.actor.shape_rot.y,
            state1: p.state1,
            melee_weapon_state: p.melee_weapon_state as i32,
            melee_weapon_animation: p.melee_weapon_animation,
            held_item_action: p.held_item_ap,
            unk_845: p.unk_845,
        })
        .unwrap_or_default()
}

/// `ABS` of an s16 in an expression (an `int`: -0x8000 is 0x8000).
fn abs_i(v: i16) -> i32 {
    (v as i32).abs()
}

/// `ABS` of an s16 stored back in an s16 (-0x8000 stays -0x8000).
fn abs16(v: i16) -> i16 {
    (v as i32).abs() as i16
}

pub struct EnTest {
    pub actor: Actor,
    /// `bodyPartsPos`: `Vec3s`, 9 of its 10 set.
    pub body_parts_pos: [Vec3; 10],
    pub skel: SkelAnimeStd,
    pub upper_skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    /// `unk_7C8`: what it's doing; from 10 up it can be hit.
    pub unk_7c8: u8,
    pub action: Action,
    pub head_rot: Rot,
    pub head_rot_offset: Rot,
    /// `unk_7DC`: Player's `unk_845` at the last hit (never read).
    pub unk_7dc: u8,
    /// `unk_7DE`: the upper body's block (see the module's docs).
    pub unk_7de: u8,
    pub ice_timer: i16,
    pub last_damage_reaction: u8,
    /// `unk_7E4`: how fast it last landed from a jump over Link.
    pub unk_7e4: i32,
    pub timer: i32,
    /// `unk_7EC`: its speed to and from Link as it side-steps.
    pub unk_7ec: f32,
    pub body_break: BodyBreak,
    /// `swordState`: 1 hurting (and trailing), 0 not, -1 the trail's gap added.
    pub sword_state: i8,
    /// `effectIndex`: the sword's trail (`TOTAL_EFFECT_COUNT` with no slot).
    pub effect_index: usize,
    pub body_collider: ColliderCylinder,
    pub sword_collider: ColliderQuad,
    pub shield_collider: ColliderCylinder,
}

impl EnTest {
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }

    fn ceiling(&self) -> bool {
        self.ty() == STALFOS_TYPE_CEILING
    }

    fn anim(&self, f: impl Fn(&Anims) -> &Anim) -> Option<Anim> {
        self.anims.as_ref().map(|a| f(a).clone())
    }

    /// `Animation_Change(&skelAnime, anim, speed, start, end, mode, morph)`; `end` `None` the last
    /// frame.
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, end: Option<f32>, mode: u8, morph: f32) {
        if let Some(a) = self.anim(f) {
            let end = end.unwrap_or_else(|| a.last_frame());
            self.skel.change(a, speed, start, end, mode, morph);
        }
    }

    /// `Animation_PlayLoop`.
    fn play_loop(&mut self, f: impl Fn(&Anims) -> &Anim) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_LOOP, 0.0);
    }

    /// `Animation_MorphToLoop`.
    fn morph_to_loop(&mut self, f: impl Fn(&Anims) -> &Anim, morph: f32) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_LOOP, morph);
    }

    /// `Animation_PlayOnce`.
    fn play_once(&mut self, f: impl Fn(&Anims) -> &Anim) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_ONCE, 0.0);
    }

    /// The shield's raising on the upper body: `Animation_Change(&upperSkelanime,
    /// &gStalfosBlockWithShieldAnim, 2.0f, 0.0f, last, 2, 2.0f)`.
    fn upper_block(&mut self) {
        if let Some(a) = self.anim(|a| &a.block_with_shield) {
            let last = a.last_frame();
            self.upper_skel.change(a, 2.0, 0.0, last, ANIMMODE_ONCE, 2.0);
        }
    }

    /// `Audio_StopSfxByPosAndId(&this->actor.projectedPos, NA_SE_EN_STAL_WARAU)`.
    fn stop_laugh(play: &mut PlayState) {
        let pos = cur_sfx_pos(play);
        play.audio.stop_sfx_by_pos_and_id(pos, NA_SE_EN_STAL_WARAU);
    }

    /// `this->actor.shape.rot.y = this->actor.world.rot.y = this->actor.yawTowardsPlayer`.
    fn face_player(&mut self) {
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
    }

    /// `Actor_IsFacingPlayer`.
    fn is_facing_player(&self, max_angle: i16) -> bool {
        abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) < max_angle as i32
    }

    /// `EnTest_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: naviEnemyId, lockOnArrowOffset 500, scale 15 / 1000 (y 0), gravity -1.5.
        actor.navi_enemy_id = NAVI_ENEMY_STALFOS;
        actor.target_arrow_offset = 500.0;
        actor.scale = Vec3::new(0.015, 0.0, 0.015);
        actor.gravity = -1.5;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Test: {e:#}")).ok());
        let anims = Anims::load(play);
        // SkelAnime_Init(.., &gStalfosMiddleGuardAnim, .., STALFOS_LIMB_MAX), twice.
        let skel = SkelAnimeStd::init_flex(STALFOS_LIMB_MAX - 1, anims.as_ref().map(|a| a.middle_guard.clone()));
        let upper_skel = skel.clone();
        actor.shape_init(0.0, ShadowDraw::Feet, 90.0);
        actor.col_chk_info.cyl_radius = 40;
        actor.col_chk_info.cyl_height = 100;
        actor.focus_pos = actor.world_pos;
        actor.focus_pos.y += 45.0;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.health = 10;
        // EFFECT_BLURE1: white, p1 alpha 255 and p2 64 to 0, elemDuration 4, unkFlag 0, calcMode 2.
        let effect_index = play.effect_add(EffectInit::Blure(EffectBlureInit::One(EffectBlureInit1 {
            p1_start_color: [255, 255, 255, 255],
            p2_start_color: [255, 255, 255, 64],
            p1_end_color: [255, 255, 255, 0],
            p2_end_color: [255, 255, 255, 0],
            elem_duration: 4,
            unk_flag: 0,
            calc_mode: 2,
        })));
        let mut this = EnTest {
            actor,
            body_parts_pos: [Vec3::ZERO; 10],
            skel,
            upper_skel,
            skeleton,
            anims,
            unk_7c8: 0,
            action: Action::WaitGround,
            head_rot: Rot::default(),
            head_rot_offset: Rot::default(),
            unk_7dc: 0,
            unk_7de: 0,
            ice_timer: 0,
            last_damage_reaction: 0,
            unk_7e4: 0,
            timer: 0,
            unk_7ec: 0.0,
            body_break: BodyBreak::default(),
            sword_state: 0,
            effect_index,
            body_collider: ColliderCylinder::new(&BODY_COLLIDER_INIT),
            sword_collider: ColliderQuad::new(&SWORD_COLLIDER_QUAD_INIT),
            shield_collider: ColliderCylinder::new(&SHIELD_COLLIDER_INIT),
        };
        if !this.ceiling() {
            this.setup_wait_ground();
        } else {
            this.setup_wait_above();
        }
        if this.ty() == STALFOS_TYPE_INVISIBLE {
            this.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        }
        Box::new(this)
    }

    /// `EnTest_ChooseRandomAction`: the last resort of `EnTest_ChooseAction`.
    fn choose_random_action(&mut self, play: &mut PlayState) {
        match (play.rand.zero_one() * 10.0) as u32 {
            n @ (0 | 1 | 5 | 6 | 8) => {
                if n != 8
                    && self.actor.xz_dist_to_player < 220.0
                    && self.actor.xz_dist_to_player > 170.0
                    && self.is_facing_player(0x71C)
                    && actor_is_locked_on(play, &self.actor)
                {
                    self.setup_jumpslash(play);
                } else {
                    self.setup_walk_and_block(play);
                }
            }
            3 | 4 | 7 => self.func_808627c4(play),
            2 | 9 | 10 => self.setup_stop_and_block(play),
            _ => {}
        }
    }

    /// `EnTest_ChooseAction`: by how Link faces it (his yaw against its own): the same way (it's
    /// behind him, or he's behind it), towards it, or across.
    fn choose_action(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        // (yawDiff = ABS(yawDiff), an s16: -0x8000 stays, and counts as under 0x3E80.)
        let yaw_diff = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
        if yaw_diff >= 0x61A8 {
            match (play.rand.zero_one() * 10.0) as u32 {
                0 | 3 | 7 => self.setup_stop_and_block(play),
                1 | 5 | 6 | 8 => self.func_808627c4(play),
                2 | 4 | 9 if !self.ceiling() => {
                    self.actor.world_rot.y = self.actor.yaw_towards_player;
                    self.setup_jump_back(play);
                }
                _ => {}
            }
        } else if yaw_diff <= 0x3E80 {
            if abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) > 0x3E80 {
                if play.gameplay_frames % 2 != 0 && !self.ceiling() {
                    self.actor.world_rot.y = self.actor.yaw_towards_player;
                    self.setup_jump_back(play);
                } else if self.actor.xz_dist_to_player < 220.0 && self.actor.xz_dist_to_player > 170.0 {
                    if self.is_facing_player(0x71C) && !actor_is_locked_on(play, &self.actor) {
                        self.setup_jumpslash(play);
                    }
                } else {
                    self.setup_walk_and_block(play);
                }
            } else if self.actor.xz_dist_to_player < 110.0 {
                if play.rand.zero_one() > 0.2 {
                    self.slash_or_sidestep(play, &player);
                }
            } else {
                self.choose_random_action(play);
            }
        } else {
            self.choose_random_action(play);
        }
    }

    /// The slash, unless Link's locked on to another enemy: then round him.
    fn slash_or_sidestep(&mut self, play: &mut PlayState, player: &PlayerView) {
        if player.state1 & player::STATE1_4 == 0 || self.actor.is_targeted {
            self.setup_slash_down(play);
        } else {
            self.func_808627c4(play);
        }
    }

    /// `EnTest_SetupWaitGround`: flat, 3.5 under its home, not targetable, 15 frames.
    fn setup_wait_ground(&mut self) {
        self.play_loop(|a| &a.middle_guard);
        self.unk_7c8 = 0;
        self.timer = 15;
        self.actor.scale.y = 0.0;
        self.actor.world_pos.y = self.actor.home_pos.y - 3.5;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::WaitGround;
    }

    /// `EnTest_WaitGround`.
    fn wait_ground(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer == 0 && self.actor.y_dist_to_player.abs() < 150.0 {
            self.unk_7c8 = 3;
            self.action = Action::Rise;
            self.face_player();
            if self.ty() != STALFOS_TYPE_2 {
                play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
            }
        } else {
            if self.timer != 0 {
                self.timer -= 1;
            }
            self.actor.world_pos.y = self.actor.home_pos.y - 3.5;
        }
    }

    /// `EnTest_SetupWaitAbove`: 150 above its home at scale 0, not targetable.
    fn setup_wait_above(&mut self) {
        self.play_loop(|a| &a.middle_guard);
        self.unk_7c8 = 0;
        self.actor.world_pos.y = self.actor.home_pos.y + 150.0;
        self.actor.scale = Vec3::ZERO;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::WaitAbove;
    }

    /// `EnTest_WaitAbove`: until Link's within 200 (450 up or down). (No music for it.)
    fn wait_above(&mut self) {
        self.skel.update();
        self.actor.world_pos.y = self.actor.home_pos.y + 150.0;
        if self.actor.xz_dist_to_player < 200.0 && self.actor.y_dist_to_player.abs() < 450.0 {
            self.action = Action::Fall;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.face_player();
            self.actor.scale = Vec3::splat(0.015);
        }
    }

    /// `EnTest_SetupIdle`: 5 to 14 frames.
    fn setup_idle(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.middle_guard);
        self.unk_7c8 = 0xA;
        self.timer = ((play.rand.zero_one() * 10.0) + 5.0) as i32;
        self.actor.speed_xz = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::Idle;
    }

    /// `EnTest_SetupIdle`, its time then cut to 5 to 9 frames.
    fn setup_short_idle(&mut self, play: &mut PlayState) {
        self.setup_idle(play);
        self.timer = ((play.rand.zero_one() * 5.0) + 5.0) as i32;
    }

    /// `EnTest_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        self.skel.update();
        if self.react_to_projectile(play) {
            return;
        }
        let yaw_diff = player.rot_y.wrapping_sub(self.actor.shape_rot.y);
        if self.actor.xz_dist_to_player < 100.0 && player.melee_weapon_state != 0 && abs_i(yaw_diff) >= 0x1F40 {
            self.face_player();
            if play.rand.zero_one() > 0.7 && player.melee_weapon_animation != PLAYER_MWA_JUMPSLASH_START {
                self.setup_jump_back(play);
            } else {
                self.func_808627c4(play);
            }
            return;
        }
        if self.timer != 0 {
            self.timer -= 1;
        } else if self.is_facing_player(0x1555) {
            if self.actor.xz_dist_to_player < 220.0 && self.actor.xz_dist_to_player > 160.0 && play.rand.zero_one() < 0.3 {
                if actor_is_locked_on(play, &self.actor) {
                    self.setup_jumpslash(play);
                } else {
                    self.func_808627c4(play);
                }
            } else if play.rand.zero_one() > 0.3 {
                self.setup_walk_and_block(play);
            } else {
                self.func_808627c4(play);
            }
        } else if play.rand.zero_one() > 0.7 {
            self.func_80860bdc();
        } else {
            self.choose_action(play);
        }
    }

    /// `EnTest_Fall`: the landing's first frame held until the floor.
    fn fall(&mut self, play: &mut PlayState) {
        self.change(|a| &a.land_from_leap, 0.0, 0.0, None, ANIMMODE_ONCE, 0.0);
        self.skel.update();
        if self.actor.world_pos.y <= self.actor.floor_height {
            self.skel.play_speed = 1.0;
            self.unk_7c8 = 0xC;
            self.timer = (self.unk_7e4 as f32 * 0.15) as i32;
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
            self.action = Action::Land;
        }
    }

    /// `EnTest_Land`.
    fn land(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_idle(play);
            self.timer = ((play.rand.zero_one() * 10.0) + 5.0) as i32;
        }
    }

    /// `EnTest_SetupWalkAndBlock`.
    fn setup_walk_and_block(&mut self, play: &mut PlayState) {
        self.upper_block();
        self.play_loop(|a| &a.slow_advance);
        self.timer = (play.rand.zero_one() * 5.0) as i16 as i32;
        self.unk_7c8 = 0xD;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::WalkAndBlock;
    }

    /// The feet's sound as the animation passes frames 1 and 7 (`NA_SE_EN_STAL_WALK`), after its
    /// update from `prev_frame`.
    fn footsteps(&self, play: &mut PlayState, prev_frame: i32) {
        let speed = self.skel.play_speed.abs();
        let before_cur_frame = (self.skel.cur_frame - speed) as i32;
        if self.skel.cur_frame as i32 != prev_frame {
            let after_prev_frame = speed as i32 + prev_frame;
            if (after_prev_frame > 1 && before_cur_frame < 1) || (before_cur_frame < 7 && after_prev_frame > 7) {
                audio_play_actor_sfx2(play, NA_SE_EN_STAL_WALK);
            }
        }
    }

    /// `EnTest_WalkAndBlock`: at Link to within 80 to 110 (230 to 260 while he's locked on to
    /// another), the shield up while it goes forwards.
    fn walk_and_block(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if self.react_to_projectile(play) {
            return;
        }
        self.timer += 1;
        let check_dist = if actor_other_is_locked_on(play, &self.actor) { 150.0 } else { 0.0 };
        if self.actor.xz_dist_to_player <= 80.0 + check_dist {
            smooth_step_to_f(&mut self.actor.speed_xz, -5.0, 1.0, 0.8, 0.0);
        } else if self.actor.xz_dist_to_player > 110.0 + check_dist {
            smooth_step_to_f(&mut self.actor.speed_xz, 5.0, 1.0, 0.8, 0.0);
        }
        self.actor.speed_xz = self.actor.speed_xz.clamp(-5.0, 5.0);
        let (speed, yaw) = (self.actor.speed_xz, self.actor.world_rot.y);
        if self.ceiling() && actor_test_floor_in_direction(&mut self.actor, play, speed, yaw) == 0 {
            self.actor.speed_xz *= -1.0;
        }
        let cur_frame = self.skel.cur_frame;
        let play_speed = if self.actor.speed_xz.abs() < 3.0 {
            self.change(|a| &a.slow_advance, 0.0, cur_frame, None, ANIMMODE_LOOP, -6.0);
            self.actor.speed_xz * 10.0
        } else {
            self.change(|a| &a.fast_advance, 0.0, cur_frame, None, ANIMMODE_LOOP, -4.0);
            self.actor.speed_xz * 10.0 * 0.02
        };
        if self.actor.speed_xz >= 0.0 {
            if self.unk_7de == 0 {
                self.unk_7de += 1;
            }
            self.skel.play_speed = play_speed.min(2.5);
        } else {
            self.skel.play_speed = play_speed.max(-2.5);
        }
        let yaw_diff = player.rot_y.wrapping_sub(self.actor.shape_rot.y);
        if self.actor.xz_dist_to_player < 100.0 && player.melee_weapon_state != 0 && abs_i(yaw_diff) >= 0x1F40 {
            self.face_player();
            if play.rand.zero_one() > 0.7 && player.melee_weapon_animation != PLAYER_MWA_JUMPSLASH_START {
                self.setup_jump_back(play);
            } else {
                self.setup_stop_and_block(play);
            }
            return;
        }
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        self.footsteps(play, prev_frame);
        if self.timer % 32 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_WARAU);
            self.timer += (play.rand.zero_one() * 5.0) as i16 as i32;
        }
        if self.actor.xz_dist_to_player < 220.0 && self.actor.xz_dist_to_player > 160.0 && self.is_facing_player(0x71C) {
            if actor_is_locked_on(play, &self.actor) {
                if play.rand.zero_one() < 0.1 {
                    self.setup_jumpslash(play);
                    return;
                }
            } else if player.held_item_action != PLAYER_IA_NONE {
                if self.actor.is_targeted {
                    if play.gameplay_frames % 2 != 0 {
                        self.func_808627c4(play);
                        return;
                    }
                    self.choose_action(play);
                } else {
                    self.func_80860ec0(play);
                }
            }
        }
        // (No return above: what's below may pick again, over what was just picked.)
        if play.rand.zero_one() < 0.4 {
            self.face_player();
        }
        if !self.is_facing_player(0x11C7) {
            self.setup_idle(play);
            self.timer = ((play.rand.zero_one() * 10.0) + 10.0) as i32;
            return;
        }
        if self.actor.xz_dist_to_player < 110.0 {
            if play.rand.zero_one() > 0.2 {
                self.slash_or_sidestep(play, &player);
            } else {
                self.setup_stop_and_block(play);
            }
        } else if play.rand.zero_one() < 0.1 {
            self.actor.speed_xz = 5.0;
        }
    }

    /// `func_80860BDC`.
    fn func_80860bdc(&mut self) {
        self.play_loop(|a| &a.sidestep);
        self.unk_7c8 = 0xE;
        self.action = Action::Func80860C24;
    }

    /// `func_80860C24`: turning to Link, 600 a frame and a 21st of the way.
    fn func_80860c24(&mut self, play: &mut PlayState) {
        if self.react_to_projectile(play) {
            return;
        }
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        let base = if yaw_diff > 0 { 300.0 } else { -300.0 };
        let yaw_change = ((yaw_diff as f32 / 42.0) + base) as i32 as i16;
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(yaw_change.wrapping_mul(2));
        self.actor.world_rot.y = self.actor.shape_rot.y;
        let play_speed = yaw_change as f32 * 0.02;
        self.skel.play_speed = if yaw_diff > 0 { play_speed.min(1.0) } else { play_speed.max(-1.0) };
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        let speed = self.skel.play_speed.abs();
        let before_cur_frame = (self.skel.cur_frame - speed) as i32;
        if self.skel.cur_frame as i32 != prev_frame {
            let after_prev_frame = speed as i32 + prev_frame;
            if (after_prev_frame > 2 && before_cur_frame <= 0) || (before_cur_frame < 7 && after_prev_frame >= 9) {
                audio_play_actor_sfx2(play, NA_SE_EN_STAL_WALK);
            }
        }
        if self.is_facing_player(0x71C) {
            if play.rand.zero_one() > 0.8 {
                if play.rand.zero_one() > 0.7 {
                    self.func_80860ec0(play);
                } else {
                    self.choose_action(play);
                }
            } else {
                self.setup_walk_and_block(play);
            }
        }
    }

    /// `func_80860EC0`: 25 to 39 frames, either way.
    fn func_80860ec0(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.sidestep);
        self.unk_7c8 = 0xF;
        self.actor.speed_xz = if play.rand.zero_one() > 0.5 { -0.5 } else { 0.5 };
        self.timer = ((play.rand.zero_one() * 15.0) + 25.0) as i16 as i32;
        self.unk_7ec = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::Func80860F84;
    }

    /// The side-steps' speed: `step` more a frame, to 6 either way.
    fn speed_up(&mut self, step: f32) {
        let s = &mut self.actor.speed_xz;
        if *s >= 0.0 {
            *s = if *s < 6.0 { *s + step } else { 6.0 };
        } else {
            *s = if *s > -6.0 { *s - step } else { -6.0 };
        }
    }

    /// The side-steps' turn at a wall, and the ceiling's at its floor's edge towards `side`.
    fn bounce_off_walls(&mut self, play: &mut PlayState, side: i16) {
        let speed = self.actor.speed_xz;
        let wall = self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0;
        if wall || (self.ceiling() && actor_test_floor_in_direction(&mut self.actor, play, speed, side) == 0) {
            let new_yaw = if wall {
                let dir = if self.actor.speed_xz >= 0.0 { self.actor.shape_rot.y.wrapping_add(0x3FFF) } else { self.actor.shape_rot.y.wrapping_sub(0x3FFF) };
                self.actor.wall_yaw.wrapping_sub(dir)
            } else {
                self.actor.speed_xz *= -0.8;
                0
            };
            if abs_i(new_yaw) > 0x4000 {
                self.actor.speed_xz *= -0.8;
                if self.actor.speed_xz < 0.0 {
                    self.actor.speed_xz -= 0.5;
                } else {
                    self.actor.speed_xz += 0.5;
                }
            }
        }
    }

    /// The side-steps' distance kept 80 to 110 from Link (280 to 310 while he's locked on to
    /// another): `unk_7EC` along its facing.
    fn keep_distance(&mut self, play: &PlayState) {
        let check_dist = if actor_other_is_locked_on(play, &self.actor) { 200.0 } else { 0.0 };
        if self.actor.xz_dist_to_player <= 80.0 + check_dist {
            smooth_step_to_f(&mut self.unk_7ec, -2.5, 1.0, 0.8, 0.0);
        } else if self.actor.xz_dist_to_player > 110.0 + check_dist {
            smooth_step_to_f(&mut self.unk_7ec, 2.5, 1.0, 0.8, 0.0);
        } else {
            smooth_step_to_f(&mut self.unk_7ec, 0.0, 1.0, 6.65, 0.0);
        }
        if self.unk_7ec != 0.0 {
            self.actor.world_pos.x += sin_s(self.actor.shape_rot.y) * self.unk_7ec;
            self.actor.world_pos.z += cos_s(self.actor.shape_rot.y) * self.unk_7ec;
        }
    }

    /// `func_80860F84`.
    fn func_80860f84(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if self.react_to_projectile(play) {
            return;
        }
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3E80);
        let player_yaw180 = player.rot_y.wrapping_add(-0x8000);
        self.speed_up(0.5);
        let side = self.actor.world_rot.y;
        self.bounce_off_walls(play, side);
        self.keep_distance(play);
        self.skel.play_speed = self.actor.speed_xz * 0.5;
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        self.footsteps(play, prev_frame);
        if play.gameplay_frames & 95 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_WARAU);
        }
        let yaw_diff = abs16(player_yaw180.wrapping_sub(self.actor.shape_rot.y));
        if yaw_diff > 0x6800 || self.timer == 0 {
            self.choose_action(play);
        } else if self.timer != 0 {
            self.timer -= 1;
        }
    }

    /// `if (this->unk_7DE != 0) this->unk_7DE = 3`: the upper body's block blended out.
    fn lower_shield(&mut self) {
        if self.unk_7de != 0 {
            self.unk_7de = 3;
        }
    }

    /// `EnTest_SetupSlashDown`.
    fn setup_slash_down(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.down_slash);
        Self::stop_laugh(play);
        self.sword_collider.base.at_flags &= !AT_BOUNCED;
        self.unk_7c8 = 0x10;
        self.actor.speed_xz = 0.0;
        self.action = Action::SlashDown;
        self.sword_collider.info.at_dmg_info.damage = 16;
        self.lower_shield();
    }

    /// `EnTest_SlashDown`: turning to Link until frame 4, hurting at frames 8 to 10.
    fn slash_down(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        if (self.skel.cur_frame as i32) < 4 {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xBB8, 0);
        }
        if self.skel.cur_frame as i32 == 7 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_SAKEBI);
        }
        self.sword_state = (self.skel.cur_frame > 7.0 && self.skel.cur_frame < 11.0) as i8;
        if self.skel.update() {
            if play.gameplay_frames % 2 != 0 {
                self.setup_slash_down_end();
            } else {
                self.setup_slash_up();
            }
        }
    }

    /// `EnTest_SetupSlashDownEnd`.
    fn setup_slash_down_end(&mut self) {
        self.play_once(|a| &a.recover_from_down_slash);
        self.unk_7c8 = 0x12;
        self.actor.speed_xz = 0.0;
        self.action = Action::SlashDownEnd;
    }

    /// `EnTest_SlashDownEnd`.
    fn slash_down_end(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if !self.skel.update() {
            return;
        }
        if self.sword_collider.base.at_flags & AT_HIT != 0 {
            self.sword_collider.base.at_flags &= !AT_HIT;
            if !self.ceiling() {
                self.setup_jump_back(play);
                return;
            }
        }
        if play.rand.zero_one() > 0.7 {
            self.setup_short_idle(play);
            return;
        }
        // Actor_WorldYawTowardActor(&this->actor, &player->actor).
        self.actor.world_rot.y = vec3f_yaw(self.actor.world_pos, player.pos);
        if play.rand.zero_one() > 0.7 && !self.ceiling() {
            self.setup_jump_back(play);
            return;
        }
        if abs_i(player.rot_y.wrapping_sub(self.actor.shape_rot.y)) <= 0x2710 {
            let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
            if abs_i(yaw_diff) > 0x3E80 && !self.ceiling() {
                self.actor.world_rot.y = self.actor.yaw_towards_player;
                self.setup_jump_back(play);
            } else if player.state1 & player::STATE1_4 != 0 {
                if self.actor.is_targeted {
                    self.setup_slash_down(play);
                } else if play.gameplay_frames % 2 != 0 {
                    self.func_808627c4(play);
                } else {
                    self.setup_jump_back(play);
                }
            } else {
                self.setup_slash_down(play);
            }
        } else {
            self.func_808627c4(play);
        }
    }

    /// `EnTest_SetupSlashUp`.
    fn setup_slash_up(&mut self) {
        self.play_once(|a| &a.up_slash);
        self.sword_collider.base.at_flags &= !AT_BOUNCED;
        self.unk_7c8 = 0x11;
        self.sword_collider.info.at_dmg_info.damage = 16;
        self.actor.speed_xz = 0.0;
        self.action = Action::SlashUp;
        self.lower_shield();
    }

    /// `EnTest_SlashUp`: hurting at frames 2 to 7, then a slash down.
    fn slash_up(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        if self.skel.cur_frame as i32 == 2 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_SAKEBI);
        }
        self.sword_state = (self.skel.cur_frame > 1.0 && self.skel.cur_frame < 8.0) as i8;
        if self.skel.update() {
            self.setup_slash_down(play);
        }
    }

    /// `EnTest_SetupJumpBack`.
    fn setup_jump_back(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.jump_backwards);
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.unk_7c8 = 0x14;
        self.timer = 5;
        self.action = Action::JumpBack;
        self.lower_shield();
        self.actor.speed_xz = if self.ceiling() { -7.0 } else { -11.0 };
    }

    /// `EnTest_JumpBack`: its laugh asked for every frame from the sixth on.
    fn jump_back(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xBB8, 1);
        if self.timer == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_WARAU);
        } else {
            self.timer -= 1;
        }
        if self.skel.update() {
            if !self.react_to_projectile(play) {
                if self.actor.xz_dist_to_player <= 100.0 {
                    if self.is_facing_player(0x1555) {
                        self.setup_slash_down(play);
                    } else {
                        self.setup_short_idle(play);
                    }
                } else if self.actor.xz_dist_to_player <= 220.0 && self.is_facing_player(0xE38) {
                    self.setup_jumpslash(play);
                } else {
                    self.setup_short_idle(play);
                }
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            }
        } else if self.skel.cur_frame == self.skel.end_frame - 4.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
        }
    }

    /// `EnTest_SetupJumpslash`: 10 up, 8 on, 32 damage.
    fn setup_jumpslash(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.jump);
        Self::stop_laugh(play);
        self.timer = 0;
        self.unk_7c8 = 0x17;
        self.actor.velocity.y = 10.0;
        self.actor.speed_xz = 8.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.sword_collider.base.at_flags &= !AT_BOUNCED;
        self.action = Action::Jumpslash;
        self.sword_collider.info.at_dmg_info.damage = 32;
        self.lower_shield();
    }

    /// `EnTest_Jumpslash`.
    fn jumpslash(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.timer == 0 {
                self.play_once(|a| &a.jumpslash);
                self.timer = 1;
                self.sword_state = 1;
                audio_play_actor_sfx2(play, NA_SE_EN_STAL_SAKEBI);
                audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
            } else {
                self.actor.speed_xz = 0.0;
                self.setup_idle(play);
            }
        }
        // (After EnTest_SetupIdle the timer is its 5 to 14 and the frame 0.)
        if self.timer != 0 && self.skel.cur_frame >= 5.0 {
            self.sword_state = 0;
        }
        if self.actor.world_pos.y <= self.actor.floor_height {
            if self.actor.speed_xz != 0.0 {
                audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            }
            self.actor.world_pos.y = self.actor.floor_height;
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
        }
    }

    /// `EnTest_SetupJumpUp`: 14 up, 6 on: over Link.
    fn setup_jump_up(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.jump);
        self.timer = 0;
        self.unk_7c8 = 4;
        self.actor.velocity.y = 14.0;
        self.actor.speed_xz = 6.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::JumpUp;
    }

    /// `EnTest_JumpUp`.
    fn jump_up(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        self.skel.update();
        if self.actor.world_pos.y <= self.actor.floor_height {
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.actor.world_pos.y = self.actor.floor_height;
            self.unk_7e4 = -(self.actor.velocity.y as i32);
            if self.unk_7e4 == 0 {
                self.unk_7e4 = 1;
            }
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
            self.unk_7c8 = 0xC;
            self.timer = 4;
            self.change(|a| &a.land_from_leap, 0.0, 0.0, Some(0.0), ANIMMODE_ONCE, 0.0);
            self.action = Action::Land;
        }
    }

    /// `EnTest_SetupStopAndBlock`: 11 to 20 frames.
    fn setup_stop_and_block(&mut self, play: &mut PlayState) {
        self.change(|a| &a.block_with_shield, 2.0, 0.0, None, ANIMMODE_ONCE, 2.0);
        self.unk_7c8 = 0x15;
        self.actor.speed_xz = 0.0;
        self.timer = ((play.rand.zero_one() * 10.0) + 11.0) as i32;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.unk_7de = 5;
        self.action = Action::StopAndBlock;
    }

    /// `EnTest_StopAndBlock`: Link behind it, every other frame it jumps back.
    fn stop_and_block(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        self.skel.update();
        if abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) > 0x3E80 && !self.ceiling() && play.gameplay_frames % 2 != 0 {
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.setup_jump_back(play);
        }
        // (No return in the C: the jump's timer starts at 4.)
        if self.timer == 0 {
            self.setup_idle_from_block();
        } else {
            self.timer -= 1;
        }
    }

    /// `EnTest_SetupIdleFromBlock`.
    fn setup_idle_from_block(&mut self) {
        self.morph_to_loop(|a| &a.middle_guard, -4.0);
        self.unk_7c8 = 0x16;
        self.action = Action::IdleFromBlock;
    }

    /// `EnTest_IdleFromBlock`.
    fn idle_from_block(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 1.5, 0.0);
        self.skel.update();
        if self.skel.morph_weight == 0.0 {
            self.actor.speed_xz = 0.0;
            self.unk_7de = 0;
            if !self.react_to_projectile(play) {
                if self.actor.xz_dist_to_player < 500.0 {
                    self.choose_action(play);
                } else {
                    self.func_808627c4(play);
                }
            }
        }
    }

    /// `func_80862154`: hit from the front: red 8 frames, pushed back at 2.
    fn func_80862154(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.flinch_from_hit_front);
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_DAMAGE);
        self.unk_7c8 = 8;
        self.actor.speed_xz = -2.0;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        self.action = Action::Func808621D4;
    }

    /// Its back to a wall (within 0x38A4) and Link within 80.
    fn cornered(&self) -> bool {
        self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_i(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y)) < 0x38A4 && self.actor.xz_dist_to_player < 80.0
    }

    /// Link's sword out as it recovers: over him if cornered, else back (`may_jump_back`: not the
    /// ceiling's, where the C checks it) or a block; `unk_7C8` 8, so it can't be hit doing it.
    fn recover_from_sword(&mut self, play: &mut PlayState, player: &PlayerView, may_jump_back: bool) {
        if self.cornered() {
            self.setup_jump_up(play);
        } else if play.rand.zero_one() > 0.7 && may_jump_back && player.melee_weapon_animation != PLAYER_MWA_JUMPSLASH_START {
            self.setup_jump_back(play);
        } else {
            self.setup_stop_and_block(play);
        }
        self.unk_7c8 = 8;
    }

    /// `func_808621D4`.
    fn func_808621d4(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.1, 0.0);
        if self.skel.update() {
            self.actor.speed_xz = 0.0;
            if self.cornered() {
                self.setup_jump_up(play);
            } else if !self.react_to_projectile(play) {
                self.choose_action(play);
            } else {
                return;
            }
        }
        if player.melee_weapon_state != 0 {
            let may_jump_back = !self.ceiling();
            self.recover_from_sword(play, &player, may_jump_back);
        }
    }

    /// `func_80862398`: hit from behind.
    fn func_80862398(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.flinch_from_hit_behind);
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_DAMAGE);
        self.unk_7c8 = 9;
        self.actor.speed_xz = -2.0;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        self.action = Action::Func80862418;
    }

    /// `func_80862418`.
    fn func_80862418(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.1, 0.0);
        if self.skel.update() {
            self.actor.speed_xz = 0.0;
            if !self.react_to_projectile(play) {
                self.choose_action(play);
            } else {
                return;
            }
        }
        if player.melee_weapon_state != 0 {
            let may_jump_back = !self.ceiling();
            self.recover_from_sword(play, &player, may_jump_back);
        }
    }

    /// `EnTest_SetupStunned`: 80 frames, grey for light, blue for the rest (ice 36 frames of
    /// chunks, its pose kept).
    fn setup_stunned(&mut self, play: &mut PlayState) {
        self.unk_7c8 = 0xB;
        self.unk_7de = 0;
        self.sword_state = 0;
        self.skel.play_speed = 0.0;
        self.actor.speed_xz = -4.0;
        if self.last_damage_reaction == STALFOS_DMG_REACT_LIGHT {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_GRAY, 120, COLORFILTER_BUFFLAG_OPA, 80);
        } else {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 120, COLORFILTER_BUFFLAG_OPA, 80);
            if self.last_damage_reaction == STALFOS_DMG_REACT_FREEZE {
                self.ice_timer = 36;
            } else {
                self.change(|a| &a.flinch_from_hit_front, 0.0, 0.0, None, ANIMMODE_ONCE, 0.0);
            }
        }
        audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        self.action = Action::Stunned;
    }

    /// `EnTest_Stunned`: until its colour goes; dead then if the hit took its last health.
    fn stunned(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 1.0, 0.0);
        if self.actor.color_filter_timer == 0 {
            if self.actor.col_chk_info.health == 0 {
                self.func_80862fa8(play);
            } else if player.melee_weapon_state != 0 {
                self.recover_from_sword(play, &player, true);
            } else {
                self.actor.speed_xz = 0.0;
                if !self.react_to_projectile(play) {
                    self.choose_action(play);
                }
            }
        }
    }

    /// `func_808627C4`: side-stepping round Link 20 to 39 frames, the shield up; Link locked on to
    /// another, `func_80860EC0`'s way.
    fn func_808627c4(&mut self, play: &mut PlayState) {
        if actor_other_is_locked_on(play, &self.actor) {
            self.func_80860ec0(play);
            return;
        }
        self.morph_to_loop(|a| &a.sidestep, -2.0);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        self.actor.speed_xz = if play.gameplay_frames % 2 != 0 { -4.0 } else { 4.0 };
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.timer = ((play.rand.zero_one() * 20.0) + 20.0) as i32;
        self.unk_7c8 = 0x18;
        self.action = Action::Func808628C8;
        self.unk_7ec = 0.0;
    }

    /// `func_808628C8`.
    fn func_808628c8(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if self.unk_7de == 0 {
            self.unk_7de += 1;
        }
        self.speed_up(0.125);
        let side = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.bounce_off_walls(play, side);
        self.actor.world_rot.y = side;
        self.keep_distance(play);
        self.skel.play_speed = self.actor.speed_xz * 0.5;
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        if self.timer % 32 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_WARAU);
        }
        self.footsteps(play, prev_frame);
        if self.timer == 0 {
            if actor_other_is_locked_on(play, &self.actor) {
                self.setup_idle(play);
            } else if actor_is_locked_on(play, &self.actor) {
                if !self.react_to_projectile(play) {
                    self.choose_action(play);
                }
            } else if player.held_item_action != PLAYER_IA_NONE && play.gameplay_frames % 2 != 0 {
                self.setup_idle(play);
            } else {
                self.setup_walk_and_block(play);
            }
        } else {
            self.timer -= 1;
        }
    }

    /// `Actor_ChangeCategory(play, &play->actorCtx, &this->actor, category)`.
    fn change_category(&mut self, play: &mut PlayState, category: usize) {
        self.actor.category = category;
        if let Some(me) = play.cur_actor {
            play.actors.change_category(me, category);
        }
    }

    /// `func_80862DBC`: types 4 and 5 break up; type 5 a prop meanwhile.
    fn func_80862dbc(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_DAMAGE);
        self.unk_7c8 = 2;
        self.body_break.alloc(60);
        self.actor.home_rot.x = 0;
        if self.sword_state >= 0 {
            self.add_blure_space(play);
            self.sword_state = -1;
        }
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        if self.ty() == STALFOS_TYPE_5 {
            self.change_category(play, ACTORCAT_PROP);
        }
        self.action = Action::Func80862E6C;
    }

    /// `func_80862E6C`: its limbs taken by the draw, thrown off as `En_Part` (12 for type 4, 13 for
    /// 5), itself its own child till they're all back (`home.rot.x`, which each counts down); type
    /// 5 goes for good, its parts puffing out, once no other `En_Test` is among the enemies.
    fn func_80862e6c(&mut self, play: &mut PlayState) {
        if self.actor.child.is_none() {
            if self.actor.home_rot.x == 0 {
                self.actor.home_rot.x = self.body_break.count;
            }
            let kind = self.ty().wrapping_add(8);
            if self.body_break.spawn_parts(&mut self.actor, play, kind) {
                self.actor.child = play.cur_actor;
            }
        } else if self.actor.home_rot.x == 0 {
            self.actor.col_chk_info.health = 10;
            if self.ty() == STALFOS_TYPE_4 {
                self.actor.params = -1;
            } else {
                self.change_category(play, ACTORCAT_ENEMY);
            }
            self.actor.child = None;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.setup_jump_back(play);
        } else if self.ty() == STALFOS_TYPE_5 && actor_find_nearby(play, &self.actor, play.cur_actor, ACTOR_EN_TEST, ACTORCAT_ENEMY, 8000.0).is_none() {
            self.drop_and_go(play);
        }
    }

    /// Its end: a drop from table 13, its parent's `home.rot.z` counted down, gone.
    fn drop_and_go(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_13);
        if let Some(p) = self.actor.parent.and_then(|h| play.actors.actor_mut(h)) {
            p.home_rot.z = p.home_rot.z.wrapping_sub(1);
        }
        self.actor.kill();
    }

    /// `func_80862FA8`: dead, falling over backwards (types 4 and 5 break up at once).
    fn func_80862fa8(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.fall_over_backwards);
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_DEAD);
        self.unk_7de = 0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.color_filter_timer = 0;
        self.actor.speed_xz = 0.0;
        if self.ty() <= STALFOS_TYPE_CEILING {
            self.unk_7c8 = 5;
            self.action = Action::Func80863044;
        } else {
            self.func_80862dbc(play);
        }
    }

    /// `func_808630F0`: dead, falling over forwards.
    fn func_808630f0(&mut self, play: &mut PlayState) {
        self.play_once(|a| &a.fall_over_forwards);
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_DEAD);
        self.unk_7c8 = 6;
        self.actor.color_filter_timer = 0;
        self.unk_7de = 0;
        self.actor.speed_xz = 0.0;
        if self.ty() <= STALFOS_TYPE_CEILING {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            self.action = Action::Func8086318C;
        } else {
            self.func_80862dbc(play);
        }
    }

    /// `func_80863044`, `func_8086318C`: falling over, its bones down at frames `down`; then its 60
    /// limbs to break into.
    fn fall_over(&mut self, play: &mut PlayState, down: &[i32]) {
        if self.skel.update() {
            self.timer = ((play.rand.zero_one() * 10.0) + 10.0) as i32;
            self.unk_7c8 = 7;
            self.action = Action::Func808633E8;
            self.body_break.alloc(60);
        }
        if down.contains(&(self.skel.cur_frame as i32)) {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
        }
    }

    /// `EnTest_SetupRecoil`: the slash played back to its start.
    fn setup_recoil(&mut self) {
        self.sword_state = 0;
        self.skel.movement_flags = ANIM_FLAG_UPDATE_Y;
        self.unk_7c8 = 0x13;
        self.skel.play_speed = -1.0;
        self.skel.start_frame = self.skel.cur_frame;
        self.skel.end_frame = 0.0;
        self.action = Action::Recoil;
    }

    /// `EnTest_Recoil`.
    fn recoil(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if play.rand.zero_one() > 0.7 {
                self.setup_short_idle(play);
            } else if play.gameplay_frames % 2 != 0 && !self.ceiling() {
                self.setup_jump_back(play);
            } else {
                self.func_808627c4(play);
            }
        }
    }

    /// `EnTest_Rise`.
    fn rise(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.actor.scale.y < 0.015 {
            self.actor.scale.y += 0.002;
            self.actor.world_pos.y = self.actor.home_pos.y - 3.5;
        } else {
            self.actor.world_pos.y = self.actor.home_pos.y;
            self.setup_jump_back(play);
        }
    }

    /// `func_808633E8`: type 1 from here on; its limbs, once the draw has taken them, thrown off as
    /// `En_Part` of kind 1.
    fn func_808633e8(&mut self, play: &mut PlayState) {
        self.actor.params = STALFOS_TYPE_1;
        if self.body_break.spawn_parts(&mut self.actor, play, STALFOS_TYPE_1) {
            self.drop_and_go(play);
        }
    }

    /// `EnTest_UpdateHeadRot`: the head to Link, 0x7D0 a frame, to 0x382F.
    fn update_head_rot(&mut self) {
        let look_angle = self.actor.yaw_towards_player.wrapping_sub(self.head_rot.y.wrapping_add(self.actor.shape_rot.y));
        self.head_rot_offset.y = look_angle.clamp(-0x7D0, 0x7D0);
        self.head_rot.y = self.head_rot.y.wrapping_add(self.head_rot_offset.y).clamp(-0x382F, 0x382F);
    }

    /// `EnTest_UpdateDamage`.
    fn update_damage(&mut self, play: &mut PlayState) {
        if self.shield_collider.base.ac_flags & AC_BOUNCED != 0 {
            self.shield_collider.base.ac_flags &= !AC_BOUNCED;
            self.body_collider.base.ac_flags &= !AC_HIT;
            if self.unk_7c8 >= 0xA {
                self.actor.speed_xz = -4.0;
            }
        } else if self.body_collider.base.ac_flags & AC_HIT != 0 {
            self.body_collider.base.ac_flags &= !AC_HIT;
            let reaction = self.actor.col_chk_info.damage_reaction;
            if reaction == STALFOS_DMG_REACT_SLING || reaction == STALFOS_DMG_REACT_FIREMAGIC {
                return;
            }
            self.last_damage_reaction = reaction;
            if self.sword_state >= 1 {
                self.sword_state = 0;
            }
            self.unk_7dc = player_view(play).unk_845 as u8;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            let elem = self.body_collider.info;
            self.actor.set_drop_flag(&elem, false);
            Self::stop_laugh(play);
            if matches!(reaction, STALFOS_DMG_REACT_STUN | STALFOS_DMG_REACT_FREEZE | STALFOS_DMG_REACT_LIGHT) {
                if self.unk_7c8 != 0xB {
                    self.actor.apply_damage();
                    self.setup_stunned(play);
                }
            } else if self.is_facing_player(0x4000) {
                if self.actor.apply_damage() == 0 {
                    enemy_start_finishing_blow(play, &self.actor);
                    self.func_80862fa8(play);
                } else {
                    self.func_80862154(play);
                }
            } else if self.actor.apply_damage() == 0 {
                self.func_808630f0(play);
                enemy_start_finishing_blow(play, &self.actor);
            } else {
                self.func_80862398(play);
            }
        }
    }

    /// `func_80864158`: side-stepping at `xz_speed`, 15 to 34 frames.
    fn func_80864158(&mut self, play: &mut PlayState, xz_speed: f32) {
        self.morph_to_loop(|a| &a.sidestep, -2.0);
        self.actor.speed_xz = xz_speed;
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.timer = ((play.rand.zero_one() * 20.0) + 15.0) as i32;
        self.unk_7c8 = 0x18;
        self.action = Action::Func808628C8;
    }

    /// `EnTest_ReactToProjectile`: an arrow or the hookshot flying at it within 300. Under 200: a
    /// block (from ahead), a jump back (from a side) or up (from behind; always for the hookshot of
    /// a Link locked on to it). Farther: a side-step (from ahead or behind), or a jump (from a
    /// side), away from a wall. Whether one came.
    fn react_to_projectile(&mut self, play: &mut PlayState) -> bool {
        let Some(h) = crate::actor_get_projectile_actor(play, &self.actor, play.cur_actor, 300.0) else { return false };
        let (pos, id) = play.actors.actor(h).map(|a| (a.world_pos, a.id)).unwrap_or((self.actor.world_pos, 0));
        let yaw_to_projectile = abs_i(vec3f_yaw(self.actor.world_pos, pos).wrapping_sub(self.actor.shape_rot.y));
        let wall_yaw_diff = (self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0).then(|| self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y));
        let hookshot = actor_is_locked_on(play, &self.actor) && id == crate::ACTOR_ARMS_HOOK;
        if self.actor.world_pos.distance(pos) < 200.0 {
            if hookshot {
                self.setup_jump_up(play);
            } else if yaw_to_projectile < 0x2000 {
                self.setup_stop_and_block(play);
            } else if yaw_to_projectile < 0x6000 {
                self.setup_jump_back(play);
            } else {
                self.setup_jump_up(play);
            }
            return true;
        }
        if hookshot {
            self.setup_jump_up(play);
            return true;
        }
        let mut direction_flag = play.gameplay_frames % 2 != 0;
        if !(0x2000..=0x6000).contains(&yaw_to_projectile) {
            match wall_yaw_diff {
                Some(d) if d > 0x2000 && d < 0x6000 => direction_flag = false,
                Some(d) if d < -0x2000 && d > -0x6000 => direction_flag = true,
                _ => {}
            }
            self.func_80864158(play, if direction_flag { 4.0 } else { -4.0 });
        } else if yaw_to_projectile < 0x6000 {
            match wall_yaw_diff {
                Some(d) if abs_i(d) > 0x6000 => direction_flag = false,
                Some(d) if abs_i(d) < 0x2000 => direction_flag = true,
                _ => {}
            }
            if direction_flag {
                self.setup_jump_back(play);
            } else {
                self.setup_jump_up(play);
            }
        }
        // @bug (game): at exactly 0x6000 no action is picked, yet it says one was.
        true
    }

    /// `EffectBlure_AddSpace(Effect_GetByIndex(effectIndex))`.
    fn add_blure_space(&self, play: &mut PlayState) {
        if let Some(b) = play.effect_blure_mut(self.effect_index) {
            b.add_space();
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitGround => self.wait_ground(play),
            Action::WaitAbove => self.wait_above(),
            Action::Fall => self.fall(play),
            Action::Land => self.land(play),
            Action::Rise => self.rise(play),
            Action::Idle => self.idle(play),
            Action::WalkAndBlock => self.walk_and_block(play),
            Action::Func80860C24 => self.func_80860c24(play),
            Action::Func80860F84 => self.func_80860f84(play),
            Action::SlashDown => self.slash_down(play),
            Action::SlashDownEnd => self.slash_down_end(play),
            Action::SlashUp => self.slash_up(play),
            Action::JumpBack => self.jump_back(play),
            Action::Jumpslash => self.jumpslash(play),
            Action::JumpUp => self.jump_up(play),
            Action::StopAndBlock => self.stop_and_block(play),
            Action::IdleFromBlock => self.idle_from_block(play),
            Action::Func808621D4 => self.func_808621d4(play),
            Action::Func80862418 => self.func_80862418(play),
            Action::Stunned => self.stunned(play),
            Action::Func808628C8 => self.func_808628c8(play),
            Action::Func80862E6C => self.func_80862e6c(play),
            Action::Func80863044 => self.fall_over(play, &[15]),
            Action::Func8086318C => self.fall_over(play, &[10, 25]),
            Action::Recoil => self.recoil(play),
            Action::Func808633E8 => self.func_808633e8(play),
        }
    }

    /// `EnTest_Update`'s upper body (`unk_7DE`).
    fn update_upper_body(&mut self) {
        match self.unk_7de {
            1 => {
                self.upper_block();
                // AnimTaskQueue_AddCopyUsingMap (run after the actors' updates; nothing reads the
                // joints before).
                copy_frame_table_true(&mut self.skel.joint_table, &self.upper_skel.joint_table, &S_UPPER_BODY_LIMB_COPY_MAP);
                self.unk_7de += 1;
            }
            2 => {
                self.upper_skel.update();
                copy_frame_table_true(&mut self.skel.joint_table, &self.upper_skel.joint_table, &S_UPPER_BODY_LIMB_COPY_MAP);
            }
            3 | 4 => {
                if self.unk_7de == 3 {
                    self.unk_7de += 1;
                    self.upper_skel.morph_weight = 4.0;
                }
                let old_weight = self.upper_skel.morph_weight;
                self.upper_skel.morph_weight -= 1.0;
                if self.upper_skel.morph_weight <= 0.0 {
                    self.unk_7de = 0;
                }
                interp_frame_table(&mut self.upper_skel.joint_table, &self.skel.joint_table, 1.0 - (self.upper_skel.morph_weight / old_weight));
                copy_frame_table_true(&mut self.skel.joint_table, &self.upper_skel.joint_table, &S_UPPER_BODY_LIMB_COPY_MAP);
            }
            _ => {}
        }
    }

    /// `EnTest_OverrideLimbDraw`'s turn of the head's root by `headRot`.
    fn override_limb(limb: usize, rot: &mut [i16; 3], head_rot: [i16; 3]) {
        if limb == STALFOS_LIMB_HEAD_ROOT {
            rot[0] = rot[0].wrapping_add(head_rot[1]);
            rot[1] = rot[1].wrapping_sub(head_rot[0]);
            rot[2] = rot[2].wrapping_add(head_rot[2]);
        }
    }

    /// `EnTest_Draw`'s test: types 4 and 5 in pieces aren't drawn.
    fn whole(&self) -> bool {
        self.ty() <= STALFOS_TYPE_CEILING || self.actor.child.is_none()
    }

    /// Whether its lists are drawn: not hidden by `Actor_DrawAll` for want of the Lens of Truth
    /// (`ACTOR_FLAG_REACT_TO_LENS` in a room whose lens actors show only through it, or out of its
    /// room), nor NULLed by `EnTest_OverrideLimbDraw` (type 0 without the flag, which its update
    /// takes off while the Lens is off).
    fn lists_drawn(&self, play: &PlayState) -> bool {
        let lens = self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0;
        let hidden = lens && !play.actors.lens_active && (play.room_ctx.cur.lens_mode == LENS_MODE_SHOW_ACTORS || self.actor.room != play.room_ctx.cur.num);
        !hidden && (self.ty() != STALFOS_TYPE_INVISIBLE || lens)
    }

    /// `EnTest_PostLimbDraw`'s frozen body part of a limb (`bodyPartsPos`).
    fn body_part(limb: usize) -> Option<usize> {
        Some(match limb {
            STALFOS_LIMB_HEAD => 0,
            STALFOS_LIMB_CHEST => 1,
            STALFOS_LIMB_SWORD => 2,
            STALFOS_LIMB_SHIELD => 3,
            STALFOS_LIMB_UPPERARM_R => 4,
            STALFOS_LIMB_UPPERARM_L => 5,
            STALFOS_LIMB_WAIST => 6,
            STALFOS_LIMB_FOOT_L => 7,
            STALFOS_LIMB_FOOT_R => 8,
            _ => return None,
        })
    }

    /// `EnTest_PostLimbDraw` for `limb` at `m`, its list drawn or not.
    fn post_limb_draw(&mut self, play: &mut PlayState, limb: usize, m: Mat4, drawn: bool) {
        let dlist = if drawn { limb_dlist(limb).map(|s| (OBJECT, s)) } else { None };
        self.body_break.set_info(play.actors.freeze_flash_timer, limb as i32, 0, 60, 60, dlist, BODYBREAK_OBJECT_SLOT_DEFAULT, m);
        if limb == STALFOS_LIMB_SWORD {
            let q1 = m.transform_point3(D_8086467C);
            let q0 = m.transform_point3(D_80864688);
            let q3 = m.transform_point3(D_80864694);
            let q2 = m.transform_point3(D_808646A0);
            self.sword_collider.set_vertices(q0, q1, q2, q3);
            let sp70 = m.transform_point3(D_80864664);
            let sp64 = m.transform_point3(D_80864670);
            if self.sword_state >= 1 && (self.ty() != STALFOS_TYPE_INVISIBLE || play.actors.lens_active) {
                if let Some(b) = play.effect_blure_mut(self.effect_index) {
                    b.add_vertex(sp70, sp64);
                }
            } else if self.sword_state >= 0 {
                self.add_blure_space(play);
                self.sword_state = -1;
            }
        } else if limb == STALFOS_LIMB_SHIELD && self.unk_7de != 0 {
            let p = m.transform_point3(D_80864670);
            self.shield_collider.dim.pos = [p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16];
        } else {
            // Actor_SetFeetPos(.., STALFOS_LIMB_FOOT_L, .., STALFOS_LIMB_ANKLE_R, ..). @bug (game): the
            // right foot is taken from its ankle (the same place, but not the foot's own turn).
            match limb {
                STALFOS_LIMB_FOOT_L => self.actor.shape_feet_pos[0] = m.transform_point3(D_80864658),
                STALFOS_LIMB_ANKLE_R => self.actor.shape_feet_pos[1] = m.transform_point3(D_80864658),
                _ => {}
            }
            if matches!(limb, STALFOS_LIMB_FOOT_L | STALFOS_LIMB_ANKLE_R) && matches!(self.unk_7c8, 0x15 | 0x16) && self.actor.speed_xz != 0.0 {
                let pos = m.transform_point3(D_80864658);
                actor_spawn_floor_dust_ring(play, &self.actor, pos, 10.0, 1, 8.0, 100, 15, false);
            }
        }
        if self.ice_timer != 0
            && let Some(i) = Self::body_part(limb)
        {
            // (Vec3s: whole units.)
            self.body_parts_pos[i] = m.transform_point3(D_80864670).trunc();
        }
    }
}

impl ActorImpl for EnTest {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnTest_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.update_damage(play);
        if self.actor.col_chk_info.damage_reaction != STALFOS_DMG_REACT_FIREMAGIC {
            self.actor.move_forward();
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, flags);
            if self.ty() == STALFOS_TYPE_1 {
                if self.actor.world_pos.y <= self.actor.home_pos.y {
                    self.actor.world_pos.y = self.actor.home_pos.y;
                    self.actor.velocity.y = 0.0;
                }
                if self.actor.floor_height <= self.actor.home_pos.y {
                    self.actor.floor_height = self.actor.home_pos.y;
                }
            } else if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0
                && let Some(poly) = self.actor.floor_poly
            {
                let property = play.col.floor_property(poly);
                if property == FLOOR_PROPERTY_5 || property == FLOOR_PROPERTY_12 || play.col.floor_type(poly) == FLOOR_TYPE_9 {
                    self.actor.kill();
                    return;
                }
            }
            self.run_action(play);
            self.update_upper_body();
            if self.actor.color_filter_timer == 0 && self.actor.col_chk_info.health != 0 {
                if self.unk_7c8 != 0x10 && self.unk_7c8 != 0x17 {
                    self.update_head_rot();
                } else {
                    smooth_step_to_s(&mut self.head_rot.y, 0, 1, 0x3E8, 0);
                }
            }
        }
        self.body_collider.update(&self.actor);
        self.actor.focus_pos = self.actor.world_pos;
        self.actor.focus_pos.y += 45.0;
        if self.actor.col_chk_info.health > 0 || self.actor.color_filter_timer != 0 {
            play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.body_collider);
            if self.unk_7c8 >= 0xA && (self.actor.color_filter_timer == 0 || self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED == 0) {
                play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
            }
            if self.unk_7de != 0 {
                play.collision_check_set_ac(&self.actor, COL_SHIELD, &mut self.shield_collider);
            }
        }
        if self.sword_state >= 1 {
            if self.sword_collider.base.at_flags & AT_BOUNCED == 0 {
                play.collision_check_set_at(&self.actor, COL_SWORD, &mut self.sword_collider);
            } else {
                self.sword_collider.base.at_flags &= !AT_BOUNCED;
                self.setup_recoil();
            }
        }
        if self.ty() == STALFOS_TYPE_INVISIBLE {
            if play.actors.lens_active {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS;
                self.actor.shape_shadow_draw = ShadowDraw::Feet;
            } else {
                self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS);
                self.actor.shape_shadow_draw = ShadowDraw::None;
            }
        }
    }

    /// `EnTest_Draw`'s changes to the actor: `EnTest_PostLimbDraw`, then, frozen, the ice: its colour
    /// held on, a chunk every 4 frames (`EffectSsEnIce_SpawnFlyingVec3s`).
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.whole()
            && let Some(skeleton) = self.skeleton.clone()
        {
            let model = actor_draw_matrix(&RenderState::of(&self.actor));
            let joints = self.skel.joint_table.clone();
            let head_rot = [self.head_rot.x, self.head_rot.y, self.head_rot.z];
            let mut posts = Vec::new();
            draw_opa_pose(
                &skeleton,
                &joints,
                |limb, _, rot| {
                    Self::override_limb(limb, rot, head_rot);
                    LimbDraw::Default(Mat4::IDENTITY)
                },
                |limb, m| posts.push((limb, m)),
            );
            let drawn = self.lists_drawn(play);
            for (limb, m) in posts {
                self.post_limb_draw(play, limb, model * m, drawn);
            }
        }
        if self.ice_timer != 0 {
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            self.ice_timer -= 1;
            if self.ice_timer % 4 == 0 {
                let pos = self.body_parts_pos.get((self.ice_timer >> 2) as usize).copied().unwrap_or(Vec3::ZERO);
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                play.effect_ss_en_ice_spawn_flying_vec3f(me, pos, [150, 150, 150, 250], [235, 245, 255], 1.5);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.head_rot.x, self.head_rot.y, self.head_rot.z];
        rs
    }

    /// `EnTest_Draw`: the skeleton after `Gfx_SetupDL_25Opa`, the head turned, the eyes pulsing.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let &[x, y, z] = rs.angles.as_slice() else { return };
        if !self.whole() || !self.lists_drawn(play) {
            return;
        }
        let bones = skeleton.pose_override(&joints.rot, |limb, _, rot| {
            Self::override_limb(limb, rot, [x, y, z]);
            Mat4::IDENTITY
        });
        let mut sv = SegmentValues::default();
        sv.env[SEG_EYES as usize] = Some([eye_red(play.gameplay_frames), 0, 0, 255]);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones, params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    /// `EnTest_Destroy`: the last one standing (but type 2) puts the music back
    /// (`func_800F5B58`); the trail freed.
    fn destroy(&mut self, play: &mut PlayState) {
        // (It's out of the arena here: Actor_FindNearby's skip of itself.)
        if self.ty() != STALFOS_TYPE_2 && actor_find_nearby(play, &self.actor, None, ACTOR_EN_TEST, ACTORCAT_ENEMY, 8000.0).is_none() {
            play.audio.func_800f5b58();
        }
        play.effect_delete(self.effect_index);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            COL_SWORD => Some(ColliderMut::Quad(&mut self.sword_collider)),
            COL_SHIELD => Some(ColliderMut::Cylinder(&mut self.shield_collider)),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
