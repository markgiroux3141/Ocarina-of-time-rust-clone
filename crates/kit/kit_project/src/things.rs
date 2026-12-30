//! The things placed in a place, and what each kind of thing (its prefab) can be set to.
//!
//! The project says `{ "id": "gate", "prefab": "gates/grate", "settings": { "opens_when": "switch.on" } }`.
//! What `gates/grate` is, which settings it has and which facts it brings is the kit's: a
//! `Catalogue`, which the editor draws its panels from too. `Project::settings` puts the two
//! together, and says what doesn't fit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::condition::{Condition, WORDS};
use crate::goods::{Good, goods};
use crate::{Facing, Problem, Project, is_id, nearest};

/// Something placed in a place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    /// Its name, one of a kind in the place: `yard_gate`.
    pub id: String,
    /// What it is: `gates/grate`.
    pub prefab: String,
    /// x east, y up, z south.
    pub at: [f32; 3],
    #[serde(default, skip_serializing_if = "north")]
    pub facing: Facing,
    /// When it's there. Always, if left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Condition>,
    /// In a place of several rooms, the one it's in: it's there while Link is. A door or a passage
    /// has two, the one behind it and the one it faces. Left out, it's there in every room.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<u8>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, serde_json::Value>,
}

fn north(f: &Facing) -> bool {
    f.0 == 0.0
}

/// A fact of the story's, which no thing brings (`project.json`'s `facts`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactInfo {
    /// What it is in a new game.
    #[serde(default, skip_serializing_if = "zero")]
    pub starts: i32,
    #[serde(default, skip_serializing_if = "Lasts::for_good")]
    pub lasts: Lasts,
}

fn zero(n: &i32) -> bool {
    *n == 0
}

/// How long a fact is remembered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lasts {
    /// Saved with the game.
    #[default]
    ForGood,
    UntilYouLeave,
}

impl Lasts {
    fn for_good(&self) -> bool {
        *self == Lasts::ForGood
    }
}

/// A kind of thing.
#[derive(Debug, Clone, PartialEq)]
pub struct Prefab {
    pub name: &'static str,
    /// What it is, in a sentence.
    pub about: &'static str,
    pub settings: &'static [Setting],
    /// The facts each one brings: `on`, `opened`.
    pub facts: &'static [Fact],
    /// What it can be told to do, as a conversation's `does` names it.
    pub acts: &'static [Act],
}

/// Something about a thing the project can choose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    pub name: &'static str,
    pub kind: Kind,
    /// It has to be given.
    pub needed: bool,
    /// The fewest points a path of its has.
    pub points: usize,
    pub about: &'static str,
}

impl Setting {
    pub const fn new(name: &'static str, kind: Kind, about: &'static str) -> Setting {
        Setting { name, kind, needed: false, points: 1, about }
    }

    pub const fn needed(self) -> Setting {
        Setting { needed: true, ..self }
    }

    /// A path of at least `n` points.
    pub const fn points(self, n: usize) -> Setting {
        Setting { points: n, ..self }
    }
}

/// What a setting's value is, with what it is when left out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    YesNo(bool),
    /// From, to, left out.
    Number(f32, f32, Option<f32>),
    /// Left out, the first.
    Choice(&'static [&'static str]),
    /// Left out, it never holds.
    When,
    /// Something Link is given, by its name.
    Item,
    /// Something dropped on the ground, by its name.
    Drop,
    /// What's left behind by what's beaten or broken: something dropped, one of the original's
    /// mixtures by chance, or `nothing`. Left out, the mixture its kind has.
    Loot,
    /// Words in the message box: a blank line starts a new box.
    Text(Board),
    /// A conversation, by its name.
    Talk,
    /// One of the place's paths, by its name.
    Path,
    /// A place and one of its spawns: `cave.mouth`, or `cave` for its first.
    Way,
    /// One of the place's own spawns, by its name.
    Spawn,
    /// Width, height and depth.
    Size([f32; 3]),
    /// Red, green and blue, as `#c08040`.
    Color([u8; 3]),
    /// A script, by its name.
    Script,
    /// Something of the original's, by the file it's in and its name: `object_tk/gDampeSkel`.
    Asset(Asset),
    /// Values with names of the project's own, for the thing's script.
    Values,
    /// What a shop sells, spot by spot: `["deku_shield", null, { "item": "bow", "price": 100 }]`.
    Goods,
}

