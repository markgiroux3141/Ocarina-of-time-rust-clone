//! `Bg_Mizu_Uzu` (`ovl_Bg_Mizu_Uzu/z_bg_mizu_uzu.c`): the Water Temple's whirl of water over a hole
//! in the floor: a DynaPoly actor of `object_mizu_objects` (`gObjectMizuObjectsUzuCol_0074EC`), solid
//! unless Link wears the iron boots, sounding (`NA_SE_EV_WATER_CONVECTION`), nothing to see.
//!
//! The whole overlay is ported.
//!
//! The original's: the Water Temple's room 8: 0x00FF at (-1420, 50, -1950).
//!
//! Params: none read.
//! Flags: none.

use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mizu::{NA_SE_EV_WATER_CONVECTION, OBJECT};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_MIZU_UZU` (`actor_table.h`: 0x00D4).
pub const ACTOR_BG_MIZU_UZU: i16 = 0x00D4;

/// `Bg_Mizu_Uzu_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_MIZU_UZU, name: "Bg_Mizu_Uzu", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Bg_Mizu_Uzu's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct BgMizuUzu {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl BgMizuUzu {
    /// `BgMizuUzu_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "gObjectMizuObjectsUzuCol_0074EC", 0);
        Box::new(BgMizuUzu { actor, bg })
    }
}

impl ActorImpl for BgMizuUzu {
    actor_base!();
    dyna_base!();

    /// `BgMizuUzu_Update`: `func_8089F788`.
    fn update(&mut self, play: &mut PlayState) {
        let iron = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.current_boots() == crate::player::PLAYER_BOOTS_IRON);
        play.col.dyna.set_collision_disabled(self.bg, iron);
        audio_play_actor_sfx2(play, NA_SE_EV_WATER_CONVECTION - SFX_FLAG);
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x1C0);
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgMizuUzu_Draw`: nothing.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
}
