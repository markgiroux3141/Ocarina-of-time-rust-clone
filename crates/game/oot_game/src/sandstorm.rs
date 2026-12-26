//! The desert's sandstorm (`Environment_DrawSandstorm`, `z_kankyo.c`): two layers of sand blown
//! over the whole screen, from `Play_Draw` after the actors.
//!
//! Two transitions are made of it (`Play_Update`, `crate::play_scene`): leaving, the sand closes
//! over the screen (`SANDSTORM_FILL`); arriving with `TRANS_TYPE_SANDSTORM_PERSIST` (the Haunted
//! Wasteland) it thins and stays (`SANDSTORM_UNFILL`, then `_ACTIVE`), with `_END` (the colossus)
//! it clears (`SANDSTORM_DISSIPATE`, then `_OFF`). A cutscene can close it too
//! (`CS_MISC_SANDSTORM_FILL`).
//!
//! Its state moves in the draw function, so once a frame drawn ([`PlayState::sandstorm_update`]);
//! [`PlayState::draw_sandstorm`] draws what that left. The texture rectangle of `gFieldSandstormDL` is
//! a quad over the 320x240 screen here (as the Song of Storms' screen of rain), and the dithers'
//! noise isn't drawn (`G_AD_NOISE`, `G_CD_NOISE`).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};

use crate::env::{EnvCtx, EnvStatics, LIGHT_MODE_TIME, LIGHT_SETTING_OVERRIDE_NONE};
use crate::gbi::{Dl, push_vtx, setup_dl};
use crate::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use crate::play::PlayState;
use crate::scene_table::gfx_two_tex_scroll;

/// `SandstormState` (`environment.h`).
pub const SANDSTORM_OFF: u8 = 0;
pub const SANDSTORM_FILL: u8 = 1;
pub const SANDSTORM_UNFILL: u8 = 2;
pub const SANDSTORM_ACTIVE: u8 = 3;
pub const SANDSTORM_DISSIPATE: u8 = 4;

/// `SCENE_HAUNTED_WASTELAND` (`scene_table.h`).
const SCENE_HAUNTED_WASTELAND: u16 = 0x5E;

/// `sSandstormPrimColors`, `sSandstormEnvColors`: by the time's light setting (1 with the lights
/// not the time's).
const PRIM_COLORS: [[u8; 3]; 4] = [[210, 156, 85], [255, 200, 100], [225, 160, 50], [105, 90, 40]];
const ENV_COLORS: [[u8; 3]; 4] = [[155, 106, 35], [200, 150, 50], [170, 110, 0], [50, 40, 0]];

const BAKE: &str = "Sandstorm";
const SEG_SCROLL: u8 = 0x08;
const SEG_VTX: u8 = 0x09;
const SEG_COLOR: u8 = 0x0A;
const SEG_SETUP: u8 = 0x0B;
const SEG_QUAD: u8 = 0x0D;

/// What the frame draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SandstormDraw {
    pub prim: [u8; 4],
    pub env: [u8; 4],
    pub scroll: u16,
}

pub fn bakes() -> Vec<MeshBake> {
    // Gfx_SetupDL_64, gDPSetPrimColor(0, 0x80, ..) and gDPSetEnvColor (dynamic),
    // gDPSetTextureLUT(G_TT_NONE); gFieldSandstormDL, which calls the scroll and ends with the
    // rectangle: (0, 0) to (320, 240), s from 0 by 140/1024 a pixel (1400 in S10.5), t by -140/1024
    // (-1050).
    let mut setup = setup_dl::setup_dl_64();
    // G_TP_PERSP: a rectangle's coordinates, on triangles (`crate::sprite`'s way).
    setup.othermode_h(19, 1, 1 << 19);
    setup.end();
    let mut vtx = Vec::new();
    for (ob, tc) in [([0, 0, 0], [0, 0]), ([1, 0, 0], [1400, 0]), ([1, -1, 0], [1400, -1050]), ([0, -1, 0], [0, -1050])] {
        push_vtx(&mut vtx, ob, tc, [255, 255, 255, 255]);
    }
    let mut quad = Dl::default();
    quad.texture_on(true);
    quad.vertex((SEG_VTX as u32) << 24, 4, 0);
    quad.quad0(0, 1, 2, 3);
    quad.end();
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_field_keep".into(),
        segments: vec![
            (SEG_SETUP, BakeSegment::Commands(setup.0)),
            (SEG_COLOR, BakeSegment::dynamic_color_lod(0x80, true)),
            (SEG_SCROLL, BakeSegment::Dynamic(scroll(0))),
            (SEG_VTX, BakeSegment::Bytes(vtx)),
            (SEG_QUAD, BakeSegment::Commands(quad.0)),
        ],
        prelude: vec![SEG_SETUP, SEG_COLOR],
        body: BakeBody::DLists(vec![("gameplay_field_keep".into(), "gFieldSandstormDL".into()), (SEGMENT_CALL.into(), format!("{SEG_QUAD:x}"))]),
    }]
}

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, sp96 % 4096, 0, 512, 32, 1, sp94 % 4096,
/// 4095 - (sp92 % 4096), 256, 64)`, the three `sSandstormScroll` times 11/6, 9/6 and 1.
fn scroll(s: u16) -> Vec<(u32, u32)> {
    let by = |f: f32| (s as f32 * f) as i32 as u16 as u32 % 4096;
    gfx_two_tex_scroll(0, by(11.0 / 6.0), 0, 512, 32, 1, by(9.0 / 6.0), 4095 - by(1.0), 256, 64)
}

