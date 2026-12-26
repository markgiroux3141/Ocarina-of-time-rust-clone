//! `Mir_Ray` (`ovl_Mir_Ray/z_mir_ray.c`): a beam of light the mirror shield throws back: the sun through a
//! hole in the wall, or a cobra's or the great mirror's. `object_mir_ray`'s `gShieldBeamGlowDL` and
//! `gShieldBeamImageDL`; the beam itself is the room's or its mirror's to draw.
//!
//! Each of the ten (`sMirRayData`) is a truncated cone from a source to a pool. While Link's in it a
//! point light fades up on him. With the mirror shield in his hand (`Player_HasMirrorShieldSetToDraw`)
//! and in the cone, facing the light (or any way, flag 1), the shield throws it 400 ahead times the
//! intensity: a quad with damage flag 0x00200000, the glow before the shield, and the shield's image
//! on every surface its six corners' rays reach. Only one beam a frame does it (`D_80B8E670`). Flag 2
//! gives the beam itself a sphere of the same damage flag, for the sun switch it falls on; flag 4
//! moves it with a cobra's beam.
//!
//! 5, 7 and 8 (the top rooms') are in no room (`room` -1).
//!
//! The whole overlay is ported. What the C's draw works out is `draw_update`'s (ADR 0037): the
//! intensity, the quad, the images. Past 9 the C reads past its table; it isn't there here.
//!
//! The original's: the Spirit Temple's rooms 8 (1), 15 (2), 18 (3) and 26 (4); 0 is
//! `Bg_Jya_Bombchuiwa`'s (room 4), 5, 7 and 8 `Bg_Jya_Bigmirror`'s, 6 a `Bg_Jya_Cobra`'s; Ganon's Castle's Spirit Trial (9).
//!
//! Params: `beam` (all of `params`).
//! Flags: none.

use eng_collision::math3d::{Sphere16, line_seg_vs_plane};
use eng_math::step_to_s;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::gbi::{Dl, G_RM_AA_ZB_XLU_DECAL2, G_RM_FOG_SHADE_A};
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeSegment, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_jya_bombchuiwa::{prim_bake, prim_cmd};
use crate::bg_mori::{actor_base, player_pos};

/// `ACTOR_MIR_RAY` (`actor_table.h`: 0x00B7).
pub const ACTOR_MIR_RAY: i16 = 0x00B7;
/// `OBJECT_MIR_RAY` (0x00AB).
pub const OBJECT: &str = "object_mir_ray";
pub const OBJECT_MIR_RAY: i16 = 0x00AB;
/// `NA_SE_IT_SHIELD_BEAM` (`itembank_table.h`: 0x1849).
pub const NA_SE_IT_SHIELD_BEAM: u16 = 0x1849;

/// `Mir_Ray_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_MIR_RAY,
    name: "Mir_Ray",
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `MirRayBeamLocations`.
pub const BEAM: Field = Field::whole(
    "beam",
    Kind::Named(&[
        (0, "MIRRAY_SPIRIT_BOMBCHUIWAROOM_DOWNLIGHT"),
        (1, "MIRRAY_SPIRIT_SUNBLOCKROOM_DOWNLIGHT"),
        (2, "MIRRAY_SPIRIT_SINGLECOBRAROOM_DOWNLIGHT"),
        (3, "MIRRAY_SPIRIT_ARMOSROOM_DOWNLIGHT"),
        (4, "MIRRAY_SPIRIT_TOPROOM_DOWNLIGHT"),
        (5, "MIRRAY_SPIRIT_TOPROOM_CEILINGMIRROR"),
        (6, "MIRRAY_SPIRIT_SINGLECOBRAROOM_COBRA"),
        (7, "MIRRAY_SPIRIT_TOPROOM_COBRA1"),
        (8, "MIRRAY_SPIRIT_TOPROOM_COBRA2"),
        (9, "MIRRAY_GANONSCASTLE_SPIRITTRIAL_DOWNLIGHT"),
    ]),
    "which beam: its place is the table's, not the actor's",
);

