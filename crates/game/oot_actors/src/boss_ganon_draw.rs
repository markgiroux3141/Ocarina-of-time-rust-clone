//! `Boss_Ganon`'s draws (`BossGanon_Draw`, `BossGanon_LightBall_Draw`, `func_808E229C`,
//! `func_808E324C`): Ganondorf, the sparks on him or on Link, the ball in his hand, the big magic
//! gathering, the triforce, the vortex, his shadow; the balls; and what those draws do to the game
//! (`update_drawn`). The overlay's notes are in `boss_ganon`.
//!
//! His shadow is a picture drawn every frame (`BossGanon_GenShadowTexture`): a spot of one of four
//! sizes for each part of his body and five on the way to the next, and one for each joint of his cape
//! (a smaller one where it's torn), as the light falls.

use std::f32::consts::PI;

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SourceImage};
use glam::{Mat4, Vec3};
use oot_game::draw::replace_rotation;
use oot_game::gbi::*;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::sys_matrix::MtxF;

use crate::boss_fd::{add_rot, limb_matrices, rad_to_angle};
use crate::boss_ganon::*;
use crate::boss_ganon_effects::{draw_effects, effect_words};
use crate::boss_mo_effects::DrawRand;
use crate::boss_tw::{binang_to_rad_alt, with_player};
use crate::boss_tw_draw::{Tint, cmd};
use crate::en_fhg::hit_fog;
use crate::en_ganon_mant::MantStrand;
use crate::player::{BODYPART_L_HAND, BODYPART_MAX};

/// `GanondorfLimb` (`z_boss_ganon.h`), 1 to 25.
const LIMB_TORSO: usize = 2;
const LIMB_LEFT_UPPER_ARM: usize = 4;
const LIMB_LEFT_HAND: usize = 6;
const LIMB_RIGHT_UPPER_ARM: usize = 8;
const LIMB_RIGHT_HAND: usize = 10;
const LIMB_JEWEL: usize = 11;
const LIMB_PELVIS: usize = 19;
const LIMB_LEFT_THIGH: usize = 20;
const LIMB_LEFT_SHIN: usize = 21;
const LIMB_LEFT_FOOT: usize = 22;
const LIMB_RIGHT_THIGH: usize = 23;
const LIMB_RIGHT_SHIN: usize = 24;
const LIMB_RIGHT_FOOT: usize = 25;

/// `bodyPartLimbMap`: a limb's place in `unk_2EC` (-1 none).
const BODY_PART_LIMB_MAP: [i8; 30] = [-1, -1, 1, -1, 3, 4, 5, -1, 6, 7, 8, -1, -1, -1, -1, -1, -1, -1, -1, 2, 12, 13, 14, 9, 10, 11, -1, -1, -1, -1];

const SEG_PRIM: u8 = 0x0E;
const SEG_ENV: u8 = 0x0F;
/// The streaks' matrices (`gSPSegment(POLY_XLU_DISP++, 0x0D, mtx)`), the first's load, and the
/// shadow's texture.
const SEG_MATRICES: u8 = 0x0D;
const SEG_SETUP: u8 = 0x07;
const SEG_TEX: u8 = 0x08;

/// `gGanondorfLightBallMaterialDL`, `gGanondorfSquareDL`.
pub(crate) const BAKE_SQUARE: &str = "Boss_Ganon/square";
pub(crate) const BAKE_WINDOW_SHARD: &str = "Boss_Ganon/window_shard";
pub(crate) const BAKE_SHOCK: &str = "Boss_Ganon/shock";
pub(crate) const BAKE_IMPACT_DARK: &str = "Boss_Ganon/impact_dark";
pub(crate) const BAKE_IMPACT_LIGHT: &str = "Boss_Ganon/impact_light";
pub(crate) const BAKE_SHOCKWAVE: &str = "Boss_Ganon/shockwave";
pub(crate) const BAKE_DOT: &str = "Boss_Ganon/dot";
pub(crate) const BAKE_GANONDORF: &str = "Boss_Ganon/ganondorf";
const BAKE_BODY: [&str; 2] = [BAKE_GANONDORF, "Boss_Ganon/ganondorf_open_hand"];
const BAKE_EYES: &str = "Boss_Ganon/eyes";
const BAKE_LIGHT_CORE: &str = "Boss_Ganon/light_core";
const BAKE_SHOCK_GLOW: &str = "Boss_Ganon/shock_glow";
const BAKE_LIGHT_FLECKS: &str = "Boss_Ganon/light_flecks";
const BAKE_BG_CIRCLE: &str = "Boss_Ganon/big_magic_circle";
const BAKE_LIGHT_RAY: &str = "Boss_Ganon/light_ray";
const BAKE_TRIFORCE: &str = "Boss_Ganon/triforce";
const BAKE_VORTEX: &str = "Boss_Ganon/vortex";
const BAKE_SHADOW: &str = "Boss_Ganon/shadow";
const BAKE_STREAKS: &str = "Boss_Ganon/light_streaks";

/// `sLightningTextures[timer]`.
pub(crate) fn lightning_bake(timer: usize) -> String {
    format!("Boss_Ganon/lightning{timer}")
}

