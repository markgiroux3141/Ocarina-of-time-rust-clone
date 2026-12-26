//! What the Water Temple's set pieces (`ovl_Bg_Mizu_*`) share: `object_mizu_objects`, the water's
//! three levels and their switch flags, and the wet walls: display lists of four layers (segments 8
//! to 0xB, a scroll and an alpha each), a layer dark where it's above the water.

use eng_gfx::SegmentValues;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake};
use oot_game::play::PlayState;
use oot_game::scene_table::gfx_two_tex_scroll_env_color;

/// `OBJECT_MIZU_OBJECTS` (`object_table.h`: 0x0059).
pub const OBJECT: &str = "object_mizu_objects";

/// The water's heights and their switch flags (`z_bg_mizu_water.h`).
pub const WATER_TEMPLE_WATER_F3_Y: f32 = 765.0;
pub const WATER_TEMPLE_WATER_F2_Y: f32 = 445.0;
pub const WATER_TEMPLE_WATER_F1_Y: f32 = -15.0;
pub const WATER_TEMPLE_WATER_B1_Y: f32 = -835.0;
pub const WATER_TEMPLE_WATER_F3_FLAG: i32 = 0x1E;
pub const WATER_TEMPLE_WATER_F2_FLAG: i32 = 0x1D;
pub const WATER_TEMPLE_WATER_F1_FLAG: i32 = 0x1C;

/// `NA_SE_EV_WALL_BROKEN`, `NA_SE_EV_STONE_BOUND`, `NA_SE_EV_ELEVATOR_MOVE`,
/// `NA_SE_EV_METALDOOR_OPEN`, `NA_SE_EV_METALDOOR_CLOSE`, `NA_SE_EV_WATER_LEVEL_DOWN`,
/// `NA_SE_EV_ROLL_STAND_2`, `NA_SE_EV_WATER_CONVECTION` (`environmentbank_table.h`).
pub const NA_SE_EV_WALL_BROKEN: u16 = 0x2810;
pub const NA_SE_EV_STONE_BOUND: u16 = 0x281D;
pub const NA_SE_EV_ELEVATOR_MOVE: u16 = 0x2824;
pub const NA_SE_EV_METALDOOR_OPEN: u16 = 0x2859;
pub const NA_SE_EV_METALDOOR_CLOSE: u16 = 0x285A;
pub const NA_SE_EV_WATER_LEVEL_DOWN: u16 = 0x285E;
pub const NA_SE_EV_ROLL_STAND_2: u16 = 0x2882;
pub const NA_SE_EV_WATER_CONVECTION: u16 = 0x28CD;

/// `play->colCtx.colHeader->waterBoxes[2].ySurface`: the temple's own water's height.
pub fn water_level(play: &PlayState) -> f32 {
    play.col.water_box_surface(2).unwrap_or(0) as f32
}

/// `BgMizuMovebg_SetScrollAlphas`, `BgMizuBwall_SetAlpha`: `scrollAlpha1` to `4`, 255 for a layer
/// above the water, 160 under it, between the two as the water passes from a floor to the next.
pub fn scroll_alphas(play: &PlayState) -> [i32; 4] {
    let water_level = water_level(play);
    let layer = |low: f32, high: f32| {
        if water_level < low {
            255
        } else if water_level < high {
            255 - ((water_level - low) / (high - low) * (255 - 160) as f32) as i32
        } else {
            160
        }
    };
    let a3 = layer(WATER_TEMPLE_WATER_B1_Y, WATER_TEMPLE_WATER_F1_Y);
    [layer(WATER_TEMPLE_WATER_F1_Y, WATER_TEMPLE_WATER_F2_Y), layer(WATER_TEMPLE_WATER_F2_Y, WATER_TEMPLE_WATER_F3_Y), a3, a3]
}

/// Segment `8 + i`'s list at `gameplayFrames`, its alpha `a`.
fn wall_scroll(i: usize, frames: u32, a: i32) -> Vec<(u32, u32)> {
    let x = if i == 3 { frames.wrapping_mul(3) } else { frames };
    gfx_two_tex_scroll_env_color(0, x, 0, 32, 32, 1, 0, 0, 32, 32, 0, 0, 0, a as u32)
}

/// The draw's four segments.
pub fn wall_segments(frames: u32, alphas: [i32; 4]) -> SegmentValues {
    let mut sv = SegmentValues::default();
    for (i, a) in alphas.into_iter().enumerate() {
        sv.read(8 + i as u8, &wall_scroll(i, frames, a));
    }
    sv
}

/// The bake `name` of the object's `dl` with the four layers the draw's.
pub fn wall_bake(name: &str, dl: &str) -> MeshBake {
    MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: (0..4).map(|i| (8 + i as u8, BakeSegment::Dynamic(wall_scroll(i, 0, 255)))).collect(),
        prelude: vec![],
        body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
    }
}
