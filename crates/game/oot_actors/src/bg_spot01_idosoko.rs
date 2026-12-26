//! `Bg_Spot01_Idosoko` (`ovl_Bg_Spot01_Idosoko/z_bg_spot01_idosoko.c`): the stone over the bottom of
//! Kakariko's well when Link's an adult: `gKakarikoBOTWStoneCol`/`DL` of `object_spot01_matoya`. It's
//! not there when he's a child. The whole overlay is ported.
//!
//! The original's: Kakariko Village, one, params -1.
//!
//! Params: not read.
//! Flags: none.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};

/// `ACTOR_BG_SPOT01_IDOSOKO` (`actor_table.h`: 0x0145).
pub const ACTOR_BG_SPOT01_IDOSOKO: i16 = 0x0145;
/// `OBJECT_SPOT01_MATOYA` (`object_table.h`: 0x0180).
const OBJECT: &str = "object_spot01_matoya";

/// `Bg_Spot01_Idosoko_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_SPOT01_IDOSOKO, name: "Bg_Spot01_Idosoko", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::whole("unused", Kind::Unused, "not read");

/// Bg_Spot01_Idosoko's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct BgSpot01Idosoko {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl BgSpot01Idosoko {
    /// `BgSpot01Idosoko_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "gKakarikoBOTWStoneCol", DYNA_TRANSFORM_POS);
        if !play.save.adult {
            actor.kill();
        }
        Box::new(BgSpot01Idosoko { actor, bg })
    }
}

impl ActorImpl for BgSpot01Idosoko {
    actor_base!();
    dyna_base!();

    /// `BgSpot01Idosoko_Update`: `func_808ABF54`, nothing.
    fn update(&mut self, _play: &mut PlayState) {}

    /// `BgSpot01Idosoko_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gKakarikoBOTWStoneDL", rs);
    }
}
