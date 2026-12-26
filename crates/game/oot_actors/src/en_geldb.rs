//! `En_GeldB` (`ovl_En_GeldB/z_en_geldb.c`): the Gerudo thief of the Thieves' Hideout, in red with two
//! swords: each of the four captured carpenters has one for a keeper.
//!
//! - **Waiting** (`EnGeldB_Wait`): unseen 120 above the floor until her switch (`home.rot.z`, which the
//!   carpenter's plea sets: `En_Daiku`), then with Link within 300 she drops in to the mini-boss music.
//! - **Fighting**: at Link to within 40 to 55 (`EnGeldB_Advance`), round him (`EnGeldB_Circle`), a
//!   side-step (`EnGeldB_Sidestep`), a somersault back or over at him (`EnGeldB_RollBack`,
//!   `EnGeldB_RollForward`), a slash (`EnGeldB_Slash`), and from 150 to 210 the **spin attack**
//!   (`EnGeldB_SpinAttack`). She blocks half his swings with her crossed swords
//!   (`EnGeldB_Block`: the two triangles in front of her, metal), spins out of a jump slash
//!   (`EnGeldB_SpinDodge`), and answers arrows and bombs (`EnGeldB_DodgeRanged`,
//!   `EnGeldB_ReactToPlayer`). Both attacks do 8.
//! - **The spin attack landing** beats him outright: he's knocked down (`PLAYER_CSACTION_24`), she
//!   laughs (text 0x6003), and 30 frames after her second swing he's thrown out as when caught
//!   (`EnGeldB_Draw`: the valley without the hookshot, the cell with it).
//! - **20 health**: a hit makes her flinch back; nuts, the boomerang and the hookshot stun her 80
//!   frames, ice too (with its chunks). Beaten she lets her cell's key fall (`keyFlag`), goes down
//!   and leaps away (`EnGeldB_Flee`).
//!
//! The whole overlay is ported. `EnGeldB_Draw` is `gGerudoRedSkel` after `Gfx_SetupDL_25Opa` with the
//! eyes on segment 8, `EnGeldB_OverrideLimbDraw`'s env colours by limb (red cloth, brown hair, the
//! swords' blue with a white prim) as three bakes on the same pose ([`red_bakes`], which `En_Ge3`
//! shares). `draw_update` has the draw's side: `EnGeldB_PostLimbDraw` (the right sword's quad and
//! trail, the feet, the frozen body parts), the block's triangles, the end of the spin attack.
//!
//! `@bug (game)`s kept: a projectile's 600 is compared with the square root of the distance (so it's
//! 360000: always near, `EnGeldB_DodgeRanged`), and her stand-off between 40 and 45 can't be
//! reached (`EnGeldB_Circle`, `_SpinDodge`, `_Sidestep`: at 45 and under she backs off, over 40
//! closes in).
//!
//! Placed by the original in the Thieves' Hideout (`gerudoway`), rooms 1 (0x0A00), 2 (0x0C00), 4
//! (0x0E00) and 5 (0x0F00), switches 0x10 to 0x13.
//!
//! Params: `keyFlag` bits 8 to 15 (the collectible flag of the small key she drops; 0 none: with the flag
//! set she isn't there); bits 0 to 7 kept and read by nothing (0). `switchFlag`: the placement's
//! `rot.z`: she drops in once it's set.
//! Flags: reads the collectible flag `keyFlag` and the switch `switchFlag`; throwing Link out reads
//! EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_ENEMY, ACTORCAT_EXPLOSIVE, ActorImpl, ActorProfile, actor_find_nearby, actor_is_locked_on, actor_other_is_locked_on, actor_set_player_knockback_large_no_damage,
    actor_spawn_floor_dust_ring, actor_test_floor_in_direction, audio_play_actor_sfx2, cur_sfx_pos, enemy_start_finishing_blow, func_800354b4, func_800355b8,
};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::audio::sfx::NA_SE_EN_GOMA_JR_FREEZE;
use oot_game::collision_check::*;
use oot_game::effect::EffectInit;
use oot_game::effect::blure::{EffectBlureInit, EffectBlureInit1};
use oot_game::event_chk_inf;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_LOOP_INTERP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::en_eiyer::is_facing_player;
use crate::en_ge1::{EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL, throw_player_out};
use crate::en_item00::{ITEM00_SMALL_KEY, item_drop_collectible};
use crate::en_wf::ACTOR_EN_BOM_CHU;
use crate::en_zf::{NA_BGM_MINI_BOSS, NA_SE_EN_RIZA_DOWN};
use crate::player::Player;

/// `ACTOR_EN_GELDB` (`actor_table.h`: 0x0197).
pub const ACTOR_EN_GELDB: i16 = 0x0197;
/// `OBJECT_GELDB`.
pub const OBJECT: &str = "object_geldb";
pub(crate) const SKEL: &str = "gGerudoRedSkel";

