//! `Bg_Spot08_Iceblock` (`ovl_Bg_Spot08_Iceblock/z_bg_spot08_iceblock.c`): the ice on Zora's
//! Fountain for an adult: DynaPoly actors of `object_spot08_obj`, the floes
//! (`gZorasFountainIcebergCol`, `gZorasFountainIcebergDL`) and the ramp where Jabu-Jabu lay
//! (`gZorasFountainIceRampCol`, `gZorasFountainIceRampDL`).
//!
//! A floe bobs on two sines whose speeds change now and then (`BgSpot08Iceblock_Bobbing`), sinks
//! up to 4 under a weight (`BgSpot08Iceblock_SinkUnderPlayer`) and rolls (`BgSpot08Iceblock_Roll`:
//! towards Link when he's on it, by his distance from its middle, nudged at random, pulled back
//! upright, never past 13 degrees, 2 for the ones that hardly roll). Some turn, 400 a frame; a
//! pair goes round its middle 100 out, the second its child. A child finds none.
//!
//! The whole overlay is ported.
//!
//! The original's (Zora's Fountain, the adult's two layers): the ramp 0x0214 at (-1200, 0, 0); the
//! floes 0x0001 (large, rolls), 0x0011 twice (medium, rolls), 0x0010, 0x0012 three times (turning),
//! 0x0020, 0x0023 (the pair).
//!
//! Params: action bits 0 to 3 (0 floats, 1 floats and rolls, 2 turns, 3 a pair going round, 4
//! still); size bits 4 to 7 (0 large, 1 medium, 2 small); bit 8 a pair's second (the actor's own);
//! bit 9 the ramp. A size and action the game doesn't know becomes 0x10.
//! Flags: none.

use eng_collision::dyna::{DYNA_INTERACT_ACTOR_ON_TOP, DYNA_TRANSFORM_POS};
use eng_math::{binang_to_rad, cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_hidan::{dyna_base, player_on_top};
use crate::bg_mori::{actor_base, player_pos, set_bg_actor, source};

/// `ACTOR_BG_SPOT08_ICEBLOCK` (`actor_table.h`: 0x00D1).
pub const ACTOR_BG_SPOT08_ICEBLOCK: i16 = 0x00D1;
/// `DYNA_TRANSFORM_ROT_Y` (`bg_check.h`): what stands on it turns with it.
const DYNA_TRANSFORM_ROT_Y: u32 = 2;
/// `OBJECT_SPOT08_OBJ`.
pub const OBJECT: &str = "object_spot08_obj";

/// `Bg_Spot08_Iceblock_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_SPOT08_ICEBLOCK, name: "Bg_Spot08_Iceblock", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const ACTION: Field = Field::params(
    "action",
    0,
    4,
    Kind::Named(&[(0, "floats"), (1, "floats and rolls"), (2, "floats and turns"), (3, "a pair going round"), (4, "still")]),
    "what it does (the large and medium sizes roll with 1; a pair is small)",
);
pub const SIZE: Field = Field::params("size", 4, 4, Kind::Named(&[(0, "large"), (1, "medium"), (2, "small")]), "its size");
pub const TWIN: Field = Field::params("twin", 8, 1, Kind::Named(&[(0, "no"), (1, "a pair's second (the actor's own)")]), "spawned by the pair's first");
pub const SHAPE: Field = Field::params("shape", 9, 1, Kind::Named(&[(0, "a floe"), (1, "the ramp")]), "its model");

/// Bg_Spot08_Iceblock's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[ACTION, SIZE, TWIN, SHAPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sInertias`, `sDampingFactors`, `sRollSins`, `sRollCoss`: the medium rolling floe, the large one,
/// the others.
const INERTIAS: [f32; 3] = [1.0 / 70000000.0, 1.0 / 175000000.0, 1.0 / 700000000.0];
const DAMPING_FACTORS: [f32; 3] = [0.96, 0.96, 0.98];
const ROLL_SINS: [f32; 3] = [0.22495104, 0.22495104, 0.03489947];
const ROLL_COSS: [f32; 3] = [0.97437006, 0.97437006, 0.99939084];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    FloatNonrotating,
    FloatRotating,
    FloatOrbitingTwins,
    /// NULL.
    None,
}

/// `BgSpot08Iceblock_CheckParams`: a size and action it doesn't know is 0x10 (the ramp's bit and the
/// twin's gone with them).
pub fn check_params(params: i16) -> i16 {
    match params & 0xFF {
        0x01 | 0x04 | 0x10 | 0x11 | 0x12 | 0x14 | 0x20 | 0x23 | 0x24 => params,
        _ => 0x10,
    }
}