/// A draw with its prim colour.
pub(crate) fn prim_cmd(bake: &str, transform: Mat4, prim: [u8; 4]) -> DrawCmd {
    cmd(bake, transform, Tint::prim(prim), &[])
}

/// A draw with its prim and env colours and its segments' scrolls.
pub(crate) fn tint_cmd(bake: &str, transform: Mat4, prim: [u8; 4], env: [u8; 4], segs: &[(u8, Vec<(u32, u32)>)]) -> DrawCmd {
    cmd(bake, transform, Tint { prim, env: Some(env) }, segs)
}

/// `(s8)f`, an alpha.
fn alpha(f: f32) -> u8 {
    f as i32 as u8
}

/// The shadow's side, and its texels.
pub const SHADOW_SIZE: usize = 64;
pub type ShadowTex = [u8; SHADOW_SIZE * SHADOW_SIZE];

/// What the draws make and read of the rest of the game, as `update_drawn` finds it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    /// His joints, his legs swayed.
    joints: Vec<[i16; 3]>,
    /// The sparks: where each is, its scale and its roll.
    sparks: Vec<(Vec3, f32, f32)>,
    /// His particles.
    effects: Vec<u32>,
    shadow: Option<DrawImage>,
    /// The big magic's own roll.
    roll: f32,
}

/// The render state's flags.
mod flag {
    /// `unk_1A6 & 2`: red.
    pub const HIT: u32 = 1;
    /// `useOpenHand`.
    pub const OPEN_HAND: u32 = 2;
    /// The sparks: `shockGlow`, on him.
    pub const GLOW: u32 = 4;
    /// `csState == 21`: the vortex on Link.
    pub const VORTEX_ON_LINK: u32 = 8;
    /// `csState >= 100`: the tower's floor.
    pub const TOWER: u32 = 0x10;
}

/// Ganondorf's `values`.
mod v {
    pub const HAND: usize = 0;
    pub const BIG_MAGIC: usize = 3;
    pub const HAND_SCALE: usize = 6;
    /// `unk_284`, `unk_288`, `unk_28C`, `unk_290`, `unk_2D0`.
    pub const UNK_284: usize = 7;
    pub const TRIFORCE: usize = 12;
    /// `fwork[]`, all.
    pub const FWORK: usize = 15;
    /// `unk_294[]`.
    pub const RAYS: usize = 25;
    /// The sparks, four each.
    pub const SPARKS: usize = 40;
}
/// Ganondorf's `switches` before the sparks' rolls: the flags, `unk_1A2`, `unk_1AA`, `unk_1AC`,
/// `triforceType`, `unk_258`, the yaw to Link, how many sparks.
const HEADER: usize = 8;

/// A trail's length: the light arrow's light's, the big magic's.
const ENERGY_TRAIL: usize = 10;
const STREAKS: usize = 12;

fn vec3(v: &[f32], i: usize) -> Vec3 {
    Vec3::new(v[i], v[i + 1], v[i + 2])
}

/// `func_808E0254`: a spot for each part of his body, `t` of the way to the next. `Boss_Ganon2`'s
/// (`func_80906538`) is the same `lift` higher and at another `scale`.
pub(crate) fn shadow_spots(tex: &mut ShadowTex, m: &MtxF, parts: &[Vec3], pos: Vec3, t: f32, lift: f32, scale: f32) {
    // D_808E4DF4, D_808E4E00, D_808E4E10, D_808E4E20: half a spot's width, row by row.
    const SPOT_3: [i16; 6] = [1, 2, 3, 3, 2, 1];
    const SPOT_0: [i16; 7] = [2, 3, 4, 4, 4, 3, 2];
    const SPOT_1: [i16; 8] = [2, 3, 4, 4, 4, 4, 3, 2];
    const SPOT_2: [i16; 12] = [2, 4, 5, 5, 6, 6, 6, 6, 5, 5, 4, 2];
    // D_808E4E38 (the next part), D_808E4E58 (the spot).
    const NEXT: [i16; 15] = [1, -1, 1, 1, 3, 4, 1, 6, 7, 2, 9, 10, 2, 12, 13];
    const SPOTS: [u8; 15] = [3, 2, 2, 1, 3, 3, 1, 3, 3, 1, 0, 3, 1, 0, 3];
    for i in 0..15 {
        let mut p = parts[i];
        if t > 0.0 {
            if NEXT[i] < 0 {
                continue;
            }
            p += (parts[NEXT[i] as usize] - p) * t;
        }
        let at = Vec3::new(p.x - pos.x, (p.y - pos.y) + 76.0 + 30.0 + 30.0 + lift, p.z - pos.z);
        let at = m.mult_vec3f(at) * scale;
        let base_x = (at.x + 32.0) as i32 as i16;
        let base_y = (at.y as i32 as i16).wrapping_mul(64);
        // The two bigger ones are even, the others a texel short on the right.
        let (rows, add_y, short): (&[i16], i16, i16) = match SPOTS[i] {
            2 => (&SPOT_2, -0x180, 0),
            1 => (&SPOT_1, -0x100, 0),
            0 => (&SPOT_0, -0xC0, 1),
            _ => (&SPOT_3, -0x80, 1),
        };
        for (y, &w) in rows.iter().enumerate() {
            fill(tex, base_x, base_y, add_y + y as i16 * 0x40, -w..w - short);
        }
    }
}

