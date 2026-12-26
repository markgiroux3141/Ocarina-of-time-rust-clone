//! `Boss_Ganon`'s particles (`sEffects` of `ovl_Boss_Ganon/z_boss_ganon.c`: `BossGanonEff_Spawn*`,
//! `BossGanon_UpdateEffects`, `BossGanon_DrawEffects`): 200 slots he and his balls share (the last
//! 50 the window shards' alone). His update moves them and his draw draws them, kind by kind.
//!
//! - **Window shards**: off the walls as he dies. **Sparkles**: off a ball, off him as he shakes it off.
//!   **Light rays**: a ball's bursts. **Black dots**: drawn into the big magic.
//! - **Shocks**: on a part of his body, or Link's, somewhere else every frame. **Lightning**: into his
//!   hand, 12 frames, a texture and a colour each.
//! - **Dust** and the pound's **shock wave**: the wave throws Link over, once, if he's on the floor
//!   within the ring (`timer` 150 marks it done).

use std::f32::consts::PI;

use eng_math::approach_f;
use glam::{Mat4, Vec3};
use oot_game::actor_ctx::actor_set_player_knockback_large;
use oot_game::audio::sfx::{NA_SE_EN_GANON_WAVE_GND, SFX_FLAG};
use oot_game::camera::f_atan2f;
use oot_game::draw::replace_rotation;
use oot_game::play::{DrawOut, PlayState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::sys_matrix::MtxF;

use crate::boss_fd2::atan2_f;
use crate::boss_ganon::*;
use crate::boss_ganon_draw::*;
use crate::boss_tw::{binang_to_rad_alt, centered, with_player};
use crate::player::BODYPART_MAX;

/// `GanondorfEffectType`.
pub const EFF_NONE: u8 = 0;
pub const EFF_SPARKLE: u8 = 1;
pub const EFF_LIGHT_RAY: u8 = 2;
pub const EFF_SHOCK: u8 = 3;
pub const EFF_LIGHTNING: u8 = 4;
pub const EFF_IMPACT_DUST_DARK: u8 = 5;
pub const EFF_IMPACT_DUST_LIGHT: u8 = 6;
pub const EFF_SHOCKWAVE: u8 = 7;
pub const EFF_BLACK_DOT: u8 = 8;
pub const EFF_WINDOW_SHARD: u8 = 9;

/// `GanondorfShockType`: on whom, and its colour.
pub const SHOCK_DORF_YELLOW: i16 = 0;
pub const SHOCK_PLAYER_YELLOW: i16 = 1;
pub const SHOCK_PLAYER_PURPLE: i16 = 2;

/// `BOSSGANON_EFFECT_COUNT`.
pub const BOSSGANON_EFFECT_COUNT: usize = 200;
/// The slots the spawners look through: all but the shards', and the shocks'.
const LIMIT: usize = 150;
const SHOCK_LIMIT: usize = 75;

/// `shardColors`.
const SHARD_COLORS: [[u8; 3]; 3] = [[255, 175, 85], [155, 205, 155], [155, 125, 55]];

/// `GanondorfEffect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GanondorfEffect {
    pub ty: u8,
    pub timer: u8,
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    pub color: [u8; 3],
    pub alpha: i16,
    /// A shock's type, a dust's step, the light's alpha past 255.
    pub unk_2e: i16,
    /// How fast the light fades.
    pub unk_30: i16,
    pub scale: f32,
    /// The scale to go to; a ray's length, a dot's speed.
    pub unk_38: f32,
    /// The roll.
    pub unk_3c: f32,
    /// The length to go to; the dust's height.
    pub unk_40: f32,
    /// The pitch (a lightning's turn about itself), the yaw.
    pub unk_44: f32,
    pub unk_48: f32,
}