/// `BgSpot08Iceblock_NormalizeVector`: +z and `false` for a vector too short.
fn normalize_vector(v: Vec3) -> (Vec3, bool) {
    let magnitude = v.length();
    if magnitude < 0.001 { (Vec3::Z, false) } else { (v * (1.0 / magnitude), true) }
}

pub struct BgSpot08Iceblock {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub surface_normal: Vec3,
    pub normal_delta: Vec3,
    pub rotation_axis: Vec3,
    pub bob_phase_slow: i16,
    pub bob_phase_fast: i16,
    pub bob_incr_slow: i16,
    pub bob_incr_fast: i16,
    pub sink_offset: f32,
    pub bob_offset: f32,
}

impl BgSpot08Iceblock {
    /// `BgSpot08Iceblock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // schema: the whole params checked against the C's list, then their masked parts.
        actor.params = check_params(actor.params);
        let action = ACTION.get(actor.params);
        let col = if SHAPE.get(actor.params) != 0 { "gZorasFountainIceRampCol" } else { "gZorasFountainIcebergCol" };
        let flags = if action == 2 || action == 3 { DYNA_TRANSFORM_POS | DYNA_TRANSFORM_ROT_Y } else { 0 };
        let mut this = BgSpot08Iceblock {
            bg: set_bg_actor(play, &actor, OBJECT, col, flags),
            actor,
            action: Action::None,
            surface_normal: Vec3::Y,
            normal_delta: Vec3::ZERO,
            rotation_axis: Vec3::X,
            bob_phase_slow: 0,
            bob_phase_fast: 0,
            bob_incr_slow: 0,
            bob_incr_fast: 0,
            sink_offset: 0.0,
            bob_offset: 0.0,
        };
        if !play.save.adult {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.culling_volume_distance = 3000.0;
        this.actor.culling_volume_scale = 1000.0;
        this.actor.culling_volume_downward = 2200.0;
        match SIZE.get(this.actor.params) {
            0 => this.actor.scale = Vec3::splat(0.2),
            1 => this.actor.scale = Vec3::splat(0.1),
            2 => this.actor.scale = Vec3::splat(0.05),
            _ => {}
        }
        // (s32)(Rand_ZeroOne() * (0xFFFF + 0.5f)).
        this.bob_phase_slow = (play.rand.zero_one() * (65535.0 + 0.5)) as i32 as i16;
        this.bob_phase_fast = (play.rand.zero_one() * (65535.0 + 0.5)) as i32 as i16;
        match action {
            0 | 1 => this.action = Action::FloatNonrotating,
            2 => this.action = Action::FloatRotating,
            3 => this.spawn_twin_floe(play),
            _ => {}
        }
        Box::new(this)
    }

    /// `BgSpot08Iceblock_SpawnTwinFloe`: the pair's first spawns the second across from it.
    fn spawn_twin_floe(&mut self, play: &mut PlayState) {
        let home = self.actor.home_rot;
        let (sin, cos) = (sin_s(home.y) * 100.0, cos_s(home.y) * 100.0);
        if TWIN.get(self.actor.params) == 0 {
            let pos = self.actor.home_pos;
            let _ = play.actor_spawn_as_child(&mut self.actor, ACTOR_BG_SPOT08_ICEBLOCK, pos, [home.x, home.y, home.z], 0x123);
            self.actor.world_pos.x += sin;
            self.actor.world_pos.z += cos;
        } else {
            self.actor.world_pos.x -= sin;
            self.actor.world_pos.z -= cos;
        }
        self.action = Action::FloatOrbitingTwins;
    }

