//! `Boss_Mo` (`ovl_Boss_Mo/z_boss_mo.c`): Morpha, the Water Temple's boss: a core that swims in the
//! room's water, and the tentacles it makes of it. The core is the actor the scene places; it
//! spawns the first tentacle, which spawns the second. Both are the same struct, whose `work` and
//! `fwork` they read each their own way; the core draws the water, and moves and draws the
//! particles (`boss_mo_effects`).
//!
//! - **The intro** (`csState` 1 to 5, only the first time): once Link stands on one of the four
//!   platforms (40 of its middle) the camera swims the room as Morpha would, comes up behind Link,
//!   and shows the first tentacle with the core in it and its name.
//! - **The core** (`BossMo_Core`): circles its tentacle (`MO_CORE_MOVE`), leaping out of the
//!   water or over the platforms; dives (`MO_CORE_MAKE_TENT`) and brings the tentacle up, and
//!   climbs it as it attacks (`MO_CORE_ATTACK`), there to be pulled out with the hookshot, which
//!   cuts the tentacle, or sent back down with Din's Fire. Out of it, it's stunned
//!   (`MO_CORE_STUNNED`) and a sword hurts it (20 health; a hit pushes it away). With Link 50
//!   under the water it goes after Link (`MO_CORE_UNDERWATER`) by turns.
//! - **A tentacle** (`BossMo_Tentacle`): up through the water (`MO_TENT_SPAWN`, 70 frames), swaying
//!   (`MO_TENT_READY`), swinging back (`MO_TENT_SWING`), then down at Link (`MO_TENT_ATTACK`). Having
//!   touched Link, or been struck with the Master Sword or the Biggoron's Sword, it curls round
//!   Link if near (`MO_TENT_CURL`), holds (`MO_TENT_GRAB`) and shakes (`MO_TENT_SHAKE`): a
//!   sixteenth of a heart every 8 frames for 150, or less by 40 presses of A or B; at its end it
//!   throws.
//!   Then it sinks (`MO_TENT_RETREAT`, `MO_TENT_DESPAWN`) and comes up at another of 21 places
//!   within 320 of Link. Din's Fire or the hookshot cuts it (`MO_TENT_CUT`: what's above melts away).
//!   The core hit three times, a second one joins, and only one holds Link at a time.
//! - **The death** (`BossMo_DeathCs`): the core swells and bursts, the water rises in one tentacle
//!   to the ceiling while the room drains, hangs there, gathers in a drop and falls: the blue
//!   warp, the heart container, the room's clear flag.
//!
//! Each tentacle is 41 rings of a tube, each under a matrix of its own (segment 0x0C's): the chain
//! of the ring before it, stretched and turned, then the ring's width. Its draw also places
//! `tentPos` (the rings' middles, which everything else reads), its focus (ring 36), where Link is
//! held (ring 24) and its 19 spheres (the odd rings): `draw_update` here.
//!
//! **@bug (game)**s, kept: the first ring's own list (`gMorphaTentaclePart0DL`) is never drawn (the
//! material's is, which has the same vertices), and the last ring's matrix never used (each part
//! loads the one before its own); nor is the scroll on segment 8 read by the tentacle (the lists'
//! texture comes from its normals alone); the intro's water over the lens scrolls by the first
//! tentacle's `waterTex*`, which nothing moves; the room's water isn't drawn in a frame that has the
//! core just at its level (the reveal's first); a particle's slot keeps the last one's `timer`, so a
//! new droplet's shimmer starts anywhere; a tentacle's new place is tried 40 times and with none
//! found it waits a frame more; the second tentacle's place is one beside the first's, the
//! platforms' corners included.
//!
//! Not ported: `BossMo_SfxTest` (a sound test on `BREG`s, debug); the highlights' look-at of
//! `func_8002EB44` and `func_8002ED80` (the renderer reads it from the view, as everywhere); the
//! rumbles; the tentacle's reflection breathing by a twelfth (`texCoordScale`, 320 to 380 by
//! `Math_SinS`: baked at its middle, 350).
//!
//! Placed once: the Water Temple's boss room (`SCENE_WATER_TEMPLE_BOSS`), room 1, params 0xFFFF.
//!
//! **Params**: 100 (`BOSSMO_TENTACLE`) a tentacle, spawned by the core and not to be placed;
//! anything else the core.
//! **Flags**: sets switch 0x14; reads the room's clear flag (set: beaten, the warp and the heart
//! container at once, the water gone) and sets it at the death; reads and sets
//! `EVENTCHKINF_BEGAN_MORPHA_BATTLE` (0x74: a second try has no intro).

use std::f32::consts::PI;

