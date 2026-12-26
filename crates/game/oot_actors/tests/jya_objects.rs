//! GAME-18 against the C: the Spirit Temple's set pieces (`ovl_Bg_Jya_*`, `ovl_Mir_Ray`,
//! `ovl_Obj_Lightswitch`), as the original places them (`ootx scene-info --scene jyasinzou`).
//!
//! Link enters at `ENTR_SPIRIT_TEMPLE_0` on a `spirit-child` or a `spirit-mirror` save and the room
//! changes to the one tested. Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with
//! the switches and hits set for it: nothing is walked or fought. Expected values are worked out from
//! the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::bg_jya_1flift::{self as flift, BgJya1flift};
use oot_actors::bg_jya_amishutter::{self as shutter, BgJyaAmishutter};
use oot_actors::bg_jya_bigmirror::{self as bigmirror, BgJyaBigmirror, COBRA_SPAWN_DATA};
use oot_actors::bg_jya_block::BgJyaBlock;
use oot_actors::bg_jya_bombchuiwa::{self as chuiwa, BgJyaBombchuiwa};
use oot_actors::bg_jya_bombiwa::BgJyaBombiwa;
use oot_actors::bg_jya_cobra::{self as cobra, BgJyaCobra};
use oot_actors::bg_jya_goroiwa::{self as goroiwa, BgJyaGoroiwa};
use oot_actors::bg_jya_haheniron::BgJyaHaheniron;
use oot_actors::bg_jya_ironobj::BgJyaIronobj;
use oot_actors::bg_jya_kanaami::{self as kanaami, BgJyaKanaami};
use oot_actors::bg_jya_lift::{self as lift, BgJyaLift};
use oot_actors::bg_jya_megami::{self as megami, BgJyaMegami};
use oot_actors::bg_jya_zurerukabe::{self as wall, BgJyaZurerukabe};
use oot_actors::en_anubice::{self as anubis, EnAnubice};
use oot_actors::en_anubice_fire::{self as anubis_fire, ACTOR_EN_ANUBICE_FIRE, EnAnubiceFire};
use oot_actors::en_anubice_tag::EnAnubiceTag;
use oot_actors::bg_hidan_curtain::BgHidanCurtain;
use oot_actors::PlayExt;
use oot_actors::en_ik::EnIk;
use oot_actors::mir_ray::{MirRay, check_in_frustum};
use oot_actors::obj_lightswitch::{self as sun, ObjLightswitch};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at the temple's front on a `preset` save, the switches `flags` set, put at `link` in room
/// `room`.
fn enter(a: &Arc<GameAssets>, preset: &str, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_SPIRIT_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, preset != "spirit-child", oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    for &f in flags {
        w.flags.set_switch(f);
    }
    link_at(&mut w, link);
    if w.room_ctx.cur.num != room {
        assert!(w.room_request(room));
        idle(&mut w, 1);
        link_at(&mut w, link);
        w.room_change_done();
    }
    assert_eq!(w.room_ctx.cur.num, room);
    // The room's objects in, then its actors.
    for _ in 0..3 {
        link_at(&mut w, link);
        idle(&mut w, 1);
    }
    w
}
fn child(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    enter(a, "spirit-child", room, flags, link)
}
fn adult(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    enter(a, "spirit-mirror", room, flags, link)
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
/// The one placed at `x`, `z` (its init may move it, or its home, in y).
fn at<T: ActorImpl + 'static>(w: &PlayState, x: f32, z: f32) -> ActorHandle {
    all::<T>(w).into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| (a.home_pos.x, a.home_pos.z) == (x, z))).unwrap_or_else(|| panic!("nothing at {x}, {z}"))
}
fn get<T: ActorImpl + 'static>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect("its type")
}
fn get_mut<T: ActorImpl + 'static>(w: &mut PlayState, h: ActorHandle) -> &mut T {
    w.actors.downcast_mut::<T>(h).expect("its type")
}
fn pos(w: &PlayState, h: ActorHandle) -> Vec3 {
    w.actors.actor(h).unwrap().world_pos
}
fn killed(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}
/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}
fn updates(w: &mut PlayState, h: ActorHandle, n: usize) {
    for _ in 0..n {
        update(w, h);
    }
}
/// Link past his entrance, out of a cutscene's hands (`Player_InCsMode`), kept at `link`.
fn in_hand(w: &mut PlayState, link: Vec3) {
    let mut n = 0;
    while w.player_in_cs_mode() {
        link_at(w, link);
        idle(w, 1);
        n += 1;
        assert!(n < 200, "Link's still in a cutscene");
    }
}
fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}
/// What's drawn: how many in the opaque list, and in the translucent one.
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa.len(), out.xlu.len())
}
/// The one-point cutscene running over the main camera.
fn onepoint(w: &PlayState) -> Option<i16> {
    (1..4).filter_map(|i| w.camera(i)).map(|c| c.cs_id).find(|&i| i != 0)
}
fn near(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() < by, "{a} is not {b}");
}

