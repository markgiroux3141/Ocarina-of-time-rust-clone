//! GAME-15 milestones 1 and 2 against the C: the adult's Gorons (`z_en_go2.c`): Link the Goron in
//! Goron City, stopped, talking and giving the Goron Tunic; the Fire Temple's caged ones, freed and
//! walking out; Biggoron's trade for his sword.
//!
//! Blasts and switches are set as the game would set them; Link's put before each Goron. Expected
//! values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_CLEFT, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_go2::{self, Action, EnGo2};
use oot_game::actor_ctx::ActorHandle;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::AC_HIT;
use oot_game::item::{EQUIP_INV_TUNIC_GORON, EQUIP_TYPE_TUNIC, slot};
use oot_game::message::{MSGMODE_TEXT_AWAIT_INPUT, TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_DONE_HAS_NEXT, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Adult Link at `entrance` at 10:00 on `preset`, `edit` applied last, the sound log on.
fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    // The trail's and the city's intros seen.
    save.set_event_chk_inf(0xA1);
    save.set_event_chk_inf(0xA6);
    edit(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}

fn tick(w: &mut PlayState, prev: PadState, cur: PadState) {
    w.tick_with(scripted_input(prev, cur));
}
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        tick(w, PadState::default(), PadState::default());
    }
}
fn goron(w: &PlayState, ty: i16) -> ActorHandle {
    let v: Vec<ActorHandle> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnGo2>(h).is_some_and(|g| !g.actor.killed && en_go2::TYPE.get(g.actor.params) == ty)).collect();
    assert_eq!(v.len(), 1, "one Goron of type {ty:#x}");
    v[0]
}
fn go(w: &PlayState, h: ActorHandle) -> &EnGo2 {
    w.actors.downcast::<EnGo2>(h).expect("En_Go2")
}
fn go_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnGo2 {
    w.actors.downcast_mut::<EnGo2>(h).expect("En_Go2")
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

/// Link `d` in front of `h` (along its facing), facing it.
fn before(w: &mut PlayState, h: ActorHandle, d: f32) {
    let a = &go(w, h).actor;
    let (p, yaw) = (a.world_pos, a.shape_rot.y);
    let r = yaw as f32 * std::f32::consts::PI / 32768.0;
    let mut at = Vec3::new(p.x + d * r.sin(), p.y, p.z + d * r.cos());
    if d > 300.0 {
        // Biggoron, placed 3090 up, comes down to 2904, below the summit's edge, where Link
        // stands; his cylinder's 320 above him.
        at.y = w.col.entity_raycast_down(at.with_y(4500.0)).0;
    }
    w.place_player(at, yaw.wrapping_add(i16::MIN));
}

/// Until `f`, at most `max` frames, Link kept as he is.
fn until(w: &mut PlayState, max: usize, what: &str, mut f: impl FnMut(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        idle(w, 1);
    }
    panic!("never {what}");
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

/// Link before `h` at `d` until Player can talk to it.
fn offered(w: &mut PlayState, h: ActorHandle, d: f32) {
    for _ in 0..400 {
        before(w, h, d);
        idle(w, 1);
        if w.player().target_actor == Some(h) {
            return;
        }
    }
    panic!("the Goron never offered to talk ({:?})", go(w, h).action);
}

#[test]
fn link_the_goron_turns_back_from_link() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GORON_CITY_0", "forest-medallion", |s| s.set_inf_table(en_go2::INFTABLE_10C));
    until(&mut w, 20, "in", |w| w.actors.all().iter().any(|&h| w.actors.downcast::<EnGo2>(h).is_some()));
    let h = goron(&w, en_go2::GORON_CITY_LINK);
    // EnGo2_Init: INFTABLE_10C cleared; EnGo2_SetupRolling: 3.6 (no INFTABLE_11E) × 2; his turning
    // waypoint 10 (rot.z).
    assert!(!w.save.get_inf_table(en_go2::INFTABLE_10C));
    let g = go(&w, h);
    assert_eq!((g.action, g.actor.speed_xz, g.unk_216, g.is_awake), (Action::ContinueRolling, 7.200_000_3, 10, true));
    until(&mut w, 20, "rolling", |w| go(w, h).action == Action::SlowRolling);
    // Rolling, with Link before him: EnGo2_IsGoronLinkReversing on the ground.
    let mut n = 0;
    while go(&w, h).action != Action::ReverseRolling {
        before(&mut w, h, 150.0);
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200);
    }
    let (waypoint, yaw) = (go(&w, h).waypoint, go(&w, h).actor.world_rot.y);
    assert!(waypoint < 10);
    w.place_player(Vec3::new(0.0, 0.0, 0.0), 0);
    until(&mut w, 40, "turned", |w| go(w, h).action == Action::ContinueRolling);
    let g = go(&w, h);
    assert_eq!((g.reverse, g.actor.world_rot.y), (1, yaw ^ i16::MIN));
    // One waypoint back: 0 goes to count - 2.
    let last = w.setup_path_list()[0].count() as i8 - 2;
    assert_eq!(g.waypoint, if waypoint == 0 { last } else { waypoint - 1 });
}

