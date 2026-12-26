//! `Bg_Hidan_Rsekizou` (`ovl_Bg_Hidan_Rsekizou/z_bg_hidan_rsekizou.c`): the Fire Temple's turning
//! stone flamethrower: a DynaPoly actor of `object_hidan_objects`
//! (`gFireTempleSpinningFlamethrowerCol`, `gFireTempleSpinningFlamethrowerDL`).
//!
//! It turns 0x180 a frame, a trail of four growing fireballs out of each of its two mouths, bending
//! behind the turn (1500 a ball); three spheres a side hurt 4 with fire. `NA_SE_EV_FIRE_PILLAR`.
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple: two in room 10, at (-1057, 2800, -360 and 360).
//!
//! Params: none.
//! Flags: none.

use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, Fire, NA_SE_EV_FIRE_PILLAR, OBJECT, dyna_base, flame_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HIDAN_RSEKIZOU` (`actor_table.h`: 0x0044).
pub const ACTOR_BG_HIDAN_RSEKIZOU: i16 = 0x0044;

/// `Bg_Hidan_Rsekizou_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_RSEKIZOU, name: "Bg_Hidan_Rsekizou", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "not read");

/// Bg_Hidan_Rsekizou's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

const fn element(center: [i16; 3], radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit { info: flame_element(0, OCELEM_NONE), limb: 1, model_sphere: Sphere16 { center, radius }, scale: 100 }
}
/// `sJntSphElementsInit` (world units).
pub const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 6] =
    [element([0, 30, 40], 25), element([-35, 32, 77], 32), element([-80, 35, 130], 42), element([0, 30, -40], 25), element([35, 32, -77], 32), element([80, 35, -130], 42)];
/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };

pub struct BgHidanRsekizou {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub bend_frame: i16,
    pub burn_frame: i16,
    pub collider: ColliderJntSph,
}

impl BgHidanRsekizou {
    /// `BgHidanRsekizou_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_distance = 1500.0;
        let bg = set_bg_actor(play, &actor, OBJECT, "gFireTempleSpinningFlamethrowerCol", 0);
        let mut collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        for e in &mut collider.elements {
            e.dim.world_sphere.radius = e.dim.model_sphere.radius;
        }
        Box::new(BgHidanRsekizou { actor, bg, bend_frame: 0, burn_frame: 0, collider })
    }

    /// `BgHidanRsekizou_DrawFireball`: `frame` out from the mouth, `a` 0 the back one, 1 the front.
    fn draw_fireball(rs: &RenderState, view: &ViewInfo, out: &mut DrawOut, frame: i32, a: i32) {
        let [bend_frame, burn_frame] = rs.switches[..] else { return };
        let angle = rs.rot[1].wrapping_sub(((frame + 1) * 1500) as i16);
        let sign = if a == 0 { -1.0 } else { 1.0 };
        let bend = (3 - bend_frame as i32) as f32 * (1.0 / 3.0);
        let (pos, scale) = bg_hidan::statue_fireball(rs.pos, frame, bend, sign * sin_s(angle), sign * cos_s(angle));
        Fire::Fireball.draw(out, (burn_frame as usize + frame as usize) % 8, bg_hidan::fireball_matrix(pos, scale, view.billboard));
    }
}

impl ActorImpl for BgHidanRsekizou {
    actor_base!();
    dyna_base!();

    /// `BgHidanRsekizou_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.burn_frame = (self.burn_frame + 1) % 8;
        if self.bend_frame != 0 {
            self.bend_frame -= 1;
        }
        if self.bend_frame == 0 {
            self.bend_frame = 3;
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x180);
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let home = self.actor.home_pos;
        for e in &mut self.collider.elements {
            e.dim.world_sphere.center = bg_hidan::turned_center(home, e.dim.model_sphere.center, sn, cs);
        }
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        self.actor.play_sfx_flagged(NA_SE_EV_FIRE_PILLAR - SFX_FLAG);
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.bend_frame as u32, self.burn_frame as u32];
        rs
    }

    /// `BgHidanRsekizou_Draw`: the further trail first.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, "gFireTempleSpinningFlamethrowerDL", rs);
        let far = if play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_sub(0x2E6C) >= 0 { 0 } else { 1 };
        for i in (0..4).rev() {
            Self::draw_fireball(rs, view, out, i, far);
        }
        for i in 0..4 {
            Self::draw_fireball(rs, view, out, i, 1 - far);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