/// The great hall's floor.
const HALL: Vec3 = Vec3::new(60.0, 973.0, -900.0);

#[test]
fn the_first_floor_s_lift() {
    let Some(a) = assets() else { return };
    let front = Vec3::new(0.0, 0.0, 400.0);
    // sFinalPositions: 443 up, -50 down. Switch 0x0B off: up, waiting for it.
    let mut w = adult(&a, 0, &[], front);
    let h = at::<BgJya1flift>(&w, 0.0, -61.0);
    updates(&mut w, h, 30);
    assert_eq!((get::<BgJya1flift>(&w, h).action, pos(&w, h).y), (flift::Action::WaitForSwitch, 443.0));
    w.flags.set_switch(0x0B);
    update(&mut w, h);
    assert_eq!((get::<BgJya1flift>(&w, h).action, get::<BgJya1flift>(&w, h).is_moving_down), (flift::Action::Move, true));
    // Its speed grows by 0.4, but at least 1 a frame: 1, 1, 1.2.
    updates(&mut w, h, 3);
    near(pos(&w, h).y, 443.0 - 3.2, 0.001);
    let mut n = 3;
    while get::<BgJya1flift>(&w, h).action == flift::Action::Move {
        update(&mut w, h);
        n += 1;
        assert!(n < 200);
    }
    assert_eq!(pos(&w, h).y, -50.0);
    // Then 21 frames' rest and up again.
    updates(&mut w, h, 20);
    assert_eq!(get::<BgJya1flift>(&w, h).action, flift::Action::DelayMove);
    update(&mut w, h);
    let o = get::<BgJya1flift>(&w, h);
    assert_eq!((o.action, o.is_moving_down), (flift::Action::Move, false));

    // A child finds it up, the switch on or not.
    let w = child(&a, 0, &[0x0B], front);
    let h = at::<BgJya1flift>(&w, 0.0, -61.0);
    assert_eq!((get::<BgJya1flift>(&w, h).action, pos(&w, h).y), (flift::Action::DoNothing, 443.0));
}

#[test]
fn the_hall_s_lift_comes_down_once() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 25, &[], Vec3::new(60.0, 1613.0, -800.0));
    let h = at::<BgJyaLift>(&w, 60.0, -1090.0);
    updates(&mut w, h, 40);
    assert_eq!(pos(&w, h).y, 1613.0);
    w.flags.set_switch(0x17);
    updates(&mut w, h, 19);
    assert_eq!((get::<BgJyaLift>(&w, h).action, onepoint(&w)), (Some(lift::Action::DelayMove), None));
    update(&mut w, h);
    assert_eq!((get::<BgJyaLift>(&w, h).action, onepoint(&w)), (Some(lift::Action::Move), Some(3430)));
    let mut n = 0;
    while get::<BgJyaLift>(&w, h).action.is_some() {
        update(&mut w, h);
        n += 1;
        assert!(n < 600, "the lift never lands: {}", pos(&w, h));
    }
    assert_eq!(pos(&w, h).y, 973.0);
    // With the switch set at init it's down, and there's but the one of it.
    let w = adult(&a, 5, &[0x17], HALL);
    assert_eq!(all::<BgJyaLift>(&w).len(), 1);
    assert_eq!(pos(&w, all::<BgJyaLift>(&w)[0]).y, 973.0);
}

#[test]
fn the_statue_s_shutter_lifts_for_who_s_near() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 5, &[0x17], HALL);
    let h = at::<BgJyaAmishutter>(&w, 60.0, -1534.0);
    let near_by = |w: &mut PlayState, xz: f32, y: f32| {
        let a = w.actors.actor_mut(h).unwrap();
        (a.xz_dist_to_player, a.y_dist_to_player) = (xz, y);
        update(w, h);
        get::<BgJyaAmishutter>(w, h).action
    };
    assert_eq!(near_by(&mut w, 60.0, 0.0), shutter::Action::WaitForPlayer);
    assert_eq!(near_by(&mut w, 59.0, 30.0), shutter::Action::WaitForPlayer);
    assert_eq!(near_by(&mut w, 59.0, 0.0), shutter::Action::Up);
    // 100 up at 3 a frame.
    updates(&mut w, h, 33);
    assert_eq!((get::<BgJyaAmishutter>(&w, h).action, pos(&w, h).y), (shutter::Action::Up, 1057.0 + 99.0));
    update(&mut w, h);
    assert_eq!((get::<BgJyaAmishutter>(&w, h).action, pos(&w, h).y), (shutter::Action::WaitAway, 1157.0));
    assert_eq!(near_by(&mut w, 300.0, 0.0), shutter::Action::WaitAway);
    assert_eq!(near_by(&mut w, 301.0, 0.0), shutter::Action::Down);
    updates(&mut w, h, 34);
    assert_eq!((get::<BgJyaAmishutter>(&w, h).action, pos(&w, h).y), (shutter::Action::WaitForPlayer, 1057.0));
}

