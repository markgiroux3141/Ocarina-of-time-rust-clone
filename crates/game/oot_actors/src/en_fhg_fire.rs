//! `En_Fhg_Fire` (`ovl_En_Fhg_Fire/z_en_fhg_fire.c`): what Phantom Ganon throws and what he comes
//! through. One actor, seven kinds by params, all spawned (`Boss_Ganondrof`, `En_fHG` and the
//! strike itself):
//!
//! - **The lightning strike** (1, from his spear on horseback): grows for 7 frames, then 200 down
//!   and upside down it bursts (36, 500 big), quakes, throws 35 light balls, and 7 frames later
//!   sends eight trails (100 to 107) and eight shocks (35) out along the floor.
//! - **A shock** (35): undrawn, 30 a frame along its yaw with `Effect_Ss_Fhg_Flash` sparks, its
//!   cylinder electrifying Link, to the first wall.
//! - **A burst** (36): `world.rot.x` / 100 big for 32 frames, the screen flashing for its first
//!   three, the room's second light setting for 18, a lens flare (`gCustomLensFlareOn`); one
//!   bigger than 3 hurts (its cylinder 0.13 of `rot.x`).
//! - **The light at his spear's tip** (38): for `rot.x` frames, green or blue (`rot.y`).
//! - **The warps** (39 out of a painting, 40 back into it, 41 at his death): a dark whirl
//!   (`gPhantomWarpDL`), its scroll and alpha eased in and out over 76 frames (the death's 440).
//! - **The energy ball** (50): at Link, 8 a frame (3 with `rot.x` set), a light on it. A sword's
//!   hit (or a bottle swung within 25, facing him) sends it back blue: scattered while he isn't
//!   in a volley (`flyMode` neutral), else straight, 1 faster and counted (`returnCount`; a spin
//!   attack makes it 20 fast and the count 4; past 3 returns, one in two can't be answered:
//!   100). In his volley he bats it back once near; one that reaches him stuns him
//!   (`returnCount` into his). The shield only breaks it up. On Link it bursts and electrifies
//!   him (0x10). Broken up it lasts 30 more frames, undrawn, his `flyMode` neutral again.
//! - **A lightning trail** (100 and up): along the floor for 7 to 13 frames, then shrinking away
//!   from its far end.
//!
//! **@bug (game)**, kept: its profile's id is 0 (`ACTOR_PLAYER`), so every one's actor `id` is 0.
//!
//! Not ported: the rumble (`Rumble_Request`).
//!
//! Placed nowhere: spawned in Phantom Ganon's room (the Forest Temple's boss room).
//!
//! Params: the kind (`FhgFireParam`); the rotation a kind's setting (see the fields).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, approach_zero_f, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, actor_set_player_knockback, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, Source};
use oot_game::audio::sfx::*;
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::draw::replace_rotation;
use oot_game::effect::fhg_flash::{FHGFLASH_LIGHTBALL_GREEN, FHGFLASH_LIGHTBALL_LIGHTBLUE, FHGFLASH_SHOCK_NO_ACTOR};
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::{CustomLensFlare, gfx_two_tex_scroll};

use crate::bg_mori::actor_base;
use crate::boss_ganondrof::{BossGanondrof, GND_FLY_NEUTRAL, GND_FLY_RETURN, GND_FLY_VOLLEY};
use crate::boss_va::{set_fill_screen, set_screen_fill_color};
use crate::en_fhg::EnfHG;
use crate::player::{PLAYER_KNOCKBACK_LARGE_ELECTRIFIED, Player, STATE1_1};

/// `ACTOR_EN_FHG_FIRE` (`actor_table.h`).
pub const ACTOR_EN_FHG_FIRE: i16 = 0x006D;
pub const OBJECT: &str = "object_fhg";

/// `FhgFireParam`.
pub const FHGFIRE_LIGHTNING_STRIKE: i16 = 1;
pub const FHGFIRE_LIGHTNING_SHOCK: i16 = 35;
pub const FHGFIRE_LIGHTNING_BURST: i16 = 36;
pub const FHGFIRE_SPEAR_LIGHT: i16 = 38;
pub const FHGFIRE_WARP_EMERGE: i16 = 39;
pub const FHGFIRE_WARP_RETREAT: i16 = 40;
pub const FHGFIRE_WARP_DEATH: i16 = 41;
pub const FHGFIRE_ENERGY_BALL: i16 = 50;
pub const FHGFIRE_LIGHTNING_TRAIL: i16 = 100;

/// `FhgLightMode`.
pub const FHGFIRE_LIGHT_GREEN: i16 = 0;
pub const FHGFIRE_LIGHT_BLUE: i16 = 1;
pub const FHGFIRE_LIGHT_REFLECT: i16 = 2;