use eng_collision::math3d::{Cylinder16, Sphere16};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_input::pad::{BTN_A, BTN_B};
use eng_math::{approach_f, approach_s, approach_zero_f, cos_s, f2s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, actor_set_player_knockback_large, audio_play_actor_sfx_at, audio_play_actor_sfx2, enemy_start_finishing_blow, player_play_sfx,
};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::gbi::Dl;
use oot_game::pack::{BakeSegment, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::{MtxF, rad_to_binang};

use crate::bg_mori::actor_base;
use crate::boss_fd::{PLAYER_CSACTION_1, PLAYER_CSACTION_7, SubCam, binang_to_rad_alt, centered, scroll};
use crate::boss_ganondrof::{SUB_CAM_ID_DONE, player_pos};
use crate::boss_goma::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::boss_mo_effects::*;
use crate::door_warp1::WARP_DUNGEON_ADULT;
use crate::player::{Player, play_damage_player, play_grab_player};

/// `ACTOR_BOSS_MO` (`actor_table.h`).
pub const ACTOR_BOSS_MO: i16 = 0x00C4;
pub const OBJECT: &str = "object_mo";
/// `BOSSMO_TENTACLE`.
pub const BOSSMO_TENTACLE: i16 = 100;

/// `NAVI_ENEMY_MORPHA` (`actor.h`).
pub const NAVI_ENEMY_MORPHA: u8 = 0x25;
/// `EVENTCHKINF_BEGAN_MORPHA_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_MORPHA_BATTLE: u16 = 0x74;
/// The switch set by the core's init.
const SWITCH_ENTERED: i32 = 0x14;
/// Navi's line at the intro's start: something's in the water.
pub const TEXT_INTRO: u16 = 0x403F;

/// `PLAYER_CSACTION_*` (`player.h`).
const PLAYER_CSACTION_NONE: u8 = 0;
const PLAYER_CSACTION_2: u8 = 2;
const PLAYER_CSACTION_8: u8 = 8;
/// `HUD_VISIBILITY_HEARTS` (`save.h`).
const HUD_VISIBILITY_HEARTS: u16 = 11;

/// `NA_SE_EN_MOFER_*` (`enemybank_table.h`).
pub const NA_SE_EN_MOFER_CORE_LAND: u16 = 0x38DD;
pub const NA_SE_EN_MOFER_CORE_MOVE_WT: u16 = 0x38DE;
pub const NA_SE_EN_MOFER_CORE_SMJUMP: u16 = 0x38DF;
pub const NA_SE_EN_MOFER_APPEAR: u16 = 0x38F0;
pub const NA_SE_EN_MOFER_ATTACK: u16 = 0x38F1;
pub const NA_SE_EN_MOFER_WAVE: u16 = 0x38F2;
pub const NA_SE_EN_MOFER_CATCH: u16 = 0x38F3;
pub const NA_SE_EN_MOFER_CUT: u16 = 0x38F4;
pub const NA_SE_EN_MOFER_MOVE_DEMO: u16 = 0x38F5;
pub const NA_SE_EN_MOFER_BUBLE_DEMO: u16 = 0x38F6;
pub const NA_SE_EN_MOFER_CORE_JUMP: u16 = 0x38F7;
pub const NA_SE_EN_MOFER_DEAD: u16 = 0x38F8;
pub const NA_SE_EN_MOFER_LASTVOICE: u16 = 0x38F9;
pub const NA_SE_EN_MOFER_CORE_ROLL: u16 = 0x38FA;
pub const NA_SE_EN_MOFER_CORE_DAMAGE: u16 = 0x39EC;
/// `NA_SE_EV_SCOOPUP_WATER`, `NA_SE_EV_DROP_FALL` (`environmentbank_table.h`).
const NA_SE_EV_SCOOPUP_WATER: u16 = 0x2874;
const NA_SE_EV_DROP_FALL: u16 = 0x2875;

/// `BossMoTentS16Var`: `work[]`'s indices for a tentacle (0 to 2 and 4 the core's too, which the C
/// reads by these names; `MO_TENT_BASE_TEX*` 5 to 8).
pub const MO_TENT_ACTION_STATE: usize = 0;
pub const MO_TENT_MOVE_TIMER: usize = 1;
pub const MO_TENT_VAR_TIMER: usize = 2;
pub const MO_TENT_INVINC_TIMER: usize = 4;
const MO_TENT_BASE_TEX1_X: usize = 5;
const MO_TENT_BASE_TEX1_Y: usize = 6;
const MO_TENT_BASE_TEX2_X: usize = 7;
const MO_TENT_BASE_TEX2_Y: usize = 8;
/// `BossMoCoreS16Var`: the core's own.
pub const MO_CORE_DMG_FLASH_TIMER: usize = 3;
pub const MO_CORE_POS_IN_TENT: usize = 6;
pub const MO_CORE_DRAW_SHADOW: usize = 7;
pub const MO_CORE_WAIT_IN_WATER: usize = 8;
/// `BossMoTentF32Var`: `fwork[]`'s indices for a tentacle.
pub const MO_TENT_SWING_LAG_X: usize = 0;
pub const MO_TENT_SWING_SIZE_X: usize = 1;
pub const MO_TENT_SWING_RATE_X: usize = 2;
pub const MO_TENT_SWING_LAG_Z: usize = 3;
pub const MO_TENT_SWING_SIZE_Z: usize = 4;
pub const MO_TENT_SWING_RATE_Z: usize = 5;
pub const MO_TENT_MAX_STRETCH: usize = 6;
/// `BossMoCoreF32Var`.
pub const MO_CORE_INTRO_WATER_ALPHA: usize = 0;

/// `BossMoTentState`.
pub const MO_TENT_READY: i16 = 0;
pub const MO_TENT_SWING: i16 = 1;
pub const MO_TENT_ATTACK: i16 = 2;
pub const MO_TENT_CURL: i16 = 3;
pub const MO_TENT_GRAB: i16 = 4;
pub const MO_TENT_SHAKE: i16 = 5;
pub const MO_TENT_WAIT: i16 = 10;
pub const MO_TENT_SPAWN: i16 = 11;
pub const MO_TENT_CUT: i16 = 100;
pub const MO_TENT_RETREAT: i16 = 101;
pub const MO_TENT_DESPAWN: i16 = 102;
pub const MO_TENT_DEATH_START: i16 = 200;
pub const MO_TENT_DEATH_1: i16 = 201;
pub const MO_TENT_DEATH_2: i16 = 202;
pub const MO_TENT_DEATH_3: i16 = 203;
pub const MO_TENT_DEATH_5: i16 = 205;
pub const MO_TENT_DEATH_6: i16 = 206;

/// `BossMoCoreState` (-11, `MO_CORE_UNUSED`, does nothing).
pub const MO_CORE_MOVE: i16 = 0;
pub const MO_CORE_MAKE_TENT: i16 = 1;
pub const MO_CORE_UNDERWATER: i16 = 2;
pub const MO_CORE_STUNNED: i16 = 5;
pub const MO_CORE_ATTACK: i16 = 10;
pub const MO_CORE_RETREAT: i16 = 11;
pub const MO_CORE_INTRO_WAIT: i16 = 20;
pub const MO_CORE_INTRO_REVEAL: i16 = 21;

/// `BossMoCsState`.
pub const MO_BATTLE: i16 = 0;
pub const MO_INTRO_WAIT: i16 = 1;
pub const MO_INTRO_START: i16 = 2;
pub const MO_INTRO_SWIM: i16 = 3;
pub const MO_INTRO_REVEAL: i16 = 4;
pub const MO_INTRO_FINISH: i16 = 5;
pub const MO_DEATH_START: i16 = 100;
pub const MO_DEATH_DRAIN_WATER_1: i16 = 101;
pub const MO_DEATH_DRAIN_WATER_2: i16 = 102;
pub const MO_DEATH_CEILING: i16 = 103;
pub const MO_DEATH_DROPLET: i16 = 104;
pub const MO_DEATH_FINISH: i16 = 105;
pub const MO_DEATH_MO_CORE_BURST: i16 = 150;

/// The rings of a tentacle.
pub const RINGS: usize = 41;
/// `tentWidth[]`'s length: its last frames' widths, which run up the tentacle.
const WIDTHS: usize = 300;

/// `Boss_Mo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_MO,
    name: "Boss_Mo",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`: the core or a tentacle.
pub const PART: Field = Field::whole("params", Kind::Named(&[(-1, "BOSSMO_CORE"), (BOSSMO_TENTACLE as i32, "BOSSMO_TENTACLE")]), "the core (what's placed), or a tentacle, which the core spawns");

/// Boss_Mo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PART],
    flags: &[
        FlagUse::new(Flag::Clear).reads().sets().note("beaten: the warp and the heart container at once, the water gone"),
        FlagUse::new(Flag::Switch("0x14")).sets().note("the boss room entered (read by nothing ported)"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_MORPHA_BATTLE)).reads().sets().note("the fight begun: a second try has no intro"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(TEXT_INTRO).cond("60 frames into the room, before the intro").note("Navi: something in the water"),
        TextLine::new(0x0625).cond("C-Up while it's targeted").note("Navi: Morpha: pull out its nucleus"),
    ],
};

/// `sFlatWidth`: the rings' widths as the water gathers at the ceiling.
const FLAT_WIDTH: [f32; RINGS] = [
    15.0, 12.0, 9.0, 6.5, 4.8, 4.0, 3.4, 3.1, 3.0, 3.1, 3.2, 3.4, 3.6, 3.8, 4.0, 4.6, 5.1, 5.5, 6.1, 6.6, 7.3, 7.7, 8.4, 8.5, 8.7, 8.8, 8.8, 8.7, 8.6, 8.3, 8.2, 8.1, 7.2, 6.7, 5.9, 4.9, 2.7, 0.0,
    0.0, 0.0, 0.0,
];
/// `sCurlRot`, `sGrabRot`, `sAttackRot`: each ring's turn, in 0x100ths.
const CURL_ROT: [i16; RINGS] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 4, 8, 8, 8, 9, 9, 9, 9, 9, 9, 12, 15, 15, 15, 15, 15, 15, 15, 20, 20, 20, 0, 0, 0, 0, 0, 0];
const GRAB_ROT: [i16; RINGS] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -5, -5, -5, 0, 5, 10, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 0, 0, 0, 0, 0];
const ATTACK_ROT: [i16; RINGS] = [0, 5, 6, 7, 8, 8, 7, 6, 6, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// `sTentSpawnIndex`.
const TENT_SPAWN_INDEX: [u8; 21] = [0, 1, 2, 3, 4, 15, 19, 5, 14, 16, 17, 18, 6, 13, 20, 7, 12, 11, 10, 9, 8];
/// `sTentSpawnPos`: x and z.
pub const TENT_SPAWN_POS: [[f32; 2]; 21] = [
    [-360.0, -360.0],
    [-180.0, -360.0],
    [0.0, -360.0],
    [180.0, -360.0],
    [360.0, -360.0],
    [-360.0, -180.0],
    [0.0, -180.0],
    [360.0, -180.0],
    [-360.0, 0.0],
    [-180.0, 0.0],
    [0.0, 0.0],
    [180.0, 0.0],
    [360.0, 0.0],
    [-360.0, 180.0],
    [0.0, 180.0],
    [360.0, 180.0],
    [-360.0, 360.0],
    [-180.0, 360.0],
    [0.0, 360.0],
    [180.0, 360.0],
    [360.0, 360.0],
];
/// `sTentWidth`: the rings' widths, wide at the root.
const TENT_WIDTH: [f32; RINGS] = [
    3.56, 3.25, 2.96, 2.69, 2.44, 2.21, 2.0, 1.81, 1.64, 1.49, 1.36, 1.25, 1.16, 1.09, 1.04, 1.01, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.98, 0.95, 0.9, 0.8,
    0.6, 1.0, 1.0, 1.0, 1.0,
];
/// `sDropletWidth`: the falling drop's, `sqrt(9^2 - (i/2 - 9)^2)`.
#[allow(clippy::excessive_precision)]
const DROPLET_WIDTH: [f32; RINGS] = [
    0.0, 2.95804, 4.123106, 4.974937, 5.656854, 6.22495, 6.708204, 7.123903, 7.483315, 7.794229, 8.062258, 8.291562, 8.485281, 8.645808, 8.774964, 8.87412, 8.944272, 8.9861, 9.0, 8.9861, 8.944272, 8.87412,
    8.774964, 8.645808, 8.485281, 8.291562, 8.062258, 7.794229, 7.483315, 7.123903, 6.708204, 6.22495, 5.656854, 4.974937, 4.123106, 2.95804, 0.0, 0.0, 0.0, 0.0, 0.0,
];
/// `coreBulge`: how the rings round the core swell.
const CORE_BULGE: [f32; 11] = [0.1, 0.15, 0.2, 0.3, 0.4, 0.43, 0.4, 0.3, 0.2, 0.15, 0.1];
/// `cutsceneTargets`: the intro's way through the water.
const CUTSCENE_TARGETS: [Vec3; 6] = [
    Vec3::new(-360.0, -190.0, 0.0),
    Vec3::new(250.0, -190.0, 0.0),
    Vec3::new(300.0, -120.0, -278.0),
    Vec3::new(180.0, -80.0, -340.0),
    Vec3::new(180.0, 0.0, -340.0),
    Vec3::new(180.0, 60.0, -230.0),
];
/// `gMorphaTransposeTable` (`audio/game/general.c`).
const MORPHA_TRANSPOSE_TABLE: [u8; 16] = [0, 0, 0, 1, 1, 2, 4, 6, 8, 8, 8, 8, 8, 8, 8, 8];

const fn tent_sphere(limb: u8, radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK4,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_ON,
        },
        limb,
        model_sphere: Sphere16 { center: [0; 3], radius },
        scale: 100,
    }
}

/// `sJntSphElementsInit`: the odd rings' spheres, the first two without a radius.
pub const JNT_SPH_ELEMENTS_INIT: [ColliderJntSphElementInit; 19] = [
    tent_sphere(0, 0),
    tent_sphere(1, 0),
    tent_sphere(2, 30),
    tent_sphere(3, 24),
    tent_sphere(4, 22),
    tent_sphere(5, 20),
    tent_sphere(6, 18),
    tent_sphere(7, 16),
    tent_sphere(8, 14),
    tent_sphere(9, 12),
    tent_sphere(10, 10),
    tent_sphere(11, 10),
    tent_sphere(12, 10),
    tent_sphere(13, 10),
    tent_sphere(14, 10),
    tent_sphere(15, 10),
    tent_sphere(16, 10),
    tent_sphere(17, 10),
    tent_sphere(18, 10),
];

/// `sJntSphInit`'s base.
pub const JNT_SPH_BASE: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_NONE,
    at_flags: AT_ON | AT_TYPE_ENEMY,
    ac_flags: AC_ON | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_JNTSPH,
};

/// `sCylinderInit`: the core's.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_HIT3,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFDF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 40, y_shift: -20, pos: [0, 0, 0] },
};

/// The overlay's statics: `sMorphaCore`, `sMorphaTent1`, `sMorphaTent2` and `sEffects`.
#[derive(Debug, Default)]
pub struct Statics {
    pub core: Option<ActorHandle>,
    pub tent1: Option<ActorHandle>,
    pub tent2: Option<ActorHandle>,
    pub effects: Vec<BossMoEffect>,
}

/// The statics, zeroed with the overlay's first instance.
pub fn st(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BOSS_MO)
}

/// `MO_WATER_LEVEL(play)`.
pub fn water_level(play: &PlayState) -> f32 {
    play.col.water_box_surface(0).unwrap_or(0) as f32
}

fn set_water_level(play: &mut PlayState, y: i16) {
    if !play.col.set_water_box_surface(0, y) {
        log::warn!("Boss_Mo: this scene has no water box");
    }
}

/// `f` with Player.
fn with_player<R: Default>(play: &mut PlayState, f: impl FnOnce(&mut Player) -> R) -> R {
    play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)).map(f).unwrap_or_default()
}

/// `f` with one of the others (not the one updating).
fn with_mo<R: Default>(play: &mut PlayState, h: Option<ActorHandle>, f: impl FnOnce(&mut BossMo) -> R) -> R {
    h.and_then(|h| play.actors.downcast_mut::<BossMo>(h)).map(f).unwrap_or_default()
}

/// `HAS_LINK(tent)`.
fn has_link(play: &mut PlayState, tent: Option<ActorHandle>) -> bool {
    with_mo(play, tent, |t| matches!(t.work[MO_TENT_ACTION_STATE], MO_TENT_GRAB | MO_TENT_SHAKE))
}

/// Link let go: `actionVar2` past 100, no parent, no cutscene action.
fn let_go(p: &mut Player) {
    p.action_var2 = 0x65;
    p.actor.parent = None;
    p.cs_mode = PLAYER_CSACTION_NONE;
}

/// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
fn player_cs(play: &mut PlayState, mode: u8) {
    let me = play.cur_actor;
    play.player_set_cs_action_with_halted_actors(me, mode);
}

/// `Math_ApproachF` of each axis.
fn approach_vec(v: &mut Vec3, target: Vec3, fraction: f32, step: f32) {
    approach_f(&mut v.x, target.x, fraction, step);
    approach_f(&mut v.y, target.y, fraction, step);
    approach_f(&mut v.z, target.z, fraction, step);
}

/// `1.0f / tentMaxAngle` as `Math_ApproachS`' s16 scale (never under 1: `tentMaxAngle` stops at 1).
fn angle_scale(max_angle: f32) -> i16 {
    f2s(1.0 / max_angle).max(1)
}

/// `Sfx_PlaySfxAtPos(&tent->tentTipPos, id)`.
fn tip_sfx(play: &mut PlayState, tent: Option<ActorHandle>, id: u16) {
    if let Some(h) = tent {
        play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_TIP), id);
    }
}

/// `ActorImpl::sfx_pos`' indices: `tentTipPos`, and `sAudioZeroVec`.
const SFX_VEC_TIP: u8 = 0;
const SFX_VEC_ZERO: u8 = 1;

#[derive(Debug)]
pub struct BossMo {
    pub actor: Actor,
    /// The core's (`BossMo_UpdateCore`, `BossMo_DrawCore`), or a tentacle's.
    pub is_core: bool,
    /// `actor.draw` is NULL.
    pub no_draw: bool,
    pub other_tent: Option<ActorHandle>,
    pub tent2_kill_timer: u8,
    pub hit_count: u8,
    pub tent_spawn_pos: u8,
    pub work: [i16; 9],
    pub width_index: i16,
    pub pulse_phase: i16,
    pub x_swing: i16,
    pub z_swing: i16,
    pub cut_index: i16,
    pub melt_index: i16,
    pub player_to_left: bool,
    pub mash_counter: i16,
    pub no_bubbles: i16,
    pub sfx_timer: i16,
    pub timers: [i16; 5],
    pub fwork: [f32; 7],
    pub base_alpha: f32,
    pub cut_scale: f32,
    /// `waterTex1x`, `waterTex1y`, `waterTex2x`, `waterTex2y`.
    pub water_tex: [f32; 4],
    pub water_level: f32,
    pub flatten_rate: f32,
    pub water_tex_alpha: f32,
    pub water_level_mod: f32,
    pub base_bubbles_timer: i16,
    pub attack_angle_mod: i16,
    pub draw_actor: bool,
    pub player_hit_timer: u8,
    pub target_pos: Vec3,
    pub tent_ripple_size: f32,
    pub grab_pos: Vec3,
    pub grab_rot: [i16; 3],
    pub tent_width: Box<[f32; WIDTHS]>,
    /// `tentStretch[].y`, `tentScale[].x` and `tentRipple[].x` (their other axes the same, or
    /// unused); `tentRot[]`'s x and z.
    pub tent_stretch: [f32; RINGS],
    pub tent_scale: [f32; RINGS],
    pub tent_ripple: [f32; RINGS],
    pub tent_rot: [[i16; 2]; RINGS],
    pub tent_max_angle: f32,
    pub tent_speed: f32,
    pub tent_pulse: f32,
    pub tent_pos: [Vec3; RINGS],
    pub cs_state: i16,
    pub target_index: i16,
    /// `subCamId`, `subCamEye`, `subCamAt`, and their next, speeds and fractions.
    pub sub_cam: SubCam,
    pub sub_cam_fov: f32,
    pub sub_cam_up: Vec3,
    pub sub_cam_dist: f32,
    pub sub_cam_speed: f32,
    pub sub_cam_yaw: f32,
    pub sub_cam_yaw_rate: f32,
    pub sub_cam_yaw_shake: f32,
    /// On the screen (`viewProjectionMtxF`).
    pub tent_tip_pos: Vec3,
    pub tent_collider: ColliderJntSph,
    pub core_collider: ColliderCylinder,
    /// What the core's draw reads of the others (`draw_update`).
    core_drawn: (Vec<f32>, Vec<u32>),
}

impl BossMo {
    fn new(actor: Actor, is_core: bool) -> BossMo {
        BossMo {
            actor,
            is_core,
            no_draw: false,
            other_tent: None,
            tent2_kill_timer: 0,
            hit_count: 0,
            tent_spawn_pos: 0,
            work: [0; 9],
            width_index: 0,
            pulse_phase: 0,
            x_swing: 0,
            z_swing: 0,
            cut_index: 0,
            melt_index: 0,
            player_to_left: false,
            mash_counter: 0,
            no_bubbles: 0,
            sfx_timer: 0,
            timers: [0; 5],
            fwork: [0.0; 7],
            base_alpha: 0.0,
            cut_scale: 0.0,
            water_tex: [0.0; 4],
            water_level: 0.0,
            flatten_rate: 0.0,
            water_tex_alpha: 0.0,
            water_level_mod: 0.0,
            base_bubbles_timer: 0,
            attack_angle_mod: 0,
            draw_actor: false,
            player_hit_timer: 0,
            target_pos: Vec3::ZERO,
            tent_ripple_size: 0.0,
            grab_pos: Vec3::ZERO,
            grab_rot: [0; 3],
            tent_width: Box::new([0.0; WIDTHS]),
            tent_stretch: [0.0; RINGS],
            tent_scale: [0.0; RINGS],
            tent_ripple: [0.0; RINGS],
            tent_rot: [[0; 2]; RINGS],
            tent_max_angle: 0.0,
            tent_speed: 0.0,
            tent_pulse: 0.0,
            tent_pos: [Vec3::ZERO; RINGS],
            cs_state: MO_BATTLE,
            target_index: 0,
            sub_cam: SubCam::default(),
            sub_cam_fov: 0.0,
            sub_cam_up: Vec3::ZERO,
            sub_cam_dist: 0.0,
            sub_cam_speed: 0.0,
            sub_cam_yaw: 0.0,
            sub_cam_yaw_rate: 0.0,
            sub_cam_yaw_shake: 0.0,
            tent_tip_pos: Vec3::ZERO,
            tent_collider: ColliderJntSph::new(&JNT_SPH_BASE, &JNT_SPH_ELEMENTS_INIT),
            core_collider: ColliderCylinder::new(&CYLINDER_INIT),
            core_drawn: Default::default(),
        }
    }

    /// `BossMo_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: ATTENTION_RANGE_5, NAVI_ENEMY_MORPHA, gravity 0, lockOnArrowOffset 0.
        actor.target_mode = 5;
        actor.navi_enemy_id = NAVI_ENEMY_MORPHA;
        actor.gravity = 0.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.scale = Vec3::splat(0.01);
        let is_core = PART.get(actor.params) != BOSSMO_TENTACLE;
        let mut this = BossMo::new(actor, is_core);
        if is_core {
            this.init_core(play);
        } else {
            this.setup_tentacle(play);
            this.actor.col_chk_info.mass = MASS_IMMOVABLE;
            set_water_level(play, -50);
            this.water_tex_alpha = 90.0;
            this.actor.world_pos.y = water_level(play);
            this.target_pos = this.actor.world_pos;
            this.actor.prev_pos = this.actor.world_pos;
            this.tent_max_angle = 1.0;
        }
        Box::new(this)
    }

    fn init_core(&mut self, play: &mut PlayState) {
        play.flags.set_switch(SWITCH_ENTERED);
        self.water_level = water_level(play);
        set_room_draw_param(play, |_| 0xA0);
        *st(play) = Statics { effects: vec![BossMoEffect::NONE; BOSS_MO_EFFECT_COUNT], ..Default::default() };
        self.actor.world_pos.x = 200.0;
        self.actor.world_pos.y = water_level(play) + 50.0;
        self.fwork[MO_TENT_SWING_SIZE_X] = 5.0;
        self.draw_actor = true;
        self.actor.col_chk_info.health = 20;
        self.actor.col_chk_info.mass = 0;
        self.actor.params = 0;
        if play.flags.get_clear(play.room_ctx.cur.num) {
            self.actor.kill();
            self.spawn_warp(play, Vec3::new(0.0, -280.0, 0.0), Vec3::new(-200.0, -280.0, 0.0));
            set_room_draw_param(play, |_| 0xFF);
            set_water_level(play, -500);
            return;
        }
        if play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_MORPHA_BATTLE) {
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS));
            self.tent_max_angle = 5.0;
            self.timers[0] = 50;
        } else {
            self.cs_state = MO_INTRO_WAIT;
            self.work[MO_TENT_ACTION_STATE] = MO_CORE_INTRO_WAIT;
            self.actor.world_pos.x = 1000.0;
            self.timers[0] = 60;
        }
        let pos = self.actor.world_pos;
        match play.actor_spawn_as_child(&mut self.actor, ACTOR_BOSS_MO, pos, [0; 3], BOSSMO_TENTACLE) {
            Ok(h) => st(play).tent1 = Some(h),
            Err(e) => log::warn!("Boss_Mo: the tentacle not spawned: {e:?}"),
        }
        // Actor_ChangeCategory(ACTORCAT_BOSS), where it is already, puts it at the list's head, before
        // the tentacle: at its first update here (not in the list yet, and an init's children go
        // ahead of it).
    }

    /// `Actor_SpawnAsChild(ACTOR_DOOR_WARP1)` and `Actor_Spawn(ACTOR_ITEM_B_HEART)`.
    fn spawn_warp(&mut self, play: &mut PlayState, warp: Vec3, heart: Vec3) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DOOR_WARP1, warp, [0; 3], WARP_DUNGEON_ADULT) {
            log::warn!("Boss_Mo: the blue warp not spawned: {e:?}");
        }
        if let Err(e) = play.actor_spawn(ACTOR_ITEM_B_HEART, heart, [0; 3], 0) {
            log::warn!("Boss_Mo: the heart container not spawned: {e:?}");
        }
    }

    pub fn state(&self) -> i16 {
        self.work[MO_TENT_ACTION_STATE]
    }

    fn set_state(&mut self, s: i16) {
        self.work[MO_TENT_ACTION_STATE] = s;
    }

    /// `BossMo_SetupTentacle`.
    fn setup_tentacle(&mut self, play: &mut PlayState) {
        self.set_state(MO_TENT_WAIT);
        self.timers[0] = 50 + f2s(play.rand.zero_float(20.0));
    }

    /// The tentacle's stillness before it sways again: `tentSpeed` and the swing's rates and
    /// sizes 0, `tentMaxAngle` 0.001.
    fn stop_swing(&mut self) {
        self.tent_max_angle = 0.001;
        self.tent_speed = 0.0;
        for i in [MO_TENT_SWING_RATE_X, MO_TENT_SWING_RATE_Z, MO_TENT_SWING_SIZE_X, MO_TENT_SWING_SIZE_Z] {
            self.fwork[i] = 0.0;
        }
    }

    /// The angles ring `i` sways to, x and z.
    fn sway(&self, i: usize) -> [f32; 2] {
        let one = |lag: usize, size: usize, swing: i16| {
            let sin = sin_s(((f2s(self.fwork[lag]) as i32) * i as i32 + swing as i32) as i16);
            self.fwork[size] * (i as f32 * 0.025 * sin)
        };
        [one(MO_TENT_SWING_LAG_X, MO_TENT_SWING_SIZE_X, self.x_swing), one(MO_TENT_SWING_LAG_Z, MO_TENT_SWING_SIZE_Z, self.z_swing)]
    }

    /// Ring `i` turned towards x and z.
    fn turn_ring(&mut self, i: usize, target: [f32; 2]) {
        let (scale, step) = (angle_scale(self.tent_max_angle), f2s(self.tent_speed));
        approach_s(&mut self.tent_rot[i][0], f2s(target[0]), scale, step);
        approach_s(&mut self.tent_rot[i][1], f2s(target[1]), scale, step);
    }

    /// Every ring stretched towards 5 times `MO_TENT_MAX_STRETCH` and swaying (`by` times).
    fn sway_all(&mut self, fraction: f32, step: f32, by: f32) {
        for i in 0..RINGS {
            let [x, z] = self.sway(i);
            approach_f(&mut self.tent_stretch[i], self.fwork[MO_TENT_MAX_STRETCH] * 5.0, fraction, step);
            self.turn_ring(i, [x * by, z * by]);
        }
    }

    /// The swing's rates, lags and sizes towards those of the state (`maxSwing*`), and its phases.
    fn swing(&mut self, play: &mut PlayState, me: Option<ActorHandle>, cs_state: i16) {
        // maxSwingRateX, LagX, SizeX, RateZ, LagZ, SizeZ, swingRateAccel, swingSizeAccel.
        let max: [f32; 8] = match self.state() {
            MO_TENT_READY if cs_state != MO_BATTLE => [2000.0, 3000.0, 1000.0, 1500.0, 2500.0, 1000.0, 10.0, 10.0],
            MO_TENT_READY => [2000.0, 3000.0, 1000.0, 1500.0, 2500.0, 1000.0, 20.0, 30.0],
            MO_TENT_SWING => {
                if self.sfx_timer % 16 == 0 && self.timers[0] < 30 {
                    Self::wave_sfx(play, me);
                }
                [2500.0, -1000.0, 3000.0, 1500.0, 2500.0, 0.0, 30.0, 60.0]
            }
            MO_TENT_SHAKE => {
                let hard = self.timers[0] <= 40;
                if self.sfx_timer % if hard { 16 } else { 32 } == 0 {
                    Self::wave_sfx(play, me);
                    if hard {
                        play.rumble.request(0.0, 160, 5, 4);
                    } else {
                        play.rumble.request(0.0, 100, 5, 2);
                    }
                    if let Some(h) = play.player {
                        let voice = with_player(play, |p| p.age.climb.unk_92);
                        player_play_sfx(play, h, NA_SE_VO_LI_FREEZE.wrapping_add(voice));
                    }
                }
                if hard { [2000.0, -1000.0, 5000.0, 1500.0, 2500.0, 100.0, 70.0, 70.0] } else { [1300.0, -3200.0, 7000.0, 800.0, 2500.0, 5000.0, 30.0, 60.0] }
            }
            MO_TENT_RETREAT => [1300.0, 3200.0, 7000.0, 800.0, 2500.0, 5000.0, 30.0, 30.0],
            s if s >= MO_TENT_DEATH_START => [-400.0, -3200.0, 0.0, 2300.0, 3200.0, 1000.0, 30.0, 60.0],
            _ => return,
        };
        let [rate_x, lag_x, size_x, rate_z, lag_z, size_z, rate_accel, size_accel] = max;
        for (i, target, step) in [
            (MO_TENT_SWING_RATE_X, rate_x, rate_accel),
            (MO_TENT_SWING_LAG_X, lag_x, 30.0),
            (MO_TENT_SWING_SIZE_X, size_x, size_accel),
            (MO_TENT_SWING_RATE_Z, rate_z, rate_accel),
            (MO_TENT_SWING_LAG_Z, lag_z, 30.0),
            (MO_TENT_SWING_SIZE_Z, size_z, size_accel),
        ] {
            approach_f(&mut self.fwork[i], target, 1.0, step);
        }
        self.x_swing = self.x_swing.wrapping_add(f2s(self.fwork[MO_TENT_SWING_RATE_X]));
        self.z_swing = self.z_swing.wrapping_add(f2s(self.fwork[MO_TENT_SWING_RATE_Z]));
    }

    /// `Audio_PlaySfxIncreasinglyTransposed(&this->tentTipPos, NA_SE_EN_MOFER_WAVE, gMorphaTransposeTable)`.
    fn wave_sfx(play: &mut PlayState, me: Option<ActorHandle>) {
        if let Some(h) = me {
            play.audio.play_sfx_increasingly_transposed(SfxPos::ActorVec(h, SFX_VEC_TIP), NA_SE_EN_MOFER_WAVE as i16, &MORPHA_TRANSPOSE_TABLE);
        }
    }

    /// `BossMo_Tentacle`.
    fn tentacle(&mut self, play: &mut PlayState) {
        let me = play.cur_actor;
        let (core, tent1, tent2) = {
            let s = st(play);
            (s.core, s.tent1, s.tent2)
        };
        let (cs_state, core_water) = with_mo(play, core, |c| (c.cs_state, c.water_level));
        if self.state() <= MO_TENT_DEATH_3 {
            self.actor.world_pos.y = water_level(play);
        }
        self.swing(play, me, cs_state);
        match self.state() {
            MO_TENT_WAIT => {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                if tent2.is_some() && me == tent2 {
                    self.set_state(MO_TENT_SPAWN);
                    self.timers[0] = 70;
                    self.actor.shape_rot.y = self.actor.yaw_towards_player;
                }
            }
            MO_TENT_SPAWN => {
                self.draw_actor = true;
                self.base_bubbles_timer = 20;
                if self.timers[0] < 20 {
                    approach_f(&mut self.tent_ripple_size, 0.15, 0.5, 0.01);
                    approach_f(&mut self.base_alpha, 150.0, 1.0, 5.0);
                    if self.base_alpha >= 150.0 {
                        self.set_state(MO_TENT_READY);
                        self.timers[0] = 60;
                    }
                }
                let count = match self.timers[0] {
                    51.. => 1,
                    41..=50 => 3,
                    31..=40 => 5,
                    21..=30 => 8,
                    _ => 3,
                };
                root_ripples(play, self.actor.world_pos, count);
            }
            MO_TENT_READY | MO_TENT_SWING => self.ready(play, me, tent1, cs_state),
            MO_TENT_ATTACK => self.attack(play, me),
            MO_TENT_CURL | MO_TENT_GRAB => self.curl(play, me),
            MO_TENT_SHAKE => self.shake(play, me),
            MO_TENT_CUT => self.cut(play, me),
            MO_TENT_RETREAT => self.retreat(play, me, core, tent1, tent2),
            MO_TENT_DESPAWN => {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                approach_f(&mut self.base_alpha, 0.0, 1.0, 5.0);
                if self.base_alpha <= 0.5 && self.timers[0] == 0 {
                    self.melt_index = 0;
                    self.actor.world_pos.x = self.target_pos.x;
                    self.actor.world_pos.z = self.target_pos.z;
                    self.actor.prev_pos = self.actor.world_pos;
                    self.actor.teleported = true;
                    self.cut_scale = 1.0;
                    self.cut_index = self.melt_index;
                    self.set_state(MO_TENT_WAIT);
                    self.timers[0] = f2s(play.rand.zero_float(20.0)) + 10;
                    self.stop_swing();
                }
            }
            MO_TENT_DEATH_START => self.actor.shape_rot.y = 0x4000,
            MO_TENT_DEATH_3 => {
                self.base_bubbles_timer = 20;
                with_mo(play, core, |c| approach_f(&mut c.water_level, -300.0, 0.1, 0.8));
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.sway_all(0.1, 0.4, 1.0);
                self.actor.speed_xz = 0.0;
                approach_f(&mut self.fwork[MO_TENT_MAX_STRETCH], 4.3, 0.5, 0.04);
                approach_f(&mut self.tent_pulse, 1.3, 0.5, 0.05);
            }
            MO_TENT_DEATH_1 => {
                self.base_bubbles_timer = 20;
                self.actor.shape_rot.y = 0x4000;
                self.actor.shape_rot.x = -0x8000;
                self.actor.world_pos.y = core_water + 650.0;
                with_mo(play, core, |c| approach_f(&mut c.water_level, -300.0, 0.1, 1.3));
                self.sway_all(0.1, 0.4, 1.0);
                self.actor.speed_xz = 0.0;
                approach_f(&mut self.tent_pulse, 1.3, 0.5, 0.05);
            }
            MO_TENT_DEATH_2 => self.death_2(play, core),
            MO_TENT_DEATH_5 => self.death_5(play, me, core_water),
            _ => {}
        }
        let s = self.actor.scale.x;
        self.actor.scale = Vec3::splat(s);
        if matches!(self.state(), MO_TENT_ATTACK | MO_TENT_DEATH_2 | MO_TENT_CURL | MO_TENT_GRAB) && play.rand.zero_one() < 0.8 && s > 0.001 {
            self.drip(play);
        }
    }

    /// A drop off the attacking or holding tentacle, or off the water at the ceiling.
    fn drip(&mut self, play: &mut PlayState) {
        let (ring, scale, y) = if self.state() >= MO_TENT_DEATH_2 {
            (38, play.rand.zero_float(0.1) + 0.1, 0.0)
        } else {
            let ring = f2s(play.rand.zero_float(20.0)) as usize + 18;
            (ring, play.rand.zero_float(0.02) + 0.05, -10.0)
        };
        let spread = (self.actor.scale.x * 100.0) * 20.0;
        let at = self.tent_pos[ring];
        let x = at.x + play.rand.centered_float(spread);
        let z = at.z + play.rand.centered_float(spread);
        spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, Vec3::new(x, at.y + y, z), Vec3::ZERO, scale);
    }

    /// `MO_TENT_READY`, `MO_TENT_SWING`.
    fn ready(&mut self, play: &mut PlayState, me: Option<ActorHandle>, tent1: Option<ActorHandle>, cs_state: i16) {
        if cs_state == MO_BATTLE {
            tip_sfx(play, me, NA_SE_EN_MOFER_APPEAR - SFX_FLAG);
        }
        approach_f(&mut self.water_level_mod, -5.0, 0.1, 0.4);
        // sp1B4: ring 28's x before.
        let was = self.tent_rot[28][0];
        self.sway_all(0.1, 0.4, 1.0);
        self.target_pos = self.actor.world_pos;
        approach_f(&mut self.actor.speed_xz, 0.75, 1.0, 0.04);
        if self.state() == MO_TENT_SWING {
            let yaw = self.actor.yaw_towards_player.wrapping_add(self.attack_angle_mod);
            approach_s(&mut self.actor.shape_rot.y, yaw, 0xA, 0x1F4);
        }
        approach_f(&mut self.fwork[MO_TENT_MAX_STRETCH], 1.0, 0.5, 0.04);
        if cs_state != MO_BATTLE {
            approach_f(&mut self.tent_max_angle, 1.0, 1.0, 0.001);
            approach_f(&mut self.tent_speed, 240.0, 1.0, 3.0);
        } else {
            approach_f(&mut self.tent_max_angle, 1.0, 1.0, 0.002);
            approach_f(&mut self.tent_speed, 400.0, 1.0, 6.0);
        }
        if self.state() == MO_TENT_READY {
            if self.timers[0] == 0 && !has_link(play, self.other_tent) {
                self.set_state(MO_TENT_SWING);
                self.timers[0] = 50;
                play.audio.reset_increasing_transpose();
                self.attack_angle_mod = f2s(play.rand.centered_float(0x1000 as f32));
            }
        } else if self.timers[0] == 0 && self.tent_rot[28][0] >= 0 && was < 0 {
            self.set_state(MO_TENT_ATTACK);
            self.timers[0] = if me == tent1 { 175 } else { 55 };
        }
    }

    /// `MO_TENT_ATTACK`.
    fn attack(&mut self, play: &mut PlayState, me: Option<ActorHandle>) {
        self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
        tip_sfx(play, me, NA_SE_EN_MOFER_ATTACK - SFX_FLAG);
        approach_f(&mut self.water_level_mod, -5.0, 0.1, 0.4);
        for i in 0..RINGS {
            let long = (((40 - i) as f32 * 25.0) / 100.0) + 5.0;
            approach_f(&mut self.tent_stretch[i], self.fwork[MO_TENT_MAX_STRETCH] * long, 0.5, 0.7);
            self.turn_ring(i, [ATTACK_ROT[i] as f32 * 256.0, 0.0]);
        }
        self.target_pos = self.actor.world_pos;
        approach_f(&mut self.tent_max_angle, 0.5, 1.0, 0.01);
        approach_f(&mut self.tent_speed, 160.0, 1.0, 50.0);
        if self.timers[0] != 0 && self.player_hit_timer == 0 {
            return;
        }
        let player = player_pos(play);
        let d = self.tent_pos[22] - player;
        let other_has_link = has_link(play, self.other_tent);
        if d.y.abs() < 50.0 && !other_has_link && d.length() < 120.0 {
            self.tent_max_angle = 0.001;
            self.set_state(MO_TENT_CURL);
            self.timers[0] = 40;
            self.tent_speed = 0.0;
            self.player_to_left = self.actor.shape_rot.y.wrapping_sub(self.actor.yaw_towards_player) < 0;
        } else {
            self.set_state(MO_TENT_READY);
            self.stop_swing();
            self.timers[0] = 30;
            let pos = self.actor.world_pos;
            if (player.x - pos.x).abs() > 300.0 || player.y < water_level(play) || other_has_link || (player.z - pos.z).abs() > 300.0 {
                self.set_state(MO_TENT_RETREAT);
                self.timers[0] = 75;
            }
        }
    }

    /// `MO_TENT_CURL`, `MO_TENT_GRAB`.
    fn curl(&mut self, play: &mut PlayState, me: Option<ActorHandle>) {
        approach_f(&mut self.water_level_mod, -5.0, 0.1, 0.4);
        if self.timers[0] == 125 {
            self.tent_max_angle = 0.001;
            self.tent_speed = 0.0;
        }
        let turns = if self.timers[0] > 25 { &CURL_ROT } else { &GRAB_ROT };
        let side = if self.player_to_left { -0x100 } else { 0x100 };
        let (scale, step) = (angle_scale(self.tent_max_angle), f2s(self.tent_speed));
        for (rot, turn) in self.tent_rot.iter_mut().zip(turns) {
            approach_s(&mut rot[1], turn * side, scale, step);
        }
        approach_f(&mut self.tent_max_angle, 0.1, 1.0, 0.01);
        approach_f(&mut self.tent_speed, 960.0, 1.0, 30.0);
        if self.timers[0] >= 30 {
            let yaw = self.actor.yaw_towards_player;
            approach_s(&mut self.actor.shape_rot.y, yaw, 5, 0xC8);
        }
        if self.state() == MO_TENT_CURL {
            let held = with_player(play, |p| p.actor.parent.is_some());
            if self.timers[0] >= 5 && self.player_hit_timer != 0 && !held {
                if play_grab_player(play) {
                    with_player(play, |p| p.actor.parent = me);
                    self.set_state(MO_TENT_GRAB);
                    tip_sfx(play, me, NA_SE_EN_MOFER_CATCH);
                    if let Some(h) = play.player {
                        audio_play_actor_sfx_at(play, h, NA_SE_VO_LI_DAMAGE_S);
                    }
                } else {
                    self.set_state(MO_TENT_READY);
                    self.stop_swing();
                    self.timers[0] = 30;
                }
            }
            if self.timers[0] == 4 {
                self.set_state(MO_TENT_READY);
                self.stop_swing();
                self.timers[0] = 30;
            }
        }
        if self.state() == MO_TENT_GRAB {
            let (pos, rot) = (self.grab_pos, self.grab_rot);
            with_player(play, |p| {
                p.action_var2 = 0xA;
                p.actor.speed_xz = 0.0;
                p.actor.velocity.y = 0.0;
                approach_vec(&mut p.actor.world_pos, pos, 0.5, 20.0);
                approach_s(&mut p.actor.shape_rot.x, rot[0], 2, 0x7D0);
                approach_s(&mut p.actor.shape_rot.y, rot[1], 2, 0x7D0);
                approach_s(&mut p.actor.shape_rot.z, rot[2], 2, 0x7D0);
            });
            if self.timers[0] == 0 {
                self.set_state(MO_TENT_SHAKE);
                self.stop_swing();
                self.timers[0] = 150;
                self.mash_counter = 0;
                self.sfx_timer = 30;
                play.audio.reset_increasing_transpose();
                play.start_manual();
                self.sub_cam.start(play);
                self.sub_cam.eye = play.game_camera.eye;
                self.sub_cam.at = play.game_camera.at;
                let d = self.sub_cam.eye - self.actor.world_pos;
                self.sub_cam_yaw = d.x.atan2(d.z);
                self.sub_cam_yaw_rate = 0.0;
                // goto tent_shake.
                self.shake(play, me);
            }
        }
    }

    /// `MO_TENT_SHAKE`.
    fn shake(&mut self, play: &mut PlayState, me: Option<ActorHandle>) {
        if self.timers[0] == 138 {
            play.letterbox.set_size_target(0);
            oot_game::interface::change_alpha(&mut play.save, HUD_VISIBILITY_HEARTS);
        }
        if self.timers[0] % 8 == 0 {
            play_damage_player(play, -1);
        }
        approach_f(&mut self.water_level_mod, -5.0, 0.1, 0.4);
        // sp1B4: ring 15's x before.
        let was = self.tent_rot[15][0];
        if play.input.press.held(BTN_A) || play.input.press.held(BTN_B) {
            self.mash_counter += 1;
        }
        for i in 0..20 {
            let sway = self.sway(i);
            let long = (((40 - i) as f32 * 25.0) / 100.0) + 5.0;
            approach_f(&mut self.tent_stretch[i], self.fwork[MO_TENT_MAX_STRETCH] * long, 0.1, 0.1);
            self.turn_ring(i, sway);
        }
        let (pos, [x, y, z]) = (self.grab_pos, self.grab_rot);
        with_player(play, |p| {
            p.action_var2 = 0xA;
            let a = &mut p.actor;
            a.world_pos = pos;
            (a.world_rot.x, a.world_rot.y, a.world_rot.z) = (x, y, z);
            (a.shape_rot.x, a.shape_rot.y, a.shape_rot.z) = (x, y, z);
            a.velocity.y = 0.0;
            a.speed_xz = 0.0;
        });
        approach_f(&mut self.fwork[MO_TENT_MAX_STRETCH], 1.0, 0.5, 0.01);
        approach_f(&mut self.tent_max_angle, 0.5, 1.0, 0.005);
        approach_f(&mut self.tent_speed, 480.0, 1.0, 10.0);
        approach_f(&mut self.tent_pulse, 0.3, 0.5, 0.03);
        if (self.mash_counter >= 40 || self.timers[0] == 0) && self.tent_rot[15][0] < 0 && was >= 0 {
            self.set_state(MO_TENT_RETREAT);
            self.work[MO_TENT_INVINC_TIMER] = 50;
            let mine = with_player(play, |p| {
                let mine = p.actor.parent.is_some() && p.actor.parent == me;
                if mine {
                    let_go(p);
                }
                mine
            });
            if mine && self.timers[0] == 0 {
                actor_set_player_knockback_large(play, 20.0, self.actor.shape_rot.y.wrapping_add(-0x8000), 10.0, 0);
            }
            self.timers[0] = 75;
        }
        if self.sub_cam.id != SUB_CAM_ID_DONE {
            self.sub_cam_yaw -= self.sub_cam_yaw_rate;
            approach_f(&mut self.sub_cam_yaw_rate, 0.01, 1.0, 0.002);
            let eye = self.actor.world_pos + turned(self.sub_cam_yaw, Vec3::new(0.0, 100.0, 200.0));
            approach_vec(&mut self.sub_cam.eye, eye, 0.1, 10.0);
            self.look_at_player(play);
        }
    }

    /// The sub camera's `at` after Link, and the camera set.
    fn look_at_player(&mut self, play: &mut PlayState) {
        approach_vec(&mut self.sub_cam.at, player_pos(play), 0.5, 50.0);
        play.camera_set_at_eye(self.sub_cam.id, self.sub_cam.at, self.sub_cam.eye);
    }

    /// `MO_TENT_CUT`.
    fn cut(&mut self, play: &mut PlayState, me: Option<ActorHandle>) {
        tip_sfx(play, me, NA_SE_EV_WATER_WALL - SFX_FLAG);
        with_player(play, |p| {
            if p.actor.parent.is_some() && p.actor.parent == me {
                let_go(p);
            }
        });
        approach_f(&mut self.tent_ripple_size, 0.15, 0.5, 0.01);
        if (self.melt_index as usize) < RINGS {
            for _ in 0..10 {
                let pos = self.tent_pos[self.melt_index as usize] + centered(&mut play.rand, 30.0, 30.0, 30.0);
                let scale = play.rand.zero_float(0.1) + 0.2;
                spawn_still_droplet(&mut st(play).effects, pos, scale);
            }
            self.melt_index += 1;
        }
        approach_f(&mut self.cut_scale, 0.0, 1.0, 0.2);
        if self.melt_index as usize >= RINGS || self.timers[0] == 0 {
            self.set_state(MO_TENT_RETREAT);
            self.timers[0] = 75;
            self.tent_max_angle = 0.005;
            self.tent_speed = 50.0;
            self.fwork[MO_TENT_SWING_SIZE_X] = 7000.0;
            self.fwork[MO_TENT_SWING_SIZE_Z] = 5000.0;
        }
    }

    /// `MO_TENT_RETREAT`.
    fn retreat(&mut self, play: &mut PlayState, me: Option<ActorHandle>, core: Option<ActorHandle>, tent1: Option<ActorHandle>, tent2: Option<ActorHandle>) {
        if self.sub_cam.id != SUB_CAM_ID_DONE {
            self.look_at_player(play);
            if player_pos(play).y <= 42.0 {
                self.sub_cam.finish(play);
                play.stop_manual();
            }
        }
        self.sway_all(0.5, 0.2, self.fwork[MO_TENT_MAX_STRETCH]);
        approach_f(&mut self.fwork[MO_TENT_MAX_STRETCH], 0.0, 0.5, 0.02);
        approach_f(&mut self.tent_max_angle, 0.5, 1.0, 0.01);
        approach_f(&mut self.tent_speed, 320.0, 1.0, 50.0);
        if self.timers[0] == 0 {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            approach_f(&mut self.base_alpha, 0.0, 1.0, 5.0);
            // spFC is zero, so its turn by Link's facing is too: about Link.
            let player = player_pos(play);
            let taken = with_mo(play, tent2, |t| Some(t.tent_spawn_pos)).or((tent2.is_some() && me == tent2).then_some(self.tent_spawn_pos));
            for _ in 0..40 {
                let index = TENT_SPAWN_INDEX[f2s(play.rand.zero_float(20.9)) as usize];
                let [x, z] = TENT_SPAWN_POS[index as usize];
                if (player.x - x).abs() > 320.0 || (player.z - z).abs() > 320.0 || taken == Some(index) {
                    continue;
                }
                self.target_pos.x = x;
                self.target_pos.z = z;
                self.tent_spawn_pos = index;
                self.timers[0] = f2s(play.rand.zero_float(20.0)) + 30;
                self.set_state(MO_TENT_DESPAWN);
                break;
            }
        }
        let hit_count = with_mo(play, core, |c| c.hit_count);
        if me == tent1 && hit_count >= 3 && tent2.is_none() {
            let h = match play.actor_spawn(ACTOR_BOSS_MO, self.actor.world_pos, [0; 3], BOSSMO_TENTACLE) {
                Ok(h) => h,
                Err(e) => {
                    log::warn!("Boss_Mo: the second tentacle not spawned: {e:?}");
                    return;
                }
            };
            st(play).tent2 = Some(h);
            let mine = self.tent_spawn_pos;
            with_mo(play, Some(h), |t| {
                t.tent_spawn_pos = if mine > 10 { mine - 1 } else { mine + 1 };
                [t.target_pos.x, t.target_pos.z] = TENT_SPAWN_POS[t.tent_spawn_pos as usize];
                t.timers[0] = 100;
                t.set_state(MO_TENT_DESPAWN);
                t.other_tent = tent1;
            });
            self.other_tent = Some(h);
        }
    }

    /// `MO_TENT_DEATH_2`: the water at the ceiling thins and flattens.
    fn death_2(&mut self, play: &mut PlayState, core: Option<ActorHandle>) {
        self.base_bubbles_timer = 20;
        let level = with_mo(play, core, |c| {
            approach_f(&mut c.water_level, -295.0, 0.1, 1.3);
            c.water_level
        });
        self.actor.world_pos.y = level + 650.0;
        self.sway_all(0.1, 0.4, 1.0);
        self.actor.speed_xz = 0.0;
        self.no_bubbles -= 1;
        approach_f(&mut self.fwork[MO_TENT_MAX_STRETCH], 0.1, 0.1, 0.03);
        approach_f(&mut self.tent_pulse, 0.02, 0.5, 0.015);
        if self.timers[0] > 0 && self.timers[0] < 40 {
            approach_f(&mut self.actor.scale.x, 0.035, 0.05, self.flatten_rate);
            if self.timers[0] == 1 {
                self.flatten_rate = 0.0;
            }
        } else if self.timers[0] == 0 {
            approach_f(&mut self.actor.scale.x, 0.001, 0.05, self.flatten_rate);
        }
        approach_f(&mut self.flatten_rate, 0.00045, 0.1, 0.00001);
    }

    /// `MO_TENT_DEATH_5`: the last drop gathers, and falls.
    fn death_5(&mut self, play: &mut PlayState, me: Option<ActorHandle>, core_water: f32) {
        let (fraction, step) = if self.timers[0] != 0 { (0.05, self.tent_speed) } else { (0.3, 100.0) };
        for i in 0..RINGS {
            approach_f(&mut self.tent_stretch[i], self.fwork[MO_TENT_MAX_STRETCH] * 5.0, fraction, step);
            self.tent_rot[i] = [0; 2];
        }
        self.tent_pulse = 0.0;
        if self.timers[0] != 0 {
            self.actor.world_pos.y = core_water + 650.0;
            self.fwork[MO_TENT_MAX_STRETCH] = 0.5;
            approach_f(&mut self.actor.scale.x, 0.0015, 0.05, self.tent_max_angle);
            approach_f(&mut self.tent_max_angle, 0.00035, 1.0, 0.0000175);
            approach_f(&mut self.tent_speed, 0.1, 1.0, 0.005);
            self.actor.velocity.y = 0.0;
            return;
        }
        let phase = (self.work[MO_TENT_MOVE_TIMER] as i32 * 0x2000) as i16;
        self.fwork[MO_TENT_MAX_STRETCH] = 0.2;
        self.fwork[MO_TENT_MAX_STRETCH] += sin_s(phase) * 0.05;
        let swell = cos_s(phase) * 0.0005;
        approach_f(&mut self.actor.scale.x, 0.002 + swell, 0.5, 0.0005);
        self.actor.world_pos.y += self.actor.velocity.y;
        self.actor.velocity.y -= 1.0;
        if self.actor.world_pos.y < -250.0 {
            self.actor.world_pos.y = -250.0;
            self.actor.velocity.y = 0.0;
            self.draw_actor = false;
            self.set_state(MO_TENT_DEATH_6);
            self.timers[0] = 60;
            tip_sfx(play, me, NA_SE_EN_MOFER_CORE_JUMP);
            let pos = self.actor.world_pos;
            last_splash(play, pos);
            self.spawn_warp(play, Vec3::new(pos.x, -280.0, pos.z), Vec3::new(pos.x + 200.0, -280.0, pos.z));
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR));
            play.flags.set_clear(play.room_ctx.cur.num);
        }
    }

    /// `BossMo_TentCollisionCheck`: the first ring struck or touching Link.
    fn tent_collision_check(&mut self, play: &mut PlayState, me: Option<ActorHandle>) {
        for i in 0..self.tent_collider.elements.len() {
            let e = &mut self.tent_collider.elements[i].info;
            if e.ac_elem_flags & ACELEM_HIT != 0 {
                let dmg_flags = e.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
                for e in &mut self.tent_collider.elements {
                    e.info.ac_elem_flags &= !ACELEM_HIT;
                    e.info.at_elem_flags &= !ATELEM_HIT;
                }
                self.work[MO_TENT_INVINC_TIMER] = 5;
                if dmg_flags & DMG_MAGIC_FIRE != 0 {
                    tip_sfx(play, me, NA_SE_EN_MOFER_CUT);
                    self.cut_at(15);
                } else if dmg_flags & (DMG_JUMP_MASTER | DMG_JUMP_GIANT | DMG_SPIN_MASTER | DMG_SPIN_GIANT | DMG_SLASH_GIANT | DMG_SLASH_MASTER) != 0 {
                    self.player_hit_timer = 5;
                }
                self.tent_ripple_size = 0.2;
                splash(play, self.tent_pos[2 * i], 8.0, 7.0, 4.0, 3.0);
                break;
            } else if e.at_elem_flags & ATELEM_HIT != 0 {
                e.at_elem_flags &= !ATELEM_HIT;
                self.player_hit_timer = 5;
                break;
            }
        }
    }

    /// The tentacle cut at a ring: `MO_TENT_CUT`.
    fn cut_at(&mut self, ring: i16) {
        self.cut_index = ring;
        self.melt_index = ring + 1;
        self.cut_scale = 1.0;
        self.set_state(MO_TENT_CUT);
        self.timers[0] = 40;
    }

    /// `BossMo_IntroCs`.
    fn intro_cs(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        // sp9F: the camera moves to its next place.
        let mut to_next = false;
        let core = play.cur_actor;
        let zero_sfx = |play: &mut PlayState, id: u16| {
            if let Some(h) = core {
                play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_ZERO), id);
            }
        };
        if self.cs_state < MO_INTRO_REVEAL {
            self.sub_cam_fov = 80.0;
        }
        match self.cs_state {
            MO_INTRO_WAIT | MO_INTRO_START => {
                if self.cs_state == MO_INTRO_WAIT {
                    if self.timers[0] == 1 {
                        play.start_textbox(TEXT_INTRO, None);
                    }
                    // On one of the four platforms.
                    let p = player_pos(play);
                    let on = |v: f32| (v - 180.0).abs() < 40.0 || (v + 180.0).abs() < 40.0;
                    if on(p.x) && on(p.z) {
                        play.start_manual();
                        player_cs(play, PLAYER_CSACTION_8);
                        self.sub_cam.start(play);
                        self.actor.speed_xz = 0.0;
                        self.cs_state = MO_INTRO_START;
                        self.timers[2] = 50;
                        self.work[MO_TENT_VAR_TIMER] = 0;
                        self.work[MO_TENT_MOVE_TIMER] = 0;
                        self.actor.world_rot.y = 0x721A;
                        with_mo(play, tent1, |t| {
                            t.set_state(MO_TENT_READY);
                            t.timers[0] = 30000;
                        });
                        play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 50));
                        play.with_msg(|m, f| m.close_textbox(f.audio));
                    }
                }
                if self.cs_state == MO_INTRO_START {
                    with_player(play, |p| {
                        let a = &mut p.actor;
                        a.world_pos.x = 180.0;
                        a.world_pos.z = -130.0;
                        a.shape_rot.y = 0;
                        a.world_rot.y = 0;
                        a.speed_xz = 0.0;
                    });
                    self.sub_cam.eye = Vec3::new(-424.0, -190.0, 180.0);
                    self.sub_cam.at = Vec3::new(player_pos(play).x, -330.0, 0.0);
                    if self.timers[2] == 0 {
                        self.cs_state = MO_INTRO_SWIM;
                        self.work[MO_TENT_MOVE_TIMER] = 0;
                    } else if self.timers[2] < 50 {
                        self.lens_bubble(play);
                    }
                    if self.timers[2] == 40 {
                        zero_sfx(play, NA_SE_EN_MOFER_BUBLE_DEMO);
                    }
                }
            }
            MO_INTRO_SWIM => to_next = self.intro_swim(play, tent1),
            MO_INTRO_REVEAL => to_next = self.intro_reveal(play, tent1),
            MO_INTRO_FINISH => {
                to_next = true;
                self.sub_cam.eye_next = Vec3::new(111.0, 133.0, -191.0);
                self.sub_cam.at_next = Vec3::new(160.0, 58.0, -247.0);
                if self.timers[2] == 100 {
                    with_mo(play, tent1, |t| {
                        t.set_state(MO_TENT_RETREAT);
                        t.timers[0] = 50;
                    });
                }
                if self.timers[2] == 20 {
                    self.sub_cam.finish(play);
                    self.cs_state = MO_BATTLE;
                    play.stop_manual();
                    player_cs(play, PLAYER_CSACTION_7);
                }
            }
            _ => {}
        }
        with_mo(play, tent1, |t| {
            if t.state() == MO_TENT_READY {
                t.actor.world_pos.x = 180.0;
                t.actor.world_pos.z = -360.0;
                t.actor.prev_pos = t.actor.world_pos;
                t.actor.speed_xz = 0.0;
                t.actor.shape_rot.y = t.actor.yaw_towards_player;
            }
        });
        if self.sub_cam.id != SUB_CAM_ID_DONE {
            let cam = &mut self.sub_cam;
            if to_next {
                let f = cam.vel_factor;
                for (v, next, frac, vel) in [(&mut cam.eye, cam.eye_next, cam.eye_max_vel_frac, cam.eye_vel), (&mut cam.at, cam.at_next, cam.at_max_vel_frac, cam.at_vel)] {
                    approach_f(&mut v.x, next.x, frac.x, vel.x * f);
                    approach_f(&mut v.y, next.y, frac.y, vel.y * f);
                    approach_f(&mut v.z, next.z, frac.z, vel.z * f);
                }
                approach_f(&mut cam.vel_factor, 1.0, 1.0, cam.accel);
            } else if self.cs_state < MO_INTRO_REVEAL {
                self.actor.update_velocity_xyz();
                cam.eye += self.actor.velocity;
            }
            let tilt = (self.work[MO_TENT_VAR_TIMER] as f32 * 0.03).sin() * self.sub_cam_yaw_shake * -2.0;
            self.sub_cam_up = Vec3::new(tilt, 1.0, tilt);
            play.camera_set_at_eye_up(cam.id, cam.at, cam.eye, self.sub_cam_up);
            play.game_camera.eye = cam.eye;
            play.game_camera.eye_next = cam.eye;
            play.game_camera.at = cam.at;
            play.camera_set_fov(cam.id, self.sub_cam_fov);
        }
        if self.cs_state > MO_INTRO_START && self.work[MO_TENT_MOVE_TIMER] > 540 {
            tip_sfx(play, tent1, NA_SE_EN_MOFER_APPEAR - SFX_FLAG);
        } else if self.cs_state >= MO_INTRO_START {
            zero_sfx(play, NA_SE_EN_MOFER_MOVE_DEMO - SFX_FLAG);
        }
    }

    /// `EffectSsBubble_Spawn` by the lens.
    fn lens_bubble(&mut self, play: &mut PlayState) {
        let scale = play.rand.zero_float(0.05) + 0.13;
        let pos = Vec3::new((self.sub_cam.eye.x + 20.0) + 10.0, -250.0, self.sub_cam.eye.z);
        play.with_ss(|s| s.bubble_spawn(pos, 0.0, 10.0, 50.0, scale));
    }

    /// `MO_INTRO_SWIM`: the camera along `cutsceneTargets`; at its end, the reveal.
    fn intro_swim(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) -> bool {
        approach_f(&mut self.sub_cam_yaw_shake, 0.1, 1.0, 0.002);
        self.target_pos = CUTSCENE_TARGETS[self.target_index as usize];
        let t = self.work[MO_TENT_MOVE_TIMER];
        let bob = sin_s((t as i32 * 0x500) as i16) * if self.target_index == 5 { 20.0 } else { 5.0 };
        let mut d = self.target_pos - self.sub_cam.eye;
        d.y += bob;
        let yaw = d.x.atan2(d.z);
        let pitch = d.y.atan2(d.x.hypot(d.z));
        let step = f2s(self.sub_cam_yaw_rate);
        approach_s(&mut self.actor.world_rot.y, rad_to_binang(yaw), 5, step);
        approach_s(&mut self.actor.world_rot.x, rad_to_binang(pitch), 5, step);
        let player = player_pos(play);
        if t == 150 {
            self.sub_cam.at_vel = (self.sub_cam.at - player).abs();
        }
        if t >= 150 {
            let cam = &mut self.sub_cam;
            approach_f(&mut cam.at.x, player.x, 0.1, cam.at_vel.x * cam.vel_factor);
            approach_f(&mut cam.at.y, player.y + 50.0, 0.1, cam.at_vel.y * cam.vel_factor);
            approach_f(&mut cam.at.z, player.z, 0.1, cam.at_vel.z * cam.vel_factor);
            approach_f(&mut cam.vel_factor, 0.02, 1.0, 0.001);
        }
        if t == 190
            && let Some(h) = play.cur_actor
        {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_ZERO), NA_SE_EN_MOFER_BUBLE_DEMO);
        }
        if t > 150 && t < 180 {
            self.lens_bubble(play);
        }
        // sp80, sp78, sp7C: the speed, how fast it's reached, and the turn.
        let (mut speed, accel, mut turn) = if t > 100 && t < 220 {
            (0.0, 0.1, 4096.0)
        } else if t > 350 {
            (2.0, 0.4, 4096.0)
        } else if t > 220 {
            (7.0, 0.3, 8192.0)
        } else {
            (4.0, 0.1, 4096.0)
        };
        if t > 250 {
            approach_f(&mut self.fwork[MO_CORE_INTRO_WATER_ALPHA], 100.0, 1.0, 1.0);
        }
        if self.target_index < 5 {
            if d.length() < 40.0 {
                self.target_index += 1;
                self.sub_cam_yaw_rate = 0.0;
            }
        } else {
            speed = 1.5;
            turn = 0x600 as f32;
        }
        approach_f(&mut self.actor.speed_xz, speed, 1.0, accel);
        approach_f(&mut self.sub_cam_yaw_rate, turn, 1.0, 128.0);
        if t == 525 {
            player_cs(play, PLAYER_CSACTION_2);
        }
        if t > 540 {
            self.cs_state = MO_INTRO_REVEAL;
            player_cs(play, PLAYER_CSACTION_1);
            with_player(play, |p| {
                let a = &mut p.actor;
                a.world_pos.x = 180.0;
                a.world_pos.z = -210.0;
                a.world_rot.y = -0x8000;
                a.shape_rot.y = a.world_rot.y;
            });
            self.sub_cam_yaw_shake = 0.0;
            self.actor.speed_xz = 0.0;
            self.timers[2] = 200;
            self.sub_cam_fov = 60.0;
            self.actor.world_pos = with_mo(play, tent1, |t| {
                t.draw_actor = true;
                t.base_alpha = 150.0;
                t.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                t.actor.world_pos
            });
            self.actor.teleported = true;
            self.set_state(MO_CORE_INTRO_REVEAL);
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            // goto intro_reveal.
            return self.intro_reveal(play, tent1);
        }
        Self::hold_tentacle(play, tent1);
        false
    }

    /// The first tentacle held bent for its reveal.
    fn hold_tentacle(play: &mut PlayState, tent1: Option<ActorHandle>) {
        with_mo(play, tent1, |t| {
            t.x_swing = 0xCEC;
            t.fwork[MO_TENT_SWING_RATE_X] = 0.0;
            t.fwork[MO_TENT_SWING_LAG_X] = 1000.0;
            t.fwork[MO_TENT_SWING_SIZE_X] = 2500.0;
        });
    }

    /// `MO_INTRO_REVEAL`: whether the camera moves to its next place.
    fn intro_reveal(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) -> bool {
        let mut to_next = false;
        let t = self.timers[2];
        if t >= 160 {
            self.sub_cam.eye = Vec3::new(150.0, 60.0, -230.0);
            self.sub_cam.at = Vec3::new(170.0, 40.0, -280.0);
            Self::hold_tentacle(play, tent1);
            if t == 160 {
                let cam = &mut self.sub_cam;
                cam.eye_next = Vec3::new(150.0, 60.0, -260.0);
                cam.at_next = Vec3::new(155.0, 65.0, -280.0);
                cam.set_speed(0.1);
                cam.at_max_vel_frac = Vec3::splat(0.1);
                cam.eye_max_vel_frac = Vec3::splat(0.1);
                cam.vel_factor = 0.0;
                cam.accel = 0.01;
                self.tent_max_angle = 0.001;
                self.tent_speed = 0.0;
                to_next = true;
            }
        } else {
            to_next = true;
        }
        if t == 50 {
            let cam = &mut self.sub_cam;
            cam.eye_next = Vec3::new(111.0, 133.0, -191.0);
            cam.at_next = Vec3::new(160.0, 58.0, -247.0);
            cam.set_speed(0.1);
            self.cs_state = MO_INTRO_FINISH;
            self.timers[2] = 110;
            cam.eye_max_vel_frac.y = 0.03;
            cam.at_max_vel_frac.y = 0.03;
            cam.vel_factor = 0.0;
            cam.accel = 0.01;
        }
        if self.timers[2] == 150 {
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS));
        }
        if self.timers[2] == 130 {
            if let Some(&(object, offset, w, h)) = oot_game::title_card::BOSS_NAMES.iter().find(|n| n.0 == OBJECT) {
                // TitleCard_InitBossName(gMorphaTitleCardTex, 160, 180, 128, 40).
                play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
            }
            play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_MORPHA_BATTLE);
        }
        to_next
    }

    /// `BossMo_DeathCs`.
    fn death_cs(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        if self.cs_state == MO_DEATH_START {
            play.start_manual();
            player_cs(play, PLAYER_CSACTION_8);
            self.sub_cam.start(play);
            self.cs_state = MO_DEATH_MO_CORE_BURST;
            self.sub_cam.eye = play.game_camera.eye;
            self.timers[0] = 90;
            let d = self.actor.world_pos - self.sub_cam.eye;
            self.sub_cam_yaw = d.x.atan2(d.z);
            self.sub_cam_dist = d.x.hypot(d.z);
            self.sub_cam_yaw_rate = 0.0;
        }
        match self.cs_state {
            MO_DEATH_MO_CORE_BURST => self.death_burst(play, tent1),
            MO_DEATH_DRAIN_WATER_1 if self.timers[0] == 0 => {
                self.cs_state = MO_DEATH_DRAIN_WATER_2;
                let cam = &mut self.sub_cam;
                cam.at.y = -200.0;
                cam.at_next.y = 320.0;
                cam.at_max_vel_frac.y = 0.05;
                cam.at_vel.y = 4.0;
                cam.vel_factor = 0.0;
                cam.accel = 0.0;
                self.timers[0] = 125;
                with_mo(play, tent1, |t| {
                    t.set_state(MO_TENT_DEATH_1);
                    t.fwork[MO_TENT_MAX_STRETCH] = 3.700_000_3;
                    // From the floor to the ceiling, upside down.
                    t.actor.teleported = true;
                });
                self.sub_cam_yaw = 0.5;
                self.sub_cam_dist = 200.0;
                return;
            }
            MO_DEATH_DRAIN_WATER_2 | MO_DEATH_CEILING => {
                if self.cs_state == MO_DEATH_DRAIN_WATER_2 && self.timers[0] == 0 {
                    self.sub_cam.accel = 0.02;
                    self.cs_state = MO_DEATH_CEILING;
                    with_mo(play, tent1, |t| {
                        t.set_state(MO_TENT_DEATH_2);
                        t.timers[0] = 120;
                    });
                    self.timers[0] = 150;
                }
                approach_f(&mut self.sub_cam_yaw, 0.0, 0.05, 0.002_999_999_6);
                approach_f(&mut self.sub_cam_dist, 490.0, 0.1, 1.0);
                if self.timers[0] == 0 {
                    self.cs_state = MO_DEATH_DROPLET;
                    self.timers[0] = 140;
                    self.sub_cam_yaw_rate = 0.0;
                    self.sub_cam_speed = 0.0;
                }
            }
            MO_DEATH_DROPLET => self.death_droplet(play, tent1),
            _ => {}
        }
        if self.cs_state > MO_DEATH_START && self.cs_state < MO_DEATH_FINISH {
            let t = self.work[MO_TENT_MOVE_TIMER];
            for (on, id) in [(t < 500, NA_SE_EN_MOFER_APPEAR), (t < 490 && t > 230, NA_SE_EV_DROP_FALL), (t < 220, NA_SE_EV_SCOOPUP_WATER)] {
                if on && let Some(h) = play.cur_actor {
                    play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_ZERO), id - SFX_FLAG);
                }
            }
        }
        if self.water_level < -200.0 {
            set_room_draw_param(play, |v| (v + 1).min(0xFF));
        }
        if self.water_level < -250.0 {
            with_mo(play, tent1, |t| approach_f(&mut t.water_tex_alpha, 0.0, 1.0, 3.0));
        }
        approach_f(&mut self.fwork[MO_TENT_SWING_SIZE_X], 0.0, 0.1, 0.05);
        let out = turned(self.sub_cam_yaw, Vec3::new(self.sub_cam_dist, 0.0, 0.0));
        self.sub_cam.eye.x = out.x + self.sub_cam.at.x;
        self.sub_cam.eye.z = out.z + self.sub_cam.at.z;
        if self.sub_cam.id != SUB_CAM_ID_DONE {
            let cam = &mut self.sub_cam;
            approach_f(&mut cam.at.y, cam.at_next.y, cam.at_max_vel_frac.y, cam.at_vel.y * cam.vel_factor);
            approach_f(&mut cam.vel_factor, 1.0, 1.0, cam.accel);
            play.camera_set_at_eye(cam.id, cam.at, cam.eye);
        }
    }

    /// `MO_DEATH_MO_CORE_BURST`.
    fn death_burst(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        self.base_alpha = 0.0;
        let (xz, y) = if self.timers[0] & 4 != 0 { (0.005, 0.015) } else { (0.015, 0.005) };
        approach_f(&mut self.actor.scale.x, xz, 0.5, 0.002);
        self.actor.scale.z = self.actor.scale.x;
        approach_f(&mut self.actor.scale.y, y, 0.5, 0.002);
        self.sub_cam_yaw += self.sub_cam_yaw_rate;
        approach_f(&mut self.sub_cam_yaw_rate, if self.timers[0] >= 30 { 0.05 } else { 0.0 }, 1.0, 0.002);
        approach_f(&mut self.actor.world_pos.y, 150.0, 0.05, 5.0);
        approach_f(&mut self.sub_cam.eye.y, 100.0, 0.05, 2.0);
        self.sub_cam.at_next = self.actor.world_pos;
        self.sub_cam.at = self.actor.world_pos;
        if self.timers[0] > 20 {
            audio_play_actor_sfx2(play, NA_SE_EN_MOFER_DEAD - SFX_FLAG);
        }
        if self.timers[0] == 20 {
            for _ in 0..300 {
                let vel = centered(&mut play.rand, 10.0, 10.0, 10.0);
                let scale = play.rand.zero_float(0.08) + 0.13;
                spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, self.actor.world_pos + vel * 2.0, vel, scale);
            }
            self.draw_actor = false;
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            audio_play_actor_sfx2(play, NA_SE_EN_MOFER_CORE_JUMP);
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 70, NA_SE_EN_MOFER_LASTVOICE);
        }
        if self.timers[0] != 0 {
            return;
        }
        self.cs_state = MO_DEATH_DRAIN_WATER_1;
        self.sub_cam_dist = 490.0;
        self.actor.world_pos.y = -1000.0;
        self.actor.teleported = true;
        self.fwork[MO_TENT_SWING_SIZE_X] = 15.0;
        self.sub_cam_yaw = 0.0;
        self.work[MO_TENT_VAR_TIMER] = 0;
        self.work[MO_TENT_MOVE_TIMER] = 0;
        let cam = &mut self.sub_cam;
        cam.eye = Vec3::new(490.0, 50.0, 0.0);
        cam.at = Vec3::new(0.0, -100.0, 0.0);
        cam.at_max_vel_frac.y = 0.05;
        cam.at_vel.y = 4.0;
        cam.vel_factor = 0.0;
        cam.accel = 0.02;
        cam.at_next.y = 320.0;
        self.timers[0] = 100;
        self.water_level = -50.0;
        with_mo(play, tent1, |t| {
            t.draw_actor = true;
            t.set_state(MO_TENT_DEATH_3);
            t.actor.shape_rot.x = 0;
            t.actor.world_pos = Vec3::new(0.0, -50.0, 0.0);
            t.actor.teleported = true;
            t.tent_pulse = 0.2;
            t.flatten_rate = 0.0;
            t.no_bubbles = 0;
            t.tent_stretch = [5.0; RINGS];
            t.fwork[MO_TENT_MAX_STRETCH] = 1.0;
            t.fwork[MO_TENT_SWING_RATE_X] = -400.0;
            t.fwork[MO_TENT_SWING_LAG_X] = -3200.0;
            t.fwork[MO_TENT_SWING_SIZE_X] = 0.0;
            t.fwork[MO_TENT_SWING_RATE_Z] = 3000.0;
            t.fwork[MO_TENT_SWING_LAG_Z] = 2500.0;
            t.fwork[MO_TENT_SWING_SIZE_Z] = 4000.0;
            t.tent_max_angle = 1.0;
            t.tent_speed = 20480.0;
            t.base_alpha = 150.0;
            t.cut_index = 0;
            t.melt_index = 0;
            t.cut_scale = 1.0;
            t.actor.scale = Vec3::splat(0.01);
        });
    }

    /// `MO_DEATH_DROPLET`: the camera round the last drop, and down with it.
    fn death_droplet(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        if self.timers[0] == 30 {
            with_mo(play, tent1, |t| {
                t.set_state(MO_TENT_DEATH_5);
                t.timers[0] = 30;
                t.tent_max_angle = 0.0;
                t.tent_speed = 0.0;
            });
        }
        let (drop_y, drop_state, drop_timer) = with_mo(play, tent1, |t| (t.actor.world_pos.y, t.state(), t.timers[0]));
        if self.timers[0] == 0 {
            let eye_y = if -100.0 < self.sub_cam.eye.y { drop_y - 100.0 } else { -200.0 };
            approach_f(&mut self.sub_cam.eye.y, eye_y, 0.1, 2000.0);
            approach_f(&mut self.sub_cam.at.y, (drop_y - 50.0) + 30.0, 0.5, 2000.0);
            self.sub_cam.at_next.y = self.sub_cam.at.y;
        } else {
            approach_f(&mut self.sub_cam.eye.y, 300.0, 0.05, self.sub_cam_speed);
        }
        approach_f(&mut self.sub_cam_yaw, -PI / 2.0, 0.05, self.sub_cam_yaw_rate);
        approach_f(&mut self.sub_cam_speed, 3.0, 1.0, 0.05);
        approach_f(&mut self.sub_cam_yaw_rate, 0.012_999_999, 1.0, 0.0005);
        if drop_state == MO_TENT_DEATH_6 {
            approach_f(&mut self.sub_cam_dist, 200.0, 0.02, self.sub_cam_speed);
            if drop_timer == 0 {
                self.cs_state = MO_DEATH_FINISH;
                self.sub_cam.finish(play);
                play.stop_manual();
                player_cs(play, PLAYER_CSACTION_7);
                with_mo(play, tent1, |t| t.actor.world_pos.y = -1000.0);
            }
        } else {
            approach_f(&mut self.sub_cam_dist, 150.0, 0.05, self.sub_cam_speed);
        }
    }

    /// `BossMo_CoreCollisionCheck`.
    fn core_collision_check(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        if self.core_collider.base.at_flags & AT_HIT != 0 {
            self.core_collider.base.at_flags &= !AT_HIT;
            if self.state() == MO_CORE_UNDERWATER {
                self.work[MO_CORE_WAIT_IN_WATER] = 1;
                self.timers[0] = 150;
            }
        }
        if self.core_collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.core_collider.base.ac_flags &= !AC_HIT;
        let dmg_flags = self.core_collider.info.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
        if dmg_flags & DMG_MAGIC_FIRE != 0 && self.state() == MO_CORE_ATTACK {
            self.set_state(MO_CORE_RETREAT);
        }
        if self.state() == MO_CORE_UNDERWATER || self.work[MO_TENT_INVINC_TIMER] != 0 {
            return;
        }
        let damage = collision_check_get_sword_damage(dmg_flags);
        if damage != 0 && self.state() < MO_CORE_ATTACK {
            self.set_state(MO_CORE_STUNNED);
            self.timers[0] = 25;
            self.actor.speed_xz = 15.0;
            self.actor.world_rot.y = self.actor.yaw_towards_player.wrapping_add(-0x8000);
            self.work[MO_CORE_DMG_FLASH_TIMER] = 15;
            audio_play_actor_sfx2(play, NA_SE_EN_MOFER_CORE_DAMAGE);
            self.actor.col_chk_info.health = self.actor.col_chk_info.health.wrapping_sub(damage);
            self.hit_count = self.hit_count.wrapping_add(1);
            if self.actor.col_chk_info.health as i8 <= 0 {
                let tent2 = st(play).tent2;
                let holding = |play: &mut PlayState, h| with_mo(play, h, |t| t.sub_cam.id != SUB_CAM_ID_DONE);
                if !holding(play, tent1) && !holding(play, tent2) {
                    enemy_start_finishing_blow(play, &self.actor);
                    play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
                    self.cs_state = MO_DEATH_START;
                    with_mo(play, tent1, |t| {
                        t.draw_actor = false;
                        t.set_state(MO_TENT_DEATH_START);
                        t.base_alpha = 0.0;
                    });
                    with_mo(play, tent2, |t| t.tent2_kill_timer = 1);
                    with_player(play, |p| {
                        if p.actor.parent.is_some() {
                            let_go(p);
                        }
                    });
                } else {
                    self.actor.col_chk_info.health = 1;
                }
            }
            self.work[MO_TENT_INVINC_TIMER] = 10;
        } else if dmg_flags & DMG_SHIELD == 0 && dmg_flags & DMG_HOOKSHOT != 0 {
            if self.state() >= MO_CORE_ATTACK {
                tip_sfx(play, tent1, NA_SE_EN_MOFER_CUT);
                let ring = self.work[MO_CORE_POS_IN_TENT];
                with_mo(play, tent1, |t| {
                    t.cut_at(ring);
                    t.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                });
                with_player(play, |p| {
                    if p.actor.parent.is_some() && p.actor.parent == tent1 {
                        let_go(p);
                    }
                });
            }
            self.set_state(MO_CORE_STUNNED);
            self.timers[0] = 30;
            self.work[MO_TENT_INVINC_TIMER] = 10;
            self.actor.speed_xz = 0.0;
        }
        splash(play, self.actor.world_pos, 4.0, 2.0, 3.0, 3.0);
    }

    /// `BossMo_Core`.
    fn core(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        self.water_tex[0] += -1.0;
        self.water_tex[1] += -1.0;
        self.water_tex[3] += 1.0;
        approach_f(&mut self.base_alpha, 255.0, 1.0, 10.0);
        if self.cs_state != MO_BATTLE && self.cs_state < MO_DEATH_START {
            self.intro_cs(play, tent1);
            if self.state() == MO_CORE_INTRO_WAIT {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                return;
            }
        } else if self.cs_state >= MO_DEATH_START {
            self.death_cs(play, tent1);
            return;
        }
        let level = water_level(play);
        let (xz, y) = if self.state() < MO_CORE_ATTACK && self.state() >= MO_CORE_MOVE && self.actor.world_pos.y > level {
            if self.actor.velocity.y > 0.0 { (0.005, 0.015) } else { (0.015, 0.005) }
        } else {
            (0.008, 0.008)
        };
        approach_f(&mut self.actor.scale.x, xz, 0.2, 0.001);
        self.actor.scale.z = self.actor.scale.x;
        approach_f(&mut self.actor.scale.y, y, 0.2, 0.001);
        self.work[MO_CORE_DRAW_SHADOW] = near_land(self.actor.world_pos, 15.0) as i16;
        let over_land = near_land(self.actor.world_pos, 0.0);
        let player_y = player_pos(play).y;
        if player_y < level - 50.0 && matches!(self.state(), MO_CORE_MOVE | MO_CORE_MAKE_TENT) {
            self.set_state(MO_CORE_UNDERWATER);
            self.actor.speed_xz = 0.0;
            self.work[MO_CORE_WAIT_IN_WATER] = 0;
        }
        self.core_state(play, tent1, level, player_y);
        if self.timers[0] == 0 {
            self.core_climb(play, tent1);
        }
        if self.state() >= MO_CORE_ATTACK {
            self.core_in_tentacle(play, tent1);
        } else {
            self.core_out(play, tent1, level, over_land);
        }
        self.core_splash(play, tent1, level);
        let in_tentacle = self.state() >= MO_CORE_ATTACK;
        if self.actor.world_pos.y < level || in_tentacle {
            let (rise, spread) = if in_tentacle { (0.0, 10.0) } else { (0.1, 20.0) };
            for _ in 0..3 {
                let pos = centered(&mut play.rand, spread, spread, spread) + self.actor.world_pos;
                let scale = play.rand.zero_float(0.05) + 0.1;
                spawn_bubble(&mut st(play).effects, pos, Vec3::ZERO, Vec3::new(0.0, rise, 0.0), scale, None);
            }
        }
        self.core_collision_check(play, tent1);
    }

    /// `BossMo_Core`'s first switch: out of the tentacle.
    fn core_state(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>, level: f32, player_y: f32) {
        let tent_state = with_mo(play, tent1, |t| t.state());
        match self.state() {
            MO_CORE_MOVE => {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                if self.timers[0] == 0 && matches!(tent_state, MO_TENT_WAIT | MO_TENT_READY) && self.actor.world_pos.y < level {
                    self.actor.speed_xz = 0.0;
                    self.set_state(MO_CORE_MAKE_TENT);
                    if tent_state == MO_TENT_WAIT {
                        with_mo(play, tent1, |t| {
                            t.set_state(MO_TENT_SPAWN);
                            t.timers[0] = 70;
                            t.actor.shape_rot.y = t.actor.yaw_towards_player;
                        });
                    }
                }
            }
            MO_CORE_MAKE_TENT => match tent_state {
                MO_TENT_DESPAWN | MO_TENT_WAIT => {
                    self.set_state(MO_CORE_MOVE);
                    self.timers[0] = 70;
                }
                MO_TENT_CUT | MO_TENT_ATTACK => {
                    self.set_state(MO_CORE_ATTACK);
                    self.work[MO_CORE_POS_IN_TENT] = 0;
                    self.timers[0] = 0;
                    if tent_state == MO_TENT_ATTACK {
                        self.actor.speed_xz = 0.0;
                    }
                }
                _ => {}
            },
            MO_CORE_UNDERWATER if player_y >= level => {
                self.set_state(MO_CORE_MOVE);
                self.actor.speed_xz = 0.0;
            }
            MO_CORE_STUNNED => {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                if self.timers[0] == 0 {
                    self.set_state(MO_CORE_MOVE);
                    self.timers[0] = 30;
                }
                if self.actor.world_pos.y < level {
                    self.set_state(MO_CORE_MAKE_TENT);
                    self.timers[0] = 50;
                    self.actor.speed_xz = 0.0;
                }
            }
            _ => {}
        }
    }

    /// `BossMo_Core`'s second switch: up and down the tentacle.
    fn core_climb(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        let tent_state = with_mo(play, tent1, |t| t.state());
        let bob = |rate: i32| f2s(sin_s((self.work[MO_TENT_MOVE_TIMER] as i32 * rate) as i16) * 10.0) + 15;
        match self.state() {
            MO_CORE_ATTACK => {
                let top = bob(0x300);
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.work[MO_CORE_POS_IN_TENT] += 1;
                if tent_state == MO_TENT_ATTACK {
                    self.work[MO_CORE_POS_IN_TENT] = self.work[MO_CORE_POS_IN_TENT].min(top);
                }
                if !matches!(tent_state, MO_TENT_ATTACK | MO_TENT_CUT) {
                    self.set_state(MO_CORE_RETREAT);
                    self.timers[0] = 0;
                }
            }
            MO_CORE_RETREAT => {
                self.work[MO_CORE_POS_IN_TENT] -= 1;
                if self.work[MO_CORE_POS_IN_TENT] <= 0 {
                    self.set_state(MO_CORE_MAKE_TENT);
                    self.tent_speed = 0.0;
                    self.actor.speed_xz = 0.0;
                }
                // (100 as it leaves the tentacle, undone at once.)
                self.timers[0] = 0;
            }
            MO_CORE_INTRO_REVEAL => {
                let top = bob(0x500);
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.work[MO_CORE_POS_IN_TENT] = (self.work[MO_CORE_POS_IN_TENT] + 1).min(top);
                if tent_state != MO_TENT_READY {
                    self.set_state(MO_CORE_RETREAT);
                    self.timers[0] = 0;
                }
            }
            _ => {}
        }
    }

    /// The core in its tentacle: the rings swell round it, and it's at its ring.
    fn core_in_tentacle(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>) {
        let ring = self.work[MO_CORE_POS_IN_TENT].clamp(0, 40);
        self.work[MO_CORE_POS_IN_TENT] = ring;
        let at = with_mo(play, tent1, |t| {
            let index = ((300 - ring as i32 * 2 + t.width_index as i32) % 300) as usize;
            let width = t.tent_width[index] * TENT_WIDTH[ring as usize];
            for (j, bulge) in CORE_BULGE.iter().enumerate() {
                let index = ring as i32 + (j as i32 - 5) - 2;
                if (0..RINGS as i32).contains(&index) {
                    approach_f(&mut t.tent_scale[index as usize], ((bulge * 300.0) / 100.0) + width, 0.75, 5.0);
                }
            }
            t.tent_pos[ring as usize]
        });
        self.target_pos = at;
        if ring <= 1 {
            self.target_pos.y -= 20.0;
        }
        approach_vec(&mut self.actor.world_pos, self.target_pos, 0.5, self.actor.speed_xz);
        approach_f(&mut self.actor.speed_xz, 30.0, 1.0, 1.0);
    }

    /// The core out of its tentacle.
    fn core_out(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>, level: f32, over_land: bool) {
        let (tent_target, tent_y) = with_mo(play, tent1, |t| (t.target_pos, t.actor.world_pos.y));
        match self.state() {
            MO_CORE_MOVE => {
                let phase = (self.work[MO_TENT_VAR_TIMER] as i32 * 0x800) as i16;
                approach_f(&mut self.actor.world_pos.x, tent_target.x + sin_s(phase) * 100.0, 0.05, self.actor.speed_xz);
                approach_f(&mut self.actor.world_pos.z, tent_target.z + cos_s(phase) * 100.0, 0.05, self.actor.speed_xz);
                approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 0.5);
            }
            MO_CORE_STUNNED => {
                self.actor.velocity.x = sin_s(self.actor.world_rot.y) * self.actor.speed_xz;
                self.actor.velocity.z = cos_s(self.actor.world_rot.y) * self.actor.speed_xz;
                self.actor.world_pos.x += self.actor.velocity.x;
                self.actor.world_pos.z += self.actor.velocity.z;
            }
            _ => {}
        }
        if matches!(self.state(), MO_CORE_MOVE | MO_CORE_STUNNED) {
            self.actor.world_pos.y += self.actor.velocity.y;
            self.actor.velocity.y -= 1.0;
            self.actor.update_bg_check_info(&play.col, 50.0, 20.0, 100.0, UPDBGCHECKINFO_FLAG_0);
            let pos = centered(&mut play.rand, 20.0, 20.0, 20.0) + self.actor.world_pos;
            let scale = play.rand.zero_float(0.02) + 0.05;
            spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, pos, Vec3::ZERO, scale);
            if over_land {
                if self.actor.world_pos.y <= 10.0 {
                    self.actor.world_pos.y = 10.0;
                    self.actor.velocity.y = -0.01;
                    if self.timers[1] != 0 {
                        if self.timers[1] == 1 {
                            self.actor.velocity.y = 6.0;
                        }
                    } else {
                        self.timers[1] = 2;
                        audio_play_actor_sfx2(play, NA_SE_EN_MOFER_CORE_LAND);
                        splash(play, self.actor.world_pos, 4.0, 2.0, 3.0, 1.0);
                        let pos = Vec3::new(self.actor.world_pos.x, 0.0, self.actor.world_pos.z);
                        spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, pos, Vec3::ZERO, 0.4);
                    }
                }
            } else if self.actor.world_pos.y < level {
                self.actor.velocity.y = if near_land(self.actor.world_pos, 40.0) { 15.0 } else { 6.0 };
                if self.actor.world_pos.y + 15.0 >= level {
                    audio_play_actor_sfx2(play, NA_SE_EN_MOFER_CORE_JUMP);
                }
            }
        } else if self.state() >= MO_CORE_MOVE {
            if self.actor.world_pos.y < level {
                self.core_swim(play, tent_target, tent_y);
            } else {
                self.actor.world_pos.y += self.actor.velocity.y;
                self.actor.velocity.y -= 1.0;
            }
            self.actor.update_pos();
            let flags = if self.actor.world_pos.y < -200.0 { UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 } else { UPDBGCHECKINFO_FLAG_0 };
            self.actor.world_pos.y -= 20.0;
            self.actor.update_bg_check_info(&play.col, 50.0, 20.0, 100.0, flags);
            self.actor.world_pos.y += 20.0;
        }
    }

    /// Under the water: to the tentacle's root, or after Link.
    fn core_swim(&mut self, play: &mut PlayState, tent_target: Vec3, tent_y: f32) {
        if self.state() == MO_CORE_MAKE_TENT {
            self.target_pos = Vec3::new(tent_target.x, tent_y - 40.0, tent_target.z);
            approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 0.5);
        } else if self.state() == MO_CORE_UNDERWATER {
            if self.work[MO_CORE_WAIT_IN_WATER] == 0 {
                let (pos, yaw) = with_player(play, |p| (p.actor.world_pos, p.actor.world_rot.y));
                self.target_pos = pos + turned(binang_to_rad_alt(yaw), Vec3::new(0.0, 0.0, 100.0));
                self.target_pos.y = pos.y + 30.0;
                approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 1.0);
                if self.timers[0] == 0 {
                    self.work[MO_CORE_WAIT_IN_WATER] = 1;
                    self.timers[0] = f2s(play.rand.zero_float(50.0)) + 50;
                }
            } else {
                approach_f(&mut self.actor.speed_xz, 1.0, 1.0, 0.5);
                if self.timers[0] == 0 {
                    self.work[MO_CORE_WAIT_IN_WATER] = 0;
                    self.timers[0] = f2s(play.rand.zero_float(20.0)) + 20;
                    audio_play_actor_sfx2(play, NA_SE_EN_MOFER_CORE_MOVE_WT);
                }
            }
        }
        let t = self.work[MO_TENT_MOVE_TIMER] as f32;
        self.target_pos += Vec3::new(sin_s(f2s(t * 3096.0)), sin_s(f2s(t * 2096.0)), sin_s(f2s(t * 2796.0))) * 30.0;
        self.tent_max_angle = 5.0;
        self.tent_speed = 4000.0;
        let d = self.target_pos - self.actor.world_pos;
        approach_s(&mut self.actor.world_rot.y, rad_to_binang(d.x.atan2(d.z)), 5, 4000);
        approach_s(&mut self.actor.world_rot.x, rad_to_binang(d.y.atan2(d.x.hypot(d.z))), 5, 4000);
        self.actor.update_velocity_xyz();
    }

    /// The core through the water's surface, downwards.
    fn core_splash(&mut self, play: &mut PlayState, tent1: Option<ActorHandle>, level: f32) {
        if self.actor.world_pos.y >= level || level > self.actor.prev_pos.y {
            return;
        }
        audio_play_actor_sfx2(play, if self.actor.velocity.y < -5.0 { NA_SE_EN_MOFER_CORE_JUMP } else { NA_SE_EN_MOFER_CORE_SMJUMP });
        let pos = self.actor.world_pos;
        let by_tentacle = with_mo(play, tent1, |t| t.fwork[MO_TENT_MAX_STRETCH] > 0.2 && (pos.x - t.actor.world_pos.x).abs() < 30.0 && (pos.z - t.actor.world_pos.z).abs() < 30.0);
        if self.timers[3] != 0 || by_tentacle {
            return;
        }
        self.timers[3] = 8;
        for i in 0..10 {
            let a = play.rand.zero_float(3.14);
            let speed = play.rand.zero_float(0.6) + 1.6;
            let a = f2s(((i as f32 * 0x10000 as f32) / 10.0) + a);
            let vel = Vec3::new(sin_s(a) * speed, play.rand.zero_float(0.3) + 3.0, cos_s(a) * speed);
            let at = Vec3::new(pos.x + vel.x * 3.0, level, pos.z + vel.z * 3.0);
            let scale = play.rand.zero_float(0.075) + 0.15;
            spawn_droplet(&mut st(play).effects, MO_FX_SPLASH, at, vel, scale);
        }
        let at = Vec3::new(pos.x, level, pos.z);
        for (scale, max_scale, alpha) in [(100.0, 800.0, 100), (50.0, 600.0, 70), (0.0, 400.0, 50)] {
            spawn_ripple(&mut st(play).effects, at, scale, max_scale, alpha, DROPLET_LIMIT, MO_FX_SMALL_RIPPLE);
        }
    }

    /// `BossMo_UpdateCore`.
    fn update_core(&mut self, play: &mut PlayState) {
        let me = play.cur_actor;
        let (tent1, tent2) = {
            let s = st(play);
            let first = s.core.is_none();
            s.core = me;
            let tents = (s.tent1, s.tent2);
            if first && let Some(h) = me {
                play.actors.change_category(h, ACTORCAT_BOSS);
            }
            tents
        };
        let mods = with_mo(play, tent1, |t| t.water_level_mod) + with_mo(play, tent2, |t| t.water_level_mod);
        set_water_level(play, f2s(mods + f2s(self.water_level) as f32));
        self.actor.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR;
        self.actor.focus_pos = self.actor.world_pos;
        self.work[MO_TENT_VAR_TIMER] = self.work[MO_TENT_VAR_TIMER].wrapping_add(1);
        for i in [MO_CORE_DMG_FLASH_TIMER, MO_TENT_INVINC_TIMER] {
            if self.work[i] != 0 {
                self.work[i] -= 1;
            }
        }
        self.work[MO_TENT_MOVE_TIMER] = self.work[MO_TENT_MOVE_TIMER].wrapping_add(1);
        for t in self.timers.iter_mut().filter(|t| **t != 0) {
            *t -= 1;
        }
        self.core(play, tent1);
        self.core_collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, ID_CORE, &mut self.core_collider);
        if self.state() != MO_CORE_STUNNED || self.actor.world_pos.y < water_level(play) {
            play.collision_check_set_at(&self.actor, ID_CORE, &mut self.core_collider);
        } else {
            play.collision_check_set_oc(&self.actor, ID_CORE, &mut self.core_collider);
        }
        update_effects(self.cs_state, play);
        if with_player(play, |p| p.actor.parent.is_some()) {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        }
    }

    /// `BossMo_UpdateTent`'s rings: their widths and ripples.
    fn update_rings(&mut self) {
        self.width_index += 1;
        if self.width_index >= 300 {
            self.width_index = 0;
        }
        self.pulse_phase = self.pulse_phase.wrapping_sub(3000);
        self.tent_width[self.width_index as usize] = (sin_s(self.pulse_phase) * self.tent_pulse) + (1.0 + self.tent_pulse);
        let state = self.state();
        for i in 0..RINGS {
            let up = ((self.width_index as i32 - i as i32 * 2) + 300) % 300;
            if state == MO_TENT_DEATH_5 {
                let width = if self.timers[0] != 0 { FLAT_WIDTH[i] } else { DROPLET_WIDTH[i] };
                approach_f(&mut self.tent_scale[i], width, 0.5, 100.0);
            } else if state >= MO_TENT_DEATH_1 {
                let down = ((self.width_index as i32 + i as i32 * 2) + 220) % 300;
                let width = self.tent_width[down as usize] + TENT_WIDTH[i] * TENT_WIDTH[i];
                approach_f(&mut self.tent_scale[i], width, 0.5, 0.3);
            } else {
                let width = self.tent_width[up as usize] * TENT_WIDTH[i];
                if state >= MO_TENT_DEATH_START {
                    self.tent_scale[i] = width;
                } else {
                    approach_f(&mut self.tent_scale[i], width, 0.5, 0.3);
                }
            }
            let phase = f2s((self.work[MO_TENT_VAR_TIMER] as f32 * 12000.0) + (i as f32 * 20000.0));
            self.tent_ripple[i] = sin_s(phase) * self.tent_ripple_size;
        }
        approach_f(&mut self.tent_ripple_size, 0.0, 0.1, 0.005);
        approach_f(&mut self.tent_pulse, 0.2, 0.5, 0.01);
    }

    /// `BossMo_UpdateTent`.
    fn update_tent(&mut self, play: &mut PlayState) {
        let me = play.cur_actor;
        if self.tent2_kill_timer != 0 && me == st(play).tent2 {
            self.tent2_kill_timer += 1;
            self.no_draw = true;
            if self.tent2_kill_timer > 20 {
                self.actor.kill();
                if let Some(h) = me {
                    play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, SFX_VEC_TIP));
                }
                st(play).tent2 = None;
            }
            return;
        }
        // SkinMatrix_Vec3fMtxFMultXYZW(&play->viewProjectionMtxF, ..).
        let tip = play.view_proj * self.tent_pos[40].extend(1.0);
        self.tent_tip_pos = tip.truncate();
        self.actor.projected_w = tip.w;
        with_player(play, |p| {
            approach_s(&mut p.actor.shape_rot.x, 0, 5, 0x3E8);
            approach_s(&mut p.actor.shape_rot.z, 0, 5, 0x3E8);
        });
        self.work[MO_TENT_VAR_TIMER] = self.work[MO_TENT_VAR_TIMER].wrapping_add(1);
        self.sfx_timer = self.sfx_timer.wrapping_add(1);
        self.work[MO_TENT_MOVE_TIMER] = self.work[MO_TENT_MOVE_TIMER].wrapping_add(1);
        self.update_rings();
        self.tentacle(play);
        for t in self.timers.iter_mut().filter(|t| **t != 0) {
            *t -= 1;
        }
        let yaw = self.actor.yaw_towards_player;
        approach_s(&mut self.actor.world_rot.y, yaw, 0xA, 0xC8);
        self.actor.move_forward();
        approach_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.02);
        if near_land(self.actor.world_pos, 40.0) {
            self.actor.world_pos = self.actor.prev_pos;
        }
        let state = self.state();
        if self.work[MO_TENT_VAR_TIMER] % 8 == 0 {
            let scale = if state < MO_TENT_DEATH_START { 400.0 } else { 0.0 };
            let pos = if state >= MO_TENT_DEATH_1 { self.tent_pos[38] } else { self.actor.world_pos };
            spawn_ripple(&mut st(play).effects, pos, scale, scale * 3.0, f2s(self.base_alpha * 0.6666), BOSS_MO_EFFECT_COUNT, MO_FX_BIG_RIPPLE);
        }
        if self.base_bubbles_timer != 0 {
            self.base_bubbles_timer -= 1;
            let ring = if state >= MO_TENT_DEATH_1 && state != MO_TENT_DEATH_3 { 38 } else { 0 };
            if ring == 0 && state < MO_TENT_CUT {
                tip_sfx(play, me, NA_SE_EN_MOFER_CORE_ROLL - SFX_FLAG);
            }
            root_bubble(play, self.tent_pos[ring], me.map(|h| (h, ring as u8)));
        }
        for i in [MO_CORE_DMG_FLASH_TIMER, MO_TENT_INVINC_TIMER] {
            if self.work[i] != 0 {
                self.work[i] -= 1;
            }
        }
        if self.player_hit_timer != 0 {
            self.player_hit_timer -= 1;
        }
        if self.draw_actor {
            self.tent_collision_check(play, me);
            if self.work[MO_TENT_INVINC_TIMER] == 0 && !matches!(self.state(), MO_TENT_GRAB | MO_TENT_SHAKE) && !has_link(play, self.other_tent) && self.cut_index == 0 {
                play.collision_check_set_oc(&self.actor, ID_TENT, &mut self.tent_collider);
                play.collision_check_set_at(&self.actor, ID_TENT, &mut self.tent_collider);
            }
            if self.cut_index == 0 {
                play.collision_check_set_ac(&self.actor, ID_TENT, &mut self.tent_collider);
            }
        }
        for (i, by) in [(MO_TENT_BASE_TEX1_X, 1), (MO_TENT_BASE_TEX1_Y, 1), (MO_TENT_BASE_TEX2_X, -3), (MO_TENT_BASE_TEX2_Y, 1)] {
            self.work[i] = self.work[i].wrapping_add(by);
        }
        approach_zero_f(&mut self.water_level_mod, 0.1, 0.2);
    }

    /// `BossMo_DrawTentacle`'s effects on the game: the rings' places, the focus, where Link is
    /// held, and the spheres (`BossMo_UpdateTentColliders`).
    fn place_rings(&mut self) {
        let rings = tentacle_rings(&self.tent_render_state());
        for (i, (chain, _)) in rings.iter().enumerate() {
            let pos = chain.mult_vec3f(Vec3::ZERO);
            self.tent_pos[i] = pos;
            if i == 36 {
                self.actor.focus_pos = pos;
            }
            if i == 24 {
                let x = if self.player_to_left { 16.0 } else { -16.0 };
                self.grab_pos = chain.mult_vec3f(Vec3::new(x, 13.0, 30.0));
                let mut m = *chain;
                m.rotate_x(-35.0 * PI / 64.0);
                self.grab_rot = m.to_yxz_rot_s(false);
            }
            if i < 38 && i & 1 == 1 {
                let held = self.work[MO_TENT_ACTION_STATE] <= MO_TENT_SHAKE;
                let dim = &mut self.tent_collider.elements[i / 2].dim;
                dim.world_sphere.center = [f2s(pos.x), f2s(pos.y), f2s(pos.z)];
                dim.world_sphere.radius = if held { f2s(dim.model_sphere.radius as f32 * dim.scale) } else { 0 };
            }
        }
    }

    /// The render state of a tentacle (`rs`).
    fn tent_render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        let state = self.state();
        r.values.reserve(rs::T_LEN);
        r.values.extend(self.tent_stretch);
        r.values.extend(self.tent_scale);
        r.values.extend(self.tent_ripple);
        r.values.extend((0..RINGS).map(|i| {
            let index = ((self.width_index as i32 - i as i32 * 2) + 300) % 300;
            if state < MO_TENT_DEATH_START { (((self.tent_width[index as usize] - 1.0 - self.tent_pulse) * 1000.0) / 1000.0) * self.fwork[MO_TENT_MAX_STRETCH] } else { 0.0 }
        }));
        r.values.extend([self.cut_scale, self.base_alpha]);
        r.angles.extend(self.tent_rot.iter().flatten());
        let bubbles_fall = matches!(state, MO_TENT_DEATH_1 | MO_TENT_DEATH_2);
        r.switches = vec![
            (self.draw_actor && !self.no_draw) as u32,
            self.cut_index as u32,
            self.melt_index as u32,
            (self.no_bubbles as i32 + 38).max(0) as u32,
            if bubbles_fall { 4 | (self.work[MO_TENT_MOVE_TIMER] & 3) as u32 } else { 0 },
        ];
        r
    }

    /// What `BossMo_DrawCore` reads, itself, of the tentacle and of the room.
    fn gather_core(&self, play: &mut PlayState) -> (Vec<f32>, Vec<u32>) {
        let tent1 = st(play).tent1;
        let level = water_level(play);
        let (var_timer, water_alpha, lens_tex) = with_mo(play, tent1, |t| (t.work[MO_TENT_VAR_TIMER], t.water_tex_alpha, t.water_tex));
        let (eye, at) = (self.sub_cam.eye, self.sub_cam.at);
        let turn = self.work[MO_TENT_MOVE_TIMER] as f32;
        let values = vec![level, turn, self.work[MO_TENT_VAR_TIMER] as f32, eye.x, eye.y, eye.z, at.x, at.y, at.z];
        let pair = |t: [f32; 4]| [0, 2].map(|i| f2s(t[i]) as u16 as u32 | (f2s(t[i + 1]) as u16 as u32) << 16);
        let mut flags = 0;
        for (on, bit) in [
            (self.draw_actor, rs::DRAWN),
            (self.work[MO_CORE_DMG_FLASH_TIMER] % 2 != 0, rs::FLASH),
            (self.work[MO_CORE_DRAW_SHADOW] != 0, rs::SHADOW),
            (self.sub_cam.id != SUB_CAM_ID_DONE && self.cs_state < MO_INTRO_REVEAL, rs::LENS),
        ] {
            if on {
                flags |= bit;
            }
        }
        let ([w0, w1], [l0, l1]) = (pair(self.water_tex), pair(lens_tex));
        let byte = |f: f32| f as i32 as u8 as u32;
        let alphas = byte(self.base_alpha) | byte(water_alpha) << 8 | byte(self.fwork[MO_CORE_INTRO_WATER_ALPHA]) << 16;
        let mut switches = vec![flags, var_timer as u16 as u32, alphas, w0, w1, l0, l1];
        switches.extend(effect_words(&st(play).effects));
        (values, switches)
    }
}

