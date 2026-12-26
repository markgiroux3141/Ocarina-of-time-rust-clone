//! `Boss_Sst`'s effects (`effects[]` of `ovl_Boss_Sst/z_boss_sst.c`: `BossSst_Spawn*`,
//! `BossSst_IceShatter`, `BossSst_UpdateEffects`, `BossSst_DrawEffects`): 18 slots in the head and in
//! each hand, all of one kind at a time (`effectMode`).
//!
//! - **Ice** (`BONGO_ICE`): the crystals growing on a frozen hand, the first at once and then one
//!   every other frame from the last down: those on the corners of a cube round its first sphere (17
//!   to 11), then those on its spheres (10 to 1), at places relative to the hand; shattered (`effects[0].status` 1) they fly off. Or, on the hand that breaks the
//!   ice, 18 shards at each blow.
//! - **The shock wave** (`BONGO_SHOCKWAVE`): a slam's three rings of violet fire, spreading.
//! - **The shadow** (`BONGO_SHADOW`): what the head and the hands melt into, three spots of it for the
//!   head and one a hand, up to a `status` of -1; spreading by `status` a frame, or fading once it's 0.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, f2s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor_ctx::{ActorHandle, audio_play_actor_sfx_at, audio_play_actor_sfx2};
use oot_game::audio::sfx::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::sys_matrix::MtxF;

use crate::boss_sst::{BONGO_HEAD, BossSst, NA_SE_EN_SHADEST_HAND_WAVE, NA_SE_EN_SHADEST_LAST, OBJECT, OVERLAY, PART};

/// `BOSS_SST_EFFECT_COUNT`.
pub const BOSS_SST_EFFECT_COUNT: usize = 18;

/// `BossSstEffectMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EffectMode {
    /// `BONGO_NULL`.
    #[default]
    Null,
    /// `BONGO_ICE`.
    Ice,
    /// `BONGO_SHOCKWAVE`.
    Shockwave,
    /// `BONGO_SHADOW`.
    Shadow,
}

/// `BossSstEffect`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BossSstEffect {
    pub pos: Vec3,
    pub vel: Vec3,
    pub rot: [i16; 3],
    pub scale: u16,
    /// `move`: ice, whether it's there; a ring, its frames left.
    pub mov: i16,
    pub status: i16,
    pub alpha: u8,
}

/// The segments the draw binds: 8 the scroll, and its colours on segments of their own.
const SEG_SCROLL: u8 = 0x08;
const SEG_PRIM: u8 = 0x0A;
const SEG_ENV: u8 = 0x0B;

pub const BAKE_ICE: &str = "Boss_Sst/ice";
pub const BAKE_SHOCKWAVE: &str = "Boss_Sst/shockwave";
pub const BAKE_SHADOW: &str = "Boss_Sst/shadow";

/// `gDPSetPrimColor(minLevel, lodFrac, ..)` with the draw's colour: `ml` its first word's low half.
pub(crate) fn prim(seg: u8, ml: u32) -> (u8, BakeSegment) {
    (seg, BakeSegment::Dynamic(vec![(0xFA00_0000 | ml, 0xFFFF_FFFF), (0xDF00_0000, 0)]))
}

/// `gDPSetEnvColor(..)` with the draw's colour.
pub(crate) fn env(seg: u8) -> (u8, BakeSegment) {
    (seg, BakeSegment::Dynamic(vec![(0xFB00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]))
}

/// The ice's `Gfx_TwoTexScroll`.
fn ice_scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, f % 256, 0x20, 0x10, 1, 0, f.wrapping_mul(2) % 256, 0x40, 0x20)
}

/// The rings' (`(gameplayFrames * -15) % 256`, unsigned).
fn shockwave_scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, f % 128, 0, 0x20, 0x40, 1, 0, f.wrapping_mul(15).wrapping_neg() % 256, 0x20, 0x40)
}

