//! `En_Go` against the C (`z_en_go.c`), the Gorons `En_Go2` replaced: nothing places them, so each is
//! spawned where an `En_Go2` stands, those taken away: who may live where (`EnGo_IsActorSpawned`),
//! waking, talking and shutting again, the trail's rolling one's bomb, Link the Goron's stop and his
//! tunic, Biggoron's sword.
//!
//! Waypoints, switches and the save are set directly; Link's put before each Goron. Expected values are
//! worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_bom::EnBom;
use oot_actors::en_go::{self, Action, DrawMode, EnGo};
use oot_actors::en_go2::{self, EnGo2};
use oot_game::actor_ctx::ActorHandle;
use oot_game::item::{EQUIP_INV_TUNIC_GORON, EQUIP_TYPE_TUNIC, slot};
use oot_game::message::{MSGMODE_TEXT_AWAIT_INPUT, TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_DONE_HAS_NEXT, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link at `entrance` at 10:00, a child from `ranch-epona` or an adult from `forest-medallion`, the
/// trail's and the city's intros seen.
fn enter(a: &Arc<GameAssets>, entrance: &str, adult: bool, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, adult, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(if adult { "forest-medallion" } else { "ranch-epona" }).unwrap();
    save.set_event_chk_inf(0xA1);
    save.set_event_chk_inf(0xA6);
    edit(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 8);
    w
}

const TRAIL: &str = "ENTR_DEATH_MOUNTAIN_TRAIL_0";
const CITY: &str = "ENTR_GORON_CITY_0";

fn tick(w: &mut PlayState, prev: PadState, cur: PadState) {
    w.tick_with(scripted_input(prev, cur));
}
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        tick(w, PadState::default(), PadState::default());
    }
}

/// An `En_Go` of `params` where the `En_Go2` of type `ty2` is, the `En_Go2`s gone; a frame on. `None`:
/// `EnGo_Init` killed it.
fn in_place_of(w: &mut PlayState, ty2: i16, params: i16, waypoint_end: i16) -> Option<ActorHandle> {
    let all: Vec<ActorHandle> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnGo2>(h).is_some()).collect();
    let mut at = None;
    for h in all {
        let g = &mut w.actors.downcast_mut::<EnGo2>(h).unwrap().actor;
        if en_go2::TYPE.get(g.params) == ty2 {
            at = Some((g.home_pos, g.home_rot.y));
        }
        g.kill();
    }
    let (pos, yaw) = at.unwrap_or_else(|| panic!("no En_Go2 of type {ty2:#x}"));
    spawn(w, pos, yaw, params, waypoint_end)
}

/// `Actor_Spawn`, his object in first; a frame on.
fn spawn(w: &mut PlayState, pos: Vec3, yaw: i16, params: i16, waypoint_end: i16) -> Option<ActorHandle> {
    let object = w.assets.as_ref().unwrap().actors.get(en_go::ACTOR_EN_GO).and_then(|a| a.init.as_ref()).unwrap().object_id;
    if w.object_ctx.get_index(object).is_none() {
        w.object_ctx.spawn(object);
        idle(w, 2);
    }
    let h = w.actor_spawn(en_go::ACTOR_EN_GO, pos, [0, yaw, waypoint_end], params).expect("Actor_Spawn");
    let dead = w.actors.actor(h).unwrap().killed;
    idle(w, 1);
    (!dead).then_some(h)
}

fn go(w: &PlayState, h: ActorHandle) -> &EnGo {
    w.actors.downcast::<EnGo>(h).expect("En_Go")
}
fn go_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnGo {
    w.actors.downcast_mut::<EnGo>(h).expect("En_Go")
}

/// Link `d` in front of `h` (along its facing), facing it.
fn before(w: &mut PlayState, h: ActorHandle, d: f32) {
    let a = &go(w, h).actor;
    let (p, yaw) = (a.world_pos, a.shape_rot.y);
    let r = yaw as f32 * std::f32::consts::PI / 32768.0;
    w.place_player(Vec3::new(p.x + d * r.sin(), p.y, p.z + d * r.cos()), yaw.wrapping_add(i16::MIN));
}

/// Until `f`, at most `max` frames, Link kept `d` in front of `h`.
fn until(w: &mut PlayState, h: ActorHandle, d: f32, max: usize, what: &str, mut f: impl FnMut(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        before(w, h, d);
        idle(w, 1);
    }
    panic!("never {what}: {:?}", w.actors.downcast::<EnGo>(h).map(|g| g.action));
}

/// Link before `h` at `d` until Player can talk to it.
fn offered(w: &mut PlayState, h: ActorHandle, d: f32) {
    until(w, h, d, 400, "offered to talk", |w| w.player().target_actor == Some(h));
}