/// Mir_Ray's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[BEAM], flags: &[], todo: false, objects: &[], texts: &[] };

/// `MirRayDataEntry`.
pub struct DataEntry {
    pub source_point: [i16; 3],
    pub pool_point: [i16; 3],
    pub source_end_radius: i16,
    pub pool_end_radius: i16,
    /// Where between the two the sphere is, and its radius.
    pub unk_10: f32,
    pub unk_14: i16,
    pub lgt_pt_max_rad: i16,
    /// Where between the two the point light is.
    pub unk_18: f32,
    /// Bit 0 any way the shield faces, 1 a sphere, 2 that moves, 3 a mirror's (the light on Link).
    pub flags: u8,
}
#[allow(clippy::too_many_arguments)]
const fn entry(source_point: [i16; 3], pool_point: [i16; 3], source_end_radius: i16, pool_end_radius: i16, unk_10: f32, unk_14: i16, lgt_pt_max_rad: i16, unk_18: f32, flags: u8) -> DataEntry {
    DataEntry { source_point, pool_point, source_end_radius, pool_end_radius, unk_10, unk_14, lgt_pt_max_rad, unk_18, flags }
}
/// `sMirRayData` (every colour is white).
pub const MIR_RAY_DATA: [DataEntry; 10] = [
    entry([-1160, 686, -880], [-920, 480, -889], 30, 50, 1.0, 50, 150, 0.8, 0x02),
    entry([-1856, 1092, -190], [-1703, 841, -186], 30, 70, 0.88, 54, 150, 0.8, 0x02),
    entry([1367, 738, -860], [1091, 476, -860], 30, 85, 0.0, 0, 150, 0.8, 0x00),
    entry([2200, 1103, -220], [2040, 843, -220], 30, 60, 0.0, 0, 150, 0.8, 0x01),
    entry([-560, 2169, -310], [-560, 1743, -310], 30, 70, 0.0, 0, 150, 0.8, 0x00),
    entry([60, 1802, -1090], [60, 973, -1090], 30, 70, 0.0, 0, 150, 0.9, 0x0D),
    entry([1140, 480, -860], [1140, 480, -860], 30, 30, 1.0, 10, 100, 0.9, 0x0E),
    entry([-560, 1743, -310], [-560, 1743, -310], 30, 30, 0.0, 0, 100, 0.94, 0x0C),
    entry([60, 1743, -310], [60, 1743, -310], 30, 30, 0.0, 0, 100, 0.94, 0x0C),
    entry([-1174, 448, 1194], [-1174, 148, 1194], 50, 100, 1.0, 50, 150, 0.8, 0x03),
];
const WHITE: [u8; 3] = [255, 255, 255];

/// `shieldCorners` (`MirRay_Init`).
const SHIELD_CORNERS: [[f32; 2]; 6] = [[-536.0, -939.0], [-1690.0, 0.0], [-536.0, 938.0], [921.0, 0.0], [758.0, 800.0], [758.0, -800.0]];

/// `sQuadInit`: the thrown beam.
const QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_PLAYER, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: DMG_MIR_RAY, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};
/// `sJntSphInit`, `sJntSphElementsInit`: the beam's own sphere.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_PLAYER, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_JNTSPH };
const JNT_SPH_ELEMENT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: DMG_MIR_RAY, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 50 },
    scale: 100,
};

/// The two lists, their prim colour the draw's; the image's render mode a decal's.
const BAKE_GLOW: &str = "Mir_Ray/glow";
const BAKE_IMAGE: &str = "Mir_Ray/image";
const SEG_MODE: u8 = 0x0D;

pub fn bakes() -> Vec<MeshBake> {
    let mut image = prim_bake(BAKE_IMAGE, OBJECT, "gShieldBeamImageDL");
    let mut mode = Dl::default();
    mode.render_mode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_DECAL2);
    mode.end();
    image.segments.push((SEG_MODE, BakeSegment::Commands(mode.0)));
    image.prelude.insert(0, SEG_MODE);
    vec![prim_bake(BAKE_GLOW, OBJECT, "gShieldBeamGlowDL"), image]
}

