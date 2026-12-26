//! The fishing pond's rod, line and lures (`ovl_Fishing/z_fishing.c`: `Fishing_UpdateLure`,
//! `Fishing_UpdateLine`, `Fishing_UpdateLinePos`, `Fishing_UpdateSinkingLure`, and what
//! `Fishing_DrawRod`, `Fishing_DrawLureAndLine` and `Fishing_DrawLureHook` work out as they draw).

use eng_input::pad::{BTN_A, BTN_B, BTN_R};
use eng_math::{approach_f, approach_s, approach_zero_f, binang_to_rad, f2s, sin_s, smooth_step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::audio::sfx::*;
use oot_game::camera::f_atan2f;
use oot_game::play::PlayState;
use oot_game::sys_matrix::MtxF;
use std::f32::consts::PI;

use crate::en_js::SURFACE_SFX_OFFSET_SAND;
use crate::fishing::*;
use crate::fishing_effects::{FS_EFF_OWNER_HAT, spawn_dust_splash, spawn_ripple, water_surface_y};
use crate::fishing_owner::close;
use crate::player::STATE1_27;

/// The line's end: the lure's.
const LAST: usize = LINE_SEG_COUNT - 1;

/// `sRodScales`, `sRodBendRatios`: the rod's 22 lengths.
#[rustfmt::skip]
pub(crate) const ROD_SCALES: [f32; 22] = [
    1.0, 1.0, 1.0, 0.9625, 0.925, 0.8875, 0.85, 0.8125, 0.775, 0.73749995, 0.7,
    0.6625, 0.625, 0.5875, 0.54999995, 0.5125, 0.47499996, 0.4375, 0.39999998, 0.36249995, 0.325, 0.28749996,
];
#[rustfmt::skip]
const ROD_BEND_RATIOS: [f32; 22] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.06, 0.12, 0.18, 0.24, 0.30, 0.36,
    0.42, 0.48, 0.54, 0.60, 0.60, 0.5142, 0.4285, 0.3428, 0.2571, 0.1714, 0.0857,
];

/// `Matrix_RotateY(ry, MTXMODE_NEW)`, `Matrix_RotateX(rx, MTXMODE_APPLY)`.
fn yaw_pitch(ry: f32, rx: f32) -> MtxF {
    let mut m = MtxF::IDENTITY;
    m.rotate_y(ry);
    m.rotate_x(rx);
    m
}

/// `sqrtf(SQ(x) + SQ(z))`.
fn xz_len(x: f32, z: f32) -> f32 {
    (x * x + z * z).sqrt()
}

/// `Fishing_IsAboveCounter`: on the owner's counter.
fn is_above_counter(v: Vec3) -> bool {
    (((110.0..=150.0).contains(&v.x) && (1160.0..=1400.0).contains(&v.z)) || ((110.0..=210.0).contains(&v.x) && (1160.0..=1200.0).contains(&v.z))) && v.y <= 42.0
}

/// `Fishing_UpdateLine`: from the rod's tip, `sRodLineSpooled` of it still on the reel.
pub(crate) fn update_line(s: &mut Statics, water: f32) {
    let base = s.rod_tip_pos;
    let mut span = Vec3::ZERO;
    if s.d_80b7a6a4 != 0 {
        // Pulled taut.
        span = s.reel_line_pos[LAST] - base;
        let seg_dist = ((span.x * span.x + span.y * span.y + span.z * span.z).sqrt() * 0.97).min(1000.0);
        s.rod_line_spooled = 200.0 - (seg_dist * 200.0 * 0.001);
    }
    let spooled = f2s(s.rod_line_spooled) as i32;
    let pos = &mut s.reel_line_pos;
    for (i, p) in pos.iter_mut().enumerate() {
        let i = i as i32;
        if i <= spooled {
            *p = base;
        } else if s.d_80b7a6a4 != 0 {
            let t = (i - spooled) as f32 / (LINE_SEG_COUNT as i32 - spooled + 1) as f32;
            approach_f(&mut p.x, base.x + (span.x * t), 1.0, 20.0);
            approach_f(&mut p.y, base.y + (span.y * t), 1.0, 20.0);
            approach_f(&mut p.z, base.z + (span.z * t), 1.0, 20.0);
        }
    }
    let fall = 2.0 * s.d_80b7e148;
    for i in (spooled + 1).max(1) as usize..LINE_SEG_COUNT {
        let prev = pos[i - 1];
        let here = pos[i];
        let mut y = here.y;
        let sq_dist_xz = here.x * here.x + here.z * here.z;
        let mut ground = if sq_dist_xz > 920.0 * 920.0 { water + ((sq_dist_xz.sqrt() - 920.0) * 0.11) } else { water };
        if s.lure_equipped == FS_LURE_SINKING {
            if y < ground {
                // The pond's bottom.
                ground = water + ((sq_dist_xz.sqrt() - 920.0) * 0.147);
                if y > ground && i >= 100 {
                    y -= ((y - ground) * 0.05).min(0.29999998) * ((i as i32 - 100) as f32 * 0.02);
                }
            } else {
                y -= fall;
            }
        } else if i > LINE_SEG_COUNT - 10 {
            if y > ground {
                y -= ((y - ground) * 0.2).min(fall);
            }
        } else if y > ground {
            y -= fall;
        }
        if is_above_counter(here) {
            y = 42.0;
        }
        let (dx, dy, dz) = (here.x - prev.x, y - prev.y, here.z - prev.z);
        let ry = atan2f(dz, dx);
        let rx = -atan2f(xz_len(dx, dz), dy);
        s.reel_line_rot[i - 1].y = ry;
        s.reel_line_rot[i - 1].x = rx;
        pos[i] = prev + yaw_pitch(ry, rx).mult_vec3f(Vec3::new(0.0, 0.0, 5.0));
    }
}

