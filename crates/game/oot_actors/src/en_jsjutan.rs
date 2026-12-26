//! `En_Jsjutan` (`ovl_En_Jsjutan/z_en_jsjutan.c`): the carpet merchant's magic carpet (`En_Js`'s child), and
//! in the ending the one he shares with the bean seller and the professor.
//!
//! A cloth of 12 by 12 vertices, rewritten by every draw into the overlay's own arrays (one for odd frames,
//! one for even, so each is seen two frames old in part): every vertex waves by 100 (2 units), less near
//! Link, the merchant and up to two bombs, whose weight presses it down to where they stand; its normals
//! from its neighbours. Its shadow is the same cloth on the ground, the vertices' heights the floor's under
//! each, darker toward noon. It's a floor to stand on (`sCol`), 60 in front of the merchant and 5 under him.
//!
//! The whole overlay is ported. `unk_174`, which would have the carpet fall and fade, is set by nothing. The
//! ending's part (type 1; layer 8 of Lon Lon Ranch, `En_Mk` and `En_Ms` weighing on it) is spawned by nothing
//! before Phase 19. The C keeps the vertices in the overlay, shared by every carpet; here each has its own.
//!
//! Params: `type` (`params`: 0 the merchant's, placed in front of him; 1 the ending's, under its parent).
//! Flags: none.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SegmentValues, SourceImage};
use eng_math::{approach_f, atan2_s, binang_to_rad, cos_s, sin_s};
use glam::{Mat4, Quat, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, Actor, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_EXPLOSIVE, ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};

/// `ACTOR_EN_JSJUTAN` (`actor_table.h`: 0x016B).
pub const ACTOR_EN_JSJUTAN: i16 = 0x016B;
/// The overlay, which holds its texture, vertices, lists and collision.
const OVERLAY: &str = "ovl_En_Jsjutan";
/// `ENTR_LON_LON_RANCH_0` (`entrance_table.h`), the ending's.
const ENTR_LON_LON_RANCH_0: u16 = 0x157;

/// `En_Jsjutan_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_JSJUTAN, name: "En_Jsjutan", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: "gameplay_keep", schema: &SCHEMA };

pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "the carpet merchant's"), (1, "the ending's")]), "whose carpet");

/// En_Jsjutan's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// The cloth's vertices, 12 rows of 12.
pub const NUM_VERTICES: usize = 144;
const ROW: usize = 12;

/// The bakes, odd frames' then even's: the shadow's and the carpet's.
const BAKES_SHADOW: [&str; 2] = ["En_Jsjutan/shadow_odd", "En_Jsjutan/shadow_even"];
const BAKES_CARPET: [&str; 2] = ["En_Jsjutan/carpet_odd", "En_Jsjutan/carpet_even"];
const VTX_SHADOW: [&str; 2] = ["gShadowOddVtx", "sShadowEvenVtx"];
const VTX_CARPET: [&str; 2] = ["sCarpetOddVtx", "sCarpetEvenVtx"];

const SEG_SHADOW_TEX: u8 = 0x09;
const SEG_COLOR: u8 = 0x0A;
const SEG_MATERIAL: u8 = 0x0B;
/// `gSPSegment(POLY_OPA_DISP++, 0x0C, ..)`.
const SEG_VTX: u8 = 0x0C;
/// `sShadowTex`, which the C fills at the first draw, as the bake has it.
const SHADOW_TEX_ADDR: u32 = (SEG_SHADOW_TEX as u32) << 24;

/// `sShadowMaterialDL`, its texture (in the overlay's `.bss`) on segment 9.
const SHADOW_MATERIAL: [(u32, u32); 14] = [
    (0xE700_0000, 0),
    (0xE300_1001, 0),
    (0xD700_0002, 0xFFFF_FFFF),
    (0xFD90_0000, SHADOW_TEX_ADDR),
    (0xF590_0000, 0x0709_8150),
    (0xE600_0000, 0),
    (0xF300_0000, 0x073F_F200),
    (0xE700_0000, 0),
    (0xF588_0800, 0x0009_8150),
    (0xF200_0000, 0x0007_C0FC),
    (0xFC30_97FF, 0x5FFE_FE38),
    (0xE200_001C, 0xC810_49D8),
    (0xD9F1_FBFF, 0),
    (0xDF00_0000, 0),
];