/// The overlay's static: `D_80B8E670`, set when a beam has been thrown back this frame.
#[derive(Debug, Default)]
pub struct Statics {
    pub reflected: bool,
}

/// `MirRayShieldReflection` with a surface: its plane, and where the image falls on it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Reflection {
    normal: [i16; 3],
    dist: i16,
}

pub struct MirRay {
    pub actor: Actor,
    pub collider_jnt_sph: ColliderJntSph,
    pub shield_ray: ColliderQuad,
    pub light_node: Option<LightNode>,
    pub light_info: LightInfo,
    pub source_pt: Vec3,
    pub pool_pt: Vec3,
    pub source_end_rad: i16,
    pub pool_end_rad: i16,
    pub light_point_rad: i16,
    pub reflect_intensity: f32,
    /// `reflectRange`: one over the shield's normal's length.
    pub reflect_range: f32,
    pub un_lit: bool,
    /// This frame's glow (its matrix and alpha) and images.
    glow: Option<(Mat4, u8)>,
    pub images: Vec<(Mat4, u8)>,
}

/// `Math3D_Cos`.
fn math3d_cos(a: Vec3, b: Vec3) -> f32 {
    let mag = a.length() * b.length();
    if mag.abs() < 0.008 { 0.0 } else { a.dot(b) / mag }
}

/// `MirRay_CheckInFrustum`: whether `p` is in the cone from `a` (`radius_a` wide) to `b`.
pub fn check_in_frustum(a: Vec3, b: Vec3, p: Vec3, radius_a: i16, radius_b: i16) -> bool {
    let diff = b - a;
    let dist = diff.length_squared();
    if dist == 0.0 {
        return false;
    }
    let dist = (p - a).dot(diff) / dist;
    let closest = diff * dist + a;
    let cone_radius = ((radius_b - radius_a) as f32 * dist) + radius_a as f32;
    if (closest - p).length_squared() > cone_radius * cone_radius {
        return false;
    }
    math3d_cos(diff, p - a) >= 0.0 && math3d_cos(diff, p - b) <= 0.0
}

/// A cast to `s16` through `s32`.
fn s16(v: f32) -> i16 {
    v as i32 as i16
}

