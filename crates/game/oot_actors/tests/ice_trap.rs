//! An ice trap in a chest (`GI_ICE_TRAP`, `En_Box`'s `EnBox_SpawnIceSmoke` and Player's
//! `Player_Action_8084E6D4`): the Gerudo Training Ground's room 10, the chest at (-1671, 210, -4029)
//! with params 0x5F82.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::player::Action;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: u32) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

#[test]
fn an_ice_trap_smokes_and_freezes_link() {
    let Some(a) = assets() else { return };
    let e = a.scenes.entrance_index("ENTR_GERUDO_TRAINING_GROUND_0").unwrap();
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("gerudo-card").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap();
    assert!(w.room_request(10));
    let (chest, yaw) = (Vec3::new(-1671.0, 210.0, -4029.0), -27671i16);
    // EnBox_WaitOpen: opened from its -z side, facing its way.
    let front = chest - Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * 40.0;
    let place = |w: &mut PlayState| w.place_player(front, yaw);
    place(&mut w);
    idle(&mut w, 1);
    // The room's objects in, then its actors; the chest's offer to Link.
    idle(&mut w, 15);
    let health = w.save.health;
    let a_press = with(PadState::default(), BTN_A);
    w.tick_with(scripted_input(PadState::default(), a_press));
    w.tick_with(scripted_input(a_press, PadState::default()));
    // The kick's end freezes him.
    let n = (0..200).find(|_| {
        idle(&mut w, 1);
        w.player().action == Action::Frozen
    });
    assert!(n.is_some(), "frozen; Link is at {:?}, {:?}", w.player().actor.world_pos, w.player().action);
    // colChkInfo.damage = 0: unhurt by the ice itself; nothing given, the chest's flag set.
    assert_eq!(w.save.health, health);
    assert!(w.flags.get_treasure(2));
    // The lid past its frame 45: smoke, now and then for 100 frames (EnBox_SpawnIceSmoke: 0.3 a
    // frame). Out of the ice in the end.
    let mut smoke = 0;
    let mut thawed = false;
    for _ in 0..400 {
        idle(&mut w, 1);
        smoke = smoke.max(w.effect_ss.table.iter().filter(|e| e.life > -1 && e.ty == oot_game::effect::EFFECT_SS_ICE_SMOKE).count());
        thawed |= w.player().action != Action::Frozen;
    }
    assert!(smoke > 5, "the smoke: {smoke} puffs at once");
    assert!(thawed);
}