#[test]
fn a_wire_mesh_falls_flat() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-591.0, 30.0, -900.0);
    let mut w = child(&a, 2, &[], link);
    let h = at::<BgJyaKanaami>(&w, -591.0, -1053.0);
    w.flags.set_switch(5);
    // Ten frames' wait; the one-point for the mesh past x -1000 only.
    updates(&mut w, h, 9);
    assert_eq!((get::<BgJyaKanaami>(&w, h).action, onepoint(&w)), (Some(kanaami::Action::Wait), Some(3450)));
    update(&mut w, h);
    // Its speed grows by 0x20, and Math_ScaledStepToS goes half as much again: 0x30 * n (n + 1) / 2
    // to 0x4000, n = 26.
    updates(&mut w, h, 25);
    let o = get::<BgJyaKanaami>(&w, h);
    assert_eq!((o.action, o.actor.shape_rot.x), (Some(kanaami::Action::Fall), 0x30 * 25 * 26 / 2));
    update(&mut w, h);
    let o = get::<BgJyaKanaami>(&w, h);
    assert_eq!((o.action, o.actor.shape_rot.x), (None, 0x4000));
    // Down at once with its switch set before.
    let w = child(&a, 2, &[5], link);
    let h = at::<BgJyaKanaami>(&w, -591.0, -1053.0);
    assert_eq!(w.actors.actor(h).unwrap().shape_rot.x, 0x4000);
}

#[test]
fn the_sliding_walls() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 23, &[], Vec3::new(680.0, 843.0, 200.0));
    let rows = all::<BgJyaZurerukabe>(&w);
    assert_eq!(rows.len(), 4);
    for h in rows {
        let row = get::<BgJyaZurerukabe>(&w, h).unk_168;
        assert_eq!(pos(&w, h).y, [943.0, 1043.0, 1243.0, 1343.0][row]);
        let o = get_mut::<BgJyaZurerukabe>(&mut w, h);
        (o.action, o.unk_16a, o.unk_16c, o.unk_16e) = (wall::Action::Rest, 1, 0, [-1, 1, -1, 1][row]);
        o.actor.world_pos.x = 680.0;
        // 75 to a side, four times one way and then the other: at 8 a frame, or 10.
        update(&mut w, h);
        let (speed, period, way) = ([8.0, 8.0, 10.0, 10.0][row], [48, 48, 36, 36][row], [-1.0, 1.0, -1.0, 1.0][row]);
        assert_eq!((get::<BgJyaZurerukabe>(&w, h).action, get::<BgJyaZurerukabe>(&w, h).unk_16a), (wall::Action::Slide, period));
        update(&mut w, h);
        assert_eq!(pos(&w, h).x, 680.0 + way * speed);
        assert_eq!(w.overlay_static::<wall::Statics>(wall::ACTOR_BG_JYA_ZURERUKABE).speeds[row], speed * way);
        let mut ends = Vec::new();
        for _ in 0..12 {
            while get::<BgJyaZurerukabe>(&w, h).action == wall::Action::Slide {
                update(&mut w, h);
            }
            ends.push((pos(&w, h).x - 680.0) * way / 75.0);
            while get::<BgJyaZurerukabe>(&w, h).action == wall::Action::Rest {
                update(&mut w, h);
            }
        }
        assert_eq!(ends, [1.0, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0, 0.0, -1.0, -2.0, -3.0, -4.0]);
    }
}

#[test]
fn the_pushed_blocks_are_the_child_s() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(340.0, 413.0, -200.0);
    // Where an adult left the push block, a child finds this one: switches 9 and 0x0C.
    let w = child(&a, 6, &[9], link);
    let blocks = all::<BgJyaBlock>(&w);
    assert_eq!(blocks.len(), 1);
    assert_eq!((pos(&w, blocks[0]), drawn(&w, blocks[0])), (Vec3::new(340.0, 413.0, -461.0), (1, 0)));
    assert_eq!(all::<BgJyaBlock>(&adult(&a, 6, &[9], link)).len(), 0);
}

