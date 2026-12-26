//! `Boss_Ganon2`'s draws (`BossGanon2_Draw`): Ganondorf or Ganon, his shadow, the lightning, the ring of
//! fire, the lights on him, on Zelda and on the Master Sword, the triforce, Zelda's magic, his swords'
//! trail; and what those draws do to the game (`update_drawn`). The overlay's notes are in `boss_ganon2`.
//!
//! - **Ganon**'s swords and horns are their limbs' lists at a size of their own (`unk_224`, `unk_228`),
//!   his tail turns by `unk_348` and `unk_352` in a colour that beats (red as he's hurt).
//! - **His shadow** is a picture drawn every frame, as `Boss_Ganon`'s, of his body alone, 100 higher and
//!   half as big in it.
//! - **The trail** (`func_809034E4`): the live sword's point and foot in the last four frames, each joined
//!   by a curve of at most 20 steps; the last eleven of each are `gGanonSwordTrailVtx`'s vertices.

use std::f32::consts::PI;

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SourceImage};
use eng_math::{approach_f, approach_s, atan2_s, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::collision_check::ColliderJntSph;
use oot_game::draw::replace_rotation;
use oot_game::gbi::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::{gfx_tex_scroll, gfx_two_tex_scroll};
use oot_game::sys_matrix::MtxF;

use crate::boss_fd::limb_matrices;
use crate::boss_ganon_draw::{BAKE_GANONDORF, SHADOW_SIZE, prim_cmd, shadow_spots, tint_cmd};
use crate::boss_ganon2::*;
use crate::boss_ganon2_effects::{BossGanon2Effect, draw_effects};
use crate::boss_mo_effects::DrawRand;
use crate::boss_tw::with_player;

/// `GanonLimb` (`z_boss_ganon2.h`).
pub const LIMB_LEFT_SHOULDER: usize = 3;
pub const LIMB_LEFT_SWORD: usize = 7;
pub const LIMB_RIGHT_SHOULDER: usize = 9;
pub const LIMB_RIGHT_SWORD: usize = 13;
pub const LIMB_NECK: usize = 15;
pub const LIMB_LEFT_HORN: usize = 33;
pub const LIMB_RIGHT_HORN: usize = 34;
pub const LIMB_LEFT_FOOT: usize = 38;
pub const LIMB_RIGHT_FOOT: usize = 41;
pub const LIMB_TAIL1: usize = 42;
pub const LIMB_TAIL4: usize = 45;
/// `GANONDORF_LIMB_RIGHT_HAND`, `GANONDORF_LIMB_JEWEL` (`z_boss_ganon.h`).
const DORF_LIMB_RIGHT_HAND: usize = 10;
const DORF_LIMB_JEWEL: usize = 11;

/// `D_8090709C`: a limb's sphere in `unk_424` (-1 none).
const D_8090709C: [i8; 48] = [
    -1, -1, 1, -1, 3, 4, -1, -1, 5, -1, 6, 7, -1, -1, 8, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, -1, -1, 2, 9, 10, 11, 12, 13, 14, -1, -1, -1, 15, -1, 0,
];
/// `D_809070CC`: its place in `unk_234`.
const D_809070CC: [i8; 48] = [
    -1, -1, 1, -1, 3, 4, -1, -1, 5, -1, 6, 7, -1, -1, 8, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, -1, -1, 2, 12, 13, 14, 9, 10, 11, -1, -1, -1, -1, -1, 0,
];
/// `D_80907144`: Ganondorf's limbs' there.
const D_80907144: [i8; 32] = [-1, -1, 1, -1, 3, 4, 5, -1, 6, 7, 8, -1, -1, -1, -1, -1, -1, -1, -1, 2, 12, 13, 14, 9, 10, 11, -1, -1, -1, -1, 0, 0];

const OVERLAY: &str = "ovl_Boss_Ganon2";
const SEG_PRIM: u8 = 0x0E;
const SEG_ENV: u8 = 0x0F;
const SEG_SETUP: u8 = 0x0B;
const SEG_EYE: u8 = 0x08;
pub(crate) const SEG_SCROLL: u8 = 0x08;
/// `func_8002EABC`'s list.
const SEG_HILITE: u8 = 0x07;

/// `sEyeTextures`: open, half, closed.
const BAKE_BODY: [&str; 3] = ["Boss_Ganon2/ganon_open", "Boss_Ganon2/ganon_half", "Boss_Ganon2/ganon_closed"];
const EYE_TEXTURES: [&str; 3] = ["gGanonEyeOpenTex", "gGanonEyeHalfTex", "gGanonEyeClosedTex"];
const BAKE_DORF_EYES: &str = "Boss_Ganon2/ganondorf_eyes";
const BAKE_LIGHT_ORB: &str = "Boss_Ganon2/light_orb";
const BAKE_SHADOW: &str = "Boss_Ganon2/shadow";
pub const BAKE_TRAIL: &str = "Boss_Ganon2/sword_trail";
const BAKE_TRIFORCE: &str = "Boss_Ganon2/triforce";
const BAKE_LIGHTNING: &str = "Boss_Ganon2/lightning";
const BAKE_FIRE_RING: &str = "Boss_Ganon2/fire_ring";
const BAKE_ZELDA_MAGIC: &str = "Boss_Ganon2/zelda_magic";
pub(crate) const BAKE_SWORD: &str = "Boss_Ganon2/master_sword";
pub(crate) const BAKE_SWORD_SHADOW: &str = "Boss_Ganon2/master_sword_shadow";

/// `gGanonSwordTrailVtx`'s.
pub const TRAIL_VERTICES: usize = 22;
/// How many light orbs are on him, and on the Master Sword.
const ORBS: usize = 15;
const SWORD_ORBS: usize = 11;

/// What the draws make and read of the rest of the game, as `update_drawn` finds it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    /// The form drawn (`unk_337` not 0: Ganon), and whether it's just changed.
    ganon: bool,
    changed: bool,
    /// The joints, as the override left them.
    joints: Vec<[i16; 3]>,
    shadow: Option<DrawImage>,
    /// `func_80904340` draws: its seed.
    lightning: Option<i16>,
    /// The light orbs' rolls, the sword's.
    orbs: Vec<f32>,
    sword_orbs: Vec<f32>,
    /// `player->mf_9E0`.
    player_mf: Mat4,
    zelda: Vec3,
    /// `envCtx.lightBlend`, the setting 1 or 2: the lightning's light.
    light: Option<f32>,
    gameplay_frames: u32,
    trail: bool,
    effects: Vec<BossGanon2Effect>,
}