/// `Fishing_UpdateLinePos`: from the lure's end.
pub(crate) fn update_line_pos(s: &mut Statics) {
    let spooled = f2s(s.rod_line_spooled) as i32;
    let pos = &mut s.reel_line_pos;
    for i in ((spooled + 1).max(0) as usize..=LINE_SEG_COUNT - 2).rev() {
        let next = pos[i + 1];
        let d = pos[i] - next;
        let ry = atan2f(d.z, d.x);
        let rx = -atan2f(xz_len(d.x, d.z), d.y);
        pos[i] = next + yaw_pitch(ry, rx).mult_vec3f(Vec3::new(0.0, 0.0, 5.0));
    }
}

/// `Fishing_DrawLureHook`: hook `hook` at `pos` (the C's matrix as `gFishingLureHookDL` is first drawn),
/// and the owner's cap's matrix on the second.
pub(crate) fn update_lure_hook(s: &mut Statics, play: &PlayState, pos: Vec3, hook: usize) -> (MtxF, Option<MtxF>) {
    let water = water_surface_y(play);
    let offset_y = if s.rod_cast_state == 3 && (pos.y > water || (s.is_owners_hat_hooked && hook != 0)) {
        0.0
    } else if pos.y < water {
        -1.0
    } else {
        -3.0
    };
    let ref_pos = &mut s.lure_hook_ref_pos[hook];
    let (dx, dy, dz) = (ref_pos.x - pos.x, ref_pos.y - pos.y + offset_y, ref_pos.z - pos.z);
    let ry = atan2f(dz, dx);
    let rx = -atan2f(xz_len(dx, dz), dy);
    *ref_pos = pos + yaw_pitch(ry, rx).mult_vec3f(Vec3::Z);
    if link(play).speed == 0.0 && s.lure_wiggle_pos_y == 0.0 {
        approach_f(&mut s.lure_hook_rot_y[hook], ry, 0.1, 0.3);
    } else {
        s.lure_hook_rot_y[hook] = ry;
    }
    let mut m = MtxF::IDENTITY;
    m.translate(pos.x, pos.y, pos.z);
    m.rotate_y(s.lure_hook_rot_y[hook]);
    m.rotate_x(rx);
    m.scale(0.0039999997, 0.0039999997, 0.005);
    m.rotate_y(PI);
    let drawn = m;
    if hook != 1 || !s.is_owners_hat_hooked {
        return (drawn, None);
    }
    m.rotate_z(PI / 2.0);
    m.scale(2.0, 2.0, 2.0);
    m.translate(250.0, 0.0, -1400.0);
    if s.is_owners_hat_sunk {
        s.eff_owners_hat_rot = m.to_yxz_rot_s(false);
        s.is_owners_hat_sunk = false;
        s.is_owners_hat_hooked = false;
        let e = &mut s.effects[0];
        e.pos = m.mult_vec3f(Vec3::ZERO);
        e.ty = FS_EFF_OWNER_HAT;
        e.state = 0;
        e.vel = Vec3::ZERO;
        e.accel = Vec3::ZERO;
    }
    m.translate(-1250.0, 0.0, 0.0);
    m.rotate_x(PI / 2.0);
    (drawn, Some(m))
}

