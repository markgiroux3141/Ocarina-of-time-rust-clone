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
}

impl Facts {
    /// Link has left the place.
    pub fn leave(&mut self) {
        self.here.clear();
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
        crate::item_names::has(&self.save, item)
    }
    fn wears(&self, mask: &str) -> bool {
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
