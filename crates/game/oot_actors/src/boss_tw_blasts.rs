//! `Boss_Tw`'s blasts: what the merged Twinrova shoots (`BossTw_BlastFire`, `BossTw_BlastIce`), the
//! fire and the ice on the ground, which count down here but are drawn by Koume and Kotake (whose
//! `workf` they move), and the balls the sisters come back from (`BossTw_DeathBall`). The overlay's
//! notes are in `boss_tw`.

use eng_math::{approach_f, approach_s, f2s};
use glam::Vec3;
use oot_game::actor_ctx::audio_play_actor_sfx2;
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::{AC_HIT, AT_HIT, DMG_SHIELD};
use oot_game::play::PlayState;
use oot_game::sys_matrix::MtxF;

use crate::bg_spot02_objects::NA_SE_VO_LI_DEMO_DAMAGE;
use crate::boss_tw::*;
use crate::boss_tw_effects::*;

impl BossTw {
    /// `BossTw_BlastFire`.
    pub(crate) fn blast_fire(&mut self, play: &mut PlayState) {
        if self.kind() == TW_FIRE_BLAST { self.blast_fly(play, true) } else { self.fire_on_ground(play) }
    }

    /// `BossTw_BlastIce`.
    pub(crate) fn blast_ice(&mut self, play: &mut PlayState) {
        if self.kind() == TW_ICE_BLAST { self.blast_fly(play, false) } else { self.ice_on_ground(play) }
    }

    /// `TW_FIRE_BLAST`, `TW_ICE_BLAST`: at where Link was, until the ground, a wall or his shield.
    fn blast_fly(&mut self, play: &mut PlayState, fire: bool) {
        match self.cs_state1 {
            0 | 1 | 10 => {
                if self.cs_state1 == 0 {
                    self.actor.scale = Vec3::splat(0.03);
                    self.cs_state1 = 1;
                    let target = link(play).pos + Vec3::new(0.0, 30.0, 0.0);
                    (self.actor.world_rot.x, self.actor.world_rot.y, _) = way(self.actor.world_pos, target);
                    self.actor.speed_xz = 20.0;
                    self.blast_tail_pos = [self.actor.world_pos; 50];
                    self.workf[TAIL_ALPHA] = 255.0;
                }
                self.blast_active = true;
                if self.timers[0] != 0 {
                    self.blast_off_shield(play, fire);
                    return;
                }
                self.actor.update_velocity_xyz();
                self.actor.update_pos();
                audio_play_actor_sfx2(play, if fire { NA_SE_EN_TWINROBA_SHOOT_FIRE } else { NA_SE_EN_TWINROBA_SHOOT_FREEZE } - SFX_FLAG);
                self.ground_blast_pos.y = get_floor_y(self.actor.world_pos);
                if self.ground_blast_pos.y >= 0.0 {
                    if self.ground_blast_pos.y != 35.0 {
                        self.ground_blast_pos.x = self.actor.world_pos.x;
                        self.ground_blast_pos.z = self.actor.world_pos.z;
                        self.spawn_ground_blast(play, fire as i16);
                    } else {
                        for _ in 0..50 {
                            let vel = centered(play, 20.0);
                            let scale = play.rand.zero_float(10.0) + 25.0;
                            add_flame(play, self.actor.world_pos, vel, Vec3::ZERO, scale, self.blast_type);
                        }
                        play.env_ctx.light_blend = 0.5;
                    }
                    self.cs_state1 = 2;
                    self.timers[0] = 20;
                } else {
                    for _ in 0..10 {
                        let from = self.blast_tail_pos[play.rand.zero_float(29.9) as usize];
                        let pos = from + centered(play, 40.0);
                        let ax = play.rand.centered_float(0.5);
                        let az = play.rand.centered_float(0.5);
                        let scale = (play.rand.zero_float(2.0) as i16 + 8) as f32;
                        add_dot(play, pos, Vec3::ZERO, Vec3::new(ax, 0.4, az), scale, fire as i16, 75);
                    }
                }
            }
            2 => {
                approach_f(&mut self.workf[TAIL_ALPHA], 0.0, 1.0, 15.0);
                if self.timers[0] == 0 {
                    self.actor.kill();
                }
            }
            _ => {}
        }
    }

