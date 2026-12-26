//! `Effect_Ss_G_Fire` (`ovl_Effect_Ss_G_Fire/z_eff_ss_g_fire.c`): the flames Link's feet leave on a
//! hot floor (`func_8008F87C`, crate::footik): a quad facing the camera through
//! `gEffFireFootprint1Tex` on, half a texture a frame, 8 frames, yellow over dark red.

use glam::{Mat4, Vec3};

use super::{EffectDraws, EffectSs, SEG_COLOR, SEG_SETUP, SEG_TEX, SsDraw, SsUpdate, billboard_mtx, colored};
use crate::gbi::setup_dl;
use crate::pack::{BakeBody, BakeSegment, MeshBake};

// The common regs (`effect.h`'s `rg*`).
const RG_TEX_IDX: usize = 0;
const RG_SCALE: usize = 1;
const RG_TEX_IDX_STEP: usize = 2;
const RG_PRIM_COLOR_R: usize = 3;
const RG_PRIM_COLOR_G: usize = 4;
const RG_PRIM_COLOR_B: usize = 5;
const RG_PRIM_COLOR_A: usize = 6;
const RG_ENV_COLOR_R: usize = 7;
const RG_ENV_COLOR_G: usize = 8;
const RG_ENV_COLOR_B: usize = 9;
const RG_ENV_COLOR_A: usize = 10;

/// `EffectSsGFireInitParams`.
#[derive(Debug, Clone, PartialEq)]
pub struct GFireInit {
    pub pos: Vec3,
}

/// `EffectSsGFire_Init`.
pub fn init(this: &mut EffectSs, p: &GFireInit) -> bool {
    this.velocity = Vec3::ZERO;
    this.accel = Vec3::ZERO;
    this.pos = p.pos;
    this.draw = Some(SsDraw::GFire);
    this.update = Some(SsUpdate::GFire);
    this.gfx = Some(("gameplay_keep", "gEffFireFootprintDL"));
    this.life = 8;
    this.flags = 0;
    let r = &mut this.regs;
    r[RG_SCALE] = 200;
    r[RG_TEX_IDX] = 0;
    r[RG_TEX_IDX_STEP] = 50;
    r[RG_PRIM_COLOR_R] = 255;
    r[RG_PRIM_COLOR_G] = 220;
    r[RG_PRIM_COLOR_B] = 80;
    r[RG_PRIM_COLOR_A] = 255;
    r[RG_ENV_COLOR_R] = 130;
    r[RG_ENV_COLOR_G] = 30;
    r[RG_ENV_COLOR_B] = 0;
    r[RG_ENV_COLOR_A] = 0;
    true
}

/// `EffectSsGFire_Update`.
pub fn update(this: &mut EffectSs) {
    this.regs[RG_TEX_IDX] = this.regs[RG_TEX_IDX].wrapping_add(this.regs[RG_TEX_IDX_STEP]);
}

fn bake_name(n: usize) -> String {
    format!("EffectSs/g_fire/{n}")
}

/// One bake per texture the draw reaches (`fireFootprintTextures`: `gEffFireFootprint1Tex` to
/// `7Tex` on segment 8): `EffectSs_DrawGEffect`'s `Gfx_SetupDL_61Xlu`, the colours dynamic,
/// `gEffFireFootprintDL`.
pub fn bakes() -> Vec<MeshBake> {
    let mut setup = setup_dl::setup_dl_61();
    setup.end();
    (1..=7)
        .map(|n| MeshBake {
            name: bake_name(n),
            object: "gameplay_keep".into(),
            segments: vec![
                (SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: format!("gEffFireFootprint{n}Tex") }),
                (SEG_SETUP, BakeSegment::Commands(setup.0.clone())),
                (SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: true }),
            ],
            prelude: vec![SEG_SETUP, SEG_COLOR],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFireFootprintDL".into())]),
        })
        .collect()
}

/// `EffectSsGFire_Draw`: texture `(rgTexIdx / 100) % 7` through `EffectSs_DrawGEffect`: at its
/// position facing the camera, `rgScale × 0.0025` every way.
pub fn draw(this: &EffectSs, billboard: Mat4, out: &mut EffectDraws) {
    let r = &this.regs;
    let tex = ((r[RG_TEX_IDX] / 100) % 7) as usize;
    let scale = r[RG_SCALE] as f32 * 0.0025;
    let m = billboard_mtx(this.pos, billboard, Vec3::splat(scale));
    let prim = [r[RG_PRIM_COLOR_R] as u8, r[RG_PRIM_COLOR_G] as u8, r[RG_PRIM_COLOR_B] as u8, r[RG_PRIM_COLOR_A] as u8];
    let env = [r[RG_ENV_COLOR_R] as u8, r[RG_ENV_COLOR_G] as u8, r[RG_ENV_COLOR_B] as u8, r[RG_ENV_COLOR_A] as u8];
    out.xlu.push(colored(&bake_name(tex + 1), m, SEG_COLOR, prim, env));
}