/// The render state's `values`.
mod v {
    pub const UNK_1B8: usize = 0;
    pub const UNK_1B4: usize = 3;
    pub const UNK_30C: usize = 4;
    pub const UNK_324: usize = 5;
    pub const UNK_224: usize = 6;
    pub const UNK_228: usize = 7;
    pub const UNK_394: usize = 8;
    pub const UNK_37C: usize = 9;
    pub const UNK_380: usize = 10;
    pub const UNK_384: usize = 11;
    pub const UNK_388: usize = 12;
    pub const UNK_38C: usize = 13;
    pub const UNK_32C: usize = 14;
    pub const ZELDA: usize = 15;
    pub const FLOOR: usize = 18;
    /// `player->mf_9E0`, column by column.
    pub const PLAYER_MF: usize = 19;
    /// `unk_234[]`, the light's fifteen.
    pub const PARTS: usize = 35;
    pub const TRAIL: usize = 80;
    pub const LEN: usize = 146;
}

fn vec3(v: &[f32], i: usize) -> Vec3 {
    Vec3::new(v[i], v[i + 1], v[i + 2])
}

/// `(s16)f`, a colour's part.
fn byte(f: f32) -> u8 {
    f as i32 as u8
}

/// `func_808FD080`: the sphere `idx` at `pos`.
fn func_808fd080(idx: usize, collider: &mut ColliderJntSph, pos: Vec3) {
    let d = &mut collider.elements[idx].dim;
    d.world_sphere.center = pos.to_array().map(|c| c as i32 as i16);
    d.world_sphere.radius = (d.model_sphere.radius as f32 * d.scale) as i32 as i16;
}