/// `play->roomCtx.drawParams[0]`.
fn set_room_draw_param(play: &mut PlayState, f: impl FnOnce(i16) -> i16) {
    if let Some(s) = play.scene.as_mut() {
        let v = &mut s.draw.room_draw_params[0];
        *v = f(*v);
    }
}

/// Ten drops thrown up and out: `xz` centred, up `y` over `up`, starting `ahead` times their speed
/// away.
fn splash(play: &mut PlayState, at: Vec3, xz: f32, y: f32, up: f32, ahead: f32) {
    for _ in 0..10 {
        let vel = crate::boss_fd::upward(&mut play.rand, xz, y, up);
        let pos = Vec3::new(at.x + vel.x * ahead, at.y, at.z + vel.z * ahead);
        let scale = play.rand.zero_float(0.08) + 0.13;
        spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, pos, vel, scale);
    }
}

/// The colliders' ids.
const ID_CORE: u8 = 0;
const ID_TENT: u8 = 1;

/// `BossMo_DrawTentacle`'s matrices: each ring's place in the chain, and its own (`segment 0x0C`).
fn tentacle_rings(r: &RenderState) -> Vec<(MtxF, MtxF)> {
    let (v, a, sw) = (&r.values[..], &r.angles[..], &r.switches[..]);
    let (cut, melt) = (sw[rs::T_CUT] as i32, sw[rs::T_MELT] as i32);
    let mut m = MtxF::set_translate(r.pos.x, r.pos.y, r.pos.z);
    m.rotate_y(binang_to_rad_alt(r.rot[1]));
    m.rotate_x(binang_to_rad_alt(r.rot[0]));
    let mut rings = Vec::with_capacity(RINGS);
    for i in 0..RINGS {
        let mut own;
        if i < 2 {
            own = m;
            own.scale(0.0, 0.0, 0.0);
        } else {
            let k = i - 2;
            if i >= 3 {
                m.translate(0.0, v[rs::T_STRETCH + k], 0.0);
                m.rotate_x(binang_to_rad_alt(a[k * 2]));
                m.rotate_z(binang_to_rad_alt(a[k * 2 + 1]));
            }
            own = m;
            let w = v[rs::T_SCALE + k] + v[rs::T_RIPPLE + k];
            own.scale(w * r.scale.x, w * r.scale.y, w * r.scale.z);
            if is_cut(i, cut, melt) {
                let s = v[rs::T_CUT_SCALE];
                own.scale(s, s, s);
            }
        }
        own.rotate_y(v[rs::T_TWIST + i]);
        own.rotate_x(PI / 2.0);
        rings.push((m, own));
    }
    rings
}

