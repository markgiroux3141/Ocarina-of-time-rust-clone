//! `En_Bb` (`ovl_En_Bb/z_en_bb.c`): the Bubbles, the flying skulls in a flame (GAME-13 milestone
//! 4). `object_Bb`; the flame is `gameplay_keep`'s `gEffFire1DL`.
//!
//! The game's: **blue** ones in the Forest Temple (seven: rooms 4, 10, 11 and 21); **green** ones
//! there (two, room 20) and in Ganon's Castle (one), **big green** ones at the Bottom of the Well
//! and in the Spirit Temple (one each); **red** ones in the Fire Temple (fourteen), the Shadow
//! Temple (one), Ganon's Castle (four) and the Gerudo Training Ground (two); **white** ones in the
//! Spirit Temple (three).
//!
//! - **Blue** (4 health): flits 50 over the floor within 300 of home, slow and then in darts of 6
//!   and more (at Link within 200), bouncing off the walls; a bomb within 300 draws it (a hop, then
//!   it circles in to it). It shoves off from what it bites (8 damage).
//! - **Red** (4 health): hidden 80 under the lava until Link is within 250 in front of it, then up
//!   (`EnBb_Red`) with a **trail of five flames** (`En_Bb` too, type 0, each following the one
//!   before's last place), bouncing about at 5; back on lava (floor types 2, 3 and 9) it hides,
//!   goes home and waits 120 frames. Its bite burns.
//! - **White** (4 health): no flame, a white streak (`EffectBlure`) behind it; from point to point
//!   of its path at 10, spinning 40 to 70 frames at each.
//! - **Green** (1 health): round its home on a circle of `bobSize`, looking at Link; its flame burns
//!   180 to 210 frames and is out for 60 to 90. The **big** one (scale 0.03, a sphere of 66) takes
//!   its circle along a path.
//! - **The flame is its guard**: blue, red and green take a sword's blow only with it out
//!   (`flameScaleX` under 20). The shield puts it out (`AT_BOUNCED`: the blue and the red fall,
//!   `EnBb_Down`, hopping on the floor 200 frames with no flame; the green's goes out the next
//!   frame), and so do arrows, bombs, the hammer and the like (`dmgEffect` 10, 11, 12, 14), which
//!   hurt it too. The Deku Nut, the boomerang and the hookshot stun it (blue, 80 frames); ice
//!   freezes it. The red is stunned by none of them (reaction 13: one frame's pause).
//! - Dead, it's thrown back at 7 for five frames and breaks (`BodyBreak`: its six limbs as
//!   `En_Part` 3, 11 on fire), and drops from table 13.
//!
//! Params: bits 0 to 7 the type, signed (0xFF blue, 0xFE red, 0xFD white, 0xFC green, 0xFB big
//! green; 0 a red one's flame, which its red one kills by writing 11). Bits 8 to 15: a white one's
//! path; a green one's circle in its low four bits (× 20), and a big one's path in the high four;
//! 0xFF for the blue and red, unread. Init writes 0xFF over them.
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::bgcheck::BGCHECK_Y_MIN;
use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, f2s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_pitch, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_EXPLOSIVE, ActorHandle, ActorImpl, ActorProfile, actor_get_collided_explosive, actor_spawn_floor_dust_ring, audio_play_actor_sfx2, math_cos_f, math_sin_f};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_EN_GOMA_JR_FREEZE, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::effect::EffectInit;
use oot_game::effect::blure::{EffectBlureInit, EffectBlureInit1};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};
use oot_game::surface::SurfaceType;
use oot_game::sys_matrix::MtxF;

use crate::en_arrow::{ACTOR_FLAG_ATTACHED_TO_ARROW, ACTOR_FLAG_CAN_ATTACH_TO_ARROW};
use crate::en_part::{BODYBREAK_OBJECT_SLOT_DEFAULT, BODYBREAK_STATUS_FINISHED, BodyBreak};

/// `ACTOR_EN_BB` (`actor_table.h`: 0x0069).
pub const ACTOR_EN_BB: i16 = 0x0069;
/// `OBJECT_BB` (`object_table.h`: 0x005D).
pub const OBJECT: &str = "object_Bb";
const SKEL: &str = "object_Bb_Skel_001A30";
/// `SkelAnime_Init`'s 16 joints: the root's position and 15 limbs.
const LIMB_COUNT: usize = 15;

/// `En_Bb_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating, the
/// body hit's sound for Player).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_BB,
    name: "En_Bb",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `EnBbType` (`z_en_bb.h`).
pub const ENBB_GREEN_BIG: i16 = -5;
pub const ENBB_GREEN: i16 = -4;
pub const ENBB_WHITE: i16 = -3;
pub const ENBB_RED: i16 = -2;
pub const ENBB_BLUE: i16 = -1;
pub const ENBB_FLAME_TRAIL: i16 = 0;
pub const ENBB_KILL_TRAIL: i16 = 11;

/// The type: the low byte, signed once init has filled the high one (`EnBbType`).
pub const TYPE: Field = Field::params(
    "params & 0xFF",
    0,
    8,
    Kind::Named(&[
        (0xFF, "ENBB_BLUE: flits about, darting at Link"),
        (0xFE, "ENBB_RED: jumps out of lava with a trail of flames"),
        (0xFD, "ENBB_WHITE: along a path, no flame"),
        (0xFC, "ENBB_GREEN: in a circle, its flame on and off"),
        (0xFB, "ENBB_GREEN_BIG: a big green one, its circle along a path"),
        (0, "ENBB_FLAME_TRAIL: a flame of a red one's trail (its spawn, never placed)"),
    ]),
    "which Bubble",
);
const W: &str = "params & 0xFF";
/// `path` (`ENBB_WHITE`): `params >> 8`.
pub const PATH: Field = Field::params("params >> 8", 8, 8, Kind::PathIndex, "the path it flies").when(W, &[0xFD]);
/// `actionState & 0xF` of a green one: `bobSize` / 20.
pub const BOB: Field = Field::params("(params >> 8) & 0xF", 8, 4, Kind::Range(0, 15), "its circle's radius, in 20s").when(W, &[0xFB, 0xFC]);
/// `path` (`ENBB_GREEN_BIG`): `params >> 12`.
pub const BIG_PATH: Field = Field::params("params >> 12", 12, 4, Kind::PathIndex, "the path its circle goes along").when(W, &[0xFB]);
/// `actionState`'s first value, which the blue and the red don't need: the game's are 0xFF.
pub const HIGH: Field = Field::params("params >> 8 (unread)", 8, 8, Kind::Unused, "nothing: the game's are 0xFF").when(W, &[0xFE, 0xFF]);

/// En_Bb's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, PATH, BOB, BIG_PATH, HIGH],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x061C).cond("C-Up while it's targeted").note("Navi: a Blue Bubble: the shield"),
        TextLine::new(0x061D).cond("C-Up while it's targeted").note("Navi: a White Bubble: when it stops"),
        TextLine::new(0x061E).cond("C-Up while it's targeted").note("Navi: a Green Bubble: when its fire vanishes"),
        TextLine::new(0x0624).cond("C-Up while it's targeted").note("Navi: a Red Bubble: the shield"),
    ],
};

/// `NAVI_ENEMY_BLUE_BUBBLE`, `_WHITE_BUBBLE`, `_GREEN_BUBBLE`, `_RED_BUBBLE` (`actor.h`).
pub const NAVI_ENEMY_BLUE_BUBBLE: u8 = 0x1C;
pub const NAVI_ENEMY_WHITE_BUBBLE: u8 = 0x1D;
pub const NAVI_ENEMY_GREEN_BUBBLE: u8 = 0x1E;
pub const NAVI_ENEMY_RED_BUBBLE: u8 = 0x24;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_13, false)` (`z_en_item00.h`: the table
/// × 16).
const DROP_TABLE_13: i16 = 13 * 16;
/// `FLOOR_TYPE_2`, `_3`, `_9` (`bgcheck.h`): lava and the void, where the red one hides.
const HIDING_FLOORS: [u32; 3] = [2, 3, 9];

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_BUBLE_WING` (0x38C8).
pub const NA_SE_EN_BUBLE_WING: u16 = 0x38C8;
/// `NA_SE_EN_BUBLE_MOUTH` (0x38C9).
pub const NA_SE_EN_BUBLE_MOUTH: u16 = 0x38C9;
/// `NA_SE_EN_BUBLE_LAUGH` (0x38CA).
pub const NA_SE_EN_BUBLE_LAUGH: u16 = 0x38CA;
/// `NA_SE_EN_BUBLE_BITE` (0x38CB).
pub const NA_SE_EN_BUBLE_BITE: u16 = 0x38CB;
/// `NA_SE_EN_BUBLE_UP` (0x38CC).
pub const NA_SE_EN_BUBLE_UP: u16 = 0x38CC;
/// `NA_SE_EN_BUBLE_DOWN` (0x38CD).
pub const NA_SE_EN_BUBLE_DOWN: u16 = 0x38CD;
/// `NA_SE_EN_BUBLE_DEAD` (0x38CE).
pub const NA_SE_EN_BUBLE_DEAD: u16 = 0x38CE;
/// `NA_SE_EN_BUBLEFALL_FIRE` (0x38CF).
pub const NA_SE_EN_BUBLEFALL_FIRE: u16 = 0x38CF;
/// `NA_SE_EN_BUBLE_DAMAGE` (0x38E3).
pub const NA_SE_EN_BUBLE_DAMAGE: u16 = 0x38E3;