/// `#c08040`: red, green and blue, two hexadecimal digits each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl std::str::FromStr for Color {
    type Err = ();
    fn from_str(s: &str) -> Result<Color, ()> {
        let d = s.strip_prefix('#').filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit())).ok_or(())?;
        let n = u32::from_str_radix(d, 16).map_err(|_| ())?;
        Ok(Color([(n >> 16) as u8, (n >> 8) as u8, n as u8]))
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

impl serde::Serialize for Color {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Color, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(|()| serde::de::Error::custom(format!("\"{s}\" isn't a colour like \"#c08040\"")))
    }
}

/// What of the original's a setting names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    Model,
    /// One of its model's, if the file is left out.
    Animation,
    /// The shape of something that can be stood on.
    Shape,
}

/// What words are shown on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Board {
    /// The black box people talk in.
    Talk,
    /// A sign's wood.
    Sign,
}

/// A fact each thing of a kind brings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fact {
    pub name: &'static str,
    pub about: &'static str,
    /// Saved with the game whatever the thing's `remembered` says.
    pub for_good: bool,
    /// Forgotten when Link leaves the place, whatever it says.
    pub for_now: bool,
}

impl Fact {
    pub const fn new(name: &'static str, about: &'static str) -> Fact {
        Fact { name, about, for_good: false, for_now: false }
    }

    pub const fn for_now(self) -> Fact {
        Fact { for_now: true, ..self }
    }

    pub const fn for_good(self) -> Fact {
        Fact { for_good: true, ..self }
    }
}

/// Something a thing can be told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Act {
    pub name: &'static str,
    pub about: &'static str,
    /// They do it as they speak, at one of a line's boxes (`Line::gestures`), rather than once it's
    /// been said (`does`).
    pub gesture: bool,
}

impl Act {
    pub const fn new(name: &'static str, about: &'static str) -> Act {
        Act { name, about, gesture: false }
    }

    pub const fn gesture(name: &'static str, about: &'static str) -> Act {
        Act { name, about, gesture: true }
    }
}

/// The fact every room brings, `room_2.cleared`: Link has beaten the enemies there. In a room whose
/// fact something asks for they don't come back.
pub const CLEARED: Fact = Fact::new("cleared", "Link has beaten the enemies in the room").for_good();

/// The room `room_2` is.
pub fn room_of(name: &str) -> Option<u8> {
    name.strip_prefix("room_")?.parse().ok().filter(|n| room_name(*n) == name)
}

/// What a condition calls a room.
pub fn room_name(n: u8) -> String {
    format!("room_{n}")
}

/// The setting any thing with facts has: whether they're saved.
pub const REMEMBERED: Setting = Setting::new("remembered", Kind::YesNo(true), "it stays so for good; no: only until Link leaves the place");

/// Everything the kit has to place, and the names its settings go by.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catalogue {
    pub prefabs: Vec<&'static Prefab>,
    /// What Link can be given (`Kind::Item`).
    pub items: Vec<&'static str>,
    /// What a condition can ask whether Link has.
    pub has: Vec<&'static str>,
    /// What can be dropped (`Kind::Drop`).
    pub drops: Vec<&'static str>,
    /// The mixtures something's dropped from by chance (`Kind::Loot`).
    pub mixes: Vec<&'static str>,
    /// What a condition can ask whether Link is wearing.
    pub wears: Vec<&'static str>,
    /// What a shop can sell (`Kind::Goods`), with what it costs in the original, if a shop there sells it.
    pub sells: Vec<(&'static str, Option<i16>)>,
}