#[test]
fn a_boulder_in_its_trough() {
    let Some(a) = assets() else { return };
    // BgJyaGoroiwa_Move's trough: -129.5 along the middle 206, up 35/92 to each side.
    assert_eq!(goroiwa::trough_y(1569.0), -129.5);
    near(goroiwa::trough_y(1393.0), (35.0 / 92.0) * 73.0 - 129.5, 0.001);
    let mut w = adult(&a, 13, &[], Vec3::new(1569.0, -130.0, -600.0));
    in_hand(&mut w, Vec3::new(1569.0, -130.0, -600.0));
    let rocks = all::<BgJyaGoroiwa>(&w);
    assert_eq!(rocks.len(), 3);
    let h = rocks[0];
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for _ in 0..300 {
        update(&mut w, h);
        let p = pos(&w, h);
        assert_eq!(p.y, goroiwa::trough_y(p.x));
        (lo, hi) = (lo.min(p.x), hi.max(p.x));
    }
    // Turned back past 1393 and 1745, under a frame's 9 beyond.
    assert!(lo < 1393.0 && lo > 1384.0 && hi > 1745.0 && hi < 1754.0, "{lo} to {hi}");
    // It has hit Link: half as fast, it bounces off him and waits 61 frames.
    get_mut::<BgJyaGoroiwa>(&mut w, h).collider.base.at_flags |= oot_game::collision_check::AT_HIT;
    update(&mut w, h);
    let o = get::<BgJyaGoroiwa>(&w, h);
    assert_eq!((o.has_hit, o.speed_factor, o.y_offset_speed), (true, 0.5, 8.5));
    // 85 + 70 + 55 ... under 0 after 12 more: 10 * (10 n - 1.5 n (n + 1) / 2) < 0, n = 13.
    updates(&mut w, h, 11);
    assert_eq!(get::<BgJyaGoroiwa>(&w, h).action, goroiwa::Action::Move);
    update(&mut w, h);
    assert_eq!(get::<BgJyaGoroiwa>(&w, h).action, goroiwa::Action::Wait);
    updates(&mut w, h, 60);
    assert_eq!(get::<BgJyaGoroiwa>(&w, h).action, goroiwa::Action::Wait);
    update(&mut w, h);
    let o = get::<BgJyaGoroiwa>(&w, h);
    assert_eq!((o.action, o.speed_factor), (goroiwa::Action::Move, 0.1));
}

#[test]
fn the_rock_over_the_sun_lets_a_beam_in() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-1000.0, 480.0, -500.0);
    let mut w = child(&a, 4, &[], link);
    let h = at::<BgJyaBombchuiwa>(&w, -1160.0, -880.0);
    assert_eq!((drawn(&w, h), all::<MirRay>(&w).len()), ((1, 1), 0));
    get_mut::<BgJyaBombchuiwa>(&mut w, h).collider.base.ac_flags |= AC_HIT;
    updates(&mut w, h, 10);
    assert_eq!((get::<BgJyaBombchuiwa>(&w, h).action, onepoint(&w)), (Some(chuiwa::Action::WaitForExplosion), Some(3410)));
    update(&mut w, h);
    assert_eq!((get::<BgJyaBombchuiwa>(&w, h).action, drawn(&w, h)), (Some(chuiwa::Action::LightGrows), (0, 2)));
    // From 0.3 to 1 at 0.028 a frame: 25 or, the sum a hair short, 26.
    updates(&mut w, h, 24);
    assert_eq!(all::<MirRay>(&w).len(), 0);
    updates(&mut w, h, 2);
    assert_eq!((get::<BgJyaBombchuiwa>(&w, h).action, all::<MirRay>(&w).len()), (None, 1));
    // The beam's own sphere, at its end, is on the sun: it wakes.
    let s = at::<ObjLightswitch>(&w, -921.0, -889.0);
    for _ in 0..3 {
        link_at(&mut w, link);
        idle(&mut w, 1);
    }
    assert!(w.flags.get_switch(0x23));
    assert_eq!(get::<ObjLightswitch>(&w, s).action, sun::Action::TurnOn);
}

#[test]
fn a_boulder_before_the_cobra_breaks() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 26, &[], Vec3::new(-300.0, 1743.0, 0.0));
    let h = at::<BgJyaBombiwa>(&w, -300.0, -310.0);
    assert_eq!(drawn(&w, h), (1, 0));
    get_mut::<BgJyaBombiwa>(&mut w, h).collider.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    assert!(killed(&w, h) && w.flags.get_switch(0x29));
}

#[test]
fn the_goddess_s_face_crumbles_in_the_light() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 5, &[0x17], HALL);
    let h = at::<BgJyaMegami>(&w, 60.0, -1437.0);
    assert_eq!(drawn(&w, h), (1, 0));
    let light = |w: &mut PlayState, n: usize| {
        for _ in 0..n {
            get_mut::<BgJyaMegami>(w, h).collider.base.ac_flags |= AC_HIT;
            update(w, h);
        }
        get::<BgJyaMegami>(w, h).crumble_index
    };
    // A step at 8, 16, 24 and 32 frames of it; it heals out of it.
    assert_eq!((light(&mut w, 7), light(&mut w, 1), light(&mut w, 16), light(&mut w, 8)), (0, 1, 3, 4));
    updates(&mut w, h, 1);
    assert_eq!(get::<BgJyaMegami>(&w, h).crumble_index, 3);
    light(&mut w, 9);
    assert_eq!((get::<BgJyaMegami>(&w, h).light_timer, get::<BgJyaMegami>(&w, h).action), (40, megami::Action::DetectLight));
    light(&mut w, 1);
    assert_eq!((get::<BgJyaMegami>(&w, h).action, w.flags.get_switch(4), onepoint(&w)), (megami::Action::Explode, true, Some(3440)));
    assert_eq!(drawn(&w, h), (13, 0));
    // The lowest piece goes first, past 20 frames.
    updates(&mut w, h, 20);
    let home = pos(&w, h);
    assert!(get::<BgJyaMegami>(&w, h).pieces.iter().all(|p| p.pos == home));
    update(&mut w, h);
    let fallen: Vec<usize> = (0..13).filter(|&i| get::<BgJyaMegami>(&w, h).pieces[i].pos != home).collect();
    assert_eq!(fallen, [12]);
    updates(&mut w, h, 78);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
}

