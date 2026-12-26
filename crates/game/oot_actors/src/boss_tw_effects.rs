//! `Boss_Tw`'s particles (`sEffects` of `ovl_Boss_Tw/z_boss_tw.c`: `BossTw_Add*Effect`,
//! `BossTw_UpdateEffects`, `BossTw_DrawEffects`): 150 slots all of the fight's actors share.
//! Twinrova's update moves them and her draw draws them, kind by kind.
//!
//! - **Dots** (`TWEFF_DOT`): sparks, of the fire's colours or the ice's.
//! - **Clouds** (`TWEFF_2`, the fire's; `TWEFF_3`, the ice's): off a sister struck, off what's frozen.
//! - **Rings** (`TWEFF_RING`): on the mirror shield, on a sister her own beam reaches.
//! - **The ice Link's in** (`TWEFF_PLYR_FRZ`): 70 crystals from his feet up, which hold him
//!   (`PLAYER_STATE2_15`) but for a frame now and then, and hurt him every other one, 100 frames or
//!   till the fire comes. (`BossTw_AddPlayerFreezeEffect`'s other target than him is never asked for:
//!   left out.)
//! - **Flames** (`TWEFF_FLAME`) of the beams and the blasts, the merge's rings of them
//!   (`TWEFF_MERGEFLAME`), the charge the mirror shield lets go (`TWEFF_SHLD_BLST`, which stuns
//!   Twinrova), and the eight a shield splits a beam into (`TWEFF_SHLD_DEFL`, setting the ground on
//!   fire or ice behind him) or stops a blast with (`TWEFF_SHLD_HIT`).

use std::f32::consts::PI;

use eng_math::approach_f;
use glam::{Mat4, Vec3};
use oot_game::draw::replace_rotation;
use oot_game::play::{DrawOut, PlayState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::sys_matrix::MtxF;

use crate::boss_mo_effects::DrawRand;
use crate::boss_tw::*;
use crate::boss_tw_draw::{BAKE_DOT, BAKE_FIRE, BAKE_HALO_RING, BAKE_ICE, BAKE_ICE_CRYSTAL, FIRE_PRIM, ICE_PRIM, Tint, cmd};
use crate::player::{BODYPART_MAX, STATE2_15, play_damage_player};

/// `TwEffType`.
pub const TWEFF_NONE: i16 = 0;
pub const TWEFF_DOT: i16 = 1;
pub const TWEFF_2: i16 = 2;
pub const TWEFF_3: i16 = 3;
pub const TWEFF_RING: i16 = 4;
pub const TWEFF_PLYR_FRZ: i16 = 5;
pub const TWEFF_FLAME: i16 = 6;
pub const TWEFF_MERGEFLAME: i16 = 7;
pub const TWEFF_SHLD_BLST: i16 = 8;
pub const TWEFF_SHLD_DEFL: i16 = 9;
pub const TWEFF_SHLD_HIT: i16 = 10;

/// `BOSS_TW_EFFECT_COUNT`.
pub const BOSS_TW_EFFECT_COUNT: usize = 150;

/// `sDotColors`: the fire's four, the ice's.
const DOT_COLORS: [[u8; 3]; 8] = [[255, 128, 0], [255, 0, 0], [255, 255, 0], [255, 0, 0], [100, 100, 100], [255, 255, 255], [150, 150, 150], [255, 255, 255]];

/// `BossTwEffect`, its `work` and `workf` by name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossTwEffect {
    pub ty: i16,
    pub frame: u8,
    pub pos: Vec3,
    /// `curSpeed`.
    pub vel: Vec3,
    pub accel: Vec3,
    pub color: [u8; 3],
    pub alpha: i16,
    /// `work[EFF_ARGS]`: 0 ice, 1 fire; a cloud's or the ice's own state.
    pub args: i16,
    /// `work[EFF_UNKS1]`.
    pub unk_s1: i16,
    /// `workf[EFF_SCALE]`, `[EFF_DIST]`, `[EFF_ROLL]`, `[EFF_YAW]`.
    pub scale: f32,
    pub dist: f32,
    pub roll: f32,
    pub yaw: f32,
}

