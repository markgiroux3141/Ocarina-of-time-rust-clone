//! GAME-19 against the C: Granny of the potion shop (`z_en_ds.c`), in `mahouya` (params 0 at
//! (-14, -22, 84), facing Link's entrance). Expected values are worked out from the C in the
//! comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_CLEFT, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_ds::{Action, BREW_SWITCH, EnDs, ITEMGETINF_30};
use oot_game::actor_ctx::ActorHandle;
use oot_game::message::{MSGMODE_TEXT_AWAIT_INPUT, TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_DONE_HAS_NEXT, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ITEM_ODD_MUSHROOM: u8 = 0x30;
const ITEM_ODD_POTION: u8 = 0x31;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// An adult in the shop, 60 in front of her and facing her, offered a talk.
fn shop(a: &Arc<GameAssets>, edit: impl FnOnce(&mut SaveContext)) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index("ENTR_POTION_SHOP_GRANNY_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("spirit-medallion").unwrap();
    save.set_item_get_inf(0);
    edit(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 25);
    let h = w.actors.all().into_iter().find(|&h| w.actors.downcast::<EnDs>(h).is_some()).expect("Granny");
    for _ in 0..30 {
        let p = w.actors.actor(h).unwrap().world_pos;
        w.place_player(Vec3::new(p.x, w.player().actor.world_pos.y, p.z + 60.0), i16::MIN);
        idle(&mut w, 1);
        if w.player().target_actor == Some(h) {
            return (w, h);
        }
    }
    panic!("she never offered to talk");
}

fn ds(w: &PlayState, h: ActorHandle) -> &EnDs {
    w.actors.downcast::<EnDs>(h).unwrap()
}

/// `button`, then A whenever the box waits (`choice` on a choice) until `until` or 1500 frames; the
/// texts shown.
fn talk(w: &mut PlayState, button: u16, choice: u8, until: impl Fn(&PlayState) -> bool) -> Vec<u16> {
    let press = PadState { button, ..Default::default() };
    w.tick_with(scripted_input(PadState::default(), press));
    let mut prev = press;
    let mut texts = Vec::new();
    for _ in 0..1500 {
        let st = w.message_state();
        if st != TEXT_STATE_NONE && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
        if !texts.is_empty() && until(w) {
            return texts;
        }
        if st == TEXT_STATE_CHOICE {
            w.msg_ctx.choice_index = choice;
        }
        let waits = matches!(st, TEXT_STATE_AWAITING_NEXT | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_CHOICE | TEXT_STATE_EVENT) || w.msg_ctx.msg_mode == MSGMODE_TEXT_AWAIT_INPUT;
        let pad = if waits && prev.button == 0 { PadState { button: BTN_A, ..Default::default() } } else { PadState::default() };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
    }
    panic!("the talk never ended: {texts:x?}");
}

fn over(w: &PlayState) -> bool {
    w.message_state() == TEXT_STATE_NONE && w.msg_ctx.msg_mode == 0
}

#[test]
fn without_the_mushroom_she_only_talks() {
    let Some(a) = assets() else { return };
    let clear = |s: &mut SaveContext| s.item_get_inf[(ITEMGETINF_30 >> 4) as usize] &= !(1 << (ITEMGETINF_30 & 0xF));
    // 0x5048; with the mushroom in the trade slot but not shown, 0x5049.
    let (mut w, h) = shop(&a, |s| {
        clear(s);
        s.inventory.items[oot_game::item::SLOT_TRADE_ADULT] = oot_game::item::ITEM_NONE;
    });
    assert_eq!(ds(&w, h).unk_1e8 & 1, 1);
    assert_eq!(talk(&mut w, BTN_A, 0, over)[0], 0x5048);
    idle(&mut w, 2);
    assert_eq!(ds(&w, h).action, Action::Wait);
    let (mut w, _) = shop(&a, |s| {
        clear(s);
        s.inventory.items[oot_game::item::SLOT_TRADE_ADULT] = ITEM_ODD_MUSHROOM;
    });
    assert_eq!(talk(&mut w, BTN_A, 0, over)[0], 0x5049);
}

#[test]
fn the_odd_mushroom_becomes_the_odd_potion() {
    let Some(a) = assets() else { return };
    let mushroom = |s: &mut SaveContext| {
        s.item_get_inf[(ITEMGETINF_30 >> 4) as usize] &= !(1 << (ITEMGETINF_30 & 0xF));
        s.inventory.items[oot_game::item::SLOT_TRADE_ADULT] = ITEM_ODD_MUSHROOM;
        s.equip_item_on_c_left(ITEM_ODD_MUSHROOM);
    };
    // No: 0x504A, 0x504C, and she waits again.
    let (mut w, h) = shop(&a, mushroom);
    let texts = talk(&mut w, BTN_CLEFT, 1, over);
    assert_eq!((texts.first(), texts.last()), (Some(&0x504A), Some(&0x504C)), "{texts:x?}");
    assert!(!w.save.get_item_get_inf(ITEMGETINF_30));
    // Yes: the switch set and 60 frames; then 20; the switch cleared and 60; 0x504D.
    let (mut w, h2) = shop(&a, mushroom);
    let _ = h;
    let h = h2;
    talk(&mut w, BTN_CLEFT, 0, |w| ds(w, h).action == Action::BrewOddPotion1);
    assert!(w.flags.get_switch(BREW_SWITCH));
    // brewTimer 60: 60 frames count it down (the first in this same loop's next update), the 61st
    // moves on, unk_1E4 up 0.01 each: 0.61.
    let mut n = 0;
    while ds(&w, h).action == Action::BrewOddPotion1 {
        idle(&mut w, 1);
        n += 1;
    }
    assert_eq!(n, 61);
    assert!((ds(&w, h).unk_1e4 - 0.61).abs() < 1e-4);
    n = 0;
    while ds(&w, h).action == Action::BrewOddPotion2 {
        idle(&mut w, 1);
        n += 1;
    }
    assert_eq!(n, 21);
    assert!(!w.flags.get_switch(BREW_SWITCH));
    // Then the potion (its get-item text) and 0x504F by itself; the flag set.
    let texts = talk(&mut w, 0, 0, |w| w.save.get_item_get_inf(ITEMGETINF_30) && over(w) && ds(w, h).action == Action::Wait);
    assert!(texts.contains(&0x504D) && texts.last() == Some(&0x504F), "{texts:x?}");
    assert_eq!(w.save.inv_content(ITEM_ODD_MUSHROOM), ITEM_ODD_POTION);
}

#[test]
fn afterwards_she_sells_the_blue_potion() {
    let Some(a) = assets() else { return };
    let with = |rupees: i16, bottle: u8| {
        move |s: &mut SaveContext| {
            s.set_item_get_inf(ITEMGETINF_30);
            s.rupees = rupees;
            for i in oot_game::item::SLOT_BOTTLE_1..oot_game::item::SLOT_BOTTLE_1 + 4 {
                s.inventory.items[i] = oot_game::item::ITEM_NONE;
            }
            s.inventory.items[oot_game::item::SLOT_BOTTLE_1] = bottle;
        }
    };
    /// `ITEM_BOTTLE_EMPTY`, `ITEM_BOTTLE_POTION_BLUE`, `ITEM_BOTTLE_POTION_RED`.
    const EMPTY: u8 = 0x14;
    const BLUE: u8 = 0x17;
    const RED: u8 = 0x15;
    let (mut w, _) = shop(&a, with(99, EMPTY));
    let t = talk(&mut w, BTN_A, 0, over);
    assert_eq!((t.first(), t.last()), (Some(&0x500C), Some(&0x500E)), "{t:x?}");
    let (mut w, _) = shop(&a, with(150, RED));
    let t = talk(&mut w, BTN_A, 0, over);
    assert_eq!(t.last(), Some(&0x96), "{t:x?}");
    let (mut w, _) = shop(&a, with(150, EMPTY));
    let t = talk(&mut w, BTN_A, 1, over);
    assert_eq!(t.last(), Some(&0x500D), "{t:x?}");
    let (mut w, _) = shop(&a, with(150, EMPTY));
    talk(&mut w, BTN_A, 0, |w| w.save.inventory.items[oot_game::item::SLOT_BOTTLE_1] == BLUE);
    idle(&mut w, 200);
    assert_eq!(w.save.rupees, 50);
}
