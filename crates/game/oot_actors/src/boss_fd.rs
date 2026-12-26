//! `Boss_Fd` (`ovl_Boss_Fd/z_boss_fd.c`): Volvagia in the air, the Fire Temple's boss. He spawns
//! the platform before the lava (`Bg_Vb_Sima`) and his other form, the one that comes out of a
//! hole (`Boss_Fd2`), his child for the fight. The two take turns, one waiting unseen
//! (`BossFd_Wait`, `BossFd2_Wait`) until the other's `handoffSignal`; his health, his broken face,
//! his lights and his particles are this one's throughout.
//!
//! - **The intro** (`introState`): Link on the platform's edge (80 of z 0, 60 of x 340) sets off
//!   the camera, the rumble, the platform's fall (`platformSignal`), then his flight out of the
//!   middle hole with his name, by the camera and into the hole at (243, 0). A second try
//!   (`EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE` set) goes straight to the flight.
//! - **In the air** (`BossFd_Fly`, a state in `BFD_ACTION_STATE`): out of a hole at random, 50
//!   frames up, then by turns a chase of Link breathing fire (300 frames, or until he's hit or
//!   Link's off the floor), or six turns of the ceiling, each knock on it dropping rocks
//!   (`En_Vb_Ball`) for 300 frames; then back down a hole, and `Boss_Fd2`'s turn. His head can be
//!   hit in the air (2, an ice arrow 4), never below 2 health.
//! - **The death**: round the room, his skin burning off segment by segment from the tail
//!   (`skinSegments`: ribs under it), the bones falling (`En_Vb_Ball` 200 and up, spawned by his
//!   draw), the skull down in the middle, burning up into the heart container (`Item_B_Heart`).
//!   `Boss_Fd2` has the camera, and opens the blue warp.
//!
//! His body is where he was: `bodySegsPos` and `bodySegsRot`, the last 100 frames' places, his
//! 18 segments 5 frames apart, the manes' `pos` 30 frames 2 apart. Its draw is a display list per
//! segment, each with vertices under the segment before it (segment 0x0D's matrices): baked
//! together as one mesh per number of segments still in their skin, under 18 bones. His arms (at
//! the second segment) and head are skeletons.
//!
//! What the draw does to the game (`draw_update`): the spheres on his segments, the manes' roots
//! under the head's matrix, `headPos` (where the fire leaves) and his focus, and the falling
//! bones' spawn. His particles are 180 slots of his own (`BossFdEffect`), which `Boss_Fd2`,
//! `En_Vb_Ball` and `Bg_Vb_Sima` fill too.
//!
//! **@bug (game)**s, kept: his own embers, debris and dust look for a slot in the first 150 only;
//! a debris', dust's or skull piece's slot keeps the last one's `timer1` (it paces the dust); the
//! sphere of his first body segment is never placed (radius 0 at the origin: `BossFd_DrawBody`
//! updates from the second on); `timers[3]`, the time between two burns of his fire, is the
//! intro's clock too.
//!
//! Placed once: the Fire Temple's boss room (`SCENE_FIRE_TEMPLE_BOSS`).
//!
//! **Params**: not read.
//! **Flags**: sets switch 0x14; reads the room's clear flag (set: beaten, the warp and the heart
//! container at once; `Boss_Fd2` sets it at the death); reads and sets
//! `EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE` (0x73: a second try).

use std::f32::consts::PI;
use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, approach_s, approach_zero_f, cos_s, f2s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, actor_set_player_knockback_large, cur_sfx_pos};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS_CLEAR, NA_BGM_FIRE_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::collision_check::*;
use oot_game::env::LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
use oot_game::event_chk_inf;
use oot_game::gbi::{self, Dl, setup_dl};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, Rand, RenderState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::actor_base;
use crate::bg_vb_sima::{ACTOR_BG_VB_SIMA, VBSIMA_COLLAPSE, VBSIMA_KILL, VBSIMA_STAND};
use crate::boss_fd2::{ACTOR_BOSS_FD2, FD2_SIGNAL_DEATH, FD2_SIGNAL_FLY, FD2_SIGNAL_GROUND, FD2_SIGNAL_NONE};
use crate::boss_ganondrof::{SUB_CAM_ID_DONE, player_pos};
use crate::boss_goma::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::door_warp1::WARP_DUNGEON_ADULT;
use crate::en_fhg_fire::fatan2_binang;
use crate::en_vb_ball::ACTOR_EN_VB_BALL;
use crate::player::Player;

/// `ACTOR_BOSS_FD` (`actor_table.h`).
pub const ACTOR_BOSS_FD: i16 = 0x0096;
pub const OBJECT: &str = "object_fd";

/// `NAVI_ENEMY_VOLVAGIA` (`actor.h`).
pub const NAVI_ENEMY_VOLVAGIA: u8 = 0x21;
/// `EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE: u16 = 0x73;
/// The switch set by his init.
const SWITCH_ENTERED: i32 = 0x14;

/// `PLAYER_CSACTION_*` (`player.h`): 1 standing, facing the actor; 5 surprised; 7 the end of a
/// cutscene; 8 standing; 19 looking down; 20 looking round.
pub const PLAYER_CSACTION_1: u8 = 1;
const PLAYER_CSACTION_5: u8 = 5;
pub const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;
const PLAYER_CSACTION_19: u8 = 19;
const PLAYER_CSACTION_20: u8 = 20;

/// `NA_SE_EN_VALVAISA_*` (`enemybank_table.h`).
pub const NA_SE_EN_VALVAISA_LAND2: u16 = 0x3889;
pub const NA_SE_EN_VALVAISA_APPEAR: u16 = 0x38D0;
pub const NA_SE_EN_VALVAISA_ROAR: u16 = 0x38D1;
pub const NA_SE_EN_VALVAISA_DAMAGE1: u16 = 0x38D5;
pub const NA_SE_EN_VALVAISA_BURN: u16 = 0x38DA;
pub const NA_SE_EN_VALVAISA_FIRE: u16 = 0x38DB;

/// `BossFdActionState`.
pub const BOSSFD_WAIT_INTRO: i16 = -1;
pub const BOSSFD_FLY_MAIN: i16 = 0;
pub const BOSSFD_FLY_HOLE: i16 = 1;
pub const BOSSFD_BURROW: i16 = 2;
pub const BOSSFD_EMERGE: i16 = 3;
pub const BOSSFD_FLY_CEILING: i16 = 50;
pub const BOSSFD_DROP_ROCKS: i16 = 51;
pub const BOSSFD_FLY_CHASE: i16 = 100;
pub const BOSSFD_FLY_UNUSED: i16 = 101;
pub const BOSSFD_DEATH_START: i16 = 200;
pub const BOSSFD_SKIN_BURN: i16 = 201;
pub const BOSSFD_BONES_FALL: i16 = 202;
pub const BOSSFD_SKULL_PAUSE: i16 = 203;
pub const BOSSFD_SKULL_FALL: i16 = 204;
pub const BOSSFD_SKULL_BURN: i16 = 205;

/// `BossFdCutsceneState`.
pub const BFD_CS_NONE: i16 = 0;
pub const BFD_CS_WAIT: i16 = 1;
pub const BFD_CS_START: i16 = 2;
pub const BFD_CS_LOOK_LINK: i16 = 3;
pub const BFD_CS_LOOK_GROUND: i16 = 4;
pub const BFD_CS_COLLAPSE: i16 = 5;
pub const BFD_CS_EMERGE: i16 = 6;

/// `BossFdIntroFlyState`.
pub const INTRO_FLY_EMERGE: i16 = 0;
pub const INTRO_FLY_HOLE: i16 = 1;
pub const INTRO_FLY_CAMERA: i16 = 2;
pub const INTRO_FLY_RETRAT: i16 = 3;

/// `BossFdEyeState`: `BossFd_Effects`' `eyeStates`, by the blink's timer.
pub const EYE_OPEN: u8 = 0;
pub const EYE_HALF: u8 = 1;
pub const EYE_CLOSED: u8 = 2;
pub const EYE_STATES: [u8; 5] = [EYE_OPEN, EYE_HALF, EYE_CLOSED, EYE_CLOSED, EYE_HALF];

/// `BossFdEffectType`.
pub const BFD_FX_NONE: u8 = 0;
pub const BFD_FX_EMBER: u8 = 1;
pub const BFD_FX_DEBRIS: u8 = 2;
pub const BFD_FX_DUST: u8 = 3;
pub const BFD_FX_FIRE_BREATH: u8 = 4;
pub const BFD_FX_SKULL_PIECE: u8 = 5;
/// `BOSSFD_EFFECT_COUNT`.
pub const BOSSFD_EFFECT_COUNT: usize = 180;
/// `BossFd_SpawnEmber`, `_SpawnDebris` and `_SpawnDust` try only this many (@bug (game)).
const OWN_EFFECT_COUNT: usize = 150;

/// His body's segments, and the places kept for them.
pub const BODY_SEGS: usize = 18;
const BODY_HISTORY: usize = 100;
const MANE_HISTORY: usize = 30;
/// `BossFd_DrawMane`'s pieces a strand.
const MANE_PIECES: usize = 10;

/// `Boss_Fd_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_FD,
    name: "Boss_Fd",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params: nothing reads them.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Boss_Fd's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[
        FlagUse::new(Flag::Clear).reads().note("beaten: the warp and the heart container at once"),
        FlagUse::new(Flag::Switch("0x14")).sets().note("the boss room entered (read by nothing ported)"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE)).reads().sets().note("the fight begun: a second try goes straight to his flight"),
    ],
    todo: false,
    objects: &[oot_game::actor_schema::ObjectNeed::new("object_fd2").note("his other form (Boss_Fd2)")],
    texts: &[
        TextLine::new(0x0621).cond("C-Up while it's targeted").note("Navi: Volvagia: no known weak point"),
    ],
};

/// `sHoleLocations`: the nine holes, three by three.
pub const HOLE_LOCATIONS: [Vec3; 9] = [
    Vec3::new(0.0, 90.0, -243.0),
    Vec3::new(0.0, 90.0, 0.0),
    Vec3::new(0.0, 90.0, 243.0),
    Vec3::new(-243.0, 90.0, -243.0),
    Vec3::new(-243.0, 90.0, 0.0),
    Vec3::new(-243.0, 90.0, 243.0),
    Vec3::new(243.0, 90.0, -243.0),
    Vec3::new(243.0, 90.0, 0.0),
    Vec3::new(243.0, 90.0, 243.0),
];

/// `sCeilingTargets`.
pub const CEILING_TARGETS: [Vec3; 6] = [
    Vec3::new(0.0, 900.0, -243.0),
    Vec3::new(243.0, 900.0, -100.0),
    Vec3::new(243.0, 900.0, 100.0),
    Vec3::new(0.0, 900.0, 243.0),
    Vec3::new(-243.0, 900.0, 100.0),
    Vec3::new(-243.0, 900.0, -100.0),
];

/// `colorYellow`, `colorRed`: the splashes of lava.
pub const COLOR_YELLOW: [u8; 4] = [255, 255, 0, 255];
pub const COLOR_RED: [u8; 4] = [255, 10, 0, 255];

/// A sphere of `sJntSphElementsInit` (both forms'): the head's (`AC`) or a body one, `damage`.
pub(crate) const fn sphere(head: bool, limb: u8, center: [i16; 3], radius: i16, damage: u8, at_elem_flags: u8, ac_elem_flags: u8) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: if head { ELEM_MATERIAL_UNK3 } else { ELEM_MATERIAL_UNK2 },
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCD_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags,
            ac_elem_flags,
            oc_elem_flags: OCELEM_ON,
        },
        limb,
        model_sphere: Sphere16 { center, radius },
        scale: 100,
    }
}

/// `sJntSphInit`'s base (both forms').
pub(crate) const JNT_SPH_BASE: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_METAL,
    at_flags: AT_ON | AT_TYPE_ENEMY,
    ac_flags: AC_ON | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_JNTSPH,
};

const fn body_sphere(limb: u8, radius: i16) -> ColliderJntSphElementInit {
    sphere(limb == 0, limb, [0; 3], radius, 0x10, ATELEM_ON | ATELEM_SFX_NORMAL, if limb == 0 { ACELEM_ON } else { ACELEM_NONE })
}

/// `sJntSphElementsInit`: his head (0), the only one that can be hit, and his 18 segments.
pub const JNT_SPH_ELEMENTS_INIT: [ColliderJntSphElementInit; 19] = [
    body_sphere(0, 20),
    body_sphere(1, 20),
    body_sphere(2, 20),
    body_sphere(3, 20),
    body_sphere(4, 20),
    body_sphere(5, 20),
    body_sphere(6, 20),
    body_sphere(7, 20),
    body_sphere(8, 20),
    body_sphere(9, 20),
    body_sphere(10, 20),
    body_sphere(11, 20),
    body_sphere(12, 20),
    body_sphere(13, 20),
    body_sphere(14, 18),
    body_sphere(15, 16),
    body_sphere(16, 14),
    body_sphere(17, 12),
    body_sphere(18, 10),
];

/// `BossFdEffect`: one of his particles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossFdEffect {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    pub ty: u8,
    pub timer1: u8,
    pub color: [u8; 3],
    pub alpha: i16,
    pub timer2: i16,
    pub kb_angle: i16,
    pub scale: f32,
    /// `bFdFxFloat1`: `vFdFxRotX`, or a flame's `vFdFxScaleMod`.
    pub float1: f32,
    /// `bFdFxFloat2`: `vFdFxRotY`, or a flame's `vFdFxYStop`.
    pub float2: f32,
}