impl BossTwEffect {
    pub const NONE: BossTwEffect =
        BossTwEffect { ty: TWEFF_NONE, frame: 0, pos: Vec3::ZERO, vel: Vec3::ZERO, accel: Vec3::ZERO, color: [0; 3], alpha: 0, args: 0, unk_s1: 0, scale: 0.0, dist: 0.0, roll: 0.0, yaw: 0.0 };
}

/// The first free slot of the first `limit`, as `f` fills it. What the spawners don't set stays the
/// last one's.
fn add(play: &mut PlayState, limit: usize, f: impl FnOnce(&mut BossTwEffect, &mut PlayState)) {
    let Some(i) = st(play).effects.iter().take(limit).position(|e| e.ty == TWEFF_NONE) else { return };
    let mut e = st(play).effects[i];
    f(&mut e, play);
    st(play).effects[i] = e;
}

/// `eff->frame = (s16)Rand_ZeroFloat(f)`, a `u8`.
fn frame_of(play: &mut PlayState, f: f32) -> u8 {
    play.rand.zero_float(f) as i16 as u8
}

/// `BossTw_AddDotEffect`.
pub(crate) fn add_dot(play: &mut PlayState, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32, args: i16, limit: usize) {
    add(play, limit, |e, play| {
        *e = BossTwEffect { ty: TWEFF_DOT, pos, vel, accel, scale: scale / 1000.0, alpha: 255, frame: frame_of(play, 10.0), args, ..*e };
    });
}

/// `BossTw_AddDmgCloud`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_dmg_cloud(play: &mut PlayState, ty: i16, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32, alpha: i16, args: i16, limit: usize) {
    add(play, limit, |e, play| {
        *e = BossTwEffect { ty, pos, vel, accel, scale: scale / 1000.0, args, alpha, frame: frame_of(play, 100.0), ..*e };
    });
}

/// `BossTw_AddRingEffect`: from `scale` to `size`; `unk_s1` 0 stays 16 frames before it fades.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_ring(play: &mut PlayState, pos: Vec3, scale: f32, size: f32, alpha: i16, args: i16, unk_s1: i16, limit: usize) {
    add(play, limit, |e, play| {
        let roll = play.rand.zero_float(PI);
        *e = BossTwEffect { ty: TWEFF_RING, pos, vel: Vec3::ZERO, accel: Vec3::ZERO, scale: scale * 0.0025, dist: size * 0.0025, args, unk_s1, alpha, roll, frame: 0, ..*e };
    });
}

/// `BossTw_AddPlayerFreezeEffect(play, NULL)`.
pub(crate) fn add_player_freeze(play: &mut PlayState) {
    add(play, BOSS_TW_EFFECT_COUNT, |e, _| {
        *e = BossTwEffect { ty: TWEFF_PLYR_FRZ, vel: Vec3::ZERO, accel: Vec3::ZERO, frame: 0, dist: 0.0, scale: 0.0, roll: 0.0, args: 100, ..*e };
    });
}

/// `BossTw_AddFlameEffect`.
pub(crate) fn add_flame(play: &mut PlayState, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32, args: i16) {
    add(play, BOSS_TW_EFFECT_COUNT, |e, play| {
        *e = BossTwEffect { ty: TWEFF_FLAME, pos, vel, accel, scale: scale / 1000.0, args, unk_s1: 0, alpha: 0, frame: frame_of(play, 1000.0), ..*e };
    });
}

/// `BossTw_AddMergeFlameEffect`: `dist` out from the room's middle, somewhere about it.
pub(crate) fn add_merge_flame(play: &mut PlayState, pos: Vec3, scale: f32, dist: f32, args: i16) {
    add(play, BOSS_TW_EFFECT_COUNT, |e, play| {
        let roll = play.rand.zero_float(2.0 * PI);
        let frame = frame_of(play, 1000.0);
        *e = BossTwEffect { ty: TWEFF_MERGEFLAME, pos, vel: Vec3::ZERO, accel: Vec3::ZERO, scale: scale / 1000.0, args, unk_s1: 0, dist, roll, alpha: 0, frame, ..*e };
    });
}