/// The box up (or `button` pressed until it is), then A whenever it waits, taking `choices` in turn,
/// until it closes or `stop`. The texts shown.
fn talk(w: &mut PlayState, button: u16, choices: &[u8], mut stop: impl FnMut(&PlayState) -> bool) -> Vec<u16> {
    let start = PadState { button, ..Default::default() };
    let a = PadState { button: BTN_A, ..Default::default() };
    let mut prev = PadState::default();
    let mut n = 0;
    while w.message_state() == TEXT_STATE_NONE {
        let pad = if prev.button == 0 { start } else { PadState::default() };
        tick(w, prev, pad);
        prev = pad;
        n += 1;
        assert!(n < 80, "the talk never started");
    }
    let mut choices = choices.iter();
    let mut texts = Vec::new();
    let mut pressed_at = None;
    for _ in 0..4000 {
        let (st, mode) = (w.message_state(), w.msg_ctx.msg_mode);
        if st != TEXT_STATE_NONE && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
        if (st == TEXT_STATE_NONE && mode == 0) || stop(w) {
            return texts;
        }
        if pressed_at.is_some_and(|p| p != (st, mode)) {
            pressed_at = None;
        }
        let waits = matches!(st, TEXT_STATE_AWAITING_NEXT | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_CHOICE | TEXT_STATE_EVENT) || mode == MSGMODE_TEXT_AWAIT_INPUT;
        let pad = if waits && prev.button == 0 && pressed_at.is_none() {
            if st == TEXT_STATE_CHOICE {
                w.msg_ctx.choice_index = *choices.next().expect("a choice");
            }
            pressed_at = Some((st, mode));
            a
        } else {
            PadState::default()
        };
        tick(w, prev, pad);
        prev = pad;
    }
    panic!("the talk didn't end: {texts:x?}");
}


#[test]
fn each_has_his_scene_and_his_age() {
    let Some(a) = assets() else { return };
    let live = |entrance: &str, adult: bool| -> Vec<i16> {
        let mut w = enter(&a, entrance, adult, |_| {});
        let pos = w.actors.actor(w.player.unwrap()).unwrap().world_pos;
        (0..16).filter(|ty| spawn(&mut w, pos, 0, 0xF | ty << 4, 0).is_some()).collect()
    };
    // EnGo_IsActorSpawned: 9 is Biggoron, anywhere; 1 wants the Fire Temple.
    assert_eq!(live(TRAIL, false), [2, 3, 4, 9]);
    assert_eq!(live(CITY, false), [5, 6, 7, 9]);
    assert_eq!(live(CITY, true), [0, 9]);
    assert_eq!(live("ENTR_KOKIRI_FOREST_0", false), [9]);
}

#[test]
fn the_entrance_s_goron_wakes_talks_and_shuts_again() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, CITY, false, |_| {});
    let h = in_place_of(&mut w, en_go2::GORON_CITY_ENTRANCE, 0x5F, 0).expect("a live Goron");
    assert_eq!((go(&w, h).action, go(&w, h).draw_mode(), go(&w, h).actor.scale.x), (Action::CurledUp, DrawMode::Curled, 0.01));
    // Within 100 and in front: up, to frame 12, 30 frames there, then all the way.
    until(&mut w, h, 60.0, 5, "waking", |w| go(w, h).action == Action::WakeUp);
    assert_eq!(go(&w, h).draw_mode(), DrawMode::Skeleton);
    until(&mut w, h, 60.0, 60, "half up", |w| go(w, h).unk_212 == 30);
    assert_eq!((go(&w, h).skel.cur_frame, go(&w, h).skel.play_speed), (12.0, 0.0));
    assert_eq!(until(&mut w, h, 60.0, 60, "going on", |w| go(w, h).action == Action::Func80A405CC), 30);
    until(&mut w, h, 60.0, 100, "awake", |w| go(w, h).action == Action::BiggoronActionFunc);
    // 0x3014, INFTABLE_F0 as it closes; then 0x3015.
    offered(&mut w, h, 40.0);
    let first = talk(&mut w, BTN_A, &[], |_| false);
    assert_eq!(first[0], 0x3014);
    assert!(w.save.get_inf_table(en_go2::INFTABLE_F0));
    idle(&mut w, 2);
    offered(&mut w, h, 40.0);
    assert_eq!(talk(&mut w, BTN_A, &[], |_| false)[0], 0x3015);
    // Link gone: down, and a ring of 17 puffs as he shuts (EnGo_SpawnDust(.., 16, ..)).
    until(&mut w, h, 300.0, 300, "shut", |w| go(w, h).action == Action::CurledUp);
    assert_eq!(go(&w, h).effects.iter().filter(|e| e.type_ == 1).count(), 17);
    // 30 to 59 frames before he'll look again.
    assert!((29..60).contains(&go(&w, h).unk_210), "{}", go(&w, h).unk_210);
}

