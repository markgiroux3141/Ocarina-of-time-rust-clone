//! The fishing pond's draws (`ovl_Fishing/z_fishing.c`: `Fishing_DrawOwner`, `Fishing_DrawFish` and what
//! they call).
//!
//! `draw_update` does what the C's draws do to its state, once a game frame (the rod, the line, the hooks,
//! the fish's mouths, the music's delay), and packs the result: a matrix for each of the scenery, the small
//! fish, the rod's, the lure's and the line's pieces in `RenderState::values`, which are blended, always in
//! the same places; what's shown, and the particles, in `switches`.

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use oot_game::audio::{NA_BGM_KAKARIKO_ADULT, NA_BGM_KAKARIKO_KID};
use oot_game::draw::replace_rotation;
use oot_game::gbi::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{LimbDraw, draw_opa_pose};
use oot_game::sys_matrix::MtxF;
use std::f32::consts::PI;

use crate::boss_fd::limb_matrices;
use crate::fishing::*;
use crate::fishing_effects::*;
use crate::fishing_lure::*;
use crate::fishing_props::*;

/// A matrix's place in `values`: three rows of four.
const M: usize = 12;
/// Where each group starts in `values`, counted in matrices.
const PROPS: usize = 0;
const GROUP: usize = PROPS + POND_PROP_COUNT;
const ROD: usize = GROUP + GROUP_FISH_COUNT;
const LURE: usize = ROD + 22;
const LURE_HOOKS: [usize; 2] = [LURE + 1, LURE + 2];
const LURE_HAT: usize = LURE + 3;
const LINE: usize = LURE + 4;
/// The one straight line of a fish on: the last place, no length of the line's own.
const LINE_STRAIGHT: usize = LINE_SEG_COUNT - 1;
/// The sinking lure's two sets of places (floats, after the matrices).
const SINK: usize = (LINE + LINE_SEG_COUNT) * M;
const VALUES: usize = SINK + 2 * SINKING_LURE_SEG_COUNT * 3;

/// `switches`' words.
const W_FLAGS: usize = 0;
const W_EYE: usize = 1;
const W_HAIR: usize = 2;
const W_FRAMES: usize = 3;
const W_LINE_START: usize = 4;
const W_LINE_END: usize = 5;
const W_SINK_INDEX: usize = 6;
const W_PROPS: usize = 7;
const W_GROUP: usize = W_PROPS + POND_PROP_COUNT.div_ceil(32);
const W_FX: usize = W_GROUP + GROUP_FISH_COUNT.div_ceil(32);

/// `W_FLAGS`' bits.
const F_OWNER: u32 = 1 << 0;
const F_ROD: u32 = 1 << 1;
const F_LURE: u32 = 1 << 2;
const F_LURE_HAT: u32 = 1 << 3;
/// The sinking lure's first set, and in the opaque pass; the second's two follow.
const F_SINK: u32 = 1 << 4;
const F_SINK_OPA: u32 = 1 << 5;

/// A particle's words: its kind; its alpha, timer and slot, and its flip; its place, its scale, its turn.
const FX_LEN: usize = 9;
const FX_FLIP: u32 = 1 << 31;

/// `sSinkingLureSizes`.
#[rustfmt::skip]
const SINKING_LURE_SIZES: [f32; SINKING_LURE_SEG_COUNT] = [
    1.0, 1.5, 1.8, 2.0, 1.8, 1.6, 1.4, 1.2, 1.0, 1.0,
    0.9, 0.85, 0.8, 0.7, 0.8, 1.0, 1.2, 1.1, 1.0, 0.8,
];

/// The owner's draw, packed.
#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    values: Vec<f32>,
    switches: Vec<u32>,
}

impl Drawn {
    fn set(&mut self, slot: usize, m: &MtxF) {
        let m = m.to_mat4().transpose();
        for (r, row) in [m.x_axis, m.y_axis, m.z_axis].into_iter().enumerate() {
            self.values[slot * M + r * 4..][..4].copy_from_slice(&row.to_array());
        }
    }
}

/// The matrix at `slot`.
fn matrix(values: &[f32], slot: usize) -> Mat4 {
    let v = &values[slot * M..][..M];
    Mat4::from_cols_array(&[v[0], v[4], v[8], 0.0, v[1], v[5], v[9], 0.0, v[2], v[6], v[10], 0.0, v[3], v[7], v[11], 1.0])
}

fn at(pos: Vec3) -> MtxF {
    let mut m = MtxF::IDENTITY;
    m.translate(pos.x, pos.y, pos.z);
    m
}

