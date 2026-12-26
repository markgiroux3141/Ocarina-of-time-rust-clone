//! `En_Dh` (`ovl_En_Dh/z_en_dh.c`): Dead Hand, the mini-boss buried among its own hands (`En_Dha`,
//! `en_dha.rs`), its body white and bloodstained.
//!
//! The original places one in the Bottom of the Well's room 4 (`HAKAdanCH`) and one in the Shadow
//! Temple's room 4 (`HAKAdan`), each with its hands round it (four, and six).
//!
//! - **Underground** (`EnDh_Wait`): 150 under the floor at a random place within 300 of its own each
//!   way, not targetable, its mark in the ground seen only through the Lens of Truth
//!   (`ACTOR_FLAG_REACT_TO_LENS`, `Actor_DrawAll`'s rule). What brings it up is its own
//!   `params`, which its hands write (`en_dha.rs`): one has Link by the head
//!   (`ENDH_START_ATTACK_GRAB`), or four are cut down (`ENDH_HANDS_KILLED_4`); or a blast on the spot
//!   (`ENDH_START_ATTACK_BOMB`). It rises over 36 frames in a wave of earth (`object_dh_DL_007FC0`,
//!   300 across, 55 high) and fragments, turning to Link, whose Z-target it takes
//!   (`Player_SetAutoLockOnActor`, but for the bomb's).
//! - **Walking** at Link at 1 for up to 300 frames (`EnDh_Walk`); within 100 and facing him
//!   (60 degrees) it bends its neck down (`EnDh_Attack`) and **bites**: its head's sphere hurts for 8
//!   from the bite's frame 4; the bite over, it bends down and bites again, or puts its head up. Its
//!   300 frames over, it digs itself in again (`EnDh_Burrow`: the wave's cylinder, up to 180 round,
//!   hurts for 4) and comes up somewhere else once called again.
//! - **Only its head** can be hurt (`COL_MATERIAL_HIT6`), so only while it's down, by a stick, a sword
//!   or the hammer's jump (`D_809EC620`); in its flinch (`EnDh_Damage`) only by the next slash of a
//!   combo (Player's `unk_845`, not the number it was hit at). Its health is 20 against a child, 14
//!   against an adult; passing under 15, 9 and 3 it turns from Link and walks off for 70 frames
//!   (`EnDh_Retreat`, unhurt meanwhile), then digs itself in.
//! - **Dead** (`EnDh_Death`), it falls, lies writhing 150 frames, sinks and fades over 51, and is
//!   gone; its params 10 (`ENDH_DEATH`) take its hands with it. It drops from table 9.
//! - The mini-boss's music from the wait's animation's frame 5 (`func_800F5ACC`), off as it dies.
//!
//! The whole overlay is ported.
//!
//! **@bug (game)**: the bite's answers to a shield and to a hit (put its head up; throw Link back 8
//! along its facing, 8 up) are asked right after the lines that write `atFlags` anew, so they only
//! come in frames 0 to 3 of a second bite, whose head still hurts from the first: else a blocked bite
//! plays to its end, and Link takes only what 8 damage does to him.
//!
//! Params: `params` isn't read from the placement (init writes `ENDH_WAIT_UNDERGROUND`): it's what the
//! hands tell it, as above.
//! Flags: none (the rooms' own doors and chests wait for the room's enemies, `Flags_GetClear`).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::{Cylinder16, Sphere16};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{sin_s, smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, ActorProfile, actor_get_collided_explosive, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2, math_cos_f, math_sin_f,
};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::en_bigokuta::NA_BGM_MINI_BOSS;
use crate::en_dodongo::NA_SE_EN_RIZA_DOWN;
use crate::player::{Player, player_set_auto_lock_on_actor};

/// `ACTOR_EN_DH` (`actor_table.h`: 0x00A4).
pub const ACTOR_EN_DH: i16 = 0x00A4;
/// `OBJECT_DH`.
pub const OBJECT: &str = "object_dh";
/// Its skeleton (`object_dh.xml`).
pub const SKEL: &str = "object_dh_Skel_007E88";
/// The wave of earth.
const DIRT_WAVE_DL: &str = "object_dh_DL_007FC0";

/// `ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER` (`actor.h`: 1 << 10).
const ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER: u32 = 1 << 10;

