//! `Boss_Sst`'s hands (`BossSst_Hand*` of `ovl_Boss_Sst/z_boss_sst.c`; the head and what's shared is
//! `boss_sst`).
//!
//! - **The beat** (`HandDownbeat`, the right hand, and `HandOffbeat`, the left): up for 9 frames (4)
//!   and down on the drum, which throws Link up; at the head's `timer` 12 of every 28 (5 of every 7
//!   but the downbeat's).
//! - **The attacks** (`BossSst_HandSelectAttack`, one of six with grabs twice as likely; no clap with
//!   the other hand hurt): a **slam** (`HandSlam`: 32 damage from above Link, then a shock wave of 16
//!   that spreads), a **sweep** (`HandSweep`: 16 across Link's circle round the head; it doesn't
//!   touch a Link under 40 tall, crouched), a **punch** (`HandPunch`: 16, a spinning fist to the wall),
//!   a **clap** (`HandClap`: both hands, 32, Link held 30 frames) and a **grab** (`HandGrab`: 32, then
//!   held: crushed for 8 every 20 frames, or swung three times and thrown). A clap or grab that missed
//!   leaves arrows or magic.
//! - **Hit**: blue, it reels for 36 frames (`HandReel`), hangs over its place and
//!   shakes for 200 frames (`HandShake`), then slams; with the other hurt too, they make fists for
//!   the head's charge (`HandReadyCharge`). Frozen by an ice arrow (`HandFrozen`), it's covered in
//!   crystals until the other has struck it five times (`HandBreakIce`), or the head's hit.
//! - **The head hit**: both fall (`HandStunned`), beat as it's struck (`HandDamage`), push off
//!   (`HandRecover`) and go home (`HandRetreat`).
//! - **The death**: beating wildly for 160 frames (`HandThrash`), dark, fallen, melted
//!   (`HandDarken` to `HandFinish`).

use std::f32::consts::PI;

use eng_math::{approach_f, cos_s, f2s, scaled_step_to_s, sin_s, smooth_step_to_f, smooth_step_to_s, step_to_f, step_to_s, vec3f_yaw};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2};
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::play::PlayState;
use oot_game::shadow::ShadowDraw;

use crate::bg_ice::NA_SE_EV_ICE_BROKEN;
use crate::boss_sst::*;
use crate::boss_sst_effects::EffectMode;
use crate::en_item00::{ITEM00_ARROWS_SMALL, ITEM00_MAGIC_SMALL, item_drop_collectible};
use crate::en_wallmas::NA_SE_VO_LI_DAMAGE_S_KID;
use crate::player::{STATE2_7, play_damage_player, play_grab_player};

/// `handZPosMod` at rest.
const HAND_Z_POS_MOD: i16 = -0xDAC;

/// What the hands read of the head.
#[derive(Debug, Clone, Copy)]
struct Head {
    action: Action,
    timer: i16,
    pos: Vec3,
    yaw: i16,
    xz_dist_to_player: f32,
}

impl BossSst {
    /// `sHead`. (Gone, or not up yet: as if it still lurked.)
    fn head(&self, play: &mut PlayState) -> Head {
        let h = st(play).head;
        with_sst(play, h, |s| Head { action: s.action, timer: s.timer, pos: s.actor.world_pos, yaw: s.actor.shape_rot.y, xz_dist_to_player: s.actor.xz_dist_to_player }).unwrap_or(Head {
            action: Action::HeadLurk,
            timer: 0,
            pos: self.actor.world_pos,
            yaw: 0,
            xz_dist_to_player: 0.0,
        })
    }

    /// `OTHER_HAND(this)`.
    fn other(&self) -> Option<ActorHandle> {
        self.actor.child
    }

    /// `HAND_STATE(OTHER_HAND(this))`.
    fn other_state(&self, play: &mut PlayState) -> HandState {
        with_sst(play, self.other(), |o| o.hand_state).unwrap_or_default()
    }

    /// `vParity`.
    fn parity(&self) -> i16 {
        self.action_var as i16
    }

    /// Off by itself: `Actor_PlaySfx_Flagged(NA_SE_EN_SHADEST_HAND_FLY - SFX_FLAG)`.
    fn fly_sfx(&mut self) {
        self.actor.play_sfx_flagged(NA_SE_EN_SHADEST_HAND_FLY - SFX_FLAG);
    }

    /// On the circle of `radius` round `center`, at `yaw`.
    fn place_round(&mut self, center: Vec3, yaw: i16) {
        self.actor.world_pos.x = (sin_s(yaw) * self.radius) + center.x;
        self.actor.world_pos.z = (cos_s(yaw) * self.radius) + center.z;
    }

    /// `player->stateFlags2 & PLAYER_STATE2_7`: Link's held.
    fn player_held(play: &mut PlayState) -> bool {
        with_player(play, |p| p.state2 & STATE2_7 != 0).unwrap_or(false)
    }

    /// The arrows or the magic a miss or a hit leaves.
    fn drop_item(&self, play: &mut PlayState) {
        let item = if play.rand.zero_one() < 0.5 { ITEM00_ARROWS_SMALL } else { ITEM00_MAGIC_SMALL };
        item_drop_collectible(play, self.actor.world_pos, item);
    }

    fn hand_state_wait(&mut self) {
        self.hand_state = HandState::Wait;
    }

    /// `BossSst_HandSetupWait`.
    pub fn hand_setup_wait(&mut self) {
        self.hand_state_wait();
        self.at_off();
        self.morph_to_loop(HAND_IDLE_ANIMS[self.side()], 5.0);
        self.ready = false;
        self.timer = 20;
        self.action = Action::HandWait;
    }

    /// A step a frame back over its place.
    fn drift_home(&mut self) {
        let home = self.actor.home_pos;
        step_to_f(&mut self.actor.world_pos.x, home.x, 1.0);
        step_to_f(&mut self.actor.world_pos.z, home.z, 1.0);
    }

    fn hand_wait(&mut self, play: &mut PlayState) {
        self.skel.update();
        let floor = self.actor.floor_height;
        step_to_f(&mut self.actor.world_pos.y, floor, 20.0);
        self.drift_home();
        let head = self.head(play);
        if self.other_state(play) == HandState::Damaged {
            if self.timer != 0 {
                self.timer -= 1;
            }
            if self.timer == 0 && player_ready(play) {
                self.hand_select_attack(play);
            }
        } else if head.action == Action::HeadNeutral {
            let part = PART.get(self.actor.params);
            if part == BONGO_RIGHT_HAND && head.timer % 28 == 12 {
                self.hand_setup_downbeat();
            } else if part == BONGO_LEFT_HAND && head.timer % 7 == 5 && head.timer < 112 {
                self.hand_setup_offbeat();
            }
        }
    }

