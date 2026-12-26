//! `Bg_Hidan_Sima` (`ovl_Bg_Hidan_Sima/z_bg_hidan_sima.c`): the Fire Temple's stone platforms on the
//! lava: DynaPoly actors of `object_hidan_objects` (`gFireTempleStonePlatform1Col`/`DL`,
//! `gFireTempleStonePlatform2Col`/`DL`).
//!
//! - **Params 0**: with Link on it, it shakes 20 frames and sinks, up to 100 (1.7 a frame), as long as
//!   he's on it and 20 frames more; then it comes back (3.4), sinking again without a shake if he's on
//!   it before it's up.
//! - **Else**: it blows itself 400 along its facing and back, 60 frames a way (a sine), 20 between, on
//!   a trail of fireballs behind it (two spheres, 4 of fire damage), bobbing 10. `NA_SE_EV_FIRE_PILLAR`.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`).
//!
//! The original's: the Fire Temple's room 1 (four that sink, three that fly).
//!
//! Params: `type`, the whole params (0 sinks; else flies).
//! Flags: none.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, Fire, NA_SE_EV_BLOCK_SHAKE, NA_SE_EV_FIRE_PILLAR, OBJECT, dyna_base, flame_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::player::{STATE1_13, STATE1_14};

/// `ACTOR_BG_HIDAN_SIMA` (`actor_table.h`: 0x0046).
pub const ACTOR_BG_HIDAN_SIMA: i16 = 0x0046;

/// `Bg_Hidan_Sima_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_SIMA, name: "Bg_Hidan_Sima", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "sinks under Link"), (1, "flies back and forth")]), "0 the one that sinks, else the one that flies");

/// Bg_Hidan_Sima's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

const fn element(z: i16, radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit { info: flame_element(0, OCELEM_NONE), limb: 1, model_sphere: Sphere16 { center: [0, 40, z], radius }, scale: 100 }
}
/// `sJntSphElementsInit` (world units).
pub const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 2] = [element(100, 22), element(145, 30)];
/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8088E518`: up, or coming up, waiting for Link.
    Wait,
    /// `func_8088E5D0`: shaking.
    Shake,
    /// `func_8088E6D0`: sinking.
    Sink,
    /// `func_8088E760`: the flier, at an end.
    Turn,
    /// `func_8088E7A8`: flying.
    Fly,
}

pub struct BgHidanSima {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub timer: i16,
    pub collider: ColliderJntSph,
}

impl BgHidanSima {
    fn flies(&self) -> bool {
        TYPE.get(self.actor.params) != 0
    }

    /// `BgHidanSima_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let mut collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        for e in &mut collider.elements {
            e.dim.world_sphere.radius = e.dim.model_sphere.radius;
        }
        let mut this = BgHidanSima { actor, bg: 0, action: Action::Wait, timer: 0, collider };
        let col = if this.flies() {
            this.action = Action::Turn;
            "gFireTempleStonePlatform2Col"
        } else {
            "gFireTempleStonePlatform1Col"
        };
        this.bg = set_bg_actor(play, &this.actor, OBJECT, col, DYNA_TRANSFORM_POS);
        Box::new(this)
    }

    /// `DECR(timer)`.
    fn decr(&mut self) -> i16 {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.timer
    }

    /// `func_8088E518`.
    fn wait(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 3.4);
        let state1 = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).map_or(0, |p| p.state_flags1());
        if bg_hidan::player_on_top(play, self.bg) && state1 & (STATE1_13 | STATE1_14) == 0 {
            self.timer = 20;
            self.actor.world_rot.y = play.cam_dir_yaw().wrapping_add(0x4000);
            self.action = if self.actor.home_pos.y <= self.actor.world_pos.y { Action::Shake } else { Action::Sink };
        }
    }

    /// `func_8088E5D0`.
    fn shake(&mut self, play: &mut PlayState) {
        if self.decr() != 0 {
            (self.actor.world_pos.x, self.actor.world_pos.z) = bg_hidan::shake_xz(self.actor.home_pos, self.actor.world_rot.y, self.timer);
        } else {
            self.action = Action::Sink;
            self.actor.world_pos.x = self.actor.home_pos.x;
            self.actor.world_pos.z = self.actor.home_pos.z;
        }
        if self.timer % 4 == 0 {
            // not ported: Rumble_Request(xyzDistToPlayerSq, 180, 10, 100).
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_SHAKE);
        }
    }

    /// `func_8088E6D0`.
    fn sink(&mut self, play: &PlayState) {
        if bg_hidan::player_on_top(play, self.bg) {
            self.timer = 20;
        } else {
            self.decr();
        }
        step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 100.0, 1.7);
        if self.timer == 0 {
            self.action = Action::Wait;
        }
    }

    /// `func_8088E7A8`.
    fn fly(&mut self) {
        self.decr();
        let sine = |t: i16| (((t as f64 * 0.01667 - 0.5) * std::f64::consts::PI) as f32).sin() + 1.0;
        let temp = if self.actor.world_rot.y != self.actor.home_rot.y { sine(60 - self.timer) * 200.0 } else { sine(self.timer) * -200.0 };
        self.actor.world_pos.x = sin_s(self.actor.world_rot.y) * temp + self.actor.home_pos.x;
        self.actor.world_pos.z = cos_s(self.actor.world_rot.y) * temp + self.actor.home_pos.z;
        if self.timer == 0 {
            self.timer = 20;
            self.action = Action::Turn;
        }
        self.actor.play_sfx_flagged(NA_SE_EV_FIRE_PILLAR - SFX_FLAG);
    }

    /// `func_8088E90C`: the spheres, behind it.
    fn func_8088e90c(&mut self) {
        let back = self.actor.world_rot.y.wrapping_add(i16::MIN);
        let (sn, cs) = (sin_s(back), cos_s(back));
        let w = self.actor.world_pos;
        for e in &mut self.collider.elements {
            let [_, y, z] = e.dim.model_sphere.center;
            e.dim.world_sphere.center = [(w.x + sn * z as f32) as i16, (w.y as i16).wrapping_add(y), (w.z + cs * z as f32) as i16];
        }
    }
}