/// `!notCut`.
fn is_cut(ring: usize, cut: i32, melt: i32) -> bool {
    ring as i32 >= cut && melt >= ring as i32
}

/// The tentacle's matrices' segment, its parts' list, and its texture's scale (`gSPTexture`).
const SEG_MATRICES: u8 = 0x0C;
const SEG_PARTS: u8 = 0x0E;
const SEG_TEX_SCALE: u8 = 0x09;
/// `texCoordScale`'s middle: `(s16)(Math_SinS(..) * 30.0f) + 350`.
const TEX_COORD_SCALE: u32 = 350;
/// The scrolls': the membrane's, the nucleus', the water's.
const SEG_MEMBRANE: u8 = 0x08;
const SEG_NUCLEUS: u8 = 0x09;
const SEG_WATER: u8 = 0x0D;

const BAKE_TENTACLE: &str = "Boss_Mo/tentacle";
const BAKE_MEMBRANE: &str = "Boss_Mo/core_membrane";
const BAKE_NUCLEUS: &str = "Boss_Mo/core_nucleus";
const BAKE_WATER: &str = "Boss_Mo/water";
const BAKE_SHADOW: &str = "Boss_Mo/shadow";

/// The meshes: the tentacle under its 41 matrices, the core's membrane and nucleus, the water, the
/// core's shadow, and the particles'.
pub fn bakes() -> Vec<MeshBake> {
    let obj = |s: &str| (OBJECT, s.to_string());
    let env = |rgba: u32| (SEG_ENV, BakeSegment::Dynamic(vec![(0xFB00_0000, rgba), (0xDF00_0000, 0)]));
    // gSPMatrix(matrix + i, G_MTX_NOPUSH | G_MTX_LOAD | G_MTX_MODELVIEW), gSPDisplayList(ring i's):
    // sTentDLists, the first of which is never drawn (@bug (game)).
    let mut parts = Dl::default();
    for i in 0..RINGS as u32 {
        parts.0.push((0xDA38_0003, ((SEG_MATRICES as u32) << 24) + i * 0x40));
        parts.display_list(0x0600_0000 | if i == 0 { TENTACLE_BASE_DL } else { TENTACLE_PART_1_DL + if i == 1 { 0 } else { 0x50 + (i - 2) * 0x48 } });
    }
    parts.end();
    let mut texture = Dl::default();
    texture.0.push((0xD700_0002, TEX_COORD_SCALE << 16 | TEX_COORD_SCALE));
    texture.end();
    let mut v = vec![
        mesh(
            BAKE_TENTACLE,
            vec![
                prim_segment(0xFFFF),
                env(0x0064_FFFF),
                (SEG_TEX_SCALE, BakeSegment::Commands(texture.0)),
                (SEG_MATRICES, BakeSegment::Matrices((0..RINGS as u16).collect())),
                (SEG_PARTS, BakeSegment::Commands(parts.0)),
            ],
            vec![SEG_PRIM, SEG_ENV, SEG_TEX_SCALE],
            vec![(SEGMENT_CALL, format!("{SEG_PARTS:x}"))],
        ),
        mesh(BAKE_MEMBRANE, vec![prim_segment(0x8080), (SEG_MEMBRANE, BakeSegment::Dynamic(scroll([0; 4])))], vec![SEG_PRIM], vec![obj("gMorphaCoreMembraneDL")]),
        mesh(
            BAKE_NUCLEUS,
            vec![prim_segment(0x8080), env_segment(0x00DC_FF80), (SEG_NUCLEUS, BakeSegment::Dynamic(scroll([0; 4])))],
            vec![SEG_ENV, SEG_PRIM],
            vec![obj("gMorphaCoreNucleusDL")],
        ),
        mesh(BAKE_WATER, vec![prim_segment(0xFFFF), env(0x0064_FF50), (SEG_WATER, BakeSegment::Dynamic(scroll([0; 4])))], vec![SEG_PRIM, SEG_ENV], vec![obj("gMorphaWaterDL")]),
        shadow_bake(BAKE_SHADOW),
    ];
    v.extend(crate::boss_mo_effects::bakes());
    v
}