impl GanondorfEffect {
    pub const NONE: GanondorfEffect = GanondorfEffect {
        ty: EFF_NONE,
        timer: 0,
        pos: Vec3::ZERO,
        velocity: Vec3::ZERO,
        accel: Vec3::ZERO,
        color: [0; 3],
        alpha: 0,
        unk_2e: 0,
        unk_30: 0,
        scale: 0.0,
        unk_38: 0.0,
        unk_3c: 0.0,
        unk_40: 0.0,
        unk_44: 0.0,
        unk_48: 0.0,
    };
}

/// The first free slot of the first `limit`, as `f` fills it. What the spawners don't set stays the
/// last one's.
fn add(play: &mut PlayState, limit: usize, f: impl FnOnce(&mut GanondorfEffect, &mut PlayState)) {
    let Some(i) = st(play).effects.iter().take(limit).position(|e| e.ty == EFF_NONE) else { return };
    let mut e = st(play).effects[i];
    f(&mut e, play);
    st(play).effects[i] = e;
}

/// `(s16)Rand_ZeroFloat(f)`.
fn rand_s16(play: &mut PlayState, f: f32) -> i16 {
    play.rand.zero_float(f) as i16
}

/// `BossGanonEff_SpawnWindowShard`.
pub(crate) fn spawn_window_shard(play: &mut PlayState, pos: Vec3, velocity: Vec3, scale: f32) {
    add(play, BOSSGANON_EFFECT_COUNT, |e, play| {
        let unk_44 = play.rand.zero_float(6.28);
        let unk_48 = play.rand.zero_float(6.28);
        let color = SHARD_COLORS[rand_s16(play, 2.99) as usize];
        *e = GanondorfEffect { ty: EFF_WINDOW_SHARD, pos, velocity, accel: Vec3::new(0.0, -1.5, 0.0), scale, unk_44, unk_48, color, timer: rand_s16(play, 20.0) as u8, ..*e };
    });
}

/// `BossGanonEff_SpawnSparkle`: `arg6` its fading a frame, of 200 to 300.
pub(crate) fn spawn_sparkle(play: &mut PlayState, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32, arg6: i16) {
    add(play, LIMIT, |e, play| {
        let unk_2e = rand_s16(play, 100.0) + 0xC8;
        *e = GanondorfEffect { ty: EFF_SPARKLE, pos, velocity, accel, scale: scale / 1000.0, unk_2e, unk_30: arg6, timer: rand_s16(play, 10.0) as u8, ..*e };
    });
}

/// `BossGanonEff_SpawnLightRay`: along its velocity, to `arg5` times its scale long.
pub(crate) fn spawn_light_ray(play: &mut PlayState, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32, arg5: f32, arg6: i16) {
    add(play, LIMIT, |e, play| {
        let unk_2e = rand_s16(play, 100.0) + 0xC8;
        let timer = rand_s16(play, 10.0) as u8;
        let v = velocity;
        let unk_48 = atan2_f(v.z, v.x);
        let unk_44 = -atan2_f((v.x * v.x + v.z * v.z).sqrt(), v.y);
        *e = GanondorfEffect { ty: EFF_LIGHT_RAY, pos, velocity, accel, scale: scale / 1000.0, unk_38: 1.0, unk_40: arg5, unk_2e, unk_30: arg6, timer, unk_48, unk_44, ..*e };
    });
}

/// `BossGanonEff_SpawnShock`: under the floor till its first update.
pub(crate) fn spawn_shock(play: &mut PlayState, scale: f32, shock_type: i16) {
    add(play, SHOCK_LIMIT, |e, _| {
        *e = GanondorfEffect { ty: EFF_SHOCK, pos: Vec3::new(0.0, -2000.0, 0.0), velocity: Vec3::ZERO, accel: Vec3::ZERO, scale: scale / 1000.0, unk_2e: shock_type, timer: 0, ..*e };
    });
}

/// `BossGanonEff_SpawnLightning`: to his hand from yaw `arg2`, rolled by `arg3`.
pub(crate) fn spawn_lightning(play: &mut PlayState, scale: f32, arg2: f32, arg3: f32) {
    add(play, LIMIT, |e, _| {
        *e = GanondorfEffect { ty: EFF_LIGHTNING, velocity: Vec3::ZERO, accel: Vec3::ZERO, unk_2e: 0, scale, unk_48: arg2, unk_3c: arg3, timer: 0, ..*e };
    });
}

