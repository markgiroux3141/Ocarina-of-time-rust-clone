//! `En_Trap` (`ovl_En_Trap/z_en_trap.c`): the blade trap, a spiked metal slab that slides at Link
//! (`object_trap`'s `gSlidingBladeTrapDL`). It never dies.
//!
//! The original's Dodongo's Cavern (`ddan`) places three in room 9, the three of its layers 0 to
//! 3: 0x5F01 at (1747, 351, -155) and 0x6F01 at (1554, 351, -157), both turned -0x8000, and
//! 0x5F09 at (1740, 351, -624), turned 0. Master Quest's has none there. The later dungeons (the
//! Water Temple, the Spirit Temple, the Shadow Temple, the Ice Cavern, the Training Ground,
//! Ganon's Castle) and the bowling alley use the other two ways it moves.
//!
//! - **Four-way** (mode 0): at rest it takes the quarter turn from its own yaw nearest to Link
//!   (`vClosestDirection`: ahead 0, left 0x4000, behind -0x8000, right -0x4000), and when he's
//!   within 200 it sets off (`vMovementMetric` 65535) if that way is allowed (the params' low
//!   four bits): `NA_SE_EV_SPINE_TRAP_MOVE`, then `Math_SmoothStepToF` on x and z to a point `40 ×
//!   the distance` away, the speed on each axis cut to a whole number. It stops there, at a wall
//!   it's facing, at an actor in the way, or with no floor 50 ahead, and comes back at 3 a frame
//!   on each axis unless something's in the way. With the top byte 0: 200 away at 10, every way.
//!   @bug (game): the floor is looked for along `vClosestDirection` as if it were a world yaw
//!   (`Actor_TestFloorInDirection`), so a trap that's turned looks the wrong way.
//!   @bug (game): coming back, what it touched is still measured from its own yaw while the way
//!   it's going is a world one, so a turned trap can be stopped by what's behind it.
//! - **Linear** (mode 1; 3 too, its bit is tested first): straight on at its speed, turning right
//!   round (`NA_SE_EV_SPINE_TRAP_MOVE`) at a wall facing it, a wall or floor 30 ahead
//!   (`BgCheck_EntityLineTest1`), or an actor it's touching within 0x1000 of dead ahead.
//! - **Circular** (mode 2): round its home at `40 × the radius`, `(n + 1) × 0x200` a frame, on the
//!   floor (its `floorHeight` starts 0, so its first frame is at y 0 and it's looked for from
//!   there: it only works on a floor below 50); `NA_SE_EV_ROUND_TRAP_MOVE` once a turn.
//! - **Link** within 40 and no more than 20 above it: a quarter heart (`play->damagePlayer(play,
//!   -4)`) and a push (`Actor_SetPlayerKnockbackSmallNoDamage`, 6 at 6 up), to its side for a
//!   four-way one, away from it for the others; 15 frames before the next. @bug (game): nothing
//!   checks how far below it he is.
//! - **Ice arrows** (its cylinder's AC, 0x1000 alone): blue for 250 frames (`Actor_SetColorFilter`)
//!   with three pieces of ice (`EffectSsEnIce_SpawnFlyingVec3f`); until then it doesn't move or
//!   hurt, and can't be hit again.
//!
//! The whole overlay is ported. `z_en_trap.h` names 0x30 the four-way mode; the code tests 0x10
//! first, so 0x30 is linear, and four-way is neither bit.
//!
//! Params: bits 0-3 the ways a four-way one may go (1 ahead, 2 behind, 4 left, 8 right); bits 4-5
//! the mode (0 four-way, 1 linear, 2 circular, 3 linear); bits 8-11 the speed, or a circular one's
//! radius / 40; bits 12-15 how far a four-way one goes / 40, or a circular one's turn a frame /
//! 0x200, less one. `rot.z` tilts it (drawn only).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, sin_s, smooth_step_to_f, vec3f_yaw};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_set_player_knockback_small_no_damage, actor_test_floor_in_direction, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, Source};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

/// `ACTOR_EN_TRAP` (`actor_table.h`: 0x0080).
pub const ACTOR_EN_TRAP: i16 = 0x0080;
/// `OBJECT_TRAP` (`object_table.h`: 0x0085).
pub const OBJECT: &str = "object_trap";
/// `gSlidingBladeTrapDL`: the trap.
pub const DL: &str = "gSlidingBladeTrapDL";

