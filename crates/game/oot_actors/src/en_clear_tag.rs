//! `En_Clear_Tag` (`ovl_En_Clear_Tag/z_en_clear_tag.c`): an Arwing of Star Fox 64, left in the game by
//! its makers, and the lasers it fires. It flies from one spot in the air to another; when its lock-on
//! timer has run out it flies at Link for up to 300 frames, firing three times in four on every fourth
//! frame it's on course, and breaks off within 150 of him. Three hits bring it down: it falls burning and blows up
//! on the floor or a wall, in a flash, a ball of smoke and fifteen bouncing bits that trail fire.
//!
//! The cutscene Arwing (params 0) starts by rolling towards (0, 300, 0) for 70 frames, with a camera
//! circling it for 100. Only the plain one (params 1) flies about Link: the cutscene one's spots are
//! about the scene's origin, wherever Link is.
//!
//! **The effects are the overlay's**, drawn and updated by one Arwing: the first made since the overlay
//! was loaded (`drawMode`). The others share the array, and go at once when they crash; if the first is
//! gone before them, their fires and bits stay unseen.
//!
//! **@bug (game)**: the ground flash's and the shadow's tilt takes each of the floor's slopes times the
//! floor's `normal.y` (`atan2(-z * y, 1)`) where it should divide by it: too small a tilt on a steep one.
//!
//! Placed nowhere. Only `z_actor.c`'s debug register (`KREG(0) == -100`) and a branch of Player's that
//! can't be reached spawn it, so nothing of the game calls it here. The whole overlay is ported; the
//! prints are left out.
//!
//! **Params**: `kind` (the whole params): 0 the Arwing with its cutscene, 1 the Arwing about Link, 100
//! a laser (the Arwing's own to fire). Any other value: an Arwing about the scene's origin, with no
//! cutscene.
//! **Flags**: none.

use std::f32::consts::PI;

use eng_collision::math3d::Cylinder16;
use eng_math::{approach_f, approach_s, approach_zero_f, binang_to_rad, cos_s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EN_DODO_K_BREATH, NA_SE_EN_FANTOM_THUNDER_GND, NA_SE_IT_BOMB_EXPLOSION, NA_SE_IT_SWORD_REFLECT_MG, SFX_FLAG, SfxPos};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT, f_atan2f};
use oot_game::collision_check::*;
use oot_game::draw::replace_rotation;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;
use crate::boss_tw_draw::{Tint, cmd};

/// `ACTOR_EN_CLEAR_TAG` (`actor_table.h`: 0x013B).
pub const ACTOR_EN_CLEAR_TAG: i16 = 0x013B;
/// The overlay's own file: its models.
const OVERLAY: &str = "ovl_En_Clear_Tag";

/// `En_Clear_Tag_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_CLEAR_TAG,
    name: "En_Clear_Tag",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `EnClearTagType`.
pub const CLEAR_TAG_CUTSCENE_ARWING: i16 = 0;
pub const CLEAR_TAG_ARWING: i16 = 1;
pub const CLEAR_TAG_LASER: i16 = 100;

/// The whole params: which.
pub const KIND: Field = Field::whole("kind", Kind::Named(&[(0, "Arwing with its cutscene"), (1, "Arwing about Link"), (100, "laser (the Arwing's)")]), "which (any other value: an Arwing about the scene's origin)");

/// En_Clear_Tag's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };

/// `EnClearTagTimer`: the Arwing's three, and the laser's.
pub const TIMER_ARWING_UPDATE_STATE: usize = 0;
pub const TIMER_ARWING_ENTER_LOCKED_ON: usize = 1;
pub const TIMER_ARWING_UPDATE_BG_INFO: usize = 2;
pub const TIMER_LASER_DEATH: usize = 0;

/// `CLEAR_TAG_EFFECT_COUNT`.
pub const EFFECT_COUNT: usize = 100;

const fn cylinder(col_type: u8) -> ColliderCylinderInit {
    ColliderCylinderInit {
        base: ColliderInit { col_type, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFDF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_ON,
        },
        dim: Cylinder16 { radius: 15, height: 30, y_shift: 10, pos: [0, 0, 0] },
    }
}

/// `sArwingCylinderInit`, `sLaserCylinderInit`.
const ARWING_CYLINDER_INIT: ColliderCylinderInit = cylinder(COL_MATERIAL_HIT3);
const LASER_CYLINDER_INIT: ColliderCylinderInit = cylinder(COL_MATERIAL_METAL);

