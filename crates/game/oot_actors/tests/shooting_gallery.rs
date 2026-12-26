//! The shooting gallery against the C (`z_en_syateki_man.c`, `z_en_syateki_itm.c`, the target rupees
//! of `z_en_g_switch.c` and Player's gallery mode). Expected values are worked out from the C in the
//! comments; the targets are hit by setting their `AC_HIT`, not by aiming.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_B, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_ex_ruppy::EnExRuppy;
use oot_actors::en_g_switch::{self, EnGSwitch};
use oot_actors::en_syateki_itm::*;
use oot_actors::en_syateki_man::{self, EnSyatekiMan, ITEMGETINF_0D, ITEMGETINF_0E};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::AC_HIT;
use oot_game::env::clock_time;
use oot_game::item::{UPG_BULLET_BAG, UPG_QUIVER};
use oot_game::message::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

type ManAction = en_syateki_man::Action;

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

fn man(w: &PlayState) -> &EnSyatekiMan {
    w.actors.downcast(all::<EnSyatekiMan>(w)[0]).unwrap()
}

fn itm(w: &PlayState) -> &EnSyatekiItm {
    w.actors.downcast(all::<EnSyatekiItm>(w)[0]).unwrap()
}

/// The gallery at `spawn` with `preset`, Link before the man.
fn gallery(entrance: &str, adult: bool, preset: &str) -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, adult, clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    let mut w = oot_actors::play_entrance(a, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.place_player(Vec3::new(60.0, 0.0, 255.0), 0x4000);
    idle(&mut w, 12);
    Some(w)
}

/// Through texts until `f` holds (at most `max` frames), A whenever one waits; every text's id.
fn answer_until(w: &mut PlayState, max: usize, what: &str, choice: u8, f: impl Fn(&PlayState) -> bool) -> Vec<u16> {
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
        pressed = !pressed && matches!(st, TEXT_STATE_CHOICE | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_EVENT | TEXT_STATE_AWAITING_NEXT);
        tick(w, if pressed { BTN_A } else { 0 });
        if w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id != 0 && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
    }
    panic!("{what}: not in {max} frames; texts {texts:04X?}, message state {}, man {:?}, itm {:?}", w.message_state(), man(w).action, itm(w).action);
}

/// Paid, 0x2E read: the rounds begun.
fn start_game(w: &mut PlayState) -> Vec<u16> {
    tick(w, BTN_A);
    answer_until(w, 900, "the game's start", 0, |w| itm(w).action == Action::SpawnTargets)
}

/// The rounds played, `hits` targets hit as they show and the rest let by; the rounds' numbers.
fn play_rounds(w: &mut PlayState, hits: usize) -> Vec<i16> {
    let mut rounds = Vec::new();
    let mut hit: Vec<ActorHandle> = Vec::new();
    for _ in 0..3000 {
        let i = itm(w);
        if i.signal == ENSYATEKI_END {
            return rounds;
        }
        if i.action == Action::CheckTargets && rounds.last() != Some(&i.round_num) {
            rounds.push(i.round_num);
        }
        for h in all::<EnGSwitch>(w) {
            if hit.len() < hits && !hit.contains(&h) {
                let t = w.actors.downcast_mut::<EnGSwitch>(h).unwrap();
                if t.action == en_g_switch::Action::GalleryRupee && t.delay_timer == 0 {
                    t.collider.base.ac_flags |= AC_HIT;
                    hit.push(h);
                }
            }
        }
        idle(w, 1);
    }
    panic!("the rounds never ended: round {}", itm(w).round_num);
}

fn markers_up(w: &PlayState) -> usize {
    all::<EnExRuppy>(w).into_iter().filter(|&h| w.actors.downcast::<EnExRuppy>(h).unwrap().gallery_flag != 0).count()
}

