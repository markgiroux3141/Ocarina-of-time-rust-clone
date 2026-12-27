//! What's left behind by what's beaten, cut or broken.

use glam::Vec3;
use kit_project::{Fact, Kind, Setting};
use kit_world::actor::Actor;
use kit_world::item_names::SEEDS_OR_HEART;
use kit_world::play::PlayState;
use kit_world::things::{Loot, Thing};

use crate::en_item00::*;

pub const DROPS: Setting = Setting::new("drops", Kind::Loot, "what it leaves behind (a key, a heart piece or a heart container only until Link has taken it)");
pub const TAKEN: Fact = Fact::new("taken", "Link has taken what it left behind, if that's there only once").for_good();

/// Something that's there once.
pub fn only_once(d: i16) -> bool {
    matches!(d, ITEM00_SMALL_KEY | ITEM00_HEART_PIECE | ITEM00_HEART_CONTAINER)
}

/// `thing` leaves what it does at `pos`: something out of the mixture `left_out`, if it doesn't say.
/// What hit `from` has a say in a mixture.
pub fn leave(play: &mut PlayState, thing: &Thing, from: Option<&Actor>, pos: Vec3, left_out: i16) {
    leave_it(play, thing, from, pos, left_out, false);
}

/// The same, but what's dropped is Link's at once.
pub fn give(play: &mut PlayState, thing: &Thing, pos: Vec3) {
    leave_it(play, thing, None, pos, -1, true);
}

fn leave_it(play: &mut PlayState, thing: &Thing, from: Option<&Actor>, pos: Vec3, left_out: i16, at_once: bool) {
    // `0x8000`: taken at once.
    let taken = if at_once { i16::MIN } else { 0 };
    let mix = match thing.loot(DROPS.name) {
        Loot::ByChance => left_out,
        Loot::Mix(n) => n,
        Loot::Nothing => return,
        Loot::This(d) => {
            let once = only_once(d);
            if once && play.thing_fact(thing, TAKEN.name) {
                return;
            }
            let item = item_drop_collectible(play, pos, if d == ITEM00_FLEXIBLE { d } else { d | taken });
            if once && at_once {
                play.set_thing_fact(thing, TAKEN.name, true);
            } else if let Some(i) = item.filter(|_| once).and_then(|h| play.actors.downcast_mut::<EnItem00>(h)) {
                i.taken = Some(thing.fact(TAKEN.name));
            }
            return;
        }
    };
    from_mix(play, from, pos, mix, taken);
}

/// Something out of a mixture, or nothing. `taken` as `item_drop_collectible` has it.
pub fn from_mix(play: &mut PlayState, from: Option<&Actor>, pos: Vec3, mix: i16, taken: i16) {
    match mix {
        SEEDS_OR_HEART => {
            let id = if play.rand.zero_one() < 0.5 { ITEM00_SEEDS } else { ITEM00_RECOVERY_HEART };
            item_drop_collectible(play, pos, id | taken);
        }
        n if n < 0 => {}
        n => item_drop_collectible_random(play, from, pos, n * 16 | taken),
    }
}
