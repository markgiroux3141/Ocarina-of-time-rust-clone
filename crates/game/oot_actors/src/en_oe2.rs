//! `En_OE2` (`ovl_En_OE2/z_en_oe2.c`): an actor that does nothing and draws nothing. Its flags still
//! make it one Navi flies to and Link can target (`ACTOR_FLAG_ATTENTION_ENABLED`, friendly: a blue
//! Navi), at the actor's focus.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: read by nothing.
//! **Flags**: none.

use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, Actor};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::PlayState;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_OE2` (`actor_table.h`: 0x004F).
pub const ACTOR_EN_OE2: i16 = 0x004F;

/// `En_OE2_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_OE2, name: "En_OE2", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: "object_oE2", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing (the actor does nothing)");

/// En_OE2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct EnOE2 {
    pub actor: Actor,
}

impl EnOE2 {
    /// `EnOE2_Init` (its action, `EnOE2_DoNothing`, is never run).
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnOE2 { actor })
    }
}

impl ActorImpl for EnOE2 {
    actor_base!();

    /// `EnOE2_Update`: empty.
    fn update(&mut self, _play: &mut PlayState) {}
}
