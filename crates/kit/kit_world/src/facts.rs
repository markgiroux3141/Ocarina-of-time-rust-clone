//! What the world remembers: the things' facts (`yard.gate.open`) and the story's (`met_zelda`), each a
//! whole number, by name. The project says what each starts as and how long it lasts
//! (`kit_project::FactInfo`, in `GameAssets::facts`); here is what has changed since.
//!
//! Conditions (`kit_project::Condition`) are asked of the play state.

use std::collections::BTreeMap;

use kit_project::{Age, Asked, Condition, Lasts};

use crate::play::PlayState;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// The ones that last for good: they're saved with the game.
    pub for_good: BTreeMap<String, i32>,
    /// The ones forgotten when Link leaves the place.
    pub here: BTreeMap<String, i32>,
    /// Link leaves by a blue warp: he comes down out of the air where he arrives.
    pub by_blue_warp: bool,
    /// The place (`play.scene_id`) `here` is of.
    pub(crate) place: u16,
}

impl Facts {
    /// Those of a saved game.
    pub fn saved(for_good: BTreeMap<String, i32>) -> Facts {
        Facts { for_good, ..Default::default() }
    }

    /// Link has come to a place: what was of another is forgotten.
    pub(crate) fn enter(&mut self, place: u16) {
        if place != self.place {
            self.here.clear();
            self.place = place;
        }
    }
}

impl PlayState {
    /// The fact with this whole name: what it was last set to, or what it starts as.
    pub fn fact(&self, name: &str) -> i32 {
        let set = self.facts.here.get(name).or_else(|| self.facts.for_good.get(name));
        set.copied().or_else(|| Some(self.assets.as_ref()?.facts.get(name)?.starts)).unwrap_or(0)
    }

    pub fn set_fact(&mut self, name: &str, v: i32) {
        let lasts = self.assets.as_ref().and_then(|a| a.facts.get(name)).map_or(Lasts::ForGood, |f| f.lasts);
        let of = if lasts == Lasts::ForGood { &mut self.facts.for_good } else { &mut self.facts.here };
        match of.get_mut(name) {
            Some(was) => *was = v,
            None => {
                of.insert(name.to_string(), v);
            }
        }
    }
}

impl Asked for PlayState {
    fn link(&self) -> Age {
        if self.save.adult { Age::Adult } else { Age::Child }
    }
    fn night(&self) -> bool {
        !self.save.is_day()
    }
    fn clock(&self) -> u16 {
        self.save.day_time
    }
    fn has(&self, item: &str) -> bool {
        self.has_own_item(item) || crate::item_names::has(&self.save, item)
    }
    fn wears(&self, mask: &str) -> bool {
        if crate::item_names::wears(&self.save, mask) {
            return true;
        }
        let on = crate::face_reaction::player_get_mask(self) as usize;
        on.checked_sub(1).and_then(|i| crate::item_names::MASKS.get(i)) == Some(&mask)
    }
    fn fact(&self, name: &str) -> i32 {
        PlayState::fact(self, name)
    }
}

impl PlayState {
    /// Whether `c` holds; without a condition, no.
    pub fn holds(&self, c: Option<&Condition>) -> bool {
        c.is_some_and(|c| c.holds(self))
    }
}
