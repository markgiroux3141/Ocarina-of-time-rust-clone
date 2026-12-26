//! `Fishing`'s particles (`sEffects` of `ovl_Fishing/z_fishing.c`: `Fishing_Spawn*`,
//! `Fishing_UpdateEffects`): 130 slots, which the pond's owner moves and draws. The first 100 are the
//! pond's, the rain's from 30 on, and slot 0 is the owner's hat's once it sinks (whatever was there).
//!
//! - **Ripples** spread and fade (`FS_EFF_RIPPLE`); **dust splashes** are the drops a splash throws, each
//!   a ripple where it lands, half the time (`FS_EFF_DUST_SPLASH`); **water dust** is the mud off the
//!   bottom (`FS_EFF_WATER_DUST`); **bubbles** go up to the water, or to the aquarium's
//!   (`FS_EFF_BUBBLE`).
//! - **Rain drops** (`FS_EFF_RAIN_DROP`) become rings on the water (`FS_EFF_RAIN_RIPPLE`) or splashes on
//!   the bank (`FS_EFF_RAIN_SPLASH`).
//! - **The hat** (`FS_EFF_OWNER_HAT`) goes down to the bottom, and its loss costs 50 rupees.

use eng_math::{approach_f, approach_s, f2s};
use glam::Vec3;
use oot_game::play::{PlayState, Rand};
use oot_game::sys_matrix::MtxF;

use crate::fishing::Statics;

/// `FishingEffectType`.
pub const FS_EFF_NONE: u8 = 0;
pub const FS_EFF_RIPPLE: u8 = 1;
pub const FS_EFF_DUST_SPLASH: u8 = 2;
pub const FS_EFF_WATER_DUST: u8 = 3;
pub const FS_EFF_BUBBLE: u8 = 4;
pub const FS_EFF_RAIN_DROP: u8 = 5;
pub const FS_EFF_OWNER_HAT: u8 = 6;
pub const FS_EFF_RAIN_RIPPLE: u8 = 7;
pub const FS_EFF_RAIN_SPLASH: u8 = 8;

/// `FISHING_EFFECT_COUNT`.
pub const FISHING_EFFECT_COUNT: usize = 130;

/// `FishingEffect`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FishingEffect {
    pub pos: Vec3,
    pub vel: Vec3,
    pub accel: Vec3,
    pub ty: u8,
    pub timer: u8,
    pub alpha: i16,
    pub state: i16,
    pub alpha_max: i16,
    pub scale: f32,
    /// `rot`: a rain drop's; a ripple's size to reach (x) and its rate (y); the mud's size (x).
    pub rot: Vec3,
}

/// The spawners' test: what's at `projectedPos` is behind the camera or over 500 away from it.
fn too_far(projected_pos: Option<Vec3>) -> bool {
    projected_pos.is_some_and(|p| p.z > 500.0 || p.z < 0.0)
}

/// `Fishing_SpawnRipple`.
pub fn spawn_ripple(effects: &mut [FishingEffect], projected_pos: Option<Vec3>, pos: Vec3, scale: f32, rot_x: f32, alpha: i16, count_limit: usize) {
    if too_far(projected_pos) {
        return;
    }
    if let Some(e) = effects.iter_mut().take(count_limit).find(|e| e.ty == FS_EFF_NONE) {
        (e.ty, e.pos, e.vel, e.accel) = (FS_EFF_RIPPLE, pos, Vec3::ZERO, Vec3::ZERO);
        e.scale = scale * 0.0025;
        e.rot.x = rot_x * 0.0025;
        if scale > 300.0 {
            e.alpha = 0;
            e.alpha_max = alpha;
            e.state = 0;
            e.rot.y = (e.rot.x - e.scale) * 0.05;
        } else {
            e.alpha = alpha;
            e.state = 1;
            e.rot.y = (e.rot.x - e.scale) * 0.1;
        }
    }
}