/// `Fishing_UpdateSinkingLure`.
pub(crate) fn update_sinking_lure(s: &mut Statics, play: &PlayState) {
    s.sinking_lure_pos[0] = s.lure_pos;
    let offset_y = if s.sinking_lure_found {
        -1.0
    } else if s.lure_pos.y < water_surface_y(play) {
        0.5
    } else {
        -5.0
    };
    let landed = s.rod_cast_state == 5;
    let mut hand = Vec3::ZERO;
    if landed {
        let mut m = MtxF::IDENTITY;
        m.rotate_y(binang_to_rad(link(play).yaw));
        hand = m.mult_vec3f(Vec3::new(5.0, 0.0, 3.0));
    }
    let pos = &mut s.sinking_lure_pos;
    for i in 1..SINKING_LURE_SEG_COUNT {
        let (mut ox, mut oz) = (0.0, 0.0);
        if i < 10 && landed {
            ox = hand.x * (10 - i) as f32 * 0.1;
            oz = hand.z * (10 - i) as f32 * 0.1;
        }
        let prev = pos[i - 1];
        let (dx, dy, dz) = (pos[i].x - prev.x + ox, pos[i].y - prev.y + offset_y, pos[i].z - prev.z + oz);
        let ry = atan2f(dz, dx);
        let rx = -atan2f(xz_len(dx, dz), dy);
        pos[i] = prev + yaw_pitch(ry, rx).mult_vec3f(Vec3::new(0.0, 0.0, 0.85));
    }
}

/// A length of line from `from` to `to`: `gFishingLineModelDL`'s matrix (`Fishing_DrawLureAndLine`'s two
/// straight ones).
pub(crate) fn straight_line(from: Vec3, to: Vec3, scale: f32) -> MtxF {
    let d = to - from;
    let ry = f_atan2f(d.x, d.z);
    let rx = -f_atan2f(d.y, xz_len(d.x, d.z));
    let dist = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt() * 0.001;
    line_matrix(from, ry, rx, scale, dist)
}

pub(crate) fn line_matrix(from: Vec3, ry: f32, rx: f32, scale: f32, length: f32) -> MtxF {
    let mut m = MtxF::IDENTITY;
    m.translate(from.x, from.y, from.z);
    m.rotate_y(ry);
    m.rotate_x(rx);
    m.scale(scale, 1.0, length);
    m
}

/// `Fishing_DrawLureAndLine`'s first half: where the lure is, but while it's out.
pub(crate) fn place_lure(s: &mut Statics, play: &PlayState) {
    let player = link(play);
    match s.rod_cast_state {
        4 | 5 => {
            if let Some(fish) = s.fishing_hooked_fish.and_then(|h| play.actors.downcast::<Fishing>(h)) {
                s.lure_pos = fish.fish_mouth_pos;
            }
            if s.rod_cast_state == 5 && s.lure_equipped == FS_LURE_SINKING {
                let mut m = MtxF::IDENTITY;
                m.rotate_y(binang_to_rad(player.yaw));
                let step = m.mult_vec3f(Vec3::new(2.0, 0.0, 0.0));
                s.lure_pos.x += step.x;
                s.lure_pos.z += step.z;
            }
        }
        0 => {
            s.lure_pos = s.reel_line_pos[LAST];
            let rot = s.reel_line_rot[LAST - 1];
            s.lure_rot.x = rot.x + PI;
            if player.speed == 0.0 && s.d_80b7e0b0 == 0 {
                approach_f(&mut s.lure_rot.y, rot.y, 0.1, 0.2);
            } else {
                s.lure_rot.y = rot.y;
            }
        }
        _ => {}
    }
}