/// `gMorphaTentacleBaseDL`, `gMorphaTentaclePart1DL` (`object_mo.xml`); the parts from the second
/// on follow it every 0x48.
const TENTACLE_BASE_DL: u32 = 0x7C00;
const TENTACLE_PART_1_DL: u32 = 0x7D38;

/// `render_state`'s layout.
mod rs {
    use super::RINGS;

    /// A tentacle's `values`: `tentStretch`, `tentScale`, `tentRipple`, each ring's turn about the
    /// tube, `cutScale`, `baseAlpha`. `angles`: `tentRot`'s x and z.
    pub const T_STRETCH: usize = 0;
    pub const T_SCALE: usize = RINGS;
    pub const T_RIPPLE: usize = 2 * RINGS;
    pub const T_TWIST: usize = 3 * RINGS;
    pub const T_CUT_SCALE: usize = 4 * RINGS;
    pub const T_ALPHA: usize = T_CUT_SCALE + 1;
    pub const T_LEN: usize = T_ALPHA + 1;
    /// Its `switches`: drawn, `cutIndex`, `meltIndex`, the rings with a bubble, and how far the
    /// bubbles have fallen (4 set) at the ceiling.
    pub const T_DRAWN: usize = 0;
    pub const T_CUT: usize = 1;
    pub const T_MELT: usize = 2;
    pub const T_BUBBLES: usize = 3;
    pub const T_FALL: usize = 4;

