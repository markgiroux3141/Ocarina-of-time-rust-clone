//! `Boss_Ganon2`'s effects (`sEffects` of `ovl_Boss_Ganon2/z_boss_ganon2.c`: `func_808FD210`,
//! `func_808FD27C`, `BossGanon2_UpdateEffects`, `BossGanon2_DrawEffects`), 100 slots:
//!
//! - **The Master Sword** (type 1), slot 0 always, struck out of Link's hand: spinning through the air
//!   (`unk_2E` 0), then down by Zelda, outside the ring of fire, where it stands in the ground (1) till
//!   Link's within 25 of it: `unk_39C` 10, his picking it up (`boss_ganon2_cs`).
//! - **The rubble's pieces** (type 2), thrown up as Ganondorf bursts out: bouncing once within 1000 of the
//!   middle.

use std::f32::consts::PI;

use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::audio::sfx::{NA_SE_IT_SHIELD_REFLECT_SW, SfxPos};
use oot_game::collision_check::HitFx;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState};
use oot_game::scene_table::gfx_tex_scroll;

use crate::bg_mori::player_pos;
use crate::boss_ganon2::*;
use crate::boss_ganon2_draw::{BAKE_SWORD, BAKE_SWORD_SHADOW, SEG_SCROLL};
use crate::boss_ganon_draw::{prim_cmd, tint_cmd};
use crate::demo_gj::RUBBLE_OBJECT;

/// `BOSS_GANON2_EFFECT_COUNT`.
pub const BOSS_GANON2_EFFECT_COUNT: usize = 100;

pub const EFF_NONE: u8 = 0;
pub const EFF_SWORD: u8 = 1;
pub const EFF_RUBBLE: u8 = 2;

/// `BossGanon2Effect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossGanon2Effect {
    pub ty: u8,
    pub unk_01: u8,
    pub position: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    /// The sword's coming down; a piece has bounced.
    pub unk_2e: i16,
    pub scale: f32,
    /// Its turns.
    pub unk_38: Vec3,
}

impl BossGanon2Effect {
    pub const NONE: BossGanon2Effect =
        BossGanon2Effect { ty: EFF_NONE, unk_01: 0, position: Vec3::ZERO, velocity: Vec3::ZERO, accel: Vec3::ZERO, unk_2e: 0, scale: 0.0, unk_38: Vec3::ZERO };
}

impl BossGanon2 {
    /// `func_808FD210`: the Master Sword.
    pub(crate) fn func_808fd210(&mut self, position: Vec3) {
        let e = &mut self.effects[0];
        e.ty = EFF_SWORD;
        e.position = position;
        e.velocity = Vec3::new(25.0, 15.0, 0.0);
        e.accel = Vec3::NEG_Y;
        e.unk_2e = 0;
        e.unk_01 = 0;
    }

    /// `func_808FD27C`: a piece of the rubble. (`unk_2E` stays the slot's last one's.)
    pub(crate) fn func_808fd27c(&mut self, play: &mut PlayState, position: Vec3, velocity: Vec3, scale: f32) {
        let Some(e) = self.effects.iter_mut().find(|e| e.ty == EFF_NONE) else { return };
        e.ty = EFF_RUBBLE;
        e.position = position;
        e.velocity = velocity;
        e.accel = Vec3::NEG_Y;
        e.unk_38.z = play.rand.zero_float(2.0 * PI);
        e.unk_38.y = play.rand.zero_float(2.0 * PI);
        e.unk_38.x = play.rand.zero_float(2.0 * PI);
        e.scale = scale;
    }

