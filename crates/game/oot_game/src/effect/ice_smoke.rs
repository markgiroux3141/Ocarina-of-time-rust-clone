//! `Effect_Ss_Ice_Smoke` (`ovl_Effect_Ss_Ice_Smoke/z_eff_ss_ice_smoke.c`): a puff of cold mist
//! (`gFreezardSteamDL` out of `object_fz`, pale blue, facing the camera): it thickens by 10 a frame to
//! 100 and goes after 50 frames, moving as it was given. Without `object_fz` in the room there's none.
//!
//! Spawned by an ice trap's chest (`En_Box`, `EnBox_SpawnIceSmoke`).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;

use super::{DrawCtx, EffectDraws, EffectSs, SEG_COLOR, SEG_TEX, SsDraw, SsSpawn, SsUpdate};
use crate::object_ctx::ObjectContext;
use crate::pack::{BakeBody, BakeSegment, MeshBake, keys};
use crate::scene_table::gfx_two_tex_scroll;

// The overlay's regs.
pub const R_OBJECT_SLOT: usize = 0;
pub const R_ALPHA: usize = 1;
pub const R_SCALE: usize = 2;

const OBJECT: &str = "object_fz";
/// `OBJECT_FZ` (`object_table.h`).
pub const OBJECT_FZ: i16 = 0x0114;

/// `EffectSsIceSmokeInitParams`.
#[derive(Debug, Clone, PartialEq)]
pub struct IceSmokeInit {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    pub scale: i16,
}

/// `Object_GetSlot(OBJECT_FZ)` where it's loaded.
fn slot(objects: Option<&ObjectContext>) -> Option<usize> {
    let o = objects?;
    o.get_index(OBJECT_FZ).filter(|&b| o.is_loaded(b))
}

/// `EffectSsIceSmoke_Init`.
pub fn init(s: &mut SsSpawn<'_>, this: &mut EffectSs, p: &IceSmokeInit) -> bool {
    let Some(bank) = slot(s.objects) else {
        log::debug!("Effect_SS_Ice_Smoke_ct(): Bank Object_Bank_Fz does not exist.");
        return false;
    };
    this.pos = p.pos;
    this.velocity = p.velocity;
    this.accel = p.accel;
    this.regs[R_OBJECT_SLOT] = bank as i16;
    this.regs[R_ALPHA] = 0;
    this.regs[R_SCALE] = p.scale;
    this.life = 50;
    this.draw = Some(SsDraw::IceSmoke);
    this.update = Some(SsUpdate::IceSmoke);
    true
}

/// `EffectSsIceSmoke_Update`: thicker by 10 to 100; gone with its object.
pub fn update(objects: &ObjectContext, this: &mut EffectSs) {
    if slot(Some(objects)).is_none() {
        this.life = -1;
    } else if this.regs[R_ALPHA] < 100 {
        this.regs[R_ALPHA] += 10;
    }
}

/// The bake's name.
pub const BAKE: &str = "EffectSs/ice_smoke";

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, life * 3, life * 15, 32, 64, 1, 0, 0, 32, 32)`.
fn scroll(life: i16) -> Vec<(u32, u32)> {
    let life = life as i32 as u32;
    gfx_two_tex_scroll(0, life.wrapping_mul(3), life.wrapping_mul(15), 32, 64, 1, 0, 0, 32, 32)
}

/// `gFreezardSteamStartDL`, the colour, the scroll on segment 8, `gFreezardSteamDL`.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_TEX, BakeSegment::Dynamic(scroll(0))), (SEG_COLOR, BakeSegment::DynamicColor { env: false, prim: true })],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gFreezardSteamStartDL".into()), (OBJECT.into(), "gFreezardSteamDL".into())]),
    }]
}

/// `EffectSsIceSmoke_Draw`: at its position, facing the camera, `rScale × 0.0001` across.
pub fn draw(this: &EffectSs, ctx: &DrawCtx<'_>, out: &mut EffectDraws) {
    let scale = this.regs[R_SCALE] as f32 * 0.0001;
    let mut sv = SegmentValues::default();
    sv.read(SEG_TEX, &scroll(this.life));
    sv.prim[SEG_COLOR as usize] = Some([195, 235, 235, this.regs[R_ALPHA] as u8]);
    out.xlu.push(DrawCmd {
        mesh: MeshKey::named(keys::bake(BAKE)),
        transform: super::billboard_mtx(this.pos, ctx.billboard, Vec3::new(scale, scale, 1.0)),
        bones: Vec::new(),
        params: DrawParams { segments: Some(sv), ..Default::default() },
    });
}