/// `BossTw_AddShieldBlastEffect`: grows from `scale` to `size`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_shield_blast(play: &mut PlayState, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32, size: f32, alpha: i16, args: i16) {
    add(play, BOSS_TW_EFFECT_COUNT, |e, play| {
        *e = BossTwEffect { ty: TWEFF_SHLD_BLST, pos, vel, accel, scale: scale / 1000.0, dist: size / 1000.0, args, unk_s1: 0, alpha, frame: frame_of(play, 1000.0), ..*e };
    });
}

/// `BossTw_AddShieldDeflectEffect`, `BossTw_AddShieldHitEffect`: eight about Link's shield.
fn add_on_shield(play: &mut PlayState, ty: i16, scale: f32, args: i16) {
    let l = link(play);
    let s = st(play);
    s.shield_hit_pos = l.r_hand;
    s.shield_hit_yaw = l.yaw;
    for i in 0..8 {
        add(play, BOSS_TW_EFFECT_COUNT, |e, play| {
            *e = BossTwEffect {
                ty,
                pos: l.r_hand,
                vel: Vec3::ZERO,
                accel: Vec3::ZERO,
                roll: i as f32 * (PI / 4.0),
                yaw: PI / 2.0,
                dist: 0.0,
                scale: scale / 1000.0,
                args,
                unk_s1: 0,
                alpha: 255,
                frame: frame_of(play, 1000.0),
                ..*e
            };
        });
    }
}

/// `BossTw_AddShieldDeflectEffect`.
pub(crate) fn add_shield_deflect(play: &mut PlayState, scale: f32, args: i16) {
    add_on_shield(play, TWEFF_SHLD_DEFL, scale, args);
}

/// `BossTw_AddShieldHitEffect`.
pub(crate) fn add_shield_hit(play: &mut PlayState, scale: f32, args: i16) {
    add_on_shield(play, TWEFF_SHLD_HIT, scale, args);
}

impl BossTwEffect {
    /// `step` off its alpha, and gone at 0.
    fn fade(&mut self, step: i16) {
        self.alpha -= step;
        if self.alpha <= 0 {
            self.alpha = 0;
            self.ty = TWEFF_NONE;
        }
    }

    /// Where a `TWEFF_SHLD_DEFL` or `_HIT` is: `dist` behind the shield it came on.
    fn off_shield(&self, hit_pos: Vec3, hit_yaw: i16) -> Vec3 {
        let mut m = MtxF::IDENTITY;
        m.rotate_y(binang_to_rad_alt(hit_yaw));
        m.rotate_x(-0.2);
        m.rotate_z(self.roll);
        m.rotate_y(self.yaw);
        m.mult_vec3f(Vec3::new(0.0, 0.0, -self.dist)) + hit_pos
    }
}

