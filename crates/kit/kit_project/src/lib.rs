//! A project: a world as a folder of text files (docs/engine/PROJECT-FORMAT.md).
//!
//! ```text
//! my_world/
//!   project.json             its name, and where a new game starts
//!   places/yard/place.json   one place: its model, its light and music, where Link can start,
//!                            and the things in it
//!   places/yard/model/       the place's shape, as the level builder exports it
//!   conversations/tour.json  what somebody says
//!   scripts/giant.luau       what something does that no setting says
//!   models/beam.json         a model of the world's own; what's made of it is in models/beam/
//!   textures/key.png         the picture of an item of its own, for the pause screen
//! ```
//!
//! A project names the original's assets (`"like": "spot04"`) and never contains them. This crate
//! reads, writes and checks one; it knows nothing of the game that plays it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

pub mod condition;
pub mod conversation;
pub mod goods;
pub mod items;
mod layout;
pub mod names;
mod scripts;
pub mod songs;
mod things;
mod values;
pub use condition::{Asked, Condition};
pub use conversation::Conversation;
pub use goods::{Good, HIGHEST_PRICE, SHELF_SPOTS};
pub use items::{OwnItem, PICTURES};
pub use names::{FactUse, Named, Spot};
pub use things::{Act, Asset, Board, Catalogue, Color, Fact, FactInfo, Kind, Lasts, Prefab, REMEMBERED, Setting, Settings, Thing, Value, room_name, room_of};
pub use things::CLEARED;
pub use values::{Age, Facing, TimeOfDay};

/// The format this crate writes, and the newest it reads.
pub const FORMAT: u32 = 1;

/// What a script's file ends in.
pub const SCRIPT: &str = "luau";

/// The folder a place's model is in, unless its file says another.
pub const MODEL: &str = "model";

/// The spawn a place has without naming any: where its model says Link starts.
pub const DEFAULT_SPAWN: &str = "start";

/// `project.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Info {
    pub format: u32,
    pub name: String,
    pub start: NewGame,
    /// What the story remembers that no thing does: `met_zelda`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub facts: BTreeMap<String, FactInfo>,
    /// Items of its own, beside the original's: `clock_key`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub items: BTreeMap<String, OwnItem>,
    /// Songs of its own, by the original's whose places they take: `lullaby`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub songs: BTreeMap<String, songs::OwnSong>,
    /// What's said as Link gets one of the original's items, in place of its own words: `fairy_ocarina`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub words: BTreeMap<String, String>,
}

/// How a new game starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewGame {
    pub place: String,
    #[serde(default = "default_spawn", skip_serializing_if = "is_default_spawn")]
    pub spawn: String,
    #[serde(default)]
    pub link: Age,
    #[serde(default)]
    pub time: TimeOfDay,
    /// How many hearts he has.
    #[serde(default = "default_hearts", skip_serializing_if = "is_default_hearts")]
    pub hearts: u8,
    /// What he has already, by the names `gives` has (`bow`, `hylian_shield`, items of the project's own), and `master_sword`. He wears what can be
    /// worn, and the first three that can be are on the C buttons.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub has: Vec<String>,
    /// Every item, upgrade and song from the start, for trying things out. Not the dungeons' keys and maps.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_items: bool,
}

fn default_hearts() -> u8 {
    3
}

fn is_default_hearts(n: &u8) -> bool {
    *n == default_hearts()
}

/// `places/<id>/place.json`. What it leaves out is as in the place of the original it's `like`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The folder of the place's shape, inside the place's own.
    #[serde(default = "default_model", skip_serializing_if = "is_default_model")]
    pub model: String,
    /// The original's place whose shape it has, in place of a model of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    /// The original's place (its scene file, `spot04`) whose light, sky, music and echo it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub like: Option<String>,
    /// Another's light and sky instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<String>,
    /// Another's music and sounds of nature instead, or `none`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<String>,
    /// Too hot to stay in without the red tunic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hot: Option<bool>,
    /// The view wavers in the heat, as in the original's hot places, but Link can stay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shimmers: Option<bool>,
    /// The sky is drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky: Option<bool>,
    /// Time passes here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_passes: Option<bool>,
    /// How far one sees here, when that's further than the original's 12,800 units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sees: Option<i16>,
    /// The colour what's far off fades into, in place of that of the light.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub haze: Option<Color>,
    /// Where Link can start, by name. Without any there's `start`, the model's own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spawns: BTreeMap<String, Spawn>,
    /// Ways to walk, by name: points on the ground, in order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paths: BTreeMap<String, Vec<[f32; 3]>>,
    /// Where the original's ground leads, for a place with its shape: the ground of a way out has a
    /// number, from 1, and this is the list it's in. Each is a place, or `place.spawn`; empty, or a
    /// place the project hasn't got, it leads nowhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exits: Vec<String>,
    /// What's placed here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub things: Vec<Thing>,
}

