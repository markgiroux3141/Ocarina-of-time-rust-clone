//! `Boss_Ganondrof` (`ovl_Boss_Ganondrof/z_boss_ganondrof.c`): Phantom Ganon, the Forest Temple's
//! boss. He spawns his horse (`En_fHG`, his child), which drives the intro and the first half.
//!
//! - **The intro** (`BossGanondrof_Intro`): on the horse, Ganondorf's own face
//!   (`gPhantomGanonFaceDL` for the head) until the mask is on in a puff of blue flames.
//! - **In the paintings** (`BossGanondrof_Paintings`): carried by the horse at 1 / 1.15 of its
//!   scale, his animations by its signals; only his pass across the room can be hit
//!   (`bossGndInPainting` clear), and only by arrows, the hookshot or the slingshot
//!   (`DMG_RANGED`): 2 off his 30 health. A false one (params 10 and up) is the same actor on a
//!   horse that turns back, and dies with it. At 24 health the horse is gone and he floats out.
//! - **In the air** (`BossGanondrof_Neutral` and `flyMode`): floating before Link, spear light
//!   shedding; he throws an energy ball (`En_Fhg_Fire` 50; past ten throws, one in ten slow and
//!   late), or after five throws begins a volley from the south end, batting back what's sent to
//!   him (`BossGanondrof_Return`), or below 5 health charges. A swing near him he blocks
//!   (`player->unk_A73`).
//! - **Stunned** (`BossGanondrof_Stunned`) by a ball of his own (`returnCount`): down on the floor
//!   for 50 frames (120 after two returns or more), where a sword's damage
//!   (`CollisionCheck_GetSwordDamage`; 2 from anything else, never the last) comes off him.
//! - **The death** (`BossGanondrof_Death`): his sub camera, his body eaten away by three masks
//!   (`BossGanondrof_ClearPixels`, into his object's RAM: `ObjectContext::written`) as he hangs
//!   over the room's middle, the warp under him (`En_Fhg_Fire` 41) and Ganondorf's words (0x108E);
//!   then the boss-clear music, the blue warp (`Door_Warp1`, `WARP_DUNGEON_ADULT`) in the middle
//!   and the heart container (`Item_B_Heart`) 200 south.
//!
//! His draw is one skeleton bake: segment 8 empty, or (`GND_BODY_DECAY_FLAG`) his erased texels
//! cut out with both faces drawn; his env colour (the eyes in the intro) dynamic; his spear gone
//! once he's dying; his own fog (the horse's `warpColorFilter`), red while just hit. Its
//! post-limb points (`targetPos`, `spearTip`, `bodyPartsPos`) are read by the game: they're
//! `draw_update`'s.
//!
//! **@bug (game)**s, kept: `GND_BODY_DECAY_INDEX` reaches 0x100, past the masks' ends (what
//! follows is never 0, so pixel 0x100 of a 256-step texture, the next one's first, goes too); the
//! charge's `timers[0] == 218` never comes (the timer starts at 20), so its spear's sound isn't
//! heard; his heart container is 200 south after the fight, but 200 east when the room is
//! entered again. Not ported: the masks' writes over the face's own textures (`gPhantomGanonEyeTex`,
//! `MouthTex`, `SmileTex`, CI8 written as 16-bit past their ends), as the face is drawn in the
//! intro alone; the decayed skeleton header's word past the last texture (a root limb's unread
//! `jointPos`).
//!
//! His shape has no shadow (`ActorShape_Init`'s draw is NULL).
//!
//! Placed once: the Forest Temple's boss room (`SCENE_FOREST_TEMPLE_BOSS`), params 0xFFFF.
//!
//! Params: below 10 the real one (its params become 1); 10 to 15 a false one on the horse from
//! painting 0 to 5 (spawned by `En_fHG`).
//! Flags: reads the room's clear flag (set: beaten, the warp and the heart container at once)
//! and sets it at his death, with switch 0x22 (read by nothing ported).

use std::collections::HashMap;
use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues, SourceImage};
use eng_math::{approach_f, approach_s, approach_zero_f, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::collision_check::*;
use oot_game::effect::fhg_flash::{FHGFLASH_LIGHTBALL_GREEN, FHGFLASH_SHOCK_PG};
use oot_game::effect::hahen::HAHEN_OBJECT_DEFAULT;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use crate::bg_mori::actor_base;
use crate::boss_goma::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::door_warp1::WARP_DUNGEON_ADULT;
use crate::en_fhg::{ACTOR_EN_FHG, EnfHG, FHG_FINISH, FHG_LIGHTNING, FHG_NO_SIGNAL, FHG_RAISE_SPEAR, FHG_REAR, FHG_RESET, FHG_RIDE, FHG_SPUR, FHG_START_FIGHT, hit_fog, warp_fog};
use crate::en_fhg_fire::{ACTOR_EN_FHG_FIRE, FHGFIRE_ENERGY_BALL, FHGFIRE_LIGHT_BLUE, FHGFIRE_LIGHT_GREEN, FHGFIRE_SPEAR_LIGHT, FHGFIRE_WARP_DEATH, fatan2_binang};

/// `ACTOR_BOSS_GANONDROF` (`actor_table.h`).
pub const ACTOR_BOSS_GANONDROF: i16 = 0x0052;
pub const OBJECT: &str = "object_gnd";
const SKELETON: &str = "gPhantomGanonSkel";
/// His skeleton's limbs.
const LIMB_COUNT: usize = 25;

/// `GND_REAL_BOSS`, `GND_FAKE_BOSS`, `GND_BOSSROOM_CENTER_*` (`z_boss_ganondrof.h`).
pub const GND_REAL_BOSS: i16 = 1;
pub const GND_FAKE_BOSS: i16 = 10;
pub const GND_BOSSROOM_CENTER_X: f32 = 14.0;
pub const GND_BOSSROOM_CENTER_Y: f32 = -33.0;
pub const GND_BOSSROOM_CENTER_Z: f32 = -3315.0;
const ROOM_CENTER: Vec3 = Vec3::new(GND_BOSSROOM_CENTER_X, GND_BOSSROOM_CENTER_Y, GND_BOSSROOM_CENTER_Z);

/// `BossGanondrofFlyMode`.
pub const GND_FLY_PAINTING: u8 = 0;
pub const GND_FLY_NEUTRAL: u8 = 1;
pub const GND_FLY_VOLLEY: u8 = 2;
pub const GND_FLY_RETURN: u8 = 3;
pub const GND_FLY_CHARGE: u8 = 4;
/// `BossGanondrofEyeState`.
pub const GND_EYESTATE_NONE: i16 = 0;
pub const GND_EYESTATE_FADE: i16 = 1;
pub const GND_EYESTATE_BRIGHTEN: i16 = 2;
/// `BossGanondrofDeathState`.
pub const NOT_DEAD: i16 = 0;
pub const DEATH_START: i16 = 1;
pub const DEATH_THROES: i16 = 2;
pub const DEATH_WARP: i16 = 3;
pub const DEATH_SCREAM: i16 = 4;
pub const DEATH_DISINTEGRATE: i16 = 5;
pub const DEATH_FINISH: i16 = 6;
/// `BossGanondrofThrowAction`, `StunnedAction`, `ChargeAction`, `DeathAction` (`GND_ACTION_STATE`).
pub const THROW_NORMAL: i16 = 0;
pub const THROW_SLOW: i16 = 1;
pub const STUNNED_FALL: i16 = 0;
pub const STUNNED_GROUND: i16 = 1;
pub const CHARGE_WINDUP: i16 = 0;
pub const CHARGE_START: i16 = 1;
pub const CHARGE_ATTACK: i16 = 2;
pub const CHARGE_FINISH: i16 = 3;
pub const DEATH_SPASM: i16 = 0;
pub const DEATH_LIMP: i16 = 1;
pub const DEATH_HUNCHED: i16 = 2;

/// `NAVI_ENEMY_PHANTOM_GANON_PHASE_1`, `_2` (`actor.h`).
pub const NAVI_ENEMY_PHANTOM_GANON_PHASE_1: u8 = 0x2B;
pub const NAVI_ENEMY_PHANTOM_GANON_PHASE_2: u8 = 0x1A;
/// `SUB_CAM_ID_DONE` (`camera.h`).
pub const SUB_CAM_ID_DONE: i16 = 0;
/// `PLAYER_CSACTION_1`, `_7` (`player.h`): standing facing the actor, the end of a cutscene.
const PLAYER_CSACTION_1: u8 = 1;
const PLAYER_CSACTION_7: u8 = 7;
/// Ganondorf's words at the death.
const TEXT_DEATH: u16 = 0x108E;
/// The switch set at the death.
const SWITCH_BEATEN: i32 = 0x22;

/// `Boss_Ganondrof_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_GANONDROF,
    name: "Boss_Ganondrof",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `params`: below `GND_FAKE_BOSS` the real one.
pub const PARAMS: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-1, "Phantom Ganon (as placed; becomes 1)"),
        (1, "Phantom Ganon"),
        (10, "a false one, from painting 0 (north)"),
        (11, "a false one, from painting 1 (north-west)"),
        (12, "a false one, from painting 2 (south-west)"),
        (13, "a false one, from painting 3 (south)"),
        (14, "a false one, from painting 4 (south-east)"),
        (15, "a false one, from painting 5 (north-east)"),
    ]),
    "below 10: the real one; 10 and up: a false one on the horse, 10 more than its painting (spawned in the fight)",
);