/// `BossSst_DrawEffects`' meshes, after `Gfx_SetupDL_25Xlu`.
pub fn bakes() -> Vec<MeshBake> {
    let list = |file: &str, symbol: &str| (file.to_string(), symbol.to_string());
    vec![
        // gBongoIceCrystalDL is the material alone, with the prim colour its own.
        MeshBake {
            name: BAKE_ICE.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(ice_scroll(0))), env(SEG_ENV)],
            prelude: vec![SEG_ENV],
            body: BakeBody::DLists(vec![list(OBJECT, "gBongoIceCrystalDL"), list(OBJECT, "gBongoIceShardDL")]),
        },
        MeshBake {
            name: BAKE_SHOCKWAVE.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(shockwave_scroll(0))), prim(SEG_PRIM, 0x8080), env(SEG_ENV)],
            prelude: vec![SEG_PRIM, SEG_ENV],
            body: BakeBody::DLists(vec![list("gameplay_keep", "gEffFireCircleDL")]),
        },
        MeshBake {
            name: BAKE_SHADOW.into(),
            object: OBJECT.into(),
            segments: vec![prim(SEG_PRIM, 0x80), env(SEG_ENV)],
            prelude: vec![SEG_PRIM, SEG_ENV],
            body: BakeBody::DLists(vec![list(OVERLAY, "sShadowDL")]),
        },
    ]
}

impl BossSst {
    /// `BossSst_SpawnHeadShadow`: three spots under it, up to `effects[3]`.
    pub(crate) fn spawn_head_shadow(&mut self) {
        // shadowOffset.
        const SHADOW_OFFSET: [Vec3; 3] = [Vec3::new(0.0, 0.0, 340.0), Vec3::new(-160.0, 0.0, 250.0), Vec3::new(160.0, 0.0, 250.0)];
        self.effect_mode = EffectMode::Shadow;
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let at = self.actor.world_pos;
        for (shadow, o) in self.effects.iter_mut().zip(SHADOW_OFFSET) {
            shadow.pos = Vec3::new(at.x + (sn * o.z) + (cs * o.x), 0.0, at.z + (cs * o.z) - (sn * o.x));
            shadow.scale = 1450;
            shadow.alpha = 254;
            shadow.status = 65;
        }
        self.effects[3].status = -1;
    }

    /// `BossSst_SpawnHandShadow`: one, 30 to its side.
    pub(crate) fn spawn_hand_shadow(&mut self) {
        self.effect_mode = EffectMode::Shadow;
        let (yaw, at, side) = (self.actor.shape_rot.y, self.actor.world_pos, self.action_var as f32);
        let e = &mut self.effects[0];
        e.pos = Vec3::new(at.x + (cos_s(yaw) * 30.0 * side), at.y, at.z - (sin_s(yaw) * 30.0 * side));
        e.scale = 2300;
        e.alpha = 254;
        e.status = 5;
        self.effects[1].status = -1;
    }