#[test]
fn link_the_goron_gives_the_goron_tunic() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GORON_CITY_0", "forest-medallion", |_| {});
    assert!(!w.save.check_owned_equip(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON));
    until(&mut w, 20, "in", |w| w.actors.all().iter().any(|&h| w.actors.downcast::<EnGo2>(h).is_some()));
    let h = goron(&w, en_go2::GORON_CITY_LINK);
    until(&mut w, 20, "rolling", |w| go(w, h).action == Action::SlowRolling);
    // The blast's AC_HIT: he settles, and 0x3031 holds Link.
    go_mut(&mut w, h).collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    assert_eq!(go(&w, h).action, Action::GroundRolling);
    until(&mut w, 200, "stopped", |w| go(w, h).action == Action::GoronLinkStopRolling);
    until(&mut w, 5, "speaking", |w| w.message_state() != TEXT_STATE_NONE);
    let link = w.player.unwrap();
    assert!(w.actors.actor(link).unwrap().freeze_timer > 0);
    assert_eq!(talk(&mut w, 0, &[], |_| false), [0x3031]);
    assert!(w.save.get_inf_table(en_go2::INFTABLE_10C));
    // Curled up, then woken by Link: 0x3032, asked of the dragon (0x3035: INFTABLE_10B), then of the
    // Gorons (0x3036); 0x3032 and 0x3035 go on to 0x3033 themselves.
    offered(&mut w, h, 45.0);
    let (mut told, mut cried) = (false, false);
    let texts = talk(&mut w, BTN_A, &[0, 1], |w| {
        told |= go(w, h).skel.is(en_go2::ANIM_000D5C);
        cried |= go(w, h).skel.is(en_go2::ANIM_000750);
        false
    });
    assert_eq!(texts, [0x3032, 0x3033, 0x3034, 0x3035, 0x3033, 0x3034, 0x3036]);
    assert!(w.save.get_inf_table(en_go2::INFTABLE_10B) && told && cried);
    assert!(sfx(&w, en_go2::NA_SE_EN_GOLON_CRY) > 0);
    // EnGo2_SetupGetItem (GI_TUNIC_GORON), its text read: INFTABLE_109.
    until(&mut w, 100, "given", |w| w.message_state() != TEXT_STATE_NONE);
    talk(&mut w, 0, &[], |_| false);
    idle(&mut w, 2);
    assert!(w.save.check_owned_equip(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON) && w.save.get_inf_table(en_go2::INFTABLE_109));
    // Then the way into the temple, once at length: 0x3037 goes on to 0x3038.
    offered(&mut w, h, 45.0);
    assert_eq!(talk(&mut w, BTN_A, &[], |_| false), [0x3037, 0x3038]);

    // From then on he sits at his path's end.
    let mut w = enter(&a, "ENTR_GORON_CITY_0", "fire-temple", |s| s.set_inf_table(en_go2::INFTABLE_109));
    until(&mut w, 20, "in", |w| w.actors.all().iter().any(|&h| w.actors.downcast::<EnGo2>(h).is_some()));
    let g = go(&w, goron(&w, en_go2::GORON_CITY_LINK));
    let path = &w.setup_path_list()[0];
    assert_eq!((g.actor.home_pos, g.action), (path.point(path.count() - 1), Action::Func80A46B40));
}