/// `EnBbMoveMode`: `BBMOVE_NORMAL` (the floor and walls checked), `_NOCLIP`, `_HIDDEN` (nothing
/// drawn, nothing hit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveMode {
    Normal,
    NoClip,
    Hidden,
}

/// `EnBbBlueActionState`, `EnBbRedActionState`, `EnBbGreenActionState`: `actionState`.
pub const BBBLUE_NORMAL: i16 = 0;
pub const BBBLUE_AGGRO: i16 = 1;
pub const BBRED_WAIT: i16 = 0;
pub const BBRED_ATTACK: i16 = 1;
pub const BBRED_HIDE: i16 = 2;
pub const BBGREEN_FLAME_ON: i16 = 0;
pub const BBGREEN_FLAME_OFF: i16 = 1;

/// `EnBbAction` (`action`) and its `actionFunc`: one goes with the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    /// `BB_DAMAGE`, `EnBb_Damage`.
    Damage,
    /// `BB_KILL`, `EnBb_Death`.
    Kill,
    /// `BB_FLAME_TRAIL`, `EnBb_FlameTrail`.
    FlameTrail,
    /// `BB_DOWN`, `EnBb_Down`.
    Down,
    /// `BB_STUNNED`, `EnBb_Stunned`.
    Stunned,
    /// `BB_UNUSED`: no function (a type the game doesn't have, with a high byte: it would crash).
    Unused,
    /// `BB_BLUE`, `EnBb_Blue`.
    Blue,
    /// `BB_RED`, `EnBb_Red`.
    Red,
    /// `BB_WHITE`, `EnBb_White`.
    White,
    /// `BB_GREEN`, `EnBb_Green`.
    Green,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::Damage => "EnBb_Damage",
            Action::Kill => "EnBb_Death",
            Action::FlameTrail => "EnBb_FlameTrail",
            Action::Down => "EnBb_Down",
            Action::Stunned => "EnBb_Stunned",
            Action::Unused => "NULL",
            Action::Blue => "EnBb_Blue",
            Action::Red => "EnBb_Red",
            Action::White => "EnBb_White",
            Action::Green => "EnBb_Green",
        }
    }
}

/// `sDamageTableBlueGreen`.
pub static S_DAMAGE_TABLE_BLUE_GREEN: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0xF), // Deku nut
        dmg_entry(2, 0x0), // Deku stick
        dmg_entry(1, 0x0), // Slingshot
        dmg_entry(2, 0xA), // Explosive
        dmg_entry(0, 0xF), // Boomerang
        dmg_entry(2, 0xE), // Normal arrow
        dmg_entry(2, 0xA), // Hammer swing
        dmg_entry(0, 0xF), // Hookshot
        dmg_entry(1, 0x0), // Kokiri sword
        dmg_entry(2, 0x0), // Master sword
        dmg_entry(4, 0x0), // Giant's Knife
        dmg_entry(2, 0xE), // Fire arrow
        dmg_entry(4, 0xC), // Ice arrow
        dmg_entry(4, 0xB), // Light arrow
        dmg_entry(0, 0x0), // Unk arrow 1
        dmg_entry(0, 0x0), // Unk arrow 2
        dmg_entry(0, 0x0), // Unk arrow 3
        dmg_entry(0, 0x6), // Fire magic
        dmg_entry(3, 0x9), // Ice magic
        dmg_entry(3, 0x8), // Light magic
        dmg_entry(0, 0xA), // Shield
        dmg_entry(0, 0xA), // Mirror Ray
        dmg_entry(1, 0x0), // Kokiri spin
        dmg_entry(4, 0x0), // Giant spin
        dmg_entry(2, 0x0), // Master spin
        dmg_entry(2, 0x0), // Kokiri jump
        dmg_entry(8, 0x0), // Giant jump
        dmg_entry(4, 0x0), // Master jump
        dmg_entry(0, 0x6), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0xA), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sDamageTableRed`.
pub static S_DAMAGE_TABLE_RED: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0xD), // Deku nut
        dmg_entry(0, 0xD), // Deku stick
        dmg_entry(0, 0xD), // Slingshot
        dmg_entry(2, 0xA), // Explosive
        dmg_entry(0, 0xD), // Boomerang
        dmg_entry(2, 0xE), // Normal arrow
        dmg_entry(2, 0xA), // Hammer swing
        dmg_entry(0, 0xD), // Hookshot
        dmg_entry(0, 0xD), // Kokiri sword
        dmg_entry(2, 0xE), // Master sword
        dmg_entry(4, 0xE), // Giant's Knife
        dmg_entry(2, 0xE), // Fire arrow
        dmg_entry(4, 0x9), // Ice arrow
        dmg_entry(2, 0xE), // Light arrow
        dmg_entry(4, 0xE), // Unk arrow 1
        dmg_entry(2, 0xE), // Unk arrow 2
        dmg_entry(2, 0xE), // Unk arrow 3
        dmg_entry(0, 0x6), // Fire magic
        dmg_entry(3, 0x9), // Ice magic
        dmg_entry(0, 0x6), // Light magic
        dmg_entry(0, 0xA), // Shield
        dmg_entry(0, 0xA), // Mirror Ray
        dmg_entry(1, 0x0), // Kokiri spin
        dmg_entry(4, 0xE), // Giant spin
        dmg_entry(2, 0xE), // Master spin
        dmg_entry(2, 0x0), // Kokiri jump
        dmg_entry(8, 0xE), // Giant jump
        dmg_entry(4, 0xE), // Master jump
        dmg_entry(0, 0x6), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0xA), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sDamageTableWhite`.
pub static S_DAMAGE_TABLE_WHITE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0xF), // Deku nut
        dmg_entry(2, 0xE), // Deku stick
        dmg_entry(1, 0xE), // Slingshot
        dmg_entry(2, 0xA), // Explosive
        dmg_entry(0, 0xF), // Boomerang
        dmg_entry(2, 0xE), // Normal arrow
        dmg_entry(2, 0xA), // Hammer swing
        dmg_entry(0, 0xF), // Hookshot
        dmg_entry(1, 0xE), // Kokiri sword
        dmg_entry(2, 0xE), // Master sword
        dmg_entry(4, 0xE), // Giant's Knife
        dmg_entry(4, 0x5), // Fire arrow
        dmg_entry(2, 0xE), // Ice arrow
        dmg_entry(2, 0xE), // Light arrow
        dmg_entry(4, 0xE), // Unk arrow 1
        dmg_entry(2, 0xE), // Unk arrow 2
        dmg_entry(2, 0xE), // Unk arrow 3
        dmg_entry(4, 0x7), // Fire magic
        dmg_entry(0, 0x6), // Ice magic
        dmg_entry(0, 0x6), // Light magic
        dmg_entry(0, 0xA), // Shield
        dmg_entry(0, 0xA), // Mirror Ray
        dmg_entry(1, 0xE), // Kokiri spin
        dmg_entry(4, 0xE), // Giant spin
        dmg_entry(2, 0xE), // Master spin
        dmg_entry(2, 0xE), // Kokiri jump
        dmg_entry(8, 0xE), // Giant jump
        dmg_entry(4, 0xE), // Master jump
        dmg_entry(0, 0x6), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0xA), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sJntSphElementsInit`: one sphere (4 × 3, moved by `EnBb_Update`), hit by everything but the
/// shield and the mirror's ray; its attack is set up by init.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, -120, 0], radius: 4 },
    scale: 300,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_HIT3, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };

/// `sFireIceOffsets`: where the ice's chunks and the fire's flames go, over it.
const FIRE_ICE_OFFSETS: [Vec3; 12] = [
    Vec3::new(13.0, 10.0, 0.0),
    Vec3::new(5.0, 25.0, 5.0),
    Vec3::new(-5.0, 25.0, 5.0),
    Vec3::new(-13.0, 10.0, 0.0),
    Vec3::new(5.0, 25.0, -5.0),
    Vec3::new(-5.0, 25.0, -5.0),
    Vec3::new(0.0, 10.0, -13.0),
    Vec3::new(5.0, 0.0, 5.0),
    Vec3::new(5.0, 0.0, -5.0),
    Vec3::new(0.0, 10.0, 13.0),
    Vec3::new(-5.0, 0.0, 5.0),
    Vec3::new(-5.0, 0.0, -5.0),
];

/// The limbs' lists (`object_Bb_Skel_001A30`'s limb table, 1-based as the draw's callbacks): the
/// pieces it breaks into.
pub const LIMB_DLISTS: [Option<&str>; LIMB_COUNT + 1] = [
    None,
    None,
    None,
    None,
    Some("object_Bb_DL_000D40"),
    None,
    None,
    None,
    Some("object_Bb_DL_000C20"),
    Some("object_Bb_DL_000CB0"),
    None,
    None,
    None,
    Some("object_Bb_DL_001190"),
    Some("object_Bb_DL_001100"),
    Some("object_Bb_DL_000E08"),
];

/// The skull (`Gfx_SetupDL_25Opa`).
pub const BAKE: &str = "En_Bb/skull";
/// `gEffFire1DL` (`Gfx_SetupDL_25Xlu`) with its scroll and colours.
pub const FLAME_BAKE: &str = "En_Bb/flame";
/// The flame's scroll (segment 8), and its colours, run before the list.
const SEG_SCROLL: u8 = 0x08;
const SEG_FLAME_COLORS: u8 = 0x0C;

/// The flame's scroll: `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x40, 1, 0,
/// ((gameplayFrames + flameScrollMod × 10) × (-20 - flameScrollMod × -2)) % 0x200, 0x20, 0x80)`
/// (unsigned: `gameplayFrames` is a `u32`).
pub fn flame_scroll(gameplay_frames: u32, flame_scroll_mod: i16) -> Vec<(u32, u32)> {
    let m = flame_scroll_mod as i32;
    let y = gameplay_frames.wrapping_add((m * 10) as u32).wrapping_mul((-20 - m * -2) as u32) % 0x200;
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, y, 0x20, 0x80)
}

