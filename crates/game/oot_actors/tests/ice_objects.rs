//! GAME-16 against the C: the Ice Cavern's pieces (`ovl_Bg_Ice_*`) and the blue fire
//! (`z_en_ice_hono.c`), as the original places them (`ootx scene-info --scene ice_doukutu`).
//!
//! Adult Link enters at `ENTR_ICE_CAVERN_0` on an `ice-cavern` save, and the room changes to the one
//! tested. Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with the flags and hits
//! set for it: nothing is walked or fought. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::bg_ice_objects::{self as block, BgIceObjects};
use oot_actors::bg_ice_shelter::{self as shelter, BgIceShelter};
use oot_actors::bg_ice_shutter::BgIceShutter;
use oot_actors::bg_ice_turara::{self as turara, BgIceTurara};
use oot_actors::en_ice_hono::{self as hono, ACTOR_EN_ICE_HONO, EnIceHono};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Adult Link in the Ice Cavern, the sound log on, the switches `flags` set, put at `link` in room
/// `room`.
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_ICE_CAVERN_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("ice-cavern").unwrap();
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

fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn at<T: ActorImpl + 'static>(w: &PlayState, home: Vec3) -> ActorHandle {
    all::<T>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().home_pos == home).unwrap_or_else(|| panic!("nothing at {home}"))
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

fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} is not {b}");
}

/// Room 5's floor, off the block's way.
const BLOCK_ROOM: Vec3 = Vec3::new(-1320.0, 120.0, -1560.0);

#[test]
fn blue_fire_melts_red_ice_and_nothing_else_does() {
    let Some(a) = assets() else { return };
    // Room 0's (0x0100: the small block, switch 0): a hit from anything else is taken and lost.
    let home = Vec3::new(411.0, 4.0, 2332.0);
    let mut w = temple(&a, 0, &[], home + Vec3::Z * 150.0);
    let h = at::<BgIceShelter>(&w, home);
    let scale = w.actors.actor(h).unwrap().scale;
    let link = w.player;
    for (by, melts) in [(link, false), (None, true)] {
        let by = by.or_else(|| w.actor_spawn(ACTOR_EN_ICE_HONO, home + Vec3::Y * 30.0, [0, 0, 0], hono::DROPPED).ok());
        let s = get_mut::<BgIceShelter>(&mut w, h);
        s.cylinder1.base.ac_flags |= AC_HIT;
        s.cylinder1.base.ac = by;
        updates(&mut w, h, 1);
        assert_eq!(get::<BgIceShelter>(&w, h).action == shelter::Action::Melt, melts);
    }
    // 5 of alpha a frame from 255: gone in the 51st, its switch set then.
    updates(&mut w, h, 50);
    let s = get::<BgIceShelter>(&w, h);
    assert_eq!((s.alpha, s.base().killed), (5, false));
    assert!(s.base().scale.y < scale.y, "it sinks");
    assert!(!w.flags.get_switch(0));
    updates(&mut w, h, 1);
    assert!(w.actors.actor(h).unwrap().killed && w.flags.get_switch(0));
    // As the room is next entered: gone.
    let w = temple(&a, 0, &[0], home + Vec3::Z * 150.0);
    assert!(all::<BgIceShelter>(&w).is_empty());
}

#[test]
fn a_poured_flame_lands_spreads_and_dies() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 0, &[], Vec3::new(411.0, 4.0, 2482.0));
    let h = w.actor_spawn(ACTOR_EN_ICE_HONO, Vec3::new(411.0, 40.0, 2440.0), [0, 0, 0], hono::DROPPED).unwrap();
    let small = |w: &PlayState, kind: i16| all::<EnIceHono>(w).into_iter().filter(|&h| w.actors.actor(h).unwrap().params == kind).count(); // schema: the kind, whole
    let mut landed = None;
    for f in 0..60 {
        idle(&mut w, 1);
        if get::<EnIceHono>(&w, h).action == Some(hono::Action::SpreadFlames) {
            landed = Some(f);
            break;
        }
    }
    assert!(landed.is_some(), "it falls");
    // Eight small flames as it lands; ten more 14 frames on (timer 46 of 60).
    assert_eq!((small(&w, 1), small(&w, 2)), (8, 0));
    idle(&mut w, 15);
    assert_eq!(small(&w, 2), 10);
    // Gone at the timer's end.
    idle(&mut w, 46);
    assert!(w.actors.actor(h).is_none_or(|a| a.killed));
}

