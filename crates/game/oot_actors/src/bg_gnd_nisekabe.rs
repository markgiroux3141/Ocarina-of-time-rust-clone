//! `Bg_Gnd_Nisekabe` (`ovl_Bg_Gnd_Nisekabe/z_bg_gnd_nisekabe.c`): Ganon's Castle's false walls
//! (`object_demo_kekkai`): the light trial's, one nothing places and the one before the four Business
//! Scrubs. A picture only, as `Bg_Menkuri_Nisekabe`: nothing of it is solid, and the Lens of Truth
//! hides it.
//!
//! The whole overlay is ported.
//!
//! The original's, Inside Ganon's Castle: 2 in room 1 at (0, -240, 98), 0 in room 10 at (-3479, -210,
//! -840).
//!
//! Params: `kind` bits 0 to 7.
//! Flags: none.

use oot_game::actor::{ACTOR_FLAG_REACT_TO_LENS, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_gnd_darkmeiro::OBJECT;
use crate::bg_mori::actor_base;

/// `ACTOR_BG_GND_NISEKABE` (`actor_table.h`: 0x01B6).
pub const ACTOR_BG_GND_NISEKABE: i16 = 0x01B6;

/// `Bg_Gnd_Nisekabe_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_GND_NISEKABE, name: "Bg_Gnd_Nisekabe", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const KIND: Field = Field::params("kind", 0, 8, Kind::Named(&[(0, "gLightTrialFakeWallDL"), (1, "gGanonsCastleUnusedFakeWallDL"), (2, "gGanonsCastleScrubsFakeWallDL")]), "which false wall");

/// Bg_Gnd_Nisekabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };

/// `dLists`.
const DLS: [&str; 3] = ["gLightTrialFakeWallDL", "gGanonsCastleUnusedFakeWallDL", "gGanonsCastleScrubsFakeWallDL"];

pub struct BgGndNisekabe {
    pub actor: Actor,
}

impl BgGndNisekabe {
    /// `BgGndNisekabe_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = glam::Vec3::splat(0.1);
        actor.culling_volume_distance = 3000.0;
        Box::new(BgGndNisekabe { actor })
    }
}

impl ActorImpl for BgGndNisekabe {
    actor_base!();

    /// `BgGndNisekabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if play.actors.lens_active {
            self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        } else {
            self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
        }
    }

    /// `BgGndNisekabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(dl) = DLS.get(KIND.get(self.actor.params) as usize) else { return };
        if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 {
            crate::haka_objects::draw_xlu(out, OBJECT, dl, rs);
        } else {
            crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
        }
    }
}
