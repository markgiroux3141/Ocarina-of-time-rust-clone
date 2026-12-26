//! `Bg_Jya_Ironobj` (`ovl_Bg_Jya_Ironobj/z_bg_jya_ironobj.c`): the pillars and the thrones the Iron
//! Knuckle's axe breaks: `object_jya_iron`'s `gPillarCol`, `gPillarDL`, `gThroneCol`, `gThroneDL`.
//!
//! Its cylinder takes enemies' attacks; only an `En_Ik`'s breaks it, thrown the way of the swing (its
//! `unk_2FF`: down, left to right, right to left): eight `Bg_Jya_Haheniron` chunks (and a pillar's
//! top and foot), 32 fragments, dust, three hearts.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's rooms 10 and 20 (a throne and pillars each), the Gerudo Training
//! Ground, the boss's anteroom.
//!
//! Params: `kind` bit 0.
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_jya_haheniron::{ACTOR_BG_JYA_HAHENIRON, CHUNK_DL};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::en_item00::{ITEM00_RECOVERY_HEART, item_drop_collectible};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_IRONOBJ` (`actor_table.h`: 0x0169).
pub const ACTOR_BG_JYA_IRONOBJ: i16 = 0x0169;

/// `Bg_Jya_Ironobj_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_IRONOBJ, name: "Bg_Jya_Ironobj", category: ACTORCAT_PROP, flags: 0, object: OBJECT_IRON, schema: &SCHEMA };

pub const KIND: Field = Field::params("kind", 0, 1, Kind::Named(&[(0, "a pillar"), (1, "the throne")]), "which");

/// Bg_Jya_Ironobj's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit` (the throne's 40 across, 100 up).
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_ENEMY, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 30, height: 150, y_shift: 0, pos: [0, 0, 0] },
};
/// `sCollisionHeaders`, `sOpaDL`.
const COLS: [&str; 2] = ["gPillarCol", "gThroneCol"];
const DLS: [&str; 2] = ["gPillarDL", "gThroneDL"];
/// `D_808994D8`: the way each attack throws it, from the Iron Knuckle's.
const ATTACK_YAWS: [i16; 4] = [0x8700u16 as i16, 0x4000, 0xC000u16 as i16, 0x0000];
/// `D_808994E0`, `D_808994F0`, `D_80899500` (the throne's are the same).
const SCALES: [i16; 8] = [5, 8, 11, 14, 17, 20, 23, 26];
const LIVES: [i16; 8] = [18, 26, 34, 42, 50, 60, 70, 80];
const ARG6S: [i16; 8] = [48, 42, 36, 32, 28, 24, 20, 16];

pub struct BgJyaIronobj {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub collider: ColliderCylinder,
}

impl BgJyaIronobj {
    fn kind(&self) -> usize {
        KIND.get(self.actor.params) as usize
    }