impl BossTw {
    /// `BossTw_UpdateEffects` (Twinrova's; `self` is `sTwinrovaPtr`).
    pub(crate) fn update_effects(&mut self, play: &mut PlayState) {
        // sp113: one ground blast a frame off the eight a shield splits a beam into.
        let mut ground_blast = false;
        for i in 0..BOSS_TW_EFFECT_COUNT {
            let mut e = st(play).effects[i];
            if e.ty == TWEFF_NONE {
                continue;
            }
            e.pos += e.vel;
            e.frame = e.frame.wrapping_add(1);
            e.vel += e.accel;
            // The slot keeps its kind while this one spawns: none of what it adds lands on it but
            // what's added last, by then written back.
            let mut flame = false;
            match e.ty {
                TWEFF_DOT => {
                    e.color = DOT_COLORS[(e.frame % 4) as usize + if e.args == 0 { 4 } else { 0 }];
                    e.fade(20);
                }
                TWEFF_2 | TWEFF_3 => match e.args {
                    2 => e.fade(20),
                    0 => {
                        e.alpha += 10;
                        if e.alpha >= 100 {
                            e.args += 1;
                        }
                    }
                    _ => e.fade(3),
                },
                TWEFF_FLAME => {
                    if e.unk_s1 != 0 {
                        e.fade((i & 7) as i16 + 0xD);
                    } else {
                        e.alpha = 255;
                        e.unk_s1 += 1;
                    }
                }
                TWEFF_SHLD_BLST => self.update_shield_blast(play, &mut e),
                TWEFF_MERGEFLAME => {
                    e.pos = turned(self.workf[UNK_F9] + e.roll, Vec3::new(0.0, e.pos.y, e.dist));
                    if e.unk_s1 != 0 {
                        e.fade(60);
                    } else {
                        e.alpha += 60;
                        if e.alpha >= 255 {
                            e.alpha = 255;
                            e.unk_s1 += 1;
                        }
                    }
                }
                TWEFF_SHLD_DEFL => {
                    let (hit_pos, hit_yaw) = (st(play).shield_hit_pos, st(play).shield_hit_yaw);
                    e.unk_s1 += 1;
                    e.pos = e.off_shield(hit_pos, hit_yaw);
                    if e.unk_s1 < 10 {
                        approach_f(&mut e.dist, 50.0, 0.5, 100.0);
                    } else {
                        approach_f(&mut e.yaw, 0.0, 0.5, 10.0);
                        approach_f(&mut e.dist, 1000.0, 1.0, 10.0);
                        if e.unk_s1 >= 0x10 {
                            if e.unk_s1 == 16 && !ground_blast {
                                ground_blast = true;
                                let y = if e.pos.y > 40.0 { 220.0 } else { -50.0 };
                                self.ground_blast_pos.y = get_floor_y(Vec3::new(e.pos.x, y, e.pos.z));
                                if self.ground_blast_pos.y >= 0.0 && self.ground_blast_pos.y != 35.0 {
                                    self.ground_blast_pos.x = e.pos.x;
                                    self.ground_blast_pos.z = e.pos.z;
                                    self.spawn_ground_blast(play, e.args);
                                }
                            }
                            e.fade(300);
                        }
                    }
                    flame = true;
                }
                TWEFF_SHLD_HIT => {
                    let (hit_pos, hit_yaw) = (st(play).shield_hit_pos, st(play).shield_hit_yaw);
                    e.unk_s1 += 1;
                    e.pos = e.off_shield(hit_pos, hit_yaw);
                    if e.unk_s1 < 5 {
                        approach_f(&mut e.dist, 40.0, 0.5, 100.0);
                    } else {
                        approach_f(&mut e.dist, 0.0, 0.2, 5.0);
                        if e.unk_s1 >= 11 {
                            e.fade(30);
                        }
                    }
                    flame = true;
                }
                TWEFF_RING => {
                    if e.unk_s1 == 0 {
                        approach_f(&mut e.scale, e.dist, 0.05, 1.0);
                        if e.frame >= 16 {
                            e.fade(10);
                        }
                    } else {
                        approach_f(&mut e.scale, e.dist, 0.1, 2.0);
                        e.fade(15);
                    }
                }
                _ => update_player_freeze(play, &mut e),
            }
            st(play).effects[i] = e;
            if flame {
                add_flame(play, e.pos, Vec3::ZERO, Vec3::ZERO, 10.0, e.args);
            }
        }
    }

    /// `TWEFF_SHLD_BLST`: within 60 of Twinrova (half that up and down counts), and she isn't stunned,
    /// it stuns her.
    fn update_shield_blast(&mut self, play: &mut PlayState, e: &mut BossTwEffect) {
        st(play).shield_blasting = 1;
        e.unk_s1 += 1;
        if e.unk_s1 > 30 {
            e.fade(10);
        }
        approach_f(&mut e.scale, e.dist, 0.1, 0.003);
        let off = (self.actor.world_pos - e.pos) * Vec3::new(1.0, 0.5, 1.0);
        if self.action != Action::TwinrovaStun && off.length_squared() < 60.0 * 60.0 {
            for _ in 0..50 {
                let x = play.rand.centered_float(35.0);
                let y = play.rand.centered_float(70.0);
                let z = play.rand.centered_float(35.0);
                let vel = centered(play, 20.0);
                let scale = play.rand.zero_float(10.0) + 25.0;
                add_flame(play, self.actor.world_pos + Vec3::new(x, y, z), vel, Vec3::ZERO, scale, e.args);
            }
            self.twinrova_stun = true;
            play.env_ctx.light_blend = 1.0;
            e.ty = TWEFF_NONE;
        }
    }
}

