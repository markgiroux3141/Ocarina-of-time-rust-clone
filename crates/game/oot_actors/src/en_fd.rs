//! `En_Fd` (`ovl_En_Fd/z_en_fd.c`): the Flare Dancer, the Fire Temple's mini boss: a fellow of
//! flames round a black core (`En_Fw`), throwing flames (`En_Fd_Fire`) as it spins.
//!
//! Placed twice, in the Fire Temple: room 3 (the way to the Megaton Hammer's side, west of the
//! entrance) and room 24 (behind the block pushed off the top of the hammer's tower).
//!
//! - **Appearing** (`EnFd_Reappear`, `EnFd_SpinAndGrow`): with the room, whatever Link does (it
//!   isn't his coming near), to its laugh and the mini boss' music; it grows up out of the floor
//!   spinning, hops back (`EnFd_JumpToGround`) and gets up (`EnFd_Land`).
//! - **Spinning** (`EnFd_SpinAndSpawnFire`) for 60 to 150 frames; 30 before the end it throws eight
//!   flames, orange when Link is over 160 away, else blue, which go after him.
//! - **Running** (`EnFd_Run`) round its own place, either way, for 2 to 9 circles and 30 to 150
//!   frames, the circle as wide as Link (or a bomb he's put down, and first) is far when it sees one
//!   (400, 40° either side, nothing between), else 200; a wall in its way or its time up, it hops
//!   round and spins again.
//! - **Its core out** (`EnFd_ColliderCheck`): a bomb or ice magic (`0x00040008`), the hammer on the
//!   ground within 300, or the hookshot in its head's middle (limb 21, `ACELEM_HOOKABLE`: it's
//!   pulled, `EnFd_Update`) sets free its core with an eighth of its health, and the flames fade
//!   (`EnFd_Fade`). It waits (`EnFd_WaitForCore`) till the core is back and starts again; the core
//!   dead (`params & 0x4000`), it's gone 30 frames later, an enemy less: the room is cleared.
//!
//! It burns Link (4) with twelve spheres on its limbs, and knocks him back; not again for 30
//! frames. Its health is 24, three cores', and its colours follow it: green, then blue, then red.
//!
//! **Its effects:** its own 200 (`EnFdEffect`): flames off its feet as it spins and runs
//! (`EnFd_SpawnDot`), and dots off its limbs every other drawn frame (`EnFd_PostLimbDraw`).
//!
//! The whole overlay is ported. `FLARE_DANCER_BODY_DMG` is 4 (0 in the first NTSC version).
//!
//! **@bug (game)**, kept: the hammer's shake counts whoever made it (`actorCtx.unk_02`: any quake
//! of the ground by the hammer, met or not); the mini boss' music is started by its first update and
//! never stopped by it (the room's door does, `Door_Shutter`); the turn at the end of its spin
//! divides by the way left, 0 when it's already there (not a number: read as 0, so it goes on).
//!
//! Params: `params` nothing placed (0xFFFF; 0 from its first frame). The game's own bits, its core's:
//! `params & 0x4000` the core is dead, `params & 0x8000` it's back.
//! Flags: none (the room's clear flag, as every enemy's).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::{Sphere16, vec3f_dist_xyz};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_ENEMY, ACTORCAT_EXPLOSIVE, ActorHandle, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2, enemy_start_finishing_blow, player_play_sfx,
};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_PL_BODY_HIT, SFX_FLAG};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::gbi::Dl;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, SEGMENT_CALL, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{ANIMMODE_LOOP_INTERP, ANIMMODE_ONCE_INTERP, Anim, AnimationInfo, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::arms_hook::{ACTOR_FLAG_HOOKSHOT_ATTACHED, actor_swap_hookshot_attachment};
use crate::en_bom::ACTOR_EN_BOM;
use crate::en_fd_fire::ACTOR_EN_FD_FIRE;
use crate::en_fw::{ACTOR_EN_FW, draw_dust};

/// `ACTOR_EN_FD` (`actor_table.h`: 0x0099).
pub const ACTOR_EN_FD: i16 = 0x0099;
/// `OBJECT_FW` (`object_table.h`: 0x009E).
pub const OBJECT: &str = "object_fw";
const SKEL: &str = "gFlareDancerSkel";
/// `SkelAnime_InitFlex`'s 27 joints: the root's position and 26 limbs.
const LIMB_COUNT: usize = 26;

/// `En_Fd_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating, pulled
/// by the hookshot).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_FD,
    name: "En_Fd",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_NOSHIFT(params, 15, 1)` (`FLG_COREDONE`), `(params, 14, 1)` (`FLG_COREDEAD`): the
/// core's messages; the game's placements leave every bit set, cleared before they're read.
pub const CORE_DONE: Field = Field::params("params & 0x8000 (FLG_COREDONE)", 15, 1, Kind::Unused, "its core's, as it runs: back (placed: nothing)");
pub const CORE_DEAD: Field = Field::params("params & 0x4000 (FLG_COREDEAD)", 14, 1, Kind::Unused, "its core's, as it runs: dead (placed: nothing)");
/// The rest of the placed 0xFFFF.
pub const UNREAD: Field = Field::params("params & 0x3FFF (unread)", 0, 14, Kind::Unused, "nothing: the game's are 0xFFFF");

/// En_Fd's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[CORE_DONE, CORE_DEAD, UNREAD],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0622).cond("C-Up while it's targeted").note("Navi: a Flare Dancer: its flaming clothes first"),
    ],
};

/// `NAVI_ENEMY_FLARE_DANCER` (`actor.h`: 0x22).
pub const NAVI_ENEMY_FLARE_DANCER: u8 = 0x22;
/// `NA_BGM_MINI_BOSS` (`sequence.h`: 0x38).
pub const NA_BGM_MINI_BOSS: u16 = 0x38;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_FLAME_DAMAGE` (0x397A).
pub const NA_SE_EN_FLAME_DAMAGE: u16 = 0x397A;
/// `NA_SE_EN_FLAME_KICK` (0x397C).
pub const NA_SE_EN_FLAME_KICK: u16 = 0x397C;
/// `NA_SE_EN_FLAME_RUN` (0x397D).
pub const NA_SE_EN_FLAME_RUN: u16 = 0x397D;
/// `NA_SE_EN_FLAME_ROLL` (0x397E).
pub const NA_SE_EN_FLAME_ROLL: u16 = 0x397E;
/// `NA_SE_EN_FLAME_LAUGH` (0x3981).
pub const NA_SE_EN_FLAME_LAUGH: u16 = 0x3981;
/// `NA_SE_EN_FLAME_FIRE_ATTACK` (0x3983).
pub const NA_SE_EN_FLAME_FIRE_ATTACK: u16 = 0x3983;

/// `FLARE_DANCER_BODY_DMG` (NTSC 1.1 and later).
const FLARE_DANCER_BODY_DMG: u8 = 0x04;

/// One of `sJntSphElementsInit`'s spheres: burning Link, hit by `ac_flags`.
const fn sphere(limb: u8, x: i16, radius: i16, scale: i16, dmg_flags: u32, hookable: u8) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_FIRE, damage: FLARE_DANCER_BODY_DMG },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_ON | hookable,
            oc_elem_flags: OCELEM_ON,
        },
        limb,
        model_sphere: Sphere16 { center: [x, 0, 0], radius },
        scale,
    }
}

