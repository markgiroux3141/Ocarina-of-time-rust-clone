//! `Bg_Hidan_Sekizou` (`ovl_Bg_Hidan_Sekizou/z_bg_hidan_sekizou.c`): the Fire Temple's standing stone
//! flamethrowers: DynaPoly actors of `object_hidan_objects`
//! (`gFireTempleStationaryFlamethrowerShortCol`/`DL`, `gFireTempleStationaryFlamethrowerTallCol`/`DL`).
//!
//! - **Params 0, the short one**: two flames an eighth of a turn to either side, 36 frames on, 36 off.
//! - **Else, the tall one**: a flame from whichever of its four faces Link is before: within 300 of
//!   it, within 80 of its axis; it starts and ends over 4 frames, 35 at least.
//!
//! A flame is up to four fireballs, growing outwards, three spheres of 4 fire damage that also push;
//! struck, Link is thrown (5, no more damage) along the way out of it (`func_8088D750`).
//! `NA_SE_EV_FIRE_PILLAR`.
//!
//! The whole overlay is ported. @bug (game): the knockback within 200 of the tall one doesn't take
//! its facing off.
//!
//! The original's: the Fire Temple's room 10: a tall one (params 0x4000), a short one.
//!
//! Params: `type`, the whole params (0 the short one; else the tall one).
//! Flags: none.

use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, Fire, NA_SE_EV_FIRE_PILLAR, OBJECT, dyna_base, flame_element};
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};

/// `ACTOR_BG_HIDAN_SEKIZOU` (`actor_table.h`: 0x0045).
pub const ACTOR_BG_HIDAN_SEKIZOU: i16 = 0x0045;

/// `Bg_Hidan_Sekizou_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_SEKIZOU, name: "Bg_Hidan_Sekizou", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "short: two flames, on and off"), (0x4000, "tall: a flame at Link from four faces")]), "0 the short one, else the tall one");

/// Bg_Hidan_Sekizou's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

const fn element(z: i16, y: i16, radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit { info: flame_element(0, OCELEM_ON), limb: 1, model_sphere: Sphere16 { center: [0, y, z], radius }, scale: 100 }
}
/// `sJntSphElementsInit` (world units): two flames' three.
pub const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 6] = [element(40, 30, 23), element(87, 32, 30), element(150, 35, 40), element(40, 30, 23), element(87, 32, 30), element(150, 35, 40)];
/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };

pub struct BgHidanSekizou {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `unk_168`: each flame's frames (the short one's first: 36 to -36, on above 0).
    pub unk_168: [i16; 4],
    /// `unk_170`: the flame's swell, 4 to 1.
    pub unk_170: i16,
    pub collider: ColliderJntSph,
}

/// `func_8088DE08`: the faces from the furthest, for the camera's yaw and its own.
pub fn func_8088de08(cam_yaw: i16, yaw: i16) -> [usize; 4] {
    let diff = cam_yaw.wrapping_sub(yaw) as i32;
    if diff.abs() <= 0x2000 {
        [0, 1, 3, 2]
    } else if diff.abs() >= 0x6000 {
        [2, 3, 1, 0]
    } else if diff > 0x2000 {
        [1, 0, 2, 3]
    } else {
        [3, 2, 0, 1]
    }
}

impl BgHidanSekizou {
    fn tall(&self) -> bool {
        TYPE.get(self.actor.params) != 0
    }

