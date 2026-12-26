//! The fishing pond's fish and loaches (`ovl_Fishing/z_fishing.c`: `Fishing_UpdateFish` and what it
//! calls): the swim, the look at the lure (`func_80B70ED4`), the bite, the fight, the catch, and the
//! aquarium's.
//!
//! `fishState`: 10 on its way home, 11 at home, 0 and 1 scared, 2 looking at the lure, 3 round it, 4 at it,
//! 5 on the hook, 6 in Link's hand, 7 leaping (dawn and dusk); a loach's -1 deep down, -2 coming up,
//! -25 going back, -3 at the lure; 100 the aquarium's.

use eng_input::pad::{BTN_A, BTN_B};
use eng_math::{approach_f, approach_s, approach_zero_f, atan2_s, binang_to_rad, f2s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::audio_play_actor_sfx2;
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_ENEMY, NA_BGM_HEART_GET};
use oot_game::env::clock_time;
use oot_game::lights::LightInfo;
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_NONE};
use oot_game::npc::{offer_talk_default, process_talk_request, textbox_is_closing};
use oot_game::play::PlayState;
use oot_game::sys_matrix::MtxF;
use std::f32::consts::PI;

use crate::en_fish::NA_SE_EV_FISH_LEAP;
use crate::en_zo::NA_SE_EV_OUT_OF_WATER;
use crate::fishing::*;
use crate::fishing_effects::{spawn_bubble, spawn_dust_splash, spawn_ripple, spawn_water_dust, water_surface_y};
use crate::fishing_lure::{held, pressed};
use crate::fishing_owner::close;
use crate::player::NA_SE_PL_CATCH_BOOMERANG;

const LAST: usize = LINE_SEG_COUNT - 1;

/// `(s16)Rand_ZeroFloat(f)`.
fn rand_s16(play: &mut PlayState, f: f32) -> i16 {
    f2s(play.rand.zero_float(f))
}

/// `Matrix_RotateY(yaw, MTXMODE_NEW)`, `Matrix_MultVec3f`.
fn turned(yaw: f32, v: Vec3) -> Vec3 {
    let mut m = MtxF::IDENTITY;
    m.rotate_y(yaw);
    m.mult_vec3f(v)
}

fn sq_xz(v: Vec3) -> f32 {
    v.x * v.x + v.z * v.z
}

impl Fishing {
    /// Swimming: `unk_190` and `unk_194`, the tail's beat and its size.
    fn swim(&mut self, step: f32, mag: f32) {
        self.unk_190 = step;
        self.unk_194 = mag;
    }

    /// Scared off by Link.
    fn scare(&mut self, unk_1a4: i16) {
        self.fish_state = 0;
        self.fish_state_next = 0;
        self.unk_1a4 = unk_1a4;
        self.unk_1a2 = 200;
        self.timer_array[1] = 50;
    }

    /// `Fishing_SplashBySize`.
    fn splash_by_size(&mut self, s: &mut Statics, play: &mut PlayState, ignore_pos_check: bool) -> bool {
        let water = water_surface_y(play);
        if self.actor.world_pos.y < water - 10.0 && !ignore_pos_check {
            return false;
        }
        // @bug (game): 60 and 50 and over have their own sizes, which the last `if` writes over.
        let (count, scale) = if self.fish_length >= 40.0 { (40, 1.2) } else { (30, 1.0) };
        let (pos, projected) = (self.actor.world_pos, self.actor.projected_pos);
        for _ in 0..count {
            let speed_xz = (play.rand.zero_float(1.5) + 0.5) * scale;
            let angle = play.rand.zero_float(6.28);
            let vel = Vec3::new(angle.sin() * speed_xz, (play.rand.zero_float(3.0) + 3.0) * scale, angle.cos() * speed_xz);
            let at = Vec3::new(pos.x + vel.x * 3.0, water, pos.z + vel.z * 3.0);
            let size = (play.rand.zero_float(0.02) + 0.025) * scale;
            spawn_dust_splash(&mut s.effects, &mut play.rand, Some(projected), at, vel, size);
        }
        spawn_ripple(&mut s.effects, Some(projected), Vec3::new(pos.x, water, pos.z), 100.0, 800.0, 150, 90);
        self.lily_timer = 30;
        true
    }

    /// `Fishing_SplashBySize2`: out of the water. `@bug (game)`: as `Fishing_SplashBySize`, at 60 and over.
    fn splash_by_size2(&self, s: &mut Statics, play: &mut PlayState) {
        let (count, scale) = if self.fish_length >= 45.0 { (30, 0.5) } else { (20, 0.3) };
        for _ in 0..count {
            let speed_xz = (play.rand.zero_float(1.5) + 0.5) * scale;
            let angle = play.rand.zero_float(6.28);
            let vel = Vec3::new(angle.sin() * speed_xz, play.rand.zero_float(2.0) + 2.0, angle.cos() * speed_xz);
            let size = (play.rand.zero_float(0.02) + 0.025) * scale;
            spawn_dust_splash(&mut s.effects, &mut play.rand, Some(self.actor.projected_pos), self.actor.world_pos + vel * 3.0, vel, size);
        }
    }

    /// `func_80B70ED4`: the lure, or not.
    fn func_80b70ed4(&mut self, s: &Statics, play: &mut PlayState) {
        let line = s.lure_pos - self.actor.world_pos;
        let length_sq = line.x * line.x + line.y * line.y + line.z * line.z;
        if s.rod_cast_state == 3 && self.unk_1a2 == 0 && !s.is_owners_hat_hooked {
            let ahead = turned(binang_to_rad(self.actor.shape_rot.y.wrapping_neg()), line).z > 0.0;
            if ahead || self.fish_length < 40.0 {
                if self.fish_state == 7 && length_sq < 200.0 * 200.0 {
                    self.fish_state = 4;
                    self.fish_target_pos = s.lure_pos;
                    self.rotation_step = 28672.0;
                    self.speed_target = 5.0;
                } else {
                    if (held(play, BTN_A) || s.lure_wiggle_pos_y > 1.0) && length_sq < 120.0 * 120.0 {
                        self.look_at_lure(play);
                    }
                    if self.timer_array[1] == 0 && length_sq < 70.0 * 70.0 {
                        self.look_at_lure(play);
                    }
                }
            }
        } else if s.rod_cast_state == 4 && s.line_hooked && length_sq < 100.0 * 100.0 && self.fish_state >= 10 {
            self.flee();
        }
        if s.lure_equipped != FS_LURE_SINKING && s.d_80b7e114 != 0 && self.fish_length > 60.0 && length_sq < 30.0 * 30.0 && self.fish_state >= 10 {
            self.flee();
        }
    }

