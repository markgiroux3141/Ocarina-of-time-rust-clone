//! A whole world in the editor (docs/adr/0111): a project (`kit_project`) with the level builder's
//! document of each place it draws. The place being edited has its document in the App's own `doc`,
//! where every tool of the builder's works on it; the others' wait here.
//!
//! In a place's folder, `shape.json` is the document and `model/` what the game reads, exported from
//! it whenever the world is saved. A place without a `shape.json` (one of the original's, or a level
//! exported elsewhere) can't be reshaped, but everything can be placed in it.

mod checks;
mod disk;
pub mod fronts;
mod looks;
pub mod rooms;
pub mod shape;
#[cfg(test)]
mod walk;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use kit_project::{Catalogue, Conversation, Info, Place, Project};
use overworld::Doc;

pub use checks::Checks;
pub use disk::{Exports, Parts, make_models};
pub use looks::{ThingLooks, kit_exe};

use crate::scene::Scene;

/// What a place is known by whatever it's called.
pub type Key = u32;

pub struct World {
    pub project: Project,
    pub kinds: Catalogue,
    /// The place being edited.
    pub at: String,
    /// The builder's documents of the other places that have one.
    pub docs: BTreeMap<String, Arc<Doc>>,
    /// The place being edited has one: the App's.
    pub drawn: bool,
    pub keys: BTreeMap<String, Key>,
    disk: disk::Disk,
    pub exports: Exports,
    pub checks: Checks,
    pub looks: ThingLooks,
    /// Its own textures (`overworld::own`), as its files have them.
    pub own: Arc<overworld::own::Set>,
    /// Its own models (`overworld::models`), the same.
    pub models: Arc<overworld::models::Models>,
}

/// Everything there is to undo: a level's document alone, or a world.
#[derive(Clone)]
pub struct Kept {
    /// By place; a level file's is `""`.
    docs: BTreeMap<String, Arc<Doc>>,
    world: Option<KeptWorld>,
    /// The place that was being edited: not itself an edit.
    pub at: String,
}

/// What stays the same between two is shared.
#[derive(Clone)]
struct KeptWorld {
    info: Arc<Info>,
    places: BTreeMap<String, Arc<Place>>,
    conversations: BTreeMap<String, Arc<Conversation>>,
    keys: BTreeMap<String, Key>,
}

/// `now` in an `Arc`: `was`, if it's the same.
fn shared<T: Clone + PartialEq>(now: &T, was: Option<&Arc<T>>) -> Arc<T> {
    was.filter(|w| ***w == *now).cloned().unwrap_or_else(|| Arc::new(now.clone()))
}

fn all_shared<T: Clone + PartialEq>(now: &BTreeMap<String, T>, was: Option<&BTreeMap<String, Arc<T>>>) -> BTreeMap<String, Arc<T>> {
    now.iter().map(|(k, v)| (k.clone(), shared(v, was.and_then(|w| w.get(k))))).collect()
}

fn same<T: PartialEq>(a: &BTreeMap<String, Arc<T>>, b: &BTreeMap<String, Arc<T>>) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|((k, x), (l, y))| k == l && (Arc::ptr_eq(x, y) || x == y))
}

fn unshared<T: Clone>(of: &BTreeMap<String, Arc<T>>) -> BTreeMap<String, T> {
    of.iter().map(|(k, v)| (k.clone(), (**v).clone())).collect()
}

/// Whether they're the same but for which room is being edited.
pub fn same_place(a: &Doc, b: &Doc) -> bool {
    a == b || a.has_rooms() && a.rooms.len() == b.rooms.len() && a.in_order() == b.in_order()
}

