//! `Bg_Menkuri_Nisekabe` (`ovl_Bg_Menkuri_Nisekabe/z_bg_menkuri_nisekabe.c`): the Gerudo Training
//! Ground's false wall and false ceiling: `object_menkuri_objects`'s `gGTGFakeWallDL`,
//! `gGTGFakeCeilingDL`. A picture only: nothing of it is solid, and the Lens of Truth hides it.
//!
//! The whole overlay is ported.
//!
//! The original's: 0 at (-1157, 279, -2747), 1 at (-279, 120, -1180).
//!
//! Params: `kind` bits 0 to 7.
//! Flags: none.

use oot_game::actor::{ACTOR_FLAG_REACT_TO_LENS, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_menkuri_eye::OBJECT;
use crate::bg_mori::actor_base;

/// `ACTOR_BG_MENKURI_NISEKABE` (`actor_table.h`: 0x01CD).
pub const ACTOR_BG_MENKURI_NISEKABE: i16 = 0x01CD;

/// `Bg_Menkuri_Nisekabe_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_MENKURI_NISEKABE, name: "Bg_Menkuri_Nisekabe", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const KIND: Field = Field::params("kind", 0, 8, Kind::Named(&[(0, "gGTGFakeWallDL"), (1, "gGTGFakeCeilingDL")]), "a wall or a ceiling");

/// Bg_Menkuri_Nisekabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sDLists`.
const DLS: [&str; 2] = ["gGTGFakeWallDL", "gGTGFakeCeilingDL"];

pub struct BgMenkuriNisekabe {
    pub actor: Actor,
}

impl BgMenkuriNisekabe {
    /// `BgMenkuriNisekabe_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = glam::Vec3::splat(0.1);
        Box::new(BgMenkuriNisekabe { actor })
    }
}

impl ActorImpl for BgMenkuriNisekabe {
    actor_base!();

    /// `BgMenkuriNisekabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if play.actors.lens_active {
            self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        } else {
            self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
        }
    }

    /// `BgMenkuriNisekabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(dl) = DLS.get(KIND.get(self.actor.params) as usize) else { return };
        if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 {
            crate::haka_objects::draw_xlu(out, OBJECT, dl, rs);
        } else {
            crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
        }
    }
}