/// A step of 9 to the target, reached within 9.
fn step9(v: i32, target: i32) -> i32 {
    if (v - target).abs() < 9 {
        target
    } else if target < v {
        v - 9
    } else {
        v + 9
    }
}

/// `Environment_DrawSandstorm`: the state, the two alphas (closing over the screen, 255 both), the
/// colours and the scroll. `wasteland_room_0`: the Haunted Wasteland's storm thins in its first
/// room; `frames`: `state.frames`, the storm's slow swell.
fn update(env: &mut EnvCtx, statics: &mut EnvStatics, wasteland_room_0: bool, frames: u32) -> SandstormDraw {
    let (mut prim_a, mut env_a) = (env.sandstorm_prim_a as i32, env.sandstorm_env_a as i32);
    let swell = || {
        let n = (frames % 128) as i32;
        (if n > 64 { 128 - n } else { n }) + 73
    };
    let thinning = if env_a > 128 { 255 } else { env_a >> 1 };
    let (prim_a1, env_a1) = match env.sandstorm_state {
        SANDSTORM_ACTIVE if wasteland_room_0 => (thinning, 0),
        SANDSTORM_ACTIVE => (swell(), 128),
        SANDSTORM_FILL => (255, if prim_a >= 255 { 255 } else { 128 }),
        SANDSTORM_UNFILL => {
            let p = if env_a > 128 { 255 } else { swell() };
            if p >= prim_a && p != 255 {
                env.sandstorm_state = SANDSTORM_ACTIVE;
            }
            (p, 128)
        }
        _ => {
            if prim_a == 0 {
                env.sandstorm_state = SANDSTORM_OFF;
            }
            (thinning, 0)
        }
    };
    prim_a = step9(prim_a, prim_a1);
    env_a = step9(env_a, env_a1);
    env.sandstorm_prim_a = prim_a as u8;
    env.sandstorm_env_a = env_a as u8;
    let speed = ((512.0 - (prim_a + env_a) as f32) * (3.0 / 128.0)).min(6.0);
    let (i, j) = if env.light_mode != LIGHT_MODE_TIME || env.light_setting_override != LIGHT_SETTING_OVERRIDE_NONE { (1, 1) } else { env.sandstorm_colors };
    let color = |t: &[[u8; 3]; 4]| -> [u8; 3] {
        if i == j {
            t[i]
        } else {
            [0, 1, 2].map(|k| (t[i][k] as f32 + (t[j][k] as f32 - t[i][k] as f32) * env.sandstorm_lerp_scale) as i32 as u8)
        }
    };
    let (p, e) = (color(&PRIM_COLORS), color(&ENV_COLORS));
    let e = [0, 1, 2].map(|k| ((e[k] as f32 * speed + (6.0 - speed) * p[k] as f32) * (1.0 / 6.0)) as u8);
    let draw = SandstormDraw { prim: [p[0], p[1], p[2], prim_a as u8], env: [e[0], e[1], e[2], env_a as u8], scroll: statics.sandstorm_scroll };
    statics.sandstorm_scroll = statics.sandstorm_scroll.wrapping_add(speed as i32 as u16);
    draw
}