/// `Fishing_DrawPondProps`' matrix.
fn prop_matrix(p: &FishingProp) -> MtxF {
    let mut m = at(p.pos);
    let s = p.scale;
    match p.ty {
        FS_PROP_REED => {
            m.scale(s, s, s);
            m.rotate_y(p.rot_y);
            m.rotate_x(p.rot_x);
            m.rotate_y(p.reed_angle);
        }
        FS_PROP_WOOD_POST => m.scale(s, s, s),
        FS_PROP_LILY_PAD => {
            m.scale(s, 1.0, s);
            m.rotate_y(binang_to_rad(p.lily_pad_angle));
            m.translate(0.0, 0.0, 20.0);
            m.rotate_y(p.rot_y);
        }
        _ => {
            m.scale(s, s, s);
            m.rotate_y(p.rot_y);
        }
    }
    m
}

/// The fish's matrix (`Fishing_DrawFish`), by its place, its turn (y, x, z, then
/// `fishLimb23RotYDelta`) and its scale.
fn fish_matrix(pos: Vec3, angles: [i16; 4], scale: Vec3, loach: bool) -> MtxF {
    let mut m = at(pos);
    m.rotate_y(binang_to_rad(angles[0]));
    m.rotate_x(binang_to_rad(angles[1]));
    m.rotate_z(binang_to_rad(angles[2]));
    m.scale(scale.x, scale.y, scale.z);
    if !loach {
        m.rotate_y(binang_to_rad(angles[3]) - (PI / 2.0));
        m.translate(0.0, 0.0, angles[3] as f32 * 10.0 * 0.01);
    } else {
        m.translate(0.0, 0.0, 3000.0);
        m.rotate_y(binang_to_rad(angles[3]));
        m.translate(0.0, 0.0, -3000.0);
        m.rotate_y(-(PI / 2.0));
    }
    m
}

impl Fishing {
    /// The skeleton's joints as the draw's override leaves them (`Fishing_OwnerOverrideLimbDraw`,
    /// `Fishing_FishOverrideLimbDraw`, `Fishing_LoachOverrideLimbDraw`).
    fn joints(&self) -> Vec<[i16; 3]> {
        let mut j = self.skel.joint_table.clone();
        let mut add = |limb: usize, axis: usize, v: i16| {
            if let Some(r) = j.get_mut(limb) {
                r[axis] = r[axis].wrapping_add(v);
            }
        };
        match self.model() {
            Model::Owner => add(8, 0, self.unk_164.wrapping_neg()),
            Model::Fish => {
                add(0xD, 2, self.fish_limb_d_rot_z_delta.wrapping_sub(11000).wrapping_neg());
                add(2, 1, self.fish_limb23_rot_y_delta);
                add(3, 1, self.fish_limb23_rot_y_delta);
                add(4, 1, self.fish_limb4_rot_y_delta);
                add(0xE, 1, self.fish_limb_ef_rot_y_delta.wrapping_neg());
                add(0xF, 1, self.fish_limb_ef_rot_y_delta);
                add(8, 1, self.fish_limb89_rot_y_delta);
                add(9, 1, self.fish_limb89_rot_y_delta.wrapping_neg());
            }
            Model::Loach => {
                for (i, r) in self.loach_rot_y_delta.into_iter().enumerate() {
                    add(3 + i, 1, r);
                }
            }
        }
        j
    }

    fn fish_angles(&self) -> [i16; 4] {
        let r = self.actor.shape_rot;
        [r.y.wrapping_add(self.unk_162), r.x.wrapping_add(self.unk_160), r.z.wrapping_add(self.unk_164), self.fish_limb23_rot_y_delta]
    }

    /// Where `offset` on `limb` (the C's number) is, under `model`.
    fn limb_point(&self, play: &PlayState, model: MtxF, limb: usize, offset: Vec3) -> Option<Vec3> {
        let skeleton = play.assets.as_ref()?.skeleton(OBJECT, self.model().names().0).ok()?;
        limb_matrices(&skeleton, &self.joints(), model).get(limb - 1).map(|m| m.mult_vec3f(offset))
    }

    /// `Fishing_FishPostLimbDraw`, `Fishing_LoachPostLimbDraw`: the mouth.
    pub(crate) fn draw_update_fish(&mut self, s: &Statics, play: &PlayState) {
        let model = fish_matrix(self.actor.world_pos, self.fish_angles(), self.actor.scale, self.is_loach);
        // sLoachMouthOffset is (500, 500, 0).
        let (limb, offset) = if self.is_loach { (0xB, Vec3::new(500.0, 500.0, 0.0)) } else { (0xD, s.fish_mouth_offset) };
        if let Some(p) = self.limb_point(play, model, limb, offset) {
            self.fish_mouth_pos = p;
        }
    }

