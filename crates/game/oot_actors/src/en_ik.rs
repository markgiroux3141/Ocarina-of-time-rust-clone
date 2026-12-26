//! `En_Ik` (`ovl_En_Ik/z_en_ik.c`): the Iron Knuckle, and Nabooru possessed as one.
//!
//! - **On his throne** (`EnIk_StandUp`): the silver one sits, the black and white stand, until hit;
//!   then to the mini-boss music he gets up and walks at Link (`EnIk_WalkOrRun`, 0.9 a frame).
//! - **Attacks** within 100: a chop into the ground (`EnIk_VerticalAttack`, the axe stuck,
//!   `EnIk_PullOutAxe`), two swings (`EnIk_DoubleHorizontalAttack`), or one with Link behind him for
//!   40 frames (`EnIk_SingleHorizontalAttack`). The axe takes 4 hearts (`Play_DamagePlayer` -64) and
//!   throws Link back. `Bg_Jya_Ironobj`'s pillars and throne in his way he swings at.
//! - **30 health** (Nabooru 50). Arrows and the like only spark on the armour, as do nuts, the
//!   boomerang and the hookshot. At 10 the armour comes off (`BodyBreak`, two `En_Part`s): from then
//!   he runs (2.5), turns on Link as he strikes, blocks with the axe (`EnIk_StopAndBlock`) and flinches
//!   (`EnIk_ReactToAttack`). Dead, he burns away (`EnIk_Die`), drops from table 11 and sets his switch.
//! - **Nabooru** (type 0): a boss, played by cutscene cues first (channel 4, `EnIk_UpdateCutscene`: sat,
//!   up, the axe called from smoke) unless EVENTCHKINF_3B says she's been fought; she blocks from
//!   the start and never loses the armour. At 10 health `gSpiritBossNabooruKnuckleDefeatCs` starts: she
//!   falls to her knees and her armour drops, the pieces being `Demo_Ik`'s and the woman inside `En_Nb`'s.
//!
//! The whole overlay is ported but the two lines nothing
//! reads. The three draws are bakes of `gIronKnuckleSkel` (`gIronKnuckleDefeatSkel`) by type, the prim
//! and env of `EnIk_SetPrimEnvColors` on segments 8 to 10, the limbs `EnIk_OverrideLimbDraw*` takes away
//! NULL; the translucent marks (`EnIk_PostLimbDraw*`) their own bakes.
//!
//! `@bug (game)`s kept: `EnIk_WalkOrRun` starts a swing and still counts `unk_300`, the swing's
//! phase, as its own timer (so the swing starts 40 in); both branches of `EnIk_Idle`'s second test are
//! the same; an `unk_300` never set up turns to -1 and takes 65535 frames before the attack behind;
//! `EnIk_SingleHorizontalAttack` always turns the same way.
//!
//! Placed by the original in the Spirit Temple (`jyasinzou`: silver in rooms 10, 0x1901, and 20, 0x1A01) and
//! its boss's (`jyasinboss` room 1: Nabooru, 0x0500). The black and white ones it has no placement for.
//!
//! Params: `type` bits 0 to 7 (0 Nabooru, 1 silver, 2 black, 3 white); `switchFlag` bits 8 to 15
//! (0xFF: none, and he's gone once his room is cleared): set, he isn't there; he sets it dying,
//! Nabooru as she's beaten. (0 isn't looked at by `EnIk_Init`, but is just after by `EnIk_InitImpl`.)
//! Flags: reads and sets the switch; reads the room's clear flag (`switchFlag` 0xFF, types 1 to 3); type 0
//! reads and sets EVENTCHKINF_3B (fought: no scene) and EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE (gone).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_BOSS, ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, ActorProfile, actor_find_nearby, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2,
    enemy_start_finishing_blow, func_800354b4,
};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_LAST_DAMAGE, NA_SE_EN_NUTS_CUTBODY, NA_SE_IT_SHIELD_REFLECT_SW, SfxPos};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::effect::EffectInit;
use oot_game::effect::blure::{EffectBlureInit, EffectBlureInit1};
use oot_game::event_chk_inf;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use crate::en_item00::item_drop_collectible_random;
use crate::en_part::{BODYBREAK_OBJECT_SLOT_DEFAULT, BODYBREAK_STATUS_FINISHED, BodyBreak, DList};
use crate::en_zf::NA_BGM_MINI_BOSS;
use crate::obj_roomtimer::actor_change_category;
use crate::player::{Player, play_damage_player};

/// `ACTOR_EN_IK` (`actor_table.h`: 0x0113).
pub const ACTOR_EN_IK: i16 = 0x0113;
/// `OBJECT_IK`.
pub const OBJECT: &str = "object_ik";
const SKEL: &str = "gIronKnuckleSkel";
const DEFEAT_SKEL: &str = "gIronKnuckleDefeatSkel";

/// `En_Ik_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_IK, name: "En_Ik", category: ACTORCAT_BOSS, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `IK_GET_ARMOR_TYPE`: `PARAMS_GET_U(params, 0, 8)`.
pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[(0, "IK_TYPE_NABOORU"), (1, "IK_TYPE_SILVER"), (2, "IK_TYPE_BLACK"), (3, "IK_TYPE_WHITE")]),
    "Nabooru, with her scenes, or a plain Iron Knuckle by his armour (the silver one sits)",
);
/// `IK_GET_SWITCH_FLAG`: `PARAMS_GET_U(params, 8, 8)`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set as he dies; set, he isn't there (0xFF: none, the room's clear flag instead)");

/// En_Ik's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("beaten"),
        FlagUse::new(Flag::Clear).reads().note("types 1 to 3 with switchFlag 0xFF: he isn't there"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_3B)).reads().sets().note("type 0: fought, so no scene first"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE)).reads().sets().note("type 0: beaten, she isn't there"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0634).cond("C-Up while it's targeted").note("Navi: an Iron Knuckle: something's strange"),
        TextLine::new(0x0635).cond("C-Up while it's targeted").note("Navi: an Iron Knuckle: its axe"),
    ],
};

/// `EnIkType`.
pub const IK_TYPE_NABOORU: i16 = 0;
pub const IK_TYPE_SILVER: i16 = 1;
pub const IK_TYPE_BLACK: i16 = 2;
pub const IK_TYPE_WHITE: i16 = 3;

/// `EVENTCHKINF_3B` (`save.h`): Nabooru's fight begun.
pub const EVENTCHKINF_3B: u16 = 0x3B;
/// `EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE` (0x3C).
pub const EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE: u16 = 0x3C;
/// `ACTOR_BG_JYA_IRONOBJ` (`actor_table.h`: 0x0169): the pillars and the throne he breaks.
pub const ACTOR_BG_JYA_IRONOBJ: i16 = 0x0169;
/// `NAVI_ENEMY_IRON_KNUCKLE_NABOORU`, `NAVI_ENEMY_IRON_KNUCKLE` (`actor.h`).
pub const NAVI_ENEMY_IRON_KNUCKLE_NABOORU: u8 = 0x34;
pub const NAVI_ENEMY_IRON_KNUCKLE: u8 = 0x35;

/// `EnIkDamageReaction`.
pub const EN_IK_DMG_REACT_NONE: u8 = 0x0;
pub const EN_IK_DMG_REACT_ELEMENTAL_MAGIC: u8 = 0x6;
pub const EN_IK_DMG_REACT_SPARKS_NO_DMG: u8 = 0xD;
pub const EN_IK_DMG_REACT_PROJECTILE: u8 = 0xE;
pub const EN_IK_DMG_REACT_DAMAGE: u8 = 0xF;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_TWINROBA_TRANSFORM` (0x390D): the axe called.
pub const NA_SE_EN_TWINROBA_TRANSFORM: u16 = 0x390D;
/// `NA_SE_EN_IRONNACK_*`.
pub const NA_SE_EN_IRONNACK_WALK: u16 = 0x3928;
pub const NA_SE_EN_IRONNACK_SWING_AXE: u16 = 0x3929;
pub const NA_SE_EN_IRONNACK_ARMOR_DEMO: u16 = 0x392A;
pub const NA_SE_EN_IRONNACK_STAGGER_DEMO: u16 = 0x392B;
pub const NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO: u16 = 0x392C;
pub const NA_SE_EN_IRONNACK_WAVE_DEMO: u16 = 0x3938;
pub const NA_SE_EN_IRONNACK_FINGER_DEMO: u16 = 0x3939;
pub const NA_SE_EN_IRONNACK_ARMOR_HIT: u16 = 0x393A;
pub const NA_SE_EN_IRONNACK_HIT_GND: u16 = 0x39AE;
pub const NA_SE_EN_IRONNACK_DAMAGE: u16 = 0x39BE;
pub const NA_SE_EN_IRONNACK_DASH: u16 = 0x39BF;
pub const NA_SE_EN_IRONNACK_DEAD: u16 = 0x39C0;
pub const NA_SE_EN_IRONNACK_PULLOUT: u16 = 0x39C1;
pub const NA_SE_EN_IRONNACK_WAKEUP: u16 = 0x39C2;

/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_11, false)`.
const DROP_TABLE_11: i16 = 11 << 4;