impl BossFdEffect {
    pub const NONE: BossFdEffect = BossFdEffect {
        pos: Vec3::ZERO,
        velocity: Vec3::ZERO,
        accel: Vec3::ZERO,
        ty: BFD_FX_NONE,
        timer1: 0,
        color: [0; 3],
        alpha: 0,
        timer2: 0,
        kb_angle: 0,
        scale: 0.0,
        float1: 0.0,
        float2: 0.0,
    };
}

/// The spawners' search: the first free slot becomes a `ty` at `pos` (what they don't set stays
/// the last one's).
fn free_slot(effects: &mut [BossFdEffect], ty: u8, pos: Vec3, velocity: Vec3, accel: Vec3) -> Option<&mut BossFdEffect> {
    let e = effects.iter_mut().find(|e| e.ty == BFD_FX_NONE)?;
    e.ty = ty;
    e.pos = pos;
    e.velocity = velocity;
    e.accel = accel;
    Some(e)
}

/// `BossFd_SpawnEmber`, `BossFd2_SpawnEmber`, `BgVbSima_SpawnEmber`.
pub fn spawn_ember(effects: &mut [BossFdEffect], rand: &mut Rand, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32) {
    if let Some(e) = free_slot(effects, BFD_FX_EMBER, pos, velocity, accel) {
        e.scale = scale / 1000.0;
        e.alpha = 255;
        e.timer1 = rand.zero_float(10.0) as i16 as u8;
    }
}

fn spawn_turning(effects: &mut [BossFdEffect], rand: &mut Rand, ty: u8, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32) {
    if let Some(e) = free_slot(effects, ty, pos, velocity, accel) {
        e.scale = scale / 1000.0;
        e.float1 = rand.zero_float(100.0);
        e.float2 = rand.zero_float(100.0);
    }
}

/// `BossFd_SpawnDebris`, `BossFd2_SpawnDebris`, `EnVbBall_SpawnDebris`.
pub fn spawn_debris(effects: &mut [BossFdEffect], rand: &mut Rand, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32) {
    spawn_turning(effects, rand, BFD_FX_DEBRIS, pos, velocity, accel, scale);
}

/// `BossFd2_SpawnSkullPiece`.
pub fn spawn_skull_piece(effects: &mut [BossFdEffect], rand: &mut Rand, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32) {
    spawn_turning(effects, rand, BFD_FX_SKULL_PIECE, pos, velocity, accel, scale);
}

/// `BossFd_SpawnDust`, `BossFd2_SpawnDust`, `EnVbBall_SpawnDust`.
pub fn spawn_dust(effects: &mut [BossFdEffect], pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32) {
    if let Some(e) = free_slot(effects, BFD_FX_DUST, pos, velocity, accel) {
        e.timer2 = 0;
        e.scale = scale / 400.0;
    }
}

/// `BossFd_SpawnFireBreath`, `BossFd2_SpawnFireBreath`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_fire_breath(effects: &mut [BossFdEffect], rand: &mut Rand, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32, alpha: i16, kb_angle: i16) {
    if let Some(e) = free_slot(effects, BFD_FX_FIRE_BREATH, pos - velocity, velocity, accel) {
        e.timer1 = 0;
        e.float1 = 0.0;
        e.alpha = alpha;
        e.float2 = rand.zero_float(10.0);
        e.timer2 = 0;
        e.scale = scale / 400.0;
        e.kb_angle = kb_angle;
    }
}

/// `f` with his particles, for an actor of the fight (`((BossFd*)actor->parent)->effects`).
pub(crate) fn with_effects(play: &mut PlayState, boss: Option<ActorHandle>, f: impl FnOnce(&mut [BossFdEffect], &mut Rand)) {
    if let Some(b) = boss.and_then(|h| play.actors.downcast_mut::<BossFd>(h)) {
        f(&mut b.effects, &mut play.rand);
    }
}

/// The flame's breath both forms blow at `head`, along yaw `rot_y` and pitch `rot_x` (radians):
/// two clouds half a frame apart, and six embers every way.
#[allow(clippy::too_many_arguments)]
pub(crate) fn breathe(effects: &mut [BossFdEffect], own: usize, rand: &mut Rand, head: Vec3, rot_y: f32, rot_x: f32, var_timer: i16, opacity: i16, kb_angle: i16) {
    let turned = |y: f32, x: f32, v: Vec3| {
        let mut m = MtxF::IDENTITY;
        m.rotate_y(y);
        m.rotate_x(x);
        m.mult_vec3f(v)
    };
    let vel = turned(rot_y, rot_x, Vec3::new(0.0, 0.0, 30.0));
    let scale = 50.0 * sin_s((var_timer as i32 * 0x2000) as i16) + 300.0;
    spawn_fire_breath(effects, rand, head, vel, Vec3::ZERO, scale, opacity, kb_angle);
    spawn_fire_breath(effects, rand, head + vel * 0.5, vel, Vec3::ZERO, scale, opacity, kb_angle);
    for _ in 0..6 {
        let y = rand.zero_float(2.0 * PI);
        let x = rand.zero_float(2.0 * PI);
        let vel = turned(y, x, Vec3::new(0.0, 17.0, 0.0));
        let accel = (vel * -10.0) / 100.0;
        let scale = (rand.zero_float(2.0) as i16 + 8) as f32;
        spawn_ember(&mut effects[..own], rand, head, vel, accel, scale);
    }
}

/// `Rand_CenteredFloat` or `Rand_ZeroFloat` of each axis, x first.
pub(crate) fn centered(rand: &mut Rand, x: f32, y: f32, z: f32) -> Vec3 {
    let x = rand.centered_float(x);
    let y = rand.centered_float(y);
    Vec3::new(x, y, rand.centered_float(z))
}

/// A vector out sideways (`Rand_CenteredFloat(xz)`) and up (`Rand_ZeroFloat(y) + up`), x first.
pub(crate) fn upward(rand: &mut Rand, xz: f32, y: f32, up: f32) -> Vec3 {
    let x = rand.centered_float(xz);
    let y = rand.zero_float(y) + up;
    Vec3::new(x, y, rand.centered_float(xz))
}

/// An ember's drift: `y` 0.4, then x and z by half a unit.
pub(crate) fn ember_accel(rand: &mut Rand) -> Vec3 {
    let x = rand.centered_float(0.5);
    Vec3::new(x, 0.4, rand.centered_float(0.5))
}

/// `BINANG_TO_RAD_ALT` (`z_lib.h`).
pub(crate) fn binang_to_rad_alt(a: i16) -> f32 {
    (a as f32 / 0x8000 as f32) * PI
}

/// Back to a binary angle, to blend a frame's by the short way.
pub(crate) fn rad_to_angle(r: f32) -> i16 {
    (r * (32768.0 / PI)).round() as i32 as i16
}

/// The sub camera both forms have (`subCam*`): eye and at towards their next, by at most
/// `eyeVel`, `atVel` times `velFactor`, which `accel` brings up to 1.
#[derive(Debug, Clone, Default)]
pub struct SubCam {
    pub id: i16,
    pub eye: Vec3,
    pub at: Vec3,
    pub eye_vel: Vec3,
    pub at_vel: Vec3,
    pub eye_next: Vec3,
    pub eye_max_vel_frac: Vec3,
    pub at_next: Vec3,
    pub at_max_vel_frac: Vec3,
    pub vel_factor: f32,
    pub accel: f32,
    pub at_y_offset: f32,
    pub shake: f32,
}

impl SubCam {
    /// `BossFd_SetCameraSpeed`.
    pub fn set_speed(&mut self, vel_factor: f32) {
        self.eye_vel = (self.eye - self.eye_next).abs() * vel_factor;
        self.at_vel = (self.at - self.at_next).abs() * vel_factor;
    }

    /// `BossFd_UpdateCamera`, `BossFd2_UpdateCamera`.
    pub fn update(&mut self, play: &mut PlayState) {
        if self.id == SUB_CAM_ID_DONE {
            return;
        }
        let f = self.vel_factor;
        for (v, next, frac, vel) in [(&mut self.eye, self.eye_next, self.eye_max_vel_frac, self.eye_vel), (&mut self.at, self.at_next, self.at_max_vel_frac, self.at_vel)] {
            approach_f(&mut v.x, next.x, frac.x, vel.x * f);
            approach_f(&mut v.y, next.y, frac.y, vel.y * f);
            approach_f(&mut v.z, next.z, frac.z, vel.z * f);
        }
        approach_f(&mut self.vel_factor, 1.0, 1.0, self.accel);
        self.at.y += self.at_y_offset;
        play.camera_set_at_eye(self.id, self.at, self.eye);
        approach_zero_f(&mut self.at_y_offset, 1.0, 0.1);
    }

    /// `Play_CreateSubCamera`, the main camera waiting.
    pub fn start(&mut self, play: &mut PlayState) {
        self.id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(self.id, CAM_STAT_ACTIVE);
    }

    /// The main camera back, from where this one is.
    pub fn finish(&mut self, play: &mut PlayState) {
        play.game_camera.eye = self.eye;
        play.game_camera.eye_next = self.eye;
        play.game_camera.at = self.at;
        play.play_return_to_main_cam(self.id, 0);
        self.id = SUB_CAM_ID_DONE;
    }
}

/// `SkelAnime_DrawOpa`'s (or `DrawFlexOpa`'s) matrix of every limb under `model`, the joints as
/// the override left them.
pub(crate) fn limb_matrices(skeleton: &Skeleton, joints: &[[i16; 3]], model: MtxF) -> Vec<MtxF> {
    let joint = |i: usize| joints.get(i).copied().unwrap_or([0; 3]);
    let mut out = vec![MtxF::IDENTITY; skeleton.limbs.len()];
    for &l in &skeleton.draw_order {
        let l = l as usize;
        let mut m = skeleton.parents[l].map_or(model, |p| out[p as usize]);
        let pos = if l == 0 { joint(0) } else { skeleton.limbs[l].joint_pos };
        m.translate_rotate_zyx(Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32), joint(l + 1));
        out[l] = m;
    }
    out
}

/// `rot->axis += f`: the s16 of the float sum.
pub(crate) fn add_rot(rot: &mut i16, f: f32) {
    *rot = f2s(*rot as f32 + f);
}

/// `SFX_PLAY_AT_POS(&this->actor.projectedPos, ..)`.
fn sfx(play: &mut PlayState, id: u16) {
    let pos = cur_sfx_pos(play);
    play.audio.play_sfx_at_pos(pos, id);
}

/// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
fn player_cs(play: &mut PlayState, mode: u8) {
    let me = play.cur_actor;
    play.player_set_cs_action_with_halted_actors(me, mode);
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Fly,
    Wait,
}

/// `BossFdMane`: where the strand's root was for 30 frames, its thickness then, and its root.
#[derive(Debug, Clone)]
pub struct BossFdMane {
    pub pos: [Vec3; MANE_HISTORY],
    pub scale: [f32; MANE_HISTORY],
    pub head: Vec3,
}

impl Default for BossFdMane {
    fn default() -> Self {
        BossFdMane { pos: [Vec3::ZERO; MANE_HISTORY], scale: [0.0; MANE_HISTORY], head: Vec3::ZERO }
    }
}

/// `BossFdManeIndex`.
pub const MANE_CENTER: usize = 0;
pub const MANE_RIGHT: usize = 1;
pub const MANE_LEFT: usize = 2;

/// A part with a skeleton of its own: its head, its right arm, its left.
struct Part {
    skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    emerge: Anim,
}

const PARTS: [(&str, &str); 3] = [
    ("gVolvagiaHeadSkel", "gVolvagiaHeadEmergeAnim"),
    ("gVolvagiaRightArmSkel", "gVolvagiaRightArmEmergeAnim"),
    ("gVolvagiaLeftArmSkel", "gVolvagiaLeftArmEmergeAnim"),
];
const HEAD: usize = 0;
const RIGHT_ARM: usize = 1;
const LEFT_ARM: usize = 2;

pub struct BossFd {
    pub actor: Actor,
    /// `skelAnimeHead`, `skelAnimeRightArm`, `skelAnimeLeftArm`.
    parts: [Part; 3],
    pub action: Action,
    pub fire_breath_timer: i16,
    pub skin_segments: i16,
    pub fog_mode: u8,
    /// `work[]`, by their `BFD_*` names.
    pub action_state: i16,
    pub move_timer: i16,
    pub var_timer: i16,
    pub lead_body_seg: i16,
    pub lead_mane_seg: i16,
    pub blink_timer: i16,
    pub roar_timer: i16,
    pub damage_flash_timer: i16,
    pub start_attack: bool,
    pub mane_embers_timer: i16,
    pub rock_timer: i16,
    pub ceiling_target: i16,
    pub invinc_timer: i16,
    pub splash_timer: i16,
    pub cam_shake_timer: i16,
    pub stop_flag: bool,
    pub fly_count: i16,
    pub timers: [i16; 6],
    /// `fwork[]`, by their `BFD_*` names.
    pub tex1_scroll: [f32; 2],
    pub tex2_scroll: [f32; 2],
    pub body_tex2_alpha: f32,
    pub head_tex2_alpha: f32,
    pub target_y_offset: f32,
    pub ceiling_bounce: f32,
    pub body_pulse: f32,
    pub mane_color: [f32; 3],
    pub mane_ember_speed: f32,
    pub mane_ember_rate: f32,
    pub fly_speed: f32,
    pub turn_rate: f32,
    pub turn_rate_max: f32,
    pub fly_wobble_amp: f32,
    pub fly_wobble_rate: f32,
    pub target_position: Vec3,
    pub hole_position: Vec3,
    pub hole_index: u8,
    pub eye_state: u8,
    pub platform_signal: u8,
    pub face_exposed: bool,
    pub handoff_signal: u8,
    pub body_segs_rot: [Vec3; BODY_HISTORY],
    pub body_segs_pos: [Vec3; BODY_HISTORY],
    /// `rightArmRot`, `leftArmRot` (their fourth is never used).
    pub right_arm_rot: [Vec3; 3],
    pub left_arm_rot: [Vec3; 3],
    pub fire_mane_rot: [Vec3; MANE_HISTORY],
    /// `centerMane`, `rightMane`, `leftMane`.
    pub manes: [BossFdMane; 3],
    pub flatten_mane: f32,
    pub jaw_opening: f32,
    pub body_fall_apart: [i16; BODY_SEGS],
    pub head_pos: Vec3,
    pub intro_fly_state: i16,
    pub intro_state: i16,
    pub sub_cam: SubCam,
    pub collider: ColliderJntSph,
    pub effects: Vec<BossFdEffect>,
}