    pub(crate) fn hand_setup_downbeat(&mut self) {
        self.hand_state = HandState::Beat;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 5.0);
        self.actor.shape_rot.x = 0;
        self.timer = 12;
        self.action = Action::HandDownbeat;
    }

    fn hand_downbeat(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.other_state(play) == HandState::Damaged {
            self.hand_setup_wait();
            return;
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
        let a = &mut self.actor;
        if self.timer >= 3 {
            a.shape_rot.x = a.shape_rot.x.wrapping_sub(0x100);
            step_to_f(&mut a.world_pos.y, ROOM_CENTER.y + 180.0, 20.0);
        } else {
            a.shape_rot.x = a.shape_rot.x.wrapping_add(0x300);
            step_to_f(&mut a.world_pos.y, ROOM_CENTER.y, 60.0);
        }
        if self.timer == 0 {
            strike_floor(play);
            if self.head(play).action == Action::HeadWait {
                self.attack_or_wait(play);
            } else {
                // BossSst_HandSetupDownbeatEnd.
                strike_floor(play);
                self.play_once(HAND_FLAT_POSES[self.side()]);
                self.action = Action::HandDownbeatEnd;
            }
            play.rumble.request(self.actor.xyz_dist_to_player_sq, 255, 20, 150);
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_HIGH);
        }
    }

    /// `Animation_PlayOnce`.
    fn play_once(&mut self, name: &str) {
        self.skel.play_once(self.anims[name].clone());
    }

    /// Its turn to attack, or nothing to do.
    fn attack_or_wait(&mut self, play: &mut PlayState) {
        if self.ready {
            self.hand_select_attack(play);
        } else {
            self.hand_setup_wait();
        }
    }

    fn hand_downbeat_end(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.other_state(play) == HandState::Damaged {
            self.hand_setup_wait();
            return;
        }
        smooth_step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 40.0, 0.5, 20.0, 3.0);
        scaled_step_to_s(&mut self.actor.shape_rot.x, -0x800, 0x100);
        self.drift_home();
        let head = self.head(play);
        if head.action != Action::HeadIntro && head.timer % 28 == 12 {
            self.hand_setup_downbeat();
        }
    }

    pub(crate) fn hand_setup_offbeat(&mut self) {
        self.hand_state = HandState::Beat;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 5.0);
        self.actor.shape_rot.x = 0;
        self.timer = 5;
        self.action = Action::HandOffbeat;
    }

    fn hand_offbeat(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.other_state(play) == HandState::Damaged {
            self.hand_setup_wait();
            return;
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
        let a = &mut self.actor;
        if self.timer != 0 {
            a.shape_rot.x = a.shape_rot.x.wrapping_sub(0x140);
            step_to_f(&mut a.world_pos.y, ROOM_CENTER.y + 60.0, 15.0);
        } else {
            a.shape_rot.x = a.shape_rot.x.wrapping_add(0x500);
            step_to_f(&mut a.world_pos.y, ROOM_CENTER.y, 60.0);
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_LOW);
            // BossSst_HandSetupOffbeatEnd.
            self.play_once(HAND_FLAT_POSES[self.side()]);
            self.action = Action::HandOffbeatEnd;
        }
    }

    fn hand_offbeat_end(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.other_state(play) == HandState::Damaged {
            self.hand_setup_wait();
            return;
        }
        smooth_step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 40.0, 0.5, 20.0, 3.0);
        scaled_step_to_s(&mut self.actor.shape_rot.x, -0x400, 0xA0);
        self.drift_home();
        let head = self.head(play);
        if head.action == Action::HeadWait {
            self.attack_or_wait(play);
        } else if head.action != Action::HeadIntro && head.timer % 7 == 5 && head.timer % 28 != 5 {
            self.hand_setup_offbeat();
        }
    }

    /// `BossSst_HandEndSlam`, `BossSst_HandEndCrush`: the pose done, home.
    fn hand_end_pose(&mut self) {
        if self.skel.update() {
            self.hand_setup_retreat();
        }
    }

    /// `BossSst_HandSetupRetreat`.
    pub(crate) fn hand_setup_retreat(&mut self) {
        self.hand_state = HandState::Retreat;
        self.morph_to_play_once(HAND_HANG_POSES[self.side()], 10.0);
        self.at_off();
        self.collider_jnt_sph.base.ac_flags |= AC_ON;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.hand_set_invulnerable(false);
        self.timer = 0;
        self.action = Action::HandRetreat;
        self.actor.speed_xz = 3.0;
    }

    /// `BossSst_HandRetreat`: up to 250 over its place, then down in an arc of 8 frames.
    fn hand_retreat(&mut self) {
        self.skel.update();
        self.actor.speed_xz = (self.actor.speed_xz * 1.2).min(50.0);
        let (speed, home, home_rot) = (self.actor.speed_xz, self.actor.home_pos, self.actor.home_rot);
        let mut diff = smooth_step_to_f(&mut self.actor.world_pos.x, home.x, 0.3, speed, 1.0);
        diff += smooth_step_to_f(&mut self.actor.world_pos.z, home.z, 0.3, speed, 1.0);
        if self.timer != 0 {
            self.timer -= 1;
            self.actor.world_pos.y = (((self.timer as f32 * PI) / 16.0).sin() * 250.0) + home.y;
            if self.timer == 0 {
                self.hand_setup_wait();
            } else if self.timer == 4 {
                self.morph_to_loop(HAND_IDLE_ANIMS[self.side()], 4.0);
            }
        } else {
            let mut in_position = scaled_step_to_s(&mut self.actor.shape_rot.y, home_rot.y, 0x200);
            in_position &= scaled_step_to_s(&mut self.actor.shape_rot.z, home_rot.z, 0x200);
            in_position &= scaled_step_to_s(&mut self.hand_y_rot_mod, 0, 0x800);
            self.fly_sfx();
            if smooth_step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 250.0, 0.5, 70.0, 5.0) < 1.0 && in_position && diff < 10.0 {
                self.timer = 8;
            }
        }
    }

    pub fn hand_setup_ready_slam(&mut self) {
        self.hand_state = HandState::Slam;
        self.timer = 0;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 10.0);
        self.action = Action::HandReadySlam;
    }

    fn hand_ready_slam(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
            if self.timer == 0 {
                self.hand_setup_slam(play);
            }
        } else {
            if step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 300.0, 30.0) && self.actor.xz_dist_to_player < 140.0 {
                self.timer = 20;
            }
            scaled_step_to_s(&mut self.actor.shape_rot.x, -0x1000, 0x100);
            let to = crate::boss_ganondrof::player_pos(play);
            approach_f(&mut self.actor.world_pos.x, to.x, 0.5, 40.0);
            approach_f(&mut self.actor.world_pos.z, to.z, 0.5, 40.0);
            self.fly_sfx();
        }
    }

    pub(crate) fn hand_setup_slam(&mut self, play: &mut PlayState) {
        self.hand_state = HandState::Slam;
        self.actor.velocity.y = 1.0;
        self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 10.0);
        self.hand_set_damage(0x20);
        self.ready = false;
        audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_FLY_ATTACK);
        self.action = Action::HandSlam;
    }

    fn hand_slam(&mut self, play: &mut PlayState) {
        self.skel.update();
        step_to_s(&mut self.hand_z_pos_mod, HAND_Z_POS_MOD, 0x1F4);
        scaled_step_to_s(&mut self.actor.shape_rot.x, 0, 0x1000);
        scaled_step_to_s(&mut self.hand_y_rot_mod, 0, 0x1000);
        if self.timer != 0 {
            self.timer -= 1;
            if self.timer == 0 {
                if self.collider_jnt_sph.base.ac_flags & AC_ON != 0 {
                    // BossSst_HandSetupEndSlam.
                    self.hand_state = HandState::Retreat;
                    self.at_off();
                    self.morph_to_play_once(HAND_PUSHOFF_POSES[self.side()], 6.0);
                    self.action = Action::HandEndSlam;
                } else {
                    self.collider_jnt_sph.base.ac_flags |= AC_ON;
                    self.hand_setup_wait();
                }
            }
            return;
        }
        if self.ready {
            self.timer = 30;
            self.at_off();
        } else {
            self.actor.velocity.y *= 1.5;
            let (floor, vy) = (self.actor.floor_height, self.actor.velocity.y);
            if step_to_f(&mut self.actor.world_pos.y, floor, vy) {
                self.ready = true;
                audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_LOW);
                self.spawn_shockwave(play);
                self.collider_cylinder.base.at_flags |= AT_ON;
                self.collider_cylinder.update(&self.actor);
                self.collider_cylinder.dim.radius = CYLINDER_INIT_HAND.dim.radius;
            }
        }
        if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            let (yaw, at) = (self.actor.yaw_towards_player, self.actor.world_pos);
            with_player(play, |p| {
                p.actor.world_pos.x = (sin_s(yaw) * 100.0) + at.x;
                p.actor.world_pos.z = (cos_s(yaw) * 100.0) + at.z;
            });
            self.at_off();
            actor_set_player_knockback_large_no_damage(play, 5.0, yaw, 0.0);
        }
        scaled_step_to_s(&mut self.actor.shape_rot.x, 0, 0x200);
    }

    /// Its circle round the head, from where it is: `radius`, `world.rot.y`.
    fn set_circle(&mut self, head: Vec3) {
        let d = head - self.actor.world_pos;
        self.radius = (d.x * d.x + d.z * d.z).sqrt();
        self.actor.world_rot.y = vec3f_yaw(head, self.actor.world_pos);
    }

    pub(crate) fn hand_setup_ready_sweep(&mut self, play: &mut PlayState) {
        self.hand_state = HandState::Sweep;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 10.0);
        let head = self.head(play);
        self.set_circle(head.pos);
        self.target_yaw = self.actor.home_rot.y.wrapping_add(self.parity() * 0x2000);
        self.action = Action::HandReadySweep;
    }

    fn hand_ready_sweep(&mut self, play: &mut PlayState) {
        self.skel.update();
        let head = self.head(play);
        let mut in_position = step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 50.0, 4.0);
        in_position &= scaled_step_to_s(&mut self.actor.shape_rot.y, self.target_yaw, 0x200);
        in_position &= scaled_step_to_s(&mut self.actor.world_rot.y, self.target_yaw, 0x400);
        in_position &= smooth_step_to_f(&mut self.radius, head.xz_dist_to_player, 0.5, 60.0, 1.0) < 10.0;
        self.place_round(head.pos, self.actor.world_rot.y);
        if in_position {
            // BossSst_HandSetupSweep.
            self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 5.0);
            self.hand_set_damage(0x10);
            self.target_yaw = self.actor.home_rot.y.wrapping_sub(self.parity() * 0x2000);
            self.hand_max_speed = 0x300;
            self.hand_ang_speed = 0;
            self.ready = false;
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_FLY_ATTACK);
            self.action = Action::HandSweep;
        } else {
            self.fly_sfx();
        }
    }

    fn hand_sweep(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.hand_ang_speed = (self.hand_ang_speed + 0x60).min(self.hand_max_speed);
        if smooth_step_to_s(&mut self.actor.shape_rot.y, self.target_yaw, 4, self.hand_ang_speed, 0x10) == 0 {
            self.collider_jnt_sph.base.oc_flags1 &= !OC1_NO_PUSH;
            self.hand_setup_retreat();
        } else if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            self.at_off();
            self.ready = true;
            let yaw = self.actor.shape_rot.y;
            actor_set_player_knockback_large_no_damage(play, 5.0, yaw.wrapping_sub(self.parity() * 0x3800), 0.0);
            player_sfx(play, NA_SE_PL_BODY_HIT);
            let new_target_yaw = yaw.wrapping_sub(self.parity() * 0x1400);
            if new_target_yaw.wrapping_sub(self.target_yaw) as i32 * self.parity() as i32 > 0 {
                self.target_yaw = new_target_yaw;
            }
        }
        let tall = with_player(play, |p| p.cylinder.dim.height as f32 > 40.0 || p.actor.world_pos.y > 1.0).unwrap_or(false);
        let base = &mut self.collider_jnt_sph.base;
        if !self.ready && tall {
            base.at_flags |= AT_ON;
            base.oc_flags1 &= !OC1_NO_PUSH;
        } else {
            base.at_flags &= !AT_ON;
            base.oc_flags1 |= OC1_NO_PUSH;
        }
        let head = self.head(play);
        self.place_round(head.pos, self.actor.shape_rot.y);
    }

    pub fn hand_setup_ready_punch(&mut self) {
        self.hand_state = HandState::Punch;
        self.morph_to_play_once(HAND_PUSHOFF_POSES[self.side()], 10.0);
        self.action = Action::HandReadyPunch;
    }

    fn hand_ready_punch(&mut self) {
        let in_position = scaled_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 0x400);
        if self.skel.update() && in_position {
            // BossSst_HandSetupPunch.
            self.actor.speed_xz = 0.5;
            self.morph_to_play_once(HAND_FIST_POSES[self.side()], 5.0);
            self.hand_set_invulnerable(true);
            self.target_roll = self.parity() * 0x3F00;
            self.hand_set_damage(0x10);
            self.action = Action::HandPunch;
        }
    }

    fn hand_punch(&mut self, play: &mut PlayState) {
        self.skel.update();
        step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 80.0, 20.0);
        if scaled_step_to_s(&mut self.actor.shape_rot.z, self.target_roll, 0x400) {
            self.target_roll = self.target_roll.wrapping_neg();
        }
        self.actor.speed_xz = (self.actor.speed_xz * 1.25).min(50.0);
        let yaw = self.actor.shape_rot.y;
        self.actor.world_pos.x += self.actor.speed_xz * sin_s(yaw);
        self.actor.world_pos.z += self.actor.speed_xz * cos_s(yaw);
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.hand_setup_retreat();
        } else if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            player_sfx(play, NA_SE_PL_BODY_HIT);
            actor_set_player_knockback_large_no_damage(play, 10.0, yaw, 5.0);
            self.hand_setup_retreat();
        }
        self.fly_sfx();
    }

    /// `BossSst_HandSetupReadyClap` for this hand alone, the head at `head`.
    fn setup_ready_clap(&mut self, head: Vec3) {
        self.hand_state = HandState::Clap;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 10.0);
        self.set_circle(head);
        self.target_yaw = self.actor.home_rot.y.wrapping_sub(self.parity() * 0x1800);
        self.target_roll = self.parity() * 0x4000;
        self.timer = 0;
        self.ready = false;
        self.action = Action::HandReadyClap;
    }

    /// `BossSst_HandSetupReadyClap`: and the other, if it isn't at it (which has its `ready` off
    /// either way).
    pub fn hand_setup_ready_clap(&mut self, play: &mut PlayState) {
        let head = self.head(play).pos;
        with_sst(play, self.other(), |o| {
            if o.hand_state != HandState::Clap {
                o.setup_ready_clap(head);
            }
            o.ready = false;
        });
        self.setup_ready_clap(head);
    }

    fn hand_ready_clap(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
            if self.timer == 0 {
                self.hand_setup_clap();
                let radius = self.radius;
                with_sst(play, self.other(), |o| {
                    o.hand_setup_clap();
                    o.radius = radius;
                });
            }
        } else if !self.ready {
            let head = self.head(play);
            let mut ready = self.skel.update();
            ready &= scaled_step_to_s(&mut self.actor.shape_rot.x, 0, 0x600);
            ready &= scaled_step_to_s(&mut self.actor.shape_rot.z, self.target_roll, 0x600);
            ready &= scaled_step_to_s(&mut self.actor.shape_rot.y, self.target_yaw, 0x200);
            ready &= scaled_step_to_s(&mut self.actor.world_rot.y, self.target_yaw, 0x400);
            ready &= smooth_step_to_f(&mut self.radius, head.xz_dist_to_player, 0.5, 50.0, 1.0) < 10.0;
            ready &= smooth_step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 95.0, 0.5, 30.0, 1.0) < 1.0;
            self.ready = ready;
            self.place_round(head.pos, self.actor.world_rot.y);
        } else if with_sst(play, self.other(), |o| o.ready).unwrap_or(false) {
            self.timer = 20;
        }
    }

    fn hand_setup_clap(&mut self) {
        self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 3.0);
        self.timer = 0;
        self.hand_max_speed = 0x240;
        self.hand_ang_speed = 0;
        self.ready = false;
        self.hand_set_damage(0x20);
        self.action = Action::HandClap;
    }

    fn hand_clap(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
            if self.timer == 0 {
                if st(play).drop_flag {
                    self.drop_item(play);
                    st(play).drop_flag = false;
                }
                self.hand_release_player(play, true);
                // BossSst_HandSetupEndClap.
                self.target_yaw = self.actor.home_rot.y.wrapping_sub(self.parity() * 0x1000);
                self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 10.0);
                self.at_off();
                self.action = Action::HandEndClap;
            }
        } else {
            if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
                self.at_off();
                with_sst(play, self.other(), |o| o.at_off());
                self.hand_grab_player(play);
            }
            if self.ready {
                self.timer = 30;
                self.at_off();
                if !Self::player_held(play) {
                    st(play).drop_flag = true;
                }
            } else {
                self.hand_ang_speed = (self.hand_ang_speed + 0x40).min(self.hand_max_speed);
                if scaled_step_to_s(&mut self.actor.shape_rot.y, self.actor.home_rot.y, self.hand_ang_speed) {
                    if PART.get(self.actor.params) == BONGO_LEFT_HAND {
                        audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_CLAP);
                    }
                    self.ready = true;
                } else {
                    self.fly_sfx();
                }
                let head = self.head(play);
                self.place_round(head.pos, self.actor.shape_rot.y);
            }
        }
        let (me, at) = (play.cur_actor, self.actor.world_pos);
        with_player(play, |p| {
            if me.is_some() && p.actor.parent == me {
                p.action_var2 = 0;
                p.actor.world_pos = at;
            }
        });
    }

    fn hand_end_clap(&mut self, play: &mut PlayState) {
        self.skel.update();
        scaled_step_to_s(&mut self.actor.shape_rot.z, 0, 0x200);
        if scaled_step_to_s(&mut self.actor.shape_rot.y, self.target_yaw, 0x100) {
            self.hand_setup_retreat();
        }
        let head = self.head(play);
        self.place_round(head.pos, self.actor.shape_rot.y);
    }

    pub(crate) fn hand_setup_ready_grab(&mut self) {
        self.hand_state = HandState::Grab;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 10.0);
        self.target_yaw = self.parity() * -0x5000;
        self.target_roll = self.parity() * 0x4000;
        self.action = Action::HandReadyGrab;
    }

    fn hand_ready_grab(&mut self) {
        self.skel.update();
        let mut in_position = smooth_step_to_s(&mut self.actor.shape_rot.z, self.target_roll, 4, 0x800, 0x100) == 0;
        let yaw = self.actor.yaw_towards_player.wrapping_add(self.target_yaw);
        in_position &= scaled_step_to_s(&mut self.actor.shape_rot.y, yaw, 0xA00);
        approach_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 95.0, 0.5, 20.0);
        if in_position {
            // BossSst_HandSetupGrab.
            self.morph_to_play_once(HAND_FIST_POSES[self.side()], 5.0);
            self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(self.quarter_turn());
            self.target_yaw = self.actor.world_rot.y;
            self.timer = 30;
            self.actor.speed_xz = 0.5;
            self.hand_set_damage(0x20);
            self.action = Action::HandGrab;
        }
    }

    /// `vParity * 0x4000`.
    fn quarter_turn(&self) -> i16 {
        self.parity() * 0x4000
    }

    fn hand_grab(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.actor.world_rot.y = f2s(((1.0 - (self.timer as f32 * (PI / 60.0)).sin()) * (self.parity() as i32 * 0x2000) as f32) + self.target_yaw as f32);
        self.actor.shape_rot.y = self.actor.world_rot.y.wrapping_sub(self.quarter_turn());
        if self.timer < 5 {
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.5, 25.0, 5.0);
            if self.skel.update() {
                self.at_off();
                self.actor.speed_xz = 0.0;
                if Self::player_held(play) {
                    if play.rand.zero_one() < 0.5 {
                        self.hand_setup_crush();
                    } else {
                        self.hand_setup_swing();
                    }
                } else {
                    self.drop_item(play);
                    self.hand_setup_retreat();
                }
            }
        } else {
            self.actor.speed_xz = (self.actor.speed_xz * 1.26).min(70.0);
            self.fly_sfx();
        }
        if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            self.at_off();
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_CATCH);
            self.hand_grab_player(play);
            self.timer = self.timer.min(5);
        }
        self.actor.world_pos.x += self.actor.speed_xz * sin_s(self.actor.world_rot.y);
        self.actor.world_pos.z += self.actor.speed_xz * cos_s(self.actor.world_rot.y);
        let (at, yaw) = (self.actor.world_pos, self.actor.shape_rot.y);
        with_player(play, |p| {
            if p.state2 & STATE2_7 != 0 {
                p.action_var2 = 0;
                p.actor.world_pos = at;
                p.actor.shape_rot.y = yaw;
            }
        });
    }

    pub fn hand_setup_crush(&mut self) {
        self.morph_to_loop(HAND_CLENCH_ANIMS[self.side()], -10.0);
        self.timer = 20;
        self.action = Action::HandCrush;
    }

    fn hand_crush(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        if !Self::player_held(play) {
            self.hand_release_player(play, true);
            // BossSst_HandSetupEndCrush.
            self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 10.0);
            self.action = Action::HandEndCrush;
            return;
        }
        let at = self.actor.world_pos;
        with_player(play, |p| p.actor.world_pos = at);
        if self.timer == 0 {
            self.timer = 20;
            let adult = play.save.adult;
            player_sfx(play, if adult { NA_SE_VO_LI_DAMAGE_S } else { NA_SE_VO_LI_DAMAGE_S_KID });
            play_damage_player(play, -8);
        }
        if self.skel.on_frame(0.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_CATCH);
        }
    }

    pub fn hand_setup_swing(&mut self) {
        self.amplitude = -0x4000;
        self.timer = 1;
        let (yaw, at) = (self.actor.shape_rot.y, self.actor.world_pos);
        self.center = Vec3::new(at.x - (sin_s(yaw) * 200.0), at.y, at.z - (cos_s(yaw) * 200.0));
        self.action = Action::HandSwing;
    }

    /// `BossSst_HandSwing`: up and down three times on a circle of 200, and a fourth, higher, whose
    /// end lets go.
    fn hand_swing(&mut self, play: &mut PlayState) {
        if scaled_step_to_s(&mut self.actor.shape_rot.x, self.amplitude, self.timer * 0xE4 + 0x1C8) {
            if self.amplitude != 0 {
                self.amplitude = 0;
                if self.timer == 4 {
                    self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 4.0);
                }
            } else {
                if self.timer == 4 {
                    with_player(play, |p| {
                        p.actor.shape_rot.x = 0;
                        p.actor.shape_rot.z = 0;
                    });
                    self.hand_setup_retreat();
                    return;
                }
                self.amplitude = if self.timer == 3 { -0x6000 } else { -0x4000 };
                self.timer += 1;
            }
        }
        let parity = self.parity();
        let turn = self.actor.shape_rot.x.wrapping_add(0x4000);
        let yaw = self.actor.shape_rot.y;
        let (sn, cs) = (sin_s(yaw), cos_s(yaw));
        self.actor.world_pos.y = (cos_s(turn) * 200.0) + self.center.y;
        let off_xz = sin_s(turn) * 200.0;
        self.actor.world_pos.x = (sn * off_xz) + self.center.x;
        self.actor.world_pos.z = (cs * off_xz) + self.center.z;
        if self.timer != 4 {
            self.actor.shape_rot.z = turn.wrapping_mul(parity);
        } else {
            scaled_step_to_s(&mut self.actor.shape_rot.z, 0, 0x800);
        }
        let (at, rot) = (self.actor.world_pos, self.actor.shape_rot);
        with_player(play, |p| {
            if p.state2 & STATE2_7 != 0 {
                p.action_var2 = 0;
                p.actor.world_pos = at;
                p.actor.shape_rot.x = rot.x;
                p.actor.shape_rot.z = (parity * -0x4000).wrapping_add(rot.z);
            } else {
                scaled_step_to_s(&mut p.actor.shape_rot.x, 0, 0x600);
                scaled_step_to_s(&mut p.actor.shape_rot.z, 0, 0x600);
                p.actor.world_pos.x += 20.0 * sn;
                p.actor.world_pos.z += 20.0 * cs;
            }
        });
        if self.timer == 4 && self.amplitude == 0 && self.skel.update() && Self::player_held(play) {
            self.hand_release_player(play, false);
            with_player(play, |p| {
                p.actor.world_pos.x += 70.0 * sn;
                p.actor.world_pos.z += 70.0 * cs;
            });
            actor_set_player_knockback_large_no_damage(play, 15.0, yaw, 2.0);
            player_sfx(play, NA_SE_PL_BODY_HIT);
        }
        self.fly_sfx();
    }

    fn hand_setup_reel(&mut self) {
        self.hand_state = HandState::Damaged;
        self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 4.0);
        self.timer = 36;
        self.center = self.actor.world_pos;
        self.color_filter(COLORFILTER_COLORFLAG_BLUE, 200.0);
        self.action = Action::HandReel;
    }

    fn hand_reel(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer % 4 == 0 {
            if self.timer % 8 != 0 {
                self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 4.0);
            } else {
                self.morph_to_play_once(HAND_FIST_POSES[self.side()], 6.0);
            }
        }
        let a = &mut self.actor;
        a.color_filter_timer = 200;
        a.world_pos.x += play.rand.centered_float(20.0);
        a.world_pos.y += play.rand.centered_float(20.0);
        a.world_pos.z += play.rand.centered_float(20.0);
        if a.world_pos.y < a.floor_height + 100.0 {
            step_to_f(&mut a.world_pos.y, a.floor_height + 100.0, 20.0);
        }
        if self.timer == 0 {
            // BossSst_HandSetupReadyShake.
            self.morph_to_play_once(HAND_DAMAGE_POSES[self.side()], 8.0);
            self.action = Action::HandReadyShake;
        }
    }

    /// `BossSst_HandReadyShake`: to 200 over its place, hanging by the wrist.
    fn hand_ready_shake(&mut self) {
        let side_turn = self.parity() * -0x2000;
        let a = &mut self.actor;
        let mut diff = smooth_step_to_f(&mut a.world_pos.x, a.home_pos.x, 0.5, 25.0, 1.0);
        diff += smooth_step_to_f(&mut a.world_pos.z, a.home_pos.z, 0.5, 25.0, 1.0);
        diff += smooth_step_to_f(&mut a.world_pos.y, a.home_pos.y + 200.0, 0.2, 30.0, 1.0);
        let mut in_position = scaled_step_to_s(&mut a.shape_rot.x, 0x4000, 0x400);
        in_position &= scaled_step_to_s(&mut a.shape_rot.z, 0, 0x1000);
        in_position &= scaled_step_to_s(&mut a.shape_rot.y, a.home_rot.y, 0x800);
        in_position &= step_to_s(&mut self.hand_z_pos_mod, -0x5DC, 0x1F4);
        in_position &= scaled_step_to_s(&mut self.hand_y_rot_mod, side_turn, 0x800);
        a.color_filter_timer = 200;
        if diff < 30.0 && in_position {
            // BossSst_HandSetupShake.
            self.timer = 200;
            self.action = Action::HandShake;
        } else {
            self.fly_sfx();
        }
    }

    fn hand_shake(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        let t = self.timer as f32;
        self.actor.shape_rot.x = f2s(0x4000 as f32 + ((t * (PI / 5.0)).sin() * 0x2000 as f32));
        self.hand_y_rot_mod = f2s((self.parity() as i32 * -0x2000) as f32 + ((t * (PI / 4.0)).sin() * 0x2800 as f32));
        if self.timer % 8 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_SHAKEHAND);
        }
        let (state, action) = with_sst(play, self.other(), |o| (o.hand_state, o.action)).unwrap_or((HandState::Wait, Action::HandWait));
        if state == HandState::Damaged {
            if matches!(action, Action::HandShake | Action::HandReadyCharge) {
                // BossSst_HandSetupReadyCharge.
                self.morph_to_play_once(HAND_FIST_POSES[self.side()], 10.0);
                self.ready = false;
                self.action = Action::HandReadyCharge;
            } else if self.timer == 0 {
                self.timer = 80;
            }
        } else if self.timer == 0 {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.hand_setup_slam(play);
        }
    }

    fn hand_ready_charge(&mut self, play: &mut PlayState) {
        if !self.ready {
            let parity = self.parity();
            let a = &mut self.actor;
            let mut ready = self.skel.update();
            ready &= scaled_step_to_s(&mut a.shape_rot.x, 0, 0x800);
            ready &= scaled_step_to_s(&mut a.shape_rot.y, a.home_rot.y.wrapping_add(parity * 0x1000), 0x800);
            ready &= scaled_step_to_s(&mut self.hand_y_rot_mod, 0, 0x800);
            ready &= scaled_step_to_s(&mut a.shape_rot.z, parity * 0x2800, 0x800);
            ready &= step_to_s(&mut self.hand_z_pos_mod, HAND_Z_POS_MOD, 0x1F4);
            self.ready = ready;
            if ready {
                a.color_filter_timer = 0;
            }
        } else if self.collider_jnt_sph.base.at_flags & AT_HIT != 0 {
            self.at_off();
            with_sst(play, self.other(), |o| o.at_off());
            let head = st(play).head;
            with_sst(play, head, |h| h.at_off());
            actor_set_player_knockback_large_no_damage(play, 10.0, self.actor.shape_rot.y, 5.0);
            player_sfx(play, NA_SE_PL_BODY_HIT);
        }
    }

    /// `BossSst_HandSetupStunned`.
    pub(crate) fn hand_setup_stunned(&mut self) {
        self.morph_to_play_once(HAND_IDLE_ANIMS[self.side()], 10.0);
        if self.action != Action::HandDamage {
            self.ready = false;
        }
        self.at_off();
        self.collider_jnt_sph.base.ac_flags |= AC_ON;
        self.hand_set_invulnerable(true);
        self.color_filter(COLORFILTER_COLORFLAG_BLUE, self.last_frame(KNOCKOUT));
        self.action = Action::HandStunned;
    }

    /// To 200 ahead of its place, as the head's turned.
    fn approach_front(&mut self, head: Head) {
        let home = self.actor.home_pos;
        approach_f(&mut self.actor.world_pos.z, (cos_s(head.yaw) * 200.0) + home.z, 0.5, 25.0);
        approach_f(&mut self.actor.world_pos.x, (sin_s(head.yaw) * 200.0) + home.x, 0.5, 25.0);
    }

    fn hand_stunned(&mut self, play: &mut PlayState) {
        self.skel.update();
        let head = self.head(play);
        self.approach_front(head);
        if !self.ready {
            scaled_step_to_s(&mut self.hand_y_rot_mod, 0, 0x800);
            step_to_s(&mut self.hand_z_pos_mod, HAND_Z_POS_MOD, 0x1F4);
            let a = &mut self.actor;
            scaled_step_to_s(&mut a.shape_rot.x, a.home_rot.x, 0x800);
            scaled_step_to_s(&mut a.shape_rot.z, a.home_rot.z, 0x800);
            scaled_step_to_s(&mut a.shape_rot.y, a.home_rot.y, 0x800);
            if head.action == Action::HeadVulnerable {
                self.ready = true;
                self.morph_to_play_once(HAND_DAMAGE_POSES[self.side()], 10.0);
            }
        } else {
            let floor = self.actor.floor_height;
            step_to_f(&mut self.actor.world_pos.y, floor, 30.0);
        }
    }

    /// `BossSst_HandSetupDamage`.
    pub(crate) fn hand_setup_damage(&mut self) {
        self.actor.shape_rot.x = 0;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 3.0);
        self.timer = 6;
        self.action = Action::HandDamage;
    }

    fn hand_damage(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.skel.update();
        let a = &mut self.actor;
        if self.timer >= 2 {
            a.shape_rot.x = a.shape_rot.x.wrapping_sub(0x200);
            step_to_f(&mut a.world_pos.y, a.floor_height + 200.0, 50.0);
        } else {
            a.shape_rot.x = a.shape_rot.x.wrapping_add(0x400);
            step_to_f(&mut a.world_pos.y, a.floor_height, 100.0);
        }
        if self.timer == 0 {
            if self.actor.floor_height >= 0.0 {
                audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_HIGH);
            }
            self.hand_setup_stunned();
        }
    }

    /// `BossSst_HandSetupThrash`.
    pub(crate) fn hand_setup_thrash(&mut self) {
        self.hand_state = HandState::Death;
        self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 2.0);
        self.timer = 160;
        (self.amplitude, self.actor.shape_rot.x) = if PART.get(self.actor.params) == BONGO_LEFT_HAND { (-0x800, 0) } else { (0, -0x800) };
        self.hand_ang_speed = 0x180;
        self.action = Action::HandThrash;
    }

    fn hand_thrash(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.skel.update();
        let head = self.head(play);
        self.approach_front(head);
        if scaled_step_to_s(&mut self.actor.shape_rot.x, self.amplitude, self.hand_ang_speed) {
            if self.amplitude != 0 {
                self.amplitude = 0;
                self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 5.0);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_HIGH);
                self.amplitude = -0x800;
                self.morph_to_play_once(HAND_OPEN_POSES[self.side()], 5.0);
            }
            if self.timer < 80 {
                self.hand_ang_speed = (self.hand_ang_speed - 0x40).max(0x40);
            }
        }
        self.actor.world_pos.y = ((self.hand_ang_speed as f32 / 256.0) + 0.5) * 150.0 * (-1.0 / 0x800 as f32) * self.actor.shape_rot.x as f32;
        if self.timer == 0 {
            // BossSst_HandSetupDarken.
            self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 5.0);
            self.action = Action::HandDarken;
        }
    }

    fn hand_darken(&mut self, play: &mut PlayState) {
        self.skel.update();
        scaled_step_to_s(&mut self.actor.shape_rot.x, -0x800, self.hand_ang_speed);
        step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 90.0, 5.0);
        if self.head(play).action == Action::HeadFall {
            // BossSst_HandSetupFall.
            self.morph_to_play_once(HAND_FLAT_POSES[self.side()], 3.0);
            self.action = Action::HandFall;
        }
    }

    fn hand_fall(&mut self, play: &mut PlayState) {
        self.skel.update();
        scaled_step_to_s(&mut self.actor.shape_rot.x, 0, 0x400);
        let head = self.head(play);
        self.actor.world_pos.y = head.pos.y + 230.0;
        if head.action == Action::HeadMelt {
            // BossSst_HandSetupMelt.
            self.spawn_hand_shadow();
            self.actor.shape_shadow_draw = ShadowDraw::None;
            self.timer = 80;
            self.action = Action::HandMelt;
        }
    }

    fn hand_melt(&mut self) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.actor.scale.y -= 0.00025;
        self.actor.scale.x += 0.000025;
        self.actor.scale.z += 0.000025;
        self.actor.world_pos.y = ROOM_CENTER.y;
        if self.timer == 0 {
            // BossSst_HandSetupFinish.
            self.draw_fn = DrawFn::Effects;
            self.timer = 20;
            self.effects[0].status = 0;
            self.action = Action::HandFinish;
        }
    }

    fn hand_finish(&mut self) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            self.effect_mode = EffectMode::Null;
        }
    }

    /// `BossSst_HandSetupRecover`.
    pub(crate) fn hand_setup_recover(&mut self) {
        self.morph_to_play_once(HAND_PUSHOFF_POSES[self.side()], 10.0);
        self.ready = false;
        self.action = Action::HandRecover;
    }

    /// `BossSst_HandRecover`: until the head's up, which sends it home.
    fn hand_recover(&mut self) {
        smooth_step_to_f(&mut self.actor.world_pos.y, ROOM_CENTER.y + 250.0, 0.5, 70.0, 5.0);
        if self.skel.update() && !self.ready {
            self.morph_to_play_once(HAND_HANG_POSES[self.side()], 10.0);
            self.ready = true;
        }
        self.fly_sfx();
    }

    pub(crate) fn hand_setup_frozen(&mut self, play: &mut PlayState) {
        self.hand_state = HandState::Frozen;
        self.center = self.actor.world_pos;
        let center = self.center;
        with_sst(play, self.other(), |o| o.hand_setup_ready_break_ice(center));
        self.ready = false;
        self.effect_mode = EffectMode::Ice;
        self.timer = 35;
        for e in &mut self.effects {
            e.mov = 0;
        }
        self.spawn_ice_crystal(play, 0);
        self.color_filter(COLORFILTER_COLORFLAG_BLUE, 10.0);
        self.hand_ang_speed = 0;
        self.action = Action::HandFrozen;
    }

    /// `BossSst_HandFrozen`: shaken for 5 frames (`handAngSpeed`) at each blow.
    fn hand_frozen(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer % 2 != 0 {
            self.spawn_ice_crystal(play, (self.timer >> 1) as usize + 1);
        }
        if self.ready {
            // BossSst_IceShatter.
            audio_play_actor_sfx2(play, NA_SE_PL_ICE_BROKEN);
            self.shatter();
            self.hand_setup_retreat();
            let head = st(play).head;
            with_sst(play, head, |h| h.ready = true);
        } else {
            self.actor.color_filter_timer = 10;
            if self.hand_ang_speed != 0 {
                let r = with_sst(play, self.other(), |o| o.actor.shape_rot).unwrap_or_default();
                let sign = if self.hand_ang_speed % 2 != 0 { -1.0 } else { 1.0 };
                let off_y = sin_s(r.x) * 5.0 * sign;
                let off_xz = cos_s(r.x) * 5.0 * sign;
                self.actor.world_pos = self.center + Vec3::new(cos_s(r.y) * off_xz, off_y, sin_s(r.y) * off_xz);
                self.hand_ang_speed -= 1;
            }
        }
    }

    /// `BossSst_HandSetupReadyBreakIce`, the other's `center` at `center`.
    fn hand_setup_ready_break_ice(&mut self, center: Vec3) {
        self.hand_state = HandState::BreakIce;
        self.morph_to_play_once(HAND_FIST_POSES[self.side()], 5.0);
        self.ready = false;
        self.actor.color_filter_timer = 0;
        if self.effect_mode == EffectMode::Ice {
            self.effect_mode = EffectMode::Null;
        }
        let d = center - self.actor.world_pos;
        self.radius = (d.x * d.x + d.z * d.z).sqrt();
        self.target_yaw = vec3f_yaw(self.actor.world_pos, center);
        self.hand_set_invulnerable(true);
        self.action = Action::HandReadyBreakIce;
    }

    /// `OTHER_HAND(this)->center`.
    fn other_center(&self, play: &mut PlayState) -> Vec3 {
        with_sst(play, self.other(), |o| o.center).unwrap_or(self.actor.world_pos)
    }

    fn hand_ready_break_ice(&mut self, play: &mut PlayState) {
        let center = self.other_center(play);
        let a = &mut self.actor;
        let mut in_position = scaled_step_to_s(&mut a.shape_rot.y, self.target_yaw, 0x400);
        in_position &= scaled_step_to_s(&mut a.shape_rot.x, 0x1000, 0x400);
        in_position &= scaled_step_to_s(&mut a.shape_rot.z, 0, 0x800);
        in_position &= scaled_step_to_s(&mut self.hand_y_rot_mod, 0, 0x400);
        in_position &= step_to_f(&mut a.world_pos.y, center.y + 200.0, 50.0);
        in_position &= step_to_f(&mut self.radius, 400.0, 60.0);
        a.world_pos.x = center.x - (sin_s(self.target_yaw) * self.radius);
        a.world_pos.z = center.z - (cos_s(self.target_yaw) * self.radius);
        if self.skel.update() && in_position {
            // BossSst_HandSetupBreakIce.
            self.timer = 9;
            self.action = Action::HandBreakIce;
            self.actor.speed_xz = 0.5;
        }
    }

    /// `BossSst_HandBreakIce`: five blows (`timer` odd), drawing back between them.
    fn hand_break_ice(&mut self, play: &mut PlayState) {
        let center = self.other_center(play);
        if self.timer % 2 != 0 {
            self.actor.speed_xz = (self.actor.speed_xz * 1.5).min(60.0);
            if step_to_f(&mut self.radius, 100.0, self.actor.speed_xz) {
                self.spawn_ice_shard(play);
                if self.timer != 0 {
                    self.timer -= 1;
                }
                if self.timer != 0 {
                    audio_play_actor_sfx2(play, NA_SE_EV_ICE_BROKEN);
                }
                with_sst(play, self.other(), |o| o.hand_ang_speed = 5);
            }
        } else {
            self.actor.speed_xz *= 0.8;
            step_to_f(&mut self.radius, 500.0, self.actor.speed_xz);
            if self.actor.speed_xz < 2.0 && self.timer != 0 {
                self.timer -= 1;
            }
        }
        self.actor.world_pos = Vec3::new(
            center.x - (sin_s(self.target_yaw) * self.radius),
            center.y + (self.radius * 0.4),
            center.z - (cos_s(self.target_yaw) * self.radius),
        );
        if self.timer == 0 {
            with_sst(play, self.other(), |o| o.ready = true);
            self.hand_setup_retreat();
        }
        self.fly_sfx();
    }

    /// `BossSst_HandGrabPlayer`.
    fn hand_grab_player(&mut self, play: &mut PlayState) {
        if !play_grab_player(play) {
            return;
        }
        let me = play.cur_actor;
        let alive = with_player(play, |p| {
            p.actor.parent = me;
            p.actor.col_chk_info.health > 0
        });
        if alive == Some(true) {
            self.collider_jnt_sph.base.oc_flags1 &= !OC1_ON;
            if self.hand_state == HandState::Clap {
                with_sst(play, self.other(), |o| o.collider_jnt_sph.base.oc_flags1 &= !OC1_ON);
            }
        }
    }

    /// `BossSst_HandReleasePlayer(this)`.
    fn hand_release_player(&mut self, play: &mut PlayState, drop_player: bool) {
        let me = play.cur_actor;
        if Self::let_go(play, me) {
            self.collider_jnt_sph.base.oc_flags1 |= OC1_ON;
            with_sst(play, self.other(), |o| o.collider_jnt_sph.base.oc_flags1 |= OC1_ON);
            if drop_player {
                actor_set_player_knockback_large_no_damage(play, 0.0, self.actor.shape_rot.y, 0.0);
            }
        }
    }

    /// Link out of hand `h`, if it's `h` that held Link.
    fn let_go(play: &mut PlayState, h: Option<ActorHandle>) -> bool {
        with_player(play, |p| {
            let held = h.is_some() && p.actor.parent == h;
            if held {
                p.actor.parent = None;
                p.action_var2 = 100;
            }
            held
        })
        .unwrap_or(false)
    }

    /// `BossSst_HandSelectAttack`.
    pub(crate) fn hand_select_attack(&mut self, play: &mut PlayState) {
        let mut rand = play.rand.zero_one() * 6.0;
        if self.other_state(play) == HandState::Damaged {
            rand = (rand * (5.0 / 6.0)).min(4.0);
        }
        match rand as i32 {
            0 => self.hand_setup_ready_slam(),
            1 => self.hand_setup_ready_sweep(play),
            2 => self.hand_setup_ready_punch(),
            5 => self.hand_setup_ready_clap(play),
            _ => self.hand_setup_ready_grab(),
        }
    }

    /// `BossSst_HandSetDamage`.
    pub fn hand_set_damage(&mut self, damage: u8) {
        self.collider_jnt_sph.base.at_flags |= AT_ON;
        for e in &mut self.collider_jnt_sph.elements {
            e.info.at_dmg_info.damage = damage;
        }
    }

    /// `BossSst_HandSetInvulnerable`.
    pub fn hand_set_invulnerable(&mut self, is_inv: bool) {
        let base = &mut self.collider_jnt_sph.base;
        base.ac_flags &= !AC_HIT;
        if is_inv {
            base.col_type = COL_MATERIAL_HARD;
            base.ac_flags |= AC_HARD;
        } else {
            base.col_type = COL_MATERIAL_HIT0;
            base.ac_flags &= !AC_HARD;
        }
    }

    /// `BossSst_HandCollisionCheck`.
    fn hand_collision_check(&mut self, play: &mut PlayState) {
        let base = &mut self.collider_jnt_sph.base;
        if base.ac_flags & AC_HIT == 0 || base.col_type == COL_MATERIAL_HARD {
            return;
        }
        base.ac_flags &= !AC_HIT;
        if self.actor.col_chk_info.damage_reaction == 0 && self.actor.col_chk_info.damage == 0 {
            return;
        }
        base.at_flags &= !(AT_ON | AT_HIT);
        base.ac_flags &= !AC_ON;
        base.oc_flags1 &= !OC1_NO_PUSH;
        self.hand_release_player(play, true);
        let other = self.other();
        if self.other_state(play) == HandState::Clap {
            // BossSst_HandReleasePlayer(OTHER_HAND(this)).
            if Self::let_go(play, other) {
                self.collider_jnt_sph.base.oc_flags1 |= OC1_ON;
                let yaw = with_sst(play, other, |o| {
                    o.collider_jnt_sph.base.oc_flags1 |= OC1_ON;
                    o.actor.shape_rot.y
                });
                actor_set_player_knockback_large_no_damage(play, 0.0, yaw.unwrap_or_default(), 0.0);
            }
            with_sst(play, other, |o| o.hand_setup_retreat());
        }
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let both_hands = if self.actor.col_chk_info.damage_reaction == REACTION_ICE {
            self.hand_setup_frozen(play);
            true
        } else {
            self.hand_setup_reel();
            self.other_state(play) == HandState::Damaged
        };
        let head = st(play).head;
        with_sst(play, head, |h| h.head_setup_damaged_hand(both_hands));
        self.drop_item(play);
        audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_DAMAGE_HAND);
    }

    /// `BossSst_UpdateHand`.
    pub(crate) fn update_hand(&mut self, play: &mut PlayState) {
        let cyl = &mut self.collider_cylinder;
        if cyl.base.at_flags & AT_ON != 0 {
            let radius = CYLINDER_INIT_HAND.dim.radius as f32;
            // Out of the ring's width, from the third's to the first's.
            if self.effects[0].mov < 5 || self.actor.xz_dist_to_player < (self.effects[2].scale as f32 * 0.01) * radius || cyl.base.at_flags & AT_HIT != 0 {
                cyl.base.at_flags &= !(AT_ON | AT_HIT);
            } else {
                cyl.dim.radius = f2s((self.effects[0].scale as f32 * 0.01) * radius);
            }
        }
        self.hand_collision_check(play);
        match self.action {
            Action::HandWait => self.hand_wait(play),
            Action::HandDownbeat => self.hand_downbeat(play),
            Action::HandDownbeatEnd => self.hand_downbeat_end(play),
            Action::HandOffbeat => self.hand_offbeat(play),
            Action::HandOffbeatEnd => self.hand_offbeat_end(play),
            Action::HandReadySlam => self.hand_ready_slam(play),
            Action::HandSlam => self.hand_slam(play),
            Action::HandEndSlam | Action::HandEndCrush => self.hand_end_pose(),
            Action::HandReadySweep => self.hand_ready_sweep(play),
            Action::HandSweep => self.hand_sweep(play),
            Action::HandReadyPunch => self.hand_ready_punch(),
            Action::HandPunch => self.hand_punch(play),
            Action::HandReadyClap => self.hand_ready_clap(play),
            Action::HandClap => self.hand_clap(play),
            Action::HandEndClap => self.hand_end_clap(play),
            Action::HandReadyGrab => self.hand_ready_grab(),
            Action::HandGrab => self.hand_grab(play),
            Action::HandCrush => self.hand_crush(play),
            Action::HandSwing => self.hand_swing(play),
            Action::HandRetreat => self.hand_retreat(),
            Action::HandReel => self.hand_reel(play),
            Action::HandReadyShake => self.hand_ready_shake(),
            Action::HandShake => self.hand_shake(play),
            Action::HandReadyCharge => self.hand_ready_charge(play),
            Action::HandFrozen => self.hand_frozen(play),
            Action::HandReadyBreakIce => self.hand_ready_break_ice(play),
            Action::HandBreakIce => self.hand_break_ice(play),
            Action::HandStunned => self.hand_stunned(play),
            Action::HandDamage => self.hand_damage(play),
            Action::HandRecover => self.hand_recover(),
            Action::HandThrash => self.hand_thrash(play),
            Action::HandDarken => self.hand_darken(play),
            Action::HandFall => self.hand_fall(play),
            Action::HandMelt => self.hand_melt(),
            Action::HandFinish => self.hand_finish(),
            _ => {}
        }
        self.actor.update_bg_check_info(&play.col, 50.0, 130.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        self.actor.set_focus(0.0);
        if self.collider_jnt_sph.base.at_flags & AT_ON != 0 {
            play.collision_check_set_at(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        if !matches!(self.head(play).action, Action::HeadLurk | Action::HeadIntro) && self.collider_jnt_sph.base.ac_flags & AC_ON != 0 {
            play.collision_check_set_ac(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        if self.collider_jnt_sph.base.oc_flags1 & OC1_ON != 0 {
            play.collision_check_set_oc(&self.actor, COL_JNT_SPH, &mut self.collider_jnt_sph);
        }
        if self.collider_cylinder.base.at_flags & AT_ON != 0 {
            play.collision_check_set_at(&self.actor, COL_CYLINDER, &mut self.collider_cylinder);
        }
        if !matches!(self.hand_state, HandState::Death | HandState::Wait | HandState::Beat | HandState::Frozen) {
            self.trail_count = (self.trail_count + 1).min(7);
        } else {
            self.trail_count = (self.trail_count - 1).max(0);
        }
        self.hand_trails[self.trail_index as usize] =
            HandTrail { pos: self.actor.world_pos, rot: { let r = self.actor.shape_rot; [r.x, r.y, r.z] }, z_pos_mod: self.hand_z_pos_mod as f32, y_rot_mod: self.hand_y_rot_mod };
        self.trail_index = (self.trail_index + 1) % 7;
        self.update_effects(play);
    }
}