    /// `Fishing_DrawOwner`, all but the lists.
    pub(crate) fn draw_update_owner(&mut self, s: &mut Statics, play: &mut PlayState) {
        let mut d = std::mem::take(&mut self.drawn);
        d.values.resize(VALUES, 0.0);
        d.switches.clear();
        d.switches.resize(W_FX, 0);
        let p = self.actor.projected_pos;
        if p.z < 1500.0 && p.x.abs() < 100.0 + p.z {
            d.switches[W_FLAGS] |= F_OWNER;
            let r = self.actor.shape_rot;
            let pos = self.actor.world_pos;
            let mut m = MtxF::set_translate_rotate_yxz(pos.x, pos.y, pos.z, [r.x, r.y, r.z]);
            m.scale(self.actor.scale.x, self.actor.scale.y, self.actor.scale.z);
            if let Some(p) = self.limb_point(play, m, 8, Vec3::ZERO) {
                s.owner_head_pos = p;
            }
        }
        d.switches[W_EYE] = self.unk_160 as u32;
        d.switches[W_HAIR] = s.owner_hair as u32;
        d.switches[W_FRAMES] = play.gameplay_frames;
        // Fishing_DrawPondProps.
        for (i, prop) in s.pond_props.iter().enumerate().filter(|(_, p)| p.ty != FS_PROP_NONE && p.should_draw) {
            d.set(PROPS + i, &prop_matrix(prop));
            d.switches[W_PROPS + i / 32] |= 1 << (i % 32);
        }
        // Fishing_DrawEffects.
        for (i, e) in s.effects.iter().enumerate().filter(|(_, e)| e.ty != FS_EFF_NONE) {
            let mut word = (e.alpha as u8 as u32) | ((e.timer as u32) << 8) | ((i as u32) << 16);
            if e.ty == FS_EFF_RAIN_SPLASH && i >= 30 && play.rand.zero_one() >= 0.5 {
                word |= FX_FLIP;
            }
            let rot = if e.ty == FS_EFF_OWNER_HAT { Vec3::from(s.eff_owners_hat_rot.map(binang_to_rad)) } else { e.rot };
            d.switches.extend([e.ty as u32, word]);
            d.switches.extend([e.pos.x, e.pos.y, e.pos.z, e.scale, rot.x, rot.y, rot.z].map(f32::to_bits));
        }
        // Fishing_DrawGroupFishes.
        let scale = if s.adult { 0.00475 } else { 0.003325 };
        for (i, fish) in s.group_fishes.iter().enumerate().filter(|(_, f)| f.there && f.should_draw) {
            let mut m = at(fish.pos);
            m.rotate_y(binang_to_rad(fish.unk_3e));
            m.rotate_x(-binang_to_rad(fish.unk_3c));
            m.scale(scale * fish.scale_x, scale, scale);
            d.set(GROUP + i, &m);
            d.switches[W_GROUP + i / 32] |= 1 << (i % 32);
        }
        if s.fishing_music_delay != 0 {
            s.fishing_music_delay -= 1;
            if s.fishing_music_delay == 0 {
                // (Asked for twice.)
                for _ in 0..2 {
                    play_bgm(play, 0, if s.adult { NA_BGM_KAKARIKO_ADULT } else { NA_BGM_KAKARIKO_KID });
                }
            }
        }
        if s.fishing_playing_state != 0 && s.is_rod_visible {
            for (i, m) in update_rod(s, play).iter().enumerate() {
                d.set(ROD + i, m);
            }
            d.switches[W_FLAGS] |= F_ROD;
            update_line_pos(s);
            update_line(s, water_surface_y(play));
            draw_update_lure_and_line(s, play, &mut d);
            s.stick_adj_x_prev = play.input.rel.stick_x as i16;
            s.stick_adj_y_prev = play.input.rel.stick_y as i16;
        }
        s.is_rod_visible = true;
        if s.fishing_playing_state != 0 && s.lure_equipped == FS_LURE_SINKING {
            draw_update_sinking_lure(s, play, &mut d, 1);
        }
        d.switches[W_SINK_INDEX] = s.sinking_lure_segment_index as u32;
        self.drawn = d;
    }

    pub(crate) fn pack(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(JointTable { rot: self.joints(), face: 0 });
        if self.is_owner() {
            rs.values = self.drawn.values.clone();
            rs.switches = self.drawn.switches.clone();
        } else {
            rs.angles = self.fish_angles().to_vec();
            rs.switches = vec![self.is_loach as u32];
        }
        rs
    }

