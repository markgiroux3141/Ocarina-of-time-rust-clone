//! `Bg_Gnd_Firemeiro` (`ovl_Bg_Gnd_Firemeiro/z_bg_gnd_firemeiro.c`): the fire trial's sinking
//! platform (Inside Ganon's Castle's room 14): a DynaPoly actor of `object_demo_kekkai`
//! (`gFireTrialPlatformCol`, `gFireTrialPlatformDL`).
//!
//! With Link on it, not in the Hover Boots, it shakes 20 frames (`BgGndFiremeiro_Shake`,
//! `NA_SE_EV_BLOCK_SHAKE` every 4) and sinks half a unit a frame, up to 150, as long as he's on it and
//! 10 frames more (`BgGndFiremeiro_Sink`); then it rises 2 a frame (`BgGndFiremeiro_Rise`), sinking
//! again without the shake if he steps on before it's up. Stepping off while it shakes puts it back.
//!
//! The whole overlay is ported.
//!
//! The original's: params 0 at (-1224, 0, -2919).
//!
//! Params: `type`, the whole params (0; any other has no collision and no `actionFunc`, which the
//! C's update calls all the same: @bug (game), it does nothing here).
//! Flags: none.

use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_gnd_darkmeiro::OBJECT;
use crate::bg_hidan::{NA_SE_EV_BLOCK_SHAKE, dyna_base, player_on_top};
use crate::bg_mizu::NA_SE_EV_ROLL_STAND_2;
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::player::PLAYER_BOOTS_HOVER;

/// `ACTOR_BG_GND_FIREMEIRO` (`actor_table.h`: 0x01B3).
pub const ACTOR_BG_GND_FIREMEIRO: i16 = 0x01B3;

/// `Bg_Gnd_Firemeiro_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_GND_FIREMEIRO,
    name: "Bg_Gnd_Firemeiro",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "the platform")]), "0; any other stands still, not solid (the C would crash)");

/// Bg_Gnd_Firemeiro's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Rise,
    Shake,
    Sink,
}

pub struct BgGndFiremeiro {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub init_pos: Vec3,
    pub timer: i16,
}

impl BgGndFiremeiro {
    /// `BgGndFiremeiro_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let init_pos = actor.world_pos;
        let mut this = BgGndFiremeiro { actor, bg: eng_collision::dyna::BG_ACTOR_MAX, action: Action::None, init_pos, timer: 0 };
        if TYPE.get(this.actor.params) == 0 {
            this.bg = set_bg_actor(play, &this.actor, OBJECT, "gFireTrialPlatformCol", 0);
            this.action = Action::Rise;
        }
        Box::new(this)
    }

    /// `BgGndFiremeiro_Sink`.
    fn sink(&mut self, play: &PlayState) {
        let sunk_height = self.init_pos.y - 150.0;
        if player_on_top(play, self.bg) {
            self.timer = 10;
        }
        if sunk_height < self.actor.world_pos.y {
            self.actor.world_pos.y = (self.actor.world_pos.y - 0.5).max(sunk_height);
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_ROLL_STAND_2 - SFX_FLAG);
        }
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.action = Action::Rise;
        }
    }

    /// `BgGndFiremeiro_Shake`.
    fn shake(&mut self, play: &mut PlayState) {
        self.actor.world_pos = self.init_pos;
        if !player_on_top(play, self.bg) {
            self.action = Action::Rise;
        } else if self.timer > 0 {
            self.timer -= 1;
            let t = self.timer as i32;
            let sign = if t & 1 != 0 { 2.0 } else { -2.0 };
            self.actor.world_pos += Vec3::new(sign * sin_s((t * 0x2FFF) as i16), cos_s((t * 0x7FFF) as i16), sign * cos_s((t * 0x2FFF) as i16));
            if t % 4 == 0 {
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_SHAKE);
            }
        } else {
            self.timer = 10;
            self.action = Action::Sink;
        }
    }

    /// `BgGndFiremeiro_Rise`.
    fn rise(&mut self, play: &PlayState) {
        let hover = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.current_boots() == PLAYER_BOOTS_HOVER);
        let below = self.actor.world_pos.y < self.init_pos.y;
        if !hover && player_on_top(play, self.bg) {
            self.action = if below { Action::Sink } else { Action::Shake };
            self.timer = 20;
        } else if below {
            self.actor.world_pos.y = (self.actor.world_pos.y + 2.0).min(self.init_pos.y);
        }
    }
}

impl ActorImpl for BgGndFiremeiro {
    actor_base!();
    dyna_base!();

    /// `BgGndFiremeiro_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::None => return,
            Action::Rise => self.rise(play),
            Action::Shake => self.shake(play),
            Action::Sink => self.sink(play),
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgGndFiremeiro_Draw`: after `Gfx_SetupDL_37Opa`, of which the list keeps nothing (its own
    /// combiner, render and geometry modes).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gFireTrialPlatformDL", rs);
    }
}