    /// The core's `values`: the water's level, its move and variable timers, the sub camera's eye
    /// and at.
    pub const C_LEVEL: usize = 0;
    pub const C_TURN: usize = 1;
    pub const C_VAR_TIMER: usize = 2;
    pub const C_EYE: usize = 3;
    pub const C_AT: usize = 6;
    pub const C_LEN: usize = 9;
    /// Its `switches`: flags, the tentacle's variable timer, the alphas (the core's, the water's,
    /// the lens'), the water's scroll and the lens'; then the particles.
    pub const C_FLAGS: usize = 0;
    pub const C_TENT_TIMER: usize = 1;
    pub const C_ALPHAS: usize = 2;
    pub const C_WATER: usize = 3;
    pub const C_LENS: usize = 5;
    pub const C_FX: usize = 7;
    pub const DRAWN: u32 = 1;
    pub const FLASH: u32 = 2;
    pub const SHADOW: u32 = 4;
    pub const LENS: u32 = 8;
}

/// A `DrawCmd` of `bake` with its segments' values.
fn cmd(bake: &str, transform: Mat4, segments: SegmentValues) -> DrawCmd {
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments: Some(segments), ..Default::default() } }
}

/// `gMorphaWaterDL` with its scroll and alphas.
fn water_cmd(m: Mat4, tex: &[u32], prim_alpha: u8, env_alpha: u8) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.read(SEG_WATER, &scroll([tex[0] as i16, (tex[0] >> 16) as i16, tex[1] as i16, (tex[1] >> 16) as i16]));
    sv.prim[SEG_PRIM as usize] = Some([200, 255, 255, prim_alpha]);
    sv.env[SEG_ENV as usize] = Some([0, 100, 255, env_alpha]);
    cmd(BAKE_WATER, m, sv)
}