/// The flame's colours: `gDPSetPrimColor(0x80, 0x80, 255, 255, flamePrimBlue, flamePrimAlpha)`,
/// `gDPSetEnvColor(flameEnvColor, 0)`.
fn flame_colors(prim_blue: u8, prim_alpha: u8, env: [u8; 3]) -> Vec<(u32, u32)> {
    vec![(0xFA00_8080, u32::from_be_bytes([255, 255, prim_blue, prim_alpha])), (0xFB00_0000, u32::from_be_bytes([env[0], env[1], env[2], 0])), (0xDF00_0000, 0)]
}

/// The skull's skeleton and the flame.
pub fn bakes() -> Vec<MeshBake> {
    vec![
        MeshBake { name: BAKE.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() } },
        MeshBake {
            name: FLAME_BAKE.into(),
            object: "gameplay_keep".into(),
            segments: vec![(SEG_FLAME_COLORS, BakeSegment::Dynamic(flame_colors(255, 255, [255, 0, 0]))), (SEG_SCROLL, BakeSegment::Dynamic(flame_scroll(0, 0)))],
            prelude: vec![SEG_FLAME_COLORS],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFire1DL".into())]),
        },
    ]
}

/// The animations of `object_Bb` the overlay plays: `_000444` (the wings), `_000184` (biting).
struct Anims {
    fly: Anim,
    bite: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Bb: {e:#}")).ok();
        Some(Anims { fly: get("object_Bb_Anim_000444")?, bite: get("object_Bb_Anim_000184")? })
    }
}

/// `Math_Vec3f_DistXZ`.
fn dist_xz(a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    (dx * dx + dz * dz).sqrt()
}

/// `ABS(yawDiff) > 0x4000`.
fn over_quarter(yaw_diff: i16) -> bool {
    (yaw_diff as i32).abs() > 0x4000
}

pub struct EnBb {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    /// `action`, `actionFunc`.
    pub action: Action,
    pub move_mode: MoveMode,
    pub timer: i32,
    pub action_state: i16,
    /// `charge`: the blue one darting.
    pub charge: bool,
    /// `actionVar1`: a flame's place in the trail (`vTrailIdx`); the phase of the blue one's hop as
    /// it finds a bomb (`vBombHopPhase`).
    pub action_var1: i16,
    /// `actionVar2`: the blue one's yaw to come (`vMoveAngleY`), the green one's frames of flame
    /// (`vFlameTimer`), a trail flame's full alpha (`vTrailMaxAlpha`).
    pub action_var2: i16,
    pub flame_scroll_mod: i16,
    pub bob_phase: f32,
    pub bob_size: f32,
    pub max_speed_xz: f32,
    pub fly_height_mod: f32,
    pub bob_speed_mod: f32,
    pub flame_scale_y: f32,
    pub flame_scale_x: f32,
    pub waypoint_pos: Vec3,
    pub path: u8,
    pub waypoint: u8,
    pub flame_prim_blue: u8,
    pub flame_prim_alpha: u8,
    pub flame_env_color: [u8; 3],
    /// `blureIdx`: the white one's streak.
    pub blure_idx: Option<usize>,
    pub fire_ice_timer: i16,
    /// `dmgEffect`: the damage table's reaction.
    pub dmg_effect: u8,
    pub collider: ColliderJntSph,
    pub body_break: BodyBreak,
    /// `targetActor`: a trail's red Bubble, the blue one's bomb.
    pub target_actor: Option<ActorHandle>,
}