    /// `Fishing_DrawFish`'s lists.
    pub(crate) fn draw_fish(&self, rs: &RenderState, play: &PlayState, out: &mut DrawOut) {
        let (Some(joints), &[y, x, z, limb23]) = (&rs.joints, &rs.angles[..]) else { return };
        let loach = rs.switches.first() == Some(&1);
        let (model, bake) = if loach { (Model::Loach, BAKE_LOACH) } else { (Model::Fish, BAKE_FISH) };
        let m = fish_matrix(rs.pos, [y, x, z, limb23], rs.scale, loach).to_mat4();
        if let Some(bones) = pose(play, model, &joints.rot) {
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: m, bones, params: Default::default() });
        }
    }

    /// `Fishing_DrawOwner`'s lists.
    pub(crate) fn draw_owner(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let (w, v) = (&rs.switches, &rs.values);
        if w.len() < W_FX || v.len() < VALUES {
            return;
        }
        let flags = w[W_FLAGS];
        if flags & F_OWNER != 0
            && let Some(joints) = &rs.joints
            && let Some(bones) = pose(play, Model::Owner, &joints.rot)
        {
            let m = actor_draw_matrix(rs);
            let head = bones.get(7).copied();
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_OWNER[(w[W_EYE] as usize).min(2)])), transform: m, bones, params: Default::default() });
            let hair = match w[W_HAIR] as u8 {
                FS_OWNER_CAPPED => Some(BAKE_HAT),
                FS_OWNER_HAIR => Some(BAKE_HAIR),
                _ => None,
            };
            if let Some((bake, head)) = hair.zip(head) {
                out.opa.push(plain(bake, m * head));
            }
        }
        draw_pond_props(w, v, out);
        draw_effects(&w[W_FX..], view, out);
        for i in (0..GROUP_FISH_COUNT).filter(|i| w[W_GROUP + i / 32] >> (i % 32) & 1 != 0) {
            out.opa.push(plain(BAKE_GROUP_FISH, matrix(v, GROUP + i)));
        }
        // Fishing_DrawStreamSplash.
        let frames = w[W_FRAMES];
        let scroll = gfx_two_tex_scroll(0, frames, frames.wrapping_mul(8), 32, 64, 1, frames.wrapping_mul(2).wrapping_neg(), 0, 16, 16);
        out.xlu.push(scrolled(BAKE_STREAM_SPLASH, Mat4::from_translation(Vec3::new(670.0, -24.0, -600.0)) * Mat4::from_scale(Vec3::new(0.02, 1.0, 0.02)), 9, &scroll, None));
        if flags & F_ROD != 0 {
            draw_rod_and_line(w, v, view, out);
        }
        // The aquarium.
        let m = Mat4::from_translation(Vec3::new(130.0, 40.0, 1300.0)) * Mat4::from_scale(Vec3::new(0.08, 0.12, 0.14));
        out.opa.push(plain(BAKE_AQUARIUM_BOTTOM, m));
        out.xlu.push(plain(BAKE_AQUARIUM_CONTAINER, m));
        draw_sinking_lure(w, v, 1, view, out);
    }
}

/// The skeleton's bones.
fn pose(play: &PlayState, model: Model, joints: &[[i16; 3]]) -> Option<Vec<Mat4>> {
    let skeleton = play.assets.as_ref()?.skeleton(OBJECT, model.names().0).ok()?;
    Some(draw_opa_pose(&skeleton, joints, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |_, _| {}))
}

/// `Fishing_DrawLureAndLine`, all but the lists.
fn draw_update_lure_and_line(s: &mut Statics, play: &PlayState, d: &mut Drawn) {
    if s.sinking_lure_found {
        let pos = s.lure_pos;
        s.lure_pos = s.sinking_lure_base_pos;
        draw_update_sinking_lure(s, play, d, 0);
        s.lure_pos = pos;
    }
    place_lure(s, play);
    if s.lure_equipped != FS_LURE_SINKING {
        let mut m = at(s.lure_pos);
        m.rotate_y(s.lure_rot.y + s.lure1_rotate);
        m.rotate_x(s.lure_rot.x);
        m.scale(0.0039999997, 0.0039999997, 0.0039999997);
        m.translate(0.0, 0.0, s.lure_pos_z_offset);
        m.rotate_z(PI / 2.0);
        m.rotate_y(PI / 2.0);
        d.set(LURE, &m);
        d.switches[W_FLAGS] |= F_LURE;
        s.lure_draw_pos = m.mult_vec3f(Vec3::new(-850.0, 0.0, 0.0));
        for (i, hook) in [Vec3::new(500.0, 0.0, -300.0), Vec3::new(2100.0, 0.0, -50.0)].into_iter().enumerate() {
            let (hook, hat) = update_lure_hook(s, play, m.mult_vec3f(hook), i);
            d.set(LURE_HOOKS[i], &hook);
            if let Some(hat) = hat {
                d.set(LURE_HAT, &hat);
                d.switches[W_FLAGS] |= F_LURE_HAT;
            }
        }
    }
    let scale = s.fishing_line_scale;
    if s.rod_cast_state == 4 && (s.line_hooked || s.lure_equipped != FS_LURE_SINKING) {
        d.set(LINE + LINE_STRAIGHT, &straight_line(s.rod_tip_pos, s.lure_pos, scale));
        (d.switches[W_LINE_START], d.switches[W_LINE_END]) = (LINE_STRAIGHT as u32, LINE_STRAIGHT as u32 + 1);
        return;
    }
    let spooled = (s.rod_line_spooled as i32).clamp(0, LINE_SEG_COUNT as i32 - 1) as usize;
    let mut end = LINE_SEG_COUNT - 1;
    for i in 0..LINE_SEG_COUNT - 1 {
        let from = s.reel_line_pos[i];
        if i == LINE_SEG_COUNT - 3 && i >= spooled && s.lure_equipped == FS_LURE_STOCK && s.rod_cast_state == 3 {
            // The last to the float itself.
            d.set(LINE + i, &straight_line(from, s.lure_draw_pos, scale));
            end = i + 1;
            break;
        }
        // (Those on the reel are at the rod's tip, for the next to come off it to be blended from.)
        d.set(LINE + i, &line_matrix(from, s.reel_line_rot[i].y, s.reel_line_rot[i].x, scale, 0.005));
    }
    (d.switches[W_LINE_START], d.switches[W_LINE_END]) = (spooled as u32, end as u32);
}

