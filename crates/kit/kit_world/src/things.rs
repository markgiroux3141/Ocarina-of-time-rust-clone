//! The things placed in a place, in play: what each kind is (`ThingKind`, the behaviours' own), what
//! each one's settings came to (`Thing`), and which of them are there (`PlayState::place_things`).

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::Vec3;
use kit_project::{Catalogue, Condition, Prefab, REMEMBERED, Settings, Value};

use crate::actor::{ACTOR_FLAG_INSIDE_CULLING_VOLUME, Actor};
use crate::actor_ctx::{ActorHandle, ActorImpl};
use crate::conversation::Talk;
use crate::item_names;
use crate::message_text::{self, BOX_LINES, TEXT_LEFT, TEXT_RIGHT};
use crate::play::PlayState;
use crate::spawn::{Init, Overlays, Profile, SpawnFailure};

pub type ThingInit = fn(Actor, &mut PlayState, Arc<Thing>) -> Box<dyn ActorImpl>;

/// A kind of thing: what a project can set, and the behaviour that does it. Several kinds can be
/// one behaviour with another `look`.
pub struct ThingKind {
    pub prefab: Prefab,
    /// The behaviour's profile, as the original's actors have it.
    pub id: i16,
    pub category: usize,
    pub flags: u32,
    /// The original's file it's drawn from, which has to be loaded before it starts.
    pub object: &'static str,
    /// Others it needs.
    pub needs: &'static [&'static str],
    /// Which of the behaviour's looks.
    pub look: usize,
    pub init: ThingInit,
}

/// A thing as it's placed, its settings read.
pub struct Thing {
    /// Its whole name: `yard.gate`.
    pub name: String,
    pub kind: &'static ThingKind,
    pub at: Vec3,
    pub yaw: i16,
    pub when: Option<Condition>,
    pub settings: Settings,
    /// The text id each setting with words has in its place, and the entrance each way leads to.
    pub texts: BTreeMap<&'static str, u16>,
    pub ways: BTreeMap<&'static str, u16>,
    /// What each setting with a conversation comes to, and the number each path has in its place.
    pub talks: BTreeMap<&'static str, Arc<Talk>>,
    pub paths: BTreeMap<&'static str, usize>,
    /// Its script.
    pub script: Option<Arc<Script>>,
}

/// A script as a thing has it.
pub struct Script {
    /// Its file in the project.
    pub file: String,
    pub source: String,
    /// The thing's own values for it.
    pub values: serde_json::Map<String, serde_json::Value>,
}

/// The functions of a script's that the game calls.
pub const SCRIPT_CALLS: [&str; 3] = ["on_start", "on_talk", "on_hit"];

impl Script {
    pub fn read(&self) -> Result<kit_script::Script, kit_script::Error> {
        kit_script::Script::new(&self.file, &self.source, &SCRIPT_CALLS, &self.values)
    }
}

impl Thing {
    /// The whole name of one of its facts.
    pub fn fact(&self, name: &str) -> String {
        format!("{}.{name}", self.name)
    }
    pub fn text(&self, setting: &str) -> Option<u16> {
        self.texts.get(setting).copied()
    }
    pub fn way(&self, setting: &str) -> Option<u16> {
        self.ways.get(setting).copied()
    }
    /// The `GetItemID` of what `setting` names.
    pub fn given(&self, setting: &str) -> Option<i16> {
        match self.settings.0.get(setting) {
            Some(Value::Item(i)) => item_names::given(i),
            _ => None,
        }
    }
    /// The `ITEM00_*` of what `setting` names.
    pub fn dropped(&self, setting: &str) -> Option<i16> {
        match self.settings.0.get(setting) {
            Some(Value::Drop(d)) => item_names::dropped(d),
            _ => None,
        }
    }
    /// What it leaves behind (`Kind::Loot`).
    pub fn loot(&self, setting: &str) -> Loot {
        match self.settings.0.get(setting) {
            Some(Value::Loot(d)) => d.and_then(item_names::dropped).map_or(Loot::Nothing, Loot::This),
            _ => Loot::ByChance,
        }
    }
    /// Its facts last for good.
    pub fn remembered(&self) -> bool {
        self.settings.yes_or(REMEMBERED.name, true)
    }
}

/// What an enemy leaves behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loot {
    /// As the original's table for it has it.
    ByChance,
    Nothing,
    /// This `ITEM00_*`.
    This(i16),
}

/// One of the place's things.
#[derive(Clone)]
pub struct Placed {
    pub thing: Arc<Thing>,
    /// It's there, or was until it broke: it isn't put back before `when` has stopped holding.
    pub there: bool,
    pub actor: Option<ActorHandle>,
}

impl Placed {
    pub fn new(thing: Arc<Thing>) -> Placed {
        Placed { thing, there: false, actor: None }
    }
}

impl Overlays {
    pub fn kind(&self, prefab: &str) -> Option<&'static ThingKind> {
        self.kinds.iter().copied().find(|k| k.prefab.name == prefab)
    }

    /// What a project can place and name.
    pub fn catalogue(&self) -> Catalogue {
        let [items, has, drops] = item_names::names();
        Catalogue { prefabs: self.kinds.iter().map(|k| &k.prefab).collect(), items, has, drops, wears: item_names::MASKS.to_vec() }
    }
}

