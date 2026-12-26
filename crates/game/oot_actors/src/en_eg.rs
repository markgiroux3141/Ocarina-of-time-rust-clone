//! `En_Eg` (`ovl_En_Eg/z_en_eg.c`): the end of the time to leave Ganon's collapsing tower. Placed all
//! over the tower and spawned by `En_Zl3`, drawing nothing: once the escape has begun (switch 0x36)
//! and the sub timer is at 0, Link is sent back (`Play_TriggerRespawn`: `Play_LoadToLastEntrance`'s
//! own case, the tower's top again with the Master Sword), the music stopped, a fall's sound with
//! the fade. Once only (`sVoided`, the overlay's).
//!
//! The whole overlay is ported (the debug build's `kREG(0)`, which keeps it from happening, stays 0).
//!
//! Params: none read (0 in the data).
//! Flags: reads switch 0x36 (the escape's begun: `En_Zl3`), `gSaveContext.subTimerSeconds`.

use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::SEQ_PLAYER_BGM_MAIN;
use oot_game::audio::bgm::seq_cmd1;
use oot_game::audio::sfx::NA_SE_OC_ABYSS;
use oot_game::play::PlayState;
use oot_game::transition::TRANS_TYPE_FADE_BLACK;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_EG` (`actor_table.h`: 0x01CC).
pub const ACTOR_EN_EG: i16 = 0x01CC;

/// `En_Eg_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_EG, name: "En_Eg", category: ACTORCAT_ITEMACTION, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "object_zl2", schema: &SCHEMA };

/// The whole params: 0 in the data, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Eg's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(Flag::Switch("0x36")).reads().note("the escape has begun (En_Zl3)"),
        FlagUse::new(Flag::Other("gSaveContext.subTimerSeconds")).reads().note("0: the time's up"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The overlay's static `sVoided`.
#[derive(Debug, Default)]
struct Statics {
    voided: bool,
}

pub struct EnEg {
    pub actor: Actor,
}

impl EnEg {
    /// `EnEg_Init` (`action` 0, its only one).
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnEg { actor })
    }
}

impl ActorImpl for EnEg {
    actor_base!();

    /// `EnEg_Update`: `func_809FFDC8`.
    fn update(&mut self, play: &mut PlayState) {
        if !play.overlay_static::<Statics>(ACTOR_EN_EG).voided && play.save.sub_timer_seconds <= 0 && play.flags.get_switch(0x36) {
            play.trigger_respawn();
            play.save.respawn_flag = -2;
            play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 0));
            play.transition.ty = TRANS_TYPE_FADE_BLACK;
            // EnEg_PlayVoidOutSFX.
            play.audio.play_sfx_centered2(NA_SE_OC_ABYSS);
            play.overlay_static::<Statics>(ACTOR_EN_EG).voided = true;
        }
    }
}
