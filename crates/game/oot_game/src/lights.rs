//! The point lights actors carry (`z_lights.c`): `LightContext`'s list and `sLightsBuffer`'s
//! nodes, and `Lights_BindPoint`, which turns a point light near a position into the directional
//! light the RSP draws with.
//!
//! In the C the `LightInfo` lives in the actor and the node points at it; here the context holds
//! each node's info and the actor writes it through its node (`LightContext::set_info`).
//! `Actor_Draw` binds every light of the list at the actor's position (`Lights_BindAll`), the
//! rooms without a position (only directional lights).
//!
//! A glowing light (`LIGHT_POINT_GLOW`) has a halo: `Lights_GlowCheck`, once a frame is drawn,
//! compares its depth with the frame's at its pixel (`PlayState::glow_probes`, read back by the
//! renderer), and `Lights_DrawGlow` draws the next frame's halo when nothing was before it.

use glam::{Mat4, Vec3};

use crate::play::{DrawOut, PlayState, ViewInfo};

/// `gGlowCircleTextureLoadDL` and `gGlowCircleDL` (baked with the environment's meshes).
pub const GLOW_BAKE: &str = "Environment/light_glow";

/// `LightType`.
pub const LIGHT_POINT_NOGLOW: u8 = 0;
pub const LIGHT_DIRECTIONAL: u8 = 1;
pub const LIGHT_POINT_GLOW: u8 = 2;
/// `LIGHTS_BUFFER_SIZE`.
pub const LIGHTS_BUFFER_SIZE: usize = 32;
/// `Lights_FindSlot`: a `Lights` holds 7 lights.
pub const MAX_BOUND_LIGHTS: usize = 7;

/// `LightInfo` with `LightPoint` params (`light.h`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightInfo {
    pub ty: u8,
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub color: [u8; 3],
    /// `drawGlow`, set by `Lights_GlowCheck` for a glowing light in view.
    pub draw_glow: bool,
    pub radius: i16,
}

impl LightInfo {
    /// `Lights_PointSetInfo`.
    pub fn point(ty: u8, x: i16, y: i16, z: i16, color: [u8; 3], radius: i16) -> LightInfo {
        LightInfo { ty, x, y, z, color, draw_glow: false, radius }
    }
    /// `Lights_PointNoGlowSetInfo`.
    pub fn point_no_glow(x: i16, y: i16, z: i16, color: [u8; 3], radius: i16) -> LightInfo {
        Self::point(LIGHT_POINT_NOGLOW, x, y, z, color, radius)
    }
    /// `Lights_PointGlowSetInfo`.
    pub fn point_glow(x: i16, y: i16, z: i16, color: [u8; 3], radius: i16) -> LightInfo {
        Self::point(LIGHT_POINT_GLOW, x, y, z, color, radius)
    }
}

/// A `LightNode*`: an index into `sLightsBuffer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LightNode(pub usize);

/// A light `Lights_BindPoint` bound: `l.dir` (not normalised: 120 over the distance) and `l.col`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundLight {
    pub dir: [i8; 3],
    pub color: [u8; 3],
}

/// `LightContext` and `sLightsBuffer`.
#[derive(Debug, Clone, PartialEq)]
pub struct LightContext {
    buf: [Option<LightInfo>; LIGHTS_BUFFER_SIZE],
    /// The list, `listHead` first.
    list: Vec<usize>,
    search_index: usize,
}

impl Default for LightContext {
    /// `LightContext_Init` (the ambient colour and fog it sets are the environment's here).
    fn default() -> LightContext {
        LightContext { buf: [None; LIGHTS_BUFFER_SIZE], list: Vec::new(), search_index: 0 }
    }
}

impl LightContext {
    /// `LightContext_InsertLight`: a free node (`Lights_FindBufSlot`) at the list's head.
    pub fn insert_light(&mut self, info: LightInfo) -> Option<LightNode> {
        if self.list.len() >= LIGHTS_BUFFER_SIZE {
            return None;
        }
        while self.buf[self.search_index].is_some() {
            self.search_index = (self.search_index + 1) % LIGHTS_BUFFER_SIZE;
        }
        let i = self.search_index;
        self.buf[i] = Some(info);
        self.list.insert(0, i);
        Some(LightNode(i))
    }

    /// `LightContext_RemoveLight`.
    pub fn remove_light(&mut self, node: Option<LightNode>) {
        if let Some(LightNode(i)) = node {
            self.list.retain(|&n| n != i);
            self.buf[i] = None;
        }
    }

    /// The actor's write of its `LightInfo` (`Lights_Point*SetInfo` on the struct the node
    /// points at: `drawGlow` is left as it is).
    pub fn set_info(&mut self, node: Option<LightNode>, info: LightInfo) {
        if let Some(LightNode(i)) = node
            && let Some(slot) = self.buf.get_mut(i)
            && slot.is_some()
        {
            let draw_glow = slot.is_some_and(|l| l.draw_glow);
            *slot = Some(LightInfo { draw_glow, ..info });
        }
    }

    pub fn info(&self, node: LightNode) -> Option<LightInfo> {
        self.buf.get(node.0).copied().flatten()
    }

    /// The lights in list order.
    pub fn lights(&self) -> impl Iterator<Item = LightInfo> + '_ {
        self.list.iter().filter_map(|&i| self.buf[i])
    }

    /// `Lights_BindAll`'s point lights at `pos` (`None`: none, as for the rooms), up to 7.
    pub fn bind_all(&self, pos: Option<Vec3>) -> Vec<BoundLight> {
        let mut out = Vec::new();
        for l in self.lights() {
            if l.ty != LIGHT_DIRECTIONAL
                && out.len() < MAX_BOUND_LIGHTS
                && let Some(b) = bind_point(&l, pos)
            {
                out.push(b);
            }
        }
        out
    }
}

