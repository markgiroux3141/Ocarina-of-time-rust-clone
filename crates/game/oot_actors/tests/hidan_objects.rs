//! GAME-15 milestone 2 against the C: the Fire Temple's set pieces (`ovl_Bg_Hidan_*`), as the
//! original places them (`ootx scene-info --scene HIDAN`).
//!
//! Adult Link enters at `ENTR_FIRE_TEMPLE_0` on a `fire-hammer` save, and the room changes to the one
//! tested. Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with Link put where the
//! test wants him, what stands on a bg actor set as `DynaPoly` would and hits set as
//! `CollisionCheck_AC` would: nothing is walked or fought. Expected values are worked out from the C
//! in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_collision::dyna::{DYNA_INTERACT_PLAYER_ABOVE, DYNA_INTERACT_PLAYER_ON_TOP};
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::bg_hidan::{NA_SE_EV_BLOCK_BOUND, NA_SE_EV_BLOCK_SHAKE};
use oot_actors::bg_hidan_dalm::BgHidanDalm;
use oot_actors::bg_hidan_firewall::{self as firewall, BgHidanFirewall};
use oot_actors::bg_hidan_fslift::{self as fslift, BgHidanFslift};
use oot_actors::bg_hidan_fwbig::{self as fwbig, BgHidanFwbig};
use oot_actors::bg_hidan_hamstep::{self as hamstep, BgHidanHamstep};
use oot_actors::bg_hidan_hrock::{self as hrock, BgHidanHrock};
use oot_actors::bg_hidan_kousi::{self as kousi, BgHidanKousi};
use oot_actors::bg_hidan_kowarerukabe::BgHidanKowarerukabe;
use oot_actors::bg_hidan_rock::{self as rock, BgHidanRock};
use oot_actors::bg_hidan_rsekizou::BgHidanRsekizou;
use oot_actors::bg_hidan_sekizou::{self as sekizou, BgHidanSekizou};
use oot_actors::bg_hidan_sima::{self as sima, BgHidanSima};
use oot_actors::bg_hidan_syoku::{self as syoku, BgHidanSyoku};
use oot_actors::obj_timeblock::{PLAYER_STATE2_23, PLAYER_STATE2_24};
use oot_actors::obj_warp2block::{self as warp2, ObjWarp2block};
use oot_actors::player::Player;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EV_WALL_BROKEN, NA_SE_SY_CORRECT_CHIME};
use oot_game::collision_check::{AC_HIT, ACELEM_HIT};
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

/// Adult Link in the Fire Temple, the sound log on, the switches `flags` set, put at `link` in room
/// `room`.
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fire-hammer").unwrap();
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

/// What stands on bg actor `bg` (`dyna.interactFlags`).
fn stand(w: &PlayState, bg: u16, flag: u8) {
    w.col.dyna.unset_all_interact_flags(bg);
    if flag != 0 {
        w.col.dyna.set_interact_flag(bg, flag);
    }
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} is not {b}");
}

/// Room 1's south passage's floor, away from everything tested.
const LAVA_ROOM: Vec3 = Vec3::new(1560.0, 100.0, 1300.0);