impl Catalogue {
    pub fn prefab(&self, name: &str) -> Option<&'static Prefab> {
        self.prefabs.iter().copied().find(|p| p.name == name)
    }
}

/// A setting's value, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    YesNo(bool),
    Number(f32),
    /// Which of its choices.
    Choice(usize),
    When(Condition),
    /// One of the original's, or of the project's own.
    Item(String),
    Drop(&'static str),
    /// Without a name, nothing.
    Loot(Option<&'static str>),
    Text(String),
    Talk(String),
    Path(String),
    Spawn(String),
    Way {
        place: String,
        spawn: String,
    },
    Size([f32; 3]),
    Color([u8; 3]),
    Script(String),
    Asset {
        /// Left out for an animation of its model's file.
        file: Option<String>,
        name: String,
    },
    Values(serde_json::Map<String, serde_json::Value>),
    Goods(Vec<Option<Good>>),
}

/// A thing's settings, by name: what the project gives, and the defaults.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings(pub BTreeMap<&'static str, Value>);

/// Each reads one setting; a setting the prefab doesn't have is a mistake in the kit.
impl Settings {
    fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }
    pub fn yes(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Value::YesNo(true)))
    }
    pub fn yes_or(&self, name: &str, left_out: bool) -> bool {
        if let Some(Value::YesNo(b)) = self.get(name) { *b } else { left_out }
    }
    pub fn number(&self, name: &str) -> Option<f32> {
        if let Some(Value::Number(n)) = self.get(name) { Some(*n) } else { None }
    }
    pub fn choice(&self, name: &str) -> usize {
        if let Some(Value::Choice(n)) = self.get(name) { *n } else { 0 }
    }
    pub fn when(&self, name: &str) -> Option<&Condition> {
        if let Some(Value::When(c)) = self.get(name) { Some(c) } else { None }
    }
    pub fn size(&self, name: &str) -> [f32; 3] {
        if let Some(Value::Size(s)) = self.get(name) { *s } else { [0.0; 3] }
    }
    pub fn color(&self, name: &str) -> [u8; 3] {
        if let Some(Value::Color(c)) = self.get(name) { *c } else { [255; 3] }
    }
    /// What's on each spot of the shelves.
    pub fn goods(&self, name: &str) -> &[Option<Good>] {
        if let Some(Value::Goods(g)) = self.get(name) { g } else { &[] }
    }
    /// The file and the name.
    pub fn asset(&self, name: &str) -> Option<(Option<&str>, &str)> {
        if let Some(Value::Asset { file, name }) = self.get(name) { Some((file.as_deref(), name)) } else { None }
    }
}