/// `player->stateFlags2`'s `PLAYER_STATE2_15`.
fn hold_player(play: &mut PlayState, on: bool) {
    with_player(play, |p| if on { p.state2 |= STATE2_15 } else { p.state2 &= !STATE2_15 });
}

/// `TWEFF_PLYR_FRZ`.
fn update_player_freeze(play: &mut PlayState, e: &mut BossTwEffect) {
    let fire = st(play).ground_blast_type == 1;
    if e.args < e.frame as i16 {
        approach_f(&mut e.scale, 0.0, 1.0, 0.0005 * if fire { 3.0 } else { 1.0 });
        if e.scale == 0.0 {
            e.ty = TWEFF_NONE;
            hold_player(play, false);
            st(play).freeze_state = 0;
        }
        return;
    }
    if fire {
        e.frame = 100;
    }
    approach_f(&mut e.dist, 0.8, 0.2, 0.04);
    approach_f(&mut e.scale, 0.012, 1.0, 0.002);
    e.roll += e.dist;
    let held = e.roll >= 0.8;
    if held {
        e.roll -= 0.8;
    }
    hold_player(play, held);
    // The ice he's on is melting.
    let ice_alpha = with_tw(play, Who::Kotake, |k| k.workf[UNK_F11]).unwrap_or(0.0);
    if ice_alpha > 10.0 && ice_alpha < 200.0 {
        e.frame = 100;
    }
    if play.gameplay_frames & 1 == 0 {
        play_damage_player(play, -1);
    }
    if e.dist > 0.4 && e.frame & 7 == 0 {
        let part = play.rand.zero_float(BODYPART_MAX as f32 - 0.1) as usize;
        let at = with_player(play, |p| p.body_parts_pos[part]).unwrap_or(Vec3::ZERO);
        let pos = at + centered(play, 5.0);
        let scale = 10.0 + play.rand.zero_float(10.0 * 0.5);
        add_dmg_cloud(play, TWEFF_3, pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), scale, 0, 0, 150);
    }
}

/// A particle in the render state (`effect_words`): its kind and flags, its prim colour, its frame, its
/// place, `scale`, `dist`, `roll`.
const FX_LEN: usize = 9;
/// The kind's flags: fire, not ice; a ring off the camera's plane (`EFF_UNKS1` 0).
const FX_FIRE: u32 = 0x100;
const FX_NEAR: u32 = 0x200;

/// The particles as `draw_effects` wants them.
pub(crate) fn effect_words(effects: &[BossTwEffect]) -> Vec<u32> {
    let mut v = Vec::new();
    for e in effects.iter().filter(|e| e.ty != TWEFF_NONE) {
        // A ring's fire at 1, a flame's at any but 0; the clouds' are their kinds.
        let fire = if e.ty == TWEFF_RING { e.args == 1 } else { e.args != 0 };
        let kind = e.ty as u32 | if fire { FX_FIRE } else { 0 } | if e.unk_s1 == 0 { FX_NEAR } else { 0 };
        let [r, g, b] = e.color;
        v.extend([kind, u32::from_be_bytes([r, g, b, e.alpha as u8]), e.frame as u32]);
        v.extend(e.pos.to_array().map(f32::to_bits));
        v.extend([e.scale, e.dist, e.roll].map(f32::to_bits));
    }
    v
}