/// `En_Trap_Profile`: `ACTORCAT_BG`, always updated, `OBJECT_TRAP`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_TRAP, name: "En_Trap", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `params & SPIKETRAP_FOURWAY_*_ALLOWED`.
pub const DIRECTIONS: Field = Field::params("directions", 0, 4, Kind::Range(0, 15), "the ways it may go, from its own yaw: 1 ahead, 2 behind, 4 left, 8 right").when("mode", &[0]);
/// `params & SPIKETRAP_MODE_*`.
pub const MODE: Field = Field::params("mode", 4, 2, Kind::Named(&[(0, "four-way: at Link, and back"), (1, "linear: to and fro"), (2, "circular: round its home"), (3, "linear (its bit is tested first)")]), "how it moves");
/// `upperParams & 0xF`.
pub const SPEED: Field = Field::params("speed", 8, 4, Kind::Range(0, 15), "its speed (four-way with no speed and no distance: 10, 200 away, every way)").when("mode", &[0, 1, 3]);
/// `vRadius / 40`.
pub const RADIUS: Field = Field::params("vRadius", 8, 4, Kind::Range(0, 15), "its circle's radius, × 40").when("mode", &[2]);
/// `trapDist / 40`.
pub const TRAP_DIST: Field = Field::params("trapDist", 12, 4, Kind::Range(0, 15), "how far it goes, × 40").when("mode", &[0]);
/// `vAngularVel`: `(n + 1) << 9`.
pub const ANGULAR_VEL: Field = Field::params("vAngularVel", 12, 4, Kind::Range(0, 15), "its turn a frame, one less, × 0x200").when("mode", &[2]);
/// `shape.rot.z`: a tilt, drawn only.
pub const ROT_Z: Field = Field::rot("rot.z", Source::RotZ, 0, 16, Kind::Rotation, "tilts it, to lie on a slope (drawn only)");

/// En_Trap's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[DIRECTIONS, MODE, SPEED, RADIUS, TRAP_DIST, ANGULAR_VEL, ROT_Z], flags: &[], todo: false, objects: &[], texts: &[] };

/// `NA_SE_EV_SPINE_TRAP_MOVE` (`environmentbank_table.h`: 0x287D).
pub const NA_SE_EV_SPINE_TRAP_MOVE: u16 = 0x287D;
/// `NA_SE_EV_ROUND_TRAP_MOVE` (0x28D2).
pub const NA_SE_EV_ROUND_TRAP_MOVE: u16 = 0x28D2;

/// `SPIKETRAP_FOURWAY_*_ALLOWED`.
const FWD_ALLOWED: i16 = 1 << 0;
const BACK_ALLOWED: i16 = 1 << 1;
const LEFT_ALLOWED: i16 = 1 << 2;
const RIGHT_ALLOWED: i16 = 1 << 3;

/// `BEGIN_MOVE_OUT`: `vMovementMetric` as it sets off.
pub const BEGIN_MOVE_OUT: f32 = 65535.0;

/// `DIR_*`: quarter turns from its yaw (coming back: world yaws).
pub const DIR_FWD: i16 = 0;
pub const DIR_LEFT: i16 = 0x4000;
pub const DIR_BACK: i16 = -0x8000;
pub const DIR_RIGHT: i16 = -0x4000;

/// `sCylinderInit`: hit by ice arrows alone, touched without pushing (`OC1_NO_PUSH`), 30 by 20.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_NO_PUSH | OC1_TYPE_1 | OC1_TYPE_2, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_1000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 20, y_shift: 0, pos: [0, 0, 0] },
};

/// `Actor_UpdateBgCheckInfo`'s flags, in its init and its update.
const BG_FLAGS: u32 = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;

pub struct EnTrap {
    pub actor: Actor,
    /// Its init's `NA_SE_EV_SPINE_TRAP_MOVE`, still to play: in its first update, as the sound's
    /// place is the actor, which isn't in the arena during its init.
    pub init_sfx: bool,
    pub player_dmg_timer: i32,
    /// `vAngularVel` (`upperParams`): circular.
    pub angular_vel: i16,
    /// `vAngularPos` (`genericVar1`): circular.
    pub angular_pos: i16,
    /// `vRadius` (`genericVar2`): circular.
    pub radius: f32,
    /// `vClosestDirection` (`genericVar1`): four-way; from its yaw going out, a world yaw coming
    /// back.
    pub closest_direction: i16,
    /// `vMovementMetric` (`genericVar2`): four-way; how far it still has to go, 0 when it isn't
    /// going out.
    pub movement_metric: f32,
    pub target_pos_left: Vec3,
    pub target_pos_right: Vec3,
    pub target_pos_fwd: Vec3,
    pub target_pos_back: Vec3,
    pub move_speed_left_right: Vec3,
    pub move_speed_forward_back: Vec3,
    pub collider: ColliderCylinder,
}