/// `StrikeMode`.
pub const STRIKE_INIT: i16 = 0;
pub const STRIKE_BURST: i16 = 10;
pub const STRIKE_TRAILS: i16 = 11;
/// `TrailMode`.
pub const TRAIL_INIT: i16 = 0;
pub const TRAIL_APPEAR: i16 = 1;
pub const TRAIL_DISSIPATE: i16 = 2;
/// `BallKillMode`.
const BALL_FIZZLE: u8 = 0;
const BALL_BURST: u8 = 1;
const BALL_IMPACT: u8 = 2;

/// `PLAYER_MWA_SPIN_ATTACK_1H` (`player.h`).
const PLAYER_MWA_SPIN_ATTACK_1H: usize = 24;

/// `En_Fhg_Fire_Profile`: its id is 0 (@bug (game): the actor's `id` is `ACTOR_PLAYER`'s).
pub const PROFILE: ActorProfile =
    ActorProfile { id: 0, name: "En_Fhg_Fire", category: ACTORCAT_BOSS, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `params` (`FhgFireParam`).
pub const PARAMS: Field = Field::whole(
    "params",
    Kind::Named(&[
        (1, "the lightning strike"),
        (35, "a lightning shock along the floor"),
        (36, "a lightning burst"),
        (38, "the light at the spear's tip"),
        (39, "the warp out of a painting"),
        (40, "the warp back into a painting"),
        (41, "the warp at his death"),
        (50, "the energy ball"),
        (100, "a lightning trail (100 to 107)"),
        (101, "a lightning trail"),
        (102, "a lightning trail"),
        (103, "a lightning trail"),
        (104, "a lightning trail"),
        (105, "a lightning trail"),
        (106, "a lightning trail"),
        (107, "a lightning trail"),
    ]),
    "what it is (FhgFireParam); 100 and up: a lightning trail",
);
/// `world.rot.x` of a burst: its size, and its cylinder's (0.13 of it).
pub const BURST_SIZE: Field = Field::rot("burstSize", Source::RotX, 0, 16, Kind::Range(0, 0x7FFF), "a burst's scale in hundredths, its cylinder 0.13 of it; above 300 it hurts").when("params", &[36]);
/// `world.rot.x` of the spear's light: its life.
pub const SPEAR_TIMER: Field = Field::rot("spearTimer", Source::RotX, 0, 16, Kind::Range(0, 0x7FFF), "frames the spear's light lasts").when("params", &[38]);
/// `world.rot.x` of the energy ball: slow.
pub const BALL_SLOW: Field = Field::rot("ballSlow", Source::RotX, 0, 16, Kind::Range(0, 0x7FFF), "0: the ball leaves at 8 a frame, else at 3").when("params", &[50]);
/// `world.rot.y` of the spear's light: its colour.
pub const SPEAR_MODE: Field = Field::rot("spearMode", Source::RotY, 0, 16, Kind::Named(&[(0, "green, shedding light balls"), (1, "blue"), (2, "blue (reflect)")]), "the spear's light's colour (FhgLightMode)").when("params", &[38]);

/// En_Fhg_Fire's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS, BURST_SIZE, SPEAR_TIMER, BALL_SLOW, SPEAR_MODE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`: electric, 0x20; hit by the swords, the hammer and the shield.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK6,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0010_0700, hit_special_effect: HIT_SPECIAL_EFFECT_ELECTRIC, damage: 0x20 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0D90_0700, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 30, y_shift: 10, pos: [0, 0, 0] },
};

/// `RAD_TO_BINANG(Math_FAtan2F(y, x))` (truncated, `TRUNCF_BINANG`).
pub(crate) fn fatan2_binang(y: f32, x: f32) -> i16 {
    (f_atan2f(y, x) * (0x8000 as f32 / std::f32::consts::PI)) as i32 as i16
}

/// `updateFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateFunc {
    /// None set (params of no kind: the C calls a null pointer).
    None,
    LightningStrike,
    LightningTrail,
    LightningShock,
    LightningBurst,
    SpearLight,
    PhantomWarp,
    EnergyBall,
}

/// What the energy ball reads of its parent, `Boss_Ganondrof`.
struct Boss {
    target_pos: Vec3,
    fly_mode: u8,
    yaw_towards_player: i16,
}

pub struct EnFhgFire {
    pub actor: Actor,
    pub update_func: UpdateFunc,
    /// `actor.draw != NULL`.
    pub drawn: bool,
    /// `work[]`: `FHGFIRE_TIMER`, `_FX_TIMER`, `_VARIANCE_TIMER`, `_FIRE_MODE`, `_RETURN_COUNT`,
    /// `_KILL_TIMER`.
    pub timer: i16,
    pub fx_timer: i16,
    pub variance_timer: i16,
    pub fire_mode: i16,
    pub return_count: i16,
    pub kill_timer: i16,
    /// `fwork[]`: `FHGFIRE_ALPHA`, `_SCALE`, `_WARP_TEX_1_X`, `_1_Y`, `_2_X`, `_2_Y`,
    /// `_WARP_TEX_SPEED`, `_WARP_ALPHA`, `_BURST_SCALE`.
    pub alpha: f32,
    pub scale: f32,
    pub warp_tex_1: [f32; 2],
    pub warp_tex_2: [f32; 2],
    pub warp_tex_speed: f32,
    pub warp_alpha: f32,
    pub burst_scale: f32,
    pub light_node: Option<LightNode>,
    pub light_info: LightInfo,
    pub collider: ColliderCylinder,
    pub lens_flare_on: bool,
    pub lens_flare_timer: i16,
    pub lens_flare_scale: f32,
}

