//! The Lens of Truth (`z_actor.c`): the actors with `ACTOR_FLAG_REACT_TO_LENS`.
//!
//! A room's `lensMode` says what the Lens does there. `LENS_MODE_SHOW_ACTORS`: its lens actors are
//! never seen but through it. `LENS_MODE_HIDE_ACTORS`: they're seen without it, and it takes them
//! away inside its circle (false walls and floors).
//!
//! `Actor_DrawAll` puts a lens actor aside (`invisibleActors`) in a room that shows them only through
//! the Lens, with the Lens on, or when the actor is out of the current room; with the Lens on,
//! `Actor_DrawLensActors` draws those after everything else, in `POLY_XLU_DISP`:
//! - the mask (`gLensOfTruthMaskTex`, 64x64, mirrored both ways over the screen: 0 inside the
//!   circle, 74 outside) with the depth of a primitive, 0, the nearest: what's drawn next can't show
//!   there. Showing, the mask itself (its red tint outside the circle with it); hiding, the mask
//!   the other way round (74 less it) and the depth alone;
//! - the actors put aside;
//! - hiding, the red tint outside the circle.
//!
//! The alpha test (`G_AC_THRESHOLD` against the blend colour's alpha, 8 since the frame's start,
//! `sRCPSetupDL`) keeps the depth from being written where the mask is 0.
//!
//! What's drawn in `POLY_OPA_DISP` by an actor put aside comes before the mask, so it would show
//! everywhere: the lens actors draw in `POLY_XLU_DISP`.

use eng_gfx::DrawCmd;
use glam::Mat4;

use crate::gbi::{Dl, G_IM_FMT_I, G_IM_SIZ_8B, ac, cc_ab, cc_c, cc_d, push_vtx, seg, setup_dl};
use crate::pack::{BakeBody, BakeSegment, MeshBake, keys};
use crate::play::PlayState;

/// `LensMode` (`room.h`).
pub const LENS_MODE_SHOW_ACTORS: u8 = 0;
pub const LENS_MODE_HIDE_ACTORS: u8 = 1;

/// `NA_SE_SY_GLASSMODE_ON`, `NA_SE_SY_GLASSMODE_OFF`, `NA_SE_SY_ERROR` (`sfx/systembank_table.h`).
pub const NA_SE_SY_GLASSMODE_ON: u16 = 0x482A;
pub const NA_SE_SY_GLASSMODE_OFF: u16 = crate::magic::NA_SE_SY_GLASSMODE_OFF;

/// The mask with its tint, the depth written (`LENS_MODE_SHOW_ACTORS`).
const SHOW_BAKE: &str = "Lens/show";
/// The mask the other way round, the depth alone (`LENS_MODE_HIDE_ACTORS`).
const HIDE_BAKE: &str = "Lens/hide";
/// The tint alone, over the actors (`LENS_MODE_HIDE_ACTORS`).
const TINT_BAKE: &str = "Lens/tint";

const SEG_TEX: u8 = 0x08;
const SEG_VTX: u8 = 0x09;
const SEG_DRAW: u8 = 0x0D;

const SCREEN_WIDTH: i32 = 320;
const SCREEN_HEIGHT: i32 = 240;
const LENS_MASK_WIDTH: i32 = 64;
const LENS_MASK_HEIGHT: i32 = 64;
const LENS_MASK_OFFSET_S: i32 = (SCREEN_WIDTH / 2 - LENS_MASK_WIDTH) - 26;
const LENS_MASK_OFFSET_T: i32 = (SCREEN_HEIGHT / 2 - LENS_MASK_HEIGHT) - 6;