/// `sJntSphElementsInit`: its core (21: the hookshot too), its head (12) and its limbs.
pub const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 12] = [
    sphere(21, 1600, 5, 300, 0x0004_0088, ACELEM_HOOKABLE),
    sphere(12, 1600, 5, 400, 0x0004_0008, 0),
    sphere(14, 800, 4, 300, 0x0004_0008, 0),
    sphere(15, 1600, 4, 300, 0x0004_0008, 0),
    sphere(16, 2000, 4, 300, 0x0004_0008, 0),
    sphere(17, 800, 4, 300, 0x0004_0008, 0),
    sphere(18, 1600, 4, 300, 0x0004_0008, 0),
    sphere(19, 2000, 4, 300, 0x0004_0008, 0),
    sphere(4, 2200, 4, 400, 0x0004_0008, 0),
    sphere(4, 5000, 4, 300, 0x0004_0008, 0),
    sphere(8, 2200, 4, 400, 0x0004_0008, 0),
    sphere(8, 5000, 4, 300, 0x0004_0008, 0),
];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };

/// `sColChkInit`: 24 health.
const COL_CHK_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 24, cyl_radius: 2, cyl_height: 25, cyl_y_shift: 25, mass: MASS_IMMOVABLE };

/// `DamageTable_Get(0xF)` (`z_collision_btltbls.c`'s `sDamageTablePresets[15]`, "Used by En_Fd"):
/// nothing takes its health but its core.
pub static S_DAMAGE_TABLE_PRESET_15: DamageTable = DamageTable { table: [dmg_entry(0, 0x0); 32] };

/// `EN_FD_EFFECT_COUNT`.
pub const EN_FD_EFFECT_COUNT: usize = 200;

/// `EnFd_Draw`'s `primColors` and `envColors`, by its health (the last eight points: 0).
const PRIM_COLORS: [[u8; 3]; 3] = [[255, 255, 200], [200, 200, 200], [255, 255, 0]];
const ENV_COLORS: [[u8; 3]; 3] = [[0, 255, 0], [0, 0, 255], [255, 0, 0]];
/// `EnFd_UpdateEffectsDots`' `dotColors`.
const DOT_COLORS: [[u8; 3]; 4] = [[255, 128, 0], [255, 0, 0], [255, 255, 0], [255, 0, 0]];
/// `EnFd_PostLimbDraw`'s limbs that give off dots.
pub const DOT_LIMBS: [usize; 14] = [3, 6, 7, 10, 14, 15, 17, 18, 20, 22, 23, 24, 25, 26];