impl ActorImpl for BgHidanSima {
    actor_base!();
    dyna_base!();

    /// `BgHidanSima_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Shake => self.shake(play),
            Action::Sink => self.sink(play),
            Action::Turn => {
                if self.decr() == 0 {
                    self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(i16::MIN);
                    self.timer = 60;
                    self.action = Action::Fly;
                }
            }
            Action::Fly => self.fly(),
        }
        if self.flies() {
            let mut temp = self.timer as i32 + if self.actor.world_rot.y == self.actor.shape_rot.y { 0 } else { 80 };
            if self.action == Action::Fly {
                temp += 20;
            }
            self.actor.world_pos.y = self.actor.home_pos.y - ((1.0 - (temp as f32 * (std::f32::consts::PI / 20.0)).cos()) * 5.0);
            if self.action == Action::Fly {
                self.func_8088e90c();
                play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            }
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if self.action == Action::Fly {
            rs.switches = vec![self.timer as u32, self.actor.world_rot.y as u16 as u32];
        }
        rs
    }

    /// `BgHidanSima_Draw` and the trail's `func_8088EB54`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, if self.flies() { "gFireTempleStonePlatform2DL" } else { "gFireTempleStonePlatform1DL" }, rs);
        let [timer, yaw] = rs.switches[..] else { return };
        let timer = timer as i32;
        let back = (yaw as u16 as i16).wrapping_add(i16::MIN);
        let (sn, cs) = (sin_s(back), cos_s(back));
        let end = ((60 - timer) >> 1).min(3);
        let first = (3 - (timer >> 1)).max(0);
        let mut ball = |d: f32, scale: f32, n: i32| {
            let pos = Vec3::new(rs.pos.x + d * sn, rs.pos.y + 40.0, rs.pos.z + d * cs);
            Fire::Fireball.draw(out, ((timer + n) % 7) as usize, bg_hidan::fireball_matrix(pos, scale, view.billboard));
        };
        let mut d = ((79 - ((timer % 6) * 4)) + first * 25) as f32;
        let mut scale = first as f32 * 0.4 + 1.0;
        for n in first..end {
            d += 25.0;
            scale += 0.4;
            ball(d, scale, n);
        }
        ball((end * 25 + 80) as f32, scale, first.max(end));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