const BAKE_ARWING: &str = "En_Clear_Tag/arwing";
const BAKE_LASER: &str = "En_Clear_Tag/laser";
const BAKE_BACKFIRE: &str = "En_Clear_Tag/backfire";
const BAKE_SHADOW: &str = "En_Clear_Tag/shadow";
const BAKE_DEBRIS: &str = "En_Clear_Tag/debris";
const BAKE_FLASH_GROUND: &str = "En_Clear_Tag/flash_ground";
const BAKE_FIRE: &str = "En_Clear_Tag/fire";
const BAKE_FLASH: &str = "En_Clear_Tag/flash";

/// The draw's prim and env colours' segments (`boss_tw_draw::cmd`'s).
const SEG_PRIM: u8 = 0x0E;
const SEG_ENV: u8 = 0x0F;

/// The overlay's models, their colours the draw's.
pub fn bakes() -> Vec<MeshBake> {
    let prim = || (SEG_PRIM, BakeSegment::Dynamic(vec![(0xFA00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    let env = || (SEG_ENV, BakeSegment::Dynamic(vec![(0xFB00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    let own = |s: &str| (OVERLAY.to_string(), s.to_string());
    let call = |s: u8| (SEGMENT_CALL.to_string(), format!("{s:x}"));
    let mesh = |name: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>, body: Vec<(String, String)>| MeshBake {
        name: name.into(),
        object: "gameplay_keep".into(),
        segments,
        prelude,
        body: BakeBody::DLists(body),
    };
    let tinted = |name: &str, dl: &str| mesh(name, vec![prim(), env()], vec![SEG_PRIM, SEG_ENV], vec![own(dl)]);
    vec![
        mesh(BAKE_ARWING, vec![prim()], vec![SEG_PRIM], vec![own("gArwingDL")]),
        mesh(BAKE_LASER, vec![prim()], vec![SEG_PRIM], vec![own("gArwingLaserDL")]),
        tinted(BAKE_BACKFIRE, "gArwingBackfireDL"),
        mesh(BAKE_SHADOW, vec![prim()], vec![SEG_PRIM], vec![own("gArwingShadowDL")]),
        mesh(BAKE_DEBRIS, vec![], vec![], vec![own("gArwingDebrisEffectMaterialDL"), own("gArwingDebrisEffectDL")]),
        tinted(BAKE_FLASH_GROUND, "gArwingFlashEffectGroundDL"),
        mesh(
            BAKE_FIRE,
            vec![prim(), env(), (8, BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, 0, 32, 32)))],
            vec![],
            vec![own("gArwingFireEffectMaterialDL"), call(SEG_ENV), call(SEG_PRIM), own("gArwingFireEffectDL")],
        ),
        tinted(BAKE_FLASH, "gArwingFlashEffectDL"),
    ]
}

/// `EnClearTagState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Flying,
    TargetLocked,
    Demo,
    Crashing,
    Laser,
}

/// `EnClearTagDrawMode`: `Arwing` without the effects, `All` with them, `Effect` them alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawMode {
    Arwing,
    All,
    Effect,
}

/// `EnClearTagCutsceneMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutsceneMode {
    None,
    Setup,
    Play,
}

/// `EnClearTagEffectType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EffectType {
    #[default]
    Available,
    Debris,
    Fire,
    Smoke,
    Flash,
}

/// `EnClearTagEffect`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Effect {
    pub ty: EffectType,
    pub random: i16,
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    /// Red, green, blue, alpha.
    pub prim: [f32; 4],
    pub env: [f32; 3],
    pub scale: f32,
    pub max_scale: f32,
    pub bounces: i16,
    pub timer: i16,
    pub floor_height: f32,
    /// `floorTangent.x`, `.z`.
    pub floor_tangent: [f32; 2],
    pub rotation_y: f32,
    pub rotation_x: f32,
}

/// The overlay's statics: `sIsEffectsInitialized`, `sEffects` (`play->specialEffects`).
#[derive(Debug, Default)]
pub struct Statics {
    pub effects_initialized: bool,
    pub effects: Vec<Effect>,
}

fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_EN_CLEAR_TAG)
}

/// `Actor_FreeOverlay` (`z_actor.c`, from `Actor_Delete`): with the last one gone the overlay unloads
/// (`ACTOROVL_ALLOC_NORMAL`), and its statics come back with the next load.
fn actor_free_overlay(play: &mut PlayState) {
    let others = play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_CLEAR_TAG));
    if !others {
        play.overlay_statics.remove(&ACTOR_EN_CLEAR_TAG);
    }
}

