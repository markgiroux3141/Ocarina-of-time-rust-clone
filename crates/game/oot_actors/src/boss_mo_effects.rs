//! `Boss_Mo`'s particles (`sEffects` of `ovl_Boss_Mo/z_boss_mo.c`: `BossMo_Spawn*`,
//! `BossMo_UpdateEffects`, `BossMo_DrawEffects`): 300 slots the core and both tentacles share.
//! The core's update moves them and its draw draws them, kind by kind.
//!
//! - **Ripples** (`MO_FX_SMALL_RIPPLE`, `MO_FX_BIG_RIPPLE`): rings on the water, spreading to
//!   their size; the big ones (from 300 up) fade in first. While Morpha dies they stay at the
//!   water's level.
//! - **Droplets** (`MO_FX_DROPLET`): water in the air, stretching as it falls. On the platforms,
//!   the rim or the bottom it becomes a wet spot (`MO_FX_WET_SPOT`), on the water a small ripple.
//!   A splash's (`MO_FX_SPLASH`) leave a trail of shrinking ones (`MO_FX_SPLASH_TRAIL`).
//! - **Bubbles** (`MO_FX_BUBBLE`): behind the core, up to the water's surface; or drawn in by a
//!   tentacle's root (`targetPos`).

use std::f32::consts::PI;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, f2s};
use glam::{Mat4, Vec3};
use oot_game::actor_ctx::ActorHandle;
use oot_game::gbi::{Dl, setup_dl};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, Rand, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::boss_mo::{BossMo, MO_DEATH_START, OBJECT, st, water_level};

/// `BossMoEffectType`.
pub const MO_FX_NONE: u8 = 0;
pub const MO_FX_SMALL_RIPPLE: u8 = 1;
pub const MO_FX_BIG_RIPPLE: u8 = 2;
pub const MO_FX_DROPLET: u8 = 3;
pub const MO_FX_SPLASH: u8 = 4;
pub const MO_FX_SPLASH_TRAIL: u8 = 5;
pub const MO_FX_WET_SPOT: u8 = 6;
pub const MO_FX_BUBBLE: u8 = 7;

/// `BOSS_MO_EFFECT_COUNT`.
pub const BOSS_MO_EFFECT_COUNT: usize = 300;
/// The spawners' limits: droplets and small ripples look at 290 slots, bubbles at 280.
pub const DROPLET_LIMIT: usize = 290;
pub const BUBBLE_LIMIT: usize = 280;

/// `fwork[]`'s indices.
const MO_FX_MAX_SIZE: usize = 0;
const MO_FX_SHIMMER: usize = 0;
const MO_FX_SUCTION: usize = 0;
const MO_FX_SPREAD_RATE: usize = 1;
const MO_FX_STRETCH: usize = 1;
const MO_FX_MAX_SCALE: usize = 1;

/// The bottom of the room, and where a droplet stops on it.
const FLOOR_Y: f32 = -280.0;

/// `BossMoEffect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossMoEffect {
    pub pos: Vec3,
    pub vel: Vec3,
    pub accel: Vec3,
    pub ty: u8,
    pub timer: u8,
    pub stop_timer: u8,
    pub alpha: i16,
    pub ripple_mode: i16,
    pub max_alpha: i16,
    pub scale: f32,
    pub fwork: [f32; 2],
    /// `targetPos`: a tentacle and which of its `tentPos`.
    pub target_pos: Option<(ActorHandle, u8)>,
}

impl BossMoEffect {
    pub const NONE: BossMoEffect = BossMoEffect {
        pos: Vec3::ZERO,
        vel: Vec3::ZERO,
        accel: Vec3::ZERO,
        ty: MO_FX_NONE,
        timer: 0,
        stop_timer: 0,
        alpha: 0,
        ripple_mode: 0,
        max_alpha: 0,
        scale: 0.0,
        fwork: [0.0; 2],
        target_pos: None,
    };
}

/// The first free slot of the first `limit`, taken for a `ty`. What the spawners don't set stays
/// the last one's.
fn free_slot(effects: &mut [BossMoEffect], limit: usize, ty: u8, pos: Vec3, vel: Vec3, accel: Vec3) -> Option<&mut BossMoEffect> {
    let e = effects.iter_mut().take(limit).find(|e| e.ty == MO_FX_NONE)?;
    (e.ty, e.pos, e.vel, e.accel, e.stop_timer) = (ty, pos, vel, accel, 0);
    Some(e)
}