/// `sBodyIndex`: how many frames after the oldest each segment's place is (0: the head's, now).
const S_BODY_INDEX: [i16; 20] = [0, 95, 90, 85, 80, 75, 70, 65, 60, 55, 50, 45, 40, 35, 30, 25, 20, 15, 10, 5];

impl BossFd {
    /// `BossFd_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let Some(assets) = play.assets.clone() else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let part = |(skeleton, anim): (&str, &str)| -> anyhow::Result<Part> {
            let skeleton = assets.skeleton(OBJECT, skeleton)?;
            let emerge = assets.animation(OBJECT, anim)?;
            // SkelAnime_Init.
            Ok(Part { skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(emerge.clone())), skeleton, emerge })
        };
        let parts = match (|| Ok::<_, anyhow::Error>([part(PARTS[0])?, part(PARTS[1])?, part(PARTS[2])?]))() {
            Ok(x) => x,
            Err(e) => {
                log::error!("Boss_Fd: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        play.flags.set_switch(SWITCH_ENTERED);
        Self::spawn_child(&mut actor, play, ACTOR_BG_VB_SIMA, Vec3::new(680.0, -100.0, 0.0), 100);
        // sInitChain: ATTENTION_RANGE_5, NAVI_ENEMY_VOLVAGIA, gravity 0, lockOnArrowOffset 0.
        actor.target_mode = 5;
        actor.navi_enemy_id = NAVI_ENEMY_VOLVAGIA;
        actor.gravity = 0.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.scale = Vec3::splat(0.05);
        actor.world_pos = Vec3::new(0.0, -200.0, 0.0);
        actor.col_chk_info.health = 24;
        let pos = actor.world_pos;
        let mut manes: [BossFdMane; 3] = Default::default();
        manes[MANE_CENTER].pos = [pos; MANE_HISTORY];
        let mut this = BossFd {
            actor,
            parts,
            action: Action::Fly,
            fire_breath_timer: 0,
            skin_segments: BODY_SEGS as i16,
            fog_mode: 0,
            action_state: BOSSFD_FLY_MAIN,
            move_timer: 0,
            var_timer: 0,
            lead_body_seg: 0,
            lead_mane_seg: 0,
            blink_timer: 0,
            roar_timer: 0,
            damage_flash_timer: 0,
            start_attack: false,
            mane_embers_timer: 0,
            rock_timer: 0,
            ceiling_target: 0,
            invinc_timer: 0,
            splash_timer: 0,
            cam_shake_timer: 0,
            stop_flag: false,
            fly_count: 0,
            timers: [0; 6],
            tex1_scroll: [0.0; 2],
            tex2_scroll: [0.0; 2],
            body_tex2_alpha: 0.0,
            head_tex2_alpha: 0.0,
            target_y_offset: 0.0,
            ceiling_bounce: 0.0,
            body_pulse: 0.0,
            mane_color: [0.0; 3],
            mane_ember_speed: 0.0,
            mane_ember_rate: 0.0,
            fly_speed: 0.0,
            turn_rate: 0.0,
            turn_rate_max: 0.0,
            fly_wobble_amp: 0.0,
            fly_wobble_rate: 0.0,
            target_position: Vec3::ZERO,
            hole_position: Vec3::ZERO,
            hole_index: 0,
            eye_state: EYE_OPEN,
            platform_signal: VBSIMA_STAND,
            face_exposed: false,
            handoff_signal: FD2_SIGNAL_NONE,
            body_segs_rot: [Vec3::ZERO; BODY_HISTORY],
            body_segs_pos: [pos; BODY_HISTORY],
            right_arm_rot: [Vec3::ZERO; 3],
            left_arm_rot: [Vec3::ZERO; 3],
            fire_mane_rot: [Vec3::ZERO; MANE_HISTORY],
            manes,
            flatten_mane: 0.0,
            jaw_opening: 0.0,
            body_fall_apart: [0; BODY_SEGS],
            head_pos: Vec3::ZERO,
            intro_fly_state: INTRO_FLY_EMERGE,
            // (BFD_CS_NONE would start the music and wait: the C sets BFD_CS_WAIT just before it asks.)
            intro_state: BFD_CS_WAIT,
            sub_cam: SubCam::default(),
            collider: ColliderJntSph::new(&JNT_SPH_BASE, &JNT_SPH_ELEMENTS_INIT),
            effects: vec![BossFdEffect::NONE; BOSSFD_EFFECT_COUNT],
        };
        this.setup_fly();
        if play.flags.get_clear(play.room_ctx.cur.num) {
            this.actor.kill();
            Self::spawn_child(&mut this.actor, play, ACTOR_DOOR_WARP1, Vec3::new(0.0, 100.0, 0.0), WARP_DUNGEON_ADULT);
            Self::spawn_heart(play, Vec3::new(0.0, 100.0, 200.0));
        } else {
            let intro_state = this.intro_state;
            Self::spawn_child(&mut this.actor, play, ACTOR_BOSS_FD2, pos, intro_state);
        }
        Box::new(this)
    }

    fn spawn_child(actor: &mut Actor, play: &mut PlayState, id: i16, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn_as_child(actor, id, pos, [0; 3], params) {
            log::warn!("Boss_Fd: actor {id:#x} not spawned: {e:?}");
        }
    }

    fn spawn_heart(play: &mut PlayState, pos: Vec3) {
        if let Err(e) = play.actor_spawn(ACTOR_ITEM_B_HEART, pos, [0; 3], 0) {
            log::warn!("Boss_Fd: the heart container not spawned: {e:?}");
        }
    }

    /// `BossFd_IsFacingLink`.
    pub fn is_facing_link(&self) -> bool {
        (self.actor.yaw_towards_player.wrapping_sub(self.actor.world_rot.y) as i32).abs() < 0x2000
    }

    /// `BossFd_SetupFly`.
    fn setup_fly(&mut self) {
        for p in &mut self.parts {
            p.skel.play_once(p.emerge.clone());
        }
        self.action = Action::Fly;
        self.turn_rate_max = 1000.0;
    }

    /// `this->work[BFD_MOVE_TIMER] * m`, an s16 angle (of the float product).
    fn mt(&self, m: f32) -> i16 {
        f2s(self.move_timer as f32 * m)
    }

    /// `Math_CosS(this->work[BFD_MOVE_TIMER] * 0x8000) * this->subCamShake`: 1 and -1 by turns.
    fn shake_camera(&mut self) {
        self.sub_cam.at_y_offset = cos_s((self.move_timer as i32 * 0x8000) as i16) * self.sub_cam.shake;
    }

    /// A target at `holeIndex`, `y` over it.
    fn target_hole(&mut self, hole: u8, y: f32) {
        self.hole_index = hole;
        self.target_position = HOLE_LOCATIONS[hole as usize] + Vec3::Y * y;
    }

    /// Another hole than the last at random.
    fn random_hole(&self, play: &mut PlayState) -> u8 {
        loop {
            let hole = play.rand.zero_float(8.9) as u8;
            if hole != self.hole_index {
                return hole;
            }
        }
    }

    /// The intro's start of his flight out of the middle hole: after the platform's fall, or
    /// straight away on a second try.
    fn intro_emerge(&mut self, player: Vec3) {
        self.intro_state = BFD_CS_EMERGE;
        self.sub_cam.eye_next = Vec3::new(player.x + 100.0 + 300.0 - 600.0, player.y + 100.0 - 50.0, player.z + 200.0 - 150.0);
        self.sub_cam.at_next = Vec3::new(0.0, 120.0, 0.0);
        self.sub_cam.set_speed(0.5);
        self.sub_cam.eye_max_vel_frac = Vec3::splat(0.1);
        self.sub_cam.at_max_vel_frac = Vec3::splat(0.1);
        self.sub_cam.accel = 0.005;
        self.target_hole(1, -200.0);
        self.timers[0] = 50;
        self.action_state = BOSSFD_EMERGE;
        self.actor.world_rot.x = 0x4000;
        self.move_timer = 0;
        self.timers[3] = 250;
        self.timers[2] = 470;
        self.fly_speed = 5.0;
    }

    /// `BossFd_Fly`'s "Boss Intro Cutscene".
    fn intro(&mut self, play: &mut PlayState) {
        /// Where the cutscene holds Link.
        const LINK: Vec3 = Vec3::new(380.0, 100.0, 0.0);
        fn hold_link(play: &mut PlayState) {
            if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                p.world_pos = LINK;
                p.speed_xz = 0.0;
                p.shape_rot.y = -0x4000;
                p.world_rot.y = -0x4000;
            }
        }
        let player = player_pos(play);
        let begun = play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE);
        if self.intro_state == BFD_CS_START && self.timers[0] == 0 {
            self.sub_cam.accel = 0.0010000002;
            self.timers[0] = 100;
            self.intro_state = BFD_CS_LOOK_LINK;
        }
        match self.intro_state {
            BFD_CS_WAIT => {
                self.fog_mode = 3;
                self.target_position = Vec3::new(0.0, -110.0, 0.0);
                self.turn_rate_max = 10000.0;
                self.action_state = BOSSFD_WAIT_INTRO;
                if player.z.abs() < 80.0 && (player.x - 340.0).abs() < 60.0 {
                    self.intro_state = BFD_CS_START;
                    play.start_manual();
                    player_cs(play, PLAYER_CSACTION_8);
                    self.sub_cam.start(play);
                    hold_link(play);
                    let cam = &mut self.sub_cam;
                    cam.eye = LINK + Vec3::new(-70.0, 40.0, 70.0);
                    cam.at = LINK + Vec3::Y * 30.0;
                    cam.eye_next = LINK + Vec3::new(-50.0 + 18.0, 40.0, 50.0 - 18.0);
                    cam.at_next = LINK + Vec3::Y * 50.0;
                    cam.set_speed(1.0);
                    cam.at_max_vel_frac = Vec3::splat(0.05);
                    cam.eye_max_vel_frac = Vec3::splat(0.05);
                    self.timers[0] = 0;
                    cam.vel_factor = 0.0;
                    cam.accel = 0.0;
                    if begun {
                        self.intro_emerge(LINK);
                    }
                }
            }
            BFD_CS_START | BFD_CS_LOOK_LINK => {
                hold_link(play);
                if self.timers[0] == 50 {
                    self.fog_mode = 1;
                }
                if self.timers[0] < 50 {
                    sfx(play, NA_SE_EN_DODO_K_ROLL - SFX_FLAG);
                    self.shake_camera();
                    approach_f(&mut self.sub_cam.shake, 2.0, 1.0, 0.8 * 0.01);
                }
                if self.timers[0] == 40 {
                    player_cs(play, PLAYER_CSACTION_19);
                }
                if self.timers[0] == 0 {
                    self.intro_state = BFD_CS_LOOK_GROUND;
                    self.sub_cam.at_next.y = LINK.y + 10.0;
                    self.sub_cam.at_max_vel_frac.y = 0.2;
                    self.sub_cam.vel_factor = 0.0;
                    self.sub_cam.accel = 0.02;
                    self.timers[0] = 70;
                    self.move_timer = 0;
                }
            }
            BFD_CS_LOOK_GROUND => {
                self.shake_camera();
                approach_f(&mut self.sub_cam.shake, 2.0, 1.0, 0.8 * 0.01);
                sfx(play, NA_SE_EN_DODO_K_ROLL - SFX_FLAG);
                if self.timers[0] == 0 {
                    self.intro_state = BFD_CS_COLLAPSE;
                    self.sub_cam.eye_next = player + Vec3::new(100.0 + 300.0, 100.0, 200.0);
                    self.sub_cam.at_next = player + Vec3::new(0.0, -150.0, -50.0);
                    self.sub_cam.set_speed(0.1);
                    self.timers[0] = 170;
                    self.sub_cam.vel_factor = 0.0;
                    self.sub_cam.accel = 0.0;
                    player_cs(play, PLAYER_CSACTION_20);
                }
            }
            BFD_CS_COLLAPSE => {
                self.sub_cam.accel = 0.005;
                self.shake_camera();
                approach_f(&mut self.sub_cam.shake, 2.0, 1.0, 0.8 * 0.01);
                sfx(play, NA_SE_EN_DODO_K_ROLL - SFX_FLAG);
                if self.timers[0] == 100 {
                    self.platform_signal = VBSIMA_COLLAPSE;
                }
                if self.timers[0] == 0 {
                    self.sub_cam.vel_factor = 0.0;
                    self.intro_emerge(player);
                }
            }
            BFD_CS_EMERGE => self.intro_flight(play, player, begun),
            _ => {}
        }
        self.sub_cam.update(play);
    }

    /// `BFD_CS_EMERGE`.
    fn intro_flight(&mut self, play: &mut PlayState, player: Vec3, begun: bool) {
        if self.timers[3] > 190 && !begun {
            sfx(play, NA_SE_EN_DODO_K_ROLL - SFX_FLAG);
        }
        if self.timers[3] == 190 {
            self.sub_cam.at_max_vel_frac = Vec3::splat(0.05);
            self.platform_signal = VBSIMA_KILL;
            player_cs(play, PLAYER_CSACTION_1);
        }
        if self.actor.world_pos.y > 120.0 {
            self.sub_cam.at_next = self.actor.world_pos;
            self.sub_cam.at_vel = Vec3::new(190.0, 85.56, 25.0);
        } else {
            approach_f(&mut self.sub_cam.shake, 2.0, 1.0, 0.1 * 0.08);
            self.shake_camera();
        }
        if self.timers[3] == 160 {
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_FIRE_BOSS));
        }
        if self.timers[3] == 130
            && !begun
            && let Some(&(object, offset, w, h)) = oot_game::title_card::BOSS_NAMES.iter().find(|n| n.0 == OBJECT)
        {
            // TitleCard_InitBossName(gVolvagiaTitleCardTex, 160, 180, 128, 40).
            play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
        }
        if self.timers[3] <= 100 {
            self.sub_cam.eye_vel = Vec3::splat(2.0);
            self.sub_cam.eye_next = player + Vec3::splat(50.0);
        }
        if self.action_state == BOSSFD_FLY_HOLE {
            if self.intro_fly_state == INTRO_FLY_EMERGE {
                self.timers[5] = 100;
                self.intro_fly_state = INTRO_FLY_HOLE;
            }
            match self.intro_fly_state {
                INTRO_FLY_HOLE => {
                    if self.timers[5] == 0 {
                        self.intro_fly_state = INTRO_FLY_CAMERA;
                        self.timers[5] = 75;
                    }
                }
                INTRO_FLY_CAMERA => {
                    self.target_position = self.sub_cam.eye;
                    if self.timers[5] == 0 {
                        self.timers[0] = 0;
                        self.target_hole(7, 200.0 + 50.0);
                        self.intro_fly_state = INTRO_FLY_RETRAT;
                    }
                    if self.timers[5] == 30 {
                        self.roar_timer = 40;
                        self.fire_breath_timer = 20;
                    }
                }
                _ => {}
            }
        }
        if self.timers[2] == 0 {
            self.sub_cam.finish(play);
            self.intro_state = BFD_CS_NONE;
            self.intro_fly_state = INTRO_FLY_EMERGE;
            play.stop_manual();
            player_cs(play, PLAYER_CSACTION_7);
            self.action = Action::Wait;
            self.handoff_signal = FD2_SIGNAL_GROUND;
            play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE);
        }
    }

    /// `BossFd_Fly`.
    fn fly(&mut self, play: &mut PlayState) {
        // `sp1CF`: his arms trailing instead of paddling.
        let mut arms_back = false;
        for p in &mut self.parts {
            p.skel.update();
        }
        let mut d = self.target_position - self.actor.world_pos;
        d.x += sin_s(f2s((2096.0 + self.fly_wobble_rate) * self.move_timer as f32)) * self.fly_wobble_amp;
        d.y += sin_s(f2s((1096.0 + self.fly_wobble_rate) * self.move_timer as f32)) * self.fly_wobble_amp;
        d.z += sin_s(f2s((1796.0 + self.fly_wobble_rate) * self.move_timer as f32)) * self.fly_wobble_amp;
        let angle_to_target = fatan2_binang(d.x, d.z);
        let mut pitch_to_target = fatan2_binang(d.y, (d.x * d.x + d.z * d.z).sqrt()) as f32;
        approach_f(&mut self.body_pulse, 0.1, 1.0, 0.02);
        if self.intro_state != BFD_CS_NONE {
            self.intro(play);
        } else {
            self.fly_speed = 5.0;
        }

        // Attacks and death cutscene.
        match self.action_state {
            BOSSFD_FLY_MAIN => {
                arms_back = true;
                self.fly_main(play);
            }
            BOSSFD_FLY_HOLE => {
                if self.timers[0] == 0 && d.length() < 100.0 {
                    self.action_state = BOSSFD_BURROW;
                    self.target_position.y = HOLE_LOCATIONS[self.hole_index as usize].y - 70.0;
                    self.turn_rate_max = 10000.0;
                    self.fly_wobble_amp = 0.0;
                    self.timers[0] = 150;
                    self.roar_timer = 40;
                    self.hole_position.x = self.target_position.x;
                    self.hole_position.z = self.target_position.z;
                }
            }
            BOSSFD_BURROW => {
                arms_back = true;
                if self.timers[0] == 0 {
                    self.action = Action::Wait;
                    self.handoff_signal = FD2_SIGNAL_GROUND;
                }
            }
            BOSSFD_EMERGE => {
                if self.timers[0] == 0 && d.length() < 100.0 {
                    self.actor.world_pos = self.target_position;
                    self.action_state = BOSSFD_FLY_MAIN;
                    self.actor.world_rot.x = 0x4000;
                    self.target_position.y = HOLE_LOCATIONS[self.hole_index as usize].y + 200.0;
                    self.timers[4] = 80;
                    self.turn_rate_max = 1000.0;
                    self.fly_wobble_amp = 0.0;
                    self.hole_position.x = self.target_position.x;
                    self.hole_position.z = self.target_position.z;
                    play.actor_request_quake_with_speed(1, 80, 0x5000);
                    self.timers[0] = 50;
                }
            }
            BOSSFD_FLY_CEILING => {
                self.fly_speed = 8.0;
                self.target_position = Vec3::new(0.0, 700.0, -300.0);
                self.fly_wobble_amp = 200.0;
                self.turn_rate_max = 3000.0;
                if self.actor.world_pos.y > 700.0 {
                    self.action_state = BOSSFD_DROP_ROCKS;
                    self.timers[0] = 25;
                    self.timers[2] = 150;
                    self.ceiling_target = 0;
                }
            }
            BOSSFD_DROP_ROCKS => {
                self.fly_speed = 8.0;
                self.fly_wobble_amp = 200.0;
                self.turn_rate_max = 10000.0;
                self.target_position = CEILING_TARGETS[self.ceiling_target as usize] + Vec3::Y * 900.0;
                if self.timers[0] == 0 {
                    self.timers[0] = 25;
                    self.ceiling_target += 1;
                    if self.ceiling_target >= 6 {
                        self.ceiling_target = 0;
                    }
                }
                self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_1);
                if self.timers[1] == 0 {
                    if self.actor.bg_check_flags & BGCHECKFLAG_CEILING != 0 {
                        self.ceiling_bounce = -18384.0;
                        self.timers[1] = 10;
                        sfx(play, NA_SE_EV_EXPLOSION);
                        play.actor_request_quake_with_speed(3, 10, 0x7530);
                        self.rock_timer = 300;
                    }
                } else {
                    pitch_to_target = self.ceiling_bounce;
                    approach_zero_f(&mut self.ceiling_bounce, 1.0, 1000.0);
                }
                if self.timers[2] == 0 {
                    self.action_state = BOSSFD_FLY_MAIN;
                    self.timers[0] = 0;
                    self.start_attack = false;
                }
            }
            BOSSFD_FLY_CHASE => {
                self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
                let player = player_pos(play);
                let y = sin_s(self.mt(2396.0)) * 30.0 + self.target_y_offset;
                self.target_position = Vec3::new(player.x, player.y + y + 30.0, player.z);
                self.fly_wobble_amp = 0.0;
                if self.timers[0] % 64 == 0 && self.timers[0] < 450 {
                    self.roar_timer = 40;
                    if self.is_facing_link() {
                        self.fire_breath_timer = 20;
                    }
                }
                if self.damage_flash_timer != 0 || self.timers[0] == 0 || player.y < 70.0 {
                    self.action_state = BOSSFD_FLY_MAIN;
                    self.timers[0] = 0;
                    self.start_attack = false;
                } else {
                    approach_f(&mut self.target_y_offset, 50.0, 1.0, 2.0);
                }
            }
            BOSSFD_DEATH_START => {
                if (d.x * d.x + d.z * d.z).sqrt() < 50.0 {
                    self.timers[0] = 0;
                }
                if self.timers[0] == 0 {
                    self.timers[0] = play.rand.zero_float(10.0) as i16 + 10;
                    loop {
                        let x = play.rand.centered_float(200.0);
                        self.target_position = Vec3::new(x, 390.0, play.rand.centered_float(200.0));
                        let t = self.target_position - self.actor.world_pos;
                        if (t.x * t.x + t.z * t.z).sqrt() > 100.0 {
                            break;
                        }
                    }
                }
                self.fly_wobble_amp = 200.0;
                self.fly_wobble_rate = 1000.0;
                self.turn_rate_max = 10000.0;
                approach_f(&mut self.body_pulse, 0.3, 1.0, 0.05);
                if self.timers[1] == 0 {
                    self.action_state = BOSSFD_SKIN_BURN;
                    self.timers[0] = 30;
                }
            }
            BOSSFD_SKIN_BURN => self.skin_burn(play),
            BOSSFD_BONES_FALL => {
                self.stop_flag = true;
                self.fog_mode = 3;
                if (self.timers[0] as usize) < BODY_SEGS {
                    self.body_fall_apart[self.timers[0] as usize] = 1;
                }
                if self.timers[0] == 0 {
                    self.action_state = BOSSFD_SKULL_PAUSE;
                    self.timers[0] = 15;
                    self.ceiling_target = 0;
                    if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                        p.world_pos = Vec3::new(40.0, 90.0, 150.0);
                    }
                }
            }
            BOSSFD_SKULL_PAUSE => {
                if self.timers[0] == 0 {
                    self.action_state = BOSSFD_SKULL_FALL;
                    self.timers[0] = 20;
                    self.stop_flag = false;
                }
            }
            BOSSFD_SKULL_FALL => self.skull_fall(play),
            BOSSFD_SKULL_BURN => self.skull_burn(play),
            // BOSSFD_WAIT_INTRO.
            _ => {}
        }
        if !self.stop_flag {
            self.move_body(play, angle_to_target, pitch_to_target, arms_back);
        }
    }

    /// `BOSSFD_FLY_MAIN`: at its end the next thing he does.
    fn fly_main(&mut self, play: &mut PlayState) {
        if self.timers[0] != 0 {
            return;
        }
        if self.actor.col_chk_info.health == 0 {
            self.action_state = BOSSFD_DEATH_START;
            self.timers[0] = 0;
            self.timers[1] = 100;
            return;
        }
        let intro = self.intro_state != BFD_CS_NONE;
        let hole = if intro { 6 } else { self.random_hole(play) };
        self.target_hole(hole, 200.0 + 50.0);
        self.turn_rate = 0.0;
        self.turn_rate_max = 1000.0;
        self.timers[0] = if intro { 10050 } else { 20 };
        self.fly_wobble_amp = 100.0;
        self.action_state = BOSSFD_FLY_HOLE;
        if self.start_attack {
            self.start_attack = false;
            self.fly_count = self.fly_count.wrapping_add(1);
            if self.fly_count & 1 != 0 {
                self.action_state = BOSSFD_FLY_CHASE;
                self.timers[0] = 300;
                self.turn_rate_max = 900.0;
                self.target_y_offset = 300.0;
                // (BFD_UNK_234 and _236 cleared: nothing reads them.)
            } else {
                self.action_state = BOSSFD_FLY_CEILING;
            }
        }
    }

    /// `BOSSFD_SKIN_BURN`.
    fn skin_burn(&mut self, play: &mut PlayState) {
        self.target_position = Vec3::new(0.0, 390.0, 0.0);
        self.fly_wobble_amp = 200.0;
        self.fly_wobble_rate = 1000.0;
        self.turn_rate_max = 2000.0;
        approach_f(&mut self.body_pulse, 0.3, 1.0, 0.05);
        if self.timers[0] == 0 && self.move_timer % 4 == 0 {
            if self.skin_segments != 0 {
                self.skin_segments -= 1;
                if self.skin_segments == 0 {
                    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR));
                }
            } else {
                self.action_state = BOSSFD_BONES_FALL;
                self.timers[0] = 30;
            }
        }
        if self.move_timer % 32 == 0 {
            self.roar_timer = 40;
        }
        if self.skin_segments != 0 {
            if self.fog_mode == 0 {
                play.env_ctx.light_blend = 0.0;
            }
            self.fog_mode = 10;
            if self.move_timer & 0x1C != 0 {
                sfx(play, NA_SE_EN_VALVAISA_BURN - SFX_FLAG);
            }
            let pos = self.body_segs_pos[play.rand.zero_float(99.9) as usize] - Vec3::Y * 10.0;
            let scale = play.rand.zero_float(20.0) as i16 + 40;
            play.with_ss(|ss| ss.k_fire_spawn(pos, Vec3::ZERO, Vec3::new(0.0, 0.03, 0.0), scale, 0x64));
            for _ in 0..15 {
                let vel = centered(&mut play.rand, 20.0, 20.0, 20.0);
                let accel = ember_accel(&mut play.rand);
                let scale = (play.rand.zero_float(3.0) as i16 + 8) as f32;
                self.spawn_ember(play, pos, vel, accel, scale);
            }
        }
    }

    /// `BossFd_SpawnEmber`.
    fn spawn_ember(&mut self, play: &mut PlayState, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32) {
        spawn_ember(&mut self.effects[..OWN_EFFECT_COUNT], &mut play.rand, pos, vel, accel, scale);
    }

    /// The skull still: no turning, no speed.
    fn hold_still(&mut self) {
        self.turn_rate = 0.0;
        self.turn_rate_max = 0.0;
        self.actor.speed_xz = 0.0;
        self.fly_speed = 0.0;
    }

    /// `BOSSFD_SKULL_FALL`.
    fn skull_fall(&mut self, play: &mut PlayState) {
        self.hold_still();
        if self.timers[0] == 1 {
            self.actor.world_pos = Vec3::new(0.0, 900.0, 150.0);
            self.actor.teleported = true;
            self.actor.world_rot.x = 0;
            self.actor.world_rot.y = 0;
            self.actor.shape_rot.z = 0x1200;
            self.actor.velocity.x = 0.0;
            self.actor.velocity.z = 0.0;
        }
        if self.timers[0] == 0 {
            if self.actor.world_pos.y <= 110.0 {
                self.actor.world_pos.y = 110.0;
                self.actor.velocity.y = 0.0;
                if self.ceiling_target == 0 {
                    self.ceiling_target += 1;
                    self.timers[1] = 60;
                    self.cam_shake_timer = 20;
                    sfx(play, NA_SE_EN_VALVAISA_LAND2);
                    player_cs(play, PLAYER_CSACTION_5);
                    for _ in 0..15 {
                        let vel = upward(&mut play.rand, 8.0, 1.0, 0.0);
                        let pos = centered(&mut play.rand, 10.0, 10.0, 10.0) + self.actor.world_pos;
                        let scale = play.rand.zero_float(100.0) + 300.0;
                        spawn_dust(&mut self.effects[..OWN_EFFECT_COUNT], pos, vel, Vec3::Y * 0.3, scale);
                    }
                }
            } else {
                self.actor.velocity.y -= 1.0;
            }
        } else {
            self.actor.velocity.y = 0.0;
        }
        if self.timers[1] == 1 {
            self.action_state = BOSSFD_SKULL_BURN;
            self.timers[0] = 70;
        }
    }

    /// `BOSSFD_SKULL_BURN`.
    fn skull_burn(&mut self, play: &mut PlayState) {
        self.actor.velocity.y = 0.0;
        self.actor.world_pos.y = 110.0;
        self.hold_still();
        if (1..50).contains(&self.timers[0]) {
            sfx(play, NA_SE_EN_GOMA_LAST - SFX_FLAG);
            let r = centered(&mut play.rand, 40.0, 10.0, 40.0);
            let pos = r + self.actor.world_pos + Vec3::new(0.0, -10.0, 5.0);
            let scale = play.rand.zero_float(15.0) as i16 + 30;
            play.with_ss(|ss| ss.k_fire_spawn(pos, Vec3::ZERO, Vec3::new(0.0, 0.03, 0.0), scale, 0));
        }
        if self.timers[0] < 20 {
            approach_zero_f(&mut self.actor.scale.x, 1.0, 0.0025);
            self.actor.scale = Vec3::splat(self.actor.scale.x);
        }
        if self.timers[0] == 0 {
            self.action = Action::Wait;
            self.actor.world_pos.y -= 1000.0;
        }
        if self.timers[0] == 7 {
            Self::spawn_heart(play, self.actor.world_pos);
        }
    }

    /// `BossFd_Fly`'s "Update body segments and mane": the turn and the move, this frame's place
    /// for the segments and the manes, the splashes as he goes through the floor, his arms.
    fn move_body(&mut self, play: &mut PlayState, angle_to_target: i16, mut pitch_to_target: f32, arms_back: bool) {
        approach_s(&mut self.actor.world_rot.y, angle_to_target, 0xA, f2s(self.turn_rate));
        if matches!(self.action_state, BOSSFD_FLY_CHASE | BOSSFD_FLY_UNUSED) && self.actor.world_pos.y < 110.0 && pitch_to_target < 0.0 {
            pitch_to_target = 0.0;
            approach_f(&mut self.actor.world_pos.y, 110.0, 1.0, 5.0);
        }
        approach_s(&mut self.actor.world_rot.x, f2s(pitch_to_target), 0xA, f2s(self.turn_rate));
        approach_f(&mut self.turn_rate, self.turn_rate_max, 1.0, 20000.0);
        approach_f(&mut self.actor.speed_xz, self.fly_speed, 1.0, 0.1);
        if self.action_state < BOSSFD_SKULL_FALL {
            self.actor.update_velocity_xyz();
        }
        self.actor.update_pos();

        let rot = self.actor.world_rot;
        let rot = Vec3::new(binang_to_rad_alt(rot.x), binang_to_rad_alt(rot.y), binang_to_rad_alt(rot.z));
        self.lead_body_seg = (self.lead_body_seg + 1) % BODY_HISTORY as i16;
        let i = self.lead_body_seg as usize;
        self.body_segs_pos[i] = self.actor.world_pos;
        self.body_segs_rot[i] = rot;
        self.lead_mane_seg = (self.lead_mane_seg + 1) % MANE_HISTORY as i16;
        let i = self.lead_mane_seg as usize;
        let scales = [sin_s(self.mt(5596.0)), sin_s(self.mt(5496.0)), cos_s(self.mt(5696.0))];
        for (m, s) in self.manes.iter_mut().zip(scales) {
            m.scale[i] = s * 0.3 + 1.0;
            m.pos[i] = m.head;
        }
        self.fire_mane_rot[i] = rot;
        let flat = 0x3000 > self.actor.world_rot.x && self.actor.world_rot.x > -0x3000;
        approach_f(&mut self.flatten_mane, if flat { 1.0 } else { 0.5 }, 1.0, 0.05);

        if self.action_state < BOSSFD_SKULL_FALL {
            let (prev, y) = (self.actor.prev_pos.y, self.actor.world_pos.y);
            if prev < 90.0 && 90.0 <= y {
                self.timers[4] = 80;
                play.actor_request_quake_with_speed(1, 80, 0x5000);
                self.roar_timer = 40;
                self.mane_embers_timer = 30;
                self.splash_timer = 10;
            }
            if prev > 90.0 && 90.0 >= y {
                self.timers[4] = 80;
                play.actor_request_quake_with_speed(1, 80, 0x5000);
                self.mane_embers_timer = 30;
                self.splash_timer = 10;
            }
        }

        if !arms_back {
            let s = |this: &Self, m: f32, a: f32| sin_s(this.mt(m)) * a;
            let right = [
                (s(self, 1500.0, 3000.0), s(self, 1500.0, 3000.0)),
                (s(self, 2000.0, 4000.0), s(self, 2200.0, 4000.0)),
                (s(self, 1700.0, 2000.0), s(self, 1900.0, 2000.0)),
            ];
            let left = [
                (s(self, 1500.0, -3000.0), s(self, 1500.0, -3000.0)),
                (s(self, 2200.0, -4000.0), s(self, 2000.0, -4000.0)),
                (s(self, 1900.0, -2000.0), s(self, 1700.0, -2000.0)),
            ];
            for i in 0..3 {
                approach_f(&mut self.right_arm_rot[i].x, right[i].0, 1.0, 1000.0);
                approach_f(&mut self.right_arm_rot[i].y, right[i].1, 1.0, 1000.0);
                approach_f(&mut self.left_arm_rot[i].x, left[i].0, 1.0, 1000.0);
                approach_f(&mut self.left_arm_rot[i].y, left[i].1, 1.0, 1000.0);
            }
        } else {
            for i in 0..3 {
                approach_zero_f(&mut self.right_arm_rot[i].y, 0.1, 100.0);
                approach_zero_f(&mut self.left_arm_rot[i].y, 0.1, 100.0);
                let x = if i == 0 { -3000.0 } else { 0.0 };
                approach_f(&mut self.right_arm_rot[i].x, x, 0.1, 100.0);
                approach_f(&mut self.left_arm_rot[i].x, -x, 0.1, 100.0);
            }
        }
    }

    /// `BossFd_Wait`: unseen, until his other form hands over: up out of another hole and an
    /// attack, or out of the middle one to die.
    fn wait(&mut self, play: &mut PlayState) {
        if self.handoff_signal == FD2_SIGNAL_FLY {
            self.handoff_signal = FD2_SIGNAL_NONE;
            self.setup_fly();
            let hole = self.random_hole(play);
            self.emerge_from(hole);
            self.start_attack = true;
        }
        if self.handoff_signal == FD2_SIGNAL_DEATH {
            self.handoff_signal = FD2_SIGNAL_NONE;
            self.setup_fly();
            self.emerge_from(1);
        }
    }

    fn emerge_from(&mut self, hole: u8) {
        self.target_hole(hole, -200.0);
        self.actor.world_pos = self.target_position;
        self.actor.teleported = true;
        self.timers[0] = 10;
        self.action_state = BOSSFD_EMERGE;
    }

    /// `BossFd_Effects`' lights, by `fogMode`: 0 the lava's slow glow, 3 the dark, 2 fire, 10 his
    /// burning, 1 back to 0.
    fn fog(&mut self, play: &mut PlayState) {
        let env = &mut play.env_ctx;
        let vt = |m: i32| sin_s((self.var_timer as i32 * m) as i16);
        let (setting, blend) = match self.fog_mode {
            0 => (1, None),
            3 => (2, Some((1.0, 0.05))),
            2 => (3, Some((0.55 + 0.05 * vt(0x3E00), 0.15))),
            10 => (3, Some((0.21 + 0.07 * vt(0xC00), 0.05))),
            1 => {
                approach_f(&mut env.light_blend, 0.0, 1.0, 0.03);
                if env.light_blend <= 0.01 {
                    self.fog_mode = 0;
                }
                return;
            }
            _ => return,
        };
        match blend {
            None => env.light_blend = 0.5 + 0.5 * vt(0x500),
            Some((target, step)) => approach_f(&mut env.light_blend, target, 1.0, step),
        }
        env.light_setting_override = 0;
        env.light_blend_override = LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
        env.light_setting = setting;
        env.prev_light_setting = 0;
        if matches!(self.fog_mode, 2 | 10) {
            self.fog_mode = 1;
        }
    }

    /// `BossFd_Effects`: the lights, his blink and his jaw, the lava thrown up at his hole
    /// (`timers[4]`), his fire.
    fn update_face_and_fire(&mut self, play: &mut PlayState) {
        self.fog(play);
        let (ember_rate, ember_speed) = if self.mane_embers_timer != 0 {
            self.mane_embers_timer -= 1;
            (20.0, 20.0)
        } else {
            (3.0, 5.0)
        };
        approach_f(&mut self.mane_ember_rate, ember_rate, 1.0, 0.1);
        approach_f(&mut self.mane_ember_speed, ember_speed, 1.0, 0.5);

        if self.var_timer % 8 == 0 && play.rand.zero_one() < 0.3 {
            self.blink_timer = 4;
        }
        self.eye_state = EYE_STATES[self.blink_timer as usize];
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        let (jaw_angle, jaw_speed) = if self.roar_timer != 0 {
            if self.roar_timer == 37 {
                sfx(play, NA_SE_EN_VALVAISA_ROAR);
            }
            (6000.0, 1300.0)
        } else {
            (if self.var_timer & 0x10 != 0 { 0.0 } else { 1000.0 }, 500.0)
        };
        approach_f(&mut self.jaw_opening, jaw_angle, 0.3, jaw_speed);
        if self.roar_timer != 0 {
            self.roar_timer -= 1;
        }

        if self.timers[4] != 0 {
            self.splash(play);
        }

        let mut breath_opacity = 0;
        if self.fire_breath_timer != 0 && self.fire_breath_timer < 17 {
            breath_opacity = if self.fire_breath_timer >= 6 { 255 } else { self.fire_breath_timer * 50 };
        }
        if breath_opacity != 0 {
            self.fog_mode = 2;
            if let Some(h) = play.cur_actor {
                // SFX_PLAY_AT_POS(&sFireAudioVec, ..).
                play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), NA_SE_EN_VALVAISA_FIRE - SFX_FLAG);
            }
            let rot = self.actor.world_rot;
            let pitch = binang_to_rad_alt(rot.x.wrapping_neg()) + 0.3;
            breathe(&mut self.effects, OWN_EFFECT_COUNT, &mut play.rand, self.head_pos, binang_to_rad_alt(rot.y), pitch, self.var_timer, breath_opacity, rot.y);
        }

        let y = self.actor.world_pos.y;
        if y < 90.0 || 700.0 < y || self.action == Action::Wait {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        }
    }

    /// `BossFd_Effects`' `timers[4]`: the lava at `holePosition`.
    fn splash(&mut self, play: &mut PlayState) {
        const ACCEL: Vec3 = Vec3::new(0.0, -0.3, 0.0);
        sfx(play, NA_SE_EN_VALVAISA_APPEAR - SFX_FLAG);
        let hole = Vec3::new(self.hole_position.x, 100.0, self.hole_position.z);
        if self.splash_timer != 0 {
            self.splash_timer -= 1;
            if self.actor.col_chk_info.health == 0 || (self.intro_state == BFD_CS_EMERGE && self.actor.world_rot.x > 0x3000) {
                if self.fog_mode == 0 {
                    play.env_ctx.light_blend = 0.0;
                }
                self.fog_mode = 2;
            }
            for _ in 0..5 {
                let vel = upward(&mut play.rand, 20.0, 5.0, 4.0);
                let pos = hole + Vec3::new(vel.x * 20.0 / 10.0, 0.0, vel.z * 20.0 / 10.0);
                let scale = play.rand.zero_float(150.0) as i16 + 800;
                let life = play.rand.zero_float(5.0) as i16 + 17;
                play.with_ss(|ss| ss.func_8002836c(pos, vel, ACCEL, COLOR_YELLOW, COLOR_RED, scale, 10, life));
            }
        } else {
            for _ in 0..2 {
                let vel = upward(&mut play.rand, 10.0, 3.0, 3.0);
                let pos = hole + Vec3::new(vel.x * 50.0 / 10.0, 0.0, vel.z * 50.0 / 10.0);
                play.with_ss(|ss| ss.func_8002836c(pos, vel, ACCEL, COLOR_YELLOW, COLOR_RED, 500, 10, 20));
            }
        }
        for _ in 0..8 {
            let vel = upward(&mut play.rand, 20.0, 10.0, 0.0);
            let accel = ember_accel(&mut play.rand);
            let pos = upward(&mut play.rand, 60.0, 40.0, 0.0) + hole;
            let scale = (play.rand.zero_float(1.5) as i16 + 6) as f32;
            self.spawn_ember(play, pos, vel, accel, scale);
        }
    }

    /// `BossFd_CollisionCheck`: his head hit in the air.
    fn collision_check(&mut self, play: &mut PlayState) {
        let head = &mut self.collider.elements[0].info;
        if head.ac_elem_flags & ACELEM_HIT == 0 {
            return;
        }
        head.ac_elem_flags &= !ACELEM_HIT;
        let dmg_flags = head.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
        let health = &mut self.actor.col_chk_info.health;
        *health = health.wrapping_sub(2);
        if dmg_flags & DMG_ARROW_ICE != 0 {
            *health = health.wrapping_sub(2);
        }
        if *health as i8 <= 2 {
            *health = 2;
        }
        self.damage_flash_timer = 10;
        self.invinc_timer = 20;
        sfx(play, NA_SE_EN_VALVAISA_DAMAGE1);
    }

    /// `BossFd_Update`'s glows: the textures' scroll, his body's and head's, the manes'.
    fn glow(&mut self) {
        self.tex1_scroll[0] += 4.0;
        self.tex1_scroll[1] = 120.0;
        self.tex2_scroll[0] += 3.0;
        self.tex2_scroll[1] -= 2.0;
        let vt = self.var_timer;
        approach_f(&mut self.body_tex2_alpha, if vt & 0x10 != 0 { 30.0 } else { 158.0 }, 1.0, 8.0);
        if self.skin_segments == 0 {
            self.head_tex2_alpha = self.body_tex2_alpha;
        } else {
            approach_f(&mut self.head_tex2_alpha, if vt & 4 != 0 { 0.0 } else { 255.0 }, 1.0, 64.0);
        }
        for (c, ahead) in self.mane_color.iter_mut().zip([0, 3, 6]) {
            approach_f(c, if (vt as i32 + ahead) & 8 != 0 { 128.0 } else { 255.0 }, 1.0, 16.0);
        }
    }

    /// `BossFd_Update`'s falling rocks: one every 16 frames while `BFD_ROCK_TIMER` runs, from
    /// where he is, with debris.
    fn drop_rocks(&mut self, play: &mut PlayState) {
        if self.rock_timer == 0 {
            return;
        }
        self.rock_timer -= 1;
        if self.rock_timer % 16 != 0 {
            return;
        }
        let pos = Vec3::new(self.actor.world_pos.x, 1000.0, self.actor.world_pos.z);
        let size = play.rand.zero_float(50.0) as i16 + 130;
        match play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_VB_BALL, pos, [0, 0, size], 100) {
            Ok(_) => {
                for _ in 0..10 {
                    let p = centered(&mut play.rand, 300.0, 300.0, 300.0) + pos;
                    let scale = (play.rand.zero_float(15.0) as i16 + 20) as f32;
                    spawn_debris(&mut self.effects[..OWN_EFFECT_COUNT], &mut play.rand, p, Vec3::ZERO, -Vec3::Y, scale);
                }
            }
            Err(e) => log::warn!("Boss_Fd: a rock not spawned: {e:?}"),
        }
    }

    /// `BossFd_Update`'s embers: six over the holes, and off his mane above the floor.
    fn embers(&mut self, play: &mut PlayState) {
        let mut vel = Vec3::ZERO;
        for _ in 0..6 {
            let accel = ember_accel(&mut play.rand);
            let hole = HOLE_LOCATIONS[play.rand.zero_float(8.9) as usize];
            let pos = hole + Vec3::Y * 10.0 + upward(&mut play.rand, 60.0, 40.0, 0.0);
            let scale = (play.rand.zero_float(2.0) as i16 + 6) as f32;
            self.spawn_ember(play, pos, vel, accel, scale);
        }
        if self.skin_segments == 0 {
            return;
        }
        for _ in 0..self.mane_ember_rate as i16 {
            let root = self.manes[MANE_CENTER].pos[play.rand.zero_float(29.9) as usize];
            let y = root.y + play.rand.centered_float(20.0);
            if y >= 90.0 {
                let x = root.x + play.rand.centered_float(20.0);
                let z = root.z + play.rand.centered_float(20.0);
                let s = self.mane_ember_speed;
                vel = centered(&mut play.rand, s, s, s);
                let accel = ember_accel(&mut play.rand);
                let scale = (play.rand.zero_float(2.0) as i16 + 8) as f32;
                self.spawn_ember(play, Vec3::new(x, y, z), vel, accel, scale);
            }
        }
    }

    /// `BossFd_UpdateEffects`; his fire's burn on Link is here.
    fn update_effects(&mut self, play: &mut PlayState) {
        const COLORS: [[u8; 3]; 4] = [[255, 128, 0], [255, 0, 0], [255, 255, 0], [255, 0, 0]];
        let player = player_pos(play);
        for e in self.effects.iter_mut().filter(|e| e.ty != BFD_FX_NONE) {
            e.timer1 = e.timer1.wrapping_add(1);
            e.pos += e.velocity;
            e.velocity += e.accel;
            match e.ty {
                BFD_FX_EMBER => {
                    e.color = COLORS[(e.timer1 % 4) as usize];
                    e.alpha -= 20;
                    if e.alpha <= 0 {
                        e.alpha = 0;
                        e.ty = BFD_FX_NONE;
                    }
                }
                BFD_FX_DEBRIS | BFD_FX_SKULL_PIECE => {
                    e.float1 += 0.55;
                    e.float2 += 0.1;
                    if e.pos.y <= 100.0 {
                        e.ty = BFD_FX_NONE;
                    }
                }
                BFD_FX_DUST => {
                    if e.timer2 >= 8 {
                        e.timer2 = 8;
                        e.ty = BFD_FX_NONE;
                    } else if e.timer1 % 2 != 0 || play.rand.zero_one() < 0.3 {
                        e.timer2 += 1;
                    }
                }
                _ => {
                    // BFD_FX_FIRE_BREATH.
                    let diff = player + Vec3::Y * 30.0 - e.pos;
                    if self.timers[3] == 0 && diff.length() < 20.0 {
                        self.timers[3] = 50;
                        actor_set_player_knockback_large(play, 5.0, e.kb_angle, 0.0, 0x30);
                        if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h))
                            && !p.body_is_burning
                        {
                            for t in &mut p.body_flame_timers {
                                *t = play.rand.s16_offset(0, 200) as u8;
                            }
                            p.body_is_burning = true;
                        }
                    }
                    if e.timer2 == 0 {
                        if e.scale < 2.5 {
                            e.scale += e.float1;
                            e.float1 += 0.08;
                        }
                        if e.pos.y <= e.float2 + 130.0 || e.timer1 >= 10 {
                            e.accel.y = 5.0;
                            e.timer2 += 1;
                            e.velocity.y = 0.0;
                            e.accel.x = (e.velocity.x * -25.0) / 100.0;
                            e.accel.z = (e.velocity.z * -25.0) / 100.0;
                        }
                    } else {
                        if e.scale < 2.5 {
                            approach_f(&mut e.scale, 2.5, 0.5, 0.5);
                        }
                        e.timer2 += 1;
                        if e.timer2 >= 9 {
                            e.ty = BFD_FX_NONE;
                        }
                    }
                }
            }
        }
    }

    /// Where segment `seg` (0 the head, 1 to 18 the body) was in `bodySegsPos`.
    fn seg_index(&self, seg: usize) -> usize {
        (self.lead_body_seg + S_BODY_INDEX[seg]) as usize % BODY_HISTORY
    }

    /// Segment `i`'s (0 to 17) swell, `BFD_BODY_PULSE` of it.
    fn pulse(&self, i: usize) -> f32 {
        1.0 + sin_s(f2s(self.lead_body_seg as f32 * 5000.0 + i as f32 * 7000.0)) * self.body_pulse
    }

    /// The head's offset along his way: back as he speeds up.
    fn head_offset(&self) -> f32 {
        if self.action_state >= BOSSFD_SKULL_FALL { -20.0 } else { -10.0 - (self.actor.speed_xz - 5.0) * 10.0 }
    }

    /// The part's joints as its override leaves them (`BossFd_OverrideHeadDraw`,
    /// `_OverrideRightArmDraw`, `_OverrideLeftArmDraw`).
    fn part_joints(&self, part: usize) -> Vec<[i16; 3]> {
        let mut j = self.parts[part].skel.joint_table.clone();
        // (jointTable[limbIndex]: the root's translation is entry 0.)
        if j.len() < 7 {
            return j;
        }
        if part == HEAD {
            add_rot(&mut j[2][2], self.jaw_opening);
            add_rot(&mut j[5][2], -(self.jaw_opening * 0.1));
            add_rot(&mut j[6][2], -(self.jaw_opening * 0.1));
        } else {
            let (rot, open) = if part == RIGHT_ARM { (&self.right_arm_rot, 4000.0) } else { (&self.left_arm_rot, -4000.0) };
            add_rot(&mut j[1][1], open + rot[0].x);
            for i in 1..3 {
                add_rot(&mut j[i + 1][1], rot[i].x);
                add_rot(&mut j[i + 1][2], rot[i].y);
            }
        }
        j
    }

    /// `BossFd_DrawBody`'s effects on the game, in its order: the bones let go of, the spheres,
    /// his head's points and the manes' roots.
    fn draw_body_update(&mut self, play: &mut PlayState) {
        let scale = self.actor.scale;
        for i in 0..BODY_SEGS {
            let seg = self.seg_index(i + 1);
            let mut m = body_seg_matrix(self.body_segs_pos[seg], self.body_segs_rot[seg], scale);
            if (i as i16) < self.skin_segments {
                skin_matrix(&mut m, self.pulse(i));
            } else if self.body_fall_apart[i] < 2 {
                let taper = ribs_matrix(&mut m, i);
                if self.body_fall_apart[i] == 1 {
                    self.body_fall_apart[i] = 2;
                    let pos = m.mult_vec3f(Vec3::ZERO);
                    match play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_VB_BALL, pos, m.to_yxz_rot_s(false), i as i16 + 200) {
                        Ok(h) => {
                            if let Some(a) = play.actors.actor_mut(h) {
                                a.scale = scale * Vec3::new(0.1 * taper, 0.1 * taper, 0.1);
                            }
                        }
                        Err(e) => log::warn!("Boss_Fd: a bone not spawned: {e:?}"),
                    }
                }
            }
            // @bug (game): not the first's.
            if i > 0 {
                self.collider.update_spheres(i as u8 + 1, &m.to_mat4());
            }
        }
        let seg = self.seg_index(0);
        let mut m = head_matrix(self.body_segs_pos[seg], self.body_segs_rot[seg], binang_to_rad_alt(self.actor.shape_rot.z), self.head_offset());
        let mut s = m;
        s.translate(0.0, 0.0, 25.0);
        self.collider.update_spheres(0, &s.to_mat4());
        m.scale(scale.x * 0.1, scale.y * 0.1, scale.z * 0.1);
        let limbs = limb_matrices(&self.parts[HEAD].skeleton, &self.part_joints(HEAD), m);
        // BossFd_PostHeadDraw.
        if let Some(face) = limbs.get(LIMB_FACE - 1) {
            self.actor.focus_pos = face.mult_vec3f(Vec3::new(4500.0, 0.0, 0.0));
            self.head_pos = face.mult_vec3f(Vec3::new(4000.0, 0.0, 0.0));
        }
        self.manes[MANE_CENTER].head = m.mult_vec3f(Vec3::new(0.0, 1700.0, 7000.0));
        self.manes[MANE_RIGHT].head = m.mult_vec3f(Vec3::new(-1000.0, 700.0, 7000.0));
        self.manes[MANE_LEFT].head = m.mult_vec3f(Vec3::new(1000.0, 700.0, 7000.0));
    }
}

