//! `Bg_Spot17_Funen` (`ovl_Bg_Spot17_Funen/z_bg_spot17_funen.c`): the smoke rising in Death Mountain
//! Crater. `gCraterSmokeConeDL` (`object_spot17_obj`, XLU, scale 0.1), its two textures scrolling
//! up with the frames, turned about its own axis to face the active camera. Drawn from its first
//! update on (the profile has no draw).
//!
//! Placed twice over at (-733, 1128, 132) and at (620, 1138, 69) in the crater's room 1.
//!
//! The whole overlay is ported.
//!
//! Params: `unused` (all sixteen bits, 0xFFFF as placed: printed, read by nothing).
//! Flags: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_SWITCH, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;
use crate::bg_spot17_bakudankabe::OBJECT;

/// `ACTOR_BG_SPOT17_FUNEN` (`actor_table.h`: 0x00BF).
pub const ACTOR_BG_SPOT17_FUNEN: i16 = 0x00BF;
const BAKE: &str = "Bg_Spot17_Funen/gCraterSmokeConeDL";
const SEG_SCROLL: u8 = 0x08;

/// `Bg_Spot17_Funen_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_SPOT17_FUNEN,
    name: "Bg_Spot17_Funen",
    category: ACTORCAT_SWITCH,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "0xFFFF in the data; printed, read by nothing");

/// Bg_Spot17_Funen's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

/// Segment 8 on `frames`: both tiles up by a texel a frame.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    let y = 0u32.wrapping_sub(frames) & 0x7F;
    gfx_two_tex_scroll(0, 0, y, 0x20, 0x20, 1, 0, y, 0x20, 0x20)
}

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
        prelude: vec![],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gCraterSmokeConeDL".into())]),
    }]
}

pub struct BgSpot17Funen {
    pub actor: Actor,
    /// `actor.draw != NULL`: from its first update.
    pub drawn: bool,
}

impl BgSpot17Funen {
    /// `BgSpot17Funen_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        Box::new(BgSpot17Funen { actor, drawn: false })
    }
}

impl ActorImpl for BgSpot17Funen {
    actor_base!();

    /// `BgSpot17Funen_Update`, then `func_808B746C` (nothing).
    fn update(&mut self, _play: &mut PlayState) {
        self.drawn = true;
    }

    /// `func_808B7478`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn {
            return;
        }
        // Camera_GetCamDirYaw(GET_ACTIVE_CAM(play)) - shape.rot.y + 0x8000, as an s16 in radians.
        let yaw = play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_add(i16::MIN);
        let transform = actor_draw_matrix(rs) * Mat4::from_rotation_y(yaw as f32 * 9.587_38e-5);
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