#[test]
fn the_lava_platforms_sink_and_fly() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 1, &[], LAVA_ROOM);
    // The one that sinks: 20 frames' shake, 5 to a side, its sound at each fourth of the timer (16,
    // 12, 8, 4, 0).
    let home = Vec3::new(1163.0, 0.0, 793.0);
    let h = at::<BgHidanSima>(&w, home);
    let bg = get::<BgHidanSima>(&w, h).bg;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    update(&mut w, h);
    assert_eq!((get::<BgHidanSima>(&w, h).action, get::<BgHidanSima>(&w, h).timer), (sima::Action::Shake, 20));
    let n = sfx(&w, NA_SE_EV_BLOCK_SHAKE);
    update(&mut w, h);
    near(pos(&w, h).distance(home), 5.0);
    updates(&mut w, h, 19);
    assert_eq!((pos(&w, h), get::<BgHidanSima>(&w, h).action), (home, sima::Action::Sink));
    assert_eq!(sfx(&w, NA_SE_EV_BLOCK_SHAKE) - n, 5);
    // 1.7 a frame, to 100 down; then 20 frames without Link, and 3.4 a frame back.
    update(&mut w, h);
    near(pos(&w, h).y, -1.7);
    updates(&mut w, h, 70);
    assert_eq!(pos(&w, h).y, -100.0);
    stand(&w, bg, 0);
    updates(&mut w, h, 20);
    assert_eq!(get::<BgHidanSima>(&w, h).action, sima::Action::Wait);
    update(&mut w, h);
    near(pos(&w, h).y, -96.6);
    // Back on it before it's up: straight down again.
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    update(&mut w, h);
    assert_eq!(get::<BgHidanSima>(&w, h).action, sima::Action::Sink);

    // The flier, facing 0x4000 at home: it turns about and flies 400 the way it faced (its
    // facing's now -0x4000, and temp runs 0 to 400 along it).
    let home = Vec3::new(1643.0, 0.0, 1073.0);
    let h = at::<BgHidanSima>(&w, home);
    {
        let s = get_mut::<BgHidanSima>(&mut w, h);
        (s.action, s.timer, s.actor.world_rot.y) = (sima::Action::Turn, 1, 0x4000);
    }
    update(&mut w, h);
    let s = get::<BgHidanSima>(&w, h);
    assert_eq!((s.action, s.timer, s.actor.world_rot.y), (sima::Action::Fly, 60, -0x4000));
    // (60 + 80 + 20) twentieths of a half turn: four whole ones, no bob.
    near(s.actor.world_pos.y, 0.0);
    update(&mut w, h);
    // (sin((0.01667 - 0.5) * pi) + 1) * 200.
    near(pos(&w, h).x, 1643.0 - (1.0 - (0.01667f32 * std::f32::consts::PI).cos()) * 200.0);
    // The first sphere 100 behind it (sin(0x4000) = 1), 40 up from its truncated height.
    let s = get::<BgHidanSima>(&w, h);
    assert_eq!(s.collider.elements[0].dim.world_sphere.center, [(s.actor.world_pos.x + 100.0) as i16, s.actor.world_pos.y as i16 + 40, 1073]);
    updates(&mut w, h, 59);
    let s = get::<BgHidanSima>(&w, h);
    assert_eq!((s.action, s.timer), (sima::Action::Turn, 20));
    near(s.actor.world_pos.x, 1243.0);
}

#[test]
fn a_bomb_breaks_the_wall() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 1, &[], LAVA_ROOM);
    let home = Vec3::new(1560.0, 200.0, 1500.0);
    let h = at::<BgHidanKowarerukabe>(&w, home);
    // Its sphere: 45 across, 50 up, from the draw.
    let s = get::<BgHidanKowarerukabe>(&w, h).collider.elements[0].dim.world_sphere;
    assert_eq!((s.center, s.radius), ([1560, 250, 1500], 45));
    let bomb = w.actor_spawn(oot_actors::en_bom::ACTOR_EN_BOM, home, [0, 0, 0], 0).unwrap();
    // A hit by something that isn't an explosive's does nothing.
    let link = w.player;
    for (by, gone) in [(link, false), (Some(bomb), true)] {
        let c = &mut get_mut::<BgHidanKowarerukabe>(&mut w, h).collider.base;
        c.ac_flags |= AC_HIT;
        c.ac = by;
        update(&mut w, h);
        assert_eq!((w.actors.actor(h).unwrap().killed, w.flags.get_switch(7)), (gone, gone));
    }
    assert_eq!(sfx(&w, NA_SE_SY_CORRECT_CHIME), 1);
    idle(&mut w, 1);
    assert!(sfx(&w, NA_SE_EV_WALL_BROKEN) >= 1);
    // With its flag set it isn't there.
    let w = temple(&a, 1, &[7], LAVA_ROOM);
    assert!(all::<BgHidanKowarerukabe>(&w).is_empty());
}

#[test]
fn a_block_rides_its_flame() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 1, &[], LAVA_ROOM);
    let home = Vec3::new(1629.0, 0.0, 314.0);
    let h = at::<BgHidanRock>(&w, home);
    let bg = get::<BgHidanRock>(&w, h).bg;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    updates(&mut w, h, 21);
    assert_eq!(get::<BgHidanRock>(&w, h).action, rock::Action::Rise);
    // A quarter of 480 is more than 20: up 20; the flame (20 + 50 + 40) / 80, its cylinder 77 times that.
    update(&mut w, h);
    let r = get::<BgHidanRock>(&w, h);
    assert_eq!((r.actor.world_pos.y, r.unk_16c, r.collider.dim.height), (20.0, 1.375, 105));
    let mut n = 0;
    while get::<BgHidanRock>(&w, h).action != rock::Action::Top {
        update(&mut w, h);
        n += 1;
        assert!(n < 60);
    }
    near(pos(&w, h).y, 480.0);
    updates(&mut w, h, 20);
    assert_eq!(get::<BgHidanRock>(&w, h).action, rock::Action::Fall);
    let n = sfx(&w, NA_SE_EV_BLOCK_BOUND);
    for _ in 0..200 {
        if get::<BgHidanRock>(&w, h).action != rock::Action::Fall {
            break;
        }
        update(&mut w, h);
    }
    // Down 15 into its hole, then 1 a frame back up.
    let r = get::<BgHidanRock>(&w, h);
    assert_eq!((r.action, r.actor.world_pos.y), (rock::Action::Settle, -15.0));
    assert_eq!(sfx(&w, NA_SE_EV_BLOCK_BOUND) - n, 1);
    updates(&mut w, h, 15);
    assert_eq!((get::<BgHidanRock>(&w, h).action, pos(&w, h).y), (rock::Action::WaitForPlayer, 0.0));
}