impl EnBb {
    /// `actor.params` as `EnBbType` compares it: the low byte, signed (`ENBB_KILL_TRAIL` and the
    /// trail's 0 as they are).
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params) as i8 as i16
    }

    /// A Bubble itself, not a trail's flame (`params <= ENBB_BLUE`).
    fn is_bubble(&self) -> bool {
        self.ty() <= ENBB_BLUE
    }

    /// `Animation_PlayLoop`.
    fn play_loop(&mut self, f: impl Fn(&Anims) -> &Anim) {
        if let Some(a) = self.anims.as_ref().map(|a| f(a).clone()) {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        }
    }

    /// `(s32)skelAnime.curFrame`.
    fn frame(&self) -> i32 {
        self.skel.cur_frame as i32
    }

    /// Both flame scales towards `y` and `x`, 10 a frame.
    fn step_flame(&mut self, y: f32, x: f32, step: f32) {
        smooth_step_to_f(&mut self.flame_scale_y, y, 1.0, step, 0.0);
        smooth_step_to_f(&mut self.flame_scale_x, x, 1.0, step, 0.0);
    }

    /// Off a wall it runs into: its way mirrored about the wall's, the flag cleared.
    fn bounce_off_wall(&mut self) {
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            if over_quarter(self.actor.world_rot.y.wrapping_sub(self.actor.wall_yaw)) {
                self.actor.world_rot.y = self.mirrored_yaw();
            }
            self.actor.bg_check_flags &= !BGCHECKFLAG_WALL;
        }
    }

    /// `wallYaw + wallYaw - world.rot.y - 0x8000`.
    fn mirrored_yaw(&self) -> i16 {
        self.actor.wall_yaw.wrapping_add(self.actor.wall_yaw).wrapping_sub(self.actor.world_rot.y).wrapping_sub(i16::MIN)
    }

    /// On a floor of `HIDING_FLOORS`.
    fn on_hiding_floor(&self, play: &PlayState) -> bool {
        self.actor.floor_poly.is_some_and(|p| HIDING_FLOORS.contains(&play.col.floor_type(p)))
    }

    /// `EnBb_FindExplosive`: the first explosive (from the list's head) of params 0 within `range`.
    fn find_explosive(&self, play: &PlayState, range: f32) -> Option<ActorHandle> {
        play.actors.category(ACTORCAT_EXPLOSIVE).iter().copied().find(|&h| {
            // schema: another actor's params read whole, as the C does.
            play.actors.actor(h).is_some_and(|a| a.params == 0 && self.actor.world_pos.distance(a.world_pos) <= range)
        })
    }

    /// `EnBb_SpawnFlameTrail`: five flames, each the last one's child; smaller, fainter and later
    /// (`start_at_zero`: from nothing).
    fn spawn_flame_trail(&mut self, play: &mut PlayState, start_at_zero: bool) {
        let me = play.cur_actor;
        let mut now: Option<ActorHandle> = None;
        for i in 0..5i16 {
            let Ok(h) = play.actor_spawn(ACTOR_EN_BB, self.actor.world_pos, [0; 3], ENBB_FLAME_TRAIL) else { continue };
            match now {
                None => self.actor.child = Some(h),
                Some(n) => {
                    if let Some(a) = play.actors.actor_mut(n) {
                        a.child = Some(h);
                    }
                }
            }
            if let Some(next) = play.actors.downcast_mut::<EnBb>(h) {
                let f = i as f32;
                next.actor.parent = now.or(me);
                next.target_actor = me;
                next.action_var1 = i + 1;
                next.actor.scale.x = 1.0;
                next.flame_prim_alpha = (255 - i * 40) as u8;
                next.action_var2 = next.flame_prim_alpha as i16;
                next.actor.scale.y = 0.8 - f * 0.075;
                next.flame_scale_y = next.actor.scale.y;
                next.actor.scale.z = 1.0 - f * 0.094;
                next.flame_scale_x = next.actor.scale.z;
                if start_at_zero {
                    next.flame_prim_alpha = 0;
                    next.flame_scale_y = 0.0;
                    next.flame_scale_x = 0.0;
                }
                next.flame_scroll_mod = i + 1;
                next.timer = 2 * i as i32 + 2;
                next.flame_env_color[0] = 255;
            }
            now = Some(h);
        }
    }

    /// `EnBb_KillFlameTrail`: each flame of the trail unlinked and told to go
    /// (`ENBB_KILL_TRAIL`).
    fn kill_flame_trail(&mut self, play: &mut PlayState) {
        let mut next = self.actor.child.take();
        while let Some(h) = next {
            let Some(a) = play.actors.actor_mut(h) else { break };
            next = a.child;
            if a.id == ACTOR_EN_BB {
                a.parent = None;
                a.params = ENBB_KILL_TRAIL;
                // (Its own `child` is cleared as the next flame is unlinked from it.)
                if next.is_some() {
                    a.child = None;
                }
            }
        }
    }

    /// `EnBb_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: lockOnArrowOffset 10.
        actor.target_arrow_offset = 10.0;
        actor.col_chk_info.health = 4;
        let anims = Anims::load(play);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Bb: {e:#}")).ok());
        // PARAMS_GET_NOMASK(params, 8): signed.
        let action_state = HIGH.get(actor.params) as i8 as i16;
        let mut this = EnBb {
            // SkelAnime_Init(.., object_Bb_Anim_000444, .., 16).
            skel: SkelAnimeStd::init_flex(LIMB_COUNT, anims.as_ref().map(|a| a.fly.clone())),
            skeleton,
            anims,
            action: Action::Unused,
            move_mode: MoveMode::Normal,
            timer: 0,
            action_state,
            charge: false,
            action_var1: 0,
            action_var2: 0,
            flame_scroll_mod: 0,
            bob_phase: 0.0,
            bob_size: 0.0,
            max_speed_xz: 0.0,
            fly_height_mod: 0.0,
            bob_speed_mod: 0.0,
            flame_scale_y: 0.0,
            flame_scale_x: 0.0,
            waypoint_pos: Vec3::ZERO,
            path: PATH.get(actor.params) as u8,
            waypoint: 0,
            flame_prim_blue: 0,
            flame_prim_alpha: 0,
            flame_env_color: [0; 3],
            blure_idx: None,
            fire_ice_timer: 0,
            dmg_effect: 0,
            collider: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS),
            body_break: BodyBreak::default(),
            target_actor: None,
            actor,
        };
        let bob = BOB.get(this.actor.params);
        let big_path = BIG_PATH.get(this.actor.params) as u8;
        if this.is_bubble() {
            // params |= 0xFF00: the type alone.
            this.actor.params = this.ty();
            this.actor.shape_init(200.0, oot_game::shadow::ShadowDraw::Circle, 35.0);
        }
        // schema: any high byte (a Bubble's is 0xFF by now)
        if this.actor.params as u16 & 0xFF00 != 0 {
            this.timer = 0;
            this.flame_scale_y = 80.0;
            this.flame_scale_x = 100.0;
            let e = &mut this.collider.elements[0].info;
            e.at_elem_flags = ATELEM_ON | ATELEM_SFX_HARD;
            e.at_dmg_info.dmg_flags = DMG_DEFAULT;
            e.at_dmg_info.damage = 8;
            this.bob_size = this.action_state as f32 * 20.0;
            this.flame_prim_alpha = 255;
            this.move_mode = MoveMode::Normal;
            this.actor.scale = Vec3::splat(0.01);
            match this.ty() {
                ENBB_BLUE => {
                    this.actor.navi_enemy_id = NAVI_ENEMY_BLUE_BUBBLE;
                    this.actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE_BLUE_GREEN);
                    this.flame_prim_blue = 255;
                    this.flame_env_color[2] = 255;
                    this.actor.world_pos.y += 50.0;
                    this.setup_blue(play);
                    this.actor.flags |= ACTOR_FLAG_CAN_ATTACH_TO_ARROW;
                }
                ENBB_RED => {
                    this.actor.navi_enemy_id = NAVI_ENEMY_RED_BUBBLE;
                    this.actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE_RED);
                    this.flame_env_color[0] = 255;
                    this.collider.elements[0].info.at_dmg_info.hit_special_effect = HIT_SPECIAL_EFFECT_FIRE;
                    this.setup_red();
                }
                ENBB_WHITE => {
                    this.actor.navi_enemy_id = NAVI_ENEMY_WHITE_BUBBLE;
                    this.actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE_WHITE);
                    // EFFECT_BLURE1: white, 255 to 0, elemDuration 16, calcMode 2.
                    this.blure_idx = Some(play.effect_add(EffectInit::Blure(EffectBlureInit::One(EffectBlureInit1 {
                        p1_start_color: [255; 4],
                        p2_start_color: [255; 4],
                        p1_end_color: [255, 255, 255, 0],
                        p2_end_color: [255, 255, 255, 0],
                        elem_duration: 16,
                        unk_flag: 0,
                        calc_mode: 2,
                    }))));
                    this.setup_white(play);
                    this.set_waypoint(play);
                    this.face_waypoint();
                    this.actor.flags |= ACTOR_FLAG_CAN_ATTACH_TO_ARROW;
                }
                ty @ (ENBB_GREEN_BIG | ENBB_GREEN) => {
                    if ty == ENBB_GREEN_BIG {
                        this.path = big_path;
                        this.collider.elements[0].dim.model_sphere.radius = 0x16;
                        this.actor.scale = Vec3::splat(0.03);
                    }
                    this.actor.navi_enemy_id = NAVI_ENEMY_GREEN_BUBBLE;
                    this.bob_size = bob as f32 * 20.0;
                    this.actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE_BLUE_GREEN);
                    this.flame_env_color[1] = 255;
                    this.actor.col_chk_info.health = 1;
                    this.init_green(play);
                }
                ty => log::warn!("En_Bb: no such Bubble: {ty}"),
            }
            this.actor.focus_pos = this.actor.world_pos;
        } else {
            this.setup_flame_trail();
        }
        let d = &mut this.collider.elements[0].dim;
        d.world_sphere.radius = f2s(d.model_sphere.radius as f32 * d.scale);
        Box::new(this)
    }

    /// `EnBb_SetupFlameTrail`.
    fn setup_flame_trail(&mut self) {
        self.move_mode = MoveMode::NoClip;
        self.actor.velocity.y = 0.0;
        self.actor.gravity = 0.0;
        self.actor.speed_xz = 0.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::FlameTrail;
    }

    /// `EnBb_FlameTrail`: a frame behind the one before it, growing in; out with its Bubble's
    /// flame.
    fn flame_trail(&mut self, play: &mut PlayState) {
        // (prevPos, world.rot.y, velocity.y.)
        let parent = self.actor.parent.and_then(|h| play.actors.actor(h)).map(|p| (p.prev_pos, p.world_rot.y, p.velocity.y));
        if self.ty() == ENBB_KILL_TRAIL {
            if self.actor.parent.is_none() {
                self.setup_death(play);
            }
        } else if self.timer == 0 {
            let burning = self.target_actor.and_then(|h| play.actors.downcast::<EnBb>(h)).is_some_and(|t| t.flame_scale_y != 0.0);
            if burning {
                let (sy, sz) = (self.actor.scale.y, self.actor.scale.z);
                smooth_step_to_f(&mut self.flame_scale_y, sy, 1.0, sy * 0.1, 0.0);
                smooth_step_to_f(&mut self.flame_scale_x, sz, 1.0, sz * 0.1, 0.0);
                if self.flame_prim_alpha as i16 != self.action_var2 {
                    self.flame_prim_alpha = self.flame_prim_alpha.wrapping_add(10);
                    if self.action_var2 < self.flame_prim_alpha as i16 {
                        self.flame_prim_alpha = self.action_var2 as u8;
                    }
                }
            } else if self.flame_prim_alpha == 0 {
                self.actor.kill();
                return;
            } else {
                self.fade_flame();
            }
            if let Some((prev_pos, ..)) = parent {
                self.actor.world_pos = prev_pos;
            }
        } else {
            self.timer -= 1;
            if let Some((_, yaw, _)) = parent {
                self.actor.world_rot.y = yaw;
                self.actor.shape_rot.y = yaw;
            }
        }
        if let Some((_, _, velocity_y)) = parent {
            self.actor.velocity.y = velocity_y;
        }
    }

    /// `flamePrimAlpha` down 20, to 0.
    fn fade_flame(&mut self) {
        self.flame_prim_alpha = if self.flame_prim_alpha <= 20 { 0 } else { self.flame_prim_alpha - 20 };
    }

    /// `EnBb_SetupDeath`.
    fn setup_death(&mut self, play: &mut PlayState) {
        if self.is_bubble() {
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.actor.speed_xz = -7.0;
            self.timer = 5;
            self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(0x4E20);
            let pos = self.actor.projected_pos;
            play.with_ss(|s| s.dead_sound_spawn_stationary(pos, NA_SE_EN_BUBLE_DEAD, 1, 1, 0x28));
        }
        self.action = Action::Kill;
    }

    /// `EnBb_Death`: tumbling five frames, then its pieces, its drop, and gone; a trail's flame
    /// fades.
    fn death(&mut self, play: &mut PlayState) {
        if self.is_bubble() {
            self.step_flame(0.0, 0.0, 30.0);
            if self.timer != 0 {
                self.timer -= 1;
                self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_sub(0x4E20);
                return;
            }
            if self.body_break.val == BODYBREAK_STATUS_FINISHED {
                self.body_break.alloc(12);
            }
            let en_part_type = if self.dmg_effect == 7 || self.dmg_effect == 5 { 11 } else { 3 };
            if !self.body_break.spawn_parts(&mut self.actor, play, en_part_type) {
                return;
            }
            let pos = self.actor.world_pos;
            crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_13);
        } else if self.flame_prim_alpha != 0 {
            self.fade_flame();
            return;
        }
        self.actor.kill();
    }

    /// `EnBb_SetupDamage`.
    fn setup_damage(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_DAMAGE);
        if self.ty() > ENBB_GREEN {
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            if self.actor.bg_check_flags & BGCHECKFLAG_WALL == 0 {
                self.actor.speed_xz = -7.0;
            }
            self.actor.shape_y_offset = 1500.0;
        }
        if self.ty() == ENBB_RED {
            self.kill_flame_trail(play);
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 12);
        self.timer = 5;
        self.action = Action::Damage;
    }

    /// `EnBb_Damage`: sliding to a stop, then down.
    fn damage(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        if self.actor.speed_xz == 0.0 {
            self.actor.shape_y_offset = 200.0;
            self.setup_down(play);
        }
    }

    /// `EnBb_SetupBlue`.
    fn setup_blue(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.fly);
        self.actor.speed_xz = play.rand.zero_one() * 0.5 + 0.5;
        self.timer = (play.rand.zero_one() * 20.0 + 40.0) as i32;
        // unk_264: written, never read (its roll taken all the same).
        let _ = play.rand.zero_one();
        self.target_actor = None;
        self.action = Action::Blue;
    }

    /// `EnBb_Blue`: see the module's docs.
    fn blue(&mut self, play: &mut PlayState) {
        self.step_flame(80.0, 100.0, 10.0);
        if self.actor.floor_height > BGCHECK_Y_MIN {
            smooth_step_to_f(&mut self.actor.world_pos.y, self.actor.floor_height + 50.0 + self.fly_height_mod, 1.0, 0.5, 0.0);
        }
        self.skel.update();
        if math_cos_f(self.bob_phase) == 0.0 {
            self.bob_speed_mod = play.rand.zero_one() * if self.charge { 2.0 } else { 4.0 };
        }
        self.actor.world_pos.y += math_cos_f(self.bob_phase) * (1.0 + self.bob_speed_mod);
        self.bob_phase += 0.2;
        smooth_step_to_f(&mut self.actor.speed_xz, self.max_speed_xz, 1.0, 0.5, 0.0);

        if dist_xz(self.actor.world_pos, self.actor.home_pos) > 300.0 {
            self.action_var2 = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
            smooth_step_to_s(&mut self.actor.world_rot.y, self.action_var2, 1, 0x7D0, 0);
        } else {
            self.timer -= 1;
            if self.timer <= 0 {
                self.charge = !self.charge;
                self.fly_height_mod = f2s(math_cos_f(self.bob_phase) * 10.0) as f32;
                self.actor.speed_xz = 0.0;
                if self.charge && self.target_actor.is_none() {
                    self.action_var2 = self.actor.world_rot.y;
                    if self.actor.xz_dist_to_player < 200.0 {
                        self.play_loop(|a| &a.bite);
                        self.action_var2 = self.actor.yaw_towards_player;
                    }
                    self.max_speed_xz = play.rand.zero_one() * 1.5 + 6.0;
                    self.timer = (play.rand.zero_one() * 5.0 + 20.0) as i32;
                    self.action_state = BBBLUE_NORMAL;
                } else {
                    self.play_loop(|a| &a.fly);
                    self.max_speed_xz = play.rand.zero_one() * 1.5 + 1.0;
                    self.timer = (play.rand.zero_one() * 20.0 + 40.0) as i32;
                    self.action_var2 = f2s(math_sin_f(self.bob_phase) * 65535.0);
                }
            }
            if self.actor.xz_dist_to_player < 150.0 && self.action_state != BBBLUE_NORMAL {
                if !self.charge {
                    self.play_loop(|a| &a.bite);
                    self.max_speed_xz = play.rand.zero_one() * 1.5 + 6.0;
                    self.timer = (play.rand.zero_one() * 5.0 + 20.0) as i32;
                    self.action_var2 = self.actor.yaw_towards_player;
                    self.charge = true;
                    self.action_state = BBBLUE_AGGRO;
                }
            } else if self.actor.xz_dist_to_player < 200.0 {
                self.action_var2 = self.actor.yaw_towards_player;
            }
            let explosive = match self.target_actor {
                None => self.find_explosive(play, 300.0),
                // schema: another actor's params read whole, as the C does.
                Some(h) => play.actors.actor(h).is_some_and(|a| a.params == 0).then_some(h),
            };
            if let Some((h, pos)) = explosive.and_then(|h| Some((h, play.actors.actor(h)?.world_pos))) {
                self.action_var2 = vec3f_yaw(self.actor.world_pos, pos);
                if self.action_var1 == 0 && Some(h) != self.target_actor {
                    self.action_var1 = i16::MIN;
                    self.target_actor = Some(h);
                    self.actor.speed_xz *= 0.5;
                }
                smooth_step_to_s(&mut self.actor.world_rot.y, self.action_var2, 1, 0x1388, 0);
                smooth_step_to_f(&mut self.actor.world_pos.x, pos.x, 1.0, 1.5, 0.0);
                smooth_step_to_f(&mut self.actor.world_pos.y, pos.y + 40.0, 1.0, 1.5, 0.0);
                smooth_step_to_f(&mut self.actor.world_pos.z, pos.z, 1.0, 1.5, 0.0);
            } else {
                self.target_actor = None;
            }
            if self.action_var1 != 0 {
                self.actor.world_pos.y += -cos_s(self.action_var1) * 10.0;
                self.action_var1 = self.action_var1.wrapping_add(0x1000);
                smooth_step_to_s(&mut self.actor.world_rot.y, self.action_var2, 1, 0x7D0, 0);
            }
            let this_yaw_to_wall = self.actor.wall_yaw.wrapping_sub(self.actor.world_rot.y);
            let move_yaw_to_wall = self.actor.wall_yaw.wrapping_sub(self.action_var2);
            if self.target_actor.is_none() && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && (over_quarter(this_yaw_to_wall) || over_quarter(move_yaw_to_wall)) {
                self.action_var2 = self.mirrored_yaw();
                smooth_step_to_s(&mut self.actor.world_rot.y, self.action_var2, 1, 0xBB8, 0);
            }
        }
        smooth_step_to_s(&mut self.actor.world_rot.y, self.action_var2, 1, 0x3E8, 0);
        let ac_hit = self.collider.base.ac_flags & AC_HIT != 0;
        if ac_hit || self.collider.base.at_flags & AT_HIT != 0 {
            self.action_var2 = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
            let after_hit_angle = if ac_hit {
                i16::MIN
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_BITE);
                if play.gameplay_frames & 1 != 0 { -0x4000 } else { 0x4000 }
            };
            self.actor.world_rot.y = self.actor.yaw_towards_player.wrapping_add(after_hit_angle);
            self.collider.base.ac_flags &= !AC_HIT;
            self.collider.base.at_flags &= !AT_HIT;
        }
        let frame = self.frame();
        if self.max_speed_xz >= 6.0 {
            if frame == 0 || frame == 5 {
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_MOUTH);
            } else if frame == 2 || frame == 7 {
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_WING);
            }
        } else if frame == 5 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_WING);
        }
        if frame == 0 && play.rand.zero_one() < 0.1 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_LAUGH);
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `EnBb_SetupDown`: its flame out, falling, 200 frames.
    fn setup_down(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.fly);
        self.timer = 200;
        self.actor.color_filter_timer = 0;
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.actor.speed_xz = 3.0;
        self.flame_scale_x = 0.0;
        self.flame_scale_y = 0.0;
        self.actor.gravity = -2.0;
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_DOWN);
        self.action = Action::Down;
    }

    /// Into the lava: hidden 10 frames, then home (`BBRED_HIDE` after `BBRED_ATTACK`).
    fn hide_in_lava(&mut self) {
        self.move_mode = MoveMode::Hidden;
        self.timer = 10;
        self.action_state = self.action_state.wrapping_add(1);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `EnBb_Down`: hopping on the floor, 10 up each time.
    fn down(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.bounce_off_wall();
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            if self.ty() == ENBB_RED && self.on_hiding_floor(play) {
                self.hide_in_lava();
                self.action = Action::Red;
                return;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            if self.actor.velocity.y < -14.0 {
                self.actor.velocity.y *= -0.7;
            } else {
                self.actor.velocity.y = 10.0;
            }
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, 7.0, 2, 2.0, 0, 0, false);
            smooth_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player.wrapping_neg(), 1, 0xBB8, 0);
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if self.frame() == 5 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_WING);
        }
        if self.timer == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_UP);
            match self.ty() {
                ENBB_BLUE => {
                    self.actor.velocity.y = 0.0;
                    self.actor.gravity = 0.0;
                    self.setup_blue(play);
                }
                ENBB_RED => {
                    if self.actor.velocity.y == 10.0 {
                        self.setup_red();
                        self.spawn_flame_trail(play, true);
                    }
                }
                ENBB_WHITE => {
                    self.actor.velocity.y = 0.0;
                    self.actor.gravity = 0.0;
                    self.setup_white(play);
                    self.actor.world_pos.y -= 60.0;
                }
                _ => {}
            }
        } else {
            self.timer -= 1;
        }
    }

    /// `EnBb_SetupRed`: from the floor, up and burning again; else hidden 80 under where it is,
    /// its home there.
    fn setup_red(&mut self) {
        self.play_loop(|a| &a.bite);
        self.timer = 0;
        if self.action == Action::Down {
            self.actor.speed_xz = 5.0;
            self.actor.gravity = -1.0;
            self.actor.velocity.y = 16.0;
            self.action_state = BBRED_ATTACK;
            self.move_mode = MoveMode::Normal;
        } else {
            self.actor.col_chk_info.health = 4;
            self.action_state = BBRED_WAIT;
            self.move_mode = MoveMode::Hidden;
            self.actor.world_pos.y -= 80.0;
            self.actor.home_pos = self.actor.world_pos;
            self.actor.speed_xz = 0.0;
            self.actor.gravity = 0.0;
            self.actor.velocity.y = 0.0;
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        }
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.action = Action::Red;
    }

    /// `EnBb_Red`: see the module's docs.
    fn red(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        match self.action_state {
            BBRED_WAIT => {
                let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
                let near = play.player.and_then(|h| play.actors.actor(h)).is_some_and(|p| self.actor.world_pos.distance(p.world_pos) <= 250.0);
                if near && !over_quarter(yaw_diff) && self.timer == 0 {
                    self.actor.speed_xz = 5.0;
                    self.actor.gravity = -1.0;
                    self.actor.velocity.y = 18.0;
                    self.move_mode = MoveMode::NoClip;
                    self.timer = 7;
                    self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
                    self.action_state += 1;
                    self.spawn_flame_trail(play, false);
                }
            }
            BBRED_ATTACK => {
                if self.timer == 0 {
                    self.move_mode = MoveMode::Normal;
                    self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                }
                self.bob_phase += play.rand.zero_one();
                self.step_flame(80.0, 100.0, 10.0);
                self.bounce_off_wall();
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    if self.on_hiding_floor(play) {
                        self.hide_in_lava();
                    } else {
                        self.actor.velocity.y *= -1.06;
                        if self.actor.velocity.y > 13.0 {
                            self.actor.velocity.y = 13.0;
                        }
                        self.actor.world_rot.y = f2s(math_sin_f(self.bob_phase) * 65535.0);
                    }
                    self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
                }
                self.actor.shape_rot.y = self.actor.world_rot.y;
                if actor_get_collided_explosive(play, &mut self.collider.base).is_some() {
                    self.setup_down(play);
                }
            }
            BBRED_HIDE if self.timer == 0 => {
                self.actor.speed_xz = 0.0;
                self.actor.gravity = 0.0;
                self.actor.velocity.y = 0.0;
                self.action_state = BBRED_WAIT;
                self.timer = 120;
                self.actor.world_pos = self.actor.home_pos;
                self.actor.world_rot = self.actor.home_rot;
                self.actor.shape_rot = self.actor.world_rot;
                // (The renderer: not blended back from where it sank.)
                self.actor.teleported = true;
                self.kill_flame_trail(play);
            }
            _ => {}
        }
        if self.action_state != BBRED_WAIT {
            if matches!(self.frame(), 0 | 5) {
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_MOUTH);
            }
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLEFALL_FIRE - SFX_FLAG);
        }
    }

    /// `EnBb_FaceWaypoint`.
    fn face_waypoint(&mut self) {
        self.actor.shape_rot.y = vec3f_yaw(self.actor.world_pos, self.waypoint_pos);
        self.actor.world_rot.y = self.actor.shape_rot.y;
    }

    /// `EnBb_SetWaypoint`: the path's next point, the first after the last.
    fn set_waypoint(&mut self, play: &PlayState) {
        let Some(path) = play.setup_path_list().get(self.path as usize) else {
            log::warn!("En_Bb: no path {}", self.path);
            return;
        };
        if self.waypoint as i16 == (path.count() as i32 - 1) as i16 {
            self.waypoint = 0;
        } else {
            self.waypoint = self.waypoint.wrapping_add(1);
        }
        if let Some(p) = path.points.get(self.waypoint as usize) {
            self.waypoint_pos = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        }
    }

    /// `EnBb_SetupWhite`.
    fn setup_white(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.fly);
        self.actor.speed_xz = 0.0;
        self.actor.world_pos.y += 60.0;
        self.flame_scale_x = 100.0;
        self.waypoint = 0;
        self.timer = (play.rand.zero_one() * 30.0 + 40.0) as i32;
        self.max_speed_xz = 7.0;
        self.action = Action::White;
    }

    /// `EnBb_White`: see the module's docs (knocked back it has a speed of its own).
    fn white(&mut self, play: &mut PlayState) {
        if self.actor.speed_xz == 0.0 {
            let pitch = vec3f_pitch(self.actor.world_pos, self.waypoint_pos);
            let vy = sin_s(pitch) * self.max_speed_xz;
            let vxz = cos_s(pitch) * self.max_speed_xz;
            let vx = sin_s(self.actor.shape_rot.y) * vxz;
            let vz = cos_s(self.actor.shape_rot.y) * vxz;
            let to = self.waypoint_pos;
            let mut dist_l1 = smooth_step_to_f(&mut self.actor.world_pos.x, to.x, 1.0, vx.abs(), 0.0);
            dist_l1 += smooth_step_to_f(&mut self.actor.world_pos.y, to.y, 1.0, vy.abs(), 0.0);
            dist_l1 += smooth_step_to_f(&mut self.actor.world_pos.z, to.z, 1.0, vz.abs(), 0.0);
            self.bob_phase += 0.05 + play.rand.zero_one() * 0.01;
            if dist_l1 == 0.0 {
                self.timer -= 1;
                if self.timer == 0 {
                    self.set_waypoint(play);
                    self.face_waypoint();
                    self.play_loop(|a| &a.bite);
                    self.timer = (play.rand.zero_one() * 30.0 + 40.0) as i32;
                } else {
                    if self.move_mode != MoveMode::Normal {
                        self.play_loop(|a| &a.fly);
                    }
                    self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(0x1F40);
                }
                self.move_mode = MoveMode::Normal;
                self.max_speed_xz = 0.0;
            } else {
                self.move_mode = MoveMode::NoClip;
                self.max_speed_xz = 10.0;
            }
            self.bite(play);
            self.actor.shape_rot.y = self.actor.world_rot.y;
        } else if smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0) == 0.0 {
            self.face_waypoint();
        }
        self.skel.update();
        let frame = self.frame();
        if frame == 0 && play.rand.zero_one() <= 0.1 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_LAUGH);
        }
        if self.max_speed_xz != 0.0 && (frame == 0 || frame == 5) {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_MOUTH);
        } else if frame == 2 || frame == 7 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_WING);
        }
    }

    /// `NA_SE_EN_BUBLE_BITE` as its attack hits.
    fn bite(&mut self, play: &mut PlayState) {
        if self.collider.base.at_flags & AT_HIT != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_BITE);
            self.collider.base.at_flags &= !AT_HIT;
        }
    }

    /// Its place on the circle round its home (`Matrix_Translate`, `_RotateZYX`, `_RotateZ`,
    /// `_MultVec3f`).
    fn circle_pos(&self) -> Vec3 {
        let h = self.actor.home_pos;
        let mut m = MtxF::set_translate(h.x, h.y, h.z);
        m.rotate_zyx(self.actor.world_rot.x, self.actor.world_rot.y, 0);
        m.rotate_z(self.bob_phase);
        m.mult_vec3f(Vec3::Y * self.bob_size)
    }

    /// `EnBb_InitGreen`.
    fn init_green(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.fly);
        self.move_mode = MoveMode::NoClip;
        self.action_state = BBGREEN_FLAME_ON;
        self.bob_phase = play.rand.zero_one();
        self.actor.shape_rot.x = 0;
        self.actor.shape_rot.z = 0;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        if self.ty() == ENBB_GREEN_BIG {
            self.set_waypoint(play);
            self.face_waypoint();
        }
        self.actor.world_pos = self.circle_pos();
        self.target_actor = None;
        self.actor.speed_xz = 0.0;
        self.set_flame_timer(play);
        self.action = Action::Green;
    }

    /// `vFlameTimer = (Rand_ZeroOne() * 30.0f) + 180.0f`.
    fn set_flame_timer(&mut self, play: &mut PlayState) {
        self.action_var2 = f2s(play.rand.zero_one() * 30.0 + 180.0);
    }

    /// `EnBb_SetupGreen`.
    fn setup_green(&mut self, play: &mut PlayState) {
        self.play_loop(|a| &a.fly);
        self.move_mode = MoveMode::NoClip;
        self.action_state = BBGREEN_FLAME_ON;
        self.target_actor = None;
        self.actor.speed_xz = 0.0;
        self.set_flame_timer(play);
        self.actor.shape_rot.z = 0;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        self.action = Action::Green;
    }

    /// `EnBb_Green`: see the module's docs.
    fn green(&mut self, play: &mut PlayState) {
        if self.ty() == ENBB_GREEN_BIG {
            if self.actor.speed_xz == 0.0 {
                let pitch = vec3f_pitch(self.actor.home_pos, self.waypoint_pos);
                let yaw = vec3f_yaw(self.actor.home_pos, self.waypoint_pos);
                let vy = sin_s(pitch) * self.max_speed_xz;
                let vxz = cos_s(pitch) * self.max_speed_xz;
                smooth_step_to_s(&mut self.actor.world_rot.y, yaw, 1, 0x3E8, 0);
                let vx = sin_s(self.actor.world_rot.y) * vxz;
                let vz = cos_s(self.actor.world_rot.y) * vxz;
                let to = self.waypoint_pos;
                let mut dist_l1 = smooth_step_to_f(&mut self.actor.home_pos.x, to.x, 1.0, vx.abs(), 0.0);
                dist_l1 += smooth_step_to_f(&mut self.actor.home_pos.y, to.y, 1.0, vy.abs(), 0.0);
                dist_l1 += smooth_step_to_f(&mut self.actor.home_pos.z, to.z, 1.0, vz.abs(), 0.0);
                self.bob_phase += 0.05 + play.rand.zero_one() * 0.01;
                if dist_l1 == 0.0 {
                    self.set_waypoint(play);
                }
                self.move_mode = MoveMode::NoClip;
                self.max_speed_xz = 10.0;
                self.bite(play);
                if math_cos_f(self.bob_phase) == 0.0 {
                    if self.charge {
                        self.bob_speed_mod = play.rand.zero_one();
                    } else {
                        self.bob_speed_mod = play.rand.zero_one() * 3.0;
                        audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_LAUGH);
                    }
                }
                self.actor.shape_rot.y = self.actor.world_rot.y;
            } else if smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0) == 0.0 {
                self.face_waypoint();
            }
        } else {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA0, 0);
            if let Some(p) = play.player.and_then(|h| play.actors.actor(h)) {
                let pitch = vec3f_pitch(self.actor.world_pos, p.world_pos + Vec3::Y * 30.0);
                smooth_step_to_s(&mut self.actor.shape_rot.x, pitch, 1, 0xFA0, 0);
            }
        }
        self.skel.update();
        if math_cos_f(self.bob_phase) <= 0.002 {
            self.bob_speed_mod = play.rand.zero_one() * 0.05;
        }
        let next = self.circle_pos();
        let step = self.bob_phase * 0.75;
        smooth_step_to_f(&mut self.actor.world_pos.x, next.x, 1.0, step, 0.0);
        smooth_step_to_f(&mut self.actor.world_pos.y, next.y, 1.0, step, 0.0);
        smooth_step_to_f(&mut self.actor.world_pos.z, next.z, 1.0, step, 0.0);
        self.bob_phase += 0.1 + self.bob_speed_mod;
        if actor_get_collided_explosive(play, &mut self.collider.base).is_some() || {
            self.action_var2 = self.action_var2.wrapping_sub(1);
            self.action_var2 == 0
        } {
            self.action_state = self.action_state.wrapping_add(1);
            self.timer = (play.rand.zero_one() * 30.0 + 60.0) as i32;
            if self.action_var2 != 0 {
                self.collider.base.ac_flags &= !AC_HIT;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_DOWN);
        }
        if self.action_state != BBGREEN_FLAME_ON {
            self.timer -= 1;
            if self.timer == 0 {
                self.action_state = BBGREEN_FLAME_ON;
                self.set_flame_timer(play);
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_UP);
            }
            self.step_flame(0.0, 0.0, 10.0);
        } else {
            self.step_flame(80.0, 100.0, 10.0);
        }
        let frame = self.frame();
        if frame == 5 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_WING);
        }
        if frame == 0 && play.rand.zero_one() < 0.1 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_LAUGH);
        }
    }

    /// `EnBb_SetupStunned`: 80 frames of its colour filter; its flame out and falling (the white
    /// stays up; the red loses its trail alone).
    fn setup_stunned(&mut self, play: &mut PlayState) {
        match self.ty() {
            ENBB_WHITE => {}
            ENBB_RED => self.kill_flame_trail(play),
            ty => {
                if ty > ENBB_GREEN {
                    self.actor.gravity = -2.0;
                    self.actor.shape_y_offset = 1500.0;
                }
                self.actor.speed_xz = 0.0;
                self.flame_scale_x = 0.0;
                self.flame_scale_y = 0.0;
            }
        }
        match self.dmg_effect {
            8 => self.actor.set_color_filter(COLORFILTER_COLORFLAG_GRAY, 200, COLORFILTER_BUFFLAG_OPA, 80),
            9 | 15 => {
                if self.dmg_effect == 9 {
                    self.fire_ice_timer = 0x30;
                }
                audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 180, COLORFILTER_BUFFLAG_OPA, 80);
            }
            _ => {}
        }
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.action = Action::Stunned;
    }

    /// `EnBb_Stunned`: until the colour's gone.
    fn stunned(&mut self, play: &mut PlayState) {
        self.bounce_off_wall();
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            if self.actor.velocity.y < -14.0 {
                self.actor.velocity.y *= -0.4;
            } else {
                self.actor.velocity.y = 0.0;
            }
            actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, 7.0, 2, 2.0, 0, 0, false);
        }
        if self.actor.color_filter_timer == 0 {
            self.actor.shape_y_offset = 200.0;
            if self.actor.col_chk_info.health != 0 {
                match self.ty() {
                    ENBB_GREEN | ENBB_GREEN_BIG => self.setup_green(play),
                    ENBB_WHITE => self.action = Action::White,
                    _ => self.setup_down(play),
                }
            } else {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.setup_death(play);
            }
        }
    }

    /// Open to a blow: down for over 10 frames, or (not the white) its flame out.
    fn exposed(&self) -> bool {
        (self.action == Action::Down && self.timer < 190) || (self.ty() != ENBB_WHITE && self.flame_scale_x < 20.0)
    }

    /// `EnBb_CollisionCheck`: the shield, then what hits it.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.collider.base.at_flags & AT_BOUNCED != 0 {
            self.collider.base.at_flags &= !AT_BOUNCED;
            if self.action != Action::Down {
                if self.ty() >= ENBB_RED {
                    self.actor.shape_rot.y = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
                    self.actor.world_rot.y = self.actor.shape_rot.y;
                    if self.ty() == ENBB_RED {
                        self.kill_flame_trail(play);
                    }
                    self.setup_down(play);
                    return;
                }
                self.action_var2 = 1;
            }
        }
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        self.dmg_effect = self.actor.col_chk_info.damage_reaction;
        let elem = self.collider.elements[0].info;
        self.actor.set_drop_flag(&elem, false);
        let at_damage = elem.ac_hit_elem.map(|h| h.at_dmg_info.damage as u16).unwrap_or(0);
        match self.dmg_effect {
            6 => self.actor.freeze_timer = at_damage,
            8 | 9 | 15 => {
                if self.action != Action::Stunned {
                    self.actor.apply_damage();
                    self.setup_stunned(play);
                }
            }
            13 => {}
            effect => {
                if effect == 7 {
                    self.actor.freeze_timer = at_damage;
                }
                if effect == 7 || effect == 5 {
                    // @bug (game): the timer with no colour filter: a white one Din's Fire kills at
                    // once crashes the N64 versions (EnBb_Draw holds a colorFilterTimer whose
                    // params were never set: a division by zero in func_80026400). The GameCube
                    // ones, ours, leave a duration of 0 out.
                    self.fire_ice_timer = 0x30;
                }
                if matches!(effect, 14 | 12 | 11 | 10 | 7 | 5) {
                    if self.action != Action::Down || self.timer < 190 {
                        self.actor.apply_damage();
                    }
                    if self.action != Action::Down && self.ty() != ENBB_WHITE {
                        self.setup_down(play);
                    }
                } else if self.exposed() {
                    self.actor.apply_damage();
                } else {
                    self.collider.base.ac_flags |= AC_HIT;
                }
                if self.actor.col_chk_info.health == 0 {
                    self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                    if self.ty() == ENBB_RED {
                        self.kill_flame_trail(play);
                    }
                    self.setup_death(play);
                } else if self.ty() == ENBB_WHITE && matches!(self.action, Action::White | Action::Stunned) {
                    self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 12);
                    self.actor.speed_xz = -8.0;
                    self.max_speed_xz = 0.0;
                    self.actor.world_rot.y = self.actor.yaw_towards_player;
                    audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_DAMAGE);
                } else if self.exposed() {
                    self.setup_damage(play);
                }
            }
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Damage => self.damage(play),
            Action::Kill => self.death(play),
            Action::FlameTrail => self.flame_trail(play),
            Action::Down => self.down(play),
            Action::Stunned => self.stunned(play),
            Action::Unused => {}
            Action::Blue => self.blue(play),
            Action::Red => self.red(play),
            Action::White => self.white(play),
            Action::Green => self.green(play),
        }
    }
}