#[test]
fn the_goddess_s_face_keeps_in_the_dark() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 5, &[0x17], HALL);
    let h = at::<BgJyaMegami>(&w, 60.0, -1437.0);
    for i in 0..150 {
        idle(&mut w, 1);
        let o = get::<BgJyaMegami>(&w, h);
        if o.light_timer > 0 { eprintln!("{i}: {} by {:?} {:?}", o.light_timer, o.collider.base.ac.map(|h| w.actors.actor(h).map(|a| (a.id, a.params, a.world_pos))), w.actors.all().iter().map(|&h| w.actors.actor(h).unwrap().id).collect::<Vec<_>>()); }
        assert_eq!(o.light_timer, 0, "frame {i}");
    }
}

#[test]
fn the_great_mirror_s_puzzle() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-200.0, 1743.0, -100.0);
    let mut w = adult(&a, 26, &[], link);
    let m = all::<BgJyaBigmirror>(&w);
    assert_eq!(m.len(), 1);
    let m = m[0];
    // The beams' object is looked for on one frame and used on the next.
    updates(&mut w, m, 2);
    // In the top rooms, two cobras and a beam for each.
    let cobras = all::<BgJyaCobra>(&w);
    assert_eq!(cobras.len(), 2);
    assert_eq!(get::<BgJyaBigmirror>(&w, m).light_beams.map(|b| b.is_some()), [false, true, true]);
    assert_eq!(get::<BgJyaBigmirror>(&w, m).puzzle_flags, bigmirror::IN_2ND_TOP_ROOM, "nothing solved, the boulder whole");
    assert_eq!(drawn(&w, m), (0, 0));
    // The first turned to the second: its light goes on once the boulder's gone, and the second's
    // comes on with it.
    let of = |w: &PlayState, i: usize| get::<BgJyaBigmirror>(w, m).cobra_info[i].cobra.expect("a cobra");
    let (one, two) = (of(&w, 0), of(&w, 1));
    updates(&mut w, two, 25);
    assert_eq!((get::<BgJyaCobra>(&w, one).unk_18c, get::<BgJyaCobra>(&w, two).unk_18c), (1.0, 0.0));
    let turn = |w: &mut PlayState, i: usize, h: ActorHandle| {
        let a = w.actors.actor_mut(h).unwrap();
        (a.shape_rot.y, a.world_rot.y) = (COBRA_SPAWN_DATA[i].2, COBRA_SPAWN_DATA[i].2);
    };
    turn(&mut w, 0, one);
    updates(&mut w, one, 30);
    assert_eq!(get::<BgJyaCobra>(&w, one).unk_190, 0.1, "the boulder's in the way");
    w.flags.set_switch(0x29);
    update(&mut w, m);
    updates(&mut w, one, 30);
    updates(&mut w, two, 1);
    near(get::<BgJyaCobra>(&w, one).unk_190, 0.34, 0.0001);
    assert_eq!(get::<BgJyaCobra>(&w, two).unk_18c, 1.0);
    turn(&mut w, 1, two);
    updates(&mut w, two, 30);
    near(get::<BgJyaCobra>(&w, two).unk_190, 0.34, 0.0001);
    // Solved: the beam down through the hall is drawn, and seen in the statue's room.
    update(&mut w, m);
    assert!(drawn(&w, m).1 >= 1);
}

#[test]
fn a_cobra_turns_an_eighth() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(1300.0, 480.0, -600.0);
    let mut w = adult(&a, 15, &[], link);
    let h = at::<BgJyaCobra>(&w, 1100.0, -842.0);
    let from = w.actors.actor(h).unwrap().shape_rot.y;
    let bg = get::<BgJyaCobra>(&w, h).bg;
    // Its beam: a Mir_Ray of its own.
    assert!(w.actors.actor(h).unwrap().child.is_some());
    // Fifteen frames' push.
    for i in 0..15 {
        assert_eq!(get::<BgJyaCobra>(&w, h).action, cobra::Action::Wait, "{i}");
        w.col.dyna.set_unk_150(bg, 1.0);
        update(&mut w, h);
    }
    assert_eq!(get::<BgJyaCobra>(&w, h).action, cobra::Action::Turn);
    let way = get::<BgJyaCobra>(&w, h).unk_16a;
    let mut n = 0;
    while get::<BgJyaCobra>(&w, h).action == cobra::Action::Turn {
        update(&mut w, h);
        n += 1;
        assert!(n < 300);
    }
    assert_eq!(w.actors.actor(h).unwrap().shape_rot.y, from.wrapping_add(way * 0x2000));
    // Its shadow turns with it: one of sixteen views, from the side.
    assert!(cobra::shadow_from_side(0, 0)[..] != cobra::shadow_from_side(0, 0x4000)[..]);
}