/// `BossMo_SpawnRipple`.
pub fn spawn_ripple(effects: &mut [BossMoEffect], pos: Vec3, scale: f32, max_scale: f32, max_alpha: i16, count_limit: usize, ty: u8) {
    if let Some(e) = free_slot(effects, count_limit, ty, pos, Vec3::ZERO, Vec3::ZERO) {
        e.scale = scale * 0.0025;
        e.fwork[MO_FX_MAX_SIZE] = max_scale * 0.0025;
        let spread = e.fwork[MO_FX_MAX_SIZE] - e.scale;
        if scale > 300.0 {
            e.alpha = 0;
            e.max_alpha = max_alpha;
            e.ripple_mode = 0;
            e.fwork[MO_FX_SPREAD_RATE] = spread * 0.05;
        } else {
            e.alpha = max_alpha;
            e.ripple_mode = 1;
            e.fwork[MO_FX_SPREAD_RATE] = spread * 0.1;
        }
    }
}

/// `BossMo_SpawnDroplet`.
pub fn spawn_droplet(effects: &mut [BossMoEffect], ty: u8, pos: Vec3, vel: Vec3, scale: f32) {
    let accel = if ty == MO_FX_SPLASH_TRAIL { Vec3::ZERO } else { Vec3::NEG_Y };
    if let Some(e) = free_slot(effects, DROPLET_LIMIT, ty, pos, vel, accel) {
        e.scale = scale;
        e.fwork[MO_FX_STRETCH] = 1.0;
    }
}

/// `BossMo_SpawnStillDroplet`: one that hangs for two frames.
pub fn spawn_still_droplet(effects: &mut [BossMoEffect], pos: Vec3, scale: f32) {
    if let Some(e) = free_slot(effects, DROPLET_LIMIT, MO_FX_DROPLET, pos, Vec3::ZERO, Vec3::ZERO) {
        e.stop_timer = 2;
        e.scale = scale;
        e.fwork[MO_FX_STRETCH] = 1.0;
    }
}

/// `BossMo_SpawnBubble`.
pub fn spawn_bubble(effects: &mut [BossMoEffect], pos: Vec3, vel: Vec3, accel: Vec3, scale: f32, target_pos: Option<(ActorHandle, u8)>) {
    if let Some(e) = free_slot(effects, BUBBLE_LIMIT, MO_FX_BUBBLE, pos, vel, accel) {
        e.scale = scale;
        e.fwork[MO_FX_SUCTION] = 0.0;
        e.target_pos = target_pos;
        e.alpha = if target_pos.is_none() { 255 } else { 0 };
        e.timer = 0;
    }
}

/// `BossMo_NearLand`: within `margin` of the rim or of one of the four platforms.
pub fn near_land(pos: Vec3, margin: f32) -> bool {
    if 450.0 - margin <= pos.x.abs() || 450.0 - margin <= pos.z.abs() {
        return true;
    }
    let by = |v: f32| (v - 180.0).abs() < 90.0 + margin || (v + 180.0).abs() < 90.0 + margin;
    by(pos.x) && by(pos.z)
}

/// `BossMo_UpdateEffects`: `cs_state` the core's.
pub(crate) fn update_effects(cs_state: i16, play: &mut PlayState) {
    let level = water_level(play);
    let mut effects = std::mem::take(&mut st(play).effects);
    for i in 0..effects.len() {
        if effects[i].ty != MO_FX_NONE {
            let target = effects[i].target_pos.and_then(|(h, k)| play.actors.downcast::<BossMo>(h).map(|t| t.tent_pos[k as usize]));
            update_effect(&mut effects, i, cs_state, level, target, &mut play.rand);
        }
    }
    st(play).effects = effects;
}

