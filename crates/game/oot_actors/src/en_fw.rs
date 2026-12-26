//! `En_Fw` (`ovl_En_Fw/z_en_fw.c`): a Flare Dancer's core, the little black fellow a bomb, the
//! hammer or the hookshot gets out of the flames. Never placed: `En_Fd` makes it, its child
//! (`EnFd_SpawnCore`), with an eighth of its health (8, or what the Dancer has over a multiple of
//! 8).
//!
//! - **Out** (`EnFw_Bounce`): it falls and bounces three times (from 8 up, lower each time).
//! - **Running** (`EnFw_Run`) in a circle round the Dancer's own place, the circle growing to 200,
//!   for 300 to 450 frames once it's that wide. Seeing Link in front of it (300, a quarter turn less
//!   10°, nothing between) it skids to a stop (8 frames, dust from its feet), turns round and runs
//!   the other way.
//! - **Hit** (damage table 16) it hops, red, and can't be hit again for 20 frames; the hookshot
//!   pulls it to Link (`ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR`) and it doesn't hop. Out of health it takes
//!   8 of the Dancer's (24): not the last 8, it runs on only to go back at once; the last 8, it
//!   swells for 6 flashes and blows up (an `En_Bom` with no fuse), dropping something and telling the
//!   Dancer it's dead (`params |= 0x4000`).
//! - **Going back** (`EnFw_TurnToParentInitPos`, `EnFw_JumpToParentInitPos`): it turns to the
//!   Dancer's place and jumps to it; landing, it's gone, and the Dancer is told to come back
//!   (`params |= 0x8000`).
//!
//! **Its effects:** its own 20 puffs of dust (`EnFwEffect`), run and drawn by its draw. The dust's
//! draws are here for the Dancer too (its flames are the same lists in other colours).
//!
//! **@bug (game)**, kept: `EnFw_Run`'s first animation (`gFlareDancerCoreInitRunCycleAnim`) is meant
//! to play out, but its test is reversed (`Animation_OnFrame(endFrame) == 0`): it's left at once; its
//! running animation (`gFlareDancerCoreRunCycleAnim`) is the one it jumps back with, and it runs
//! with `gFlareDancerCoreEndRunCycleAnim`.
//!
//! The whole overlay is ported.
//!
//! Params: `params` the way the Dancer ran (`runDir`: 1 or -1); it runs the other way.
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::{Sphere16, vec3f_dist_xyz};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::NA_SE_EN_DODO_M_GND;
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::gbi::setup_dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP_INTERP, ANIMMODE_ONCE_INTERP, Anim, AnimationInfo, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_ATTACHED;
use crate::en_bom::{ACTOR_EN_BOM, EnBom};

/// `ACTOR_EN_FW` (`actor_table.h`: 0x00AB).
pub const ACTOR_EN_FW: i16 = 0x00AB;
/// `OBJECT_FW` (`object_table.h`: 0x009E).
pub const OBJECT: &str = "object_fw";
const SKEL: &str = "gFlareDancerCoreSkel";
/// `SkelAnime_InitFlex`'s 11 joints: the root's position and 10 limbs.
const LIMB_COUNT: usize = 10;

/// `En_Fw_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating, pulled
/// by the hookshot).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_FW,
    name: "En_Fw",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `runDirection = -params`.
pub const RUN_DIR: Field = Field::whole("params", Kind::Named(&[(1, "the Dancer ran with its angle growing"), (-1, "the other way")]), "the way the Dancer ran (En_Fd's runDir)");

