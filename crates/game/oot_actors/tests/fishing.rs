//! The fishing pond against the C (`ovl_Fishing/z_fishing.c`): what's in it by the games played and
//! the age, the rod paid for and given back, a cast, the catch kept, the prizes, the cap, the sinking
//! lure and the rain. Expected values are worked out from the C in the comments; what has to be fished for is
//! set, not played.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_B, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_kanban::EnKanban;
use oot_actors::fishing::*;
use oot_actors::fishing_effects::{FS_EFF_RAIN_DROP, FS_EFF_RAIN_RIPPLE, FS_EFF_RAIN_SPLASH, FS_EFF_RIPPLE};
use oot_actors::fishing_owner::SINKING_LURE_LOCATIONS;
use oot_actors::player::Player;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::env::clock_time;
use oot_game::item::ITEM_FISHING_POLE;
use oot_game::message::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn tick(w: &mut PlayState, buttons: u16) {
    let press = PadState { button: buttons, ..Default::default() };
    w.tick_with(scripted_input(PadState::default(), press));
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        tick(w, 0);
    }
}

/// The pond, entered as either age with `HIGH_SCORE(HS_FISHING)`.
fn pond(adult: bool, record: i32) -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index("ENTR_FISHING_POND_0").expect("entrance");
    let mut save = SaveContext::new(e, adult, clock_time(12, 0) as u16);
    save.apply_preset(if adult { "fishing-adult" } else { "fishing" }).unwrap();
    save.high_scores[HS_FISHING as usize] = record;
    let mut w = oot_actors::play_entrance(a, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 2);
    Some(w)
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

/// The pond's actor of `params`.
fn get(w: &mut PlayState, params: i16) -> &mut Fishing {
    let h = all::<Fishing>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().params == params).expect("the pond's actor");
    w.actors.downcast_mut(h).unwrap()
}

