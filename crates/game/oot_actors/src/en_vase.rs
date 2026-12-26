//! `En_Vase` (`ovl_En_Vase/z_en_vase.c`): an orange pot (`gUnusedVaseDL`) that only stands there. It
//! has no collision and its update is `Actor_Noop`: Link walks through it.
//!
//! **In the game**: its circle shadow is never seen, as nothing looks for the floor under it
//! (`Actor_UpdateBgCheckInfo` is never called, so `floorPoly` stays NULL).
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: read by nothing.
//! **Flags**: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_VASE` (`actor_table.h`: 0x0082).
pub const ACTOR_EN_VASE: i16 = 0x0082;
pub const OBJECT: &str = "object_vase";

/// `En_Vase_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_VASE, name: "En_Vase", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Vase's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct EnVase {
    pub actor: Actor,
}

impl EnVase {
    /// `EnVase_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.01);
        actor.focus_pos = actor.world_pos;
        actor.shape_init(0.0, ShadowDraw::Circle, 6.0);
        Box::new(EnVase { actor })
    }
}

impl ActorImpl for EnVase {
    actor_base!();

    /// `Actor_Noop`.
    fn update(&mut self, _play: &mut PlayState) {}

    /// `EnVase_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gUnusedVaseDL", rs);
    }
}