/// `IronKnuckleLimb` (1-based).
pub const IRON_KNUCKLE_LIMB_HELMET_ARMOR: usize = 0x0C;
pub const IRON_KNUCKLE_LIMB_HEAD: usize = 0x0D;
pub const IRON_KNUCKLE_LIMB_AXE: usize = 0x11;
pub const IRON_KNUCKLE_LIMB_UPPER_LEFT_PAULDRON: usize = 0x16;
pub const IRON_KNUCKLE_LIMB_UPPER_RIGHT_PAULDRON: usize = 0x18;
pub const IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT: usize = 0x1A;
pub const IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK: usize = 0x1B;
pub const IRON_KNUCKLE_LIMB_TORSO: usize = 0x1C;
pub const IRON_KNUCKLE_LIMB_WAIST: usize = 0x1D;
pub const IRON_KNUCKLE_LIMB_MAX: usize = 0x1E;
/// `IRON_KNUCKLE_DEFEAT_LIMB_HELMET_ARMOR`: `gIronKnuckleDefeatSkel` has the head and helmet swapped.
pub const IRON_KNUCKLE_DEFEAT_LIMB_HELMET_ARMOR: usize = 0x0D;

/// The chest armour's lists (limbs 0x1A and 0x1B of `gIronKnuckleSkel`): what a body break throws off.
pub const CHEST_ARMOR_FRONT_DL: &str = "object_ik_DL_0151F0";
pub const CHEST_ARMOR_BACK_DL: &str = "object_ik_DL_015380";

/// `sCylinderInit`: hit by Player (0xFFCFFFFF), hookable; 25 by 80.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 80, y_shift: 0, pos: [0, 0, 0] },
};

const TRIS_INFO: ColliderElementInit = ColliderElementInit {
    elem_material: ELEM_MATERIAL_UNK2,
    at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
    ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFC3_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
    at_elem_flags: ATELEM_NONE,
    ac_elem_flags: ACELEM_ON | ACELEM_NO_AT_INFO,
    oc_elem_flags: OCELEM_NONE,
};
/// `sTrisInit`, `sTrisElementsInit`: the axe held up, metal and hard (0xFFC3FFFF).
const TRIS_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_TRIS };
const TRIS_ELEMENTS_INIT: [ColliderTrisElementInit; 2] = [
    ColliderTrisElementInit { info: TRIS_INFO, vtx: [Vec3::new(-10.0, 14.0, 2.0), Vec3::new(-10.0, -6.0, 2.0), Vec3::new(9.0, 14.0, 2.0)] },
    ColliderTrisElementInit { info: TRIS_INFO, vtx: [Vec3::new(-10.0, -6.0, 2.0), Vec3::new(9.0, -6.0, 2.0), Vec3::new(9.0, 14.0, 2.0)] },
];

/// `sQuadInit`: the axe, unblockable (0x20000000), 0x40.
const QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x40 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL | ATELEM_UNK7,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// The colliders' ids (`collider_mut`).
pub const COL_BODY: u8 = 0;
pub const COL_AXE: u8 = 1;
pub const COL_SHIELD: u8 = 2;

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, EN_IK_DMG_REACT_SPARKS_NO_DMG),   // Deku nut
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Deku stick
        dmg_entry(1, EN_IK_DMG_REACT_PROJECTILE),      // Slingshot
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Explosive
        dmg_entry(0, EN_IK_DMG_REACT_SPARKS_NO_DMG),   // Boomerang
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Normal arrow
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Hammer swing
        dmg_entry(0, EN_IK_DMG_REACT_SPARKS_NO_DMG),   // Hookshot
        dmg_entry(1, EN_IK_DMG_REACT_DAMAGE),          // Kokiri sword
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Master sword
        dmg_entry(4, EN_IK_DMG_REACT_DAMAGE),          // Giant's Knife
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Fire arrow
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Ice arrow
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Light arrow
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Unk arrow 1
        dmg_entry(2, EN_IK_DMG_REACT_PROJECTILE),      // Unk arrow 2
        dmg_entry(15, EN_IK_DMG_REACT_PROJECTILE),     // Unk arrow 3
        dmg_entry(0, EN_IK_DMG_REACT_ELEMENTAL_MAGIC), // Fire magic
        dmg_entry(0, EN_IK_DMG_REACT_ELEMENTAL_MAGIC), // Ice magic
        dmg_entry(0, EN_IK_DMG_REACT_ELEMENTAL_MAGIC), // Light magic
        dmg_entry(0, EN_IK_DMG_REACT_NONE),            // Shield
        dmg_entry(0, EN_IK_DMG_REACT_NONE),            // Mirror Ray
        dmg_entry(1, EN_IK_DMG_REACT_DAMAGE),          // Kokiri spin
        dmg_entry(4, EN_IK_DMG_REACT_DAMAGE),          // Giant spin
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Master spin
        dmg_entry(2, EN_IK_DMG_REACT_DAMAGE),          // Kokiri jump
        dmg_entry(8, EN_IK_DMG_REACT_DAMAGE),          // Giant jump
        dmg_entry(4, EN_IK_DMG_REACT_DAMAGE),          // Master jump
        dmg_entry(10, EN_IK_DMG_REACT_DAMAGE),         // Unknown 1
        dmg_entry(0, EN_IK_DMG_REACT_NONE),            // Unblockable
        dmg_entry(4, EN_IK_DMG_REACT_DAMAGE),          // Hammer jump
        dmg_entry(0, EN_IK_DMG_REACT_NONE),            // Unknown 2
    ],
};

/// `D_80A7847C`: the axe's quad (its corners 1, 0, 3 and 2) and trail, on its limb.
const D_80A7847C: [Vec3; 4] = [Vec3::new(800.0, -200.0, -5200.0), Vec3::ZERO, Vec3::new(-200.0, -2200.0, -200.0), Vec3::new(-6000.0, 2000.0, -3000.0)];
/// `D_80A784AC`, `D_80A784D0`: the blocking axe's triangles.
const SHIELD_TRIS: [[Vec3; 3]; 2] = [
    [Vec3::new(-3000.0, -700.0, -5000.0), Vec3::new(-3000.0, -700.0, 2000.0), Vec3::new(4000.0, -700.0, 2000.0)],
    [Vec3::new(4000.0, -700.0, 2000.0), Vec3::new(4000.0, -700.0, -5000.0), Vec3::new(-3000.0, -700.0, -5000.0)],
];
/// `sAxeSmokeEffectData`: the smoke Nabooru's axe comes out of, about her hand.
const AXE_SMOKE_EFFECT_DATA: [Vec3; 20] = [
    Vec3::new(1000.0, -1000.0, 1000.0),
    Vec3::new(0.0, -1000.0, 0.0),
    Vec3::new(-1000.0, -5000.0, -4000.0),
    Vec3::new(1000.0, -5000.0, -3000.0),
    Vec3::new(-1000.0, 1000.0, -6000.0),
    Vec3::new(-1000.0, 3000.0, -5000.0),
    Vec3::new(-800.0, 1000.0, -3000.0),
    Vec3::new(0.0, -4000.0, -2000.0),
    Vec3::new(-1000.0, -2000.0, -6000.0),
    Vec3::new(1000.0, -3000.0, 0.0),
    Vec3::new(2000.0, -2000.0, -4000.0),
    Vec3::new(-1000.0, 0.0, -6000.0),
    Vec3::new(1000.0, -2000.0, -2000.0),
    Vec3::new(0.0, -2000.0, 2100.0),
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(1000.0, -1000.0, -6000.0),
    Vec3::new(2000.0, 0.0, -3000.0),
    Vec3::new(-1000.0, -1000.0, -4000.0),
    Vec3::new(900.0, -800.0, 2700.0),
    Vec3::new(720.0, 900.0, 2500.0),
];