/// A row of a spot: 255.
fn fill(tex: &mut ShadowTex, base_x: i16, base_y: i16, add_y: i16, xs: std::ops::Range<i16>) {
    for x in xs {
        let index = base_x.wrapping_add(x).wrapping_add(base_y).wrapping_add(add_y);
        if (0..0x1000).contains(&index) {
            tex[index as usize] = 255;
        }
    }
}

/// `BossGanon_GenShadowTexture`.
pub fn gen_shadow_texture(parts: &[Vec3; 18], pos: Vec3, strands: &[MantStrand]) -> Box<ShadowTex> {
    let mut tex = Box::new([0u8; SHADOW_SIZE * SHADOW_SIZE]);
    let mut m = MtxF::IDENTITY;
    m.rotate_x(1.0);
    for i in 0..=5 {
        shadow_spots(&mut tex, &m, parts, pos, i as f32 / 5.0, 0.0, 0.4);
    }
    for s in strands {
        for (joint, &torn) in s.joints.iter().zip(&s.torn) {
            let at = Vec3::new(joint.x - pos.x, (joint.y - pos.y) + 76.0 + 100.0 + 30.0, joint.z - pos.z);
            let at = m.mult_vec3f(at) * 0.28;
            let base_x = (at.x + 32.0) as i32 as i16;
            let base_y = (at.y as i32 as i16).wrapping_mul(0x40);
            for add_y in [-0x40, 0, 0x40] {
                fill(&mut tex, base_x, base_y, add_y, if torn { -1..2 } else { -3..4 });
            }
        }
    }
    tex
}

impl BossGanon {
    /// `BossGanon_OverrideLimbDraw`: the legs by `legRot`. (`joint_table[limb]` is a limb's angles.)
    fn swayed_joints(&self) -> Vec<[i16; 3]> {
        let mut joints = self.skel.joint_table.clone();
        let r = self.leg_rot;
        for (limb, side) in [(LIMB_LEFT_THIGH, r.x + r.z), (LIMB_LEFT_FOOT, r.x + r.z), (LIMB_RIGHT_THIGH, r.x - r.z), (LIMB_RIGHT_FOOT, r.x - r.z)] {
            add_rot(&mut joints[limb][1], side);
            add_rot(&mut joints[limb][2], r.y);
        }
        if r.y > 0.0 {
            for limb in [LIMB_LEFT_SHIN, LIMB_RIGHT_SHIN] {
                add_rot(&mut joints[limb][2], r.y);
            }
        }
        joints
    }

    /// `BossGanon_PostLimbDraw`: the places the updates, the cape and the draws read.
    fn place_parts(&mut self) {
        let Some(skeleton) = self.skeleton.clone() else { return };
        let model = MtxF::from_mat4(actor_draw_matrix(&RenderState::of(&self.actor)));
        let limbs = limb_matrices(&skeleton, &self.drawn.joints, model);
        let at = |limb: usize, x: f32, y: f32, z: f32| limbs.get(limb - 1).map_or(Vec3::ZERO, |m| m.mult_vec3f(Vec3::new(x, y, z)));
        for limb in 1..=limbs.len().min(LIMB_RIGHT_FOOT) {
            if BODY_PART_LIMB_MAP[limb] >= 0 {
                self.unk_2ec[BODY_PART_LIMB_MAP[limb] as usize] = at(limb, 0.0, 0.0, 0.0);
            }
        }
        self.unk_1fc = at(LIMB_TORSO, 0.0, 0.0, 0.0);
        self.actor.focus_pos = at(LIMB_PELVIS, 0.0, 0.0, 0.0);
        self.unk_208 = at(LIMB_JEWEL, 0.0, 0.0, 0.0);
        self.unk_238 = at(LIMB_LEFT_HAND, 0.0, 0.0, 0.0);
        self.unk_22c = at(LIMB_RIGHT_HAND, 0.0, 0.0, 0.0);
        if self.unk_25c == 0 {
            self.unk_260 = at(LIMB_RIGHT_HAND, 1300.0, 0.0, 0.0);
        }
        self.unk_25c = 0;
        if self.triforce_type == TRIFORCE_DORF {
            self.triforce_pos = at(LIMB_RIGHT_HAND, 600.0, 420.0, 100.0);
        }
        // The cape's points on his arms: off them on the organ (1) and as he stands (2).
        let (left, right) = match self.unk_198 {
            1 => ([-800.0, -100.0, 400.0], [-800.0, -100.0, -400.0]),
            2 => ([-800.0, 200.0, 400.0], [-800.0, 300.0, -400.0]),
            _ => ([-500.0, 200.0, -300.0], [-500.0, 200.0, 300.0]),
        };
        self.unk_220 = at(LIMB_LEFT_UPPER_ARM, left[0], left[1], left[2]);
        self.unk_214 = at(LIMB_RIGHT_UPPER_ARM, right[0], right[1], right[2]);
        self.unk_2ec[0] = self.unk_2ec[1] + Vec3::new(0.0, 30.0, 0.0);
    }

