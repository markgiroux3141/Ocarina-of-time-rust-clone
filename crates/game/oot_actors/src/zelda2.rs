//! `object_zl2`'s Zelda, grown up, for the two actors that draw her: `En_Zl2` and `En_Zl3`.
//!
//! The hair's seven pieces are matrices the draw makes (segment 0xC, `func_80B4F45C` and
//! `func_80B5458C`, the same code but for how each angle's held): each angle has a speed, swings after
//! her head as it turns and comes to rest again. Here bones 14 to 20, after the skeleton's own.
//!
//! The meshes are named for `En_Zl3`, the first of them ported.

use eng_gfx::{BoneId, DrawCmd, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{RenderState, actor_draw_matrix};
use oot_game::sys_matrix::MtxF;

pub const OBJECT: &str = "object_zl2";
pub const SKEL: &str = "gZelda2Skel";

/// `sEyeTextures` (`En_Zl3` has the first seven).
pub const EYE_TEXTURES: [&str; 9] = [
    "gZelda2EyeOpenTex",
    "gZelda2EyeHalfTex",
    "gZelda2EyeShutTex",
    "gZelda2Eye03Tex",
    "gZelda2Eye04Tex",
    "gZelda2Eye05Tex",
    "gZelda2Eye06Tex",
    "gZelda2Eye07Tex",
    "gZelda2Eye08Tex",
];
/// `sMouthTextures`.
pub const MOUTH_TEXTURES: [&str; 3] = ["gZelda2MouthSeriousTex", "gZelda2MouthHappyTex", "gZelda2MouthOpenTex"];
/// The one pair of eyes that differ (`func_80B5149C`'s 7 and 8), by the first's index.
const EYE_PAIR: usize = 7;

/// The skeleton's limbs, and the hair's matrices after them.
pub const LIMB_COUNT: usize = 14;
pub const HAIR_COUNT: usize = 7;

/// Her textures' segments, the setup list's (`ACTOR_SETUP_OPA_DL`, empty, or `gActorSetupXluDL`), the
/// hair's, and the env colour's (run before the skeleton; the port's own).
const SEG_EYES: u8 = 0x08;
const SEG_EYES_2: u8 = 0x09;
const SEG_MOUTH: u8 = 0x0A;
pub const SEG_SETUP: u8 = 0x0B;
const SEG_HAIR: u8 = 0x0C;
const SEG_ALPHA: u8 = 0x0E;

/// What her meshes' names start with.
pub const BAKE_PREFIX: &str = "En_Zl3/";

/// A mesh's name: its pass, eyes and mouth.
pub fn bake_name(xlu: bool, eye: i16, mouth: i16) -> String {
    format!("{BAKE_PREFIX}{}_eye{eye}_mouth{mouth}", if xlu { "xlu" } else { "opa" })
}

/// `ACTOR_SETUP_OPA_DL`: empty.
pub fn setup_opa() -> BakeSegment {
    BakeSegment::Commands(vec![(0xDF00_0000, 0)])
}

/// Her meshes: every eyes and mouth, both opaque and translucent (`En_Zl2` can go in any face).
pub fn bakes() -> Vec<MeshBake> {
    let tex = |symbol: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: symbol.into() };
    let mut v = Vec::new();
    for xlu in [false, true] {
        for eye in 0..=EYE_PAIR {
            for (mouth, mouth_tex) in MOUTH_TEXTURES.iter().enumerate() {
                v.push(MeshBake {
                    name: bake_name(xlu, eye as i16, mouth as i16),
                    object: OBJECT.into(),
                    segments: vec![
                        (SEG_EYES, tex(EYE_TEXTURES[eye])),
                        // (func_80B525D4, translucent, has the first eye's on both.)
                        (SEG_EYES_2, tex(EYE_TEXTURES[if eye == EYE_PAIR && !xlu { eye + 1 } else { eye }])),
                        (SEG_MOUTH, tex(mouth_tex)),
                        (SEG_SETUP, if xlu { BakeSegment::Commands(crate::demo_sa::actor_setup_xlu_dl()) } else { setup_opa() }),
                        (SEG_HAIR, BakeSegment::Matrices((LIMB_COUNT..LIMB_COUNT + HAIR_COUNT).map(|b| b as BoneId).collect())),
                        (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                    ],
                    prelude: vec![SEG_ALPHA],
                    body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
                });
            }
        }
    }
    v
}

/// `Matrix_MtxFToYXZRotS` before each of the hair's pieces, `turn`'s angles (`Matrix_RotateZYX`) on it,
/// and the piece's own offset: the seven matrices, from her head's.
pub fn hair_matrices(head: MtxF, mut turn: impl FnMut(usize, &MtxF) -> [i16; 3]) -> [MtxF; HAIR_COUNT] {
    let mut out = [head; HAIR_COUNT];
    // Each: where it hangs from (her head, at an offset, or the piece before), then its offset.
    const PIECES: [(Option<[f32; 3]>, [f32; 3]); HAIR_COUNT] = [
        (Some([362.0, -133.0, 0.0]), [-188.0, -184.0, 0.0]),
        (None, [-410.0, -184.0, 0.0]),
        (None, [-1019.0, -26.0, 0.0]),
        (Some([467.0, 265.0, 389.0]), [-427.0, -1.0, -3.0]),
        (None, [-446.0, -52.0, 84.0]),
        (Some([467.0, 265.0, -389.0]), [-427.0, -1.0, 3.0]),
        (None, [-446.0, -52.0, -84.0]),
    ];
    let mut m = head;
    for (i, (from, offset)) in PIECES.iter().enumerate() {
        if let Some([x, y, z]) = *from {
            m = head;
            m.translate(x, y, z);
        }
        let [x, y, z] = turn(i, &m);
        m.rotate_zyx(x, y, z);
        m.translate(offset[0], offset[1], offset[2]);
        out[i] = m;
    }
    out
}

/// The hair at rest: how far each piece (bones `LIMB_COUNT` on) hangs from her head (0-based limb
/// `LIMB_COUNT - 1`), as `func_80B5944C` has it. What exporting the model alone needs.
pub fn hair_at_rest() -> [Vec3; HAIR_COUNT] {
    hair_matrices(MtxF::from_mat4(Mat4::IDENTITY), |_, _| [0; 3]).map(|m| m.mult_vec3f(Vec3::ZERO))
}

/// What differs between the two actors' hair, by what she's doing. An angle's held by moving `angle`
/// and its speed.
pub trait HairRules {
    /// The axes (x, y, z) each piece turns about: the others' angles stay 0.
    fn axes(&self, piece: usize) -> [bool; 3];
    /// Whether angle `idx`, about y, swings with her head's turn.
    fn y_swings(&self, _idx: usize) -> bool {
        true
    }
    /// Angle `idx`, about y, held: `y` is her head's.
    fn hold_y(&self, _idx: usize, _y: i32, _angle: &mut i32, _speed: &mut i32) {}
    /// Whether angle `idx`, about z, swings against her head's turn, and by a tenth.
    fn z_swings_back(&self, _idx: usize) -> bool {
        false
    }
    /// Angle `idx`, about z, held: `rest` is where it hangs.
    fn hold_z(&self, idx: usize, rest: i32, angle: &mut i32, speed: &mut i32);
}

/// Her hair's state: each angle's (three a piece) speed, turn, and what her head's was last, and
/// whether it's been drawn yet.
pub struct Hair<'a> {
    pub speed: &'a mut [i16; 24],
    pub angle: &'a mut [i16; 24],
    pub last: &'a mut [i16; 24],
    pub drawn: bool,
}