/// `En_Dh_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updated, the
/// hookshot pulling Link to it).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_DH,
    name: "En_Dh",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The placement's params: written over.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read: init writes 0, then its hands write what they have done");

/// En_Dh's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x062F).cond("C-Up while it's targeted").note("Navi: Dead Hand: its head"),
    ],
};

/// `EnDhParams`.
pub const ENDH_HANDS_KILLED_4: i16 = -4;
pub const ENDH_WAIT_UNDERGROUND: i16 = 0;
pub const ENDH_START_ATTACK_GRAB: i16 = 1;
pub const ENDH_START_ATTACK_BOMB: i16 = 5;
pub const ENDH_DEATH: i16 = 10;

/// `NAVI_ENEMY_DEAD_HAND` (`actor.h`: 0x2F).
pub const NAVI_ENEMY_DEAD_HAND: u8 = 0x2F;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_9, false)`.
const DROP_TABLE_9: i16 = 9 * 16;
/// `60 * 0x10000 / 360`: 60 degrees, `Actor_IsFacingPlayer`'s.
const DEG_60: i32 = 60 * 0x10000 / 360;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_DEADHAND_BITE` (0x3900).
pub const NA_SE_EN_DEADHAND_BITE: u16 = 0x3900;
/// `NA_SE_EN_DEADHAND_WALK` (0x3901).
pub const NA_SE_EN_DEADHAND_WALK: u16 = 0x3901;
/// `NA_SE_EN_DEADHAND_LAUGH` (0x39A7).
pub const NA_SE_EN_DEADHAND_LAUGH: u16 = 0x39A7;
/// `NA_SE_EN_DEADHAND_HIDE` (0x39A8).
pub const NA_SE_EN_DEADHAND_HIDE: u16 = 0x39A8;
/// `NA_SE_EN_DEADHAND_DAMAGE` (0x39A9).
pub const NA_SE_EN_DEADHAND_DAMAGE: u16 = 0x39A9;
/// `NA_SE_EN_DEADHAND_DEAD` (0x39AB).
pub const NA_SE_EN_DEADHAND_DEAD: u16 = 0x39AB;

/// `sCylinderInit`: 35 by 70, hard, hit only by blasts; the burrow's wave hurts through it.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_HIT0,
        at_flags: AT_NONE,
        ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0008, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 35, height: 70, y_shift: 0, pos: [0; 3] },
};

/// `sJntSphElementsInit`: its head, 20 round.
const JNT_SPH_ELEMENTS_INIT: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON | OCELEM_UNK3,
    },
    limb: 1,
    model_sphere: Sphere16 { center: [0; 3], radius: 20 },
    scale: 100,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_HIT6,
    at_flags: AT_NONE,
    ac_flags: AC_ON | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_JNTSPH,
};

/// `D_809EC620` (`En_Dha`'s `sDamageTable` is the same): sticks, swords and the hammer's jump, all
/// with reaction 0xF; nothing else does anything.
pub static D_809EC620: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(2, 0xF), // Deku stick
        dmg_entry(0, 0x0), // Slingshot
        dmg_entry(0, 0x0), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(0, 0x0), // Normal arrow
        dmg_entry(0, 0x0), // Hammer swing
        dmg_entry(0, 0x0), // Hookshot
        dmg_entry(2, 0xF), // Kokiri sword
        dmg_entry(2, 0xF), // Master sword
        dmg_entry(4, 0xF), // Giant's Knife
        dmg_entry(0, 0x0), // Fire arrow
        dmg_entry(0, 0x0), // Ice arrow
        dmg_entry(0, 0x0), // Light arrow
        dmg_entry(0, 0x0), // Unk arrow 1
        dmg_entry(0, 0x0), // Unk arrow 2
        dmg_entry(0, 0x0), // Unk arrow 3
        dmg_entry(0, 0x0), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(2, 0xF), // Kokiri spin
        dmg_entry(4, 0xF), // Giant spin
        dmg_entry(2, 0xF), // Master spin
        dmg_entry(4, 0xF), // Kokiri jump
        dmg_entry(8, 0xF), // Giant jump
        dmg_entry(4, 0xF), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0xF), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// The body, solid and fading; the wave.