/// Where Link stands and which way he looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// x east, y up, z south, in the game's units (an adult Link is about 60 tall).
    pub at: [f32; 3],
    #[serde(default)]
    pub facing: Facing,
    /// Link comes in walking, the way he looks, rather than standing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub walks_in: bool,
    /// Which of the place's rooms he's in.
    #[serde(default, skip_serializing_if = "first_room")]
    pub room: u8,
}

fn first_room(n: &u8) -> bool {
    *n == 0
}

fn default_spawn() -> String {
    DEFAULT_SPAWN.into()
}

fn is_default_spawn(s: &str) -> bool {
    s == DEFAULT_SPAWN
}

fn default_model() -> String {
    MODEL.into()
}

fn is_default_model(s: &str) -> bool {
    s == MODEL || s.is_empty()
}

/// The folder of its own models, and what their files are called by among the original's.
pub const OWN_MODELS: &str = "models";
/// What a creature's file in that folder ends in.
pub const CREATURE: &str = "glb";
pub const OWN: &str = "own";

/// A project read from its folder.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub folder: PathBuf,
    pub info: Info,
    /// The places by id: their folders' names.
    pub places: BTreeMap<String, Place>,
    /// What people say, by name: their files'.
    pub conversations: BTreeMap<String, Conversation>,
    /// The scripts, by name: their files'.
    pub scripts: BTreeMap<String, String>,
    /// The names of its own models: their files' (docs/engine/MODELS.md).
    pub models: BTreeSet<String>,
    /// The names of its creatures: their files' in the same folder (docs/engine/CREATURES.md).
    pub creatures: BTreeSet<String>,
}

/// Something wrong with a project: where, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The file, from the project's folder: `places/yard/place.json`.
    pub file: String,
    pub what: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.what)
    }
}