#[test]
fn the_block_is_pushed_onto_the_great_flame() {
    let Some(a) = assets() else { return };
    // In room 21, above the flame at (3310, 120, 0), 120 from it.
    let mut w = temple(&a, 21, &[], Vec3::new(3310.0, 440.0, 250.0));
    let h = at::<BgHidanRock>(&w, Vec3::new(3310.0, 440.0, 120.0));
    let bg = get::<BgHidanRock>(&w, h).bg;
    let push = |w: &mut PlayState| {
        w.col.dyna.set_unk_150(bg, 0.0);
        w.col.dyna.func_8002DFA4(bg, 2.0, i16::MIN);
        update(w, h);
    };
    // The first frame: 0.01, and the first speed, 0.05.
    push(&mut w);
    near(pos(&w, h).z, 119.94);
    // 20 a push, then five frames that take no push.
    let mut n = 1;
    while get::<BgHidanRock>(&w, h).timer == 0 {
        push(&mut w);
        n += 1;
        assert!(n < 100);
    }
    near(pos(&w, h).z, 100.0);
    assert_eq!(get::<BgHidanRock>(&w, h).timer, 5);
    for _ in 0..400 {
        if get::<BgHidanRock>(&w, h).action != rock::Action::Push {
            break;
        }
        push(&mut w);
    }
    let r = get::<BgHidanRock>(&w, h);
    assert_eq!((r.action, r.actor.home_pos, r.actor.world_pos.x, r.actor.world_pos.z), (rock::Action::Fall, rock::D_8088BF60, 3310.0, 0.0));
    assert!(w.flags.get_switch(0x2F));

    // Its flag set at init it's on the flame, and off up at once (the timer of 60 is zeroed after).
    let mut w = temple(&a, 21, &[0x2F], Vec3::new(3310.0, 440.0, 250.0));
    let h = all::<BgHidanRock>(&w)[0];
    assert_eq!((get::<BgHidanRock>(&w, h).action, pos(&w, h)), (rock::Action::Rise, rock::D_8088BF60));
    // Link on it: the camera at the shaft's foot (Camera_Special7: 3050, 700, 0), then at its top
    // once its at is over 1570.
    let mut eyes = Vec::new();
    for _ in 0..120 {
        let top = pos(&w, h) + Vec3::Y * 80.0;
        link_at(&mut w, Vec3::new(top.x, top.y, top.z));
        idle(&mut w, 1);
        let c = &w.game_camera;
        if c.setting == oot_game::camera::CAM_SET_ELEVATOR_PLATFORM && eyes.last() != Some(&c.eye) {
            eyes.push(c.eye);
        }
    }
    assert_eq!(eyes, vec![Vec3::new(3050.0, 700.0, 0.0), Vec3::new(3160.0, 2150.0, 0.0)]);
}