pub const BAKE_OPA: &str = "En_Dh/opa";
pub const BAKE_XLU: &str = "En_Dh/xlu";
pub const BAKE_DIRT_WAVE: &str = "En_Dh/dirt_wave";

/// The draw's segment 8 (the setup list, or the wave's scroll), and the bakes' segment holding the
/// colours set before the lists.
const SEG_SETUP: u8 = 0x08;
const SEG_SCROLL: u8 = 0x08;
const SEG_COLOR: u8 = 0x0E;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, (frames * -3) % 0x80, 0, 0x20, 0x40, 1, (frames * -10) %
/// 0x80, (frames * -20) % 0x100, 0x20, 0x40)` (`play->state.frames`, a `u32`).
fn dirt_wave_scroll(frames: u32) -> Vec<(u32, u32)> {
    let m = |k: i32, n: u32| frames.wrapping_mul(k as u32) % n;
    gfx_two_tex_scroll(0, m(-3, 0x80), 0, 0x20, 0x40, 1, m(-10, 0x80), m(-20, 0x100), 0x20, 0x40)
}

/// `gDPSetEnvColor(85, 55, 0, 130)`, `gDPSetPrimColor(0x80, 0x80, 0, 0, 0, alpha)`.
fn dirt_wave_colors(alpha: u8) -> Vec<(u32, u32)> {
    vec![(0xFB00_0000, 0x5537_0082), (0xFA00_8080, alpha as u32), (0xDF00_0000, 0)]
}

pub fn bakes() -> Vec<MeshBake> {
    let body = |name: &str, xlu: bool| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: vec![
            // ACTOR_SETUP_OPA_DL (just the end), gActorSetupXluDL.
            (SEG_SETUP, BakeSegment::Commands(if xlu { crate::demo_sa::actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
            (SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: false }),
        ],
        prelude: vec![SEG_COLOR],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    };
    vec![
        body(BAKE_OPA, false),
        body(BAKE_XLU, true),
        MeshBake {
            name: BAKE_DIRT_WAVE.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_COLOR, BakeSegment::Dynamic(dirt_wave_colors(255))), (SEG_SCROLL, BakeSegment::Dynamic(dirt_wave_scroll(0)))],
            prelude: vec![SEG_COLOR],
            body: BakeBody::DLists(vec![(OBJECT.into(), DIRT_WAVE_DL.into())]),
        },
    ]
}

/// `actionFunc` (and `curAction`, `EnDhAction`, which says the same).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Retreat,
    Burrow,
    Walk,
    Attack,
    Death,
    Damage,
}

/// The animations it plays (`object_dh.xml`'s names).
struct Anims {
    /// `_005880`: walking off.
    retreat: Anim,
    /// `_003A8C`: walking (and underground).
    walk: Anim,
    /// `_004658`: the neck down, or, backwards, up.
    neck: Anim,
    /// `_001A3C`: the bite.
    bite: Anim,
    /// `_002148`: digging in.
    burrow: Anim,
    /// `_003D6C`: the flinch.
    damage: Anim,
    /// `_0032BC`: falling dead.
    death: Anim,
    /// `_00375C`: dead, writhing.
    dead: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Dh: {e:#}")).ok();
        Some(Anims {
            retreat: get("object_dh_Anim_005880")?,
            walk: get("object_dh_Anim_003A8C")?,
            neck: get("object_dh_Anim_004658")?,
            bite: get("object_dh_Anim_001A3C")?,
            burrow: get("object_dh_Anim_002148")?,
            damage: get("object_dh_Anim_003D6C")?,
            death: get("object_dh_Anim_0032BC")?,
            dead: get("object_dh_Anim_00375C")?,
        })
    }
}

/// The colliders' ids.
const COL_BODY: u8 = 0;
const COL_HEAD: u8 = 1;

pub struct EnDh {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    pub action: Action,
    /// `actionState`: the action's step.
    pub action_state: u8,
    /// `retreat`: hurt enough to walk off (and unhurt till it's dug in).
    pub retreat: u8,
    /// `drawDirtWave`.
    pub draw_dirt_wave: u8,
    /// `unk_258`: Player's combo count (`unk_845`) at the last blow; 255 for none.
    pub unk_258: u8,
    pub alpha: u8,
    pub timer: i16,
    pub dirt_wave_phase: i16,
    /// `collider1`: the body.
    pub collider1: ColliderCylinder,
    /// `colliderJntSph`: the head.
    pub collider_jnt_sph: ColliderJntSph,
    pub head_pos: Vec3,
    pub dirt_wave_spread: f32,
    pub dirt_wave_height: f32,
    pub dirt_wave_alpha: f32,
}