impl PlayState {
    /// `Play_Draw`'s call, its state's part.
    pub(crate) fn sandstorm_update(&mut self) {
        self.sandstorm = (self.env_ctx.sandstorm_state != SANDSTORM_OFF).then(|| {
            let thin = self.scene_id == SCENE_HAUNTED_WASTELAND && self.room_ctx.cur.num == 0;
            update(&mut self.env_ctx, &mut self.env_statics, thin, self.state_frames)
        });
    }

    /// The draw.
    pub(crate) fn draw_sandstorm(&self) -> Option<DrawCmd> {
        let s = self.sandstorm?;
        let mut sv = SegmentValues::default();
        sv.prim[SEG_COLOR as usize] = Some(s.prim);
        sv.env[SEG_COLOR as usize] = Some(s.env);
        sv.read(SEG_SCROLL, &scroll(s.scroll));
        let params = DrawParams { segments: Some(sv), screen: true, ..Default::default() };
        Some(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: crate::sprite::rect_transform(0.0, 0.0, 320.0, 240.0), bones: Vec::new(), params })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(state: u8, a: u8) -> (EnvCtx, EnvStatics) {
        let mut e = EnvCtx::init(LIGHT_MODE_TIME, 0);
        e.sandstorm_state = state;
        e.sandstorm_prim_a = a;
        e.sandstorm_env_a = a;
        (e, EnvStatics::default())
    }

    #[test]
    fn it_closes_over_the_screen() {
        // SANDSTORM_FILL: primA by 9 to 255: 28 steps to 252, then 255; envA by 9 to 128 (126 at 14,
        // 128 at 15), and to 255 from the frame primA starts at 255: 13 of 9 to 245, 254, 255.
        let (mut e, mut s) = env(SANDSTORM_FILL, 0);
        let mut n = 0;
        while e.sandstorm_env_a != 255 {
            update(&mut e, &mut s, false, 0);
            n += 1;
            if n == 29 {
                assert_eq!((e.sandstorm_prim_a, e.sandstorm_env_a), (255, 128));
            }
        }
        // (255 - 128) / 9 = 14 steps to 254, then the last.
        assert_eq!(n, 29 + 15);
    }

    #[test]
    fn it_clears() {
        // SANDSTORM_DISSIPATE from 255: envA to 0 by 9; primA waits at 255 until envA is 128 or
        // less, then follows half of it; off the frame after primA is 0.
        let (mut e, mut s) = env(SANDSTORM_DISSIPATE, 255);
        for _ in 0..14 {
            update(&mut e, &mut s, false, 0);
        }
        assert_eq!((e.sandstorm_prim_a, e.sandstorm_env_a), (255, 129));
        let mut n = 0;
        while e.sandstorm_state != SANDSTORM_OFF {
            update(&mut e, &mut s, false, 0);
            n += 1;
            assert!(n < 60);
        }
        assert_eq!((e.sandstorm_prim_a, e.sandstorm_env_a), (0, 0));
    }

    #[test]
    fn it_thins_and_stays() {
        // SANDSTORM_UNFILL: envA to 128, primA down to the swell (73 at frame 0) and ACTIVE there; at
        // (73 + 128): the scroll's step (512 - 201) * 3 / 128 = 7.3, at most 6.
        let (mut e, mut s) = env(SANDSTORM_UNFILL, 255);
        let mut d = update(&mut e, &mut s, false, 0);
        // The start: (512 - (255 + 246)) * 3 / 128 = 0.26: no scroll, and the env colour the prim's
        // but for that part: 100 - 0.04 * 50.
        assert_eq!((d.prim, d.scroll, s.sandstorm_scroll), ([210, 156, 85, 255], 0, 0));
        for _ in 0..60 {
            d = update(&mut e, &mut s, false, 0);
        }
        assert_eq!((e.sandstorm_state, d.prim[3], d.env), (SANDSTORM_ACTIVE, 73, [155, 106, 35, 128]));
        let at = s.sandstorm_scroll;
        update(&mut e, &mut s, false, 0);
        assert_eq!(s.sandstorm_scroll, at + 6);
        // The wasteland's first room thins it to nothing, though it's still ACTIVE.
        for _ in 0..60 {
            d = update(&mut e, &mut s, true, 0);
        }
        assert_eq!((d.prim[3], d.env[3], e.sandstorm_state), (0, 0, SANDSTORM_ACTIVE));
    }
}
