//! The masks: worn (`Player_UseItem`, `Player_ProcessItemButtons`, `Player_UpdateBunnyEars`), what
//! the townspeople say to them (`MaskReaction_GetTextId`), the Happy Mask Shop that lends them, and the
//! game's other shops' keepers (`En_Ossan`).
//!
//! Expected values from the C:
//! - `sMaskReactionSetTextIds` (`z_face_reaction.c`) by set and mask;
//! - `Player_UseItem`: a mask's button puts it on, and with one on takes it off, whichever it is;
//! - `Player_UpdateBunnyEars`: velocities less an eighth, less a quarter of the turn, plus a quarter
//!   of the force, at most 6000; the z half the x when bent back;
//! - `EnOssan_SetupHelloDialog`, `EnOssan_State_SelectMaskItem`, `EnOssan_TryPaybackMask`:
//!   `sMaskPaymentPrice` 10 for the Keaton Mask; `sShopkeeperStores`.

mod common;

use std::sync::Arc;

use eng_input::pad::{BTN_A, BTN_CDOWN, BTN_CLEFT, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_girla::*;
use oot_actors::en_ossan::*;
use oot_actors::player::BunnyEarKinematics;
use oot_game::actor_ctx::ActorHandle;
use oot_game::face_reaction::*;
use oot_game::item::*;
use oot_game::message::{TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_EVENT};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

const A: PadState = PadState { button: BTN_A, stick_x: 0, stick_y: 0 };
const NONE: PadState = PadState { button: 0, stick_x: 0, stick_y: 0 };
const LEFT: PadState = PadState { button: 0, stick_x: -60, stick_y: 0 };

struct World {
    w: PlayState,
    prev: PadState,
}

impl World {
    fn enter(entrance: &str, preset: &str, f: impl FnOnce(&mut SaveContext)) -> Option<World> {
        let a = assets()?;
        let e = a.scenes.entrance_index(entrance).unwrap();
        let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
        save.apply_preset(preset).unwrap();
        f(&mut save);
        let w = oot_actors::play_entrance(a, common::data()?, common::rules()?, save).expect("Play_Init");
        let mut s = World { w, prev: NONE };
        s.frames(NONE, 40);
        Some(s)
    }

    fn frames(&mut self, pad: PadState, n: usize) {
        for _ in 0..n {
            self.w.tick_with(scripted_input(self.prev, pad));
            self.prev = pad;
        }
    }

    fn press(&mut self, pad: PadState) {
        self.frames(pad, 1);
        self.frames(NONE, 1);
    }

    fn handle(&self) -> ActorHandle {
        self.w.actors.all().into_iter().find(|&h| self.w.actors.downcast::<EnOssan>(h).is_some()).expect("En_Ossan, not a placeholder")
    }

    fn ossan(&self) -> &EnOssan {
        self.w.actors.downcast::<EnOssan>(self.handle()).unwrap()
    }

    fn until(&mut self, n: usize, done: impl Fn(&World) -> bool) {
        for _ in 0..n {
            if done(self) {
                return;
            }
            // On through a text's boxes.
            let pad = if self.w.message_state() == TEXT_STATE_AWAITING_NEXT { A } else { NONE };
            self.press(pad);
        }
        panic!("not done: shopkeeper state {}, text {:#x}, message state {}", self.ossan().state_flag, self.w.msg_ctx.text_id, self.w.message_state());
    }

    /// In front of the counter, A: the shopkeeper's hello up.
    fn hello(&mut self, text: u16, state: u8) {
        let at = self.ossan().actor.world_pos + Vec3::Z * 70.0;
        self.w.place_player(at, i16::MIN);
        self.frames(NONE, 2);
        self.press(A);
        self.until(300, |s| s.ossan().state_flag == OSSAN_STATE_START_CONVERSATION && s.w.message_state() == state);
        assert_eq!(self.w.msg_ctx.text_id, text);
    }
}

#[test]
fn a_mask_goes_on_and_off_by_its_button() {
    let Some(mut s) = World::enter("ENTR_TEMPLE_OF_TIME_0", "masks", |_| {}) else { return };
    let c = |b: u16| PadState { button: b, stick_x: 0, stick_y: 0 };
    s.press(c(BTN_CDOWN));
    assert_eq!(s.w.player().current_mask, PLAYER_MASK_KEATON);
    // Another mask's button only takes this one off.
    s.press(c(BTN_CLEFT));
    assert_eq!(s.w.player().current_mask, PLAYER_MASK_NONE);
    s.press(c(BTN_CLEFT));
    assert_eq!(s.w.player().current_mask, PLAYER_MASK_BUNNY);
    // Player_ProcessItemButtons: no C button has it any more.
    s.w.save.equips.button_items[1] = ITEM_NONE;
    s.frames(NONE, 1);
    assert_eq!(s.w.player().current_mask, PLAYER_MASK_NONE);
}

#[test]
fn the_bunny_hoods_ears_swing() {
    let mut e = BunnyEarKinematics::default();
    e.update([-4000, 800]);
    assert_eq!(e, BunnyEarKinematics { rot: [-1000, 200, -500], ang_vel: [-1000, 200, 0] });
    // -1000 + 125 + 250 = -625; 200 - 25 - 50 = 125.
    e.update([0, 0]);
    assert_eq!(e, BunnyEarKinematics { rot: [-1625, 325, -813], ang_vel: [-625, 125, 0] });
    // Bent forwards, no swivel; at most 6000 a frame.
    e.update([i16::MAX, 0]);
    assert_eq!((e.ang_vel[0], e.rot[0], e.rot[2]), (6000, 4375, 0));
}

#[test]
fn the_townspeople_answer_the_mask() {
    let Some(mut s) = World::enter("ENTR_TEMPLE_OF_TIME_0", "masks", |_| {}) else { return };
    let w = &mut s.w;
    for (mask, dampe, windmill, ingo, malon) in [(PLAYER_MASK_KEATON, 0x7150, 0x7144, 0x717D, 0x7176), (PLAYER_MASK_GORON, 0x7151, 0x7147, 0x717F, 0x7175), (PLAYER_MASK_TRUTH, 0x7151, 0x7147, 0x717D, 0x7177)] {
        w.player_mut().current_mask = mask;
        assert_eq!(oot_actors::en_tk::EnTk::get_text_id(w), dampe);
        assert_eq!(oot_actors::en_fu::EnFu::child_text_id(w), windmill);
        assert_eq!(oot_actors::en_in::EnIn::get_text_id(w), ingo);
        assert_eq!(oot_actors::en_ma1::EnMa1::get_text_id(w), malon);
    }
    // Zelda knows four of them; the running man lets the Bunny Hood pass.
    assert_eq!(MASK_REACTION_SET_TEXT_IDS[MASK_REACTION_SET_ZELDA], [0, 0x7171, 0x7173, 0x7170, 0x7172, 0, 0, 0, 0]);
    assert_eq!(MASK_REACTION_SET_TEXT_IDS[MASK_REACTION_SET_RUNNING_MAN][PLAYER_MASK_BUNNY as usize], 0);
}

#[test]
fn every_shop_has_its_keeper_and_its_shelves() {
    // (entrance, preset, type, the first and last shelf slots' items)
    let shops: [(&str, &str, i16, i16, i16); 6] = [
        ("ENTR_POTION_SHOP_KAKARIKO_0", "adult-gallery", OSSAN_TYPE_KAKARIKO_POTION, SI_GREEN_POTION, SI_FISH),
        ("ENTR_POTION_SHOP_MARKET_0", "town-games", OSSAN_TYPE_MARKET_POTION, SI_GREEN_POTION, SI_FISH),
        ("ENTR_BOMBCHU_SHOP_0", "town-games", OSSAN_TYPE_BOMBCHUS, SI_BOMBCHU_10_2, SI_BOMBCHU_20_2),
        ("ENTR_BAZAAR_0", "town-games", OSSAN_TYPE_BAZAAR, SI_HYLIAN_SHIELD, SI_ARROWS_30),
        ("ENTR_GORON_SHOP_0", "town-games", OSSAN_TYPE_GORON, SI_BOMBS_5_R25, SI_RECOVERY_HEART),
        ("ENTR_KOKIRI_SHOP_0", "town-games", OSSAN_TYPE_KOKIRI, SI_DEKU_SHIELD, SI_RECOVERY_HEART),
    ];
    for (entrance, preset, ty, first, last) in shops {
        let Some(s) = World::enter(entrance, preset, |_| {}) else { return };
        let o = s.ossan();
        assert_eq!((oot_actors::en_ossan::TYPE.get(o.actor.params), o.action), (ty, oot_actors::en_ossan::Action::Main), "{entrance}");
        assert!(o.skel.is_some());
        let item = |i: usize| oot_actors::en_girla::TYPE.get(s.w.actors.actor(o.shelf_slots[i].unwrap()).unwrap().params);
        assert_eq!((item(0), item(7)), (first, last), "{entrance}");
    }
}

#[test]
fn the_keaton_mask_is_lent() {
    let Some(mut s) = World::enter("ENTR_HAPPY_MASK_SHOP_0", "mask-shop", |_| {}) else { return };
    // Only the Keaton Mask is out (and the Mask of Truth, whose ShopItemDisp is the default).
    let out: Vec<usize> = (0..8).filter(|&i| s.ossan().shelf_slots[i].is_some()).collect();
    assert_eq!(out, [2, 5]);
    s.hello(0x70A1, TEXT_STATE_EVENT);
    s.press(A);
    s.until(300, |s| s.ossan().state_flag == OSSAN_STATE_FACING_SHOPKEEPER && s.w.message_state() == TEXT_STATE_CHOICE);
    assert_eq!(s.w.msg_ctx.text_id, 0x70A2);
    s.press(LEFT);
    s.until(300, |s| s.ossan().state_flag == OSSAN_STATE_BROWSE_LEFT_SHELF && s.ossan().draw_cursor != 0 && s.w.message_state() == TEXT_STATE_EVENT);
    assert_eq!((s.ossan().cursor_index, s.w.msg_ctx.text_id), (5, 0x70B2));
    s.press(A);
    s.until(300, |s| s.w.message_state() == TEXT_STATE_CHOICE && s.ossan().shop_item_selected_tween == 1.0);
    assert_eq!((s.ossan().state_flag, s.w.msg_ctx.text_id), (OSSAN_STATE_SELECT_ITEM_MASK, 0x70BE));
    s.press(A);
    assert!(s.w.save.get_item_get_inf(0x23), "ITEMGETINF_23: the Keaton Mask borrowed");
    for _ in 0..200 {
        if s.w.save.inv_content(ITEM_MASK_KEATON) == ITEM_MASK_KEATON {
            break;
        }
        s.frames(NONE, 1);
    }
    assert_eq!(s.w.save.inv_content(ITEM_MASK_KEATON), ITEM_MASK_KEATON);
    assert_eq!(s.w.save.rupees, 200, "lent for nothing");
}

#[test]
fn a_sold_mask_is_paid_for() {
    let Some(mut s) = World::enter("ENTR_HAPPY_MASK_SHOP_0", "mask-sold", |_| {}) else { return };
    // The Keaton Mask sold: the Skull Mask is out too.
    let out: Vec<usize> = (0..8).filter(|&i| s.ossan().shelf_slots[i].is_some()).collect();
    assert_eq!(out, [2, 4, 5]);
    s.hello(0x70A5, TEXT_STATE_EVENT);
    s.press(A);
    s.until(300, |s| s.w.message_state() == TEXT_STATE_EVENT);
    assert_eq!(s.w.msg_ctx.text_id, 0x70A7);
    assert!(s.w.save.get_event_chk_inf(0x8C), "EVENTCHKINF_PAID_BACK_KEATON_MASK");
    s.frames(NONE, 20);
    assert_eq!(s.w.save.rupees, 190);
}

#[test]
fn without_the_rupees_link_is_thrown_out() {
    let Some(mut s) = World::enter("ENTR_HAPPY_MASK_SHOP_0", "mask-sold", |s| s.rupees = 9) else { return };
    s.hello(0x70A5, TEXT_STATE_EVENT);
    assert_eq!(s.ossan().happy_mask_shopkeeper_eye_idx, 0);
    s.press(A);
    s.until(300, |s| s.w.message_state() == TEXT_STATE_EVENT);
    assert_eq!((s.w.msg_ctx.text_id, s.ossan().happy_mask_shopkeeper_eye_idx), (0x70A8, 1));
    s.press(A);
    let e = assets().unwrap().scenes.entrance_index("ENTR_MARKET_DAY_9").unwrap();
    assert_eq!(s.w.transition.next_entrance_index, e);
    assert!(!s.w.save.get_event_chk_inf(0x8C));
}