/// Boss_Ganondrof's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(Flag::Clear).reads().sets().note("beaten: the warp and the heart container at once; set at his death"),
        FlagUse::new(Flag::Switch("0x22")).sets().note("beaten (read by nothing ported)"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(TEXT_DEATH).cond("at his death, as the warp opens under him").note("Ganondorf: you beat only my phantom"),
        TextLine::new(0x061A).cond("C-Up while it's targeted").note("Navi: Phantom Ganon: answer his magic"),
        TextLine::new(0x062B).cond("C-Up while it's targeted").note("Navi: Phantom Ganon: as he comes out of a picture"),
    ],
};

const COLLIDER_INIT: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_HIT3,
    at_flags: AT_ON | AT_TYPE_ENEMY,
    ac_flags: AC_ON | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_ALL,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_CYLINDER,
};
/// `sCylinderInitBody`: hit by all but Deku Nuts, the hookshot's to catch; 0x10 in his charge.
pub const CYLINDER_INIT_BODY: ColliderCylinderInit = ColliderCylinderInit {
    base: COLLIDER_INIT,
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 90, y_shift: -50, pos: [0, 0, 0] },
};
/// `sCylinderInitSpear`: 0x30, in his charge.
pub const CYLINDER_INIT_SPEAR: ColliderCylinderInit = ColliderCylinderInit {
    base: COLLIDER_INIT,
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x30 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 30, y_shift: -20, pos: [0, 0, 0] },
};
/// The colliders' ids (`collider_mut`).
const COL_BODY: u8 = 0;
const COL_SPEAR: u8 = 1;

/// `sDecayMaskHigh`.
#[rustfmt::skip]
pub const S_DECAY_MASK_HIGH: [u8; 256] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1,
    1, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1,
    1, 0, 0, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 1,
    1, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 0, 0, 1,
    1, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 1,
    1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 0, 1,
    1, 0, 0, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 1,
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 1,
    1, 0, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 0, 1,
    1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 0, 0, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
/// `sDecayMaskLow`.
#[rustfmt::skip]
pub const S_DECAY_MASK_LOW: [u8; 256] = [
    1, 1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0,
    1, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0,
    1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0,
    0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1,
    0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1,
    1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1,
    1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0,
    1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0,
    0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
    1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1,
    1, 0, 0, 1, 1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 1,
];

/// `BossGanondrof_ClearPixels`' `mask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecayMask {
    Low,
    High,
    /// `sDecayMaskTotal`: all of it.
    Total,
}

impl DecayMask {
    /// `mask[index]`, `index` up to 0x100 (@bug (game)): past a mask's end is the next one's first
    /// byte (1), past the last one's `sLimbTex_rgba16_8x8`'s (0x06): none is 0.
    pub fn get(self, index: usize) -> bool {
        match self {
            DecayMask::Low => S_DECAY_MASK_LOW.get(index).is_none_or(|&m| m != 0),
            DecayMask::High => S_DECAY_MASK_HIGH.get(index).is_none_or(|&m| m != 0),
            DecayMask::Total => true,
        }
    }
}

/// How `BossGanondrof_ClearPixels*` maps a step to a texture's texels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clear {
    /// `ClearPixels8x8`: texel `index / 4`.
    P8x8,
    /// `ClearPixels16x8`: texel `index / 2`.
    P16x8,
    /// `ClearPixels16x16`: texel `index`.
    P16x16,
    /// `ClearPixels32x16`: a row of 16 twice.
    P32x16,
    /// `ClearPixels16x32`: two texels side by side.
    P16x32,
}

/// His body's textures (RGBA16, one after another in the file from `DECAY_REGION`): the offset,
/// the size, and how they're erased (`sLimbTex_rgba16_*`, and `gPhantomGanonLimbTex_00B380`).
pub const DECAY_TEXTURES: [(u32, u32, u32, Clear); 22] = [
    (0xA000, 16, 16, Clear::P16x16),
    (0xA200, 16, 16, Clear::P16x16),
    (0xA400, 16, 16, Clear::P16x16),
    (0xA600, 16, 16, Clear::P16x16),
    (0xA800, 8, 8, Clear::P8x8),
    (0xA880, 16, 16, Clear::P16x16),
    (0xAA80, 32, 16, Clear::P16x32),
    (0xAE80, 8, 8, Clear::P8x8),
    (0xAF00, 8, 8, Clear::P8x8),
    (0xAF80, 32, 16, Clear::P16x32),
    (0xB380, 16, 32, Clear::P32x16),
    (0xB780, 16, 16, Clear::P16x16),
    (0xB980, 8, 16, Clear::P16x8),
    (0xBA80, 16, 16, Clear::P16x16),
    (0xBC80, 8, 16, Clear::P16x8),
    (0xBD80, 8, 16, Clear::P16x8),
    (0xBE80, 16, 16, Clear::P16x16),
    (0xC080, 16, 8, Clear::P16x8),
    (0xC180, 8, 8, Clear::P8x8),
    (0xC200, 16, 16, Clear::P16x16),
    (0xC400, 4, 16, Clear::P8x8),
    (0xC480, 8, 16, Clear::P16x8),
];
/// The decaying textures' region in `object_gnd`'s RAM (`ObjectContext::written`).
pub const DECAY_REGION: u32 = 0xA000;
const DECAY_REGION_LEN: usize = 0xC580 - 0xA000;

/// The object's segment (0x06): where his lists load these textures from.
const SEGMENT_OBJECT: u32 = 0x0600_0000;

/// The images in place of his textures, once he decays (`DrawParams::texture_images`).
fn decay_images(play: &PlayState, bank: Option<usize>) -> Vec<SourceImage> {
    let Some(bytes) = bank.and_then(|b| play.object_ctx.written(b, DECAY_REGION)) else { return Vec::new() };
    DECAY_TEXTURES
        .iter()
        .map(|&(offset, w, h, _)| {
            let start = (offset - DECAY_REGION) as usize;
            let texels = bytes.get(start..start + (w * h * 2) as usize).unwrap_or(&[]);
            SourceImage { source: SEGMENT_OBJECT | offset, image: oot_game::object_ctx::rgba16_image(texels, w, h) }
        })
        .collect()
}

/// `BossGanondrof_ClearPixels`: step `index` of `mask` out of his body's textures, in his object's
/// RAM (the region copied from the pack the first time).
fn clear_pixels(play: &mut PlayState, bank: Option<usize>, mask: DecayMask, index: i16) {
    let Some(bank) = bank else { return };
    if !mask.get(index as usize) {
        return;
    }
    let assets = play.assets.clone();
    let region = play.object_ctx.written_mut(bank, DECAY_REGION, || {
        let mut v = vec![0; DECAY_REGION_LEN];
        for (offset, w, h, _) in DECAY_TEXTURES {
            let symbol = format!("gPhantomGanonLimbTex_{offset:06X}");
            let (start, len) = ((offset - DECAY_REGION) as usize, (w * h * 2) as usize);
            match assets.as_ref().map(|a| a.pack.texture(OBJECT, &symbol)) {
                Some(Ok(t)) if t.texels.len() >= len => v[start..start + len].copy_from_slice(&t.texels[..len]),
                _ => log::error!("Boss_Ganondrof: {symbol} not in the pack"),
            }
        }
        v
    });
    for (offset, _, _, clear) in DECAY_TEXTURES {
        let i = index as usize;
        let texels: [usize; 2] = match clear {
            Clear::P8x8 => [i / 4; 2],
            Clear::P16x8 => [i / 2; 2],
            Clear::P16x16 => [i; 2],
            Clear::P32x16 => {
                let t = (i & 0xF) + ((i & 0xF0) << 1);
                [t, t + 0x10]
            }
            Clear::P16x32 => {
                let t = ((i & 0xF) * 2) + ((i & 0xF0) * 2);
                [t, t + 1]
            }
        };
        for t in texels {
            let o = (offset - DECAY_REGION) as usize + t * 2;
            if let Some(px) = region.get_mut(o..o + 2) {
                px.fill(0);
            }
        }
    }
}

/// His animations (`object_gnd`).
const ANIMATIONS: [&str; 23] = [
    AIR_DAMAGE,
    BLOCK,
    CHARGE,
    CHARGE_START_ANIM,
    CHARGE_WINDUP_ANIM,
    DEATH_BLOW,
    GROUND_DAMAGE,
    HORSE_REARING,
    LAST_POSE,
    LIMP,
    MASK_ON,
    NEUTRAL,
    RETURN1,
    RETURN2,
    RIDE,
    RIDE_POSE,
    RIDE_SPEAR_RAISE,
    RIDE_SPEAR_RESET,
    RIDE_SPEAR_STRIKE,
    SCREAM,
    STUNNED,
    THROW,
    THROW_END,
];
const AIR_DAMAGE: &str = "gPhantomGanonAirDamageAnim";
const BLOCK: &str = "gPhantomGanonBlockAnim";
const CHARGE: &str = "gPhantomGanonChargeAnim";
const CHARGE_START_ANIM: &str = "gPhantomGanonChargeStartAnim";
const CHARGE_WINDUP_ANIM: &str = "gPhantomGanonChargeWindupAnim";
const DEATH_BLOW: &str = "gPhantomGanonDeathBlowAnim";
const GROUND_DAMAGE: &str = "gPhantomGanonGroundDamageAnim";
const HORSE_REARING: &str = "gPhantomGanonHorseRearingAnim";
const LAST_POSE: &str = "gPhantomGanonLastPoseAnim";
const LIMP: &str = "gPhantomGanonLimpAnim";
const MASK_ON: &str = "gPhantomGanonMaskOnAnim";
const NEUTRAL: &str = "gPhantomGanonNeutralAnim";
const RETURN1: &str = "gPhantomGanonReturn1Anim";
const RETURN2: &str = "gPhantomGanonReturn2Anim";
const RIDE: &str = "gPhantomGanonRideAnim";
const RIDE_POSE: &str = "gPhantomGanonRidePoseAnim";
const RIDE_SPEAR_RAISE: &str = "gPhantomGanonRideSpearRaiseAnim";
const RIDE_SPEAR_RESET: &str = "gPhantomGanonRideSpearResetAnim";
const RIDE_SPEAR_STRIKE: &str = "gPhantomGanonRideSpearStrikeAnim";
const SCREAM: &str = "gPhantomGanonScreamAnim";
const STUNNED: &str = "gPhantomGanonStunnedAnim";
const THROW: &str = "gPhantomGanonThrowAnim";
const THROW_END: &str = "gPhantomGanonThrowEndAnim";

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Intro,
    Paintings,
    Neutral,
    Throw,
    Return,
    Stunned,
    Block,
    Charge,
    Death,
}