/// `BossGanonEff_SpawnDustDark`: from `scale` to `arg3`.
pub(crate) fn spawn_dust_dark(play: &mut PlayState, pos: Vec3, scale: f32, arg3: f32) {
    add(play, LIMIT, |e, play| {
        let unk_30 = rand_s16(play, 100.0);
        *e = GanondorfEffect { ty: EFF_IMPACT_DUST_DARK, pos, velocity: Vec3::ZERO, accel: Vec3::ZERO, scale, unk_40: 1.0, unk_38: arg3, unk_30, unk_2e: 0, timer: 0, alpha: 0, ..*e };
    });
}

/// `BossGanonEff_SpawnDustLight`: in slot `index`, whatever's there.
pub(crate) fn spawn_dust_light(play: &mut PlayState, pos: Vec3, scale: f32, arg3: f32, index: usize) {
    let unk_30 = rand_s16(play, 100.0);
    let e = &mut st(play).effects[index];
    *e = GanondorfEffect { ty: EFF_IMPACT_DUST_LIGHT, pos, velocity: Vec3::ZERO, accel: Vec3::ZERO, unk_40: 1.0, scale, unk_38: arg3, unk_30, unk_2e: 0, timer: 0, alpha: 0, ..*e };
}

/// `BossGanonEff_SpawnShockwave`.
pub(crate) fn spawn_shockwave(play: &mut PlayState, pos: Vec3, scale: f32, arg3: f32) {
    add(play, LIMIT, |e, play| {
        let unk_30 = rand_s16(play, 100.0);
        *e = GanondorfEffect { ty: EFF_SHOCKWAVE, pos, velocity: Vec3::ZERO, accel: Vec3::ZERO, alpha: 255, unk_40: 0.6, scale, unk_38: arg3, unk_30, unk_2e: 0, timer: 0, ..*e };
    });
}

/// `BossGanonEff_SpawnBlackDot`.
pub(crate) fn spawn_black_dot(play: &mut PlayState, pos: Vec3, scale: f32) {
    add(play, LIMIT, |e, _| {
        *e = GanondorfEffect { ty: EFF_BLACK_DOT, pos, velocity: Vec3::ZERO, accel: Vec3::ZERO, unk_38: 0.0, scale: scale / 1000.0, timer: 0, alpha: 0, unk_2e: 0, ..*e };
    });
}

/// `Rand_ZeroFloat(M_PI / 2) + M_PI / 2`: a new roll each frame.
fn roll(play: &mut PlayState) -> f32 {
    play.rand.zero_float(PI / 2.0) + PI / 2.0
}

/// The light going out: `unk_2E` down by `unk_30`, its alpha.
fn fade(e: &mut GanondorfEffect) {
    e.unk_2e -= e.unk_30;
    if e.unk_2e <= 0 {
        e.unk_2e = 0;
        e.ty = EFF_NONE;
    }
    e.alpha = e.unk_2e.min(255);
}

/// The dust's alpha down by `by`, and gone.
fn sink(e: &mut GanondorfEffect, by: i16) {
    e.alpha -= by;
    if e.alpha < 0 {
        e.alpha = 0;
        e.ty = EFF_NONE;
    }
}