    /// `BossSst_SpawnShockwave`: three rings of 18, 20 and 22 frames.
    pub(crate) fn spawn_shockwave(&mut self, play: &mut PlayState) {
        let mut scale: i32 = 120;
        let mut alpha: i32 = 250;
        audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_HAND_WAVE);
        self.effect_mode = EffectMode::Shockwave;
        for i in 0..3 {
            let shockwave = &mut self.effects[i];
            shockwave.pos = self.actor.world_pos;
            shockwave.mov = (i as i16 + 9) * 2;
            shockwave.scale = scale as u16;
            shockwave.alpha = (alpha / shockwave.mov as i32) as u8;
            scale -= 50;
            alpha -= 25;
        }
    }

    /// `BossSst_SpawnIceCrystal`: crystal `index` on the hand.
    pub(crate) fn spawn_ice_crystal(&mut self, play: &mut PlayState, index: usize) {
        let center = |i: usize| self.collider_jnt_sph.elements.get(i).map_or(Vec3::ZERO, |e| Vec3::from(e.dim.world_sphere.center.map(f32::from)));
        let mut pos = if index < 11 {
            center(index) - if index == 0 { Vec3::splat(25.0) } else { Vec3::ZERO }
        } else {
            let side = |bit: usize| if (index - 11) & bit != 0 { 25.0 } else { -25.0 };
            Vec3::new(side(1), side(2), side(4)) + center(0)
        };
        pos -= self.actor.world_pos;
        let mut r = || play.rand.zero_one();
        let rot = [f2s(r() * 65536.0), f2s(r() * 65536.0), f2s(r() * 65536.0)];
        let vel = Vec3::new((r() * 0.06 + 0.12) * pos.x, r() * 15.0 + 5.0, (r() * 0.06 + 0.12) * pos.z);
        self.effects[index] = BossSstEffect { pos, vel, rot, scale: 4000, mov: 1, status: 0, alpha: 120 };
        if index.is_multiple_of(2) {
            audio_play_actor_sfx2(play, NA_SE_PL_FREEZE_S);
        }
    }

    /// `BossSst_SpawnIceShard`: 18 shards off the ice, from in front of the fist.
    pub(crate) fn spawn_ice_shard(&mut self, play: &mut PlayState) {
        self.effect_mode = EffectMode::Ice;
        let (r, at) = (self.actor.shape_rot, self.actor.world_pos);
        let off_xz = cos_s(r.x) * 50.0;
        let pos = Vec3::new(cos_s(r.y) * off_xz + at.x, sin_s(r.x) * 50.0 + at.y - 10.0, sin_s(r.y) * off_xz + at.z);
        for ice in &mut self.effects {
            let rand = &mut play.rand;
            let rot = [f2s(rand.zero_one() * 65536.0), f2s(rand.zero_one() * 65536.0), f2s(rand.zero_one() * 65536.0)];
            let vel = Vec3::new(rand.centered_float(20.0), rand.zero_one() * 10.0 + 3.0, rand.centered_float(20.0));
            let scale = (rand.zero_one() * 200.0 + 400.0) as u16;
            *ice = BossSstEffect { pos, vel, rot, scale, mov: 1, status: 1, alpha: 120 };
        }
    }

    /// `BossSst_IceShatter`'s part in the hand itself: the crystals let go where they are.
    pub(crate) fn shatter(&mut self) {
        self.effects[0].status = 1;
        let at = self.actor.world_pos;
        for ice in self.effects.iter_mut().filter(|e| e.mov != 0) {
            ice.pos += at;
        }
    }

    /// `BossSst_UpdateEffects`.
    pub(crate) fn update_effects(&mut self, play: &mut PlayState) {
        match self.effect_mode {
            EffectMode::Null => {}
            EffectMode::Ice => {
                if self.effects[0].status != 0 {
                    for e in self.effects.iter_mut().filter(|e| e.mov != 0) {
                        e.pos += e.vel;
                        e.alpha = e.alpha.wrapping_sub(3);
                        e.vel.y -= 1.0;
                        for (r, d) in e.rot.iter_mut().zip([0xD00, 0x1100, 0x1500]) {
                            *r = r.wrapping_add(d);
                        }
                    }
                }
                if self.effects[0].alpha == 0 {
                    self.effect_mode = EffectMode::Null;
                }
            }
            EffectMode::Shockwave => {
                for (i, e) in self.effects.iter_mut().take(3).enumerate() {
                    e.scale = e.scale.wrapping_add((e.mov * 2).min(20) as u16 + i as u16);
                    if e.mov != 0 {
                        e.mov -= 1;
                    }
                }
                if self.effects[0].mov == 0 {
                    self.effect_mode = EffectMode::Null;
                }
            }
            EffectMode::Shadow => {
                if PART.get(self.actor.params) == BONGO_HEAD {
                    self.set_center(play);
                    self.head_sfx(play, NA_SE_EN_SHADEST_LAST - SFX_FLAG);
                }
                for e in self.effects.iter_mut().take_while(|e| e.status != -1) {
                    if e.status == 0 {
                        e.alpha = e.alpha.wrapping_sub(2);
                    } else {
                        e.scale = e.scale.wrapping_add(e.status as u16);
                    }
                    e.scale = e.scale.min(10000);
                }
            }
        }
    }

    /// The effects as `draw_effects` wants them: the kind, `gameplayFrames`, whether the ice hangs
    /// on the hand, the env colour's alpha, then each (`FX_LEN`).
    pub(crate) fn effect_words(&self, frames: u32) -> Vec<u32> {
        let (count, kind) = match self.effect_mode {
            EffectMode::Null => return vec![0],
            EffectMode::Ice => (BOSS_SST_EFFECT_COUNT, 1),
            EffectMode::Shockwave => (3, 2),
            EffectMode::Shadow => (self.effects.iter().position(|e| e.status == -1).unwrap_or(BOSS_SST_EFFECT_COUNT), 3),
        };
        let mut v = vec![kind, frames, (self.effects[0].status == 0) as u32, self.effects[0].alpha as u32];
        for (i, e) in self.effects.iter().take(count).enumerate() {
            if self.effect_mode != EffectMode::Shadow && e.mov == 0 {
                continue;
            }
            // The rings' alpha * move, and which of the three (its height).
            let extra = match self.effect_mode {
                EffectMode::Shockwave => ((e.alpha as i32 * e.mov as i32) as u8 as u32) | (i as u32) << 8,
                _ => 0,
            };
            v.extend([e.pos.x.to_bits(), e.pos.y.to_bits(), e.pos.z.to_bits(), e.scale as u32, e.rot[0] as u16 as u32, e.rot[1] as u16 as u32, e.rot[2] as u16 as u32, extra]);
        }
        v
    }
}