/// The first free effect.
fn free_effect(play: &mut PlayState) -> Option<usize> {
    statics(play).effects.iter().position(|e| e.ty == EffectType::Available)
}

/// `EnClearTag_CreateDebrisEffect`.
fn create_debris_effect(play: &mut PlayState, position: Vec3, velocity: Vec3, acceleration: Vec3, scale: f32, floor_height: f32) {
    let Some(i) = free_effect(play) else { return };
    let rotation_y = play.rand.zero_float(PI * 2.0);
    let rotation_x = play.rand.zero_float(PI * 2.0);
    let random = play.rand.zero_float(10.0) as i32 as i16;
    let e = &mut statics(play).effects[i];
    e.ty = EffectType::Debris;
    e.position = position;
    e.velocity = velocity;
    e.acceleration = acceleration;
    e.scale = scale;
    e.rotation_y = rotation_y;
    e.rotation_x = rotation_x;
    e.timer = 0;
    e.bounces = 0;
    e.floor_height = floor_height;
    e.random = random;
}

/// `EnClearTag_CreateFireEffect`.
fn create_fire_effect(play: &mut PlayState, pos: Vec3, scale: f32) {
    let Some(i) = free_effect(play) else { return };
    let random = play.rand.zero_float(100.0) as i32 as i16;
    let e = &mut statics(play).effects[i];
    e.random = random;
    e.ty = EffectType::Fire;
    e.position = pos;
    e.velocity = Vec3::ZERO;
    e.acceleration = Vec3::new(0.0, 0.15, 0.0);
    e.scale = scale;
    e.prim[3] = 200.0;
}

/// `EnClearTag_CreateSmokeEffect`.
fn create_smoke_effect(play: &mut PlayState, position: Vec3, scale: f32) {
    let Some(i) = free_effect(play) else { return };
    let random = play.rand.zero_float(100.0) as i32 as i16;
    let e = &mut statics(play).effects[i];
    e.random = random;
    e.ty = EffectType::Smoke;
    e.position = position;
    e.velocity = Vec3::ZERO;
    e.acceleration = Vec3::ZERO;
    e.scale = scale;
    e.max_scale = scale * 2.0;
    e.prim = [200.0, 20.0, 0.0, 255.0];
    e.env = [255.0, 215.0, 255.0];
}

/// `EnClearTag_CreateFlashEffect`.
fn create_flash_effect(play: &mut PlayState, position: Vec3, scale: f32, floor_height: f32, floor_tangent: [f32; 2]) {
    let Some(i) = free_effect(play) else { return };
    let e = &mut statics(play).effects[i];
    e.ty = EffectType::Flash;
    e.position = position;
    e.velocity = Vec3::ZERO;
    e.acceleration = Vec3::ZERO;
    e.scale = 0.0;
    e.max_scale = scale * 2.0;
    e.floor_height = floor_height;
    e.floor_tangent = floor_tangent;
    e.prim[3] = 180.0;
}

/// `EnClearTag_UpdateEffects`. A fire a bit leaves in a later slot is updated in the same frame.
fn update_effects(play: &mut PlayState) {
    for i in 0..statics(play).effects.len() {
        let mut e = statics(play).effects[i];
        if e.ty == EffectType::Available {
            continue;
        }
        e.random = e.random.wrapping_add(1);
        let original_y = e.position.y;
        e.position += e.velocity;
        e.velocity += e.acceleration;
        match e.ty {
            EffectType::Debris => {
                if e.velocity.y < -5.0 {
                    e.velocity.y = -5.0;
                }
                if e.velocity.y < 0.0 && play.col.sph_vs_first_poly(e.position + Vec3::Y * 5.0, 11.0) {
                    e.position.y = original_y;
                    if e.bounces <= 0 {
                        e.bounces += 1;
                        e.velocity.y *= -0.5;
                        e.timer = play.rand.zero_float(20.0) as i32 as i16 + 25;
                    } else {
                        e.velocity = Vec3::ZERO;
                        e.acceleration.y = 0.0;
                    }
                }
                if e.acceleration.y != 0.0 {
                    e.rotation_y += 0.5;
                    e.rotation_x += 0.35;
                }
                if e.timer == 1 {
                    e.ty = EffectType::Available;
                }
                if e.random >= 3 {
                    e.random = 0;
                    // A bit whose timer has just run out leaves its last fire in its own slot (or
                    // one before it), which goes on below as that fire.
                    statics(play).effects[i] = e;
                    create_fire_effect(play, e.position, e.scale * 8.0);
                    e = statics(play).effects[i];
                }
            }
            EffectType::Fire => {
                approach_zero_f(&mut e.prim[3], 1.0, 15.0);
                if e.prim[3] <= 0.0 {
                    e.ty = EffectType::Available;
                }
            }
            EffectType::Smoke => {
                approach_zero_f(&mut e.prim[0], 1.0, 20.0);
                approach_zero_f(&mut e.prim[1], 1.0, 2.0);
                approach_zero_f(&mut e.env[0], 1.0, 25.5);
                approach_zero_f(&mut e.env[1], 1.0, 21.5);
                approach_zero_f(&mut e.env[2], 1.0, 25.5);
                approach_f(&mut e.scale, e.max_scale, 0.05, 0.1);
                if e.prim[0] == 0.0 {
                    approach_zero_f(&mut e.prim[3], 1.0, 3.0);
                    if e.prim[3] <= 0.0 {
                        e.ty = EffectType::Available;
                    }
                }
            }
            EffectType::Flash => {
                approach_f(&mut e.scale, e.max_scale, 1.0, 3.0);
                approach_zero_f(&mut e.prim[3], 1.0, 10.0);
                if e.prim[3] <= 0.0 {
                    e.ty = EffectType::Available;
                }
            }
            EffectType::Available => {}
        }
        if e.timer != 0 {
            e.timer -= 1;
        }
        statics(play).effects[i] = e;
    }
}