#[test]
fn the_hammer_drives_the_pillars_down() {
    let Some(a) = assets() else { return };
    let tall = Vec3::new(-1020.0, 3000.0, 0.0);
    let mut w = temple(&a, 10, &[], Vec3::new(-1300.0, 2800.0, 0.0));
    let h = at::<BgHidanHrock>(&w, tall);
    // 5 down under Link, 1 a frame.
    let bg = get::<BgHidanHrock>(&w, h).bg;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    updates(&mut w, h, 7);
    assert_eq!(pos(&w, h).y, 2995.0);
    get_mut::<BgHidanHrock>(&mut w, h).collider.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    assert!(w.flags.get_switch(0x0E));
    assert_eq!((get::<BgHidanHrock>(&w, h).action, w.actors.actor(h).unwrap().room), (hrock::Action::Shake, -1));
    updates(&mut w, h, 20);
    let r = get::<BgHidanHrock>(&w, h);
    assert_eq!((r.action, r.actor.home_pos.y), (hrock::Action::Fall, 200.0));
    // 1, 2, 3 .. a frame, from 2995 (or as far back up as the hit frame's step left it) to 200: the
    // sum passes 2795 at the 75th.
    let mut n = 0;
    while get::<BgHidanHrock>(&w, h).action == hrock::Action::Fall {
        update(&mut w, h);
        n += 1;
        assert!(n < 100);
    }
    assert_eq!((n, pos(&w, h).y), (75, 200.0));
    // Link's in room 10: it's that room's now, its other one's gone.
    assert_eq!((w.actors.actor(h).unwrap().room, w.actors.actor(h).unwrap().killed), (10, false));

    // With the flags set: 2800 and 800 down.
    let w = temple(&a, 10, &[0x0E, 0x10], Vec3::new(-1300.0, 2800.0, 0.0));
    let ys: Vec<f32> = all::<BgHidanHrock>(&w).into_iter().map(|h| pos(&w, h).y).collect();
    assert_eq!(ys.iter().filter(|&&y| y == 200.0).count(), 1);
    assert_eq!(ys.iter().filter(|&&y| y == 2900.0).count(), 1);
}

#[test]
fn the_hammer_knocks_a_totem_out() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 0, &[], Vec3::new(100.0, 0.0, 190.0));
    let h = at::<BgHidanDalm>(&w, Vec3::new(280.0, 120.0, 190.0));
    // Link's walk in over.
    while w.player_in_cs_mode() {
        idle(&mut w, 1);
    }
    let hit = |w: &mut PlayState| {
        let c = &mut get_mut::<BgHidanDalm>(w, h).collider;
        c.base.ac_flags |= AC_HIT;
        c.elements[0].info.ac_elem_flags |= ACELEM_HIT;
        update(w, h);
    };
    let swing = |w: &mut PlayState, name: &str| {
        let (p, m) = (w.player.unwrap(), w.data.items.mwa(name));
        get_mut::<Player>(w, p).melee_weapon_animation = m;
    };
    // Not with a sword's swing.
    swing(&mut w, "FORWARD_SLASH_1H");
    hit(&mut w);
    assert!(!w.flags.get_switch(6));
    // Hit on the side at x 305: turned a quarter to the other, 32.5 that way, and the frame's 10 (and
    // half again, the 20 Hz step).
    swing(&mut w, "HAMMER_FORWARD");
    hit(&mut w);
    assert!(w.flags.get_switch(6));
    let a_ = w.actors.actor(h).unwrap();
    assert_eq!((a_.world_rot.y, a_.speed_xz), (-0x4000, 10.0));
    near(a_.world_pos.x, 280.0 - 32.5 - 15.0);
    // 0.1 at 0.004 a frame.
    let mut n = 0;
    while !w.actors.actor(h).unwrap().killed {
        update(&mut w, h);
        n += 1;
        assert!(n < 40);
    }
    assert!((25..=26).contains(&n), "{n}");
}

#[test]
fn a_fence_slides_open_on_its_switch() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-1200.0, 0.0, 300.0);
    let home = Vec3::new(-1323.0, 200.0, 809.0);
    let open = {
        let w = temple(&a, 2, &[8], link);
        let h = at::<BgHidanKousi>(&w, home);
        assert_eq!(get::<BgHidanKousi>(&w, h).action, kousi::Action::Open);
        pos(&w, h)
    };
    near(open.distance(home), 120.0);
    let mut w = temple(&a, 2, &[], link);
    let h = at::<BgHidanKousi>(&w, home);
    assert_eq!(pos(&w, h), home);
    w.flags.set_switch(8);
    idle(&mut w, 1);
    assert_eq!(get::<BgHidanKousi>(&w, h).action, kousi::Action::WaitForCamera);
    // The camera's time, then 0.2 more a frame up to 2, and 120 to go at 3 a frame: well inside 300.
    idle(&mut w, 300);
    assert_eq!((get::<BgHidanKousi>(&w, h).action, pos(&w, h)), (kousi::Action::Open, open));
}