/// Half of `func_809034E4`: `points` one on, and the curve through them, a step of a 12th of its length
/// at a time, its turns 0x1000 a step at most.
fn trail_curve(points: &mut [Vec3; 4], new: Vec3) -> Vec<Vec3> {
    points.rotate_right(1);
    points[0] = new;
    let angles = |d: Vec3| (atan2_s((sq(d.x) + sq(d.z)).sqrt(), d.y), atan2_s(d.z, d.x));
    let len = |d: Vec3| (sq(d.x) + sq(d.y) + sq(d.z)).sqrt();
    let mut at = points[0];
    let first = points[1] - at;
    let (mut pitch, mut yaw) = angles(first);
    let second = points[2] - points[1];
    let mut total = len(first) + len(second) + len(points[3] - points[2]);
    if total <= 1.0 {
        total = 1.0;
    }
    let step = total * 0.083;
    let mut near = len(first) / 2.0;
    let mut next = 1;
    let mut curve = Vec::new();
    loop {
        let (to_pitch, to_yaw) = angles(points[next] - at);
        approach_s(&mut pitch, to_pitch, 1, 0x1000);
        approach_s(&mut yaw, to_yaw, 1, 0x1000);
        let across = step * cos_s(pitch);
        curve.push(at);
        at.x += across * sin_s(yaw);
        at.y += step * sin_s(pitch);
        at.z += across * cos_s(yaw);
        let left = len(points[next] - at);
        if next < 3 {
            if left <= near {
                near = len(second) / 2.0;
                next += 1;
            }
        } else if left <= step + 1.0 {
            next += 1;
        }
        if curve.len() >= 20 || next >= 4 {
            return curve;
        }
    }
}

impl BossGanon2 {
    /// `BossGanon2_OverrideLimbDraw`: the neck's turn, the tail's. (`joint_table[limb]` is a limb's
    /// angles.)
    fn turned_joints(&self) -> Vec<[i16; 3]> {
        let mut joints = self.skel.joint_table.clone();
        if self.unk_337 == 0 {
            return joints;
        }
        if let Some(j) = joints.get_mut(LIMB_NECK) {
            j[1] = j[1].wrapping_add(self.unk_31a);
            j[2] = j[2].wrapping_add(self.unk_31c);
        }
        for (i, j) in joints.iter_mut().skip(LIMB_TAIL1).take(5).enumerate() {
            j[0] = j[0].wrapping_add(self.unk_348[i].wrapping_add(self.unk_346));
            j[1] = j[1].wrapping_add(self.unk_352[i]);
        }
        joints
    }

    /// The matrix he's drawn with: Ganon's rolled by `unk_394` about his middle.
    fn model(ganon: bool, actor: Mat4, unk_394: f32) -> Mat4 {
        if !ganon {
            return actor;
        }
        let off = Vec3::new(0.0, -4000.0, 4000.0);
        actor * Mat4::from_translation(off) * Mat4::from_rotation_x(unk_394) * Mat4::from_translation(-off)
    }

    /// `BossGanon2_PostLimbDraw2`: Ganondorf's.
    fn place_dorf_parts(&mut self, at: impl Fn(usize, Vec3) -> Vec3, count: usize) {
        for limb in 1..=count.min(D_80907144.len() - 1) {
            if let Ok(i) = usize::try_from(D_80907144[limb]) {
                self.unk_234[i] = at(limb, Vec3::ZERO);
            }
        }
        self.unk_1b8 = at(DORF_LIMB_RIGHT_HAND, Vec3::new(800.0, 420.0, 100.0));
    }