    /// `BgSpot08Iceblock_Bobbing`, `BgSpot08Iceblock_SinkUnderPlayer`,
    /// `BgSpot08Iceblock_SetWaterline`.
    fn float(&mut self, play: &PlayState) {
        self.bob_offset = (sin_s(self.bob_phase_slow) * 4.0) + (sin_s(self.bob_phase_fast) * 3.0);
        let step = match SIZE.get(self.actor.params) {
            0 => 0.15,
            1 => 0.2,
            _ => 0.4,
        };
        let target = if play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_ACTOR_ON_TOP) { -4.0 } else { 0.0 };
        step_to_f(&mut self.sink_offset, target, step);
        self.actor.world_pos.y = self.sink_offset + self.bob_offset + self.actor.home_pos.y;
    }

    /// `BgSpot08Iceblock_Roll`: the surface's normal, pushed by Link's weight, chance and its own
    /// uprightness, and the shape turned to it.
    fn roll(&mut self, play: &mut PlayState) {
        // schema: the action and the size together.
        let i = match self.actor.params & 0xFF {
            0x11 => 0,
            0x01 => 1,
            _ => 2,
        };
        let mut player_centroid_diff = player_pos(play) - self.actor.world_pos;
        player_centroid_diff.y -= 150.0 * self.actor.scale.y;
        let player_centroid_dist = player_centroid_diff.length();
        let nutation_x = (play.rand.zero_one() - 0.5) * (1.0 / 625.0);
        let nutation_z = (play.rand.zero_one() - 0.5) * (1.0 / 625.0);
        let random_nutation = Vec3::new(nutation_x, 0.0, nutation_z);
        let horizontal = Vec3::new(self.surface_normal.x, 0.0, self.surface_normal.z);
        let player_moment = if player_on_top(play, self.bg) && player_centroid_dist > 3.0 {
            (player_centroid_diff - horizontal) * ((INERTIAS[i] * player_centroid_dist) / self.actor.scale.x)
        } else {
            Vec3::ZERO
        };
        self.normal_delta = self.normal_delta + player_moment + horizontal * -0.01 + random_nutation;
        self.normal_delta.y = 0.0;
        let mut temp = self.surface_normal + self.normal_delta;
        temp.x *= DAMPING_FACTORS[i];
        temp.z *= DAMPING_FACTORS[i];
        let (normal, ok) = normalize_vector(temp);
        if ok {
            self.surface_normal = normal;
            // @bug (game): the sine against the deviation's square (Math3D_Dist1DSq), so it rolls
            // further than the angle named.
            let deviation = normal.z * normal.z + normal.x * normal.x;
            if ROLL_SINS[i] < deviation {
                let correction = ROLL_SINS[i] / deviation;
                self.surface_normal.x *= correction;
                self.surface_normal.y = ROLL_COSS[i];
                self.surface_normal.z *= correction;
            }
            let (axis, ok) = normalize_vector(Vec3::Y.cross(self.surface_normal));
            if ok {
                self.rotation_axis = axis;
            }
        } else {
            self.surface_normal = Vec3::Y;
        }
        // Math3D_Cos(&sVerticalVector, &surfaceNormal), Math_FAcosF.
        let cos = self.surface_normal.y / self.surface_normal.length();
        let mut mtx = MtxF::rotate_axis(crate::en_sw::f_acosf(cos), self.rotation_axis);
        mtx.rotate_y(binang_to_rad(self.actor.shape_rot.y));
        let [x, y, z] = mtx.to_yxz_rot_s(false);
        self.actor.shape_rot.x = x;
        self.actor.shape_rot.y = y;
        self.actor.shape_rot.z = z;
    }
}

impl ActorImpl for BgSpot08Iceblock {
    actor_base!();
    dyna_base!();

    /// `BgSpot08Iceblock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if play.rand.zero_one() < 0.05 {
            self.bob_incr_slow = play.rand.s16_offset(300, 100);
            self.bob_incr_fast = play.rand.s16_offset(800, 400);
        }
        self.bob_phase_slow = self.bob_phase_slow.wrapping_add(self.bob_incr_slow);
        self.bob_phase_fast = self.bob_phase_fast.wrapping_add(self.bob_incr_fast);
        match self.action {
            Action::None => return,
            Action::FloatNonrotating => {
                self.float(play);
                self.actor.shape_rot.y = self.actor.home_rot.y;
            }
            Action::FloatRotating => {
                self.float(play);
                self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(0x190);
                self.actor.shape_rot.y = self.actor.world_rot.y;
            }
            Action::FloatOrbitingTwins => {
                self.float(play);
                if TWIN.get(self.actor.params) == 0 {
                    self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(0x190);
                    let (sin, cos) = (sin_s(self.actor.world_rot.y) * 100.0, cos_s(self.actor.world_rot.y) * 100.0);
                    let home = self.actor.home_pos;
                    self.actor.world_pos.x = home.x + sin;
                    self.actor.world_pos.z = home.z + cos;
                    if let Some(child) = self.actor.child.and_then(|h| play.actors.actor_mut(h)) {
                        child.world_pos.x = home.x - sin;
                        child.world_pos.z = home.z - cos;
                    }
                }
                self.actor.shape_rot.y = self.actor.home_rot.y;
            }
        }
        self.roll(play);
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }

    /// `BgSpot08Iceblock_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let dl = if SHAPE.get(self.actor.params) != 0 { "gZorasFountainIceRampDL" } else { "gZorasFountainIcebergDL" };
        crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
    }
}
