//! The names a project gives things, and everywhere it uses them: who sets and reads each fact, and
//! giving something another name with everything that names it following.

use std::collections::BTreeMap;

use crate::condition::Condition;
use crate::goods::Good;
use crate::things::{CLEARED, Catalogue, Fact, Kind, Lasts, room_name};
use crate::{Project, is_id, nearest};

/// Something of a project's that has a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    Place,
    /// In this place.
    Spawn(String),
    Path(String),
    Thing(String),
    /// A story fact.
    Fact,
    Conversation,
    Script,
}

/// Somewhere a name is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    /// Where a new game starts.
    Start,
    Thing {
        place: String,
        thing: String,
        /// The setting it's in; its `when` if none.
        setting: Option<&'static str>,
    },
    /// The ground of this place.
    Exit(String),
    Line {
        conversation: String,
        /// From 0.
        line: usize,
    },
    Script(String),
}

impl std::fmt::Display for Spot {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Spot::Start => write!(f, "where a new game starts"),
            Spot::Thing { place, thing, setting } => write!(f, "{place}.{thing}, {}", setting.unwrap_or("when")),
            Spot::Exit(place) => write!(f, "{place}, where its ground leads"),
            Spot::Line { conversation, line } => write!(f, "{conversation}, line {}", line + 1),
            Spot::Script(s) => write!(f, "the script {s}"),
        }
    }
}

