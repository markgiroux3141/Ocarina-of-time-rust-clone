//! The Treasure Box Shop against the C (`z_en_takara_man.c`, `z_en_changer.c`). Expected values are
//! worked out from the C in the comments; the chests are opened by setting what Player sets
//! (`unk_1F4`) and their flag.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_box::EnBox;
use oot_actors::en_changer::{self, EnChanger, FINAL_CHEST_POS, GI_DOOR_KEY, ITEMGETINF_1B, LOST_SWITCH_FLAG, S_LEFT_CHEST_POS, S_RIGHT_CHEST_POS};
use oot_actors::en_ex_item::{EXITEM_GREEN_RUPEE_CHEST, EXITEM_SMALL_KEY_CHEST, EnExItem};
use oot_actors::en_takara_man::{self, EnTakaraMan};
use oot_actors::item_etcetera::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::env::clock_time;
use oot_game::item::GI_RUPEE_GREEN_LOSE;
use oot_game::message::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

type ManAction = en_takara_man::Action;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn tick(w: &mut PlayState, buttons: u16) {
    w.tick_with(scripted_input(PadState::default(), PadState { button: buttons, ..Default::default() }));
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        tick(w, 0);
    }
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

fn man(w: &PlayState) -> &EnTakaraMan {
    w.actors.downcast(all::<EnTakaraMan>(w)[0]).unwrap()
}

/// The shop's first room, `setup` run on the save before.
fn shop(setup: impl Fn(&mut SaveContext)) -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index("ENTR_TREASURE_BOX_SHOP_0").expect("entrance");
    let mut save = SaveContext::new(e, false, clock_time(22, 0) as u16);
    save.apply_preset("town-games").unwrap();
    setup(&mut save);
    let mut w = oot_actors::play_entrance(a, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 4);
    Some(w)
}

/// Into room `room`, Link in the middle of it.
fn go(w: &mut PlayState, room: i8) {
    assert!(w.room_request(room));
    for _ in 0..10 {
        if w.room_finish_load() {
            break;
        }
        idle(w, 1);
    }
    let z = match room {
        0 => 100.0,
        6 => FINAL_CHEST_POS.z + 150.0,
        n => S_LEFT_CHEST_POS[n as usize].z,
    };
    w.place_player(Vec3::new(20.0, 0.0, z), 0);
    w.room_change_done();
    idle(w, 2);
}

fn changer(w: &PlayState) -> &EnChanger {
    w.actors.downcast(all::<EnChanger>(w)[0]).unwrap()
}

/// The things shown over the chests: (type, chest flag, x, z).
fn contents(w: &PlayState) -> Vec<(i16, i16, f32, f32)> {
    let mut v: Vec<_> = all::<ItemEtcetera>(w)
        .into_iter()
        .map(|h| w.actors.actor(h).unwrap())
        .map(|a| (a.params & 0xFF, (a.params >> 8) & 0x1F, a.world_pos.x, a.world_pos.z))
        .collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    v
}

/// Player's opening `chest` (`Player_ActionHandler_2`): `unk_1F4` and its flag.
fn open(w: &mut PlayState, chest: Option<ActorHandle>) {
    w.actors.downcast_mut::<EnBox>(chest.unwrap()).unwrap().unk_1f4 = 1;
}

/// Through texts until `f` holds, A whenever one waits; every text's id.
fn answer_until(w: &mut PlayState, max: usize, choice: u8, f: impl Fn(&PlayState) -> bool) -> Vec<u16> {
    let mut texts: Vec<u16> = Vec::new();
    let mut pressed = false;
    for _ in 0..max {
        if f(w) {
            return texts;
        }
        let st = w.message_state();
        if st == TEXT_STATE_CHOICE && !pressed {
            w.msg_ctx.choice_index = choice;
        }
        pressed = !pressed && matches!(st, TEXT_STATE_CHOICE | TEXT_STATE_DONE | TEXT_STATE_EVENT | TEXT_STATE_AWAITING_NEXT);
        tick(w, if pressed { BTN_A } else { 0 });
        if w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id != 0 && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
    }
    panic!("not in {max} frames; texts {texts:04X?}, message state {}, man {:?}", w.message_state(), man(w).action);
}

