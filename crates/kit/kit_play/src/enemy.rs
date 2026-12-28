//! What every enemy shares: how much it takes, what it does to Link, what it leaves behind, and
//! being beaten.

use glam::Vec3;
use kit_project::{Fact, Kind, REMEMBERED, Setting};
use kit_world::actor::Actor;
use kit_world::play::PlayState;
use kit_world::things::{Loot, Thing};

use crate::loot;

/// How much it takes, `n` if left out.
pub const fn health(n: f32) -> Setting {
    Setting::new("health", Kind::Number(1.0, 250.0, Some(n)), "how much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2")
}

/// What it does to Link, `n` if left out.
pub const fn hurts(n: f32) -> Setting {
    Setting::new("hurts", Kind::Number(0.0, 15.0, Some(n)), "how many hearts its attack costs Link, in quarters")
}

pub use crate::loot::DROPS;
/// The original's enemies come back: so do these, unless they're told not to.
pub const STAYS_BEATEN: Setting = Setting::new(REMEMBERED.name, Kind::YesNo(false), "it stays beaten for good; no: it's back when Link comes again");

const BEATEN: &str = "beaten";
pub const FACTS: &[Fact] = &[Fact::new(BEATEN, "Link has beaten it"), loot::TAKEN];

/// As it's placed: whether it was beaten for good. If not, it's back.
pub fn is_beaten(play: &mut PlayState, thing: &Thing) -> bool {
    if !thing.remembered() && play.thing_fact(thing, BEATEN) {
        play.set_thing_fact(thing, BEATEN, false);
    }
    play.thing_fact(thing, BEATEN)
}

/// Its health and what its attack does, as set.
pub fn set_strength(actor: &mut Actor, attack: &mut u8, thing: &Thing) {
    if let Some(n) = thing.settings.number("health") {
        actor.col_chk_info.health = n as _;
    }
    if let Some(n) = thing.settings.number("hurts") {
        *attack = sixteenths(n);
    }
}

/// What a shot of its does to Link, `n` sixteenths of a heart if it isn't set.
pub fn shot(thing: &Thing, n: u8) -> u8 {
    thing.settings.number("hurts").map_or(n, sixteenths)
}

pub(crate) fn sixteenths(hearts: f32) -> u8 {
    ((hearts * 4.0).round() * 4.0) as u8
}

/// What it leaves behind, for one that leaves something of its own.
pub const DROPS_INSTEAD: Setting = Setting::new(DROPS.name, Kind::Loot, "what it leaves behind, in place of what the original's does");

/// Leaves what the project says at `pos`, if it says.
pub fn leave_instead(play: &mut PlayState, thing: &Thing, pos: Vec3) -> bool {
    let says = thing.loot(DROPS.name) != Loot::ByChance;
    if says {
        loot::leave(play, thing, None, pos, -1);
    }
    says
}

/// It's beaten. What it leaves is its own affair.
pub fn set_beaten(play: &mut PlayState, thing: &Thing) {
    play.set_thing_fact(thing, BEATEN, true);
}

/// It's beaten, and leaves what it does at `pos`: by chance, one of the original's drop table
/// `table` (`COLLECTIBLE_DROP_TABLE_*`).
pub fn beaten(play: &mut PlayState, actor: &Actor, thing: &Thing, table: i16) {
    set_beaten(play, thing);
    loot::leave(play, thing, Some(actor), actor.world_pos, table);
}
