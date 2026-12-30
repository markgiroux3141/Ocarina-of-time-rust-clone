//! What people say: `conversations/<name>.json`.
//!
//! ```json
//! { "lines": [
//!   { "when": "not me.talked", "says": "Hey! I'm the gravedigger.", "then": "offer" },
//!   { "id": "offer", "says": "Dig here? 10 Rupees.", "choices": [
//!       { "says": "Yes", "costs": 10, "too_poor": "poor", "does": "dig" },
//!       { "says": "No" } ] },
//!   { "id": "poor", "says": "You can't pay!" }
//! ] }
//! ```
//!
//! The lines are tried from the top, and the first whose `when` holds is said. So one that's below a
//! line without a `when` is only ever said by being named.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::condition::Condition;
use crate::things::{Catalogue, Thing};
use crate::{Project, is_id, nearest};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    pub lines: Vec<Line>,
}

/// Something said, and what comes of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// What a `then` calls it. Several can share one: the first of them whose `when` holds is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Condition>,
    /// The words, or one of the original's texts by its number: `{ORIGINAL:0x5019}`.
    pub says: String,
    /// Only by the way: having heard it, Link hasn't talked to them (their fact `talked`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aside: bool,
    /// Said a first time only, to each Link by each of those who say it: then the lines below it have
    /// their turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// What they do as they say it, box by box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gestures: Vec<Gesture>,
    /// Two or three answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sets: BTreeMap<String, i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives: Option<String>,
    /// An item of the project's own that Link hands over. If he hasn't got it, nothing's taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub does: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
}

/// Something they do as they speak: `{ "box": 3, "does": "scratch_head" }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gesture {
    /// As this box of the line's comes up, from 1.
    #[serde(rename = "box", default = "first_box", skip_serializing_if = "is_first_box")]
    pub at: u8,
    /// One of the gestures their prefab has.
    pub does: String,
}

fn first_box() -> u8 {
    1
}

fn is_first_box(n: &u8) -> bool {
    *n == 1
}

/// An answer, and what comes of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// Left out with one of the original's texts, which has its answers in it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub says: String,
    /// Rupees it costs.
    #[serde(default, skip_serializing_if = "none")]
    pub costs: u16,
    /// The line said to a Link who hasn't as many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub too_poor: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sets: BTreeMap<String, i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives: Option<String>,
    /// An item of the project's own that Link hands over. If he hasn't got it, nothing's taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub does: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
}

fn none(n: &u16) -> bool {
    *n == 0
}

/// What comes of a line or an answer, in the order it happens.
#[derive(Debug, Clone, Copy)]
pub struct After<'a> {
    /// The story's facts it changes.
    pub sets: &'a BTreeMap<String, i32>,
    /// What's taken from Link.
    pub takes: Option<&'a str>,
    /// What Link is given.
    pub gives: Option<&'a str>,
    /// What the person does, by the name their prefab has for it.
    pub does: Option<&'a str>,
    /// The line that's said next.
    pub then: Option<&'a str>,
}

impl Line {
    pub fn after(&self) -> After<'_> {
        After { sets: &self.sets, takes: self.takes.as_deref(), gives: self.gives.as_deref(), does: self.does.as_deref(), then: self.then.as_deref() }
    }
}

impl Choice {
    pub fn after(&self) -> After<'_> {
        After { sets: &self.sets, takes: self.takes.as_deref(), gives: self.gives.as_deref(), does: self.does.as_deref(), then: self.then.as_deref() }
    }
}

/// The number in `{ORIGINAL:0x5019}`, if that's all the words are.
pub fn original_text(says: &str) -> Option<u16> {
    let n = says.trim().strip_prefix("{ORIGINAL:")?.strip_suffix('}')?.trim();
    match n.strip_prefix("0x") {
        Some(h) => u16::from_str_radix(h, 16).ok(),
        None => n.parse().ok(),
    }
}