#[test]
fn a_childs_perfect_score() {
    let Some(mut w) = gallery("ENTR_SHOOTING_GALLERY_0", false, "town-games") else { return };
    assert_eq!(man(&w).actor.world_pos, Vec3::new(140.0, 0.0, 255.0));
    assert_eq!(all::<EnExRuppy>(&w).len(), 10);
    let bag = w.save.cur_upg_value(UPG_BULLET_BAG);
    let ammo = w.save.inventory.ammo;
    assert_eq!(start_game(&mut w), [0x2B, 0x2E]);
    // Link on the platform, 15 shots, the slingshot his B (func_8008EF44: ammo + 1).
    let p = &w.player().actor;
    assert_eq!((p.world_pos.x, p.world_pos.z, p.shape_rot.y), (-12.0, 182.0, 0x7F03));
    assert_eq!(w.shooting_gallery_status, 16);
    idle(&mut w, 40);
    assert_eq!(w.save.rupees, 180);
    // A child's rounds in their order, all ten targets hit.
    let bag_40_or_50 = if bag == 1 { 2 } else { 3 };
    assert_eq!(play_rounds(&mut w, 10), [1, 2, 3, 4, 5, 6]);
    assert_eq!((itm(&w).hit_count, markers_up(&w)), (10, 10));
    let texts = answer_until(&mut w, 900, "the prize", 1, |w| man(w).action == ManAction::Idle);
    assert_eq!(texts[0], 0x71AF);
    assert_eq!(w.save.cur_upg_value(UPG_BULLET_BAG), bag_40_or_50);
    assert!(w.save.get_item_get_inf(ITEMGETINF_0D));
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
    // Not a seed of his own spent.
    assert!(w.save.inventory.ammo.iter().zip(ammo).all(|(a, b)| *a >= b));
}

#[test]
fn almost_and_too_bad() {
    let Some(mut w) = gallery("ENTR_SHOOTING_GALLERY_0", false, "town-games") else { return };
    start_game(&mut w);
    // Eight: once more for nothing (the counts zeroed, 15 shots).
    play_rounds(&mut w, 8);
    assert_eq!(itm(&w).hit_count, 8);
    let texts = answer_until(&mut w, 400, "another go", 1, |w| itm(w).action == Action::SpawnTargets);
    assert_eq!(texts, [0x71AE]);
    assert_eq!((itm(&w).hit_count, markers_up(&w), w.shooting_gallery_status), (0, 0, 16));
    // Two of them with a shot spent: 0x71AD, then 0x2B at once; no.
    w.shooting_gallery_status = 10;
    play_rounds(&mut w, 2);
    let texts = answer_until(&mut w, 600, "no more", 1, |w| man(w).action == ManAction::Idle);
    assert_eq!(texts, [0x71AD, 0x2B, 0x2D]);
    assert_eq!(w.active_cam_id, CAM_ID_MAIN, "one-point 8002 over");
    idle(&mut w, 40);
    assert_eq!((w.shooting_gallery_status, w.save.rupees), (0, 180));
    // The shots spent and gone: the game ends in its round, the target left killed.
    w.place_player(Vec3::new(60.0, 0.0, 255.0), 0x4000);
    idle(&mut w, 12);
    tick(&mut w, BTN_A);
    answer_until(&mut w, 900, "a third game", 0, |w| itm(w).action == Action::CheckTargets);
    // (Player counts it up to -1 first.)
    w.shooting_gallery_status = -2;
    idle(&mut w, 1);
    assert_eq!(itm(&w).signal, ENSYATEKI_END);
    idle(&mut w, 2);
    assert!(all::<EnGSwitch>(&w).is_empty());
}

#[test]
fn an_adults_rounds_in_any_order() {
    let Some(mut w) = gallery("ENTR_SHOOTING_GALLERY_1", true, "adult-gallery") else { return };
    w.save.inventory_change_upgrade(UPG_QUIVER, 1);
    start_game(&mut w);
    let mut rounds = play_rounds(&mut w, 10);
    rounds.sort();
    assert_eq!(rounds, [1, 2, 3, 4, 5, 6]);
    answer_until(&mut w, 900, "the prize", 1, |w| man(w).action == ManAction::Idle);
    assert_eq!(w.save.cur_upg_value(UPG_QUIVER), 2);
    assert!(w.save.get_item_get_inf(ITEMGETINF_0E));
}

#[test]
fn a_shot_with_b() {
    let Some(mut w) = gallery("ENTR_SHOOTING_GALLERY_0", false, "town-games") else { return };
    start_game(&mut w);
    // Freed from the text, B draws and shoots: a shot off the 15.
    idle(&mut w, 40);
    for _ in 0..6 {
        for _ in 0..12 {
            tick(&mut w, BTN_B);
        }
        idle(&mut w, 10);
    }
    println!("status {} action {:?}", w.shooting_gallery_status, w.player().action);
    assert!((2..16).contains(&w.shooting_gallery_status), "a shot was spent: {}", w.shooting_gallery_status);
}