/// `Fishing_DrawSinkingLure`, all but the lists: `set` 0 the one just found, 1 the one on the line.
fn draw_update_sinking_lure(s: &mut Statics, play: &PlayState, d: &mut Drawn, set: usize) {
    update_sinking_lure(s, play);
    for (i, p) in s.sinking_lure_pos.iter().enumerate() {
        d.values[SINK + (set * SINKING_LURE_SEG_COUNT + i) * 3..][..3].copy_from_slice(&p.to_array());
    }
    d.switches[W_FLAGS] |= F_SINK << (set * 2);
    if s.lure_pos.y < water_surface_y(play) {
        d.switches[W_FLAGS] |= F_SINK_OPA << (set * 2);
    }
}

fn draw_pond_props(w: &[u32], v: &[f32], out: &mut DrawOut) {
    for (ty, bake, xlu) in [(FS_PROP_REED, BAKE_REED, true), (FS_PROP_WOOD_POST, BAKE_WOOD_POST, false), (FS_PROP_LILY_PAD, BAKE_LILY_PAD, true), (FS_PROP_ROCK, BAKE_ROCK, false)] {
        for (i, _) in POND_PROP_INITS.iter().enumerate().filter(|(i, p)| p.0 == ty && w[W_PROPS + i / 32] >> (i % 32) & 1 != 0) {
            let list = if xlu { &mut out.xlu } else { &mut out.opa };
            list.push(plain(bake, matrix(v, PROPS + i)));
        }
    }
}

/// `Fishing_DrawEffects`' lists.
fn draw_effects(words: &[u32], view: &ViewInfo, out: &mut DrawOut) {
    let kinds = [FS_EFF_RIPPLE, FS_EFF_DUST_SPLASH, FS_EFF_WATER_DUST, FS_EFF_BUBBLE, FS_EFF_RAIN_DROP, FS_EFF_RAIN_RIPPLE, FS_EFF_RAIN_SPLASH, FS_EFF_OWNER_HAT];
    for ty in kinds {
        let slots = match ty {
            FS_EFF_RAIN_DROP | FS_EFF_RAIN_RIPPLE | FS_EFF_RAIN_SPLASH => 30..FISHING_EFFECT_COUNT as u32,
            FS_EFF_OWNER_HAT => 0..1,
            _ => 0..100,
        };
        for e in words.chunks_exact(FX_LEN).filter(|e| e[0] == ty as u32) {
            let slot = e[1] >> 16 & 0x7FFF;
            if !slots.contains(&slot) {
                continue;
            }
            let (alpha, timer) = (e[1] as u8, e[1] >> 8 & 0xFF);
            let f = |i: usize| f32::from_bits(e[i]);
            let (scale, rot) = (f(5), Vec3::new(f(6), f(7), f(8)));
            let m = Mat4::from_translation(Vec3::new(f(2), f(3), f(4)));
            let flat = m * Mat4::from_scale(Vec3::new(scale, 1.0, scale));
            let up = replace_rotation(m, view.billboard);
            let size = Mat4::from_scale(Vec3::new(scale, scale, 1.0));
            match ty {
                FS_EFF_RIPPLE => out.xlu.push(tinted(BAKE_RIPPLE, flat, [255, 255, 255, alpha])),
                FS_EFF_DUST_SPLASH => out.xlu.push(tinted(BAKE_DUST_SPLASH, up * size, [180, 180, 180, alpha])),
                FS_EFF_WATER_DUST => {
                    let t = timer + slot * 3;
                    let scroll = gfx_two_tex_scroll(0, t, t * 5, 32, 64, 1, 0, 0, 32, 32);
                    out.opa.push(scrolled(BAKE_WATER_DUST, up * size, 8, &scroll, Some([40, 90, 80, alpha])));
                }
                FS_EFF_BUBBLE => out.xlu.push(plain(BAKE_BUBBLE, up * size)),
                FS_EFF_RAIN_DROP => {
                    let mut d = MtxF::from_mat4(m);
                    d.rotate_y(rot.y);
                    d.rotate_x(rot.x);
                    d.rotate_z(rot.z);
                    d.scale(0.002, 1.0, 0.1);
                    out.xlu.push(plain(BAKE_RAIN_DROP, d.to_mat4()));
                }
                FS_EFF_RAIN_RIPPLE => out.xlu.push(tinted(BAKE_RIPPLE, flat, [255, 255, 255, 130])),
                FS_EFF_RAIN_SPLASH => {
                    let flip = if e[1] & FX_FLIP != 0 { PI } else { 0.0 };
                    out.xlu.push(plain(BAKE_RAIN_SPLASH, up * Mat4::from_rotation_y(flip) * size));
                }
                _ => {
                    let mut d = MtxF::from_mat4(m);
                    d.rotate_y(rot.y);
                    d.rotate_x(rot.x);
                    d.rotate_z(rot.z);
                    d.scale(scale, scale, scale);
                    d.translate(-1250.0, 0.0, 0.0);
                    d.rotate_x(PI / 2.0);
                    out.opa.push(plain(BAKE_HAT, d.to_mat4()));
                }
            }
        }
    }
}