impl Project {
    /// The whole name of the fact called `name` in `place`: `yard.gate.open`, or the story's
    /// `met_zelda`. With what it starts as and how long it lasts.
    pub fn fact(&self, kinds: &Catalogue, place: &str, name: &str) -> Result<(String, FactInfo), String> {
        let parts: Vec<&str> = name.split('.').collect();
        let (place, thing, fact) = match parts[..] {
            [story] => {
                let found = self.info.facts.get(story).map(|f| (story.to_string(), *f));
                return found.ok_or_else(|| {
                    let is_thing = self.places.get(place).is_some_and(|p| p.things.iter().any(|t| t.id == story));
                    let why = if is_thing { "; it's a thing: ask for one of its facts, such as" } else { "" };
                    match self.places.get(place).and_then(|p| p.things.iter().find(|t| t.id == story)).and_then(|t| kinds.prefab(&t.prefab)?.facts.first()) {
                        Some(f) => format!("there's no fact \"{story}\"{why} {story}.{}", f.name),
                        None => format!("there's no fact \"{story}\" in project.json's facts{}", nearest(story, self.info.facts.keys())),
                    }
                });
            }
            [thing, fact] => (place, thing, fact),
            [place, thing, fact] => (place, thing, fact),
            _ => return Err(format!("\"{name}\" has too many parts: a fact is place.thing.fact at most")),
        };
        let p = self.places.get(place).ok_or_else(|| format!("{name}: there's no place \"{place}\"{}", nearest(place, self.places.keys())))?;
        if fact == CLEARED.name
            && !p.things.iter().any(|t| t.id == thing)
            && let Some(n) = room_of(thing)
        {
            return match p.has_enemies(n) {
                true => Ok((format!("{place}.{thing}.{fact}"), FactInfo::default())),
                false => Err(format!("{name}: there's nothing to beat in room {n} of \"{place}\", so it's never cleared")),
            };
        }
        let t = p.things.iter().find(|t| t.id == thing).ok_or_else(|| format!("{name}: there's no thing \"{thing}\" in \"{place}\"{}", nearest(thing, p.things.iter().map(|t| &t.id))))?;
        let prefab = kinds.prefab(&t.prefab).ok_or_else(|| format!("{name}: \"{thing}\" is a \"{}\", which there isn't", t.prefab))?;
        let Some(of) = prefab.facts.iter().find(|f| f.name == fact) else {
            let has: Vec<&str> = prefab.facts.iter().map(|f| f.name).collect();
            return Err(match has.is_empty() {
                true => format!("{name}: a {} has no facts", prefab.name),
                false => format!("{name}: a {} has no fact \"{fact}\", only {}", prefab.name, has.join(", ")),
            });
        };
        let left_out = prefab.settings.iter().find(|s| s.name == REMEMBERED.name).is_none_or(|s| s.kind != Kind::YesNo(false));
        let remembered = of.for_good || !of.for_now && t.settings.get(REMEMBERED.name).and_then(|v| v.as_bool()).unwrap_or(left_out);
        Ok((format!("{place}.{thing}.{fact}"), FactInfo { starts: 0, lasts: if remembered { Lasts::ForGood } else { Lasts::UntilYouLeave } }))
    }

    /// `c` as it's written in `place`, its facts by their whole names, or what's wrong with it.
    pub(crate) fn condition(&self, kinds: &Catalogue, place: &str, mut c: Condition) -> Result<Condition, String> {
        let mut wrong = None;
        c.facts_mut(&mut |n| match self.fact(kinds, place, n) {
            Ok((whole, _)) => *n = whole,
            Err(e) => wrong = Some(e),
        });
        c.asks(&mut |of| match of {
            Condition::Has(i) if !kinds.has.contains(&i.as_str()) && !self.info.items.contains_key(i) => wrong = Some(self.unknown_item(i, &kinds.has)),
            Condition::Wears(i) if !kinds.wears.contains(&i.as_str()) => wrong = Some(unknown("something to wear", i, &kinds.wears)),
            _ => {}
        });
        wrong.map_or(Ok(c), Err)
    }

    /// When `thing`, placed in `place`, is there; and its settings. What's wrong goes to `say`, and
    /// the setting is left out.
    pub fn settings(&self, kinds: &Catalogue, place: &str, thing: &Thing, prefab: &Prefab, say: &mut dyn FnMut(String)) -> (Option<Condition>, Settings) {
        let mut out = Settings::default();
        for name in thing.settings.keys().filter(|n| !prefab.settings.iter().any(|s| s.name == **n)) {
            let names: Vec<&str> = prefab.settings.iter().map(|s| s.name).collect();
            say(unknown("setting", name, &names));
        }
        for s in prefab.settings {
            let v = match thing.settings.get(s.name).filter(|v| !v.is_null()) {
                Some(v) => match self.value(kinds, place, s, v) {
                    Ok(v) => Some(v),
                    Err(e) => {
                        say(format!("{}: {e}", s.name));
                        None
                    }
                },
                None if s.needed => {
                    say(format!("needs its setting \"{}\": {}", s.name, s.about));
                    None
                }
                None => left_out(s.kind),
            };
            if let Some(v) = v {
                out.0.insert(s.name, v);
            }
        }
        let when = thing.when.clone().and_then(|c| match self.condition(kinds, place, c) {
            Ok(c) => Some(c),
            Err(e) => {
                say(format!("when: {e}"));
                None
            }
        });
        (when, out)
    }