/// `(s8)f` in a colour command.
fn s8_color(f: f32) -> u8 {
    f as i32 as u8
}

/// `EnClearTag_DrawEffects`: the bits, the flashes' ground, the smoke, the fires, the flashes.
fn draw_effects(effects: &[Effect], view: &ViewInfo, out: &mut DrawOut) {
    let of = |ty: EffectType| effects.iter().filter(move |e| e.ty == ty);
    for e in of(EffectType::Debris) {
        let m = Mat4::from_translation(e.position) * Mat4::from_scale(Vec3::splat(e.scale)) * Mat4::from_rotation_y(e.rotation_y) * Mat4::from_rotation_x(e.rotation_x);
        out.opa.push(cmd(BAKE_DEBRIS, m, Tint::default(), &[]));
    }
    let flash = |e: &Effect| Tint { prim: [255, 255, 200, s8_color(e.prim[3])], env: Some([255, 255, 200, 0]) };
    for e in of(EffectType::Flash) {
        let m = Mat4::from_translation(Vec3::new(e.position.x, e.floor_height, e.position.z))
            * Mat4::from_rotation_x(e.floor_tangent[0])
            * Mat4::from_rotation_z(e.floor_tangent[1])
            * Mat4::from_scale(Vec3::new(e.scale + e.scale, 1.0, e.scale * 2.0));
        out.xlu.push(cmd(BAKE_FLASH_GROUND, m, flash(e), &[]));
    }
    // Matrix_ReplaceRotation(&play->billboardMtxF) and the scale.
    let facing = |e: &Effect| replace_rotation(Mat4::from_translation(e.position), view.billboard) * Mat4::from_scale(Vec3::new(e.scale, e.scale, 1.0));
    for e in of(EffectType::Smoke) {
        let scroll = gfx_two_tex_scroll(0, 0, (e.random as i32 * -5) as u32, 32, 64, 1, 0, 0, 32, 32);
        let tint = Tint { prim: e.prim.map(s8_color), env: Some([s8_color(e.env[0]), s8_color(e.env[1]), s8_color(e.env[2]), 128]) };
        out.xlu.push(cmd(BAKE_FIRE, facing(e) * Mat4::from_translation(Vec3::new(0.0, 20.0, 0.0)), tint, &[(8, scroll)]));
    }
    for e in of(EffectType::Fire) {
        let scroll = gfx_two_tex_scroll(0, 0, ((e.random as i32 * -15) & 0xFF) as u32, 32, 64, 1, 0, 0, 32, 32);
        let tint = Tint { prim: [200, 20, 0, s8_color(e.prim[3])], env: Some([255, 215, 255, 128]) };
        out.xlu.push(cmd(BAKE_FIRE, facing(e), tint, &[(8, scroll)]));
    }
    for e in of(EffectType::Flash) {
        out.xlu.push(cmd(BAKE_FLASH, facing(e), flash(e), &[]));
    }
}