    /// `BossGanon2_PostLimbDraw`: the places the updates and the draws read, his spheres.
    fn place_ganon_parts(&mut self, at: impl Fn(usize, Vec3) -> Vec3, count: usize) {
        for limb in 1..=count.min(D_8090709C.len() - 1) {
            if let Ok(i) = usize::try_from(D_809070CC[limb]) {
                self.unk_234[i] = at(limb, Vec3::ZERO);
            }
            if let Ok(i) = usize::try_from(D_8090709C[limb]) {
                func_808fd080(i, &mut self.unk_424, at(limb, Vec3::ZERO));
            }
        }
        self.unk_1b8 = at(LIMB_NECK, Vec3::ZERO);
        self.unk_1f4 = at(LIMB_LEFT_SHOULDER, Vec3::Y * 2000.0);
        self.unk_1e8 = at(LIMB_RIGHT_SHOULDER, Vec3::Y * 2000.0);
        self.unk_1dc = at(LIMB_LEFT_FOOT, Vec3::ZERO);
        self.unk_1d0 = at(LIMB_RIGHT_FOOT, Vec3::ZERO);
        self.unk_1c4 = at(LIMB_TAIL4, Vec3::ZERO);
        let (sword, i) = match self.unk_312 {
            1 => (LIMB_LEFT_SWORD, 0),
            2 => (LIMB_RIGHT_SWORD, 1),
            _ => return,
        };
        self.unk_218 = at(sword, Vec3::Z * 5000.0);
        func_808fd080(i, &mut self.unk_444, self.unk_218);
        self.unk_200 = at(sword, Vec3::Z * 17000.0);
        self.unk_20c = at(sword, Vec3::Z * 3000.0);
    }

    /// `func_809034E4`: the trail's vertices, a point's and a foot's by turns.
    fn func_809034e4(&mut self) {
        let Some(vertices) = &mut self.trail_vertices else { return };
        for (line, new) in [self.unk_200, self.unk_20c].into_iter().enumerate() {
            let curve = trail_curve(&mut self.trail_points[line], new);
            for (i, p) in curve.iter().rev().take(11).enumerate() {
                vertices[2 * i + line] = Vec3::from_array(p.to_array().map(|c| c as i32 as i16 as f32));
            }
        }
    }

    /// What the draws do to the game, and what they read of it, in the C's order: the parts' places, the
    /// shadow, the lightning's fading, the orbs' rolls, the trail.
    pub(crate) fn update_drawn(&mut self, play: &mut PlayState) {
        let ganon = self.unk_337 != 0;
        self.drawn.changed = ganon != self.drawn.ganon;
        self.drawn.ganon = ganon;
        self.drawn.joints = self.turned_joints();
        if ganon {
            func_808fd080(0, &mut self.unk_444, D_8090717C);
            func_808fd080(1, &mut self.unk_444, D_8090717C);
            self.unk_218 = D_8090717C;
        }
        if let Some(skeleton) = self.skeleton().cloned() {
            let model = Self::model(ganon, actor_draw_matrix(&RenderState::of(&self.actor)), self.unk_394);
            let limbs = limb_matrices(&skeleton, &self.drawn.joints, MtxF::from_mat4(model));
            let at = |limb: usize, p: Vec3| limbs.get(limb - 1).map_or(Vec3::ZERO, |m| m.mult_vec3f(p));
            if ganon {
                self.place_ganon_parts(at, limbs.len());
            } else {
                self.place_dorf_parts(at, limbs.len());
            }
        }
        self.drawn.shadow = ganon.then(|| self.gen_shadow_texture());

        // func_80904340.
        self.drawn.lightning = None;
        if self.unk_330 != 0 || self.unk_328 != 0 {
            if self.unk_330 != 0 {
                self.unk_330 -= 1;
            } else {
                self.unk_328 = (self.unk_328 - 70).max(0);
            }
            approach_f(&mut self.unk_32c, 0.13, 1.0, 0.065);
            self.drawn.lightning = Some(self.unk_340);
        }
        self.drawn.orbs.clear();
        if self.unk_30c > 0.0 {
            self.drawn.orbs.extend((0..ORBS).map(|_| play.rand.centered_float(PI)));
        }
        self.drawn.sword_orbs.clear();
        if self.unk_38c > 0.0 {
            self.drawn.sword_orbs.extend((0..SWORD_ORBS).map(|_| play.rand.zero_float(2.0 * PI)));
        }

        self.drawn.trail = false;
        if self.unk_312 != 0 || self.trail_alpha != 0 {
            // func_80903F38.
            if self.unk_312 != 0 {
                self.func_809034e4();
                self.trail_alpha = 0xFF;
            }
            self.drawn.trail = self.trail_frames >= 4;
            self.drawn_trail_alpha = self.trail_alpha;
            if self.unk_312 == 0 {
                self.trail_alpha = (self.trail_alpha - 40).max(0);
            }
            self.trail_frames = self.trail_frames.wrapping_add(1);
        } else {
            self.trail_points[0][..3].fill(self.unk_200);
            self.trail_points[1][..3].fill(self.unk_20c);
            self.trail_frames = 0;
        }

        self.drawn.player_mf = with_player(play, |p| p.mf_9e0).unwrap_or_default();
        self.drawn.zelda = self.zelda_pos(play);
        let e = &play.env_ctx;
        self.drawn.light = matches!(e.light_setting, 1 | 2).then_some(e.light_blend);
        self.drawn.gameplay_frames = play.gameplay_frames;
        self.drawn.effects.clone_from(&self.effects);
    }