#[test]
fn a_beam_s_cone() {
    // func_80B8CCC0's cone along z, 10 across at its source and 30 at 100.
    let (s, e) = (Vec3::ZERO, Vec3::new(0.0, 0.0, 100.0));
    assert!(check_in_frustum(s, e, Vec3::new(19.0, 0.0, 50.0), 10, 30));
    assert!(!check_in_frustum(s, e, Vec3::new(21.0, 0.0, 50.0), 10, 30));
    assert!(!check_in_frustum(s, e, Vec3::new(0.0, 0.0, 101.0), 10, 30));
    assert!(!check_in_frustum(s, e, Vec3::new(0.0, 0.0, -1.0), 10, 30));
}

#[test]
fn the_sun_switches() {
    let Some(a) = assets() else { return };
    let lit = |w: &mut PlayState, h: ActorHandle| {
        get_mut::<ObjLightswitch>(w, h).collider.base.ac_flags |= AC_HIT;
        update(w, h);
    };
    let action = |w: &PlayState, h: ActorHandle| get::<ObjLightswitch>(w, h).action;
    // Room 18's (type 0): on for good; it goes off if its flag's cleared.
    let mut w = adult(&a, 18, &[], Vec3::new(2045.0, 843.0, 0.0));
    let h = at::<ObjLightswitch>(&w, 2045.0, -382.0);
    assert_eq!((drawn(&w, h), get::<ObjLightswitch>(&w, h).color), ((3, 0), [155 << 6, 125 << 6, 255 << 6]));
    lit(&mut w, h);
    assert_eq!((action(&w, h), w.flags.get_switch(0x16)), (sun::Action::TurnOn, true));
    // The wake waits for the camera, or 100 frames, then takes 20.
    get_mut::<ObjLightswitch>(&mut w, h).toggle_delay = 0;
    updates(&mut w, h, 19);
    let o = get::<ObjLightswitch>(&w, h);
    // 19 * (6400 / 20) + 9920; 19 * (8320 / 20) + 8000.
    assert_eq!((o.action, o.face_texture_index, o.color), (sun::Action::TurnOn, 1, [16000, 15904, 255 << 6]));
    update(&mut w, h);
    let o = get::<ObjLightswitch>(&w, h);
    assert_eq!((o.action, o.face_texture_index, o.color), (sun::Action::On, 2, [255 << 6; 3]));
    updates(&mut w, h, 60);
    assert_eq!(action(&w, h), sun::Action::On);
    w.flags.unset_switch(0x16);
    updates(&mut w, h, 21);
    assert_eq!(action(&w, h), sun::Action::Off);

    // Room 15's: 0x0F20 is lit while it's in the light, and seven frames; 0x2030 burns away.
    let mut w = adult(&a, 15, &[], Vec3::new(1300.0, 480.0, -600.0));
    let of = |w: &PlayState, params: i16| all::<ObjLightswitch>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().params == params).expect("placed");
    let h = of(&w, 0x0F20);
    lit(&mut w, h);
    get_mut::<ObjLightswitch>(&mut w, h).toggle_delay = 0;
    updates(&mut w, h, 20);
    lit(&mut w, h);
    updates(&mut w, h, 7);
    assert_eq!((action(&w, h), w.flags.get_switch(0x0F)), (sun::Action::On, true));
    update(&mut w, h);
    assert_eq!((action(&w, h), w.flags.get_switch(0x0F)), (sun::Action::TurnOff, false));

    let h = of(&w, 0x2030);
    assert_eq!(drawn(&w, h), (0, 3));
    lit(&mut w, h);
    assert_eq!((action(&w, h), w.flags.get_switch(0x20)), (sun::Action::DisappearDelay, true));
    get_mut::<ObjLightswitch>(&mut w, h).toggle_delay = 0;
    update(&mut w, h);
    // 255 * 64 = 16320 at 200 a frame: under 0 at the 82nd.
    updates(&mut w, h, 81);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
}

#[test]
fn the_sun_on_its_block() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-1600.0, 843.0, -180.0);
    let w = adult(&a, 8, &[], link);
    let h = all::<ObjLightswitch>(&w)[0];
    let o = get::<ObjLightswitch>(&w, h);
    // Face up, 60 over the push block it spawned.
    let block = pos(&w, o.actor.child.expect("its block"));
    assert_eq!((o.actor.shape_rot.x, o.actor.world_pos), (-0x4000, block + Vec3::Y * 60.0));
}