/// Its bakes.
pub fn bakes() -> Vec<MeshBake> {
    let vertices = |symbol: &str| (SEG_VTX, BakeSegment::BonedVertices { file: OVERLAY.into(), symbol: symbol.into(), bones: (0..NUM_VERTICES as u16).collect() });
    let shadow = (0..2).map(|i| MeshBake {
        name: BAKES_SHADOW[i].into(),
        object: "gameplay_keep".into(),
        segments: vec![
            (SEG_SHADOW_TEX, BakeSegment::Bytes(vec![0xFF; 32 * 64])),
            (SEG_COLOR, BakeSegment::DynamicColor { env: false, prim: true }),
            (SEG_MATERIAL, BakeSegment::Commands(SHADOW_MATERIAL.to_vec())),
            vertices(VTX_SHADOW[i]),
        ],
        prelude: vec![SEG_COLOR, SEG_MATERIAL],
        body: BakeBody::DLists(vec![(OVERLAY.into(), "sModelDL".into())]),
    });
    let carpet = (0..2).map(|i| MeshBake {
        name: BAKES_CARPET[i].into(),
        object: "gameplay_keep".into(),
        segments: vec![vertices(VTX_CARPET[i])],
        prelude: Vec::new(),
        body: BakeBody::DLists(vec![(OVERLAY.into(), "sCarpetMaterialDL".into()), (OVERLAY.into(), "sModelDL".into())]),
    });
    shadow.chain(carpet).collect()
}

/// `Vtx`'s `n.ob` and `n.n`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct JutanVtx {
    pub ob: [i16; 3],
    pub n: [i8; 3],
}

/// A bake's vertices in the file, by bone: places and normals.
type FileVertices = Arc<[(Vec3, Vec3)]>;

/// What's near the carpet and weighs on it, from its middle in its own units (`diffToTracked`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weight {
    pub at: Vec3,
    /// How far around it the cloth bends: Link 2500; the merchant (and all of them in the ending) 3000;
    /// bombs 2000.
    pub reach: f32,
}

pub struct EnJsjutan {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `unk_168`: the height it hangs at.
    pub unk_168: f32,
    pub shadow_alpha: f32,
    /// `unk_170`: the height of the cloth no one stands on.
    pub unk_170: f32,
    /// `unk_174`: falling (never set).
    pub unk_174: bool,
    /// `unk_175`: placed.
    pub unk_175: bool,
    /// The arrays the last draw wrote.
    drawn: usize,
    /// `D_80A8EE10`: the vertices' places across, before they wave (x and z).
    pub rest: [[i16; 2]; NUM_VERTICES],
    /// The overlay's arrays, odd frames' then even's.
    pub carpet: [Vec<JutanVtx>; 2],
    pub shadow: [Vec<JutanVtx>; 2],
    file_carpet: [FileVertices; 2],
    file_shadow: [FileVertices; 2],
    /// `sShadowTex`.
    shadow_image: Option<DrawImage>,
}

/// `Math_Atan2F(x, y)`.
fn atan2f(x: f32, y: f32) -> f32 {
    binang_to_rad(atan2_s(x, y))
}

/// `CLAMP_MAX`ed `(s16)f32`.
fn s16(v: f32) -> i16 {
    v as i32 as i16
}

/// The vertices of a bake as the file has them.
fn file_vertices(play: &PlayState, bake: &str) -> FileVertices {
    let mut v = vec![(Vec3::ZERO, Vec3::Y); NUM_VERTICES];
    match play.assets.as_ref().map(|a| a.pack.bake(bake)) {
        Some(Ok(d)) => {
            for x in d.batches.iter().flat_map(|b| &b.vertices) {
                if let Some(p) = v.get_mut(x.bone as usize) {
                    *p = (x.pos, x.normal);
                }
            }
        }
        Some(Err(e)) => log::error!("En_Jsjutan: bake {bake}: {e:#}"),
        None => {}
    }
    v.into()
}

/// The arrays as the file has them.
fn vertices(file: &FileVertices) -> Vec<JutanVtx> {
    file.iter().map(|(p, _)| JutanVtx { ob: [p.x as i16, p.y as i16, p.z as i16], n: [0; 3] }).collect()
}

