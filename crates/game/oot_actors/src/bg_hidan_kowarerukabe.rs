//! `Bg_Hidan_Kowarerukabe` (`ovl_Bg_Hidan_Kowarerukabe/z_bg_hidan_kowarerukabe.c`): the Fire
//! Temple's floor and walls a bomb breaks: DynaPoly actors of `object_hidan_objects`
//! (`gFireTempleCrackedStoneFloorCol`/`DL`, `gFireTempleBombableWallCol`/`DL`,
//! `gFireTempleLargeBombableWallCol`/`DL`).
//!
//! A sphere (80, 45 or 80 across its middle; the walls' 50 up) only explosions touch (0x00000008):
//! 25 pieces (`gBrownFragmentDL`) over it, dust, `NA_SE_EV_EXPLOSION` (the floor) or
//! `NA_SE_EV_WALL_BROKEN` 40 frames where it was, `NA_SE_SY_CORRECT_CHIME`, its switch flag set. Set at
//! init, or its type past 2, it isn't there.
//!
//! The whole overlay is ported. @bug (game): the walls' pieces' odd bit is tested with
//! `Rand_ZeroOne() < 5.0f`, always so.
//!
//! The original's: the Fire Temple: rooms 1 (a wall), 5 (the floor, a large wall) and 10 (a large
//! wall).
//!
//! Params: `type` bits 0 to 7 (0 the cracked floor, 1 a wall, 2 a large one); `switchFlag` bits 8 to
//! 13; bits 14 and 15 not read.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_get_collided_explosive, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_EXPLOSION, NA_SE_EV_WALL_BROKEN, NA_SE_SY_CORRECT_CHIME};
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, OBJECT, dyna_base, target_element};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::obj_kibako::OBJECT_GAMEPLAY_DANGEON_KEEP;

/// `ACTOR_BG_HIDAN_KOWARERUKABE` (`actor_table.h`: 0x00CF).
pub const ACTOR_BG_HIDAN_KOWARERUKABE: i16 = 0x00CF;

/// `FireTempleBombableObjectsType`.
pub const CRACKED_STONE_FLOOR: usize = 0;
pub const BOMBABLE_WALL: usize = 1;
pub const LARGE_BOMBABLE_WALL: usize = 2;

/// `Bg_Hidan_Kowarerukabe_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_KOWARERUKABE, name: "Bg_Hidan_Kowarerukabe", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "a cracked stone floor"), (1, "a wall"), (2, "a large wall")]), "which; past 2 it isn't there");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set when it's blown up; set at init, it's gone");
pub const UNUSED: Field = Field::params("unused", 14, 2, Kind::Unused, "not read");

/// Bg_Hidan_Kowarerukabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, UNUSED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it breaks; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `collisionHeaders`, `sBreakableWallDLists`, `sphereRadii`, `sphereYPositions` (model units),
/// `actorYPosOffsets`.
const COLS: [&str; 3] = ["gFireTempleCrackedStoneFloorCol", "gFireTempleBombableWallCol", "gFireTempleLargeBombableWallCol"];
const DLS: [&str; 3] = ["gFireTempleCrackedStoneFloorDL", "gFireTempleBombableWallDL", "gFireTempleLargeBombableWallDL"];
pub const SPHERE_RADII: [i16; 3] = [80, 45, 80];
pub const SPHERE_Y_POSITIONS: [i16; 3] = [0, 500, 500];
pub const ACTOR_Y_POS_OFFSETS: [f32; 3] = [0.7, 0.0, 0.0];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_JNTSPH };

pub struct BgHidanKowarerukabe {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub collider: ColliderJntSph,
}

impl BgHidanKowarerukabe {
    fn ty(&self) -> usize {
        TYPE.get(self.actor.params) as usize
    }