pub struct EnClearTag {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub state: State,
    pub draw_mode: DrawMode,
    pub frame_counter: u8,
    pub timers: [i16; 3],
    pub should_shoot_laser: bool,
    pub should_explode: bool,
    pub crashing_timer: i16,
    pub death_timer: i16,
    /// The turn's steps (`.x` and `.y` always the same), and the bank's.
    pub target_direction: Vec3,
    pub target_position: Vec3,
    /// Knocked off its course by a hit.
    pub acceleration: Vec3,
    pub roll: f32,
    /// `floorTangent.x`, `.z`.
    pub floor_tangent: [f32; 2],
    pub cutscene_mode: CutsceneMode,
    pub cutscene_timer: i16,
    /// `SUB_CAM_ID_DONE` (0): none.
    pub sub_cam_id: i16,
    pub sub_cam_eye: Vec3,
    pub sub_cam_at: Vec3,
}

impl EnClearTag {
    /// `EnClearTag_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnClearTag {
            actor,
            collider: ColliderCylinder::new(&ARWING_CYLINDER_INIT),
            state: State::Flying,
            draw_mode: DrawMode::Arwing,
            frame_counter: 0,
            timers: [0; 3],
            should_shoot_laser: false,
            should_explode: false,
            crashing_timer: 0,
            death_timer: 0,
            target_direction: Vec3::ZERO,
            target_position: Vec3::ZERO,
            acceleration: Vec3::ZERO,
            roll: 0.0,
            floor_tangent: [0.0; 2],
            cutscene_mode: CutsceneMode::None,
            cutscene_timer: 0,
            sub_cam_id: 0,
            sub_cam_eye: Vec3::ZERO,
            sub_cam_at: Vec3::ZERO,
        };
        let kind = KIND.get(this.actor.params) as i16;
        if kind == CLEAR_TAG_LASER {
            this.state = State::Laser;
            this.timers[TIMER_LASER_DEATH] = 70;
            this.actor.speed_xz = 35.0;
            this.actor.update_velocity_xyz();
            this.actor.update_pos();
            this.actor.scale = Vec3::new(0.4, 0.4, 2.0);
            this.actor.speed_xz = 70.0;
            this.actor.shape_rot.x = this.actor.shape_rot.x.wrapping_neg();
            this.actor.update_velocity_xyz();
            this.collider = ColliderCylinder::new(&LASER_CYLINDER_INIT);
            // Actor_PlaySfx at its projectedPos, all zero at init (Actor_Spawn zeroes the actor):
            // the middle of the screen.
            play.audio.play_sfx_at_pos(SfxPos::Default, NA_SE_IT_SWORD_REFLECT_MG);
        } else {
            this.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            // ATTENTION_RANGE_5.
            this.actor.target_mode = 5;
            this.actor.col_chk_info.health = 3;
            if kind == CLEAR_TAG_CUTSCENE_ARWING {
                this.timers[TIMER_ARWING_UPDATE_STATE] = 70;
                this.timers[TIMER_ARWING_ENTER_LOCKED_ON] = 250;
                this.state = State::Demo;
                this.actor.world_rot.x = 0x4000;
                this.cutscene_mode = CutsceneMode::Setup;
                this.cutscene_timer = 100;
                this.timers[TIMER_ARWING_UPDATE_BG_INFO] = 20;
            }
            let s = statics(play);
            if !s.effects_initialized {
                s.effects_initialized = true;
                s.effects = vec![Effect::default(); EFFECT_COUNT];
                this.draw_mode = DrawMode::All;
            }
        }
        Box::new(this)
    }

    /// `EnClearTag_CalculateFloorTangent`.
    fn calculate_floor_tangent(&mut self, play: &PlayState) {
        if let Some(poly) = self.actor.floor_poly {
            let [x, y, z] = play.col.poly(poly).normal.map(|n| n as f32 * (1.0 / 32767.0));
            // @bug (game): times y, not over it.
            self.floor_tangent = [-f_atan2f(-z * y, 1.0), f_atan2f(-x * y, 1.0)];
        }
    }

    /// The update's flying states (`CLEAR_TAG_STATE_DEMO`, `_TARGET_LOCKED`, `_FLYING`), up to the crash's.
    fn fly(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            self.crashing_timer = 20;
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 5);
            self.acceleration.x = play.rand.centered_float(15.0);
            self.acceleration.y = play.rand.centered_float(15.0);
            self.acceleration.z = play.rand.centered_float(15.0);
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_THUNDER_GND);
            self.actor.col_chk_info.health = self.actor.col_chk_info.health.wrapping_sub(1);
            if self.actor.col_chk_info.health as i8 <= 0 {
                self.state = State::Crashing;
                self.actor.velocity.y = 0.0;
                return;
            }
        }
        self.actor.scale = Vec3::splat(0.2);
        self.actor.speed_xz = 7.0;
        let (link, link_yaw) = play.player.and_then(|h| play.actors.actor(h)).map(|p| (p.world_pos, p.shape_rot.y)).unwrap_or_default();

        if self.timers[TIMER_ARWING_UPDATE_STATE] == 0 {
            if self.timers[TIMER_ARWING_ENTER_LOCKED_ON] == 0 {
                self.state = State::TargetLocked;
                self.timers[TIMER_ARWING_UPDATE_STATE] = 300;
            } else {
                self.state = State::Flying;
                self.timers[TIMER_ARWING_UPDATE_STATE] = play.rand.zero_float(50.0) as i32 as i16 + 20;
                if KIND.get(self.actor.params) as i16 == CLEAR_TAG_ARWING {
                    let circle_x = sin_s(link_yaw) * 400.0;
                    let circle_z = cos_s(link_yaw) * 400.0;
                    self.target_position.x = play.rand.centered_float(700.0) + (link.x + circle_x);
                    self.target_position.y = play.rand.zero_float(200.0) + link.y + 150.0;
                    self.target_position.z = play.rand.centered_float(700.0) + (link.z + circle_z);
                } else {
                    self.target_position.x = play.rand.centered_float(700.0);
                    self.target_position.y = play.rand.zero_float(200.0) + 150.0;
                    self.target_position.z = play.rand.centered_float(700.0);
                }
            }
            self.target_direction = Vec3::ZERO;
        }

        let mut rotation_scale = 10;
        let mut x_rotation_target = 0x800 as f32;
        let mut lose_target_lock_distance = 100.0;
        if self.state == State::TargetLocked {
            self.target_position = link + Vec3::Y * 40.0;
            rotation_scale = 7;
            x_rotation_target = 0x1000 as f32;
            lose_target_lock_distance = 150.0;
        } else if self.state == State::Demo {
            // Do a barrel roll!
            self.roll += 0.5;
            if self.roll > PI * 2.0 {
                self.roll -= PI * 2.0;
            }
            self.target_position = Vec3::new(0.0, 300.0, 0.0);
        }
        if self.state != State::Demo {
            approach_zero_f(&mut self.roll, 0.1, 0.2);
        }

        let to = self.target_position - self.actor.world_pos;
        if (to.x * to.x + to.y * to.y + to.z * to.z).sqrt() < lose_target_lock_distance {
            self.timers[TIMER_ARWING_UPDATE_STATE] = 0;
            if self.state == State::TargetLocked {
                self.timers[TIMER_ARWING_ENTER_LOCKED_ON] = play.rand.zero_float(100.0) as i32 as i16 + 100;
            }
            self.state = State::Flying;
        }

        let target_y = rad_to_binang_trunc(f_atan2f(to.x, to.z));
        let mut target_x = rad_to_binang_trunc(f_atan2f(to.y, (to.x * to.x + to.z * to.z).sqrt()));
        if target_x < 0 && self.actor.world_pos.y < self.actor.floor_height + 20.0 {
            target_x = 0;
        }
        approach_s(&mut self.actor.world_rot.x, target_x, rotation_scale, self.target_direction.x as i32 as i16);
        let turn = smooth_step_to_s(&mut self.actor.world_rot.y, target_y, rotation_scale, self.target_direction.y as i32 as i16, 0);
        approach_f(&mut self.target_direction.x, x_rotation_target, 1.0, 0x100 as f32);
        self.target_direction.y = self.target_direction.x;
        if (turn as i32).abs() < 0x1000 {
            approach_s(&mut self.actor.world_rot.z, 0, 15, self.target_direction.z as i32 as i16);
            approach_f(&mut self.target_direction.z, 0x500 as f32, 1.0, 0x100 as f32);
            if self.frame_counter.is_multiple_of(4) && play.rand.zero_one() < 0.75 && self.state == State::TargetLocked {
                self.should_shoot_laser = true;
            }
        } else {
            let bank = if turn > 0 { -0x2500 } else { 0x2500 };
            approach_s(&mut self.actor.world_rot.z, bank, rotation_scale, self.target_direction.z as i32 as i16);
            approach_f(&mut self.target_direction.z, 0x1000 as f32, 1.0, 0x200 as f32);
        }
        self.actor.shape_rot = self.actor.world_rot;
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_neg();

        self.actor.update_velocity_xyz();
        self.actor.velocity += self.acceleration;
        approach_zero_f(&mut self.acceleration.x, 1.0, 1.0);
        approach_zero_f(&mut self.acceleration.y, 1.0, 1.0);
        approach_zero_f(&mut self.acceleration.z, 1.0, 1.0);

        if self.should_shoot_laser {
            self.should_shoot_laser = false;
            let rot = self.actor.world_rot;
            // (params CLEAR_TAG_STATE_LASER, the same 100 as CLEAR_TAG_LASER.)
            let _ = play.actor_spawn(ACTOR_EN_CLEAR_TAG, self.actor.world_pos, [rot.x, rot.y, rot.z], CLEAR_TAG_LASER);
        }
    }

    /// `state_crashing:`, which the flying states fall into.
    fn move_and_crash(&mut self, play: &mut PlayState) {
        if self.crashing_timer != 0 {
            self.crashing_timer -= 1;
        }
        self.actor.update_pos();
        self.actor.set_focus(0.0);
        self.collider.dim.radius = 20;
        self.collider.dim.height = 15;
        self.collider.dim.y_shift = -5;
        self.collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        if self.timers[TIMER_ARWING_UPDATE_BG_INFO] == 0 {
            self.actor.update_bg_check_info(&play.col, 50.0, 30.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            self.calculate_floor_tangent(play);
        }
        if self.state == State::Crashing {
            create_fire_effect(play, self.actor.world_pos, 1.0);
            self.roll -= 0.5;
            self.actor.velocity.y -= 0.2;
            self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(0x10);
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_K_BREATH - SFX_FLAG);
            if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_WALL) != 0 {
                self.should_explode = true;
                if self.draw_mode != DrawMode::Arwing {
                    self.draw_mode = DrawMode::Effect;
                    self.death_timer = 70;
                    self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                } else {
                    self.actor.kill();
                }
            }
        }
    }

    /// `CLEAR_TAG_STATE_LASER`.
    fn laser(&mut self, play: &mut PlayState) {
        self.actor.update_pos();
        let has_at_hit = self.collider.base.at_flags & AT_HIT != 0;
        self.collider.dim.radius = 23;
        self.collider.dim.height = 25;
        self.collider.dim.y_shift = -10;
        self.collider.update(&self.actor);
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        self.actor.update_bg_check_info(&play.col, 50.0, 80.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_WALL) != 0 || has_at_hit || self.timers[TIMER_LASER_DEATH] == 0 {
            self.actor.kill();
            if self.timers[TIMER_LASER_DEATH] != 0 {
                play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 20, NA_SE_EN_FANTOM_THUNDER_GND);
            }
        }
    }

    /// The cutscene's camera (`cutsceneMode`), in every state but the laser's.
    fn cutscene(&mut self, play: &mut PlayState) {
        if self.cutscene_mode == CutsceneMode::None {
            return;
        }
        if self.cutscene_mode == CutsceneMode::Setup {
            self.cutscene_mode = CutsceneMode::Play;
            play.start_manual();
            self.sub_cam_id = play.create_sub_camera();
            play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
            play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
        }
        let angle = (self.frame_counter as i32 * 128) as i16;
        let pos = self.actor.world_pos;
        let eye = Vec3::new(pos.x + sin_s(angle) * 200.0, 200.0, pos.z + cos_s(angle) * 200.0);
        if self.sub_cam_id != 0 {
            approach_f(&mut self.sub_cam_eye.x, eye.x, 0.1, 500.0);
            approach_f(&mut self.sub_cam_eye.y, eye.y, 0.1, 500.0);
            approach_f(&mut self.sub_cam_eye.z, eye.z, 0.1, 500.0);
            approach_f(&mut self.sub_cam_at.x, pos.x, 0.2, 500.0);
            approach_f(&mut self.sub_cam_at.y, pos.y, 0.2, 500.0);
            approach_f(&mut self.sub_cam_at.z, pos.z, 0.2, 500.0);
            play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        }
        if self.cutscene_timer == 1 {
            play.play_return_to_main_cam(self.sub_cam_id, 0);
            self.cutscene_mode = CutsceneMode::None;
            self.sub_cam_id = 0;
            play.stop_manual();
        }
    }

    /// `shouldExplode`: the flash, the smoke and fifteen bits.
    fn explode(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        let floor = self.actor.floor_height;
        play.sfx_source_play_sfx_at_fixed_world_pos(pos, 40, NA_SE_IT_BOMB_EXPLOSION);
        create_flash_effect(play, Vec3::new(pos.x, (pos.y + 40.0) - 30.0, pos.z), 6.0, floor, self.floor_tangent);
        create_smoke_effect(play, Vec3::new(pos.x, (pos.y + 30.0) - 50.0, pos.z), 3.0);
        for i in 0..15 {
            let f = i as f32;
            let mut velocity = Vec3::new((f * 1.65).sin() * f * 0.3, 0.0, (f * 1.65).cos() * f * 0.3);
            velocity.y = play.rand.zero_float(6.0) + 5.0;
            velocity.x += play.rand.centered_float(0.5);
            velocity.z += play.rand.centered_float(0.5);
            let scale = play.rand.zero_float(0.15) + 0.075;
            create_debris_effect(play, pos, velocity, Vec3::new(0.0, -1.0, 0.0), scale, floor);
        }
    }

    /// The draw's wobble after a hit, and the roll.
    fn wobble(&self) -> Mat4 {
        let mut m = Mat4::IDENTITY;
        if self.crashing_timer != 0 {
            let scale = self.crashing_timer as f32 * 0.05;
            let of = |k: i32| sin_s((self.frame_counter as i32 * k) as i16) * scale;
            m = Mat4::from_rotation_x(of(0x3000)) * Mat4::from_rotation_y(of(0x3700));
        }
        m * Mat4::from_rotation_z(self.roll)
    }
}

