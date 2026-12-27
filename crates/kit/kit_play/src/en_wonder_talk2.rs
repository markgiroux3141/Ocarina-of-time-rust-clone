//! Spots nobody sees with something to read, or only to target: `En_Wonder_Talk2`
//! (`ovl_En_Wonder_Talk2/z_en_wonder_talk2.c`), such as the one by the window in Link's house.
//!
//! - `spots/to_read` offers itself (`Actor_OfferTalkExchange`) while Link's in front of it and
//!   near enough; `by_itself`, its words come up as he comes near, holding him
//!   (`Player_SetCsActionWithHaltedActors`: mode 8, and 7 to let him go) until they're read.
//! - `spots/to_target` does nothing but be there for Navi.

use std::sync::Arc;

use kit_project::{Board, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_LOCK_ON_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::message::{TEXT_STATE_DONE, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use kit_world::npc::{EXCH_ITEM_NONE, offer_talk_range, process_talk_request};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

use crate::helpers::{NOTICED_FROM, noticed_from};

pub const ACTOR_EN_WONDER_TALK2: i16 = 0x0185;

const TO_READ: usize = 0;
const TO_TARGET: usize = 1;

const READ: Fact = Fact::new("read", "Link has read it");

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], facts: &'static [Fact], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts, acts: &[] },
        id: ACTOR_EN_WONDER_TALK2,
        category: ACTORCAT_ITEMACTION,
        flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_LOCK_ON_DISABLED,
        object: "gameplay_keep",
        needs: &[],
        look,
        init: EnWonderTalk2::init,
    }
}

pub static KINDS: [ThingKind; 2] = [
    kind(
        "spots/to_read",
        "a spot that can't be seen with something to read, from in front",
        &[
            Setting::new("says", Kind::Text(Board::Talk), "the words").needed(),
            Setting::new("by_itself", Kind::YesNo(false), "the words come up as Link comes near, from any side; no: he has to ask"),
            Setting::new("within", Kind::Number(10.0, 1000.0, Some(NEAR)), "how close he has to be"),
            NOTICED_FROM,
            Setting::new("once", Kind::YesNo(false), "it's only read once"),
            REMEMBERED,
        ],
        &[READ],
        TO_READ,
    ),
    kind("spots/to_target", "a spot that can't be seen that Navi flies to and Link can target", &[NOTICED_FROM], &[], TO_TARGET),
];

const NEAR: f32 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80B3A10C`: sets the text, then waits (mode 0, 2) or checks the range (1, 4).
    SetText,
    /// `func_80B3A15C`: offering to talk.
    Offer,
    /// `func_80B3A3D4`: a forced text is up.
    Forced,
    /// `func_80B3A4F8`: waiting for Link to come in range of a forced text.
    WaitForced,
    /// `EnWonderTalk2_DoNothing`.
    DoNothing,
}

pub struct EnWonderTalk2 {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub action: Action,
    /// `unk_156`: read, and Link hasn't gone since.
    pub unk_156: bool,
    /// `unk_15A`: it's over.
    pub unk_15a: bool,
    pub trigger_range: f32,
    pub init_pos: glam::Vec3,
}

impl EnWonderTalk2 {
    /// `EnWonderTalk2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.target_mode = noticed_from(&thing);
        let trigger_range = thing.settings.number("within").unwrap_or(NEAR) - NEAR;
        let mut action = Action::SetText;
        if thing.kind.look == TO_TARGET {
            actor.flags &= !ACTOR_FLAG_LOCK_ON_DISABLED;
            action = Action::DoNothing;
        }
        let init_pos = actor.world_pos;
        let mut w = EnWonderTalk2 { actor, thing, action, unk_156: false, unk_15a: false, trigger_range, init_pos };
        if w.is_over(play) {
            w.actor.kill();
        }
        Box::new(w)
    }

    /// It's read only once, and it has been.
    fn is_over(&self, play: &PlayState) -> bool {
        self.thing.settings.yes("once") && play.thing_fact(&self.thing, READ.name)
    }

    /// `func_80B3A10C`.
    fn func_80b3a10c(&mut self) {
        self.actor.text_id = self.thing.text("says").unwrap_or(0);
        self.action = if self.thing.settings.yes("by_itself") { Action::WaitForced } else { Action::Offer };
    }

    /// `func_80B3A15C`: offer to talk while Link is in front and within range.
    fn func_80b3a15c(&mut self, play: &mut PlayState) {
        if self.is_over(play) {
            if !self.unk_15a {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.unk_15a = true;
            }
        } else if process_talk_request(&mut self.actor) {
            play.set_thing_fact(&self.thing, READ.name, true);
            self.action = Action::SetText;
        } else {
            let yaw_diff = (self.actor.yaw_towards_player.wrapping_sub(self.actor.world_rot.y) as i32).abs();
            let player_y = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos.y).unwrap_or(0.0);
            if !(self.actor.xz_dist_to_player > 40.0 + self.trigger_range || (player_y - self.actor.world_pos.y).abs() > 100.0 || yaw_diff >= 0x4000) {
                offer_talk_range(play, &self.actor, self.trigger_range + 50.0, 100.0, EXCH_ITEM_NONE);
            }
        }
    }

    /// `func_80B3A3D4`: a forced text; once it's read (or closed), back to waiting.
    fn func_80b3a3d4(&mut self, play: &mut PlayState) {
        let state = play.message_state();
        let done = match state {
            TEXT_STATE_EVENT | TEXT_STATE_DONE => {
                if play.message_should_advance() {
                    if state == TEXT_STATE_EVENT {
                        play.msg_ctx.close_textbox(&mut play.audio);
                    }
                    true
                } else {
                    false
                }
            }
            TEXT_STATE_NONE => true,
            _ => false,
        };
        if done {
            play.set_thing_fact(&self.thing, READ.name, true);
            self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_UPDATE_CULLING_DISABLED);
            play.player_set_cs_action_with_halted_actors(None, 7);
            self.unk_156 = true;
            self.action = Action::WaitForced;
        }
    }

    /// `func_80B3A4F8`: a forced text opens when Link comes within range (once per entry).
    fn func_80b3a4f8(&mut self, play: &mut PlayState) {
        if self.is_over(play) {
            if !self.unk_15a {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.unk_15a = true;
            }
        } else {
            let player_y = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos.y).unwrap_or(0.0);
            if self.actor.xz_dist_to_player < 40.0 + self.trigger_range && (player_y - self.actor.world_pos.y).abs() < 100.0 && !play.player_in_cs_mode() {
                if !self.unk_156 {
                    play.start_textbox(self.actor.text_id, None);
                    play.player_set_cs_action_with_halted_actors(None, 8);
                    self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    self.action = Action::Forced;
                }
            } else {
                self.unk_156 = false;
            }
        }
    }
}

impl ActorImpl for EnWonderTalk2 {
    fn name(&self) -> &'static str {
        "En_Wonder_Talk2"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnWonderTalk2_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SetText => self.func_80b3a10c(),
            Action::Offer => self.func_80b3a15c(play),
            Action::Forced => self.func_80b3a3d4(play),
            Action::WaitForced => self.func_80b3a4f8(play),
            Action::DoNothing => {}
        }
        self.actor.world_pos.y = self.init_pos.y;
        self.actor.set_focus(0.0);
    }
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
    fn unseen(&self) -> bool {
        true
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