#[test]
fn a_throne_s_and_a_pillar_s_rubble() {
    let Some(a) = assets() else { return };
    let mut w = adult(&a, 10, &[], Vec3::new(-1700.0, 1003.0, 1474.0));
    let things = all::<BgJyaIronobj>(&w);
    let throne = at::<BgJyaIronobj>(&w, -1215.0, 1474.0);
    let pillar = *things.iter().find(|&&h| h != throne).expect("a pillar");
    assert_eq!((things.len(), get::<BgJyaIronobj>(&w, throne).collider.dim.radius, get::<BgJyaIronobj>(&w, throne).collider.dim.height), (7, 40, 100));
    // An Iron Knuckle's blow (unk_2FF 1 to 3): eight chunks, and a pillar's top and stump with them.
    for (h, n) in [(throne, 8), (pillar, 10)] {
        let before = all::<BgJyaHaheniron>(&w).len();
        let ik = pos(&w, h) + Vec3::Z * 80.0;
        let o = w.actors.take(h).expect("in the arena");
        o.as_any().downcast_ref::<BgJyaIronobj>().unwrap().spawn_particles(&mut w, 1, ik);
        w.actors.put_back(h, o);
        assert_eq!(all::<BgJyaHaheniron>(&w).len() - before, n);
    }
    // His axe's hit alone breaks one: the axe the collider's `ac`, and he's swinging.
    let other = *things.iter().find(|&&h| h != throne && h != pillar).expect("another pillar");
    let ik = all::<EnIk>(&w)[0];
    for (hit_by, broken) in [(w.player.unwrap(), false), (ik, true)] {
        get_mut::<EnIk>(&mut w, ik).unk_2ff = 1;
        let c = &mut get_mut::<BgJyaIronobj>(&mut w, other).collider.base;
        c.ac = Some(hit_by);
        c.ac_flags |= AC_HIT;
        update(&mut w, other);
        assert_eq!(killed(&w, other), broken);
    }
    // The stump lasts 17 frames; a pillar's top stays till it's far under (@bug).
    let of = |w: &PlayState, params: i16| all::<BgJyaHaheniron>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().params == params).expect("spawned");
    let stump = of(&w, 2);
    updates(&mut w, stump, 16);
    assert!(!killed(&w, stump));
    update(&mut w, stump);
    assert!(killed(&w, stump));
    let top = of(&w, 1);
    let y = pos(&w, top).y;
    updates(&mut w, top, 7);
    assert_eq!(pos(&w, top).y, y);
    updates(&mut w, top, 30);
    assert!(pos(&w, top).y < y && !killed(&w, top));
}

/// Room 17's first Anubis tag (1289, 843, -112) and its Anubis, Link 100 to its +x.
fn anubis_room(a: &Arc<GameAssets>) -> (PlayState, ActorHandle, ActorHandle) {
    let mut w = adult(a, 17, &[], Vec3::new(1389.0, 843.0, -112.0));
    assert_eq!(all::<EnAnubiceTag>(&w).len(), 3);
    assert_eq!(all::<EnAnubice>(&w).len(), 3, "each tag's own");
    let tag = at::<EnAnubiceTag>(&w, 1289.0, -112.0);
    let h = get::<EnAnubiceTag>(&w, tag).anubis.expect("its Anubis");
    // Up (4230 at 300 a frame at most) and hovering, its search done.
    idle(&mut w, 40);
    let e = get::<EnAnubice>(&w, h);
    assert_eq!((e.action, e.actor.shape_y_offset), (anubis::Action::Idle, 0.0));
    (w, tag, h)
}

#[test]
fn an_anubis_is_kept_opposite_link() {
    let Some(a) = assets() else { return };
    let (mut w, tag, h) = anubis_room(&a);
    // Its flame circle's the room's one, found in the props.
    assert_eq!(get::<EnAnubice>(&w, h).flame_circles.iter().flatten().count(), 1);
    let home = pos(&w, tag);
    w.actors.actor_mut(h).unwrap().world_pos = home;
    get_mut::<EnAnubice>(&mut w, h).is_mirroring_player = false;
    let t = w.actors.actor_mut(tag).unwrap();
    (t.xz_dist_to_player, t.yaw_towards_player) = (100.0, 0x4000);
    // To 100 the other side, a tenth of which (0.3 x 100, 10 at most) a frame.
    update(&mut w, tag);
    near(pos(&w, h).x, home.x - 10.0, 0.01);
    near(pos(&w, h).z, home.z, 0.01);
    assert!(get::<EnAnubice>(&w, h).is_mirroring_player && !get::<EnAnubice>(&w, h).is_player_out_of_range);
    // Its params' 5: 200 + 5 x 40.
    w.actors.actor_mut(tag).unwrap().xz_dist_to_player = 399.0;
    update(&mut w, tag);
    assert!(!get::<EnAnubice>(&w, h).is_player_out_of_range);
    w.actors.actor_mut(tag).unwrap().xz_dist_to_player = 400.0;
    update(&mut w, tag);
    assert!(get::<EnAnubice>(&w, h).is_player_out_of_range);
    update(&mut w, h);
    assert_eq!(get::<EnAnubice>(&w, h).action, anubis::Action::GoToHome);
}