/// The armour's colours by type (`EnIk_DrawEnemy`), prim and env on segments 8, 9 and 10.
const COLORS: [[([u8; 3], [u8; 3]); 3]; 4] = [
    [([245, 225, 155], [30, 30, 0]), ([255, 40, 0], [40, 0, 0]), ([255, 255, 255], [20, 40, 30])],
    [([245, 255, 205], [30, 35, 0]), ([185, 135, 25], [20, 20, 0]), ([255, 255, 255], [30, 40, 20])],
    [([55, 65, 55], [0, 0, 0]), ([205, 165, 75], [25, 20, 0]), ([205, 165, 75], [25, 20, 0])],
    [([255, 255, 255], [180, 180, 180]), ([225, 205, 115], [25, 20, 0]), ([225, 205, 115], [25, 20, 0])],
];

/// `EnIk_SetPrimEnvColors`' lists of `ty` on segments 8 to 10 (`Demo_Ik`'s and `En_Part`'s are the same).
pub(crate) fn color_segments(ty: usize) -> Vec<(u8, BakeSegment)> {
    let word = |[r, g, b]: [u8; 3]| u32::from_be_bytes([r, g, b, 255]);
    COLORS[ty].iter().zip(0x08..).map(|(&(prim, env), seg)| (seg, BakeSegment::Commands(vec![(0xE700_0000, 0), (0xFA00_0000, word(prim)), (0xFB00_0000, word(env)), (0xDF00_0000, 0)]))).collect()
}

/// The translucent marks of the helmet, the shoulders and the chest.
pub(crate) const HELMET_MARKING_DL: &str = "gIronKnuckleHelmetMarkingDL";
pub(crate) const NABOORU_HELMET_MARKING_DL: &str = "object_ik_DL_016D88";
pub(crate) const LEFT_PAULDRON_MARKING_DL: &str = "object_ik_DL_016F88";
pub(crate) const RIGHT_PAULDRON_MARKING_DL: &str = "object_ik_DL_016EE8";
pub(crate) const CHEST_MARKING_DL: &str = "gIronKnuckleArmorRivetAndSymbolDL";
pub(crate) const BACK_MARKING_DL: &str = "object_ik_DL_016CD8";

/// A mark's bake.
pub(crate) fn marking_bake_name(symbol: &str) -> String {
    format!("En_Ik/marking/{symbol}")
}

pub(crate) fn marking_bake(symbol: &str) -> MeshBake {
    MeshBake { name: marking_bake_name(symbol), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::DLists(vec![(OBJECT.into(), symbol.into())]) }
}

/// `EnIk_DrawEnemy`'s body of type `ty`, whole or with the armour broken.
pub fn enemy_bake_name(ty: usize, broken: bool) -> String {
    format!("En_Ik/{}{ty}", if broken { "broken" } else { "armor" })
}

/// `EnIk_CsDrawIntro`'s body, with the axe or before it comes.
pub fn intro_bake_name(axe: bool) -> String {
    format!("En_Ik/intro{}", if axe { "_axe" } else { "" })
}

/// `EnIk_CsDrawDefeat`'s body, with the helmet and chest or once they've gone (frame 30).
pub fn defeat_bake_name(armor_off: bool) -> String {
    format!("En_Ik/defeat{}", if armor_off { "_off" } else { "" })
}

/// The meshes the three draws draw.
pub fn bakes() -> Vec<MeshBake> {
    let limb = |limb: usize, symbol: &str| LimbOverride { limb: (limb - 1) as u8, file: OBJECT.into(), symbol: symbol.into() };
    let body = |name: String, ty: usize, skel: &str, limbs: Vec<LimbOverride>| MeshBake {
        name,
        object: OBJECT.into(),
        segments: color_segments(ty),
        prelude: Vec::new(),
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: skel.into(), limbs },
    };
    let mut v = Vec::new();
    // EnIk_OverrideLimbDrawEnemy.
    for ty in 0..COLORS.len() {
        for broken in [false, true] {
            let mut limbs = Vec::new();
            if ty != IK_TYPE_NABOORU as usize {
                limbs.push(limb(IRON_KNUCKLE_LIMB_HELMET_ARMOR, "gIronKnuckleHelmetDL"));
                limbs.push(limb(IRON_KNUCKLE_LIMB_HEAD, "gIronKnuckleGerudoHeadDL"));
            } else if broken {
                // (Nabooru's never breaks.)
                continue;
            }
            limbs.extend(if broken { [IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT, IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK] } else { [IRON_KNUCKLE_LIMB_TORSO, IRON_KNUCKLE_LIMB_WAIST] }.map(|l| limb(l, "")));
            v.push(body(enemy_bake_name(ty, broken), ty, SKEL, limbs));
        }
    }
    // EnIk_OverrideLimbDrawIntro.
    v.push(body(intro_bake_name(false), 0, SKEL, vec![limb(IRON_KNUCKLE_LIMB_AXE, ""), limb(IRON_KNUCKLE_LIMB_WAIST, "")]));
    v.push(body(intro_bake_name(true), 0, SKEL, vec![limb(IRON_KNUCKLE_LIMB_WAIST, "")]));
    // EnIk_OverrideLimbDrawDefeat.
    v.push(body(defeat_bake_name(false), 0, DEFEAT_SKEL, Vec::new()));
    let off = [IRON_KNUCKLE_DEFEAT_LIMB_HELMET_ARMOR, IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT, IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK];
    v.push(body(defeat_bake_name(true), 0, DEFEAT_SKEL, off.map(|l| limb(l, "")).to_vec()));
    v.extend([HELMET_MARKING_DL, NABOORU_HELMET_MARKING_DL, LEFT_PAULDRON_MARKING_DL, RIGHT_PAULDRON_MARKING_DL, CHEST_MARKING_DL, BACK_MARKING_DL].map(marking_bake));
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    StandUp,
    Idle,
    WalkOrRun,
    VerticalAttack,
    PullOutAxe,
    DoubleHorizontalAttack,
    RecoverFromHorizontalAttack,
    SingleHorizontalAttack,
    StopAndBlock,
    ReactToAttack,
    Die,
}

/// `EnIkCsAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsAction {
    Action0,
    Action1,
    Action2,
    Action3,
    Action4,
    Action5,
}

/// `EnIkCsDrawMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsDrawMode {
    Nothing,
    Intro,
    Defeat,
}

/// The draws, in the render state's first switch.
const DRAW_NOTHING: u32 = 0;
const DRAW_ENEMY: u32 = 1;
const DRAW_INTRO: u32 = 2;
const DRAW_DEFEAT: u32 = 3;

struct Anims {
    vertical_attack: Anim,
    recover_from_vertical_attack: Anim,
    axe_stuck: Anim,
    horizontal_attack: Anim,
    recover_from_horizontal_attack: Anim,
    back_hit: Anim,
    block: Anim,
    death: Anim,
    front_hit: Anim,
    run: Anim,
    nabooru_summon_axe: Anim,
    stand_up: Anim,
    idle: Anim,
    walk: Anim,
    nabooru_death: Anim,
}

impl Anims {
    fn load(a: &oot_game::play_scene::GameAssets) -> anyhow::Result<Anims> {
        let get = |s: &str| a.animation(OBJECT, s);
        Ok(Anims {
            vertical_attack: get("gIronKnuckleVerticalAttackAnim")?,
            recover_from_vertical_attack: get("gIronKnuckleRecoverFromVerticalAttackAnim")?,
            axe_stuck: get("gIronKnuckleAxeStuckAnim")?,
            horizontal_attack: get("gIronKnuckleHorizontalAttackAnim")?,
            recover_from_horizontal_attack: get("gIronKnuckleRecoverFromHorizontalAttackAnim")?,
            back_hit: get("gIronKnuckleBackHitAnim")?,
            block: get("gIronKnuckleBlockAnim")?,
            death: get("gIronKnuckleDeathAnim")?,
            front_hit: get("gIronKnuckleFrontHitAnim")?,
            run: get("gIronKnuckleRunAnim")?,
            nabooru_summon_axe: get("gIronKnuckleNabooruSummonAxeAnim")?,
            stand_up: get("gIronKnuckleStandUpAnim")?,
            idle: get("object_ik_Anim_00DD50")?,
            walk: get("gIronKnuckleWalkAnim")?,
            nabooru_death: get("gIronKnuckleNabooruDeathAnim")?,
        })
    }
}