impl Project {
    /// Reads the project in `folder`. A file that can't be read is an error; one that reads but
    /// makes no sense is `check`'s to say.
    pub fn read(folder: &Path) -> Result<Project> {
        ensure!(folder.join("project.json").is_file(), "{} isn't a project: it has no project.json", folder.display());
        // The format first, on its own: a newer one may have anything else in it.
        #[derive(Deserialize)]
        struct Format {
            format: u32,
        }
        let path = folder.join("project.json");
        let Format { format } = read_json(&path)?;
        ensure!(format <= FORMAT, "{}: made with a newer version of the engine (format {format}, and this one reads up to {FORMAT})", path.display());
        let info: Info = read_json(&path)?;
        let mut places = BTreeMap::new();
        let dir = folder.join("places");
        if dir.is_dir() {
            for e in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
                let p = e?.path().join("place.json");
                if p.is_file() {
                    let id = p.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy().into_owned();
                    places.insert(id, read_json(&p)?);
                }
            }
        }
        let mut conversations = BTreeMap::new();
        let dir = folder.join("conversations");
        if dir.is_dir() {
            for e in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
                let p = e?.path();
                if p.extension().is_some_and(|x| x == "json") {
                    conversations.insert(p.file_stem().unwrap_or_default().to_string_lossy().into_owned(), read_json(&p)?);
                }
            }
        }
        let mut scripts = BTreeMap::new();
        let dir = folder.join("scripts");
        if dir.is_dir() {
            for e in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
                let p = e?.path();
                if p.extension().is_some_and(|x| x == SCRIPT) {
                    let source = std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?;
                    scripts.insert(p.file_stem().unwrap_or_default().to_string_lossy().into_owned(), source.trim_start_matches('\u{feff}').to_string());
                }
            }
        }
        let own = |ends: &str| {
            let files = std::fs::read_dir(folder.join(OWN_MODELS)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == ends));
            files.map(|p| p.file_stem().unwrap_or_default().to_string_lossy().into_owned()).collect()
        };
        let (models, creatures) = (own("json"), own(CREATURE));
        Ok(Project { folder: folder.to_path_buf(), info, places, conversations, scripts, models, creatures })
    }

    /// Writes `project.json`, every place's file and the conversations; models and scripts are left
    /// alone.
    pub fn write(&self) -> Result<()> {
        write_json(&self.folder.join("project.json"), &self.info)?;
        for (id, p) in &self.places {
            write_json(&self.place_folder(id).join("place.json"), p)?;
        }
        for (id, c) in &self.conversations {
            write_json(&self.folder.join("conversations").join(format!("{id}.json")), c)?;
        }
        Ok(())
    }

    pub fn place_folder(&self, id: &str) -> PathBuf {
        self.folder.join("places").join(id)
    }

    /// Where a place's model is.
    pub fn model_folder(&self, id: &str) -> Option<PathBuf> {
        Some(self.place_folder(id).join(&self.places.get(id)?.model))
    }

    /// Where one of its own models is, as it's made for the game.
    pub fn own_model_folder(&self, name: &str) -> PathBuf {
        self.folder.join(OWN_MODELS).join(name)
    }

    /// Everything wrong with the project that can be told without the original's assets.
    pub fn check(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut say = |file: String, what: String| out.push(Problem { file, what });
        let start = &self.info.start;
        match self.places.get(&start.place) {
            None if self.places.is_empty() => say("project.json".into(), "the project has no places yet".into()),
            None => say("project.json".into(), format!("a new game starts in \"{}\", and there's no such place{}", start.place, nearest(&start.place, self.places.keys()))),
            Some(p) if !p.has_spawn(&start.spawn) => {
                say("project.json".into(), format!("a new game starts at \"{}\" in \"{}\", which has no such spawn{}", start.spawn, start.place, nearest(&start.spawn, p.spawns.keys())))
            }
            _ => {}
        }
        for id in self.conversations.keys().filter(|id| !is_id(id)) {
            say(format!("conversations/{id}.json"), format!("\"{id}\" can't be a conversation's name: use small letters, digits and _"));
        }
        for id in self.scripts.keys().filter(|id| !is_id(id)) {
            say(format!("scripts/{id}.{SCRIPT}"), format!("\"{id}\" can't be a script's name: use small letters, digits and _"));
        }
        for id in self.models.iter() {
            if !is_id(id) {
                say(format!("{OWN_MODELS}/{id}.json"), format!("\"{id}\" can't be a model's name: use small letters, digits and _"));
            } else if !self.own_model_folder(id).join("level.json").is_file() {
                say(format!("{OWN_MODELS}/{id}.json"), "it hasn't been made yet: open the world in the editor, which makes it".into());
            }
        }
        for id in &self.creatures {
            if !is_id(id) {
                say(format!("{OWN_MODELS}/{id}.{CREATURE}"), format!("\"{id}\" can't be a creature's name: use small letters, digits and _"));
            } else if self.models.contains(id) {
                say(format!("{OWN_MODELS}/{id}.{CREATURE}"), format!("there's a model {id}.json too, and own/{id} can be only one of them"));
            }
        }
        for (id, p) in &self.places {
            let file = format!("places/{id}/place.json");
            if !is_id(id) {
                say(file.clone(), format!("\"{id}\" can't be a place's name: use small letters, digits and _"));
            }
            for s in p.spawns.keys().filter(|s| !is_id(s)) {
                say(file.clone(), format!("\"{s}\" can't be a spawn's name: use small letters, digits and _"));
            }
            for (n, points) in &p.paths {
                if !is_id(n) {
                    say(file.clone(), format!("\"{n}\" can't be a path's name: use small letters, digits and _"));
                }
                if points.is_empty() {
                    say(file.clone(), format!("the path \"{n}\" has no points"));
                }
                if points.iter().flatten().any(|c| c.abs() > i16::MAX as f32) {
                    say(file.clone(), format!("the path \"{n}\" goes too far out: a place reaches {} units from its middle", i16::MAX));
                }
            }
            for e in p.exits.iter().filter(|e| !e.is_empty()) {
                let (to, spawn) = e.split_once('.').unwrap_or((e, ""));
                match self.places.get(to) {
                    Some(p) if !spawn.is_empty() && !p.has_spawn(spawn) => say(file.clone(), format!("an exit leads to {e}, and \"{to}\" has no such spawn{}", nearest(spawn, p.spawns.keys()))),
                    None if !is_id(to) => say(file.clone(), format!("the exit \"{e}\" should be a place, or place.spawn")),
                    _ => {}
                }
            }
            if p.original.is_none() && !p.exits.is_empty() {
                say(file.clone(), "only a place with the original's shape has exits in its ground: put an exits/box where this one leads out".into());
            }
            if p.original.is_some() {
                if p.spawns.is_empty() {
                    say(file.clone(), "a place with the original's shape needs a spawn: where Link can start".into());
                }
            } else if Path::new(&p.model).components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
                say(file.clone(), format!("the model \"{}\" has to be a folder inside the place's own", p.model));
            } else if !self.place_folder(id).join(&p.model).join("level.json").is_file() {
                say(file.clone(), format!("there's no level.json in its model's folder, places/{id}/{} (export the level there)", p.model));
            }
        }
        out
    }

    /// Makes a new project in `folder` (which must be empty, or not there yet) with one place, its
    /// model copied from `model` (a folder the level builder exported).
    pub fn create(folder: &Path, name: &str, place: &str, model: &Path) -> Result<Project> {
        if folder.exists() && std::fs::read_dir(folder).with_context(|| format!("reading {}", folder.display()))?.next().is_some() {
            bail!("{} isn't empty", folder.display());
        }
        let mut p = Project::create_empty(folder, name, place);
        p.add_place(place, model)?;
        p.write()?;
        Ok(p)
    }

    /// A project with nothing in it yet, where a new game starts in the place `start`. Nothing is
    /// written.
    pub fn create_empty(folder: &Path, name: &str, start: &str) -> Project {
        let start = NewGame { place: start.into(), spawn: default_spawn(), link: Age::default(), time: TimeOfDay::default(), hearts: default_hearts(), has: vec![], all_items: false };
        let info = Info { format: FORMAT, name: name.into(), start, facts: BTreeMap::new(), items: BTreeMap::new(), songs: BTreeMap::new(), words: BTreeMap::new() };
        Project { folder: folder.to_path_buf(), info, places: BTreeMap::new(), conversations: BTreeMap::new(), scripts: BTreeMap::new(), models: BTreeSet::new(), creatures: BTreeSet::new() }
    }

    /// Adds a place with a copy of `model`'s `level.json` and textures. `write` writes its file.
    pub fn add_place(&mut self, id: &str, model: &Path) -> Result<()> {
        ensure!(is_id(id), "\"{id}\" can't be a place's name: use small letters, digits and _");
        ensure!(!self.places.contains_key(id), "there's already a place \"{id}\"");
        let place = Place { model: default_model(), ..Default::default() };
        copy_model(model, &self.place_folder(id).join(&place.model))?;
        self.places.insert(id.into(), place);
        Ok(())
    }

    /// Adds a place that's ready made, with what's said in it and what the story remembers of it.
    ///
    /// Its exits, and the others' into it, say the places by the names they have here.
    pub fn add_ready(&mut self, id: &str, mut place: Place, conversations: BTreeMap<String, Conversation>, facts: BTreeMap<String, FactInfo>) -> Result<()> {
        ensure!(is_id(id), "\"{id}\" can't be a place's name: use small letters, digits and _");
        ensure!(!self.places.contains_key(id), "there's already a place \"{id}\"");
        for (name, c) in conversations {
            // The same one may come with several places; one that was changed stays as it is.
            self.conversations.entry(name).or_insert(c);
        }
        for (name, f) in facts {
            self.info.facts.entry(name).or_insert(f);
        }
        let called = |e: &mut String, was: &str, is: &str| {
            if e.split('.').next() == Some(was) {
                *e = format!("{is}{}", &e[was.len()..]);
            }
        };
        for (other, p) in &self.places {
            if let Some(o) = p.original.as_ref().filter(|o| !self.places.contains_key(*o)) {
                place.exits.iter_mut().for_each(|e| called(e, o, other));
            }
        }
        if let Some(o) = place.original.clone().filter(|o| !self.places.contains_key(o)) {
            place.exits.iter_mut().for_each(|e| called(e, &o, id));
            self.places.values_mut().flat_map(|p| &mut p.exits).for_each(|e| called(e, &o, id));
        }
        self.places.insert(id.into(), place);
        Ok(())
    }

    /// Copies `model` over the place's own: the level was changed in the builder.
    pub fn replace_model(&self, id: &str, model: &Path) -> Result<()> {
        let to = self.model_folder(id).with_context(|| format!("there's no place \"{id}\"{}", nearest(id, self.places.keys())))?;
        copy_model(model, &to)
    }
}