    /// The third of a kind the mirror shield's taken in (`csState1` 10): 30 frames, and then 50 of the
    /// charge let go where it points.
    fn blast_off_shield(&mut self, play: &mut PlayState, fire: bool) {
        let l = link(play);
        self.actor.world_pos = Vec3::new(l.r_hand.x, -2000.0, l.r_hand.z);
        for (d, t) in self.magic_dir.iter_mut().zip(l.shield_dir()) {
            approach_s(d, t, 0xA, 0x800);
        }
        if self.timers[0] == 50 {
            let s = st(play);
            s.shield_flash_timer = 10;
            s.shield_flash_scroll = 7;
            play.env_ctx.light_blend = 1.0;
        }
        if self.timers[0] <= 50 {
            let (shoot, refl) = if fire { (NA_SE_EN_TWINROBA_SHOOT_FIRE, NA_SE_EN_TWINROBA_REFL_FIRE) } else { (NA_SE_EN_TWINROBA_SHOOT_FREEZE, NA_SE_EN_TWINROBA_REFL_FREEZE) };
            audio_play_actor_sfx2(play, shoot - SFX_FLAG);
            audio_play_actor_sfx2(play, refl - SFX_FLAG);
            // @bug (game): 32678, not 32768.
            let rad = |a: i16| (a as f32 / 32678.0) * std::f32::consts::PI;
            let mut m = MtxF::IDENTITY;
            m.rotate_y(rad(self.magic_dir[1]));
            m.rotate_x(rad(self.magic_dir[0]));
            let vel = m.mult_vec3f(Vec3::new(0.0, 0.0, 50.0));
            add_shield_blast(play, l.r_hand, vel, Vec3::ZERO, 10.0, 80.0, (self.timers[0] * 10).min(255), fire as i16);
        }
        if self.timers[0] == 1 {
            let s = st(play);
            s.env_type = 0;
            if fire {
                s.shield_fire_charge += 1;
            } else {
                s.shield_ice_charge += 1;
            }
            self.actor.kill();
        }
    }

    /// `TW_FIRE_BLAST_GROUND`: it spreads for `timers[0]`, burning Link in it; then dies down, three
    /// times as fast with ice shot since.
    fn fire_on_ground(&mut self, play: &mut PlayState) {
        let iced = st(play).ground_blast_type == 2;
        if self.timers[0] != 0 {
            if self.timers[0] == 1 {
                st(play).env_type = 0;
            }
            if iced {
                self.timers[0] = 0;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_FIRE_EXP - SFX_FLAG);
            let l = link(play);
            let (at, scale) = with_tw(play, Who::Koume, |k| (k.ground_blast_pos2, k.workf[KM_GD_CRTR_SCL])).unwrap_or_default();
            let d = at - l.pos;
            if !l.burning && l.grounded && d.y.abs() < 10.0 && (d.x * d.x + d.z * d.z).sqrt() < scale * 4550.0 {
                burn_player(play);
                if self.work[BURN_TMR] == 0 {
                    player_voice(play, NA_SE_VO_LI_DEMO_DAMAGE);
                    self.work[BURN_TMR] = 40;
                }
                with_tw(play, Who::Twinrova, |t| t.timers[2] = 100);
            }
            with_tw(play, Who::Koume, |k| approach_f(&mut k.workf[KM_GD_CRTR_SCL], 0.04, 0.1, 0.002));
            return;
        }
        let f = if iced { 3.0 } else { 1.0 };
        let smoke = with_tw(play, Who::Koume, |k| {
            approach_f(&mut k.workf[KM_GD_FLM_A], 0.0, 1.0, 10.0 * f);
            approach_f(&mut k.workf[KM_GD_FLM_SCL], 0.0, 1.0, 0.03 * f);
            approach_f(&mut k.workf[KM_GD_SMOKE_A], 0.0, 1.0, 3.0 * f);
            approach_f(&mut k.workf[KM_GRND_CRTR_A], 0.0, 1.0, 6.0 * f);
            k.workf[KM_GD_SMOKE_A]
        });
        if smoke.unwrap_or(0.0) <= 0.0 {
            self.actor.kill();
        }
    }

