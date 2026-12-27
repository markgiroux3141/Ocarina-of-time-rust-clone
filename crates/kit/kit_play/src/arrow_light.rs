//! `Arrow_Light` (`ovl_Arrow_Light/z_arrow_light.c`): the Light Arrow's light. The code
//! is the three elements' (`crate::arrow_elements`); this one's colours are pale yellow, its
//! sounds `NA_SE_PL_ARROW_CHARGE_LIGHT` while drawn back and `NA_SE_IT_EXPLOSION_LIGHT` on the hit.
//!
//! The whole overlay is ported.
//!
//! Params: none (`En_Arrow`'s update spawns it as the arrow's child, with 0).
//! Flags: none.

use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::{NA_SE_PL_ARROW_CHARGE_LIGHT, NA_SE_IT_EXPLOSION_LIGHT};
use kit_world::pack::MeshBake;
use kit_world::play::PlayState;

use crate::arrow_elements::{ArrowElement, Element, FLAGS, light_scroll};
use crate::en_arrow::ACTOR_ARROW_LIGHT;

/// `Arrow_Light_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_ARROW_LIGHT, name: "Arrow_Light", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// Arrow_Light's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// The overlay's own values.
pub static ELEMENT: Element = Element {
    profile: &PROFILE,
    file: "ovl_Arrow_Light",
    bake: "Arrow_Light/arrow",
    alpha: 130,
    charge_sfx: NA_SE_PL_ARROW_CHARGE_LIGHT,
    explosion_sfx: NA_SE_IT_EXPLOSION_LIGHT,
    prim: [255, 255, 170],
    env: [255, 255, 0, 128],
    tint: [30.0, 40.0, 0.0, 150.0],
    stretch: 4.0,
    scroll: light_scroll,
};

pub fn bakes() -> Vec<MeshBake> {
    crate::arrow_elements::bakes(&ELEMENT)
}

/// `ArrowLight_Init`.
pub fn init(actor: kit_world::actor::Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
    ArrowElement::init(actor, &ELEMENT)
}