/// `G_AD_DISABLE | G_CD_MAGICSQ | G_CK_NONE | G_TC_FILT | G_TF_BILERP | G_TT_NONE | G_TL_TILE |
/// G_TD_CLAMP | G_TP_NONE | G_CYC_1CYCLE | G_PM_NPRIMITIVE`, as a `G_RDPSETOTHERMODE`'s first word;
/// `G_TP_PERSP` here, as the rectangles are triangles (`crate::sprite`'s way).
const OTHERMODE_H: u32 = 0xEF08_2C30;
/// `G_AC_THRESHOLD | G_ZS_PRIM`.
const THRESHOLD_ZS_PRIM: u32 = 0x1 | 0x4;
const Z_UPD: u32 = 0x20;
/// `G_RM_CLD_SURF | G_RM_CLD_SURF2`: `IM_RD | CVG_DST_SAVE | FORCE_BL | ZMODE_OPA |
/// GBL_c1/c2(G_BL_CLR_IN, G_BL_A_IN, G_BL_CLR_MEM, G_BL_1MA)`.
const RM_CLD_SURF: u32 = 0x0050_4340;
/// `IM_RD | CVG_DST_SAVE | ZMODE_OPA | FORCE_BL | GBL_c1/c2(G_BL_CLR_BL, G_BL_0, G_BL_CLR_MEM,
/// G_BL_1MA)`.
const RM_KEEP_MEMORY: u32 = 0xAF50_4340;

/// The three draws of `Actor_DrawLensOverlay` under their modes.
pub fn bakes() -> Vec<MeshBake> {
    // gSPTextureRectangle over the screen from (LENS_MASK_OFFSET_S, LENS_MASK_OFFSET_T), its steps
    // (1 << 10) * (SCREEN_WIDTH - 2 * LENS_MASK_OFFSET_S) / SCREEN_WIDTH a pixel, and so down.
    let ds = (1 << 10) * (SCREEN_WIDTH - 2 * LENS_MASK_OFFSET_S) / SCREEN_WIDTH;
    let dt = (1 << 10) * (SCREEN_HEIGHT - 2 * LENS_MASK_OFFSET_T) / SCREEN_HEIGHT;
    let (s0, t0) = (LENS_MASK_OFFSET_S << 5, LENS_MASK_OFFSET_T << 5);
    let (s1, t1) = (s0 + ds * SCREEN_WIDTH / 32, t0 + dt * SCREEN_HEIGHT / 32);
    let bake = |name: &str, mode: u32, combine: [u32; 8], prim: (u32, u32)| {
        let mut d = Dl::default();
        d.pipe_sync();
        d.0.push((OTHERMODE_H, mode));
        d.combine_lerp(combine, combine);
        d.0.push(prim);
        // gsDPSetBlendColor(0, 0, 0, 8) (sRCPSetupDL).
        d.0.push((0xF900_0000, 0x0000_0008));
        d.texture_on(true);
        // (G_ZBUFFER: a rectangle writes its depth whatever the geometry mode; these are triangles.)
        d.0.push((0xD900_0000, eng_gfx::G_ZBUFFER));
        let mirror_clamp = crate::gbi::G_TX_MIRROR | crate::gbi::G_TX_CLAMP;
        d.load_texture_block(seg(SEG_TEX as u32, 0), G_IM_FMT_I, G_IM_SIZ_8B, LENS_MASK_WIDTH as u32, LENS_MASK_HEIGHT as u32, 0, mirror_clamp, mirror_clamp, 6, 6, 0, 0);
        d.set_tile_size(
            0,
            ((SCREEN_WIDTH / 2 - LENS_MASK_WIDTH) << 2) as u32,
            ((SCREEN_HEIGHT / 2 - LENS_MASK_HEIGHT) << 2) as u32,
            ((SCREEN_WIDTH / 2 + LENS_MASK_WIDTH - 1) << 2) as u32,
            ((SCREEN_HEIGHT / 2 + LENS_MASK_HEIGHT - 1) << 2) as u32,
        );
        let mut vtx = Vec::new();
        for (ob, tc) in [([0, 0, 0], [s0, t0]), ([1, 0, 0], [s1, t0]), ([1, -1, 0], [s1, t1]), ([0, -1, 0], [s0, t1])] {
            push_vtx(&mut vtx, ob, tc, [255, 255, 255, 255]);
        }
        d.vertex(seg(SEG_VTX as u32, 0), 4, 0);
        d.quad0(0, 1, 2, 3);
        d.end();
        MeshBake {
            name: name.into(),
            object: "gameplay_keep".into(),
            segments: vec![
                (SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: "gLensOfTruthMaskTex".into() }),
                (SEG_VTX, BakeSegment::Bytes(vtx)),
                (SEG_DRAW, BakeSegment::Commands(d.0)),
            ],
            prelude: vec![SEG_DRAW],
            body: BakeBody::DLists(Vec::new()),
        }
    };
    // gDPSetPrimColor(0, 0, 255, 0, 0, 255).
    let red = (0xFA00_0000, 0xFF00_00FF);
    // gDPSetCombineLERP(PRIMITIVE, TEXEL0, PRIM_LOD_FRAC, 0, PRIMITIVE, TEXEL0, PRIM_LOD_FRAC, 0, ..),
    // gDPSetPrimColor(0, 0xFF, 74, 74, 74, 74): 74 less the mask.
    let inverse = [cc_ab::PRIMITIVE, cc_ab::TEXEL0, cc_c::PRIM_LOD_FRAC, cc_d::ZERO, ac::PRIMITIVE, ac::TEXEL0, ac::PRIM_LOD_FRAC, ac::ZERO];
    vec![
        bake(SHOW_BAKE, THRESHOLD_ZS_PRIM | Z_UPD | RM_CLD_SURF, setup_dl::MODULATEIA_PRIM, red),
        bake(HIDE_BAKE, THRESHOLD_ZS_PRIM | Z_UPD | RM_KEEP_MEMORY, inverse, (0xFA00_00FF, 0x4A4A_4A4A)),
        bake(TINT_BAKE, THRESHOLD_ZS_PRIM | RM_CLD_SURF, setup_dl::MODULATEIA_PRIM, red),
    ]
}