    /// `TW_ICE_BLAST_GROUND`: likewise the ice; it's Kotake's draw that freezes Link on it.
    fn ice_on_ground(&mut self, play: &mut PlayState) {
        let fired = st(play).ground_blast_type == 1;
        let at = with_tw(play, Who::Kotake, |k| k.ground_blast_pos2).unwrap_or(Vec3::ZERO);
        let up = Vec3::new(0.0, 0.13, 0.0);
        if self.timers[0] != 0 {
            if self.timers[0] == 1 {
                st(play).env_type = 0;
            }
            if fired {
                self.timers[0] = 0;
            }
            audio_play_actor_sfx2(play, NA_SE_EV_ICE_FREEZE - SFX_FLAG);
            let sisters = with_tw(play, Who::Twinrova, |t| t.action == Action::Wait).unwrap_or(false);
            if self.timers[0] > if sisters { 70 } else { 20 } {
                let x = play.rand.centered_float(320.0);
                let z = play.rand.centered_float(320.0);
                let scale = play.rand.zero_float(5.0) + 20.0;
                add_dmg_cloud(play, TWEFF_3, at + Vec3::new(x, 0.0, z), Vec3::ZERO, up, scale, 0, 0, 80);
                let vx = play.rand.centered_float(10.0);
                let vz = play.rand.centered_float(10.0);
                let vy = play.rand.zero_float(3.0) + 3.0;
                let scale = play.rand.zero_float(5.0) + 15.0;
                add_dmg_cloud(play, TWEFF_3, at + Vec3::new(vx * 0.5, 0.0, vz * 0.5), Vec3::new(vx, vy, vz), up, scale, 255, 2, 130);
            }
            let timer = self.timers[0];
            let shine = (timer % 4 == 0).then(|| (2.0 * (play.rand.zero_float(9.9) as i16) as f32 * std::f32::consts::PI) / 10.0);
            with_tw(play, Who::Kotake, |k| {
                approach_f(&mut k.workf[UNK_F9], 80.0, 1.0, 3.0);
                approach_f(&mut k.workf[UNK_F11], 255.0, 1.0, 10.0);
                approach_f(&mut k.workf[UNK_F12], 0.04, 0.1, 0.002);
                approach_f(&mut k.workf[UNK_F16], 70.0, 1.0, 5.0);
                if timer == 70 || timer == 30 {
                    k.workf[UNK_F16] = 10.0;
                }
                if let Some(a) = shine {
                    k.workf[UNK_F15] = a;
                }
            });
            return;
        }
        if fired && with_tw(play, Who::Kotake, |k| k.workf[UNK_F11]).unwrap_or(0.0) > 1.0 {
            for _ in 0..3 {
                let x = play.rand.centered_float(280.0);
                let z = play.rand.centered_float(280.0);
                let scale = play.rand.zero_float(5.0) + 20.0;
                add_dmg_cloud(play, TWEFF_3, at + Vec3::new(x, 30.0, z), Vec3::ZERO, up, scale, 0, 0, 80);
            }
        }
        let f = if fired { 3.0 } else { 1.0 };
        let halo = with_tw(play, Who::Kotake, |k| {
            approach_f(&mut k.workf[UNK_F14], 0.0, 1.0, 0.2 * f);
            approach_f(&mut k.workf[UNK_F11], 0.0, 1.0, 5.0 * f);
            approach_f(&mut k.workf[UNK_F9], 0.0, 1.0, f);
            k.workf[UNK_F9]
        });
        if halo.unwrap_or(0.0) <= 0.0 {
            self.actor.kill();
        }
    }

