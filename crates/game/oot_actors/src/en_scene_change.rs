//! `En_Scene_Change` (`ovl_En_Scene_Change/z_en_scene_change.c`): an actor that does nothing. Its
//! action is `EnSceneChange_DoNothing`; its draw allocates a display list, puts it on segment 0xC
//! and sets up the opaque list, and draws nothing.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: read by nothing.
//! **Flags**: none.

use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::PlayState;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_SCENE_CHANGE` (`actor_table.h`: 0x0024).
pub const ACTOR_EN_SCENE_CHANGE: i16 = 0x0024;

/// `En_Scene_Change_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_SCENE_CHANGE, name: "En_Scene_Change", category: ACTORCAT_PROP, flags: 0, object: "object_jj", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing (the actor does nothing)");

/// En_Scene_Change's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct EnSceneChange {
    pub actor: Actor,
}

impl EnSceneChange {
    /// `EnSceneChange_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnSceneChange { actor })
    }
}

impl ActorImpl for EnSceneChange {
    actor_base!();

    /// `EnSceneChange_Update`: `EnSceneChange_DoNothing`.
    fn update(&mut self, _play: &mut PlayState) {}
}