/// `ABS` of an s16 in an expression (an `int`: -0x8000 is 0x8000).
fn abs_i(v: i16) -> i32 {
    (v as i32).abs()
}

// shared: Math_StepUntilS (z_lib.c)
/// `Math_StepUntilS`: `value` by `step`, one way, until it reaches or passes `limit`.
fn step_until_s(value: &mut i16, limit: i16, step: i16) -> bool {
    let orig = *value;
    *value = value.wrapping_add(step);
    if (*value as i32 - limit as i32).wrapping_mul(orig as i32 - limit as i32) <= 0 {
        *value = limit;
        return true;
    }
    false
}

/// `CollisionCheck_SpawnShieldParticles`.
fn spawn_shield_particles(play: &mut PlayState, pos: Vec3) {
    play.collision_check_hit_fx(vec![HitFx::ShieldParticlesMetal(pos)]);
}

/// `CollisionCheck_SpawnShieldParticlesMetal` (`func_8003424C`).
fn spawn_shield_particles_metal(play: &mut PlayState, pos: Vec3) {
    play.collision_check_hit_fx(vec![HitFx::ShieldParticlesMetal(pos), HitFx::Sfx(NA_SE_IT_SHIELD_REFLECT_SW, SfxPos::Default)]);
}

/// `EnIk_GetCue` (and `DemoIk_GetCue`).
pub(crate) fn get_cue(play: &PlayState, cue_channel: usize) -> Option<CsCmdActorCue> {
    if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions.get(cue_channel).copied().flatten() } else { None }
}

/// `EnIk_SetStartPosRotFromCue` (and `DemoIk_MoveToStartPos`).
pub(crate) fn set_start_pos_rot_from_cue(actor: &mut Actor, play: &PlayState, cue_channel: usize) {
    if let Some(cue) = get_cue(play, cue_channel) {
        actor.world_pos = Vec3::new(cue.start_pos.x as f32, cue.start_pos.y as f32, cue.start_pos.z as f32);
        actor.world_rot.y = cue.rot[1];
        actor.shape_rot.y = cue.rot[1];
    }
}

pub struct EnIk {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    /// `gIronKnuckleSkel` or, from the defeat's scene on, `gIronKnuckleDefeatSkel`.
    skeleton: Arc<Skeleton>,
    defeat_skeleton: Arc<Skeleton>,
    anims: Anims,
    /// `unk_2F8`: 0 hit, 1 the single swing, 2 dying, 3 on the throne, 4 idle, 5 walking, 6 attacking,
    /// 7 the axe stuck, 8 recovering, 9 blocking.
    pub unk_2f8: u8,
    pub animation_timer: u8,
    /// `drawArmorFlag`: `armorStatusFlag` a frame late.
    pub draw_armor_flag: bool,
    /// `armorStatusFlag & ARMOR_BROKEN`.
    pub armor_status_flag: bool,
    pub is_breaking_prop: bool,
    pub damage_reaction: u8,
    /// `unk_2FE`: 1 the axe hurting (and trailing), 0 done, -1 the trail ended.
    pub unk_2fe: i8,
    /// `unk_2FF`: which attack (`Bg_Jya_Ironobj` reads it).
    pub unk_2ff: i8,
    pub unk_300: i16,
    pub switch_flag: i32,
    pub action: Action,
    pub body_break: BodyBreak,
    pub body_collider: ColliderCylinder,
    pub axe_collider: ColliderQuad,
    pub shield_collider: ColliderTris,
    pub blure_idx: Option<usize>,
    /// `actor.update == EnIk_UpdateCutscene`.
    pub in_cutscene: bool,
    pub cs_action: CsAction,
    pub cs_draw_mode: CsDrawMode,
    pub cue_id: u32,
    pub is_axe_summoned: bool,
}

