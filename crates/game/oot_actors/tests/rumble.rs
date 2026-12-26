//! The Rumble Pak's requests (`z_rumble.c`) as they come up through Player and the actors:
//! - `Player_DetectRumbleSecrets`: with the Stone of Agony, 200000 less 5 for each unit of the squared
//!   distance to the closest secret, added up each frame; over 4000000, 120 for 20 retraces, less by 10;
//! - `Environment_Update`: nothing rumbles outside the game itself.

mod common;

use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::door_ana::DoorAna;
use oot_game::actor_ctx::ActorImpl;
use oot_game::item::QUEST_STONE_OF_AGONY;
use oot_game::play::{PlayState, scripted_input};
use oot_game::save::{GAMEMODE_TITLE_SCREEN, SaveContext};

fn field(stone: bool) -> Option<PlayState> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    let a = oot_actors::game_assets(pack).expect("the pack's tables");
    let e = a.scenes.entrance_index("ENTR_HYRULE_FIELD_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    if stone {
        save.inventory.quest_items |= 1 << QUEST_STONE_OF_AGONY;
    }
    let mut w = oot_actors::play_entrance(a, common::data()?, common::rules()?, save).expect("Play_Init");
    idle(&mut w, 60);
    // A hole still hidden (params & 0x300).
    let hole = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<DoorAna>(h)).find(|d| d.actor.params & 0x300 != 0).expect("a hidden hole").base().world_pos;
    w.place_player(hole + Vec3::new(100.0, 0.0, 0.0), 0);
    Some(w)
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// The frames of `n` on which the motor's strength goes from nothing to something.
fn starts(w: &mut PlayState, n: usize) -> Vec<usize> {
    let mut last = w.rumble.strength();
    let mut out = Vec::new();
    for f in 0..n {
        idle(w, 1);
        let now = w.rumble.strength();
        if last == 0 && now != 0 {
            out.push(f);
        }
        last = now;
    }
    out
}

#[test]
fn the_stone_of_agony_feels_a_hidden_hole() {
    let Some(mut w) = field(true) else { return };
    // 100 away: 200000 - 5 * 10000 = 150000 a frame, 4000000 passed on the 27th; the 20 retraces and
    // the 12 it takes to fade are 11 frames.
    let at = starts(&mut w, 120);
    assert!(at.len() >= 4, "{at:?}");
    assert!(at.windows(2).all(|p| p[1] - p[0] == 27), "{at:?}");
    // Not on the title screen's demo.
    w.save.game_mode = GAMEMODE_TITLE_SCREEN;
    assert!(starts(&mut w, 60).is_empty());
}

#[test]
fn nothing_is_felt_without_the_stone() {
    let Some(mut w) = field(false) else { return };
    assert!(starts(&mut w, 60).is_empty());
}