    fn value(&self, kinds: &Catalogue, place: &str, setting: &Setting, v: &serde_json::Value) -> Result<Value, String> {
        let text = |what: &str| v.as_str().ok_or_else(|| format!("{v} should be {what}, in quotes"));
        Ok(match setting.kind {
            Kind::YesNo(_) => Value::YesNo(v.as_bool().ok_or_else(|| format!("{v} should be true or false"))?),
            Kind::Number(from, to, _) => match v.as_f64().map(|n| n as f32) {
                Some(n) if (from..=to).contains(&n) => Value::Number(n),
                _ => return Err(format!("{v} should be a number from {from} to {to}")),
            },
            Kind::Choice(names) => {
                let s = text("one of its choices")?;
                Value::Choice(names.iter().position(|n| *n == s).ok_or_else(|| format!("\"{s}\" isn't one of {}", names.join(", ")))?)
            }
            Kind::When => {
                let s = text("a condition")?;
                let c = s.parse::<Condition>().map_err(|e| format!("\"{s}\": {e}"))?;
                Value::When(self.condition(kinds, place, c)?)
            }
            Kind::Item => match text("an item")? {
                s if kinds.items.contains(&s) || self.info.items.contains_key(s) => Value::Item(s.into()),
                s => return Err(self.unknown_item(s, &kinds.items)),
            },
            Kind::Drop => named("thing to drop", text("something to drop")?, &kinds.drops).map(Value::Drop)?,
            Kind::Loot => match text("something to drop, or nothing")? {
                "nothing" => Value::Loot(None),
                s => Value::Loot(Some(named("thing to drop", s, &[&kinds.drops[..], &kinds.mixes].concat())?)),
            },
            Kind::Text(_) => Value::Text(text("words")?.to_string()),
            Kind::Talk => {
                let s = text("a conversation")?;
                if !self.conversations.contains_key(s) {
                    return Err(format!("there's no conversation \"{s}\"{} (they're the files in conversations)", nearest(s, self.conversations.keys())));
                }
                Value::Talk(s.into())
            }
            Kind::Path => {
                let s = text("a path")?;
                let paths = self.places.get(place).map(|p| &p.paths);
                match paths.and_then(|p| p.get(s)) {
                    None => return Err(format!("this place has no path \"{s}\"{}", nearest(s, paths.into_iter().flat_map(|p| p.keys())))),
                    Some(p) if p.len() < setting.points => return Err(format!("the path \"{s}\" needs {} points or more", setting.points)),
                    Some(_) => Value::Path(s.into()),
                }
            }
            Kind::Spawn => {
                let s = text("a spawn")?;
                let spawns = self.places.get(place).map(|p| &p.spawns);
                if !spawns.is_some_and(|p| p.contains_key(s)) {
                    return Err(format!("this place has no spawn \"{s}\"{}", nearest(s, spawns.into_iter().flat_map(|p| p.keys()))));
                }
                Value::Spawn(s.into())
            }
            Kind::Way => {
                let s = text("a place, or place.spawn")?;
                let (place, spawn) = self.way(s)?;
                Value::Way { place, spawn }
            }
            Kind::Size(_) => match serde_json::from_value::<[f32; 3]>(v.clone()) {
                Ok(s) if s.iter().all(|&n| n > 0.0) => Value::Size(s),
                _ => return Err(format!("{v} should be [width, height, depth], each more than 0")),
            },
            Kind::Color(_) => Value::Color(text("a colour")?.parse::<Color>().map_err(|_| format!("{v} should be a colour, as \"#c08040\""))?.0),
            Kind::Script => {
                let s = text("a script")?;
                if !self.scripts.contains_key(s) {
                    return Err(format!("there's no script \"{s}\"{} (they're the files in scripts)", nearest(s, self.scripts.keys())));
                }
                Value::Script(s.into())
            }
            Kind::Asset(of) => {
                let s = text("the original's file and the name in it, such as object_tk/gDampeSkel")?;
                match s.split_once('/') {
                    Some((file, name)) => Value::Asset { file: Some(file.into()), name: name.into() },
                    None if of == Asset::Animation => Value::Asset { file: None, name: s.into() },
                    None => return Err(format!("\"{s}\" should have the file it's in before it, such as object_tk/gDampeSkel")),
                }
            }
            Kind::Goods => Value::Goods(goods(kinds, v, &mut |c| self.condition(kinds, place, c))?),
            Kind::Values => Value::Values(v.as_object().ok_or_else(|| format!("{v} should be names and values, such as {{ \"speed\": 3 }}"))?.clone()),
        })
    }