impl ActorImpl for EnBb {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBb_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.is_bubble() {
            self.collision_check(play);
        }
        if self.actor.col_chk_info.damage_reaction == 0xD {
            return;
        }
        self.run_action(play);
        if self.is_bubble() && self.actor.speed_xz >= -6.0 && self.actor.flags & ACTOR_FLAG_ATTACHED_TO_ARROW == 0 {
            // Actor_MoveXZGravity.
            self.actor.move_forward();
        }
        if self.move_mode == MoveMode::Normal {
            let wall_check_height = if self.actor.world_pos.y - 20.0 <= self.actor.floor_height { 20.0 } else { -15.0 };
            self.actor.update_bg_check_info(&play.col, wall_check_height, 25.0, 20.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        }
        self.actor.focus_pos = self.actor.world_pos;
        let p = self.actor.world_pos;
        self.collider.elements[0].dim.world_sphere.center = [f2s(p.x), f2s(p.y + self.actor.shape_y_offset * self.actor.scale.y), f2s(p.z)];
        if self.action > Action::Kill && (self.actor.speed_xz != 0.0 || self.action == Action::Green) {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        if self.action > Action::FlameTrail && (self.actor.color_filter_timer == 0 || self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED == 0) && self.move_mode != MoveMode::Hidden {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }

    /// `EnBb_Draw`'s changes to the actor: `EnBb_PostLimbDraw` (the limbs its breaking takes), the
    /// ice's or the fire's effects, the colour held on, and the white one's streak.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.actor.killed || self.move_mode == MoveMode::Hidden || !self.is_bubble() {
            return;
        }
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        if self.body_break.val > 0
            && let Some(skeleton) = self.skeleton.clone()
        {
            let freeze = play.actors.freeze_flash_timer;
            let joints = self.skel.joint_table.clone();
            let mut posts = Vec::new();
            draw_opa_pose(&skeleton, &joints, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |limb, m| posts.push((limb, m)));
            for (limb, m) in posts {
                let dlist = LIMB_DLISTS.get(limb).copied().flatten().map(|s| (OBJECT, s));
                self.body_break.set_info(freeze, limb as i32, 4, 15, 15, dlist, BODYBREAK_OBJECT_SLOT_DEFAULT, model * m);
            }
        }
        if self.fire_ice_timer != 0 {
            // (Counteracting Actor_UpdateAll's count down: see EnBb_CollisionCheck's bug.)
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            self.fire_ice_timer -= 1;
            if self.fire_ice_timer % 4 == 0 {
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                let mut pos = self.actor.world_pos + FIRE_ICE_OFFSETS[(self.fire_ice_timer >> 2) as usize];
                if self.dmg_effect != 7 && self.dmg_effect != 5 {
                    play.effect_ss_en_ice_spawn_flying_vec3f(me, pos, [150, 150, 150, 250], [235, 245, 255], 0.8);
                } else {
                    pos.y -= 17.0;
                    play.effect_ss_en_fire_spawn_vec3f(me, pos, 0x28, 1, 0, -1);
                }
            }
        }
        if self.ty() == ENBB_WHITE
            && let Some(i) = self.blure_idx
        {
            let m = model * Mat4::from_translation(Vec3::Y * (self.flame_scale_x * -40.0));
            let z = self.max_speed_xz * 80.0;
            let (p1, p2) = (m.transform_point3(Vec3::new(0.0, 5000.0, z)), m.transform_point3(Vec3::new(0.0, 2000.0, z)));
            let streak = self.max_speed_xz != 0.0 && self.action == Action::White && play.gameplay_frames & 1 == 0 && self.actor.col_chk_info.health != 0;
            if let Some(b) = play.effect_blure_mut(i) {
                if streak {
                    b.add_vertex(p1, p2);
                } else if self.action != Action::White {
                    b.add_space();
                }
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if self.is_bubble() {
            rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        }
        rs.values = vec![self.flame_scale_x, self.flame_scale_y, self.flame_prim_alpha as f32];
        rs.switches = vec![(self.move_mode != MoveMode::Hidden) as u32];
        rs
    }

    /// `EnBb_Draw`: the skull, and (but the white one) the flame, turned to the camera.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let ([scale_x, scale_y, alpha], [visible]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        if *visible == 0 {
            return;
        }
        let model = actor_draw_matrix(rs);
        let drop = if self.is_bubble() {
            if let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) {
                out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: model, bones: skeleton.pose(joints), params: Default::default() });
            }
            scale_x * -40.0
        } else {
            -40.0
        };
        if self.ty() == ENBB_WHITE {
            return;
        }
        let yaw = play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_add(i16::MIN);
        let m = model * Mat4::from_translation(Vec3::Y * drop) * Mat4::from_rotation_y(binang_to_rad(yaw)) * Mat4::from_scale(Vec3::new(scale_x * 0.01, scale_y * 0.01, 1.0));
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &flame_scroll(play.gameplay_frames, self.flame_scroll_mod));
        sv.read(SEG_FLAME_COLORS, &flame_colors(self.flame_prim_blue, *alpha as u8, self.flame_env_color));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(FLAME_BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    /// `EnBb_Destroy`: its collider (nothing to free here).
    ///
    /// @bug (game): the white one's streak (`blureIdx`) isn't deleted: its slot stays taken until
    /// the scene ends.
    fn destroy(&mut self, _play: &mut PlayState) {}

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