/// A segment's matrix before what's drawn there: where he was, his way then, 35 ahead.
fn body_seg_matrix(pos: Vec3, rot: Vec3, scale: Vec3) -> MtxF {
    let mut m = place(pos, rot);
    m.translate(0.0, 0.0, 35.0);
    m.scale(scale.x, scale.y, scale.z);
    m
}

/// `Matrix_Translate(pos)`, `Matrix_RotateY(rot.y)`, `Matrix_RotateX(-rot.x)`.
fn place(pos: Vec3, rot: Vec3) -> MtxF {
    let mut m = MtxF::set_translate(pos.x, pos.y, pos.z);
    m.rotate_y(rot.y);
    m.rotate_x(-rot.x);
    m
}

/// The rest of a segment in its skin.
fn skin_matrix(m: &mut MtxF, pulse: f32) {
    m.scale(pulse, pulse, 1.0);
    m.rotate_y(PI / 2.0);
}

/// The rest of a segment's ribs; returns the last four's narrowing (1 for the others).
fn ribs_matrix(m: &mut MtxF, i: usize) -> f32 {
    m.translate(0.0, 0.0, -1100.0);
    m.rotate_y(-PI);
    let mut taper = 1.0;
    if i >= 14 {
        taper = 1.0 - ((i as i32 - 14) as f32 * 0.2);
        m.scale(taper, taper, 1.0);
    }
    m.scale(0.1, 0.1, 0.1);
    taper
}

