//! Where Navi has something to say: `Elf_Msg` and `Elf_Msg2` (`ovl_Elf_Msg/z_elf_msg.c`,
//! `ovl_Elf_Msg2/z_elf_msg2.c`), their flags a fact and what's in their rotation settings.
//!
//! - `spots/navi_calls`: while Link stands in its cylinder (or square), it sets Player's `naviTextId`
//!   each update and Navi's `elfMsg`; Navi's talk accepted ends it (`ACTOR_FLAG_TALK` from
//!   `func_80A053F0`). She speaks at once, or with `hint` waits for C-Up.
//! - `spots/to_ask_navi` can be targeted and asked about with C-Up; when the text closes it's gone,
//!   unless it can be asked `again`.
//!
//! In the original each is also gone, or only there, by other switches or its room's enemies: that's
//! `when`.

use std::sync::Arc;

use glam::Vec3;
use kit_project::{Board, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_TALK_WITH_C_UP, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_BG, ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

use crate::en_elf::EnElf;
use crate::helpers::{NOTICED_FROM, noticed_from};
use crate::player::Player;

/// `ACTOR_ELF_MSG` (`actor_table.h`).
pub const ACTOR_ELF_MSG: i16 = 0x011B;




/// `ACTOR_ELF_MSG2` (`actor_table.h`).
pub const ACTOR_ELF_MSG2: i16 = 0x0173;

const SAID: &str = "said";
const FACTS: &[Fact] = &[Fact::new(SAID, "Navi has said it")];

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], id: i16, category: usize, init: kit_world::things::ThingInit) -> ThingKind {
    ThingKind { prefab: Prefab { name, about, settings, facts: FACTS, acts: &[] }, id, category, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", needs: &[], look: 0, init }
}

pub static KINDS: [ThingKind; 2] = [
    kind(
        "spots/navi_calls",
        "a spot that can't be seen where Navi says something, once",
        &[
            Setting::new("says", Kind::Text(Board::Talk), "Navi's words").needed(),
            Setting::new("within", Kind::Number(4.0, 5000.0, Some(40.0)), "how near Link has to be"),
            Setting::new("height", Kind::Number(4.0, 5000.0, Some(40.0)), "how far above it he can be"),
            Setting::new("square", Kind::YesNo(false), "it's square, twice \"within\" across; no: it's round"),
            Setting::new("hint", Kind::YesNo(false), "she only calls, and says it when Link asks with C-Up; no: she speaks at once"),
            REMEMBERED,
        ],
        ACTOR_ELF_MSG,
        ACTORCAT_ITEMACTION,
        ElfMsg::init,
    ),
    kind(
        "spots/to_ask_navi",
        "a spot that can't be seen that Navi flies to, for Link to ask her about with C-Up",
        &[Setting::new("says", Kind::Text(Board::Talk), "Navi's words").needed(), NOTICED_FROM, Setting::new("again", Kind::YesNo(false), "it can be asked again and again"), REMEMBERED],
        ACTOR_ELF_MSG2,
        ACTORCAT_BG,
        ElfMsg2::init,
    ),
];

/// `ElfMsg_WithinXZDistance`.
fn within_xz_distance(pos1: Vec3, pos2: Vec3, distance: f32) -> bool {
    (pos2.x - pos1.x) * (pos2.x - pos1.x) + (pos2.z - pos1.z) * (pos2.z - pos1.z) < distance * distance
}

/// `ElfMsg_KillCheck`, `ElfMsg2_KillCheck`: gone once it's been said.
fn kill_check(actor: &mut Actor, thing: &Thing, play: &PlayState) -> bool {
    let said = play.thing_fact(thing, SAID);
    if said {
        actor.kill();
    }
    said
}

pub struct ElfMsg {
    pub actor: Actor,
    thing: Arc<Thing>,
}

impl ElfMsg {
    /// `ElfMsg_Init`: unless already done, its size, the shape unrotated.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let mut m = ElfMsg { actor, thing };
        if !kill_check(&mut m.actor, &m.thing, play) {
            let (s, a) = (&m.thing.settings, &mut m.actor);
            // sInitChain: ICHAIN_VEC3F_DIV1000(scale, 1000), cullingVolumeDistance 1000. The sizes were
            // 4 to a unit.
            let size = |name| s.number(name).filter(|&n| n != 40.0).map_or(0.4, |n| n / 4.0 * 0.04);
            a.scale = Vec3::new(size("within"), size("height"), size("within"));
            a.culling_volume_distance = 1000.0;
            a.shape_rot.x = 0;
            a.shape_rot.y = 0;
            a.shape_rot.z = 0;
        }
        Box::new(m)
    }

    /// `player->naviTextId = ElfMsg_GetMessageId(this); navi->elfMsg = this`: negative, Navi speaks at
    /// once.
    fn call_navi(&self, play: &mut PlayState) {
        let id = self.thing.text("says").unwrap_or(0) as i32;
        let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) else { return };
        p.navi_text_id = if self.thing.settings.yes("hint") { id } else { -id };
        let navi = p.navi_actor;
        if let Some(n) = navi.and_then(|h| play.actors.downcast_mut::<EnElf>(h)) {
            n.elf_msg = play.cur_actor;
        }
    }

    /// `ElfMsg_CallNaviCuboid`, `ElfMsg_CallNaviCylinder`: Link within `100 * scale` across, and up to
    /// `100 * scale.y` above it.
    fn holds_link(&self, play: &PlayState) -> bool {
        let Some(pp) = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return false };
        let (p, s) = (self.actor.world_pos, self.actor.scale);
        let across = if self.thing.settings.yes("square") { (pp.x - p.x).abs() < 100.0 * s.x && (pp.z - p.z).abs() < 100.0 * s.z } else { within_xz_distance(pp, p, s.x * 100.0) };
        across && p.y <= pp.y && (pp.y - p.y) < 100.0 * s.y
    }
}