/// One slot's frame. `target` is where its `targetPos` points.
fn update_effect(effects: &mut [BossMoEffect], i: usize, cs_state: i16, level: f32, target: Option<Vec3>, rand: &mut Rand) {
    let e = &mut effects[i];
    e.timer = e.timer.wrapping_add(1);
    if e.stop_timer == 0 {
        e.pos += e.vel;
        e.vel += e.accel;
    } else {
        e.stop_timer -= 1;
    }
    match e.ty {
        MO_FX_SMALL_RIPPLE | MO_FX_BIG_RIPPLE => {
            if cs_state >= MO_DEATH_START {
                e.pos.y = level;
            }
            approach_f(&mut e.scale, e.fwork[MO_FX_MAX_SIZE], 0.2, e.fwork[MO_FX_SPREAD_RATE]);
            if e.ripple_mode == 0 {
                e.alpha += 15;
                if e.alpha >= e.max_alpha {
                    e.alpha = e.max_alpha;
                    e.ripple_mode += 1;
                }
            } else {
                e.alpha -= 5;
                if e.alpha <= 0 {
                    e.alpha = 0;
                    e.ty = MO_FX_NONE;
                }
            }
        }
        MO_FX_BUBBLE if e.target_pos.is_none() => {
            if e.accel.y > 0.0 && e.pos.y >= level {
                e.ty = MO_FX_NONE;
            } else {
                if e.vel.y > 2.0 {
                    e.vel.y = 2.0;
                }
                e.alpha -= 20;
                if e.alpha <= 0 {
                    e.alpha = 0;
                    e.ty = MO_FX_NONE;
                }
            }
        }
        MO_FX_BUBBLE => {
            if e.timer.is_multiple_of(4)
                && let Some(t) = target
            {
                let v = turned((t.x - e.pos.x).atan2(t.z - e.pos.z), Vec3::new(0.0, 0.0, e.fwork[MO_FX_SUCTION]));
                e.vel.x = v.x;
                e.vel.z = v.z;
            }
            approach_f(&mut e.fwork[MO_FX_SUCTION], 5.0, 1.0, 0.5);
            if e.timer > 20 {
                e.alpha -= 30;
                e.accel.y = 1.5;
                if e.alpha <= 0 || e.pos.y >= level {
                    e.alpha = 0;
                    e.ty = MO_FX_NONE;
                }
            } else {
                e.alpha = (e.alpha + 30).min(255);
            }
        }
        _ => {
            let shimmer = if e.timer & 6 != 0 { 80.0 } else { 200.0 };
            approach_f(&mut e.fwork[MO_FX_SHIMMER], shimmer, 1.0, 80.0);
            if e.ty == MO_FX_WET_SPOT {
                approach_f(&mut e.scale, e.fwork[MO_FX_MAX_SCALE], 0.1, 0.6);
                e.alpha -= 15;
                if e.alpha <= 0 {
                    e.alpha = 0;
                    e.ty = MO_FX_NONE;
                }
                return;
            }
            e.alpha = f2s(e.fwork[MO_FX_SHIMMER]);
            if e.ty == MO_FX_SPLASH_TRAIL {
                approach_f(&mut e.scale, 0.0, 1.0, 0.02);
                if e.scale <= 0.0 {
                    e.ty = MO_FX_NONE;
                }
                return;
            }
            if e.ty == MO_FX_SPLASH {
                let (pos, scale) = (e.pos, e.scale);
                spawn_droplet(effects, MO_FX_SPLASH_TRAIL, pos, Vec3::ZERO, scale);
            }
            let e = &mut effects[i];
            if e.vel.y < -20.0 {
                e.vel.y = -20.0;
                e.accel.y = 0.0;
            }
            if e.stop_timer == 0 {
                if e.vel.y < -5.0 {
                    approach_f(&mut e.fwork[MO_FX_STRETCH], 5.0, 0.1, 0.15);
                }
            } else if e.stop_timer == 1 {
                e.vel.x = rand.centered_float(3.0);
                e.vel.z = rand.centered_float(3.0);
                e.accel.y = -1.0;
            }
            if e.pos.y <= FLOOR_Y || (1.0 >= e.pos.y && e.pos.y >= -20.0 && near_land(e.pos, 0.0)) {
                e.accel.y = 0.0;
                e.vel = Vec3::ZERO;
                e.pos.y = if e.pos.y <= FLOOR_Y { FLOOR_Y } else { 0.0 };
                e.ty = MO_FX_WET_SPOT;
                e.alpha = 150;
                e.fwork[MO_FX_MAX_SCALE] = (e.scale * 15.0) * 0.15;
            } else if e.pos.y <= level {
                let pos = Vec3::new(e.pos.x, level, e.pos.z);
                let (scale, max_scale) = if e.ty == MO_FX_SPLASH { (60.0, 160.0) } else { (40.0, 110.0) };
                spawn_ripple(effects, pos, scale, max_scale, 80, DROPLET_LIMIT, MO_FX_SMALL_RIPPLE);
                effects[i].ty = MO_FX_NONE;
            }
        }
    }
}