/// The head's matrix, before its scale.
fn head_matrix(pos: Vec3, rot: Vec3, roll: f32, offset: f32) -> MtxF {
    let mut m = place(pos, rot);
    m.rotate_z(roll);
    m.translate(0.0, 0.0, offset);
    m
}

/// An arm's matrix (`side` -13 the right one's x, 13 the left's), before the skeleton.
fn arm_matrix(pos: Vec3, rot: Vec3, side: f32, scale: Vec3) -> MtxF {
    let mut m = place(pos, rot);
    m.translate(side, -5.0, 13.0);
    m.scale(scale.x * 0.1, scale.y * 0.1, scale.z * 0.1);
    m
}

/// `BossFd_DrawMane`'s matrix of piece `i` of strand `mode`: at a place its root had (`rot` his
/// way then), raised and spread to its shape (`flatten`).
fn mane_matrix(pos: Vec3, rot: Vec3, scale: f32, i: usize, mode: usize, flatten: f32) -> MtxF {
    const SP140: [f32; MANE_PIECES] = [0.0, 10.0, 17.0, 20.0, 19.5, 18.0, 17.0, 15.0, 15.0, 15.0];
    const SP118: [f32; MANE_PIECES] = [0.0, 10.0, 17.0, 20.0, 21.0, 21.0, 21.0, 21.0, 21.0, 21.0];
    const SP_F0: [f32; MANE_PIECES] = [0.4636457, 0.3366129, 0.14879614, 0.04995025, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    const SP_C8: [f32; MANE_PIECES] = [-0.4636457, -0.3366129, -0.14879614, 0.024927188, 0.07478157, 0.04995025, 0.09961288, 0.0, 0.0, 0.0];
    // phi_f20 (yaw), phi_f22 (pitch), spB4.
    let (yaw, pitch, offset) = if mode == MANE_CENTER {
        (0.0, SP_C8[i] * flatten, Vec3::new(0.0, ((SP140[i] * 0.1) * 10.0) * flatten, 0.0))
    } else {
        let side = if mode == MANE_RIGHT { 1.0 } else { -1.0 };
        (side * SP_F0[i] * flatten, (SP_C8[i] * flatten) * 0.7, Vec3::new(-side * SP118[i] * flatten, (SP140[i] * flatten) * 0.7, 0.0))
    };
    let mut r = MtxF::IDENTITY;
    r.rotate_y(rot.y);
    r.rotate_x(-rot.x);
    let at = pos + r.mult_vec3f(offset);
    let mut m = MtxF::set_translate(at.x, at.y, at.z);
    m.rotate_y(rot.y + yaw);
    m.rotate_x(-(rot.x + pitch));
    let s = scale * (0.01 - (i as f32 * 0.0008));
    m.scale(s, s, 0.01);
    m.rotate_x(-PI / 2.0);
    m
}

/// `sBodyDLists`' addresses: `gVolvagiaBodySeg1DL` to `gVolvagiaBodySeg18DL` (`object_fd.xml`).
const BODY_DLISTS: [u32; BODY_SEGS] = [
    0x79A0, 0x7AC0, 0x7B70, 0x7BD0, 0x7C30, 0x7C90, 0x7CF0, 0x7D50, 0x7DB0, 0x7E10, 0x7E70, 0x7ED0, 0x7F30, 0x7F90, 0x7FF0, 0x8038, 0x8080, 0x80D8,
];
/// `sEyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gVolvagiaEyeOpenTex", "gVolvagiaEyeHalfTex", "gVolvagiaEyeClosedTex"];
/// `dustTex`.
const DUST_TEX: [&str; 9] = ["gDust1Tex", "gDust1Tex", "gDust2Tex", "gDust3Tex", "gDust4Tex", "gDust5Tex", "gDust6Tex", "gDust7Tex", "gDust8Tex"];
/// The head's limbs (1-based): the jaw, the face (its eyes on it), the top.
const LIMB_JAW: usize = 2;
const LIMB_FACE: usize = 5;
const LIMB_TOP: usize = 6;

/// The scrolling glow's segment (8) and the eyes' (9); the prim colour and env colour set before.
pub(crate) const SEG_SCROLL: u8 = 0x08;
pub(crate) const SEG_EYE: u8 = 0x09;
pub(crate) const SEG_PRIM: u8 = 0x0A;
pub(crate) const SEG_ENV: u8 = 0x0B;
/// `tempMat`'s, and the list of segments.
const SEG_MATRICES: u8 = 0x0D;
const SEG_BODY: u8 = 0x0E;
/// The dust's: its texture (8), its setup and its colours.
const SEG_DUST_TEX: u8 = 0x08;
const SEG_DUST_SETUP: u8 = 0x0A;
const SEG_DUST_COLOR: u8 = 0x0B;

const BAKE_RIGHT_ARM: &str = "Boss_Fd/right_arm";
const BAKE_LEFT_ARM: &str = "Boss_Fd/left_arm";
const BAKE_SKULL: &str = "Boss_Fd/skull";
pub(crate) const BAKE_RIBS: &str = "Boss_Fd/ribs";
const BAKE_MANE: &str = "Boss_Fd/mane";
const BAKE_EMBER: &str = "Boss_Fd/ember";
const BAKE_DEBRIS: &str = "Boss_Fd/debris";
const BAKE_SKULL_PIECE: &str = "Boss_Fd/skull_piece";

/// The first `segments` of his body in their skin.
pub fn body_bake(segments: usize) -> String {
    format!("Boss_Fd/body_{segments}")
}

/// His head by its eyes, the face armoured or broken (`gVolvagiaBrokenFaceDL`).
pub fn head_bake(broken: bool, eye: usize) -> String {
    format!("Boss_Fd/{}_{eye}", if broken { "broken_head" } else { "head" })
}

/// A puff of dust or fire with `dustTex[index]`.
pub fn dust_bake(index: usize) -> String {
    format!("Boss_Fd/dust_{index}")
}

/// `gDPSetPrimColor(0, 0, r, g, b, a)`, a list.
pub(crate) fn prim_list(rgba: u32) -> BakeSegment {
    BakeSegment::Commands(vec![(0xFA00_0000, rgba), (0xDF00_0000, 0)])
}

/// `Gfx_TwoTexScroll` of his (or his other form's) two texture scrolls.
pub(crate) fn scroll(v: [i16; 4]) -> Vec<(u32, u32)> {
    let u = v.map(|x| x as i32 as u32);
    gfx_two_tex_scroll(0, u[0], u[1], 32, 32, 1, u[2], u[3], 32, 32)
}

/// The scrolls' s16s.
pub(crate) fn scroll_values(tex1: [f32; 2], tex2: [f32; 2]) -> [i16; 4] {
    [f2s(tex1[0]), f2s(tex1[1]), f2s(tex2[0]), f2s(tex2[1])]
}

/// The segments and prelude of a part with the scrolling glow: prim white, env white with the
/// glow's alpha dynamic.
pub(crate) fn glow_segments() -> (Vec<(u8, BakeSegment)>, Vec<u8>) {
    (
        vec![(SEG_SCROLL, BakeSegment::Dynamic(scroll([0; 4]))), (SEG_PRIM, prim_list(0xFFFF_FFFF)), (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
        vec![SEG_PRIM, SEG_ENV],
    )
}

/// A list pair of the particles' or the mane's: the material, the prim colour (if dynamic), the
/// model.
pub(crate) fn material_bake(name: &str, object: &str, material: &str, model: &str, prim: bool) -> MeshBake {
    let mut lists = vec![(object.to_string(), material.to_string())];
    let mut segments = Vec::new();
    if prim {
        segments.push((SEG_PRIM, BakeSegment::DynamicColor { env: false, prim: true }));
        lists.push((SEGMENT_CALL.into(), format!("{SEG_PRIM:x}")));
    }
    lists.push((object.to_string(), model.to_string()));
    MeshBake { name: name.into(), object: object.into(), segments, prelude: Vec::new(), body: BakeBody::DLists(lists) }
}

/// His meshes: the body's first 1 to 18 segments, the arms, the head (each eye, armoured and
/// broken) and the skull, the ribs, a piece of the mane and the particles.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for n in 1..=BODY_SEGS {
        let mut d = Dl::default();
        for (k, dl) in BODY_DLISTS.iter().enumerate().take(n) {
            // gSPMatrix(tempMat + k, G_MTX_NOPUSH | G_MTX_LOAD | G_MTX_MODELVIEW), gSPDisplayList.
            d.0.push((0xDA38_0003, ((SEG_MATRICES as u32) << 24) + k as u32 * 0x40));
            d.display_list(0x0600_0000 | dl);
        }
        d.end();
        let (mut segments, prelude) = glow_segments();
        segments.push((SEG_MATRICES, BakeSegment::Matrices((0..BODY_SEGS as u16).collect())));
        segments.push((SEG_BODY, BakeSegment::Commands(d.0)));
        v.push(MeshBake { name: body_bake(n), object: OBJECT.into(), segments, prelude, body: BakeBody::DLists(vec![(SEGMENT_CALL.into(), format!("{SEG_BODY:x}"))]) });
    }
    let skeleton = |name: String, symbol: &str, eye: Option<usize>, limbs: Vec<(usize, &str)>| {
        let (mut segments, prelude) = glow_segments();
        if let Some(e) = eye {
            segments.push((SEG_EYE, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[e].into() }));
        }
        let limbs = limbs.into_iter().map(|(limb, dl)| LimbOverride { limb: (limb - 1) as u8, file: OBJECT.into(), symbol: dl.into() }).collect();
        MeshBake { name, object: OBJECT.into(), segments, prelude, body: BakeBody::Skeleton { file: OBJECT.into(), symbol: symbol.into(), limbs } }
    };
    v.push(skeleton(BAKE_RIGHT_ARM.into(), PARTS[RIGHT_ARM].0, None, Vec::new()));
    v.push(skeleton(BAKE_LEFT_ARM.into(), PARTS[LEFT_ARM].0, None, Vec::new()));
    for eye in 0..EYE_TEXTURES.len() {
        v.push(skeleton(head_bake(false, eye), PARTS[HEAD].0, Some(eye), Vec::new()));
        v.push(skeleton(head_bake(true, eye), PARTS[HEAD].0, Some(eye), vec![(LIMB_FACE, "gVolvagiaBrokenFaceDL")]));
    }
    v.push(skeleton(BAKE_SKULL.into(), PARTS[HEAD].0, None, vec![(1, ""), (LIMB_JAW, "gVolvagiaJawboneDL"), (3, ""), (4, ""), (LIMB_FACE, ""), (LIMB_TOP, "gVolvagiaSkullDL")]));
    let list = |name: &str, dl: &str| MeshBake { name: name.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]) };
    v.push(list(BAKE_RIBS, "gVolvagiaRibsDL"));
    v.push(material_bake(BAKE_MANE, OBJECT, "gVolvagiaManeMaterialDL", "gVolvagiaManeModelDL", true));
    v.push(material_bake(BAKE_EMBER, OBJECT, "gVolvagiaEmberMaterialDL", "gVolvagiaEmberModelDL", true));
    v.push(material_bake(BAKE_DEBRIS, OBJECT, "gVolvagiaDebrisMaterialDL", "gVolvagiaDebrisModelDL", false));
    v.push(material_bake(BAKE_SKULL_PIECE, OBJECT, "gVolvagiaSkullPieceMaterialDL", "gVolvagiaSkullPieceModelDL", false));
    let mut setup = setup_dl::setup_dl_0();
    setup.end();
    for (i, tex) in DUST_TEX.iter().enumerate() {
        v.push(MeshBake {
            name: dust_bake(i),
            object: OBJECT.into(),
            segments: vec![
                (SEG_DUST_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: (*tex).into() }),
                (SEG_DUST_SETUP, BakeSegment::Commands(setup.0.clone())),
                (SEG_DUST_COLOR, BakeSegment::DynamicColor { env: true, prim: true }),
            ],
            prelude: vec![SEG_DUST_SETUP, SEG_DUST_COLOR],
            body: BakeBody::DLists(vec![(OBJECT.into(), "gVolvagiaDustMaterialDL".into()), (OBJECT.into(), "gVolvagiaDustModelDL".into())]),
        });
    }
    v
}