#[test]
fn the_rolling_goron_drops_a_bomb_at_his_path_s_end() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, TRAIL, false, |_| {});
    let path = w.setup_path_list()[1].clone();
    let end = path.point(path.count() - 1);
    // Path 1, the En_Go2's own.
    let h = in_place_of(&mut w, en_go2::GORON_DMT_ROLLING_SMALL, 0x31, 0).expect("a live Goron");
    assert_eq!((go(&w, h).draw_mode(), go(&w, h).actor.shape_y_offset), (DrawMode::Rolling, 1400.0));
    // Link within 1200 sets him off, at 3.
    until(&mut w, h, 300.0, 10, "rolling", |w| go(w, h).action == Action::StopRolling);
    idle(&mut w, 1);
    assert_eq!(go(&w, h).actor.speed_xz, 3.0);
    // On his last waypoint: back to 0, a bomb with no fuse, and he stops.
    let g = go_mut(&mut w, h);
    g.actor.world_pos = end;
    g.actor.prev_pos = end;
    g.unk_218 = path.count() as i16 - 1;
    w.place_player(end + Vec3::new(400.0, 0.0, 0.0), 0);
    idle(&mut w, 1);
    assert_eq!((go(&w, h).action, go(&w, h).unk_218, go(&w, h).actor.speed_xz), (Action::Func80A4008C, 0, 0.0));
    assert!(w.actors.all().into_iter().any(|b| w.actors.downcast::<EnBom>(b).is_some_and(|b| b.timer <= 0)), "the bomb");
    // His bounces done: shut, as the others, the offset gone.
    until(&mut w, h, 400.0, 200, "shut", |w| go(w, h).action == Action::CurledUp);
    assert_eq!(go(&w, h).actor.shape_y_offset, 0.0);
}

#[test]
fn link_the_goron_stops_and_gives_his_tunic() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, CITY, true, |s| s.set_inf_table(en_go2::INFTABLE_10B));
    let path = w.setup_path_list()[0].clone();
    // Path 0, switch flag 0x3E, round the first two of its points.
    let h = in_place_of(&mut w, en_go2::GORON_CITY_LINK, 0x3E00, 2).expect("a live Goron");
    let at = |w: &mut PlayState, i: usize| {
        let p = path.point(i);
        let g = go_mut(w, h);
        g.actor.world_pos = p;
        g.actor.prev_pos = p;
        g.actor.velocity = Vec3::ZERO;
        g.unk_218 = i as i16;
        idle(w, 1);
    };
    assert_eq!((go(&w, h).action, go(&w, h).actor.speed_xz), (Action::GoronLinkRolling, 3.0));
    at(&mut w, 1);
    assert_eq!((go(&w, h).unk_218, go(&w, h).action), (0, Action::GoronLinkRolling));
    // The switch: on past them, and he stops at the end: INFTABLE_109.
    w.flags.set_switch(0x3E);
    at(&mut w, 1);
    assert_eq!(go(&w, h).unk_218, 2);
    at(&mut w, path.count() - 1);
    assert_eq!((go(&w, h).unk_218, go(&w, h).action), (0, Action::Func80A4008C));
    assert!(w.save.get_inf_table(en_go2::INFTABLE_109));
    until(&mut w, h, 60.0, 400, "awake", |w| go(w, h).action == Action::BiggoronActionFunc);
    // 0x3032 (which goes on to 0x3033 itself), 0x3034's question; the Gorons (1), the dragon told of (INFTABLE_10B): 0x3036, and the tunic.
    // (He's 0.008: he's talked to within (20 + 30) * 0.8 = 40.)
    offered(&mut w, h, 35.0);
    let texts = talk(&mut w, BTN_A, &[1], |w| go(w, h).action == Action::GetItem);
    assert_eq!(texts, [0x3032, 0x3033, 0x3034, 0x3036]);
    for _ in 0..200 {
        idle(&mut w, 1);
        if w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id < 0x3000 {
            break;
        }
    }
    talk(&mut w, 0, &[], |_| false);
    assert!(w.save.check_owned_equip(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON));
}

#[test]
fn biggoron_gives_his_sword_after_three_days() {
    let Some(a) = assets() else { return };
    let sl = slot(oot_game::item::ITEM_POCKET_EGG);
    // The claim check (0x37), three days on.
    let mut w = enter(&a, "ENTR_LON_LON_RANCH_0", true, |s| {
        s.inventory.items[sl] = 0x37;
        s.bgs_day_count = 3;
    });
    // In the ranch's field: he appears anywhere.
    let h = spawn(&mut w, Vec3::new(0.0, 0.0, -1000.0), i16::MIN, 0x9F, 0).expect("a live Goron");
    assert_eq!(go(&w, h).actor.scale.x, 0.16);
    // EnGo_IsCameraModified: within the root of 16 * 100 * 100 * 4.8, 876.
    until(&mut w, h, 300.0, 200, "awake", |w| go(w, h).action == Action::BiggoronActionFunc);
    offered(&mut w, h, 300.0);
    let texts = talk(&mut w, BTN_A, &[], |w| go(w, h).action != Action::BiggoronActionFunc);
    assert_eq!(texts, [0x305E]);
    for _ in 0..200 {
        idle(&mut w, 1);
        if w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id < 0x3000 {
            break;
        }
    }
    talk(&mut w, 0, &[], |_| false);
    idle(&mut w, 2);
    assert!(w.save.bgs_flag);
}
