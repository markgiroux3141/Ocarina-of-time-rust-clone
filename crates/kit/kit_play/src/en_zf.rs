//! `En_Zf` (`ovl_En_Zf/z_en_zf.c`): the Lizalfos and the Dinolfos, its other look: tougher, faster, and
//! quicker to dodge and leap.
//!
//! - **There from the start**, standing, or with `drops_in` unseen 300 above its floor (less under a
//!   ceiling) until Link is within 160 across, then falling in (`EnZf_WaitAppear`:
//!   `NA_SE_EN_RIZA_CRY`).
//! - **The fighting:** idle a few frames, then walking at Link from wherever he is (`EnZf_MainWalk`), or
//!   side-stepping round him (`EnZf_Sidestep`, `EnZf_CirclePlayer`), turning to him, slashing within
//!   100 (`EnZf_Attack`: its sword's quad hurts at frames 14 to 20, the trail `EFFECT_BLURE1` drawn
//!   behind it; bounced off the shield, it recoils, `EnZf_AttackBounced`), jumping at him
//!   (`EnZf_JumpForwards`) or back (`EnZf_JumpBackwards`), a jump attack (`EnZf_JumpAttack`). An arrow or
//!   a seed flying at it (`Actor_GetProjectileActor`) makes it dodge (`EnZf_ReactToProjectile`) or jump
//!   at Link. The Dinolfos also reacts to Link's sword and to explosives within 80
//!   (`EnZf_DinolfosPickAction`). It never walks off a floor's edge (it doesn't move at all when there's
//!   no floor ahead).
//! - **Hit** (`EnZf_CheckCollide`, up to `ENZF_ACTION_STUNNED`: not while hurt, jumping away or
//!   jump-attacking): nuts, the boomerang and the hookshot stun it (blue 80 frames), ice too (and
//!   ice chunks, `EffectSsEnIce`); fire and light magic do nothing (and hold it that frame); other
//!   damage flashes it red 8 frames and hurts it (`EnZf_Damaged`, `NA_SE_EN_RIZA_DAMAGE`).
//! - **Death** (`EnZf_Die`): `NA_SE_EN_RIZA_DEAD`, a drop from table 4 (14 for the Dinolfos; nothing by
//!   chance if ice did it), a prop once its animation ends, then fading out 5 a frame.
//! - **Taking turns** (`takes_turns`; the original's pair, which it had for one room, with the places to
//!   jump to written into it): of those in a room that do, one fights. The others (`waits`) turn and
//!   jump away from Link (`EnZf_Paired_JumpAwayStartTurnAround`, `EnZf_Paired_JumpAway`), here to
//!   wherever there's floor and no wall (`way_out`), their swords sheathed, and hop on the spot
//!   (`EnZf_Paired_IdleHop`) 550 from him until he comes within 400; they can't be hit. The one that
//!   fights has had enough once it's under two thirds of its health, or a seed or a burning or shining
//!   arrow hits it: at the end of its hurt animation (`EnZf_Damaged`) it waits in its turn. One that
//!   waits with nobody fighting has its turn: 90 frames on it turns and draws its sword
//!   (`EnZf_Paired_EngageCombat`). One that's beaten leaves the others with half their health at least.
//!
//! Its draw (`EnZf_Draw`) is the skeleton (`gLizalfosSkel` or `gDinolfosSkel`), opaque at alpha 255, else
//! translucent (`gActorSetupXluDL` on segment 9, the env alpha), the sword's hand and the sheath swapped
//! for the sheathed lists (`gLizalfosRightHandDL`, `gLizalfosSheathedSwordDL`) while `isSwordSheathed`
//! (`EnZf_OverrideLimbDraw`): eight bakes. `draw_update` is `EnZf_PostLimbDraw`: the sword's quad, the
//! trail's vertices, the feet (`Actor_SetFeetPos` too), the frozen body parts and their ice. The feet
//! shadow (90, at `shadowAlpha`) is the shape's (`ActorShape_Init`'s `ActorShadow_DrawFeet`, drawn by
//! `Actor_Draw`); `func_8002EBCC`'s highlight (segment 7, the sword's shine) is its tile at a fixed
//! place, the renderer's texgen.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use kit_world::actor::*;
use kit_world::actor_ctx::{
    ACTORCAT_ENEMY, ACTORCAT_EXPLOSIVE, ACTORCAT_ITEMACTION, ACTORCAT_PROP, ActorHandle, ActorImpl, actor_find_nearby, actor_is_locked_on, actor_other_is_locked_on,
    actor_spawn_floor_dust_ring, actor_test_floor_in_direction, audio_play_actor_sfx2, enemy_start_finishing_blow, func_800354b4, func_800355b8,
};
use kit_world::audio::sfx::NA_SE_EN_GOMA_JR_FREEZE;
use kit_world::collision_check::*;
use kit_world::effect::EffectInit;
use kit_world::effect::blure::{EffectBlureInit, EffectBlureInit1};
use kit_world::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use kit_project::{Kind, Prefab, Setting};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_LOOP_INTERP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};
use kit_world::things::{Thing, ThingKind};

use crate::arms_hook::{ACTOR_ARMS_HOOK, ArmsHook};
use crate::en_arrow::{ACTOR_EN_ARROW, EnArrow};
use crate::enemy;
use crate::player::{self, Player};

/// `ACTOR_EN_ZF` (`actor_table.h`: 0x0025).
pub const ACTOR_EN_ZF: i16 = 0x0025;
pub use crate::en_bom_chu::ACTOR_EN_BOM_CHU;
/// `OBJECT_ZF` (`object_table.h`: 0x001B).
pub const OBJECT: &str = "object_zf";
const SKEL_LIZALFOS: &str = "gLizalfosSkel";
const SKEL_DINOLFOS: &str = "gDinolfosSkel";

/// `EnZfAction`.
pub const ENZF_ACTION_WAIT_APPEAR: i32 = 0;
pub const ENZF_ACTION_IDLE: i32 = 3;
pub const ENZF_ACTION_MAIN_WALK: i32 = 5;
pub const ENZF_ACTION_TURN_TOWARDS_PLAYER: i32 = 6;
pub const ENZF_ACTION_SIDESTEP: i32 = 7;
pub const ENZF_ACTION_ATTACK_BOUNCED: i32 = 8;
pub const ENZF_ACTION_ATTACK: i32 = 9;
pub const ENZF_ACTION_JUMP_BACKWARDS: i32 = 11;
pub const ENZF_ACTION_CIRCLE_PLAYER: i32 = 12;
pub const ENZF_ACTION_JUMP_FORWARDS: i32 = 13;
pub const ENZF_ACTION_STUNNED: i32 = 14;
pub const ENZF_ACTION_DIE: i32 = 15;
pub const ENZF_ACTION_DAMAGED: i32 = 16;
pub const ENZF_ACTION_PAIRED_JUMP_AWAY_START_TURN_AROUND: i32 = 18;
pub const ENZF_ACTION_PAIRED_JUMP_AWAY: i32 = 19;
pub const ENZF_ACTION_PAIRED_IDLE_HOP: i32 = 20;
pub const ENZF_ACTION_PAIRED_ENGAGE_COMBAT: i32 = 21;
pub const ENZF_ACTION_JUMP_ATTACK: i32 = 22;