/// How a weight `at` bends the cloth at (`x`, `z`), for the height `flat` where nothing does: the height
/// there and the wave's size.
fn bend(w: &Weight, x: i16, z: i16, flat: f32) -> (f32, f32) {
    let (dx, dz) = (x as f32 - w.at.x, z as f32 - w.at.z);
    let dist = (dx * dx + dz * dz).sqrt();
    let near = ((w.reach - dist) / w.reach).max(0.0);
    let height = (w.at.y * near) + ((flat - (flat * near)) - 200.0);
    let amplitude = (100.0 * (dist - 1500.0).max(0.0) * 0.01).min(100.0);
    (height, amplitude)
}

impl EnJsjutan {
    /// `EnJsjutan_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let bg = set_bg_actor(play, &actor, OVERLAY, "sCol", 0);
        actor.scale = Vec3::splat(0.02);
        let file_carpet = BAKES_CARPET.map(|b| file_vertices(play, b));
        let file_shadow = BAKES_SHADOW.map(|b| file_vertices(play, b));
        // unk_164: the shadow's texture, opaque wherever the carpet's texel isn't 0 (written at the first draw).
        let texture = play.assets.as_ref().and_then(|a| a.pack.texture(OVERLAY, "sCarpetTex").map_err(|e| log::error!("En_Jsjutan: {e:#}")).ok());
        let shadow_image = texture.map(|t| {
            let rgba: Vec<u8> = t.texels.chunks_exact(2).flat_map(|c| [if c != [0, 0] { 0xFF } else { 0 }; 4]).collect();
            DrawImage { width: 32, height: 64, rgba: rgba.into() }
        });
        Box::new(EnJsjutan {
            actor,
            bg,
            unk_168: 0.0,
            shadow_alpha: 100.0,
            unk_170: 0.0,
            unk_174: false,
            unk_175: false,
            drawn: 0,
            rest: [[0; 2]; NUM_VERTICES],
            carpet: [vertices(&file_carpet[0]), vertices(&file_carpet[1])],
            shadow: [vertices(&file_shadow[0]), vertices(&file_shadow[1])],
            file_carpet,
            file_shadow,
            shadow_image,
        })
    }

    /// Which arrays a frame's draw writes and draws: odd frames' or even's.
    pub fn buffer(frame: u32) -> usize {
        if frame % 2 != 0 { 0 } else { 1 }
    }

    /// `func_80A89860`: the vertices' places kept, the shadow's heights the floor's under each (0x585 in the
    /// ending).
    fn func_80a89860(&mut self, play: &PlayState) {
        let pos = self.actor.world_pos;
        for i in 0..NUM_VERTICES {
            let v = self.shadow[0][i].ob;
            self.rest[i] = [v[0], v[2]];
            let y = if TYPE.get(self.actor.params) == 1 {
                0x585
            } else {
                self.actor.world_pos.x = v[0] as f32 * 0.02 + pos.x;
                self.actor.world_pos.z = v[2] as f32 * 0.02 + pos.z;
                self.actor.update_bg_check_info_of(&play.col, 10.0, 10.0, 10.0, UPDBGCHECKINFO_FLAG_2, Some(self.bg));
                let y = s16(self.actor.floor_height);
                self.actor.world_pos = pos;
                y
            };
            self.shadow[0][i].ob[1] = y;
            self.shadow[1][i].ob[1] = y;
        }
    }

    /// A place from the carpet's middle, in its units.
    fn from_middle(&self, p: Vec3) -> Vec3 {
        Vec3::new((p.x - self.actor.world_pos.x) * 50.0, (p.y - self.unk_168) * 50.0, (p.z - self.actor.world_pos.z) * 50.0)
    }

    /// On it, or near enough over it.
    fn is_on(at: Vec3) -> bool {
        at.x.abs() < 5500.0 && at.y.abs() < 3000.0 && at.z.abs() < 5500.0
    }

    /// `func_80A89A6C`'s start: Link if he's on it; the merchant, and the ending's two or the first two bombs.
    fn weights(&self, play: &PlayState) -> (Option<Weight>, Vec<Weight>) {
        let link = self.from_middle(player_pos(play));
        let link = Self::is_on(link).then_some(Weight { at: link, reach: 2500.0 });
        let parent = self.actor.parent.and_then(|h| play.actors.actor(h)).map_or(self.actor.world_pos, |a| a.world_pos);
        let mut others = vec![Weight { at: self.from_middle(parent - Vec3::Y * 8.0), reach: 3000.0 }];
        if play.save.entrance_index == ENTR_LON_LON_RANCH_0 && play.save.scene_layer == 8 {
            for id in [crate::en_mk::ACTOR_EN_MK, crate::en_ms::ACTOR_EN_MS] {
                if let Some(a) = play.actors.find(id, ACTORCAT_NPC).and_then(|h| play.actors.actor(h)) {
                    others.push(Weight { at: self.from_middle(a.world_pos), reach: 3000.0 });
                }
            }
        } else {
            let bombs = play.actors.category(ACTORCAT_EXPLOSIVE).iter().filter_map(|&h| play.actors.actor(h)).take(2);
            others.extend(bombs.map(|a| self.from_middle(a.world_pos)).filter(|&at| Self::is_on(at)).map(|at| Weight { at, reach: 2000.0 }));
        }
        (link, others)
    }

    /// `func_80A89A6C`'s waves and normals, for `frame`.
    pub fn wave(&mut self, frame: u32, link: Option<Weight>, others: &[Weight]) {
        let b = Self::buffer(frame);
        self.drawn = b;
        for i in 0..NUM_VERTICES {
            let v = self.carpet[b][i].ob;
            let (mut offset, mut amplitude) = match &link {
                Some(w) => bend(w, v[0], v[2], self.unk_170),
                None => (self.unk_170 - 200.0, 100.0),
            };
            for w in others {
                let (max_offset, max_amplitude) = bend(w, v[0], v[2], self.unk_170);
                offset = offset.min(max_offset);
                amplitude = amplitude.min(max_amplitude);
            }
            let waveform = amplitude * sin_s(frame.wrapping_mul(4000).wrapping_add(i as u32 * 10000) as i16);
            let (carpet, shadow) = (&mut self.carpet[b][i], &mut self.shadow[b][i]);
            if self.unk_174 {
                let floor = s16((shadow.ob[1] as f32 - self.unk_168) * 50.0);
                carpet.ob[1] = s16(offset + waveform).max(floor);
            } else {
                carpet.ob[1] = s16(offset + waveform);
                let [x, z] = self.rest[i];
                carpet.ob[0] = x.wrapping_add(s16(waveform * 0.5));
                carpet.ob[2] = z.wrapping_add(s16(waveform * 0.5));
                shadow.ob[0] = x.wrapping_add(s16(waveform));
                shadow.ob[2] = z.wrapping_add(s16(waveform));
            }
        }
        self.normals(b);
    }

    /// The normals, from the next vertex along each way (the last ones': the one before).
    fn normals(&mut self, b: usize) {
        let c = &mut self.carpet[b];
        let ob = |c: &[JutanVtx], i: usize, k: usize| c[i].ob[k] as f32;
        for i in 0..NUM_VERTICES {
            let y = ob(c, i, 1);
            let (j, dz) = if i % ROW == ROW - 1 { (i - 1, ob(c, i, 2) - ob(c, i - 1, 2)) } else { (i + 1, ob(c, i + 1, 2) - ob(c, i, 2)) };
            let rot_x = atan2f(dz, ob(c, j, 1) - y);
            // @bug (game): dyVtx isn't taken again for the row's neighbour.
            let dy = ob(c, j, 1) - y;
            let dx = if i >= NUM_VERTICES - ROW { ob(c, i, 0) - ob(c, i - ROW, 0) } else { ob(c, i + ROW, 0) - ob(c, i, 0) };
            let rot_z = atan2f(dx, dy);
            let mut m = MtxF::IDENTITY;
            m.rotate_x(rot_x);
            m.rotate_z(rot_z);
            let n = m.mult_vec3f(Vec3::new(0.0, 0.0, 120.0));
            c[i].n = [n.x as i32 as i8, n.y as i32 as i8, n.z as i32 as i8];
        }
    }

    /// The rest of `func_80A89A6C`: it hangs there, its shadow by the time of day; or falls.
    fn hang(&mut self, day_time: u16) {
        if !self.unk_174 {
            self.actor.velocity.y = 0.0;
            self.actor.world_pos.y = self.unk_168;
            let t = if day_time >= 0x8000 { 0xFFFF - day_time } else { day_time };
            self.shadow_alpha = (t as f32 * 0.00275) + 10.0;
            self.unk_170 = 1000.0;
        } else {
            let step = self.actor.velocity.y;
            approach_f(&mut self.actor.world_pos.y, self.unk_168 - 1000.0, 1.0, step);
            approach_f(&mut self.actor.velocity.y, 5.0, 1.0, 0.5);
            approach_f(&mut self.shadow_alpha, 0.0, 1.0, 3.0);
            approach_f(&mut self.unk_170, -5000.0, 1.0, 100.0);
        }
    }

    /// The bones that put a file's vertices where they were written, turned to their normals.
    fn bones(file: &FileVertices, values: &[f32]) -> Vec<Mat4> {
        values
            .chunks_exact(6)
            .zip(file.iter())
            .map(|(v, &(p0, n0))| {
                let (n, n0) = (Vec3::new(v[3], v[4], v[5]).normalize_or_zero(), n0.normalize_or_zero());
                let r = if n == Vec3::ZERO || n0 == Vec3::ZERO { Quat::IDENTITY } else { Quat::from_rotation_arc(n0, n) };
                Mat4::from_translation(Vec3::new(v[0], v[1], v[2])) * Mat4::from_quat(r) * Mat4::from_translation(-p0)
            })
            .collect()
    }
}