const FX_HEADER: usize = 4;
const FX_LEN: usize = 8;

/// `BossSst_IceShatter` of hand `h` (not the one updating), with its sound there.
pub(crate) fn ice_shatter(play: &mut PlayState, h: Option<ActorHandle>) {
    if let Some(h) = h {
        audio_play_actor_sfx_at(play, h, NA_SE_PL_ICE_BROKEN);
        if let Some(s) = play.actors.downcast_mut::<BossSst>(h) {
            s.shatter();
        }
    }
}

/// `BossSst_DrawEffects`, `at` the actor's position. (`func_8003435C`'s highlights: the renderer
/// reads them from the view.)
pub(crate) fn draw_effects(words: &[u32], at: Vec3, out: &mut DrawOut) {
    // (No effects: the one word, 0.)
    let [kind, frames, hanging, alpha, ref effects @ ..] = *words else { return };
    let mut sv = SegmentValues::default();
    let bake = match kind {
        1 => {
            sv.read(SEG_SCROLL, &ice_scroll(frames));
            sv.env[SEG_ENV as usize] = Some([0, 50, 100, alpha as u8]);
            BAKE_ICE
        }
        2 => {
            sv.read(SEG_SCROLL, &shockwave_scroll(frames));
            sv.env[SEG_ENV as usize] = Some([30, 0, 30, 0]);
            BAKE_SHOCKWAVE
        }
        _ => {
            sv.prim[SEG_PRIM as usize] = Some([10, 10, 80, 0]);
            sv.env[SEG_ENV as usize] = Some([10, 10, 10, alpha as u8]);
            BAKE_SHADOW
        }
    };
    debug_assert_eq!((words.len() - FX_HEADER) % FX_LEN, 0);
    for e in effects.chunks_exact(FX_LEN) {
        let mut pos = Vec3::new(f32::from_bits(e[0]), f32::from_bits(e[1]), f32::from_bits(e[2]));
        let scale = e[3] as f32 * 0.001;
        let transform: Mat4 = match kind {
            1 => {
                if hanging != 0 {
                    pos += at;
                }
                let mut m = MtxF::set_translate(pos.x, pos.y, pos.z);
                m.rotate_zyx(e[4] as i16, e[5] as i16, e[6] as i16);
                m.scale(scale, scale, scale);
                m.to_mat4()
            }
            2 => {
                sv.prim[SEG_PRIM as usize] = Some([30, 0, 30, e[7] as u8]);
                let scale_y = 0.005 - 0.001 * (e[7] >> 8) as f32;
                Mat4::from_translation(pos) * Mat4::from_scale(Vec3::new(scale, scale_y, scale))
            }
            _ => Mat4::from_translation(pos) * Mat4::from_scale(Vec3::new(scale, 1.0, scale)),
        };
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv.clone()), ..Default::default() } });
    }
}