#[test]
fn the_hammer_drives_the_stairs_down() {
    let Some(a) = assets() else { return };
    let home = Vec3::new(-1884.0, 4200.0, -892.0);
    let link = home + Vec3::Y * 5.0;
    // The platform and its five, 60 behind it and 160 more each, 100 under it.
    let steps = |w: &PlayState| {
        let mut v = all::<BgHidanHamstep>(w);
        v.sort_by_key(|&h| get::<BgHidanHamstep>(w, h).step());
        v
    };
    // Where each comes to rest: 20 under its home, then 20, 120, 220, 320 and 420 under theirs.
    let down: Vec<f32> = [4200.0].into_iter().chain([4100.0; 5]).zip([-20.0, -20.0, -120.0, -220.0, -320.0, -420.0]).map(|(h, d)| h + d).collect();
    let ys = |w: &PlayState| steps(w).into_iter().map(|h| pos(w, h).y).collect::<Vec<_>>();
    {
        let w = temple(&a, 14, &[0x0F], link);
        assert_eq!(ys(&w), down);
    }
    let mut w = temple(&a, 14, &[], link);
    let s = steps(&w);
    assert_eq!(s.len(), 6);
    assert_eq!(ys(&w), [4200.0, 4100.0, 4100.0, 4100.0, 4100.0, 4100.0]);
    for (i, &h) in s.iter().enumerate().skip(1) {
        let flat = pos(&w, h).with_y(0.0).distance(home.with_y(0.0));
        assert!((flat - (60.0 + 160.0 * (i - 1) as f32)).abs() < 0.1, "step {i} at {flat}");
        assert_eq!(w.actors.actor(h).unwrap().parent, Some(s[i - 1]));
    }
    get_mut::<BgHidanHamstep>(&mut w, s[0]).collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    assert!(w.flags.get_switch(0x0F));
    assert_eq!(sfx(&w, hamstep::NA_SE_EV_HAMMER_SWITCH), 1);
    // One-point 3310: Camera_Special4 on the child camera.
    assert!(w.player_in_cs_mode());
    idle(&mut w, 16);
    assert_eq!(w.active_camera().setting, oot_game::camera::CAM_SET_FIRE_STAIRCASE);
    idle(&mut w, 184);
    // The last four go on in their action (@bug), put back each time they fall through; the platform
    // and its first step are still.
    let now = ys(&w);
    assert_eq!(now[..2], down[..2]);
    for (y, d) in now.iter().zip(&down) {
        assert!((y - d).abs() < 20.0, "{now:?} for {down:?}");
    }
    assert_eq!(sfx(&w, NA_SE_SY_CORRECT_CHIME), 1);
    assert!(!w.player_in_cs_mode());
}

#[test]
fn the_flare_dancers_lift_goes_up_with_link() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 24, &[], Vec3::new(-2700.0, 2920.0, 139.0));
    let h = all::<BgHidanSyoku>(&w)[0];
    let bg = get::<BgHidanSyoku>(&w, h).bg;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    update(&mut w, h);
    assert_eq!(get::<BgHidanSyoku>(&w, h).action, syoku::Action::Wait);
    // The room clear: 140 frames up, 1080.
    w.flags.set_clear(24);
    updates(&mut w, h, 2);
    near(pos(&w, h).y, 2840.0 + 540.0 - (std::f32::consts::PI * 1.0 / 140.0).cos() * 540.0);
    updates(&mut w, h, 139);
    assert_eq!(get::<BgHidanSyoku>(&w, h).action, syoku::Action::Stop);
    near(pos(&w, h).y, 3920.0);
    // 60 there, then down and up for good.
    updates(&mut w, h, 60 + 140);
    near(pos(&w, h).y, 2840.0);
}

#[test]
fn the_hookshot_lift_carries_its_target() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 5, &[], Vec3::new(1780.0, 2800.0, -600.0));
    let home = Vec3::new(1580.0, 3190.0, -790.0);
    let h = at::<BgHidanFslift>(&w, home);
    let bg = get::<BgHidanFslift>(&w, h).bg;
    let target = w.actors.actor(h).unwrap().child.expect("its target");
    get_mut::<BgHidanFslift>(&mut w, h).timer = 0;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ABOVE);
    updates(&mut w, h, 2);
    assert_eq!((get::<BgHidanFslift>(&w, h).action, pos(&w, h).y), (fslift::Action::Ascend, 3194.0));
    assert_eq!(pos(&w, target), pos(&w, h) + Vec3::new(0.0, 40.0, -28.0));
    // 790 at 4 a frame: 198 in all.
    updates(&mut w, h, 197);
    assert_eq!((get::<BgHidanFslift>(&w, h).action, pos(&w, h).y), (fslift::Action::Idle, 3980.0));
    // 40 frames, then down, Link on it or not.
    updates(&mut w, h, 41);
    assert_eq!(pos(&w, h).y, 3976.0);
}