/// `ABS` of an s16, as the C's int.
fn abs(a: i16) -> i32 {
    (a as i32).abs()
}

impl EnTrap {
    /// `EnTrap_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mode = MODE.get(actor.params);
        let (speed, dist) = (SPEED.get(actor.params), TRAP_DIST.get(actor.params));
        let (radius, angular_vel) = (RADIUS.get(actor.params), ANGULAR_VEL.get(actor.params));
        // upperParams keeps the top byte.
        actor.params &= 0xFF;
        // Actor_SetScale(thisx, 0.1f).
        actor.scale = Vec3::splat(0.1);
        actor.gravity = -2.0;
        let mut this = EnTrap {
            actor,
            init_sfx: false,
            player_dmg_timer: 0,
            angular_vel: 0,
            angular_pos: 0,
            radius: 0.0,
            closest_direction: 0,
            movement_metric: 0.0,
            target_pos_left: Vec3::ZERO,
            target_pos_right: Vec3::ZERO,
            target_pos_fwd: Vec3::ZERO,
            target_pos_back: Vec3::ZERO,
            move_speed_left_right: Vec3::ZERO,
            move_speed_forward_back: Vec3::ZERO,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
        };
        if mode & 1 != 0 {
            this.actor.speed_xz = speed as f32;
            this.move_speed_forward_back.z = speed as f32;
            this.init_sfx = true;
        } else if mode & 2 != 0 {
            this.radius = radius as f32 * 40.0;
            this.angular_vel = (angular_vel + 1) << 9;
            this.actor.world_pos.x = this.actor.home_pos.x + (sin_s(0) * this.radius);
            this.actor.world_pos.z = this.actor.home_pos.z + (cos_s(0) * this.radius);
        } else {
            let (trap_dist, trap_speed) = if speed != 0 || dist != 0 {
                ((dist as i32 * 40) as f32, speed as f32)
            } else {
                this.actor.params = 0xF;
                (200.0, 10.0)
            };
            this.actor.update_bg_check_info(&play.col, 10.0, 20.0, 20.0, BG_FLAGS);
            this.actor.home_pos = this.actor.world_pos;
            let (pos, yaw) = (this.actor.world_pos, this.actor.world_rot.y);
            let behind = yaw.wrapping_add(-0x8000);
            // The heights are never set (or read).
            this.target_pos_left = Vec3::new(pos.x + (trap_dist * cos_s(yaw)), 0.0, pos.z - (trap_dist * sin_s(yaw)));
            this.target_pos_right = Vec3::new(pos.x + (trap_dist * cos_s(behind)), 0.0, pos.z - (trap_dist * sin_s(behind)));
            this.target_pos_fwd = Vec3::new(pos.x + (trap_dist * sin_s(yaw)), 0.0, pos.z + (trap_dist * cos_s(yaw)));
            this.target_pos_back = Vec3::new(pos.x + (trap_dist * sin_s(behind)), 0.0, pos.z + (trap_dist * cos_s(behind)));
            // Through s16s: cut to whole numbers.
            let z_speed = abs((trap_speed * cos_s(yaw)) as i16) as f32;
            let x_speed = abs((trap_speed * sin_s(yaw)) as i16) as f32;
            this.move_speed_left_right = Vec3::new(z_speed, 0.0, x_speed);
            this.move_speed_forward_back = Vec3::new(x_speed, 0.0, z_speed);
        }
        this.actor.focus_pos = this.actor.world_pos;
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 0.0);
        // ATTENTION_RANGE_3.
        this.actor.target_mode = 3;
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        Box::new(this)
    }

    /// The ice arrow's hit: blue for 250 frames, three pieces of ice.
    fn freeze(&mut self, play: &mut PlayState) {
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 250, COLORFILTER_BUFFLAG_OPA, 250);
        let r = self.actor.shape_rot;
        let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
        let mut ice_pos = self.actor.world_pos;
        for step in [Vec3::new(0.0, 10.0, 10.0), Vec3::new(10.0, 0.0, -20.0), Vec3::new(-20.0, 0.0, 0.0)] {
            ice_pos += step;
            play.effect_ss_en_ice_spawn_flying_vec3f(me, ice_pos, [150, 150, 150, 250], [235, 245, 255], 1.8);
        }
    }

    /// Link hurt and pushed: see the module's docs.
    fn hurt_player(&mut self, play: &mut PlayState) {
        if self.player_dmg_timer != 0 {
            self.player_dmg_timer -= 1;
        }
        if self.actor.xz_dist_to_player <= 40.0 && self.player_dmg_timer == 0 && self.actor.y_dist_to_player <= 20.0 {
            let yaw = self.actor.yaw_towards_player;
            let angle_to_knock_player = if MODE.get(self.actor.params) == 0 {
                if self.closest_direction.wrapping_sub(yaw) >= 0 { self.closest_direction.wrapping_sub(0x4000) } else { self.closest_direction.wrapping_add(0x4000) }
            } else {
                yaw
            };
            crate::player::play_damage_player(play, -4);
            actor_set_player_knockback_small_no_damage(play, 6.0, angle_to_knock_player, 6.0);
            self.player_dmg_timer = 15;
        }
    }

    /// The linear mode's step: whether to turn round. `touched`: the position of the actor it's
    /// touching.
    fn linear(&mut self, play: &mut PlayState, angle_to_wall: i16, touched: Option<Vec3>) {
        let (pos, yaw) = (self.actor.world_pos, self.actor.world_rot.y);
        let mut go_on = !(self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && abs(angle_to_wall) >= 0x6000);
        if go_on {
            let ahead = Vec3::new((sin_s(yaw) * 30.0) + pos.x, pos.y, (cos_s(yaw) * 30.0) + pos.z);
            go_on = play.col.entity_line_test(pos, ahead, true, true, false, true).is_none();
        }
        if go_on
            && let Some(other) = touched
        {
            go_on = abs(vec3f_yaw(pos, other).wrapping_sub(yaw)) >= 0x1000;
        }
        if !go_on {
            self.actor.world_rot.y = yaw.wrapping_add(-0x8000);
            audio_play_actor_sfx2(play, NA_SE_EV_SPINE_TRAP_MOVE);
        }
    }

    /// The circular mode's step.
    fn circular(&mut self, play: &mut PlayState) {
        let before = sin_s(self.angular_pos);
        self.angular_pos = self.angular_pos.wrapping_add(self.angular_vel);
        if before < 0.0 && sin_s(self.angular_pos) >= 0.0 {
            audio_play_actor_sfx2(play, NA_SE_EV_ROUND_TRAP_MOVE);
        }
        self.actor.world_pos.x = (self.radius * sin_s(self.angular_pos)) + self.actor.home_pos.x;
        self.actor.world_pos.z = (self.radius * cos_s(self.angular_pos)) + self.actor.home_pos.z;
        self.actor.world_pos.y = self.actor.floor_height;
        self.actor.prev_pos = self.actor.world_pos;
    }

    /// The four-way mode, going out. `angle_to_collided`: from what it's touching to it, on top of
    /// its own yaw.
    fn move_out(&mut self, play: &mut PlayState, angle_to_wall: i16, angle_to_collided: Option<i16>) {
        let wall = self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0;
        // Which way it goes: is it allowed, the angle blocking it (of a wall, of an actor), the
        // target, the speed, and which axis goes first.
        let (allowed, wall_blocks, actor_blocks, target, speed, z_first) = match self.closest_direction {
            DIR_FWD => (FWD_ALLOWED, abs(angle_to_wall) > 0x6000, angle_to_collided.is_some_and(|a| abs(a) > 0x6000), self.target_pos_fwd, self.move_speed_forward_back, true),
            DIR_LEFT => (
                LEFT_ALLOWED,
                angle_to_wall < -0x2000 && angle_to_wall > -0x6000,
                angle_to_collided.is_some_and(|a| a <= -0x2000 && a > -0x6000),
                self.target_pos_left,
                self.move_speed_left_right,
                false,
            ),
            DIR_BACK => (BACK_ALLOWED, abs(angle_to_wall) < 0x2000, angle_to_collided.is_some_and(|a| abs(a) < 0x2000), self.target_pos_back, self.move_speed_forward_back, true),
            // DIR_RIGHT (it's a quarter turn: there's no other).
            _ => (
                RIGHT_ALLOWED,
                angle_to_wall > 0x2000 && angle_to_wall < 0x6000,
                angle_to_collided.is_some_and(|a| a > 0x2000 && a < 0x6000),
                self.target_pos_right,
                self.move_speed_left_right,
                false,
            ),
        };
        if DIRECTIONS.get(self.actor.params) & allowed == 0 || (wall && wall_blocks) || actor_blocks {
            self.movement_metric = 0.0;
        } else {
            if self.movement_metric == BEGIN_MOVE_OUT {
                audio_play_actor_sfx2(play, NA_SE_EV_SPINE_TRAP_MOVE);
            }
            let pos = &mut self.actor.world_pos;
            self.movement_metric = if z_first {
                let z = smooth_step_to_f(&mut pos.z, target.z, 1.0, speed.z, 0.0);
                z + smooth_step_to_f(&mut pos.x, target.x, 1.0, speed.x, 0.0)
            } else {
                let x = smooth_step_to_f(&mut pos.x, target.x, 1.0, speed.x, 0.0);
                x + smooth_step_to_f(&mut pos.z, target.z, 1.0, speed.z, 0.0)
            };
        }
        if actor_test_floor_in_direction(&mut self.actor, play, 50.0, self.closest_direction) == 0 {
            self.movement_metric = 0.0;
        }
    }

    /// The four-way mode, coming back: 3 a frame on each axis, unless a wall (or, touching no
    /// wall, an actor) is in the way.
    fn come_back(&mut self, angle_to_collided: Option<i16>) {
        self.closest_direction = quarter(vec3f_yaw(self.actor.world_pos, self.actor.home_pos));
        // An angle's against the way it's going; the C's bounds differ from going out's.
        let blocks = |a: i16| match self.closest_direction {
            0 => abs(a) > 0x6000,
            0x4000 => a < -0x2000 && a > -0x6000,
            -0x8000 => abs(a) < 0x2000,
            _ => a > 0x2000 && a < 0x6000,
        };
        let blocked = if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 { blocks(self.actor.wall_yaw) } else { angle_to_collided.is_some_and(blocks) };
        if !blocked {
            let home = self.actor.home_pos;
            smooth_step_to_f(&mut self.actor.world_pos.x, home.x, 1.0, 3.0, 0.0);
            smooth_step_to_f(&mut self.actor.world_pos.z, home.z, 1.0, 3.0, 0.0);
        }
    }

    /// The four-way mode's step.
    fn four_way(&mut self, play: &mut PlayState, angle_to_wall: i16, angle_to_collided: Option<i16>) {
        let (pos, home) = (self.actor.world_pos, self.actor.home_pos);
        if self.movement_metric != 0.0 {
            self.move_out(play, angle_to_wall, angle_to_collided);
        } else if pos.x == home.x && pos.z == home.z {
            self.closest_direction = quarter(self.actor.yaw_towards_player.wrapping_sub(self.actor.world_rot.y));
            if self.actor.xz_dist_to_player < 200.0 {
                self.movement_metric = BEGIN_MOVE_OUT;
            }
        } else {
            self.come_back(angle_to_collided);
        }
    }
}