/// `EnZfDamageReaction`.
pub const ENZF_DMG_REACT_NONE: u8 = 0;
pub const ENZF_DMG_REACT_STUN: u8 = 1;
pub const ENZF_DMG_REACT_6: u8 = 6;
pub const ENZF_DMG_REACT_FLEE: u8 = 13;
pub const ENZF_DMG_REACT_ICE: u8 = 15;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_RIZA_ONGND` (0x3828).
pub const NA_SE_EN_RIZA_ONGND: u16 = 0x3828;
/// `NA_SE_EN_RIZA_CRY` (0x3829).
pub const NA_SE_EN_RIZA_CRY: u16 = 0x3829;
/// `NA_SE_EN_RIZA_ATTACK` (0x382A).
pub const NA_SE_EN_RIZA_ATTACK: u16 = 0x382A;
/// `NA_SE_EN_RIZA_DAMAGE` (0x382B).
pub const NA_SE_EN_RIZA_DAMAGE: u16 = 0x382B;
/// `NA_SE_EN_RIZA_DEAD` (0x382D).
pub const NA_SE_EN_RIZA_DEAD: u16 = 0x382D;
/// `NA_SE_EN_RIZA_WALK` (0x382E).
pub const NA_SE_EN_RIZA_WALK: u16 = 0x382E;
/// `NA_SE_EN_RIZA_JUMP` (0x382F).
pub const NA_SE_EN_RIZA_JUMP: u16 = 0x382F;
/// `NA_SE_EN_RIZA_DOWN` (0x387A).
pub const NA_SE_EN_RIZA_DOWN: u16 = 0x387A;

/// `NAVI_ENEMY_LIZALFOS`, `NAVI_ENEMY_DINOLFOS` (`actor.h`: 0x0F, 0x10).
pub const NAVI_ENEMY_LIZALFOS: u8 = 0x0F;
pub const NAVI_ENEMY_DINOLFOS: u8 = 0x10;

/// `ATTENTION_RANGE_3` (`actor.h`).
const ATTENTION_RANGE_3: u8 = 3;

/// `COLLECTIBLE_DROP_TABLE_4`, `_14` (`z_en_item00.h`).
const DROP_TABLE_4: i16 = 4;
const DROP_TABLE_14: i16 = 14;

/// `ZfLimb` (`object_zf.xml`, 1-based; the Dinolfos's `DinolfosLimb` has the same indices).
pub const ZF_LIMB_HEAD_ROOT: usize = 5;
pub const ZF_LIMB_HEAD: usize = 9;
pub const ZF_LIMB_NECK: usize = 10;
pub const ZF_LIMB_RIGHT_HAND_AND_SWORD_ROOT: usize = 14;
pub const ZF_LIMB_RIGHT_HAND_AND_SWORD: usize = 15;
pub const ZF_LIMB_FOREARM: usize = 16;
pub const ZF_LIMB_LEFT_FOREARM: usize = 23;
pub const ZF_LIMB_ARMOR: usize = 25;
pub const ZF_LIMB_SHEATH: usize = 33;
pub const ZF_LIMB_RIGHT_FOOT_CLAWS: usize = 38;
pub const ZF_LIMB_RIGHT_SHIN: usize = 39;
pub const ZF_LIMB_LEFT_SHIN_ROOT: usize = 43;
pub const ZF_LIMB_LEFT_FOOT_CLAWS: usize = 45;
pub const ZF_LIMB_BODY: usize = 48;
pub const ZF_LIMB_MAX: usize = 49;

/// How far one that waits its turn jumps from Link, and how near he may come before it does again.
const KEEPS_BACK: f32 = 550.0;
const TOO_NEAR: f32 = 400.0;

/// `sBodyCylinderInit`: hit by Player (0xFFCFFFFF), pushed by Player; 20 by 70.
const BODY_CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK1,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 70, y_shift: 0, pos: [0, 0, 0] },
};

/// `sSwordColliderQuadInit`: the sword hurts 8 (0xFFCFFFFF); hard (never set for AC).
const SWORD_QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL | ATELEM_UNK7,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// The colliders' ids (`collider_mut`).
const COL_BODY: u8 = 0;
const COL_SWORD: u8 = 1;

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, ENZF_DMG_REACT_STUN), // Deku nut
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Deku stick
        dmg_entry(1, ENZF_DMG_REACT_FLEE), // Slingshot
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Explosive
        dmg_entry(0, ENZF_DMG_REACT_STUN), // Boomerang
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Normal arrow
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Hammer swing
        dmg_entry(0, ENZF_DMG_REACT_STUN), // Hookshot
        dmg_entry(1, ENZF_DMG_REACT_NONE), // Kokiri sword
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Master sword
        dmg_entry(4, ENZF_DMG_REACT_NONE), // Giant's Knife
        dmg_entry(2, ENZF_DMG_REACT_FLEE), // Fire arrow
        dmg_entry(4, ENZF_DMG_REACT_ICE),  // Ice arrow
        dmg_entry(2, ENZF_DMG_REACT_FLEE), // Light arrow
        dmg_entry(2, ENZF_DMG_REACT_FLEE), // Unk arrow 1
        dmg_entry(2, ENZF_DMG_REACT_FLEE), // Unk arrow 2
        dmg_entry(2, ENZF_DMG_REACT_FLEE), // Unk arrow 3
        dmg_entry(0, ENZF_DMG_REACT_6),    // Fire magic
        dmg_entry(3, ENZF_DMG_REACT_ICE),  // Ice magic
        dmg_entry(0, ENZF_DMG_REACT_6),    // Light magic
        dmg_entry(0, ENZF_DMG_REACT_NONE), // Shield
        dmg_entry(0, ENZF_DMG_REACT_NONE), // Mirror Ray
        dmg_entry(1, ENZF_DMG_REACT_NONE), // Kokiri spin
        dmg_entry(4, ENZF_DMG_REACT_NONE), // Giant spin
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Master spin
        dmg_entry(2, ENZF_DMG_REACT_NONE), // Kokiri jump
        dmg_entry(8, ENZF_DMG_REACT_NONE), // Giant jump
        dmg_entry(4, ENZF_DMG_REACT_NONE), // Master jump
        dmg_entry(0, ENZF_DMG_REACT_NONE), // Unknown 1
        dmg_entry(0, ENZF_DMG_REACT_NONE), // Unblockable
        dmg_entry(4, ENZF_DMG_REACT_NONE), // Hammer jump
        dmg_entry(0, ENZF_DMG_REACT_NONE), // Unknown 2
    ],
};

/// `D_80B4A298`: a foot's place on its claws' limb (`Actor_SetFeetPos`, `leftFootPos`,
/// `rightFootPos`).
const D_80B4A298: Vec3 = Vec3::new(300.0, 0.0, 0.0);
/// `D_80B4A2A4`, `D_80B4A2B0`: the trail's two points on the sword's limb.
const D_80B4A2A4: Vec3 = Vec3::new(300.0, -1700.0, 0.0);
const D_80B4A2B0: Vec3 = Vec3::new(-600.0, 300.0, 0.0);
/// `D_80B4A2BC`, `D_80B4A2C8`, `D_80B4A2D4`, `D_80B4A2E0`: the sword quad's corners 1, 0, 3, 2.
const D_80B4A2BC: Vec3 = Vec3::new(0.0, 1500.0, 0.0);
const D_80B4A2C8: Vec3 = Vec3::new(-600.0, -3000.0, 1000.0);
const D_80B4A2D4: Vec3 = Vec3::new(-600.0, -3000.0, -1000.0);
const D_80B4A2E0: Vec3 = Vec3::new(1500.0, -3000.0, 0.0);
/// `D_80B4A2EC`: a frozen body part's place on its limb.
const D_80B4A2EC: Vec3 = Vec3::ZERO;
/// The segment `EnZf_Draw` puts the setup list on (`ACTOR_SETUP_OPA_DL` or `gActorSetupXluDL`).
const SEG_SETUP: u8 = 0x09;
/// The draw's `gDPSetEnvColor(0, 0, 0, alpha)` before the skeleton, as a dynamic colour the bake
/// runs first.
const SEG_ALPHA: u8 = 0x0E;
/// `func_8002EBCC(&this->actor, play, 1)`'s segment: the highlight's tile (the sword's shine,
/// `gLizalfosRightHandAndSwordDL`'s call).
const SEG_HILITE: u8 = 0x07;

/// `func_8002EBCC`'s list: `gDPSetHilite1Tile(1, hilite, 16, 16)`, `gsSPEndDisplayList()`, with
/// the highlight at (0, 0): its move with the view and the light (`func_8002EABC`) isn't
/// modelled (the renderer's texgen reads the view).
fn hilite_dl() -> Vec<(u32, u32)> {
    let mut d = kit_world::gbi::Dl::default();
    d.set_tile_size(1, 0, 0, (16 - 1) * 4, (16 - 1) * 4);
    d.end();
    d.0
}

/// `gActorSetupXluDL`: `gsDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 | Z_UPD)`,
/// `gsDPSetAlphaCompare(G_AC_THRESHOLD)`, `gsSPEndDisplayList()`. `ACTOR_SETUP_OPA_DL` is its
/// third command alone (`&gActorSetupXluDL[2]`: the end).
fn actor_setup_xlu_dl() -> Vec<(u32, u32)> {
    let mut d = kit_world::gbi::Dl::default();
    d.0.push((0xE200_001C, 0xC810_49F8));
    d.othermode_l(0, 2, 1);
    d.end();
    d.0
}

/// The bake of a skeleton (`dinolfos`), with the sheathed sword's lists (`sheathed`), opaque or
/// translucent (`xlu`).
pub fn bake_name(dinolfos: bool, sheathed: bool, xlu: bool) -> String {
    format!("En_Zf/{}{}_{}", if dinolfos { "dinolfos" } else { "lizalfos" }, if sheathed { "_sheathed" } else { "" }, if xlu { "xlu" } else { "opa" })
}

/// `EnZf_Draw`'s meshes: each skeleton after `Gfx_SetupDL_25Opa` / `25Xlu`, its sword drawn or
/// sheathed (`EnZf_OverrideLimbDraw`), opaque or translucent.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for dinolfos in [false, true] {
        for sheathed in [false, true] {
            for xlu in [false, true] {
                let limbs = if sheathed {
                    vec![
                        LimbOverride { limb: (ZF_LIMB_RIGHT_HAND_AND_SWORD - 1) as u8, file: OBJECT.into(), symbol: "gLizalfosRightHandDL".into() },
                        LimbOverride { limb: (ZF_LIMB_SHEATH - 1) as u8, file: OBJECT.into(), symbol: "gLizalfosSheathedSwordDL".into() },
                    ]
                } else {
                    Vec::new()
                };
                v.push(MeshBake {
                    name: bake_name(dinolfos, sheathed, xlu),
                    object: OBJECT.into(),
                    segments: vec![
                        (SEG_SETUP, BakeSegment::Commands(if xlu { actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
                        (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                        (SEG_HILITE, BakeSegment::Commands(hilite_dl())),
                    ],
                    prelude: vec![SEG_ALPHA],
                    body: BakeBody::Skeleton { file: OBJECT.into(), symbol: if dinolfos { SKEL_DINOLFOS } else { SKEL_LIZALFOS }.into(), limbs },
                });
            }
        }
    }
    v
}

/// `ThingKind::look`.
const LIZALFOS: usize = 0;
const DINOLFOS: usize = 1;

const DROPS_IN: Setting = Setting::new("drops_in", Kind::YesNo(false), "it isn't there until Link comes near, then falls in from above");
const TAKES_TURNS: Setting = Setting::new("takes_turns", Kind::YesNo(false), "of those in its room that do, only one fights; the others keep away from Link, and can't be hit, until it has had enough or is beaten");

/// `health` as the original has it, if it isn't set.
const fn settings(health: f32) -> [Setting; 6] {
    [DROPS_IN, TAKES_TURNS, enemy::health(health), enemy::hurts(0.5), enemy::DROPS, enemy::STAYS_BEATEN]
}
const LIZALFOS_SETTINGS: &[Setting] = &settings(6.0);
const DINOLFOS_SETTINGS: &[Setting] = &settings(12.0);

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: enemy::FACTS, acts: &[] },
        id: ACTOR_EN_ZF,
        category: ACTORCAT_ENEMY,
        flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: OBJECT,
        needs: &[],
        look,
        init: EnZf::init,
    }
}

pub static KINDS: [ThingKind; 2] = [
    kind("enemies/lizalfos", "a Lizalfos: a big lizard with a sword, that goes for Link wherever he is in its room, circles him and dodges arrows", LIZALFOS_SETTINGS, LIZALFOS),
    kind("enemies/dinolfos", "a Dinolfos: a tougher and faster Lizalfos, that leaps back or at Link when he swings his sword", DINOLFOS_SETTINGS, DINOLFOS),
];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    WaitAppear,
    Idle,
    MainWalk,
    JumpForwards,
    TurnTowardsPlayer,
    Sidestep,
    Attack,
    AttackBounced,
    JumpBackwards,
    Stunned,
    PairedJumpAwayStartTurnAround,
    PairedIdleHop,
    PairedJumpAway,
    PairedEngageCombat,
    Damaged,
    JumpAttack,
    CirclePlayer,
    Die,
}

impl Func {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Func::WaitAppear => "EnZf_WaitAppear",
            Func::Idle => "EnZf_Idle",
            Func::MainWalk => "EnZf_MainWalk",
            Func::JumpForwards => "EnZf_JumpForwards",
            Func::TurnTowardsPlayer => "EnZf_TurnTowardsPlayer",
            Func::Sidestep => "EnZf_Sidestep",
            Func::Attack => "EnZf_Attack",
            Func::AttackBounced => "EnZf_AttackBounced",
            Func::JumpBackwards => "EnZf_JumpBackwards",
            Func::Stunned => "EnZf_Stunned",
            Func::PairedJumpAwayStartTurnAround => "EnZf_Paired_JumpAwayStartTurnAround",
            Func::PairedIdleHop => "EnZf_Paired_IdleHop",
            Func::PairedJumpAway => "EnZf_Paired_JumpAway",
            Func::PairedEngageCombat => "EnZf_Paired_EngageCombat",
            Func::Damaged => "EnZf_Damaged",
            Func::JumpAttack => "EnZf_JumpAttack",
            Func::CirclePlayer => "EnZf_CirclePlayer",
            Func::Die => "EnZf_Die",
        }
    }
}

struct Anims {
    walk: Anim,
    land_on_feet: Anim,
    jump: Anim,
    slash: Anim,
    idle: Anim,
    /// `D_80B4A280`: `gZfRunAwayJumpAnim`, `gZfRunAwayAirborneAnim`, `gZfRunAwayLandAnim`.
    run_away: [Anim; 3],
    run_away_turn_around: Anim,
    turn_around_unsheath_sword: Anim,
    die: Anim,
    damaged: Anim,
    walk_sideways: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Zf: {e:#}")).ok();
        Some(Anims {
            walk: get("gZfWalkAnim")?,
            land_on_feet: get("gZfLandOnFeetAnim")?,
            jump: get("gZfJumpAnim")?,
            slash: get("gZfSlashAnim")?,
            idle: get("gZfIdleAnim")?,
            run_away: [get("gZfRunAwayJumpAnim")?, get("gZfRunAwayAirborneAnim")?, get("gZfRunAwayLandAnim")?],
            run_away_turn_around: get("gZfRunAwayTurnAroundAnim")?,
            turn_around_unsheath_sword: get("gZfTurnAroundUnsheathSword")?,
            die: get("gZfDieAnim")?,
            damaged: get("gZfDamagedAnim")?,
            walk_sideways: get("gZfWalkSidewaysAnim")?,
        })
    }
}

/// What it reads of Player (`GET_PLAYER(play)`).
#[derive(Default, Clone, Copy)]
struct PlayerView {
    rot_y: i16,
    state1: u32,
    melee_weapon_state: i8,
    focus_actor: Option<ActorHandle>,
}

fn player_view(play: &PlayState) -> PlayerView {
    play.player
        .and_then(|h| play.actors.downcast::<Player>(h))
        .map(|p| PlayerView { rot_y: p.actor.shape_rot.y, state1: p.state1, melee_weapon_state: p.melee_weapon_state, focus_actor: p.focus_actor })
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

/// `Actor_GetProjectileActor`: the first hookshot tip or arrow in the item-action list (newest
/// first), within `radius` of `ref_actor`, still flying, whose next ten frames' path (`speed × 10`
/// along its yaw, `velocity.y + gravity × 10` up) crosses `ref_actor`'s cylinder (`colChkInfo`'s
/// radius and height: `CollisionCheck_CylSideVsLineSeg`). @bug (game): the "still flying" check reads
/// every projectile as a hookshot (`ArmsHook`'s `timer`, at 0x210); for an arrow that's the top half
/// of `unk_210.x`, so an arrow at x 0 (to 16 bits) is skipped.
fn actor_get_projectile_actor(play: &PlayState, ref_actor: &Actor, radius: f32) -> Option<ActorHandle> {
    play.actors.category(ACTORCAT_ITEMACTION).iter().copied().find(|&h| {
        let Some(a) = play.actors.get(h) else { return false };
        let p = a.base();
        if p.id != ACTOR_ARMS_HOOK && p.id != ACTOR_EN_ARROW {
            return false;
        }
        // ((ArmsHook*)actor)->timer == 0.
        let any = a.as_any();
        let timer_zero = match (any.downcast_ref::<ArmsHook>(), any.downcast_ref::<EnArrow>()) {
            (Some(hook), _) => hook.timer == 0,
            (_, Some(arrow)) => arrow.unk_210.x.to_bits() >> 16 == 0,
            _ => true,
        };
        if ref_actor.world_pos.distance(p.world_pos) > radius || timer_zero {
            return false;
        }
        let delta = Vec3::new((p.speed_xz * 10.0) * sin_s(p.world_rot.y), p.velocity.y + (p.gravity * 10.0), (p.speed_xz * 10.0) * cos_s(p.world_rot.y));
        let (mut sp90, mut sp84) = (Vec3::ZERO, Vec3::ZERO);
        let c = &ref_actor.col_chk_info;
        cyl_side_vs_line_seg(c.cyl_radius as f32, c.cyl_height as f32, 0.0, ref_actor.world_pos, p.world_pos, p.world_pos + delta, &mut sp90, &mut sp84) != 0
    })
}

pub struct EnZf {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    /// `action` (`EnZfAction`).
    pub action: i32,
    pub action_state: i32,
    pub func: Func,
    pub head_rot: i16,
    pub head_rot_step: i16,
    pub timer: i32,
    /// `timer2`: the Dinolfos's head shake after a slash; how long until one whose turn it is engages.
    pub timer2: i16,
    pub frozen_timer: i16,
    pub no_floor_ahead: bool,
    pub is_sword_sheathed: bool,
    /// Another of those that take turns with it is fighting (`sPairedInactiveType`).
    pub waits: bool,
    /// The way it jumps to get away from Link.
    way: i16,
    /// How high over its floor it waits to drop in.
    waits_at: f32,
    /// Its health when it's whole.
    full_health: u8,
    pub alpha: u8,
    pub dodge_speed: f32,
    pub dodge_velocity_y: f32,
    pub last_damage_reaction: u8,
    /// `swordBlureEffectIndex`: the sword's trail (`TOTAL_EFFECT_COUNT` with no slot).
    pub sword_blure_effect_index: usize,
    pub body_collider: ColliderCylinder,
    pub sword_collider: ColliderQuad,
    pub right_foot_pos: Vec3,
    pub left_foot_pos: Vec3,
    pub body_parts_pos: [Vec3; 9],
}

impl EnZf {
    fn dinolfos(&self) -> bool {
        self.thing.kind.look == DINOLFOS
    }

    /// The others in its room that take turns with it: alive, and down on the floor.
    fn others(&self, play: &PlayState) -> Vec<ActorHandle> {
        if !self.thing.settings.yes(TAKES_TURNS.name) {
            return vec![];
        }
        let with_it = |z: &EnZf| {
            z.thing.settings.yes(TAKES_TURNS.name) && z.actor.room == self.actor.room && !z.actor.killed && z.actor.col_chk_info.health > 0 && z.action != ENZF_ACTION_WAIT_APPEAR
        };
        play.actors.category(ACTORCAT_ENEMY).iter().copied().filter(|&h| Some(h) != play.cur_actor && play.actors.downcast::<EnZf>(h).is_some_and(with_it)).collect()
    }

    /// Whether one of them waits, or one doesn't.
    fn another(&self, play: &PlayState, waits: bool) -> bool {
        self.others(play).into_iter().any(|h| play.actors.downcast::<EnZf>(h).is_some_and(|z| z.waits == waits))
    }

    fn anim(&self, f: impl Fn(&Anims) -> &Anim) -> Option<Anim> {
        self.anims.as_ref().map(|a| f(a).clone())
    }

    /// `Animation_GetLastFrame`.
    fn last_frame(&self, f: impl Fn(&Anims) -> &Anim) -> f32 {
        self.anims.as_ref().map(|a| f(a).last_frame()).unwrap_or(0.0)
    }

    /// `Animation_Change(anim, speed, start, end, mode, morph)`; `end` `None` the last frame.
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, end: Option<f32>, mode: u8, morph: f32) {
        if let Some(a) = self.anim(f) {
            let end = end.unwrap_or_else(|| a.last_frame());
            self.skel.change(a, speed, start, end, mode, morph);
        }
    }

    /// `Animation_MorphToLoop`.
    fn morph_to_loop(&mut self, f: impl Fn(&Anims) -> &Anim, morph: f32) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_LOOP, morph);
    }

    /// `Animation_PlayLoop`.
    fn play_loop(&mut self, f: impl Fn(&Anims) -> &Anim) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_LOOP, 0.0);
    }

    /// `Animation_PlayOnceSetSpeed`.
    fn play_once_set_speed(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32) {
        self.change(f, speed, 0.0, None, ANIMMODE_ONCE, 0.0);
    }

    /// `D_80B4A280[i]`.
    fn run_away_anim(i: i32) -> impl Fn(&Anims) -> &Anim {
        move |a: &Anims| &a.run_away[i.clamp(0, 2) as usize]
    }

    /// `EnZf_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: lockOnArrowOffset 2000, scale 15 / 1000, gravity -3.5.
        actor.target_arrow_offset = 2000.0;
        actor.scale = Vec3::splat(0.015);
        actor.gravity = -3.5;
        actor.target_mode = ATTENTION_RANGE_3;
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Feet, 90.0);
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        // EFFECT_BLURE1: white, p1 alpha 255 and p2 64 to 0, elemDuration 8, unkFlag 0, calcMode 2.
        let sword_blure_effect_index = play.effect_add(EffectInit::Blure(EffectBlureInit::One(EffectBlureInit1 {
            p1_start_color: [255, 255, 255, 255],
            p2_start_color: [255, 255, 255, 64],
            p1_end_color: [255, 255, 255, 0],
            p2_end_color: [255, 255, 255, 0],
            elem_duration: 8,
            unk_flag: 0,
            calc_mode: 2,
        })));
        let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
        actor.update_bg_check_info(&play.col, 75.0, 45.0, 45.0, flags);
        actor.col_chk_info.cyl_radius = 40;
        actor.col_chk_info.cyl_height = 100;
        let skel_name = if thing.kind.look == DINOLFOS {
            actor.col_chk_info.health = 12;
            actor.navi_enemy_id = NAVI_ENEMY_DINOLFOS;
            SKEL_DINOLFOS
        } else {
            actor.col_chk_info.health = 6;
            actor.navi_enemy_id = NAVI_ENEMY_LIZALFOS;
            SKEL_LIZALFOS
        };
        let mut sword_collider = ColliderQuad::new(&SWORD_QUAD_INIT);
        enemy::set_strength(&mut actor, &mut sword_collider.info.at_dmg_info.damage, &thing);
        let full_health = actor.col_chk_info.health;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, skel_name).map_err(|e| log::error!("En_Zf: {e:#}")).ok());
        let anims = Anims::load(play);
        // SkelAnime_Init(.., gZfIdleAnim, .., ZF_LIMB_MAX).
        let skel = SkelAnimeStd::init_flex(ZF_LIMB_MAX - 1, anims.as_ref().map(|a| a.idle.clone()));
        let mut this = EnZf {
            actor,
            thing,
            skel,
            skeleton,
            anims,
            action: ENZF_ACTION_WAIT_APPEAR,
            action_state: 1,
            func: Func::WaitAppear,
            head_rot: 0,
            head_rot_step: 0,
            timer: 0,
            timer2: 0,
            frozen_timer: 0,
            no_floor_ahead: false,
            is_sword_sheathed: false,
            waits: false,
            way: 0,
            waits_at: 0.0,
            full_health,
            alpha: 255,
            dodge_speed: 0.0,
            dodge_velocity_y: 0.0,
            last_damage_reaction: 0,
            sword_blure_effect_index,
            body_collider: ColliderCylinder::new(&BODY_CYLINDER_INIT),
            sword_collider,
            right_foot_pos: Vec3::ZERO,
            left_foot_pos: Vec3::ZERO,
            body_parts_pos: [Vec3::ZERO; 9],
        };
        if enemy::is_beaten(play, &this.thing) {
            this.actor.kill();
        } else if this.thing.settings.yes(DROPS_IN.name) {
            this.setup_wait_appear(play);
        } else {
            this.start(play);
        }
        Box::new(this)
    }

    /// It's there: it fights, or waits its turn (`idle` has it jump away).
    fn start(&mut self, play: &mut PlayState) {
        self.waits = self.another(play, false);
        self.setup_idle(play);
    }

    /// `EnZf_TestNoFloorAhead`: no ground `distance` ahead along `world.rot.y` (0: 30, the way its
    /// speed goes): `Actor_UpdateBgCheckInfo` there (the floor, water), the
    /// position and the flags put back.
    fn test_no_floor_ahead(&mut self, play: &PlayState, mut distance: f32) -> bool {
        if distance == 0.0 {
            distance = if self.actor.speed_xz >= 0.0 { 30.0 } else { -30.0 };
        }
        self.no_floor_at(play, self.actor.world_rot.y, distance)
    }

    /// The test of both `EnZf_TestNoFloorAhead` and `_Shape`: towards `yaw`.
    fn no_floor_at(&mut self, play: &PlayState, yaw: i16, distance: f32) -> bool {
        let prev_pos = self.actor.world_pos;
        let prev_bg_check_flags = self.actor.bg_check_flags;
        self.actor.world_pos.x += sin_s(yaw) * distance;
        self.actor.world_pos.z += cos_s(yaw) * distance;
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        self.actor.world_pos = prev_pos;
        let ret = self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0;
        self.actor.bg_check_flags = prev_bg_check_flags;
        ret
    }

    /// `EnZf_TestNoFloorAheadShape`: no ground at its speed ahead (`world.rot.y`), or `distance`
    /// along its facing (`shape.rot.y`).
    fn test_no_floor_ahead_shape(&mut self, play: &PlayState, distance: f32) -> bool {
        if self.actor.speed_xz != 0.0 && self.test_no_floor_ahead(play, self.actor.speed_xz) {
            return true;
        }
        self.no_floor_at(play, self.actor.shape_rot.y, distance)
    }

    /// `Actor_IsFacingPlayer`.
    fn is_facing_player(&self, max_angle: i16) -> bool {
        abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) < max_angle as i32
    }

    /// `EnZf_CanAttack`: one of several that take turns attacks
    /// unless Link is in `PLAYER_STATE1_13`/`_14`; the others
    /// unless Link's locked on to another enemy (the Dinolfos: not to an `En_Zf`, or one flashing).
    fn can_attack(&self, play: &PlayState) -> bool {
        let player = player_view(play);
        if self.another(play, true) {
            return player.state1 & (player::STATE1_13 | player::STATE1_14) == 0;
        }
        if !actor_other_is_locked_on(play, &self.actor) {
            return true;
        }
        if self.dinolfos() {
            let Some(focus) = player.focus_actor.and_then(|h| play.actors.actor(h)) else { return false };
            if focus.category != ACTORCAT_ENEMY {
                return true;
            }
            if focus.id != ACTOR_EN_ZF {
                return false;
            }
            if focus.color_filter_timer != 0 {
                return true;
            }
        }
        false
    }

    /// `EnZf_PickAction`.
    fn pick_action(&mut self, play: &mut PlayState) {
        let abs_rel_yaw_towards_player = abs16(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y));
        if abs_rel_yaw_towards_player >= 0x1B58 {
            self.setup_circle_player_slowly(play);
        } else if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 8 != 0 && self.can_attack(play) {
            self.setup_attack(play);
        } else {
            self.setup_idle(play);
        }
    }

    /// `EnZf_DinolfosPickAction`: Link's sword swung at it within 100: a jump attack (near a wall
    /// within 80, or every other frame within 90) or a jump back; an explosive within 80: round
    /// Link (a bombchu, or a wall behind: a jump attack at a bombchu coming at it) or a jump back.
    /// Whether it picked.
    fn dinolfos_pick_action(&mut self, play: &mut PlayState) -> bool {
        let abs_rel_wall_yaw = abs16(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y));
        if func_800354b4(play, &self.actor, 100.0, 0x5DC0, 0x2AA8, self.actor.shape_rot.y) {
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_i(abs_rel_wall_yaw) < 0x2EE0 && self.actor.xz_dist_to_player < 80.0 {
                self.setup_jump_attack(play);
            } else if self.actor.xz_dist_to_player < 90.0 && play.gameplay_frames % 2 != 0 {
                self.setup_jump_attack(play);
            } else {
                self.setup_jump_backwards(play);
            }
            return true;
        }
        if let Some(explosive) = actor_find_nearby(play, &self.actor, play.cur_actor, -1, ACTORCAT_EXPLOSIVE, 80.0) {
            let (e_id, e_pos, e_rot_y) = play.actors.actor(explosive).map(|e| (e.id, e.world_pos, e.world_rot.y)).unwrap_or_default();
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            // (absRelWallYaw < 0x2EE0 compares the s16: -0x8000 passes.)
            if (self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_rel_wall_yaw < 0x2EE0) || e_id == ACTOR_EN_BOM_CHU {
                if e_id == ACTOR_EN_BOM_CHU && self.actor.world_pos.distance(e_pos) < 80.0 && self.actor.shape_rot.y.wrapping_sub(e_rot_y).wrapping_add(-0x8000i32 as i16) < 0x3E80 {
                    self.setup_jump_attack(play);
                } else {
                    self.setup_circle_player(play, 4.0);
                }
            } else {
                self.setup_jump_backwards(play);
            }
            return true;
        }
        false
    }

    /// How high over its floor it can wait, at most the original's 300, with room for it under
    /// whatever is above: from over another floor it would land on that.
    fn room_above(&self, play: &PlayState) -> f32 {
        let floor = Vec3::new(self.actor.world_pos.x, self.actor.floor_height, self.actor.world_pos.z);
        let height = self.actor.col_chk_info.cyl_height as f32;
        let over = play.col.entity_line_test(floor + Vec3::Y * 20.0, floor + Vec3::Y * (300.0 + height), false, true, true, false);
        over.map_or(300.0, |(at, _)| (at.y - floor.y - height).clamp(0.0, 300.0))
    }

    /// `EnZf_SetupWaitAppear`: 300 above its floor, `gZfJumpAnim` held at frame 9, unseen and not
    /// targetable, until Link's within 160.
    fn setup_wait_appear(&mut self, play: &PlayState) {
        let last = self.last_frame(|a| &a.jump);
        self.change(|a| &a.jump, 0.0, 9.0, Some(last), ANIMMODE_LOOP, 0.0);
        self.waits_at = self.room_above(play);
        self.actor.world_pos.y = self.actor.floor_height + self.waits_at;
        self.alpha = 0;
        self.actor.shape_shadow_alpha = 0;
        self.timer = 10;
        self.action_state = 1;
        self.action = ENZF_ACTION_WAIT_APPEAR;
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.func = Func::WaitAppear;
    }

    /// `EnZf_WaitAppear`.
    fn wait_appear(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            if self.actor.xz_dist_to_player <= 160.0 {
                self.timer = 0;
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
            }
            self.actor.world_pos.y = self.actor.floor_height + self.waits_at;
        } else if self.alpha < 255 {
            self.alpha = self.alpha.wrapping_add(51);
        }
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 && self.action_state != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_ONGND);
            self.change(|a| &a.land_on_feet, 1.0, 0.0, Some(17.0), ANIMMODE_ONCE, 0.0);
            self.action_state = 0;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
            self.actor.world_pos.y = self.actor.floor_height;
            self.actor.velocity.y = 0.0;
            self.feet_dust(play);
        }
        if self.skel.update() {
            self.alpha = 255;
            self.start(play);
        }
        self.actor.shape_shadow_alpha = self.alpha;
    }

    /// The landing's dust at both feet (`Actor_SpawnFloorDustRing(.., 3, 2, 2, 0, 0, false)`).
    fn feet_dust(&self, play: &mut PlayState) {
        actor_spawn_floor_dust_ring(play, &self.actor, self.left_foot_pos, 3.0, 2, 2.0, 0, 0, false);
        actor_spawn_floor_dust_ring(play, &self.actor, self.right_foot_pos, 3.0, 2, 2.0, 0, 0, false);
    }

    /// `EnZf_SetupIdle`: 5 to 14 frames.
    fn setup_idle(&mut self, play: &mut PlayState) {
        self.change(|a| &a.idle, 1.0, 0.0, None, ANIMMODE_LOOP_INTERP, -4.0);
        self.action = ENZF_ACTION_IDLE;
        self.timer = ((play.rand.zero_one() * 10.0) + 5.0) as i32;
        self.actor.speed_xz = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.func = Func::Idle;
    }

    /// `EnZf_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.waits {
            self.paired_setup_jump_away_start_turn_around(play);
            return;
        }
        let player = player_view(play);
        let abs_yaw_towards_player_rel_to_head = abs16(self.actor.yaw_towards_player.wrapping_sub(self.head_rot).wrapping_sub(self.actor.shape_rot.y));
        self.skel.update();
        if self.react_to_projectile(play) {
            return;
        }
        if self.dinolfos() {
            if self.timer2 != 0 {
                self.timer2 -= 1;
                if abs_yaw_towards_player_rel_to_head < 0x1FFE {
                    self.timer2 = 0;
                } else {
                    return;
                }
            } else if self.dinolfos_pick_action(play) {
                return;
            }
        }
        let abs_yaw_diff_with_player = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
        if self.actor.xz_dist_to_player < 100.0 && player.melee_weapon_state != 0 && abs_yaw_diff_with_player >= 0x1F40 {
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.setup_circle_player_slowly(play);
        } else if self.timer != 0 {
            self.timer -= 1;
        } else {
            if self.is_facing_player(0x1555) {
                if self.actor.xz_dist_to_player < 200.0 && self.actor.xz_dist_to_player > 100.0 && play.rand.zero_one() < 0.3 {
                    if self.dinolfos() {
                        self.actor.world_rot.y = self.actor.yaw_towards_player;
                        self.actor.shape_rot.y = self.actor.yaw_towards_player;
                        self.setup_jump_forwards(play);
                    } else {
                        self.setup_circle_player_slowly(play);
                    }
                } else if play.rand.zero_one() > 0.3 {
                    self.setup_main_walk();
                } else {
                    self.setup_circle_player_slowly(play);
                }
            } else {
                self.setup_turn_towards_player();
            }
            if play.gameplay_frames & 0x5F == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
            }
        }
    }

    /// `EnZf_SetupMainWalk`: walking (and choosing what's next).
    fn setup_main_walk(&mut self) {
        self.morph_to_loop(|a| &a.walk, -4.0);
        self.action = ENZF_ACTION_MAIN_WALK;
        self.actor.speed_xz = 0.0;
        self.func = Func::MainWalk;
    }

    /// `EnZf_MainWalk`.
    fn main_walk(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        let mut extra_dist_from_player = 0.0;
        if self.react_to_projectile(play) {
            return;
        }
        if actor_other_is_locked_on(play, &self.actor) {
            extra_dist_from_player = 100.0;
        }
        if self.actor.xz_dist_to_player <= 70.0 + extra_dist_from_player {
            smooth_step_to_f(&mut self.actor.speed_xz, -8.0, 1.0, 0.5, 0.0);
        } else {
            smooth_step_to_f(&mut self.actor.speed_xz, 8.0, 1.0, 0.5, 0.0);
        }
        self.skel.play_speed = self.actor.speed_xz * 1.2;
        let abs_yaw_diff = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
        if self.actor.xz_dist_to_player < 150.0 && player.melee_weapon_state != 0 && abs_yaw_diff >= 0x1F40 {
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            if play.rand.zero_one() > 0.7 {
                self.setup_circle_player_slowly(play);
                return;
            }
        }
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        let before_cur_frame = (self.skel.cur_frame - self.skel.play_speed.abs()) as i32;
        let abs_play_speed = self.skel.play_speed.abs();
        if !self.is_facing_player(0x11C7) {
            if play.rand.zero_one() > 0.5 {
                self.setup_sidestep(play);
            } else {
                self.setup_idle(play);
            }
        } else if self.actor.xz_dist_to_player < 100.0 {
            if play.rand.zero_one() > 0.05 && self.can_attack(play) {
                self.setup_attack(play);
            } else if play.rand.zero_one() > 0.5 {
                self.setup_circle_player_slowly(play);
            } else {
                self.setup_idle(play);
            }
        } else if self.no_floor_ahead {
            self.setup_sidestep(play);
        } else if play.rand.zero_one() < 0.1 {
            self.setup_idle(play);
        }
        if self.dinolfos() {
            if !self.dinolfos_pick_action(play) {
                if self.actor.xz_dist_to_player < 180.0 && self.actor.xz_dist_to_player > 160.0 && self.is_facing_player(0x71C) {
                    if actor_is_locked_on(play, &self.actor) {
                        if play.rand.zero_one() < 0.1 {
                            self.actor.world_rot.y = self.actor.yaw_towards_player;
                            self.actor.shape_rot.y = self.actor.yaw_towards_player;
                            self.setup_jump_forwards(play);
                            return;
                        }
                    } else {
                        self.setup_circle_player_slowly(play);
                        return;
                    }
                }
            } else {
                return;
            }
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
        if prev_frame != self.skel.cur_frame as i32
            && ((before_cur_frame < 2 && abs_play_speed as i32 + prev_frame >= 4) || (before_cur_frame < 32 && abs_play_speed as i32 + prev_frame >= 34))
        {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_WALK);
        }
    }

    /// `EnZf_SetupJumpForwards`: 15 up, 10 on.
    fn setup_jump_forwards(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, 1.0, 0.0, Some(3.0), ANIMMODE_ONCE, -3.0);
        self.timer = 0;
        self.action_state = 1;
        self.actor.velocity.y = 15.0;
        self.actor.speed_xz = 10.0;
        self.action = ENZF_ACTION_JUMP_FORWARDS;
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_JUMP);
        self.func = Func::JumpForwards;
    }

    /// `EnZf_JumpForwards`.
    fn jump_forwards(&mut self, play: &mut PlayState) {
        if self.timer != 0 && self.actor.world_pos.y <= self.actor.floor_height {
            self.actor.world_pos.y = self.actor.floor_height;
            self.action_state = 0;
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
        }
        if self.skel.update() {
            if self.timer == 0 {
                self.change(|a| &a.land_on_feet, 3.0, 0.0, Some(17.0), ANIMMODE_ONCE, -3.0);
                self.timer = 10;
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_JUMP);
            } else {
                self.actor.speed_xz = 0.0;
                self.action_state = 0;
                self.setup_main_walk();
            }
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
        if self.dinolfos() && self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            if self.can_attack(play) {
                self.setup_attack(play);
            } else {
                self.setup_circle_player_slowly(play);
            }
        }
    }

    /// `EnZf_SetupTurnTowardsPlayer` (its speed is `EnZf_SetupIdle`'s 0, its only user's).
    fn setup_turn_towards_player(&mut self) {
        self.morph_to_loop(|a| &a.walk, -4.0);
        self.action = ENZF_ACTION_TURN_TOWARDS_PLAYER;
        self.func = Func::TurnTowardsPlayer;
    }

    /// `EnZf_TurnTowardsPlayer`: a quarter of the way plus 2000 a frame.
    fn turn_towards_player(&mut self, play: &mut PlayState) {
        if self.react_to_projectile(play) || (self.dinolfos() && self.dinolfos_pick_action(play)) {
            return;
        }
        let rel = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        let yaw_speed = if rel > 0 { ((rel as f32 * 0.25) + 2000.0) as i32 as i16 } else { ((rel as f32 * 0.25) - 2000.0) as i32 as i16 };
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(yaw_speed);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        let mut anim_play_speed = yaw_speed as f32 * 1.5;
        if rel > 0 {
            if anim_play_speed > 2.0 {
                anim_play_speed = 2.0;
            }
        } else if anim_play_speed < -2.0 {
            anim_play_speed = -2.0;
        }
        self.skel.play_speed = -anim_play_speed;
        self.skel.update();
        if self.is_facing_player(0x1555) {
            if play.rand.zero_one() > 0.8 {
                self.setup_sidestep(play);
            } else {
                self.setup_main_walk();
            }
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
    }

    /// `EnZf_SetupSidestepIfFloor`: side-stepping 20 to 29 frames.
    fn setup_sidestep(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.walk_sideways);
        self.actor.speed_xz = play.rand.centered_float(12.0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.timer = ((play.rand.zero_one() * 10.0) + 20.0) as i32;
        self.action_state = 0;
        self.action = ENZF_ACTION_SIDESTEP;
        self.dodge_speed = 0.0;
        self.func = Func::Sidestep;
    }

    /// The side-step's and the circling's turn at a wall or an edge.
    fn bounce_off_walls(&mut self, play: &mut PlayState) {
        let (speed, side) = (self.actor.speed_xz, self.actor.shape_rot.y.wrapping_add(0x3FFF));
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 || actor_test_floor_in_direction(&mut self.actor, play, speed, side) == 0 {
            let yaw = if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
                let dir = if self.actor.speed_xz >= 0.0 { self.actor.shape_rot.y.wrapping_add(0x3FFF) } else { self.actor.shape_rot.y.wrapping_sub(0x3FFF) };
                self.actor.wall_yaw.wrapping_sub(dir)
            } else {
                self.actor.speed_xz *= -0.8;
                0
            };
            if abs_i(yaw) > 0x4000 {
                self.actor.speed_xz *= -0.8;
                if self.actor.speed_xz < 0.0 {
                    self.actor.speed_xz -= 0.5;
                } else {
                    self.actor.speed_xz += 0.5;
                }
            }
        }
    }

    /// The side-step's and the circling's distance kept 70 to 90 from Link (170 to 190 while he's
    /// locked on to another): `dodgeSpeed` along its facing, where there's floor.
    fn keep_distance(&mut self, play: &mut PlayState) {
        let mut extra = 0.0;
        if actor_other_is_locked_on(play, &self.actor) {
            extra = 100.0;
        }
        if self.actor.xz_dist_to_player <= 70.0 + extra {
            smooth_step_to_f(&mut self.dodge_speed, -4.0, 1.0, 1.5, 0.0);
        } else if 90.0 + extra < self.actor.xz_dist_to_player {
            smooth_step_to_f(&mut self.dodge_speed, 4.0, 1.0, 1.5, 0.0);
        } else {
            smooth_step_to_f(&mut self.dodge_speed, 0.0, 1.0, 5.65, 0.0);
        }
        if self.dodge_speed != 0.0 && !self.test_no_floor_ahead_shape(play, self.dodge_speed) {
            self.actor.world_pos.x += sin_s(self.actor.shape_rot.y) * self.dodge_speed;
            self.actor.world_pos.z += cos_s(self.actor.shape_rot.y) * self.dodge_speed;
        }
    }

    /// `EnZf_Sidestep`.
    fn sidestep(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if self.react_to_projectile(play) || (self.dinolfos() && self.dinolfos_pick_action(play)) {
            return;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3A98);
        let player_yaw_opposite = player.rot_y.wrapping_add(-0x8000i32 as i16);
        if sin_s(player_yaw_opposite.wrapping_sub(self.actor.shape_rot.y)) >= 0.0 {
            self.actor.speed_xz -= 0.25;
            if self.actor.speed_xz < -8.0 {
                self.actor.speed_xz = -8.0;
            }
        } else if sin_s(player_yaw_opposite.wrapping_sub(self.actor.shape_rot.y)) < 0.0 {
            self.actor.speed_xz += 0.25;
            if self.actor.speed_xz > 8.0 {
                self.actor.speed_xz = 8.0;
            }
        }
        self.bounce_off_walls(play);
        self.keep_distance(play);
        if self.actor.speed_xz.abs() >= self.dodge_speed.abs() {
            self.skel.play_speed = self.actor.speed_xz * 0.75;
        } else if self.skel.play_speed < 0.0 {
            self.skel.play_speed = self.dodge_speed * -0.75;
        } else {
            self.skel.play_speed = self.dodge_speed * 0.75;
        }
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        let before_cur_frame = (self.skel.cur_frame - self.skel.play_speed.abs()) as i32;
        let abs_play_speed = self.skel.play_speed.abs();
        if prev_frame != self.skel.cur_frame as i32
            && ((before_cur_frame < 0xE && abs_play_speed as i32 + prev_frame >= 0x10) || (before_cur_frame < 0x1B && abs_play_speed as i32 + prev_frame >= 0x1D))
        {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_WALK);
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
        if cos_s(player_yaw_opposite.wrapping_sub(self.actor.shape_rot.y)) < -0.85 || self.timer == 0 {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 4 == 0 && self.can_attack(play) {
                self.setup_attack(play);
            } else {
                self.setup_idle(play);
            }
        } else if self.timer != 0 {
            self.timer -= 1;
        }
    }

    /// `EnZf_SetupAttack`: the slash at 1.25 (the Dinolfos 1.75).
    fn setup_attack(&mut self, play: &mut PlayState) {
        self.change(|a| &a.slash, 1.25, 0.0, None, ANIMMODE_ONCE, -4.0);
        if self.dinolfos() {
            self.skel.play_speed = 1.75;
        }
        self.sword_collider.base.at_flags &= !AT_BOUNCED;
        self.action = ENZF_ACTION_ATTACK;
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        self.actor.speed_xz = 0.0;
        self.func = Func::Attack;
    }

    /// `EnZf_Attack`: `NA_SE_EN_RIZA_ATTACK` at frame 10; at its end, the trail's gap, then idle
    /// (by chance, or Link 120 away), round him, or another slash.
    fn attack(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        self.actor.speed_xz = 0.0;
        if self.skel.cur_frame as i32 == 10 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_ATTACK);
        }
        if self.skel.update() {
            self.add_blure_space(play);
            if self.dinolfos() && !self.is_facing_player(0x1554) {
                self.setup_idle(play);
                self.timer = ((play.rand.zero_one() * 5.0) + 5.0) as i32;
                self.timer2 = ((play.rand.zero_one() * 20.0) + 100.0) as i32 as i16;
            } else if play.rand.zero_one() > 0.7 || self.actor.xz_dist_to_player >= 120.0 {
                self.setup_idle(play);
                self.timer = ((play.rand.zero_one() * 5.0) + 5.0) as i32;
            } else {
                self.actor.world_rot.y = self.actor.yaw_towards_player;
                if play.rand.zero_one() > 0.7 {
                    self.setup_circle_player_slowly(play);
                } else {
                    let abs_yaw_diff_with_player = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
                    if abs_yaw_diff_with_player <= 0x2710 {
                        let abs_rel_yaw_towards_player = abs16(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y));
                        if abs_rel_yaw_towards_player > 0x3E80 {
                            self.actor.world_rot.y = self.actor.yaw_towards_player;
                            self.setup_circle_player_slowly(play);
                        } else if player.state1 & (player::STATE1_4 | player::STATE1_13 | player::STATE1_14) != 0 {
                            if self.actor.is_targeted {
                                self.setup_attack(play);
                            } else {
                                self.setup_circle_player_slowly(play);
                            }
                        } else {
                            self.setup_attack(play);
                        }
                    } else {
                        self.setup_circle_player_slowly(play);
                    }
                }
            }
        }
    }

    /// `EnZf_SetupAttackBounced`: the slash backwards from 3 frames back.
    fn setup_attack_bounced(&mut self) {
        let f = self.skel.cur_frame - 3.0;
        self.change(|a| &a.slash, -1.0, f, Some(0.0), ANIMMODE_ONCE, 0.0);
        self.action = ENZF_ACTION_ATTACK_BOUNCED;
        self.func = Func::AttackBounced;
    }

    /// `EnZf_AttackBounced`.
    fn attack_bounced(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if play.rand.zero_one() > 0.7 {
                self.setup_idle(play);
            } else if play.rand.zero_one() > 0.2 && self.can_attack(play) {
                self.setup_attack(play);
            } else {
                self.setup_circle_player_slowly(play);
            }
        }
    }

    /// `EnZf_SetupJumpBackwards`: 15 up, 15 back.
    fn setup_jump_backwards(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, -1.0, 3.0, Some(0.0), ANIMMODE_ONCE, -3.0);
        self.timer = 0;
        self.action_state = 1;
        self.action = ENZF_ACTION_JUMP_BACKWARDS;
        self.actor.velocity.y = 15.0;
        self.actor.speed_xz = -15.0;
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_JUMP);
        self.func = Func::JumpBackwards;
    }

    /// `EnZf_JumpBackwards`.
    fn jump_backwards(&mut self, play: &mut PlayState) {
        if self.timer != 0 && self.actor.world_pos.y <= self.actor.floor_height {
            self.actor.world_pos.y = self.actor.floor_height;
            self.action_state = 0;
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
        }
        if self.skel.update() {
            if self.timer == 0 {
                self.change(|a| &a.land_on_feet, 3.0, 0.0, Some(17.0), ANIMMODE_ONCE, -3.0);
                self.timer = 10;
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_JUMP);
            } else if play.gameplay_frames % 2 != 0 {
                self.setup_circle_player_slowly(play);
            } else {
                self.setup_idle(play);
            }
        }
        if play.state_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
    }

    /// `EnZf_SetupStunned`: held at the hurt animation's first frame (ice: 36 frames of chunks).
    fn setup_stunned(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && (self.actor.velocity.y == 0.0 || self.actor.velocity.y == -4.0) {
            self.actor.speed_xz = 0.0;
            self.action_state = 0;
        } else {
            self.action_state = 1;
        }
        if self.last_damage_reaction == ENZF_DMG_REACT_ICE {
            self.frozen_timer = 36;
        } else {
            self.play_once_set_speed(|a| &a.damaged, 0.0);
        }
        audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        self.action = ENZF_ACTION_STUNNED;
        self.func = Func::Stunned;
    }

    /// `EnZf_Stunned`: until its colour's gone on the ground: dead, or a pick.
    fn stunned(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.actor.speed_xz < 0.0 {
                self.actor.speed_xz += 0.05;
            }
            self.action_state = 0;
        }
        if self.actor.color_filter_timer == 0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.actor.col_chk_info.health == 0 {
                // (The original's leaves nothing then.)
                enemy::set_beaten(play, &self.thing);
                enemy::leave_instead(play, &self.thing, self.actor.world_pos);
                self.setup_die(play);
            } else if !(self.dinolfos() && self.dinolfos_pick_action(play)) {
                let abs_rel_wall_yaw = abs16(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y));
                if self.dinolfos() && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_i(abs_rel_wall_yaw) < 0x2EE0 && self.actor.xz_dist_to_player < 90.0 {
                    self.actor.world_rot.y = self.actor.shape_rot.y;
                    self.setup_jump_attack(play);
                } else if !self.react_to_projectile(play) {
                    if !self.dinolfos() {
                        self.pick_action(play);
                    } else if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 4 != 0 && self.can_attack(play) {
                        self.setup_attack(play);
                    } else {
                        self.pick_action(play);
                    }
                }
            }
        }
    }

    /// A jump away towards `yaw`: its speed on and up, as far as the floor there
    /// needs: 107 or 220 on, else the first floor 117 to 317 on. None without a floor, or with a wall in
    /// the way.
    fn jump_towards(&mut self, play: &PlayState, yaw: i16) -> Option<(f32, f32)> {
        let (speed, up, far) = if !self.no_floor_at(play, yaw, 107.0) {
            (8.0, 12.0, 107.0)
        } else if !self.no_floor_at(play, yaw, 220.0) {
            (20.0, 15.0, 220.0)
        } else {
            let i = (1..=21).find(|&i| !self.no_floor_at(play, yaw, 107.0 + 10.0 * i as f32))? as f32;
            (8.0 + 1.2 * i, 12.0, 107.0 + 10.0 * i)
        };
        let from = self.actor.world_pos + Vec3::Y * 50.0;
        let to = from + Vec3::new(sin_s(yaw), 0.0, cos_s(yaw)) * (far + 30.0);
        play.col.entity_line_test(from, to, true, false, false, true).is_none().then_some((speed, up))
    }

    /// The way to jump to get away from Link: straight away, or as little to a side as it can be; with
    /// the jump's speed on and up. None in a corner.
    fn way_out(&mut self, play: &PlayState) -> Option<(i16, f32, f32)> {
        let away = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
        // The tests leave the floor they were over in it, or none.
        let was = self.actor.clone();
        let way = [0, 0x1800, -0x1800, 0x3000, -0x3000, 0x4800, -0x4800].into_iter().map(|turn| away.wrapping_add(turn)).find_map(|yaw| self.jump_towards(play, yaw).map(|(speed, up)| (yaw, speed, up)));
        self.actor = was;
        way
    }

    /// `EnZf_Paired_SetupJumpAwayStartTurnAround`: turning away from Link (twice the speed) towards
    /// where it's to jump.
    fn paired_setup_jump_away_start_turn_around(&mut self, play: &mut PlayState) {
        let mut anim_morph_frames = 0.0;
        if self.action <= ENZF_ACTION_DAMAGED {
            anim_morph_frames = -4.0;
        }
        self.change(|a| &a.run_away_turn_around, 2.0, 0.0, None, ANIMMODE_ONCE, anim_morph_frames);
        self.action = ENZF_ACTION_PAIRED_JUMP_AWAY_START_TURN_AROUND;
        self.actor.speed_xz = 0.0;
        self.way = self.way_out(play).map_or(self.actor.yaw_towards_player.wrapping_add(i16::MIN), |w| w.0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.func = Func::PairedJumpAwayStartTurnAround;
    }

    /// `EnZf_Paired_JumpAwayStartTurnAround`: its back to where it's to jump; at the end it jumps
    /// away, its sword sheathed.
    fn paired_jump_away_start_turn_around(&mut self) {
        smooth_step_to_s(&mut self.actor.world_rot.y, self.way.wrapping_add(i16::MIN), 1, 0x3E8, 0);
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if self.skel.update() {
            self.actor.world_rot.y = self.way;
            self.paired_setup_jump_away();
            self.is_sword_sheathed = true;
        }
    }

    /// `EnZf_Paired_SetupIdleHop`: hopping in place until its turn (`timer2`,
    /// `EnZf_Update`), jumping away from Link coming near.
    fn paired_setup_idle_hop(&mut self) {
        self.action_state = 0;
        self.change(Self::run_away_anim(0), 1.0, 0.0, None, ANIMMODE_ONCE, -4.0);
        self.action = ENZF_ACTION_PAIRED_IDLE_HOP;
        self.actor.speed_xz = 0.0;
        self.dodge_velocity_y = 0.0;
        self.dodge_speed = 0.0;
        self.func = Func::PairedIdleHop;
    }

    /// `EnZf_Paired_IdleHop`: facing away from Link; within 400 it jumps away, unless it's in
    /// a corner; else hops (the run-away jump's three parts in turn, 10 up), dodging by its hop.
    fn paired_idle_hop(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player.wrapping_add(-0x8000i32 as i16), 1, 0xFA0, 0);
        if self.actor.xz_dist_to_player < TOO_NEAR && self.action_state != 1 && self.way_out(play).is_some() {
            self.actor.shape_rot.y = self.actor.world_rot.y;
            self.paired_setup_jump_away_start_turn_around(play);
            return;
        }
        if self.action_state != 1 {
            self.react_to_projectile_set_dodge_speed(play);
        }
        if self.skel.update() {
            self.action_state += 1;
            if self.action_state >= 3 {
                self.action_state = 0;
            }
            if self.dodge_speed != 0.0 || self.dodge_velocity_y != 0.0 {
                self.action_state = 1;
            }
            let mut anim_end_frame = self.last_frame(Self::run_away_anim(self.action_state));
            match self.action_state {
                0 => {
                    self.actor.velocity.y = 0.0;
                    self.actor.world_pos.y = self.actor.floor_height;
                }
                1 => {
                    self.actor.velocity.y = self.dodge_velocity_y + 10.0;
                    self.actor.speed_xz = self.dodge_speed;
                    self.dodge_speed = 0.0;
                    self.dodge_velocity_y = 0.0;
                }
                2 => {
                    anim_end_frame = 3.0;
                    self.actor.world_pos.y = self.actor.floor_height;
                }
                _ => {}
            }
            self.change(Self::run_away_anim(self.action_state), 1.5, 0.0, Some(anim_end_frame), ANIMMODE_ONCE, 0.0);
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
    }

    /// `EnZf_Paired_SetupJumpAway`.
    fn paired_setup_jump_away(&mut self) {
        self.action_state = 0;
        if let Some(a) = self.anim(Self::run_away_anim(0)) {
            self.skel.play_once(a);
        }
        self.action = ENZF_ACTION_PAIRED_JUMP_AWAY;
        self.func = Func::PairedJumpAway;
    }

    /// `EnZf_Paired_JumpAway`: back first (facing away from where it goes), a jump the way out, and
    /// another where it lands; 550 from Link, or in a corner, it hops.
    fn paired_jump_away(&mut self, play: &mut PlayState) {
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
        }
        if self.action_state == 0 {
            let Some((yaw, speed, up)) = self.way_out(play) else {
                self.paired_setup_idle_hop();
                return;
            };
            self.actor.world_rot.y = yaw;
            self.actor.shape_rot.y = yaw.wrapping_add(i16::MIN);
            self.actor.speed_xz = speed;
            self.actor.velocity.y = up;
            if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
                self.actor.velocity.y += 8.0;
            }
            self.action_state = 1;
            self.play_once_set_speed(Self::run_away_anim(1), 1.0);
        } else if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_ONGND);
            self.actor.velocity.y = 0.0;
            self.actor.world_pos.y = self.actor.floor_height;
            self.actor.speed_xz = 0.0;
            self.feet_dust(play);
            if self.actor.xz_dist_to_player >= KEEPS_BACK {
                self.paired_setup_idle_hop();
            }
            self.action_state = 0;
            self.play_once_set_speed(Self::run_away_anim(0), 2.0);
        }
        self.skel.update();
    }

    /// `EnZf_Paired_SetupEngageCombat`: turning round and drawing its sword.
    fn paired_setup_engage_combat(&mut self) {
        if let Some(a) = self.anim(|a| &a.turn_around_unsheath_sword) {
            self.skel.play_once(a);
        }
        self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(-0x8000i32 as i16);
        self.action = ENZF_ACTION_PAIRED_ENGAGE_COMBAT;
        self.actor.speed_xz = 0.0;
        self.func = Func::PairedEngageCombat;
    }

    /// `EnZf_Paired_EngageCombat`: turning to Link from frame 26, the sword out at frame 22, then
    /// idle (`NA_SE_EN_RIZA_CRY`).
    fn paired_engage_combat(&mut self, play: &mut PlayState) {
        let yaw_towards_player = self.actor.yaw_towards_player;
        if self.skel.cur_frame >= 26.0 {
            smooth_step_to_s(&mut self.actor.shape_rot.y, yaw_towards_player, 1, 0x1770, 0);
        }
        if self.skel.update() {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
            self.actor.world_rot.y = yaw_towards_player;
            self.action_state = -1;
            self.setup_idle(play);
        }
        if self.skel.cur_frame == 22.0 {
            self.is_sword_sheathed = false;
        }
    }

    /// `EnZf_SetupDamaged`: knocked back 4 on the ground (`NA_SE_EN_RIZA_DAMAGE`).
    fn setup_damaged(&mut self, play: &mut PlayState) {
        self.change(|a| &a.damaged, 1.5, 0.0, None, ANIMMODE_ONCE, -4.0);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && (self.actor.velocity.y == 0.0 || self.actor.velocity.y == -4.0) {
            self.actor.speed_xz = -4.0;
            self.action_state = 0;
        } else {
            self.action_state = 1;
        }
        if self.dinolfos() {
            self.skel.play_speed = 4.5;
        }
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DAMAGE);
        self.action = ENZF_ACTION_DAMAGED;
        self.func = Func::Damaged;
    }

    /// `EnZf_Damaged`: at the hurt animation's end on the ground: one that has had enough waits, if
    /// another waits its turn; else a jump attack, a slash or a pick.
    fn damaged(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.actor.speed_xz < 0.0 {
                self.actor.speed_xz += 0.05;
            }
            self.action_state = 0;
        }
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0x1194, 0);
        if (self.dinolfos() && self.dinolfos_pick_action(play)) || !self.skel.update() || self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
            return;
        }
        if self.last_damage_reaction == ENZF_DMG_REACT_FLEE && self.another(play, true) {
            self.waits = true;
            self.paired_setup_jump_away_start_turn_around(play);
            return;
        }
        let abs_rel_wall_yaw = abs16(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y));
        if self.dinolfos() && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs_i(abs_rel_wall_yaw) < 0x2EE0 && self.actor.xz_dist_to_player < 90.0 {
            self.setup_jump_attack(play);
        } else if !self.react_to_projectile(play) {
            if !self.dinolfos() {
                self.actor.world_rot.y = self.actor.shape_rot.y;
                if !self.test_no_floor_ahead(play, 135.0) && self.actor.xz_dist_to_player < 90.0 {
                    self.setup_jump_attack(play);
                } else if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 4 == 0 {
                    self.setup_attack(play);
                } else {
                    self.pick_action(play);
                }
            } else if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 4 == 0 && self.can_attack(play) {
                self.setup_attack(play);
            } else {
                self.pick_action(play);
            }
        }
    }

    /// `EnZf_SetupJumpAttack`: 22 up, 7.5 on.
    fn setup_jump_attack(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, 1.0, 0.0, Some(3.0), ANIMMODE_ONCE, 0.0);
        self.timer = 0;
        self.action_state = 1;
        self.action = ENZF_ACTION_JUMP_ATTACK;
        self.actor.velocity.y = 22.0;
        self.actor.speed_xz = 7.5;
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_JUMP);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.func = Func::JumpAttack;
    }

    /// `EnZf_JumpAttack`: sparkles at its feet while rising; the slash's start in the air, its
    /// end landed (from frame 13, `NA_SE_EN_RIZA_ATTACK`).
    fn jump_attack(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if self.actor.velocity.y >= 5.0 {
            func_800355b8(play, self.left_foot_pos);
            func_800355b8(play, self.right_foot_pos);
        }
        if self.skel.update() {
            if self.timer == 0 {
                self.change(|a| &a.slash, 3.0, 0.0, Some(13.0), ANIMMODE_ONCE, -4.0);
                self.timer = 10;
            } else if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
                self.actor.world_rot.y = self.actor.yaw_towards_player;
                self.actor.shape_rot.y = self.actor.yaw_towards_player;
                self.actor.velocity.y = 0.0;
                self.actor.speed_xz = 0.0;
                self.actor.world_pos.y = self.actor.floor_height;
                self.setup_attack(play);
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_ATTACK);
                self.skel.cur_frame = 13.0;
            }
        }
    }

    /// `EnZf_SetupCirclePlayerIfFloor`: side-stepping round Link 5 to 14 frames, at 6 the way his
    /// facing turns from it.
    fn setup_circle_player_slowly(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.walk_sideways);
        let player_yaw = player_view(play).rot_y;
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if sin_s(player_yaw.wrapping_sub(self.actor.shape_rot.y)) >= 0.0 {
            self.actor.speed_xz = -6.0;
        } else if sin_s(player_yaw.wrapping_sub(self.actor.shape_rot.y)) < 0.0 {
            self.actor.speed_xz = 6.0;
        }
        self.dodge_speed = 0.0;
        self.action_state = 0;
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.timer = ((play.rand.zero_one() * 10.0) + 5.0) as i32;
        self.action = ENZF_ACTION_CIRCLE_PLAYER;
        self.func = Func::CirclePlayer;
    }

    /// `EnZf_CirclePlayer`: side-stepping round Link, faster the way his facing turns; at the
    /// end idle (Link turned from it), a slash within 100, a jump at him from 240 to 280, or the walk.
    fn circle_player(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        let mut extra_radius = 0.0;
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xBB8, 1);
        let player_yaw = player.rot_y;
        self.bounce_off_walls(play);
        if sin_s(player_yaw.wrapping_sub(self.actor.shape_rot.y)) >= 0.0 {
            self.actor.speed_xz += 0.125;
        } else {
            self.actor.speed_xz -= 0.125;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x4000);
        if actor_other_is_locked_on(play, &self.actor) {
            extra_radius = 100.0;
        }
        if self.actor.xz_dist_to_player <= 70.0 + extra_radius {
            smooth_step_to_f(&mut self.dodge_speed, -4.0, 1.0, 1.5, 0.0);
        } else if 90.0 + extra_radius < self.actor.xz_dist_to_player {
            smooth_step_to_f(&mut self.dodge_speed, 4.0, 1.0, 1.5, 0.0);
        } else {
            smooth_step_to_f(&mut self.dodge_speed, 0.0, 1.0, 5.65, 0.0);
        }
        if self.dodge_speed != 0.0 && !self.test_no_floor_ahead_shape(play, self.dodge_speed) {
            self.actor.world_pos.x += sin_s(self.actor.shape_rot.y) * self.dodge_speed;
            self.actor.world_pos.z += cos_s(self.actor.shape_rot.y) * self.dodge_speed;
        }
        if self.actor.speed_xz.abs() >= self.dodge_speed.abs() {
            self.skel.play_speed = -self.actor.speed_xz * 0.75;
        } else if self.skel.play_speed < 0.0 {
            self.skel.play_speed = self.dodge_speed * -0.75;
        } else {
            self.skel.play_speed = self.dodge_speed * 0.75;
        }
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        let before_cur_frame = (self.skel.cur_frame - self.skel.play_speed.abs()) as i32;
        let abs_play_speed = self.skel.play_speed.abs();
        if !(self.dinolfos() && self.dinolfos_pick_action(play)) {
            if self.timer == 0 {
                let yaw = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
                if yaw >= 0x3A98 {
                    self.setup_idle(play);
                    self.timer = ((play.rand.zero_one() * 5.0) + 1.0) as i32;
                } else {
                    self.actor.world_rot.y = self.actor.shape_rot.y;
                    if self.actor.xz_dist_to_player <= 100.0 && play.gameplay_frames % 4 == 0 && self.can_attack(play) {
                        self.setup_attack(play);
                    } else if self.actor.xz_dist_to_player < 280.0 && self.actor.xz_dist_to_player > 240.0 && !self.test_no_floor_ahead(play, 191.9956) && play.gameplay_frames % 2 == 0 {
                        self.setup_jump_forwards(play);
                    } else {
                        self.setup_main_walk();
                    }
                }
            } else {
                self.timer -= 1;
            }
            if prev_frame != self.skel.cur_frame as i32
                && ((before_cur_frame < 14 && abs_play_speed as i32 + prev_frame >= 16) || (before_cur_frame < 27 && abs_play_speed as i32 + prev_frame >= 29))
            {
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_WALK);
            }
            if play.gameplay_frames & 0x5F == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
            }
        }
    }

    /// `EnZf_SetupDie`: not targetable, `NA_SE_EN_RIZA_DEAD`; those that waited have half their
    /// health back, if they're under.
    fn setup_die(&mut self, play: &mut PlayState) {
        self.change(|a| &a.die, 1.5, 0.0, None, ANIMMODE_ONCE, -4.0);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && (self.actor.velocity.y == 0.0 || self.actor.velocity.y == -4.0) {
            self.actor.speed_xz = 0.0;
            self.action_state = 0;
        } else {
            self.action_state = 1;
        }
        self.action = ENZF_ACTION_DIE;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        for h in self.others(play) {
            if let Some(z) = play.actors.downcast_mut::<EnZf>(h) {
                z.actor.col_chk_info.health = z.actor.col_chk_info.health.max(z.full_health / 2);
            }
        }
        audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DEAD);
        self.func = Func::Die;
    }

    /// `EnZf_Die`: at the animation's end a prop, then fading 5 a frame and gone; falls at frames 10 and 18 (`NA_SE_EN_RIZA_DOWN`).
    fn die(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.15, 0.0);
            self.action_state = 0;
        }
        if self.skel.update() {
            if self.actor.category != ACTORCAT_PROP {
                // Actor_ChangeCategory(play, &play->actorCtx, &this->actor, ACTORCAT_PROP).
                self.actor.category = ACTORCAT_PROP;
                if let Some(me) = play.cur_actor {
                    play.actors.change_category(me, ACTORCAT_PROP);
                }
            }
            if self.alpha != 0 {
                self.alpha = self.alpha.wrapping_sub(5);
                self.actor.shape_shadow_alpha = self.alpha;
            } else {
                self.actor.kill();
            }
        } else {
            let temp_ft1 = self.skel.cur_frame as i32;
            if temp_ft1 == 10 || temp_ft1 == 18 {
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
            }
        }
    }

    /// `EnZf_UpdateHeadRot`: the Dinolfos shakes its head idle after a slash (`timer2`); else it
    /// turns to Link, 0x7D0 a frame, to 0x1CD7.
    fn update_head_rot(&mut self) {
        if self.dinolfos() && self.action == ENZF_ACTION_IDLE && self.timer2 != 0 {
            self.head_rot = (sin_s((self.timer2 as i32 * 0x578) as i16) * 10920.0) as i32 as i16;
        } else {
            let yaw_towards_player_rel_to_head = self.actor.yaw_towards_player.wrapping_sub(self.head_rot.wrapping_add(self.actor.shape_rot.y));
            self.head_rot_step = yaw_towards_player_rel_to_head.clamp(-0x7D0, 0x7D0);
            self.head_rot = self.head_rot.wrapping_add(self.head_rot_step);
            self.head_rot = self.head_rot.clamp(-0x1CD7, 0x1CD7);
        }
    }

    /// `EnZf_CheckCollide`: a hit (up to `ENZF_ACTION_STUNNED`; not one that waits, not fire or
    /// light magic): stunned (blue 80; ice too), or red 8 and hurt (one that falls under two thirds
    /// of its health, the original's 4 of 6, has had enough), or dead (a drop from table 4, 14 for the Dinolfos).
    fn check_collide(&mut self, play: &mut PlayState) {
        if self.body_collider.base.ac_flags & AC_HIT == 0 || self.action > ENZF_ACTION_STUNNED {
            return;
        }
        self.body_collider.base.ac_flags &= !AC_HIT;
        let reaction = self.actor.col_chk_info.damage_reaction;
        if self.waits || reaction == ENZF_DMG_REACT_6 {
            return;
        }
        self.last_damage_reaction = reaction;
        let elem = self.body_collider.info;
        self.actor.set_drop_flag(&elem, false);
        if reaction == ENZF_DMG_REACT_STUN || reaction == ENZF_DMG_REACT_ICE {
            if self.action != ENZF_ACTION_STUNNED {
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 120, COLORFILTER_BUFFLAG_OPA, 80);
                self.actor.apply_damage();
                self.setup_stunned(play);
            }
        } else {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_CRY);
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
            if self.actor.apply_damage() == 0 {
                let mut drop_params = DROP_TABLE_4;
                self.setup_die(play);
                if self.dinolfos() {
                    drop_params = DROP_TABLE_14;
                }
                enemy::beaten(play, &self.actor, &self.thing, drop_params);
                enemy_start_finishing_blow(play, &self.actor);
            } else {
                let c = &self.actor.col_chk_info;
                let enough = |health: i32| health * 3 < self.full_health as i32 * 2;
                if enough(c.health as i32) && !enough(c.health as i32 + c.damage as i32) {
                    self.last_damage_reaction = ENZF_DMG_REACT_FLEE;
                }
                self.setup_damaged(play);
            }
        }
    }

    /// `EnZf_SetupCirclePlayer`: round Link at `speed` (the Dinolfos twice as fast, half as long),
    /// 8 to 17 frames.
    fn setup_circle_player(&mut self, play: &mut PlayState, speed: f32) {
        self.morph_to_loop(|a| &a.walk_sideways, -1.0);
        self.timer = ((play.rand.zero_one() * 10.0) + 8.0) as i32;
        if self.dinolfos() {
            self.actor.speed_xz = 2.0 * speed;
            self.timer /= 2;
        } else {
            self.actor.speed_xz = speed;
        }
        self.action_state = 0;
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.action = ENZF_ACTION_CIRCLE_PLAYER;
        self.func = Func::CirclePlayer;
    }

    /// `EnZf_ReactToProjectile`: an arrow (or the hookshot) flying at it within 600: a jump attack
    /// (Link within 90 or no floor to either side, and floor 135 ahead; or the hookshot), else a
    /// dodge round Link (8 for one coming from ahead or behind, 4 from a side). Whether one came.
    fn react_to_projectile(&mut self, play: &mut PlayState) -> bool {
        let Some(projectile) = actor_get_projectile_actor(play, &self.actor, 600.0) else { return false };
        let (ppos, pid) = play.actors.actor(projectile).map(|a| (a.world_pos, a.id)).unwrap_or((self.actor.world_pos, 0));
        let rel_yaw_towards_projectile = vec3f_yaw(self.actor.world_pos, ppos).wrapping_sub(self.actor.shape_rot.y);
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        let mut no_floor_ahead_flags = 0;
        if self.test_no_floor_ahead(play, -8.0) {
            no_floor_ahead_flags |= 1;
        }
        if self.test_no_floor_ahead(play, 8.0) {
            no_floor_ahead_flags |= 2;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
        if ((self.actor.xz_dist_to_player < 90.0 || no_floor_ahead_flags == 3) && !self.test_no_floor_ahead(play, 135.0)) || pid == ACTOR_ARMS_HOOK {
            self.setup_jump_attack(play);
        } else {
            self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
            let direction_flags = if no_floor_ahead_flags == 0 { (play.gameplay_frames & 1) as i32 } else { no_floor_ahead_flags };
            let a = abs_i(rel_yaw_towards_projectile);
            if a < 0x2000 || a >= 0x6000 {
                self.setup_circle_player(play, if direction_flags & 1 != 0 { 8.0 } else { -8.0 });
            } else if a < 0x5FFF {
                self.setup_circle_player(play, if direction_flags & 1 != 0 { 4.0 } else { -4.0 });
            }
            // @bug (game): at exactly 0x5FFF no action is picked, yet it says one was.
        }
        true
    }

    /// `EnZf_ReactToProjectileSetDodgeSpeed`: the hopping one's dodge: 6 to a side (the way with
    /// floor), or a higher hop with floor to neither (5, or 10 from a side).
    fn react_to_projectile_set_dodge_speed(&mut self, play: &mut PlayState) -> bool {
        let mut dodge_velocity_y: i16 = 0;
        let Some(projectile) = actor_get_projectile_actor(play, &self.actor, 600.0) else { return false };
        let ppos = play.actors.actor(projectile).map(|a| a.world_pos).unwrap_or(self.actor.world_pos);
        let rel_yaw_towards_projectile = vec3f_yaw(self.actor.world_pos, ppos).wrapping_sub(self.actor.shape_rot.y);
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        let mut no_floor_ahead_flags = 0;
        if self.test_no_floor_ahead(play, -70.0) {
            no_floor_ahead_flags |= 1;
        }
        if self.test_no_floor_ahead(play, 70.0) {
            no_floor_ahead_flags |= 2;
        }
        self.actor.speed_xz = 0.0;
        // @bug (game): at exactly 0x5FFF dodgeSpeed is never set (the stack's garbage; 0 here).
        let mut dodge_speed: i16 = 0;
        let a = abs_i(rel_yaw_towards_projectile);
        let side = if a < 0x2000 || a > 0x5FFF {
            Some(5)
        } else if a < 0x5FFF {
            Some(10)
        } else {
            None
        };
        if let Some(up) = side {
            if no_floor_ahead_flags == 0 {
                dodge_speed = if play.gameplay_frames % 2 != 0 { 6 } else { -6 };
            } else {
                match no_floor_ahead_flags {
                    1 => dodge_speed = 6,
                    2 => dodge_speed = -6,
                    3 => {
                        dodge_velocity_y = up;
                        dodge_speed = 0;
                    }
                    _ => {}
                }
            }
        }
        self.dodge_speed = dodge_speed as f32;
        self.dodge_velocity_y = dodge_velocity_y as f32;
        true
    }

    /// `EffectBlure_AddSpace(Effect_GetByIndex(swordBlureEffectIndex))`.
    fn add_blure_space(&self, play: &mut PlayState) {
        if let Some(b) = play.effect_blure_mut(self.sword_blure_effect_index) {
            b.add_space();
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.func {
            Func::WaitAppear => self.wait_appear(play),
            Func::Idle => self.idle(play),
            Func::MainWalk => self.main_walk(play),
            Func::JumpForwards => self.jump_forwards(play),
            Func::TurnTowardsPlayer => self.turn_towards_player(play),
            Func::Sidestep => self.sidestep(play),
            Func::Attack => self.attack(play),
            Func::AttackBounced => self.attack_bounced(play),
            Func::JumpBackwards => self.jump_backwards(play),
            Func::Stunned => self.stunned(play),
            Func::PairedJumpAwayStartTurnAround => self.paired_jump_away_start_turn_around(),
            Func::PairedIdleHop => self.paired_idle_hop(play),
            Func::PairedJumpAway => self.paired_jump_away(play),
            Func::PairedEngageCombat => self.paired_engage_combat(play),
            Func::Damaged => self.damaged(play),
            Func::JumpAttack => self.jump_attack(play),
            Func::CirclePlayer => self.circle_player(play),
            Func::Die => self.die(play),
        }
    }

    /// `EnZf_OverrideLimbDraw`'s turn: the head's root back by `headRot` (the sheathed lists are
    /// the bakes').
    fn override_limb(limb: usize, rot: &mut [i16; 3], head_rot: i16) {
        if limb == ZF_LIMB_HEAD_ROOT {
            rot[1] = rot[1].wrapping_sub(head_rot);
        }
    }

    /// `EnZf_PostLimbDraw`'s frozen body part of a limb (`bodyPartsPos`).
    fn body_part(limb: usize) -> Option<usize> {
        Some(match limb {
            ZF_LIMB_HEAD => 0,
            ZF_LIMB_NECK => 1,
            ZF_LIMB_ARMOR => 2,
            ZF_LIMB_FOREARM => 3,
            ZF_LIMB_LEFT_FOREARM => 4,
            ZF_LIMB_BODY => 5,
            ZF_LIMB_RIGHT_HAND_AND_SWORD_ROOT => 6,
            ZF_LIMB_RIGHT_SHIN => 7,
            ZF_LIMB_LEFT_SHIN_ROOT => 8,
            _ => return None,
        })
    }
}

/// `rs.values`, `rs.switches`.
mod rs {
    pub const ALPHA: usize = 0;
    pub const DINOLFOS: usize = 0;
    pub const SHEATHED: usize = 1;
}

impl ActorImpl for EnZf {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnZf_Update`.
    fn update(&mut self, play: &mut PlayState) {
        // (`sPairedInactiveType`: the original's fighter hands over as it flees or dies.)
        if self.waits && self.actor.col_chk_info.health > 0 && !self.another(play, false) {
            self.waits = false;
            if self.action >= ENZF_ACTION_PAIRED_JUMP_AWAY_START_TURN_AROUND {
                self.timer2 = 90;
            }
        }
        self.check_collide(play);
        if self.actor.col_chk_info.damage_reaction != ENZF_DMG_REACT_6 {
            self.no_floor_ahead = false;
            if self.action_state != 1 && self.action != ENZF_ACTION_PAIRED_JUMP_AWAY {
                if self.actor.speed_xz != 0.0 {
                    self.no_floor_ahead = self.test_no_floor_ahead(play, self.actor.speed_xz * 1.5);
                }
                if !self.no_floor_ahead {
                    self.no_floor_ahead = self.test_no_floor_ahead(play, 0.0);
                }
            }
            if !self.no_floor_ahead {
                self.actor.move_forward();
            }
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info(&play.col, 25.0, 30.0, 60.0, flags);
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
                self.action_state = 1;
            }
            self.run_action(play);
        }
        if self.actor.col_chk_info.health > 0 {
            if self.action != ENZF_ACTION_ATTACK && self.action != ENZF_ACTION_STUNNED {
                self.update_head_rot();
            }
        }
        if self.action >= ENZF_ACTION_DIE {
            smooth_step_to_s(&mut self.head_rot, 0, 1, 0x7D0, 0);
            // timer2 is 0 while hopping until it's its turn to engage.
            if self.action <= ENZF_ACTION_PAIRED_IDLE_HOP && self.timer2 == 1 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                if self.actor.col_chk_info.health > 0 {
                    self.paired_setup_engage_combat();
                }
                self.timer2 -= 1;
            }
            if self.timer2 >= 2 {
                self.timer2 -= 1;
            }
        }
        self.actor.focus_pos = self.actor.world_pos;
        self.actor.focus_pos.y += 40.0;
        if self.actor.col_chk_info.health > 0 && self.alpha == 255 {
            self.body_collider.update(&self.actor);
            if self.actor.world_pos.y == self.actor.floor_height && self.action <= ENZF_ACTION_DAMAGED {
                play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.body_collider);
            }
            if !self.waits && !(self.actor.color_filter_timer != 0 && self.actor.color_filter_params & 0x4000 != 0) {
                play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
            }
        }
        if self.action == ENZF_ACTION_ATTACK && self.skel.cur_frame >= 14.0 && self.skel.cur_frame <= 20.0 {
            // (AC_HIT is never set: CollisionCheck_SetAC is never called on the sword.)
            if self.sword_collider.base.at_flags & AT_BOUNCED == 0 && self.sword_collider.base.ac_flags & AC_HIT == 0 {
                play.collision_check_set_at(&self.actor, COL_SWORD, &mut self.sword_collider);
            } else {
                self.sword_collider.base.at_flags &= !AT_BOUNCED;
                self.sword_collider.base.ac_flags &= !AC_HIT;
                self.setup_attack_bounced();
            }
        }
    }

    /// `EnZf_Draw`'s changes to the actor: `EnZf_PostLimbDraw` (the sword's quad and the trail's
    /// vertices from the sword's hand, the feet, the frozen body parts), then opaque and frozen, the
    /// ice: its colour held on, a chunk every 4 frames (`EffectSsEnIce_SpawnFlyingVec3f`).
    fn draw_update(&mut self, play: &mut PlayState) {
        let Some(skeleton) = self.skeleton.clone() else { return };
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        let joints = self.skel.joint_table.clone();
        let head_rot = self.head_rot;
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
        for (limb, m) in posts {
            let m = model * m;
            if limb == ZF_LIMB_RIGHT_HAND_AND_SWORD {
                let q1 = m.transform_point3(D_80B4A2BC);
                let q0 = m.transform_point3(D_80B4A2C8);
                let q3 = m.transform_point3(D_80B4A2D4);
                let q2 = m.transform_point3(D_80B4A2E0);
                self.sword_collider.set_vertices(q0, q1, q2, q3);
                let sp54 = m.transform_point3(D_80B4A2A4);
                let sp48 = m.transform_point3(D_80B4A2B0);
                if self.action == ENZF_ACTION_ATTACK {
                    if self.skel.cur_frame < 14.0 {
                        self.add_blure_space(play);
                    } else if self.skel.cur_frame < 20.0
                        && let Some(b) = play.effect_blure_mut(self.sword_blure_effect_index)
                    {
                        b.add_vertex(sp54, sp48);
                    }
                }
            }
            // Actor_SetFeetPos (on the limbs but the sword's hand: the feet shadow's places, the
            // same as leftFootPos and rightFootPos).
            match limb {
                ZF_LIMB_LEFT_FOOT_CLAWS => {
                    self.actor.shape_feet_pos[0] = m.transform_point3(D_80B4A298);
                    self.left_foot_pos = m.transform_point3(D_80B4A298);
                }
                ZF_LIMB_RIGHT_FOOT_CLAWS => {
                    self.actor.shape_feet_pos[1] = m.transform_point3(D_80B4A298);
                    self.right_foot_pos = m.transform_point3(D_80B4A298);
                }
                _ => {}
            }
            if self.frozen_timer != 0
                && let Some(i) = Self::body_part(limb)
            {
                self.body_parts_pos[i] = m.transform_point3(D_80B4A2EC);
            }
        }
        if self.alpha == 255 && self.frozen_timer != 0 {
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            self.frozen_timer -= 1;
            if self.frozen_timer & 3 == 0 {
                let i = (self.frozen_timer >> 2) as usize;
                let pos = self.body_parts_pos.get(i).copied().unwrap_or(Vec3::ZERO);
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| kit_world::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                play.effect_ss_en_ice_spawn_flying_vec3f(me, pos, [150, 150, 150, 250], [235, 245, 255], 1.4);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut st = RenderState::of(&self.actor);
        st.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        st.angles = vec![self.head_rot];
        st.values = vec![self.alpha as f32];
        st.switches = vec![self.dinolfos() as u32, self.is_sword_sheathed as u32];
        st
    }

    /// `EnZf_Draw`: the skeleton, opaque at alpha 255 (`ACTOR_SETUP_OPA_DL`), else translucent
    /// (`gActorSetupXluDL`), its env alpha; the head turned.
    fn draw(&self, st: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&st.joints, &self.skeleton) else { return };
        let [head_rot] = st.angles.as_slice() else { return };
        let (v, sw) = (&st.values, &st.switches);
        if v.is_empty() || sw.len() < 2 {
            return;
        }
        let (dinolfos, sheathed) = (&sw[rs::DINOLFOS], &sw[rs::SHEATHED]);
        let alpha = v[rs::ALPHA].clamp(0.0, 255.0) as u8;
        let bones = skeleton.pose_override(&joints.rot, |limb, _, rot| {
            Self::override_limb(limb, rot, *head_rot);
            Mat4::IDENTITY
        });
        let xlu = alpha < 255;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, alpha]);
        let mesh = MeshKey::named(keys::bake(&bake_name(*dinolfos != 0, *sheathed != 0, xlu)));
        let cmd = DrawCmd { mesh, transform: actor_draw_matrix(st), bones, params: DrawParams { segments: Some(sv), ..Default::default() } };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
    }

    /// `EnZf_Destroy`: the trail freed.
    fn destroy(&mut self, play: &mut PlayState) {
        play.effect_delete(self.sword_blure_effect_index);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            COL_SWORD => Some(ColliderMut::Quad(&mut self.sword_collider)),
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