impl ActorImpl for EnJsjutan {
    actor_base!();
    dyna_base!();

    /// `EnJsjutan_Update`: it rocks (its collision; the cloth is drawn level).
    fn update(&mut self, play: &mut PlayState) {
        self.actor.shape_rot.x = (sin_s(play.gameplay_frames.wrapping_mul(3000) as i16) * 300.0) as i16;
        self.actor.shape_rot.z = (cos_s(play.gameplay_frames.wrapping_mul(3500) as i16) * 300.0) as i16;
    }

    /// `EnJsjutan_Draw`'s writes.
    fn draw_update(&mut self, play: &mut PlayState) {
        let parent = self.actor.parent.and_then(|h| play.actors.actor(h)).map(|a| (a.world_pos, a.shape_rot.y));
        if let Some((at, yaw)) = parent {
            if TYPE.get(self.actor.params) == 1 {
                self.actor.world_pos = at;
                self.unk_168 = at.y;
                if !self.unk_175 {
                    self.unk_175 = true;
                    self.func_80a89860(play);
                }
            } else if !self.unk_175 {
                self.unk_175 = true;
                self.actor.world_pos = Vec3::new(sin_s(yaw) * 60.0 + at.x, (at.y + 5.0) - 10.0, cos_s(yaw) * 60.0 + at.z);
                self.unk_168 = self.actor.world_pos.y;
                self.func_80a89860(play);
            }
        }
        let (link, others) = self.weights(play);
        self.wave(play.gameplay_frames, link, &others);
        self.hang(play.save.day_time);
    }