/// `Fishing_DrawRod`'s and `Fishing_DrawLureAndLine`'s lists.
fn draw_rod_and_line(w: &[u32], v: &[f32], view: &ViewInfo, out: &mut DrawOut) {
    let flags = w[W_FLAGS];
    for i in 0..22 {
        let tex = if i < 5 {
            0
        } else if i < 8 || i % 2 == 0 {
            1
        } else {
            2
        };
        out.opa.push(plain(BAKE_ROD[tex], matrix(v, ROD + i)));
    }
    draw_sinking_lure(w, v, 0, view, out);
    if flags & F_LURE != 0 {
        out.opa.push(plain(BAKE_LURE_FLOAT, matrix(v, LURE)));
        for slot in LURE_HOOKS {
            let m = matrix(v, slot);
            out.opa.push(plain(BAKE_LURE_HOOK, m));
            out.opa.push(plain(BAKE_LURE_HOOK, m * Mat4::from_rotation_z(PI / 2.0)));
        }
    }
    if flags & F_LURE_HAT != 0 {
        out.opa.push(plain(BAKE_HAT, matrix(v, LURE_HAT)));
    }
    for i in w[W_LINE_START] as usize..(w[W_LINE_END] as usize).min(LINE_SEG_COUNT) {
        out.xlu.push(plain(BAKE_LINE, matrix(v, LINE + i)));
    }
}

/// `Fishing_DrawSinkingLure`'s lists.
fn draw_sinking_lure(w: &[u32], v: &[f32], set: usize, view: &ViewInfo, out: &mut DrawOut) {
    let flags = w[W_FLAGS] >> (set * 2);
    if flags & F_SINK == 0 {
        return;
    }
    let first = w[W_SINK_INDEX] as usize;
    for i in (0..SINKING_LURE_SEG_COUNT.saturating_sub(first)).rev() {
        let p = &v[SINK + (set * SINKING_LURE_SEG_COUNT + i) * 3..][..3];
        let scale = SINKING_LURE_SIZES[i + first] * 0.04;
        let m = replace_rotation(Mat4::from_translation(Vec3::from_slice(p)) * Mat4::from_scale(Vec3::splat(scale)), view.billboard);
        let list = if flags & F_SINK_OPA != 0 { &mut out.opa } else { &mut out.xlu };
        list.push(plain(BAKE_SINKING_LURE, m));
    }
}

fn command(bake: &str, transform: Mat4, segments: Option<SegmentValues>) -> DrawCmd {
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments, ..Default::default() } }
}
fn plain(bake: &str, m: Mat4) -> DrawCmd {
    command(bake, m, None)
}
/// With its prim colour.
fn tinted(bake: &str, m: Mat4, prim: [u8; 4]) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some(prim);
    command(bake, m, Some(sv))
}
/// With a scroll on `seg`.
fn scrolled(bake: &str, m: Mat4, seg: u8, scroll: &[(u32, u32)], prim: Option<[u8; 4]>) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = prim;
    sv.read(seg, scroll);
    command(bake, m, Some(sv))
}