/// The Dancer, and the Dancer with no core (limbs 13 and 21) while it fades.
pub const BAKE: &str = "En_Fd/dancer";
pub const BAKE_CORELESS: &str = "En_Fd/dancer_coreless";
/// A dot (`gFlareDancerTriangleParticleDL` after its material).
pub const BAKE_DOT: &str = "En_Fd/dot";
const SEG_SCROLL: u8 = 0x08;
const SEG_SETUP: u8 = 0x09;
const SEG_COLORS: u8 = 0x0C;
const SEG_DOT_COLOR: u8 = 0x0E;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x40, 1, 0, 0xFF - (u8)(frames * 6), 8,
/// 0x40)`.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, 0xFF - (frames.wrapping_mul(6) & 0xFF), 8, 0x40)
}

/// `gDPSetPrimColor(0, 128, ..)`, `gDPSetEnvColor` by its health and `fadeAlpha`.
fn colors(health: u8, fade_alpha: u8) -> Vec<(u32, u32)> {
    let clamped = ((health as i32 - 1).clamp(0, 23) / 8) as usize;
    let (p, e) = (PRIM_COLORS[clamped], ENV_COLORS[clamped]);
    vec![(0xFA00_0080, u32::from_be_bytes([p[0], p[1], p[2], fade_alpha])), (0xFB00_0000, u32::from_be_bytes([e[0], e[1], e[2], fade_alpha])), (0xDF00_0000, 0)]
}

/// `gActorSetupXluDL` (`z_actor.c`): `gsDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 |
/// Z_UPD)`, `gsDPSetAlphaCompare(G_AC_THRESHOLD)`.
fn actor_setup_xlu_dl() -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.0.push((0xE200_001C, 0xC810_49F8));
    d.othermode_l(0, 2, 1);
    d.end();
    d.0
}

/// The Dancer with and without its core, and the dot. (Its flames are `En_Fw`'s puffs of dust.)
pub fn bakes() -> Vec<MeshBake> {
    let hide = |limb: u8| LimbOverride { limb, file: String::new(), symbol: String::new() };
    let skeleton = |name: &str, limbs: Vec<LimbOverride>| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_COLORS, BakeSegment::Dynamic(colors(24, 255))), (SEG_SCROLL, BakeSegment::Dynamic(scroll(0))), (SEG_SETUP, BakeSegment::Commands(actor_setup_xlu_dl()))],
        prelude: vec![SEG_COLORS],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs },
    };
    vec![
        skeleton(BAKE, Vec::new()),
        skeleton(BAKE_CORELESS, vec![hide(13 - 1), hide(21 - 1)]),
        MeshBake {
            name: BAKE_DOT.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_DOT_COLOR, BakeSegment::DynamicColor { env: false, prim: true })],
            prelude: Vec::new(),
            body: BakeBody::DLists(vec![
                (OBJECT.into(), "gFlareDancerDL_79F8".into()),
                (SEGMENT_CALL.into(), format!("{SEG_DOT_COLOR:x}")),
                (OBJECT.into(), "gFlareDancerTriangleParticleDL".into()),
            ]),
        },
    ]
}

/// `FDEffectType`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FdEffectType {
    /// `FD_EFFECT_NONE`.
    #[default]
    None,
    /// `FD_EFFECT_FLAME`.
    Flame,
    /// `FD_EFFECT_DOT`.
    Dot,
}