/// A name where it's used.
enum Mention<'a> {
    /// A fact, asked for from one of these places. `me` is who's speaking.
    Fact(&'a [String], &'a mut String),
    /// A story fact a conversation changes.
    Sets(&'a mut String),
    Place(&'a mut String),
    Spawn(&'a str, &'a mut String),
    /// `place` or `place.spawn`.
    Way(&'a mut String),
    Talk(&'a mut String),
    Path(&'a str, &'a mut String),
    Script(&'a mut String),
}

/// A fact, and who has to do with it.
#[derive(Debug, Clone, PartialEq)]
pub struct FactUse {
    /// `yard.switch.on`, or the story's `friends`.
    pub name: String,
    /// The place and the thing it's of, unless it's the story's.
    pub of: Option<(String, String, Fact)>,
    pub starts: i32,
    pub lasts: Lasts,
    /// What changes it, besides the thing it's of.
    pub set_by: Vec<Spot>,
    pub read_by: Vec<Spot>,
}

/// `base`, or `base_2`, `base_3` and so on: the first that isn't `taken`.
pub fn free_id(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let base = if is_id(base) { base } else { "thing" };
    if !taken(base) {
        return base.into();
    }
    // `gate_2` goes on to `gate_3`, not `gate_2_2`.
    let stem = base.rsplit_once('_').filter(|(s, n)| !s.is_empty() && n.parse::<u32>().is_ok()).map_or(base, |(s, _)| s);
    (2..).map(|n| format!("{stem}_{n}")).find(|s| !taken(s)).unwrap_or_default()
}

/// `s` as a name could be: `My yard!` is `my_yard`.
pub fn as_id(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().chars() {
        match c.to_ascii_lowercase() {
            c if c.is_ascii_lowercase() || (c.is_ascii_digit() && !out.is_empty()) => out.push(c),
            _ if !out.is_empty() && !out.ends_with('_') => out.push('_'),
            _ => {}
        }
    }
    out.trim_end_matches('_').into()
}

impl Project {
    /// What a new thing of the kind `prefab` is called in `place`: `gate`, `gate_2`, `dampe`.
    pub fn new_thing_id(&self, place: &str, prefab: &str) -> String {
        let (group, leaf) = prefab.split_once('/').unwrap_or((prefab, prefab));
        let one = match group.strip_suffix("ches").or(group.strip_suffix("shes")) {
            _ if ["people", "ground", "enemies", "scripted"].contains(&group) => leaf.to_string(),
            Some(_) => group[..group.len() - 2].to_string(),
            None => group.strip_suffix('s').unwrap_or(group).to_string(),
        };
        let things = self.places.get(place).map_or(&[][..], |p| &p.things);
        free_id(&one, |s| things.iter().any(|t| t.id == s))
    }

    /// The things that say the conversation `name`: their places and names.
    pub fn speakers(&self, kinds: &Catalogue, name: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (id, p) in &self.places {
            for t in &p.things {
                let Some(k) = kinds.prefab(&t.prefab) else { continue };
                if k.settings.iter().any(|s| s.kind == Kind::Talk && t.settings.get(s.name).and_then(|v| v.as_str()) == Some(name)) {
                    out.push((id.clone(), t.id.clone()));
                }
            }
        }
        out
    }

    /// Hands every name used in the files but the scripts to `f`, which may change it.
    fn mentions(&mut self, kinds: &Catalogue, f: &mut dyn FnMut(Spot, Mention)) {
        let speakers: BTreeMap<String, Vec<String>> = self.conversations.keys().map(|c| (c.clone(), self.speakers(kinds, c).into_iter().map(|s| s.0).collect())).collect();
        let start = &mut self.info.start;
        // The spawn first: it's of the place as it's called now.
        f(Spot::Start, Mention::Spawn(&start.place, &mut start.spawn));
        f(Spot::Start, Mention::Place(&mut start.place));
        for (id, p) in &mut self.places {
            let here = [id.clone()];
            for e in p.exits.iter_mut().filter(|e| !e.is_empty()) {
                f(Spot::Exit(id.clone()), Mention::Way(e));
            }
            for t in &mut p.things {
                let spot = |setting| Spot::Thing { place: id.clone(), thing: t.id.clone(), setting };
                if let Some(w) = &mut t.when {
                    w.facts_mut(&mut |n| f(spot(None), Mention::Fact(&here, n)));
                }
                let Some(prefab) = kinds.prefab(&t.prefab) else { continue };
                for s in prefab.settings {
                    let at = spot(Some(s.name));
                    if s.kind == Kind::Goods {
                        for v in t.settings.get_mut(s.name).and_then(|v| v.as_array_mut()).into_iter().flatten() {
                            let Ok(Some(mut g)) = Good::read(v) else { continue };
                            let was = g.clone();
                            if let Some(c) = &mut g.when {
                                c.facts_mut(&mut |n| f(at.clone(), Mention::Fact(&here, n)));
                            }
                            if g != was {
                                *v = g.write();
                            }
                        }
                        continue;
                    }
                    let Some(serde_json::Value::String(v)) = t.settings.get_mut(s.name) else { continue };
                    match s.kind {
                        Kind::When => {
                            if let Ok(mut c) = v.parse::<Condition>() {
                                let was = c.clone();
                                c.facts_mut(&mut |n| f(at.clone(), Mention::Fact(&here, n)));
                                // As it was written, unless something in it changed.
                                if c != was {
                                    *v = c.to_string();
                                }
                            }
                        }
                        Kind::Way => f(at, Mention::Way(v)),
                        Kind::Talk => f(at, Mention::Talk(v)),
                        Kind::Path => f(at, Mention::Path(id, v)),
                        Kind::Spawn => f(at, Mention::Spawn(id, v)),
                        Kind::Script => f(at, Mention::Script(v)),
                        _ => {}
                    }
                }
            }
        }
        for (name, c) in &mut self.conversations {
            let from = &speakers[name];
            for (line, l) in c.lines.iter_mut().enumerate() {
                let at = || Spot::Line { conversation: name.clone(), line };
                if let Some(w) = &mut l.when {
                    w.facts_mut(&mut |n| f(at(), Mention::Fact(from, n)));
                }
                for sets in std::iter::once(&mut l.sets).chain(l.choices.iter_mut().map(|c| &mut c.sets)) {
                    *sets = std::mem::take(sets)
                        .into_iter()
                        .map(|(mut n, v)| {
                            f(at(), Mention::Sets(&mut n));
                            (n, v)
                        })
                        .collect();
                }
            }
        }
    }

    /// Gives something another name, wherever it's used but in scripts: the ones that may name it are
    /// returned.
    pub fn rename(&mut self, kinds: &Catalogue, what: &Named, from: &str, to: &str) -> Result<Vec<String>, String> {
        if from == to {
            return Ok(Vec::new());
        }
        if !is_id(to) || to == "me" {
            return Err(format!("\"{to}\" can't be a name: use small letters, digits and _, starting with a letter"));
        }
        if *what == Named::Fact && crate::condition::WORDS.contains(&to) {
            return Err(format!("\"{to}\" can't be a fact's name: it's one of the words of conditions"));
        }
        let names = self.names(what);
        if names.iter().any(|n| n == to) {
            return Err(format!("there's already a \"{to}\""));
        }
        if !names.iter().any(|n| n == from) {
            return Err(format!("there's no \"{from}\"{}", nearest(from, names.iter())));
        }
        let scripts = self.scripts.iter().filter(|(_, s)| quoted(s).any(|(_, q)| q.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|p| p == from))).map(|(n, _)| n.clone()).collect();
        self.mentions(kinds, &mut |_, m| match (what, m) {
            (Named::Place, Mention::Place(p)) if p == from => *p = to.into(),
            (Named::Place, Mention::Way(w)) => match w.split_once('.') {
                Some((p, spawn)) if p == from => *w = format!("{to}.{spawn}"),
                None if w == from => *w = to.into(),
                _ => {}
            },
            (Named::Place, Mention::Fact(_, n)) => {
                if let [p, thing, fact] = n.split('.').collect::<Vec<_>>()[..]
                    && p == from
                {
                    *n = format!("{to}.{thing}.{fact}");
                }
            }
            (Named::Spawn(place), Mention::Spawn(p, s)) if p == place && s == from => *s = to.into(),
            (Named::Spawn(place), Mention::Way(w)) if w.split_once('.') == Some((place.as_str(), from)) => *w = format!("{place}.{to}"),
            (Named::Path(place), Mention::Path(p, n)) if p == place && n == from => *n = to.into(),
            (Named::Thing(place), Mention::Fact(places, n)) => match n.split('.').collect::<Vec<_>>()[..] {
                [thing, fact] if thing == from && places.contains(place) => *n = format!("{to}.{fact}"),
                [p, thing, fact] if p == place && thing == from => *n = format!("{p}.{to}.{fact}"),
                _ => {}
            },
            (Named::Fact, Mention::Fact(_, n) | Mention::Sets(n)) if n == from => *n = to.into(),
            (Named::Conversation, Mention::Talk(n)) if n == from => *n = to.into(),
            (Named::Script, Mention::Script(n)) if n == from => *n = to.into(),
            _ => {}
        });
        fn moved<T>(map: &mut BTreeMap<String, T>, from: &str, to: &str) {
            if let Some(v) = map.remove(from) {
                map.insert(to.into(), v);
            }
        }
        match what {
            Named::Place => moved(&mut self.places, from, to),
            Named::Fact => moved(&mut self.info.facts, from, to),
            Named::Conversation => moved(&mut self.conversations, from, to),
            Named::Script => moved(&mut self.scripts, from, to),
            Named::Spawn(p) | Named::Path(p) | Named::Thing(p) => {
                if let Some(p) = self.places.get_mut(p) {
                    match what {
                        Named::Spawn(_) => moved(&mut p.spawns, from, to),
                        Named::Path(_) => moved(&mut p.paths, from, to),
                        _ => p.things.iter_mut().filter(|t| t.id == from).for_each(|t| t.id = to.into()),
                    }
                }
            }
        }
        Ok(scripts)
    }

    /// The names there are of a kind.
    pub fn names(&self, what: &Named) -> Vec<String> {
        let of = |p: &String| self.places.get(p);
        match what {
            Named::Place => self.places.keys().cloned().collect(),
            Named::Spawn(p) => of(p).map_or(vec![], |p| p.spawns.keys().cloned().collect()),
            Named::Path(p) => of(p).map_or(vec![], |p| p.paths.keys().cloned().collect()),
            Named::Thing(p) => of(p).map_or(vec![], |p| p.things.iter().map(|t| t.id.clone()).collect()),
            Named::Fact => self.info.facts.keys().cloned().collect(),
            Named::Conversation => self.conversations.keys().cloned().collect(),
            Named::Script => self.scripts.keys().cloned().collect(),
        }
    }

    /// Everywhere something is used: what would be left without it.
    pub fn uses(&self, kinds: &Catalogue, what: &Named, name: &str) -> Vec<Spot> {
        let mut out: Vec<Spot> = Vec::new();
        self.clone().mentions(kinds, &mut |at, m| {
            let used = match (what, m) {
                (Named::Place, Mention::Place(p)) => p == name,
                (Named::Place, Mention::Way(w)) => w.split('.').next() == Some(name),
                (Named::Place, Mention::Fact(_, n)) => n.split('.').count() == 3 && n.split('.').next() == Some(name),
                (Named::Spawn(place), Mention::Spawn(p, s)) => p == place && s == name,
                (Named::Spawn(place), Mention::Way(w)) => w.split_once('.') == Some((place, name)),
                (Named::Path(place), Mention::Path(p, n)) => p == place && n == name,
                (Named::Thing(place), Mention::Fact(places, n)) => match n.split('.').collect::<Vec<_>>()[..] {
                    [thing, _] => thing == name && places.contains(place),
                    [p, thing, _] => p == place && thing == name,
                    _ => false,
                },
                (Named::Fact, Mention::Fact(_, n) | Mention::Sets(n)) => n == name,
                (Named::Conversation, Mention::Talk(n)) => n == name,
                (Named::Script, Mention::Script(n)) => n == name,
                _ => false,
            };
            if used && !out.contains(&at) {
                out.push(at);
            }
        });
        out
    }

    /// Every fact, the story's first, and who sets and reads each. A thing sets its own; what a
    /// script does with one is told from the quotes in it, so one it puts together isn't.
    pub fn fact_uses(&self, kinds: &Catalogue) -> Vec<FactUse> {
        let mut out: Vec<FactUse> = self.info.facts.iter().map(|(n, f)| FactUse { name: n.clone(), of: None, starts: f.starts, lasts: f.lasts, set_by: vec![], read_by: vec![] }).collect();
        for (id, p) in &self.places {
            for t in &p.things {
                for f in kinds.prefab(&t.prefab).map_or(&[][..], |k| k.facts) {
                    let name = format!("{id}.{}.{}", t.id, f.name);
                    let lasts = self.fact(kinds, id, &name).map_or(Lasts::default(), |f| f.1.lasts);
                    out.push(FactUse { name, of: Some((id.clone(), t.id.clone(), *f)), starts: 0, lasts, set_by: vec![], read_by: vec![] });
                }
            }
        }
        for (id, p) in &self.places {
            // Those where there's something to beat.
            for n in p.rooms().into_iter().filter(|n| p.has_enemies(*n)) {
                let room = room_name(n);
                out.push(FactUse { name: format!("{id}.{room}.{}", CLEARED.name), of: Some((id.clone(), room, CLEARED)), starts: 0, lasts: Lasts::ForGood, set_by: vec![], read_by: vec![] });
            }
        }
        let mut add = |whole: &str, at: Spot, sets: bool| {
            if let Some(f) = out.iter_mut().find(|f| f.name == whole) {
                let list = if sets { &mut f.set_by } else { &mut f.read_by };
                if !list.contains(&at) {
                    list.push(at);
                }
            }
        };
        let speakers: BTreeMap<&String, Vec<(String, String)>> = self.conversations.keys().map(|c| (c, self.speakers(kinds, c))).collect();
        self.clone().mentions(kinds, &mut |at, m| match m {
            Mention::Sets(n) => add(n, at, true),
            Mention::Fact(_, n) if n.starts_with("me.") => {
                if let Spot::Line { conversation, .. } = &at {
                    for (place, thing) in speakers.get(conversation).into_iter().flatten() {
                        add(&format!("{place}.{thing}{}", &n[2..]), at.clone(), false);
                    }
                }
            }
            Mention::Fact([], n) => add(n, at, false),
            Mention::Fact(places, n) => {
                for p in places {
                    if let Ok((whole, _)) = self.fact(kinds, p, n) {
                        add(&whole, at.clone(), false);
                    }
                }
            }
            _ => {}
        });
        for (name, source) in &self.scripts {
            // A script's facts are the place's of whoever has it.
            let places: Vec<&String> = self.places.iter().filter(|(_, p)| p.things.iter().any(|t| self.has_script(kinds, t, name))).map(|p| p.0).collect();
            for (before, q) in quoted(source) {
                let before = before.trim_end().trim_end_matches('(');
                // `me:get("count")` is the thing's own, which it sets and reads as it likes.
                let Some(mut asked) = q.parse::<Condition>().ok().filter(|_| !before.ends_with("me:get") && !before.ends_with("me:set")) else { continue };
                asked.facts_mut(&mut |n| {
                    for (whole, _) in places.iter().filter_map(|p| self.fact(kinds, p, n).ok()) {
                        add(&whole, Spot::Script(name.clone()), before.ends_with("set"));
                    }
                });
            }
        }
        out
    }

    fn has_script(&self, kinds: &Catalogue, t: &crate::Thing, script: &str) -> bool {
        kinds.prefab(&t.prefab).is_some_and(|k| k.settings.iter().any(|s| s.kind == Kind::Script && t.settings.get(s.name).and_then(|v| v.as_str()) == Some(script)))
    }
}

/// What's in quotes in a script, each with what's before it on its line.
fn quoted(source: &str) -> impl Iterator<Item = (&str, &str)> {
    source.lines().flat_map(|l| {
        let mut out = Vec::new();
        let (mut open, mut comment): (Option<(usize, char)>, bool) = (None, false);
        for (i, c) in l.char_indices() {
            match open {
                _ if comment => {}
                None if c == '"' || c == '\'' => open = Some((i, c)),
                None if l[i..].starts_with("--") => comment = true,
                Some((from, q)) if c == q => {
                    out.push((&l[..from], &l[from + 1..i]));
                    open = None;
                }
                _ => {}
            }
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_made() {
        assert_eq!(as_id(" My Yard, 2nd! "), "my_yard_2nd");
        assert_eq!([as_id("2 yards"), as_id("!")], ["yards", ""]);
        let taken = ["gate", "gate_2"];
        assert_eq!([free_id("gate", |s| taken.contains(&s)), free_id("gate_2", |s| taken.contains(&s)), free_id("pot", |s| taken.contains(&s))], ["gate_3", "gate_3", "pot"]);
    }

    #[test]
    fn a_scripts_quotes_are_found() {
        let s = "world.set(\"eggs\", 3) -- \"not this\"\nif world.get('yard.gate.on') then";
        let q: Vec<_> = quoted(s).collect();
        assert_eq!(q, [("world.set(", "eggs"), ("if world.get(", "yard.gate.on")]);
    }
}
