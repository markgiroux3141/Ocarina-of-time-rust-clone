//! Items of a project's own: what Link is given, holds up, carries and hands over, beside the
//! original's.
//!
//! ```json
//! "items": { "clock_key": { "name": "the clock's key", "model": "own/clock_key", "says": "You got the clock's key!" } }
//! ```
//!
//! They're named wherever an item of the original's is: by `gives`, by a chest's `holds`, by `has`.
//! Only they can be taken from him again, by `takes`.

use serde::{Deserialize, Serialize};

use crate::condition::WORDS;
use crate::things::{Catalogue, unknown};
use crate::{OWN, Project, is_id, nearest};

/// Where the pictures of a world's own items are, in its folder.
pub const PICTURES: &str = "textures";

/// `project.json`'s `items`, one of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnItem {
    /// What it's called: `the clock's key`.
    pub name: String,
    /// The model of the project's own that Link holds up: `own/clock_key`.
    pub model: String,
    /// How large he holds it: 1 is as large as the original's things are, whatever size the model is.
    #[serde(default = "as_theirs", skip_serializing_if = "is_as_theirs")]
    pub scale: f32,
    /// The words as he gets it. Left out, `You got the clock's key!`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// Its picture on the pause screen: a PNG in `textures`, by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

fn as_theirs() -> f32 {
    1.0
}

fn is_as_theirs(n: &f32) -> bool {
    *n == as_theirs()
}

impl OwnItem {
    /// The words as Link gets it.
    pub fn words(&self) -> String {
        self.says.clone().unwrap_or_else(|| format!("You got {}!", self.name))
    }

    /// Its model's name among the project's.
    pub fn model_name(&self) -> Option<&str> {
        self.model.split_once('/').filter(|(file, _)| *file == OWN).map(|(_, name)| name)
    }
}

impl Project {
    /// Where an icon is.
    pub fn picture(&self, name: &str) -> std::path::PathBuf {
        self.folder.join(PICTURES).join(format!("{name}.png"))
    }

    /// That there's no such item, neither in `names` nor of the project's own.
    pub(crate) fn unknown_item(&self, name: &str, names: &[&str]) -> String {
        unknown("item", name, &names.iter().copied().chain(self.info.items.keys().map(String::as_str)).collect::<Vec<_>>())
    }

    /// What's wrong with taking `name` from Link, if anything is.
    pub(crate) fn cant_take(&self, kinds: &Catalogue, name: &str) -> Option<String> {
        if self.info.items.contains_key(name) {
            return None;
        }
        Some(match kinds.items.contains(&name) || kinds.has.contains(&name) {
            true => format!("it can't take \"{name}\": only items of the project's own can be taken, by the names project.json's items has"),
            false => format!("there's no item \"{name}\" in project.json's items{}", nearest(name, self.info.items.keys())),
        })
    }

    /// What's wrong with the items of its own.
    pub(crate) fn check_items(&self, kinds: &Catalogue, say: &mut dyn FnMut(String)) {
        for name in self.info.words.keys().filter(|n| !kinds.items.contains(&n.as_str())) {
            say(format!("words: {}", unknown("item of the original's", name, &kinds.items)));
        }
        for (id, item) in &self.info.items {
            let mut say = |what: String| say(format!("the item \"{id}\": {what}"));
            if !is_id(id) || WORDS.contains(&id.as_str()) {
                say("this can't be an item's name: use small letters, digits and _, and none of the words of conditions".into());
            }
            if [&kinds.items, &kinds.has, &kinds.drops].iter().any(|names| names.contains(&id.as_str())) {
                say("the original has an item of this name: call yours something else".into());
            }
            match item.model_name() {
                Some(m) if self.models.contains(m) || self.creatures.contains(m) => {}
                Some(m) => say(format!("there's no model \"{}\"{} (they're the files in models)", item.model, nearest(m, self.models.iter().chain(&self.creatures)))),
                None => say(format!("its model \"{}\" should be one of the project's own, such as {OWN}/{id}", item.model)),
            }
            if !(item.scale > 0.0 && item.scale.is_finite()) {
                say(format!("its scale should be more than 0, and it's {}", item.scale));
            }
            if let Some(icon) = item.icon.as_ref().filter(|i| !self.picture(i).is_file()) {
                say(format!("there's no picture {PICTURES}/{icon}.png for its icon"));
            }
        }
    }
}