/// `(yaw + 0x2000) & 0xC000`: the quarter turn nearest to `yaw`.
fn quarter(yaw: i16) -> i16 {
    ((yaw as i32 + 0x2000) & 0xC000) as i16
}

impl ActorImpl for EnTrap {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnTrap_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if std::mem::take(&mut self.init_sfx) {
            audio_play_actor_sfx2(play, NA_SE_EV_SPINE_TRAP_MOVE);
        }
        let angle_to_wall = self.actor.wall_yaw.wrapping_sub(self.actor.world_rot.y);
        let mut touched = None;
        if self.collider.base.oc_flags1 & OC1_HIT != 0 {
            self.collider.base.oc_flags1 &= !OC1_HIT;
            // An actor gone since is a stale pointer in the C; here it isn't touching.
            touched = self.collider.base.oc.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos);
        }
        let angle_to_collided = touched.map(|p| self.actor.world_rot.y.wrapping_add(vec3f_yaw(p, self.actor.world_pos)));
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            self.freeze(play);
        }
        if self.actor.color_filter_timer == 0 {
            self.hurt_player(play);
            let mode = MODE.get(self.actor.params);
            if mode & 1 != 0 {
                self.linear(play, angle_to_wall, touched);
            } else if mode & 2 != 0 {
                self.circular(play);
            } else {
                self.four_way(play, angle_to_wall, angle_to_collided);
            }
            self.actor.move_forward();
            let pos = self.actor.world_pos;
            self.actor.update_bg_check_info(&play.col, 25.0, 20.0, 20.0, BG_FLAGS);
            if mode & 1 != 0 {
                self.actor.world_pos.x = pos.x;
                self.actor.world_pos.z = pos.z;
            }
        }
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if self.actor.color_filter_timer == 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }

    /// `EnTrap_Destroy`: the cylinder (nothing to free).
    fn destroy(&mut self, _play: &mut PlayState) {}
    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// `EnTrap_Draw`: `Gfx_DrawDListOpa(gSlidingBladeTrapDL)` (`func_8002EBCC`'s look-at for its
    /// shine: the renderer's texgen reads the view).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, DL, rs);
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