impl EnIk {
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }

    fn is_nabooru(&self) -> bool {
        self.ty() == IK_TYPE_NABOORU
    }

    /// `Animation_Change(&skelAnime, anim, speed, start, Animation_GetLastFrame(anim), mode, morph)`.
    fn change(&mut self, anim: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, mode: u8, morph: f32) {
        let a = anim(&self.anims).clone();
        let last = a.last_frame();
        self.skel.change(a, speed, start, last, mode, morph);
    }

    /// `EnIk_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play
            .assets
            .clone()
            .and_then(|a| (|| -> anyhow::Result<_> { Ok((a.skeleton(OBJECT, SKEL)?, a.skeleton(OBJECT, DEFEAT_SKEL)?, Anims::load(&a)?)) })().map_err(|e| log::error!("En_Ik: {e:#}")).ok());
        let Some((skeleton, defeat_skeleton, anims)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let gone =
            (TYPE.get(actor.params) == IK_TYPE_NABOORU && play.save.get_event_chk_inf(EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE)) || (switch_flag != 0 && play.flags.get_switch(switch_flag));
        // ActorShape_Init(.., 30), then SkelAnime_InitFlex(.., &gIronKnuckleNabooruSummonAxeAnim, ..).
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        let mut this = EnIk {
            skel: SkelAnimeStd::init_flex(IRON_KNUCKLE_LIMB_MAX - 1, Some(anims.nabooru_summon_axe.clone())),
            skeleton,
            defeat_skeleton,
            anims,
            unk_2f8: 0,
            animation_timer: 0,
            draw_armor_flag: false,
            armor_status_flag: false,
            is_breaking_prop: false,
            damage_reaction: 0,
            unk_2fe: 0,
            unk_2ff: 0,
            unk_300: 0,
            switch_flag,
            action: Action::StandUp,
            body_break: BodyBreak::default(),
            body_collider: ColliderCylinder::new(&CYLINDER_INIT),
            axe_collider: ColliderQuad::new(&QUAD_INIT),
            shield_collider: ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS_INIT),
            blure_idx: None,
            in_cutscene: false,
            cs_action: CsAction::Action0,
            cs_draw_mode: CsDrawMode::Nothing,
            cue_id: 0,
            is_axe_summoned: false,
            actor,
        };
        if gone {
            this.actor.kill();
        } else {
            this.init_impl(play);
            this.cs_init(play);
        }
        Box::new(this)
    }

    /// `EnIk_InitImpl`.
    fn init_impl(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        a.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        a.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        a.col_chk_info.mass = MASS_HEAVY;
        a.col_chk_info.health = 30;
        a.gravity = -1.0;
        a.params = TYPE.get(a.params);
        if self.is_nabooru() {
            self.actor.col_chk_info.health += 20;
            self.actor.navi_enemy_id = NAVI_ENEMY_IRON_KNUCKLE_NABOORU;
        } else {
            self.actor.scale = Vec3::splat(0.012);
            self.actor.navi_enemy_id = NAVI_ENEMY_IRON_KNUCKLE;
            // Actor_ChangeCategory: the spawn puts it in its new list.
            self.actor.category = ACTORCAT_ENEMY;
        }
        // EFFECT_BLURE1: yellow (alpha 200) to white (64), both to 0, elemDuration 8, unkFlag 0, calcMode 2.
        self.blure_idx = Some(play.effect_add(EffectInit::Blure(EffectBlureInit::One(EffectBlureInit1 {
            p1_start_color: [255, 255, 150, 200],
            p2_start_color: [255, 255, 255, 64],
            p1_end_color: [255, 255, 150, 0],
            p2_end_color: [255, 255, 255, 0],
            elem_duration: 8,
            unk_flag: 0,
            calc_mode: 2,
        }))));
        self.setup_stand_up();
        if self.switch_flag != 0xFF {
            if play.flags.get_switch(self.switch_flag) {
                self.actor.kill();
            }
        } else if !self.is_nabooru() && play.flags.get_clear(play.room_ctx.cur.num) {
            self.actor.kill();
        }
    }

    /// `EnIk_HandleBlocking`.
    fn handle_blocking(&mut self, play: &mut PlayState) -> bool {
        if (self.armor_status_flag || self.is_nabooru()) && func_800354b4(play, &self.actor, 100.0, 0x2710, 0x4000, self.actor.shape_rot.y) && play.gameplay_frames & 1 != 0 {
            self.setup_stop_and_block();
            return true;
        }
        false
    }

    /// `EnIk_FindBreakableProp`: whether one's before him within 80 (`Actor_ActorAIsFacingAndNearActorB`).
    fn find_breakable_prop(&self, play: &PlayState) -> bool {
        play.actors.category(ACTORCAT_PROP).iter().filter_map(|&h| play.actors.actor(h)).any(|prop| {
            prop.id == ACTOR_BG_JYA_IRONOBJ
                && self.actor.world_pos.distance(prop.world_pos) < 80.0
                && abs_i(vec3f_yaw(self.actor.world_pos, prop.world_pos).wrapping_sub(self.actor.shape_rot.y)) < 0x2710
        })
    }

    /// A chop or two swings, by the frame.
    fn setup_attack(&mut self, play: &PlayState) {
        if play.gameplay_frames & 1 != 0 {
            self.setup_vertical_attack();
        } else {
            self.setup_double_horizontal_attack();
        }
    }

    fn yaw_to_player(&self) -> i32 {
        abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y))
    }

    /// `world.rot.y` stepped to Link's yaw by up to `step`, the shape with it.
    fn turn_to_player(&mut self, step: i16) {
        smooth_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player, 1, step, 0);
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `EnIk_SetupStandUp`.
    fn setup_stand_up(&mut self) {
        let start_frame = if self.ty() >= IK_TYPE_BLACK { self.anims.stand_up.last_frame() - 1.0 } else { 0.0 };
        self.change(|a| &a.stand_up, 0.0, start_frame, ANIMMODE_ONCE, 0.0);
        self.unk_2f8 = 3;
        self.actor.speed_xz = 0.0;
        self.action = Action::StandUp;
    }

    /// `EnIk_StandUp`.
    fn stand_up(&mut self, play: &mut PlayState) {
        if self.body_collider.base.ac_flags & AC_HIT != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_ARMOR_HIT);
            spawn_shield_particles_metal(play, self.actor.world_pos + Vec3::new(0.0, 30.0, 0.0));
            self.skel.play_speed = 1.0;
            play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
        }
        if self.skel.cur_frame == 5.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_WAKEUP);
        }
        if self.skel.update() {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
            self.setup_walk_or_run(play);
        }
    }

    /// `EnIk_SetupIdle`.
    pub fn setup_idle(&mut self) {
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
        self.unk_2f8 = 4;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.idle, 0.0, 0.0, ANIMMODE_LOOP, 4.0);
        self.action = Action::Idle;
    }

    /// `EnIk_Idle`: straight on to an attack or to Link.
    fn idle(&mut self, play: &mut PlayState) {
        let detection_threshold = if !self.armor_status_flag { 0xAAA } else { 0x3FFC };
        if self.yaw_to_player() <= detection_threshold && self.actor.xz_dist_to_player < 100.0 && self.actor.y_dist_to_player.abs() < 150.0 {
            self.setup_attack(play);
        } else {
            // @bug (game): tests his way and height for the same either way.
            self.setup_walk_or_run(play);
        }
        self.handle_blocking(play);
        self.skel.update();
    }

    /// `EnIk_SetupWalkOrRun`.
    pub fn setup_walk_or_run(&mut self, play: &mut PlayState) {
        self.unk_2f8 = 5;
        if !self.armor_status_flag {
            self.change(|a| &a.walk, 1.0, 0.0, ANIMMODE_LOOP, -4.0);
            self.actor.speed_xz = 0.9;
        } else {
            self.change(|a| &a.run, 1.0, 0.0, ANIMMODE_LOOP, -4.0);
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_DASH);
            self.actor.speed_xz = 2.5;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::WalkOrRun;
    }

    /// `EnIk_WalkOrRun`. (What it sets up can be set up over by what follows, as in the C.)
    fn walk_or_run(&mut self, play: &mut PlayState) {
        let (attack_yaw, step_val, footstep_frames) = if !self.armor_status_flag { (0xAAA, 0x320, [0, 16]) } else { (0x3FFC, 0x4B0, [2, 9]) };
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_i(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y)) >= 0x4000 {
            // Along the wall.
            let target_yaw = self.actor.wall_yaw.wrapping_add(if self.actor.yaw_towards_player > 0 { -0x4000 } else { 0x4000 });
            smooth_step_to_s(&mut self.actor.world_rot.y, target_yaw, 1, step_val, 0);
            self.actor.shape_rot.y = self.actor.world_rot.y;
        } else {
            self.turn_to_player(step_val);
        }
        if self.yaw_to_player() <= attack_yaw && self.actor.xz_dist_to_player < 100.0 && self.actor.y_dist_to_player.abs() < 150.0 {
            self.setup_attack(play);
        }
        if self.find_breakable_prop(play) {
            self.setup_double_horizontal_attack();
            self.is_breaking_prop = true;
        } else if self.yaw_to_player() > 0x4000 {
            self.unk_300 = self.unk_300.wrapping_sub(1);
            if self.unk_300 == 0 {
                self.setup_single_horizontal_attack();
            }
        } else {
            // @bug (game): the swing just set up has its phase here.
            self.unk_300 = 40;
        }
        self.handle_blocking(play);
        self.skel.update();
        if footstep_frames.contains(&(self.skel.cur_frame as i16)) {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_WALK);
        }
    }

    /// `EnIk_SetupVerticalAttack`.
    pub fn setup_vertical_attack(&mut self) {
        self.unk_2ff = 1;
        self.unk_2f8 = 6;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.vertical_attack, 1.5, 0.0, ANIMMODE_ONCE, -4.0);
        self.action = Action::VerticalAttack;
    }

    /// `EnIk_VerticalAttack`.
    fn vertical_attack(&mut self, play: &mut PlayState) {
        if self.skel.cur_frame == 15.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_SWING_AXE);
        } else if self.skel.cur_frame == 21.0 {
            let yaw = self.actor.shape_rot.y.wrapping_add(0x6A4);
            let sparks_pos = self.actor.world_pos + Vec3::new(sin_s(yaw) * 70.0, 0.0, cos_s(yaw) * 70.0);
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_HIT_GND);
            play.camera_request_quake(CAM_ID_MAIN, 25, 5);
            play.rumble.request(self.actor.xz_dist_to_player, 255, 20, 150);
            spawn_shield_particles(play, sparks_pos);
        }
        if self.skel.cur_frame > 17.0 && self.skel.cur_frame < 23.0 {
            self.unk_2fe = 1;
        } else {
            if self.armor_status_flag && self.skel.cur_frame < 10.0 {
                self.turn_to_player(0x5DC);
            }
            self.unk_2fe = 0;
        }
        if self.skel.update() {
            self.setup_pull_out_axe(play);
        }
    }

    /// `EnIk_SetupPullOutAxe`.
    fn setup_pull_out_axe(&mut self, play: &mut PlayState) {
        self.unk_2fe = 0;
        self.animation_timer = self.anims.axe_stuck.last_frame() as i8 as u8;
        self.unk_2f8 = 7;
        self.unk_2ff = self.unk_2fe;
        self.change(|a| &a.axe_stuck, 1.0, 0.0, ANIMMODE_LOOP, -4.0);
        audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_PULLOUT);
        self.action = Action::PullOutAxe;
    }

    /// `EnIk_PullOutAxe`.
    fn pull_out_axe(&mut self) {
        let done = self.skel.update() || {
            self.animation_timer = self.animation_timer.wrapping_sub(1);
            self.animation_timer == 0
        };
        if done {
            if self.unk_2f8 == 8 {
                self.setup_idle();
            } else {
                self.unk_2f8 = 8;
                self.change(|a| &a.recover_from_vertical_attack, 1.5, 0.0, ANIMMODE_ONCE_INTERP, -4.0);
            }
        }
    }

    /// `EnIk_SetupDoubleHorizontalAttack`.
    pub fn setup_double_horizontal_attack(&mut self) {
        self.unk_2ff = 2;
        self.unk_300 = 0;
        self.unk_2f8 = 6;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.horizontal_attack, 0.0, 0.0, ANIMMODE_ONCE_INTERP, -6.0);
        self.is_breaking_prop = false;
        self.action = Action::DoubleHorizontalAttack;
    }

    /// The axe swinging: its sound as it starts to hurt.
    fn swing_axe(&mut self, play: &mut PlayState) {
        if self.unk_2fe < 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_SWING_AXE);
        }
        self.unk_2fe = 1;
    }

    /// `EnIk_DoubleHorizontalAttack`: the animation's speed a sine.
    fn double_horizontal_attack(&mut self, play: &mut PlayState) {
        self.unk_300 = self.unk_300.wrapping_add(0x1C2);
        self.skel.play_speed = sin_s(self.unk_300).abs();
        let frame = self.skel.cur_frame;
        if frame > 11.0 {
            self.unk_2ff = 3;
        }
        if (frame > 1.0 && frame < 9.0) || (frame > 13.0 && frame < 18.0) {
            if !self.is_breaking_prop && self.armor_status_flag && frame < 10.0 {
                self.turn_to_player(0x5DC);
            }
            self.swing_axe(play);
        } else {
            self.unk_2fe = 0;
        }
        if self.skel.update() {
            self.setup_recover_from_horizontal_attack();
        }
    }

    /// `EnIk_SetupRecoverFromHorizontalAttack`.
    fn setup_recover_from_horizontal_attack(&mut self) {
        self.unk_2fe = 0;
        self.unk_2ff = 0;
        self.unk_2f8 = 8;
        self.change(|a| &a.recover_from_horizontal_attack, 1.5, 0.0, ANIMMODE_ONCE_INTERP, -4.0);
        self.action = Action::RecoverFromHorizontalAttack;
    }

    /// `EnIk_RecoverFromHorizontalAttack`.
    fn recover_from_horizontal_attack(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_idle();
            self.handle_blocking(play);
        }
    }

    /// `EnIk_SetupSingleHorizontalAttack`: the second swing, round to Link behind him.
    pub fn setup_single_horizontal_attack(&mut self) {
        self.unk_2f8 = 1;
        self.unk_2ff = 3;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.horizontal_attack, 0.5, 13.0, ANIMMODE_ONCE_INTERP, -4.0);
        self.action = Action::SingleHorizontalAttack;
    }

    /// `EnIk_SingleHorizontalAttack`.
    fn single_horizontal_attack(&mut self, play: &mut PlayState) {
        step_until_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player, 0x7D0);
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if self.skel.cur_frame > 13.0 && self.skel.cur_frame < 18.0 {
            self.swing_axe(play);
        } else {
            self.unk_2fe = 0;
        }
        if self.skel.update() {
            self.setup_recover_from_horizontal_attack();
            self.handle_blocking(play);
        }
    }

    /// `EnIk_SetupStopAndBlock`.
    pub fn setup_stop_and_block(&mut self) {
        self.unk_2fe = 0;
        self.unk_2f8 = 9;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.block, 1.0, 0.0, ANIMMODE_ONCE_INTERP, -4.0);
        self.action = Action::StopAndBlock;
    }

    /// `EnIk_StopAndBlock`.
    fn stop_and_block(&mut self, play: &mut PlayState) {
        play.collision_check_set_ac(&self.actor, COL_SHIELD, &mut self.shield_collider);
        if self.skel.update() {
            if self.yaw_to_player() <= 0x4000 && self.actor.xz_dist_to_player < 100.0 && self.actor.y_dist_to_player.abs() < 150.0 {
                self.setup_attack(play);
            } else {
                self.setup_idle();
            }
        }
    }

    /// `EnIk_SetupReactToAttack`: back from what hit him.
    fn setup_react_to_attack(&mut self, play: &PlayState) {
        let from = self.body_collider.base.ac.and_then(|h| play.actors.actor(h)).map_or(self.actor.world_pos, |a| a.world_pos);
        let yaw = vec3f_yaw(self.actor.world_pos, from);
        self.unk_2f8 = 0;
        if abs_i(yaw.wrapping_sub(self.actor.shape_rot.y)) <= 0x4000 {
            self.change(|a| &a.front_hit, 1.0, 0.0, ANIMMODE_ONCE, -4.0);
            self.actor.speed_xz = -6.0;
        } else {
            self.change(|a| &a.back_hit, 1.0, 0.0, ANIMMODE_ONCE, -4.0);
            self.actor.speed_xz = 6.0;
        }
        self.unk_2fe = 0;
        self.action = Action::ReactToAttack;
    }

    /// `EnIk_ReactToAttack`: the armour off as it breaks (`En_Part`s of type + 4).
    fn react_to_attack(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 1.0, 0.0);
        let part = self.ty() + 4;
        if self.body_break.spawn_parts(&mut self.actor, play, part) {
            self.body_break.val = BODYBREAK_STATUS_FINISHED;
        }
        if self.skel.update() {
            if self.yaw_to_player() <= 0x4000 {
                self.setup_idle();
                self.handle_blocking(play);
            } else {
                self.setup_single_horizontal_attack();
            }
        }
    }

    /// `EnIk_SetupDie`.
    fn setup_die(&mut self, play: &mut PlayState) {
        self.unk_2fe = 0;
        self.unk_2f8 = 2;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.death, 1.0, 0.0, ANIMMODE_ONCE, -4.0);
        self.animation_timer = 24;
        audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_DEAD);
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_CUTBODY);
        self.action = Action::Die;
    }

    /// `EnIk_Die`: down, then 24 frames of blue flames, his drop, his switch.
    fn die(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.actor.col_chk_info.health == 0 && self.animation_timer != 0 {
                self.animation_timer -= 1;
                let velocity = Vec3::new(0.0, 0.5, 0.0);
                for _ in 0..=0xC - (self.animation_timer >> 1) {
                    let x = self.actor.world_pos.x + play.rand.centered_float(120.0);
                    let z = self.actor.world_pos.z + play.rand.centered_float(120.0);
                    let y = self.actor.world_pos.y + 20.0 + play.rand.centered_float(50.0);
                    play.with_ss(|s| s.dead_db_spawn(Vec3::new(x, y, z), velocity, velocity, 100, 0, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1));
                }
                if self.animation_timer == 0 {
                    let me = self.actor.clone();
                    item_drop_collectible_random(play, Some(&me), me.world_pos, DROP_TABLE_11);
                    if self.switch_flag != 0xFF {
                        play.flags.set_switch(self.switch_flag);
                    }
                    self.actor.kill();
                }
            }
        } else if self.skel.cur_frame == 23.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_WALK);
        }
    }

    /// `EnIk_UpdateDamage`.
    fn update_damage(&mut self, play: &mut PlayState) {
        if self.unk_2f8 == 3 || self.unk_2f8 == 2 {
            return;
        }
        if self.shield_collider.base.ac_flags & AC_BOUNCED != 0 {
            let frames = self.anims.block.last_frame() - 2.0;
            if self.skel.cur_frame < frames {
                self.skel.cur_frame = frames;
            }
            self.shield_collider.base.ac_flags &= !AC_BOUNCED;
            self.body_collider.base.ac_flags &= !AC_HIT;
            return;
        }
        if self.body_collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        let sparks_pos = self.actor.world_pos + Vec3::new(0.0, 50.0, 0.0);
        let elem = self.body_collider.info;
        self.actor.set_drop_flag(&elem, true);
        self.damage_reaction = self.actor.col_chk_info.damage_reaction;
        self.body_collider.base.ac_flags &= !AC_HIT;
        if self.damage_reaction == EN_IK_DMG_REACT_NONE
            || self.damage_reaction == EN_IK_DMG_REACT_SPARKS_NO_DMG
            || (!self.armor_status_flag && self.damage_reaction == EN_IK_DMG_REACT_PROJECTILE)
        {
            if self.damage_reaction != EN_IK_DMG_REACT_NONE {
                spawn_shield_particles_metal(play, sparks_pos);
            }
            return;
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 12);
        let prev_health = self.actor.col_chk_info.health;
        self.actor.apply_damage();
        let health = self.actor.col_chk_info.health;
        if !self.is_nabooru() {
            if prev_health > 10 && health <= 10 {
                self.armor_status_flag = true;
                self.body_break.alloc(3);
            }
        } else if health <= 10 {
            actor_change_category(play, &mut self.actor, ACTORCAT_BOSS);
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 20, NA_SE_EN_LAST_DAMAGE);
            if self.switch_flag != 0xFF {
                play.flags.set_switch(self.switch_flag);
            }
            return;
        } else if prev_health == 50 {
            actor_change_category(play, &mut self.actor, ACTORCAT_ENEMY);
        }
        if health == 0 {
            self.setup_die(play);
            enemy_start_finishing_blow(play, &self.actor);
            return;
        }
        smooth_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player, 1, 0x7D0, 0);
        if self.is_nabooru() && play.rand.zero_one() < 0.5 && self.yaw_to_player() > 0x4000 {
            self.setup_single_horizontal_attack();
        }
        if !self.is_nabooru() && self.armor_status_flag {
            if prev_health > 10 && health <= 10 {
                audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_DAMAGE);
                audio_play_actor_sfx2(play, NA_SE_EN_NUTS_CUTBODY);
            }
            self.setup_react_to_attack(play);
        } else {
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_ARMOR_HIT);
            audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_DAMAGE);
            spawn_shield_particles(play, sparks_pos);
        }
    }

    /// The axe landing on Link (`EnIk_UpdateEnemy`): 4 hearts unless he's invincible, and he's thrown back
    /// either way.
    fn axe_hit_player(&mut self, play: &mut PlayState) {
        let Some(h) = play.player else { return };
        let prev_invincibility_timer = play.actors.downcast::<Player>(h).map_or(0, |p| p.invincibility_timer);
        if prev_invincibility_timer <= 0 {
            if let Some(p) = play.actors.downcast_mut::<Player>(h) {
                p.invincibility_timer = 0;
            }
            if prev_invincibility_timer > -40 {
                play_damage_player(play, -64);
                self.unk_2fe = 0;
            }
        }
        actor_set_player_knockback_large_no_damage(play, 8.0, self.actor.yaw_towards_player, 8.0);
        if let Some(p) = play.actors.downcast_mut::<Player>(h) {
            p.invincibility_timer = prev_invincibility_timer;
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::StandUp => self.stand_up(play),
            Action::Idle => self.idle(play),
            Action::WalkOrRun => self.walk_or_run(play),
            Action::VerticalAttack => self.vertical_attack(play),
            Action::PullOutAxe => self.pull_out_axe(),
            Action::DoubleHorizontalAttack => self.double_horizontal_attack(play),
            Action::RecoverFromHorizontalAttack => self.recover_from_horizontal_attack(play),
            Action::SingleHorizontalAttack => self.single_horizontal_attack(play),
            Action::StopAndBlock => self.stop_and_block(play),
            Action::ReactToAttack => self.react_to_attack(play),
            Action::Die => self.die(play),
        }
    }

    /// `EnIk_UpdateEnemy`.
    fn update_enemy(&mut self, play: &mut PlayState) {
        self.draw_armor_flag = self.armor_status_flag;
        self.update_damage(play);
        if self.is_nabooru() && self.actor.col_chk_info.health <= 10 {
            self.start_defeat_cutscene(play);
            return;
        }
        self.run_action(play);
        if self.axe_collider.base.at_flags & AT_HIT != 0 {
            self.axe_collider.base.at_flags &= !AT_HIT;
            if self.axe_collider.base.at == play.player {
                self.axe_hit_player(play);
            }
        }
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        self.actor.focus_pos = self.actor.world_pos + Vec3::new(0.0, 45.0, 0.0);
        self.body_collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.body_collider);
        if self.actor.col_chk_info.health > 0 && self.actor.color_filter_timer == 0 && self.unk_2f8 >= 2 {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
        }
        if self.unk_2fe > 0 {
            play.collision_check_set_at(&self.actor, COL_AXE, &mut self.axe_collider);
        }
        if self.unk_2f8 == 9 {
            play.collision_check_set_ac(&self.actor, COL_SHIELD, &mut self.shield_collider);
        }
    }

    // The scenes (`z_en_ik_inAwake.c`, `z_en_ik_inConfrontion.c`).

    /// `EnIk_UpdateAction2Sfx`.
    fn update_action2_sfx(&self, play: &mut PlayState) {
        let sfx = [
            (1.0, NA_SE_EN_IRONNACK_WAKEUP),
            (33.0, NA_SE_EN_IRONNACK_WALK),
            (68.0, NA_SE_EN_IRONNACK_ARMOR_DEMO),
            (80.0, NA_SE_EN_IRONNACK_ARMOR_DEMO),
            (107.0, NA_SE_EN_IRONNACK_FINGER_DEMO),
            (156.0, NA_SE_EN_IRONNACK_ARMOR_DEMO),
            (188.0, NA_SE_EN_IRONNACK_WAVE_DEMO),
        ];
        if let Some(&(_, id)) = sfx.iter().find(|&&(frame, _)| self.skel.on_frame(frame)) {
            audio_play_actor_sfx2(play, id);
        }
    }

    /// `EnIk_SpawnAxeSmoke`, at the axe's parent's matrix `m`.
    fn spawn_axe_smoke(&mut self, play: &mut PlayState, m: Mat4) {
        if self.is_axe_summoned {
            return;
        }
        for offset in AXE_SMOKE_EFFECT_DATA.iter().rev() {
            let pos = m.transform_point3(*offset);
            let rand_color_offset = (play.rand.zero_one() * 20.0 - 10.0) as i32;
            let (prim, env) = ((200 + rand_color_offset) as u8, (150 + rand_color_offset) as u8);
            let scale = (play.rand.zero_one() * 60.0 + 300.0) as i16;
            play.with_ss(|s| s.func_8002829c(pos, Vec3::ZERO, Vec3::new(0.0, 0.3, 0.0), [prim, prim, prim, 255], [env, env, env, 0], scale, 0));
        }
        self.is_axe_summoned = true;
        // EnIk_PlayAxeSpawnSfx.
        audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_TRANSFORM);
    }

    /// `EnIk_UpdateBgCheckInfo`.
    fn update_bg_check_info(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    fn set_cs(&mut self, action: CsAction, draw_mode: CsDrawMode) {
        self.cs_action = action;
        self.cs_draw_mode = draw_mode;
        self.actor.shape_shadow_alpha = if draw_mode == CsDrawMode::Nothing { 0 } else { 255 };
    }

    /// `EnIk_SetupCsAction3`: beaten, on `gIronKnuckleDefeatSkel`.
    fn setup_cs_action3(&mut self, play: &mut PlayState) {
        self.skel = SkelAnimeStd::init_flex(IRON_KNUCKLE_LIMB_MAX - 1, None);
        self.change(|a| &a.nabooru_death, 1.0, 0.0, ANIMMODE_ONCE, 0.0);
        self.set_cs(CsAction::Action3, CsDrawMode::Defeat);
        set_start_pos_rot_from_cue(&mut self.actor, play, 4);
        // EnIk_PlayDeathSfx: from where she is (D_80A78FA0, projected once).
        audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_DEAD);
    }

    /// `EnIk_HandleCsCues`.
    fn handle_cs_cues(&mut self, play: &mut PlayState) {
        let Some(cue) = get_cue(play, 4) else { return };
        let next = cue.action as u32;
        if next == self.cue_id {
            return;
        }
        match next {
            // EnIk_SetupCsAction0.
            1 => self.set_cs(CsAction::Action0, CsDrawMode::Nothing),
            // EnIk_SetupCsAction1: sat, Kotake and Koume looking at her.
            2 => {
                self.change(|a| &a.nabooru_summon_axe, 1.0, 0.0, ANIMMODE_ONCE, 0.0);
                set_start_pos_rot_from_cue(&mut self.actor, play, 4);
                self.set_cs(CsAction::Action1, CsDrawMode::Intro);
            }
            // EnIk_SetupCsAction2: she gets up.
            3 => {
                self.change(|a| &a.nabooru_summon_axe, 1.0, 0.0, ANIMMODE_ONCE, 0.0);
                self.is_axe_summoned = false;
                self.set_cs(CsAction::Action2, CsDrawMode::Intro);
            }
            4 => self.change_to_enemy(play),
            5 => self.setup_cs_action3(play),
            // EnIk_SetupCsAction4: the armour falls (EnIk_PlayArmorFallSfx).
            6 => {
                audio_play_actor_sfx2(play, NA_SE_EN_IRONNACK_STAGGER_DEMO);
                self.set_cs(CsAction::Action4, CsDrawMode::Defeat);
            }
            // EnIk_SetupCsAction5: all of it off.
            7 => self.set_cs(CsAction::Action5, CsDrawMode::Nothing),
            _ => log::error!("En_Ik_inConfrontion_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    /// `EnIk_UpdateCutscene` (`sCsActionFuncs`).
    fn update_cutscene(&mut self, play: &mut PlayState) {
        match self.cs_action {
            CsAction::Action0 => self.handle_cs_cues(play),
            CsAction::Action1 | CsAction::Action3 => {
                self.update_bg_check_info(play);
                self.handle_cs_cues(play);
            }
            CsAction::Action2 => {
                let anim_finished = self.skel.update();
                self.update_action2_sfx(play);
                self.update_bg_check_info(play);
                self.handle_cs_cues(play);
                // EnIk_HandleEnemyChange.
                if anim_finished && get_cue(play, 4).is_some() {
                    self.change_to_enemy(play);
                }
            }
            CsAction::Action4 => {
                self.skel.update();
                self.update_bg_check_info(play);
                self.handle_cs_cues(play);
            }
            CsAction::Action5 => {
                if get_cue(play, 4).is_none() {
                    self.actor.kill();
                }
            }
        }
    }

    /// `EnIk_CsInit`.
    fn cs_init(&mut self, play: &mut PlayState) {
        if self.is_nabooru() {
            if !play.save.get_event_chk_inf(EVENTCHKINF_3B) {
                self.in_cutscene = true;
                self.actor.scale = Vec3::splat(0.01);
            } else {
                self.change_to_enemy(play);
                // EnIk_StartMinibossBgm.
                play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
            }
        }
    }

    /// `EnIk_ChangeToEnemy`.
    pub fn change_to_enemy(&mut self, play: &mut PlayState) {
        self.in_cutscene = false;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
        play.save.set_event_chk_inf(EVENTCHKINF_3B);
        self.actor.scale = Vec3::splat(0.012);
        self.setup_idle();
    }

    /// `EnIk_StartDefeatCutscene`.
    fn start_defeat_cutscene(&mut self, play: &mut PlayState) {
        if !play.play_in_cs_mode() {
            self.in_cutscene = true;
            // Cutscene_SetScript(play, gSpiritBossNabooruKnuckleDefeatCs).
            play.cs_ctx.segment = play.cutscene_script("gSpiritBossNabooruKnuckleDefeatCs");
            play.save.cutscene_trigger = 1;
            self.actor.scale = Vec3::splat(0.01);
            play.save.set_event_chk_inf(EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE);
            self.setup_cs_action3(play);
        }
    }

    /// Which draw (`actor.draw`, `csDrawMode`).
    pub fn draw_mode(&self) -> u32 {
        match (self.in_cutscene, self.cs_draw_mode) {
            (false, _) => DRAW_ENEMY,
            (true, CsDrawMode::Nothing) => DRAW_NOTHING,
            (true, CsDrawMode::Intro) => DRAW_INTRO,
            (true, CsDrawMode::Defeat) => DRAW_DEFEAT,
        }
    }

    /// Whether the draw's second body is drawn: the armour broken, the axe called, the helmet and chest gone.
    fn draw_variant(&self) -> bool {
        match self.draw_mode() {
            DRAW_INTRO => self.skel.cur_frame >= 120.0,
            DRAW_DEFEAT => self.skel.cur_frame >= 30.0,
            _ => self.draw_armor_flag,
        }
    }

    /// `EnIk_PostLimbDrawEnemy`'s side: the armour's pieces taken as it breaks, the axe's quad and trail, the
    /// block's triangles.
    fn post_limb_draw_enemy(&mut self, play: &mut PlayState, limb: usize, m: Mat4) {
        if self.armor_status_flag {
            // (SkelAnime_DrawFlexLimbOpa hands on the limb's own list, not the override's NULL.)
            let dlist: Option<DList> = match limb {
                IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT => Some((OBJECT, CHEST_ARMOR_FRONT_DL)),
                IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK => Some((OBJECT, CHEST_ARMOR_BACK_DL)),
                _ => None,
            };
            let (min, max) = (IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT as i32, IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK as i32);
            self.body_break.set_info(play.actors.freeze_flash_timer, limb as i32, min, max, IRON_KNUCKLE_LIMB_TORSO as u32, dlist, BODYBREAK_OBJECT_SLOT_DEFAULT, m);
        }
        if limb == IRON_KNUCKLE_LIMB_AXE {
            let [q1, q0, q3, q2] = D_80A7847C.map(|p| m.transform_point3(p));
            self.axe_collider.set_vertices(q0, q1, q2, q3);
            if let Some(b) = self.blure_idx.and_then(|i| play.effect_blure_mut(i)) {
                if self.unk_2fe > 0 {
                    b.add_vertex(q1, q0);
                } else if self.unk_2fe == 0 {
                    b.add_space();
                }
            }
            if self.unk_2fe == 0 {
                self.unk_2fe = -1;
            }
            if self.unk_2f8 == 9 {
                for (i, tri) in SHIELD_TRIS.iter().enumerate() {
                    let [a, b, c] = tri.map(|p| m.transform_point3(p));
                    self.shield_collider.set_vertices(i, a, b, c);
                }
            }
        }
    }

    /// The marks `EnIk_PostLimbDraw*` draw translucent, by limb.
    fn markings(mode: u32, ty: i16, variant: bool) -> Vec<(usize, &'static str)> {
        let mut v = vec![(IRON_KNUCKLE_LIMB_UPPER_LEFT_PAULDRON, LEFT_PAULDRON_MARKING_DL), (IRON_KNUCKLE_LIMB_UPPER_RIGHT_PAULDRON, RIGHT_PAULDRON_MARKING_DL)];
        // The chest's go with it; the axe called takes nothing away.
        if mode == DRAW_INTRO || !variant {
            v.push((IRON_KNUCKLE_LIMB_CHEST_ARMOR_FRONT, CHEST_MARKING_DL));
            v.push((IRON_KNUCKLE_LIMB_CHEST_ARMOR_BACK, BACK_MARKING_DL));
        }
        match mode {
            DRAW_DEFEAT if variant => {}
            DRAW_DEFEAT => v.push((IRON_KNUCKLE_DEFEAT_LIMB_HELMET_ARMOR, NABOORU_HELMET_MARKING_DL)),
            DRAW_ENEMY if ty != IK_TYPE_NABOORU => v.push((IRON_KNUCKLE_LIMB_HELMET_ARMOR, HELMET_MARKING_DL)),
            _ => v.push((IRON_KNUCKLE_LIMB_HELMET_ARMOR, NABOORU_HELMET_MARKING_DL)),
        }
        v
    }
}

impl ActorImpl for EnIk {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    fn update(&mut self, play: &mut PlayState) {
        if self.in_cutscene {
            self.update_cutscene(play);
        } else {
            self.update_enemy(play);
        }
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        let mode = self.draw_mode();
        if mode != DRAW_ENEMY && !(mode == DRAW_INTRO && self.draw_variant()) {
            return;
        }
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        let skeleton = self.skeleton.clone();
        let mut posts = Vec::new();
        let bones = draw_opa_pose(&skeleton, &self.skel.joint_table, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |limb, m| posts.push((limb, m)));
        if mode == DRAW_INTRO {
            // EnIk_OverrideLimbDrawIntro, the axe's limb: before its own transform.
            let parent = skeleton.parents.get(IRON_KNUCKLE_LIMB_AXE - 1).copied().flatten().map_or(Mat4::IDENTITY, |p| bones[p as usize]);
            self.spawn_axe_smoke(play, model * parent);
        } else {
            for (limb, m) in posts {
                self.post_limb_draw_enemy(play, limb, model * m);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.draw_mode(), self.draw_variant() as u32];
        rs
    }

    /// `EnIk_DrawEnemy`, `EnIk_CsDrawIntro`, `EnIk_CsDrawDefeat`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let &[mode, variant] = rs.switches.as_slice() else { return };
        let variant = variant != 0;
        // (EnIk_DrawEnemy draws any other type as the white one.)
        let ty = self.ty().clamp(0, IK_TYPE_WHITE);
        let (skeleton, bake) = match mode {
            DRAW_ENEMY => (&self.skeleton, enemy_bake_name(ty as usize, variant)),
            DRAW_INTRO => (&self.skeleton, intro_bake_name(variant)),
            DRAW_DEFEAT => (&self.defeat_skeleton, defeat_bake_name(variant)),
            _ => return,
        };
        let m = actor_draw_matrix(rs);
        let bones = skeleton.pose_override(&joints.rot, |_, _, _| Mat4::IDENTITY);
        for (limb, symbol) in Self::markings(mode, ty, variant) {
            if let Some(b) = bones.get(limb - 1) {
                out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(&marking_bake_name(symbol))), m * *b));
            }
        }
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake)), transform: m, bones, params: Default::default() });
    }

    /// `EnIk_Destroy`: the last one within 8000 puts the music back. (His trail is left: the C never frees it.)
    fn destroy(&mut self, play: &mut PlayState) {
        // (He's out of the arena here: Actor_FindNearby's skip of itself.)
        if actor_find_nearby(play, &self.actor, None, ACTOR_EN_IK, ACTORCAT_ENEMY, 8000.0).is_none() {
            play.audio.func_800f5b58();
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            COL_AXE => Some(ColliderMut::Quad(&mut self.axe_collider)),
            COL_SHIELD => Some(ColliderMut::Tris(&mut self.shield_collider)),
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