    /// `BossGanon2_GenShadowTexture`.
    fn gen_shadow_texture(&self) -> DrawImage {
        let mut tex = Box::new([0u8; SHADOW_SIZE * SHADOW_SIZE]);
        let mut m = MtxF::IDENTITY;
        m.rotate_x(1.0);
        for i in 0..6 {
            shadow_spots(&mut tex, &m, &self.unk_234, self.actor.world_pos, i as f32 / 5.0, 100.0, 0.2);
        }
        DrawImage { width: SHADOW_SIZE as u32, height: SHADOW_SIZE as u32, rgba: tex.iter().flat_map(|&i| [i; 4]).collect::<Vec<u8>>().into() }
    }

    /// `render_state`.
    pub(crate) fn state_to_draw(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        // From one skeleton to the other: nothing between them.
        r.teleported |= self.drawn.changed;
        let joints = if self.drawn.joints.is_empty() { &self.skel.joint_table } else { &self.drawn.joints };
        r.joints = Some(JointTable { rot: joints.clone(), face: 0 });
        r.values.extend(self.unk_1b8.to_array());
        r.values.extend([self.unk_1b4, self.unk_30c, self.unk_324, self.unk_224, self.unk_228, self.unk_394, self.unk_37c, self.unk_380, self.unk_384, self.unk_388, self.unk_38c, self.unk_32c]);
        r.values.extend(self.drawn.zelda.to_array());
        r.values.push(self.actor.floor_height);
        r.values.extend(self.drawn.player_mf.to_cols_array());
        r.values.extend(self.unk_234[..ORBS].iter().flat_map(|p| p.to_array()));
        r.values.extend(self.trail_vertices.unwrap_or_default().iter().flat_map(|p| p.to_array()));
        r
    }