/// A strand's `DrawCmd` (`gDPSetPrimColor(0, 0, 255, green, 0, 255)`).
pub(crate) fn mane_cmd(bake: &str, m: MtxF, green: u8) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some([255, green, 0, 255]);
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } }
}

/// The white a hit flashes (`Gfx_SetFog(255, 255, 255, 0, 900, 1099)`).
pub(crate) fn flash_fog(flash: bool) -> Option<eng_gfx::FogOverride> {
    flash.then(|| gbi::gfx_set_fog(255, 255, 255, 0, 900, 1099))
}

/// `BossFd_DrawEffects`: each kind in turn.
fn draw_effects(effects: &[u32], view: &ViewInfo, out: &mut DrawOut) {
    let pos = |e: &[u32]| Vec3::new(f32::from_bits(e[rs::FX_POS]), f32::from_bits(e[rs::FX_POS + 1]), f32::from_bits(e[rs::FX_POS + 2]));
    let scale = |e: &[u32]| f32::from_bits(e[rs::FX_SCALE]);
    let ty = |e: &[u32]| (e[rs::FX_TYPE] & 0xFF) as u8;
    let all = |kind: u8| effects.chunks_exact(rs::FX_LEN).filter(move |e| ty(e) == kind);
    let cmd = |bake: &str, transform: Mat4, segments: Option<SegmentValues>| DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments, ..Default::default() } };
    let turning = |e: &[u32]| {
        let (p, s) = (pos(e), scale(e));
        let mut m = MtxF::set_translate(p.x, p.y, p.z);
        m.rotate_y(f32::from_bits(e[rs::FX_FLOAT2]));
        m.rotate_x(f32::from_bits(e[rs::FX_FLOAT1]));
        m.scale(s, s, 1.0);
        m.to_mat4()
    };
    for e in all(BFD_FX_EMBER) {
        let m = oot_game::draw::replace_rotation(Mat4::from_translation(pos(e)), view.billboard) * Mat4::from_scale(Vec3::new(scale(e), scale(e), 1.0));
        let mut sv = SegmentValues::default();
        sv.prim[SEG_PRIM as usize] = Some(e[rs::FX_COLOR].to_be_bytes());
        out.xlu.push(cmd(BAKE_EMBER, m, Some(sv)));
    }
    for e in all(BFD_FX_DEBRIS) {
        out.opa.push(cmd(BAKE_DEBRIS, turning(e), None));
    }
    for (kind, env, prim) in [(BFD_FX_DUST, [90, 30, 0, 0], [90, 30, 0, 255]), (BFD_FX_FIRE_BREATH, [255, 10, 0, 255], [255, 255, 0, 0])] {
        for e in all(kind) {
            // Matrix_ReplaceRotation after the scale: the billboard's axes at the scale.
            let m = oot_game::draw::replace_rotation(Mat4::from_translation(pos(e)) * Mat4::from_scale(Vec3::splat(scale(e))), view.billboard);
            let mut sv = SegmentValues::default();
            let mut prim: [u8; 4] = prim;
            if kind == BFD_FX_FIRE_BREATH {
                prim[3] = e[rs::FX_COLOR].to_be_bytes()[3];
            }
            sv.prim[SEG_DUST_COLOR as usize] = Some(prim);
            sv.env[SEG_DUST_COLOR as usize] = Some(env);
            let index = ((e[rs::FX_TYPE] >> 8) as usize).min(DUST_TEX.len() - 1);
            out.xlu.push(cmd(&dust_bake(index), m, Some(sv)));
        }
    }
    for e in all(BFD_FX_SKULL_PIECE) {
        out.xlu.push(cmd(BAKE_SKULL_PIECE, turning(e), None));
    }
}

