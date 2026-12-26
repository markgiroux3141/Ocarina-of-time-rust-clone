//! The bow (GAME-13 milestone 3), Player's code shared with the slingshot: in first person, on foot
//! with Z held, on Epona, and with no arrows left. `forest-bow`'s save: 30 arrows, the bow on
//! C-Down. The arrow's flight and hits are `tests/arrows.rs`'s.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_B, BTN_CDOWN, BTN_Z, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_arrow::{ARROW_NORMAL, ARROW_NORMAL_HORSE, EnArrow};
use oot_actors::player::Action;
use oot_game::actor_ctx::ActorHandle;
use oot_game::item::ITEM_BOW;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// `PLAYER_STATE1_23`: riding.
const PLAYER_STATE1_23: u32 = 1 << 23;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

/// The field from the ranch (`ENTR_HYRULE_FIELD_6`) with the bow, on foot or on Epona, settled.
fn field(a: &Arc<GameAssets>, riding: bool, arrows: i8) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_HYRULE_FIELD_6").unwrap();
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("forest-bow").unwrap();
    save.r_exited_scene_riding_horse = riding;
    save.inventory.ammo[ITEM_BOW as usize] = arrows;
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap();
    for _ in 0..90 {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
    assert_eq!(w.player().state1 & PLAYER_STATE1_23 != 0, riding);
    w
}

/// `frames` frames with `button` held (pressed on the first unless `held` already).
fn hold(w: &mut PlayState, button: u16, held: bool, frames: usize) {
    let on = PadState { button, ..Default::default() };
    let mut prev = if held { on } else { PadState::default() };
    for _ in 0..frames {
        w.tick_with(scripted_input(prev, on));
        prev = on;
    }
}

fn arrow_in_hand(w: &PlayState) -> Option<(ActorHandle, i16)> {
    let h = w.player().held_actor?;
    w.actors.downcast::<EnArrow>(h).map(|a| (h, a.actor.params))
}

/// The C button let go (`also` still held): the frame the arrow leaves, then its flight.
fn let_go(w: &mut PlayState, h: ActorHandle, button: u16, also: u16) -> Vec3 {
    let from = w.actors.actor(h).unwrap().world_pos;
    let prev = PadState { button: button | also, ..Default::default() };
    let on = PadState { button: also, ..Default::default() };
    w.tick_with(scripted_input(prev, on));
    for _ in 0..3 {
        w.tick_with(scripted_input(on, on));
    }
    w.actors.actor(h).expect("flying").world_pos - from
}

#[test]
fn in_first_person_the_bow_shoots_a_plain_arrow() {
    let Some(a) = assets() else { return };
    let mut w = field(&a, false, 30);
    hold(&mut w, BTN_CDOWN, false, 40);
    // func_80834380: ARROW_NORMAL + (PLAYER_IA_BOW - PLAYER_IA_BOW).
    let (h, params) = arrow_in_hand(&w).expect("an arrow in hand");
    assert_eq!((params, w.player().action), (ARROW_NORMAL, Action::FirstPerson));
    assert_eq!(w.save.ammo(ITEM_BOW), 30, "one less only as it's shot");
    let yaw = w.player().actor.shape_rot.y;
    let flew = let_go(&mut w, h, BTN_CDOWN, 0);
    // func_808350A4: Inventory_ChangeAmmo(ITEM_BOW, -1), the arrow no longer in hand.
    assert_eq!((w.save.ammo(ITEM_BOW), w.player().held_actor), (29, None));
    assert!(flew.dot(Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw))) > 200.0, "the way Link faces: {flew}");
}

#[test]
fn with_z_held_the_bow_shoots_from_the_hip() {
    let Some(a) = assets() else { return };
    let mut w = field(&a, false, 30);
    hold(&mut w, BTN_Z, false, 10);
    let z = PadState { button: BTN_Z, ..Default::default() };
    let both = PadState { button: BTN_Z | BTN_CDOWN, ..Default::default() };
    w.tick_with(scripted_input(z, both));
    hold(&mut w, BTN_Z | BTN_CDOWN, true, 39);
    let (h, params) = arrow_in_hand(&w).expect("an arrow in hand");
    assert_eq!(params, ARROW_NORMAL);
    assert_ne!(w.player().action, Action::FirstPerson, "the camera stays behind Link");
    let_go(&mut w, h, BTN_CDOWN, BTN_Z);
    assert_eq!((w.save.ammo(ITEM_BOW), w.player().held_actor), (29, None));
}

#[test]
fn on_epona_the_arrow_is_the_horseback_kind() {
    let Some(a) = assets() else { return };
    let mut w = field(&a, true, 30);
    hold(&mut w, BTN_B, false, 40);
    // func_80083108: the bow on B while riding, the C buttons disabled. PLAYER_STATE1_23: ARROW_NORMAL_HORSE, whatever the arrow.
    let (h, params) = arrow_in_hand(&w).expect("an arrow in hand");
    assert_eq!(params, ARROW_NORMAL_HORSE);
    let_go(&mut w, h, BTN_B, 0);
    assert_eq!((w.save.ammo(ITEM_BOW), w.player().held_actor), (29, None));
    assert!(w.player().state1 & PLAYER_STATE1_23 != 0, "still riding");
}

#[test]
fn an_empty_quiver_draws_no_arrow() {
    let Some(a) = assets() else { return };
    let mut w = field(&a, false, 0);
    hold(&mut w, BTN_CDOWN, false, 40);
    // func_8083442C: func_80834380 is 0, so no En_Arrow.
    assert_eq!((w.player().held_actor, w.save.ammo(ITEM_BOW)), (None, 0));
}