    /// `BossGanon2_Draw`.
    pub(crate) fn draw_state(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let v = &rs.values[..];
        if v.len() != v::LEN {
            return;
        }
        self.draw_body(rs, out);
        if self.drawn.ganon {
            self.draw_shadow(rs, out);
        }
        self.draw_lightning(v, out);
        let frames = self.drawn.gameplay_frames as i32;
        let t = |timer: i32, n: i32| timer.wrapping_mul(n) as u32;
        let at = Mat4::from_translation;
        let up = |pos: Vec3| replace_rotation(at(pos), view.billboard);
        let rz = Mat4::from_rotation_z;
        let size = |x: f32, y: f32, z: f32| Mat4::from_scale(Vec3::new(x, y, z));

        // func_80904108: the ring of fire.
        if v[v::UNK_324] > 0.0 {
            let seg = gfx_two_tex_scroll(0, frames as u32, 0, 32, 64, 1, t(frames, -2), t(frames, -8), 32, 32);
            let m = at(Vec3::new(-200.0, 1086.0, -200.0)) * size(0.098000005, 0.1, 0.098000005);
            out.xlu.push(tint_cmd(BAKE_FIRE_RING, m, [255, 200, 0, byte(v[v::UNK_324])], [255, 0, 0, 128], &[(SEG_SCROLL, seg)]));
        }
        // func_80904D88: the light on him, Zelda's yellow or the lightning's blue.
        let (prim, env) = if v[v::UNK_380] > 0.0 { ([255, 255, 170, 255], [255, 200, 0, 0]) } else { ([255; 4], [100, 255, 255, 0]) };
        for (i, &roll) in self.drawn.orbs.iter().enumerate() {
            let m = up(vec3(v, v::PARTS + 3 * i)) * Mat4::from_scale(Vec3::splat(v[v::UNK_30C])) * rz(roll);
            out.xlu.push(tint_cmd(BAKE_LIGHT_ORB, m, prim, env, &[]));
        }
        // func_8090464C: the triforce.
        if v[v::UNK_1B4] > 0.0 {
            let m = up(vec3(v, v::UNK_1B8)) * rz(-0.2) * size(0.6, 0.6, 1.0);
            out.xlu.push(tint_cmd(BAKE_TRIFORCE, m, [255, 255, 170, byte(v[v::UNK_1B4])], [255, 200, 0, 128], &[]));
        }
        let zelda = vec3(v, v::ZELDA);
        // func_80905674: her magic.
        if v[v::UNK_380] > 0.0 {
            let n = self.unk_19c as i32;
            let seg = gfx_two_tex_scroll(0, t(n, -8), 0, 32, 64, 1, t(n, -4), t(n, -8), 32, 32);
            let m = at(Vec3::new(zelda.x + 100.0, zelda.y + 35.0 + 7.0, zelda.z - 100.0)) * Mat4::from_rotation_y(-PI / 4.0);
            let m = m * size(0.040000003, 0.040000003, v[v::UNK_380]) * Mat4::from_rotation_x(PI / 2.0);
            out.xlu.push(tint_cmd(BAKE_ZELDA_MAGIC, m, [255, 255, 170, byte(v[v::UNK_37C])], [255, 200, 0, 128], &[(SEG_SCROLL, seg)]));
        }
        // func_80904FC8: the light over her, twice.
        if v[v::UNK_384] > 0.0 {
            let m = up(zelda + Vec3::Y * 80.0) * Mat4::from_scale(Vec3::splat(v[v::UNK_384])) * rz(v[v::UNK_388]);
            for m in [m, m * rz(v[v::UNK_388] * -2.0)] {
                out.xlu.push(tint_cmd(BAKE_LIGHT_ORB, m, [255, 255, 255, 200], [255, 200, 0, 0], &[]));
            }
        }
        // func_8090523C: the Master Sword's.
        let mf = Mat4::from_cols_slice(&v[v::PLAYER_MF..v::PLAYER_MF + 16]);
        for (i, &roll) in self.drawn.sword_orbs.iter().enumerate() {
            let m = replace_rotation(mf * at(Vec3::new((i as f32 * 250.0) + 900.0, 350.0, 0.0)), view.billboard);
            let f = if i < 7 { 1.0 } else { 1.0 - ((i as f32 - 7.0) * 0.2333333) };
            out.xlu.push(tint_cmd(BAKE_LIGHT_ORB, m * size(200.0 * f, 200.0 * f, 1.0) * rz(roll), [255, 255, 255, byte(v[v::UNK_38C])], [0, 255, 255, 0], &[]));
        }
        if self.drawn.trail {
            self.draw_trail(v, t(frames, 18), out);
        }
        draw_effects(&self.drawn.effects, self.drawn.light, self.drawn.gameplay_frames, out);
    }