    fn look_at_lure(&mut self, play: &mut PlayState) {
        self.fish_state = 2;
        self.unk_15e = 0;
        self.timer_array[0] = 0;
        self.timer_array[2] = rand_s16(play, 100.0) + 100;
        self.perception = FISH_INITS[self.fish_index()].perception;
        self.rotation_step = 0.0;
    }

    fn flee(&mut self) {
        self.fish_state_next = 0;
        self.fish_state = 1;
        self.unk_1a4 = 1000;
        self.unk_1a2 = 100;
        self.timer_array[1] = 50;
    }

    /// `Fishing_FishLeapSfx`.
    fn leap_sfx(&self, play: &mut PlayState, out_of_water: bool) {
        let length = if self.is_loach { 2.0 * self.fish_length } else { self.fish_length } as u8;
        let id = match (out_of_water, length >= 50) {
            (false, true) => NA_SE_EV_DIVE_INTO_WATER,
            (false, false) => NA_SE_EV_BOMB_DROP_WATER,
            (true, true) => NA_SE_EV_JUMP_OUT_WATER,
            (true, false) => NA_SE_EV_OUT_OF_WATER,
        };
        audio_play_actor_sfx2(play, id);
    }

    /// `Fishing_HandleAquariumDialog`.
    fn handle_aquarium_dialog(&mut self, s: &mut Statics, play: &mut PlayState) {
        let (length, cheat) = if s.adult { (HS_FISH_LENGTH_ADULT, HS_FISH_CHEAT_ADULT) } else { (HS_FISH_LENGTH_CHILD, HS_FISH_CHEAT_CHILD) };
        let record = high_score(play);
        self.actor.text_id = if record & length == 0 {
            0x40AE
        } else if record & cheat != 0 {
            0x40B1
        } else {
            0x4089
        };
        if !self.is_aquarium_message {
            if self.aquarium_wait_timer == 0 {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                if process_talk_request(&mut self.actor) {
                    s.fish_length_to_weigh = s.fishing_record_length as u16;
                    self.is_aquarium_message = true;
                } else {
                    offer_talk_default(play, &self.actor);
                }
            } else {
                self.aquarium_wait_timer -= 1;
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            }
        } else if textbox_is_closing(play) {
            self.is_aquarium_message = false;
            self.aquarium_wait_timer = 20;
        }
    }