impl Place {
    /// The spawn a way here leads to if it names none: `start`, or else the first.
    pub fn first_spawn(&self) -> &str {
        if self.has_spawn(DEFAULT_SPAWN) { DEFAULT_SPAWN } else { self.spawns.keys().next().map_or(DEFAULT_SPAWN, String::as_str) }
    }

    /// The room of the spawn nearest `at`.
    pub fn room_at(&self, at: [f32; 3]) -> u8 {
        let far = |s: &Spawn| s.at.iter().zip(at).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();
        self.spawns.values().min_by(|a, b| far(a).total_cmp(&far(b))).map_or(0, |s| s.room)
    }

    /// The rooms something is said to be in, in order: at least the first.
    pub fn rooms(&self) -> BTreeSet<u8> {
        let things = self.things.iter().flat_map(|t| t.rooms.iter().copied());
        std::iter::once(0).chain(self.spawns.values().map(|s| s.room)).chain(things).collect()
    }

    /// Whether the room `n` has something to beat.
    pub fn has_enemies(&self, n: u8) -> bool {
        self.things.iter().any(|t| (t.prefab.starts_with("enemies/") || t.prefab.starts_with("bosses/")) && (t.rooms == [n] || t.rooms.is_empty() && self.rooms().len() == 1 && n == 0))
    }