/// Link before the counter, A; the texts till the man's idle again.
fn talk(w: &mut PlayState, choice: u8) -> Vec<u16> {
    // 80 from him on the side he faces (yaw -0x4E20), turned to him.
    let m = &man(w).actor;
    let a = (m.shape_rot.y as f32) * std::f32::consts::PI / 32768.0;
    let at = m.world_pos + Vec3::new(a.sin(), 0.0, a.cos()) * 80.0;
    w.place_player(Vec3::new(at.x, 0.0, at.z), (-0x4E20i16).wrapping_add(-0x8000));
    idle(w, 15);
    tick(w, BTN_A);
    idle(w, 5);
    answer_until(w, 900, choice, |w| w.message_state() == TEXT_STATE_NONE && man(w).action == ManAction::Idle)
}

fn keys(w: &PlayState) -> i8 {
    w.save.inventory.dungeon_keys[w.save.map_index as usize]
}

#[test]
fn the_mans_price_and_his_key() {
    let Some(mut w) = shop(|s| s.rupees = 9) else { return };
    // EnTakaraMan_Init: his place, no key, every chest shut, kept through the rooms.
    let m = man(&w);
    assert_eq!((m.actor.world_pos, m.actor.room, m.original_room_num), (Vec3::new(133.0, -12.0, 102.0), -1, 0));
    assert_eq!(keys(&w), -1);
    // No; yes with 9 rupees.
    assert_eq!(talk(&mut w, 1), [0x6D, 0x2D]);
    assert_eq!(talk(&mut w, 0), [0x6D, 0x85]);
    assert_eq!((w.save.rupees, keys(&w)), (9, -1));
    // Yes with 200: 10 spent, a key (its item text), then 0x704C.
    w.save.rupees = 200;
    let texts = talk(&mut w, 0);
    let text = w.assets.as_ref().unwrap().items.get_item(GI_DOOR_KEY).unwrap().text_id as u16;
    assert_eq!(texts, [0x6D, text]);
    idle(&mut w, 30);
    assert_eq!((w.save.rupees, keys(&w)), (190, 1));
    assert_eq!(talk(&mut w, 0), [0x704C]);
    // The key lost: 0x84. The last room reached: 0x6E from then on.
    w.flags.set_switch(LOST_SWITCH_FLAG);
    assert_eq!(talk(&mut w, 0), [0x84]);
    go(&mut w, 6);
    assert_eq!(all::<EnTakaraMan>(&w).len(), 1, "kept");
    go(&mut w, 0);
    // The first room's own again: the duplicate gone at once, the chests and keys untouched.
    assert_eq!(all::<EnTakaraMan>(&w).len(), 1);
    assert_eq!(keys(&w), 1);
    assert_eq!(talk(&mut w, 0), [0x6E]);
}