    /// `BossTw_BlastShieldCheck`: the mirror shield takes it in, three of a kind to let go; one of the
    /// other kind, or any on another shield, is split and the charge lost.
    fn blast_shield_check(&mut self, play: &mut PlayState) -> bool {
        if self.cs_state1 != 1 || self.collider.base.ac_flags & AC_HIT == 0 {
            return false;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        self.collider.base.at_flags &= !AT_HIT;
        if !self.collider.info.ac_hit_elem.is_some_and(|e| e.at_dmg_info.dmg_flags & DMG_SHIELD != 0) {
            return false;
        }
        self.work[INVINC_TIMER] = 7;
        play.env_ctx.light_blend = 1.0;
        play.rumble.request(0.0, 100, 5, 4);
        let l = link(play);
        if l.mirror_shield {
            let fire = self.blast_type == 1;
            let args = fire as i16;
            let s = st(play);
            let (own, other) = if fire { (&mut s.shield_fire_charge, &mut s.shield_ice_charge) } else { (&mut s.shield_ice_charge, &mut s.shield_fire_charge) };
            if *other != 0 {
                *other = 0;
                add_shield_deflect(play, 10.0, args);
            } else {
                *own += 1;
                s.shield_flash_timer = *own * 2 + 8;
                s.shield_flash_scroll = -7;
                add_shield_hit(play, 10.0, args);
            }
            let s = st(play);
            if s.shield_ice_charge >= 3 || s.shield_fire_charge >= 3 {
                self.timers[0] = 80;
                self.cs_state1 = 10;
                self.magic_dir = l.shield_dir();
                s.shield_flash_timer = 8;
            } else {
                self.cs_state1 = 2;
                self.timers[0] = 20;
                s.env_type = 0;
            }
        } else {
            add_shield_deflect(play, 10.0, self.blast_type);
            self.cs_state1 = 2;
            self.timers[0] = 20;
            let s = st(play);
            s.env_type = 0;
            s.shield_ice_charge = 0;
            s.shield_fire_charge = 0;
            play.audio.play_sfx_centered(NA_SE_IT_SHIELD_REFLECT_MG2);
        }
        true
    }

    /// `BossTw_BlastUpdate`.
    pub(crate) fn update_blast(&mut self, play: &mut PlayState) {
        self.work[CS_TIMER_1] = self.work[CS_TIMER_1].wrapping_add(1);
        self.work[CS_TIMER_2] = self.work[CS_TIMER_2].wrapping_add(1);
        self.step_tail(30);
        self.act(play);
        self.count_timers();
        for t in [INVINC_TIMER, BURN_TMR] {
            if self.work[t] != 0 {
                self.work[t] -= 1;
            }
        }
        self.actor.focus_pos = self.actor.world_pos;
        self.collider.update(&self.actor);
        if self.blast_active && self.work[INVINC_TIMER] == 0 && !self.blast_shield_check(play) {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        self.blast_active = false;
    }

    /// `BossTw_DeathBall`: about Twinrova till she's gone, then off to where its sister comes back.
    pub(crate) fn death_ball(&mut self, play: &mut PlayState) {
        if self.work[CS_TIMER_1] % 16 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_FB_FLY);
        }
        let Some((cs_state2, at)) = with_tw(play, Who::Twinrova, |t| (t.cs_state2, t.actor.world_pos)) else { return };
        if cs_state2 < 2 {
            if self.timers[0] == 0 {
                self.timers[0] = 20;
                self.target_pos.x = play.rand.centered_float(100.0) + at.x;
                self.target_pos.y = play.rand.centered_float(50.0) + 400.0;
                self.target_pos.z = play.rand.centered_float(100.0) + at.z;
            }
            self.timers[1] = 10;
            self.rotate_speed = 8192.0;
            self.actor.speed_xz = 5.0;
        } else {
            if self.timers[1] == 9 {
                self.target_pos.y = 413.0;
                self.actor.world_pos.x = 0.0;
                self.actor.world_pos.z = 0.0;
                self.blast_tail_pos = [self.actor.world_pos; 50];
            }
            let sister = if self.kind() == TW_DEATHBALL_KOUME { Who::Koume } else { Who::Kotake };
            if let Some(p) = with_tw(play, sister, |s| s.actor.world_pos) {
                self.target_pos.x = p.x;
                self.target_pos.z = p.z;
            }
            approach_f(&mut self.target_pos.y, 263.0, 1.0, 2.0);
            if self.target_pos.y == 263.0 {
                approach_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.2);
                if cs_state2 == 3 {
                    self.actor.kill();
                }
            }
        }
        let (pitch, yaw, _) = way(self.actor.world_pos, self.target_pos);
        let step = f2s(self.rotate_speed);
        approach_s(&mut self.actor.world_rot.x, pitch, 5, step);
        approach_s(&mut self.actor.world_rot.y, yaw, 5, step);
        self.actor.update_velocity_xyz();
        self.actor.update_pos();
    }
}