#[test]
fn a_flame_rises_by_link_and_sinks_without_him() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 10, &[], Vec3::new(-1300.0, 2800.0, 0.0));
    let home = Vec3::new(-1897.0, 2800.0, 440.0);
    let h = at::<BgHidanFirewall>(&w, home);
    assert_eq!(get::<BgHidanFirewall>(&w, h).action, firewall::Action::Wait);
    // Facing 0x4000: Link 50 to its front.
    link_at(&mut w, home + Vec3::X * 50.0);
    updates(&mut w, h, 6);
    assert_eq!(get::<BgHidanFirewall>(&w, h).action, firewall::Action::Erupt);
    // 0.01 to 0.1 by 0.025.
    updates(&mut w, h, 4);
    let f = get::<BgHidanFirewall>(&w, h);
    near(f.actor.scale.y, 0.1);
    // The cylinder on its other side, 25 out.
    assert_eq!(f.collider.dim.pos, [-1897 - 25, 2800, 440]);
    // 0.01 a frame back to 0.01 (the ninth stops a hair short).
    link_at(&mut w, home + Vec3::X * 300.0);
    updates(&mut w, h, 10);
    let f = get::<BgHidanFirewall>(&w, h);
    assert_eq!((f.action, f.drawn), (firewall::Action::Wait, false));
}

#[test]
fn a_switch_puts_the_big_flame_out_for_a_while() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 10, &[], Vec3::new(-1300.0, 2800.0, 0.0));
    let h = at::<BgHidanFwbig>(&w, Vec3::new(-2302.0, 2840.0, -515.0));
    w.flags.set_switch(0x39);
    update(&mut w, h);
    assert_eq!(get::<BgHidanFwbig>(&w, h).action, fwbig::Action::WaitForCs);
    assert!(w.player_in_cs_mode());
    // The timer from 35 past 0, then 240 at 10 a frame.
    updates(&mut w, h, 36);
    assert_eq!(get::<BgHidanFwbig>(&w, h).action, fwbig::Action::Lower);
    updates(&mut w, h, 24);
    let f = get::<BgHidanFwbig>(&w, h);
    assert_eq!((f.action, f.actor.world_pos.y), (fwbig::Action::WaitForTimer, 2600.0));
    updates(&mut w, h, 150);
    assert!(w.flags.get_switch(0x39));
    updates(&mut w, h, 24);
    assert!(!w.flags.get_switch(0x39));
    assert_eq!((get::<BgHidanFwbig>(&w, h).action, pos(&w, h).y), (fwbig::Action::WaitForSwitch, 2840.0));
}

#[test]
fn the_flame_chases_link_round_the_room() {
    let Some(a) = assets() else { return };
    // In at z over 300: it goes round one way, from -0x4E38.
    let mut w = temple(&a, 16, &[], Vec3::new(1300.0, 2720.0, 700.0));
    let h = all::<BgHidanFwbig>(&w)[0];
    let f = get::<BgHidanFwbig>(&w, h);
    assert_eq!((f.direction, f.actor.home_rot.y, f.action), (-1, -0x4E38, fwbig::Action::WaitForPlayer));
    // 885.4 from (1560, 0), a quarter turn from its facing; 360 down.
    near(f.actor.world_pos.with_y(0.0).distance(Vec3::new(1560.0, 0.0, 0.0)), 885.4);
    assert_eq!(f.actor.world_pos.y, f.actor.home_pos.y - 360.0);
    link_at(&mut w, Vec3::new(1100.0, 2720.0, 700.0));
    update(&mut w, h);
    assert_eq!(get::<BgHidanFwbig>(&w, h).action, fwbig::Action::Rise);
    updates(&mut w, h, 36);
    assert_eq!(get::<BgHidanFwbig>(&w, h).action, fwbig::Action::Move);
    // Not while the camera has Link.
    update(&mut w, h);
    assert_eq!(get::<BgHidanFwbig>(&w, h).actor.shape_rot.y, -0x4E38);
    for _ in 0..100 {
        if !w.player_in_cs_mode() {
            break;
        }
        idle(&mut w, 1);
    }
    get_mut::<BgHidanFwbig>(&mut w, h).actor.shape_rot.y = -0x4E38;
    update(&mut w, h);
    // 0x20 a frame (and half again: Math_ScaledStepToS), towards -0x4E38 - 0x6390.
    assert_eq!(get::<BgHidanFwbig>(&w, h).actor.shape_rot.y, -0x4E38 - 0x30);
}