/// Adult Link in the Fire Temple's `room`, at `link`, its actors in.
fn temple(a: &Arc<GameAssets>, room: i8, link: Vec3) -> PlayState {
    let mut w = enter(a, "ENTR_FIRE_TEMPLE_0", "fire-temple", |_| {});
    w.place_player(link, 0);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.place_player(link, 0);
    w.room_change_done();
    for _ in 0..3 {
        w.place_player(link, 0);
        idle(&mut w, 1);
    }
    w
}

#[test]
fn a_caged_goron_is_freed_and_walks_out() {
    let Some(a) = assets() else { return };
    // Room 20's 0x0543: switch 1, path 10, facing -x.
    let at = Vec3::new(1879.0, 100.0, -1883.0);
    let mut w = temple(&a, 20, at + Vec3::new(-60.0, 0.0, 0.0));
    let h = goron(&w, en_go2::GORON_FIRE_GENERIC);
    // Awake to talk, curled and shaking a unit to and fro: 0x3051.
    assert_eq!((go(&w, h).action, go(&w, h).is_awake), (Action::CurledUp, true));
    let x = go(&w, h).actor.world_pos.x;
    idle(&mut w, 1);
    assert_eq!((go(&w, h).actor.world_pos.x - x).abs(), 1.0);
    offered(&mut w, h, 50.0);
    assert_eq!(talk(&mut w, BTN_A, &[], |_| false), [0x3051]);
    idle(&mut w, 2);
    // His switch: up. Spoken to: 0x3071, then his secret.
    w.flags.set_switch(1);
    until(&mut w, 100, "up", |w| go(w, h).unk_211);
    offered(&mut w, h, 50.0);
    let texts = talk(&mut w, BTN_A, &[], |w| w.actors.downcast::<EnGo2>(h).is_some_and(|g| g.goron_state == 2));
    assert_eq!(texts, [0x3071, 0x3070]);
    // Set out: his own camera, Link held 30 behind him.
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    let g = go(&w, h);
    assert_eq!((g.actor.speed_xz, g.actor.gravity, g.waypoint), (2.0, 0.0, 1));
    let start = g.actor.world_pos;
    let link = w.actors.actor(w.player.unwrap()).unwrap().world_pos;
    assert!(((link - start).with_y(0.0).length() - 30.0).abs() < 1.0, "{link} {start}");
    // 59 frames at 2 (3 a frame at 20 frames a second: UPDATE_SCALE 1.5), then switch 1's iron door: 10 frames in it opens, 45 and it shuts, and he's
    // gone, Link's camera back.
    until(&mut w, 70, "at the door", |w| go(w, h).goron_state == 3);
    let walked = (go(&w, h).actor.world_pos - start).with_y(0.0).length();
    assert!((walked - 177.0).abs() < 0.5, "{walked}");
    let n = until(&mut w, 60, "out", |w| w.actors.downcast::<EnGo2>(h).is_none_or(|g| g.actor.killed));
    assert_eq!(n, 45);
    assert_eq!((sfx(&w, en_go2::NA_SE_EV_IRON_DOOR_OPEN), sfx(&w, en_go2::NA_SE_EV_IRON_DOOR_CLOSE)), (1, 1));
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
}