/// `EnFdEffect` (`z_en_fd.h`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnFdEffect {
    pub type_: FdEffectType,
    pub timer: u8,
    pub initial_timer: u8,
    pub scale: f32,
    pub scale_step: f32,
    pub color: [u8; 4],
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    /// It was there as the frame's effects were drawn (the skeleton's draw, after, adds dots).
    drawn: bool,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnFd_Reappear`.
    Reappear,
    /// `EnFd_SpinAndGrow`.
    SpinAndGrow,
    /// `EnFd_JumpToGround`.
    JumpToGround,
    /// `EnFd_Land`.
    Land,
    /// `EnFd_SpinAndSpawnFire`.
    SpinAndSpawnFire,
    /// `EnFd_Run`.
    Run,
    /// `EnFd_WaitForCore`.
    WaitForCore,
}

/// `EnFdAnimation`: `sAnimationInfo`'s entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnFdAnimation {
    /// `ENFD_ANIM_0`: `gFlareDancerCastingFireAnim`.
    Anim0,
    /// `ENFD_ANIM_1`: `gFlareDancerBackflipAnim`.
    Anim1,
    /// `ENFD_ANIM_2`: `gFlareDancerGettingUpAnim`.
    Anim2,
    /// `ENFD_ANIM_3`: `gFlareDancerChasingAnim`.
    Anim3,
    /// `ENFD_ANIM_4`: `gFlareDancerTwirlAnim`.
    Anim4,
}

/// `sAnimationInfo`.
fn animation_info(play: &PlayState, which: EnFdAnimation) -> Option<AnimationInfo> {
    let (name, play_speed, mode, morph_frames) = match which {
        EnFdAnimation::Anim0 => ("gFlareDancerCastingFireAnim", 1.0, ANIMMODE_ONCE_INTERP, 0.0),
        EnFdAnimation::Anim1 => ("gFlareDancerBackflipAnim", 1.0, ANIMMODE_ONCE_INTERP, -10.0),
        EnFdAnimation::Anim2 => ("gFlareDancerGettingUpAnim", 0.0, ANIMMODE_ONCE_INTERP, -10.0),
        EnFdAnimation::Anim3 => ("gFlareDancerChasingAnim", 1.0, ANIMMODE_LOOP_INTERP, -10.0),
        EnFdAnimation::Anim4 => ("gFlareDancerTwirlAnim", 0.0, ANIMMODE_ONCE_INTERP, -10.0),
    };
    let animation: Anim = play.assets.clone()?.animation(OBJECT, name).map_err(|e| log::error!("En_Fd: {e:#}")).ok()?;
    Some(AnimationInfo { animation, play_speed, start_frame: 0.0, frame_count: -1.0, mode, morph_frames })
}

/// `DECR(x)`: down one unless 0; its value.
fn decr(v: &mut i16) -> i16 {
    if *v != 0 {
        *v -= 1;
    }
    *v
}

pub struct EnFd {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub collider: ColliderJntSph,
    pub core_active: bool,
    pub init_yaw_to_init_pos: i16,
    pub cur_yaw_to_init_pos: i16,
    /// 1 or -1.
    pub run_dir: i16,
    pub first_update_flag: bool,
    pub spin_timer: i16,
    pub circles_to_complete: i16,
    pub invincibility_timer: i16,
    pub attack_timer: i16,
    pub run_radius: f32,
    pub fade_alpha: f32,
    pub core_pos: Vec3,
    pub effects: Box<[EnFdEffect; EN_FD_EFFECT_COUNT]>,
}

impl EnFd {
    /// `EnFd_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Fd: {e:#}")).ok());
        let skel = SkelAnimeStd::init_flex(LIMB_COUNT, None);
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 32.0);
        let collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        actor.col_chk_info.set_info2(Some(&S_DAMAGE_TABLE_PRESET_15), &COL_CHK_INIT);
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
        actor.scale = Vec3::splat(0.01);
        actor.gravity = -1.0;
        let run_dir = if play.rand.zero_one() < 0.5 { -1 } else { 1 };
        actor.navi_enemy_id = NAVI_ENEMY_FLARE_DANCER;
        Box::new(EnFd {
            actor,
            skel,
            skeleton,
            action: Action::Reappear,
            collider,
            core_active: false,
            init_yaw_to_init_pos: 0,
            cur_yaw_to_init_pos: 0,
            run_dir,
            first_update_flag: true,
            spin_timer: 0,
            circles_to_complete: 0,
            invincibility_timer: 0,
            attack_timer: 0,
            run_radius: 0.0,
            fade_alpha: 0.0,
            core_pos: Vec3::ZERO,
            effects: Box::new([EnFdEffect::default(); EN_FD_EFFECT_COUNT]),
        })
    }

    fn change_anim(&mut self, play: &PlayState, which: EnFdAnimation) {
        if let Some(i) = animation_info(play, which) {
            self.skel.change_by_info(&i);
        }
    }

    /// `EnFd_SpawnCore`: its core, with an eighth of its health, the hookshot's hold passed on to
    /// it.
    fn spawn_core(&mut self, play: &mut PlayState) -> bool {
        if self.invincibility_timer != 0 {
            return false;
        }
        let rot = [0, self.actor.shape_rot.y, 0];
        let Ok(core) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_FW, self.core_pos, rot, self.run_dir) else { return false };
        let health = self.actor.col_chk_info.health % 8;
        if let Some(c) = play.actors.actor_mut(core) {
            c.col_chk_info.health = if health == 0 { 8 } else { health };
        }
        if self.actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED != 0 {
            actor_swap_hookshot_attachment(play, &mut self.actor, core);
        }
        self.core_active = true;
        true
    }

    /// `EnFd_SpawnChildFire`: a ring of flames, orange (`color` 0) or blue (1).
    fn spawn_child_fire(&mut self, play: &mut PlayState, fire_cnt: i16, color: i16) {
        for i in 0..fire_cnt {
            // DEG_TO_BINANG.
            let angle = (((i as f32 * 360.0) / fire_cnt as f32) * (32768.0 / 180.0)) as i32 as i16;
            let angle = angle.wrapping_add(self.actor.yaw_towards_player);
            let pos = self.actor.world_pos;
            let _ = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_FD_FIRE, pos, [0, angle, 0], (color << 0xF) | i);
        }
    }

    /// `EnFd_SpawnDot`: a flame at its feet as it spins or runs.
    fn spawn_dot(&mut self, play: &mut PlayState) {
        if matches!(self.action, Action::Run | Action::SpinAndSpawnFire) {
            let pos = Vec3::new(self.actor.world_pos.x, self.actor.floor_height + 4.0, self.actor.world_pos.z);
            let x = (play.rand.zero_one() - 0.5) * 2.0;
            let y = ((play.rand.zero_one() - 0.5) * 0.2) + 0.3;
            let z = (play.rand.zero_one() - 0.5) * 2.0;
            self.spawn_effect(play, FdEffectType::Flame, pos, Vec3::ZERO, Vec3::new(x, y, z), 8, 0.6, 0.2);
        }
    }

    /// `EnFd_CheckHammer`: the ground shaken by the hammer near it, while it can lose its core.
    fn check_hammer(&self, play: &PlayState) -> bool {
        if matches!(self.action, Action::Reappear | Action::SpinAndGrow | Action::JumpToGround | Action::WaitForCore) {
            return false;
        }
        play.actors.unk_02 != 0 && self.actor.xz_dist_to_player < 300.0 && self.actor.y_dist_to_player < 60.0
    }

    /// `EnFd_ColliderCheck`: its core out by a bomb or the hammer; Link knocked back by its flames.
    fn collider_check(&mut self, play: &mut PlayState) -> bool {
        if self.collider.base.ac_flags & AC_HIT != 0 || self.check_hammer(play) {
            self.collider.base.ac_flags &= !AC_HIT;
            if self.invincibility_timer != 0 {
                return false;
            }
            // (The hookshot's hit: its pull does it, in the update.)
            if self.collider.elements[0].info.ac_hit_elem.is_some_and(|h| h.at_dmg_info.dmg_flags & DMG_HOOKSHOT != 0) {
                return false;
            }
            if !self.spawn_core(play) {
                return false;
            }
            self.invincibility_timer = 30;
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            audio_play_actor_sfx2(play, NA_SE_EN_FLAME_DAMAGE);
            enemy_start_finishing_blow(play, &self.actor);
            return true;
        }
        if decr(&mut self.attack_timer) == 0 && self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            if self.invincibility_timer != 0 || self.collider.base.at_flags & AT_BOUNCED != 0 {
                return false;
            }
            self.attack_timer = 30;
            if let Some(h) = play.player {
                player_play_sfx(play, h, NA_SE_PL_BODY_HIT);
            }
            actor_set_player_knockback_large_no_damage(play, self.actor.speed_xz + 2.0, self.actor.yaw_towards_player, 6.0);
        }
        false
    }

    /// `EnFd_CanSeeActor`: within 400, 40° either side of its facing, and no wall between.
    fn can_see_actor(&self, pos: Vec3, play: &PlayState) -> bool {
        if vec3f_dist_xyz(self.actor.world_pos, pos) > 400.0 {
            return false;
        }
        let angle = (vec3f_yaw(self.actor.world_pos, pos) as f32 - self.actor.shape_rot.y as f32) as i32 as i16;
        if (angle as i32).abs() > 0x1C70 {
            return false;
        }
        play.col.entity_line_test(self.actor.world_pos, pos, true, false, false, true).is_none()
    }

    /// `EnFd_FindBomb`: a bomb put down (no one's holding it, not going off) that it sees.
    fn find_bomb(&self, play: &PlayState) -> Option<ActorHandle> {
        play.actors.category(ACTORCAT_EXPLOSIVE).iter().copied().find(|&h| {
            play.actors.actor(h).is_some_and(|a| {
                // schema: another actor's params (EnBomType: 0 the bomb's body).
                a.params == 0 && a.parent.is_none() && a.id == ACTOR_EN_BOM && self.can_see_actor(a.world_pos, play)
            })
        })
    }

    /// `EnFd_FindPotentialTheat`: the bomb, else Link once it can hurt him again; where.
    fn find_potential_threat(&self, play: &PlayState) -> Option<Vec3> {
        if let Some(bomb) = self.find_bomb(play) {
            return play.actors.actor(bomb).map(|a| a.world_pos);
        }
        if self.attack_timer != 0 {
            return None;
        }
        let player = play.player.and_then(|h| play.actors.actor(h))?.world_pos;
        self.can_see_actor(player, play).then_some(player)
    }

    /// `EnFd_GetPosAdjAroundCircle`: the way to about 30° on round the circle (x and z).
    fn pos_adj_around_circle(&self, radius: f32, dir: i16) -> Vec3 {
        let (home, pos) = (self.actor.home_pos, self.actor.world_pos);
        let angle = vec3f_yaw(home, pos).wrapping_add(dir.wrapping_mul(0x1554));
        Vec3::new((sin_s(angle) * radius) + home.x - pos.x, 0.0, (cos_s(angle) * radius) + home.z - pos.z)
    }

    /// `EnFd_ShouldStopRunning`: a wall in the way round (it turns round), or its time and circles
    /// run out (perhaps it does).
    fn should_stop_running(&mut self, play: &mut PlayState, radius: f32) -> bool {
        let mut pos = self.pos_adj_around_circle(radius, self.run_dir);
        pos.x += self.actor.world_pos.x;
        pos.y = self.actor.world_pos.y;
        pos.z += self.actor.world_pos.z;
        if play.col.entity_line_test(self.actor.world_pos, pos, true, false, false, true).is_some() {
            self.run_dir = -self.run_dir;
            return true;
        }
        if self.circles_to_complete != 0 || decr(&mut self.spin_timer) != 0 {
            return false;
        }
        if play.rand.zero_one() > 0.5 {
            self.run_dir = -self.run_dir;
        }
        true
    }

    /// `EnFd_Fade`: its flames gone once its core is out.
    fn fade(&mut self) {
        if self.invincibility_timer != 0 {
            smooth_step_to_f(&mut self.fade_alpha, 0.0, 0.3, 10.0, 0.0);
            self.actor.shape_shadow_alpha = self.fade_alpha as u8;
            if !(self.fade_alpha >= 0.9) {
                self.invincibility_timer = 0;
                self.spin_timer = 0;
                self.action = Action::WaitForCore;
                self.actor.speed_xz = 0.0;
            }
        }
    }

    /// `EnFd_Reappear`.
    fn reappear(&mut self, play: &mut PlayState) {
        self.actor.world_pos = self.actor.home_pos;
        self.actor.params = 0; // schema: its core's flags cleared.
        self.actor.shape_shadow_alpha = 255;
        self.core_active = false;
        self.actor.scale.y = 0.0;
        self.fade_alpha = 255.0;
        self.change_anim(play, EnFdAnimation::Anim0);
        audio_play_actor_sfx2(play, NA_SE_EN_FLAME_LAUGH);
        self.action = Action::SpinAndGrow;
    }

    /// `EnFd_SpinAndGrow`.
    fn spin_and_grow(&mut self, play: &mut PlayState) {
        if self.skel.on_frame(self.skel.end_frame) {
            self.actor.velocity.y = 6.0;
            self.actor.scale.y = 0.01;
            self.actor.world_rot.y ^= i16::MIN;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.actor.speed_xz = 8.0;
            self.change_anim(play, EnFdAnimation::Anim1);
            self.action = Action::JumpToGround;
        } else {
            self.actor.scale.y = self.skel.cur_frame * (0.01 / self.skel.anim_length);
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x2000);
            self.actor.world_rot.y = self.actor.shape_rot.y;
        }
    }

    /// `EnFd_JumpToGround`.
    fn jump_to_ground(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && !(self.actor.velocity.y > 0.0) {
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
            self.actor.world_rot.y = self.actor.shape_rot.y;
            self.change_anim(play, EnFdAnimation::Anim2);
            self.action = Action::Land;
        }
    }

    /// `EnFd_Land`.
    fn land(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.skel.play_speed, 1.0, 0.1, 1.0, 0.0);
        if self.skel.on_frame(self.skel.end_frame) {
            self.spin_timer = play.rand.s16_offset(60, 90);
            self.run_radius = vec3f_dist_xyz(self.actor.world_pos, self.actor.home_pos);
            let adj = self.pos_adj_around_circle(self.run_radius, self.run_dir);
            self.actor.world_rot.y = rad_to_binang_trunc(f_atan2f(adj.x, adj.z));
            self.change_anim(play, EnFdAnimation::Anim4);
            self.action = Action::SpinAndSpawnFire;
        }
    }

    /// `EnFd_SpinAndSpawnFire`.
    fn spin_and_spawn_fire(&mut self, play: &mut PlayState) {
        if self.spin_timer <= 30 && self.invincibility_timer == 0 {
            self.actor.play_sfx_flagged(NA_SE_EN_FLAME_FIRE_ATTACK - SFX_FLAG);
        } else {
            self.actor.play_sfx_flagged(NA_SE_EN_FLAME_ROLL - SFX_FLAG);
        }

        if decr(&mut self.spin_timer) != 0 {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.run_dir.wrapping_mul(0x2000));
            if self.spin_timer == 30 && self.invincibility_timer == 0 {
                let blue = !(self.actor.xz_dist_to_player > 160.0);
                self.spawn_child_fire(play, 8, blue as i16);
            }
            return;
        }
        // Its turn slows down to where it's to run.
        let mut deceleration = self.actor.world_rot.y as f32;
        deceleration -= self.actor.shape_rot.y as f32;
        let mut rot_speed = 0.0;
        let tgt_speed = deceleration.abs();
        // @bug (game): 0 / 0 once it's there (not a number, 0 as an integer below).
        deceleration /= tgt_speed;
        approach_f(&mut rot_speed, tgt_speed, 0.6, 0x2000 as f32);
        rot_speed *= deceleration;
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(rot_speed as i32 as i16);
        rot_speed = rot_speed.abs();
        if rot_speed as i32 <= 300 {
            self.actor.shape_rot.y = self.actor.world_rot.y;
        }
        if self.actor.shape_rot.y == self.actor.world_rot.y {
            self.init_yaw_to_init_pos = vec3f_yaw(self.actor.home_pos, self.actor.world_pos);
            self.cur_yaw_to_init_pos = if self.run_dir < 0 { 0xFFFFu16 as i16 } else { 0 };
            self.circles_to_complete = (play.state_frames & 7) as i16 + 2;
            self.spin_timer = play.rand.s16_offset(30, 120);
            self.change_anim(play, EnFdAnimation::Anim3);
            self.action = Action::Run;
        }
    }

    /// `EnFd_Run`: round its own place, as wide as the nearest threat is far.
    fn run(&mut self, play: &mut PlayState) {
        if self.should_stop_running(play, self.run_radius) && self.invincibility_timer == 0 {
            self.actor.world_rot.y ^= i16::MIN;
            self.actor.velocity.y = 6.0;
            self.actor.speed_xz = 0.0;
            self.change_anim(play, EnFdAnimation::Anim1);
            self.action = Action::JumpToGround;
            return;
        }

        let yaw_to_yaw_target = vec3f_yaw(self.actor.home_pos, self.actor.world_pos).wrapping_sub(self.init_yaw_to_init_pos);
        let (cur, target) = (self.cur_yaw_to_init_pos as u16, yaw_to_yaw_target as u16);
        if if self.run_dir > 0 { cur > target } else { cur < target } {
            self.circles_to_complete -= 1;
        }
        if self.circles_to_complete < 0 {
            self.circles_to_complete = 0;
        }
        self.cur_yaw_to_init_pos = yaw_to_yaw_target;

        let threat = self.find_potential_threat(play);
        let run_radius_target = match threat {
            Some(pos) if self.invincibility_timer == 0 => vec3f_dist_xyz(self.actor.home_pos, pos),
            _ => 200.0,
        };
        smooth_step_to_f(&mut self.run_radius, run_radius_target, 0.3, 100.0, 0.0);
        let adj = self.pos_adj_around_circle(self.run_radius, self.run_dir);
        smooth_step_to_s(&mut self.actor.shape_rot.y, rad_to_binang_trunc(f_atan2f(adj.x, adj.z)), 4, 0xFA0, 1);
        self.actor.world_rot = self.actor.shape_rot;
        self.actor.play_sfx_flagged(NA_SE_EN_FLAME_RUN - SFX_FLAG);
        if [6.0, 13.0, 28.0].contains(&self.skel.cur_frame) {
            audio_play_actor_sfx2(play, NA_SE_EN_FLAME_KICK);
        }
        smooth_step_to_f(&mut self.actor.speed_xz, 8.0, 0.1, 1.0, 0.0);
    }

    /// `EnFd_WaitForCore`: until its core is back, or dead (then gone 30 frames later).
    fn wait_for_core(&mut self) {
        if self.spin_timer != 0 {
            self.spin_timer -= 1;
            if self.spin_timer == 0 {
                self.actor.kill();
            }
        } else if CORE_DONE.get(self.actor.params) != 0 {
            self.action = Action::Reappear;
        } else if CORE_DEAD.get(self.actor.params) != 0 {
            self.actor.params = 0; // schema: its core's flags cleared.
            self.spin_timer = 30;
        }
    }

    /// `EnFd_SpawnEffect`: in the first free slot (a dot's colour index at random).
    #[allow(clippy::too_many_arguments)]
    fn spawn_effect(&mut self, play: &mut PlayState, type_: FdEffectType, pos: Vec3, velocity: Vec3, accel: Vec3, timer: u8, scale: f32, scale_step: f32) {
        if let Some(e) = self.effects.iter_mut().find(|e| e.type_ == FdEffectType::None) {
            // (The colour's red, green and blue stay the slot's last.)
            *e = EnFdEffect { type_, timer, initial_timer: timer, scale, scale_step, color: e.color, pos, velocity, accel, drawn: false };
            if type_ == FdEffectType::Dot {
                e.color[3] = 255;
                e.timer = (play.rand.zero_one() * 10.0) as i32 as u8;
            }
        }
    }

    /// `EnFd_UpdateEffectsFlames`.
    fn update_effects_flames(&mut self, play: &mut PlayState) {
        for e in self.effects.iter_mut().filter(|e| e.type_ == FdEffectType::Flame) {
            e.timer = e.timer.wrapping_sub(1);
            if e.timer == 0 {
                e.type_ = FdEffectType::None;
            }
            e.accel.x = (play.rand.zero_one() * 0.4) - 0.2;
            e.accel.z = (play.rand.zero_one() * 0.4) - 0.2;
            e.pos += e.velocity;
            e.velocity += e.accel;
            e.scale += e.scale_step;
        }
    }

    /// `EnFd_UpdateEffectsDots`.
    fn update_effects_dots(&mut self) {
        for e in self.effects.iter_mut().filter(|e| e.type_ == FdEffectType::Dot) {
            e.pos += e.velocity;
            e.timer = e.timer.wrapping_add(1);
            e.velocity += e.accel;
            e.color[..3].copy_from_slice(&DOT_COLORS[(e.timer % 4) as usize]);
            if e.color[3] > 30 {
                e.color[3] -= 30;
            } else {
                e.color[3] = 0;
                e.type_ = FdEffectType::None;
            }
        }
    }

    /// `EnFd_Draw`'s test: the Dancer itself is drawn.
    fn dancer_drawn(&self) -> bool {
        self.action != Action::Reappear && !(self.fade_alpha < 0.9)
    }
}