fn record(w: &PlayState) -> i32 {
    w.save.high_scores[HS_FISHING as usize]
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

/// At the counter, facing the owner.
fn to_owner(w: &mut PlayState) {
    idle(w, 20);
    w.place_player(Vec3::new(95.0, 0.0, 1208.0), 0x4000);
    idle(w, 3);
}

/// A for each text until `f` holds, `choice` at each question; every text's id.
fn answer_until(w: &mut PlayState, max: usize, what: &str, choice: u8, f: impl Fn(&mut PlayState) -> bool) -> Vec<u16> {
    let mut texts: Vec<u16> = Vec::new();
    let mut pressed = true;
    for _ in 0..max {
        if f(w) {
            return texts;
        }
        let state = w.message_state();
        if state == TEXT_STATE_CHOICE {
            w.msg_ctx.choice_index = choice;
        }
        pressed = !pressed && matches!(state, TEXT_STATE_CHOICE | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_EVENT | TEXT_STATE_AWAITING_NEXT);
        tick(w, if pressed { BTN_A } else { 0 });
        if w.message_state() != TEXT_STATE_NONE && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
    }
    panic!("{what}: not in {max} frames; texts {texts:04X?}, message state {}", w.message_state());
}

/// Spoken to: his first text.
fn talk(w: &mut PlayState) -> u16 {
    tick(w, BTN_A);
    for _ in 0..10 {
        idle(w, 1);
        if w.message_state() != TEXT_STATE_NONE {
            return w.msg_ctx.text_id;
        }
    }
    let a = &get(w, EN_FISH_OWNER).actor;
    panic!("no talk: owner's flags {:08X}, {} away", a.flags, a.xz_dist_to_player);
}

/// As the owner's 5 leaves it: the rod in hand.
fn give_rod(w: &mut PlayState) {
    w.interface_ctx.unk_260 = 1;
    oot_actors::player::play_start_player_fishing(w);
    st(w).fishing_playing_state = 1;
    idle(w, 5);
}

/// Fishing_Init: 15 fish; at every fourth game (`sFishGameNumber & 3 == 3`) an adult's loach, a child's
/// two; `& 7 == 7` the murky water (drawParams[0] 90 for 40), `& 7 == 6` the storms.
#[test]
fn the_pond_by_the_games_played() {
    for (adult, games, fish, murky, storm) in [(true, 0, 15, false, false), (false, 3, 17, false, false), (true, 6, 15, false, true), (true, 7, 16, true, false)] {
        let Some(mut w) = pond(adult, games * HS_FISH_PLAYED) else { return };
        let what = format!("adult {adult}, {games} games");
        // The owner, the aquarium's and the pond's.
        assert_eq!(all::<Fishing>(&w).len(), 2 + fish, "{what}");
        assert_eq!(all::<EnKanban>(&w).len(), 1);
        let s = st(&mut w);
        assert_eq!((s.fishing_foggy, s.storm_chance_timer != 0), (murky, storm), "{what}");
        assert_eq!(s.fish_game_number, games as u8);
        // No record: 40 (6 pounds) for a child, 45 (7) for an adult. The cap's an adult's.
        assert_eq!(s.fishing_record_length, if adult { 45.0 } else { 40.0 });
        assert_eq!(s.owner_hair, if adult { FS_OWNER_CAPPED } else { FS_OWNER_HAIR });
        assert_eq!(w.scene.as_ref().unwrap().draw.room_draw_params[0], if murky { 90 } else { 40 });
        // baseLength and up to 5 more (8 more again for the very big); 0.73 of it for a child.
        for (i, init) in FISH_INITS.iter().enumerate().take(fish) {
            let f = get(&mut w, EN_FISH_PARAM + i as i16);
            let scale = if adult { 1.0 } else { 0.73 };
            let least = init.base_length as f32 * scale;
            let most = (init.base_length as f32 + if init.base_length > 60 { 13.0 } else { 5.0 }) * scale;
            assert!((least..most).contains(&f.fish_length), "{what}, fish {i}: {}", f.fish_length);
            assert_eq!(f.is_loach, i >= 15);
        }
    }
}

/// `Fishing_HandleOwnerDialog` 0 to 5: 20 rupees, the rod on B; the door's 0x409E with it; then given back
/// (0x4084's third answer, nothing caught: 0x4085).
#[test]
fn the_rod_paid_for_and_given_back() {
    let Some(mut w) = pond(true, 0) else { return };
    let sword = w.save.equips.button_items[0];
    to_owner(&mut w);
    assert_eq!(talk(&mut w), 0x407B);
    assert_eq!(record(&w), HS_FISH_PLAYED_ADULT);
    let texts = answer_until(&mut w, 1500, "the rod", 0, |w| st(w).fishing_playing_state != 0);
    assert_eq!(texts, [0x407B, 0x407C, 0x407F, 0x4080]);
    // The rules' record is his own: 45.
    assert_eq!(st(&mut w).fish_length_to_weigh, 45);
    assert_eq!(record(&w), HS_FISH_PLAYED_ADULT + HS_FISH_PLAYED);
    idle(&mut w, 40);
    assert_eq!(w.save.rupees, 180);
    assert_eq!(st(&mut w).fishing_playing_state, 2);
    assert_eq!(w.save.equips.button_items[0], ITEM_FISHING_POLE);
    // z over 1360 and x within 25: held there and told.
    w.place_player(Vec3::new(0.0, 0.0, 1365.0), 0);
    idle(&mut w, 3);
    assert_eq!((w.msg_ctx.text_id, st(&mut w).fishing_player_cinematic_state), (0x409E, 11));
    answer_until(&mut w, 400, "the door", 0, |w| st(w).fishing_player_cinematic_state == 0);
    assert_eq!(st(&mut w).sub_cam_id, 0);
    to_owner(&mut w);
    assert_eq!(talk(&mut w), 0x4084);
    let texts = answer_until(&mut w, 600, "the rod back", 2, |w| st(w).fishing_playing_state == 0);
    assert_eq!(texts, [0x4084, 0x4085]);
    idle(&mut w, 5);
    assert_eq!(w.save.equips.button_items[0], sword);
    assert_eq!(w.interface_ctx.unk_260, 0);
}

/// An adult who fished as a child is greeted with 0x4093; without 20 rupees, 0x407E and no rod.
#[test]
fn an_old_customer_without_rupees() {
    let Some(mut w) = pond(true, HS_FISH_PLAYED_CHILD) else { return };
    w.save.rupees = 19;
    to_owner(&mut w);
    assert_eq!(talk(&mut w), 0x4093);
    let texts = answer_until(&mut w, 800, "no", 0, |w| w.message_state() == TEXT_STATE_NONE);
    assert_eq!(texts, [0x4093, 0x407E]);
    assert_eq!((w.save.rupees, st(&mut w).fishing_playing_state), (19, 0));
}

/// B casts: the lure's thrown from the rod's tip and comes down in the pond, and the line's lengths past the
/// spooled ones are 5 each (`Fishing_UpdateLinePos`).
#[test]
fn a_cast() {
    let Some(mut w) = pond(true, 0) else { return };
    idle(&mut w, 20);
    give_rod(&mut w);
    w.place_player(Vec3::new(0.0, 0.0, 950.0), -0x8000);
    idle(&mut w, 10);
    assert_eq!(st(&mut w).rod_cast_state, 0);
    // In hand the lure hangs near the tip.
    let s = st(&mut w);
    assert!(s.lure_pos.distance(s.rod_tip_pos) < 60.0, "{} from {}", s.lure_pos, s.rod_tip_pos);
    tick(&mut w, BTN_B);
    let mut seen = vec![0];
    for _ in 0..120 {
        idle(&mut w, 1);
        let c = st(&mut w).rod_cast_state;
        if *seen.last().unwrap() != c {
            seen.push(c);
        }
        if c == 3 {
            break;
        }
    }
    // In the air, on the water (the ripple of its fall), out.
    assert_eq!(seen, [0, 1, 2, 3]);
    idle(&mut w, 1);
    assert_eq!(player(&w).unk_860, 2);
    let s = st(&mut w);
    assert!(s.effects.iter().any(|e| e.ty == FS_EFF_RIPPLE));
    assert!(s.lure_pos.z < 800.0 && s.lure_pos.x.abs() < 100.0, "{}", s.lure_pos);
    assert!(s.rod_line_spooled > 0.0 && s.rod_line_spooled < 190.0, "{}", s.rod_line_spooled);
    let first = s.rod_line_spooled as usize + 2;
    for i in first..LINE_SEG_COUNT - 1 {
        let d = s.reel_line_pos[i].distance(s.reel_line_pos[i - 1]);
        assert!((d - 5.0).abs() < 1.0, "length {i}: {d}");
    }
}

/// `Fishing_HandleOwnerDialog` 11, for a fish of 61.5 and the like: what's written of it, and the prize.
#[test]
fn the_prizes() {
    let prize = |adult: bool, was: i32, length: f32, lure: u8, loach: bool| -> Option<(i32, i16, bool)> {
        let mut w = pond(adult, was)?;
        idle(&mut w, 20);
        to_owner(&mut w);
        let s = st(&mut w);
        (s.fishing_playing_state, s.fish_on_hand_length, s.fish_on_hand_is_loach, s.lure_caught_with) = (2, length, loach, lure);
        get(&mut w, EN_FISH_OWNER).state_and_timer = 11;
        tick(&mut w, BTN_A);
        let after = get(&mut w, EN_FISH_OWNER).state_and_timer;
        assert!(matches!(after, 0 | 23 | 24), "{after}");
        let s = st(&mut w);
        assert_eq!(s.fish_on_hand_length, 0.0);
        let lure_hidden = s.sinking_lure_location != 0;
        let gi = if after == 0 { 0 } else { player(&w).get_item_id };
        Some((record(&w), gi, lure_hidden))
    };
    use oot_game::item::{GI_HEART_PIECE, GI_RUPEE_BLUE, GI_RUPEE_PURPLE, GI_SCALE_GOLDEN};
    // An adult's 60: the scale, once, and the sinking lure put somewhere.
    let Some(r) = prize(true, 0, 61.5, FS_LURE_STOCK, false) else { return };
    assert_eq!(r, (61 << 24 | HS_FISH_PRIZE_ADULT, GI_SCALE_GOLDEN, true));
    assert_eq!(prize(true, HS_FISH_PRIZE_ADULT, 61.5, FS_LURE_STOCK, false).unwrap(), (61 << 24 | HS_FISH_PRIZE_ADULT, GI_RUPEE_PURPLE, false));
    // A child's 50: the heart piece; the adult's record too, as it's under that.
    assert_eq!(prize(false, 0, 50.0, FS_LURE_STOCK, false).unwrap(), (50 << 24 | 50 | HS_FISH_PRIZE_CHILD, GI_HEART_PIECE, true));
    assert_eq!(prize(false, 55 << 24, 41.0, FS_LURE_STOCK, false).unwrap(), (55 << 24 | 41, GI_RUPEE_BLUE, false));
    // The sinking lure's: written as such, no prize.
    assert_eq!(prize(true, 0, 61.0, FS_LURE_SINKING, false).unwrap(), (61 << 24 | HS_FISH_CHEAT_ADULT, 0, false));
    // A loach: 50 rupees, no record.
    assert_eq!(prize(true, 0, 36.0, FS_LURE_STOCK, true).unwrap(), (0, GI_RUPEE_PURPLE, false));
}

/// `minigameScore`: `SQ(length) * 0.0036f + 0.5f` pounds.
#[test]
fn pounds() {
    let Some(mut w) = pond(true, 0) else { return };
    for (length, pounds) in [(40, 6), (45, 7), (50, 9), (60, 13), (75, 20)] {
        st(&mut w).fish_length_to_weigh = length;
        idle(&mut w, 1);
        assert_eq!(w.save.minigame_score, pounds, "{length}");
    }
}

/// `Fishing_UpdateFish`'s 6: the text by the length, the first kept; then a smaller one, asked about
/// (0x4098) and swapped for the one in hand.
#[test]
fn fish_kept() {
    let Some(mut w) = pond(true, 0) else { return };
    idle(&mut w, 20);
    give_rod(&mut w);
    w.place_player(Vec3::new(0.0, 0.0, 950.0), -0x8000);
    idle(&mut w, 10);
    let land = |w: &mut PlayState, i: i16, length: f32, choice: u8| {
        let at = player(w).actor.world_pos;
        let f = get(w, EN_FISH_PARAM + i);
        (f.fish_length, f.fish_state, f.fish_state_next, f.actor.world_pos) = (length, 6, 6, at);
        f.timer_array[0] = 100;
        let s = st(w);
        (s.rod_cast_state, s.fishing_player_cinematic_state) = (5, 100);
        w.start_manual();
        answer_until(w, 900, "kept", choice, |w| st(w).rod_cast_state == 0)
    };
    assert_eq!(land(&mut w, 14, 52.5, 0), [0x4091]);
    assert_eq!(st(&mut w).fish_on_hand_length, 52.5);
    assert_eq!(all::<Fishing>(&w).len(), 2 + 14);
    idle(&mut w, 30);
    // 0x4098's second answer is the new one: the bigger goes back in the pond.
    let texts = {
        let at = player(&w).actor.world_pos;
        let f = get(&mut w, EN_FISH_PARAM + 13);
        (f.fish_length, f.fish_state, f.fish_state_next, f.actor.world_pos) = (44.0, 6, 6, at);
        f.timer_array[0] = 100;
        let s = st(&mut w);
        (s.rod_cast_state, s.fishing_player_cinematic_state) = (5, 100);
        w.start_manual();
        let mut texts = answer_until(&mut w, 900, "asked", 0, |w| w.msg_ctx.text_id == 0x4098);
        texts.extend(answer_until(&mut w, 900, "swapped", 1, |w| st(w).rod_cast_state == 0));
        texts.dedup();
        texts
    };
    assert_eq!(texts, [0x4083, 0x4098]);
    assert_eq!(st(&mut w).fish_on_hand_length, 44.0);
    let f = get(&mut w, EN_FISH_PARAM + 13);
    assert_eq!((f.fish_length, f.actor.killed), (52.5, false));
}

/// `Fishing_UpdateOwner`: a lure in the air within 25 of his head takes his cap; it's remembered.
#[test]
fn his_cap() {
    let Some(mut w) = pond(true, 0) else { return };
    idle(&mut w, 25);
    let s = st(&mut w);
    // His head's where the draw left it: over the counter.
    assert!(s.owner_head_pos.distance(Vec3::new(160.0, 50.0, 1208.0)) < 40.0, "{}", s.owner_head_pos);
    s.rod_cast_state = 1;
    s.lure_pos = s.owner_head_pos + Vec3::new(20.0, 0.0, 0.0);
    idle(&mut w, 1);
    let s = st(&mut w);
    assert_eq!((s.owner_hair, s.is_owners_hat_hooked), (FS_OWNER_BALD, true));
    assert_eq!(w.msg_ctx.text_id, 0x4087);
    assert_eq!(record(&w), HS_FISH_STOLE_HAT);
    let Some(mut w) = pond(true, HS_FISH_STOLE_HAT) else { return };
    assert_eq!(st(&mut w).owner_hair, FS_OWNER_BALD);
}

/// The sinking lure where it's put (`sSinkingLureLocations`): found, 0x409A, and taken.
#[test]
fn the_sinking_lure() {
    let Some(mut w) = pond(true, HS_FISH_PRIZE_ADULT) else { return };
    idle(&mut w, 20);
    give_rod(&mut w);
    st(&mut w).sinking_lure_location = 3;
    let at = SINKING_LURE_LOCATIONS[2].map(|v| v as f32);
    w.place_player(Vec3::from(at) + Vec3::new(0.0, 5.0, 0.0), 0);
    for _ in 0..10 {
        idle(&mut w, 1);
        if st(&mut w).sinking_lure_location == 0 {
            break;
        }
    }
    let p = player(&w).actor.world_pos;
    assert_eq!(st(&mut w).sinking_lure_location, 0, "Link at {p}");
    let texts = answer_until(&mut w, 900, "found", 0, |w| st(w).lure_equipped == FS_LURE_SINKING);
    assert_eq!(texts, [0x409A]);
    assert_eq!(st(&mut w).fishing_player_cinematic_state, 0);
    idle(&mut w, 5);
}

/// `Fishing_UpdateOwner`'s storm: 0.05 a frame up to the strength asked, the shade 2 a frame down, and
/// drops for it; `sStormStrength` over 1 rains.
#[test]
fn the_rain() {
    let Some(mut w) = pond(true, 0) else { return };
    // By the water: it rains where z is under 1160, round the eye.
    w.place_player(Vec3::new(0.0, 0.0, 950.0), -0x8000);
    idle(&mut w, 20);
    st(&mut w).storm_strength_target = 10;
    idle(&mut w, 60);
    let s = st(&mut w);
    assert!((s.storm_strength - 3.0).abs() < 0.01, "{}", s.storm_strength);
    assert_eq!(s.fishing_storm_shade, -120.0);
    assert!(s.effects.iter().any(|e| matches!(e.ty, FS_EFF_RAIN_DROP | FS_EFF_RAIN_RIPPLE | FS_EFF_RAIN_SPLASH)));
}

/// `Fishing_HandleAquariumDialog`: 0x40AE with no record, 0x4089 with one, 0x40B1 with one by the sinking
/// lure.
#[test]
fn the_aquarium() {
    for (was, text) in [(0, 0x40AE), (61 << 24, 0x4089), (61 << 24 | HS_FISH_CHEAT_ADULT, 0x40B1)] {
        let Some(mut w) = pond(true, was) else { return };
        idle(&mut w, 20);
        w.place_player(Vec3::new(90.0, 0.0, 1300.0), 0x4000);
        idle(&mut w, 20);
        assert_eq!(talk(&mut w), text);
    }
}

/// The statics go with the pond.
#[test]
fn the_statics_are_the_overlays() {
    let Some(mut w) = pond(false, 0) else { return };
    assert!(w.overlay_statics.contains_key(&ACTOR_FISHING));
    for h in all::<Fishing>(&w) {
        w.actors.actor_mut(h).unwrap().kill();
    }
    idle(&mut w, 2);
    assert!(!w.overlay_statics.contains_key(&ACTOR_FISHING));
}