    /// What the draws do to the game, and what they read of it: `BossGanon_Draw`'s places, the cape's
    /// points, the sparks' rolls, the shadow; `func_808E324C`'s roll.
    pub(crate) fn update_drawn(&mut self, play: &mut PlayState) {
        match self.role {
            Role::Dorf => {}
            Role::BigMagic => {
                self.drawn.roll = play.rand.centered_float(PI);
                return;
            }
            _ => return,
        }
        self.drawn.joints = self.swayed_joints();
        self.place_parts();
        self.drawn.effects = effect_words(&st(play).effects).collect();
        let pos = self.actor.world_pos;
        let (forearms, shoulders) = ((self.unk_214, self.unk_220), (self.unk_22c, self.unk_238));
        cape(play, |c| {
            c.actor.world_pos = pos;
            (c.right_forearm_pos, c.left_forearm_pos) = forearms;
            (c.right_shoulder_pos, c.left_shoulder_pos) = shoulders;
        });
        let link = with_player(play, |p| p.body_parts_pos).unwrap_or([Vec3::ZERO; BODYPART_MAX]);
        self.roll_sparks(play, &link);
        self.place_triforce(play, &link);
        let mut tex = None;
        cape(play, |c| tex = Some(gen_shadow_texture(&self.unk_2ec, pos, &c.strands)));
        self.drawn.shadow = tex.map(|t| DrawImage { width: SHADOW_SIZE as u32, height: SHADOW_SIZE as u32, rgba: t.iter().flat_map(|&i| [i; 4]).collect::<Vec<u8>>().into() });
    }

    /// `BossGanon_DrawShock`'s random rolls: on Link's 18 parts, or on his own 14.
    fn roll_sparks(&mut self, play: &mut PlayState, link: &[Vec3; BODYPART_MAX]) {
        self.drawn.sparks.clear();
        if self.unk_2e8 != 0 {
            for (&p, &scale) in link.iter().zip(&self.unk_49c) {
                self.drawn.sparks.push((p, scale, play.rand.centered_float(PI)));
            }
        } else if self.unk_2e6 != 0 {
            for i in 1..15 {
                let roll = if self.shock_glow { 0.0 } else { play.rand.centered_float(PI) };
                self.drawn.sparks.push((self.unk_2ec[i], self.unk_49c[i], roll));
            }
        }
    }

    /// `BossGanon_DrawTriforce`'s place, on Link's hand or Zelda's.
    fn place_triforce(&mut self, play: &mut PlayState, link: &[Vec3; BODYPART_MAX]) {
        if self.fwork[TRIFORCE_PRIM_A] <= 0.0 {
            return;
        }
        match self.triforce_type {
            TRIFORCE_PLAYER => self.triforce_pos = link[BODYPART_L_HAND] + Vec3::new(-0.6, 3.0, -2.0),
            TRIFORCE_ZELDA => self.triforce_pos = crate::boss_ganon_cs::zelda_unk_31c(play) + Vec3::new(0.0, 1.8, 4.0),
            _ => {}
        }
    }

    /// `render_state`.
    pub(crate) fn state_to_draw(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        let word = |t: i16| t as i32 as u32;
        // Ganondorf's trail: this frame's place and those before.
        let trail = |n: usize| (0..n).map(move |i| (self.unk_1a6 as usize + 15 - i) % 15);
        match self.role {
            Role::Dorf => {
                let glow = self.shock_glow && self.unk_2e8 == 0;
                let flags = [
                    (self.unk_1a6 & 2 != 0, flag::HIT),
                    (self.use_open_hand, flag::OPEN_HAND),
                    (glow, flag::GLOW),
                    (self.cs_state == 21, flag::VORTEX_ON_LINK),
                    (self.cs_state >= 100, flag::TOWER),
                ];
                let joints = if self.drawn.joints.is_empty() { &self.skel.joint_table } else { &self.drawn.joints };
                r.joints = Some(JointTable { rot: joints.clone(), face: 0 });
                r.values.extend(self.unk_260.to_array());
                r.values.extend(self.unk_278.to_array());
                r.values.extend([self.hand_light_ball_scale, self.unk_284, self.unk_288, self.unk_28c, self.unk_290, self.unk_2d0]);
                r.values.extend(self.triforce_pos.to_array());
                r.values.extend(self.fwork);
                r.values.extend(self.unk_294);
                r.values.extend(self.drawn.sparks.iter().flat_map(|&(p, scale, _)| [p.x, p.y, p.z, scale]));
                r.switches = vec![
                    flags.iter().filter(|f| f.0).map(|f| f.1).sum(),
                    word(self.unk_1a2),
                    word(self.unk_1aa),
                    word(self.unk_1ac),
                    word(self.triforce_type),
                    self.unk_258.to_bits(),
                    word(self.actor.yaw_towards_player),
                    self.drawn.sparks.len() as u32,
                ];
                r.switches.extend(self.drawn.sparks.iter().map(|s| s.2.to_bits()));
                r.switches.extend(&self.drawn.effects);
            }
            Role::LightBall => {
                r.values = vec![self.fwork[FWORK_1], self.actor.floor_height];
                r.switches = vec![word(self.unk_1a2), word(self.unk_1a8), self.fwork[FWORK_0].to_bits(), word(self.actor.shape_rot.z)];
            }
            Role::LightEnergy => {
                r.values = trail(ENERGY_TRAIL).flat_map(|k| self.unk_2ec[k].to_array()).collect();
                r.switches = vec![word(self.actor.shape_rot.z)];
            }
            Role::BigMagic => {
                r.values = vec![self.fwork[FWORK_1]];
                r.values.extend(trail(STREAKS).flat_map(|k| self.unk_2ec[k].to_array()));
                r.angles = trail(STREAKS).flat_map(|k| [self.unk_3c4[k].x, self.unk_3c4[k].y]).map(rad_to_angle).collect();
                r.switches = vec![self.drawn.roll.to_bits()];
            }
        }
        r
    }