/// `En_GeldB_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GELDB,
    name: "En_GeldB",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_NOSHIFT(params, 8, 8)`, `keyFlag >> 8`.
pub const KEY_FLAG: Field = Field::params("keyFlag", 8, 8, Kind::CollectibleFlag, "the small key she drops (0: none); once it's taken she isn't there");
/// `this->actor.home.rot.z`.
pub const SWITCH_FLAG: Field = Field::rot("switchFlag", Source::RotZ, 0, 16, Kind::SwitchFlag, "she drops in once it's set (her carpenter's plea sets it)");

/// En_GeldB's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[KEY_FLAG, SWITCH_FLAG],
    flags: &[
        FlagUse::new(Flag::Collectible("keyFlag")).reads().note("her key's been taken: she isn't there"),
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("she drops in"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL)).reads().note("Link beaten: been in the cell before").indirect("en_ge1::throw_player_out"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6003).cond("her spin attack beats Link").note("don't take us so lightly!"),
        TextLine::new(0x0654).cond("C-Up while it's targeted").note("Navi: a Gerudo Thief: when she drops her guard"),
    ],
};

/// `EnGeldBDamageReaction`.
pub const GELDB_DMG_REACT_NORMAL: u8 = 0x0;
pub const GELDB_DMG_REACT_STUN: u8 = 0x1;
pub const GELDB_DMG_REACT_UNK_6: u8 = 0x6;
pub const GELDB_DMG_REACT_UNK_D: u8 = 0xD;
pub const GELDB_DMG_REACT_UNK_E: u8 = 0xE;
pub const GELDB_DMG_REACT_FREEZE: u8 = 0xF;

// The sounds (`include/tables/sfx/`).
/// `NA_SE_EN_STAL_JUMP` (0x386C).
pub const NA_SE_EN_STAL_JUMP: u16 = 0x386C;
/// `NA_SE_EN_GERUDOFT_ATTACK` (0x3998).
pub const NA_SE_EN_GERUDOFT_ATTACK: u16 = 0x3998;
/// `NA_SE_EN_GERUDOFT_DAMAGE` (0x3999).
pub const NA_SE_EN_GERUDOFT_DAMAGE: u16 = 0x3999;
/// `NA_SE_EN_GERUDOFT_DEAD` (0x399A).
pub const NA_SE_EN_GERUDOFT_DEAD: u16 = 0x399A;
/// `NA_SE_EN_MUSI_LAND` (0x39A0): her steps.
pub const NA_SE_EN_MUSI_LAND: u16 = 0x39A0;
/// `NA_SE_EN_TWINROBA_YOUNG_LAUGH` (0x39B9).
pub const NA_SE_EN_TWINROBA_YOUNG_LAUGH: u16 = 0x39B9;
/// `NA_SE_EN_GERUDOFT_BREATH` (0x39C6).
pub const NA_SE_EN_GERUDOFT_BREATH: u16 = 0x39C6;
/// `NA_SE_SY_TRE_BOX_APPEAR` (0x4807).
pub const NA_SE_SY_TRE_BOX_APPEAR: u16 = 0x4807;

/// `NAVI_ENEMY_GERUDO_THIEF` (`actor.h`: 0x54).
pub const NAVI_ENEMY_GERUDO_THIEF: u8 = 0x54;
/// `PLAYER_CSACTION_24`: knocked down (`gPlayerAnim_link_normal_back_downA`).
pub const PLAYER_CSACTION_24: u8 = 24;
/// `PLAYER_MWA_JUMPSLASH_START` (`player.h`: 17).
const PLAYER_MWA_JUMPSLASH_START: usize = 17;

/// `GerudoRedLimb` (`object_geldb.xml`, 1-based).
pub const GERUDO_RED_LIMB_TORSO: usize = 2;
pub const GERUDO_RED_LIMB_NECK: usize = 3;
pub const GERUDO_RED_LIMB_VEIL: usize = 5;
pub const GERUDO_RED_LIMB_HEAD: usize = 6;
pub const GERUDO_RED_LIMB_R_UPPER_ARM: usize = 7;
pub const GERUDO_RED_LIMB_R_SWORD: usize = 11;
pub const GERUDO_RED_LIMB_L_UPPER_ARM: usize = 12;
pub const GERUDO_RED_LIMB_L_SWORD: usize = 16;
pub const GERUDO_RED_LIMB_L_FOOT: usize = 19;
pub const GERUDO_RED_LIMB_R_FOOT: usize = 22;
pub const GERUDO_RED_LIMB_WAIST: usize = 23;
pub const GERUDO_RED_LIMB_MAX: usize = 24;

/// `sBodyCylinderInit`: hit by Player (0xFFCFFFFF); 20 by 50.
const BODY_CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT5, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK1,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 50, y_shift: 0, pos: [0, 0, 0] },
};

const BLOCK_TRIS_INFO: ColliderElementInit = ColliderElementInit {
    elem_material: ELEM_MATERIAL_UNK2,
    at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
    ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFC1_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
    at_elem_flags: ATELEM_NONE,
    ac_elem_flags: ACELEM_ON,
    oc_elem_flags: OCELEM_NONE,
};
/// `sBlockTrisInit`, `sBlockTrisElementsInit`: the crossed swords, metal and hard (0xFFC1FFFF).
const BLOCK_TRIS_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_TRIS };
const BLOCK_TRIS_ELEMENTS_INIT: [ColliderTrisElementInit; 2] = [
    ColliderTrisElementInit { info: BLOCK_TRIS_INFO, vtx: [Vec3::new(-10.0, 14.0, 2.0), Vec3::new(-10.0, -6.0, 2.0), Vec3::new(9.0, 14.0, 2.0)] },
    ColliderTrisElementInit { info: BLOCK_TRIS_INFO, vtx: [Vec3::new(-10.0, -6.0, 2.0), Vec3::new(9.0, -6.0, 2.0), Vec3::new(9.0, 14.0, 2.0)] },
];

/// `sSwordQuadInit`: 8.
const SWORD_QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL | ATELEM_UNK7,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// The colliders' ids (`collider_mut`).
pub const COL_BODY: u8 = 0;
pub const COL_SWORD: u8 = 1;
pub const COL_BLOCK: u8 = 2;

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, GELDB_DMG_REACT_STUN),   // Deku nut
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Deku stick
        dmg_entry(1, GELDB_DMG_REACT_NORMAL), // Slingshot
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Explosive
        dmg_entry(0, GELDB_DMG_REACT_STUN),   // Boomerang
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Normal arrow
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Hammer swing
        dmg_entry(0, GELDB_DMG_REACT_STUN),   // Hookshot
        dmg_entry(1, GELDB_DMG_REACT_NORMAL), // Kokiri sword
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Master sword
        dmg_entry(4, GELDB_DMG_REACT_NORMAL), // Giant's Knife
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Fire arrow
        dmg_entry(2, GELDB_DMG_REACT_FREEZE), // Ice arrow
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Light arrow
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Unk arrow 1
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Unk arrow 2
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Unk arrow 3
        dmg_entry(4, GELDB_DMG_REACT_UNK_E),  // Fire magic
        dmg_entry(0, GELDB_DMG_REACT_UNK_6),  // Ice magic
        dmg_entry(3, GELDB_DMG_REACT_UNK_D),  // Light magic
        dmg_entry(0, GELDB_DMG_REACT_NORMAL), // Shield
        dmg_entry(0, GELDB_DMG_REACT_NORMAL), // Mirror Ray
        dmg_entry(1, GELDB_DMG_REACT_NORMAL), // Kokiri spin
        dmg_entry(4, GELDB_DMG_REACT_NORMAL), // Giant spin
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Master spin
        dmg_entry(2, GELDB_DMG_REACT_NORMAL), // Kokiri jump
        dmg_entry(8, GELDB_DMG_REACT_NORMAL), // Giant jump
        dmg_entry(4, GELDB_DMG_REACT_NORMAL), // Master jump
        dmg_entry(4, GELDB_DMG_REACT_NORMAL), // Unknown 1
        dmg_entry(0, GELDB_DMG_REACT_NORMAL), // Unblockable
        dmg_entry(4, GELDB_DMG_REACT_NORMAL), // Hammer jump
        dmg_entry(0, GELDB_DMG_REACT_NORMAL), // Unknown 2
    ],
};

/// `EnGeldB_PostLimbDraw`'s places on the limbs.
const FOOT_OFFSET: Vec3 = Vec3::new(300.0, 0.0, 0.0);
const SWORD_TIP_OFFSET: Vec3 = Vec3::new(0.0, -3000.0, 0.0);
const SWORD_HILT_OFFSET: Vec3 = Vec3::new(400.0, 0.0, 0.0);
const SWORD_QUAD_OFFSETS: [Vec3; 4] = [Vec3::new(-3000.0, -2000.0, 1300.0), Vec3::new(1600.0, -4000.0, 0.0), Vec3::new(1000.0, 1000.0, 0.0), Vec3::new(-3000.0, -2000.0, -1300.0)];
/// `blockTrisOffsets0`, `blockTrisOffsets1`: the block's triangles, on her model.
const BLOCK_TRIS_OFFSETS: [[Vec3; 3]; 2] = [
    [Vec3::new(-3000.0, 6000.0, 1600.0), Vec3::new(-3000.0, 0.0, 1600.0), Vec3::new(3000.0, 6000.0, 1600.0)],
    [Vec3::new(-3000.0, 0.0, 1600.0), Vec3::new(3000.0, 0.0, 1600.0), Vec3::new(3000.0, 6000.0, 1600.0)],
];

const EYE_TEXTURES: [&str; 3] = ["gGerudoRedEyeOpenTex", "gGerudoRedEyeHalfTex", "gGerudoRedEyeShutTex"];
const SEG_EYES: u8 = 0x08;
const SEG_SETUP: u8 = 0x0C;
/// (0x0D is a flex skeleton's matrices.)
const SEG_COLOR: u8 = 0x0B;

/// The Gerudo in red's meshes: `gGerudoRedSkel` as `EnGeldB_OverrideLimbDraw` and
/// `EnGe3_OverrideLimbDraw` colour it, in parts that take the same pose: `{prefix}/body` (env 140, 0, 0;
/// without the veil if `!armed`), `{prefix}/head{eye}` (80, 60, 10) and, `armed`, `{prefix}/swords`
/// (140, 170, 230, prim white). After `Gfx_SetupDL_37Opa` if `setup_37`.
pub(crate) fn red_bakes(prefix: &str, armed: bool, setup_37: bool) -> Vec<MeshBake> {
    let part = |name: String, limbs: &dyn Fn(usize) -> bool, eye: usize, color: Vec<(u32, u32)>| {
        let mut segments = vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye].into() }), (SEG_COLOR, BakeSegment::Commands(color))];
        let mut prelude = Vec::new();
        if setup_37 {
            segments.push((SEG_SETUP, BakeSegment::Commands(crate::en_owl::setup_dl_37())));
            prelude.push(SEG_SETUP);
        }
        prelude.push(SEG_COLOR);
        MeshBake {
            name,
            object: OBJECT.into(),
            segments,
            prelude,
            body: BakeBody::Skeleton {
                file: OBJECT.into(),
                symbol: SKEL.into(),
                limbs: (1..GERUDO_RED_LIMB_MAX).filter(|&l| !limbs(l)).map(|l| LimbOverride { limb: (l - 1) as u8, file: OBJECT.into(), symbol: String::new() }).collect(),
            },
        }
    };
    let sword = |l: usize| l == GERUDO_RED_LIMB_R_SWORD || l == GERUDO_RED_LIMB_L_SWORD;
    let env = |c: [u8; 4]| (0xFB00_0000, u32::from_be_bytes(c));
    let mut v = vec![part(format!("{prefix}/body"), &|l| l != GERUDO_RED_LIMB_HEAD && !sword(l) && (armed || l != GERUDO_RED_LIMB_VEIL), 0, vec![env([140, 0, 0, 255])])];
    v.extend((0..EYE_TEXTURES.len()).map(|eye| part(format!("{prefix}/head{eye}"), &|l| l == GERUDO_RED_LIMB_HEAD, eye, vec![env([80, 60, 10, 255])])));
    if armed {
        v.push(part(format!("{prefix}/swords"), &sword, 0, vec![env([140, 170, 230, 255]), (0xFA00_0000, 0xFFFF_FFFF)]));
    }
    v
}

/// The Gerudo in red's parts (`red_bakes`) at `m`, posed.
pub(crate) fn draw_red(prefix: &str, armed: bool, eye: usize, m: Mat4, bones: Vec<Mat4>, out: &mut DrawOut) {
    let mut names = vec![format!("{prefix}/body"), format!("{prefix}/head{}", eye.min(EYE_TEXTURES.len() - 1))];
    if armed {
        names.push(format!("{prefix}/swords"));
    }
    for name in names {
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&name)), transform: m, bones: bones.clone(), params: Default::default() });
    }
}

/// `EnGeldB_Draw`'s meshes.
pub fn bakes() -> Vec<MeshBake> {
    red_bakes(PROFILE.name, true, false)
}

/// `action` (`EnGeldBAction`), in its order: from `Ready` up she can be hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Wait,
    Defeat,
    Damaged,
    Jump,
    RollBack,
    Ready,
    Block,
    Slash,
    Advance,
    Pivot,
    Circle,
    Unused,
    SpinAttack,
    Sidestep,
    RollForward,
    Stunned,
    SpinDodge,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Flee,
    Ready,
    Advance,
    RollForward,
    Pivot,
    Circle,
    SpinDodge,
    Slash,
    SpinAttack,
    RollBack,
    Stunned,
    Damaged,
    Jump,
    Block,
    Sidestep,
    Defeated,
}

struct Anims {
    jump: Anim,
    neutral: Anim,
    sidestep: Anim,
    flip: Anim,
    walk: Anim,
    slash: Anim,
    spin_attack: Anim,
    damage: Anim,
    defeat: Anim,
    block: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_GeldB: {e:#}")).ok();
        Some(Anims {
            jump: get("gGerudoRedJumpAnim")?,
            neutral: get("gGerudoRedNeutralAnim")?,
            sidestep: get("gGerudoRedSidestepAnim")?,
            flip: get("gGerudoRedFlipAnim")?,
            walk: get("gGerudoRedWalkAnim")?,
            slash: get("gGerudoRedSlashAnim")?,
            spin_attack: get("gGerudoRedSpinAttackAnim")?,
            damage: get("gGerudoRedDamageAnim")?,
            defeat: get("gGerudoRedDefeatAnim")?,
            block: get("gGerudoRedBlockAnim")?,
        })
    }
}

/// What she reads of Player (`GET_PLAYER(play)`).
#[derive(Default, Clone, Copy)]
struct PlayerView {
    rot_y: i16,
    melee_weapon_state: i32,
    melee_weapon_animation: usize,
}

fn player_view(play: &PlayState) -> PlayerView {
    play.player
        .and_then(|h| play.actors.downcast::<Player>(h))
        .map(|p| PlayerView { rot_y: p.actor.shape_rot.y, melee_weapon_state: p.melee_weapon_state as i32, melee_weapon_animation: p.melee_weapon_animation })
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

pub struct EnGeldB {
    pub actor: Actor,
    /// `bodyPartsPos`: `Vec3s`, 9 of its 10 set.
    pub body_parts_pos: [Vec3; 10],
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    /// `action`.
    pub state: State,
    pub action: Action,
    /// `unkTimer`: never set.
    pub unk_timer: i16,
    pub look_timer: i16,
    pub ice_timer: i16,
    pub damage_reaction: u8,
    pub timer: i32,
    pub approach_rate: f32,
    /// `unkFloat`: set, never read.
    pub unk_float: f32,
    /// `swordState`: 1 hurting (and trailing), -1 done, 0 not.
    pub sword_state: i16,
    /// `spinAttackState`: 0 not landed, 1 blocked, 2 and 3 Link beaten.
    pub spin_attack_state: i16,
    /// `keyFlag`: the params' high byte in place.
    pub key_flag: i16,
    /// `invisible`: waiting unseen (elsewhere set and cleared as she leaves the ground).
    pub invisible: bool,
    pub blink_state: u8,
    pub blure_index: usize,
    pub body_collider: ColliderCylinder,
    pub sword_collider: ColliderQuad,
    pub block_collider: ColliderTris,
    pub right_foot_pos: Vec3,
    pub left_foot_pos: Vec3,
    pub head_rot: Rot,
}

impl EnGeldB {
    /// `Animation_Change(&skelAnime, anim, speed, start, end, mode, morph)`, from its first frame to its
    /// last (backwards at a negative speed).
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, mode: u8, morph: f32) {
        if let Some(a) = self.anims.as_ref().map(|a| f(a).clone()) {
            let last = a.last_frame();
            let (start, end) = if speed < 0.0 { (last, 0.0) } else { (0.0, last) };
            self.skel.change(a, speed, start, end, mode, morph);
        }
    }

    /// `EnGeldB_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: lockOnArrowOffset 2000, scale 10 / 1000, gravity -3000 / 1000.
        actor.target_arrow_offset = 2000.0;
        actor.gravity = -3.0;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.shape_init(0.0, ShadowDraw::Feet, 0.0);
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.health = 20;
        actor.col_chk_info.cyl_radius = 50;
        actor.col_chk_info.cyl_height = 100;
        actor.navi_enemy_id = NAVI_ENEMY_GERUDO_THIEF;
        let key_flag = (KEY_FLAG.value(actor.params) << 8) as i16;
        actor.params &= 0xFF; // schema: the C's write
        actor.scale = Vec3::splat(0.0125);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_GeldB: {e:#}")).ok());
        let anims = Anims::load(play);
        let skel = SkelAnimeStd::init_flex(GERUDO_RED_LIMB_MAX - 1, anims.as_ref().map(|a| a.neutral.clone()));
        // EFFECT_BLURE1: white, p1 alpha 255 and p2 64 to 0, elemDuration 8, unkFlag 0, calcMode 2.
        let blure_index = play.effect_add(EffectInit::Blure(EffectBlureInit::One(EffectBlureInit1 {
            p1_start_color: [255, 255, 255, 255],
            p2_start_color: [255, 255, 255, 64],
            p1_end_color: [255, 255, 255, 0],
            p2_end_color: [255, 255, 255, 0],
            elem_duration: 8,
            unk_flag: 0,
            calc_mode: 2,
        })));
        let mut this = EnGeldB {
            actor,
            body_parts_pos: [Vec3::ZERO; 10],
            skel,
            skeleton,
            anims,
            state: State::Wait,
            action: Action::Wait,
            unk_timer: 0,
            look_timer: 0,
            ice_timer: 0,
            damage_reaction: 0,
            timer: 0,
            approach_rate: 0.0,
            unk_float: 10.0,
            sword_state: 0,
            spin_attack_state: 0,
            key_flag,
            invisible: false,
            blink_state: 0,
            blure_index,
            body_collider: ColliderCylinder::new(&BODY_CYLINDER_INIT),
            sword_collider: ColliderQuad::new(&SWORD_QUAD_INIT),
            block_collider: ColliderTris::new(&BLOCK_TRIS_INIT, &BLOCK_TRIS_ELEMENTS_INIT),
            right_foot_pos: Vec3::ZERO,
            left_foot_pos: Vec3::ZERO,
            head_rot: Rot::default(),
        };
        this.setup_wait();
        if this.key_flag != 0 && play.flags.get_collectible((this.key_flag >> 8) as i32) {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `this->actor.shape.rot.y = this->actor.world.rot.y = this->actor.yawTowardsPlayer`.
    fn face_player(&mut self) {
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
    }

    fn setup_action(&mut self, state: State, action: Action) {
        self.state = state;
        self.action = action;
    }

    fn against_wall(&self) -> bool {
        self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0
    }

    fn on_ground(&self) -> bool {
        self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0
    }

    /// `NA_SE_EN_GERUDOFT_BREATH` every 32nd frame or so (`gameplayFrames & 0x5F`).
    fn breathe(play: &mut PlayState) {
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_GERUDOFT_BREATH);
        }
    }

    /// `Audio_StopSfxByPosAndId(&this->actor.projectedPos, NA_SE_EN_GERUDOFT_BREATH)`.
    fn stop_breath(play: &mut PlayState) {
        let pos = cur_sfx_pos(play);
        play.audio.stop_sfx_by_pos_and_id(pos, NA_SE_EN_GERUDOFT_BREATH);
    }

    /// The dust under both feet (`Actor_SpawnFloorDustRing(.., 3.0f, 2, 2.0f, 0, 0, false)`).
    fn dust(&self, play: &mut PlayState) {
        for pos in [self.left_foot_pos, self.right_foot_pos] {
            actor_spawn_floor_dust_ring(play, &self.actor, pos, 3.0, 2, 2.0, 0, 0, false);
        }
    }

    /// The animation's update, with a step's sound as it passes its start or frame `second`.
    fn update_with_steps(&mut self, second: i32) -> Steps {
        let prev_frame = self.skel.cur_frame as i32;
        self.skel.update();
        let speed = self.skel.play_speed.abs();
        let before_cur_frame = (self.skel.cur_frame - speed) as i32;
        let after_prev_frame = speed as i32 + prev_frame;
        Steps { prev_frame, passed: (before_cur_frame < 0 && after_prev_frame > 0) || (before_cur_frame < second && after_prev_frame > second) }
    }

    /// `NA_SE_EN_MUSI_LAND` for those `steps`, if the frame has changed.
    fn play_steps(&self, steps: Steps, play: &mut PlayState) {
        if steps.passed && steps.prev_frame != self.skel.cur_frame as i32 {
            audio_play_actor_sfx2(play, NA_SE_EN_MUSI_LAND);
        }
    }

    /// `EnGeldB_ReactToPlayer`: his sword, a bomb, and (`arg2`) her next move anyway. Whether she did
    /// anything.
    fn react_to_player(&mut self, play: &mut PlayState, arg2: bool) -> bool {
        let player = player_view(play);
        let angle_to_wall = abs16(self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y));
        let angle_to_link = abs16(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y));
        let shape_yaw = self.actor.shape_rot.y;
        if func_800354b4(play, &self.actor, 100.0, 0x2710, 0x3E80, shape_yaw) {
            if player.melee_weapon_animation == PLAYER_MWA_JUMPSLASH_START {
                self.setup_spin_dodge(play);
                return true;
            } else if play.gameplay_frames & 1 != 0 {
                self.setup_block(play);
                return true;
            }
        }
        if func_800354b4(play, &self.actor, 100.0, 0x5DC0, 0x2AA8, shape_yaw) {
            self.face_player();
            if self.against_wall() && abs_i(angle_to_wall) < 0x2EE0 && self.actor.xz_dist_to_player < 90.0 {
                self.setup_jump(play);
            } else if player.melee_weapon_animation == PLAYER_MWA_JUMPSLASH_START {
                self.setup_spin_dodge(play);
            } else if self.actor.xz_dist_to_player < 90.0 && play.gameplay_frames & 1 != 0 {
                self.setup_block(play);
            } else {
                self.setup_roll_back(play);
            }
            return true;
        }
        let bomb = actor_find_nearby(play, &self.actor, play.cur_actor, -1, ACTORCAT_EXPLOSIVE, 80.0).and_then(|h| play.actors.actor(h)).map(|a| (a.id, a.world_pos, a.world_rot.y));
        if let Some((id, pos, rot_y)) = bomb {
            self.face_player();
            if (self.against_wall() && angle_to_wall < 0x2EE0) || id == ACTOR_EN_BOM_CHU {
                if id == ACTOR_EN_BOM_CHU && self.actor.world_pos.distance(pos) < 80.0 && self.actor.shape_rot.y.wrapping_sub(rot_y.wrapping_sub(-0x8000)) < 0x3E80 {
                    self.setup_jump(play);
                } else {
                    self.setup_sidestep(play);
                }
            } else {
                self.setup_roll_back(play);
            }
            return true;
        }
        if arg2 {
            if angle_to_link >= 0x1B58 {
                self.setup_sidestep(play);
            } else {
                let angle_to_facing_link = player.rot_y.wrapping_sub(self.actor.shape_rot.y);
                if self.actor.xz_dist_to_player <= 45.0 && !actor_other_is_locked_on(play, &self.actor) && (play.gameplay_frames & 7 != 0 || abs_i(angle_to_facing_link) < 0x38E0) {
                    self.setup_slash(play);
                } else {
                    self.setup_circle(play);
                }
            }
            return true;
        }
        false
    }

    /// `EnGeldB_SetupWait`.
    fn setup_wait(&mut self) {
        // Animation_PlayOnceSetSpeed(.., 0.0f).
        self.change(|a| &a.jump, 0.0, ANIMMODE_ONCE, 0.0);
        self.actor.world_pos.y = self.actor.home_pos.y + 120.0;
        self.timer = 10;
        self.invisible = true;
        self.actor.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH);
        self.actor.gravity = -2.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.setup_action(State::Wait, Action::Wait);
    }

    /// `EnGeldB_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        if (self.invisible && !play.flags.get_switch(SWITCH_FLAG.value(self.actor.home_rot.z))) || self.actor.xz_dist_to_player > 300.0 {
            self.face_player();
            self.actor.world_pos.y = self.actor.floor_height + 120.0;
        } else {
            self.invisible = false;
            self.actor.shape_shadow_scale = 90.0;
            play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
            self.skel.play_speed = 1.0;
            self.actor.world_pos.y = self.actor.floor_height;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.actor.focus_pos = self.actor.world_pos;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
            self.actor.velocity.y = 0.0;
            self.dust(play);
        }
        if self.skel.update() {
            self.setup_ready(play);
        }
    }

    /// `EnGeldB_SetupFlee`.
    fn setup_flee(&mut self) {
        self.change(|a| &a.jump, -2.0, ANIMMODE_ONCE_INTERP, -4.0);
        self.timer = 20;
        self.invisible = false;
        self.face_player();
        self.setup_action(State::Wait, Action::Flee);
    }

    /// `EnGeldB_Flee`: a leap to 300 above the floor, 20 frames, gone.
    fn flee(&mut self, play: &mut PlayState) {
        if self.skel.cur_frame == 10.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        }
        if self.skel.cur_frame == 2.0 {
            self.actor.gravity = 0.0;
            self.dust(play);
        }
        if self.skel.update() {
            let y = self.actor.floor_height + 300.0;
            smooth_step_to_f(&mut self.actor.world_pos.y, y, 1.0, 20.5, 0.0);
            self.timer -= 1;
            if self.timer == 0 {
                self.actor.kill();
            }
        }
    }

    /// `EnGeldB_SetupReady`.
    fn setup_ready(&mut self, play: &mut PlayState) {
        // Animation_MorphToLoop.
        self.change(|a| &a.neutral, 1.0, ANIMMODE_LOOP, -4.0);
        self.timer = (play.rand.zero_one() * 10.0 + 5.0) as i32;
        self.actor.speed_xz = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.setup_action(State::Ready, Action::Ready);
    }

    /// `EnGeldB_SetupReady`, its time then 5 to 9 frames.
    fn setup_short_ready(&mut self, play: &mut PlayState) {
        self.setup_ready(play);
        self.timer = (play.rand.zero_one() * 5.0 + 5.0) as i32;
    }

    /// `EnGeldB_Ready`.
    fn ready(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        self.skel.update();
        if self.look_timer != 0 {
            let angle_to_link = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y).wrapping_sub(self.head_rot.y);
            if abs_i(angle_to_link) > 0x2000 {
                self.look_timer -= 1;
                return;
            }
            self.look_timer = 0;
        }
        let angle_to_link = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if self.dodge_ranged(play) {
            return;
        }
        if self.unk_timer != 0 {
            self.unk_timer -= 1;
            if abs_i(angle_to_link) >= 0x1FFE {
                return;
            }
            self.unk_timer = 0;
        } else if self.react_to_player(play, false) {
            return;
        }
        let angle_to_link = player.rot_y.wrapping_sub(self.actor.shape_rot.y);
        if self.actor.xz_dist_to_player < 100.0 && player.melee_weapon_state != 0 && abs_i(angle_to_link) >= 0x1F40 {
            self.face_player();
            self.setup_circle(play);
            return;
        }
        self.timer -= 1;
        if self.timer == 0 {
            if is_facing_player(&self.actor, 0x1555) {
                if 210.0 > self.actor.xz_dist_to_player && self.actor.xz_dist_to_player > 150.0 && play.rand.zero_one() < 0.3 {
                    self.roll_forward_or_spin(play, angle_to_link);
                } else if play.rand.zero_one() > 0.3 {
                    self.setup_advance();
                } else {
                    self.setup_circle(play);
                }
            } else {
                self.setup_pivot();
            }
            Self::breathe(play);
        }
    }

    /// From 150 to 210 (`EnGeldB_Ready`, `EnGeldB_Sidestep`): at him rolling (always while he's locked on
    /// to another or has his back to her), or the spin attack.
    fn roll_forward_or_spin(&mut self, play: &mut PlayState, angle_facing_link: i16) {
        if actor_other_is_locked_on(play, &self.actor) || play.rand.zero_one() > 0.5 || abs_i(angle_facing_link) < 0x38E0 {
            self.setup_roll_forward(play);
        } else {
            self.setup_spin_attack();
        }
    }

    /// `EnGeldB_SetupAdvance`.
    fn setup_advance(&mut self) {
        self.change(|a| &a.walk, 1.0, ANIMMODE_LOOP_INTERP, -4.0);
        self.setup_action(State::Advance, Action::Advance);
    }

    /// `EnGeldB_Advance`. (What it sets up can be set up over by what follows, as in the C.)
    fn advance(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if self.dodge_ranged(play) {
            return;
        }
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0x2EE, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        if self.actor.xz_dist_to_player <= 40.0 {
            smooth_step_to_f(&mut self.actor.speed_xz, -8.0, 1.0, 1.5, 0.0);
        } else if self.actor.xz_dist_to_player > 55.0 {
            smooth_step_to_f(&mut self.actor.speed_xz, 8.0, 1.0, 1.5, 0.0);
        } else {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 6.65, 0.0);
        }
        self.skel.play_speed = self.actor.speed_xz / 8.0;
        let facing_angle_to_link = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
        if self.actor.xz_dist_to_player < 150.0 && player.melee_weapon_state != 0 && facing_angle_to_link >= 0x1F40 {
            self.face_player();
            if play.rand.zero_one() > 0.7 {
                self.setup_circle(play);
                return;
            }
        }
        let steps = self.update_with_steps(4);
        if !is_facing_player(&self.actor, 0x11C7) {
            if play.rand.zero_one() > 0.5 {
                self.setup_circle(play);
            } else {
                self.setup_ready(play);
            }
        } else if self.actor.xz_dist_to_player < 90.0 {
            if !actor_other_is_locked_on(play, &self.actor) && (play.rand.zero_one() > 0.03 || (self.actor.xz_dist_to_player <= 45.0 && facing_angle_to_link < 0x38E0)) {
                self.setup_slash(play);
            } else if actor_other_is_locked_on(play, &self.actor) && play.rand.zero_one() > 0.5 {
                self.setup_roll_back(play);
            } else {
                self.setup_circle(play);
            }
        }
        if self.react_to_player(play, false) {
            return;
        }
        if self.actor.xz_dist_to_player < 210.0 && self.actor.xz_dist_to_player > 150.0 && is_facing_player(&self.actor, 0x71C) {
            if actor_is_locked_on(play, &self.actor) {
                if play.rand.zero_one() > 0.5 {
                    self.setup_roll_forward(play);
                } else {
                    self.setup_spin_attack();
                }
            } else {
                self.setup_circle(play);
                return;
            }
        }
        Self::breathe(play);
        self.play_steps(steps, play);
    }

    /// `EnGeldB_SetupRollForward`.
    fn setup_roll_forward(&mut self, play: &mut PlayState) {
        self.change(|a| &a.flip, -1.0, ANIMMODE_ONCE, -3.0);
        self.timer = 0;
        self.invisible = true;
        self.face_player();
        self.actor.speed_xz = 10.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.setup_action(State::RollForward, Action::RollForward);
    }

    /// `EnGeldB_RollForward`.
    fn roll_forward(&mut self, play: &mut PlayState) {
        let facing_angle_to_link = player_view(play).rot_y.wrapping_sub(self.actor.shape_rot.y);
        if self.skel.update() {
            self.invisible = false;
            self.actor.speed_xz = 0.0;
            if !is_facing_player(&self.actor, 0x1554) {
                self.setup_short_ready(play);
                if abs_i(facing_angle_to_link) < 0x38E0 {
                    self.look_timer = 20;
                }
            } else if !actor_other_is_locked_on(play, &self.actor) && (play.rand.zero_one() > 0.5 || abs_i(facing_angle_to_link) < 0x3FFC) {
                self.setup_slash(play);
            } else {
                self.setup_advance();
            }
        }
        Self::breathe(play);
    }

    /// `EnGeldB_SetupPivot`.
    fn setup_pivot(&mut self) {
        self.change(|a| &a.sidestep, 1.0, ANIMMODE_LOOP, -4.0);
        self.setup_action(State::Pivot, Action::Pivot);
    }

    /// `EnGeldB_Pivot`: turning to Link.
    fn pivot(&mut self, play: &mut PlayState) {
        if self.dodge_ranged(play) || self.react_to_player(play, false) {
            return;
        }
        let angle_to_link = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        let turn_rate = (angle_to_link as f32 * 0.25 + if angle_to_link > 0 { 2000.0 } else { -2000.0 }) as i32 as i16;
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(turn_rate);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        let play_speed = turn_rate as f32 * 0.5;
        self.skel.play_speed = -if angle_to_link > 0 { play_speed.min(1.0) } else { play_speed.max(-1.0) };
        self.skel.update();
        if is_facing_player(&self.actor, 0x1555) {
            if play.rand.zero_one() > 0.8 {
                self.setup_circle(play);
            } else {
                self.setup_advance();
            }
        }
        Self::breathe(play);
    }

    /// `EnGeldB_SetupCircle`: 30 to 59 frames.
    fn setup_circle(&mut self, play: &mut PlayState) {
        self.change(|a| &a.sidestep, 1.0, ANIMMODE_LOOP_INTERP, 0.0);
        self.actor.speed_xz = play.rand.centered_float(12.0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.skel.play_speed = -self.actor.speed_xz * 0.5;
        self.timer = (play.rand.zero_one() * 30.0 + 30.0) as i32;
        self.approach_rate = 0.0;
        self.setup_action(State::Circle, Action::Circle);
    }

    /// Side-stepping into a wall or off the floor (`EnGeldB_Circle`, `_SpinDodge`, `_Sidestep`): the
    /// wall's yaw against her way, or, at an edge, her speed turned round and 0.
    fn wall_ahead(&mut self, play: &PlayState) -> Option<i16> {
        let (speed, side) = (self.actor.speed_xz, self.actor.shape_rot.y.wrapping_add(0x3E80));
        if self.against_wall() {
            let way = if speed >= 0.0 { side } else { self.actor.shape_rot.y.wrapping_sub(0x3E80) };
            Some(self.actor.wall_yaw.wrapping_sub(way))
        } else if actor_test_floor_in_direction(&mut self.actor, play, speed, side) == 0 {
            self.actor.speed_xz *= -0.8;
            Some(0)
        } else {
            None
        }
    }

    /// Back from the wall ahead of her side-step (`EnGeldB_Circle`, `EnGeldB_Sidestep`).
    fn bounce_off_wall(&mut self, play: &PlayState) {
        if self.wall_ahead(play).is_some_and(|phi| abs_i(phi) > 0x4000) {
            self.actor.speed_xz *= -0.8;
            self.actor.speed_xz += if self.actor.speed_xz < 0.0 { -0.5 } else { 0.5 };
        }
    }

    /// To or from Link along `yaw` as she side-steps, and the animation's speed.
    fn approach(&mut self, yaw: i16) {
        // @bug (game): the third case (neither, from 40 to 45) can't be: 45 and under is the first's.
        if self.actor.xz_dist_to_player <= 45.0 {
            smooth_step_to_f(&mut self.approach_rate, -4.0, 1.0, 1.5, 0.0);
        } else {
            smooth_step_to_f(&mut self.approach_rate, 4.0, 1.0, 1.5, 0.0);
        }
        if self.approach_rate != 0.0 {
            self.actor.world_pos.x += sin_s(yaw) * self.approach_rate;
            self.actor.world_pos.z += cos_s(yaw) * self.approach_rate;
        }
        let speed = if self.approach_rate.abs() < self.actor.speed_xz.abs() { self.actor.speed_xz } else { self.approach_rate };
        self.skel.play_speed = (-speed * 0.5).clamp(-3.0, 3.0);
    }

    /// `EnGeldB_Circle`: round to Link's back.
    fn circle(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if self.dodge_ranged(play) || self.react_to_player(play, false) {
            return;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3A98);
        let angle_behind_link = player.rot_y.wrapping_add(-0x8000);
        if sin_s(angle_behind_link.wrapping_sub(self.actor.shape_rot.y)) >= 0.0 {
            self.actor.speed_xz = (self.actor.speed_xz - 0.25).max(-8.0);
        } else {
            self.actor.speed_xz = (self.actor.speed_xz + 0.25).min(8.0);
        }
        self.bounce_off_wall(play);
        self.approach(self.actor.shape_rot.y);
        let steps = self.update_with_steps(5);
        self.play_steps(steps, play);
        Self::breathe(play);
        if cos_s(angle_behind_link.wrapping_sub(self.actor.shape_rot.y)) < -0.85 && !actor_other_is_locked_on(play, &self.actor) && self.actor.xz_dist_to_player <= 45.0 {
            self.setup_slash(play);
            return;
        }
        self.timer -= 1;
        if self.timer == 0 {
            if actor_other_is_locked_on(play, &self.actor) && play.rand.zero_one() > 0.5 {
                self.setup_roll_back(play);
            } else {
                self.setup_ready(play);
            }
        }
    }

    /// `EnGeldB_SetupSpinDodge`.
    fn setup_spin_dodge(&mut self, play: &mut PlayState) {
        self.change(|a| &a.sidestep, 1.0, ANIMMODE_LOOP_INTERP, 0.0);
        let side = sin_s(player_view(play).rot_y.wrapping_sub(self.actor.shape_rot.y));
        self.actor.speed_xz = if side > 0.0 {
            -10.0
        } else if side < 0.0 || play.rand.zero_one() > 0.5 {
            10.0
        } else {
            -10.0
        };
        self.skel.play_speed = -self.actor.speed_xz * 0.5;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.timer = 6;
        self.approach_rate = 0.0;
        self.unk_float = 0.0;
        self.setup_action(State::SpinDodge, Action::SpinDodge);
    }

    /// `EnGeldB_SpinDodge`: 6 frames round him, a quarter turn a frame.
    fn spin_dodge(&mut self, play: &mut PlayState) {
        self.actor.world_rot.y = self.actor.yaw_towards_player.wrapping_add(0x3A98);
        if self.wall_ahead(play).is_some_and(|phi| abs_i(phi) > 0x4000) {
            self.setup_jump(play);
            return;
        }
        self.approach(self.actor.yaw_towards_player);
        let steps = self.update_with_steps(5);
        self.play_steps(steps, play);
        Self::breathe(play);
        self.timer -= 1;
        if self.timer == 0 {
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            if !self.dodge_ranged(play) {
                if !actor_other_is_locked_on(play, &self.actor) && self.actor.xz_dist_to_player <= 70.0 {
                    self.setup_slash(play);
                } else {
                    self.setup_roll_back(play);
                }
            }
        } else {
            let turn = if self.actor.speed_xz >= 0.0 { 0x4000 } else { -0x4000 };
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(turn);
        }
    }

    /// `EnGeldB_SetupSlash`.
    pub fn setup_slash(&mut self, play: &mut PlayState) {
        self.change(|a| &a.slash, 1.0, ANIMMODE_ONCE, 0.0);
        self.sword_collider.base.at_flags &= !AT_BOUNCED;
        self.spin_attack_state = 0;
        self.actor.speed_xz = 0.0;
        Self::stop_breath(play);
        self.setup_action(State::Slash, Action::Slash);
    }

    /// `EnGeldB_Slash`: hurting from frame 1 to 6; blocked, a roll back.
    fn slash(&mut self, play: &mut PlayState) {
        let angle_facing_link = abs16(player_view(play).rot_y.wrapping_sub(self.actor.shape_rot.y));
        let angle_to_link = abs16(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y));
        self.actor.speed_xz = 0.0;
        match self.skel.cur_frame as i32 {
            1 => {
                audio_play_actor_sfx2(play, NA_SE_EN_GERUDOFT_ATTACK);
                self.sword_state = 1;
            }
            6 => self.sword_state = -1,
            _ => {}
        }
        if self.sword_collider.base.at_flags & AT_BOUNCED != 0 {
            self.sword_state = -1;
            self.sword_collider.base.at_flags &= !(AT_HIT | AT_BOUNCED);
            self.setup_roll_back(play);
        } else if self.skel.update() {
            if !is_facing_player(&self.actor, 0x1554) {
                self.setup_short_ready(play);
                if angle_to_link > 0x4000 {
                    self.look_timer = 20;
                }
            } else {
                self.after_attack(play, angle_facing_link, angle_to_link);
            }
        }
    }

    /// What follows an attack that didn't hit (`EnGeldB_Slash`, `EnGeldB_SpinAttack`), Link before her.
    fn after_attack(&mut self, play: &mut PlayState, angle_facing_link: i16, angle_to_link: i16) {
        if play.rand.zero_one() > 0.7 || self.actor.xz_dist_to_player >= 120.0 {
            self.setup_short_ready(play);
            return;
        }
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        if play.rand.zero_one() > 0.7 {
            self.setup_sidestep(play);
        } else if angle_facing_link <= 0x2710 && angle_to_link <= 0x3E80 {
            self.react_to_player(play, true);
        } else {
            self.setup_circle(play);
        }
    }

    /// `EnGeldB_SetupSpinAttack`.
    pub fn setup_spin_attack(&mut self) {
        self.change(|a| &a.spin_attack, 1.0, ANIMMODE_ONCE_INTERP, 0.0);
        self.sword_collider.base.at_flags &= !(AT_HIT | AT_BOUNCED);
        self.spin_attack_state = 0;
        self.actor.speed_xz = 0.0;
        self.setup_action(State::SpinAttack, Action::SpinAttack);
    }

    /// `EnGeldB_SpinAttack`: her blow landing beats Link (`spinAttackState` 2, which `EnGeldB_Draw`
    /// finishes); on his shield it only stops her.
    fn spin_attack(&mut self, play: &mut PlayState) {
        if self.spin_attack_state < 2 {
            if self.sword_collider.base.at_flags & AT_BOUNCED != 0 {
                self.sword_collider.base.at_flags &= !(AT_HIT | AT_BOUNCED);
                self.spin_attack_state = 1;
                self.skel.play_speed = 1.5;
            } else if self.sword_collider.base.at_flags & AT_HIT != 0 {
                self.sword_collider.base.at_flags &= !AT_HIT;
                if play.player.is_some() && self.sword_collider.base.at == play.player {
                    actor_set_player_knockback_large_no_damage(play, 6.0, self.actor.yaw_towards_player, 6.0);
                    self.spin_attack_state = 2;
                    play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_24);
                    play.start_textbox(0x6003, play.cur_actor);
                    self.timer = 30;
                    self.actor.speed_xz = 0.0;
                    audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_LAUGH);
                    return;
                }
            }
        }
        match self.skel.cur_frame as i32 {
            ..9 => self.face_player(),
            13 => {
                self.dust(play);
                self.sword_state = 1;
                self.actor.speed_xz = 10.0;
                audio_play_actor_sfx2(play, NA_SE_EN_GERUDOFT_ATTACK);
            }
            21 => self.actor.speed_xz = 0.0,
            24 => self.sword_state = -1,
            _ => {}
        }
        if self.skel.update() && self.spin_attack_state < 2 {
            if !is_facing_player(&self.actor, 0x1554) {
                self.setup_short_ready(play);
                self.look_timer = 46;
            } else if self.spin_attack_state != 0 {
                self.setup_roll_back(play);
            } else {
                let angle_facing_link = abs16(player_view(play).rot_y.wrapping_sub(self.actor.shape_rot.y));
                let angle_to_link = abs16(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y));
                self.after_attack(play, angle_facing_link, angle_to_link);
            }
        }
    }

    /// `EnGeldB_SetupRollBack`.
    fn setup_roll_back(&mut self, play: &mut PlayState) {
        // Animation_MorphToPlayOnce.
        self.change(|a| &a.flip, 1.0, ANIMMODE_ONCE, -3.0);
        self.timer = 0;
        self.invisible = true;
        self.actor.speed_xz = -8.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.face_player();
        self.setup_action(State::RollBack, Action::RollBack);
    }

    /// `EnGeldB_RollBack`.
    fn roll_back(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if !actor_other_is_locked_on(play, &self.actor) && self.actor.xz_dist_to_player < 170.0 && self.actor.xz_dist_to_player > 140.0 && play.rand.zero_one() < 0.2 {
                self.setup_spin_attack();
            } else if play.gameplay_frames & 1 != 0 {
                self.setup_sidestep(play);
            } else {
                self.setup_ready(play);
            }
        }
        // (play->state.frames: gameplayFrames here.)
        Self::breathe(play);
    }

    /// `EnGeldB_SetupStunned`.
    fn setup_stunned(&mut self, play: &mut PlayState) {
        if self.on_ground() {
            self.actor.speed_xz = 0.0;
        }
        if self.damage_reaction != GELDB_DMG_REACT_FREEZE || self.state == State::SpinAttack {
            self.change(|a| &a.damage, 0.0, ANIMMODE_ONCE, 0.0);
        }
        if self.damage_reaction == GELDB_DMG_REACT_FREEZE {
            self.ice_timer = 36;
        }
        audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        self.setup_action(State::Stunned, Action::Stunned);
    }

    /// Slowing after a hit, on the ground (`EnGeldB_Stunned`, `EnGeldB_Damaged`).
    fn slide(&mut self) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.on_ground() {
            if self.actor.speed_xz < 0.0 {
                self.actor.speed_xz += 0.05;
            }
            self.invisible = false;
        }
    }

    /// `EnGeldB_Stunned`.
    fn stunned(&mut self, play: &mut PlayState) {
        self.slide();
        if self.actor.color_filter_timer == 0 && self.on_ground() {
            if self.actor.col_chk_info.health == 0 {
                self.setup_defeated(play);
            } else {
                self.react_to_player(play, true);
            }
        }
    }

    /// `EnGeldB_SetupDamaged`.
    fn setup_damaged(&mut self, play: &mut PlayState) {
        self.change(|a| &a.damage, 1.0, ANIMMODE_ONCE, -4.0);
        if self.on_ground() {
            self.invisible = false;
            self.actor.speed_xz = -4.0;
        } else {
            self.invisible = true;
        }
        self.look_timer = 0;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        audio_play_actor_sfx2(play, NA_SE_EN_GERUDOFT_DAMAGE);
        self.setup_action(State::Damaged, Action::Damaged);
    }

    /// `EnGeldB_Damaged`.
    fn damaged(&mut self, play: &mut PlayState) {
        self.slide();
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0x1194, 0);
        if !self.dodge_ranged(play) && !self.react_to_player(play, false) && self.skel.update() && self.on_ground() {
            let angle_to_wall = self.actor.wall_yaw.wrapping_sub(self.actor.shape_rot.y);
            if self.against_wall() && abs_i(angle_to_wall) < 0x2EE0 && self.actor.xz_dist_to_player < 90.0 {
                self.setup_jump(play);
            } else if !self.dodge_ranged(play) {
                if self.actor.xz_dist_to_player <= 45.0 && !actor_other_is_locked_on(play, &self.actor) && play.gameplay_frames & 7 != 0 {
                    self.setup_slash(play);
                } else {
                    self.setup_roll_back(play);
                }
            }
        }
    }

    /// `EnGeldB_SetupJump`.
    fn setup_jump(&mut self, play: &mut PlayState) {
        self.change(|a| &a.flip, -1.0, ANIMMODE_ONCE, -3.0);
        self.timer = 0;
        self.invisible = false;
        self.actor.speed_xz = 6.5;
        self.actor.velocity.y = 15.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.setup_action(State::Jump, Action::Jump);
    }

    /// `EnGeldB_Jump`: over Link's head.
    fn jump(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        if self.actor.velocity.y >= 5.0 {
            func_800355b8(play, self.left_foot_pos);
            func_800355b8(play, self.right_foot_pos);
        }
        if self.skel.update() && self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            self.face_player();
            self.actor.shape_rot.x = 0;
            self.actor.speed_xz = 0.0;
            self.actor.velocity.y = 0.0;
            self.actor.world_pos.y = self.actor.floor_height;
            if !actor_other_is_locked_on(play, &self.actor) {
                self.setup_slash(play);
            } else {
                self.setup_ready(play);
            }
        }
    }

    /// `EnGeldB_SetupBlock`: held 5 to 14 frames.
    pub fn setup_block(&mut self, play: &mut PlayState) {
        if self.sword_state != 0 {
            self.sword_state = -1;
        }
        self.actor.speed_xz = 0.0;
        self.timer = play.rand.centered_float(10.0) as i32 + 10;
        self.change(|a| &a.block, 0.0, ANIMMODE_ONCE, 0.0);
        self.setup_action(State::Block, Action::Block);
    }

    /// `EnGeldB_Block`.
    fn block(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if self.timer != 0 {
            self.timer -= 1;
        } else {
            self.skel.play_speed = 1.0;
        }
        if self.skel.update() {
            let angle_to_link = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
            if abs_i(angle_to_link) <= 0x4000 && self.actor.xz_dist_to_player < 40.0 && self.actor.y_dist_to_player.abs() < 50.0 {
                if func_800354b4(play, &self.actor, 100.0, 0x2710, 0x4000, self.actor.shape_rot.y) {
                    if player.melee_weapon_animation == PLAYER_MWA_JUMPSLASH_START {
                        self.setup_spin_dodge(play);
                    } else if play.gameplay_frames & 1 != 0 {
                        self.setup_block(play);
                    } else {
                        self.setup_roll_back(play);
                    }
                } else {
                    let angle_facing_link = player.rot_y.wrapping_sub(self.actor.shape_rot.y);
                    if !actor_other_is_locked_on(play, &self.actor) && (play.gameplay_frames & 1 != 0 || abs_i(angle_facing_link) < 0x38E0) {
                        self.setup_slash(play);
                    } else {
                        self.setup_circle(play);
                    }
                }
            } else {
                self.setup_circle(play);
            }
        } else if self.timer == 0 && func_800354b4(play, &self.actor, 100.0, 0x2710, 0x4000, self.actor.shape_rot.y) {
            if player.melee_weapon_animation == PLAYER_MWA_JUMPSLASH_START {
                self.setup_spin_dodge(play);
            } else if !self.dodge_ranged(play) {
                if play.gameplay_frames & 1 == 0 {
                    self.setup_block(play);
                } else if self.actor.xz_dist_to_player < 100.0 && play.rand.zero_one() > 0.7 {
                    self.setup_jump(play);
                } else {
                    self.setup_roll_back(play);
                }
            }
        }
    }

    /// `EnGeldB_SetupSidestep`: 5 to 14 frames.
    fn setup_sidestep(&mut self, play: &mut PlayState) {
        self.change(|a| &a.sidestep, 1.0, ANIMMODE_LOOP_INTERP, 0.0);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 1);
        let side = sin_s(player_view(play).rot_y.wrapping_sub(self.actor.shape_rot.y));
        self.actor.speed_xz = if side > 0.0 {
            -6.0
        } else if side < 0.0 {
            6.0
        } else {
            play.rand.centered_float(12.0)
        };
        self.skel.play_speed = -self.actor.speed_xz * 0.5;
        self.approach_rate = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
        self.timer = (play.rand.zero_one() * 10.0 + 5.0) as i32;
        self.setup_action(State::Sidestep, Action::Sidestep);
    }

    /// `EnGeldB_Sidestep`.
    fn sidestep(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xBB8, 1);
        let behind_link_angle = player.rot_y.wrapping_add(-0x8000);
        self.actor.speed_xz += if sin_s(behind_link_angle.wrapping_sub(self.actor.shape_rot.y)) > 0.0 { 0.125 } else { -0.125 };
        self.bounce_off_wall(play);
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(if self.actor.speed_xz >= 0.0 { 0x3E80 } else { -0x3E80 });
        self.approach(self.actor.shape_rot.y);
        let steps = self.update_with_steps(5);
        if self.dodge_ranged(play) || self.react_to_player(play, false) {
            return;
        }
        self.timer -= 1;
        if self.timer == 0 {
            let angle_facing_player = abs16(player.rot_y.wrapping_sub(self.actor.shape_rot.y));
            if angle_facing_player >= 0x3A98 {
                self.setup_ready(play);
                self.timer = (play.rand.zero_one() * 5.0 + 1.0) as i32;
            } else {
                self.actor.world_rot.y = self.actor.shape_rot.y;
                if self.actor.xz_dist_to_player <= 45.0 && !actor_other_is_locked_on(play, &self.actor) && (play.gameplay_frames & 3 == 0 || abs_i(angle_facing_player) < 0x38E0) {
                    self.setup_slash(play);
                } else if 210.0 > self.actor.xz_dist_to_player && self.actor.xz_dist_to_player > 150.0 && play.gameplay_frames & 1 == 0 {
                    self.roll_forward_or_spin(play, angle_facing_player);
                } else {
                    self.setup_advance();
                }
            }
        }
        self.play_steps(steps, play);
        Self::breathe(play);
    }

    /// `EnGeldB_SetupDefeated`.
    fn setup_defeated(&mut self, play: &mut PlayState) {
        self.change(|a| &a.defeat, 1.0, ANIMMODE_ONCE, -4.0);
        self.face_player();
        if self.on_ground() {
            self.invisible = false;
            self.actor.speed_xz = -6.0;
        } else {
            self.invisible = true;
        }
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        audio_play_actor_sfx2(play, NA_SE_EN_GERUDOFT_DEAD);
        self.setup_action(State::Defeat, Action::Defeated);
    }

    /// `EnGeldB_Defeated`.
    fn defeated(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.on_ground() {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
            self.invisible = false;
        }
        if self.skel.update() {
            self.setup_flee();
        } else if self.skel.cur_frame as i32 == 10 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
            play.audio.func_800f5b58();
        }
    }

    /// `EnGeldB_TurnHead`: to Link (to 0x256F), looking about for him, or ahead as she strikes.
    fn turn_head(&mut self) {
        if self.state == State::Ready && self.look_timer != 0 {
            self.head_rot.y = (sin_s((self.look_timer as i32 * 0x1068) as i16) * 8920.0) as i32 as i16;
        } else if self.state != State::Stunned {
            if self.state != State::Slash && self.state != State::SpinAttack {
                let target = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
                smooth_step_to_s(&mut self.head_rot.y, target, 1, 0x1F4, 0);
                self.head_rot.y = self.head_rot.y.clamp(-0x256F, 0x256F);
            } else {
                self.head_rot.y = 0;
            }
        }
    }

    /// `EnGeldB_CollisionCheck`.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.block_collider.base.ac_flags & AC_BOUNCED != 0 {
            self.block_collider.base.ac_flags &= !AC_BOUNCED;
            self.body_collider.base.ac_flags &= !AC_HIT;
            return;
        }
        if self.body_collider.base.ac_flags & AC_HIT == 0 || self.state < State::Ready || self.spin_attack_state >= 2 {
            return;
        }
        self.body_collider.base.ac_flags &= !AC_HIT;
        let reaction = self.actor.col_chk_info.damage_reaction;
        if reaction == GELDB_DMG_REACT_UNK_6 {
            return;
        }
        self.damage_reaction = reaction;
        let elem = self.body_collider.info;
        self.actor.set_drop_flag(&elem, true);
        Self::stop_breath(play);
        if reaction == GELDB_DMG_REACT_STUN || reaction == GELDB_DMG_REACT_FREEZE {
            if self.state != State::Stunned {
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 120, COLORFILTER_BUFFLAG_OPA, 80);
                self.actor.apply_damage();
                self.setup_stunned(play);
            }
            return;
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        if self.actor.apply_damage() == 0 {
            if self.key_flag != 0
                && let Some(key) = item_drop_collectible(play, self.actor.world_pos, self.key_flag | ITEM00_SMALL_KEY)
            {
                let home = self.actor.home_pos;
                if let Some(a) = play.actors.actor_mut(key) {
                    a.world_rot.y = vec3f_yaw(a.world_pos, home);
                    a.speed_xz = 6.0;
                }
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            }
            self.setup_defeated(play);
            enemy_start_finishing_blow(play, &self.actor);
        } else {
            self.setup_damaged(play);
        }
    }

    /// `EnGeldB_DodgeRanged`: an arrow or the hookshot flying at her within 800: from ahead a block (the
    /// hookshot: a jump), from about ahead or behind a side-step three times as fast, from a side a roll
    /// back.
    fn dodge_ranged(&mut self, play: &mut PlayState) -> bool {
        let Some(h) = crate::actor_get_projectile_actor(play, &self.actor, play.cur_actor, 800.0) else { return false };
        let (pos, id) = play.actors.actor(h).map(|a| (a.world_pos, a.id)).unwrap_or((self.actor.world_pos, 0));
        let angle_to_facing = abs_i(vec3f_yaw(self.actor.world_pos, pos).wrapping_sub(self.actor.shape_rot.y));
        self.actor.world_rot.y = self.actor.shape_rot.y;
        // @bug (game): the square root of a distance (already one): 600 is 360000 away.
        let near = (self.actor.world_pos.distance(pos) as f64).sqrt() < 600.0;
        if angle_to_facing < 0x2EE0 && near {
            if id == crate::ACTOR_ARMS_HOOK {
                self.setup_jump(play);
            } else {
                self.setup_block(play);
            }
        } else {
            self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(0x3FFF);
            if !(0x2000..=0x5FFF).contains(&angle_to_facing) {
                self.setup_sidestep(play);
                self.actor.speed_xz *= 3.0;
            } else if angle_to_facing < 0x5FFF {
                self.setup_roll_back(play);
            }
        }
        true
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Flee => self.flee(play),
            Action::Ready => self.ready(play),
            Action::Advance => self.advance(play),
            Action::RollForward => self.roll_forward(play),
            Action::Pivot => self.pivot(play),
            Action::Circle => self.circle(play),
            Action::SpinDodge => self.spin_dodge(play),
            Action::Slash => self.slash(play),
            Action::SpinAttack => self.spin_attack(play),
            Action::RollBack => self.roll_back(play),
            Action::Stunned => self.stunned(play),
            Action::Damaged => self.damaged(play),
            Action::Jump => self.jump(play),
            Action::Block => self.block(play),
            Action::Sidestep => self.sidestep(play),
            Action::Defeated => self.defeated(play),
        }
    }

    /// Whether she's drawn (`EnGeldB_Draw`: not while she waits unseen).
    pub fn drawn(&self) -> bool {
        self.state != State::Wait || !self.invisible
    }

    /// `EnGeldB_OverrideLimbDraw`'s turn of the neck.
    fn override_limb(limb: usize, rot: &mut [i16; 3], head_rot: [i16; 3]) {
        if limb == GERUDO_RED_LIMB_NECK {
            rot[2] = rot[2].wrapping_add(head_rot[0]);
            rot[0] = rot[0].wrapping_add(head_rot[1]);
            rot[1] = rot[1].wrapping_add(head_rot[2]);
        }
    }

    /// `EnGeldB_PostLimbDraw`'s frozen body part of a limb.
    fn body_part(limb: usize) -> Option<usize> {
        Some(match limb {
            GERUDO_RED_LIMB_NECK => 0,
            GERUDO_RED_LIMB_L_SWORD => 1,
            GERUDO_RED_LIMB_R_SWORD => 2,
            GERUDO_RED_LIMB_L_UPPER_ARM => 3,
            GERUDO_RED_LIMB_R_UPPER_ARM => 4,
            GERUDO_RED_LIMB_TORSO => 5,
            GERUDO_RED_LIMB_WAIST => 6,
            GERUDO_RED_LIMB_L_FOOT => 7,
            GERUDO_RED_LIMB_R_FOOT => 8,
            _ => return None,
        })
    }

    /// `EnGeldB_PostLimbDraw` for `limb` at `m`.
    fn post_limb_draw(&mut self, play: &mut PlayState, limb: usize, m: Mat4) {
        match limb {
            GERUDO_RED_LIMB_R_SWORD => {
                let [q0, q1, q2, q3] = SWORD_QUAD_OFFSETS.map(|p| m.transform_point3(p));
                self.sword_collider.set_vertices(q0, q1, q2, q3);
                if self.sword_state < 0 || (self.state != State::Slash && self.state != State::SpinAttack) {
                    if let Some(b) = play.effect_blure_mut(self.blure_index) {
                        b.add_space();
                    }
                    self.sword_state = 0;
                } else if self.sword_state > 0
                    && let Some(b) = play.effect_blure_mut(self.blure_index)
                {
                    b.add_vertex(m.transform_point3(SWORD_TIP_OFFSET), m.transform_point3(SWORD_HILT_OFFSET));
                }
            }
            GERUDO_RED_LIMB_L_FOOT => {
                self.left_foot_pos = m.transform_point3(FOOT_OFFSET);
                self.actor.shape_feet_pos[0] = self.left_foot_pos;
            }
            GERUDO_RED_LIMB_R_FOOT => {
                self.right_foot_pos = m.transform_point3(FOOT_OFFSET);
                self.actor.shape_feet_pos[1] = self.right_foot_pos;
            }
            _ => {}
        }
        if self.ice_timer != 0
            && let Some(i) = Self::body_part(limb)
        {
            // (Vec3s: whole units.)
            self.body_parts_pos[i] = m.transform_point3(Vec3::ZERO).trunc();
        }
    }
}