/// What he reads of his horse (`(EnfHG*)this->actor.child`).
struct Horse {
    signal: u8,
    in_painting: bool,
    pos: Vec3,
    yaw: i16,
    scale: Vec3,
}

pub struct BossGanondrof {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: HashMap<&'static str, Anim>,
    pub action: Action,
    /// `work[]`: `GND_VARIANCE_TIMER`, `_INVINC_TIMER`, `_ACTION_STATE`, `_THROW_FRAME`,
    /// `_THROW_COUNT`, `_MASK_OFF`, `_EYE_STATE`, `_EFFECT_ANGLE`, `_BODY_DECAY_INDEX`,
    /// `_BODY_DECAY_FLAG`, `_LIMB_DECAY_INDEX`, `_DEATH_ENV_TIMER`, `_DEATH_SFX_TIMER` (his two
    /// `GND_UNKTIMER`s are never set).
    pub variance_timer: i16,
    pub invinc_timer: i16,
    pub action_state: i16,
    pub throw_frame: i16,
    pub throw_count: i16,
    pub mask_off: bool,
    pub eye_state: i16,
    pub effect_angle: i16,
    pub body_decay_index: i16,
    pub body_decay_flag: bool,
    pub limb_decay_index: i16,
    pub death_env_timer: i16,
    pub death_sfx_timer: i16,
    pub timers: [i16; 5],
    pub kill_actor: bool,
    pub return_count: u8,
    pub shock_timer: u8,
    pub fly_mode: u8,
    pub return_success: bool,
    /// `fwork[]`: `GND_FLOAT_SPEED`, `_END_FRAME`, `_EYE_BRIGHTNESS`, `_CAMERA_ZOOM`,
    /// `_CAMERA_ANGLE`, `_EYE_ALPHA`.
    pub float_speed: f32,
    pub end_frame: f32,
    pub eye_brightness: f32,
    pub camera_zoom: f32,
    pub camera_angle: f32,
    pub eye_alpha: f32,
    pub spear_tip: Vec3,
    pub target_pos: Vec3,
    pub body_parts_pos: [Vec3; 27],
    pub sub_cam_id: i16,
    pub death_state: i16,
    pub sub_cam_eye: Vec3,
    pub sub_cam_at: Vec3,
    pub sub_cam_eye_vel: Vec3,
    pub sub_cam_at_vel: Vec3,
    pub sub_cam_eye_next: Vec3,
    pub sub_cam_eye_max_vel_frac: Vec3,
    pub sub_cam_at_next: Vec3,
    pub sub_cam_at_max_vel_frac: Vec3,
    pub sub_cam_vel_factor: f32,
    pub sub_cam_accel: f32,
    pub leg_rot_y: f32,
    pub leg_rot_z: f32,
    pub leg_split_y: f32,
    pub arm_rot_y: f32,
    pub arm_rot_z: f32,
    pub ride_rot_z: [f32; 30],
    pub ride_rot_y: [f32; 30],
    pub light_node: Option<LightNode>,
    pub light_info: LightInfo,
    pub body_collider: ColliderCylinder,
    pub spear_collider: ColliderCylinder,
    /// His horse's `turnRot` (0 out of the paintings) and `warpColorFilter`, as his draw read them.
    drawn_turn_rot: i16,
    drawn_filter: [f32; 5],
}

/// `GET_PLAYER(play)->actor.world.pos`.
pub(crate) fn player_pos(play: &PlayState) -> Vec3 {
    play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos).unwrap_or_default()
}

/// `sqrtf(SQ(x) + SQ(z))`.
fn dist_xz(x: f32, z: f32) -> f32 {
    (x * x + z * z).sqrt()
}