#[test]
fn a_stalactite_shivers_falls_and_grows_back() {
    let Some(a) = assets() else { return };
    // Room 4's (type 2, grows back) at (-385, 135, -686), over the floor at about 20.
    let home = Vec3::new(-385.0, 135.0, -686.0);
    let mut w = temple(&a, 4, &[], home + Vec3::new(0.0, -110.0, 0.0) + Vec3::Z * 100.0);
    let h = at::<BgIceTurara>(&w, home);
    updates(&mut w, h, 3);
    assert_eq!(get::<BgIceTurara>(&w, h).action, turara::Action::Wait);
    // Link within 60: ten frames' shiver, up to 1 off either way, then down.
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 59.0;
    updates(&mut w, h, 1);
    assert_eq!((get::<BgIceTurara>(&w, h).action, get::<BgIceTurara>(&w, h).shiver_timer), (turara::Action::Shiver, 10));
    updates(&mut w, h, 9);
    let p = pos(&w, h);
    assert!((0.5..=1.0).contains(&(p.x - home.x).abs()) && (0.5..=1.0).contains(&(p.z - home.z).abs()), "{p}");
    updates(&mut w, h, 1);
    assert_eq!((get::<BgIceTurara>(&w, h).action, pos(&w, h)), (turara::Action::Fall, home));
    let mut n = 0;
    while get::<BgIceTurara>(&w, h).action == turara::Action::Fall {
        updates(&mut w, h, 1);
        n += 1;
        assert!(n < 40, "it lands");
    }
    // Gravity 3 from rest, 115 or so: 3n(n + 1) / 2 = 115 at 8 or 9, and one to see the floor.
    assert!((8..=11).contains(&n), "{n}");
    // Up at 120 over its place, down again 1 a frame: 120.
    assert_eq!((get::<BgIceTurara>(&w, h).action, pos(&w, h).y), (turara::Action::Regrow, home.y + 120.0));
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 1000.0;
    updates(&mut w, h, 120);
    assert_eq!((get::<BgIceTurara>(&w, h).action, pos(&w, h)), (turara::Action::Wait, home));
}

#[test]
fn the_bars_open_by_the_room_s_clear_and_by_a_switch() {
    let Some(a) = assets() else { return };
    // Room 1's (0x0100: type 0): up as its enemies are beaten.
    let home = Vec3::new(0.0, 1.0, 726.0);
    let mut w = temple(&a, 1, &[], home + Vec3::Z * 300.0);
    let h = at::<BgIceShutter>(&w, home);
    updates(&mut w, h, 3);
    assert_eq!(pos(&w, h), home);
    w.flags.set_temp_clear(1);
    updates(&mut w, h, 1);
    assert!(w.flags.get_clear(1));
    // Speed 2, 4, 6...: 110 up after 10, past 210 (2 * 14 * 15 / 2) in the 14th.
    updates(&mut w, h, 10);
    near(pos(&w, h).y, 1.0 + 110.0);
    updates(&mut w, h, 4);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn the_ice_block_slides_to_its_stop_and_off_the_edge_comes_back() {
    let Some(a) = assets() else { return };
    let home = Vec3::new(-1060.0, 0.0, -900.0);
    let mut w = temple(&a, 5, &[], BLOCK_ROOM);
    let h = at::<BgIceObjects>(&w, home);
    let bg = get::<BgIceObjects>(&w, h).bg;
    // The way in done.
    idle(&mut w, 40);
    link_at(&mut w, BLOCK_ROOM);
    // Pushed west (yaw -0x4000).
    w.col.dyna.func_8002DFA4(bg, 1.0, -0x4000);
    updates(&mut w, h, 1);
    let b = get::<BgIceObjects>(&w, h);
    assert_eq!((b.action, b.holds_link), (block::Action::Slide, true));
    let to = b.target_pos;
    assert!(to.x < home.x - 100.0 && to.z == home.z, "{to}");
    // 0.5 a frame faster up to 10: 0.25n(n + 1) = 105 by the 20th, then 10.
    updates(&mut w, h, 20);
    near(pos(&w, h).x, home.x - 105.0);
    for _ in 0..200 {
        updates(&mut w, h, 1);
        if get::<BgIceObjects>(&w, h).action != block::Action::Slide {
            break;
        }
    }
    let b = get::<BgIceObjects>(&w, h);
    assert_eq!((b.action, b.holds_link, pos(&w, h).x), (block::Action::Idle, false, to.x));
    // Over a pit (x -980 or more, z -1180 or less): down past -300, then up from 60 under its home.
    w.actors.actor_mut(h).unwrap().world_pos = Vec3::new(-900.0, 0.0, -1200.0);
    w.actors.actor_mut(h).unwrap().velocity.y = 1.0;
    let mut n = 0;
    while get::<BgIceObjects>(&w, h).action != block::Action::Reset {
        updates(&mut w, h, 1);
        n += 1;
        assert!(n < 60);
    }
    assert_eq!(pos(&w, h), home - Vec3::Y * 60.0);
    // 2 + 3 + ... (n + 1) passes 300 at 24.
    assert_eq!(n, 24);
    updates(&mut w, h, 60);
    assert_eq!((get::<BgIceObjects>(&w, h).action, pos(&w, h)), (block::Action::Idle, home));
}