/// `Fishing_DrawRod`: the bend, Link's lean and the stick's, the rod's matrices and its tip.
pub(crate) fn update_rod(s: &mut Statics, play: &mut PlayState) -> [MtxF; 22] {
    let (stick_x, stick_y) = (play.input.rel.stick_x as f32, play.input.rel.stick_y as f32);
    let hit = s.rod_hit_timer != 0;
    let (lean, scale, step) = if hit {
        s.rod_hit_timer -= 1;
        approach_f(&mut s.d_80b7a6c0, 35.0, 1.0, 100.0);
        approach_f(&mut s.d_80b7a6bc, -0.8, 1.0, 0.4);
        (-4000, 2, 15000)
    } else {
        let mut target = 0;
        if s.rod_cast_state == 4 && s.line_hooked {
            target = f2s(sin_s((s.lure_timer as i32 * 25600) as i16) * 1500.0);
        } else {
            approach_zero_f(&mut s.d_80b7a6c0, 0.1, 10.0);
            approach_zero_f(&mut s.d_80b7a6bc, 1.0, 0.05);
        }
        (target, 5, 1000)
    };
    let (mut unk_858, mut unk_85c, hand) = with_player(play, |p| {
        approach_s(&mut p.actor.shape_rot.x, lean, scale, step);
        (p.unk_858, p.unk_85c, MtxF::from_mat4(p.mf_9e0))
    })
    .unwrap_or((0.0, 0.0, MtxF::IDENTITY));
    if matches!(s.rod_cast_state, 3 | 4) {
        if stick_x == 0.0 && s.stick_adj_x_prev != 0 {
            s.d_80b7a6b0 = 0.0;
        }
        if stick_y == 0.0 && s.stick_adj_y_prev != 0 {
            s.d_80b7a6b4 = 0.0;
        }
        let was = unk_85c;
        smooth_step_to_f(&mut unk_85c, stick_y * 0.02, 0.3, 5.0, 0.0);
        let dy = unk_85c - was;
        let was = unk_858;
        smooth_step_to_f(&mut unk_858, stick_x * 0.02, 0.3, 5.0, 0.0);
        let dx = unk_858 - was;
        unk_858 = unk_858.clamp(-1.0, 1.0);
        unk_85c = unk_85c.clamp(-1.0, 1.0);
        approach_f(&mut s.rod_bend_rot_y, dx * 70.0 * -0.01, 1.0, s.d_80b7a6b0);
        approach_f(&mut s.d_80b7a6b0, 1.0, 1.0, 0.1);
        approach_f(&mut s.d_80b7a6ac, dy * 70.0 * 0.01, 1.0, s.d_80b7a6b4);
        approach_f(&mut s.d_80b7a6b4, 1.0, 1.0, 0.1);
        approach_zero_f(&mut s.d_80b7a6b8, 1.0, 0.05);
    } else {
        approach_zero_f(&mut unk_85c, 1.0, 0.1);
        approach_zero_f(&mut unk_858, 1.0, 0.1);
        approach_f(&mut s.d_80b7a6ac, (sin_s((s.lure_timer as i32 * 3000) as i16) * 0.025) + -0.03, 1.0, 0.05);
        approach_zero_f(&mut s.rod_bend_rot_y, 1.0, 0.05);
        if s.rod_cast_timer > 18 && s.rod_cast_timer < 25 {
            approach_f(&mut s.d_80b7a6b8, 0.8, 1.0, 0.2);
        } else {
            approach_f(&mut s.d_80b7a6b8, 0.0, 1.0, 0.4);
        }
    }
    with_player(play, |p| {
        p.unk_858 = unk_858;
        p.unk_85c = unk_85c;
    });
    let mut m = hand;
    m.translate(0.0, if s.adult { 400.0 } else { 230.0 }, 0.0);
    m.rotate_y(if s.rod_cast_state == 5 { 0.56 * PI } else { 0.41 * PI });
    m.rotate_x(-PI / 5.0000003);
    m.rotate_z((unk_858 * 0.5) + 3.0 * PI / 20.0);
    m.rotate_x((s.d_80b7a6c0 + 20.0) * 0.01 * PI);
    m.scale(0.70000005, 0.70000005, 0.70000005);
    let bend_x = s.d_80b7a6ac + s.d_80b7a6b8 + (s.d_80b7a6bc * (((unk_85c - 1.0) * -0.25) + 0.5));
    m.translate(0.0, 0.0, -1300.0);
    let mut out = [MtxF::IDENTITY; 22];
    for (i, o) in out.iter_mut().enumerate() {
        m.rotate_y(s.rod_bend_rot_y * ROD_BEND_RATIOS[i] * 0.5);
        m.rotate_x(bend_x * ROD_BEND_RATIOS[i] * 0.5);
        *o = m;
        o.scale(ROD_SCALES[i], ROD_SCALES[i], 0.52);
        m.translate(0.0, 0.0, 500.0);
    }
    s.rod_tip_pos = m.mult_vec3f(Vec3::ZERO);
    out
}

/// `if (timer != 0) timer--`.
macro_rules! decr {
    ($($v:expr),*) => {
        $(if $v != 0 { $v -= 1; })*
    };
}