impl EnFhgFire {
    /// `EnFhgFire_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.scale = Vec3::ZERO;
        let mut this = EnFhgFire {
            actor,
            update_func: UpdateFunc::None,
            drawn: true,
            timer: 0,
            fx_timer: 0,
            variance_timer: 0,
            fire_mode: 0,
            return_count: 0,
            kill_timer: 0,
            alpha: 200.0,
            scale: 0.0,
            warp_tex_1: [0.0; 2],
            warp_tex_2: [0.0; 2],
            warp_tex_speed: 0.0,
            warp_alpha: 0.0,
            burst_scale: 0.0,
            light_node: None,
            light_info: LightInfo::point_no_glow(0, 0, 0, [0, 0, 0], 0),
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            lens_flare_on: false,
            lens_flare_timer: 0,
            lens_flare_scale: 0.0,
        };
        let params = this.kind();
        let rot = this.actor.world_rot;
        if params == FHGFIRE_LIGHTNING_STRIKE {
            this.update_func = UpdateFunc::LightningStrike;
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_THUNDER);
        } else if params >= FHGFIRE_LIGHTNING_TRAIL {
            this.update_func = UpdateFunc::LightningTrail;
            this.actor.shape_rot = this.actor.world_rot;
        }
        match params {
            FHGFIRE_LIGHTNING_SHOCK => {
                this.drawn = false;
                this.update_func = UpdateFunc::LightningShock;
                this.actor.speed_xz = 30.0;
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_SPARK);
            }
            FHGFIRE_LIGHTNING_BURST => {
                let size = BURST_SIZE.get(rot.x);
                this.update_func = UpdateFunc::LightningBurst;
                this.alpha = 255.0;
                this.timer = 32;
                this.fx_timer = 50;
                this.lens_flare_timer = 10;
                this.burst_scale = size as f32 / 100.0;
                this.collider.dim.radius = (size as f32 * 0.13) as i16;
                this.collider.dim.height = (size as f32 * 0.13) as i16;
                this.collider.dim.y_shift = 0;
            }
            FHGFIRE_SPEAR_LIGHT => {
                this.update_func = UpdateFunc::SpearLight;
                this.timer = SPEAR_TIMER.get(rot.x);
                this.fire_mode = SPEAR_MODE.get(rot.y);
            }
            FHGFIRE_WARP_EMERGE | FHGFIRE_WARP_RETREAT | FHGFIRE_WARP_DEATH => {
                this.actor.scale = Vec3::splat(7.0);
                this.update_func = UpdateFunc::PhantomWarp;
                if params == FHGFIRE_WARP_DEATH {
                    this.timer = 440;
                    this.actor.scale.z = 1.0;
                } else {
                    this.timer = 76;
                    audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_S);
                    audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_S2);
                }
            }
            FHGFIRE_ENERGY_BALL => {
                this.actor.speed_xz = if BALL_SLOW.get(rot.x) == 0 { 8.0 } else { 3.0 };
                this.update_func = UpdateFunc::EnergyBall;
                this.timer = 70;
                this.fx_timer = 2;
                let p = crate::boss_ganondrof::player_pos(play);
                let d = Vec3::new(p.x - this.actor.world_pos.x, p.y + 30.0 - this.actor.world_pos.y, p.z - this.actor.world_pos.z);
                this.aim(d, 0, 0);
                this.collider.dim.radius = 40;
                this.collider.dim.height = 50;
                this.collider.dim.y_shift = -25;
                let w = this.actor.world_pos;
                this.light_info = LightInfo::point_no_glow(w.x as i16, w.y as i16, w.z as i16, [255, 255, 255], 255);
                this.light_node = play.light_ctx.insert_light(this.light_info);
            }
            _ => {}
        }
        if this.update_func == UpdateFunc::None {
            log::error!("En_Fhg_Fire: params {params} is no FhgFireParam");
        }
        Box::new(this)
    }

    /// `this->actor.params`, a `FhgFireParam`.
    pub fn kind(&self) -> i16 {
        PARAMS.get(self.actor.params)
    }

    /// `Actor_SetScale`.
    fn set_scale(&mut self, s: f32) {
        self.actor.scale = Vec3::splat(s);
    }

    /// `world.rot` along `d`, turned by `mod_x` and `mod_y`.
    fn aim(&mut self, d: Vec3, mod_x: i16, mod_y: i16) {
        self.actor.world_rot.y = fatan2_binang(d.x, d.z).wrapping_add(mod_y);
        self.actor.world_rot.x = fatan2_binang(d.y, (d.x * d.x + d.z * d.z).sqrt()).wrapping_add(mod_x);
    }

    /// The parent, Phantom Ganon.
    fn boss<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut BossGanondrof> {
        self.actor.parent.and_then(|h| play.actors.downcast_mut::<BossGanondrof>(h))
    }

    /// `n` light balls from `world.pos`, each at a random velocity (20 across), `accel_y` down,
    /// `(s16)(Rand_ZeroOne() * scale_range) + scale` big.
    fn scatter_light_balls(&self, play: &mut PlayState, n: usize, accel_y: f32, scale_range: f32, scale: i16, color: u8) {
        for _ in 0..n {
            let x = play.rand.centered_float(20.0);
            let y = play.rand.centered_float(20.0);
            let z = play.rand.centered_float(20.0);
            let s = ((play.rand.zero_one() * scale_range) as i16).wrapping_add(scale);
            let pos = self.actor.world_pos;
            play.with_ss(|ss| ss.fhg_flash_spawn_light_ball(pos, Vec3::new(x, y, z), Vec3::new(0.0, accel_y, 0.0), s, color));
        }
    }

    /// `n` light balls hanging within 10 of `world.pos`, sinking by 0.08.
    fn shed_light_balls(&self, play: &mut PlayState, n: usize, color: u8) {
        for _ in 0..n {
            let x = play.rand.centered_float(20.0) + self.actor.world_pos.x;
            let y = play.rand.centered_float(20.0) + self.actor.world_pos.y;
            let z = play.rand.centered_float(20.0) + self.actor.world_pos.z;
            let s = (play.rand.zero_one() * 80.0) as i16 + 150;
            play.with_ss(|ss| ss.fhg_flash_spawn_light_ball(Vec3::new(x, y, z), Vec3::ZERO, Vec3::new(0.0, -0.08, 0.0), s, color));
        }
    }

    fn spawn_child(&mut self, play: &mut PlayState, pos: Vec3, rot: [i16; 3], params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_FHG_FIRE, pos, rot, params) {
            log::debug!("En_Fhg_Fire: {params}: {e:?}");
        }
    }

    /// `EnFhgFire_LightningStrike`.
    fn lightning_strike(&mut self, play: &mut PlayState) {
        // Camera_GetInputDirYaw(mainCam) + 0x8000 * (variance & 0xFF): a half turn every frame.
        let yaw = |this: &Self, play: &PlayState| (play.input_dir_yaw() as i32 + 0x8000 * (this.variance_timer & 0xFF) as i32) as i16;
        match self.fire_mode {
            STRIKE_INIT => {
                self.fire_mode = STRIKE_BURST;
                self.timer = 7;
            }
            STRIKE_BURST => {
                self.actor.shape_rot.y = yaw(self, play);
                self.actor.teleported = true;
                approach_f(&mut self.scale, 1.0, 1.0, 0.2);
                if self.timer == 0 {
                    self.fire_mode = STRIKE_TRAILS;
                    self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_add(0x8000u16 as i16);
                    self.timer = 37;
                    self.actor.world_pos.y -= 200.0;
                    let pos = self.actor.world_pos;
                    self.spawn_child(play, pos, [500, 0, 0], FHGFIRE_LIGHTNING_BURST);
                    for _ in 0..35 {
                        let x = play.rand.centered_float(30.0);
                        let y = play.rand.zero_float(5.0) + 3.0;
                        let z = play.rand.centered_float(30.0);
                        let s = (play.rand.zero_one() * 100.0) as i16 + 240;
                        play.with_ss(|ss| ss.fhg_flash_spawn_light_ball(pos, Vec3::new(x, y, z), Vec3::new(0.0, -0.2, 0.0), s, FHGFLASH_LIGHTBALL_GREEN));
                    }
                    play.actor_request_quake_and_rumble(4, 10);
                }
            }
            STRIKE_TRAILS => {
                self.actor.shape_rot.y = yaw(self, play);
                self.actor.teleported = true;
                approach_f(&mut self.scale, 0.0, 1.0, 0.2);
                if self.timer == 30 {
                    let rand_y: i16 = if play.rand.zero_one() < 0.5 { 0x1000 } else { 0 };
                    let pos = self.actor.world_pos;
                    for i in 0..8i16 {
                        self.spawn_child(play, pos, [0, i.wrapping_mul(0x2000).wrapping_add(rand_y), 0x4000], FHGFIRE_LIGHTNING_TRAIL + i);
                    }
                    for i in 0..8i16 {
                        self.spawn_child(play, pos, [0, i.wrapping_mul(0x2000).wrapping_add(rand_y), 0], FHGFIRE_LIGHTNING_SHOCK);
                    }
                }
                if self.timer == 0 {
                    self.actor.kill();
                }
            }
            _ => {}
        }
        self.set_scale(self.scale);
    }

    /// `EnFhgFire_LightningTrail`.
    fn lightning_trail(&mut self, play: &mut PlayState) {
        let r = (play.rand.zero_one() * 4000.0) as i16;
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(r.wrapping_add(0x4000));
        if self.fire_mode == TRAIL_INIT {
            self.fire_mode = TRAIL_APPEAR;
            self.timer = (play.rand.zero_one() * 7.0) as i16 + 7;
        }
        match self.fire_mode {
            TRAIL_APPEAR => {
                approach_f(&mut self.scale, 1.7, 1.0, 0.34);
                if self.timer == 0 {
                    self.fire_mode = TRAIL_DISSIPATE;
                    self.timer = 10;
                    self.actor.world_pos.z += sin_s(self.actor.shape_rot.y) * -200.0 * self.scale;
                    self.actor.world_pos.x += cos_s(self.actor.shape_rot.y) * 200.0 * self.scale;
                    self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x8000u16 as i16);
                    self.actor.teleported = true;
                }
            }
            TRAIL_DISSIPATE => {
                approach_zero_f(&mut self.scale, 1.0, 0.34);
                if self.timer == 0 {
                    self.actor.kill();
                }
            }
            _ => {}
        }
        self.set_scale(self.scale);
        if self.actor.scale.x > 1.0 {
            self.actor.scale.x = 1.0;
        }
    }

    /// `EnFhgFire_LightningShock`.
    fn lightning_shock(&mut self, play: &mut PlayState) {
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_HIT_THUNDER);
        }
        if play.rand.zero_one() < 0.5 {
            let pos = self.actor.world_pos - Vec3::new(0.0, 20.0, 0.0);
            let me = play.cur_actor;
            play.with_ss(|ss| ss.fhg_flash_spawn_shock(me, pos, 200, FHGFLASH_SHOCK_NO_ACTOR));
        }
        self.actor.move_forward();
        self.collider.update(&self.actor);
        if player_invincibility(play) == 0 {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_0);
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.actor.kill();
        }
    }

    /// `EnFhgFire_LightningBurst`.
    fn lightning_burst(&mut self, play: &mut PlayState) {
        set_fill_screen(play, true);
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x1000);
        if self.fx_timer == 49 {
            play.env_ctx.light_setting_override = 1;
            play.env_ctx.light_blend_rate_override = 255;
        }
        if self.fx_timer == 31 {
            play.env_ctx.light_setting_override = 0;
            play.env_ctx.light_blend_rate_override = 20;
        }
        let mut fill = crate::boss_va::screen_fill_color(play);
        if self.fx_timer >= 48 {
            fill = [255, 255, 255, if self.timer % 2 != 0 { 70 } else { 0 }];
        } else {
            fill[3] = 0;
        }
        set_screen_fill_color(play, fill);
        if self.timer <= 20 {
            approach_zero_f(&mut self.alpha, 1.0, 45.0);
            approach_zero_f(&mut self.scale, 1.0, 0.5);
        } else {
            approach_f(&mut self.scale, self.burst_scale, 0.5, 3.0);
        }
        self.set_scale(self.scale);
        if self.burst_scale > 3.0 {
            self.collider.update(&self.actor);
            if player_invincibility(play) == 0 {
                play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            }
        }
        if self.timer == 0 {
            self.actor.kill();
            set_fill_screen(play, false);
        }
        if self.lens_flare_timer != 0 {
            self.lens_flare_timer -= 1;
            self.lens_flare_on = true;
            approach_f(&mut self.lens_flare_scale, 40.0, 0.3, 10.0);
        } else {
            approach_zero_f(&mut self.lens_flare_scale, 1.0, 5.0);
            if self.lens_flare_scale == 0.0 {
                self.lens_flare_on = false;
            }
        }
        // gCustomLensFlareOn, gCustomLensFlarePos, gLensFlareScale, _ColorIntensity, _GlareStrength.
        play.env_statics.custom_lens_flare =
            self.lens_flare_on.then_some(CustomLensFlare { pos: self.actor.world_pos.to_array(), scale: self.lens_flare_scale as i16, color_intensity: 10.0, glare_strength: 0 });
    }

    /// `EnFhgFire_SpearLight`.
    fn spear_light(&mut self, play: &mut PlayState) {
        self.set_scale(if self.variance_timer % 2 != 0 { 6.0 } else { 5.25 });
        if let Some(tip) = self.boss(play).map(|b| b.spear_tip) {
            self.actor.world_pos = tip;
        }
        self.spin(play);
        if self.fire_mode == FHGFIRE_LIGHT_GREEN {
            self.shed_light_balls(play, 2, FHGFLASH_LIGHTBALL_GREEN);
        }
        if self.timer == 0 {
            self.actor.kill();
        }
    }

    /// `shape.rot.z += (s16)(Rand_ZeroOne() * 0x4E20) + 0x4000`.
    fn spin(&mut self, play: &mut PlayState) {
        let r = (play.rand.zero_one() * 0x4E20 as f32) as i16;
        self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_add(r.wrapping_add(0x4000));
    }

    /// `EnFhgFire_EnergyBall`.
    fn energy_ball(&mut self, play: &mut PlayState) {
        if self.kill_timer != 0 {
            self.kill_timer -= 1;
            if self.kill_timer == 0 {
                self.actor.kill();
            }
            return;
        }
        let mut kill_mode = BALL_FIZZLE;
        // His parent's gone only once he is (the C's pointer to freed memory then).
        let Some(boss) = self.boss(play).map(|b| Boss { target_pos: b.target_pos, fly_mode: b.fly_mode, yaw_towards_player: b.actor.yaw_towards_player }) else {
            self.actor.kill();
            return;
        };
        let player_h = play.player;
        let Some((player_pos, player_yaw, player_flags1, player_mwa)) =
            player_h.and_then(|h| play.actors.downcast::<Player>(h)).map(|p| (p.actor.world_pos, p.actor.shape_rot.y, p.state1, p.melee_weapon_animation))
        else {
            return;
        };
        // Both from before the move.
        let d_pg = boss.target_pos - self.actor.world_pos;
        let d_l = player_pos + Vec3::new(0.0, 40.0, 0.0) - self.actor.world_pos;
        let dist = |d: Vec3| (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        let dist_xz = |d: Vec3| (d.x * d.x + d.z * d.z).sqrt();
        self.actor.move_xyz();
        self.set_scale(if self.variance_timer & 1 != 0 { 6.0 } else { 5.25 });
        self.spin(play);
        self.shed_light_balls(play, 3, if self.fire_mode >= FHGFIRE_LIGHT_BLUE { FHGFLASH_LIGHTBALL_LIGHTBLUE } else { FHGFLASH_LIGHTBALL_GREEN });
        match self.fire_mode {
            FHGFIRE_LIGHT_GREEN => {
                let facing = (player_yaw.wrapping_sub(boss.yaw_towards_player.wrapping_add(0x8000u16 as i16)) as i32).abs() < 0x2000;
                let can_bottle_reflect = player_flags1 & STATE1_1 != 0 && facing && dist(d_l) <= 25.0;
                if self.collider.base.ac_flags & AC_HIT != 0 || can_bottle_reflect {
                    let dmg_flags = self.collider.info.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
                    self.scatter_light_balls(play, 30, -0.5, 25.0, 50, FHGFLASH_LIGHTBALL_GREEN);
                    if !can_bottle_reflect && dmg_flags & DMG_SHIELD != 0 {
                        kill_mode = BALL_IMPACT;
                        play_sfx_at_actor(play, player_h, NA_SE_IT_SHIELD_REFLECT_MG);
                        // not ported: Rumble_Request(xyzDistToPlayerSq, 255, 20, 150).
                    } else {
                        let (mut angle_mod_x, mut angle_mod_y) = (0, 0);
                        if boss.fly_mode == GND_FLY_NEUTRAL {
                            angle_mod_x = play.rand.centered_float(0x2000 as f32) as i16;
                            angle_mod_y = play.rand.centered_float(0x2000 as f32) as i16;
                            self.actor.speed_xz = 15.0;
                        } else {
                            self.return_count += 1;
                            if self.return_count > 3 && play.rand.zero_one() < 0.5 {
                                self.return_count = 100;
                            }
                            if !can_bottle_reflect && player_mwa >= PLAYER_MWA_SPIN_ATTACK_1H {
                                self.actor.speed_xz = 20.0;
                                self.return_count = 4;
                            } else {
                                self.actor.speed_xz += 1.0;
                            }
                        }
                        self.aim(d_pg, angle_mod_x, angle_mod_y);
                        self.fire_mode = FHGFIRE_LIGHT_BLUE;
                        self.fx_timer = 2;
                        play_sfx_at_actor(play, player_h, NA_SE_IT_SWORD_REFLECT_MG);
                        // not ported: Rumble_Request(xyzDistToPlayerSq, 180, 20, 100).
                    }
                } else if dist(d_l) <= 25.0 {
                    kill_mode = BALL_BURST;
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_HIT_THUNDER);
                    if boss.fly_mode >= GND_FLY_VOLLEY && self.return_count >= 2 {
                        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_LAUGH);
                    }
                    actor_set_player_knockback(play, 3.0, self.actor.world_rot.y, 0.0, PLAYER_KNOCKBACK_LARGE_ELECTRIFIED, 0x10);
                }
            }
            FHGFIRE_LIGHT_BLUE => {
                if boss.fly_mode == GND_FLY_RETURN && self.return_count < 100 {
                    self.actor.world_rot.y = fatan2_binang(d_pg.x, d_pg.z);
                    if dist_xz(d_pg) < 150.0 + self.actor.speed_xz * 8.0 {
                        self.fire_mode = FHGFIRE_LIGHT_REFLECT;
                        if let Some(b) = self.boss(play) {
                            b.return_success = true;
                        }
                        self.timer = 8;
                    }
                } else {
                    if self.return_count >= 100 {
                        if dist(d_pg) < 100.0
                            && let Some(b) = self.boss(play)
                        {
                            b.return_success = true;
                        }
                        self.aim(d_pg, 0, 0);
                    }
                    if d_pg.x.abs() < 30.0 && d_pg.z.abs() < 30.0 && d_pg.y.abs() < 45.0 {
                        kill_mode = BALL_IMPACT;
                        let count = self.return_count + 1;
                        if let Some(b) = self.boss(play) {
                            // returnCount is a u8.
                            b.return_count = count as u8;
                        }
                        play_sfx_at_actor(play, self.actor.parent, NA_SE_EN_FANTOM_HIT_THUNDER);
                        play_sfx_at_actor(play, self.actor.parent, NA_SE_EN_FANTOM_DAMAGE);
                    }
                }
            }
            FHGFIRE_LIGHT_REFLECT => {
                if self.timer == 0 {
                    self.scatter_light_balls(play, 30, -0.5, 40.0, 80, FHGFLASH_LIGHTBALL_GREEN);
                    self.aim(d_l, 0, 0);
                    self.fire_mode = FHGFIRE_LIGHT_GREEN;
                    audio_play_actor_sfx2(play, NA_SE_IT_SWORD_REFLECT_MG);
                    self.actor.speed_xz += 2.0;
                }
            }
            _ => {}
        }
        if self.fx_timer == 0 {
            self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2);
            if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_WALL | BGCHECKFLAG_CEILING) != 0 || kill_mode != BALL_FIZZLE {
                self.scatter_light_balls(play, 30, -0.1, 50.0, 100, if self.fire_mode > FHGFIRE_LIGHT_GREEN { FHGFLASH_LIGHTBALL_LIGHTBLUE } else { FHGFLASH_LIGHTBALL_GREEN });
                if kill_mode == BALL_BURST {
                    let p = self.actor.world_pos;
                    self.spawn_child(play, Vec3::new(p.x, player_pos.y + 20.0, p.z), [0xC8, 0, 0], FHGFIRE_LIGHTNING_BURST);
                }
                if let Some(b) = self.boss(play) {
                    b.fly_mode = GND_FLY_NEUTRAL;
                }
                self.kill_timer = 30;
                self.drawn = false;
                if kill_mode == BALL_FIZZLE {
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_THUNDER_GND);
                }
                return;
            }
            self.collider.update(&self.actor);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        let p = self.actor.world_pos;
        self.light_info = LightInfo::point_no_glow(p.x as i16, p.y as i16, p.z as i16, [255, 255, 255], 200);
        play.light_ctx.set_info(self.light_node, self.light_info);
        if self.actor.speed_xz > 20.0 {
            self.actor.speed_xz = 20.0;
        }
        audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_FIRE - SFX_FLAG);
    }

    /// `EnFhgFire_PhantomWarp`.
    fn phantom_warp(&mut self, play: &mut PlayState) {
        let speed = self.warp_tex_speed;
        self.warp_tex_1[0] += 25.0 * speed;
        self.warp_tex_1[1] -= 40.0 * speed;
        self.warp_tex_2[0] += 5.0 * speed;
        self.warp_tex_2[1] -= 30.0 * speed;
        if self.kind() == FHGFIRE_WARP_DEATH {
            if self.timer > 70 {
                audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_L - SFX_FLAG);
                audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_L2 - SFX_FLAG);
            }
            if self.timer == 70 {
                audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_S);
                audio_play_actor_sfx2(play, NA_SE_EV_FANTOM_WARP_S2);
            }
        }
        if self.timer > 50 {
            let scroll_direction = if self.kind() > FHGFIRE_WARP_EMERGE { -1.0 } else { 1.0 };
            approach_f(&mut self.warp_tex_speed, scroll_direction, 1.0, 0.04);
            approach_f(&mut self.warp_alpha, 255.0, 1.0, 10.2);
        } else if self.timer <= 25 {
            approach_zero_f(&mut self.warp_tex_speed, 1.0, 0.04);
            approach_zero_f(&mut self.warp_alpha, 1.0, 10.2);
        }
        // ((EnfHG*)this->actor.parent)->fhgFireKillWarp.
        let kill_warp = self.kind() == FHGFIRE_WARP_EMERGE && self.actor.parent.and_then(|h| play.actors.downcast::<EnfHG>(h)).is_some_and(|h| h.fhg_fire_kill_warp);
        if self.timer == 0 || kill_warp {
            self.actor.kill();
        }
    }
}