#[test]
fn the_statues_breathe_fire() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 10, &[], Vec3::new(-1300.0, 2800.0, 0.0));
    // The turning one: 0x180 a frame; at 0x4000 its first sphere is 40 out along x, 30 up.
    let home = Vec3::new(-1057.0, 2800.0, -360.0);
    let h = at::<BgHidanRsekizou>(&w, home);
    get_mut::<BgHidanRsekizou>(&mut w, h).actor.shape_rot.y = 0x4000 - 0x180;
    update(&mut w, h);
    let r = get::<BgHidanRsekizou>(&w, h);
    assert_eq!(r.actor.shape_rot.y, 0x4000);
    assert_eq!(r.collider.elements[0].dim.world_sphere.center, [-1017, 2830, -360]);

    // The tall one: Link 100 in front, on its axis: that face lit, and no other.
    let home = Vec3::new(-2297.0, 2800.0, 800.0);
    let h = at::<BgHidanSekizou>(&w, home);
    let see = |w: &mut PlayState, p: Vec3| {
        link_at(w, home + p);
        let s = get_mut::<BgHidanSekizou>(w, h);
        s.actor.xz_dist_to_player = p.with_y(0.0).length();
        s.actor.yaw_towards_player = eng_math::atan2_s(p.z, p.x);
    };
    get_mut::<BgHidanSekizou>(&mut w, h).unk_168 = [0; 4];
    see(&mut w, Vec3::new(0.0, 0.0, 100.0));
    update(&mut w, h);
    let s = get::<BgHidanSekizou>(&w, h);
    assert_eq!(s.unk_168, [35, 0, 0, 0]);
    assert_eq!(s.collider.elements[2].dim.world_sphere.center, [-2297, 2835, 950]);
    // It's held at 32 to 35 as long as he's there (3 becomes 32).
    updates(&mut w, h, 31);
    assert_eq!(get::<BgHidanSekizou>(&w, h).unk_168[0], 4);
    update(&mut w, h);
    assert_eq!(get::<BgHidanSekizou>(&w, h).unk_168[0], 32);
    // Struck there he goes off to the side (-0x4000); further than 200, straight away from it.
    assert_eq!(get::<BgHidanSekizou>(&w, h).func_8088d750(), -0x4000);
    see(&mut w, Vec3::new(0.0, 0.0, 250.0));
    assert_eq!(get::<BgHidanSekizou>(&w, h).func_8088d750(), 0);
    // Off its axes, nothing new.
    see(&mut w, Vec3::new(100.0, 0.0, 100.0));
    updates(&mut w, h, 40);
    assert_eq!(get::<BgHidanSekizou>(&w, h).unk_168, [0; 4]);

    // The short one: 36 frames lit, 36 not.
    let h = at::<BgHidanSekizou>(&w, Vec3::new(-1751.0, 2800.0, -913.0));
    get_mut::<BgHidanSekizou>(&mut w, h).unk_168[0] = 36;
    updates(&mut w, h, 71);
    assert_eq!(get::<BgHidanSekizou>(&w, h).unk_168[0], -35);
    update(&mut w, h);
    assert_eq!(get::<BgHidanSekizou>(&w, h).unk_168[0], 36);
    // The faces from the back, as the camera sees them.
    assert_eq!(sekizou::func_8088de08(0, 0), [0, 1, 3, 2]);
    assert_eq!(sekizou::func_8088de08(0x4000, 0), [1, 0, 2, 3]);
    assert_eq!(sekizou::func_8088de08(-0x4000, 0), [3, 2, 0, 1]);
    assert_eq!(sekizou::func_8088de08(i16::MIN, 0), [2, 3, 1, 0]);
}

/// Room 1's pair of Song of Time blocks: the block and its spot, by params bit 15.
fn warp2_pair(w: &PlayState) -> (ActorHandle, ActorHandle) {
    let v = all::<ObjWarp2block>(w);
    assert_eq!(v.len(), 2);
    let block = |h: ActorHandle| w.actors.actor(h).unwrap().params < 0;
    (*v.iter().find(|&&h| block(h)).unwrap(), *v.iter().find(|&&h| !block(h)).unwrap())
}