impl MirRay {
    /// `MirRay_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ZERO;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        let beam = BEAM.value(actor.params) as usize;
        if beam >= MIR_RAY_DATA.len() {
            // schema: named in the warning.
            log::warn!("Mir_Ray: Reflected light failed to spawn (arg_data {:#06x})", actor.params);
            actor.kill();
        }
        let e = &MIR_RAY_DATA[beam.min(MIR_RAY_DATA.len() - 1)];
        let v = |p: [i16; 3]| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let s = e.source_point;
        let light_info = LightInfo::point_no_glow(s[0], s[1], s[2], WHITE, 100);
        // Spirit Temple top room mirrors.
        if matches!(beam, 5 | 7 | 8) {
            actor.room = -1;
        }
        let mut this = MirRay {
            collider_jnt_sph: ColliderJntSph::new(&JNT_SPH_INIT, &[JNT_SPH_ELEMENT]),
            shield_ray: ColliderQuad::new(&QUAD_INIT),
            light_node: if actor.killed { None } else { play.light_ctx.insert_light(light_info) },
            light_info,
            source_pt: v(e.source_point),
            pool_pt: v(e.pool_point),
            source_end_rad: e.source_end_radius,
            pool_end_rad: e.pool_end_radius,
            light_point_rad: 0,
            reflect_intensity: 0.0,
            reflect_range: 0.0,
            un_lit: false,
            glow: None,
            images: Vec::new(),
            actor,
        };
        if e.flags & 2 != 0 && e.flags & 4 == 0 {
            this.setup_collider();
        }
        Box::new(this)
    }

    fn data(&self) -> &'static DataEntry {
        &MIR_RAY_DATA[(BEAM.value(self.actor.params) as usize).min(MIR_RAY_DATA.len() - 1)]
    }

    /// `MirRay_SetupCollider`.
    fn setup_collider(&mut self) {
        let e = self.data();
        let c = (self.pool_pt - self.source_pt) * e.unk_10 + self.source_pt;
        let dim = &mut self.collider_jnt_sph.elements[0].dim;
        dim.world_sphere.center = [s16(c.x), s16(c.y), s16(c.z)];
        dim.world_sphere.radius = s16(e.unk_14 as f32 * dim.scale);
    }

    /// `MirRay_MakeShieldLight`: the light on Link, up and down by 6.
    fn make_shield_light(&mut self, play: &mut PlayState) {
        let e = self.data();
        let player = player_pos(play);
        if check_in_frustum(self.source_pt, self.pool_pt, player + Vec3::Y * 30.0, self.source_end_rad, self.pool_end_rad) {
            let to = if e.flags & 8 != 0 { player } else { self.pool_pt };
            let at = (to - self.source_pt) * e.unk_18 + self.source_pt;
            step_to_s(&mut self.light_point_rad, e.lgt_pt_max_rad, 6);
            self.light_info = LightInfo::point_no_glow(s16(at.x), s16(at.y), s16(at.z), WHITE, self.light_point_rad);
        } else {
            step_to_s(&mut self.light_point_rad, 0, 6);
            self.light_info.color = WHITE;
            self.light_info.radius = self.light_point_rad;
        }
        play.light_ctx.set_info(self.light_node, self.light_info);
    }

    /// `MirRay_SetIntensity`.
    fn set_intensity(&mut self, m: &MtxF) {
        self.reflect_intensity = 0.0;
        if !check_in_frustum(self.source_pt, self.pool_pt, Vec3::new(m.xw, m.yw, m.zw), self.source_end_rad, self.pool_end_rad) {
            return;
        }
        let normal = Vec3::new(m.xz, m.yz, m.zz);
        let len = normal.length();
        self.reflect_range = if len == 0.0 { 1.0 } else { 1.0 / len };
        if self.data().flags & 1 != 0 {
            self.reflect_intensity = 1.0;
            return;
        }
        let beam = self.pool_pt - self.source_pt;
        let d = -normal.dot(beam);
        if d < 0.0 {
            let beam_len = beam.length();
            if len != 0.0 && beam_len != 0.0 {
                self.reflect_intensity = -d / (len * beam_len);
            }
        }
    }

    /// `MirRay_SetupReflectionPolys` and `MirRay_RemoveSimilarReflections`: the surface before each
    /// corner of the shield, each once.
    fn setup_reflection_polys(play: &PlayState, m: &MtxF, throw: Vec3) -> [Option<Reflection>; 6] {
        let mut out = SHIELD_CORNERS.map(|[x, y]| {
            let a = Vec3::new(m.xw + (x * m.xx) + (y * m.xy), m.yw + (x * m.yx) + (y * m.yy), m.zw + (x * m.zx) + (y * m.zy));
            play.col.any_line_test3(a, a + throw, true, true, true, true).map(|(_, id)| {
                let p = play.col.poly(id);
                Reflection { normal: p.normal, dist: p.dist }
            })
        });
        for i in 0..6 {
            for j in i + 1..6 {
                if let (Some(a), Some(b)) = (out[i], out[j])
                    && (0..3).all(|k| (a.normal[k] as i32 - b.normal[k] as i32).abs() < 100)
                    && a.dist == b.dist
                {
                    out[j] = None;
                }
            }
        }
        out
    }

    /// `MirRay_ReflectedBeam`: the thrown beam's quad, and the images' places.
    fn reflected_beam(&mut self, m: &MtxF, throw: Vec3, reflections: &[Option<Reflection>; 6]) {
        let b = Vec3::new(m.xw, m.yw, m.zw);
        let d = throw + b;
        let (right, up) = (Vec3::new(m.xx, m.yx, m.zx), Vec3::new(m.xy, m.yy, m.zy));
        self.shield_ray.set_vertices(b + right * 300.0, b, d + right * 300.0, d);
        let mut opacities = [None; 6];
        let mut places = [Mat4::IDENTITY; 6];
        for (i, r) in reflections.iter().enumerate() {
            let Some(r) = r else { continue };
            // COLPOLY_GET_NORMAL.
            let n = r.normal.map(|v| v as f32 * (1.0 / 32767.0));
            let on_plane = |a: Vec3, b: Vec3| line_seg_vs_plane(n[0], n[1], n[2], r.dist as f32, a, b, true);
            let (hit, at) = on_plane(b, d);
            if !hit {
                continue;
            }
            let dist = (at - b).length();
            opacities[i] = Some(if dist < self.reflect_intensity * 600.0 { 200 } else { (800.0 - dist) as i32 as u8 });
            // The image's sides: where the shield's own fall on the plane, four times as far.
            let side = |axis: Vec3, or: Vec3| {
                let from = axis * 100.0 + b;
                match on_plane(from, throw * 4.0 + from) {
                    (true, p) => p - at,
                    _ => or,
                }
            };
            let (x, y) = (side(right, Vec3::X), side(up, Vec3::Y));
            places[i] = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(0.01)) * Mat4::from_cols(x.extend(0.0), y.extend(0.0), glam::Vec4::Z, glam::Vec4::W);
        }
        // Every one as opaque as the most opaque.
        let opacity = opacities.iter().flatten().copied().max().unwrap_or(0);
        self.images = (0..6).filter(|&i| opacities[i].is_some()).map(|i| (places[i], opacity)).collect();
    }
}