/// `Matrix_RotateY(yaw, MTXMODE_NEW)`, `Matrix_MultVec3f(&v)`.
pub(crate) fn turned(yaw: f32, v: Vec3) -> Vec3 {
    let mut m = MtxF::IDENTITY;
    m.rotate_y(yaw);
    m.mult_vec3f(v)
}

/// The colours set by the draw, prim and env on segments of their own.
pub(crate) const SEG_PRIM: u8 = 0x0A;
pub(crate) const SEG_ENV: u8 = 0x0B;
/// The droplets' texture (`gDust1Tex`).
const SEG_TEX: u8 = 0x08;
/// A setup list, and an env colour set after the material.
const SEG_SETUP: u8 = 0x0E;

pub(crate) const BAKE_BUBBLE: &str = "Boss_Mo/bubble";
const BAKE_BIG_RIPPLE: &str = "Boss_Mo/big_ripple";
const BAKE_SMALL_RIPPLE: &str = "Boss_Mo/small_ripple";
const BAKE_DROPLET: &str = "Boss_Mo/droplet";
const BAKE_WET_SPOT: &str = "Boss_Mo/wet_spot";

/// `gDPSetPrimColor(0xFF, 0xFF, ..)`-like colours the draw replaces: the material keeps `ml` (the
/// minimum level and LOD fraction).
pub(crate) fn prim_segment(ml: u32) -> (u8, BakeSegment) {
    (SEG_PRIM, BakeSegment::Dynamic(vec![(0xFA00_0000 | ml, 0xFFFF_FFFF), (0xDF00_0000, 0)]))
}

/// `gDPSetEnvColor(rgba)`, a list.
pub(crate) fn env_segment(rgba: u32) -> (u8, BakeSegment) {
    (SEG_ENV, BakeSegment::Commands(vec![(0xFB00_0000, rgba), (0xDF00_0000, 0)]))
}

/// A mesh: `prelude`'s segments called, then `body`'s lists.
pub(crate) fn mesh(name: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>, body: Vec<(&str, String)>) -> MeshBake {
    MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude, body: BakeBody::DLists(body.into_iter().map(|(f, s)| (f.to_string(), s)).collect()) }
}

/// A setup list as a segment.
pub(crate) fn setup_segment(mut dl: Dl) -> (u8, BakeSegment) {
    dl.end();
    (SEG_SETUP, BakeSegment::Commands(dl.0))
}