impl Conversation {
    /// The lines called `id`, in order.
    pub fn called<'a>(&'a self, id: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.lines.iter().enumerate().filter(move |(_, l)| l.id.as_deref() == Some(id)).map(|(i, _)| i)
    }

    /// What's wrong with it, whoever says it.
    pub(crate) fn check(&self, project: &Project, kinds: &Catalogue, say: &mut dyn FnMut(String)) {
        if self.lines.is_empty() {
            say("it has no lines".into());
        }
        let ids: Vec<String> = self.lines.iter().filter_map(|l| l.id.clone()).collect();
        for (i, l) in self.lines.iter().enumerate() {
            let mut say = |what: String| say(format!("{}: {what}", self.name(i)));
            if let Some(id) = l.id.as_deref().filter(|id| !is_id(id)) {
                say(format!("\"{id}\" can't be a line's name: use small letters, digits and _"));
            }
            if ![0, 2, 3].contains(&l.choices.len()) {
                say(format!("it has {} choices: the message box shows two or three", l.choices.len()));
            }
            if l.gestures.iter().any(|g| g.at == 0) {
                say("its boxes are counted from 1".into());
            }
            if !l.choices.is_empty() && (l.then.is_some() || l.does.is_some() || l.gives.is_some() || l.takes.is_some() || !l.sets.is_empty()) {
                say("what comes of it is for its choices to say".into());
            }
            for c in l.choices.iter().filter(|c| c.says.is_empty() && original_text(&l.says).is_none()) {
                say(format!("a choice has no words{}", c.then.as_ref().map_or(String::new(), |t| format!(" (the one that leads to \"{t}\")"))));
            }
            let line = |name: &Option<String>| name.as_ref().filter(|n| !ids.contains(n)).map(|n| format!("there's no line \"{n}\"{}", nearest(n, ids.iter())));
            for a in std::iter::once(l.after()).chain(l.choices.iter().map(Choice::after)) {
                a.sets.keys().filter_map(|f| self.unknown_fact(project, f)).for_each(&mut say);
                if let Some(g) = a.gives.filter(|g| !kinds.items.contains(g) && !project.info.items.contains_key(*g)) {
                    say(project.unknown_item(g, &kinds.items));
                }
                a.takes.and_then(|t| project.cant_take(kinds, t)).into_iter().for_each(&mut say);
            }
            std::iter::once(&l.then).chain(l.choices.iter().flat_map(|c| [&c.then, &c.too_poor])).filter_map(line).for_each(&mut say);
        }
    }

    fn unknown_fact(&self, project: &Project, name: &str) -> Option<String> {
        if project.info.facts.contains_key(name) {
            return None;
        }
        Some(match name.contains('.') {
            true => format!("it can't set \"{name}\": a thing's facts are its own to change. Name one in project.json's facts"),
            false => format!("there's no fact \"{name}\" in project.json's facts{}", nearest(name, project.info.facts.keys())),
        })
    }

    /// Which line, for a message.
    pub fn name(&self, i: usize) -> String {
        match self.lines[i].id.as_deref() {
            Some(id) => format!("line {} (\"{id}\")", i + 1),
            None => format!("line {}", i + 1),
        }
    }
}

impl Project {
    /// `c`'s conditions by line as `thing`, standing in `place`, asks them, their facts by their
    /// whole names (`me.talked` is `thing`'s own); and what's wrong with it when it's `thing` that
    /// says it.
    pub fn said_by(&self, kinds: &Catalogue, place: &str, thing: &Thing, c: &Conversation, say: &mut dyn FnMut(String)) -> Vec<Option<Condition>> {
        let acts = kinds.prefab(&thing.prefab).map_or(&[][..], |p| p.acts);
        let mut out = Vec::new();
        for (i, l) in c.lines.iter().enumerate() {
            let when = l.when.clone().and_then(|mut w| {
                w.facts_mut(&mut |f| {
                    if let Some(own) = f.strip_prefix("me.") {
                        *f = format!("{}.{own}", thing.id);
                    }
                });
                self.condition(kinds, place, w).map_err(|e| say(format!("{}: when: {e}", c.name(i)))).ok()
            });
            out.push(when);
            let after = std::iter::once(l.after()).chain(l.choices.iter().map(Choice::after)).filter_map(|a| a.does);
            for (d, gesture) in after.map(|d| (d, false)).chain(l.gestures.iter().map(|g| (g.does.as_str(), true))) {
                if !acts.iter().any(|a| a.name == d && a.gesture == gesture) {
                    let can: Vec<&str> = acts.iter().filter(|a| a.gesture == gesture).map(|a| a.name).collect();
                    let how = if gesture { " as they speak" } else { "" };
                    say(format!("{}: a {} can't \"{d}\"{how}{}", c.name(i), thing.prefab, if can.is_empty() { String::new() } else { format!(", only {}", can.join(", ")) }));
                }
            }
        }
        out
    }
}