impl BossGanon {
    /// `BossGanon_UpdateEffects`.
    pub(crate) fn update_effects(&mut self, play: &mut PlayState) {
        let (link, parts) = with_player(play, |p| (p.actor.world_pos, p.body_parts_pos)).unwrap_or((Vec3::ZERO, [Vec3::ZERO; BODYPART_MAX]));
        let mut effects = std::mem::take(&mut st(play).effects);
        for (i, e) in effects.iter_mut().enumerate().filter(|(_, e)| e.ty != EFF_NONE) {
            e.pos += e.velocity;
            e.timer = e.timer.wrapping_add(1);
            e.velocity += e.accel;
            match e.ty {
                EFF_WINDOW_SHARD => {
                    e.unk_44 += 0.3;
                    e.unk_48 += 0.5;
                    if e.pos.y < 0.0 {
                        e.ty = EFF_NONE;
                    }
                }
                EFF_SPARKLE => {
                    e.unk_3c += roll(play);
                    fade(e);
                }
                EFF_BLACK_DOT => {
                    let d = self.unk_278 - e.pos;
                    let mut m = MtxF::IDENTITY;
                    m.rotate_y(f_atan2f(d.x, d.z));
                    m.rotate_x(-f_atan2f(d.y, (d.x * d.x + d.z * d.z).sqrt()));
                    e.velocity = m.mult_vec3f(Vec3::new(0.0, 0.0, e.unk_38));
                    approach_f(&mut e.unk_38, 10.0, 1.0, 0.5);
                    e.alpha = (e.alpha + 10).min(255);
                    if d.length() < 20.0 || e.timer > 70 {
                        e.ty = EFF_NONE;
                    }
                }
                EFF_LIGHT_RAY => {
                    e.unk_3c += roll(play);
                    fade(e);
                    approach_f(&mut e.unk_38, e.unk_40, 1.0, (e.unk_40 / 15.0) * 4.0);
                }
                EFF_SHOCK => {
                    if e.unk_2e == SHOCK_DORF_YELLOW {
                        let part = rand_s16(play, 13.9) as usize + 1;
                        e.pos = self.unk_2ec[part] + centered(play, 20.0);
                    } else {
                        let part = rand_s16(play, BODYPART_MAX as f32 - 0.1) as usize;
                        let x = play.rand.centered_float(10.0);
                        let y = play.rand.centered_float(15.0);
                        e.pos = parts[part] + Vec3::new(x, y, play.rand.centered_float(10.0));
                    }
                    e.unk_3c += roll(play);
                    if e.timer > 20 {
                        e.ty = EFF_NONE;
                    }
                }
                EFF_LIGHTNING => {
                    e.unk_44 = if e.unk_3c == 0.0 { binang_to_rad_alt(play.game_camera.input_dir_yaw()) } else { PI / 2.0 };
                    if e.timer > 12 {
                        e.ty = EFF_NONE;
                    }
                }
                EFF_IMPACT_DUST_DARK => {
                    e.unk_30 = e.unk_30.wrapping_add(1);
                    match e.unk_2e {
                        0 => {
                            e.alpha += 26;
                            if e.alpha > 255 {
                                e.alpha = 255;
                                e.unk_2e = 1;
                            }
                        }
                        1 => e.unk_2e = 2,
                        2 => sink(e, 26),
                        _ => {}
                    }
                    approach_f(&mut e.scale, e.unk_38, 1.0, 0.01);
                    approach_f(&mut e.unk_40, 4.0, 1.0, 0.15);
                }
                EFF_IMPACT_DUST_LIGHT => {
                    if i == 0 {
                        play.audio.play_sfx_centered(NA_SE_EN_GANON_WAVE_GND - SFX_FLAG);
                    }
                    e.unk_30 = e.unk_30.wrapping_add(1);
                    match e.unk_2e {
                        0 => {
                            e.alpha += 100;
                            if e.alpha > 255 {
                                e.alpha = 255;
                                e.unk_2e = 1;
                            }
                        }
                        1 if e.timer >= 20 => e.unk_2e = 2,
                        2 => sink(e, 30),
                        _ => {}
                    }
                    approach_f(&mut e.scale, e.unk_38, 1.0, 0.1);
                    approach_f(&mut e.unk_40, 1.0, 1.0, 0.15);
                }
                EFF_SHOCKWAVE => {
                    e.unk_30 = e.unk_30.wrapping_add(1);
                    sink(e, 30);
                    approach_f(&mut e.scale, e.unk_38, 1.0, 0.13);
                    if e.timer < 150 && link.y.abs() < 5.0 {
                        let (x, z) = (e.pos.x - link.x, e.pos.z - link.z);
                        let dist = (x * x + z * z).sqrt();
                        if e.scale * 150.0 < dist && dist < e.scale * 300.0 {
                            e.timer = 150;
                            actor_set_player_knockback_large(play, 7.0, self.actor.yaw_towards_player, 0.0, 0x20);
                        }
                    }
                }
                _ => {}
            }
        }
        st(play).effects = effects;
    }
}