/// What [`EnGeldB::update_with_steps`] tells: `prevFrame`, and whether the animation passed a frame on
/// which a foot comes down.
#[derive(Clone, Copy)]
struct Steps {
    prev_frame: i32,
    passed: bool,
}

impl ActorImpl for EnGeldB {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnGeldB_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collision_check(play);
        if self.actor.col_chk_info.damage_reaction != GELDB_DMG_REACT_UNK_6 {
            self.actor.move_forward();
            self.actor.update_bg_check_info(&play.col, 15.0, 30.0, 60.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
            self.run_action(play);
            self.actor.focus_pos = self.actor.world_pos;
            self.actor.focus_pos.y += 40.0;
            self.turn_head();
        }
        self.body_collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.body_collider);
        if self.state >= State::Ready && self.spin_attack_state < 2 && (self.actor.color_filter_timer == 0 || self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED == 0) {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
        }
        if self.state == State::Block && self.skel.cur_frame == 0.0 {
            play.collision_check_set_ac(&self.actor, COL_BLOCK, &mut self.block_collider);
        }
        if self.sword_state > 0 {
            play.collision_check_set_at(&self.actor, COL_SWORD, &mut self.sword_collider);
        }
        if self.blink_state == 0 {
            if play.rand.zero_one() < 0.1 && play.gameplay_frames.is_multiple_of(4) {
                self.blink_state += 1;
            }
        } else {
            self.blink_state = (self.blink_state + 1) & 3;
        }
    }

    /// `EnGeldB_Draw`'s changes to the actor: Link beaten, her swing again at half speed, then 30 frames
    /// and he's out; `EnGeldB_PostLimbDraw`; the block's triangles; the ice.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.spin_attack_state >= 2 && self.skel.update() {
            if self.spin_attack_state == 2 {
                if let Some(a) = self.anims.as_ref().map(|a| a.spin_attack.clone()) {
                    self.skel.change(a, 0.5, 0.0, 12.0, ANIMMODE_ONCE_INTERP, 4.0);
                }
                self.spin_attack_state += 1;
                self.face_player();
            } else {
                self.timer -= 1;
                if self.timer == 0 {
                    // (Epona isn't sent home here, as she is by En_Ge1 and En_Ge2.)
                    throw_player_out(play);
                }
            }
        }
        if !self.drawn() {
            return;
        }
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        if let Some(skeleton) = self.skeleton.clone() {
            let head_rot = [self.head_rot.x, self.head_rot.y, self.head_rot.z];
            let mut posts = Vec::new();
            draw_opa_pose(
                &skeleton,
                &self.skel.joint_table,
                |limb, _, rot| {
                    Self::override_limb(limb, rot, head_rot);
                    LimbDraw::Default(Mat4::IDENTITY)
                },
                |limb, m| posts.push((limb, m)),
            );
            for (limb, m) in posts {
                self.post_limb_draw(play, limb, model * m);
            }
        }
        if self.state == State::Block {
            for (i, tri) in BLOCK_TRIS_OFFSETS.iter().enumerate() {
                let [a, b, c] = tri.map(|p| model.transform_point3(p));
                self.block_collider.set_vertices(i, a, b, c);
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
        // eyeTextures: open, half, shut, half.
        rs.switches = vec![[0, 1, 2, 1][(self.blink_state & 3) as usize]];
        rs
    }

    /// `EnGeldB_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let (&[x, y, z], &[eye]) = (rs.angles.as_slice(), rs.switches.as_slice()) else { return };
        if !self.drawn() {
            return;
        }
        let bones = skeleton.pose_override(&joints.rot, |limb, _, rot| {
            Self::override_limb(limb, rot, [x, y, z]);
            Mat4::IDENTITY
        });
        draw_red(PROFILE.name, true, eye as usize, actor_draw_matrix(rs), bones, out);
    }

    /// `EnGeldB_Destroy`: the music back, the trail freed.
    fn destroy(&mut self, play: &mut PlayState) {
        play.audio.func_800f5b58();
        play.effect_delete(self.blure_index);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            COL_SWORD => Some(ColliderMut::Quad(&mut self.sword_collider)),
            COL_BLOCK => Some(ColliderMut::Tris(&mut self.block_collider)),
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