impl ActorImpl for EnClearTag {
    actor_base!();

    /// `EnClearTag_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.frame_counter = self.frame_counter.wrapping_add(1);
        if self.draw_mode != DrawMode::Effect {
            for t in &mut self.timers {
                if *t != 0 {
                    *t -= 1;
                }
            }
            if self.cutscene_timer != 0 {
                self.cutscene_timer -= 1;
            }
            match self.state {
                State::Demo | State::TargetLocked | State::Flying => {
                    self.fly(play);
                    self.move_and_crash(play);
                }
                State::Crashing => self.move_and_crash(play),
                State::Laser => self.laser(play),
            }
            if self.state != State::Laser {
                self.cutscene(play);
            }
        }
        if self.should_explode {
            self.should_explode = false;
            self.explode(play);
        }
        if self.draw_mode != DrawMode::Arwing {
            if self.draw_mode == DrawMode::Effect && crate::en_go2::decr(&mut self.death_timer) == 0 {
                self.actor.kill();
            }
            update_effects(play);
        }
    }

    /// `EnClearTag_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        actor_free_overlay(play);
    }

    /// `EnClearTag_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let m = actor_draw_matrix(rs);
        if self.state == State::Laser {
            for x in [25.0, -25.0] {
                out.xlu.push(cmd(BAKE_LASER, m * Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), Tint { prim: [0, 255, 0, 255], env: None }, &[]));
            }
        } else if self.draw_mode != DrawMode::Effect {
            let m = m * self.wobble();
            out.opa.push(cmd(BAKE_ARWING, m, Tint { prim: [255; 4], env: None }, &[]));

            let mut flame = replace_rotation(m * Mat4::from_translation(Vec3::new(0.0, 0.0, -60.0)), view.billboard) * Mat4::from_scale(Vec3::new(2.5, 1.3, 0.0));
            if !self.frame_counter.is_multiple_of(2) {
                flame *= Mat4::from_scale(Vec3::splat(1.15));
            }
            out.xlu.push(cmd(BAKE_BACKFIRE, flame, Tint { prim: [255, 255, 200, 155], env: Some([255, 50, 0, 0]) }, &[]));

            let shadow = Mat4::from_translation(Vec3::new(rs.pos.x, self.actor.floor_height, rs.pos.z))
                * Mat4::from_rotation_x(self.floor_tangent[0])
                * Mat4::from_rotation_z(self.floor_tangent[1])
                * Mat4::from_scale(Vec3::new(rs.scale.x + 0.35, 0.0, rs.scale.z + 0.35))
                * Mat4::from_rotation_y(binang_to_rad(rs.rot[1]))
                * Mat4::from_rotation_x(binang_to_rad(rs.rot[0]))
                * Mat4::from_rotation_z(binang_to_rad(rs.rot[2]))
                * self.wobble();
            out.xlu.push(cmd(BAKE_SHADOW, shadow, Tint { prim: [0, 0, 0, 130], env: None }, &[]));
        }
        if self.draw_mode != DrawMode::Arwing
            && let Some(s) = play.overlay_statics.get(&ACTOR_EN_CLEAR_TAG).and_then(|s| s.downcast_ref::<Statics>())
        {
            draw_effects(&s.effects, view, out);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
