//! What every enemy shares: how much it takes, what it does to Link, what it leaves behind, and
//! being beaten.

use kit_project::{Fact, Kind, REMEMBERED, Setting};
use kit_world::actor::Actor;
use kit_world::collision_check::ColliderElementInit;
use kit_world::play::PlayState;
use kit_world::things::{Loot, Thing};

use crate::en_item00::{EnItem00, ITEM00_HEART_CONTAINER, ITEM00_HEART_PIECE, ITEM00_SMALL_KEY, item_drop_collectible, item_drop_collectible_random};

/// How much it takes, `n` if left out.
pub const fn health(n: f32) -> Setting {
    Setting::new("health", Kind::Number(1.0, 250.0, Some(n)), "how much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2")
}

/// What it does to Link, `n` if left out.
pub const fn hurts(n: f32) -> Setting {
    Setting::new("hurts", Kind::Number(0.0, 15.0, Some(n)), "how many hearts its attack costs Link, in quarters")
}

pub const DROPS: Setting = Setting::new("drops", Kind::Loot, "what it leaves behind (a key, a heart piece or a heart container only until Link has taken it)");
/// The original's enemies come back: so do these, unless they're told not to.
pub const STAYS_BEATEN: Setting = Setting::new(REMEMBERED.name, Kind::YesNo(false), "it stays beaten for good; no: it's back when Link comes again");

const BEATEN: &str = "beaten";
const TAKEN: &str = "taken";
pub const FACTS: &[Fact] = &[Fact::new(BEATEN, "Link has beaten it"), Fact::new(TAKEN, "Link has taken what it left behind, if that's there only once").for_good()];

/// As it's placed: whether it was beaten for good. If not, it's back.
pub fn is_beaten(play: &mut PlayState, thing: &Thing) -> bool {
    if !thing.remembered() && play.thing_fact(thing, BEATEN) {
        play.set_thing_fact(thing, BEATEN, false);
    }
    play.thing_fact(thing, BEATEN)
}

/// Its health and what its attack does, as set.
pub fn set_strength(actor: &mut Actor, attack: &mut ColliderElementInit, thing: &Thing) {
    if let Some(n) = thing.settings.number("health") {
        actor.col_chk_info.health = n as _;
    }
    if let Some(n) = thing.settings.number("hurts") {
        // Sixteenths of a heart.
        attack.at_dmg_info.damage = ((n * 4.0).round() * 4.0) as u8;
    }
}

/// It's beaten, and leaves what it does at `pos`: by chance, one of the original's drop table
/// `table` (`COLLECTIBLE_DROP_TABLE_*`).
pub fn beaten(play: &mut PlayState, actor: &Actor, thing: &Thing, table: i16) {
    play.set_thing_fact(thing, BEATEN, true);
    let pos = actor.world_pos;
    match thing.loot(DROPS.name) {
        Loot::ByChance => item_drop_collectible_random(play, Some(actor), pos, table * 16),
        Loot::Nothing => {}
        Loot::This(d) => {
            let once = matches!(d, ITEM00_SMALL_KEY | ITEM00_HEART_PIECE | ITEM00_HEART_CONTAINER);
            if once && play.thing_fact(thing, TAKEN) {
                return;
            }
            let item = item_drop_collectible(play, pos, d);
            if let Some(i) = item.filter(|_| once).and_then(|h| play.actors.downcast_mut::<EnItem00>(h)) {
                i.taken = Some(thing.fact(TAKEN));
            }
        }
    }
}
