//! `Bg_Jya_Goroiwa` (`ovl_Bg_Jya_Goroiwa/z_bg_jya_goroiwa.c`): the boulders that roll to and fro in the
//! trough of the Spirit Temple's room 13: `object_goroiwa`'s `gRollingRockDL`.
//!
//! The trough's shape is in the code: flat at -129.5 between x 1466 and 1673 and 35 up every 92 to
//! either side; the speed is what the height below -100 gives, and it turns at 1393 and 1745. Hitting
//! Link it knocks him back, turns if he's ahead, bounces and stops 61 frames, then gathers speed again.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 13, three.
//!
//! Params: `params` isn't read.
//! Flags: none.

use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, actor_set_player_knockback_large, audio_play_actor_sfx2, player_play_sfx};
use oot_game::actor_schema::ActorSchema;
use oot_game::audio::sfx::{NA_SE_EV_BIGBALL_ROLL, NA_SE_PL_BODY_HIT, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::actor_base;

/// `ACTOR_BG_JYA_GOROIWA` (`actor_table.h`: 0x00F9).
pub const ACTOR_BG_JYA_GOROIWA: i16 = 0x00F9;
/// `OBJECT_GOROIWA`.
pub const OBJECT: &str = "object_goroiwa";

/// `Bg_Jya_Goroiwa_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_GOROIWA, name: "Bg_Jya_Goroiwa", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// Bg_Jya_Goroiwa's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// `PLAYER_STATE1_TALKING | PLAYER_STATE1_DEAD | PLAYER_STATE1_28 | PLAYER_STATE1_29`: it's still.
const PLAYER_BUSY: u32 = (1 << 6) | (1 << 7) | (1 << 28) | (1 << 29);

/// `sJntSphInit`, `sJntSphElementsInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };
const ELEMENT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 58 },
    scale: 100,
};
/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 1, cyl_radius: 15, cyl_height: 0, mass: MASS_HEAVY };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move,
    Wait,
}

pub struct BgJyaGoroiwa {
    pub actor: Actor,
    pub action: Action,
    pub collider: ColliderJntSph,
    pub speed_factor: f32,
    pub y_offset_speed: f32,
    pub wait_timer: i16,
    pub has_hit: bool,
}

/// The trough's height at `x` (`BgJyaGoroiwa_Move`).
pub fn trough_y(x: f32) -> f32 {
    if x > 1466.0 && x < 1673.0 { -129.5 } else { ((35.0 / 92.0) * ((1569.0 - x).abs() - 103.0)) - 129.5 }
}

impl BgJyaGoroiwa {
    /// `BgJyaGoroiwa_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        actor.shape_rot = Rot { x: 0, y: 0, z: 0 };
        actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        actor.shape_init(595.0, oot_game::shadow::ShadowDraw::Circle, 9.0);
        actor.shape_shadow_alpha = 128;
        let mut this = BgJyaGoroiwa { actor, action: Action::Move, collider: ColliderJntSph::new(&JNT_SPH_INIT, &[ELEMENT]), speed_factor: 1.0, y_offset_speed: 0.0, wait_timer: 0, has_hit: false };
        this.update_collider();
        this.collider.elements[0].dim.world_sphere.radius = 58;
        this.setup_move();
        Box::new(this)
    }

    /// `BgJyaGoroiwa_UpdateCollider`.
    fn update_collider(&mut self) {
        let p = self.actor.world_pos;
        self.collider.elements[0].dim.world_sphere.center = [p.x as i16, (p.y + 59.5) as i16, p.z as i16];
    }

    /// `BgJyaGoroiwa_SetupMove`.
    fn setup_move(&mut self) {
        self.action = Action::Move;
        self.collider.base.at_flags |= AT_ON;
        self.has_hit = false;
        self.speed_factor = 1.0;
    }

    /// `BgJyaGoroiwa_Move`.
    fn moving(&mut self, play: &mut PlayState) {
        let speed_sq = ((-100.0 - self.actor.world_pos.y) * 2.5).max(0.01);
        let a = &mut self.actor;
        a.speed_xz = speed_sq.sqrt() * self.speed_factor;
        a.velocity.x = sin_s(a.world_rot.y) * a.speed_xz;
        a.velocity.z = cos_s(a.world_rot.y) * a.speed_xz;
        a.world_pos.x += a.velocity.x;
        a.world_pos.z += a.velocity.z;
        a.world_pos.y = trough_y(a.world_pos.x);
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !(AT_ON | AT_HIT);
            let yaw = self.actor.yaw_towards_player;
            let rel = yaw.wrapping_sub(self.actor.world_rot.y);
            if rel > -0x4000 && rel < 0x4000 {
                self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(i16::MIN);
            }
            actor_set_player_knockback_large(play, 2.0, yaw, 0.0, 0);
            if let Some(ph) = play.player {
                player_play_sfx(play, ph, NA_SE_PL_BODY_HIT);
            }
            self.y_offset_speed = 10.0;
            self.speed_factor = 0.5;
            self.has_hit = true;
        }
        if self.has_hit {
            self.y_offset_speed -= 1.5;
            self.actor.shape_y_offset += self.y_offset_speed * 10.0;
            if self.actor.shape_y_offset < 595.0 {
                self.actor.shape_y_offset = 595.0;
                // BgJyaGoroiwa_SetupWait.
                self.action = Action::Wait;
                self.wait_timer = 0;
            }
        } else {
            step_to_f(&mut self.speed_factor, 1.0, 0.04);
        }
        if self.actor.world_pos.x > 1745.0 {
            self.actor.world_rot.y = -0x4000;
        } else if self.actor.world_pos.x < 1393.0 {
            self.actor.world_rot.y = 0x4000;
        }
        audio_play_actor_sfx2(play, NA_SE_EV_BIGBALL_ROLL - SFX_FLAG);
    }
}

impl ActorImpl for BgJyaGoroiwa {
    actor_base!();

    /// `BgJyaGoroiwa_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let busy = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.state_flags1() & PLAYER_BUSY != 0);
        if busy {
            return;
        }
        match self.action {
            Action::Move => self.moving(play),
            Action::Wait => {
                self.wait_timer += 1;
                if self.wait_timer > 60 {
                    self.setup_move();
                    self.speed_factor = 0.1;
                }
            }
        }
        // BgJyaGoroiwa_UpdateRotation.
        let x_diff = self.actor.world_pos.x - self.actor.prev_pos.x;
        self.actor.shape_rot.z = (self.actor.shape_rot.z as f64 - 65536.0 / (119.0 * std::f64::consts::PI) * x_diff as f64) as i32 as i16;
        let (floor, poly) = play.col.entity_raycast_down(self.actor.world_pos + Vec3::Y * 59.5);
        self.actor.floor_height = floor;
        self.actor.floor_poly = poly;
        self.update_collider();
        if self.collider.base.at_flags & AT_ON != 0 {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `BgJyaGoroiwa_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gRollingRockDL", rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