impl ActorImpl for ElfMsg {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ElfMsg_Update`: unless done, Navi's talk accepted (`Actor_TalkOfferAccepted`) ends it; else its
    /// call.
    fn update(&mut self, play: &mut PlayState) {
        if kill_check(&mut self.actor, &self.thing, play) {
            return;
        }
        if kit_world::npc::process_talk_request(&mut self.actor) {
            play.set_thing_fact(&self.thing, SAID, true);
            self.actor.kill();
        } else if self.holds_link(play) {
            self.call_navi(play);
        }
    }

    fn unseen(&self) -> bool {
        true
    }
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `ElfMsg2_WaitForTextRead`.
    WaitForTextRead,
    /// `ElfMsg2_WaitForTextClose`.
    WaitForTextClose,
}

pub struct ElfMsg2 {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub action: Action,
}

impl ElfMsg2 {
    /// `ElfMsg2_Init`: unless already done, its attention range, targetable with C-Up with its text;
    /// the shape unrotated.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let mut m = ElfMsg2 { actor, thing, action: Action::WaitForTextRead };
        if !kill_check(&mut m.actor, &m.thing, play) {
            let a = &mut m.actor;
            a.target_mode = noticed_from(&m.thing);
            // sInitChain: ICHAIN_VEC3F_DIV1000(scale, 200), cullingVolumeDistance 1000.
            a.scale = Vec3::splat(0.2);
            a.culling_volume_distance = 1000.0;
            a.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_TALK_WITH_C_UP;
            a.text_id = m.thing.text("says").unwrap_or(0);
            a.shape_rot.x = 0;
            a.shape_rot.y = 0;
            a.shape_rot.z = 0;
        }
        Box::new(m)
    }
}

impl ActorImpl for ElfMsg2 {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ElfMsg2_Update`: asked, it waits for the text to close; then it's gone, or waits to be asked
    /// again.
    fn update(&mut self, play: &mut PlayState) {
        if kill_check(&mut self.actor, &self.thing, play) {
            return;
        }
        match self.action {
            Action::WaitForTextRead => {
                if kit_world::npc::process_talk_request(&mut self.actor) {
                    self.action = Action::WaitForTextClose;
                }
            }
            Action::WaitForTextClose if !kit_world::npc::textbox_is_closing(play) => {}
            Action::WaitForTextClose if self.thing.settings.yes("again") => self.action = Action::WaitForTextRead,
            Action::WaitForTextClose => {
                self.actor.kill();
                play.set_thing_fact(&self.thing, SAID, true);
            }
        }
    }

    fn unseen(&self) -> bool {
        true
    }
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