/// `sLightningPrimColors`, `sLightningEnvColors`, by the frame.
const LIGHTNING_COLORS: [([u8; 3], [u8; 3]); 13] = [
    ([0, 0, 0], [0, 0, 0]),
    ([255, 255, 255], [255, 255, 0]),
    ([231, 250, 231], [240, 231, 23]),
    ([208, 245, 208], [226, 208, 46]),
    ([185, 240, 185], [212, 185, 69]),
    ([162, 235, 162], [198, 162, 92]),
    ([139, 230, 139], [184, 139, 115]),
    ([115, 225, 115], [170, 115, 139]),
    ([92, 220, 92], [156, 92, 162]),
    ([69, 215, 69], [142, 69, 185]),
    ([46, 210, 46], [128, 46, 208]),
    ([23, 205, 23], [114, 23, 231]),
    ([0, 200, 0], [100, 0, 255]),
];

/// A particle's words in the render state's `switches`: its type and timer, its alpha and shock type or
/// its colour, then its floats.
const FX_LEN: usize = 11;

pub(crate) fn effect_words(effects: &[GanondorfEffect]) -> impl Iterator<Item = u32> + '_ {
    effects.iter().filter(|e| e.ty != EFF_NONE).flat_map(|e| {
        let second = if e.ty == EFF_WINDOW_SHARD { u32::from_be_bytes([0, e.color[0], e.color[1], e.color[2]]) } else { (e.alpha as u16 as u32) << 16 | e.unk_2e as u16 as u32 };
        let f = [e.pos.x, e.pos.y, e.pos.z, e.scale, e.unk_38, e.unk_3c, e.unk_40, e.unk_44, e.unk_48].map(f32::to_bits);
        [(e.ty as u32) << 8 | e.timer as u32, second].into_iter().chain(f)
    })
}