impl BossGanondrof {
    /// `BossGanondrof_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let Some(assets) = play.assets.clone() else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let loaded = (|| -> anyhow::Result<_> {
            let anims = ANIMATIONS.iter().map(|&n| Ok((n, assets.animation(OBJECT, n)?))).collect::<anyhow::Result<HashMap<_, _>>>()?;
            Ok((assets.skeleton(OBJECT, SKELETON)?, anims))
        })();
        let (skeleton, anims) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("Boss_Ganondrof: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain: ATTENTION_RANGE_5, NAVI_ENEMY_PHANTOM_GANON_PHASE_1, gravity 0.
        actor.target_mode = 5;
        actor.navi_enemy_id = NAVI_ENEMY_PHANTOM_GANON_PHASE_1;
        actor.gravity = 0.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.scale = Vec3::splat(0.01);
        let skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anims[RIDE].clone()));
        let p = actor.world_pos;
        let mut this = BossGanondrof {
            actor,
            skel,
            skeleton,
            anims,
            action: Action::Intro,
            variance_timer: 0,
            invinc_timer: 0,
            action_state: 0,
            throw_frame: 0,
            throw_count: 0,
            mask_off: false,
            eye_state: GND_EYESTATE_NONE,
            effect_angle: 0,
            body_decay_index: 0,
            body_decay_flag: false,
            limb_decay_index: 0,
            death_env_timer: 0,
            death_sfx_timer: 0,
            timers: [0; 5],
            kill_actor: false,
            return_count: 0,
            shock_timer: 0,
            fly_mode: GND_FLY_PAINTING,
            return_success: false,
            float_speed: 0.0,
            end_frame: 0.0,
            eye_brightness: 0.0,
            camera_zoom: 0.0,
            camera_angle: 0.0,
            eye_alpha: 0.0,
            spear_tip: Vec3::ZERO,
            target_pos: Vec3::ZERO,
            body_parts_pos: [Vec3::ZERO; 27],
            sub_cam_id: SUB_CAM_ID_DONE,
            death_state: NOT_DEAD,
            sub_cam_eye: Vec3::ZERO,
            sub_cam_at: Vec3::ZERO,
            sub_cam_eye_vel: Vec3::ZERO,
            sub_cam_at_vel: Vec3::ZERO,
            sub_cam_eye_next: Vec3::ZERO,
            sub_cam_eye_max_vel_frac: Vec3::ZERO,
            sub_cam_at_next: Vec3::ZERO,
            sub_cam_at_max_vel_frac: Vec3::ZERO,
            sub_cam_vel_factor: 0.0,
            sub_cam_accel: 0.0,
            leg_rot_y: 0.0,
            leg_rot_z: 0.0,
            leg_split_y: 0.0,
            arm_rot_y: 0.0,
            arm_rot_z: 0.0,
            ride_rot_z: [0.0; 30],
            ride_rot_y: [0.0; 30],
            light_node: None,
            light_info: LightInfo::point_no_glow(p.x as i16, p.y as i16, p.z as i16, [255, 255, 255], 255),
            body_collider: ColliderCylinder::new(&CYLINDER_INIT_BODY),
            spear_collider: ColliderCylinder::new(&CYLINDER_INIT_SPEAR),
            drawn_turn_rot: 0,
            drawn_filter: [0.0; 5],
        };
        if PARAMS.get(this.actor.params) < GND_FAKE_BOSS {
            this.actor.params = GND_REAL_BOSS;
            this.actor.col_chk_info.health = 30;
            this.light_node = play.light_ctx.insert_light(this.light_info);
            // BossGanondrof_SetupIntro.
            this.change(RIDE_POSE, 1.0, ANIMMODE_LOOP, 0.0);
            this.action = Action::Intro;
            this.mask_off = true;
        } else {
            this.setup_paintings();
        }
        this.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        if play.flags.get_clear(play.room_ctx.cur.num) {
            this.actor.kill();
            Self::spawn(play, ACTOR_DOOR_WARP1, ROOM_CENTER, WARP_DUNGEON_ADULT);
            Self::spawn(play, ACTOR_ITEM_B_HEART, ROOM_CENTER + Vec3::X * 200.0, 0);
        } else {
            let params = PARAMS.get(this.actor.params);
            if let Err(e) = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_FHG, p, [0; 3], params) {
                log::warn!("Boss_Ganondrof: the horse not spawned: {e:?}");
            }
        }
        Box::new(this)
    }

    /// `Actor_Spawn` with no rotation.
    fn spawn(play: &mut PlayState, id: i16, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn(id, pos, [0; 3], params) {
            log::warn!("Boss_Ganondrof: actor {id:#x} not spawned: {e:?}");
        }
    }

    /// An `En_Fhg_Fire`, his child until the horse is put back as it (`horseTemp`).
    fn spawn_fire(&mut self, play: &mut PlayState, pos: Vec3, rot: [i16; 3], params: i16) {
        let horse_temp = self.actor.child;
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_FHG_FIRE, pos, rot, params) {
            log::warn!("Boss_Ganondrof: En_Fhg_Fire {params}: {e:?}");
        }
        self.actor.child = horse_temp;
    }

    /// `(EnfHG*)this->actor.child`.
    fn horse_mut<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnfHG> {
        self.actor.child.and_then(|h| play.actors.downcast_mut::<EnfHG>(h))
    }

    fn horse(&self, play: &PlayState) -> Option<Horse> {
        let h = self.actor.child.and_then(|h| play.actors.downcast::<EnfHG>(h))?;
        Some(Horse { signal: h.boss_gnd_signal, in_painting: h.boss_gnd_in_painting, pos: h.actor.world_pos, yaw: h.actor.world_rot.y, scale: h.actor.scale })
    }

    /// `Animation_GetLastFrame`.
    fn last_frame(&self, name: &str) -> f32 {
        self.anims[name].last_frame()
    }

    /// `Animation_Change(&skelAnime, anim, speed, 0, Animation_GetLastFrame(anim), mode, morph)`.
    fn change(&mut self, name: &str, speed: f32, mode: u8, morph: f32) {
        let a = self.anims[name].clone();
        let last = a.last_frame();
        self.skel.change(a, speed, 0.0, last, mode, morph);
    }

    /// `Animation_MorphToLoop`.
    fn morph_to_loop(&mut self, name: &str, morph: f32) {
        self.skel.change(self.anims[name].clone(), 1.0, 0.0, 0.0, ANIMMODE_LOOP, morph);
    }

    /// `Animation_MorphToPlayOnce`.
    fn morph_to_play_once(&mut self, name: &str, morph: f32) {
        self.change(name, 1.0, ANIMMODE_ONCE, morph);
    }

    /// `this->work[GND_VARIANCE_TIMER] * m`, an s16 angle.
    fn vt(&self, m: i32) -> i16 {
        (self.variance_timer as i32 * m) as i16
    }

    /// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
    fn player_cs(play: &mut PlayState, mode: u8) {
        let me = play.cur_actor;
        play.player_set_cs_action_with_halted_actors(me, mode);
    }

    /// His drift to a stop (`velocity.x`, `z` by 0.5 a frame) and his bobbing, in his poses.
    fn drift(&mut self) {
        self.actor.world_pos.x += self.actor.velocity.x;
        self.actor.world_pos.z += self.actor.velocity.z;
        approach_zero_f(&mut self.actor.velocity.x, 1.0, 0.5);
        approach_zero_f(&mut self.actor.velocity.z, 1.0, 0.5);
    }

    /// `world.pos.y += 2.0f * Math_SinS(work[GND_VARIANCE_TIMER] * 1500)`.
    fn bob(&mut self) {
        self.actor.world_pos.y += 2.0 * sin_s(self.vt(1500));
    }

    /// `BossGanondrof_Intro`.
    fn intro(&mut self, play: &mut PlayState) {
        let Some(horse) = self.horse(play) else { return };
        self.skel.update();
        self.actor.world_pos = horse.pos;
        self.actor.world_rot.y = horse.yaw;
        self.actor.shape_rot.y = horse.yaw;
        if self.timers[1] != 0 && self.timers[1] < 25 {
            // The mask's flames, at his head.
            let b = self.body_parts_pos[14];
            let x = b.x + play.rand.centered_float(10.0);
            let y = b.y + play.rand.zero_float(-5.0);
            let z = b.z + play.rand.centered_float(10.0) + 5.0;
            let scale = play.rand.zero_float(10.0) as i16 + 5;
            play.with_ss(|ss| ss.k_fire_spawn(Vec3::new(x, y, z), Vec3::ZERO, Vec3::new(0.0, 0.03, 0.0), scale, 0));
        }
        if self.timers[1] == 20 {
            self.mask_off = false;
        }
        if self.timers[1] == 30
            && let Some(h) = play.cur_actor
        {
            // Sfx_PlaySfxAtPos(&sAudioVec, ..).
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), NA_SE_EN_FANTOM_TRANSFORM);
        }
        match horse.signal {
            FHG_LIGHTNING => {
                self.change(MASK_ON, 0.5, ANIMMODE_ONCE_INTERP, 0.0);
                self.timers[1] = 40;
            }
            FHG_REAR => self.morph_to_play_once(HORSE_REARING, -3.0),
            FHG_RIDE => self.morph_to_loop(RIDE_POSE, -13.0),
            FHG_SPUR => {
                self.morph_to_play_once(RIDE_SPEAR_RAISE, -7.0);
                self.spawn_fire(play, self.spear_tip, [50, FHGFIRE_LIGHT_GREEN, 0], FHGFIRE_SPEAR_LIGHT);
            }
            FHG_FINISH => self.morph_to_play_once(RIDE_SPEAR_RESET, -5.0),
            _ => {}
        }
        match self.eye_state {
            GND_EYESTATE_FADE => self.eye_alpha = (self.eye_alpha + 40.0).min(255.0),
            GND_EYESTATE_BRIGHTEN => self.eye_brightness = (self.eye_brightness + 20.0).min(255.0),
            _ => {}
        }
        self.arm_rot_y = 0.0;
        self.arm_rot_z = cos_s(self.vt(0x8DC)) * 300.0;
        for i in 0..30 {
            self.ride_rot_y[i] = sin_s(self.vt(i as i32 * 50 + 0x7B0)) * 100.0;
            self.ride_rot_z[i] = cos_s(self.vt(i as i32 * 50 + 0x8DC)) * 100.0;
        }
        if horse.signal == FHG_START_FIGHT {
            self.setup_paintings();
            self.ride_rot_y = [0.0; 30];
            self.ride_rot_z = [0.0; 30];
        }
        if let Some(h) = self.horse_mut(play) {
            h.boss_gnd_signal = FHG_NO_SIGNAL;
        }
    }

    /// `BossGanondrof_SetupPaintings`.
    fn setup_paintings(&mut self) {
        self.morph_to_loop(RIDE, -5.0);
        self.action = Action::Paintings;
    }

    /// `BossGanondrof_Paintings`.
    fn paintings(&mut self, play: &mut PlayState) {
        let Some(horse) = self.horse(play) else { return };
        self.skel.update();
        match horse.signal {
            FHG_RAISE_SPEAR => {
                self.morph_to_play_once(RIDE_SPEAR_RAISE, -2.0);
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.spawn_fire(play, self.spear_tip, [30, FHGFIRE_LIGHT_GREEN, 0], FHGFIRE_SPEAR_LIGHT);
            }
            FHG_LIGHTNING => self.morph_to_play_once(RIDE_SPEAR_STRIKE, -2.0),
            FHG_RESET => self.morph_to_play_once(RIDE_SPEAR_RESET, -2.0),
            FHG_RIDE => {
                self.morph_to_loop(RIDE, -2.0);
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            }
            _ => {}
        }
        // The horse in another painting: not a move to blend.
        if (self.actor.world_pos - horse.pos).length_squared() > 100.0 * 100.0 {
            self.actor.teleported = true;
        }
        self.actor.world_pos = horse.pos;
        self.actor.world_rot.y = horse.yaw;
        self.actor.shape_rot.y = horse.yaw;
        if self.fly_mode != GND_FLY_PAINTING {
            self.setup_neutral(play, -20.0);
            self.timers[0] = 100;
            self.body_collider.dim.radius = 20;
            self.body_collider.dim.height = 60;
            self.body_collider.dim.y_shift = -33;
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_LAUGH);
            self.actor.navi_enemy_id = NAVI_ENEMY_PHANTOM_GANON_PHASE_2;
        } else {
            if let Some(h) = self.horse_mut(play) {
                h.boss_gnd_signal = FHG_NO_SIGNAL;
            }
            self.actor.scale = horse.scale / 1.15;
        }
    }

    /// `BossGanondrof_SetupNeutral`.
    fn setup_neutral(&mut self, play: &mut PlayState, morph: f32) {
        self.morph_to_loop(NEUTRAL, morph);
        self.action = Action::Neutral;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.float_speed = 0.0;
        self.timers[0] = (play.rand.zero_one() * 64.0) as i16 + 30;
    }

    /// The volley's or the charge's start: `flyMode` for 60 frames, with a laugh.
    fn start_fly_mode(&mut self, play: &mut PlayState, mode: u8) {
        self.fly_mode = mode;
        self.timers[0] = 60;
        self.float_speed = 0.0;
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_LAUGH);
    }

    /// `BossGanondrof_Neutral`.
    fn neutral(&mut self, play: &mut PlayState) {
        let Some((player, player_yaw, unk_a73)) = play.player.and_then(|h| play.actors.get(h)).map(|a| (a.base().world_pos, a.base().shape_rot.y, a.as_player().map_or(0, |p| p.unk_a73()))) else { return };
        self.skel.update();
        let sway = |this: &Self, d: f32| Vec3::new(sin_s(this.vt(0x500)) * d, 0.0, cos_s(this.vt(0x700)) * d);
        let target = match self.fly_mode {
            GND_FLY_VOLLEY => {
                let t = Vec3::new(GND_BOSSROOM_CENTER_X - 14.0, player.y + 100.0 + 100.0, GND_BOSSROOM_CENTER_Z + 265.0) + sway(self, 100.0);
                if self.timers[0] == 0 {
                    self.fly_mode = GND_FLY_RETURN;
                    self.return_success = false;
                    self.setup_throw(play);
                    self.timers[0] = 80;
                }
                t
            }
            GND_FLY_RETURN => {
                let t = Vec3::new(GND_BOSSROOM_CENTER_X - 14.0, player.y + 100.0 + 100.0, GND_BOSSROOM_CENTER_Z + 265.0) + sway(self, 50.0);
                if self.return_success {
                    self.return_success = false;
                    self.setup_return(play);
                    self.timers[0] = 80;
                }
                if self.timers[0] == 0 {
                    self.fly_mode = GND_FLY_NEUTRAL;
                }
                t
            }
            GND_FLY_CHARGE => {
                let t = Vec3::new(GND_BOSSROOM_CENTER_X - 14.0, player.y + 100.0 + 50.0, GND_BOSSROOM_CENTER_Z + 215.0) + sway(self, 100.0);
                if self.timers[0] == 0 {
                    self.setup_charge();
                }
                t
            }
            // GND_FLY_NEUTRAL.
            _ => {
                if self.timers[0] == 0 {
                    self.timers[0] = (play.rand.zero_one() * 64.0) as i16 + 30;
                    let rand01 = play.rand.zero_one();
                    if self.actor.col_chk_info.health < 5 {
                        if rand01 < 0.25 {
                            self.setup_throw(play);
                        } else if rand01 >= 0.8 {
                            self.start_fly_mode(play, GND_FLY_CHARGE);
                        } else {
                            self.start_fly_mode(play, GND_FLY_VOLLEY);
                        }
                    } else if rand01 < 0.5 || self.throw_count < 5 {
                        self.setup_throw(play);
                    } else {
                        self.start_fly_mode(play, GND_FLY_VOLLEY);
                    }
                }
                let (mut x, mut z) = (GND_BOSSROOM_CENTER_X, GND_BOSSROOM_CENTER_Z);
                if self.timers[1] == 0 {
                    // 180 in front of Link, unless that's too far out: the middle for 50 frames.
                    x = player.x + (180.0 * sin_s(player_yaw));
                    z = player.z + (180.0 * cos_s(player_yaw));
                    if dist_xz(x - GND_BOSSROOM_CENTER_X, z - GND_BOSSROOM_CENTER_Z) > 280.0 {
                        self.timers[1] = 50;
                        self.float_speed = 0.0;
                    }
                }
                Vec3::new(x, player.y + 100.0, z) + sway(self, 100.0)
            }
        };
        approach_f(&mut self.actor.world_pos.x, target.x, 0.05, self.float_speed);
        if self.timers[2] != 0 {
            approach_f(&mut self.actor.world_pos.y, target.y + 100.0, 0.1, 50.0);
        } else {
            approach_f(&mut self.actor.world_pos.y, target.y, 0.05, 10.0);
        }
        approach_f(&mut self.actor.world_pos.z, target.z, 0.05, self.float_speed);
        approach_f(&mut self.float_speed, 50.0, 1.0, 0.5);
        self.actor.velocity.x = self.actor.world_pos.x - self.actor.prev_pos.x;
        self.actor.velocity.z = self.actor.world_pos.z - self.actor.prev_pos.z;
        self.bob();
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0xBB8);
        if self.variance_timer & 1 == 0 {
            for _ in 0..3 {
                let x = play.rand.centered_float(20.0) + self.spear_tip.x;
                let y = play.rand.centered_float(20.0) + self.spear_tip.y;
                let z = play.rand.centered_float(20.0) + self.spear_tip.z;
                let scale = (play.rand.zero_one() * 80.0) as i16 + 150;
                play.with_ss(|ss| ss.fhg_flash_spawn_light_ball(Vec3::new(x, y, z), Vec3::ZERO, Vec3::new(0.0, -0.08, 0.0), scale, FHGFLASH_LIGHTBALL_GREEN));
            }
        }
        if unk_a73 != 0 {
            self.setup_block(play);
        }
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_FLOAT - SFX_FLAG);
    }

    /// `BossGanondrof_SetupThrow`.
    fn setup_throw(&mut self, play: &mut PlayState) {
        self.end_frame = self.last_frame(THROW);
        self.morph_to_play_once(THROW, -5.0);
        self.action = Action::Throw;
        let light_time;
        if play.rand.zero_one() <= 0.1 && self.throw_count >= 10 && self.fly_mode == GND_FLY_NEUTRAL {
            self.action_state = THROW_SLOW;
            self.throw_frame = 1000;
            light_time = 32;
        } else {
            self.action_state = THROW_NORMAL;
            self.throw_frame = 25;
            light_time = 25;
        }
        self.spawn_fire(play, self.spear_tip, [light_time, FHGFIRE_LIGHT_GREEN, 0], FHGFIRE_SPEAR_LIGHT);
        self.throw_count = self.throw_count.wrapping_add(1);
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_STICK);
    }

    /// `BossGanondrof_Throw`.
    fn throw(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(self.end_frame) {
            self.setup_neutral(play, -6.0);
        }
        if self.action_state != THROW_NORMAL && self.skel.on_frame(21.0) {
            self.end_frame = self.last_frame(THROW_END);
            self.morph_to_play_once(THROW_END, 0.0);
            self.throw_frame = 10;
        }
        if self.skel.on_frame(self.throw_frame as f32) {
            audio_play_actor_sfx2(play, if self.fly_mode <= GND_FLY_NEUTRAL { NA_SE_EN_FANTOM_MASIC2 } else { NA_SE_EN_FANTOM_MASIC1 });
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_VOICE);
            self.spawn_fire(play, self.spear_tip, [self.action_state, 0, 0], FHGFIRE_ENERGY_BALL);
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
        self.drift();
        self.bob();
    }

    /// `BossGanondrof_SetupReturn`: one of two swings.
    fn setup_return(&mut self, play: &mut PlayState) {
        let name = [RETURN1, RETURN2][(play.rand.zero_one() * 1.99) as usize];
        self.end_frame = self.last_frame(name);
        self.morph_to_play_once(name, 0.0);
        self.action = Action::Return;
    }

    /// `BossGanondrof_Return`.
    fn return_(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(5.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_VOICE);
        }
        if self.skel.on_frame(self.end_frame) {
            self.setup_neutral(play, 0.0);
        }
        self.drift();
        self.bob();
        if self.return_success {
            self.return_success = false;
            self.setup_return(play);
            self.timers[0] = 80;
        }
    }

    /// `BossGanondrof_SetupStunned`: out of the air, or hit again on the floor (his time there
    /// going on).
    fn setup_stunned(&mut self) {
        if self.action != Action::Stunned {
            self.end_frame = self.last_frame(AIR_DAMAGE);
            self.morph_to_loop(AIR_DAMAGE, 0.0);
            self.timers[0] = 50;
            self.shock_timer = 60;
        } else {
            self.end_frame = self.last_frame(GROUND_DAMAGE);
            self.morph_to_loop(GROUND_DAMAGE, 0.0);
        }
        self.action = Action::Stunned;
        self.action_state = STUNNED_FALL;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.z = 0.0;
    }

    /// `BossGanondrof_Stunned`.
    fn stunned(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.actor.gravity = -0.2;
        if self.actor.world_pos.y <= 5.0 {
            if self.action_state == STUNNED_FALL {
                self.end_frame = self.last_frame(STUNNED);
                self.morph_to_loop(STUNNED, -10.0);
                self.action_state = STUNNED_GROUND;
            }
            self.actor.velocity.y = 0.0;
            self.actor.gravity = 0.0;
            if self.skel.on_frame(self.end_frame) {
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_DAMAGE2);
            }
            self.actor.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        }
        if self.timers[0] == 0 {
            self.setup_neutral(play, -5.0);
            self.timers[0] = 30;
            self.timers[2] = 30;
            self.fly_mode = GND_FLY_NEUTRAL;
            self.actor.velocity.y = 0.0;
            self.actor.gravity = 0.0;
        }
        self.actor.move_forward();
    }

    /// `BossGanondrof_SetupBlock`.
    fn setup_block(&mut self, play: &mut PlayState) {
        self.end_frame = self.last_frame(BLOCK);
        self.morph_to_loop(BLOCK, -3.0);
        self.action = Action::Block;
        self.timers[0] = 10;
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_STICK);
    }

    /// `BossGanondrof_Block`: metal for 10 frames.
    fn block(&mut self, play: &mut PlayState) {
        self.body_collider.base.col_type = COL_MATERIAL_METAL;
        self.skel.update();
        self.drift();
        self.bob();
        if self.timers[0] == 0 {
            self.setup_neutral(play, -5.0);
            self.timers[0] = 10;
            self.fly_mode = GND_FLY_NEUTRAL;
        }
    }

    /// `BossGanondrof_SetupCharge`.
    fn setup_charge(&mut self) {
        self.end_frame = self.last_frame(CHARGE_WINDUP_ANIM);
        self.morph_to_loop(CHARGE_WINDUP_ANIM, -3.0);
        self.action = Action::Charge;
        self.timers[0] = 20;
        self.action_state = CHARGE_WINDUP;
    }

    /// `BossGanondrof_Charge`.
    fn charge(&mut self, play: &mut PlayState) {
        // From before this frame's move.
        let dist_center = dist_xz(self.actor.world_pos.x - GND_BOSSROOM_CENTER_X, self.actor.world_pos.z - GND_BOSSROOM_CENTER_Z);
        self.body_collider.base.col_type = COL_MATERIAL_METAL;
        self.skel.update();
        match self.action_state {
            CHARGE_WINDUP => {
                // @bug (game): the timer starts at 20.
                if self.timers[0] == 218 {
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_STICK);
                }
                if self.timers[0] == 19 {
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_ATTACK);
                }
                self.drift();
                if self.timers[0] == 0 {
                    self.action_state = CHARGE_START;
                    self.timers[0] = 10;
                    self.actor.speed_xz = 0.0;
                    self.end_frame = self.last_frame(CHARGE_START_ANIM);
                    self.morph_to_play_once(CHARGE_START_ANIM, 0.0);
                }
                approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
            }
            CHARGE_START | CHARGE_ATTACK => {
                if self.action_state == CHARGE_START && self.skel.on_frame(self.end_frame) {
                    self.end_frame = self.last_frame(CHARGE);
                    self.morph_to_loop(CHARGE, 0.0);
                    self.action_state = CHARGE_ATTACK;
                }
                if self.timers[0] != 0 {
                    approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
                    let v = player_pos(play) + Vec3::Y * 40.0 - self.actor.world_pos;
                    self.actor.world_rot.y = self.actor.shape_rot.y;
                    self.actor.world_rot.x = fatan2_binang(v.y, dist_xz(v.x, v.z));
                }
                self.actor.move_xyz();
                approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 0.5);
                if dist_center > 280.0 || self.actor.xyz_dist_to_player_sq < 100.0 * 100.0 {
                    self.action_state = CHARGE_FINISH;
                    self.timers[0] = 20;
                }
            }
            CHARGE_FINISH => {
                self.actor.gravity = 0.2;
                self.actor.move_forward();
                if self.actor.world_pos.y < 5.0 {
                    self.actor.world_pos.y = 5.0;
                    self.actor.velocity.y = 0.0;
                }
                if dist_center > 280.0 {
                    approach_zero_f(&mut self.actor.speed_xz, 1.0, 2.0);
                    self.timers[0] = 0;
                }
                if self.timers[0] == 0 {
                    approach_zero_f(&mut self.actor.speed_xz, 1.0, 2.0);
                    approach_zero_f(&mut self.actor.velocity.y, 1.0, 2.0);
                    approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
                    if self.actor.speed_xz <= 0.5 && self.actor.velocity.y.abs() <= 0.1 {
                        self.setup_neutral(play, -10.0);
                        self.timers[0] = 30;
                        self.fly_mode = GND_FLY_NEUTRAL;
                    }
                }
            }
            _ => {}
        }
        if self.actor.world_pos.y > GND_BOSSROOM_CENTER_Y + 83.0 {
            self.bob();
        }
        // Ten light balls of every colour, out from his spear's tip and back.
        let rad = |a: i16| a as f32 * (std::f32::consts::PI / 32768.0);
        for i in 0..10u8 {
            let mut m = MtxF::IDENTITY;
            m.rotate_y(rad(self.actor.shape_rot.y));
            m.rotate_x(rad(self.actor.shape_rot.x));
            m.rotate_z(rad(self.effect_angle));
            let offset = m.mult_vec3f(Vec3::new(0.0, 10.0, 0.0));
            let pos = self.spear_tip + offset;
            play.with_ss(|ss| ss.fhg_flash_spawn_light_ball(pos, (offset * 500.0) / 1000.0, (offset * -50.0) / 1000.0, 150, i % 7));
            self.effect_angle = self.effect_angle.wrapping_add(0x1A5C);
        }
        if self.variance_timer & 7 == 0 {
            self.spawn_fire(play, self.spear_tip, [8, FHGFIRE_LIGHT_BLUE, 0], FHGFIRE_SPEAR_LIGHT);
        }
    }

    /// `BossGanondrof_SetupDeath`.
    fn setup_death(&mut self, play: &mut PlayState) {
        self.morph_to_play_once(DEATH_BLOW, 0.0);
        self.end_frame = self.last_frame(DEATH_BLOW);
        self.action = Action::Death;
        play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_DEAD);
        self.death_state = DEATH_START;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.variance_timer = 0;
        self.shock_timer = 50;
    }

    /// `BossGanondrof_Death`.
    fn death(&mut self, play: &mut PlayState) {
        let mut hold_camera = false;
        let mut body_decay_level = 0u8;
        self.skel.update();
        self.death_sfx_timer = self.death_sfx_timer.wrapping_add(1);
        if (60 < self.death_sfx_timer && self.death_sfx_timer < 500) || (501 < self.death_sfx_timer && self.death_sfx_timer < 620) {
            audio_play_actor_sfx2(play, NA_SE_EN_GOMA_LAST - SFX_FLAG);
        }
        if self.death_state == DEATH_START {
            self.death_start(play);
            // FALLTHROUGH
        }
        match self.death_state {
            DEATH_THROES => {
                match self.action_state {
                    DEATH_SPASM => {
                        if self.skel.on_frame(self.end_frame) {
                            self.end_frame = self.last_frame(AIR_DAMAGE);
                            self.change(AIR_DAMAGE, 0.5, ANIMMODE_ONCE_INTERP, 0.0);
                            self.action_state = DEATH_LIMP;
                        }
                    }
                    DEATH_LIMP => {
                        if self.skel.on_frame(self.end_frame) {
                            self.end_frame = self.last_frame(LIMP);
                            self.morph_to_loop(LIMP, -20.0);
                            self.action_state = DEATH_HUNCHED;
                        }
                        body_decay_level = 1;
                    }
                    _ => body_decay_level = 1,
                }
                let yaw = self.vt(-100);
                approach_s(&mut self.actor.shape_rot.y, yaw, 5, 0xBB8);
                approach_f(&mut self.sub_cam_eye_next.z, self.target_pos.z + 60.0, 0.02, 0.5);
                approach_f(&mut self.actor.world_pos.y, GND_BOSSROOM_CENTER_Y + 133.0, 0.05, 100.0);
                self.actor.world_pos.y += sin_s(self.vt(1500));
                self.sub_cam_at_next = self.target_pos - Vec3::Y * 10.0;
                if self.timers[0] == 0 {
                    self.death_state = DEATH_WARP;
                    self.timers[0] = 350;
                    self.timers[1] = 50;
                    self.camera_zoom = 300.0;
                    self.sub_cam_eye_next.y = GND_BOSSROOM_CENTER_Y + 233.0;
                    if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                        p.world_pos.x = GND_BOSSROOM_CENTER_X - 200.0;
                        p.world_pos.z = GND_BOSSROOM_CENTER_Z;
                    }
                    hold_camera = true;
                    body_decay_level = 1;
                }
            }
            DEATH_WARP => {
                if self.timers[1] == 1 {
                    self.spawn_fire(play, ROOM_CENTER + Vec3::Y * 3.0, [0x4000, 0, 0], FHGFIRE_WARP_DEATH);
                    play.start_textbox(TEXT_DEATH, None);
                }
                self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_sub(0xC8);
                self.actor.world_pos.y += sin_s(self.vt(1500));
                self.camera_angle += 0x78 as f32;
                let angle = self.camera_angle as i32 as i16;
                let (cam_x, cam_z) = (sin_s(angle) * self.camera_zoom, cos_s(angle) * self.camera_zoom);
                self.sub_cam_eye = Vec3::new(GND_BOSSROOM_CENTER_X + cam_x, self.sub_cam_eye_next.y, GND_BOSSROOM_CENTER_Z + cam_z);
                self.sub_cam_at = ROOM_CENTER + Vec3::Y * 23.0;
                approach_f(&mut self.sub_cam_eye_next.y, GND_BOSSROOM_CENTER_Y + 33.0, 0.05, 0.5);
                approach_f(&mut self.camera_zoom, 170.0, 0.05, 1.0);
                approach_f(&mut self.actor.world_pos.x, GND_BOSSROOM_CENTER_X, 0.05, 1.5);
                approach_f(&mut self.actor.world_pos.y, GND_BOSSROOM_CENTER_Y + 83.0, 0.05, 1.0);
                approach_f(&mut self.actor.world_pos.z, GND_BOSSROOM_CENTER_Z, 0.05, 1.5);
                if self.timers[0] == 0 {
                    self.death_state = DEATH_SCREAM;
                    self.timers[0] = 50;
                    self.morph_to_loop(SCREAM, -10.0);
                    self.actor.world_pos = ROOM_CENTER + Vec3::Y * 83.0;
                    self.actor.shape_rot.y = 0;
                    self.body_decay_index = 0;
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_LAST);
                }
                hold_camera = true;
                body_decay_level = 1;
            }
            DEATH_SCREAM => {
                hold_camera = true;
                body_decay_level = 2;
                self.actor.world_pos.y = GND_BOSSROOM_CENTER_Y + 83.0;
                self.sub_cam_eye = ROOM_CENTER + Vec3::new(0.0, 83.0, 50.0);
                self.sub_cam_at = ROOM_CENTER + Vec3::Y * 103.0;
                if self.timers[0] == 0 {
                    self.death_state = DEATH_DISINTEGRATE;
                    self.morph_to_play_once(LAST_POSE, -10.0);
                    self.body_decay_index = 0;
                    self.timers[0] = 40;
                }
            }
            DEATH_DISINTEGRATE => {
                hold_camera = true;
                body_decay_level = 3;
                self.pull_back_camera();
                if self.timers[0] == 0 {
                    self.timers[0] = 250;
                    self.death_state = DEATH_FINISH;
                }
            }
            DEATH_FINISH => {
                hold_camera = true;
                body_decay_level = 10;
                if self.timers[0] == 150 {
                    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR));
                    Self::spawn(play, ACTOR_DOOR_WARP1, ROOM_CENTER, WARP_DUNGEON_ADULT);
                }
                self.pull_back_camera();
                if self.timers[0] == 0 {
                    play.game_camera.eye = self.sub_cam_eye;
                    play.game_camera.eye_next = self.sub_cam_eye;
                    play.game_camera.at = self.sub_cam_at;
                    play.play_return_to_main_cam(self.sub_cam_id, 0);
                    self.sub_cam_id = SUB_CAM_ID_DONE;
                    play.stop_manual();
                    Self::player_cs(play, PLAYER_CSACTION_7);
                    Self::spawn(play, ACTOR_ITEM_B_HEART, ROOM_CENTER + Vec3::Z * 200.0, 0);
                    self.kill_actor = true;
                    if let Some(h) = self.horse_mut(play) {
                        h.kill_actor = true;
                    }
                    play.flags.set_clear(play.room_ctx.cur.num);
                    play.flags.set_switch(SWITCH_BEATEN);
                }
            }
            _ => {}
        }
        if body_decay_level != 0 {
            self.decay(play, body_decay_level);
        }
        if self.sub_cam_id != SUB_CAM_ID_DONE {
            if !hold_camera {
                let f = self.sub_cam_vel_factor;
                for (v, next, frac, vel) in [
                    (&mut self.sub_cam_eye, self.sub_cam_eye_next, self.sub_cam_eye_max_vel_frac, self.sub_cam_eye_vel),
                    (&mut self.sub_cam_at, self.sub_cam_at_next, self.sub_cam_at_max_vel_frac, self.sub_cam_at_vel),
                ] {
                    approach_f(&mut v.x, next.x, frac.x, vel.x * f);
                    approach_f(&mut v.y, next.y, frac.y, vel.y * f);
                    approach_f(&mut v.z, next.z, frac.z, vel.z * f);
                }
                approach_f(&mut self.sub_cam_vel_factor, 1.0, 1.0, self.sub_cam_accel);
            }
            play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        }
    }

    /// `DEATH_START`: his sub camera, from the main one's view towards one before him.
    fn death_start(&mut self, play: &mut PlayState) {
        play.start_manual();
        Self::player_cs(play, PLAYER_CSACTION_1);
        self.sub_cam_id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
        self.death_state = DEATH_THROES;
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.speed_xz = 0.0;
        }
        let (eye, at) = (play.game_camera.eye, play.game_camera.at);
        self.sub_cam_eye = eye;
        self.sub_cam_at = at;
        self.sub_cam_eye_next = Vec3::new(self.target_pos.x, GND_BOSSROOM_CENTER_Y + 83.0, (self.target_pos.z + 100.0) + 50.0);
        self.sub_cam_at_next = self.target_pos - Vec3::Y * 10.0;
        self.sub_cam_eye_vel = (eye - self.sub_cam_eye_next).abs();
        self.sub_cam_at_vel = (at - self.sub_cam_at_next).abs();
        self.sub_cam_accel = 0.02;
        self.sub_cam_eye_max_vel_frac = Vec3::splat(0.05);
        self.action_state = DEATH_SPASM;
        self.timers[0] = 150;
        self.sub_cam_at_max_vel_frac = Vec3::splat(0.2);
    }

    /// His last pose's camera: down and back.
    fn pull_back_camera(&mut self) {
        // Towards y 0: GND_BOSSROOM_CENTER_Y + 33.
        approach_zero_f(&mut self.sub_cam_eye.y, 0.05, 1.0);
        approach_f(&mut self.sub_cam_eye.z, GND_BOSSROOM_CENTER_Z + 170.0, 0.05, 2.0);
        approach_f(&mut self.sub_cam_at.y, GND_BOSSROOM_CENTER_Y + 53.0, 0.05, 1.0);
    }

    /// `BossGanondrof_Death`'s `bodyDecayLevel`: the room's lights flickering, a flame and a
    /// fragment at one limb after another, five steps of his textures erased.
    fn decay(&mut self, play: &mut PlayState, level: u8) {
        let vel = Vec3::new(self.actor.world_pos.x - self.actor.prev_pos.x, 0.0, self.actor.world_pos.z - self.actor.prev_pos.z);
        if level < 10 {
            if self.death_env_timer == 0 {
                if play.env_ctx.light_setting_override == 0 {
                    play.env_ctx.light_setting_override = 3;
                    self.death_env_timer = play.rand.zero_float(5.0) as i16 + 4;
                    play.env_ctx.light_blend_rate_override = 40;
                } else {
                    play.env_ctx.light_setting_override = 0;
                    self.death_env_timer = play.rand.zero_float(2.0) as i16 + 2;
                    play.env_ctx.light_blend_rate_override = 20;
                }
            } else {
                self.death_env_timer -= 1;
            }
            let b = self.body_parts_pos[self.limb_decay_index as usize];
            self.limb_decay_index = (self.limb_decay_index + 1) % 25;
            let x = b.x + play.rand.centered_float(5.0);
            let y = b.y + play.rand.centered_float(5.0);
            let z = b.z + play.rand.centered_float(5.0);
            let pos = Vec3::new(x, y, z);
            let mut accel_k_fire = Vec3::ZERO;
            let mut accel_hahen = Vec3::new(0.0, -0.5, 0.0);
            if level == 3 {
                let d = ROOM_CENTER - pos;
                accel_k_fire = Vec3::new(d.x * 0.002, -0.2, d.z * 0.002);
                accel_hahen = Vec3::new(d.x * 0.001, -1.0, d.z * 0.001);
            }
            let scale = play.rand.zero_float(20.0) as i16 + 15;
            play.with_ss(|ss| ss.k_fire_spawn(pos, vel, accel_k_fire, scale, level));
            if play.rand.zero_one() < 0.5 || level == 3 {
                let scale = play.rand.zero_float(4.0) as i16 + 7;
                play.with_ss(|ss| ss.hahen_spawn(pos, vel, accel_hahen, 0, scale, HAHEN_OBJECT_DEFAULT, 10, None));
            }
        } else {
            play.env_ctx.light_setting_override = 0;
            play.env_ctx.light_blend_rate_override = 20;
        }
        self.body_decay_flag = true;
        let mask = match level {
            1 => DecayMask::Low,
            2 => DecayMask::High,
            _ => DecayMask::Total,
        };
        for _ in 0..5 {
            clear_pixels(play, self.actor.obj_bank_index, mask, self.body_decay_index);
            // @bug (game): up to 0x100, past the masks' ends (`DecayMask::get`).
            if self.body_decay_index < 0x100 {
                self.body_decay_index += 1;
            }
        }
    }

    /// `horse->hitTimer = 20`.
    fn hit_horse(&self, play: &mut PlayState) {
        if let Some(h) = self.horse_mut(play) {
            h.hit_timer = 20;
        }
    }

    /// `BossGanondrof_CollisionCheck`.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.invinc_timer != 0 {
            self.invinc_timer -= 1;
            self.return_count = 0;
            self.body_collider.base.ac_flags &= !AC_HIT;
            return;
        }
        let ac_hit = self.body_collider.base.ac_flags & AC_HIT != 0;
        if !((ac_hit && self.actor.col_chk_info.health as i8 > 0) || self.return_count != 0) {
            return;
        }
        let mut dmg_flags = 0;
        if ac_hit {
            self.body_collider.base.ac_flags &= !AC_HIT;
            dmg_flags = self.body_collider.info.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
        }
        if self.fly_mode != GND_FLY_PAINTING {
            if ac_hit && self.action != Action::Stunned && dmg_flags & DMG_RANGED != 0 {
                // Actor_PlaySfx(&this->actor, NA_SE_NONE): nothing.
            } else if self.action != Action::Charge {
                if self.return_count == 0 {
                    if dmg_flags & DMG_HOOKSHOT != 0 {
                        return;
                    }
                    let mut dmg = collision_check_get_sword_damage(dmg_flags);
                    let mut can_kill = false;
                    if dmg == 0 {
                        dmg = 2;
                    } else {
                        can_kill = true;
                    }
                    let health = &mut self.actor.col_chk_info.health;
                    if *health as i8 > 2 || can_kill {
                        *health = health.wrapping_sub(dmg);
                    }
                    if *health as i8 <= 0 {
                        self.setup_death(play);
                        enemy_start_finishing_blow(play, &self.actor);
                        return;
                    }
                }
                self.setup_stunned();
                if self.return_count >= 2 {
                    self.timers[0] = 120;
                }
                self.invinc_timer = 10;
                self.hit_horse(play);
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_DAMAGE);
            }
            // Else, in his charge: NA_SE_NONE, nothing.
        } else if ac_hit && dmg_flags & DMG_RANGED != 0 {
            self.invinc_timer = 10;
            self.actor.col_chk_info.health = self.actor.col_chk_info.health.wrapping_sub(2);
            self.hit_horse(play);
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_DAMAGE);
        }
        self.return_count = 0;
    }

    /// `BossGanondrof_OverrideLimbDraw`'s turns, on limb `limb` (1-based)'s rotation.
    fn limb_rot(&self, limb: usize, rot: &mut [i16; 3]) {
        let (y, z) = match limb {
            19..=21 => (self.leg_rot_y + self.leg_split_y, self.leg_rot_z),
            23..=25 => (self.leg_rot_y - self.leg_split_y, self.leg_rot_z),
            5..=10 => (self.arm_rot_y, self.arm_rot_z),
            _ => (self.ride_rot_y[limb], self.ride_rot_z[limb]),
        };
        // rot->y += f: the s16 of the float sum.
        rot[1] = (rot[1] as f32 + y) as i32 as i16;
        rot[2] = (rot[2] as f32 + z) as i32 as i16;
    }

    /// `jointTable` with `limb_rot`'s turns.
    fn turned_joints(&self) -> Vec<[i16; 3]> {
        let mut joints = self.skel.joint_table.clone();
        for (limb, rot) in joints.iter_mut().enumerate().skip(1) {
            self.limb_rot(limb, rot);
        }
        joints
    }

    /// Whether Ganondorf's face is drawn: `gPhantomGanonFaceDL` in place of the mask.
    fn face(&self) -> bool {
        self.action == Action::Intro && self.mask_off
    }
}