/// Player's `unk_844` (a slash's frames) and `unk_845` (the combo's count).
fn player_combo(play: &PlayState) -> (i8, i8) {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).map_or((0, 0), |p| (p.unk_844, p.unk_845))
}

impl EnDh {
    /// `Animation_Change(anim, speed, start, end, mode, morph)`; `end` `None` its last frame.
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, end: Option<f32>, mode: u8, morph: f32) {
        if let Some(a) = self.anims.as_ref().map(|a| f(a).clone()) {
            let end = end.unwrap_or_else(|| a.last_frame());
            self.skel.change(a, speed, start, end, mode, morph);
        }
    }

    /// `Animation_GetLastFrame`.
    fn last_frame(&self, f: impl Fn(&Anims) -> &Anim) -> f32 {
        self.anims.as_ref().map_or(0.0, |a| f(a).last_frame())
    }

    /// `Actor_IsFacingPlayer(&this->actor, 60 degrees)`.
    fn is_facing_player(&self) -> bool {
        (self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32).abs() < DEG_60
    }

    /// `EnDh_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_DEAD_HAND;
        actor.target_arrow_offset = 2000.0;
        actor.scale = Vec3::splat(0.01);
        actor.gravity = -3.5;
        actor.col_chk_info.damage_table = Some(&D_809EC620);
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 64.0);
        actor.params = ENDH_WAIT_UNDERGROUND;
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.health = if play.save.adult { 14 } else { 20 };
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Dh: {e:#}")).ok());
        let anims = Anims::load(play);
        let mut this = EnDh {
            // SkelAnime_InitFlex(.., object_dh_Skel_007E88, object_dh_Anim_005880, .., 16).
            skel: SkelAnimeStd::init_flex(skeleton.as_ref().map_or(15, |s| s.limbs.len()), anims.as_ref().map(|a| a.retreat.clone())),
            skeleton,
            anims,
            action: Action::Wait,
            action_state: 0,
            retreat: 0,
            draw_dirt_wave: 0,
            unk_258: 255,
            alpha: 255,
            timer: 0,
            dirt_wave_phase: 0,
            collider1: ColliderCylinder::new(&CYLINDER_INIT),
            collider_jnt_sph: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS_INIT),
            head_pos: Vec3::ZERO,
            dirt_wave_spread: 0.0,
            dirt_wave_height: 0.0,
            dirt_wave_alpha: 0.0,
            actor,
        };
        this.setup_wait(play);
        Box::new(this)
    }

    /// `EnDh_SpawnDebris`: a fragment `spread` out on the floor round `spawn_pos`.
    fn spawn_debris(&self, play: &mut PlayState, spawn_pos: Vec3, spread: f32, arg4: i16, accel_xz: f32, scale: f32) {
        let spread_angle = (play.rand.zero_one() - 0.5) * 6.28;
        let pos = Vec3::new(math_sin_f(spread_angle) * spread + spawn_pos.x, self.actor.floor_height, math_cos_f(spread_angle) * spread + spawn_pos.z);
        let accel_x = (play.rand.zero_one() - 0.5) * accel_xz;
        let accel_z = (play.rand.zero_one() - 0.5) * accel_xz;
        let vel_y = 8.0 + (play.rand.zero_one() - 0.5) * 4.0;
        let scale_mod = play.rand.zero_one() * 5.0 + 12.0;
        play.with_ss(|s| s.hahen_spawn(pos, Vec3::new(0.0, vel_y, 0.0), Vec3::new(accel_x, -1.5, accel_z), arg4, (scale_mod * scale) as i16, -1, 10, None));
    }

    /// The head's sphere stops hurting (`atFlags = atElemFlags = AT_NONE`, its damage 0).
    fn head_at_off(&mut self) {
        let c = &mut self.collider_jnt_sph;
        c.base.at_flags = AT_NONE;
        let e = &mut c.elements[0].info;
        e.at_elem_flags = ATELEM_NONE;
        e.at_dmg_info.dmg_flags = 0;
        e.at_dmg_info.damage = 0;
    }

    /// `EnDh_SetupWait`: 150 under the floor, somewhere within 300 of its place each way.
    fn setup_wait(&mut self, play: &mut PlayState) {
        self.change(|a| &a.walk, 1.0, 0.0, None, ANIMMODE_LOOP, 0.0);
        self.actor.world_pos.x = play.rand.centered_float(600.0) + self.actor.home_pos.x;
        self.actor.world_pos.z = play.rand.centered_float(600.0) + self.actor.home_pos.z;
        // (The renderer: there at once.)
        self.actor.teleported = true;
        self.actor.shape_y_offset = -15000.0;
        self.actor.speed_xz = 0.0;
        self.dirt_wave_spread = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        self.actor.params = ENDH_WAIT_UNDERGROUND;
        self.action_state = 0;
        self.dirt_wave_phase = 0;
        self.action = Action::Wait;
    }

    /// The wave of earth's frame, `step` on in its half turn and `spread_step` wider, and its
    /// fragment.
    fn dirt_wave(&mut self, play: &mut PlayState, step: i16, spread_step: f32) {
        self.dirt_wave_phase = self.dirt_wave_phase.wrapping_add(step);
        smooth_step_to_f(&mut self.dirt_wave_spread, 300.0, 1.0, spread_step, 0.0);
        self.dirt_wave_height = sin_s(self.dirt_wave_phase) * 55.0;
        self.dirt_wave_alpha = (sin_s(self.dirt_wave_phase) * 255.0) as i16 as f32;
        self.spawn_debris(play, self.actor.world_pos, self.dirt_wave_spread, 4, 2.05, 1.2);
    }

    /// `EnDh_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        if self.skel.cur_frame as i32 == 5 {
            play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
        }
        if actor_get_collided_explosive(play, &mut self.collider1.base).is_some() {
            self.actor.params = ENDH_START_ATTACK_BOMB;
        }
        // schema: written by its hands and itself, never the placement's
        let called = self.actor.params;
        if called >= ENDH_START_ATTACK_GRAB || called <= ENDH_HANDS_KILLED_4 {
            match self.action_state {
                0 | 1 => {
                    if self.action_state == 0 {
                        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                        self.actor.shape_rot.y = self.actor.yaw_towards_player;
                        self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
                        self.action_state += 1;
                        self.draw_dirt_wave = self.draw_dirt_wave.wrapping_add(1);
                        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_HIDE);
                    }
                    self.dirt_wave(play, 0x3A7, 5.0);
                    if self.actor.shape_y_offset == 0.0 {
                        self.draw_dirt_wave = 0;
                        self.action_state += 1;
                    } else if self.dirt_wave_phase > 0x12C0 {
                        self.actor.shape_y_offset += 500.0;
                    }
                }
                2 => self.setup_walk(),
                _ => {}
            }
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0x7D0, 0);
            self.skel.update();
            if called != ENDH_START_ATTACK_BOMB
                && let Some(me) = play.cur_actor
            {
                player_set_auto_lock_on_actor(play, me);
            }
        }
    }

    /// `EnDh_SetupWalk`: at 1, for 300 frames.
    fn setup_walk(&mut self) {
        let end = self.last_frame(|a| &a.walk) - 3.0;
        self.change(|a| &a.walk, 1.0, 0.0, Some(end), ANIMMODE_LOOP, -6.0);
        self.timer = 300;
        self.actor.speed_xz = 1.0;
        self.action = Action::Walk;
    }

    /// `EnDh_Walk`.
    fn walk(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0xFA, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.skel.update();
        if self.skel.cur_frame as i32 % 8 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_WALK);
        }
        if play.gameplay_frames & 0x5F == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_LAUGH);
        }
        if self.actor.xz_dist_to_player <= 100.0 {
            self.actor.speed_xz = 0.0;
            if self.is_facing_player() {
                self.setup_attack();
            }
        } else {
            self.timer -= 1;
            if self.timer == 0 {
                self.setup_burrow(play);
            }
        }
    }

    /// `EnDh_SetupRetreat`: 70 frames.
    fn setup_retreat(&mut self) {
        self.change(|a| &a.retreat, 1.0, 0.0, None, ANIMMODE_LOOP, -4.0);
        self.timer = 70;
        self.actor.speed_xz = 1.0;
        self.action = Action::Retreat;
    }

    /// `EnDh_Retreat`: away from Link.
    fn do_retreat(&mut self, play: &mut PlayState) {
        self.timer -= 1;
        if self.timer == 0 {
            self.retreat = 0;
            self.setup_burrow(play);
        } else {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player.wrapping_add(i16::MIN), 1, 0xBB8, 0);
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.skel.update();
    }

    /// `EnDh_SetupAttack`: the neck down.
    fn setup_attack(&mut self) {
        self.change(|a| &a.neck, 1.0, 0.0, None, ANIMMODE_ONCE, -6.0);
        self.timer = 0;
        self.action_state = 0;
        self.actor.speed_xz = 0.0;
        self.action = Action::Attack;
    }

    /// `EnDh_Attack`: `action_state` 0 the neck going down, 1 it's down, 2 the bite, 3 the bite over
    /// (or blocked), 4 the neck going up, 5 it's up.
    fn attack(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.action_state += 1;
        } else if self.actor.xz_dist_to_player > 100.0 || !self.is_facing_player() {
            let cur = self.skel.cur_frame;
            self.change(|a| &a.neck, -1.0, cur, Some(0.0), ANIMMODE_ONCE, -4.0);
            self.action_state = 4;
            self.head_at_off();
        }
        match self.action_state {
            0 | 1 => {
                if self.action_state == 1 {
                    self.change(|a| &a.bite, 1.0, 0.0, None, ANIMMODE_ONCE, 0.0);
                    self.action_state += 1;
                    audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_BITE);
                }
                smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 1, 0x5DC, 0);
            }
            2 => {
                if self.skel.cur_frame >= 4.0 {
                    let c = &mut self.collider_jnt_sph;
                    c.base.at_flags = AT_ON | AT_TYPE_ENEMY;
                    let e = &mut c.elements[0].info;
                    // (The same number: AT_ON | AT_TYPE_ENEMY.)
                    e.at_elem_flags = ATELEM_ON | ATELEM_SFX_WOOD;
                    e.at_dmg_info.dmg_flags = DMG_DEFAULT;
                    e.at_dmg_info.damage = 8;
                }
                // @bug (game): from frame 4 the lines above have just written atFlags, without
                // AT_HIT and AT_BOUNCED (the module's docs).
                if self.collider_jnt_sph.base.at_flags & AT_BOUNCED != 0 {
                    self.collider_jnt_sph.base.at_flags &= !(AT_HIT | AT_BOUNCED);
                    self.head_at_off();
                    self.action_state += 1;
                } else if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
                    self.collider_jnt_sph.base.at_flags &= !AT_HIT;
                    actor_set_player_knockback_large_no_damage(play, 8.0, self.actor.shape_rot.y, 8.0);
                }
            }
            3 => {
                if self.actor.xz_dist_to_player <= 100.0 && self.is_facing_player() {
                    self.change(|a| &a.neck, 1.0, 20.0, None, ANIMMODE_ONCE, -6.0);
                    self.action_state = 0;
                } else {
                    let last = self.last_frame(|a| &a.neck);
                    self.change(|a| &a.neck, -1.0, last, Some(0.0), ANIMMODE_ONCE, -4.0);
                    self.action_state += 1;
                    self.head_at_off();
                }
            }
            5 => self.setup_walk(),
            _ => {}
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
    }

    /// `EnDh_SetupBurrow`.
    fn setup_burrow(&mut self, play: &mut PlayState) {
        self.change(|a| &a.burrow, 1.0, 0.0, None, ANIMMODE_ONCE, -6.0);
        self.actor.speed_xz = 0.0;
        self.dirt_wave_spread = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.dirt_wave_phase = 0;
        self.action_state = 0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_HIDE);
        self.action = Action::Burrow;
    }

    /// `EnDh_Burrow`: the wave hurting for 4, its cylinder 0.6 of it.
    fn burrow(&mut self, play: &mut PlayState) {
        match self.action_state {
            0 | 1 => {
                if self.action_state == 0 {
                    self.action_state += 1;
                    self.draw_dirt_wave = self.draw_dirt_wave.wrapping_add(1);
                    let c = &mut self.collider1;
                    c.base.at_flags = AT_ON | AT_TYPE_ENEMY;
                    c.info.at_elem_flags = ATELEM_ON | ATELEM_SFX_WOOD;
                    c.info.at_dmg_info.dmg_flags = DMG_DEFAULT;
                    c.info.at_dmg_info.damage = 4;
                }
                self.dirt_wave(play, 0x47E, 8.0);
                self.collider1.dim.radius = (self.dirt_wave_spread * 0.6) as i16;
                if self.skel.update() {
                    self.action_state += 1;
                }
            }
            2 => {
                self.draw_dirt_wave = 0;
                let c = &mut self.collider1;
                c.dim.radius = 35;
                c.base.at_flags = AT_NONE;
                c.info.at_elem_flags = ATELEM_NONE;
                c.info.at_dmg_info.dmg_flags = 0;
                c.info.at_dmg_info.damage = 0;
                self.setup_wait(play);
            }
            _ => {}
        }
    }

    /// `EnDh_SetupDamage`: back at 1, slowing.
    fn setup_damage(&mut self, play: &mut PlayState) {
        self.change(|a| &a.damage, 1.0, 0.0, None, ANIMMODE_ONCE, -6.0);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.actor.speed_xz = -1.0;
        }
        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_DAMAGE);
        self.action = Action::Damage;
    }

    /// `EnDh_Damage`.
    fn damage(&mut self) {
        if self.actor.speed_xz < 0.0 {
            self.actor.speed_xz += 0.15;
        }
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        if self.skel.update() {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            if self.retreat != 0 {
                self.setup_retreat();
            } else if self.actor.xz_dist_to_player <= 105.0 && self.is_facing_player() {
                self.setup_attack();
                self.change(|a| &a.neck, 1.0, 20.0, None, ANIMMODE_ONCE, -6.0);
            } else {
                self.setup_walk();
            }
            self.unk_258 = 255;
        }
    }

    /// `EnDh_SetupDeath`.
    fn setup_death(&mut self, play: &mut PlayState) {
        self.change(|a| &a.death, 1.0, 0.0, None, ANIMMODE_ONCE, -1.0);
        self.timer = 300;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.speed_xz = 0.0;
        play.audio.func_800f5b58();
        self.actor.params = ENDH_DEATH;
        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_DEAD);
        self.action = Action::Death;
    }

    /// `EnDh_Death`.
    fn death(&mut self, play: &mut PlayState) {
        if self.skel.update() || self.timer != 300 {
            if self.timer == 300 {
                self.change(|a| &a.dead, 1.0, 0.0, None, ANIMMODE_LOOP, 0.0);
            }
            self.timer -= 1;
            if self.timer < 150 {
                if self.alpha != 0 {
                    self.actor.scale.y -= 0.000075;
                    self.alpha = self.alpha.wrapping_sub(5);
                    self.actor.shape_shadow_alpha = self.alpha;
                } else {
                    self.actor.kill();
                }
            }
        } else {
            let frame = self.skel.cur_frame as i32;
            if frame == 53 || frame == 56 || frame == 61 {
                audio_play_actor_sfx2(play, NA_SE_EN_RIZA_DOWN);
            }
            if frame == 61 {
                // Actor_ChangeCategory: the room's enemies are counted without it from here.
                self.actor.category = ACTORCAT_PROP;
                if let Some(me) = play.cur_actor {
                    play.actors.change_category(me, ACTORCAT_PROP);
                }
            }
        }
    }

    /// `EnDh_CollisionCheck`: a blow on the head.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.collider_jnt_sph.base.ac_flags & AC_HIT == 0 || self.retreat != 0 {
            return;
        }
        self.collider_jnt_sph.base.ac_flags &= !AC_HIT;
        let reaction = self.actor.col_chk_info.damage_reaction;
        if reaction == 0 || reaction == 6 {
            return;
        }
        self.head_at_off();
        let (unk_844, unk_845) = player_combo(play);
        if unk_844 != 0 {
            self.unk_258 = unk_845 as u8;
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        let last_health = self.actor.col_chk_info.health;
        if self.actor.apply_damage() == 0 {
            self.setup_death(play);
            let pos = self.actor.world_pos;
            crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_9);
        } else {
            let health = self.actor.col_chk_info.health;
            if [15, 9, 3].into_iter().any(|h| last_health >= h && health < h) {
                self.retreat += 1;
            }
            self.setup_damage(play);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Retreat => self.do_retreat(play),
            Action::Burrow => self.burrow(play),
            Action::Walk => self.walk(play),
            Action::Attack => self.attack(play),
            Action::Death => self.death(play),
            Action::Damage => self.damage(),
        }
    }
}

