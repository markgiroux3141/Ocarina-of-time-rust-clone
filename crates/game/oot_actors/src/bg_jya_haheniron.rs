//! `Bg_Jya_Haheniron` (`ovl_Bg_Jya_Haheniron/z_bg_jya_haheniron.c`): what an Iron Knuckle's axe leaves of a
//! pillar or a throne (`Bg_Jya_Ironobj` spawns them): `object_jya_iron`'s `gObjectJyaIronDL_000880` (a
//! chunk), `_000AE0` (the pillar's top) and `_000600` (its foot).
//!
//! A chunk flies till it hits the ground, a wall or Link (4 of damage) and bursts into five, or goes
//! after 60 frames. The top is to drop after 8 frames and burst at 17; the foot bursts at 17 with
//! `NA_SE_EN_IRONNACK_BREAK_PILLAR2`.
//!
//! The whole overlay is ported. @bug (game): the top's burst is behind `timer >= 8`'s else, never
//! reached (`BgJyaHaheniron_PillarCrumble`): it falls on, turning, through the floor for good.
//!
//! The original's: spawned only.
//!
//! Params: `part` (all of `params`).
//! Flags: none.

use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::model_matrix;
use crate::bg_mori::actor_base;
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_HAHENIRON` (`actor_table.h`: 0x018F).
pub const ACTOR_BG_JYA_HAHENIRON: i16 = 0x018F;

/// `Bg_Jya_Haheniron_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_HAHENIRON, name: "Bg_Jya_Haheniron", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT_IRON, schema: &SCHEMA };

pub const PART: Field = Field::whole("part", Kind::Named(&[(0, "a chunk, thrown"), (1, "the pillar's top"), (2, "the pillar's foot")]), "which piece; past 2 it reads past its tables");

/// Bg_Jya_Haheniron's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PART], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sJntSphInit`, `sJntSphElementsInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_JNTSPH };
const ELEMENT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 10 },
    scale: 100,
};
/// `sKakeraScales`; `D_80898794` (the scales by part); the lists.
const KAKERA_SCALES: [i16; 5] = [5, 8, 11, 14, 17];
const PART_SCALES: [f32; 3] = [0.13, 0.1, 0.1];
pub const CHUNK_DL: &str = "gObjectJyaIronDL_000880";
const DLS: [&str; 3] = [CHUNK_DL, "gObjectJyaIronDL_000AE0", "gObjectJyaIronDL_000600"];

pub struct BgJyaHaheniron {
    pub actor: Actor,
    pub collider: ColliderJntSph,
    pub timer: i16,
}

/// `BgJyaHaheniron_SpawnFragments`: five, a fifth of a turn apart, and dust.
fn spawn_fragments(play: &mut PlayState, at: Vec3, vel: Vec3) {
    play.with_ss(|ss| {
        let mut angle = 0i16;
        for scale in KAKERA_SCALES {
            let r = ss.rand.zero_one() * 10.0;
            let v = Vec3::new((sin_s(angle) * r) + vel.x, (ss.rand.zero_one() * 10.0) + vel.y, (cos_s(angle) * r) + vel.z);
            let r = ss.rand.zero_one();
            let arg5 = if r < 0.2 {
                96
            } else if r < 0.8 {
                64
            } else {
                32
            };
            ss.kakera_spawn(at, v, at, -350, arg5, 40, 4, 0, scale, 0, 20, 40, KAKERA_COLOR_NONE, OBJECT_JYA_IRON, Some((OBJECT_IRON, CHUNK_DL)));
            angle = angle.wrapping_add(0x3333);
        }
    });
    func_80033480(play, at + vel * 5.0, 100.0, 4, 100, 160, 1);
}

impl BgJyaHaheniron {
    fn part(&self) -> i16 {
        PART.value(self.actor.params) as i16
    }

    /// `BgJyaHaheniron_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.gravity = -2.0;
        actor.min_velocity_y = -15.0;
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        match PART_SCALES.get(PART.value(actor.params) as usize) {
            Some(&s) => actor.scale = Vec3::splat(s),
            None => actor.kill(),
        }
        if PART.value(actor.params) == 0 {
            actor.shape_rot.z = (play.rand.zero_one() * 65535.0) as i32 as i16;
        }
        Box::new(BgJyaHaheniron { actor, collider: ColliderJntSph::new(&JNT_SPH_INIT, &[ELEMENT]), timer: 0 })
    }

    /// `BgJyaHaheniron_ChairCrumble`.
    fn chair_crumble(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 5.0, 8.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_7);
        let hit_link = self.collider.base.at_flags & AT_HIT != 0 && self.collider.base.at.is_some() && self.collider.base.at == play.player;
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_WALL) != 0 || hit_link {
            let v = self.actor.velocity;
            let x = -play.rand.zero_one() * v.x;
            let y = -play.rand.zero_one() * v.y;
            let z = -play.rand.zero_one() * v.z;
            spawn_fragments(play, self.actor.world_pos, Vec3::new(x, y, z));
            self.actor.kill();
        } else if self.timer > 60 {
            self.actor.kill();
        } else {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x4B0);
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(0xFA0);
    }
}

impl ActorImpl for BgJyaHaheniron {
    actor_base!();

    /// `BgJyaHaheniron_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_add(1);
        match self.part() {
            0 => self.chair_crumble(play),
            1 => {
                // BgJyaHaheniron_PillarCrumble. @bug (game): its end, at 17, is never reached.
                if self.timer >= 8 {
                    self.actor.move_forward();
                }
                self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x258);
                self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(0x3E8);
            }
            _ => {
                // BgJyaHaheniron_RubbleCollide.
                if self.timer >= 17 {
                    spawn_fragments(play, self.actor.world_pos, Vec3::Y * 8.0);
                    play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 80, NA_SE_EN_IRONNACK_BREAK_PILLAR2);
                    self.actor.kill();
                }
            }
        }
    }

    /// `BgJyaHaheniron_Draw`'s `Collider_UpdateSpheres`.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.part() == 0 {
            self.collider.update_spheres(0, &model_matrix(&self.actor));
        }
    }

    /// `BgJyaHaheniron_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if let Some(dl) = DLS.get(self.part() as usize) {
            crate::gfx_draw_dlist_opa(out, OBJECT_IRON, dl, rs);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