const BAKE_OWNER: [&str; 3] = ["Fishing/owner_eye0", "Fishing/owner_eye1", "Fishing/owner_eye2"];
const BAKE_HAT: &str = "Fishing/hat";
const BAKE_HAIR: &str = "Fishing/hair";
const BAKE_FISH: &str = "Fishing/fish";
const BAKE_LOACH: &str = "Fishing/loach";
const BAKE_REED: &str = "Fishing/reed";
const BAKE_WOOD_POST: &str = "Fishing/wood_post";
const BAKE_LILY_PAD: &str = "Fishing/lily_pad";
const BAKE_ROCK: &str = "Fishing/rock";
const BAKE_GROUP_FISH: &str = "Fishing/group_fish";
const BAKE_STREAM_SPLASH: &str = "Fishing/stream_splash";
const BAKE_AQUARIUM_BOTTOM: &str = "Fishing/aquarium_bottom";
const BAKE_AQUARIUM_CONTAINER: &str = "Fishing/aquarium_container";
const BAKE_ROD: [&str; 3] = ["Fishing/rod_black", "Fishing/rod_white", "Fishing/rod_strip"];
const BAKE_LURE_FLOAT: &str = "Fishing/lure_float";
const BAKE_LURE_HOOK: &str = "Fishing/lure_hook";
const BAKE_LINE: &str = "Fishing/line";
const BAKE_SINKING_LURE: &str = "Fishing/sinking_lure";
const BAKE_RIPPLE: &str = "Fishing/ripple";
const BAKE_DUST_SPLASH: &str = "Fishing/dust_splash";
const BAKE_WATER_DUST: &str = "Fishing/water_dust";
const BAKE_BUBBLE: &str = "Fishing/bubble";
const BAKE_RAIN_DROP: &str = "Fishing/rain_drop";
const BAKE_RAIN_SPLASH: &str = "Fishing/rain_splash";

/// The prim colour a draw sets, and what else is set between a material and its model.
const SEG_PRIM: u8 = 0x0A;
const SEG_SET: u8 = 0x0B;
const SEG_TEX: u8 = 0x0D;

/// `gDPSetPrimColor(0, 0, ..)`, `gDPSetEnvColor`.
fn prim(rgba: u32) -> (u32, u32) {
    (0xFA00_0000, rgba)
}
fn env(rgba: u32) -> (u32, u32) {
    (0xFB00_0000, rgba)
}

fn commands(mut c: Vec<(u32, u32)>) -> BakeSegment {
    c.push((0xDF00_0000, 0));
    BakeSegment::Commands(c)
}

fn mesh(name: &str, segments: Vec<(u8, BakeSegment)>, body: BakeBody) -> MeshBake {
    MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude: Vec::new(), body }
}

/// The lists `dls`, a `Set` a call of `SEG_SET`, a `Prim` of `SEG_PRIM`.
fn lists(name: &str, set: Vec<(u32, u32)>, extra: Vec<(u8, BakeSegment)>, dls: &[Part]) -> MeshBake {
    let mut segments = extra;
    if !set.is_empty() {
        segments.push((SEG_SET, commands(set)));
    }
    let body = dls.iter().map(|p| match p {
        Part::Dl(s) => (OBJECT.to_string(), s.to_string()),
        Part::Call(s) => (SEGMENT_CALL.to_string(), format!("{s:x}")),
    });
    mesh(name, segments, BakeBody::DLists(body.collect()))
}