/// `player->invincibilityTimer`.
fn player_invincibility(play: &PlayState) -> i8 {
    play.player.and_then(|h| play.actors.get(h)).and_then(|a| a.as_player()).map_or(0, |p| p.invincibility_timer())
}

/// `SFX_PLAY_AT_POS(&actor->projectedPos, sfxId)` of another actor.
fn play_sfx_at_actor(play: &mut PlayState, h: Option<ActorHandle>, sfx_id: u16) {
    if let Some(h) = h {
        play.audio.play_sfx_at_pos(SfxPos::Actor(h), sfx_id);
    }
}

const BAKE_BLAST: &str = "En_Fhg_Fire/lightning_blast";
const BAKE_BALL: &str = "En_Fhg_Fire/energy_ball";
const BAKE_WARP: &str = "En_Fhg_Fire/warp";
const BAKE_LIGHTNING: &str = "En_Fhg_Fire/lightning";

/// The colours' segment (`gDPSetPrimColor`, `gDPSetEnvColor`).
const SEG_COLOR: u8 = 0x0E;
/// The warp's scroll's (`gSPSegment(0x08, Gfx_TwoTexScroll(...))`).
const SEG_SCROLL: u8 = 0x08;

/// `Gfx_TwoTexScroll(.., (s16)tex1X, (s16)tex1Y, 0x40, 0x40, 1, (s16)tex2X, (s16)tex2Y, 0x40, 0x40)`.
fn warp_scroll(t1: [f32; 2], t2: [f32; 2]) -> Vec<(u32, u32)> {
    let s = |f: f32| f as i32 as i16 as i32 as u32;
    gfx_two_tex_scroll(0, s(t1[0]), s(t1[1]), 0x40, 0x40, 1, s(t2[0]), s(t2[1]), 0x40, 0x40)
}