    /// The skeleton, Ganondorf's or Ganon's.
    fn draw_body(&self, rs: &RenderState, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeletons[self.drawn.ganon as usize], &rs.joints) else { return };
        let v = &rs.values[..];
        let transform = Self::model(self.drawn.ganon, actor_draw_matrix(rs), v[v::UNK_394]);
        let mut bones = skeleton.pose(joints);
        if !self.drawn.ganon {
            if let Some(&jewel) = bones.get(DORF_LIMB_JEWEL - 1) {
                out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(BAKE_DORF_EYES)), transform * jewel));
            }
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_GANONDORF)), transform, bones, params: DrawParams::default() });
            return;
        }
        for (limb, size) in [(LIMB_LEFT_SWORD, v::UNK_224), (LIMB_RIGHT_SWORD, v::UNK_224), (LIMB_LEFT_HORN, v::UNK_228), (LIMB_RIGHT_HORN, v::UNK_228)] {
            if let Some(b) = bones.get_mut(limb - 1) {
                *b *= Mat4::from_scale(Vec3::splat(v[size]));
            }
        }
        // The tail's colour.
        let hit = self.unk_342 & 1 != 0;
        let c = byte(self.unk_1b0);
        let mut cmd = tint_cmd(BAKE_BODY[self.unk_310 as usize % 3], transform, [255; 4], if hit { [255, 0, 0, 255] } else { [c, c, c, 255] }, &[]);
        cmd.bones = bones;
        cmd.params.fog = hit.then(|| gfx_set_fog(0xFF, 0, 0, 0xFF, 0x384, 0x44B));
        out.opa.push(cmd);
    }

    /// `BossGanon2_DrawShadowTexture`.
    fn draw_shadow(&self, rs: &RenderState, out: &mut DrawOut) {
        let Some(image) = &self.drawn.shadow else { return };
        let alpha = self.drawn.light.map_or(120, |blend| (blend * 180.0) as i32 as i16 + 30);
        let m = Mat4::from_translation(Vec3::new(rs.pos.x, rs.values[v::FLOOR], rs.pos.z - 20.0)) * Mat4::from_scale(Vec3::new(1.65, 1.0, 1.65));
        let mut cmd = prim_cmd(BAKE_SHADOW, m, [0, 0, 0, alpha as u8]);
        cmd.params.texture_images = vec![SourceImage { source: (SEG_EYE as u32) << 24, image: image.clone() }];
        out.opa.push(cmd);
    }

    /// `func_80904340`: five bolts round the arena.
    fn draw_lightning(&self, v: &[f32], out: &mut DrawOut) {
        let Some(seed) = self.drawn.lightning else { return };
        let seed = seed as i32;
        let mut rand = DrawRand::seeded3([seed + 1, 0x71AC - seed, 0x263A]);
        let first = rand.zero_one() * PI;
        for i in 0..5 {
            let angle = (i as f32 * (2.0 * PI / 5.0)) + first;
            let (sin, cos) = (5000.0 * angle.sin(), 5000.0 * angle.cos());
            let m = Mat4::from_translation(Vec3::new(-200.0 + sin, 4786.0, -200.0 + cos)) * Mat4::from_scale(Vec3::splat(v[v::UNK_32C]));
            let mut m = m * Mat4::from_rotation_y(angle) * Mat4::from_rotation_z((rand.zero_one() - 0.5) * 100.0 * 0.01);
            if rand.zero_one() < 0.5 {
                m *= Mat4::from_rotation_y(PI);
            }
            out.xlu.push(prim_cmd(BAKE_LIGHTNING, m, [255, 255, 255, self.unk_328 as u8]));
        }
    }

    /// `func_80903F38`'s draw.
    fn draw_trail(&self, v: &[f32], x: u32, out: &mut DrawOut) {
        let Some(file) = &self.trail_file else { return };
        let seg = gfx_two_tex_scroll(0, 0, 0, 32, 32, 1, x, 0, 32, 32);
        let mut cmd = tint_cmd(BAKE_TRAIL, Mat4::IDENTITY, [255, 255, 255, self.drawn_trail_alpha as u8], [0; 4], &[(SEG_SCROLL, seg)]);
        cmd.bones = file.iter().enumerate().map(|(i, &p)| Mat4::from_translation(vec3(v, v::TRAIL + 3 * i) - p)).collect();
        out.xlu.push(cmd);
    }
}