/// `render_state`'s layout.
mod rs {
    use super::{BODY_SEGS, MANE_PIECES};

    /// `values`: the head's and the segments' places, the segments' swell, the head's offset,
    /// the manes' flattening, each piece of the three manes' place and thickness.
    pub const V_POS: usize = 0;
    pub const V_PULSE: usize = V_POS + (BODY_SEGS + 1) * 3;
    pub const V_HEAD_OFFSET: usize = V_PULSE + BODY_SEGS;
    pub const V_FLATTEN: usize = V_HEAD_OFFSET + 1;
    pub const V_MANE: usize = V_FLATTEN + 1;
    pub const V_LEN: usize = V_MANE + 3 * MANE_PIECES * 4;
    /// `angles`: the head's and the segments' x and y, the head's roll, the manes' pieces' x and y.
    pub const A_ROT: usize = 0;
    pub const A_ROLL: usize = A_ROT + (BODY_SEGS + 1) * 2;
    pub const A_MANE: usize = A_ROLL + 1;
    pub const A_LEN: usize = A_MANE + MANE_PIECES * 2;
    /// `switches`: flags, `skinSegments`, the eyes, the segments whose ribs are still there, the
    /// body's and head's glow, the manes' greens, the scrolls; then the particles.
    pub const S_FLAGS: usize = 0;
    pub const S_SKIN: usize = 1;
    pub const S_EYE: usize = 2;
    pub const S_RIBS: usize = 3;
    pub const S_ALPHA: usize = 4;
    pub const S_MANE: usize = 5;
    pub const S_SCROLL: usize = 6;
    pub const S_LEN: usize = 8;
    pub const DRAWN: u32 = 1;
    pub const FLASH: u32 = 2;
    pub const BROKEN: u32 = 4;
    /// A particle: its type and `timer2`, colour and alpha, place, scale, `float1`, `float2`.
    pub const FX_TYPE: usize = 0;
    pub const FX_COLOR: usize = 1;
    pub const FX_POS: usize = 2;
    pub const FX_SCALE: usize = 5;
    pub const FX_FLOAT1: usize = 6;
    pub const FX_FLOAT2: usize = 7;
    pub const FX_LEN: usize = 8;
}