/// `BossTw_DrawEffects`: the dots, the clouds of ice and of fire, the rings, the ice Link's in (at
/// `player`), the flames of every kind.
pub(crate) fn draw_effects(words: &[u32], player: Vec3, view: &ViewInfo, out: &mut DrawOut) {
    let kinds = [TWEFF_DOT..=TWEFF_DOT, TWEFF_3..=TWEFF_3, TWEFF_2..=TWEFF_2, TWEFF_RING..=TWEFF_RING, TWEFF_PLYR_FRZ..=TWEFF_PLYR_FRZ, TWEFF_FLAME..=TWEFF_SHLD_HIT];
    for kind in kinds {
        let mut rand = DrawRand::new();
        for e in words.chunks_exact(FX_LEN).filter(|e| kind.contains(&((e[0] & 0xFF) as i16))) {
            let f = |i: usize| f32::from_bits(e[i]);
            let ty = (e[0] & 0xFF) as i16;
            let (fire, frame) = (e[0] & FX_FIRE != 0, e[2]);
            let [r, g, b, alpha] = e[1].to_be_bytes();
            let (scale, dist, roll) = (f(6), f(7), f(8));
            let at = replace_rotation(Mat4::from_translation(Vec3::new(f(3), f(4), f(5))), view.billboard);
            let flat = at * Mat4::from_scale(Vec3::new(scale, scale, 1.0));
            let with_alpha = |c: [u8; 3]| Tint::prim([c[0], c[1], c[2], alpha]);
            let scroll = |t: u32| gfx_two_tex_scroll(0, (frame * 3) & 0x7F, t & 0xFF, 0x20, 0x40, 1, 0, 0, 0x20, 0x20);
            match ty {
                TWEFF_DOT => out.xlu.push(cmd(BAKE_DOT, flat, Tint::prim([r, g, b, alpha]), &[])),
                TWEFF_3 => out.xlu.push(cmd(BAKE_ICE, flat, with_alpha(ICE_PRIM), &[(8, scroll(frame * 15))])),
                TWEFF_2 => out.xlu.push(cmd(BAKE_FIRE, flat, with_alpha(FIRE_PRIM), &[(8, scroll(frame * 15))])),
                TWEFF_RING => {
                    let tint = if fire { Tint { prim: [255, 65, 0, alpha], env: Some([255, 255, 0, 128]) } } else { Tint { prim: [195, 225, 235, alpha], env: Some([255, 255, 255, 128]) } };
                    let seg = gfx_two_tex_scroll(0, frame & 0x7F, (frame * 8) & 0xFF, 0x20, 0x40, 1, (frame as i32 * -2) as u32 & 0x7F, 0, 0x10, 0x10);
                    let near = if e[0] & FX_NEAR != 0 { 60.0 } else { 0.0 };
                    let m = at * Mat4::from_translation(Vec3::new(0.0, 0.0, near)) * Mat4::from_rotation_z(roll) * Mat4::from_rotation_x(PI / 2.0) * Mat4::from_scale(Vec3::new(scale, 1.0, scale));
                    out.xlu.push(cmd(BAKE_HALO_RING, m, tint, &[(0xD, seg)]));
                }
                TWEFF_PLYR_FRZ => {
                    let seg = gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, 0, 0x20, 0x20);
                    for j in 0..70 {
                        let x = (rand.zero_one() - 0.5) * 30.0;
                        let z = (rand.zero_one() - 0.5) * 30.0;
                        let mut m = Mat4::from_translation(player + Vec3::new(x, dist * j as f32, z)) * Mat4::from_scale(Vec3::splat(scale));
                        m *= Mat4::from_rotation_y(rand.zero_one() * PI);
                        m *= Mat4::from_rotation_x((rand.zero_one() - 0.5) * PI * 0.5);
                        out.xlu.push(cmd(BAKE_ICE_CRYSTAL, m, Tint::prim([195, 225, 235, 255]), &[(8, seg.clone())]));
                    }
                }
                _ => {
                    let seg = scroll((-(frame as i32) * 15) as u32);
                    let (bake, prim) = if fire { (BAKE_FIRE, FIRE_PRIM) } else { (BAKE_ICE, ICE_PRIM) };
                    out.xlu.push(cmd(bake, flat, with_alpha(prim), &[(8, seg)]));
                }
            }
        }
    }
}