impl Fishing {
    /// `Fishing_UpdateLure`, the owner's.
    pub(crate) fn update_lure(&mut self, s: &mut Statics, play: &mut PlayState) {
        s.lure_timer = s.lure_timer.wrapping_add(1);
        decr!(s.d_80b7e0b0, s.d_80b7e0b2, s.rod_cast_timer, s.lure_bit_timer, s.d_80b7e150, s.d_80b7a6a4, s.rumble_delay, s.d_80b7e114);
        if s.fishing_playing_state == 1 {
            s.fishing_playing_state = 2;
            s.fishes_caught = 0;
            s.pond_owner_text_id_index = 0;
            s.lure_equipped = FS_LURE_STOCK;
            // With the age's prize won, the sinking lure's to be found.
            if s.prize_won(play) {
                s.sinking_lure_location = play.rand.zero_float(3.999) as u8 + 1;
            }
            s.d_80b7e148 = 520.0;
            s.rod_line_spooled = 195.0;
            s.d_80b7e150 = 0;
            s.d_80b7e114 = 0;
            s.wiggle_attraction = 0;
            s.rod_cast_timer = 0;
            s.d_80b7e0b2 = 0;
            s.d_80b7e0b0 = 0;
            s.lure_timer = 0;
            s.rod_cast_state = 0;
            s.lure_pos_z_offset = 0.0;
            s.reel_line_pos_step = 0.0;
            s.lure1_rotate = 0.0;
            s.lure_line_seg_pos_delta = Vec3::ZERO;
            s.reel_line_pos.fill(Vec3::ZERO);
            s.reel_line_rot.fill(Vec3::ZERO);
        }
        self.sfx_vecs[SFX_LURE as usize] = project(play, s.lure_pos);
        approach_f(&mut s.lure_pos_z_offset, if s.rod_cast_state == 0 { -800.0 } else { 300.0 }, 1.0, 20.0);
        match s.rod_cast_state {
            0 => self.lure_in_hand(s, play),
            1 => self.lure_cast(s, play),
            2 => {
                let water = water_surface_y(play);
                if s.lure_pos.y <= water {
                    s.lure_pos.y += s.lure_pos_delta.y;
                    approach_zero_f(&mut s.lure_pos_delta.y, 1.0, 1.0);
                    if s.lure_equipped != FS_LURE_SINKING {
                        approach_f(&mut s.lure_pos.y, water, 0.5, 1.0);
                    }
                }
                approach_f(&mut s.d_80b7e148, 2.0, 1.0, 0.1);
                if s.lure_move_delay == 0 {
                    s.rod_cast_state = 3;
                } else {
                    s.lure_move_delay -= 1;
                }
            }
            3 => self.lure_out(s, play),
            4 => {
                if self.unk_157 != 0 {
                    self.unk_157 -= 1;
                    s.rod_line_spooled += s.rod_reeling_speed;
                }
                if held(play, BTN_A) {
                    if s.lure_pos.x * s.lure_pos.x + s.lure_pos.z * s.lure_pos.z > 920.0 * 920.0 {
                        s.rod_line_spooled += 1.0;
                    } else {
                        s.rod_line_spooled += s.rod_reeling_speed;
                    }
                    play.audio.play_sfx_centered(NA_SE_IT_FISHING_REEL_SLOW - SFX_FLAG);
                }
                if s.lure_timer & 0x1F == 0 && (s.line_hooked || s.lure_equipped != FS_LURE_SINKING) {
                    s.d_80b7a6a4 = 5;
                }
                approach_f(&mut s.d_80b7e148, 0.0, 1.0, 0.2);
            }
            5 => {
                s.fishing_line_scale = 0.0005000001;
                s.reel_line_pos[LAST] = s.lure_pos;
                s.d_80b7e148 = 2.0;
            }
            _ => {}
        }
    }