/// `BossMo_DrawEffects`' meshes (and the tentacles' bubbles').
pub fn bakes() -> Vec<MeshBake> {
    let obj = |s: &str| (OBJECT, s.to_string());
    let keep = |s: &str| ("gameplay_keep", s.to_string());
    let tex = || (SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: "gDust1Tex".into() });
    vec![
        // Gfx_SetupDL_60NoCDXlu, gDPSetEnvColor(155, 155, 255, 0), gDPSetPrimColor(0, 0, ..).
        mesh(
            BAKE_BIG_RIPPLE,
            vec![setup_segment(setup_dl::setup_dl_60()), env_segment(0x9B9B_FF00), prim_segment(0)],
            vec![SEG_SETUP, SEG_ENV, SEG_PRIM],
            vec![keep("gEffWaterRippleDL")],
        ),
        // Gfx_SetupDL_25Xlu.
        mesh(BAKE_SMALL_RIPPLE, vec![env_segment(0x9B9B_FF00), prim_segment(0)], vec![SEG_ENV, SEG_PRIM], vec![keep("gEffShockwaveDL")]),
        // SETUPDL_0, the material, gDPSetEnvColor(250, 250, 255, 0).
        mesh(
            BAKE_DROPLET,
            vec![tex(), setup_segment(setup_dl::setup_dl_0()), env_segment(0xFAFA_FF00), prim_segment(0)],
            vec![SEG_SETUP],
            vec![obj("gMorphaDropletMaterialDL"), (SEGMENT_CALL, format!("{SEG_ENV:x}")), (SEGMENT_CALL, format!("{SEG_PRIM:x}")), obj("gMorphaDropletModelDL")],
        ),
        // Gfx_SetupDL_44Xlu, gDPSetEnvColor(250, 250, 255, 0), the material.
        mesh(
            BAKE_WET_SPOT,
            vec![tex(), setup_segment(setup_dl::setup_dl_44()), env_segment(0xFAFA_FF00), prim_segment(0)],
            vec![SEG_SETUP, SEG_ENV],
            vec![obj("gMorphaDropletMaterialDL"), (SEGMENT_CALL, format!("{SEG_PRIM:x}")), obj("gMorphaWetSpotModelDL")],
        ),
        // Gfx_SetupDL_25Opa, gDPSetEnvColor(150, 150, 150, 0).
        mesh(BAKE_BUBBLE, vec![env_segment(0x9696_9600), prim_segment(0)], vec![SEG_ENV, SEG_PRIM], vec![obj("gMorphaBubbleDL")]),
    ]
}

/// The shadow's mesh (`Gfx_SetupDL_44Xlu`, `gCircleShadowDL`).
pub(crate) fn shadow_bake(name: &str) -> MeshBake {
    mesh(name, vec![setup_segment(setup_dl::setup_dl_44()), prim_segment(0)], vec![SEG_SETUP, SEG_PRIM], vec![("gameplay_keep", "gCircleShadowDL".into())])
}

/// A draw of `bake` with its prim colour.
pub(crate) fn prim_cmd(bake: &str, transform: Mat4, prim: [u8; 4]) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some(prim);
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } }
}

/// A particle in the render state: its kind, prim colour, place and scales (x or xz, and y).
pub(crate) const FX_LEN: usize = 7;

/// The particles as `draw_effects` wants them.
pub(crate) fn effect_words(effects: &[BossMoEffect]) -> Vec<u32> {
    let mut v = Vec::new();
    for e in effects.iter().filter(|e| e.ty != MO_FX_NONE) {
        let alpha = e.alpha as u8;
        let (prim, sx, sy) = match e.ty {
            MO_FX_DROPLET | MO_FX_SPLASH | MO_FX_SPLASH_TRAIL => {
                let s = f2s(e.fwork[MO_FX_SHIMMER]) as u8;
                ([s, s, 255, alpha], e.scale / e.fwork[MO_FX_STRETCH], e.fwork[MO_FX_STRETCH] * e.scale)
            }
            MO_FX_WET_SPOT => {
                let s = f2s(e.fwork[MO_FX_SHIMMER]) as u8;
                ([s, s, 255, alpha], e.scale, 1.0)
            }
            MO_FX_BUBBLE => ([255, 255, 255, alpha], e.scale, e.scale),
            _ => ([255, 255, 255, alpha], e.scale, 1.0),
        };
        v.extend([e.ty as u32, u32::from_be_bytes(prim), e.pos.x.to_bits(), e.pos.y.to_bits(), e.pos.z.to_bits(), sx.to_bits(), sy.to_bits()]);
    }
    v
}

/// `BossMo_DrawEffects`: the big ripples, the small ones, the droplets, the wet spots, the bubbles.
pub(crate) fn draw_effects(words: &[u32], view: &ViewInfo, out: &mut DrawOut) {
    let kinds: [(&[u8], &str, bool); 5] = [
        (&[MO_FX_BIG_RIPPLE], BAKE_BIG_RIPPLE, false),
        (&[MO_FX_SMALL_RIPPLE], BAKE_SMALL_RIPPLE, false),
        (&[MO_FX_DROPLET, MO_FX_SPLASH, MO_FX_SPLASH_TRAIL], BAKE_DROPLET, true),
        (&[MO_FX_WET_SPOT], BAKE_WET_SPOT, false),
        (&[MO_FX_BUBBLE], BAKE_BUBBLE, true),
    ];
    for (types, bake, billboard) in kinds {
        for e in words.chunks_exact(FX_LEN).filter(|e| types.contains(&(e[0] as u8))) {
            let f = |i: usize| f32::from_bits(e[i]);
            let at = Mat4::from_translation(Vec3::new(f(2), f(3), f(4)));
            let m = if billboard {
                oot_game::draw::replace_rotation(at, view.billboard) * Mat4::from_scale(Vec3::new(f(5), f(6), 1.0))
            } else {
                at * Mat4::from_scale(Vec3::new(f(5), 1.0, f(5)))
            };
            let list = if bake == BAKE_BUBBLE { &mut out.opa } else { &mut out.xlu };
            list.push(prim_cmd(bake, m, e[1].to_be_bytes()));
        }
    }
}