    /// `draw`.
    pub(crate) fn draw_state(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let (v, sw) = (rs.values.len(), rs.switches.len());
        match self.role {
            Role::Dorf if v >= v::SPARKS && sw >= HEADER => self.draw_dorf(rs, view, out),
            Role::LightBall if v == 2 && sw == 4 => draw_light_ball(rs, view, out),
            Role::LightEnergy if v == 3 * ENERGY_TRAIL && sw == 1 => draw_light_energy(rs, view, out),
            Role::BigMagic if v == 1 + 3 * STREAKS && rs.angles.len() == 2 * STREAKS && sw == 1 => draw_big_magic(rs, view, out),
            _ => {}
        }
    }

    /// `BossGanon_Draw`.
    fn draw_dorf(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        let (v, sw) = (&rs.values[..], &rs.switches[..]);
        let flags = sw[0];
        let timer = sw[1] as i32;
        let transform = actor_draw_matrix(rs);
        let bones = skeleton.pose(joints);
        if let Some(&jewel) = bones.get(LIMB_JEWEL - 1) {
            out.xlu.push(prim_cmd(BAKE_EYES, transform * jewel, [255; 4]));
        }
        let fog = (flags & flag::HIT != 0).then(hit_fog);
        let body = BAKE_BODY[(flags & flag::OPEN_HAND != 0) as usize];
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(body)), transform, bones, params: DrawParams { fog, ..Default::default() } });

        let sparks = sw[7] as usize;
        let rolls = &sw[HEADER..(HEADER + sparks).min(sw.len())];
        draw_effects(&sw[HEADER + rolls.len()..], vec3(v, v::HAND), view, out);
        for (i, (&roll, p)) in rolls.iter().zip(v[v::SPARKS..].chunks_exact(4)).enumerate() {
            let m = replace_rotation(Mat4::from_translation(vec3(p, 0)), view.billboard) * Mat4::from_scale(Vec3::splat(p[3]));
            out.xlu.push(if flags & flag::GLOW != 0 {
                // The parts from 1 on.
                let seg = gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, ((timer + i as i32 + 1) * -15) as u32, 32, 64);
                tint_cmd(BAKE_SHOCK_GLOW, m, [200, 255, 170, 255], [255, 255, 0, 128], &[(8, seg)])
            } else {
                tint_cmd(BAKE_SQUARE, m * Mat4::from_rotation_z(f32::from_bits(roll)), [255; 4], [255, 255, 0, 0], &[])
            });
        }
        draw_hand_light_ball(v, timer, f32::from_bits(sw[5]), view, out);
        draw_big_magic_charge(v, sw, view, out);
        draw_triforce(v, sw[4] as i32 as i16, view, out);
        draw_dark_vortex(v, timer, flags & flag::VORTEX_ON_LINK != 0, out);
        self.draw_shadow(rs.pos, flags & flag::TOWER != 0, out);
    }

    /// `BossGanon_DrawShadowTexture`.
    fn draw_shadow(&self, pos: Vec3, tower: bool, out: &mut DrawOut) {
        let Some(image) = &self.drawn.shadow else { return };
        let at = if tower {
            Vec3::new(pos.x, 4102.0, pos.z - 20.0)
        } else {
            Vec3::new(pos.x, 0.0, pos.z + ((((pos.y - 10.0) + 70.0) * -5.0) / 10.0) + 10.0)
        };
        let transform = Mat4::from_translation(at) * Mat4::from_scale(Vec3::new(0.950_000_05, 1.0, 0.950_000_05));
        let texture_images = vec![SourceImage { source: (SEG_TEX as u32) << 24, image: image.clone() }];
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_SHADOW)), transform, bones: Vec::new(), params: DrawParams { texture_images, ..Default::default() } });
    }
}

/// `BossGanon_DrawHandLightBall`: the ball, and its light on the floor.
fn draw_hand_light_ball(v: &[f32], timer: i32, roll: f32, view: &ViewInfo, out: &mut DrawOut) {
    let scale = v[v::HAND_SCALE];
    if scale <= 0.0 {
        return;
    }
    let hand = vec3(v, v::HAND);
    let odd = timer % 2 != 0;
    let env = if odd { [255, 255, 0, 0] } else { [100, 255, 0, 0] };
    let m = replace_rotation(Mat4::from_translation(hand), view.billboard) * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_rotation_z(roll);
    out.xlu.push(tint_cmd(BAKE_SQUARE, m, [255; 4], env, &[]));
    let m = Mat4::from_translation(hand.with_y(0.0)) * Mat4::from_scale(Vec3::new(scale * 0.75, 1.0, scale * 0.75));
    out.xlu.push(tint_cmd(BAKE_LIGHT_CORE, m, [255, 255, 155, if odd { 100 } else { 80 }], env, &[]));
}

