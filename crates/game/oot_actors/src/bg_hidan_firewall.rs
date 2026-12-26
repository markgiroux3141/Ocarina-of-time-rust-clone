//! `Bg_Hidan_Firewall` (`ovl_Bg_Hidan_Firewall/z_bg_hidan_firewall.c`): a wall of flame that leaps up
//! when Link comes near it (the Fire Temple's rooms of them).
//!
//! Nothing until Link is within 100 across and 120 before or behind it (in its frame); then it's
//! drawn, waits 5 frames, and grows (`scale.y` 0.025 a frame to 0.1) while he's there, or sinks
//! (0.01 a frame) and is gone. While it's up its cylinder (30 across, 83 high) follows Link along it
//! (within 70 of its middle), 25 to the side of it he isn't on: it hurts (4, fire), pushes him and a
//! hit knocks him back the way it faces; `NA_SE_EV_FIRE_PLATE`.
//!
//! The whole overlay is ported. `params` is the actor's own counter from init on (the frames
//! before it grows, then the side it's on: -1, 1 or not chosen).
//!
//! The original's: the Fire Temple's room 10: 33 of them, the flame maze's.
//!
//! Params: none read (written over: see above).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, sin_s, step_to_f};
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage};
use oot_game::actor_schema::{ActorSchema, Field, Kind, Source};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::{Fire, NA_SE_EV_FIRE_PLATE, OBJECT, flame_element};
use crate::bg_mori::{actor_base, player_pos};

/// `ACTOR_BG_HIDAN_FIREWALL` (`actor_table.h`: 0x000C).
pub const ACTOR_BG_HIDAN_FIREWALL: i16 = 0x000C;

/// `Bg_Hidan_Firewall_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_FIREWALL, name: "Bg_Hidan_Firewall", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// The params: never read as placed.
pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "never read as placed (the actor counts in it)");

/// `home.rot.x`: 182 or -182 (a degree) in four of the maze's.
pub const ROT_X: Field = Field::rot("rot x", Source::RotX, 0, 16, Kind::Unused, "a degree either way in four placements; the shape's tilt, no more");

/// Bg_Hidan_Firewall's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED, ROT_X], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: flame_element(0xFFCF_FFFF, OCELEM_ON),
    dim: Cylinder16 { radius: 30, height: 83, y_shift: 0, pos: [0, 0, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Countdown,
    Erupt,
}

pub struct BgHidanFirewall {
    pub actor: Actor,
    pub action: Action,
    /// `unk_150`: the fire's texture.
    pub unk_150: i16,
    pub collider: ColliderCylinder,
    /// `actor.draw != NULL`.
    pub drawn: bool,
}

impl BgHidanFirewall {
    /// `BgHidanFirewall_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale.x = 0.12;
        actor.scale.z = 0.12;
        actor.scale.y = 0.01;
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        collider.dim.pos[1] = actor.world_pos.y as i16;
        // sColChkInfoInit: health 1, 80 across, 100 high, immovable.
        actor.col_chk_info.health = 1;
        actor.col_chk_info.cyl_radius = 80;
        actor.col_chk_info.cyl_height = 100;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        Box::new(BgHidanFirewall { actor, action: Action::Wait, unk_150: 0, collider, drawn: false })
    }

    /// `BgHidanFirewall_CheckProximity`.
    fn check_proximity(&self, play: &PlayState) -> bool {
        let rel = self.actor.world_to_actor_coords(player_pos(play));
        rel.x.abs() < 100.0 && rel.z.abs() < 120.0
    }

    /// `BgHidanFirewall_Collide`: knocked away along its facing, to the side Link's on.
    fn collide(&mut self, play: &mut PlayState) {
        // Actor_IsFacingPlayer(&this->actor, 0x4000).
        let facing = (self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32).abs() < 0x4000;
        let yaw = if facing { self.actor.shape_rot.y } else { self.actor.shape_rot.y.wrapping_add(i16::MIN) };
        actor_set_player_knockback_large_no_damage(play, 5.0, yaw, 1.0);
    }

    /// `BgHidanFirewall_Erupt`.
    fn erupt(&mut self, play: &PlayState) {
        if self.check_proximity(play) {
            step_to_f(&mut self.actor.scale.y, 0.1, 0.01 / 0.4);
        } else if step_to_f(&mut self.actor.scale.y, 0.01, 0.01) {
            self.drawn = false;
            self.action = Action::Wait;
        } else {
            self.actor.params = 0; // schema: the actor's own counter
        }
    }

    /// `BgHidanFirewall_ColliderFollowPlayer`: the side it starts on (`params`) is kept until Link
    /// has been away.
    fn collider_follow_player(&mut self, play: &PlayState) {
        let mut rel = self.actor.world_to_actor_coords(player_pos(play));
        rel.x = rel.x.clamp(-70.0, 70.0);
        // schema: the actor's own counter.
        if self.actor.params == 0 {
            self.actor.params = if 0.0 < rel.z { -1 } else { 1 }; // schema: the actor's own counter
        }
        rel.z = self.actor.params as f32 * 25.0; // schema: the actor's own counter
        let (s, c) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        self.collider.dim.pos[0] = (self.actor.world_pos.x + rel.x * c + rel.z * s) as i16;
        self.collider.dim.pos[2] = (self.actor.world_pos.z - rel.x * s + rel.z * c) as i16;
    }
}

impl ActorImpl for BgHidanFirewall {
    actor_base!();

    /// `BgHidanFirewall_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.unk_150 = (self.unk_150 + 1) % 8;
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            self.collide(play);
        }
        match self.action {
            // BgHidanFirewall_Wait.
            Action::Wait => {
                if self.check_proximity(play) {
                    self.drawn = true;
                    self.actor.params = 5; // schema: the actor's own counter
                    self.action = Action::Countdown;
                }
            }
            // BgHidanFirewall_Countdown.
            Action::Countdown => {
                // schema: the actor's own counter.
                if self.actor.params != 0 {
                    self.actor.params -= 1;
                }
                // schema: the actor's own counter.
                if self.actor.params == 0 {
                    self.action = Action::Erupt;
                }
            }
            Action::Erupt => self.erupt(play),
        }
        if self.action == Action::Erupt {
            self.collider_follow_player(play);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            self.actor.play_sfx_flagged(NA_SE_EV_FIRE_PLATE - SFX_FLAG);
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.unk_150 as u32];
        rs
    }

    /// `BgHidanFirewall_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [tex] = rs.switches.as_slice() else { return };
        Fire::FireballUpperHalf.draw(out, *tex as usize, actor_draw_matrix(rs));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