/// `BossMo_DrawTent`.
fn draw_tent(r: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
    if r.values.len() < rs::T_LEN || r.switches[rs::T_DRAWN] == 0 {
        return;
    }
    let (v, sw) = (&r.values[..], &r.switches[..]);
    let rings = tentacle_rings(r);
    let alpha = v[rs::T_ALPHA];
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some([200, 255, 255, ((alpha * 12.0) / 10.0) as i32 as u8]);
    sv.env[SEG_ENV as usize] = Some([0, 100, 255, alpha as i32 as u8]);
    let mut c = cmd(BAKE_TENTACLE, Mat4::IDENTITY, sv);
    c.bones = rings.iter().map(|(_, own)| own.to_mat4()).collect();
    out.xlu.push(c);
    // The bubbles in it, still from frame to frame but for the turns of the rings.
    let mut rand = DrawRand::new();
    let prim = [255, 255, 255, (alpha * 1.5) as i32 as u8];
    let (cut, melt) = (sw[rs::T_CUT] as i32, sw[rs::T_MELT] as i32);
    let size = r.scale.x;
    for (i, (chain, _)) in rings.iter().enumerate().skip(2) {
        if is_cut(i, cut, melt) || i as u32 >= sw[rs::T_BUBBLES] {
            continue;
        }
        let (fall, s) = if sw[rs::T_FALL] & 4 != 0 {
            ((sw[rs::T_FALL] & 3) as f32 * -15.0, ((0.18 + rand.zero_one() * 0.1) * size) * 100.0)
        } else {
            (0.0, (((rand.zero_one() * 0.08) + 0.08) * size) * 100.0)
        };
        let w = v[rs::T_SCALE + i - 2];
        let mut m = *chain;
        let x = ((rand.zero_one() - 0.5) * 10.0) * w;
        let y = ((rand.zero_one() - 0.5) * 3.0) + fall;
        let z = ((rand.zero_one() - 0.5) * 10.0) * w;
        m.translate(x, y, z);
        let m = oot_game::draw::replace_rotation(m.to_mat4(), view.billboard) * Mat4::from_scale(Vec3::new(s, s, 1.0));
        out.opa.push(prim_cmd(BAKE_BUBBLE, m, prim));
    }
}