/// `BossGanon_DrawEffects`: kind by kind, the lightning at his hand (`unk_260`).
pub(crate) fn draw_effects(words: &[u32], hand: Vec3, view: &ViewInfo, out: &mut DrawOut) {
    struct Fx {
        timer: u32,
        word: u32,
        pos: Vec3,
        /// `scale`, `unk_38`, `unk_3C`, `unk_40`, `unk_44`, `unk_48`.
        f: [f32; 6],
    }
    let of = |ty: u8| {
        words.chunks_exact(FX_LEN).filter(move |w| w[0] >> 8 == ty as u32).map(|w| {
            let f = |i: usize| f32::from_bits(w[i]);
            Fx { timer: w[0] & 0xFF, word: w[1], pos: Vec3::new(f(2), f(3), f(4)), f: [f(5), f(6), f(7), f(8), f(9), f(10)] }
        })
    };
    let alpha = |e: &Fx| (e.word >> 16) as u8;
    let at = Mat4::from_translation;
    let (rx, ry, rz) = (Mat4::from_rotation_x, Mat4::from_rotation_y, Mat4::from_rotation_z);
    let size = |x: f32, y: f32, z: f32| Mat4::from_scale(Vec3::new(x, y, z));

    for e in of(EFF_WINDOW_SHARD) {
        let [scale, .., x, y] = e.f;
        let [_, r, g, b] = e.word.to_be_bytes();
        let prim = if e.timer & 7 != 0 { [r, g, b, 255] } else { [255; 4] };
        out.opa.push(prim_cmd(BAKE_WINDOW_SHARD, at(e.pos) * size(scale, scale, scale) * ry(y) * rx(x), prim));
    }
    for e in of(EFF_SPARKLE) {
        let [scale, _, roll, ..] = e.f;
        let m = replace_rotation(at(e.pos), view.billboard) * size(scale, scale, 1.0) * rz(roll);
        out.xlu.push(tint_cmd(BAKE_SQUARE, m, [255, 255, 255, alpha(&e)], [255, 255, 0, 0], &[]));
    }
    for e in of(EFF_LIGHT_RAY) {
        let [scale, len, roll, _, x, y] = e.f;
        let m = at(e.pos) * ry(y) * rx(x) * rz(roll) * size(scale, scale, len * scale) * rx(PI / 2.0);
        out.xlu.push(tint_cmd(BAKE_SQUARE, m, [255, 255, 255, alpha(&e)], [255, 255, 0, 0], &[]));
    }
    // The first one's colour is all of theirs (the C's).
    let mut colors = None;
    for e in of(EFF_SHOCK) {
        let (prim, env) = *colors.get_or_insert(if e.word as u16 as i16 == SHOCK_PLAYER_PURPLE { ([100, 0, 200, 255], [130, 0, 0, 0]) } else { ([255; 4], [255, 255, 0, 0]) });
        let [scale, _, roll, ..] = e.f;
        out.xlu.push(tint_cmd(BAKE_SHOCK, at(e.pos) * size(scale, scale, 1.0) * rx(roll * 1.3) * rz(roll), prim, env, &[]));
    }
    for e in of(EFF_LIGHTNING) {
        let i = (e.timer as usize).min(12);
        let ([r, g, b], [er, eg, eb]) = LIGHTNING_COLORS[i];
        let [scale, _, roll, _, turn, y] = e.f;
        let m = at(hand) * ry(y) * rz(roll) * size(scale, scale, scale) * ry(turn);
        out.xlu.push(tint_cmd(&lightning_bake(i), m, [r, g, b, 255], [er, eg, eb, 0], &[]));
    }
    let t = |e: &Fx, n: i32| (e.timer as i32 * n) as u32;
    for (ty, bake, prim, env) in [(EFF_IMPACT_DUST_DARK, BAKE_IMPACT_DARK, [0; 3], [100, 70, 0, 128]), (EFF_IMPACT_DUST_LIGHT, BAKE_IMPACT_LIGHT, [255; 3], [200, 100, 0, 128])] {
        for e in of(ty) {
            let [scale, _, _, height, ..] = e.f;
            let seg = gfx_two_tex_scroll(0, t(&e, 4), 0, 32, 64, 1, t(&e, 2), t(&e, -20), 32, 32);
            let [r, g, b] = prim;
            out.xlu.push(tint_cmd(bake, at(e.pos) * size(scale, height * scale, scale), [r, g, b, alpha(&e)], env, &[(8, seg)]));
        }
    }
    for e in of(EFF_SHOCKWAVE) {
        let [scale, _, _, height, ..] = e.f;
        let seg = gfx_two_tex_scroll(0, t(&e, 100), 0, 64, 32, 1, t(&e, 100), 0, 64, 32);
        let s = (scale * 200.0) / 1500.0;
        out.xlu.push(tint_cmd(BAKE_SHOCKWAVE, at(e.pos) * size(s, (height * 200.0) / 1500.0, s), [255, 255, 170, alpha(&e)], [150, 255, 0, 128], &[(8, seg)]));
    }
    for e in of(EFF_BLACK_DOT) {
        let scale = e.f[0];
        let seg = gfx_two_tex_scroll(0, 0, 0, 32, 32, 1, t(&e, 2), t(&e, -20), 64, 64);
        let m = replace_rotation(at(e.pos), view.billboard) * size(scale, scale, 1.0);
        out.xlu.push(tint_cmd(BAKE_DOT, m, [150, 170, 0, alpha(&e)], [255, 255, 255, 128], &[(0xA, seg)]));
    }
}