/// `BossGanon_DrawBigMagicCharge`: the flecks drawn in, the circle, the dot, the ball, its rays.
fn draw_big_magic_charge(v: &[f32], sw: &[u32], view: &ViewInfo, out: &mut DrawOut) {
    let [unk_284, unk_288, unk_28c, unk_290, unk_2d0] = std::array::from_fn(|i| v[v::UNK_284 + i]);
    if unk_284 <= 0.0 {
        return;
    }
    let at = Mat4::from_translation(vec3(v, v::BIG_MAGIC));
    let up = |scale: f32| replace_rotation(at, view.billboard) * Mat4::from_scale(Vec3::splat(scale));
    let timer = sw[1] as i32;
    let t = |n: i32| (timer * n) as u32;
    let a = alpha(unk_288);
    let env = [200, 255, 0, 128];
    let seg = gfx_two_tex_scroll(0, t(-2), 0, 0x40, 0x40, 1, 0, t(0xA), 0x40, 0x40);
    out.xlu.push(tint_cmd(BAKE_LIGHT_FLECKS, up(unk_28c), [255, 255, 170, alpha(unk_290)], env, &[(8, seg)]));
    let seg = gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, 0, t(-4), 0x20, 0x20);
    out.xlu.push(tint_cmd(BAKE_BG_CIRCLE, up(unk_284), [255, 0, 100, a], env, &[(9, seg)]));
    let seg = gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, t(2), t(-0x14), 0x40, 0x40);
    out.xlu.push(tint_cmd(BAKE_DOT, up(unk_284), [150, 170, 0, a], env, &[(0xA, seg)]));
    let turn = (timer as f32 * 10.0) / 1000.0;
    out.xlu.push(tint_cmd(BAKE_SQUARE, up(unk_2d0) * Mat4::from_rotation_z(turn), [255; 4], [255, 255, 100, 0], &[]));

    let mut rand = DrawRand::seeded(sw[2] as i32 + 1);
    let base = at * Mat4::from_rotation_y(turn);
    let yaw = binang_to_rad_alt(sw[6] as i32 as i16);
    for &ray in v[v::RAYS..].iter().take((sw[3] as usize).min(15)) {
        let xz = (rand.zero_one() - 0.5) * PI * 1.5;
        let x = (rand.zero_one() - 0.5) * PI;
        let m = base * Mat4::from_rotation_y(xz + yaw) * Mat4::from_rotation_x(x) * Mat4::from_rotation_z(xz) * Mat4::from_translation(Vec3::new(0.0, 0.0, 50.0));
        out.xlu.push(tint_cmd(BAKE_LIGHT_RAY, m * Mat4::from_scale(Vec3::new(4.0, 4.0, 1.0)), [255, 255, 255, alpha(ray)], [200, 255, 0, 0], &[]));
    }
}

/// `BossGanon_DrawTriforce`: on Link's hand, Zelda's or his.
fn draw_triforce(v: &[f32], whose: i16, view: &ViewInfo, out: &mut DrawOut) {
    let f = |i: usize| v[v::FWORK + i];
    if f(TRIFORCE_PRIM_A) <= 0.0 {
        return;
    }
    let at = Mat4::from_translation(vec3(v, v::TRIFORCE));
    let m = match whose {
        TRIFORCE_PLAYER => at * Mat4::from_rotation_x(-1.4) * Mat4::from_rotation_z(4.0),
        TRIFORCE_ZELDA => at * Mat4::from_rotation_y(1.5) * Mat4::from_rotation_x(1.1) * Mat4::from_rotation_z(-0.999_999_94),
        _ => replace_rotation(at, view.billboard),
    };
    let scale = f(TRIFORCE_SCALE);
    let prim = [255, 255, f(TRIFORCE_PRIM_B) as i32 as u8, alpha(f(TRIFORCE_PRIM_A))];
    out.xlu.push(tint_cmd(BAKE_TRIFORCE, m * Mat4::from_scale(Vec3::new(scale, scale, 1.0)), prim, [255, f(TRIFORCE_ENV_G) as i32 as u8, 0, 128], &[]));
}

/// `BossGanon_DrawDarkVortex`: behind him, then on Link.
fn draw_dark_vortex(v: &[f32], timer: i32, on_link: bool, out: &mut DrawOut) {
    let a = v[v::FWORK + VORTEX_ALPHA];
    if a <= 0.0 {
        return;
    }
    let t = |n: i32| (timer * n) as u32;
    let seg = gfx_two_tex_scroll(0, t(-8), 0, 0x20, 0x40, 1, t(-4), t(-8), 0x20, 0x20);
    let m = if on_link {
        Mat4::from_translation(Vec3::new(-50.0, 50.0, -150.0)) * Mat4::from_rotation_y(PI / 10.0)
    } else {
        Mat4::from_translation(Vec3::new(0.0, 105.0, -400.0))
    };
    let m = m * Mat4::from_rotation_x(PI / 2.0) * Mat4::from_scale(Vec3::splat(v[v::FWORK + VORTEX_SCALE]));
    out.xlu.push(tint_cmd(BAKE_VORTEX, m, [100, 0, 200, alpha(a)], [130, 0, 0, 128], &[(8, seg)]));
}