/// One of them over the screen, at the nearest depth (`gDPSetPrimDepth(0, 0)`: the screen's space
/// runs from 1, nearest, to -1).
fn overlay(bake: &str) -> DrawCmd {
    let nearest = Mat4::from_translation(glam::Vec3::Z);
    let params = eng_gfx::DrawParams { screen: true, ..Default::default() };
    let transform = nearest * crate::sprite::rect_transform(0.0, 0.0, SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
    DrawCmd { mesh: eng_gfx::MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params }
}

/// `Actor_DrawLensActors`: what's drawn before the actors put aside, by the room's `lensMode`.
pub fn before_actors(lens_mode: u8) -> DrawCmd {
    overlay(if lens_mode == LENS_MODE_SHOW_ACTORS { SHOW_BAKE } else { HIDE_BAKE })
}

/// And after them.
pub fn after_actors(lens_mode: u8) -> Option<DrawCmd> {
    (lens_mode != LENS_MODE_SHOW_ACTORS).then(|| overlay(TINT_BAKE))
}

impl PlayState {
    /// `Actor_DrawAll`'s choice for an actor it would draw: whether it's put among the
    /// `invisibleActors`.
    pub fn is_lens_actor(&self, actor: &crate::actor::Actor) -> bool {
        let room = &self.room_ctx.cur;
        actor.flags & crate::actor::ACTOR_FLAG_REACT_TO_LENS != 0 && (room.lens_mode == LENS_MODE_SHOW_ACTORS || self.actors.lens_active || actor.room != room.num)
    }

    /// `Actor_DisableLens`.
    pub fn actor_disable_lens(&mut self) {
        if self.actors.lens_active {
            self.actors.lens_active = false;
            self.magic_reset();
        }
    }

    /// `Player_UseItem`'s `PLAYER_IA_LENS_OF_TRUTH`: on or off, if the magic allows it.
    pub fn player_use_lens(&mut self) {
        if self.magic_request_change(0, crate::magic::MAGIC_CONSUME_LENS) {
            if self.actors.lens_active {
                self.actor_disable_lens();
            } else {
                self.actors.lens_active = true;
            }
            self.audio.play_sfx_centered(if self.actors.lens_active { NA_SE_SY_GLASSMODE_ON } else { NA_SE_SY_GLASSMODE_OFF });
        } else {
            self.audio.play_sfx_centered(crate::audio::sfx::NA_SE_SY_ERROR);
        }
    }
}