/// How far the head's turned since: `v - last`, the short way round.
fn turned(v: i16, last: i16) -> i32 {
    let d = v as i32 - last as i32;
    if d.abs() > 0x8000 { d + if v > 0 { -0x10000 } else { 0x10000 } } else { d }
}

impl Hair<'_> {
    /// `func_80B4EE38`, `func_80B53980`: angle `idx`, about y.
    fn y(&mut self, y: i16, idx: usize, rules: &impl HairRules) {
        if self.drawn {
            let y32 = y as i32;
            let mut speed = self.speed[idx] as i32;
            let mut angle = y.wrapping_add(self.angle[idx]) as i32;
            let d = turned(y, self.last[idx]);
            if rules.y_swings(idx) && d != 0 {
                speed += (d - speed) / 16;
            }
            if speed != 0 {
                speed -= speed / 10;
            }
            let off = |angle: i32| (angle - y32) as i16 as i32;
            if off(angle) != 0 {
                speed -= off(angle) / 50;
            }
            angle += speed;
            if self.speed[idx] as i32 * speed <= 0 && off(angle) > -0x64 && off(angle) < 0x64 {
                angle = y32;
                speed = 0;
            }
            rules.hold_y(idx, y32, &mut angle, &mut speed);
            self.speed[idx] = speed as i16;
            self.angle[idx] = (angle - y32) as i16;
        }
        self.last[idx] = y;
    }

    /// `func_80B4EF64`, `func_80B53B64`: angle `idx`, about z.
    fn z(&mut self, z: i16, idx: usize, rules: &impl HairRules) {
        let rest: i32 = match idx {
            2 => 15000,
            5 => 13000,
            8 => 12000,
            _ => 0x4000,
        };
        if self.drawn {
            let mut speed = self.speed[idx] as i32;
            let mut angle = z.wrapping_add(self.angle[idx]) as i32;
            let d = turned(z, self.last[idx]) + (self.speed[idx - 2] as i32).abs() / 3;
            if d != 0 {
                if rules.z_swings_back(idx) {
                    speed -= (d - speed) / 10;
                } else {
                    speed += (d - speed) / 16;
                }
            }
            if speed != 0 {
                speed -= speed / 10;
            }
            let off = |angle: i32| (angle - rest) as i16 as i32;
            if off(angle) != 0 {
                speed -= off(angle) / 50;
            }
            angle += speed;
            if self.speed[idx] as i32 * speed <= 0 && off(angle) > -100 && off(angle) < 100 {
                angle = rest;
                speed = 0;
            }
            rules.hold_z(idx, rest, &mut angle, &mut speed);
            self.speed[idx] = speed as i16;
            self.angle[idx] = (angle - z as i32) as i16;
        }
        self.last[idx] = z;
    }

    /// `func_80B4F230`, `func_80B54360`: angle `idx`, about x.
    fn x(&mut self, x: i16, idx: usize) {
        if self.drawn {
            let x32 = x as i32;
            let mut angle = self.angle[idx] as i32 - x32;
            let off = angle as i16 as i32;
            let mut speed = self.speed[idx] as i32;
            let side = self.speed[idx - 1] as i32;
            let side = match idx {
                1 | 4 | 7 => side,
                10 | 13 => side.abs(),
                _ => -side.abs(),
            };
            let d = turned(x, self.last[idx]) + side / 3;
            if d != 0 {
                speed += (d - speed) / 16;
            }
            if speed != 0 {
                speed -= speed / 10;
            }
            if off != 0 {
                speed -= off / 50;
            }
            angle += speed;
            if self.speed[idx] as i32 * speed <= 0 && off > -0x64 && off < 0x64 {
                angle = 0;
                speed = 0;
            }
            self.speed[idx] = speed as i16;
            self.angle[idx] = (x32 + angle) as i16;
        }
        self.last[idx] = x;
    }

    /// `func_80B4F45C`, `func_80B5458C`: each piece's angles moved on from where her head, in the
    /// world, has it.
    pub fn update(&mut self, head: MtxF, rules: &impl HairRules) {
        hair_matrices(head, |i, m| {
            let [x, y, z] = m.to_yxz_rot_s(false);
            let at = i * 3;
            let [about_x, about_y, about_z] = rules.axes(i);
            if about_y {
                self.y(y, at, rules);
            }
            if about_x {
                self.x(x, at + 1);
            }
            if about_z {
                self.z(z, at + 2, rules);
            }
            [self.angle[at], self.angle[at + 1], self.angle[at + 2]]
        });
    }
}

/// `SkelAnime_DrawFlex` as `func_80B4F45C` and `func_80B5458C` have it: the skeleton's `bones` at `rs`,
/// the hair from `head` by its `angles`; `alpha` is the env colour's.
pub fn draw_cmd(rs: &RenderState, mut bones: Vec<Mat4>, head: Mat4, angles: &[i16], xlu: bool, eye: i16, mouth: i16, alpha: i32) -> DrawCmd {
    let at = |i: usize| angles.get(i).copied().unwrap_or(0);
    bones.extend(hair_matrices(MtxF::from_mat4(head), |i, _| [at(i * 3), at(i * 3 + 1), at(i * 3 + 2)]).iter().map(|m| m.to_mat4()));
    let mut sv = SegmentValues::default();
    sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, if xlu { alpha.clamp(0, 255) as u8 } else { 255 }]);
    DrawCmd {
        mesh: MeshKey::named(keys::bake(&bake_name(xlu, eye, mouth))),
        transform: actor_draw_matrix(rs),
        bones,
        params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() },
    }
}