    /// `BgHidanSekizou_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain, sColChkInfoInit.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_distance = 1500.0;
        actor.col_chk_info.health = 1;
        actor.col_chk_info.cyl_radius = 40;
        actor.col_chk_info.cyl_height = 240;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        let mut collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        for e in &mut collider.elements {
            e.dim.world_sphere.radius = e.dim.model_sphere.radius;
        }
        let mut this = BgHidanSekizou { actor, bg: 0, unk_168: [0; 4], unk_170: 0, collider };
        let col = if !this.tall() {
            this.unk_168[0] = 36;
            let yaw = this.actor.shape_rot.y;
            this.func_8088cec0(0, yaw.wrapping_add(0x2000));
            this.func_8088cec0(1, yaw.wrapping_sub(0x2000));
            "gFireTempleStationaryFlamethrowerShortCol"
        } else {
            "gFireTempleStationaryFlamethrowerTallCol"
        };
        this.bg = set_bg_actor(play, &this.actor, OBJECT, col, 0);
        Box::new(this)
    }

    /// `func_8088CEC0`: three of the spheres along a flame at `yaw`, on.
    fn func_8088cec0(&mut self, flame: usize, yaw: i16) {
        let (sn, cs) = (sin_s(yaw), cos_s(yaw));
        for e in &mut self.collider.elements[flame * 3..flame * 3 + 3] {
            e.dim.world_sphere.center = bg_hidan::turned_center(self.actor.home_pos, e.dim.model_sphere.center, sn, cs);
            e.info.at_elem_flags |= ATELEM_ON;
            e.info.oc_elem_flags |= OCELEM_ON;
        }
    }

    /// `func_8088D434`: the tall one's flames.
    fn func_8088d434(&mut self, play: &PlayState) {
        let is_close = self.actor.xz_dist_to_player < 300.0;
        let d = self.actor.world_pos - player_pos(play);
        let is_aligned = [d.x.abs() < 80.0, d.z.abs() < 80.0];
        let mut lit = 0;
        for i in 0..4usize {
            let face = (i as i32 * 0x4000) as i16;
            if self.unk_168[i] != 0 {
                self.unk_168[i] -= 1;
            }
            let diff = self.actor.yaw_towards_player.wrapping_sub(face) as i32;
            if is_aligned[i % 2] && is_close && diff.abs() <= 0x4000 {
                if self.unk_168[i] < 4 {
                    self.unk_168[i] = 35 - self.unk_168[i];
                }
                let yaw = self.actor.shape_rot.y.wrapping_add(face);
                self.func_8088cec0(lit.min(1), yaw);
                lit += 1;
            }
        }
        for e in self.collider.elements.iter_mut().skip(3 * lit) {
            e.info.at_elem_flags &= !ATELEM_ON;
            e.info.oc_elem_flags &= !OCELEM_ON;
        }
    }

    /// `func_8088D750`: which way Link's thrown.
    pub fn func_8088d750(&self) -> i16 {
        let to_player = self.actor.yaw_towards_player;
        let yaw = self.actor.shape_rot.y;
        if self.actor.xz_dist_to_player > 200.0 {
            to_player
        } else if !self.tall() {
            let diff = to_player.wrapping_sub(yaw);
            yaw.wrapping_add(match diff {
                d if d > 0x2000 => 0x6000,
                d if d < -0x2000 => -0x6000,
                d if d > 0 => -0x2000,
                _ => 0x2000,
            })
        } else {
            match to_player {
                d if d > 0x6000 => 0x4000,
                d if d > 0x4000 => i16::MIN,
                d if d > 0x2000 => 0,
                d if d > 0 => 0x4000,
                d if d < -0x6000 => -0x4000,
                d if d < -0x4000 => i16::MIN,
                d if d < -0x2000 => 0,
                _ => -0x4000,
            }
        }
    }

    /// `func_8088DC50`: a flame at `yaw`, `timer` of its frames left: its fireballs from the furthest,
    /// starting over the last 4 and going over the first.
    fn draw_flame(rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut, yaw: i16, timer: i32) {
        let Some(&unk_170) = rs.switches.first() else { return };
        let (first, end) = if timer < 4 { (4 - timer, 4) } else { (0, (36 - timer).min(4)) };
        let (sn, cs) = (sin_s(yaw), cos_s(yaw));
        // func_8088D9F4.
        let mut ball = |i: i32| {
            let bend = (4 - unk_170 as i32) as f32 / 4.0;
            let (pos, scale) = bg_hidan::statue_fireball(rs.pos, i, bend, sn, cs);
            Fire::Fireball.draw(out, ((timer + i) % 8) as usize, bg_hidan::fireball_matrix(pos, scale, view.billboard));
        };
        if (play.cam_dir_yaw().wrapping_sub(yaw) as i32).abs() < 0x4000 {
            (first..end).rev().for_each(&mut ball);
        } else {
            (first..end).for_each(&mut ball);
        }
    }
}

impl ActorImpl for BgHidanSekizou {
    actor_base!();
    dyna_base!();

    /// `BgHidanSekizou_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.unk_170 != 0 {
            self.unk_170 -= 1;
        }
        if self.unk_170 == 0 {
            self.unk_170 = 4;
        }
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            actor_set_player_knockback_large_no_damage(play, 5.0, self.func_8088d750(), 1.0);
        }
        if self.tall() {
            self.func_8088d434(play);
        } else {
            // func_8088D720.
            self.unk_168[0] -= 1;
            if self.unk_168[0] <= -36 {
                self.unk_168[0] = 36;
            }
        }
        if self.unk_168.iter().any(|&t| t > 0) {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            self.actor.play_sfx_flagged(NA_SE_EV_FIRE_PILLAR - SFX_FLAG);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = std::iter::once(self.unk_170).chain(self.unk_168).map(|v| v as i32 as u32).collect();
        rs
    }

    /// `BgHidanSekizou_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, if self.tall() { "gFireTempleStationaryFlamethrowerTallDL" } else { "gFireTempleStationaryFlamethrowerShortDL" }, rs);
        let yaw = rs.rot[1];
        let timer = |i: usize| rs.switches.get(i + 1).map_or(0, |&t| t as i32);
        if !self.tall() {
            if timer(0) > 0 {
                let far: i16 = if play.cam_dir_yaw().wrapping_sub(yaw) >= 0 { 0x2000 } else { -0x2000 };
                Self::draw_flame(rs, play, view, out, yaw.wrapping_add(far), timer(0));
                Self::draw_flame(rs, play, view, out, yaw.wrapping_sub(far), timer(0));
            }
        } else {
            for i in func_8088de08(play.cam_dir_yaw(), yaw) {
                if timer(i) > 0 {
                    Self::draw_flame(rs, play, view, out, yaw.wrapping_add((i as i32 * 0x4000) as i16), timer(i));
                }
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