impl ActorImpl for EnFd {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnFd_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.first_update_flag {
            play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
            self.first_update_flag = false;
        }
        if self.action != Action::Reappear {
            self.skel.update();
            self.spawn_dot(play);
        }
        if self.actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED != 0 {
            if self.spawn_core(play) {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.invincibility_timer = 30;
                audio_play_actor_sfx2(play, NA_SE_EN_FLAME_DAMAGE);
                enemy_start_finishing_blow(play, &self.actor);
            } else {
                self.actor.flags &= !ACTOR_FLAG_HOOKSHOT_ATTACHED;
            }
        } else if self.action != Action::WaitForCore {
            self.collider_check(play);
        }
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        self.fade();
        match self.action {
            Action::Reappear => self.reappear(play),
            Action::SpinAndGrow => self.spin_and_grow(play),
            Action::JumpToGround => self.jump_to_ground(play),
            Action::Land => self.land(play),
            Action::SpinAndSpawnFire => self.spin_and_spawn_fire(play),
            Action::Run => self.run(play),
            Action::WaitForCore => self.wait_for_core(),
        }
        self.update_effects_dots();
        self.update_effects_flames(play);
        if !matches!(self.action, Action::Reappear | Action::SpinAndGrow | Action::WaitForCore) {
            if self.attack_timer == 0 && self.invincibility_timer == 0 {
                play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            }
            if matches!(self.action, Action::Run | Action::SpinAndSpawnFire) {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }

    /// `EnFd_PostLimbDraw`: where its core and head (its focus) are, dots off its limbs every other
    /// frame, and its collider's spheres.
    fn draw_update(&mut self, play: &mut PlayState) {
        for e in self.effects.iter_mut() {
            e.drawn = e.type_ != FdEffectType::None;
        }
        let Some(skeleton) = self.skeleton.clone().filter(|_| self.dancer_drawn()) else { return };
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        let mut posts = Vec::with_capacity(LIMB_COUNT);
        draw_opa_pose(&skeleton, &self.skel.joint_table, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |limb, m| posts.push((limb, model * m)));
        for (limb, m) in posts {
            let at = m.transform_point3(Vec3::ZERO);
            if limb == 21 {
                self.core_pos = at;
            }
            if limb == 13 {
                self.actor.focus_pos = at;
            }
            if DOT_LIMBS.contains(&limb) && !play.state_frames.is_multiple_of(2) {
                let mut r = || play.rand.zero_one() - 0.5;
                let pos = Vec3::new(at.x + r() * 20.0, at.y + r() * 40.0, at.z + r() * 20.0);
                let accel = Vec3::new(r() * 0.4, (r() * 0.2) + 0.6, r() * 0.4);
                self.spawn_effect(play, FdEffectType::Dot, pos, Vec3::ZERO, accel, 0, 0.006, 0.0);
            }
            self.collider.update_spheres(limb as u8, &m);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.fade_alpha];
        rs.switches = vec![self.dancer_drawn() as u32, (self.invincibility_timer != 0) as u32];
        rs
    }

    /// `EnFd_Draw`: `EnFd_DrawEffectsDots`, `EnFd_DrawEffectsFlames`, then the Dancer, coloured by
    /// its health, its flames scrolling; without its core (limbs 13 and 21) once that's out.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let ([fade_alpha], [drawn, coreless]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        for e in self.effects.iter().filter(|e| e.drawn && e.type_ == FdEffectType::Dot) {
            let m = oot_game::draw::replace_rotation(Mat4::from_translation(e.pos), view.billboard) * Mat4::from_scale(Vec3::new(e.scale, e.scale, 1.0));
            let mut sv = SegmentValues::default();
            sv.prim[SEG_DOT_COLOR as usize] = Some([e.color[0], e.color[1], e.color[2], (e.color[3] as f32 * (fade_alpha / 255.0)) as u8]);
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_DOT)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
        let alpha = ((fade_alpha / 255.0) * 255.0) as u8;
        for e in self.effects.iter().filter(|e| e.drawn && e.type_ == FdEffectType::Flame) {
            draw_dust(view, out, e.pos, e.scale, e.timer, e.initial_timer, [255, 255, 0, alpha], [255, 10, 0, alpha]);
        }
        if *drawn != 0
            && let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton)
        {
            let mut sv = SegmentValues::default();
            sv.read(SEG_COLORS, &colors(self.actor.col_chk_info.health, *fade_alpha as u8));
            sv.read(SEG_SCROLL, &scroll(play.state_frames));
            let bake = if *coreless != 0 { BAKE_CORELESS } else { BAKE };
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: actor_draw_matrix(rs), bones: skeleton.pose(joints), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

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