impl Kept {
    pub fn of(doc: &Doc, world: Option<&World>, was: Option<&Kept>) -> Kept {
        let at = world.map_or(String::new(), |w| w.at.clone());
        let mut docs = world.map_or(BTreeMap::new(), |w| w.docs.clone());
        if world.is_none_or(|w| w.drawn) {
            docs.insert(at.clone(), shared(doc, was.and_then(|w| w.docs.get(&at))));
        }
        let was = was.and_then(|w| w.world.as_ref());
        let world = world.map(|w| KeptWorld {
            info: shared(&w.project.info, was.map(|w| &w.info)),
            places: all_shared(&w.project.places, was.map(|w| &w.places)),
            conversations: all_shared(&w.project.conversations, was.map(|w| &w.conversations)),
            keys: w.keys.clone(),
        });
        Kept { docs, world, at }
    }

    /// Whether there's nothing to undo between them. Which room is being edited is nothing.
    pub fn same(&self, other: &Kept) -> bool {
        let docs = |a: &BTreeMap<String, Arc<Doc>>, b: &BTreeMap<String, Arc<Doc>>| a.len() == b.len() && a.iter().zip(b).all(|((k, x), (l, y))| k == l && (Arc::ptr_eq(x, y) || same_place(x, y)));
        docs(&self.docs, &other.docs)
            && match (&self.world, &other.world) {
                (Some(a), Some(b)) => (Arc::ptr_eq(&a.info, &b.info) || a.info == b.info) && same(&a.places, &b.places) && same(&a.conversations, &b.conversations) && a.keys == b.keys,
                (None, None) => true,
                _ => false,
            }
    }

    /// The document of the place it was at.
    pub fn doc(&self) -> Option<&Doc> {
        self.docs.get(&self.at).map(|d| &**d)
    }

    /// Changes a place's document without that being an edit.
    pub fn change_doc(&mut self, at: &str, f: impl FnOnce(&mut Doc)) {
        if let Some(d) = self.docs.get_mut(at) {
            f(Arc::make_mut(d));
        }
    }

    pub fn change_place(&mut self, at: &str, f: impl FnOnce(&mut Place)) {
        if let Some(p) = self.world.as_mut().and_then(|w| w.places.get_mut(at)) {
            f(Arc::make_mut(p));
        }
    }
}

impl World {
    /// Makes the world as it was `kept`. The document of the place being edited is returned: the
    /// App's now, if the place has one.
    pub fn restore(&mut self, kept: &Kept) -> Option<Doc> {
        let w = kept.world.as_ref()?;
        self.project.info = (*w.info).clone();
        self.project.places = unshared(&w.places);
        self.project.conversations = unshared(&w.conversations);
        self.keys = w.keys.clone();
        self.docs = kept.docs.clone();
        self.at = kept.at.clone();
        self.take_doc()
    }

    /// Takes out the document of the place being edited, if it has one.
    fn take_doc(&mut self) -> Option<Doc> {
        let doc = self.docs.remove(&self.at).map(|d| (*d).clone());
        self.drawn = doc.is_some();
        doc
    }

    /// Edits the place `to`, with `doc`, the document of the one edited until now, put away. Returns
    /// the new one's.
    pub fn go(&mut self, doc: &Doc, to: &str) -> Option<Doc> {
        if self.drawn {
            self.docs.insert(self.at.clone(), Arc::new(doc.clone()));
        }
        self.at = to.to_string();
        self.take_doc()
    }

    pub fn key(&self) -> Key {
        self.keys.get(&self.at).copied().unwrap_or(0)
    }

    pub fn place(&self) -> &Place {
        // The place being edited is always there: whatever takes one out goes to another first.
        &self.project.places[&self.at]
    }

    pub fn place_mut(&mut self) -> &mut Place {
        self.project.places.entry(self.at.clone()).or_default()
    }

    /// Adds a place, with the builder's document if it's to be drawn. Everything's on disk only once
    /// it's saved.
    pub fn add(&mut self, id: &str, place: Place, doc: Option<Doc>) {
        self.project.places.insert(id.into(), place);
        if let Some(mut d) = doc {
            d.name = id.into();
            self.docs.insert(id.into(), Arc::new(d));
        }
        let key = self.disk.new_key();
        self.keys.insert(id.into(), key);
    }

