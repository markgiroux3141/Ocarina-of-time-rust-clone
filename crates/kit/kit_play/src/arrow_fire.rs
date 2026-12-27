//! `Arrow_Fire` (`ovl_Arrow_Fire/z_arrow_fire.c`): the Fire Arrow's flames. The code
//! is the three elements' (`crate::arrow_elements`); this one's colours are yellow and red, its
//! sounds `NA_SE_PL_ARROW_CHARGE_FIRE` while drawn back and `NA_SE_IT_EXPLOSION_FRAME` on the hit.
//!
//! The whole overlay is ported.
//!
//! Params: none (`En_Arrow`'s update spawns it as the arrow's child, with 0).
//! Flags: none.

use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::{NA_SE_PL_ARROW_CHARGE_FIRE, NA_SE_IT_EXPLOSION_FRAME};
use kit_world::pack::MeshBake;
use kit_world::play::PlayState;

use crate::arrow_elements::{ArrowElement, Element, FLAGS, fire_scroll};
use crate::en_arrow::ACTOR_ARROW_FIRE;

/// `Arrow_Fire_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_ARROW_FIRE, name: "Arrow_Fire", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// Arrow_Fire's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// The overlay's own values.
pub static ELEMENT: Element = Element {
    profile: &PROFILE,
    file: "ovl_Arrow_Fire",
    bake: "Arrow_Fire/arrow",
    alpha: 160,
    charge_sfx: NA_SE_PL_ARROW_CHARGE_FIRE,
    explosion_sfx: NA_SE_IT_EXPLOSION_FRAME,
    prim: [255, 200, 0],
    env: [255, 0, 0, 128],
    tint: [40.0, 0.0, 0.0, 150.0],
    stretch: 4.0,
    scroll: fire_scroll,
};

pub fn bakes() -> Vec<MeshBake> {
    crate::arrow_elements::bakes(&ELEMENT)
}

/// `ArrowFire_Init`.
pub fn init(actor: kit_world::actor::Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
    ArrowElement::init(actor, &ELEMENT)
}