impl PlayState {
    pub fn thing_fact(&self, t: &Thing, fact: &str) -> bool {
        self.fact(&t.fact(fact)) != 0
    }
    pub fn set_thing_fact(&mut self, t: &Thing, fact: &str, v: bool) {
        self.set_fact(&t.fact(fact), v as i32);
    }

    /// Each thing whose `when` now holds is put in its place; each whose doesn't goes once it's out
    /// of view.
    pub(crate) fn place_things(&mut self) {
        for i in 0..self.things.len() {
            let Placed { thing, there, actor } = self.things[i].clone();
            let wanted = thing.when.as_ref().is_none_or(|c| self.holds(Some(c)));
            if wanted && !there {
                let spawned = self.spawn_thing(&thing, thing.at, [0, thing.yaw, 0]);
                if let Err(e) = &spawned {
                    log::warn!("{} can't be placed: {e:?}", thing.name);
                }
                self.things[i] = Placed { thing, there: true, actor: spawned.ok() };
            } else if !wanted && there {
                let seen = actor.and_then(|h| self.actors.actor(h)).is_some_and(|a| a.flags & ACTOR_FLAG_INSIDE_CULLING_VOLUME != 0);
                if !seen {
                    if let Some(h) = actor.filter(|&h| self.actors.actor(h).is_some()) {
                        self.audio.stop_sfx_by_pos(crate::audio::sfx::SfxPos::Actor(h));
                        self.delete_actor(h);
                    }
                    self.things[i] = Placed::new(thing);
                }
            }
        }
    }

    /// `Actor_Spawn` for a thing.
    pub fn spawn_thing(&mut self, thing: &Arc<Thing>, pos: Vec3, rot: [i16; 3]) -> Result<ActorHandle, SpawnFailure> {
        let k = thing.kind;
        let object = self.assets.as_ref().and_then(|a| a.scenes.object_id(k.object)).ok_or(SpawnFailure::NoObject)?;
        let bank = self.object_ctx.get_index(object).ok_or(SpawnFailure::NoObject)?;
        self.spawn_init(&Profile { id: k.id, category: k.category, flags: k.flags, bank: Some(bank) }, Init::Thing(thing.clone()), pos, rot, 0)
    }

    /// `Actor_SpawnAsChild` for a second actor of `parent`'s thing (a double door's other half).
    pub fn spawn_thing_as_child(&mut self, parent: &mut Actor, thing: &Arc<Thing>, pos: Vec3, rot: [i16; 3]) -> Result<ActorHandle, SpawnFailure> {
        let h = self.spawn_thing(thing, pos, rot)?;
        self.link_as_child(parent, h);
        Ok(h)
    }
}

/// Words as the message box wants them: the lines broken where the box ends, a box broken where
/// it's full, a new box at each blank line. A line break in the words stays one.
pub fn message(words: &str) -> Result<Vec<u8>, message_text::EncodeError> {
    message_text::encode(&lay_out(words)?.iter().map(|b| b.join("\n")).collect::<Vec<_>>().join("{BOX_BREAK}"))
}

/// Words as the lines of each box.
pub(crate) fn lay_out(words: &str) -> Result<Vec<Vec<String>>, message_text::EncodeError> {
    let fits = |line: &str| message_text::encode(line).map(|b| message_text::measure(&b, "MMMMMMMM").iter().all(|m| m.widest <= TEXT_RIGHT - TEXT_LEFT));
    let mut boxes: Vec<Vec<String>> = Vec::new();
    let words = words.replace('\r', "");
    for part in words.split("\n\n").map(|p| p.trim_matches('\n')).filter(|p| !p.is_empty()) {
        let mut lines: Vec<String> = Vec::new();
        for given in part.split('\n') {
            let mut line = String::new();
            for w in given.split(' ') {
                let longer = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
                if line.is_empty() || fits(&longer)? {
                    line = longer;
                } else {
                    lines.push(std::mem::replace(&mut line, w.to_string()));
                }
            }
            lines.push(line);
        }
        boxes.extend(lines.chunks(BOX_LINES).map(<[String]>::to_vec));
    }
    Ok(boxes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_laid_out_in_boxes() {
        let text = |w: &str| message_text::decode(&message(w).unwrap());
        assert_eq!(text("Hello."), "Hello.");
        assert_eq!(text("One\ntwo\n\nThree"), "One\ntwo{BOX_BREAK}Three");
        // A long line is broken between words, and four lines make a box.
        let long = "The path to the village is closed until the gatekeeper has had his lunch. ".repeat(3);
        let t = text(&long);
        assert!(t.contains("{BOX_BREAK}"));
        assert_eq!(t.replace("{BOX_BREAK}", " ").replace('\n', " ").trim(), long.trim());
        assert_eq!(message_text::layout_warnings(&message(&long).unwrap(), "Link"), Vec::<String>::new());
        assert!(message("{NONSENSE}").is_err());
    }
}