#[test]
fn a_rooms_chests() {
    let (mut left_keys, mut won, mut lost) = (0, false, false);
    for seed in 0..12u32 {
        let Some(mut w) = shop(|_| {}) else { return };
        for _ in 0..seed {
            w.rand.zero_one();
        }
        go(&mut w, 1);
        // Room 1: chest flags 0 and 1, the key's 1; a green rupee against it.
        let c = changer(&w);
        let key_left = c.left_chest_get_item_id == GI_DOOR_KEY;
        left_keys += key_left as u32;
        assert_eq!((c.action, c.left_chest_num, c.right_chest_num), (en_changer::Action::Wait, key_left as i16, !key_left as i16));
        let (l, r) = (S_LEFT_CHEST_POS[1], S_RIGHT_CHEST_POS[1]);
        let (key, rupee) = (ITEM_ETC_KEY_SMALL_CHEST_GAME, ITEM_ETC_RUPEE_GREEN_CHEST_GAME);
        let (left, right) = if key_left { (key, rupee) } else { (rupee, key) };
        assert_eq!(contents(&w), [(left, key_left as i16, l.x, l.z), (right, !key_left as i16, r.x, r.z)]);
        // The chests' own params: the item at bits 5 to 11.
        let (lh, rh) = (c.left_chest, c.right_chest);
        let gi = |h: Option<ActorHandle>| (w.actors.actor(h.unwrap()).unwrap().params >> 5) & 0x7F;
        assert_eq!((gi(lh), gi(rh)), if key_left { (GI_DOOR_KEY, GI_RUPEE_GREEN_LOSE) } else { (GI_RUPEE_GREEN_LOSE, GI_DOOR_KEY) });
        // The left one opened: the right one's flag at once, 80 frames on what was in it.
        let other = !key_left as i32;
        assert!(!w.flags.get_treasure(other));
        open(&mut w, lh);
        idle(&mut w, 1);
        assert!(w.flags.get_treasure(other));
        assert_eq!(changer(&w).timer, 79);
        idle(&mut w, 79);
        assert!(all::<EnExItem>(&w).is_empty());
        idle(&mut w, 2);
        assert!(all::<EnChanger>(&w).is_empty());
        let e = all::<EnExItem>(&w);
        let e = w.actors.actor(e[0]).unwrap();
        assert_eq!((e.params, e.world_pos.x), (if key_left { EXITEM_GREEN_RUPEE_CHEST } else { EXITEM_SMALL_KEY_CHEST }, r.x));
        assert_eq!(w.flags.get_switch(LOST_SWITCH_FLAG), !key_left);
        (won, lost) = (won || key_left, lost || !key_left);
        if won && lost {
            break;
        }
    }
    assert!(won && lost, "both ways round in twelve seeds: {left_keys} left");
}

#[test]
fn a_room_come_back_to_and_the_last_chest() {
    let Some(mut w) = shop(|_| {}) else { return };
    // Room 2's first flag (sTreasureFlags[1], 2) set: both chests open, nothing over them.
    w.flags.set_treasure(2);
    go(&mut w, 2);
    assert!(all::<EnChanger>(&w).is_empty() && all::<ItemEtcetera>(&w).is_empty());
    assert_eq!(all::<EnBox>(&w).len(), 2);
    assert!(w.flags.get_treasure(3));
    // The last room: the piece of heart (GI_HEART_PIECE_WIN, 0x76), flag 10.
    go(&mut w, 6);
    let c = changer(&w);
    assert_eq!(c.action, en_changer::Action::SetHeartPieceFlag);
    let chest = c.final_chest;
    assert_eq!(w.actors.actor(chest.unwrap()).unwrap().params, 0x4ECA);
    assert_eq!(contents(&w), [(ITEM_ETC_HEART_PIECE_CHEST_GAME, 10, FINAL_CHEST_POS.x, FINAL_CHEST_POS.z)]);
    assert!(!w.save.get_item_get_inf(ITEMGETINF_1B));
    open(&mut w, chest);
    idle(&mut w, 2);
    assert!(w.save.get_item_get_inf(ITEMGETINF_1B) && all::<EnChanger>(&w).is_empty());

    // Won already: a purple rupee (GI_RUPEE_PURPLE_LOSE, 0x75).
    let Some(mut w) = shop(|s| s.set_item_get_inf(ITEMGETINF_1B)) else { return };
    go(&mut w, 6);
    assert_eq!(w.actors.actor(changer(&w).final_chest.unwrap()).unwrap().params, 0x4EAA);
    assert_eq!(contents(&w)[0].0, ITEM_ETC_RUPEE_PURPLE_CHEST_GAME);
}