/// Adult Link by Biggoron with `trade` in the adult's trade slot, on C-Left, `days` gone by.
fn summit(a: &Arc<GameAssets>, trade: u8, days: i32) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_DEATH_MOUNTAIN_TRAIL_0", "forest-medallion", |s| {
        let sl = slot(oot_game::item::ITEM_POCKET_EGG);
        s.inventory.items[sl] = trade;
        s.equips.button_items[1] = trade;
        s.equips.c_button_slots[0] = sl as u8;
        s.bgs_day_count = days;
    });
    w.place_player(Vec3::new(820.0, 3090.0, -3600.0), 0);
    until(&mut w, 40, "in", |w| w.actors.all().iter().any(|&h| w.actors.downcast::<EnGo2>(h).is_some_and(|g| en_go2::TYPE.get(g.actor.params) == en_go2::GORON_DMT_BIGGORON)));
    let h = goron(&w, en_go2::GORON_DMT_BIGGORON);
    // Curled till his cylinder's touched, and then up at half speed, with one-point 4200.
    assert_eq!((go(&w, h).action, go(&w, h).is_awake), (Action::CurledUp, false));
    offered(&mut w, h, 600.0);
    assert!(go(&w, h).is_awake);
    (w, h)
}

/// The item offered and its text read.
fn taken(w: &mut PlayState) {
    // The Goron's own box (0x30..) closes first.
    until(w, 200, "given", |w| w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id < 0x3000);
    talk(w, 0, &[], |_| false);
    idle(w, 2);
}

#[test]
fn biggoron_mends_his_sword() {
    let Some(a) = assets() else { return };
    let trade = |w: &PlayState| w.save.inventory.items[slot(oot_game::item::ITEM_POCKET_EGG)];
    // The broken sword (ITEM_BROKEN_GORONS_SWORD 0x33) shown: 0x3054, which goes on to 0x3055's choice, no: 0x3056; then yes: the
    // prescription (0x34).
    let (mut w, h) = summit(&a, 0x33, 0);
    assert_eq!(go(&w, h).eye_mouth_tex_state, 1);
    assert_eq!(talk(&mut w, BTN_CLEFT, &[1], |_| false), [0x3054, 0x3055, 0x3056]);
    idle(&mut w, 2);
    offered(&mut w, h, 600.0);
    talk(&mut w, BTN_CLEFT, &[0], |w| go(w, h).action == Action::SetupGetItem);
    taken(&mut w);
    assert_eq!(trade(&w), 0x34);
    // Spoken to with nothing shown: he waits.
    offered(&mut w, h, 600.0);
    assert_eq!(talk(&mut w, BTN_A, &[], |_| false), [0x3058]);

    // The eye drops (0x36): 0x3059, the drops in, 0x305A (on to 0x305C), and the claim check (0x37), the days
    // counted from there.
    let (mut w, h) = summit(&a, 0x36, 9);
    let texts = talk(&mut w, BTN_CLEFT, &[], |w| go(w, h).action == Action::BiggoronEyedrops);
    assert_eq!(texts, [0x3059]);
    idle(&mut w, 1);
    assert_eq!((go(&w, h).goron_state, go(&w, h).eye_mouth_tex_state), (1, 2));
    until(&mut w, 400, "relieved", |w| go(w, h).goron_state == 2);
    assert_eq!(go(&w, h).eye_mouth_tex_state, 3);
    talk(&mut w, 0, &[], |w| go(w, h).action == Action::SetupGetItem);
    taken(&mut w);
    assert_eq!((trade(&w), w.save.bgs_day_count), (0x37, 0));

    // The claim check: two days on, not yet; three days on, shown, his sword.
    let (mut w, _) = summit(&a, 0x37, 2);
    assert_eq!(talk(&mut w, BTN_CLEFT, &[], |_| false), [0x305D]);
    let (mut w, h) = summit(&a, 0x37, 3);
    assert_eq!(talk(&mut w, BTN_A, &[], |_| false), [0x3002]);
    offered(&mut w, h, 600.0);
    let texts = talk(&mut w, BTN_CLEFT, &[], |w| go(w, h).action == Action::SetupGetItem);
    assert_eq!(texts, [0x305E]);
    taken(&mut w);
    assert!(w.save.bgs_flag);
}