enum Part {
    Dl(&'static str),
    Call(u8),
}

/// `SETUPDL_20`, `gDPSetCombineMode(G_CC_PRIMITIVE, G_CC_PRIMITIVE)`, the prim colour: the line's and the
/// rain's.
fn flat_color(rgba: u32) -> Vec<(u32, u32)> {
    let mut c = setup_dl::setup_dl_20().0;
    c.extend([(0xFCFF_FFFF, 0xFFFD_F6FB), prim(rgba)]);
    c
}

/// The overlay's meshes.
pub fn bakes() -> Vec<MeshBake> {
    use Part::{Call, Dl};
    let tex = |s: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: s.into() };
    let skeleton = |m: Model| BakeBody::Skeleton { file: OBJECT.into(), symbol: m.names().0.into(), limbs: Vec::new() };
    let set_prim = || vec![(SEG_PRIM, BakeSegment::Dynamic(vec![prim(0xFFFF_FFFF), (0xDF00_0000, 0)]))];
    let mut v: Vec<MeshBake> = ["gFishingOwnerEyeOpenTex", "gFishingOwnerEyeHalfTex", "gFishingOwnerEyeClosedTex"]
        .iter()
        .zip(BAKE_OWNER)
        .map(|(eye, name)| mesh(name, vec![(0x08, tex(eye))], skeleton(Model::Owner)))
        .collect();
    v.push(mesh(BAKE_FISH, Vec::new(), skeleton(Model::Fish)));
    v.push(mesh(BAKE_LOACH, Vec::new(), skeleton(Model::Loach)));
    // The rod: its texture is loaded for each length (gDPLoadTextureBlock).
    let mut load = oot_game::gbi::Dl::default();
    let wrap = G_TX_NOMIRROR | G_TX_WRAP;
    load.load_texture_block((SEG_TEX as u32) << 24, G_IM_FMT_RGBA, G_IM_SIZ_16B, 16, 8, 0, wrap, wrap, 4, 3, G_TX_NOLOD, G_TX_NOLOD);
    for (name, t) in BAKE_ROD.into_iter().zip(["gFishingRodSegmentBlackTex", "gFishingRodSegmentWhiteTex", "gFishingRodSegmentStripTex"]) {
        let mut set = vec![prim(0xFF9B_00FF)];
        set.extend(load.0.iter().copied());
        v.push(lists(name, set, vec![(SEG_TEX, tex(t))], &[Dl("gFishingRodMaterialDL"), Call(SEG_SET), Dl("gFishingRodSegmentDL")]));
    }
    let scroll = |seg: u8, w2: i32, h2: i32| (seg, BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, 0, w2, h2)));
    let mut dust = set_prim();
    dust.push(scroll(8, 32, 32));
    v.extend([
        lists(BAKE_HAT, vec![], vec![], &[Dl("gFishingOwnerHatDL")]),
        lists(BAKE_HAIR, vec![], vec![], &[Dl("gFishingOwnerHairDL")]),
        lists(BAKE_REED, vec![], vec![], &[Dl("gFishingReedMaterialDL"), Dl("gFishingReedModelDL")]),
        lists(BAKE_WOOD_POST, vec![], vec![], &[Dl("gFishingWoodPostMaterialDL"), Dl("gFishingWoodPostModelDL")]),
        lists(BAKE_LILY_PAD, vec![], vec![], &[Dl("gFishingLilyPadMaterialDL"), Dl("gFishingLilyPadModelDL")]),
        lists(BAKE_ROCK, vec![], vec![], &[Dl("gFishingRockMaterialDL"), Dl("gFishingRockModelDL")]),
        lists(BAKE_GROUP_FISH, vec![prim(0x9B9B_9BFF)], vec![], &[Dl("gFishingGroupFishMaterialDL"), Call(SEG_SET), Dl("gFishingGroupFishModelDL")]),
        lists(BAKE_STREAM_SPLASH, vec![prim(0xC3E1_EB32)], vec![scroll(9, 16, 16)], &[Call(SEG_SET), Dl("gFishingStreamSplashDL")]),
        lists(BAKE_AQUARIUM_BOTTOM, vec![], vec![], &[Dl("gFishingAquariumBottomDL")]),
        lists(BAKE_AQUARIUM_CONTAINER, vec![], vec![], &[Dl("gFishingAquariumContainerDL")]),
        lists(BAKE_LURE_FLOAT, vec![], vec![], &[Dl("gFishingLureFloatDL")]),
        lists(BAKE_LURE_HOOK, vec![], vec![], &[Dl("gFishingLureHookDL")]),
        lists(BAKE_LINE, flat_color(0xFFFF_FF37), vec![], &[Call(SEG_SET), Dl("gFishingLineModelDL")]),
        lists(BAKE_SINKING_LURE, vec![], vec![], &[Dl("gFishingSinkingLureSegmentMaterialDL"), Dl("gFishingSinkingLureSegmentModelDL")]),
        lists(BAKE_RIPPLE, vec![env(0x9B9B_9B00)], set_prim(), &[Dl("gFishingRippleMaterialDL"), Call(SEG_SET), Call(SEG_PRIM), Dl("gFishingRippleModelDL")]),
        lists(BAKE_DUST_SPLASH, vec![env(0xC8C8_C800)], set_prim(), &[Dl("gFishingDustSplashMaterialDL"), Call(SEG_SET), Call(SEG_PRIM), Dl("gFishingDustSplashModelDL")]),
        lists(BAKE_WATER_DUST, vec![env(0x285A_5080)], dust, &[Dl("gFishingWaterDustMaterialDL"), Call(SEG_SET), Call(SEG_PRIM), Dl("gFishingWaterDustModelDL")]),
        lists(BAKE_BUBBLE, vec![env(0x9696_9600), prim(0xFFFF_FFFF)], vec![], &[Dl("gFishingBubbleMaterialDL"), Call(SEG_SET), Dl("gFishingBubbleModelDL")]),
        lists(BAKE_RAIN_DROP, flat_color(0x96FF_FF1E), vec![], &[Call(SEG_SET), Dl("gFishingRainDropModelDL")]),
        lists(BAKE_RAIN_SPLASH, vec![prim(0xFFFF_FF50)], vec![], &[Dl("gFishingRainSplashMaterialDL"), Call(SEG_SET), Dl("gFishingRainSplashModelDL")]),
    ]);
    v
}