#[test]
fn an_anubis_dies_of_fire_alone() {
    let Some(a) = assets() else { return };
    let (mut w, tag, h) = anubis_room(&a);
    // A sword (reaction 0xF): back at 10, slowing by 1 a frame, spinning 6500 a frame, for 10 frames.
    let e = get_mut::<EnAnubice>(&mut w, h);
    e.actor.shape_rot.y = 0;
    e.actor.col_chk_info.damage_reaction = 0xF;
    e.collider.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    let e = get::<EnAnubice>(&w, h);
    assert!(e.is_knockedback && e.knockback_timer == 9);
    near(e.actor.velocity.z, -9.0, 0.001);
    assert_eq!(e.actor.shape_rot.y, 6500);
    updates(&mut w, h, 9);
    assert!(get::<EnAnubice>(&w, h).is_knockedback);
    update(&mut w, h);
    assert!(!get::<EnAnubice>(&w, h).is_knockedback);
    // In the flame circle: only once it burns.
    let c = all::<BgHidanCurtain>(&w)[0];
    let at = pos(&w, c);
    w.actors.actor_mut(h).unwrap().world_pos = Vec3::new(at.x + 59.0, 853.0, at.z);
    get_mut::<BgHidanCurtain>(&mut w, c).timer = 0;
    update(&mut w, h);
    assert_eq!(get::<EnAnubice>(&w, h).action, anubis::Action::Idle);
    get_mut::<BgHidanCurtain>(&mut w, c).timer = 1;
    update(&mut w, h);
    assert_eq!(get::<EnAnubice>(&w, h).action, anubis::Action::SetupDie);
    assert_eq!(w.actors.actor(h).unwrap().category, oot_game::actor_ctx::ACTORCAT_PROP);
    // Dying, its tag goes; down, burned and sunk half way, it does.
    update(&mut w, h);
    assert_eq!(get::<EnAnubice>(&w, h).death_timer, 20);
    update(&mut w, tag);
    assert!(killed(&w, tag));
    let n = (1..200).find(|_| {
        update(&mut w, h);
        killed(&w, h)
    });
    assert!(n.is_some());
}

#[test]
fn an_anubis_answers_a_sword_with_a_fireball() {
    let Some(a) = assets() else { return };
    let (mut w, _, h) = anubis_room(&a);
    w.player_mut().melee_weapon_state = 1;
    updates(&mut w, h, 2); // Idle, then SetupShootFireball.
    assert_eq!(get::<EnAnubice>(&w, h).action, anubis::Action::ShootFireball);
    // Frames 0 to 12.
    updates(&mut w, h, 12);
    assert!(all::<EnAnubiceFire>(&w).is_empty());
    update(&mut w, h);
    let f = all::<EnAnubiceFire>(&w)[0];
    let head = get::<EnAnubice>(&w, h).head_pos;
    assert_eq!(pos(&w, f), Vec3::new(head.x, head.y + 15.0, head.z));
}

/// A fireball in room 17's middle, along +z, flying `n` frames.
fn fireball(w: &mut PlayState, n: usize) -> ActorHandle {
    let h = w.actor_spawn(ACTOR_EN_ANUBICE_FIRE, Vec3::new(1400.0, 920.0, -112.0), [0, 0, 0], 0).expect("its object's in");
    updates(w, h, n);
    h
}

#[test]
fn the_fireball_grows_goes_back_off_the_mirror_shield_and_bursts() {
    use oot_game::collision_check::{AT_BOUNCED, AT_TYPE_ENEMY, AT_TYPE_PLAYER};
    let Some(a) = assets() else { return };
    let (mut w, _, _) = anubis_room(&a);
    // 0, 0.4 (at most 0.4 a frame), 0.4 + 0.2 x 1.6 = 0.72.
    let h = fireball(&mut w, 3);
    let f = get::<EnAnubiceFire>(&w, h);
    assert_eq!(f.actor.velocity, Vec3::new(0.0, 0.0, 15.0));
    near(f.scale, 0.72, 0.0001);
    // (0.72 x 15 + 5): 15.
    assert_eq!((f.collider.dim.radius, f.collider.dim.height, f.collider.dim.y_shift), (15, 15, -15));
    update(&mut w, h);
    // 0.72, 0.52, 0.32 and 0.12 big.
    assert_eq!(drawn(&w, h), (0, 4));
    // Off the Mirror Shield: back, as Link's, for 30 frames more (one taken off already).
    w.player_mut().current_shield = 3;
    get_mut::<EnAnubiceFire>(&mut w, h).collider.base.at_flags |= AT_BOUNCED;
    update(&mut w, h);
    let f = get::<EnAnubiceFire>(&w, h);
    assert_eq!((f.actor.velocity.z, f.timer, f.actor.params), (-15.0, 29, 1));
    assert_eq!(f.collider.base.at_flags & (AT_TYPE_ENEMY | AT_TYPE_PLAYER), AT_TYPE_PLAYER);
    w.actors.actor_mut(h).unwrap().kill();
    // Off another it bursts: six bursts, one every 2 frames, and it's gone.
    let h = fireball(&mut w, 4);
    w.player_mut().current_shield = 2;
    get_mut::<EnAnubiceFire>(&mut w, h).collider.base.at_flags |= AT_BOUNCED;
    update(&mut w, h);
    assert_eq!(get::<EnAnubiceFire>(&w, h).action, anubis_fire::Action::Burst);
    updates(&mut w, h, 10);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
}