/// `BossMo_DrawCore`.
fn draw_core(r: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
    let (v, sw) = (&r.values[..], &r.switches[..]);
    if v.len() < rs::C_LEN || sw.len() < rs::C_FX {
        return;
    }
    let (level, flags) = (v[rs::C_LEVEL], sw[rs::C_FLAGS]);
    let [_, lens_alpha, water_alpha, alpha] = sw[rs::C_ALPHAS].to_be_bytes();
    // BossMo_DrawWater: after what's under it, before what's over it.
    let surface = water_cmd(Mat4::from_translation(Vec3::new(0.0, level, 0.0)) * Mat4::from_scale(Vec3::new(0.5, 1.0, 0.5)), &sw[rs::C_WATER..], water_alpha, 80);
    if r.pos.y > level {
        out.xlu.push(surface.clone());
    }
    if flags & rs::DRAWN != 0 {
        let mut m = MtxF::set_translate_rotate_yxz(r.pos.x, r.pos.y, r.pos.z, r.rot);
        m.scale(r.scale.x, r.scale.y, r.scale.z);
        m.rotate_x(v[rs::C_TURN] * 0.5);
        m.rotate_z(v[rs::C_TURN] * 0.8);
        let t = sw[rs::C_TENT_TIMER] as u16 as i16 as i32;
        let mut sv = SegmentValues::default();
        sv.read(SEG_MEMBRANE, &scroll([t * 3, t * 3, t * -3, t * -3].map(|x| x as i16)));
        sv.prim[SEG_PRIM as usize] = Some([255, 255, 255, alpha]);
        out.xlu.push(cmd(BAKE_MEMBRANE, m.to_mat4(), sv));
        let mut sv = SegmentValues::default();
        sv.read(SEG_NUCLEUS, &scroll([t * 5, 0, 0, t * -10].map(|x| x as i16)));
        sv.prim[SEG_PRIM as usize] = Some(if flags & rs::FLASH != 0 { [255, 60, 0, 255] } else { [255; 4] });
        out.xlu.push(cmd(BAKE_NUCLEUS, m.to_mat4(), sv));
        let under = r.pos.y < level;
        if (flags & rs::SHADOW != 0 && r.pos.y >= 0.0) || under {
            let (ground, alpha) = if under { (-280.0, 100) } else { (0.0, 160) };
            let m = Mat4::from_translation(Vec3::new(r.pos.x, ground, r.pos.z)) * Mat4::from_scale(Vec3::new(0.23, 1.0, 0.23));
            out.xlu.push(prim_cmd(BAKE_SHADOW, m, [0, 0, 0, alpha]));
        }
    }
    if r.pos.y < level {
        out.xlu.push(surface);
    }
    if flags & rs::LENS != 0 {
        let vec3 = |i: usize| Vec3::new(v[i], v[i + 1], v[i + 2]);
        let m = lens_matrix(vec3(rs::C_EYE), vec3(rs::C_AT), v[rs::C_VAR_TIMER]);
        out.xlu.push(water_cmd(m, &sw[rs::C_LENS..], lens_alpha, lens_alpha));
    }
    draw_effects(&sw[rs::C_FX..], view, out);
}

/// The water over the intro's lens: 10 ahead of the eye, facing it, its stretch slowly turning.
fn lens_matrix(eye: Vec3, at: Vec3, t: f32) -> Mat4 {
    let d = at - eye;
    let yaw = d.x.atan2(d.z);
    let pitch = -d.y.atan2(d.x.hypot(d.z));
    let mut r = MtxF::IDENTITY;
    r.rotate_y(yaw);
    r.rotate_x(pitch);
    let pos = r.mult_vec3f(Vec3::new(0.0, 0.0, 10.0)) + eye;
    let mut m = MtxF::set_translate(pos.x, pos.y, pos.z);
    m.rotate_y(yaw);
    m.rotate_x(pitch);
    m.rotate_z(-(0.01 * t));
    m.rotate_z(0.1 * t);
    m.scale(0.825, 1.175, 0.825);
    m.rotate_z(-(t * 0.1));
    m.rotate_x(PI / 2.0);
    m.scale(0.05, 1.0, 0.05);
    m.to_mat4()
}

impl ActorImpl for BossMo {
    actor_base!();

    /// `BossMo_UpdateCore`, `BossMo_UpdateTent`.
    fn update(&mut self, play: &mut PlayState) {
        if self.is_core { self.update_core(play) } else { self.update_tent(play) }
    }

    /// `BossMo_Destroy`; then, the last instance gone, the overlay's unload (`Actor_FreeOverlay`):
    /// its statics come back zeroed with its next load.
    fn destroy(&mut self, play: &mut PlayState) {
        let others = play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_MO));
        if !others {
            play.overlay_statics.remove(&ACTOR_BOSS_MO);
        }
    }

    /// The draws' effects on the game (`BossMo_DrawTentacle`), and what the core's reads.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        if self.is_core {
            self.core_drawn = self.gather_core(play);
        } else if self.draw_actor && !self.no_draw {
            self.place_rings();
        }
    }

    fn has_draw(&self) -> bool {
        !self.no_draw
    }

    /// `tentTipPos`, `sAudioZeroVec`.
    fn sfx_pos(&self, i: u8) -> Vec3 {
        if i == SFX_VEC_TIP { self.tent_tip_pos } else { Vec3::ZERO }
    }

    fn render_state(&self) -> RenderState {
        if !self.is_core {
            return self.tent_render_state();
        }
        let mut r = RenderState::of(&self.actor);
        (r.values, r.switches) = self.core_drawn.clone();
        r
    }

    /// `BossMo_DrawCore`, `BossMo_DrawTent`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if self.is_core { draw_core(rs, view, out) } else { draw_tent(rs, view, out) }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        Some(if id == ID_CORE { ColliderMut::Cylinder(&mut self.core_collider) } else { ColliderMut::JntSph(&mut self.tent_collider) })
    }
}