/// En_Fw's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[RUN_DIR], flags: &[], todo: false, objects: &[], texts: &[] };

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_STAL_JUMP` (0x386C).
pub const NA_SE_EN_STAL_JUMP: u16 = 0x386C;
/// `NA_SE_EN_FLAME_MAN_RUN` (0x397F).
pub const NA_SE_EN_FLAME_MAN_RUN: u16 = 0x397F;
/// `NA_SE_EN_FLAME_MAN_DAMAGE` (0x3980).
pub const NA_SE_EN_FLAME_MAN_DAMAGE: u16 = 0x3980;
/// `NA_SE_EN_FLAME_MAN_SLIDE` (0x3982).
pub const NA_SE_EN_FLAME_MAN_SLIDE: u16 = 0x3982;
/// `NA_SE_EN_FLAME_MAN_SURP` (0x398B).
pub const NA_SE_EN_FLAME_MAN_SURP: u16 = 0x398B;

/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_10, false)` (`z_en_item00.h`: the table
/// × 16).
const DROP_TABLE_10: i16 = 10 * 16;
/// The Dancer's params the core sets (`z_en_fd.c`'s `FLG_COREDEAD`, `FLG_COREDONE`).
pub const FLG_COREDEAD: i16 = 0x4000;
pub const FLG_COREDONE: i16 = 0x8000u16 as i16;

/// `sJntSphElementsInit`: its body (limb 2), hooked by the hookshot.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 2,
    model_sphere: Sphere16 { center: [1200, 0, 0], radius: 16 },
    scale: 100,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_HIT6, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };

/// `D_80A1FB94`.
const COL_CHK_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 8, cyl_radius: 2, cyl_height: 25, cyl_y_shift: 25, mass: MASS_IMMOVABLE };

/// `DamageTable_Get(0x10)` (`z_collision_btltbls.c`'s `sDamageTablePresets[16]`, "Used by En_Fw").
pub static S_DAMAGE_TABLE_PRESET_16: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(2, 0x0), // Deku stick
        dmg_entry(1, 0x0), // Slingshot
        dmg_entry(2, 0x0), // Explosive
        dmg_entry(1, 0x0), // Boomerang
        dmg_entry(2, 0x0), // Normal arrow
        dmg_entry(2, 0x0), // Hammer swing
        dmg_entry(2, 0x0), // Hookshot
        dmg_entry(1, 0x0), // Kokiri sword
        dmg_entry(2, 0x0), // Master sword
        dmg_entry(4, 0x0), // Giant's Knife
        dmg_entry(4, 0x0), // Fire arrow
        dmg_entry(4, 0x0), // Ice arrow
        dmg_entry(4, 0x0), // Light arrow
        dmg_entry(0, 0x0), // Unk arrow 1
        dmg_entry(0, 0x0), // Unk arrow 2
        dmg_entry(0, 0x0), // Unk arrow 3
        dmg_entry(4, 0x0), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0x0), // Kokiri spin
        dmg_entry(2, 0x0), // Giant spin
        dmg_entry(4, 0x0), // Master spin
        dmg_entry(2, 0x0), // Kokiri jump
        dmg_entry(4, 0x0), // Giant jump
        dmg_entry(8, 0x0), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(0, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `EN_FW_EFFECT_COUNT`.
pub const EN_FW_EFFECT_COUNT: usize = 20;

/// The core's skeleton.
pub const BAKE: &str = "En_Fw/core";
/// `EnFw_DrawEffects`' and `EnFd_DrawEffectsFlames`' `dustTextures`.
pub const DUST_TEXTURES: [&str; 8] = ["gDust8Tex", "gDust7Tex", "gDust6Tex", "gDust5Tex", "gDust4Tex", "gDust3Tex", "gDust2Tex", "gDust1Tex"];
/// The puff's segments: the texture (8, as `gFlareDancerSquareParticleDL` loads it), its setup and
/// colours.
const SEG_DUST_TEX: u8 = 0x08;
const SEG_DUST_SETUP: u8 = 0x0A;
const SEG_DUST_COLOR: u8 = 0x0B;
/// `gDPSetEnvColor(100, 60, 20, 0)`, `gDPSetPrimColor(0, 0, 170, 130, 90, alpha)`.
const DUST_ENV: [u8; 4] = [100, 60, 20, 0];
const DUST_PRIM: [u8; 3] = [170, 130, 90];

/// A puff drawn with `dustTextures[index]`.
pub fn dust_bake_name(index: usize) -> String {
    format!("En_Fw/dust{index}")
}

/// The core, and a puff with each dust texture (`Gfx_SetupDL_25Xlu`, then `SETUPDL_0`, whose modes
/// replace it; `gFlareDancerDL_7928`, its colours, `gFlareDancerSquareParticleDL`).
pub fn bakes() -> Vec<MeshBake> {
    let mut v = vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }];
    let mut setup = setup_dl::setup_dl_0();
    setup.end();
    for (index, tex) in DUST_TEXTURES.iter().enumerate() {
        v.push(MeshBake {
            name: dust_bake_name(index),
            object: OBJECT.into(),
            segments: vec![
                (SEG_DUST_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: (*tex).into() }),
                (SEG_DUST_SETUP, BakeSegment::Commands(setup.0.clone())),
                (SEG_DUST_COLOR, BakeSegment::DynamicColor { env: true, prim: true }),
            ],
            prelude: vec![SEG_DUST_SETUP, SEG_DUST_COLOR],
            body: BakeBody::DLists(vec![(OBJECT.into(), "gFlareDancerDL_7928".into()), (OBJECT.into(), "gFlareDancerSquareParticleDL".into())]),
        });
    }
    v
}