/// `BossGanon_LightBall_Draw`: its light on the floor, then the ball, or the burst's eight planes; the
/// flash is the light alone.
fn draw_light_ball(rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
    let (a, floor) = (rs.values[0], rs.values[1]);
    let (timer, kind) = (rs.switches[0] as i32, rs.switches[1]);
    let env = [255, 255, 0, 0];
    let core = Mat4::from_translation(rs.pos.with_y(floor)) * Mat4::from_scale(Vec3::new(rs.scale.x * 0.75, 1.0, rs.scale.z * 0.75));
    out.xlu.push(tint_cmd(BAKE_LIGHT_CORE, core, [255, 255, 155, alpha(a * if timer % 2 != 0 { 0.4 } else { 0.35 })], env, &[]));
    let model = actor_draw_matrix(rs);
    let prim = [255, 255, 255, alpha(a)];
    match kind {
        1 => {
            let roll = Mat4::from_rotation_z(f32::from_bits(rs.switches[2]));
            for i in 0..8 {
                out.xlu.push(tint_cmd(BAKE_SQUARE, model * Mat4::from_rotation_y(i as f32 * (PI / 8.0)) * roll, prim, env, &[]));
            }
        }
        0 => {
            let roll = (rs.switches[3] as i32 as f32 / 0x8000 as f32) * 3.1416;
            out.xlu.push(tint_cmd(BAKE_SQUARE, replace_rotation(model, view.billboard) * Mat4::from_rotation_z(roll), prim, env, &[]));
        }
        _ => {}
    }
}

/// `func_808E229C`: ten of the ball, smaller and smaller behind.
fn draw_light_energy(rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
    let roll = binang_to_rad_alt(rs.switches[0] as i32 as i16);
    for i in (0..ENERGY_TRAIL).rev() {
        let pos = vec3(&rs.values, 3 * i);
        // 5000 up: not come to it yet, or gone into him (and not on the way there between two frames).
        if pos.y > 1000.0 {
            continue;
        }
        let n = i as f32;
        let m = replace_rotation(Mat4::from_translation(pos) * Mat4::from_scale(rs.scale * (1.0 - n * 0.070_000_01)), view.billboard);
        out.xlu.push(tint_cmd(BAKE_SQUARE, m * Mat4::from_rotation_z(((2.0 * (n * PI)) / 10.0) + roll), [255; 4], [255, 255, 0, 0], &[]));
    }
}

/// `func_808E324C`: a streak through its last twelve places, and the ball.
fn draw_big_magic(rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
    let bones = (0..STREAKS)
        .map(|i| {
            let r = eng_math::binang_to_rad;
            let (x, y) = (r(rs.angles[2 * i]), r(rs.angles[2 * i + 1]));
            Mat4::from_translation(vec3(&rs.values, 1 + 3 * i)) * Mat4::from_rotation_y(y) * Mat4::from_rotation_x(-x) * Mat4::from_scale(rs.scale) * Mat4::from_rotation_y(PI / 2.0)
        })
        .collect();
    let (prim, env) = ([255, 255, 255, alpha(rs.values[0])], [150, 255, 0, 128]);
    let mut streaks = tint_cmd(BAKE_STREAKS, Mat4::IDENTITY, prim, env, &[]);
    streaks.bones = bones;
    out.xlu.push(streaks);
    let m = replace_rotation(Mat4::from_translation(rs.pos), view.billboard) * Mat4::from_scale(Vec3::splat(10.0));
    out.xlu.push(tint_cmd(BAKE_SQUARE, m * Mat4::from_rotation_z(f32::from_bits(rs.switches[0])), prim, env, &[]));
}

/// The scrolled tiles' sizes.
const SQUARE: (i32, i32) = (0x20, 0x20);
const TALL: (i32, i32) = (0x20, 0x40);
const WIDE: (i32, i32) = (0x40, 0x20);
const BIG: (i32, i32) = (0x40, 0x40);

