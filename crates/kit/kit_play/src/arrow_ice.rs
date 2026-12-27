//! `Arrow_Ice` (`ovl_Arrow_Ice/z_arrow_ice.c`): the Ice Arrow's cold. The code
//! is the three elements' (`crate::arrow_elements`); this one's colours are pale blue, its
//! sounds `NA_SE_PL_ARROW_CHARGE_ICE` while drawn back and `NA_SE_IT_EXPLOSION_ICE` on the hit.
//!
//! The whole overlay is ported.
//!
//! Params: none (`En_Arrow`'s update spawns it as the arrow's child, with 0).
//! Flags: none.

use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::{NA_SE_PL_ARROW_CHARGE_ICE, NA_SE_IT_EXPLOSION_ICE};
use kit_world::pack::MeshBake;
use kit_world::play::PlayState;

use crate::arrow_elements::{ArrowElement, Element, FLAGS, ice_scroll};
use crate::en_arrow::ACTOR_ARROW_ICE;

/// `Arrow_Ice_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_ARROW_ICE, name: "Arrow_Ice", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// Arrow_Ice's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// The overlay's own values.
pub static ELEMENT: Element = Element {
    profile: &PROFILE,
    file: "ovl_Arrow_Ice",
    bake: "Arrow_Ice/arrow",
    alpha: 100,
    charge_sfx: NA_SE_PL_ARROW_CHARGE_ICE,
    explosion_sfx: NA_SE_IT_EXPLOSION_ICE,
    prim: [170, 255, 255],
    env: [0, 0, 255, 128],
    tint: [0.0, 10.0, 50.0, 150.0],
    stretch: 3.0,
    scroll: ice_scroll,
};

pub fn bakes() -> Vec<MeshBake> {
    crate::arrow_elements::bakes(&ELEMENT)
}

/// `ArrowIce_Init`.
pub fn init(actor: kit_world::actor::Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
    ArrowElement::init(actor, &ELEMENT)
}