/// One puff facing the camera: the core's dust and the Dancer's flames.
#[allow(clippy::too_many_arguments)]
pub fn draw_dust(view: &ViewInfo, out: &mut DrawOut, pos: Vec3, scale: f32, timer: u8, initial_timer: u8, prim: [u8; 4], env: [u8; 4]) {
    let index = (timer as f32 * (8.0 / initial_timer as f32)) as i32;
    let index = (index.max(0) as usize).min(DUST_TEXTURES.len() - 1);
    let m = oot_game::draw::replace_rotation(Mat4::from_translation(pos), view.billboard) * Mat4::from_scale(Vec3::new(scale, scale, 1.0));
    let mut sv = SegmentValues::default();
    sv.prim[SEG_DUST_COLOR as usize] = Some(prim);
    sv.env[SEG_DUST_COLOR as usize] = Some(env);
    out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(&dust_bake_name(index))), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
}

/// `EnFwEffect` (`z_en_fw.h`): a puff of dust (`type` 1 while it lives; its `color` is never used).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnFwEffect {
    pub type_: u8,
    pub timer: u8,
    pub initial_timer: u8,
    pub scale: f32,
    pub scale_step: f32,
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnFw_Bounce`.
    Bounce,
    /// `EnFw_Run`.
    Run,
    /// `EnFw_TurnToParentInitPos`.
    TurnToParentInitPos,
    /// `EnFw_JumpToParentInitPos`.
    JumpToParentInitPos,
}

/// `EnFwAnimation`: `sAnimationInfo`'s entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnFwAnimation {
    /// `ENFW_ANIM_0`: `gFlareDancerCoreInitRunCycleAnim`.
    Anim0,
    /// `ENFW_ANIM_1`: `gFlareDancerCoreRunCycleAnim`.
    Anim1,
    /// `ENFW_ANIM_2`: `gFlareDancerCoreEndRunCycleAnim`.
    Anim2,
}

pub const INIT_RUN_CYCLE_ANIM: &str = "gFlareDancerCoreInitRunCycleAnim";
pub const RUN_CYCLE_ANIM: &str = "gFlareDancerCoreRunCycleAnim";
pub const END_RUN_CYCLE_ANIM: &str = "gFlareDancerCoreEndRunCycleAnim";

/// `sAnimationInfo`.
fn animation_info(play: &PlayState, which: EnFwAnimation) -> Option<AnimationInfo> {
    let (name, play_speed, mode, morph_frames) = match which {
        EnFwAnimation::Anim0 => (INIT_RUN_CYCLE_ANIM, 0.0, ANIMMODE_ONCE_INTERP, 0.0),
        EnFwAnimation::Anim1 => (RUN_CYCLE_ANIM, 1.0, ANIMMODE_ONCE_INTERP, -8.0),
        EnFwAnimation::Anim2 => (END_RUN_CYCLE_ANIM, 1.0, ANIMMODE_LOOP_INTERP, -8.0),
    };
    let animation: Anim = play.assets.clone()?.animation(OBJECT, name).map_err(|e| log::error!("En_Fw: {e:#}")).ok()?;
    Some(AnimationInfo { animation, play_speed, start_frame: 0.0, frame_count: -1.0, mode, morph_frames })
}

/// `DECR(x)`: down one unless 0; its value.
fn decr(v: &mut i16) -> i16 {
    if *v != 0 {
        *v -= 1;
    }
    *v
}

pub struct EnFw {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub collider: ColliderJntSph,
    /// `bompPos`: its body, where it blows up.
    pub bomp_pos: Vec3,
    pub last_dmg_hook: bool,
    pub run_direction: i16,
    pub bounce_cnt: i16,
    pub damage_timer: i16,
    pub explosion_timer: i16,
    pub slide_timer: i16,
    pub slide_sfx_timer: i16,
    pub return_to_parent_timer: i16,
    pub turn_around: bool,
    pub run_radius: f32,
    pub effects: [EnFwEffect; EN_FW_EFFECT_COUNT],
}

impl EnFw {
    /// `EnFw_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Fw: {e:#}")).ok());
        let mut skel = SkelAnimeStd::init_flex(LIMB_COUNT, None);
        if let Some(i) = animation_info(play, EnFwAnimation::Anim0) {
            skel.change_by_info(&i);
        }
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 20.0);
        let collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        actor.col_chk_info.set_info2(Some(&S_DAMAGE_TABLE_PRESET_16), &COL_CHK_INIT);
        actor.scale = Vec3::splat(0.01);
        let run_direction = RUN_DIR.get(actor.params).wrapping_neg();
        actor.gravity = -1.0;
        Box::new(EnFw {
            actor,
            skel,
            skeleton,
            action: Action::Bounce,
            collider,
            bomp_pos: Vec3::ZERO,
            last_dmg_hook: false,
            run_direction,
            bounce_cnt: 0,
            damage_timer: 0,
            explosion_timer: 0,
            slide_timer: 0,
            slide_sfx_timer: 0,
            return_to_parent_timer: 0,
            turn_around: false,
            run_radius: 0.0,
            effects: [EnFwEffect::default(); EN_FW_EFFECT_COUNT],
        })
    }

    fn change_anim(&mut self, play: &PlayState, which: EnFwAnimation) {
        if let Some(i) = animation_info(play, which) {
            self.skel.change_by_info(&i);
        }
    }

    /// The Dancer (`actor.parent`, there as long as its core is).
    fn parent<'a>(&self, play: &'a PlayState) -> Option<&'a Actor> {
        self.actor.parent.and_then(|h| play.actors.actor(h))
    }
    fn parent_mut<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut Actor> {
        self.actor.parent.and_then(|h| play.actors.actor_mut(h))
    }
    /// `actor.parent->home.pos`.
    fn parent_home(&self, play: &PlayState) -> Vec3 {
        self.parent(play).map(|p| p.home_pos).unwrap_or(self.actor.home_pos)
    }

    /// `EnFw_DoBounce`: on the ground, the next bounce, lower than the last; true as it lands.
    fn do_bounce(&mut self, play: &mut PlayState, total_bounces: i16, y_velocity: f32) -> bool {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 || self.actor.velocity.y > 0.0 {
            return false;
        }
        audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
        self.bounce_cnt -= 1;
        if self.bounce_cnt <= 0 {
            if self.bounce_cnt == 0 {
                self.actor.velocity.y = 0.0;
                return true;
            }
            self.bounce_cnt = total_bounces;
        }
        self.actor.velocity.y = y_velocity;
        self.actor.velocity.y *= self.bounce_cnt as f32 / total_bounces as f32;
        true
    }

    /// `EnFw_PlayerInRange`.
    fn player_in_range(&self, play: &PlayState) -> bool {
        if self.actor.xz_dist_to_player > 300.0 {
            return false;
        }
        let yaw = (self.actor.yaw_towards_player as f32 - self.actor.shape_rot.y as f32) as i32 as i16;
        if (yaw as i32).abs() > 0x1C70 {
            return false;
        }
        let Some(player) = play.player.and_then(|h| play.actors.actor(h)) else { return false };
        play.col.entity_line_test(self.actor.world_pos, player.world_pos, true, false, false, true).is_none()
    }

    /// `EnFw_GetPosAdjAroundCircle`: the way to about 30° on round the circle (x and z).
    fn pos_adj_around_circle(&self, play: &PlayState, radius: f32, dir: i16) -> Vec3 {
        let home = self.parent_home(play);
        let angle = vec3f_yaw(home, self.actor.world_pos).wrapping_add(dir.wrapping_mul(0x1554));
        Vec3::new((sin_s(angle) * radius) + home.x - self.actor.world_pos.x, 0.0, (cos_s(angle) * radius) + home.z - self.actor.world_pos.z)
    }

    /// `EnFw_CheckCollider`: a hit; out of health, 8 off the Dancer's, and back to it.
    fn check_collider(&mut self, play: &mut PlayState) -> bool {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return false;
        }
        self.last_dmg_hook = self.collider.elements[0].info.ac_hit_elem.is_some_and(|h| h.at_dmg_info.dmg_flags & DMG_HOOKSHOT != 0);
        self.collider.base.ac_flags &= !AC_HIT;
        if self.actor.apply_damage() == 0 {
            if self.parent(play).is_some_and(|p| p.col_chk_info.health <= 8) {
                enemy_start_finishing_blow(play, &self.actor);
                if let Some(p) = self.parent_mut(play) {
                    p.col_chk_info.health = 0;
                }
            } else if let Some(p) = self.parent_mut(play) {
                p.col_chk_info.health -= 8;
            }
            self.return_to_parent_timer = 0;
        }
        true
    }

    /// `EnFw_SpawnDust`: `dust_cnt + 1` puffs round it at `radius`, from a random angle.
    #[allow(clippy::too_many_arguments)]
    fn spawn_dust(&mut self, play: &mut PlayState, timer: u8, scale: f32, scale_step: f32, dust_cnt: i32, radius: f32, xz_accel: f32, y_accel: f32) {
        let mut pos = self.actor.world_pos;
        pos.y = self.actor.floor_height + 2.0;
        let mut angle = ((play.rand.zero_one() - 0.5) * 65536.0) as i32 as i16;
        for _ in 0..=dust_cnt {
            let x = (play.rand.zero_one() - 0.5) * xz_accel;
            let z = (play.rand.zero_one() - 0.5) * xz_accel;
            pos.x = (sin_s(angle) * radius) + self.actor.world_pos.x;
            pos.z = (cos_s(angle) * radius) + self.actor.world_pos.z;
            self.spawn_effect_dust(pos, Vec3::ZERO, Vec3::new(x, y_accel, z), timer, scale, scale_step);
            angle = angle.wrapping_add((0x10000 / dust_cnt) as i16);
        }
    }

    /// `EnFw_Bounce`.
    fn bounce(&mut self, play: &mut PlayState) {
        if self.do_bounce(play, 3, 8.0) && self.bounce_cnt == 0 {
            self.return_to_parent_timer = play.rand.s16_offset(300, 150);
            self.action = Action::Run;
        }
    }

    /// `EnFw_Run`.
    fn run(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.skel.play_speed, 1.0, 0.1, 1.0, 0.0);
        if self.skel.is(INIT_RUN_CYCLE_ANIM) {
            // @bug (game): the test reversed: left on the first frame, not the last.
            if !self.skel.on_frame(self.skel.end_frame) {
                let parent_pos = self.parent(play).map(|p| p.world_pos).unwrap_or(self.actor.world_pos);
                self.run_radius = vec3f_dist_xyz(self.actor.world_pos, parent_pos);
                self.change_anim(play, EnFwAnimation::Anim2);
            }
            return;
        }

        if self.damage_timer == 0 && self.explosion_timer == 0 && self.check_collider(play) {
            audio_play_actor_sfx2(play, NA_SE_EN_FLAME_MAN_DAMAGE);
            if self.parent(play).is_some_and(|p| p.col_chk_info.health > 0) {
                if !self.last_dmg_hook {
                    self.actor.velocity.y = 6.0;
                }
                self.damage_timer = 20;
            } else {
                self.explosion_timer = 6;
            }
            self.actor.speed_xz = 0.0;
        }

        if self.explosion_timer != 0 {
            self.explode(play);
            return;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 || self.actor.velocity.y > 0.0 {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 200, COLORFILTER_BUFFLAG_OPA, self.damage_timer as u16);
            return;
        }
        decr(&mut self.damage_timer);
        if (200.0 - self.run_radius) < 0.9 && decr(&mut self.return_to_parent_timer) == 0 {
            self.actor.speed_xz = 0.0;
            self.action = Action::TurnToParentInitPos;
            return;
        }

        // Run outwards until the radius of the run circle is 200.
        smooth_step_to_f(&mut self.run_radius, 200.0, 0.3, 100.0, 0.0);

        if self.turn_around {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.1, 1.0, 0.0);
            let target = (self.actor.world_rot.y ^ i16::MIN) as f32;
            let mut facing_dir = self.actor.shape_rot.y as f32;
            let left = smooth_step_to_f(&mut facing_dir, target, 0.1, 10000.0, 0.0);
            self.actor.shape_rot.y = facing_dir as i32 as i16;
            if left > 0x1554 as f32 {
                return;
            }
            self.turn_around = false;
        } else {
            let adj = self.pos_adj_around_circle(play, self.run_radius, self.run_direction);
            smooth_step_to_s(&mut self.actor.shape_rot.y, rad_to_binang_trunc(f_atan2f(adj.x, adj.z)), 4, 0xFA0, 1);
        }

        self.actor.world_rot = self.actor.shape_rot;

        if self.slide_timer == 0 && self.player_in_range(play) {
            audio_play_actor_sfx2(play, NA_SE_EN_FLAME_MAN_SURP);
            self.slide_sfx_timer = 8;
            self.slide_timer = 8;
        }

        if self.slide_timer != 0 {
            if decr(&mut self.slide_sfx_timer) == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_FLAME_MAN_SLIDE);
                self.slide_sfx_timer = 4;
            }
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.1, 1.0, 0.0);
            self.skel.play_speed = 0.0;
            let y_accel = ((play.rand.zero_one() - 0.5) * 0.2) + 0.3;
            self.spawn_dust(play, 8, 0.16, 0.2, 3, 8.0, 20.0, y_accel);
            self.slide_timer -= 1;
            if self.slide_timer == 0 {
                self.turn_around = true;
                self.run_direction = -self.run_direction;
            }
        } else {
            smooth_step_to_f(&mut self.actor.speed_xz, 6.0, 0.1, 1.0, 0.0);
            let cur_frame = self.skel.cur_frame as i32;
            if cur_frame == 1 || cur_frame == 4 {
                audio_play_actor_sfx2(play, NA_SE_EN_FLAME_MAN_RUN);
                self.spawn_dust(play, 8, 0.16, 0.1, 1, 0.0, 20.0, 0.0);
            }
        }
    }

    /// `EnFw_Run` with `explosionTimer` running: it swells, flashing for 6, 5, 4.. frames, and blows
    /// up.
    fn explode(&mut self, play: &mut PlayState) {
        self.skel.play_speed = 0.0;
        smooth_step_to_f(&mut self.actor.scale.x, 0.024999999, 0.08, 0.6, 0.0);
        self.actor.scale = Vec3::splat(self.actor.scale.x);
        if self.actor.color_filter_timer == 0 {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 200, COLORFILTER_BUFFLAG_OPA, self.explosion_timer as u16);
            self.explosion_timer -= 1;
        }
        if self.explosion_timer == 0 {
            if let Ok(h) = play.actor_spawn(ACTOR_EN_BOM, self.bomp_pos, [0, 0, 0x600], 0)
                && let Some(bomb) = play.actors.downcast_mut::<EnBom>(h)
            {
                bomb.timer = 0;
            }
            if let Some(p) = self.parent_mut(play) {
                p.params |= FLG_COREDEAD; // schema: the Dancer's params, its internal flag.
            }
            crate::en_item00::item_drop_collectible_random(play, None, self.actor.world_pos, DROP_TABLE_10);
            self.actor.kill();
        }
    }

    /// `EnFw_TurnToParentInitPos`.
    fn turn_to_parent_init_pos(&mut self, play: &mut PlayState) {
        let angle = vec3f_yaw(self.actor.world_pos, self.parent_home(play));
        smooth_step_to_s(&mut self.actor.shape_rot.y, angle, 4, 0xFA0, 1);
        if (angle as i32 - self.actor.shape_rot.y as i32).abs() < 0x65 {
            self.actor.world_rot = self.actor.shape_rot;
            self.actor.velocity.y = 14.0;
            self.actor.home_pos = self.actor.world_pos;
            audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
            self.change_anim(play, EnFwAnimation::Anim1);
            self.action = Action::JumpToParentInitPos;
        }
    }

    /// `EnFw_JumpToParentInitPos`.
    fn jump_to_parent_init_pos(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && self.actor.velocity.y <= 0.0 {
            if let Some(p) = self.parent_mut(play) {
                p.params |= FLG_COREDONE; // schema: the Dancer's params, its internal flag.
            }
            self.actor.kill();
        } else {
            let home = self.parent_home(play);
            smooth_step_to_f(&mut self.actor.world_pos.x, home.x, 0.6, 8.0, 0.0);
            smooth_step_to_f(&mut self.actor.world_pos.z, home.z, 0.6, 8.0, 0.0);
        }
    }

    /// `EnFw_SpawnEffectDust`: the first free puff.
    fn spawn_effect_dust(&mut self, pos: Vec3, velocity: Vec3, accel: Vec3, initial_timer: u8, scale: f32, scale_step: f32) {
        if let Some(e) = self.effects.iter_mut().find(|e| e.type_ != 1) {
            *e = EnFwEffect { type_: 1, timer: initial_timer, initial_timer, scale, scale_step, pos, velocity, accel };
        }
    }

    /// `EnFw_UpdateEffects` (from `EnFw_Draw`).
    fn update_effects(&mut self, play: &mut PlayState) {
        for e in self.effects.iter_mut().filter(|e| e.type_ != 0) {
            e.timer = e.timer.wrapping_sub(1);
            if e.timer == 0 {
                e.type_ = 0;
            }
            e.accel.x = (play.rand.zero_one() * 0.4) - 0.2;
            e.accel.z = (play.rand.zero_one() * 0.4) - 0.2;
            e.pos += e.velocity;
            e.velocity += e.accel;
            e.scale += e.scale_step;
        }
    }

    /// The Dancer it came out of.
    pub fn dancer(&self) -> Option<ActorHandle> {
        self.actor.parent
    }
}