/// `BossMo_RandZeroOne`, a Wichmann-Hill generator (`BossMo_InitRand` seeds it for each draw, so
/// the tentacle's bubbles stay where they are in it).
pub(crate) struct DrawRand([i32; 3]);

impl DrawRand {
    /// `BossMo_InitRand(1, 29100, 9786)`.
    pub fn new() -> DrawRand {
        DrawRand::seeded(1)
    }

    /// `BossMo_InitRand(seed, 29100, 9786)`: `BossGanon_InitRand`'s other two are the same.
    pub fn seeded(seed: i32) -> DrawRand {
        DrawRand([seed, 29100, 9786])
    }

    /// `BossGanon2_InitRand(a, b, c)`.
    pub fn seeded3(seeds: [i32; 3]) -> DrawRand {
        DrawRand(seeds)
    }

    pub fn zero_one(&mut self) -> f32 {
        let s = &mut self.0;
        s[0] = (s[0] * 171) % 30269;
        s[1] = (s[1] * 172) % 30307;
        s[2] = (s[2] * 170) % 30323;
        let mut r = (s[0] as f32 / 30269.0) + (s[1] as f32 / 30307.0) + (s[2] as f32 / 30323.0);
        while r >= 1.0 {
            r -= 1.0;
        }
        r.abs()
    }
}

/// A ring of 300 droplets where the last drop lands (`MO_TENT_DEATH_5`), `pos` its place.
pub(crate) fn last_splash(play: &mut PlayState, pos: Vec3) {
    for i in 0..300 {
        let mut vel = turned(i as f32 * 0.23, Vec3::new(0.0, 0.0, i as f32 * 0.03));
        vel.y = play.rand.zero_float(7.0) + 4.0;
        let mut p = pos;
        p.x += vel.x * 3.0;
        p.y = (p.y + ((vel.y * 3.0) - 30.0)).max(FLOOR_Y);
        p.z += vel.z * 3.0;
        spawn_droplet(&mut st(play).effects, MO_FX_DROPLET, p, vel, ((300 - i) as f32 * 0.0015) + 0.13);
    }
}

/// Ripples over the root of a tentacle coming up (`MO_TENT_SPAWN`): `count` within 50 of `pos`.
pub(crate) fn root_ripples(play: &mut PlayState, pos: Vec3, count: i16) {
    let level = water_level(play);
    for _ in 0..count {
        let r = play.rand.zero_float(50.0);
        let a = play.rand.zero_float(0x10000 as f32);
        let p = Vec3::new(pos.x + a.sin() * r, level, pos.z + a.cos() * r);
        spawn_ripple(&mut st(play).effects, p, 40.0, 110.0, 80, DROPLET_LIMIT, MO_FX_SMALL_RIPPLE);
    }
}

/// The bubble a tentacle's root draws in (`baseBubblesTimer`): 100 away from `at` any way, into
/// `target`.
pub(crate) fn root_bubble(play: &mut PlayState, at: Vec3, target: Option<(ActorHandle, u8)>) {
    let off = turned(play.rand.zero_float(2.0 * PI), Vec3::new(0.0, 0.0, 100.0));
    let y = (water_level(play) - 40.0) + play.rand.zero_float(20.0);
    let scale = play.rand.zero_float(0.05) + 0.2;
    spawn_bubble(&mut st(play).effects, Vec3::new(at.x + off.x, y, at.z + off.z), Vec3::ZERO, Vec3::ZERO, scale, target);
}