#[test]
fn the_song_of_time_blocks_swap_places() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 1, &[], LAVA_ROOM);
    let (b, spot) = warp2_pair(&w);
    let (home, away) = (pos(&w, b), pos(&w, spot));
    assert!(home.distance(away) > 100.0);
    let bg = get::<ObjWarp2block>(&w, b).bg;
    assert_eq!((get::<ObjWarp2block>(&w, b).action, get::<ObjWarp2block>(&w, spot).action), (warp2::Action::Listen, warp2::Action::DoNothing));
    assert_eq!((get::<ObjWarp2block>(&w, b).drawn, get::<ObjWarp2block>(&w, spot).drawn), (true, false));

    // 0xB820: range 7, 300. Link 200 from the spot and off the block: the ocarina's prompt.
    let state2 = |w: &PlayState| w.actors.get(w.player.unwrap()).unwrap().as_player().unwrap().state_flags2();
    let set_state2 = |w: &mut PlayState, set, clear| {
        let h = w.player.unwrap();
        w.actors.get_mut(h).unwrap().as_player_mut().unwrap().change_state_flags2(set, clear);
    };
    // xzDistToPlayer is Actor_UpdateAll's: set here as it would.
    let link = |w: &mut PlayState, p: Vec3| {
        link_at(w, p);
        for h in [b, spot] {
            let a = w.actors.actor_mut(h).unwrap();
            a.xz_dist_to_player = (a.world_pos - p).with_y(0.0).length();
        }
    };
    let prompted = |w: &mut PlayState| {
        set_state2(w, 0, PLAYER_STATE2_23);
        update(w, b);
        state2(w) & PLAYER_STATE2_23 != 0
    };
    link(&mut w, away + Vec3::new(200.0, 0.0, 0.0));
    assert!(prompted(&mut w));
    // Not on top of the block, nor in the empty spot's square (30 + 6 from a small one's middle, 50
    // + 6 a large one's), nor far from both.
    stand(&w, bg, DYNA_INTERACT_PLAYER_ABOVE);
    assert!(!prompted(&mut w));
    stand(&w, bg, 0);
    link(&mut w, away + Vec3::new(10.0, 0.0, 10.0));
    assert!(!prompted(&mut w));
    link(&mut w, LAVA_ROOM + Vec3::new(5000.0, 0.0, 0.0));
    assert!(!prompted(&mut w));

    // The ocarina out by it: the free play, and it listens. The staff read (0xFE), then the song:
    // 110 frames.
    link(&mut w, away + Vec3::new(200.0, 0.0, 0.0));
    set_state2(&mut w, PLAYER_STATE2_24, 0);
    update(&mut w, b);
    set_state2(&mut w, 0, PLAYER_STATE2_24);
    assert_eq!(get::<ObjWarp2block>(&w, b).func_168, warp2::SongObserver::WaitForSong);
    w.msg_ctx.ocarina_mode = 1;
    w.msg_ctx.last_played_song = 0xFE;
    update(&mut w, b);
    w.msg_ctx.last_played_song = 10;
    updates(&mut w, b, 110);
    assert_eq!((get::<ObjWarp2block>(&w, b).unk_16e, get::<ObjWarp2block>(&w, b).unk_16c), (1, 0));
    let effects = |w: &PlayState| all::<oot_actors::demo_effect::DemoEffect>(w).len();
    let before = effects(&w);
    update(&mut w, b);
    // Two effects, 0xA0 frames less this one, the 12 to the swap less this one.
    assert_eq!(effects(&w), before + 2);
    let e = get::<ObjWarp2block>(&w, b);
    assert_eq!((e.unk_16c, e.unk_170), (0x9F, 11));
    updates(&mut w, b, 10);
    assert_eq!(pos(&w, b), home);
    assert!(!w.flags.get_switch(0x20));
    update(&mut w, b);
    // Swapped: the flag set, each keeping bit 15.
    assert_eq!((pos(&w, b), pos(&w, spot)), (away, home));
    assert!(w.flags.get_switch(0x20));
    assert!(w.actors.actor(b).unwrap().params < 0 && w.actors.actor(spot).unwrap().params >= 0);
    // The chime as unk_16C is 0x32: 0x9F after the first, so 0x9F - 0x32 = 109 more to get there,
    // and read on the next: the 110th; 11 have gone.
    updates(&mut w, b, 98);
    assert_eq!(sfx(&w, oot_game::audio::sfx::NA_SE_SY_TRE_BOX_APPEAR), 0);
    update(&mut w, b);
    assert_eq!(sfx(&w, oot_game::audio::sfx::NA_SE_SY_TRE_BOX_APPEAR), 1);

    // Come back with the flag set: it starts on the spot. Swapped again, home, the flag clear.
    let mut w = temple(&a, 1, &[0x20], LAVA_ROOM);
    let (b, spot) = warp2_pair(&w);
    assert_eq!((pos(&w, b), pos(&w, spot)), (away, home));
    assert!(get::<ObjWarp2block>(&w, b).drawn && w.flags.get_switch(0x20));
    let mut this = w.actors.take(b).unwrap();
    this.as_any_mut().downcast_mut::<ObjWarp2block>().unwrap().swap_with_child(&mut w);
    w.actors.put_back(b, this);
    assert_eq!((pos(&w, b), w.flags.get_switch(0x20)), (home, false));
}