/// `Fishing_SpawnDustSplash`: a free slot, or one of the rain's.
pub fn spawn_dust_splash(effects: &mut [FishingEffect], rand: &mut Rand, projected_pos: Option<Vec3>, pos: Vec3, vel: Vec3, scale: f32) {
    if too_far(projected_pos) {
        return;
    }
    if let Some(e) = effects.iter_mut().take(100).find(|e| matches!(e.ty, FS_EFF_NONE | FS_EFF_RAIN_DROP | FS_EFF_RAIN_RIPPLE | FS_EFF_RAIN_SPLASH)) {
        (e.ty, e.pos, e.vel, e.accel) = (FS_EFF_DUST_SPLASH, pos, vel, Vec3::NEG_Y);
        e.alpha = 100 + f2s(rand.zero_float(100.0));
        e.scale = scale;
    }
}

/// `Fishing_SpawnWaterDust`.
pub fn spawn_water_dust(effects: &mut [FishingEffect], rand: &mut Rand, projected_pos: Option<Vec3>, pos: Vec3, scale: f32) {
    if too_far(projected_pos) {
        return;
    }
    if let Some(e) = effects.iter_mut().take(90).find(|e| e.ty == FS_EFF_NONE) {
        (e.ty, e.pos, e.vel, e.accel) = (FS_EFF_WATER_DUST, pos, Vec3::ZERO, Vec3::new(0.0, 0.05, 0.0));
        e.alpha = 255;
        e.timer = f2s(rand.zero_float(100.0)) as u8;
        e.scale = scale;
        e.rot.x = 2.0 * scale;
    }
}

/// `Fishing_SpawnBubble`: `state` 1 the aquarium's.
pub fn spawn_bubble(effects: &mut [FishingEffect], rand: &mut Rand, projected_pos: Option<Vec3>, pos: Vec3, scale: f32, state: u8) {
    if too_far(projected_pos) {
        return;
    }
    if let Some(e) = effects.iter_mut().take(90).find(|e| e.ty == FS_EFF_NONE) {
        (e.ty, e.pos, e.vel, e.accel) = (FS_EFF_BUBBLE, pos, Vec3::Y, Vec3::ZERO);
        e.timer = f2s(rand.zero_float(100.0)) as u8;
        e.scale = scale;
        e.state = state as i16;
    }
}

/// `Fishing_SpawnRainDrop`: 300 a frame the way `rot` points.
pub fn spawn_rain_drop(effects: &mut [FishingEffect], pos: Vec3, rot: Vec3) {
    if let Some(e) = effects.iter_mut().skip(30).find(|e| e.ty == FS_EFF_NONE) {
        (e.ty, e.pos, e.accel, e.rot) = (FS_EFF_RAIN_DROP, pos, Vec3::ZERO, rot);
        let mut m = MtxF::IDENTITY;
        m.rotate_y(rot.y);
        m.rotate_x(rot.x);
        e.vel = m.mult_vec3f(Vec3::new(0.0, 0.0, 300.0));
    }
}

