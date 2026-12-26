//! `En_Stream` (`ovl_En_Stream/z_en_stream.c`): the Water Temple's vortex under water
//! (`object_stream_DL_000950` of `object_stream`), that draws Link to its middle (3 a frame,
//! `pushedSpeed`, `pushedYaw`) and down, and once he's 70 below it hands him to the void
//! (`PLAYER_STATE2_31`: back to the room's way in); it sounds (`NA_SE_EV_WHIRLPOOL`).
//!
//! Its reach is a cone, 28 across at the foot to 75 at the top, 160 of its height scale.
//!
//! The whole overlay is ported.
//!
//! The original's: the Water Temple's rooms 12 (two) and 21 (six): 0x0000.
//!
//! Params: `type` bits 0 to 7 (1: half its height).
//! Flags: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{rad_to_binang, smooth_step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::f_atan2f;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;
use crate::player::{Player, STATE2_31};

/// `ACTOR_EN_STREAM` (`actor_table.h`: 0x0160).
pub const ACTOR_EN_STREAM: i16 = 0x0160;
const OBJECT: &str = "object_stream";
const BAKE: &str = "En_Stream/vortex";
const SEG_SCROLL: u8 = 0x08;
/// `NA_SE_EV_WHIRLPOOL` (`environmentbank_table.h`: 0x28DD).
pub const NA_SE_EV_WHIRLPOOL: u16 = 0x28DD;

/// `En_Stream_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_STREAM, name: "En_Stream", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "whole"), (1, "half as high")]), "its height");

/// En_Stream's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// The draw's scroll at `gameplayFrames`.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    let m = frames.wrapping_mul(20);
    gfx_two_tex_scroll(0, frames.wrapping_mul(30), m.wrapping_neg(), 0x40, 0x40, 1, m, m.wrapping_neg(), 0x40, 0x40)
}

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
        prelude: vec![],
        body: BakeBody::DLists(vec![(OBJECT.into(), "object_stream_DL_000950".into())]),
    }]
}

pub struct EnStream {
    pub actor: Actor,
    /// `actionFunc`: `EnStream_SuckPlayer`, or `EnStream_WaitForPlayer`.
    pub sucking: bool,
}

/// `func_80B0B81C`: Link's offset from the vortex, and whether he's in it (1), or under it (2), or
/// not (0).
pub fn func_80b0b81c(vortex: Vec3, player: Vec3, y_scale: f32) -> (i32, Vec3) {
    let mut ret = 0;
    let upper_bounds = 160.0 * y_scale * 50.0;
    let lower_bounds = 0.0;
    let mut d = player - vortex;
    let xz_dist = (d.x * d.x + d.z * d.z).sqrt();
    if lower_bounds <= d.y && d.y <= upper_bounds {
        d.y -= lower_bounds;
        let range = ((75.0 - 28.0) * (d.y / (upper_bounds - lower_bounds))) + 28.0;
        if xz_dist <= range {
            ret = 1;
        }
    }
    if d.y <= lower_bounds && xz_dist <= 28.0 {
        ret = 2;
    }
    (ret, d)
}

impl EnStream {
    /// `EnStream_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.02);
        if TYPE.get(actor.params) == 1 {
            actor.scale.y = 0.01;
        }
        Box::new(EnStream { actor, sucking: false })
    }

    /// `EnStream_SuckPlayer`.
    fn suck_player(&mut self, play: &mut PlayState) {
        let me = self.actor.world_pos;
        let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) else { return };
        let (r, d) = func_80b0b81c(me, p.actor.world_pos, self.actor.scale.y);
        if r == 0 {
            self.sucking = false;
            return;
        }
        let xz_dist = (d.x * d.x + d.z * d.z).sqrt();
        let y_dist_with_offset = p.actor.world_pos.y - (me.y - 90.0);
        p.pushed_yaw = rad_to_binang(f_atan2f(-d.x, -d.z));
        if xz_dist > 3.0 {
            smooth_step_to_f(&mut p.pushed_speed, 3.0, 0.5, xz_dist, 0.0);
        } else {
            p.pushed_speed = 0.0;
            smooth_step_to_f(&mut p.actor.world_pos.x, me.x, 0.5, 3.0, 0.0);
            smooth_step_to_f(&mut p.actor.world_pos.z, me.z, 0.5, 3.0, 0.0);
        }
        if y_dist_with_offset > 0.0 {
            smooth_step_to_f(&mut p.actor.velocity.y, -3.0, 0.7, y_dist_with_offset, 0.0);
            if d.y < -70.0 {
                p.state2 |= STATE2_31;
            }
        }
    }

    /// `EnStream_WaitForPlayer`.
    fn wait_for_player(&mut self, play: &PlayState) {
        self.sucking = func_80b0b81c(self.actor.world_pos, crate::bg_mori::player_pos(play), self.actor.scale.y).0 != 0;
    }
}

impl ActorImpl for EnStream {
    actor_base!();

    /// `EnStream_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.sucking { self.suck_player(play) } else { self.wait_for_player(play) }
        self.actor.play_sfx_flagged_centered2(NA_SE_EV_WHIRLPOOL - SFX_FLAG);
    }

    /// `EnStream_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