    /// `Sfx_PlaySfxAtPos(&sSoundPos, id)`.
    fn lure_sfx(&self, play: &mut PlayState, id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_LURE), id);
        }
    }

    /// `Fishing_UpdateLure`'s 0: Link's to cast (`unk_860` 1).
    fn lure_in_hand(&mut self, s: &mut Statics, play: &mut PlayState) {
        s.sinking_lure_segment_index = 0;
        approach_f(&mut s.rod_line_spooled, 195.0, 1.0, 1.0);
        let player = link(play);
        let mut unk_860 = player.unk_860;
        if player.state1 & STATE1_27 != 0 {
            s.rod_cast_timer = 0;
            unk_860 = 0;
            with_player(play, |p| p.unk_860 = 0);
        }
        if s.rod_cast_timer == 0 {
            if s.d_80b7e0b0 == 0 && unk_860 == 1 {
                s.rod_cast_timer = 37;
                close(play);
            }
            return;
        }
        let rot = s.reel_line_rot[LAST - 1];
        s.lure_rot.x = rot.x + PI;
        s.lure_rot.y = rot.y;
        if s.rod_cast_timer == 18 {
            s.rod_cast_state = 1;
            s.lure_pos = s.rod_tip_pos;
            let mut m = MtxF::IDENTITY;
            m.rotate_y(binang_to_rad(player.yaw));
            s.lure_pos_delta = m.mult_vec3f(Vec3::new(0.0, 0.0, 25.0));
            s.lure_pos_delta.y = 15.0;
            s.lure_cast_delta = Vec3::NEG_Y;
            s.d_80b7e148 = 0.0;
            s.d_80b7e0b2 = 5;
            s.rod_reeling_speed = 0.5;
            s.d_80b7e118 = play.rand.zero_float(1.9) as u8;
            s.fish_mouth_offset.y = 500.0;
            self.lure_sfx(play, NA_SE_IT_SWORD_SWING_HARD);
        }
    }

    /// `Fishing_UpdateLure`'s 1: the lure in the air, till it's in the water, on the bank, or on the
    /// owner's counter.
    fn lure_cast(&mut self, s: &mut Statics, play: &mut PlayState) {
        let water = water_surface_y(play);
        let was_y = s.lure_pos.y;
        s.lure_pos += s.lure_pos_delta;
        s.lure_pos_delta += s.lure_cast_delta;
        // Wound in on its way, or with the cap on it, it's slower.
        if held(play, BTN_A) || s.is_owners_hat_hooked {
            s.lure_pos_delta.x *= 0.9;
            s.lure_pos_delta.z *= 0.9;
            if !s.is_owners_hat_hooked {
                play.audio.play_sfx_centered(NA_SE_IT_FISHING_REEL_HIGH - SFX_FLAG);
            }
        }
        let d = s.lure_pos - s.rod_tip_pos;
        if s.d_80b7e0b2 != 0 {
            let rot = s.reel_line_rot[LAST - 1];
            s.lure_rot.x = rot.x + PI;
            s.lure_rot.y = rot.y;
        } else {
            s.lure_rot.x = 0.0;
            s.lure_rot.y = atan2f(d.z, d.x) + PI;
        }
        let length = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt().min(1000.0);
        s.rod_line_spooled = 200.0 - (length * 200.0 * 0.001);
        let sq_xz = s.lure_pos.x * s.lure_pos.x + s.lure_pos.z * s.lure_pos.z;
        if sq_xz > 920.0 * 920.0 {
            let l = s.lure_pos;
            if l.y > 160.0 || l.x < 80.0 || l.x > 180.0 || l.z > 1350.0 || l.z < 1100.0 || l.y < 45.0 {
                self.check_bg_at_lure(s, play, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_6);
                if self.actor.bg_check_flags & BGCHECKFLAG_CEILING != 0 {
                    s.lure_pos_delta.y = -0.5;
                }
                if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
                    if s.lure_pos_delta.y > 0.0 {
                        s.lure_pos_delta.y = 0.0;
                    }
                    s.lure_pos_delta.x = 0.0;
                    s.lure_pos_delta.z = 0.0;
                }
            } else if is_above_counter(l) {
                s.rod_cast_state = 3;
                s.reel_line_pos_step = 0.0;
            }
            let bank = water + ((sq_xz.sqrt() - 920.0) * 0.11);
            if s.lure_pos.y <= bank {
                s.lure_pos.y = bank;
                s.lure_pos_delta = Vec3::ZERO;
                s.rod_cast_state = 3;
                s.reel_line_pos_step = 0.0;
            } else {
                approach_f(&mut s.d_80b7e148, 0.0, 1.0, 0.05);
                self.lure_sfx(play, NA_SE_EN_FANTOM_FLOAT - SFX_FLAG);
            }
        } else if s.lure_pos.y <= water {
            s.rod_cast_state = 2;
            s.reel_line_pos_step = 0.0;
            s.lure_pos_delta.x = 0.0;
            s.lure_pos_delta.z = 0.0;
            s.lure_move_delay = if s.lure_equipped == FS_LURE_SINKING { 0 } else { 10 };
            if water < was_y {
                s.d_80b7e114 = 10;
                self.lure_sfx(play, NA_SE_EV_BOMB_DROP_WATER);
                s.lure_cast_delta.y = 0.0;
                s.lure_pos_delta.y *= 0.2;
                for _ in 0..50 {
                    let speed = play.rand.zero_float(1.5) + 0.5;
                    let angle = play.rand.zero_float(6.28);
                    let vel = Vec3::new(angle.sin() * speed, play.rand.zero_float(3.0) + 3.0, angle.cos() * speed);
                    let pos = Vec3::new(s.lure_pos.x + (vel.x * 3.0), water, s.lure_pos.z + (vel.z * 3.0));
                    let scale = play.rand.zero_float(0.02) + 0.025;
                    spawn_dust_splash(&mut s.effects, &mut play.rand, None, pos, vel, scale);
                }
                let pos = Vec3::new(s.lure_pos.x, water, s.lure_pos.z);
                spawn_ripple(&mut s.effects, None, pos, 100.0, 800.0, 150, 90);
            }
        } else {
            approach_zero_f(&mut s.d_80b7e148, 1.0, 0.05);
            self.lure_sfx(play, NA_SE_EN_FANTOM_FLOAT - SFX_FLAG);
        }
        s.reel_line_pos[LAST] = s.lure_pos;
        s.lure_wiggle_sign = 1.0;
        s.lure_rot_x_target = 0.5;
    }

    /// `Actor_UpdateBgCheckInfo` with the owner put where the lure is.
    fn check_bg_at_lure(&mut self, s: &Statics, play: &PlayState, flags: u32) {
        let pos = self.actor.world_pos;
        self.actor.world_pos = s.lure_pos;
        self.actor.prev_pos = s.lure_pos;
        self.actor.update_bg_check_info(&play.col, 15.0, 30.0, 30.0, flags);
        self.actor.world_pos = pos;
    }

    /// `Fishing_UpdateLure`'s 3: the lure out, wound in and wiggled.
    fn lure_out(&mut self, s: &mut Statics, play: &mut PlayState) {
        let water = water_surface_y(play);
        let sinking = s.lure_equipped == FS_LURE_SINKING;
        s.sinking_lure_segment_index = 0;
        let sq_xz = s.lure_pos.x * s.lure_pos.x + s.lure_pos.z * s.lure_pos.z;
        if s.is_owners_hat_hooked && sq_xz < 500.0 * 500.0 {
            s.is_owners_hat_sunk = true;
        }
        with_player(play, |p| p.unk_860 = 2);
        if s.lure_wiggle_pos_y < 3.0 {
            let bob = sin_s((s.lure_timer as i32 * 0x1060) as i16) * s.lure_rot_x_target;
            approach_f(&mut s.lure_rot.x, -PI / 6.0 + bob, 0.3, s.lure_rot_x_step);
            approach_f(&mut s.lure_rot_x_step, 0.5, 1.0, 0.02);
            approach_zero_f(&mut s.lure_rot_x_target, 1.0, 0.02);
        } else {
            s.lure_rot_x_step = 0.0;
        }
        let mut turn_step = 0x4000;
        let mut surface = water;
        let end_rot = s.reel_line_rot[LAST - 1];
        // In the air, towards the rod: hung from the line.
        let hang = |s: &mut Statics| {
            if s.rod_line_spooled > 150.0 {
                s.lure_rot.x = end_rot.x + PI;
                s.lure_wiggle_rot_y_target = end_rot.y + PI;
                s.rod_line_spooled += 2.0;
            }
        };
        if sq_xz < 920.0 * 920.0 {
            if s.lure_pos.y <= surface + 4.0 {
                let mut wiggle = 0.0;
                if s.d_80b7e150 == 0 {
                    let (x, y) = (play.input.rel.stick_x as i32, play.input.rel.stick_y as i32);
                    if x.abs() as f32 > 30.0 {
                        wiggle = ((x - s.stick_adj_x_prev as i32) as f32 * (1.0 / 60.0)).abs();
                    } else if y.abs() as f32 > 30.0 {
                        wiggle = ((y - s.stick_adj_y_prev as i32) as f32 * (1.0 / 60.0)).abs();
                    }
                }
                if wiggle > 1.0 {
                    wiggle = 1.0;
                }
                if pressed(play, BTN_B) {
                    wiggle = 0.5;
                }
                if s.is_owners_hat_hooked && wiggle > 0.3 {
                    wiggle = 0.3;
                }
                if wiggle > 0.2 && s.lure_wiggle_pos_y < 4.0 {
                    s.d_80b7e150 = 5;
                    s.wiggle_attraction = if wiggle > 0.8 { 2 } else { 1 };
                    let player = link(play).pos;
                    s.lure_wiggle_rot_y_target = atan2f(player.z - s.lure_pos.z, player.x - s.lure_pos.x) + (wiggle * s.lure_wiggle_sign);
                    s.lure_wiggle_sign *= -1.0;
                    s.lure_wiggle_pos_y = wiggle.abs() * 6.0;
                    s.lure_rot.x = 0.0;
                    s.lure_rot_x_target = 0.5;
                    s.rod_line_spooled += wiggle.abs() * 7.5;
                    if let Some(h) = play.cur_actor {
                        play.audio.func_800f436c(SfxPos::ActorVec(h, SFX_LURE), NA_SE_EV_LURE_MOVE_W, (wiggle * 1.999 * 0.25) + 0.75);
                    }
                    if sinking {
                        s.lure_line_seg_pos_delta.y = 5.0 * wiggle;
                        s.reel_line_pos[LAST].y += s.lure_line_seg_pos_delta.y;
                        s.lure_pos.y += s.lure_line_seg_pos_delta.y;
                    }
                } else if held(play, BTN_A) {
                    turn_step = 0x500;
                    s.lure_wiggle_rot_y_target = end_rot.y + PI;
                    s.lure_rot.x = 0.0;
                    s.lure_rot_x_target = 0.5;
                    if sinking {
                        s.lure_line_seg_pos_delta.y = 0.2;
                        s.reel_line_pos[LAST].y += s.lure_line_seg_pos_delta.y;
                        s.lure_pos.y += s.lure_line_seg_pos_delta.y;
                    }
                }
            } else {
                hang(s);
            }
        } else {
            surface = water + ((sq_xz.sqrt() - 920.0) * 0.11);
            if s.lure_pos.y <= surface {
                s.lure_pos.y = surface;
                turn_step = 0x500;
                s.lure_wiggle_rot_y_target = end_rot.y + PI;
                s.lure_rot.x = 0.0;
                // On the bank it hops.
                if pressed(play, BTN_B) {
                    s.rod_line_spooled += 6.0;
                    self.lure_sfx(play, NA_SE_PL_WALK_GROUND + SURFACE_SFX_OFFSET_SAND);
                }
            } else {
                hang(s);
            }
        }
        approach_zero_f(&mut s.lure_wiggle_pos_y, 1.0, 0.3);
        approach_s(&mut s.lure_wiggle_rot_y, f2s((s.lure_wiggle_rot_y_target * 32768.0) / PI), 3, turn_step);
        s.lure_rot.y = binang_to_rad(s.lure_wiggle_rot_y);
        let mut m = MtxF::IDENTITY;
        m.rotate_y(s.lure_rot.y);
        let step = m.mult_vec3f(Vec3::new(0.0, 0.0, s.lure_wiggle_pos_y));
        let mut above = 0.0;
        if sinking {
            s.lure_line_seg_pos_delta.x = step.x;
            s.lure_line_seg_pos_delta.z = step.z;
            above = 10.0;
        } else {
            s.lure_line_seg_pos_delta = step;
        }
        s.lure1_rotate = 0.0;
        if s.lure_equipped == FS_LURE_UNK && held(play, BTN_A) {
            s.lure_line_seg_pos_delta.y = -2.0;
            s.lure1_rotate = if s.lure_timer & 1 != 0 { 0.5 } else { -0.5 };
        } else if s.reel_line_pos[LAST].y < water + above {
            if sinking {
                self.check_bg_at_lure(s, play, UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_6);
                s.lure_line_seg_pos_delta.y += -0.5;
                if s.lure_line_seg_pos_delta.y < -1.0 {
                    s.lure_line_seg_pos_delta.y = -1.0;
                }
                if s.lure_pos.y < self.actor.floor_height + 5.0 {
                    s.lure_pos.y = self.actor.floor_height + 5.0;
                    s.reel_line_pos[LAST].y = s.lure_pos.y;
                    s.lure_line_seg_pos_delta.y = 0.0;
                } else {
                    s.wiggle_attraction = 1;
                }
            } else {
                s.lure_line_seg_pos_delta.y = ((s.reel_line_pos[LAST].y - water).abs() * 0.2).min(1.5);
            }
        }
        s.reel_line_pos[LAST] += s.lure_line_seg_pos_delta;
        if s.reel_line_pos[LAST].y > surface + 6.0 {
            s.reel_line_pos[LAST].y -= 5.0;
        }
        s.lure_pos_delta = Vec3::ZERO;
        s.lure_cast_delta.y = 0.0;
        if held(play, BTN_A) {
            if held(play, BTN_R) {
                s.rod_line_spooled += 1.5;
                play.audio.play_sfx_centered(NA_SE_IT_FISHING_REEL_HIGH - SFX_FLAG);
                approach_f(&mut s.reel_line_pos_step, 1000.0, 1.0, 2.0);
            } else {
                s.rod_line_spooled += s.rod_reeling_speed;
                play.audio.play_sfx_centered(NA_SE_IT_FISHING_REEL_SLOW - SFX_FLAG);
                approach_f(&mut s.reel_line_pos_step, 1000.0, 1.0, 0.2);
            }
            approach_f(&mut s.d_80b7e148, if s.reel_line_pos[LAST].y > water + 4.0 { 3.0 } else { 1.0 }, 1.0, 0.2);
        } else {
            approach_f(&mut s.d_80b7e148, 2.0, 1.0, 0.2);
        }
        let end = s.reel_line_pos[LAST];
        approach_f(&mut s.lure_pos.x, end.x, 1.0, s.reel_line_pos_step);
        approach_f(&mut s.lure_pos.y, end.y, 1.0, s.reel_line_pos_step);
        approach_f(&mut s.lure_pos.z, end.z, 1.0, s.reel_line_pos_step);
        if s.lure_wiggle_pos_y > 1.0 {
            approach_f(&mut s.reel_line_pos_step, 1000.0, 1.0, 1.0);
        }
        approach_f(&mut s.reel_line_pos_step, 1000.0, 1.0, 0.1);
        if s.rod_line_spooled >= 195.0 {
            s.rod_line_spooled = 195.0;
            s.rod_cast_state = 0;
            s.d_80b7e148 = 520.0;
            s.fishing_player_cinematic_state = 3;
        }
        if s.lure_pos.y <= water + 4.0 && s.lure_pos.y >= water - 4.0 {
            let mask = if held(play, BTN_A) || s.lure_wiggle_pos_y > 1.0 { 1 } else { 63 };
            if s.lure_timer & mask == 0 {
                let pos = Vec3::new(s.lure_pos.x, water, s.lure_pos.z);
                spawn_ripple(&mut s.effects, None, pos, 30.0, 300.0, 150, 90);
            }
        }
    }
}

/// `CHECK_BTN_ALL(input->cur.button, btn)`, and `press`'s.
pub(crate) fn held(play: &PlayState, btn: u16) -> bool {
    play.input.cur.button & btn != 0
}
pub(crate) fn pressed(play: &PlayState, btn: u16) -> bool {
    play.input.press.button & btn != 0
}