impl ActorImpl for EnFw {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnFw_Update`: still while the hookshot has it.
    fn update(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED != 0 {
            return;
        }
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 10.0, 20.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        match self.action {
            Action::Bounce => self.bounce(play),
            Action::Run => self.run(play),
            Action::TurnToParentInitPos => self.turn_to_parent_init_pos(play),
            Action::JumpToParentInitPos => self.jump_to_parent_init_pos(play),
        }
        if self.damage_timer == 0 && self.explosion_timer == 0 && self.action == Action::Run {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `EnFw_Draw`'s changes to the actor: `EnFw_UpdateEffects`, and `EnFw_PostLimbDraw`'s: where
    /// its body and head (its focus) are, and its collider's sphere.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.update_effects(play);
        let Some(skeleton) = self.skeleton.clone() else { return };
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        let (bomp_pos, focus, collider) = (&mut self.bomp_pos, &mut self.actor.focus_pos, &mut self.collider);
        draw_opa_pose(
            &skeleton,
            &self.skel.joint_table,
            |_, _, _| LimbDraw::Default(Mat4::IDENTITY),
            |limb, m| {
                let m = model * m;
                if limb == 2 {
                    *bomp_pos = m.transform_point3(Vec3::ZERO);
                }
                if limb == 3 {
                    *focus = m.transform_point3(Vec3::ZERO);
                }
                collider.update_spheres(limb as u8, &m);
            },
        );
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnFw_Draw`: `EnFw_DrawEffects`, then the core.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        for e in self.effects.iter().filter(|e| e.type_ != 0) {
            let alpha = (e.timer as f32 * (255.0 / e.initial_timer as f32)) as i32 as u8;
            draw_dust(view, out, e.pos, e.scale, e.timer, e.initial_timer, [DUST_PRIM[0], DUST_PRIM[1], DUST_PRIM[2], alpha], DUST_ENV);
        }
        if let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) {
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: skeleton.pose(joints), params: Default::default() });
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