const BAKE: &str = "Boss_Ganondrof/body";
const BAKE_FACE: &str = "Boss_Ganondrof/body_face";
const BAKE_DECAY: &str = "Boss_Ganondrof/body_decay";
/// The env colour's segment, and the clear-pixel list's (`gSPSegment(0x08, ..)`).
const SEG_ENV: u8 = 0x0B;
const SEG_08: u8 = 0x08;
/// The limbs `OverrideLimbDraw` changes the list of (1-based): his spear and his head.
const LIMB_SPEAR: usize = 13;
const LIMB_HEAD: usize = 15;

/// `BossGanondrof_GetClearPixelDList`, or `BossGanondrof_EmptyDList`.
fn segment_08(decay: bool) -> BakeSegment {
    use oot_game::gbi::*;
    let mut d = Dl::default();
    if decay {
        /// `G_RM_AA_ZB_TEX_EDGE2` (`gbi.h`).
        const G_RM_AA_ZB_TEX_EDGE2: u32 = 0x0044_3078;
        d.pipe_sync();
        d.render_mode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_TEX_EDGE2);
        d.clear_geometry_mode(G_CULL_BACK);
    }
    d.end();
    BakeSegment::Commands(d.0)
}

/// `BossGanondrof_Draw`'s mesh (after `Gfx_SetupDL_25Opa`): as he is, with Ganondorf's face, and
/// decaying.
pub fn bakes() -> Vec<MeshBake> {
    [(BAKE, false, false), (BAKE_FACE, true, false), (BAKE_DECAY, false, true)]
        .into_iter()
        .map(|(name, face, decay)| MeshBake {
            name: name.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }), (SEG_08, segment_08(decay))],
            prelude: vec![SEG_ENV],
            body: BakeBody::Skeleton {
                file: OBJECT.into(),
                symbol: SKELETON.into(),
                limbs: if face { vec![LimbOverride { limb: (LIMB_HEAD - 1) as u8, file: OBJECT.into(), symbol: "gPhantomGanonFaceDL".into() }] } else { Vec::new() },
            },
        })
        .collect()
}