    /// `Fishing_UpdateFish`.
    pub(crate) fn update_fish(&mut self, s: &mut Statics, play: &mut PlayState) {
        let water = water_surface_y(play);
        let player = link(play);
        self.actor.culling_volume_distance = 700.0;
        self.actor.culling_volume_scale = 50.0;
        // How far off Link's seen, by his speed.
        let player_speed_mod = (player.speed * if self.is_loach { 0.3 } else { 0.15 }) + 0.25;
        if s.d_80b7e0b0 != 0 || !no_sub_cam(s) || (player.pos.z > 1150.0 && self.fish_state != 100) {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            // (The C's focus on the lure is written over at once.)
            if s.rod_cast_state != 0 && s.d_80b7e0b2 == 1 {
                s.fishing_player_cinematic_state = 1;
                s.d_80b7fed0 = 0.0;
                s.lure_camera_zoom_level = 2;
            }
            self.actor.focus_pos = self.actor.world_pos;
        }
        self.state_and_timer = self.state_and_timer.wrapping_add(1);
        for t in self.timer_array.iter_mut().chain([&mut self.unk_1a4, &mut self.unk_1a2, &mut self.bump_timer]) {
            if *t != 0 {
                *t -= 1;
            }
        }
        if self.lily_timer != 0 {
            self.lily_timer -= 1;
        }
        self.beat(water);

        let d = self.fish_target_pos - self.actor.world_pos;
        let mut rot_y_target = atan2_s(d.z, d.x);
        let mut rot_x_target = atan2_s((d.x * d.x + d.z * d.z).sqrt(), d.y);
        let dist_to_target = (d.x * d.x + d.z * d.z + d.y * d.y).sqrt();
        if self.bump_timer != 0 && !matches!(self.fish_state, 2..=4) {
            // Off the wall it swam into.
            rot_y_target = rot_y_target.wrapping_add(if self.state_and_timer & 0x40 != 0 { 0x4000 } else { -0x4000 });
            rot_x_target = rot_x_target.wrapping_add(if self.state_and_timer.wrapping_add(0x20) & 0x40 != 0 { 0x2000 } else { -0x2000 });
        }
        let mut rot_xy_scale = 10;
        let near = |this: &Fishing, r: f32| this.actor.xz_dist_to_player < r * player_speed_mod;
        match self.fish_state {
            100 => {
                self.update_aquarium(s, play);
                return;
            }
            10 => {
                self.fish_target_pos = self.actor.home_pos;
                approach_f(&mut self.actor.speed_xz, 2.0, 1.0, 0.5);
                approach_f(&mut self.rotation_step, 4096.0, 1.0, 256.0);
                if dist_to_target < 40.0 {
                    self.fish_state = 11;
                    self.swim(0.4, 500.0);
                }
                self.func_80b70ed4(s, play);
                if near(self, 250.0) {
                    self.scare(1000);
                }
            }
            11 => {
                self.fish_target_pos = self.actor.home_pos;
                approach_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.05);
                approach_f(&mut self.rotation_step, 0.0, 1.0, 256.0);
                if dist_to_target >= 40.0 {
                    self.fish_state = 10;
                    self.swim(1.0, 2000.0);
                }
                self.func_80b70ed4(s, play);
                if near(self, 250.0) {
                    self.scare(1000);
                }
                if play.message_state() == TEXT_STATE_NONE {
                    let now = play.save.day_time as i32;
                    let (dusk, dawn) = (clock_time(18, 0), clock_time(5, 30));
                    if now >= dusk && now <= dusk + 27 {
                        self.fish_state = 7;
                        self.timer_array[3] = rand_s16(play, 150.0) + 200;
                    }
                    if now >= dawn - 1 && now < dawn + 27 {
                        self.fish_state = 7;
                        self.timer_array[3] = rand_s16(play, 150.0) + 200;
                    }
                }
            }
            0 => {
                approach_f(&mut self.actor.speed_xz, 1.0, 1.0, 0.05);
                approach_f(&mut self.rotation_step, 0.0, 1.0, 256.0);
                if self.timer_array[0] == 0 {
                    if self.unk_1a4 == 0 {
                        self.fish_state = 10;
                        self.fish_state_next = 10;
                    } else {
                        self.fish_state = 1;
                        self.timer_array[0] = rand_s16(play, 30.0) + 10;
                        let x = play.rand.centered_float(300.0);
                        let y = (water - 50.0) - play.rand.zero_float(50.0);
                        self.fish_target_pos = Vec3::new(x, y, play.rand.centered_float(300.0));
                        self.swim(1.0, 2000.0);
                    }
                }
                if s.lure_equipped == FS_LURE_SINKING {
                    self.func_80b70ed4(s, play);
                } else {
                    self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                }
            }
            1 if self.is_loach => {
                self.fish_state = -1;
                self.unk_1a4 = 20000;
                self.unk_1a2 = 20000;
                self.fish_target_pos = Vec3::new(0.0, -140.0, 0.0);
            }
            1 => {
                approach_f(&mut self.rotation_step, 4096.0, 1.0, 256.0);
                if near(self, 250.0) || self.timer_array[1] != 0 {
                    approach_f(&mut self.rotation_step, 8192.0, 1.0, 768.0);
                    approach_f(&mut self.actor.speed_xz, 4.2, 1.0, 0.75);
                    self.swim(1.2, 4000.0);
                    self.timer_array[0] = 20;
                } else {
                    self.swim(1.0, 2000.0);
                    approach_f(&mut self.actor.speed_xz, 1.5, 1.0, 0.1);
                }
                if self.timer_array[0] == 0 || dist_to_target < 50.0 {
                    self.fish_state = 0;
                    self.timer_array[0] = rand_s16(play, 30.0) + 3;
                    self.swim(1.0, 500.0);
                }
                if s.lure_equipped == FS_LURE_SINKING {
                    self.func_80b70ed4(s, play);
                } else {
                    self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                }
            }
            -1 => self.loach_deep(play, near(self, 250.0), dist_to_target, water),
            -2 => {
                if near(self, 250.0) || self.timer_array[1] != 0 {
                    self.fish_state = -1;
                    self.fish_target_pos.y = -120.0;
                } else {
                    self.loach_up(s, play, water);
                }
            }
            -25 => {
                if near(self, 250.0) || self.timer_array[1] != 0 {
                    self.fish_state = -1;
                    self.fish_target_pos.y = -120.0;
                } else {
                    approach_s(&mut self.rotation_target.x, 0x1000, 0x14, 0x6A);
                    if dist_to_target > 40.0 {
                        self.swim(0.7, 1200.0);
                        approach_f(&mut self.actor.speed_xz, 0.5, 1.0, 0.01);
                        approach_f(&mut self.rotation_step, 2048.0, 1.0, 128.0);
                    } else {
                        self.fish_state = -1;
                    }
                }
            }
            2 => {
                self.look(s, play, dist_to_target);
                if near(self, 100.0) {
                    self.scare(1000);
                }
            }
            3 => {
                self.lily_timer = 6;
                rot_xy_scale = 2;
                let side = if (f2s(player.pos.x) as i32 + s.d_80b7e118 as i32) & 1 != 0 { 30.0 } else { -30.0 };
                let offset = turned(s.lure_rot.y, Vec3::new(side, 0.0, 30.0));
                self.fish_target_pos = Vec3::new(s.lure_pos.x + offset.x, s.lure_pos.y - 10.0, s.lure_pos.z + offset.z);
                self.rotation_step = 4096.0;
                approach_f(&mut self.actor.speed_xz, self.speed_target * 0.8, 1.0, 1.0);
                if lure_gone(s, water) {
                    self.fish_state = self.fish_state_next;
                    self.timer_array[0] = 0;
                    self.swim(1.0, 2000.0);
                } else if self.timer_array[0] == 0 || dist_to_target < 30.0 {
                    self.fish_state = 4;
                    self.fish_target_pos = s.lure_pos;
                    self.rotation_step = 16384.0;
                    self.swim(1.2, 5000.0);
                    self.timer_array[0] = 20;
                }
            }
            4 => {
                approach_f(&mut self.rotation_step, 16384.0, 1.0, 4096.0);
                approach_s(&mut self.fish_limb_d_rot_z_delta, 0x4E20, 4, 0x1388);
                self.lily_timer = 50;
                rot_xy_scale = 2;
                self.fish_target_pos = s.lure_pos;
                approach_f(&mut self.actor.speed_xz, self.speed_target, 1.0, 1.0);
                if self.timer_array[0] == 0 || lure_gone(s, water) {
                    self.timer_array[0] = 0;
                    self.fish_state = self.fish_state_next;
                    self.swim(1.0, 2000.0);
                } else if dist_to_target < 10.0 {
                    if self.splash_by_size(s, play, false) {
                        self.leap_sfx(play, false);
                    }
                    self.bite(s, play);
                    s.fish_mouth_offset.y = 500.0 - play.rand.zero_float(400.0);
                    // The time to hook it in, by its size and the lure.
                    let l = self.fish_length;
                    let (range, base) = if s.lure_equipped == FS_LURE_SINKING {
                        match l {
                            l if l > 70.0 => (20.0, 10),
                            l if l > 60.0 => (30.0, 20),
                            l if l > 50.0 => (30.0, 30),
                            _ => (40.0, 40),
                        }
                    } else {
                        match l {
                            l if l > 70.0 => (5.0, 10),
                            l if l > 60.0 => (5.0, 15),
                            l if l > 50.0 => (5.0, 17),
                            _ => (5.0, 25),
                        }
                    };
                    let timer = rand_s16(play, range) + base;
                    s.lure_bit_timer = timer;
                    s.rumble_delay = timer;
                    play.rumble.set_override(0.0, if s.lure_equipped == FS_LURE_SINKING { 60 } else { 180 }, (timer * 3) as u8, 10);
                }
            }
            -3 => {
                self.lily_timer = 50;
                self.fish_target_pos = s.lure_pos;
                approach_f(&mut self.actor.speed_xz, 2.0, 1.0, 1.0);
                if self.timer_array[0] == 0 || lure_gone(s, water) {
                    self.timer_array[0] = 0;
                    self.fish_state = self.fish_state_next;
                    self.swim(1.0, 2000.0);
                } else if dist_to_target < 10.0 {
                    if s.lure_pos.y > water - 10.0 {
                        audio_play_actor_sfx2(play, NA_SE_EV_JUMP_OUT_WATER);
                        play.audio.play_sfx_centered(NA_SE_PL_CATCH_BOOMERANG);
                    }
                    self.splash_by_size(s, play, false);
                    self.bite(s, play);
                    s.lure_bit_timer = 30;
                    let sinking = s.lure_equipped == FS_LURE_SINKING;
                    s.rumble_delay = if sinking { 100 } else { 40 };
                    play.rumble.set_override(0.0, if sinking { 60 } else { 180 }, 90, 10);
                }
            }
            5 => {
                self.fight(s, play, water);
                if self.fish_state == 6 {
                    // hoistCatch.
                    self.catch(s, play);
                }
            }
            6 => self.catch(s, play),
            7 => {
                self.lily_timer = 50;
                rot_xy_scale = 5;
                self.rotation_step = 12288.0;
                let i = self.fish_index();
                let (of, var) = match i {
                    0..4 => (0, 1.0),
                    4..8 => (16, 2.0),
                    _ => (32, 3.0),
                };
                self.fish_target_pos = s.group_fishes[i + of].pos;
                s.fish_group_var = var;
                approach_f(&mut self.actor.speed_xz, 5.0, 1.0, 1.0);
                if dist_to_target < 20.0 {
                    approach_s(&mut self.fish_limb_d_rot_z_delta, 20000, 2, 4000);
                    if self.timer_array[2] == 0 && self.splash_by_size(s, play, false) {
                        let out = play.rand.zero_float(1.99) as u8 != 0;
                        self.leap_sfx(play, out);
                        self.timer_array[2] = rand_s16(play, 20.0) + 20;
                    }
                }
                if self.timer_array[3] == 0 {
                    self.fish_state = 10;
                    self.fish_state_next = 10;
                } else {
                    self.func_80b70ed4(s, play);
                    if near(self, 100.0) {
                        self.scare(500);
                    }
                }
            }
            _ => {}
        }
        approach_s(&mut self.fish_limb_ef_rot_y_delta, f2s((sin_s((self.state_and_timer as i32 * 0x1000) as i16) * 5000.0) + 5000.0), 2, 0x7D0);
        if self.fish_state != 6 {
            self.move_fish(s, play, water, rot_x_target, rot_y_target, rot_xy_scale);
        }
        if self.bubble_time != 0 {
            let range = (self.fish_length * 0.075) + 10.0;
            self.bubble_time -= 1;
            for _ in 0..2 {
                let x = self.actor.world_pos.x + play.rand.centered_float(range);
                let y = self.actor.world_pos.y + play.rand.centered_float(range);
                let z = self.actor.world_pos.z + play.rand.centered_float(range);
                let scale = play.rand.zero_float(0.035) + 0.04;
                spawn_bubble(&mut s.effects, &mut play.rand, Some(self.actor.projected_pos), Vec3::new(x, y, z), scale, 0);
            }
        }
    }

    /// `Fishing_UpdateFish`'s swimming: the scale, and the limbs' turns.
    fn beat(&mut self, water: f32) {
        approach_f(&mut self.fish_limb_rot_phase_step, self.unk_190, 1.0, 0.2);
        if self.fish_state == 6 {
            approach_f(&mut self.fish_limb_rot_phase_mag, self.unk_194, 0.2, 200.0);
        } else {
            let (mag, step) = if self.actor.world_pos.y > water { (1.5, 3.0) } else { (1.0, 1.0) };
            approach_f(&mut self.fish_limb_rot_phase_mag, self.unk_194 * mag, 1.0, 500.0 * step);
        }
        approach_s(&mut self.fish_limb_d_rot_z_delta, 0, 5, 500);
        let mag = self.fish_limb_rot_phase_mag;
        if !self.is_loach {
            self.actor.scale = Vec3::splat(self.fish_length * 15.0 * 0.00001);
            self.fish_limb_rot_phase += self.fish_limb_rot_phase_step;
            let phase = self.fish_limb_rot_phase;
            self.fish_limb23_rot_y_delta = f2s(phase.cos() * mag).wrapping_add(self.unk_16e);
            self.fish_limb4_rot_y_delta = f2s((phase + -1.2).cos() * mag * 1.6).wrapping_add(self.unk_16e);
        } else {
            let scale = self.fish_length * 65.0 * 0.000001;
            self.actor.scale = Vec3::new(scale * 1.1, scale * 1.1, scale);
            self.fish_limb_rot_phase += self.fish_limb_rot_phase_step * 0.8;
            let phase = self.fish_limb_rot_phase;
            for (i, r) in self.loach_rot_y_delta.iter_mut().enumerate() {
                *r = f2s((phase + (i as f32 * 2.1)).cos() * mag * 2.0).wrapping_add(self.unk_16e);
            }
            self.fish_limb23_rot_y_delta = f2s(((phase + 0.4).cos() * mag * 2.0) * 0.6);
        }
    }

    /// `Fishing_UpdateFish`'s 100: the aquarium's, as long as the record.
    fn update_aquarium(&mut self, s: &mut Statics, play: &mut PlayState) {
        self.handle_aquarium_dialog(s, play);
        self.actor.culling_volume_distance = 500.0;
        self.actor.culling_volume_scale = 300.0;
        let pos = self.actor.world_pos;
        self.light_info = LightInfo::point_no_glow(f2s(pos.x), f2s(f2s(pos.y) as f32 + 20.0), f2s(f2s(pos.z) as f32 - 50.0), [255; 3], 255);
        play.light_ctx.set_info(self.light_node, self.light_info);
        self.fish_length = s.fishing_record_length;
        let y = sin_s(play.gameplay_frames.wrapping_mul(300) as i16);
        let z = sin_s(play.gameplay_frames.wrapping_mul(230) as i16) * 2.0;
        self.actor.world_pos = Vec3::new(130.0, 55.0 + y, 1300.0 + z);
        self.actor.shape_rot.y = -0x8000;
        if self.actor.projected_pos.z < 200.0 && self.actor.projected_pos.z > 0.0 {
            let x = play.rand.centered_float(5.0) + 130.0;
            let z = play.rand.centered_float(5.0) + 1280.0;
            let scale = play.rand.zero_float(0.02) + 0.03;
            spawn_bubble(&mut s.effects, &mut play.rand, None, Vec3::new(x, 40.0, z), scale, 1);
        }
        let t = self.state_and_timer as i32;
        approach_s(&mut self.fish_limb_ef_rot_y_delta, f2s((sin_s((t * 0x800) as i16) * 2500.0) + 2500.0), 2, 0x7D0);
        approach_s(&mut self.fish_limb89_rot_y_delta, f2s(sin_s((t * 0xA00) as i16) * 1500.0), 2, 0x7D0);
        self.swim(0.3, 1000.0 / 3.0);
    }

    /// `Fishing_UpdateFish`'s -1: a loach round the bottom.
    fn loach_deep(&mut self, play: &mut PlayState, scared: bool, dist_to_target: f32, water: f32) {
        approach_s(&mut self.rotation_target.x, 0, 0x14, 0x20);
        if scared || self.timer_array[1] != 0 {
            approach_f(&mut self.actor.speed_xz, 3.0, 1.0, 0.75);
            self.swim(1.0, 4000.0);
            self.timer_array[0] = 20;
            approach_f(&mut self.rotation_step, 4096.0, 1.0, 256.0);
            if play.gameplay_frames.is_multiple_of(32) {
                self.fish_target_pos.x = play.rand.centered_float(600.0);
                self.fish_target_pos.z = play.rand.centered_float(600.0);
                self.fish_target_pos.y = -120.0;
            }
        } else if dist_to_target > 50.0 {
            self.swim(0.8, 1500.0);
            approach_f(&mut self.actor.speed_xz, 1.0, 1.0, 0.1);
            approach_f(&mut self.rotation_step, 2048.0, 1.0, 128.0);
        } else {
            self.swim(0.4, 500.0);
            approach_zero_f(&mut self.actor.speed_xz, 1.0, 0.02);
            approach_f(&mut self.rotation_step, 0.0, 1.0, 256.0);
        }
        if self.unk_1a4 == 0 {
            self.fish_state = 10;
            self.fish_state_next = 10;
        } else if self.unk_1a4 & 0x7FF == 0 && self.unk_1a4 < 15000 {
            self.fish_state = -2;
            self.actor.world_rot.x = 0;
            self.actor.shape_rot.x = 0;
            self.fish_target_pos.y = water + 10.0;
            self.fish_target_pos.x = play.rand.zero_float(50.0);
            self.fish_target_pos.z = play.rand.zero_float(50.0);
        }
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `Fishing_UpdateFish`'s -2: a loach up for air.
    fn loach_up(&mut self, s: &mut Statics, play: &mut PlayState, water: f32) {
        self.swim(0.6, 1000.0);
        approach_s(&mut self.rotation_target.x, -0x1000, 0x14, 0x100);
        if self.actor.world_pos.y < water - 20.0 {
            approach_f(&mut self.actor.speed_xz, 0.5, 1.0, 0.1);
        } else {
            approach_zero_f(&mut self.actor.speed_xz, 1.0, 0.01);
            if self.actor.speed_xz == 0.0 || self.actor.world_pos.y > water - 5.0 {
                self.fish_target_pos.x = play.rand.zero_float(300.0);
                self.fish_target_pos.z = play.rand.zero_float(300.0);
                self.fish_target_pos.y = self.actor.floor_height + 10.0;
                self.fish_state = -25;
                self.rotation_step = 0.0;
                let pos = Vec3::new(self.fish_mouth_pos.x, water, self.fish_mouth_pos.z);
                spawn_ripple(&mut s.effects, Some(self.actor.projected_pos), pos, 10.0, 300.0, 150, 90);
                spawn_ripple(&mut s.effects, Some(self.actor.projected_pos), pos, 30.0, 400.0, 150, 90);
                audio_play_actor_sfx2(play, NA_SE_PL_CATCH_BOOMERANG);
                return;
            }
        }
        approach_f(&mut self.rotation_step, 2048.0, 1.0, 128.0);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `Fishing_UpdateFish`'s 2: beside the lure, till it bites or has had enough.
    fn look(&mut self, s: &mut Statics, play: &mut PlayState, dist_to_target: f32) {
        let side = if (EN_FISH_PARAM as i32 + self.fish_index() as i32 + s.d_80b7e118 as i32) & 1 != 0 { 10.0 } else { -10.0 };
        let offset = turned(s.lure_rot.y, Vec3::new(side, 0.0, 0.0));
        self.fish_target_pos.x = s.lure_pos.x + offset.x;
        self.fish_target_pos.z = s.lure_pos.z + offset.z;
        let sinking = s.lure_equipped == FS_LURE_SINKING;
        self.fish_target_pos.y = s.lure_pos.y
            - match (sinking, self.is_loach) {
                (true, _) => 0.0,
                (_, false) => 15.0,
                _ => 5.0,
            };
        if self.fish_target_pos.y <= self.actor.floor_height {
            self.fish_target_pos.y = self.actor.floor_height + 3.0;
        }
        if !sinking && self.actor.world_pos.y > self.fish_target_pos.y {
            let step = (self.actor.world_pos.y - self.fish_target_pos.y) * 0.1;
            approach_f(&mut self.actor.world_pos.y, self.fish_target_pos.y, 0.1, step);
        }
        approach_f(&mut self.rotation_step, 8192.0, 1.0, 384.0);
        if pressed(play, BTN_A) {
            self.perception += 0.005;
        }
        if s.wiggle_attraction != 0 {
            self.perception += if s.wiggle_attraction == 1 { 0.01 } else { 0.05 };
            s.wiggle_attraction = 0;
        }
        if pressed(play, BTN_B) {
            self.perception += 0.008;
        }
        if dist_to_target < (self.fish_length * 0.5) + 20.0 {
            if self.unk_15e == 0 {
                self.swim(1.0, 500.0);
                self.timer_array[0] = rand_s16(play, 10.0) + 2;
            }
            approach_f(&mut self.actor.speed_xz, -0.2, 1.0, 0.1);
            self.unk_15e = 1;
        } else {
            if self.unk_15e != 0 {
                self.swim(1.0, 3000.0);
                self.rotation_step = 0.0;
            }
            approach_f(&mut self.actor.speed_xz, 3.0, 1.0, 0.15);
            self.unk_15e = 0;
        }
        let mut multiplier = match self.fish_length {
            l if l >= 60.0 => 0.3,
            l if l >= 45.0 => 0.6,
            _ => 1.0,
        };
        // Dusk, dawn, fog and rain are better.
        let now = play.save.day_time as i32;
        if now >= clock_time(17, 0) && now < clock_time(19, 0) {
            multiplier *= 1.75;
        } else if (now >= clock_time(5, 0) && now < clock_time(7, 0)) || s.fishing_foggy {
            multiplier *= 1.5;
        } else if s.storm_strength as u8 != 0 {
            multiplier *= 3.0;
        }
        let mut chance = 0.03 * multiplier;
        if sinking {
            chance *= 5.0;
        }
        if (self.timer_array[0] == 1 || play.rand.zero_one() < chance) && play.rand.zero_one() < self.perception * multiplier {
            if !self.is_loach {
                self.fish_state = 3;
                self.swim(1.2, 5000.0);
                self.timer_array[0] = rand_s16(play, 10.0);
            } else {
                self.fish_state = -3;
                self.swim(1.0, 3000.0);
                self.timer_array[0] = 40;
            }
            self.speed_target = play.rand.zero_float(1.5) + if sinking { 3.0 } else { 4.5 };
        }
        if s.rod_cast_state != 3 || self.timer_array[2] == 0 || sq_xz(self.actor.world_pos).sqrt() > 800.0 {
            self.fish_state = self.fish_state_next;
            self.timer_array[1] = rand_s16(play, 30.0) + 50;
            self.timer_array[0] = rand_s16(play, 10.0) + 5;
            self.swim(1.0, 2000.0);
            self.rotation_step = 0.0;
        }
    }

    /// The lure's in its mouth: `Fishing_UpdateFish`'s 5 to come.
    fn bite(&mut self, s: &mut Statics, play: &PlayState) {
        self.fish_state = 5;
        self.swim(1.2, 5000.0);
        self.timer_array = [0, 150, 0, 120];
        s.rod_cast_state = 4;
        s.fishing_hooked_fish = play.cur_actor;
        s.line_hooked = false;
        s.rod_pullback = 100;
        s.fish_fight_time = 0;
    }

    /// `Fishing_UpdateFish`'s 5: on the line.
    fn fight(&mut self, s: &mut Statics, play: &mut PlayState, water: f32) {
        let (stick_y, sinking) = (play.input.rel.stick_y as i32, s.lure_equipped == FS_LURE_SINKING);
        self.actor.culling_volume_distance = 1200.0;
        self.actor.culling_volume_scale = 200.0;
        s.fish_fight_time = s.fish_fight_time.wrapping_add(1);
        approach_s(&mut self.fish_limb_d_rot_z_delta, 0x2AF8, 4, 0xBB8);
        s.fishing_hooked_fish = play.cur_actor;
        let away = self.actor.yaw_towards_player.wrapping_add(-0x8000);
        with_player(play, |p| approach_s(&mut p.actor.shape_rot.y, away, 5, 0x500));
        if !s.line_hooked && s.sinking_lure_segment_index < 20 && s.lure_timer & 3 == 0 {
            s.sinking_lure_segment_index += 1;
        }
        // The line pulled, to hook it.
        if s.lure_bit_timer != 0 && !s.line_hooked && ((stick_y < -50 && s.stick_adj_y_prev > -40) || pressed(play, BTN_A)) {
            if stick_y < -50 {
                let t = 40.0 - ((self.fish_length - 30.0) * 1.333333);
                if t > 0.0 {
                    self.unk_152 = t as u8;
                    self.unk_154 = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
                    self.unk_156 = 1;
                }
            }
            self.fish_limb_rot_phase_step = 1.7;
            self.fish_limb_rot_phase_mag = 7000.0;
            s.line_hooked = true;
            play_bgm(play, 8, NA_BGM_ENEMY);
            s.fishing_music_delay = 0;
            let strength = self.fish_length * if self.is_loach { 3.0 } else { 2.0 } + 120.0;
            play.rumble.set_override(0.0, strength.min(255.0) as u8, 120, 5);
            s.rumble_delay = 40;
            s.rod_hit_timer = 10;
            play.audio.play_sfx_centered(NA_SE_IT_FISHING_HIT);
        }
        if self.actor.world_pos.y < water {
            let mask = if self.timer_array[1] > 30 { 7 } else { 0xF };
            if self.state_and_timer & mask == 0 && play.rand.zero_one() < 0.75 && s.rumble_delay == 0 {
                let mut strength: f32 = match self.fish_length {
                    l if l >= 70.0 => 255.0,
                    l if l >= 60.0 => 230.0,
                    l if l >= 50.0 => 200.0,
                    l if l >= 40.0 => 170.0,
                    _ => 140.0,
                };
                if mask == 0xF {
                    strength *= 3.0 / 4.0;
                }
                let duration = play.rand.zero_float(5.0) as i16 + 10;
                play.rumble.set_override(0.0, strength as u8, duration as u8, 5);
            }
            if self.timer_array[1] > 30 {
                self.pull(s, play);
            } else {
                self.tire(s, play);
            }
        }
        if s.line_hooked || !sinking {
            let bend = if self.actor.speed_xz < 3.0 {
                if s.lure_timer & 8 != 0 { -0.8 } else { -0.75 }
            } else if s.lure_timer & 4 != 0 {
                -0.9
            } else {
                -0.85
            };
            approach_f(&mut s.d_80b7a6c0, 35.0, 0.1, 3.5);
            approach_f(&mut s.d_80b7a6bc, bend, 0.3, 0.1);
        }
        s.reel_line_pos[LAST] = self.fish_mouth_pos;
        let next = s.reel_line_pos[LAST - 1];
        let d = s.reel_line_pos[LAST] - next;
        if d.x * d.x + d.y * d.y + d.z * d.z > 20.0 * 20.0 {
            let step = 2.0 * (self.actor.speed_xz * 1.5);
            approach_f(&mut self.actor.world_pos.x, next.x, 0.2, step);
            approach_f(&mut self.actor.world_pos.y, next.y, 0.2, step * 5.0 * 0.1);
            approach_f(&mut self.actor.world_pos.z, next.z, 0.2, step);
        }
        if held(play, BTN_A) || stick_y < -30 {
            if s.rod_pullback < 100 {
                s.rod_pullback += 1;
            }
        } else if s.rod_pullback != 0 {
            s.rod_pullback -= 1;
        }
        let missed = s.lure_bit_timer == 0 && !s.line_hooked;
        if s.rod_cast_state < 3
            || s.fish_fight_time >= 6000
            || missed
            || s.rod_pullback == 0
            || (s.lure_timer & 0x7F == 0 && play.rand.zero_one() < 0.05 && !sinking)
        {
            // Lost.
            s.fishing_caught_text_delay = 20;
            if missed {
                s.fishing_caught_text_id = 0x4081;
                if s.prize_won(play) {
                    s.fishing_caught_text_delay = 0;
                }
            } else {
                s.fishing_caught_text_id = 0x4082;
                play.rumble.set_override(0.0, 1, 3, 1);
                stop_bgm(play, 10);
            }
            self.fish_state = 0;
            self.fish_state_next = 0;
            self.unk_1a4 = 10000;
            self.unk_1a2 = 500;
            self.timer_array[1] = 50;
            self.timer_array[0] = 0;
            self.swim(1.0, 3000.0);
            if s.rod_cast_state == 4 {
                s.rod_cast_state = 3;
            }
            s.fishing_music_delay = 50;
            s.rod_reeling_speed = 0.5;
            self.unk_152 = 0;
        } else if self.actor.xz_dist_to_player < 50.0 {
            // Landed.
            self.fish_state = 6;
            self.timer_array[0] = 100;
            with_player(play, |p| p.unk_860 = 3);
            play.rumble.set_override(0.0, 1, 3, 1);
            s.fishes_caught = s.fishes_caught.wrapping_add(1);
            play.start_manual();
            s.fishing_player_cinematic_state = 100;
            s.catch_cam_x = 45.0;
            s.rod_cast_state = 5;
            self.swim(1.0, 500.0);
            self.fish_limb_rot_phase_mag = 5000.0;
            if self.actor.world_pos.y <= water {
                self.leap_sfx(play, true);
                self.splash_by_size(s, play, true);
            }
        }
    }

    /// The fight's first half: it pulls away, or leaps.
    fn pull(&mut self, s: &mut Statics, play: &mut PlayState) {
        if self.timer_array[0] == 0 {
            let away = binang_to_rad(self.actor.yaw_towards_player.wrapping_add(-0x8000));
            for _ in 0..100 {
                let offset = turned(play.rand.centered_float(3.0 * PI / 4.0) + away, Vec3::new(0.0, 0.0, 200.0));
                self.fish_target_pos.x = self.actor.world_pos.x + offset.x;
                self.fish_target_pos.z = self.actor.world_pos.z + offset.z;
                if sq_xz(self.fish_target_pos) < 750.0 * 750.0 {
                    break;
                }
            }
            if play.rand.zero_one() < 0.1 && self.timer_array[3] == 0 {
                let strength = match self.fish_length {
                    l if l >= 60.0 => 255,
                    l if l >= 50.0 => 200,
                    _ => 180,
                };
                play.rumble.set_override(0.0, strength, 90, 2);
                self.timer_array = [20, 100, 20, 100];
                self.fish_target_pos.y = 300.0;
                s.rumble_delay = 40;
                s.rod_pullback = rand_s16(play, 30.0) + 20;
            } else {
                self.timer_array[0] = rand_s16(play, 10.0) + 3;
                self.timer_array[2] = 0;
                self.fish_target_pos.y = -70.0 - play.rand.zero_float(150.0);
            }
        }
        if self.timer_array[2] != 0 {
            s.rod_reeling_speed = 0.0;
            self.swim(1.6, 6000.0);
            approach_f(&mut self.actor.speed_xz, 7.5, 1.0, 1.0);
            approach_s(&mut self.fish_limb_d_rot_z_delta, 20000, 2, 4000);
        } else {
            if !s.line_hooked && s.lure_equipped == FS_LURE_SINKING {
                self.swim(1.0, 2000.0);
                approach_f(&mut self.actor.speed_xz, 3.0, 1.0, 0.2);
            } else {
                self.swim(1.4, 5000.0);
                approach_f(&mut self.actor.speed_xz, 5.0, 1.0, 0.5);
            }
            s.rod_reeling_speed = 1.0 - self.weight();
        }
    }

    /// The fight's second half: it tires.
    fn tire(&mut self, s: &mut Statics, play: &mut PlayState) {
        if self.timer_array[1] & 0xF == 0 && held(play, BTN_A) && (self.fish_length < 60.0 || s.fish_fight_time >= 2000) {
            self.unk_152 = (rand_s16(play, 30.0) + 15) as u8;
            self.unk_154 = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        }
        self.swim(1.0, 4500.0);
        s.rod_reeling_speed = 1.3 - self.weight();
        approach_f(&mut self.actor.speed_xz, 2.0, 1.0, 0.5);
        if self.timer_array[1] == 0 {
            self.unk_152 = 0;
            let (range, base) = match s.fish_fight_time {
                t if t < 2000 => (50.0, 50),
                t if t < 3000 => (20.0, 30),
                _ => (10.0, 25),
            };
            self.timer_array[1] = rand_s16(play, range) + base;
        }
    }

    /// What its length takes off the reel's speed; a loach's more.
    fn weight(&self) -> f32 {
        let w = self.fish_length * 0.00899;
        if self.is_loach { w * 1.4 } else { w }
    }

    /// `Fishing_UpdateFish`'s 6: held up to the camera, then kept, swapped or let go.
    fn catch(&mut self, s: &mut Statics, play: &mut PlayState) {
        let player = link(play);
        approach_s(&mut self.fish_limb_d_rot_z_delta, 11000, 2, 4000);
        approach_f(&mut s.catch_cam_x, 15.0, 0.05, 0.75);
        let (y, z, at_y) = if s.adult { (30.0, 55.0, 40.0) } else { (10.0, 50.0, 25.0) };
        let yaw = binang_to_rad(player.yaw);
        s.sub_cam_eye = player.pos + turned(yaw, Vec3::new(s.catch_cam_x, y, z));
        s.sub_cam_at = player.pos + Vec3::new(0.0, at_y, 0.0);
        if self.timer_array[0] == 90 {
            play_bgm(play, 9, NA_BGM_HEART_GET);
            s.fishing_caught_text_delay = 40;
            if !self.is_loach {
                s.fish_length_to_weigh = self.fish_length as u16;
                s.fishing_caught_text_id = match s.fish_length_to_weigh {
                    75.. => 0x409F,
                    50.. => 0x4091,
                    _ => 0x4083,
                };
            } else {
                s.fish_length_to_weigh = (2.0 * self.fish_length) as u16;
                s.fishing_caught_text_id = 0x4099;
            }
            self.keep_state = 0;
        }
        self.unk_160 = -0x4000;
        self.actor.shape_rot = Rot { x: 0, y: player.yaw.wrapping_add(0x5000), z: 0 };
        self.unk_162 = 0;
        self.unk_164 = 0;
        self.unk_16e = 0;
        let target = player.r_hand + turned(yaw, Vec3::new(4.0, -10.0, 5.0));
        approach_f(&mut self.actor.world_pos.x, target.x, 1.0, 6.0);
        approach_f(&mut self.actor.world_pos.y, target.y, 1.0, 6.0);
        approach_f(&mut self.actor.world_pos.z, target.z, 1.0, 6.0);
        s.rod_line_spooled = 188.0;
        if self.timer_array[0] <= 50 && matches!(play.message_state(), TEXT_STATE_CHOICE | TEXT_STATE_NONE) && self.keep_state <= 1 && play.message_should_advance() {
            close(play);
            let choice = play.msg_ctx.choice_index;
            if self.keep_state == 0 {
                if choice == 0 {
                    if s.fish_on_hand_length == 0.0 {
                        s.fish_on_hand_length = self.fish_length;
                        s.fish_on_hand_is_loach = self.is_loach;
                        s.lure_caught_with = s.lure_equipped;
                        self.actor.kill();
                    } else if !self.is_loach && !s.fish_on_hand_is_loach && f2s(s.fish_on_hand_length) > f2s(self.fish_length) {
                        self.keep_state = 1;
                        self.timer_array[0] = 0x3C;
                        play.start_textbox(0x4098, None);
                    } else {
                        std::mem::swap(&mut s.fish_on_hand_length, &mut self.fish_length);
                        std::mem::swap(&mut s.fish_on_hand_is_loach, &mut self.is_loach);
                        s.lure_caught_with = s.lure_equipped;
                    }
                }
                if self.keep_state == 0 {
                    s.rod_cast_state = 0;
                }
            } else {
                if choice != 0 {
                    std::mem::swap(&mut s.fish_on_hand_length, &mut self.fish_length);
                    s.lure_caught_with = s.lure_equipped;
                    // (The C doesn't write the one in hand's kind: neither's a loach here.)
                    self.is_loach = s.fish_on_hand_is_loach;
                }
                s.rod_cast_state = 0;
            }
        }
        if s.rod_cast_state == 0 {
            if !self.actor.killed {
                self.fish_state = 0;
                self.fish_state_next = 0;
                self.unk_1a4 = 10000;
                self.unk_1a2 = 500;
                self.timer_array[1] = 50;
                self.timer_array[0] = 0;
                self.swim(1.0, 2000.0);
                match self.model().skel_anime(play) {
                    Ok(skel) => self.skel = skel,
                    Err(e) => log::error!("Fishing: {e:#}"),
                }
            }
            s.d_80b7e148 = 520.0;
            s.rod_line_spooled = 195.0;
            stop_bgm(play, 10);
            s.fishing_music_delay = 20;
            s.fishing_player_cinematic_state = 3;
        }
    }

    /// `Fishing_UpdateFish`'s end: the turn, the move, in and out of the water, and against the ground.
    fn move_fish(&mut self, s: &mut Statics, play: &mut PlayState, water: f32, rot_x_target: i16, rot_y_target: i16, rot_xy_scale: i16) {
        let loach_deep = matches!(self.fish_state, -1 | -2 | -25);
        let (mut x, mut y) = ((4, 0x2000), (4, 0x2000));
        let mut z_scale = 4;
        if self.actor.world_pos.y > water {
            self.swim(1.5, 5000.0);
            approach_s(&mut self.unk_16e, 0, 5, 0x7D0);
            (x.0, y.0, z_scale) = (3, 3, 3);
            self.timer_array[2] = 0;
            self.unk_184 -= 1.0;
        } else {
            approach_zero_f(&mut self.unk_184, 1.0, 2.0);
            if !loach_deep {
                self.rotation_target.x = 0;
            }
            self.rotation_target.y = 0;
            self.rotation_target.z = 0;
            let turn = f2s(smooth_step_to_s(&mut self.actor.world_rot.y, rot_y_target, rot_xy_scale, f2s(self.rotation_step)) as f32 * 3.0).clamp(-8000, 8000);
            approach_s(&mut self.actor.world_rot.x, rot_x_target, rot_xy_scale, f2s(self.rotation_step * 0.5));
            if self.actor.speed_xz >= 3.2 {
                approach_s(&mut self.unk_16e, turn, 2, 20000);
            } else {
                approach_s(&mut self.unk_16e, turn, 3, 3000);
            }
            self.actor.update_velocity_xyz();
        }
        self.actor.update_pos();
        self.actor.world_pos.y += self.unk_184 * 1.5;
        if self.unk_152 != 0 {
            self.rotation_target.y = self.unk_154;
            self.unk_152 -= 1;
            y = if self.unk_156 != 0 { (5, 0x4000) } else { (10, 0x800) };
            self.rotation_target.x = (-0x500i16).wrapping_sub(self.actor.shape_rot.x);
            x = (5, 0x4000);
        } else {
            self.unk_156 = 0;
        }
        approach_s(&mut self.unk_160, self.rotation_target.x, x.0, x.1);
        approach_s(&mut self.unk_162, self.rotation_target.y, y.0, y.1);
        approach_s(&mut self.unk_164, self.rotation_target.z, z_scale, 0x2000);
        if self.actor.speed_xz <= 0.5 {
            approach_s(&mut self.actor.shape_rot.x, 0, 10, self.unk_178);
            approach_s(&mut self.unk_178, 0x500, 1, 0x20);
        } else {
            approach_s(&mut self.actor.shape_rot.x, self.actor.world_rot.x.wrapping_neg(), 10, 0x1000);
            self.unk_178 = 0;
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if !loach_deep {
            if self.actor.world_pos.y > water && self.actor.prev_pos.y <= water {
                self.splash_by_size(s, play, true);
                self.leap_sfx(play, true);
                self.unk_184 = self.actor.velocity.y;
                self.actor.velocity.y = 0.0;
                self.rotation_target.z = f2s(play.rand.centered_float(32768.0));
            } else if self.actor.world_pos.y < water && self.actor.prev_pos.y >= water {
                if self.unk_184 < -5.0 {
                    self.unk_184 = -5.0;
                }
                self.actor.world_rot.x = -0xFA0;
                self.splash_by_size(s, play, true);
                self.bubble_time = 20;
                self.leap_sfx(play, false);
            }
        }
        let projected = Some(self.actor.projected_pos);
        let pos = self.actor.world_pos;
        if pos.y < water && pos.y > water - 10.0 && self.state_and_timer & 1 == 0 && self.actor.speed_xz > 0.0 {
            spawn_ripple(&mut s.effects, projected, Vec3::new(pos.x, water, pos.z), 80.0, 500.0, 150, 90);
        }
        if self.actor.speed_xz <= 0.0 && self.fish_state != 5 {
            return;
        }
        let velocity_y = self.actor.velocity.y;
        let down = self.fish_length * 0.1;
        self.actor.world_pos.y -= down;
        self.actor.prev_pos.y -= down;
        self.actor.velocity.y = -1.0;
        self.actor.update_bg_check_info(&play.col, 30.0, 30.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_6);
        self.actor.world_pos.y += down;
        self.actor.prev_pos.y += down;
        self.actor.velocity.y = velocity_y;
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.bump_timer = 20;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
            return;
        }
        if self.actor.world_pos.y > water {
            // Leaping about on the bank.
            self.unk_184 = play.rand.zero_float(3.0) + 3.0;
            self.actor.velocity.x = self.actor.world_pos.x * -0.003;
            self.actor.velocity.z = self.actor.world_pos.z * -0.003;
            audio_play_actor_sfx2(play, NA_SE_EV_FISH_LEAP);
            self.splash_by_size2(s, play);
            self.rotation_target.z = if play.rand.zero_one() < 0.5 { 0x4000 } else { -0x4000 };
            self.rotation_target.x = if play.rand.zero_one() < 0.5 { 0 } else { f2s(play.rand.centered_float(32.0)).wrapping_add(-0x8000) };
            self.rotation_target.y = f2s(play.rand.centered_float(16384.0));
            self.swim(1.0, 5000.0);
            self.fish_limb_rot_phase_mag = 5000.0;
        } else {
            self.unk_184 = 0.0;
            if self.fish_state == 5 && self.state_and_timer & 1 == 0 {
                let x = self.actor.world_pos.x + play.rand.centered_float(10.0);
                let z = self.actor.world_pos.z + play.rand.centered_float(10.0);
                let pos = Vec3::new(x, self.actor.floor_height + 5.0, z);
                spawn_water_dust(&mut s.effects, &mut play.rand, projected, pos, (self.fish_length * 0.005) + 0.15);
            }
        }
    }
}

/// The lure's wound in, out of the water, or near the bank.
fn lure_gone(s: &Statics, water: f32) -> bool {
    s.rod_cast_state != 3 || s.lure_pos.y > water + 5.0 || sq_xz(s.lure_pos).sqrt() > 800.0
}