impl ActorImpl for BossFd {
    actor_base!();

    /// `BossFd_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.var_timer = self.var_timer.wrapping_add(1);
        self.move_timer = self.move_timer.wrapping_add(1);
        match self.action {
            Action::Fly => self.fly(play),
            Action::Wait => self.wait(play),
        }
        for t in self.timers.iter_mut().chain([&mut self.fire_breath_timer, &mut self.damage_flash_timer, &mut self.invinc_timer]) {
            if *t != 0 {
                *t -= 1;
            }
        }
        if self.action_state < BOSSFD_DEATH_START {
            if self.invinc_timer == 0 {
                self.collision_check(play);
            }
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        self.update_face_and_fire(play);
        self.glow();
        self.drop_rocks(play);
        self.embers(play);
        self.update_effects(play);
    }

    /// `BossFd_Destroy`: the skeletons and the spheres (nothing to free).
    fn destroy(&mut self, _play: &mut PlayState) {}

    /// `BossFd_Draw`'s effects on the game (`BossFd_DrawBody`).
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.action != Action::Wait && !self.actor.killed {
            self.draw_body_update(play);
        }
    }

    /// `sFireAudioVec`.
    fn sfx_pos(&self, _i: u8) -> Vec3 {
        Vec3::new(0.0, 0.0, 50.0)
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.joints = Some(JointTable { rot: [HEAD, RIGHT_ARM, LEFT_ARM].into_iter().flat_map(|p| self.part_joints(p)).collect(), face: 0 });
        r.values.reserve(rs::V_LEN);
        for seg in 0..=BODY_SEGS {
            let i = self.seg_index(seg);
            r.values.extend(self.body_segs_pos[i].to_array());
            r.angles.extend([rad_to_angle(self.body_segs_rot[i].x), rad_to_angle(self.body_segs_rot[i].y)]);
        }
        r.values.extend((0..BODY_SEGS).map(|i| self.pulse(i)));
        r.values.extend([self.head_offset(), self.flatten_mane]);
        r.angles.push(self.actor.shape_rot.z);
        let mane_index = |i: usize| (self.lead_mane_seg as usize + MANE_HISTORY - i * 2) % MANE_HISTORY;
        for m in &self.manes {
            for i in (0..MANE_PIECES).map(mane_index) {
                r.values.extend(m.pos[i].to_array());
                r.values.push(m.scale[i]);
            }
        }
        for i in (0..MANE_PIECES).map(mane_index) {
            r.angles.extend([rad_to_angle(self.fire_mane_rot[i].x), rad_to_angle(self.fire_mane_rot[i].y)]);
        }
        let mut flags = 0;
        for (on, bit) in [(self.action != Action::Wait, rs::DRAWN), (self.damage_flash_timer & 2 != 0, rs::FLASH), (self.face_exposed, rs::BROKEN)] {
            if on {
                flags |= bit;
            }
        }
        let ribs = self.body_fall_apart.iter().enumerate().fold(0, |b, (i, &f)| if f < 2 { b | 1 << i } else { b });
        let [cr, rt, lt] = self.mane_color.map(|c| c as i32 as u8 as u32);
        let s = scroll_values(self.tex1_scroll, self.tex2_scroll).map(|v| v as u16 as u32);
        r.switches = vec![
            flags,
            self.skin_segments.max(0) as u32,
            self.eye_state as u32,
            ribs,
            (self.body_tex2_alpha as i32 as u8 as u32) | (self.head_tex2_alpha as i32 as u8 as u32) << 8,
            cr | rt << 8 | lt << 16,
            s[0] | s[1] << 16,
            s[2] | s[3] << 16,
        ];
        for e in self.effects.iter().filter(|e| e.ty != BFD_FX_NONE) {
            r.switches.extend([
                e.ty as u32 | (e.timer2.max(0) as u32) << 8,
                u32::from_be_bytes([e.color[0], e.color[1], e.color[2], e.alpha as u8]),
                e.pos.x.to_bits(),
                e.pos.y.to_bits(),
                e.pos.z.to_bits(),
                e.scale.to_bits(),
                e.float1.to_bits(),
                e.float2.to_bits(),
            ]);
        }
        r
    }

    /// `BossFd_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let (v, a, sw) = (&rs.values[..], &rs.angles[..], &rs.switches[..]);
        if v.len() < rs::V_LEN || a.len() < rs::A_LEN || sw.len() < rs::S_LEN {
            return;
        }
        if sw[rs::S_FLAGS] & rs::DRAWN != 0
            && let Some(joints) = &rs.joints
        {
            self.draw_body(rs, joints, out);
        }
        draw_effects(&sw[rs::S_LEN..], view, out);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}

impl BossFd {
    /// `BossFd_DrawBody`.
    fn draw_body(&self, rs: &RenderState, joints: &JointTable, out: &mut DrawOut) {
        let (v, a, sw) = (&rs.values[..], &rs.angles[..], &rs.switches[..]);
        let flags = sw[rs::S_FLAGS];
        let skin = (sw[rs::S_SKIN] as usize).min(BODY_SEGS);
        let vec3 = |i: usize| Vec3::new(v[i], v[i + 1], v[i + 2]);
        let rot = |i: usize| Vec3::new(binang_to_rad_alt(a[i]), binang_to_rad_alt(a[i + 1]), 0.0);
        let seg = |s: usize| (vec3(rs::V_POS + s * 3), rot(rs::A_ROT + s * 2));
        let fog = flash_fog(flags & rs::FLASH != 0);
        let (s1, s2) = (sw[rs::S_SCROLL], sw[rs::S_SCROLL + 1]);
        let mut glow = SegmentValues::default();
        glow.read(SEG_SCROLL, &scroll([s1 as i16, (s1 >> 16) as i16, s2 as i16, (s2 >> 16) as i16]));
        let mut push = |bake: &str, transform: Mat4, bones: Vec<Mat4>, alpha: u32| {
            let mut sv = glow.clone();
            sv.env[SEG_ENV as usize] = Some([255, 255, 255, alpha as u8]);
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones, params: DrawParams { segments: Some(sv), fog, ..Default::default() } });
        };
        // The joints of each part, one after the other.
        let mut tables = Vec::with_capacity(3);
        let mut rest = &joints.rot[..];
        for p in &self.parts {
            let Some((t, r)) = rest.split_at_checked(p.skel.joint_table.len()) else { return };
            tables.push(t);
            rest = r;
        }
        let pose = |part: usize| self.parts[part].skeleton.pose_override(tables[part], |_, _, _| Mat4::IDENTITY);
        let (body_alpha, head_alpha) = (sw[rs::S_ALPHA] & 0xFF, (sw[rs::S_ALPHA] >> 8) & 0xFF);

        // His arms, on the second segment: a limb gone with the skin of as many segments.
        let (pos, r) = seg(2);
        for (part, bake, side) in [(RIGHT_ARM, BAKE_RIGHT_ARM, -13.0), (LEFT_ARM, BAKE_LEFT_ARM, 13.0)] {
            let mut bones = pose(part);
            bones.iter_mut().skip(skin).for_each(|b| *b = Mat4::ZERO);
            push(bake, arm_matrix(pos, r, side, rs.scale).to_mat4(), bones, body_alpha);
        }
        // His body, then the ribs past the skin.
        let base = |i: usize| {
            let (pos, r) = seg(i + 1);
            body_seg_matrix(pos, r, rs.scale)
        };
        if skin > 0 {
            let mut bones = vec![Mat4::IDENTITY; BODY_SEGS];
            for (i, b) in bones.iter_mut().enumerate().take(skin) {
                let mut m = base(i);
                skin_matrix(&mut m, v[rs::V_PULSE + i]);
                *b = m.to_mat4();
            }
            push(&body_bake(skin), Mat4::IDENTITY, bones, body_alpha);
        }
        for i in (skin..BODY_SEGS).filter(|i| sw[rs::S_RIBS] & 1 << i != 0) {
            let mut m = base(i);
            ribs_matrix(&mut m, i);
            push(BAKE_RIBS, m.to_mat4(), Vec::new(), body_alpha);
        }
        // His head, or his skull.
        let (pos, r) = seg(0);
        let mut m = head_matrix(pos, r, binang_to_rad_alt(a[rs::A_ROLL]), v[rs::V_HEAD_OFFSET]);
        m.scale(rs.scale.x * 0.1, rs.scale.y * 0.1, rs.scale.z * 0.1);
        let eye = (sw[rs::S_EYE] as usize).min(EYE_TEXTURES.len() - 1);
        let bake = if skin == 0 { BAKE_SKULL.to_string() } else { head_bake(flags & rs::BROKEN != 0, eye) };
        push(&bake, m.to_mat4(), pose(HEAD), head_alpha);
        // The manes.
        for mode in [MANE_CENTER, MANE_RIGHT, MANE_LEFT] {
            let green = (sw[rs::S_MANE] >> (mode * 8)) as u8;
            for i in 0..skin.min(MANE_PIECES) {
                let k = rs::V_MANE + (mode * MANE_PIECES + i) * 4;
                let m = mane_matrix(vec3(k), rot(rs::A_MANE + i * 2), v[k + 3], i, mode, v[rs::V_FLATTEN]);
                out.xlu.push(mane_cmd(BAKE_MANE, m, green));
            }
        }
    }
}