    /// `BgJyaIronobj_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        let kind = KIND.get(actor.params) as usize;
        // BgJyaIronobj_InitCylinder.
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        if kind == 1 {
            collider.dim.radius = 40;
            collider.dim.height = 100;
        }
        collider.update(&actor);
        let bg = set_bg_actor(play, &actor, OBJECT_IRON, COLS[kind], 0);
        Box::new(BgJyaIronobj { actor, bg, collider })
    }

    /// `BgJyaIronobj_SpawnPillarParticles`, `BgJyaIronobj_SpawnThroneParticles`: `attack` the Iron
    /// Knuckle's `unk_2FF`, `ik_pos` its place.
    pub fn spawn_particles(&self, play: &mut PlayState, attack: i16, ik_pos: Vec3) {
        if !(1..=3).contains(&attack) {
            log::warn!("Bg_Jya_Ironobj: I don't know how to attack ({attack})");
            return;
        }
        let throne = self.kind() == 1;
        let wp = self.actor.world_pos;
        let rot_y = eng_math::vec3f_yaw(wp, ik_pos).wrapping_add(ATTACK_YAWS[attack as usize - 1]);
        for _ in 0..8 {
            let up = if throne { 10.0 } else { 20.0 };
            let y = play.rand.zero_one() * 80.0 + wp.y + up;
            let yaw = ((play.rand.zero_one() * 16384.0) as i32 as i16).wrapping_add(rot_y).wrapping_sub(0x2000);
            if let Ok(h) = play.actor_spawn(ACTOR_BG_JYA_HAHENIRON, Vec3::new(wp.x, y, wp.z), [0, yaw, 0], 0) {
                let speed = play.rand.zero_one() * 8.0 + 9.0;
                let vy = play.rand.zero_one() * 10.0 + 6.0;
                if let Some(a) = play.actors.actor_mut(h) {
                    a.speed_xz = speed;
                    a.velocity.y = vy;
                }
            }
        }
        if !throne {
            let _ = play.actor_spawn(ACTOR_BG_JYA_HAHENIRON, wp + Vec3::Y * 150.0, [0, 0, 0], 1);
            let _ = play.actor_spawn(ACTOR_BG_JYA_HAHENIRON, wp, [0, 0, 0], 2);
        }
        let (sins, coss) = (sin_s(rot_y), cos_s(rot_y));
        for j in 0..32usize {
            let k = j & 7;
            let r = play.rand.zero_one();
            let arg5 = if r < 0.1 {
                0x60
            } else if r < 0.8 {
                0x40
            } else {
                0x20
            };
            let pos = if throne {
                let x = wp.x + (play.rand.zero_one() * 40.0 - 20.0);
                Vec3::new(x, wp.y + (3.75 * j as f32), wp.z + (play.rand.zero_one() * 40.0 - 20.0))
            } else {
                Vec3::new(wp.x, wp.y + ((4.375 * j as f32) + 10.0), wp.z)
            };
            let spread = (j as f32 - 15.5).abs() * (1.0 / 31.0) + 0.5;
            let mut side = |along: f32| 2.0 * ((play.rand.zero_one() * 6.0) - 3.0) + (play.rand.zero_one() * along * 8.0 * spread);
            let x = side(sins);
            let y = (play.rand.zero_one() * 8.0) - 3.0;
            let mut side = |along: f32| 2.0 * ((play.rand.zero_one() * 6.0) - 3.0) + (play.rand.zero_one() * along * 8.0 * spread);
            let vel = Vec3::new(x, y, side(coss));
            play.with_ss(|ss| ss.kakera_spawn(pos, vel, pos, -350, arg5, ARG6S[k], 4, 0, SCALES[k], 0, 5, LIVES[k] as i32, KAKERA_COLOR_NONE, OBJECT_JYA_IRON, Some((OBJECT_IRON, CHUNK_DL))));
            if play.rand.zero_one() < 0.26 {
                func_80033480(play, pos, 200.0, 1, SCALES[k] * 4 + 60, SCALES[k] * 4 + 80, 1);
            }
        }
    }
}

impl ActorImpl for BgJyaIronobj {
    actor_base!();
    dyna_base!();

    /// `BgJyaIronobj_Update` (`func_808992E8`).
    fn update(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let Some((attack, ik_pos)) = self.collider.base.ac.and_then(|h| iron_knuckle(play, h)) else { return };
        self.spawn_particles(play, attack, ik_pos);
        let wp = self.actor.world_pos;
        play.sfx_source_play_sfx_at_fixed_world_pos(wp, 80, NA_SE_EN_IRONNACK_BREAK_PILLAR);
        for i in 0..3 {
            item_drop_collectible(play, wp + Vec3::Y * (20.0 + 18.0 * i as f32), ITEM00_RECOVERY_HEART);
        }
        self.actor.kill();
    }

    /// `BgJyaIronobj_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT_IRON, DLS[self.kind()], rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}

/// The `En_Ik` at `h`, if it's one: its attack (`unk_2FF`) and place.
fn iron_knuckle(play: &PlayState, h: oot_game::actor_ctx::ActorHandle) -> Option<(i16, Vec3)> {
    let ik = play.actors.downcast::<crate::en_ik::EnIk>(h)?;
    Some((ik.unk_2ff as i16, ik.actor.world_pos))
}
