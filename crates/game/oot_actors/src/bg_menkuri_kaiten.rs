//! `Bg_Menkuri_Kaiten` (`ovl_Bg_Menkuri_Kaiten/z_bg_menkuri_kaiten.c`): the ring round the eyes' statue
//! in the Gerudo Training Ground's lava room: `object_menkuri_objects`'s `gGTGRotatingRingPlatformCol`,
//! `gGTGRotatingRingPlatformDL`. It turns 0x80 a frame while Link's over it, until its switch flag (the
//! four eyes') is set.
//!
//! The whole overlay is ported.
//!
//! The original's: room 4, 0x0015.
//!
//! Params: `switchFlag` (all of `params`).
//! Flags: reads switch flag `switchFlag`.

use eng_collision::dyna::{DYNA_INTERACT_PLAYER_ABOVE, DYNA_TRANSFORM_POS};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_menkuri_eye::OBJECT;
use crate::bg_mizu::NA_SE_EV_ELEVATOR_MOVE;
use crate::bg_mori::{actor_base, set_bg_actor};

/// `ACTOR_BG_MENKURI_KAITEN` (`actor_table.h`: 0x0061).
pub const ACTOR_BG_MENKURI_KAITEN: i16 = 0x0061;
/// `DYNA_TRANSFORM_ROT_Y`: who stands on it turns with it.
const DYNA_TRANSFORM_ROT_Y: u32 = 2;

/// `Bg_Menkuri_Kaiten_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MENKURI_KAITEN,
    name: "Bg_Menkuri_Kaiten",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const SWITCH_FLAG: Field = Field::whole("switchFlag", Kind::SwitchFlag, "it no longer turns once it's set");

/// Bg_Menkuri_Kaiten's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema =
    ActorSchema { fields: &[SWITCH_FLAG], flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("still while it's set")], todo: false, objects: &[], texts: &[] };

pub struct BgMenkuriKaiten {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl BgMenkuriKaiten {
    /// `BgMenkuriKaiten_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "gGTGRotatingRingPlatformCol", DYNA_TRANSFORM_POS | DYNA_TRANSFORM_ROT_Y);
        Box::new(BgMenkuriKaiten { actor, bg })
    }
}

impl ActorImpl for BgMenkuriKaiten {
    actor_base!();
    dyna_base!();

    /// `BgMenkuriKaiten_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if !play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) && play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ABOVE) {
            self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x80);
        }
    }

    /// `BgMenkuriKaiten_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gGTGRotatingRingPlatformDL", rs);
    }
}