/// A glowing light on the screen: its pixel of the 320x240 screen, and its depth there (0 to 1, the
/// far plane).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlowProbe {
    light: usize,
    pub pixel: [i32; 2],
    pub depth: f32,
}

impl PlayState {
    /// `Lights_GlowCheck`'s projections: each glowing light within the screen and more than 1 into
    /// the view, in the list's order.
    pub fn glow_probes(&self) -> Vec<GlowProbe> {
        let v = self.view;
        let view_proj = eng_math::gu_perspective(v.fov, 4.0 / 3.0, 10.0, 12800.0) * v.look_at();
        let mut out = Vec::new();
        for &i in &self.light_ctx.list {
            let Some(l) = self.light_ctx.buf[i].filter(|l| l.ty == LIGHT_POINT_GLOW) else { continue };
            // Actor_ProjectPos.
            let c = view_proj * Vec3::new(l.x as f32, l.y as f32, l.z as f32).extend(1.0);
            let inv_w = if c.w < 1.0 { 1.0 } else { 1.0 / c.w };
            let (x, y) = (c.x * inv_w, c.y * inv_w);
            if c.z > 1.0 && x.abs() < 1.0 && y.abs() < 1.0 {
                out.push(GlowProbe { light: i, pixel: [(x * 160.0 + 160.0) as i32, (y * -120.0 + 120.0) as i32], depth: (c.z * inv_w + 1.0) * 0.5 });
            }
        }
        out
    }

    /// `Lights_GlowCheck`: a glowing light nearer than what the frame has at its pixel (`depths`, in
    /// `glow_probes`' order) gets its halo; one off the screen or hidden loses it.
    pub fn lights_glow_check(&mut self, depths: &[f32]) {
        let probes = self.glow_probes();
        for i in self.light_ctx.list.clone() {
            let glows = probes.iter().zip(depths).any(|(p, &d)| p.light == i && p.depth < d);
            if let Some(l) = self.light_ctx.buf[i].as_mut().filter(|l| l.ty == LIGHT_POINT_GLOW) {
                l.draw_glow = glows;
            }
        }
    }

    /// `Lights_DrawGlow`: each halo on the billboard at its light, its scale by the radius squared,
    /// its colour at alpha 50.
    pub fn lights_draw_glow(&self, view: &ViewInfo, out: &mut DrawOut) {
        for l in self.light_ctx.lights().filter(|l| l.ty == LIGHT_POINT_GLOW && l.draw_glow) {
            let scale = l.radius as f32 * l.radius as f32 * 0.000_002_6;
            let at = Mat4::from_translation(Vec3::new(l.x as f32, l.y as f32, l.z as f32)) * Mat4::from_scale(Vec3::splat(scale)) * view.billboard;
            let mut c = crate::env_draw::colored(GLOW_BAKE, Mat4::IDENTITY, [l.color[0], l.color[1], l.color[2], 50], None);
            c.bones = vec![at];
            out.xlu.push(c);
        }
    }
}

/// `Lights_BindPoint`: within the radius, the colour scaled by `1 - (distance / radius)^2` and
/// the direction to the light, 120 long (or 120 times the offset within 1).
pub fn bind_point(l: &LightInfo, pos: Option<Vec3>) -> Option<BoundLight> {
    let v = pos?;
    let (x_diff, y_diff, z_diff) = (l.x as f32 - v.x, l.y as f32 - v.y, l.z as f32 - v.z);
    let mut scale = l.radius as f32;
    let mut pos_diff = x_diff * x_diff + y_diff * y_diff + z_diff * z_diff;
    if !(pos_diff < scale * scale) {
        return None;
    }
    pos_diff = pos_diff.sqrt();
    scale = pos_diff / scale;
    scale = 1.0 - scale * scale;
    let color = [(l.color[0] as f32 * scale) as u8, (l.color[1] as f32 * scale) as u8, (l.color[2] as f32 * scale) as u8];
    let s = if pos_diff < 1.0 { 120.0 } else { 120.0 / pos_diff };
    Some(BoundLight { dir: [(x_diff * s) as i32 as i8, (y_diff * s) as i32 as i8, (z_diff * s) as i32 as i8], color })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_light_binds_within_its_radius() {
        let mut ctx = LightContext::default();
        let a = ctx.insert_light(LightInfo::point_glow(0, 100, 0, [255, 255, 255], 100));
        let b = ctx.insert_light(LightInfo::point_no_glow(0, 0, 0, [255, 255, 255], 0));
        // The newest is the list's head.
        assert_eq!(ctx.lights().next().map(|l| l.ty), Some(LIGHT_POINT_NOGLOW));
        // 50 below it: half the radius, 3/4 of the colour, 120 up.
        let bound = ctx.bind_all(Some(Vec3::new(0.0, 50.0, 0.0)));
        assert_eq!(bound, vec![BoundLight { dir: [0, 120, 0], color: [191, 191, 191] }]);
        assert!(ctx.bind_all(Some(Vec3::new(0.0, -10.0, 0.0))).is_empty());
        assert!(ctx.bind_all(None).is_empty());
        ctx.remove_light(a);
        ctx.remove_light(b);
        assert_eq!(ctx.lights().count(), 0);
    }
}