/// `render_state`'s switches: flags.
mod rs {
    pub const FACE: u32 = 1;
    pub const DECAY: u32 = 2;
    pub const SPEAR: u32 = 4;
    pub const HIT: u32 = 8;
}

impl ActorImpl for BossGanondrof {
    actor_base!();

    /// `BossGanondrof_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.flags &= !ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        self.body_collider.base.col_type = COL_MATERIAL_HIT3;
        if self.kill_actor {
            self.actor.kill();
            return;
        }
        self.variance_timer = self.variance_timer.wrapping_add(1);
        match self.action {
            Action::Intro => self.intro(play),
            Action::Paintings => self.paintings(play),
            Action::Neutral => self.neutral(play),
            Action::Throw => self.throw(play),
            Action::Return => self.return_(play),
            Action::Stunned => self.stunned(play),
            Action::Block => self.block(play),
            Action::Charge => self.charge(play),
            Action::Death => self.death(play),
        }
        for t in &mut self.timers {
            if *t != 0 {
                *t -= 1;
            }
        }
        if self.action != Action::Death {
            self.collision_check(play);
        }
        // BossGanondrof_SetColliderPos.
        let s16 = |p: Vec3| [p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16];
        self.body_collider.dim.pos = s16(self.target_pos);
        self.spear_collider.dim.pos = s16(self.spear_tip);
        if self.fly_mode == GND_FLY_PAINTING && self.horse(play).is_some_and(|h| !h.in_painting) {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
        }
        if self.action == Action::Stunned && self.timers[0] > 1 {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
            play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.body_collider);
        } else if self.action == Action::Block {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
        } else if self.action == Action::Charge {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.body_collider);
            play.collision_check_set_at(&self.actor, COL_BODY, &mut self.body_collider);
            play.collision_check_set_at(&self.actor, COL_SPEAR, &mut self.spear_collider);
        }
        self.actor.focus_pos = self.target_pos;

        // His legs trail behind his move, and swing apart in the air.
        let sn = sin_s(self.actor.shape_rot.y.wrapping_neg());
        let cs = cos_s(self.actor.shape_rot.y.wrapping_neg());
        let v = self.actor.velocity;
        approach_f(&mut self.leg_rot_y, ((sn * v.z) + (cs * v.x)) * 300.0, 1.0, 600.0);
        approach_f(&mut self.leg_rot_z, ((-sn * v.x) + (cs * v.z)) * 300.0, 1.0, 600.0);
        let leg_split_target =
            if self.fly_mode != GND_FLY_PAINTING && self.action != Action::Stunned && self.death_state == NOT_DEAD { (sin_s(self.vt(0x8DC)) * -500.0) - 500.0 } else { 0.0 };
        approach_f(&mut self.leg_split_y, leg_split_target, 1.0, 100.0);
        if self.shock_timer != 0 {
            self.shock_timer -= 1;
            let (me, pos) = (play.cur_actor, self.actor.world_pos);
            play.with_ss(|ss| {
                for _ in 0..7 {
                    ss.fhg_flash_spawn_shock(me, pos, 45, FHGFLASH_SHOCK_PG);
                }
            });
        }
        if PARAMS.get(self.actor.params) == GND_REAL_BOSS {
            let p = s16(self.spear_tip);
            self.light_info = LightInfo::point_no_glow(p[0], p[1], p[2], [255, 255, 255], 200);
            play.light_ctx.set_info(self.light_node, self.light_info);
        }
    }

    /// `BossGanondrof_Destroy`: the real one's light removed.
    fn destroy(&mut self, play: &mut PlayState) {
        if PARAMS.get(self.actor.params) == GND_REAL_BOSS {
            play.light_ctx.remove_light(self.light_node.take());
        }
    }

    /// `BossGanondrof_PostLimbDraw`, in `SkelAnime_DrawOpa`'s limb order: `targetPos` (limb 14's
    /// origin), `spearTip` (6000 along limb 13), and out of the paintings `bodyPartsPos`; with what
    /// his draw reads of his horse.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        self.drawn_turn_rot = 0;
        if let Some(h) = self.actor.child.and_then(|h| play.actors.downcast::<EnfHG>(h)) {
            self.drawn_filter = h.warp_color_filter;
            if self.fly_mode == GND_FLY_PAINTING {
                self.drawn_turn_rot = h.turn_rot;
            }
        }
        let a = &self.actor;
        let mut model = MtxF::set_translate_rotate_yxz(a.world_pos.x, a.world_pos.y + a.shape_y_offset * a.scale.y, a.world_pos.z, [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z]);
        model.scale(a.scale.x, a.scale.y, a.scale.z);
        model.rotate_y((self.drawn_turn_rot as f32 * 3.1416) / 0x8000 as f32);
        let joints = self.turned_joints();
        let joint = |i: usize| joints.get(i).copied().unwrap_or([0; 3]);
        let skeleton = self.skeleton.clone();
        let mut limb_mtx = vec![MtxF::IDENTITY; skeleton.limbs.len()];
        for &l in &skeleton.draw_order {
            let l = l as usize;
            let limb = l + 1;
            let mut m = skeleton.parents[l].map_or(model, |p| limb_mtx[p as usize]);
            let pos = if l == 0 { joint(0) } else { skeleton.limbs[l].joint_pos };
            m.translate_rotate_zyx(Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32), joint(limb));
            limb_mtx[l] = m;
            if limb == 14 {
                self.target_pos = m.mult_vec3f(Vec3::ZERO);
            } else if limb == LIMB_SPEAR {
                self.spear_tip = m.mult_vec3f(Vec3::new(0.0, 0.0, 6000.0));
            }
            if (self.fly_mode != GND_FLY_PAINTING || self.action == Action::Intro) && limb <= LIMB_COUNT {
                self.body_parts_pos[limb - 1] = m.mult_vec3f(Vec3::ZERO);
            }
        }
    }

    fn effect_shock_pos(&self, i: usize) -> Vec3 {
        self.body_parts_pos.get(i).copied().unwrap_or(Vec3::ZERO)
    }

    /// `sAudioVec`.
    fn sfx_pos(&self, _i: u8) -> Vec3 {
        Vec3::new(0.0, 0.0, 50.0)
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.joints = Some(JointTable { rot: self.turned_joints(), face: 0 });
        let mut flags = 0;
        for (on, bit) in [(self.face(), rs::FACE), (self.body_decay_flag, rs::DECAY), (self.death_state == NOT_DEAD, rs::SPEAR), (self.invinc_timer & 4 != 0, rs::HIT)] {
            if on {
                flags |= bit;
            }
        }
        r.switches = vec![flags];
        r.angles = vec![self.drawn_turn_rot];
        r.values = vec![self.eye_brightness, self.eye_alpha];
        r.values.extend(self.drawn_filter);
        r
    }

    /// `BossGanondrof_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[flags], &[turn_rot], &[brightness, alpha, ref filter @ ..]) = (&rs.joints, &rs.switches[..], &rs.angles[..], &rs.values[..]) else { return };
        let Ok(filter) = <&[f32; 5]>::try_from(filter) else { return };
        let mut bones = self.skeleton.pose(joints);
        if flags & rs::SPEAR == 0
            && let Some(b) = bones.get_mut(LIMB_SPEAR - 1)
        {
            *b = Mat4::ZERO;
        }
        let decay = flags & rs::DECAY != 0;
        let mut sv = SegmentValues::default();
        let c = brightness as i16 as u8;
        sv.env[SEG_ENV as usize] = Some([c, c, c, alpha as i16 as u8]);
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(if decay {
                BAKE_DECAY
            } else if flags & rs::FACE != 0 {
                BAKE_FACE
            } else {
                BAKE
            })),
            transform: actor_draw_matrix(rs) * Mat4::from_rotation_y((turn_rot as f32 * 3.1416) / 0x8000 as f32),
            bones,
            params: DrawParams {
                segments: Some(sv),
                texture_images: if decay { decay_images(play, self.actor.obj_bank_index) } else { Vec::new() },
                fog: Some(if flags & rs::HIT != 0 { hit_fog() } else { warp_fog(filter) }),
                ..Default::default()
            },
        });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            COL_SPEAR => Some(ColliderMut::Cylinder(&mut self.spear_collider)),
            _ => None,
        }
    }
}