/// Him, and everything about him.
pub(crate) fn bakes() -> Vec<MeshBake> {
    let prim = || (SEG_PRIM, BakeSegment::DynamicColor { env: false, prim: true });
    let env = || (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false });
    let scroll = |(w1, h1): (i32, i32), (w2, h2): (i32, i32)| (SEG_SCROLL, BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, w1, h1, 1, 0, 0, w2, h2)));
    let own = |s: &str| (OVERLAY.to_string(), s.to_string());
    let bake = |name: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>, body: BakeBody| MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude, body };
    let tinted = |name: &str, segs: Vec<(u8, BakeSegment)>, dls: &[&str]| {
        bake(name, [prim(), env()].into_iter().chain(segs).collect(), vec![SEG_PRIM, SEG_ENV], BakeBody::DLists(dls.iter().map(|s| own(s)).collect()))
    };
    let mut v = vec![
        tinted(BAKE_LIGHT_ORB, vec![], &["gGanonLightOrbMaterialDL", "gGanonLightOrbModelDL"]),
        tinted(BAKE_TRIFORCE, vec![], &["gGanonTriforceDL"]),
        tinted(BAKE_LIGHTNING, vec![], &["gGanonLightningDL"]),
        tinted(BAKE_FIRE_RING, vec![scroll((32, 64), (32, 32))], &["gGanonFireRingDL"]),
        tinted(BAKE_ZELDA_MAGIC, vec![scroll((32, 64), (32, 32))], &["gGanonZeldaMagicDL"]),
        tinted(BAKE_SWORD_SHADOW, vec![], &["gGanonMasterSwordShadowDL"]),
        tinted(
            BAKE_TRAIL,
            vec![
                scroll((32, 32), (32, 32)),
                (0, BakeSegment::BonedVertices { file: OVERLAY.into(), symbol: "gGanonSwordTrailVtx".into(), bones: (0..TRAIL_VERTICES as u16).collect() }),
            ],
            &["gGanonSwordTrailDL"],
        ),
    ];
    for (name, eye) in BAKE_BODY.into_iter().zip(EYE_TEXTURES) {
        let eye = (SEG_EYE, BakeSegment::Texture { file: OBJECT.into(), symbol: eye.into() });
        v.push(bake(name, vec![env(), eye], vec![SEG_ENV], BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: vec![] }));
    }
    let empty = |seg: u8| (seg, BakeSegment::Texture { file: OBJECT_DORF.into(), symbol: "gGanondorfEmptyEyeTex".into() });
    v.push(MeshBake { object: OBJECT_DORF.into(), ..bake(BAKE_DORF_EYES, vec![empty(8), empty(9)], vec![], BakeBody::DLists(vec![(OBJECT_DORF.into(), "gGanondorfEyesDL".into())])) });
    // The thrown sword: func_8002EABC's highlight, and its texture's scroll.
    let mut hilite = Dl::default();
    hilite.set_tile_size(1, 0, 0, (16 - 1) * 4, (16 - 1) * 4);
    hilite.end();
    let segs = vec![(SEG_HILITE, BakeSegment::Commands(hilite.0)), (SEG_SCROLL, BakeSegment::Dynamic(gfx_tex_scroll(0, 0, 32, 32)))];
    v.push(bake(BAKE_SWORD, segs, vec![], BakeBody::DLists(vec![own("gGanonMasterSwordDL")])));
    // gGanonShadowMaterialDL, gDPLoadTextureBlock of the frame's picture, gGanonShadowModelDL.
    let mut black = Dl::default();
    black.env_color([0; 4]);
    black.end();
    let mut load = Dl::default();
    let clamp = G_TX_NOMIRROR | G_TX_CLAMP;
    load.load_texture_block((SEG_EYE as u32) << 24, G_IM_FMT_I, G_IM_SIZ_8B, 64, 64, 0, clamp, clamp, 6, 6, G_TX_NOLOD, G_TX_NOLOD);
    load.end();
    let segs = vec![(SEG_EYE, BakeSegment::Bytes(vec![0; SHADOW_SIZE * SHADOW_SIZE])), prim(), (SEG_ENV, BakeSegment::Commands(black.0)), (SEG_SETUP, BakeSegment::Commands(load.0))];
    let body = vec![own("gGanonShadowMaterialDL"), (SEGMENT_CALL.to_string(), format!("{SEG_SETUP:x}")), own("gGanonShadowModelDL")];
    v.push(bake(BAKE_SHADOW, segs, vec![SEG_PRIM, SEG_ENV], BakeBody::DLists(body)));
    v
}
