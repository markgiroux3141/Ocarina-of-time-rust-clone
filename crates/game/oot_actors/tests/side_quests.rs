//! The side quests' characters: the Forest Stage (`En_Dnt_Demo`, `En_Dnt_Jiji`), the running man
//! (`En_Mm`), Grog (`En_Hs`), the poe collector (`En_Gb`), the Mask Shop's customer (`En_Guest`) and
//! the grottos' chest (`En_Torch`).
//!
//! Expected values from the C:
//! - `EnDntDemo_Judge`: judged 120 frames after the mask is seen, the audience up at 40;
//!   `sResultTable`, `sResultValues`, and what is read past them for the Mask of Truth;
//! - `func_80AADAA0`: the hood gone, 500 Rupees, ITEMGETINF_3B; `func_80AADA70`: 5:00 to 20:00;
//! - `EnHs_GivingOddMushroom`: 180 seconds; `func_80A2FA50`: 50 Rupees, 100 points, a bottle at 1,000;
//! - `func_80A9877C`, `func_80A99504`: Fado, there only with the Odd Potion, gives the Poacher's Saw for it;
//! - `EnTorch_Init`: `sChestContents` by bits 5 to 7, the chest's flag bits 0 to 4.

mod common;

use std::sync::Arc;

use eng_input::pad::{BTN_A, BTN_CLEFT, BTN_CRIGHT, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_dnt_demo::{self, EnDntDemo};
use oot_actors::en_dnt_jiji::EnDntJiji;
use oot_actors::en_dnt_nomal::*;
use oot_actors::en_gb::EnGb;
use oot_actors::en_guest::EnGuest;
use oot_actors::en_hs::EnHs;
use oot_actors::en_ko::{ITEM_ODD_POTION, EnKo};
use oot_actors::en_mm::{self, EnMm};
use oot_game::actor_ctx::ActorImpl;
use oot_game::env::clock_time;
use oot_game::face_reaction::*;
use oot_game::item::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

const fn pad(button: u16) -> PadState {
    PadState { button, stick_x: 0, stick_y: 0 }
}
const NONE: PadState = pad(0);

struct World {
    w: PlayState,
    prev: PadState,
}

impl World {
    fn enter(entrance: &str, preset: &str, hour: i32, f: impl FnOnce(&mut SaveContext)) -> Option<World> {
        let a = assets()?;
        let e = a.scenes.entrance_index(entrance).unwrap();
        let mut save = SaveContext::new(e, false, clock_time(hour, 0) as u16);
        save.apply_preset(preset).unwrap();
        save.day_time = clock_time(hour, 0) as u16;
        save.night_flag = !(6..18).contains(&hour);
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

    fn find<T: ActorImpl>(&self) -> Option<&T> {
        self.w.actors.all().into_iter().find_map(|h| self.w.actors.downcast::<T>(h))
    }

    fn get<T: ActorImpl>(&self) -> &T {
        self.find::<T>().expect(std::any::type_name::<T>())
    }

    /// Link `dist` in front of the actor, facing it.
    fn stand_before<T: ActorImpl>(&mut self, dist: f32) {
        let a = self.get::<T>().base();
        let yaw = a.shape_rot.y;
        let at = a.world_pos + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * dist;
        self.w.place_player(at, yaw.wrapping_add(i16::MIN));
        self.frames(NONE, 3);
    }

    fn until(&mut self, what: &str, n: usize, done: impl Fn(&World) -> bool) {
        for _ in 0..n {
            if done(self) {
                return;
            }
            self.frames(NONE, 1);
        }
        panic!("not {what}: text {:#x}, message state {}", self.w.msg_ctx.text_id, self.w.message_state());
    }

    /// A pressed through the texts until `done`.
    fn read_until(&mut self, what: &str, n: usize, done: impl Fn(&World) -> bool) {
        for _ in 0..n {
            if done(self) {
                return;
            }
            self.press(pad(BTN_A));
        }
        panic!("not {what}: text {:#x}, message state {}", self.w.msg_ctx.text_id, self.w.message_state());
    }

    fn text(&self, id: u16) -> bool {
        self.w.msg_ctx.text_id == id && self.w.message_state() != oot_game::message::TEXT_STATE_NONE
    }

    /// Link on the Forest Stage's spot in `mask`, the judging begun.
    fn on_stage(mask: u8, f: impl FnOnce(&mut SaveContext)) -> Option<World> {
        let mut s = World::enter("ENTR_GROTTOS_12", "masks", 12, f)?;
        s.w.place_player(Vec3::new(3800.0, 0.0, 1140.0), i16::MIN);
        s.w.player_mut().current_mask = mask;
        // His C buttons have it, or Player_ProcessItemButtons takes it off.
        s.w.save.equips.button_items[1] = MASK_ITEMS[mask as usize];
        s.frames(NONE, 1);
        Some(s)
    }
}

/// `sMaskItems`: the item of each `PLAYER_MASK_*`.
const MASK_ITEMS: [u8; 9] =
    [ITEM_NONE, ITEM_MASK_KEATON, ITEM_MASK_SKULL, ITEM_MASK_SPOOKY, ITEM_MASK_BUNNY_HOOD, ITEM_MASK_GORON, ITEM_MASK_ZORA, ITEM_MASK_GERUDO, ITEM_MASK_TRUTH];

#[test]
fn the_scrubs_taste_in_masks() {
    let of = |row, mask: u8| en_dnt_demo::result(row, mask as usize - 1);
    let (like, hate, love) = ((DNT_SIGNAL_HIDE, DNT_ACTION_LOW_RUPEES), (DNT_SIGNAL_HIDE, DNT_ACTION_ATTACK), (DNT_SIGNAL_DANCE, DNT_ACTION_DANCE));
    assert_eq!([of(0, PLAYER_MASK_KEATON), of(0, PLAYER_MASK_SKULL), of(0, PLAYER_MASK_GORON), of(5, PLAYER_MASK_BUNNY)], [like, hate, love, love]);
    assert!((1..8).all(|m| of(6, m) == hate && of(7, m) == love));
    // The missing column: the next row's Keaton Mask, and past the last row no result at all.
    assert_eq!([of(0, PLAYER_MASK_TRUTH), of(1, PLAYER_MASK_TRUTH), of(6, PLAYER_MASK_TRUTH)], [hate, love, love]);
    assert_eq!(of(7, PLAYER_MASK_TRUTH), (0xC1A0_u16 as i16, DNT_ACTION_NONE));
}

#[test]
fn the_skull_mask_wins_the_deku_sticks() {
    let Some(mut s) = World::on_stage(PLAYER_MASK_SKULL, |_| {}) else { return };
    let sticks = s.w.save.cur_upg_value(UPG_DEKU_STICKS);
    s.until("judged", 130, |s| s.get::<EnDntDemo>().action_func == en_dnt_demo::Action::Results);
    let demo = s.get::<EnDntDemo>();
    assert_eq!((demo.judge_timer, demo.prize), (120, DNT_PRIZE_STICK));
    let scrub = |s: &World, i: usize| s.w.actors.downcast::<EnDntNomal>(s.get::<EnDntDemo>().scrubs[i].unwrap()).unwrap().stage_prize;
    assert!((0..9).all(|i| scrub(&s, i) == DNT_PRIZE_STICK));
    // The leader comes out to Link once his 300 frames are over.
    s.frames(NONE, 1);
    s.until("the celebration's cutscene over", 200, |s| !s.w.play_in_cs_mode());
    s.w.place_player(Vec3::new(3930.0, -20.0, 1000.0), 0x4000);
    s.until("offered", 900, |s| s.text(0x104D));
    s.read_until("given", 600, |s| s.w.save.get_item_get_inf(0x1E));
    assert_eq!(s.w.save.cur_upg_value(UPG_DEKU_STICKS), if sticks == 1 { 2 } else { 3 });
}

#[test]
fn the_mask_of_truth_wins_the_deku_nuts() {
    let Some(mut s) = World::on_stage(PLAYER_MASK_TRUTH, |_| {}) else { return };
    let nuts = s.w.save.cur_upg_value(UPG_DEKU_NUTS);
    s.until("judged", 130, |s| s.get::<EnDntDemo>().action_func == en_dnt_demo::Action::Results);
    assert_eq!(s.get::<EnDntDemo>().prize, DNT_PRIZE_NUTS);
    s.frames(NONE, 120);
    let leader = s.get::<EnDntJiji>();
    assert!(leader.is_solid && !leader.unburrow, "up in his flower");
    s.w.place_player(leader.actor.world_pos + Vec3::new(-60.0, 0.0, 0.0), 0x4000);
    s.frames(NONE, 60);
    s.press(pad(BTN_A));
    s.until("talked to", 60, |s| s.text(0x10DB));
    s.read_until("given", 600, |s| s.w.save.get_item_get_inf(0x1F));
    assert_eq!(s.w.save.cur_upg_value(UPG_DEKU_NUTS), if nuts <= 1 { 2 } else { 3 });
}

#[test]
fn the_audience_hides_when_the_mask_comes_off() {
    let Some(mut s) = World::on_stage(PLAYER_MASK_KEATON, |_| {}) else { return };
    s.frames(NONE, 70);
    let up = |s: &World| s.w.actors.downcast::<EnDntNomal>(s.get::<EnDntDemo>().scrubs[0].unwrap()).unwrap().is_solid;
    assert!(up(&s));
    s.w.player_mut().current_mask = PLAYER_MASK_NONE;
    s.frames(NONE, 60);
    assert!(!up(&s));
    assert_eq!(s.get::<EnDntDemo>().judge_timer, 0);
}

#[test]
fn the_running_man_buys_the_bunny_hood() {
    assert_eq!([clock_time(5, 0), clock_time(5, 0) + 1, clock_time(20, 0) + 1, clock_time(20, 0) + 2].map(|t| en_mm::is_day(t as u16)), [false, true, true, false]);
    let Some(mut s) = World::enter("ENTR_HYRULE_FIELD_0", "masks", 22, |s| s.rupees = 0) else { return };
    s.until("sitting", 300, |s| s.get::<EnMm>().action == en_mm::Action::Sitting);
    assert_eq!(EnMm::get_text_id(&s.w), 0x2029);
    s.w.player_mut().current_mask = PLAYER_MASK_BUNNY;
    assert_eq!(EnMm::get_text_id(&s.w), 0x202A);
    s.stand_before::<EnMm>(50.0);
    s.press(pad(BTN_A));
    s.until("asked", 60, |s| s.text(0x202A));
    s.read_until("sold", 400, |s| s.w.save.get_item_get_inf(en_mm::ITEMGETINF_3B));
    assert_eq!(s.w.player().current_mask, PLAYER_MASK_NONE);
    assert_eq!(s.w.save.inventory.items[SLOT_TRADE_CHILD], ITEM_SOLD_OUT);
    assert_eq!(EnMm::get_text_id(&s.w), 0x204D);
    s.read_until("paid", 400, |s| s.w.save.rupees == 200);
}

#[test]
fn grog_trades_the_odd_mushroom_for_cojiro() {
    let Some(mut s) = World::enter("ENTR_LOST_WOODS_2", "side-quests", 12, |_| {}) else { return };
    s.stand_before::<EnHs>(50.0);
    s.press(pad(BTN_A));
    s.until("asleep", 60, |s| s.text(0x10B1));
    s.read_until("done", 100, |s| s.w.message_state() == 0);
    s.frames(NONE, 10);
    s.press(pad(BTN_CLEFT));
    s.until("shown Cojiro", 60, |s| s.text(0x10B2));
    s.read_until("given", 600, |s| s.get::<EnHs>().action == oot_actors::en_hs::Action::SittingAwake);
    // ITEM_ODD_MUSHROOM.
    assert_eq!(s.w.save.inventory.items[SLOT_TRADE_ADULT], 0x30);
    assert!((170..=180).contains(&s.w.save.sub_timer_seconds), "3 minutes: {}", s.w.save.sub_timer_seconds);
    // The Odd Potion given, he's gone.
    let gone = World::enter("ENTR_LOST_WOODS_2", "side-quests", 12, |s| s.set_item_get_inf(0x30)).unwrap();
    assert!(gone.find::<EnHs>().is_none());
}

#[test]
fn fado_trades_the_poachers_saw_for_the_odd_potion() {
    let potion = |s: &mut SaveContext| {
        s.inventory.items[SLOT_TRADE_ADULT] = ITEM_ODD_POTION;
        // On C-Left, where the preset has Cojiro.
        s.equips.button_items[1] = ITEM_ODD_POTION;
        s.equips.c_button_slots[0] = SLOT_TRADE_ADULT as u8;
    };
    // Grog has gone (ITEMGETINF_30).
    let Some(mut s) = World::enter("ENTR_LOST_WOODS_2", "side-quests", 12, |s| {
        s.set_item_get_inf(0x30);
        potion(s);
    }) else {
        return;
    };
    s.stand_before::<EnKo>(50.0);
    s.press(pad(BTN_A));
    s.until("spoken to", 60, |s| s.text(0x10DF));
    s.read_until("done", 100, |s| s.w.message_state() == 0);
    s.frames(NONE, 10);
    s.press(pad(BTN_CLEFT));
    s.until("shown the potion", 60, |s| s.text(0x10B7));
    // Yes: the saw, then her laugh.
    s.read_until("the saw", 600, |s| s.w.save.get_item_get_inf(0x31));
    assert_eq!(s.w.save.inventory.items[SLOT_TRADE_ADULT], ITEM_POACHERS_SAW);
    assert!(s.w.save.get_inf_table(0xBC));
    s.read_until("done", 200, |s| s.w.message_state() == 0);
    // Without the potion she isn't there.
    let gone = World::enter("ENTR_LOST_WOODS_2", "side-quests", 12, |_| {}).unwrap();
    assert!(gone.find::<EnKo>().is_none());
}

#[test]
fn the_poe_collectors_thousandth_point() {
    let Some(mut s) = World::enter("ENTR_MARKET_GUARD_HOUSE_0", "side-quests", 12, |s| s.rupees = 0) else { return };
    s.stand_before::<EnGb>(70.0);
    s.press(pad(BTN_CRIGHT));
    s.until("shown the Big Poe", 60, |s| s.text(0x70F7));
    s.read_until("the card full", 400, |s| s.text(0x70F8));
    assert_eq!(s.w.save.high_scores[1], 1000);
    assert_eq!(s.w.save.inventory.items[SLOT_BOTTLE_1 + 1], ITEM_BOTTLE_EMPTY);
    s.read_until("the bottle given", 600, |s| s.w.save.inventory.items[SLOT_BOTTLE_1 + 2] == ITEM_BOTTLE_EMPTY);
    s.read_until("done", 200, |s| s.get::<EnGb>().action == oot_actors::en_gb::Action::Idle);
    s.until("paid", 100, |s| s.w.save.rupees == 50);
    assert_eq!(s.get::<EnGb>().text_id, 0x70F5);
}

#[test]
fn the_caged_souls_come_a_little_further_each_time() {
    let Some(mut s) = World::enter("ENTR_MARKET_GUARD_HOUSE_0", "side-quests", 12, |_| {}) else { return };
    let reach = |s: &World| s.get::<EnGb>().caged_souls.map(|c| c.reach);
    assert!(reach(&s).iter().all(|&r| r <= 0.4 + 1e-6));
    s.until("his stick", 6000, |s| s.get::<EnGb>().action == oot_actors::en_gb::Action::SwingingStick);
    s.until("beaten back", 60, |s| s.get::<EnGb>().caged_souls.iter().all(|c| c.hit));
    s.frames(NONE, 20);
    assert_eq!(reach(&s), [0.2; 4]);
}

#[test]
fn the_mask_shops_customer_leaves_when_it_opens() {
    let Some(s) = World::enter("ENTR_HAPPY_MASK_SHOP_0", "town-games", 12, |s| s.inf_table[7] &= !(1 << 6)) else { return };
    let g = s.get::<EnGuest>();
    assert!(g.ready && g.actor.text_id == 0x700D);
    let open = World::enter("ENTR_HAPPY_MASK_SHOP_0", "mask-shop", 12, |_| {}).unwrap();
    assert!(open.find::<EnGuest>().is_none());
}

#[test]
fn a_grottos_chest_is_its_holes() {
    use oot_actors::en_torch::chest_params;
    // GI_RUPEE_BLUE, flag 0; GI_BOMBS_20 (0x67), flag 0x1F; GI_BOMBS_1 (0x65) from a negative s8.
    assert_eq!([chest_params(0), chest_params(0x7F), chest_params(-1)], [0x5000 | 0x4D << 5, 0x5000 | 0x67 << 5 | 0x1F, 0x5000 | 0x65 << 5 | 0x1F]);
    let Some(s) = World::enter("ENTR_GROTTOS_0", "masks", 12, |s| s.respawn[oot_game::save::RESPAWN_MODE_RETURN].data = 0x25) else { return };
    let chest = s.get::<oot_actors::en_box::EnBox>();
    assert_eq!(chest.actor.params, 0x5000 | 0x4E << 5 | 5);
}