/// Its four lists, each after `Gfx_SetupDL_25Xlu` with the colours the draw's.
pub fn bakes() -> Vec<MeshBake> {
    [(BAKE_BLAST, "gPhantomLightningBlastDL"), (BAKE_BALL, "gPhantomEnergyBallDL"), (BAKE_WARP, "gPhantomWarpDL"), (BAKE_LIGHTNING, "gPhantomLightningDL")]
        .into_iter()
        .map(|(name, dl)| {
            let mut segments = vec![(SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: true })];
            if name == BAKE_WARP {
                segments.push((SEG_SCROLL, BakeSegment::Dynamic(warp_scroll([0.0; 2], [0.0; 2]))));
            }
            MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude: vec![SEG_COLOR], body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]) }
        })
        .collect()
}

impl ActorImpl for EnFhgFire {
    actor_base!();

    /// `EnFhgFire_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.variance_timer = self.variance_timer.wrapping_add(1);
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.fx_timer != 0 {
            self.fx_timer -= 1;
        }
        match self.update_func {
            UpdateFunc::None => {}
            UpdateFunc::LightningStrike => self.lightning_strike(play),
            UpdateFunc::LightningTrail => self.lightning_trail(play),
            UpdateFunc::LightningShock => self.lightning_shock(play),
            UpdateFunc::LightningBurst => self.lightning_burst(play),
            UpdateFunc::SpearLight => self.spear_light(play),
            UpdateFunc::PhantomWarp => self.phantom_warp(play),
            UpdateFunc::EnergyBall => self.energy_ball(play),
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    /// `EnFhgFire_Destroy`: the ball's light removed.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.kind() == FHGFIRE_ENERGY_BALL {
            play.light_ctx.remove_light(self.light_node.take());
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.kind() as u16 as u32, (self.fire_mode > FHGFIRE_LIGHT_GREEN) as u32];
        rs.values = vec![self.alpha, self.warp_alpha, self.warp_tex_1[0], self.warp_tex_1[1], self.warp_tex_2[0], self.warp_tex_2[1]];
        rs
    }

    /// `EnFhgFire_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let (&[kind, blue], &[alpha, warp_alpha, x1, y1, x2, y2]) = (&rs.switches[..], &rs.values[..]) else { return };
        // (s8) or (u8) of the float: the low byte either way in gDPSetPrimColor.
        let byte = |f: f32| f as i32 as u8;
        let m = actor_draw_matrix(rs);
        let white = [255, 255, 255, byte(alpha)];
        let mut sv = SegmentValues::default();
        let (bake, m, prim, env) = match kind as u16 as i16 {
            FHGFIRE_LIGHTNING_BURST => (BAKE_BLAST, m, white, [165, 255, 75, 0]),
            FHGFIRE_SPEAR_LIGHT | FHGFIRE_ENERGY_BALL => {
                // The RotateZ of (shape.rot.z / 0x8000) * 3.1416 after the billboard's rotation.
                let m = replace_rotation(m, view.billboard) * Mat4::from_rotation_z(self.actor.shape_rot.z as f32 / 0x8000 as f32 * 3.1416);
                (BAKE_BALL, m, white, if blue != 0 { [0, 255, 255, 0] } else { [165, 255, 75, 0] })
            }
            FHGFIRE_WARP_EMERGE | FHGFIRE_WARP_RETREAT | FHGFIRE_WARP_DEATH => {
                sv.read(SEG_SCROLL, &warp_scroll([x1, y1], [x2, y2]));
                (BAKE_WARP, m, [0, 0, 0, byte(warp_alpha)], [90, 50, 95, byte(warp_alpha * 0.5)])
            }
            _ => (BAKE_LIGHTNING, m * Mat4::from_translation(Vec3::new(0.0, -100.0, 0.0)), white, [0, 255, 30, 0]),
        };
        sv.prim[SEG_COLOR as usize] = Some(prim);
        sv.env[SEG_COLOR as usize] = Some(env);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