/// Him, and everything about him.
pub(crate) fn bakes() -> Vec<MeshBake> {
    let prim_lod = |lod: u32| (SEG_PRIM, BakeSegment::Dynamic(vec![(0xFA00_0000 | lod, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    let env = || (SEG_ENV, BakeSegment::Dynamic(vec![(0xFB00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    let two = |s: u8, (w1, h1): (i32, i32), (w2, h2): (i32, i32)| (s, BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, w1, h1, 1, 0, 0, w2, h2)));
    let own = |s: &str| (OVERLAY.to_string(), s.to_string());
    let tinted = |name: &str, segs: Vec<(u8, BakeSegment)>, dls: &[&str]| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: [prim_lod(0), env()].into_iter().chain(segs).collect(),
        prelude: vec![SEG_PRIM, SEG_ENV],
        body: BakeBody::DLists(dls.iter().map(|s| own(s)).collect()),
    };
    let mut v = vec![
        tinted(BAKE_SQUARE, vec![], &["gGanondorfLightBallMaterialDL", "gGanondorfSquareDL"]),
        tinted(BAKE_LIGHT_CORE, vec![], &["gGanondorfLightCoreDL"]),
        tinted(BAKE_SHOCK, vec![], &["gGanondorfShockDL"]),
        tinted(BAKE_LIGHT_RAY, vec![], &["gGanondorfLightRayTriDL"]),
        tinted(BAKE_TRIFORCE, vec![], &["gGanondorfTriforceDL"]),
        tinted(BAKE_SHOCK_GLOW, vec![two(8, TALL, TALL)], &["gGanondorfShockGlowDL"]),
        tinted(BAKE_IMPACT_DARK, vec![two(8, TALL, SQUARE)], &["gGanondorfImpactDarkDL"]),
        tinted(BAKE_IMPACT_LIGHT, vec![two(8, TALL, SQUARE)], &["gGanondorfImpactLightDL"]),
        tinted(BAKE_SHOCKWAVE, vec![two(8, WIDE, WIDE)], &["gGanondorfShockwaveDL"]),
        tinted(BAKE_VORTEX, vec![two(8, TALL, SQUARE)], &["gGanondorfVortexDL"]),
        tinted(BAKE_LIGHT_FLECKS, vec![two(8, BIG, BIG)], &["gGanondorfLightFlecksDL"]),
        tinted(BAKE_BG_CIRCLE, vec![two(9, SQUARE, SQUARE)], &["gGanondorfBigMagicBGCircleDL"]),
        tinted(BAKE_DOT, vec![two(0xA, SQUARE, BIG)], &["gGanondorfDotDL"]),
        MeshBake {
            name: BAKE_WINDOW_SHARD.into(),
            object: OBJECT.into(),
            segments: vec![prim_lod(0)],
            prelude: vec![SEG_PRIM],
            body: BakeBody::DLists(vec![own("gGanondorfWindowShardMaterialDL"), own("gGanondorfWindowShardModelDL")]),
        },
        MeshBake {
            name: BAKE_EYES.into(),
            object: OBJECT.into(),
            segments: vec![(8, BakeSegment::Texture { file: OBJECT.into(), symbol: "gGanondorfNormalEyeTex".into() })],
            prelude: vec![],
            body: BakeBody::DLists(vec![(OBJECT.into(), "gGanondorfEyesDL".into())]),
        },
    ];
    for i in 0..13usize {
        // sLightningTextures: the first twice.
        let tex = BakeSegment::Texture { file: OVERLAY.into(), symbol: format!("gGanondorfLightning{}Tex", i.max(1)) };
        v.push(tinted(&lightning_bake(i), vec![(8, tex)], &["gGanondorfLightningDL"]));
    }
    for (name, open) in BAKE_BODY.into_iter().zip([false, true]) {
        let limbs = if open { vec![LimbOverride { limb: (LIMB_RIGHT_HAND - 1) as u8, file: OBJECT.into(), symbol: "gGanondorfRightHandOpenDL".into() }] } else { vec![] };
        v.push(MeshBake { name: name.into(), object: OBJECT.into(), segments: vec![], prelude: vec![], body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs } });
    }
    // gGanondorfShadowSetupDL, gDPLoadTextureBlock of the frame's picture, gGanondorfShadowModelDL.
    let mut colors = Dl::default();
    colors.prim_color([0, 0, 0, 50]);
    colors.env_color([0, 0, 0, 0]);
    colors.end();
    let mut load = Dl::default();
    let clamp = G_TX_NOMIRROR | G_TX_CLAMP;
    load.load_texture_block((SEG_TEX as u32) << 24, G_IM_FMT_I, G_IM_SIZ_8B, 64, 64, 0, clamp, clamp, 6, 6, G_TX_NOLOD, G_TX_NOLOD);
    load.end();
    let call = |s: u8| (SEGMENT_CALL.to_string(), format!("{s:x}"));
    v.push(MeshBake {
        name: BAKE_SHADOW.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_TEX, BakeSegment::Bytes(vec![0; SHADOW_SIZE * SHADOW_SIZE])), (SEG_PRIM, BakeSegment::Commands(colors.0)), (SEG_SETUP, BakeSegment::Commands(load.0))],
        prelude: vec![SEG_PRIM],
        body: BakeBody::DLists(vec![own("gGanondorfShadowSetupDL"), call(SEG_SETUP), own("gGanondorfShadowModelDL")]),
    });
    // sBigMagicLightStreakDLists: the first under the draw's own gSPMatrix, the others load theirs.
    let first = BakeSegment::Commands(vec![(0xDA38_0003, (SEG_MATRICES as u32) << 24), (0xDF00_0000, 0)]);
    v.push(MeshBake {
        name: BAKE_STREAKS.into(),
        object: OBJECT.into(),
        segments: vec![prim_lod(0x80), env(), (SEG_MATRICES, BakeSegment::Matrices((0..STREAKS as u16).collect())), (SEG_SETUP, first)],
        prelude: vec![SEG_PRIM, SEG_ENV],
        body: BakeBody::DLists(std::iter::once(call(SEG_SETUP)).chain((1..=STREAKS).rev().map(|i| own(&format!("gGanondorfLightStreak{i}DL")))).collect()),
    });
    v
}