    pub fn has_spawn(&self, name: &str) -> bool {
        self.spawns.contains_key(name) || (self.spawns.is_empty() && name == DEFAULT_SPAWN)
    }
}

/// A name the project gives something: small letters, digits and `_`, starting with a letter.
pub fn is_id(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// `; did you mean "yard"?`, if one of `names` is close to `s`.
pub fn nearest<'a>(s: &str, names: impl Iterator<Item = &'a String>) -> String {
    names.map(|n| (distance(s, n), n)).min().filter(|&(d, _)| d <= 1 + s.len() / 4).map_or(String::new(), |(_, n)| format!("; did you mean \"{n}\"?"))
}

/// How many letters to change, add or drop to make `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (corner + (x != *y) as usize).min(up + 1).min(row[j] + 1);
            corner = up;
        }
    }
    row[b.len()]
}

/// A level the builder exported: its textures, then its `level.json` (whose time says it changed).
fn copy_model(from: &Path, to: &Path) -> Result<()> {
    ensure!(from.join("level.json").is_file(), "{} has no level.json: it isn't a level the builder exported", from.display());
    std::fs::create_dir_all(to).with_context(|| format!("making {}", to.display()))?;
    let textures = from.join("textures");
    if textures.is_dir() {
        std::fs::create_dir_all(to.join("textures"))?;
        for e in std::fs::read_dir(&textures)? {
            let e = e?.path();
            if e.is_file() {
                copy_file(&e, &to.join("textures").join(e.file_name().unwrap_or_default()))?;
            }
        }
    }
    copy_file(&from.join("level.json"), &to.join("level.json"))
}

fn copy_file(from: &Path, to: &Path) -> Result<()> {
    // Not `fs::copy`, which keeps the file's old time.
    std::fs::read(from).and_then(|b| std::fs::write(to, b)).with_context(|| format!("copying {} to {}", from.display(), to.display()))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    // serde_json says the line and column.
    serde_json::from_str(text.trim_start_matches('\u{feff}')).with_context(|| format!("in {}", path.display()))
}

/// Writes `v`, unless the file says the same already: how you laid it out is kept.
fn write_json<T: Serialize + serde::de::DeserializeOwned + PartialEq>(path: &Path, v: &T) -> Result<()> {
    if read_json::<T>(path).is_ok_and(|old| old == *v) {
        return Ok(());
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).with_context(|| format!("making {}", d.display()))?;
    }
    let s = layout::lay_out(&serde_json::to_string(v)?);
    // Beside it first, so that a crash can't leave half a file.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, s).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("writing {}", path.display()))
}
