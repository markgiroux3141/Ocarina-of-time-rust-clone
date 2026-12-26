//! `Boss_Ganon`'s balls: the actors of params 0x64 up, all he spawns (`parent`). The overlay's notes are
//! in `boss_ganon`.
//!
//! - **The light ball** (`BossGanon_LightBall_Update`, 0x64): at Link; a sword's (or a bottle's) swing
//!   sends it back, a shield bursts it. On the way back he hits it again (`unk_1C2` 1, 2), 7 times in 10
//!   (always the first two times from 250 or more away), or misses (3, 4). The floor under its burst
//!   falls. 0x12C the flash as the light arrow's light closes, 0x190 the big magic's burst.
//! - **The light arrow's light** (`func_808E1EB4`, 0xC8 to 0xD1): out of him and back in, the first with
//!   the burst and the 1000 frames of sparks.
//! - **The big magic** (`func_808E2544`): 0xFA to 0xFF fly into the one he gathers; 0x104 to 0x108 at
//!   Link, winding, five abreast. A spin attack within 80 sends one straight at him; a hit off (anything
//!   but a shield that isn't the mirror's) somewhere past him; it strikes him either way within 45.

use std::f32::consts::PI;

use eng_math::{approach_f, approach_s, approach_zero_f, atan2_s};
use glam::Vec3;
use oot_game::actor::{BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{actor_set_player_knockback_large, player_play_sfx};
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::play::PlayState;

use crate::boss_ganon::*;
use crate::boss_ganon_effects::*;
use crate::boss_tw::{binang_to_rad_alt, centered, way, with_player};
use crate::player::STATE1_1;

/// `PLAYER_MWA_SPIN_ATTACK_1H` (`player.h`).
const MWA_SPIN_ATTACK_1H: usize = 24;
/// `PLAYER_SHIELD_MIRROR`.
const SHIELD_MIRROR: u8 = 3;

/// The ball's end this frame (`spBA`).
const NOTHING: i16 = 0;
const REFLECTED: i16 = 1;
const SHIELDED: i16 = 2;
const HIT_DORF: i16 = 3;
const OUT_OF_ROOM: i16 = 4;
const HIT_LINK: i16 = 5;

/// What the balls read of Link.
#[derive(Debug, Clone, Copy, Default)]
struct Link {
    pos: Vec3,
    yaw: i16,
    /// `PLAYER_STATE1_SWINGING_BOTTLE`.
    bottle: bool,
    swinging: bool,
    /// `meleeWeaponAnimation >= PLAYER_MWA_SPIN_ATTACK_1H`.
    spin: bool,
    mirror_shield: bool,
}

fn link(play: &mut PlayState) -> Link {
    with_player(play, |p| Link {
        pos: p.actor.world_pos,
        yaw: p.actor.shape_rot.y,
        bottle: p.state1 & STATE1_1 != 0,
        swinging: p.melee_weapon_state != 0,
        spin: p.melee_weapon_animation as usize >= MWA_SPIN_ATTACK_1H,
        mirror_shield: p.current_shield as u8 == SHIELD_MIRROR,
    })
    .unwrap_or_default()
}

/// `SFX_PLAY_AT_POS(&player->actor.projectedPos, id)`.
fn link_sfx(play: &mut PlayState, id: u16) {
    if let Some(h) = play.player {
        player_play_sfx(play, h, id);
    }
}

/// Struck by a ball: the sparks on Link, 60 frames.
fn shock_link(dorf: &mut BossGanon) {
    dorf.timers[2] = 20;
    dorf.unk_4e4 = SPARK_TIMES;
    dorf.unk_2e6 = 0;
    dorf.unk_2e8 = 60;
    dorf.unk_508 = 4.0;
}

impl BossGanon {
    /// `f` with `this->actor.parent`, Ganondorf. (His `update` is over: he's ahead of them in the list.)
    fn with_dorf<R>(&self, play: &mut PlayState, f: impl FnOnce(&mut BossGanon, &mut PlayState) -> R) -> Option<R> {
        let h = self.actor.parent?;
        let mut a = play.actors.take(h)?;
        let r = a.as_any_mut().downcast_mut::<BossGanon>().map(|d| f(d, play));
        play.actors.put_back(h, a);
        r
    }

    /// `world.rot` on `target`: `Math_Atan2S(z, x)`, `Math_Atan2S(xz, y)`.
    pub(crate) fn aim_at(&mut self, target: Vec3) {
        let d = target - self.actor.world_pos;
        self.actor.world_rot.y = atan2_s(d.z, d.x);
        self.actor.world_rot.x = atan2_s((d.x * d.x + d.z * d.z).sqrt(), d.y);
    }

    /// `Actor_UpdateVelocityXYZ`, `Actor_UpdatePos`.
    fn fly(&mut self) {
        self.actor.update_velocity_xyz();
        self.actor.update_pos();
    }

    /// `this->actor.shape.rot.z += (s16)(Rand_ZeroOne() * 20000.0f) + 0x4000`.
    fn roll(&mut self, play: &mut PlayState) {
        let by = (play.rand.zero_one() * 20000.0) as i32 as i16 as i32 + 0x4000;
        self.actor.shape_rot.z = (self.actor.shape_rot.z as i32 + by) as i16;
    }

    /// The trail's next place.
    fn trail(&mut self) {
        self.unk_1a6 += 1;
        if self.unk_1a6 >= 15 {
            self.unk_1a6 = 0;
        }
        self.unk_2ec[self.unk_1a6 as usize] = self.actor.world_pos;
    }

    /// `BossGanon_LightBall_Update`.
    pub(crate) fn update_light_ball(&mut self, play: &mut PlayState) {
        self.unk_1a2 = self.unk_1a2.wrapping_add(1);
        self.with_dorf(play, |d, _| d.env_light_mode = 1);
        if self.unk_1a8 != 0 {
            self.burst(play);
            return;
        }
        self.sfx(play, NA_SE_EN_GANON_FIRE - SFX_FLAG);
        self.actor.scale = Vec3::splat(if self.unk_1a2 % 2 != 0 { 6.0 } else { 5.25 });
        self.roll(play);
        self.count_timers();
        let l = link(play);
        let chest = self.with_dorf(play, |d, _| d.unk_1fc).unwrap_or_default();
        // Before it moves (the C's).
        let to_dorf = (chest - self.actor.world_pos).length();
        let to_link = (l.pos + Vec3::new(0.0, 40.0, 0.0) - self.actor.world_pos).length();
        let from = self.actor.world_pos;
        self.fly();
        let end = self.volley(play, &l, chest, from, to_dorf, to_link);
        self.land(play, end);
    }

    /// The burst (`unk_1A8` 1) and the flash (2).
    fn burst(&mut self, play: &mut PlayState) {
        if self.unk_1a8 == 2 {
            approach_zero_f(&mut self.fwork[FWORK_1], 1.0, 10.0);
            approach_f(&mut self.actor.scale.x, 30.0, 0.5, 100.0);
        } else {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x1000);
            self.with_dorf(play, |d, _| d.lens_flare_timer = 1);
            st(play).lens_flare_pos = self.actor.world_pos;
            approach_zero_f(&mut self.fwork[FWORK_1], 1.0, 30.0);
            approach_f(&mut self.actor.scale.x, 20.0, 0.5, 100.0);
            self.fwork[FWORK_0] += (PI / 2.0) + play.rand.zero_float(PI / 4.0);
        }
        self.actor.scale = Vec3::splat(self.actor.scale.x);
        if self.fwork[FWORK_1] == 0.0 {
            self.actor.kill();
        }
    }

    /// `LightBall_Update`'s `unk_1C2`: 0 to Link, 1 and 2 back to him and he returns it, 3 and 4 he
    /// doesn't. Its end.
    fn volley(&mut self, play: &mut PlayState, l: &Link, chest: Vec3, from: Vec3, to_dorf: f32, to_link: f32) -> i16 {
        // The way to a target from where it was before it moved.
        let aim = |this: &mut BossGanon, target: Vec3| {
            let to = std::mem::replace(&mut this.actor.world_pos, from);
            this.aim_at(target);
            this.actor.world_pos = to;
        };
        match self.unk_1c2 {
            0 => {
                let facing = self.with_dorf(play, |d, _| d.actor.yaw_towards_player).unwrap_or(0).wrapping_add(-0x8000);
                let bottle = l.bottle && (l.yaw.wrapping_sub(facing) as i32).abs() < 0x2000 && to_link <= 25.0;
                if self.collider.base.ac_flags & AC_HIT != 0 || bottle {
                    self.collider.base.ac_flags &= !AC_HIT;
                    let dmg_flags = self.collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.dmg_flags);
                    if !bottle && dmg_flags & DMG_SHIELD != 0 {
                        link_sfx(play, NA_SE_IT_SHIELD_REFLECT_MG);
                        play.rumble.request(self.actor.xyz_dist_to_player_sq, 255, 20, 150);
                        return SHIELDED;
                    }
                    aim(self, chest);
                    self.unk_1a4 += 1;
                    self.timers[1] = 2;
                    link_sfx(play, NA_SE_IT_SWORD_REFLECT_MG);
                    play.rumble.request(self.actor.xyz_dist_to_player_sq, 180, 20, 100);
                    let far = self.with_dorf(play, |d, _| d.actor.xyz_dist_to_player_sq > 250.0 * 250.0) == Some(true);
                    if !bottle {
                        self.unk_1c2 = if (far && self.unk_1a4 < 3) || play.rand.zero_one() < 0.7 { 1 } else { 3 };
                        if l.spin {
                            self.actor.speed_xz = 20.0;
                        }
                    } else {
                        self.unk_1c2 = if play.rand.zero_one() < 0.9 { 1 } else { 3 };
                    }
                    REFLECTED
                } else if to_link <= 25.0 {
                    actor_set_player_knockback_large(play, 3.0, self.actor.world_rot.y, 0.0, 0x30);
                    play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EN_GANON_HIT_THUNDER);
                    self.with_dorf(play, |d, _| shock_link(d));
                    HIT_LINK
                } else {
                    NOTHING
                }
            }
            1 => {
                let reach = if self.actor.speed_xz >= 19.0 { 250.0 } else { 170.0 };
                let swings = self.with_dorf(play, |d, _| {
                    let ready = d.action == Action::PlayTennis && d.unk_1c2 == 1 && to_dorf < reach;
                    if ready {
                        d.start_volley = true;
                    }
                    ready
                });
                if swings == Some(true) {
                    self.timers[0] = 8;
                    self.unk_1c2 = 2;
                }
                NOTHING
            }
            2 if self.timers[0] == 1 => {
                aim(self, l.pos + Vec3::new(0.0, 40.0, 0.0));
                self.timers[1] = 2;
                self.sfx(play, NA_SE_IT_SWORD_REFLECT_MG);
                self.sfx(play, NA_SE_EN_GANON_AT_RETURN);
                self.unk_1c2 = 0;
                REFLECTED
            }
            2 | 4 if to_dorf < 30.0 => {
                for id in [NA_SE_EN_GANON_DAMAGE1, NA_SE_EN_GANON_HIT_THUNDER] {
                    play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, id);
                }
                HIT_DORF
            }
            3 if to_dorf < 100.0 => {
                self.with_dorf(play, |d, _| d.start_volley = true);
                self.unk_1c2 = 4;
                NOTHING
            }
            _ => NOTHING,
        }
    }

    /// The rest of `LightBall_Update`: its collider, its sparkles, the floor, and its end.
    fn land(&mut self, play: &mut PlayState, mut end: i16) {
        self.collider.update(&self.actor);
        if self.timers[1] == 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        for _ in 0..2 {
            let at = centered(play, 30.0) + self.actor.world_pos;
            let scale = play.rand.zero_float(500.0) + 700.0;
            spawn_sparkle(play, at, Vec3::ZERO, Vec3::new(0.0, 0.2, 0.0), scale, 0x1E);
        }
        if self.actor.world_pos.y < 10.0 {
            self.actor.update_bg_check_info(&play.col, 0.0, 20.0, 20.0, UPDBGCHECKINFO_FLAG_2);
        }
        let pos = self.actor.world_pos;
        if pos.x.abs() > 465.0 || pos.y > 500.0 || pos.z.abs() > 465.0 {
            end = OUT_OF_ROOM;
        }
        if end == NOTHING && self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
            return;
        }
        let (scale, length, spread, count) = if end == REFLECTED {
            (play.rand.zero_float(100.0) + 300.0, 10.0, 25.0, 40)
        } else {
            let scale = play.rand.zero_float(200.0) + 500.0;
            play.sfx_source_play_sfx_at_fixed_world_pos(pos, 80, NA_SE_EN_GANON_HIT_THUNDER);
            (scale, 15.0, 30.0, 70)
        };
        for _ in 0..count {
            let vel = if end != NOTHING {
                centered(play, spread)
            } else {
                let x = play.rand.centered_float(spread);
                let y = play.rand.zero_float(25.0);
                Vec3::new(x, y, play.rand.centered_float(spread))
            };
            spawn_light_ray(play, pos, vel, Vec3::ZERO, scale, length, 0x1E);
        }
        if end == REFLECTED {
            return;
        }
        self.unk_1a8 = 1;
        if end == NOTHING {
            check_falling_platforms(play, pos);
        }
        self.with_dorf(play, |d, play| {
            if end == HIT_DORF {
                d.setup_hit_by_light_ball(play);
            } else if d.action == Action::PlayTennis {
                d.setup_wait(play);
                if end == HIT_LINK {
                    d.timers[0] = 125;
                }
            }
        });
    }

    /// `func_808E1EB4`.
    pub(crate) fn update_light_energy(&mut self, play: &mut PlayState) {
        self.unk_1a2 = self.unk_1a2.wrapping_add(1);
        self.with_dorf(play, |d, _| d.env_light_mode = 1);
        self.actor.scale = Vec3::splat(6.0);
        self.roll(play);
        self.count_timers();
        self.fly();
        self.trail();
        match self.unk_1c2 {
            0 => {
                if self.timers[0] == 0 {
                    self.unk_1c2 = 1;
                }
            }
            1 => {
                let chest = self.with_dorf(play, |d, _| d.unk_1fc).unwrap_or_default();
                let (pitch, yaw, _) = way(self.actor.world_pos, chest);
                approach_s(&mut self.actor.world_rot.x, pitch, 1, 0x1000);
                approach_s(&mut self.actor.world_rot.y, yaw, 1, 0x1000);
                if (chest - self.actor.world_pos).length() < 40.0 {
                    self.unk_1c2 = 2;
                    self.timers[0] = 30;
                    self.actor.speed_xz = 0.0;
                    if TYPE.get(self.actor.params) == PARAMS_LIGHT_ENERGY {
                        self.light_burst(play, chest);
                    }
                    self.actor.world_pos.y = 5000.0;
                }
            }
            _ => {
                if self.timers[0] == 0 {
                    self.actor.kill();
                }
            }
        }
    }

    /// The light's in him: 150 rays, the flash, 1000 frames of sparks.
    fn light_burst(&mut self, play: &mut PlayState, chest: Vec3) {
        play.audio.play_sfx_centered(NA_SE_EN_GANON_DAMAGE2);
        play.audio.play_sfx_centered(NA_SE_EN_GANON_DD_THUNDER);
        for _ in 0..150 {
            let vel = centered(play, 25.0);
            let scale = play.rand.zero_float(500.0) + 1000.0;
            spawn_light_ray(play, chest, vel, vel * -0.03, scale, 15.0, 0x14);
        }
        self.with_dorf(play, |d, play| {
            d.unk_4e4[1..15].fill(1000);
            d.unk_2e6 = 1000;
            d.unk_2e8 = 0;
            d.screen_flash_timer = 4;
            d.lens_flare_timer = 10;
            d.lens_flare_mode = 1;
            d.unk_508 = 10.0;
            d.spawn(play, chest, [0; 3], PARAMS_FLASH);
        });
    }

    /// `func_808E2544`.
    pub(crate) fn update_big_magic(&mut self, play: &mut PlayState) {
        self.unk_1a2 = self.unk_1a2.wrapping_add(1);
        self.actor.scale = Vec3::splat(0.01);
        self.count_timers();
        self.fly();
        self.trail();
        let rot = self.actor.world_rot;
        let slot = &mut self.unk_3c4[self.unk_1a6 as usize];
        slot.x = binang_to_rad_alt(rot.x);
        slot.y = binang_to_rad_alt(rot.y);
        let mut num_effects = match self.unk_1c2 {
            0 => {
                self.gather(play);
                0
            }
            1 => {
                approach_zero_f(&mut self.fwork[FWORK_1], 1.0, 40.0);
                if self.fwork[FWORK_1] == 0.0 {
                    self.actor.kill();
                }
                0
            }
            10 | 11 => self.big_magic_at_link(play),
            12 => self.big_magic_at_dorf(play),
            _ => 0,
        };
        if self.unk_1c2 >= 0xB {
            let wall = 465.0 + if self.unk_1c2 == 0xC { -65.0 } else { 0.0 };
            let pos = self.actor.world_pos;
            if pos.x.abs() > wall || pos.z.abs() > wall || pos.y < 0.0 || pos.y > 450.0 {
                self.unk_1c2 = 1;
                self.actor.speed_xz = 0.0;
                num_effects = 10;
                check_falling_platforms(play, pos);
                self.with_dorf(play, |d, play| d.spawn(play, pos, [0; 3], PARAMS_BURST));
            }
        }
        if num_effects != 0 {
            let pos = self.actor.world_pos;
            play.sfx_source_play_sfx_at_fixed_world_pos(pos, 80, NA_SE_EN_FANTOM_THUNDER);
            for _ in 0..num_effects {
                let vel = centered(play, 30.0);
                let scale = play.rand.zero_float(200.0) + 500.0;
                spawn_light_ray(play, pos, vel, Vec3::ZERO, scale, 15.0, 0x1E);
            }
        }
    }

    /// `shape.rot.y` to `yaw`, faster and faster.
    fn turn_faster(&mut self, yaw: i16) {
        approach_s(&mut self.actor.shape_rot.y, yaw, 1, self.cs_cam_max_step_scale as i16);
        approach_f(&mut self.cs_cam_max_step_scale, 4096.0, 1.0, 256.0);
    }

    /// `unk_1C2` 0: winding into the big magic he gathers.
    fn gather(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 40.0;
        approach_f(&mut self.fwork[FWORK_1], 255.0, 1.0, 40.0);
        let target = self.with_dorf(play, |d, _| d.unk_278).unwrap_or_default();
        let (pitch, yaw, xz) = way(self.actor.world_pos, target);
        let wind = ((xz * 700.0) / 10.0).min(6144.0);
        self.actor.world_rot.x = (pitch as f32 + cos_of(self.unk_1a2, 0x2200) * wind) as i32 as i16;
        self.turn_faster(yaw);
        self.actor.world_rot.y = (sin_of(self.unk_1a2, 0x1A00) * wind + self.actor.shape_rot.y as f32) as i32 as i16;
        if (target - self.actor.world_pos).length() < 45.0 {
            self.unk_1c2 = 1;
            self.actor.speed_xz = 0.0;
        }
    }

    /// Struck: back 30 (`speed` -30 for one move), on to him.
    fn knock_back(&mut self) {
        self.unk_1c2 = 0xC;
        self.actor.speed_xz = -30.0;
        self.fly();
    }

    /// `unk_1C2` 10 and 11: at Link. How many rays its end has.
    fn big_magic_at_link(&mut self, play: &mut PlayState) -> i32 {
        let l = link(play);
        if self.unk_1c2 == 10 {
            self.unk_1c2 = 0xB;
            self.timers[0] = 14;
            self.collider.dim.radius = 15;
            self.collider.dim.height = 20;
            self.collider.dim.y_shift = -10;
            self.actor.speed_xz = 20.0;
            self.fwork[FWORK_1] = 255.0;
            self.unk_1f0 = l.pos;
            let (_, yaw, _) = way(self.actor.world_pos, l.pos);
            // The five an eighth of a turn apart, the third straight at him.
            self.actor.shape_rot.y = (yaw as i32 + ((TYPE.get(self.actor.params) as i32) << 0xD) - 0x20_C000) as i16;
        }
        if self.timers[0] != 0 {
            self.unk_1f0 = l.pos;
            let (pitch, yaw, _) = way(self.actor.world_pos, l.pos + Vec3::new(0.0, 30.0, 0.0));
            self.actor.shape_rot.x = pitch;
            self.turn_faster(yaw);
        }
        let wind = ((self.actor.xyz_dist_to_player_sq.sqrt() * 200.0) / 10.0).min(13824.0);
        self.actor.world_rot.x = (cos_of(self.unk_1a2, 0x3400) * wind * 0.1 + self.actor.shape_rot.x as f32) as i32 as i16;
        self.actor.world_rot.y = (sin_of(self.unk_1a2, 0x1A00) * wind + self.actor.shape_rot.y as f32) as i32 as i16;

        if l.swinging && l.spin && self.actor.xz_dist_to_player < 80.0 {
            self.knock_back();
            self.unk_1f0 = self.with_dorf(play, |d, _| d.unk_1fc).unwrap_or_default();
            return 10;
        }
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            let dmg_flags = self.collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.dmg_flags);
            if dmg_flags & DMG_SHIELD == 0 || l.mirror_shield {
                play.rumble.request(self.actor.xyz_dist_to_player_sq, 180, 20, 100);
                self.knock_back();
                let chest = self.with_dorf(play, |d, _| d.unk_1fc).unwrap_or_default();
                let x = play.rand.centered_float(700.0) + chest.x;
                let y = play.rand.centered_float(200.0) + chest.y;
                let past = Vec3::new(x, y, play.rand.centered_float(700.0) + chest.z);
                self.unk_1f0 = past + (past - self.actor.world_pos) * 100.0;
                return 10;
            }
        }
        self.collider.update(&self.actor);
        if self.timers[1] == 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        if (l.pos + Vec3::new(0.0, 30.0, 0.0) - self.actor.world_pos).length() < 30.0 {
            self.unk_1c2 = 1;
            self.actor.speed_xz = 0.0;
            if self.with_dorf(play, |d, _| d.timers[2]) == Some(0) {
                actor_set_player_knockback_large(play, 3.0, self.actor.world_rot.y, 0.0, 0x50);
                play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EN_GANON_HIT_THUNDER);
                self.with_dorf(play, |d, _| shock_link(d));
                return 40;
            }
        }
        0
    }

    /// `unk_1C2` 12: sent back.
    fn big_magic_at_dorf(&mut self, play: &mut PlayState) -> i32 {
        self.actor.speed_xz = 20.0;
        let (pitch, yaw, xz) = way(self.actor.world_pos, self.unk_1f0);
        let wind = ((xz * 700.0) / 10.0).min(6144.0);
        self.actor.world_rot.y = (yaw as f32 + sin_of(self.unk_1a2, 0x2200) * wind) as i32 as i16;
        self.actor.world_rot.x = (pitch as f32 + cos_of(self.unk_1a2, 0x1800) * wind) as i32 as i16;
        let pos = self.actor.world_pos;
        let struck = self.with_dorf(play, |d, play| {
            let near = (d.unk_1fc - pos).length() < 45.0;
            if near {
                d.setup_hit_by_light_ball(play);
            }
            near
        });
        if struck == Some(true) {
            self.timers[0] = 150;
            self.unk_1c2 = 1;
            self.actor.speed_xz = 0.0;
            return 40;
        }
        0
    }
}