    /// `BossGanon2_UpdateEffects`.
    pub(crate) fn update_effects(&mut self, play: &mut PlayState) {
        let player = player_pos(play);
        let mut picked_up = false;
        for e in self.effects.iter_mut().filter(|e| e.ty != EFF_NONE) {
            e.position += e.velocity;
            e.unk_01 = e.unk_01.wrapping_add(1);
            e.velocity += e.accel;
            match e.ty {
                EFF_SWORD if e.unk_2e == 0 => {
                    e.unk_38.z += 1.0;
                    e.unk_38.y = (2.0 * PI) / 5.0;
                }
                EFF_SWORD => {
                    e.unk_38.z = PI / 2.0;
                    e.unk_38.y = 0.0;
                    if e.position.y <= 1098.0 {
                        e.position.y = 1098.0;
                        if e.velocity.y < -10.0 {
                            play.audio.play_sfx_centered(NA_SE_IT_SHIELD_REFLECT_SW);
                            // CollisionCheck_SpawnShieldParticlesMetal.
                            play.collision_check_hit_fx(vec![HitFx::ShieldParticlesMetal(e.position.with_y(1086.0)), HitFx::Sfx(NA_SE_IT_SHIELD_REFLECT_SW, SfxPos::Default)]);
                        }
                        e.velocity.y = 0.0;
                    }
                    if sq(player.x - e.position.x) + sq(player.z - e.position.z) < sq(25.0) {
                        e.ty = EFF_NONE;
                        picked_up = true;
                    }
                }
                EFF_RUBBLE => {
                    e.unk_38.x += 0.1;
                    e.unk_38.y += 0.4;
                    if (sq(-200.0 - e.position.x) + sq(-200.0 - e.position.z)).sqrt() < 1000.0 {
                        if e.position.y < 1186.0 {
                            if e.unk_2e == 0 {
                                e.unk_2e += 1;
                                e.position.y = 1186.0;
                                e.velocity.x *= 0.75;
                                e.velocity.z *= 0.75;
                                e.velocity.y *= -0.2;
                            } else {
                                e.ty = EFF_NONE;
                            }
                        }
                    } else if e.position.y < 0.0 {
                        e.ty = EFF_NONE;
                    }
                }
                _ => {}
            }
        }
        if picked_up {
            self.unk_39c = 10;
        }
    }
}

/// `BossGanon2_DrawEffects`: the sword and its shadow (`light`: the lightning's light on the arena,
/// `None` without it), then the pieces.
pub(crate) fn draw_effects(effects: &[BossGanon2Effect], light: Option<f32>, gameplay_frames: u32, out: &mut DrawOut) {
    let at = Mat4::from_translation;
    let (rx, ry, rz) = (Mat4::from_rotation_x, Mat4::from_rotation_y, Mat4::from_rotation_z);
    if let Some(e) = effects.first().filter(|e| e.ty == EFF_SWORD) {
        let m = at(e.position) * Mat4::from_scale(Vec3::splat(0.03)) * ry(e.unk_38.z) * rx(e.unk_38.y);
        let scroll = gfx_tex_scroll(0, 0u32.wrapping_sub(gameplay_frames & 0x7F), 32, 32);
        out.opa.push(tint_cmd(BAKE_SWORD, m, [255; 4], [255; 4], &[(SEG_SCROLL, scroll)]));
        let (alpha, angle) = match light {
            Some(blend) => ((blend * 150.0) as i32 as i16 + 50, PI / 5.0),
            None => (100, PI / 2.0),
        };
        // It leans on the light's way as it's up in the air.
        let up = e.position.y - 1098.0;
        let m = at(Vec3::new(e.position.x + up, 1086.0, (e.position.z - 1.0) + up)) * ry(angle) * Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0));
        out.xlu.push(prim_cmd(BAKE_SWORD_SHADOW, m, [0, 0, 0, alpha as u8]));
    }
    for e in effects.iter().filter(|e| e.ty == EFF_RUBBLE) {
        let m = at(e.position) * Mat4::from_scale(Vec3::splat(e.scale)) * ry(e.unk_38.z) * rx(e.unk_38.y) * rz(e.unk_38.x);
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(RUBBLE_OBJECT, "gGanonRubbleDL")), m));
    }
}