impl ActorImpl for EnDh {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnDh_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collision_check(play);
        self.run_action(play);
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
        self.actor.update_bg_check_info(&play.col, 20.0, 45.0, 45.0, flags);
        self.actor.focus_pos = self.head_pos;
        self.collider1.update(&self.actor);
        if self.actor.col_chk_info.health > 0 {
            if self.action == Action::Wait {
                play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.collider1);
            } else {
                play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.collider1);
            }
            let (unk_844, unk_845) = player_combo(play);
            if (self.action != Action::Damage && self.actor.shape_y_offset == 0.0) || (unk_844 != 0 && unk_845 as i32 != self.unk_258 as i32) {
                play.collision_check_set_ac(&self.actor, COL_HEAD, &mut self.collider_jnt_sph);
                play.collision_check_set_at(&self.actor, COL_HEAD, &mut self.collider_jnt_sph);
                play.collision_check_set_at(&self.actor, COL_BODY, &mut self.collider1);
            }
        } else {
            play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.collider1);
            play.collision_check_set_oc(&self.actor, COL_HEAD, &mut self.collider_jnt_sph);
        }
    }

    /// `EnDh_PostLimbDraw` (solid only: fading, `EnDh_Draw` passes none): the head's place, 2000
    /// along and 1000 up limb 13, and its sphere there.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.alpha != 255 {
            return;
        }
        let Some(skeleton) = &self.skeleton else { return };
        let bones = skeleton.pose_override(&self.skel.joint_table, |_, _, _| Mat4::IDENTITY);
        let head_offset = Vec3::new(2000.0, 1000.0, 0.0);
        let Some(&limb_13) = bones.get(12) else { return };
        let m = actor_draw_matrix(&RenderState::of(&self.actor)) * limb_13;
        self.head_pos = m.transform_point3(head_offset);
        self.collider_jnt_sph.update_spheres(1, &(m * Mat4::from_translation(head_offset)));
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.dirt_wave_spread, self.dirt_wave_height, self.dirt_wave_alpha];
        rs.switches = vec![self.alpha as u32, self.draw_dirt_wave as u32];
        rs
    }

    /// `EnDh_Draw`: the body (solid, or fading in the translucent list), then the wave, on the
    /// ground over it.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let ([spread, height, wave_alpha], [alpha, wave]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        let model = actor_draw_matrix(rs);
        let bones = skeleton.pose_override(&joints.rot, |_, _, _| Mat4::IDENTITY);
        let mut sv = SegmentValues::default();
        sv.env[SEG_COLOR as usize] = Some([0, 0, 0, *alpha as u8]);
        let opaque = *alpha == 255;
        let mesh = MeshKey::named(keys::bake(if opaque { BAKE_OPA } else { BAKE_XLU }));
        let cmd = DrawCmd { mesh, transform: model, bones, params: DrawParams { segments: Some(sv), ..Default::default() } };
        if opaque {
            out.opa.push(cmd);
        } else {
            out.xlu.push(cmd);
        }
        if *wave != 0 {
            let mut sv = SegmentValues::default();
            // (u32)alpha & 0xFF.
            sv.read(SEG_COLOR, &dirt_wave_colors(*wave_alpha as i32 as u8));
            sv.read(SEG_SCROLL, &dirt_wave_scroll(play.state_frames));
            let transform = model * Mat4::from_translation(Vec3::new(0.0, -rs.y_offset, 0.0)) * Mat4::from_scale(Vec3::new(spread * 0.01, height * 0.01, spread * 0.01));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_DIRT_WAVE)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

    /// `EnDh_Destroy`: the mini-boss's music off (`func_800F5B58`).
    fn destroy(&mut self, play: &mut PlayState) {
        play.audio.func_800f5b58();
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.collider1)),
            COL_HEAD => Some(ColliderMut::JntSph(&mut self.collider_jnt_sph)),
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