/// `Fishing_UpdateEffects`.
pub(crate) fn update_effects(s: &mut Statics, play: &mut PlayState) {
    let water = water_surface_y(play);
    for i in 0..FISHING_EFFECT_COUNT {
        if s.effects[i].ty == FS_EFF_NONE {
            continue;
        }
        let e = &mut s.effects[i];
        e.timer = e.timer.wrapping_add(1);
        e.pos += e.vel;
        e.vel.y += e.accel.y;
        match e.ty {
            FS_EFF_RIPPLE => {
                approach_f(&mut e.scale, e.rot.x, 0.2, e.rot.y);
                if e.state == 0 {
                    e.alpha += 20;
                    if e.alpha >= e.alpha_max {
                        e.alpha = e.alpha_max;
                        e.state += 1;
                    }
                } else {
                    e.alpha -= 8;
                    if e.alpha <= 0 {
                        e.ty = FS_EFF_NONE;
                    }
                }
            }
            FS_EFF_WATER_DUST => {
                approach_f(&mut e.scale, e.rot.x, 0.1, 0.1);
                e.alpha -= 10;
                if e.pos.y > water - 5.0 {
                    e.vel.y = 0.0;
                    e.accel.y = 0.0;
                    e.alpha -= 5;
                }
                if e.alpha <= 0 {
                    e.ty = FS_EFF_NONE;
                }
            }
            FS_EFF_BUBBLE => {
                let ripple_y = if e.state == 0 { water } else { 69.0 };
                if e.pos.y >= ripple_y {
                    e.ty = FS_EFF_NONE;
                    let pos = Vec3::new(e.pos.x, ripple_y, e.pos.z);
                    if play.rand.zero_one() < 0.3 {
                        spawn_ripple(&mut s.effects, None, pos, 20.0, 60.0, 150, 90);
                    }
                }
            }
            FS_EFF_DUST_SPLASH => {
                if e.vel.y < -20.0 {
                    e.vel.y = -20.0;
                    e.accel.y = 0.0;
                }
                if e.pos.y <= water {
                    e.ty = FS_EFF_NONE;
                    let pos = Vec3::new(e.pos.x, water, e.pos.z);
                    if play.rand.zero_one() < 0.5 {
                        spawn_ripple(&mut s.effects, None, pos, 40.0, 110.0, 150, 90);
                    }
                }
            }
            FS_EFF_RAIN_DROP => {
                if e.pos.y < water {
                    let sq_dist_xz = e.pos.x * e.pos.x + e.pos.z * e.pos.z;
                    if sq_dist_xz > 920.0 * 920.0 {
                        e.pos.y = water + ((sq_dist_xz.sqrt() - 920.0) * 0.11);
                        e.timer = 2;
                        e.ty = FS_EFF_RAIN_SPLASH;
                        e.scale = 30.0 * 0.001;
                    } else {
                        e.pos.y = water + 3.0;
                        e.timer = 0;
                        if play.rand.zero_one() < 0.75 {
                            e.ty = FS_EFF_RAIN_RIPPLE;
                            e.scale = 30.0 * 0.001;
                        } else {
                            e.ty = FS_EFF_NONE;
                        }
                    }
                    e.vel = Vec3::ZERO;
                }
            }
            FS_EFF_RAIN_RIPPLE | FS_EFF_RAIN_SPLASH => {
                e.scale += 30.0 * 0.001;
                if e.timer >= 6 {
                    e.ty = FS_EFF_NONE;
                }
            }
            _ => update_owner_hat(s, play, i, water),
        }
    }
}

/// `Fishing_UpdateEffects`' `FS_EFF_OWNER_HAT`: down to the bottom, a ripple over it every 16 frames;
/// the owner's complaint after 30 (0x40B3), 50 rupees taken as it closes.
fn update_owner_hat(s: &mut Statics, play: &mut PlayState, i: usize, water: f32) {
    let e = &mut s.effects[i];
    e.scale = 10.0 * 0.001;
    approach_s(&mut s.eff_owners_hat_rot[1], 0, 20, 100);
    approach_s(&mut s.eff_owners_hat_rot[0], 0, 20, 100);
    approach_s(&mut s.eff_owners_hat_rot[2], -0x4000, 20, 100);
    let sq_dist_xz = e.pos.x * e.pos.x + e.pos.z * e.pos.z;
    let bottom_y = water + ((sq_dist_xz.sqrt() - 920.0) * 0.147);
    if e.pos.y > bottom_y - 10.0 {
        e.pos.y -= 0.1;
    }
    if e.timer.is_multiple_of(16) {
        let pos = Vec3::new(e.pos.x, water, e.pos.z);
        spawn_ripple(&mut s.effects, None, pos, 30.0, 300.0, 150, 90);
    }
    let e = &mut s.effects[i];
    if e.state >= 0 {
        e.state = e.state.wrapping_add(1);
    }
    if e.state == 30 {
        play.start_textbox(0x40B3, None);
    }
    // (The C also tests for TEXT_STATE_NONE, inside a test for TEXT_STATE_EVENT.)
    if e.state >= 100 && play.message_state() == oot_game::message::TEXT_STATE_EVENT && play.message_should_advance() {
        play.msg_ctx.close_textbox(&mut play.audio);
        oot_game::item::rupees_change_by(&mut play.save, -50);
        e.state = -1;
    }
}

/// `WATER_SURFACE_Y`: the first water box's.
pub(crate) fn water_surface_y(play: &PlayState) -> f32 {
    play.col.water_box_surface(0).unwrap_or(0) as f32
}