    /// `BgHidanKowarerukabe_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let ty = TYPE.get(actor.params) as usize;
        if ty > LARGE_BOMBABLE_WALL {
            // The C reads past its collision table first.
            // schema: named in the error.
            log::error!("Error : arg_data for the Fire Temple breakable wall cannot be determined (arg_data {:#06x})", actor.params);
            actor.kill();
            return Box::new(BgHidanKowarerukabe { actor, bg: eng_collision::dyna::BG_ACTOR_MAX, collider: ColliderJntSph::default() });
        }
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.kill();
            return Box::new(BgHidanKowarerukabe { actor, bg: eng_collision::dyna::BG_ACTOR_MAX, collider: ColliderJntSph::default() });
        }
        // sInitChain.
        actor.culling_volume_distance = 2000.0;
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_downward = 1000.0;
        actor.scale = Vec3::splat(0.1);
        // BgHidanKowarerukabe_InitColliderSphere.
        let element = ColliderJntSphElementInit {
            info: target_element(0x0000_0008, ACELEM_ON),
            limb: 0,
            model_sphere: Sphere16 { center: [0, SPHERE_Y_POSITIONS[ty], 0], radius: SPHERE_RADII[ty] },
            scale: 100,
        };
        // BgHidanKowarerukabe_OffsetActorYPos.
        actor.world_pos.y = ACTOR_Y_POS_OFFSETS[ty] + actor.home_pos.y;
        let bg = set_bg_actor(play, &actor, OBJECT, COLS[ty], 0);
        Box::new(BgHidanKowarerukabe { actor, bg, collider: ColliderJntSph::new(&JNT_SPH_INIT, &[element]) })
    }

    /// `BgHidanKowarerukabe_SpawnDust`.
    fn spawn_dust(&self, play: &mut PlayState) {
        let wp = self.actor.world_pos;
        func_80033480(play, wp + Vec3::Y * 10.0, 0.0, 0, 600, 300, 1);
        let x = ((play.rand.zero_one() - 0.5) * 80.0) + wp.x;
        let y = (play.rand.zero_one() * 100.0) + wp.y;
        let z = ((play.rand.zero_one() - 0.5) * 80.0) + wp.z;
        func_80033480(play, Vec3::new(x, y, z), 100.0, 4, 200, 250, 1);
    }

    /// `BgHidanKowarerukabe_FloorBreak`: five by five, 24 apart, thrown up to 30.
    fn floor_break(&self, play: &mut PlayState) {
        let wp = self.actor.world_pos;
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        play.with_ss(|ss| {
            for i in 0..5 {
                for j in 0..5 {
                    let (a, b) = ((24 * (i - 2)) as f32, (24 * (j - 2)) as f32);
                    let pos = Vec3::new((b * sn) + (a * cs) + wp.x, wp.y + 10.0, (b * cs) - (a * sn) + wp.z);
                    let a = 8.0 * ss.rand.zero_one() * (i - 2) as f32;
                    let b = 8.0 * ss.rand.zero_one() * (j - 2) as f32;
                    let velocity = Vec3::new((b * sn) + (a * cs), 30.0 * ss.rand.zero_one(), (b * cs) - (a * sn));
                    let scale = (((ss.rand.zero_one() - 0.5) * 11.0 * 1.4) + 11.0) as i16;
                    let arg5 = if (i == 0 || i == 4) && (j == 0 || j == 4) { 65 } else { 64 };
                    ss.kakera_spawn(pos, velocity, wp, -550, arg5, 15, 15, 0, scale, 2, 16, 100, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_DANGEON_KEEP, Some((crate::obj_kibako::OBJECT, "gBrownFragmentDL")));
                }
            }
        });
    }

    /// `func_8088A67C` and `BgHidanKowarerukabe_LargeWallBreak`: five rows of five.
    fn wall_break(&self, play: &mut PlayState, large: bool) {
        // The rows' and pieces' spacing, their speeds (across, up), size, its spread, where the slow
        // turn starts, gravity.
        let (row, col, side, up, size, spread, slow, gravity) = if large { (24, 28, 6.0, 34.0, 14.0, 1.6, 21, -650) } else { (20, 16, 3.0, 18.0, 11.0, 1.4, 15, -540) };
        let wp = self.actor.world_pos;
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        play.with_ss(|ss| {
            for i in 0..5 {
                for j in 0..5 {
                    let a = (col * (j - 2)) as f32;
                    let pos = Vec3::new((a * cs) + wp.x, (row * i) as f32 + wp.y, -(a * sn) + wp.z);
                    let a: f32 = side * ss.rand.zero_one() * (j - 2) as f32;
                    let b = 6.0 * ss.rand.zero_one();
                    let velocity = Vec3::new((b * sn) + (a * cs), up * ss.rand.zero_one(), (b * cs) - (a * sn));
                    let scale = (((ss.rand.zero_one() - 0.5) * size * spread) + size) as i16;
                    // @bug (game): Rand_ZeroOne() < 5.0f, always so.
                    let _ = ss.rand.zero_one();
                    let arg5 = if scale >= slow { 32 } else { 64 } | 1;
                    ss.kakera_spawn(pos, velocity, wp, gravity, arg5, 20, 20, 0, scale, 2, 32, 100, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_DANGEON_KEEP, Some((crate::obj_kibako::OBJECT, "gBrownFragmentDL")));
                }
            }
        });
    }
}

impl ActorImpl for BgHidanKowarerukabe {
    actor_base!();
    dyna_base!();

    /// `BgHidanKowarerukabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if actor_get_collided_explosive(play, &mut self.collider.base).is_some() {
            // BgHidanKowarerukabe_Break.
            match self.ty() {
                CRACKED_STONE_FLOOR => self.floor_break(play),
                ty => self.wall_break(play, ty == LARGE_BOMBABLE_WALL),
            }
            self.spawn_dust(play);
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            let sfx = if self.ty() == CRACKED_STONE_FLOOR { NA_SE_EV_EXPLOSION } else { NA_SE_EV_WALL_BROKEN };
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, sfx);
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.actor.kill();
            return;
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// `BgHidanKowarerukabe_Draw`'s `Collider_UpdateSpheres`.
    fn draw_update(&mut self, _play: &mut PlayState) {
        self.collider.update_spheres(0, &bg_hidan::model_matrix(&self.actor));
    }

    /// `BgHidanKowarerukabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if let Some(dl) = DLS.get(self.ty()) {
            bg_hidan::draw_opa(out, dl, rs);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