impl ActorImpl for MirRay {
    actor_base!();

    /// `MirRay_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
    }

    /// `MirRay_Update`.
    fn update(&mut self, play: &mut PlayState) {
        play.overlay_static::<Statics>(ACTOR_MIR_RAY).reflected = false;
        if self.un_lit {
            return;
        }
        let flags = self.data().flags;
        if flags & 2 != 0 {
            if flags & 4 != 0 {
                self.setup_collider();
            }
            play.collision_check_set_at(&self.actor, 0, &mut self.collider_jnt_sph);
        }
        if self.reflect_intensity > 0.0 {
            play.collision_check_set_at(&self.actor, 1, &mut self.shield_ray);
        }
        self.make_shield_light(play);
        if self.reflect_intensity > 0.0
            && let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h))
        {
            p.play_sfx_flagged2(NA_SE_IT_SHIELD_BEAM - SFX_FLAG);
        }
    }

    /// `MirRay_Draw`'s reckoning.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.reflect_intensity = 0.0;
        self.glow = None;
        self.images.clear();
        if play.overlay_static::<Statics>(ACTOR_MIR_RAY).reflected || self.un_lit {
            return;
        }
        let Some(p) = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()) else { return };
        if !p.has_mirror_shield_set_to_draw(play) {
            return;
        }
        let m = p.shield_mf();
        self.set_intensity(&m);
        if self.reflect_intensity <= 0.0 {
            return;
        }
        let mut glow = m;
        glow.scale(1.0, 1.0, self.reflect_intensity * 5.0);
        self.glow = Some((glow.to_mat4(), (self.reflect_intensity * 100.0) as i32 as u8));
        let throw = -(Vec3::new(m.xz, m.yz, m.zz) * self.reflect_range) * self.reflect_intensity * 400.0;
        let reflections = Self::setup_reflection_polys(play, &m, throw);
        self.reflected_beam(&m, throw, &reflections);
        play.overlay_static::<Statics>(ACTOR_MIR_RAY).reflected = true;
    }

    /// `MirRay_Draw`'s lists.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if let Some((m, alpha)) = self.glow {
            out.xlu.push(prim_cmd(BAKE_GLOW, m, [255, 255, 150, alpha]));
        }
        for &(m, opacity) in &self.images {
            out.xlu.push(prim_cmd(BAKE_IMAGE, m, [255, 255, 150, opacity]));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::JntSph(&mut self.collider_jnt_sph)),
            1 => Some(ColliderMut::Quad(&mut self.shield_ray)),
            _ => None,
        }
    }
}