    /// Everything wrong with the things placed and the story's facts.
    pub fn check_things(&self, kinds: &Catalogue) -> Vec<Problem> {
        let mut out = Vec::new();
        for f in self.info.facts.keys().filter(|f| !is_id(f) || WORDS.contains(&f.as_str())) {
            out.push(Problem { file: "project.json".into(), what: format!("\"{f}\" can't be a fact's name: use small letters, digits and _, and none of the words of conditions") });
        }
        out.extend(self.check_scripts(kinds));
        self.check_items(kinds, &mut |what| out.push(Problem { file: "project.json".into(), what }));
        self.check_songs(&mut |what| out.push(Problem { file: "project.json".into(), what }));
        for (id, c) in &self.conversations {
            c.check(self, kinds, &mut |what| out.push(Problem { file: format!("conversations/{id}.json"), what }));
        }
        for (id, p) in &self.places {
            let file = format!("places/{id}/place.json");
            for (i, t) in p.things.iter().enumerate() {
                let mut say = |what: String| out.push(Problem { file: file.clone(), what: format!("{}: {what}", t.id) });
                if !is_id(&t.id) || t.id == "me" {
                    say("this can't be a thing's name: use small letters, digits and _".into());
                }
                if p.things[..i].iter().any(|o| o.id == t.id) {
                    say("there are two things of this name".into());
                }
                if room_of(&t.id).is_some() {
                    say("this can't be a thing's name: it's how conditions call a room".into());
                }
                if t.rooms.len() > 2 {
                    say("a thing is in one room, or between two".into());
                }
                if t.at.iter().any(|c| c.abs() > i16::MAX as f32) {
                    say(format!("it's too far out: a place reaches {} units from its middle", i16::MAX));
                }
                match kinds.prefab(&t.prefab) {
                    Some(prefab) => {
                        let (_, settings) = self.settings(kinds, id, t, prefab, &mut say);
                        for (name, v) in &settings.0 {
                            if let Value::Talk(c) = v
                                && let Some(talk) = self.conversations.get(c)
                            {
                                self.said_by(kinds, id, t, talk, &mut |what| say(format!("{name}: {c}, {what}")));
                            }
                        }
                    }
                    None => say(unknown("prefab", &t.prefab, &kinds.prefabs.iter().map(|p| p.name).collect::<Vec<_>>())),
                }
            }
        }
        out
    }
}

fn left_out(kind: Kind) -> Option<Value> {
    match kind {
        Kind::YesNo(b) => Some(Value::YesNo(b)),
        Kind::Number(_, _, n) => n.map(Value::Number),
        Kind::Choice(_) => Some(Value::Choice(0)),
        Kind::Size(s) => Some(Value::Size(s)),
        Kind::Color(c) => Some(Value::Color(c)),
        Kind::When | Kind::Item | Kind::Drop | Kind::Loot | Kind::Text(_) | Kind::Talk | Kind::Path | Kind::Spawn | Kind::Way | Kind::Script | Kind::Asset(_) | Kind::Values | Kind::Goods => None,
    }
}

pub(crate) fn unknown(what: &str, name: &str, names: &[&str]) -> String {
    let all: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    format!("there's no {what} \"{name}\"{}", nearest(name, all.iter()))
}

fn named(what: &str, name: &str, names: &[&'static str]) -> Result<&'static str, String> {
    names.iter().copied().find(|n| *n == name).ok_or_else(|| unknown(what, name, names))
}