    /// The arrays drawn (`switches`) and what they hold (`values`: the shadow's vertices, then the carpet's,
    /// six each), the shadow's alpha.
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.pos = Vec3::new(self.actor.world_pos.x, self.unk_168, self.actor.world_pos.z);
        rs.angles = vec![self.shadow_alpha as i16];
        let b = self.drawn;
        rs.switches = vec![b as u32];
        rs.values = self.shadow[b].iter().chain(&self.carpet[b]).flat_map(|x| [x.ob[0] as f32, x.ob[1] as f32, x.ob[2] as f32, x.n[0] as f32, x.n[1] as f32, x.n[2] as f32]).collect();
        rs
    }

    /// `EnJsjutan_Draw`: the shadow 3 over the origin's height (its vertices hold the floor's), the carpet 3
    /// over where it hangs.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [b] = rs.switches.as_slice() else { return };
        let b = *b as usize & 1;
        let (shadow, carpet) = rs.values.split_at(rs.values.len().min(NUM_VERTICES * 6));
        let s = self.actor.scale;
        let alpha = rs.angles.first().copied().unwrap_or(0).clamp(0, 255) as u8;
        let mut segments = SegmentValues::default();
        segments.prim[SEG_COLOR as usize] = Some([0, 0, 0, alpha]);
        let texture_images = self.shadow_image.iter().map(|image| SourceImage { source: SHADOW_TEX_ADDR, image: image.clone() }).collect();
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKES_SHADOW[b])),
            transform: Mat4::from_translation(Vec3::new(rs.pos.x, 3.0, rs.pos.z)) * Mat4::from_scale(Vec3::new(s.x, 1.0, s.z)),
            bones: Self::bones(&self.file_shadow[b], shadow),
            params: DrawParams { segments: Some(segments), texture_images, ..Default::default() },
        });
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKES_CARPET[b])),
            transform: Mat4::from_translation(rs.pos + Vec3::Y * 3.0) * Mat4::from_scale(s),
            bones: Self::bones(&self.file_carpet[b], carpet),
            params: Default::default(),
        });
    }
}