    /// Adds one of the original's, with what's said there: its ground and the others' lead to each
    /// other.
    pub fn add_ready(&mut self, id: &str, place: Place, talks: BTreeMap<String, kit_project::Conversation>, facts: BTreeMap<String, kit_project::FactInfo>) -> Result<(), String> {
        self.project.add_ready(id, place, talks, facts).map_err(|e| format!("{e:#}"))?;
        let key = self.disk.new_key();
        self.keys.insert(id.into(), key);
        Ok(())
    }

    /// Takes a place out (not the one being edited). Its folder goes to the world's `.deleted`.
    pub fn remove(&mut self, id: &str) {
        self.project.places.remove(id);
        self.docs.remove(id);
        self.keys.remove(id);
    }

    /// Gives a place another name, wherever it's used. Returns the scripts that may name it.
    pub fn rename_place(&mut self, from: &str, to: &str) -> Result<Vec<String>, String> {
        let scripts = self.project.rename(&self.kinds, &kit_project::Named::Place, from, to)?;
        if let Some(k) = self.keys.remove(from) {
            self.keys.insert(to.into(), k);
        }
        if let Some(d) = self.docs.remove(from) {
            self.docs.insert(to.into(), d);
        }
        if self.at == from {
            self.at = to.into();
        }
        Ok(scripts)
    }
}

/// The builder's plan has x east and y north, and its heights are z; a project's `at` is x east, y
/// up, z south.
pub fn plan(at: [f32; 3]) -> [f64; 2] {
    // never -0
    [at[0] as f64, 0.0 - at[2] as f64]
}

pub fn game(p: [f64; 2], height: f64) -> [f32; 3] {
    // To a hundredth, so that a file says 12.5 and not 12.500001; and never -0.
    [p[0], height, -p[1]].map(|v| (v * 100.0).round() as f32 / 100.0 + 0.0)
}

/// Everything in `place` that stands somewhere: its things, spawns and paths' points.
fn standing(place: &mut Place) -> impl Iterator<Item = &mut [f32; 3]> {
    place.things.iter_mut().map(|t| &mut t.at).chain(place.spawns.values_mut().map(|s| &mut s.at)).chain(place.paths.values_mut().flatten())
}

/// How far from a floor still counts as standing on it.
pub const ON_FLOOR: f64 = 1.0;

/// Whatever stood on a floor of `was` stands on the floor nearest there in `now`: the ground was
/// raised under it, or lowered.
pub fn settle(place: &mut Place, was: &Scene, now: &Scene) {
    let doors: Vec<(usize, [f32; 3])> = place.things.iter_mut().enumerate().filter_map(|(i, t)| rooms::settle_door(t, was, now).then_some((i, t.at))).collect();
    for at in standing(place) {
        let (p, y) = (plan(*at), at[1] as f64);
        if was.floor_near(p, y).is_none_or(|f| (f - y).abs() > ON_FLOOR) {
            continue;
        }
        if let Some(f) = now.floor_near(p, y).filter(|f| (f - y).abs() > 0.05) {
            at[1] = (f * 100.0).round() as f32 / 100.0;
        }
    }
    // a door stands on the floors before and behind it, not on that of its own opening
    for (i, at) in doors {
        place.things[i].at = at;
    }
}

/// Puts everything in `place` down on the highest floor there: it was made before the floor was.
pub fn land(place: &mut Place, on: &Scene) {
    for at in standing(place) {
        if let Some(f) = on.floor_z(plan(*at)) {
            at[1] = (f * 100.0).round() as f32 / 100.0;
        }
    }
}

/// What the editor remembers of the fixed shapes read so far, by what they're of.
pub type Shapes = HashMap<String, Arc<shape::Fixed>>;
