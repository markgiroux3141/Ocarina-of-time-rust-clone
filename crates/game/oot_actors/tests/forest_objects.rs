//! GAME-13 milestones 3 and 4 against the C: the Forest Temple's set pieces (`ovl_Bg_Mori_*`),
//! `Obj_Blockstop` and `Obj_Ice_Poly`, as the original places them (`ootx scene-info --scene
//! Bmori1`).
//!
//! Adult Link enters at `ENTR_FOREST_TEMPLE_0` on a `minuet` save, and the room changes to the one
//! tested (`Room_RequestNewRoom`). Each test runs one actor's update alone (`Actor_UpdateAll`'s
//! call), with Link put where the test wants him and what stands on a bg actor set as `DynaPoly`
//! would, so nothing is walked and nothing waits on `Rand`. Expected values are worked out from the
//! C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_collision::dyna::{BgActorSource, DYNA_INTERACT_PLAYER_ABOVE, DYNA_INTERACT_PLAYER_ON_TOP};
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::bg_mori_bigst::{self as bigst, BgMoriBigst};
use oot_actors::bg_mori_elevator::{self as elevator, BgMoriElevator};
use oot_actors::bg_mori_hashigo::{self as hashigo, BgMoriHashigo};
use oot_actors::bg_mori_hashira4::{self as hashira4, BgMoriHashira4};
use oot_actors::bg_mori_hineri::{self as hineri, BgMoriHineri};
use oot_actors::bg_mori_idomizu::{self as idomizu, BgMoriIdomizu};
use oot_actors::bg_mori_kaitenkabe::{self as kaitenkabe, BgMoriKaitenkabe};
use oot_actors::bg_mori_rakkatenjo::{self as rakkatenjo, BgMoriRakkatenjo};
use oot_actors::en_box::EnBox;
use oot_actors::obj_blockstop::{self as blockstop, ObjBlockstop};
use oot_actors::obj_ice_poly::{self as ice_poly, ObjIcePoly};
use oot_actors::obj_oshihiki::ObjOshihiki;
use oot_actors::obj_switch::ObjSwitch;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::{SFX_FLAG, SfxPos};
use oot_game::camera::CAM_ID_MAIN;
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

/// Adult Link in the Forest Temple, the sound log on, `flags` set, in room `room`, its actors in and
/// its textures loaded.
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32]) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    for &f in flags {
        w.flags.set_switch(f);
    }
    to_room(&mut w, room);
    w
}

fn to_room(w: &mut PlayState, room: i8) {
    if w.room_ctx.cur.num != room {
        assert!(w.room_request(room));
        idle(w, 1);
        w.room_change_done();
    }
    assert_eq!(w.room_ctx.cur.num, room);
    idle(w, 3);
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

/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}

/// Link standing at `pos`, his entrance walk or cutscene over.
fn in_control(w: &mut PlayState, pos: Vec3) {
    for _ in 0..200 {
        if !w.player_in_cs_mode() {
            return;
        }
        link_at(w, pos);
        idle(w, 1);
    }
    panic!("Link's still held");
}

/// What stands on bg actor `bg` this frame (`dyna.interactFlags`).
fn stand(w: &PlayState, bg: u16, flag: u8) {
    w.col.dyna.unset_all_interact_flags(bg);
    if flag != 0 {
        w.col.dyna.set_interact_flag(bg, flag);
    }
}

/// The times a sound was asked for, at an actor and on the screen's middle.
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn sfx_at(w: &PlayState, h: ActorHandle, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, p)| s == id && p == SfxPos::Actor(h)).count()
}

const LIFT_LOBBY: Vec3 = Vec3::new(119.0, 233.0, -1566.0);

#[test]
fn the_lift_goes_down_with_link_and_is_the_only_one() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, elevator::ROOM_LOBBY, &[]);
    let h = at::<BgMoriElevator>(&w, LIFT_LOBBY);
    let bg = get::<BgMoriElevator>(&w, h).bg;
    // Init: room -1. WaitAfterInit with the flag clear: SetPosition where it was placed.
    let l = get::<BgMoriElevator>(&w, h);
    assert_eq!((l.actor.room, l.actor.world_pos.y, l.action, l.drawn), (-1, 233.0, elevator::Action::SetPosition, true));

    // Link steps on (on it now, not the frame before): to the basement.
    link_at(&mut w, LIFT_LOBBY);
    stand(&w, bg, 0);
    update(&mut w, h);
    stand(&w, bg, DYNA_INTERACT_PLAYER_ON_TOP);
    update(&mut w, h);
    let l = get::<BgMoriElevator>(&w, h);
    assert_eq!((l.action, l.target_y, l.actor.velocity.y), (elevator::Action::Move, -779.0, 0.0));
    // func_808A2008: the speed up by at most 1 a frame (0.1 of 12 to go is more), the step 0.1 of
    // the way, so the speed: 1, 2, 3 down.
    for y in [232.0, 230.0, 227.0] {
        update(&mut w, h);
        assert_eq!(get::<BgMoriElevator>(&w, h).actor.world_pos.y, y);
    }
    assert_eq!(sfx_at(&w, h, elevator::NA_SE_EV_ELEVATOR_MOVE2 - SFX_FLAG), 3);
    // It stops there with its sound.
    let mut n = 0;
    while get::<BgMoriElevator>(&w, h).action == elevator::Action::Move {
        update(&mut w, h);
        n += 1;
        assert!(n < 200);
    }
    let l = get::<BgMoriElevator>(&w, h);
    assert_eq!(l.actor.world_pos.y, -779.0);
    assert_eq!(l.action, elevator::Action::SetPosition);
    assert_eq!(sfx_at(&w, h, elevator::NA_SE_EV_ELEVATOR_STOP), 1);

    // Still room 2 (nobody rode it through the hole) with it below -275: back up to the lobby.
    stand(&w, bg, 0);
    update(&mut w, h);
    assert_eq!(get::<BgMoriElevator>(&w, h).target_y, 233.0);

    // Room 17 places another; this one is there already (sIsSpawned), and comes down to Link (by a
    // switch, not under it).
    link_at(&mut w, Vec3::new(-346.0, -779.0, -1800.0));
    to_room(&mut w, elevator::ROOM_BASEMENT);
    assert_eq!(all::<BgMoriElevator>(&w), vec![h]);
    // First up to the 233 it had set off for, then down.
    idle(&mut w, 400);
    assert_eq!(get::<BgMoriElevator>(&w, h).actor.world_pos.y, -779.0);
}

#[test]
fn the_lift_sinks_with_the_sisters_flag_and_rises_when_its_cleared() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, elevator::ROOM_LOBBY, &[]);
    let h = at::<BgMoriElevator>(&w, LIFT_LOBBY);
    assert_eq!(get::<BgMoriElevator>(&w, h).switch_flag(), 0x1B);
    w.flags.set_switch(0x1B);
    update(&mut w, h);
    assert_eq!(get::<BgMoriElevator>(&w, h).action, elevator::Action::MoveIntoGround);
    // 0.05 of 2: 0.1 down.
    update(&mut w, h);
    assert!((get::<BgMoriElevator>(&w, h).actor.world_pos.y - 232.9).abs() < 1e-3);
    for _ in 0..300 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriElevator>(&w, h).actor.world_pos.y, 73.0);
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);

    // The torches lit again: up, one-points 3230 and 1020.
    w.flags.unset_switch(0x1B);
    update(&mut w, h);
    assert_eq!(get::<BgMoriElevator>(&w, h).action, elevator::Action::MoveAboveGround);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    for _ in 0..300 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriElevator>(&w, h).actor.world_pos.y, 233.0);

    // Loaded with the flag set, it's in the floor.
    let w = temple(&a, elevator::ROOM_LOBBY, &[0x1B]);
    let h = at::<BgMoriElevator>(&w, LIFT_LOBBY);
    assert_eq!(get::<BgMoriElevator>(&w, h).actor.world_pos.y, 73.0);
}

const HALL_1: Vec3 = Vec3::new(-1761.0, 1278.0, -3015.0);
const HALL_2: Vec3 = Vec3::new(1999.0, 1278.0, -3015.0);

#[test]
fn the_twisted_halls_roll_with_link() {
    let Some(a) = assets() else { return };
    // 0x0320, flag 0x20 clear: hineri1, twisted. 0x8521, flag 0x21 set: hineri2a, the other way.
    for (room, home, flags, params, sign) in [(19, HALL_1, &[][..], 0, 1i32), (20, HALL_2, &[0x21][..], 3, -1)] {
        let mut w = temple(&a, room, flags);
        let h = at::<BgMoriHineri>(&w, home);
        let hall = get::<BgMoriHineri>(&w, h);
        assert_eq!((hall.actor.params, hall.action, hall.drawn), (params, hineri::Action::Roll, true));
        assert!(w.col.dyna.is_bg_actor(hall.bg));
        // 1100 - (Link's z - its z), 0 to 1000, times 16.384: at 600, 500 is 0x2000.
        for (z, roll) in [(1200.0, 0), (600.0, 0x2000), (0.0, 0x4000), (-400.0, 0x4000)] {
            link_at(&mut w, home + Vec3::new(0.0, 0.0, z));
            update(&mut w, h);
            assert_eq!(get::<BgMoriHineri>(&w, h).actor.shape_rot.z as i32, roll * sign, "room {room}, Link at {z}");
        }
        assert_eq!(all::<EnBox>(&w).len(), 0, "room {room} has no chest of its own");
    }
}

#[test]
fn the_straight_halls_stay_and_the_first_has_the_boss_keys_chest() {
    let Some(a) = assets() else { return };
    let w = temple(&a, 19, &[0x20]);
    let h = at::<BgMoriHineri>(&w, HALL_1);
    let hall = get::<BgMoriHineri>(&w, h);
    assert_eq!((hall.actor.params, hall.action), (1, hineri::Action::DoNothing));
    // BgMoriHineri_SpawnBossKeyChest: (147, -245, -453) from it.
    let chests = all::<EnBox>(&w);
    assert_eq!(chests.len(), 1);
    assert_eq!(w.actors.actor(chests[0]).unwrap().home_pos, HALL_1 + Vec3::new(147.0, -245.0, -453.0));

    let w = temple(&a, 20, &[]);
    let hall = get::<BgMoriHineri>(&w, at::<BgMoriHineri>(&w, HALL_2));
    assert_eq!((hall.actor.params, hall.action), (2, hineri::Action::DoNothing));
}

#[test]
fn a_watcher_shows_its_hall_twisting_when_the_eye_is_shot() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 11, &[]);
    let h = at::<BgMoriHineri>(&w, HALL_1);
    let hall = get::<BgMoriHineri>(&w, h);
    assert_eq!((hall.actor.params, hall.action, hall.drawn, hall.switch_flag), (0, hineri::Action::Watch, false, 0x20));
    w.flags.set_switch(0x20);
    update(&mut w, h);
    let hall = get::<BgMoriHineri>(&w, h);
    assert_eq!((hall.actor.params, hall.action, hall.drawn), (0, hineri::Action::Twist, true));
    // One-point 3260's 40 frames: the old shape. 3261's: the new one. Then Link's camera, and gone.
    let mut changed = None;
    let mut gone = None;
    for f in 0..200 {
        idle(&mut w, 1);
        let hall = get::<BgMoriHineri>(&w, h);
        if hall.actor.params == 1 && changed.is_none() {
            changed = Some(f);
            assert!(hall.drawn);
            assert_eq!(sfx(&w, hineri::NA_SE_SY_TRE_BOX_APPEAR), 1);
        }
        if !hall.drawn && gone.is_none() {
            gone = Some(f);
        }
    }
    let (changed, gone) = (changed.expect("changed"), gone.expect("gone"));
    assert!((38..=43).contains(&changed), "changed at {changed}");
    assert!((38..=43).contains(&(gone - changed)), "gone {} later", gone - changed);
    let hall = get::<BgMoriHineri>(&w, h);
    assert_eq!((hall.action, w.active_cam_id), (hineri::Action::Watch, CAM_ID_MAIN));
    assert!(sfx(&w, hineri::NA_SE_EV_FLOOR_ROLLING - SFX_FLAG) > 0);
}

#[test]
fn the_courtyards_water_drains_by_the_switch() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 7, &[]);
    let hs = all::<BgMoriIdomizu>(&w);
    assert_eq!(hs.len(), 1);
    let h = hs[0];
    let water = get::<BgMoriIdomizu>(&w, h);
    assert_eq!((water.actor.world_pos, water.actor.room, water.switch_flag()), (Vec3::new(119.0, 184.0, -1820.0), -1, 0x26));
    let level = |w: &PlayState| idomizu::WATER_BOXES.map(|i| w.col.water_box_surface(i).unwrap());
    assert_eq!(level(&w), [184; 3]);

    // The switch: drainTimer 90, then one off each frame; the water moves from 69, the 21st frame.
    w.flags.set_switch(0x26);
    for _ in 0..20 {
        update(&mut w, h);
    }
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    assert_eq!((get::<BgMoriIdomizu>(&w, h).drain_timer, level(&w)), (70, [184; 3]));
    update(&mut w, h);
    // 180.5, an s16 in the water boxes.
    assert_eq!((get::<BgMoriIdomizu>(&w, h).actor.world_pos.y, level(&w)), (180.5, [180; 3]));
    for _ in 0..200 {
        update(&mut w, h);
    }
    assert_eq!(level(&w), [-282; 3]);
    // Its sound while the timer's 69 to 1.
    assert_eq!(sfx(&w, idomizu::NA_SE_EV_WATER_LEVEL_DOWN - SFX_FLAG), 69);

    // Back: from 0 at once.
    w.flags.unset_switch(0x26);
    update(&mut w, h);
    assert_eq!(get::<BgMoriIdomizu>(&w, h).actor.world_pos.y, 0.0);

    // The well's own (room 9) finds this one there; in room 2 it's gone, at its level.
    to_room(&mut w, 9);
    assert_eq!(all::<BgMoriIdomizu>(&w), vec![h]);
    to_room(&mut w, 2);
    assert_eq!(all::<BgMoriIdomizu>(&w), vec![]);
    assert_eq!(level(&w), [184; 3]);
    // And another can come.
    to_room(&mut w, 8);
    assert_eq!(all::<BgMoriIdomizu>(&w).len(), 1);
}

#[test]
fn the_platforms_turn_and_a_gate_rises_on_its_switch() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 14, &[]);
    let h = at::<BgMoriHashira4>(&w, Vec3::new(1999.0, 1058.0, -1322.0));
    let yaw = get::<BgMoriHashira4>(&w, h).actor.shape_rot.y;
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriHashira4>(&w, h).actor.shape_rot.y, yaw.wrapping_add(10 * 0x96));

    // The basement: gates of flags 0x10, 0x11, 0x12; 0x11's open already.
    let mut w = temple(&a, 17, &[0x11]);
    assert_eq!(all::<BgMoriHashira4>(&w).len(), 2);
    let gate = Vec3::new(119.0, -779.0, -1029.0);
    let h = at::<BgMoriHashira4>(&w, gate);
    w.flags.set_switch(0x10);
    for _ in 0..30 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriHashira4>(&w, h).action, hashira4::Action::GateWait);
    update(&mut w, h);
    assert_eq!(get::<BgMoriHashira4>(&w, h).action, hashira4::Action::GateOpen);
    assert_eq!(sfx_at(&w, h, hashira4::NA_SE_EV_METALDOOR_OPEN), 1);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    // 10 a frame to 120 up, and gone.
    for i in 1..=11 {
        update(&mut w, h);
        assert_eq!(w.actors.actor(h).unwrap().world_pos.y, -779.0 + 10.0 * i as f32);
        assert!(!w.actors.actor(h).unwrap().killed);
    }
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn the_ceiling_falls_on_link_and_rises_again() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 15, &[]);
    let h = all::<BgMoriRakkatenjo>(&w)[0];
    let cam = |w: &PlayState| w.game_camera.setting;
    // Nobody near: 21 again each frame.
    for _ in 0..5 {
        update(&mut w, h);
    }
    let c = get::<BgMoriRakkatenjo>(&w, h);
    assert_eq!((c.action, c.timer, c.actor.world_pos.y), (rakkatenjo::Action::Wait, 21, 683.0));
    // Link under it: its timer's 21 frames, the sound with it under 20, the camera from above.
    link_at(&mut w, Vec3::new(1991.0, 403.0, -2520.0));
    for _ in 0..20 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriRakkatenjo>(&w, h).action, rakkatenjo::Action::Wait);
    assert_eq!(cam(&w), rakkatenjo::CAM_SET_FOREST_BIRDS_EYE);
    update(&mut w, h);
    assert_eq!(get::<BgMoriRakkatenjo>(&w, h).action, rakkatenjo::Action::Fall);
    assert_eq!(sfx(&w, rakkatenjo::NA_SE_EV_BLOCKSINK - SFX_FLAG), 20);

    // Four bounces up at 4, 1.5, 0.4 and 0.1, one stone's sound, then 20 frames at 403.
    let mut bounces = vec![];
    for _ in 0..200 {
        let n = get::<BgMoriRakkatenjo>(&w, h).bounce_count;
        update(&mut w, h);
        let c = get::<BgMoriRakkatenjo>(&w, h);
        if c.bounce_count > n {
            assert!(c.actor.world_pos.y >= 403.0);
            bounces.push(c.actor.velocity.y);
        }
        if c.action == rakkatenjo::Action::Rest {
            break;
        }
    }
    assert_eq!(bounces, rakkatenjo::BOUNCE_VEL);
    assert_eq!(sfx(&w, rakkatenjo::NA_SE_EV_STONE_BOUND), 1);
    let c = get::<BgMoriRakkatenjo>(&w, h);
    assert_eq!((c.actor.world_pos.y, c.timer, c.fall_count), (403.0, 20, 1));
    for _ in 0..20 {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriRakkatenjo>(&w, h).action, rakkatenjo::Action::Rise);

    // Link away: CAM_SET_DUNGEON1 (a frame on: Camera_Update lets the setting be changed again).
    idle(&mut w, 1);
    // Up at 683 it waits 100 the next time.
    link_at(&mut w, Vec3::new(1991.0, 403.0, -1700.0));
    for _ in 0..200 {
        update(&mut w, h);
    }
    assert_eq!(cam(&w), 0x04);
    let c = get::<BgMoriRakkatenjo>(&w, h);
    assert_eq!((c.action, c.timer, c.actor.world_pos.y), (rakkatenjo::Action::Wait, 100, 683.0));
}

#[test]
fn the_basements_walls_turn_an_eighth_when_pushed() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 17, &[]);
    let h = all::<BgMoriKaitenkabe>(&w)[0];
    let (bg, home, yaw) = {
        let k = get::<BgMoriKaitenkabe>(&w, h);
        (k.bg, k.actor.world_pos, k.actor.home_rot.y)
    };
    // Link 100 east of its middle, pushing along +z: push x lever arm (-100, 0, 0) is -100 about y,
    // so it turns the negative way.
    let link = home + Vec3::new(100.0, 0.0, 0.0);
    in_control(&mut w, Vec3::new(-346.0, -779.0, -1800.0));
    link_at(&mut w, link);
    let push = |w: &mut PlayState| {
        w.col.dyna.set_unk_150(bg, 0.0);
        w.col.dyna.func_8002DFA4(bg, 1.0, 0);
        update(w, h);
    };
    for _ in 0..28 {
        push(&mut w);
    }
    // One frame's rest starts the count again.
    w.col.dyna.set_unk_150(bg, 0.0);
    update(&mut w, h);
    assert_eq!(get::<BgMoriKaitenkabe>(&w, h).timer, 0);
    for _ in 0..28 {
        push(&mut w);
    }
    assert_eq!(get::<BgMoriKaitenkabe>(&w, h).action, kaitenkabe::Action::Wait);
    push(&mut w);
    let k = get::<BgMoriKaitenkabe>(&w, h);
    assert_eq!((k.action, k.rot_direction), (kaitenkabe::Action::Rotate, -1.0));
    // 0.02 more a frame: 0.02 then 0.06 of a degree.
    update(&mut w, h);
    update(&mut w, h);
    assert!((get::<BgMoriKaitenkabe>(&w, h).rot_ydeg + 0.06).abs() < 1e-5);
    // 45 degrees: 9.3 in the first 30 frames, then 0.6 a frame: 60 more.
    let mut n = 2;
    while get::<BgMoriKaitenkabe>(&w, h).action == kaitenkabe::Action::Rotate {
        link_at(&mut w, link + Vec3::X * 5.0);
        update(&mut w, h);
        assert_eq!(w.actors.actor(w.player.unwrap()).unwrap().world_pos, link, "Link's held");
        n += 1;
        assert!(n < 200);
    }
    assert!((89..=91).contains(&n), "{n} frames");
    let k = get::<BgMoriKaitenkabe>(&w, h);
    assert_eq!((k.actor.shape_rot.y, k.actor.home_rot.y), (yaw.wrapping_sub(0x2000), yaw.wrapping_sub(0x2000)));
    assert_eq!(sfx(&w, kaitenkabe::NA_SE_EV_STONEDOOR_STOP), 1);
}

#[test]
fn a_shot_clasp_drops_its_ladder() {
    let Some(a) = assets() else { return };
    // No room has one: put by hand, over room 2's floor (233 or so).
    let mut w = temple(&a, 2, &[]);
    let pos = Vec3::new(119.0, 233.0 + 300.0, -1100.0);
    let clasp = w.actor_spawn(hashigo::ACTOR_BG_MORI_HASHIGO, pos, [0; 3], hashigo::HASHIGO_CLASP).expect("the clasp");
    let ladder = w.actors.actor(clasp).unwrap().child.expect("its ladder");
    // 6 out (yaw 0: +z) and 210 below.
    assert_eq!(w.actors.actor(ladder).unwrap().world_pos, pos + Vec3::new(0.0, -210.0, 6.0));
    for h in [clasp, ladder, clasp, ladder] {
        update(&mut w, h);
    }
    assert_eq!(get::<BgMoriHashigo>(&w, clasp).action, hashigo::Action::Clasp);
    assert_eq!(get::<BgMoriHashigo>(&w, ladder).action, hashigo::Action::LadderWait);
    get_mut::<BgMoriHashigo>(&mut w, clasp).collider.base.ac_flags |= AC_HIT;
    update(&mut w, clasp);
    assert_eq!(get::<BgMoriHashigo>(&w, clasp).hit_timer, 10);
    update(&mut w, ladder);
    let l = get::<BgMoriHashigo>(&w, ladder);
    assert_eq!((l.action, l.actor.velocity.y, l.actor.gravity), (hashigo::Action::LadderFall, 2.0, -1.0));
    let mut n = 0;
    while get::<BgMoriHashigo>(&w, ladder).action != hashigo::Action::None {
        update(&mut w, ladder);
        n += 1;
        assert!(n < 200, "it comes to rest");
    }
    let l = get::<BgMoriHashigo>(&w, ladder);
    assert_eq!((l.bounce_counter, l.actor.velocity.y, l.actor.world_pos.y), (3, 0.0, l.actor.floor_height));
}

#[test]
fn a_block_on_its_mark_sets_the_flag() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 11, &[]);
    let mark = Vec3::new(-2287.0, 603.0, -1020.0);
    let h = at::<ObjBlockstop>(&w, mark);
    assert_eq!(w.actors.actor(h).unwrap().world_pos.y, 604.0);
    update(&mut w, h);
    assert!(!w.flags.get_switch(5), "nothing on it");
    // Room 11's 0x0542 (large, there until flag 5) put on the mark.
    let block = at::<ObjOshihiki>(&w, Vec3::new(-1967.0, 623.0, -1260.0));
    w.actors.actor_mut(block).unwrap().world_pos = mark;
    let b = get::<ObjOshihiki>(&w, block);
    let r = b.actor.shape_rot;
    let src = BgActorSource { pos: mark, shape_rot: [r.x, r.y, r.z], scale: b.actor.scale, shape_y_offset: b.actor.shape_y_offset };
    let bg = b.dyna_bg_id().expect("a bg actor");
    w.col.dyna.set_source(bg, src);
    w.col.dyna.update_context();
    update(&mut w, h);
    assert!(w.flags.get_switch(5));
    assert!(w.actors.actor(h).unwrap().killed);
    assert_eq!(sfx(&w, blockstop::NA_SE_SY_TRE_BOX_APPEAR), 1);

    // With flag 5 set as the room loads, it isn't there.
    let w = temple(&a, 11, &[5]);
    assert_eq!(all::<ObjBlockstop>(&w).len(), 1, "only 7's");
}

#[test]
fn the_ice_keeps_its_switch_frozen_until_fire_melts_it() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 14, &[]);
    let switch = at::<ObjSwitch>(&w, Vec3::new(1519.0, 1353.0, -1322.0));
    let ices = all::<ObjIcePoly>(&w);
    assert_eq!(ices.len(), 1);
    let h = ices[0];
    assert_eq!(w.actors.actor(h).unwrap().parent, Some(switch));
    w.actors.actor_mut(switch).unwrap().freeze_timer = 0;
    update(&mut w, h);
    assert_eq!(w.actors.actor(switch).unwrap().freeze_timer, 40);

    // Fire: one-point 5120, then as many frames as the hit's damage (2 here: no hit element, so 0,
    // set by hand).
    get_mut::<ObjIcePoly>(&mut w, h).ice_collider.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    assert_eq!(get::<ObjIcePoly>(&w, h).action, ice_poly::Action::Melt);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    get_mut::<ObjIcePoly>(&mut w, h).melt_timer = -2;
    update(&mut w, h);
    update(&mut w, h);
    assert_eq!(get::<ObjIcePoly>(&w, h).melt_timer, 40);
    assert_eq!(sfx_at(&w, h, ice_poly::NA_SE_EV_ICE_MELT), 1);
    // 40 frames: from 0.5 + 39 * 0.0125 of its height down to half, 6 of its alpha a frame.
    update(&mut w, h);
    let i = get::<ObjIcePoly>(&w, h);
    let scale = ice_poly::SCALE[i.actor.params as usize];
    assert!((i.actor.scale.y - scale * 0.9875).abs() < 1e-4);
    assert_eq!(i.alpha, 249);
    for _ in 0..38 {
        update(&mut w, h);
    }
    assert!(!w.actors.actor(h).unwrap().killed);
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn the_stalfos_platform_falls_between_the_fights() {
    let Some(a) = assets() else { return };
    let home = Vec3::new(209.0, 827.0, -3320.0);
    // Its switch flag 0x15 set: down, and nothing to do.
    let w = temple(&a, 6, &[0x15]);
    let b = get::<BgMoriBigst>(&w, at::<BgMoriBigst>(&w, home));
    assert_eq!((b.actor.world_pos.y, b.action), (827.0, bigst::Action::None));

    // Not set, the room not cleared: up, and nothing to do (Link by the lower Stalfos).
    let mut w = temple(&a, 6, &[]);
    let h = at::<BgMoriBigst>(&w, home);
    let b = get::<BgMoriBigst>(&w, h);
    assert_eq!((b.actor.world_pos.y, b.action), (827.0 + bigst::HANG_HEIGHT, bigst::Action::None));

    // Cleared, and Link up there: one Stalfos, counted.
    w.flags.set_clear(6);
    link_at(&mut w, Vec3::new(129.0, 827.0, -3320.0));
    get_mut::<BgMoriBigst>(&mut w, h).action = bigst::Action::WaitForMoriTex;
    update(&mut w, h);
    let b = get::<BgMoriBigst>(&w, h);
    assert_eq!((b.action, b.actor.home_rot.z), (bigst::Action::StalfosFight, 1));
    assert!(w.flags.get_clear(6));
    update(&mut w, h);
    assert_eq!(get::<BgMoriBigst>(&w, h).action, bigst::Action::StalfosFight);
    // Beaten (EnTest_Update takes one off its parent's home.rot.z): it falls.
    get_mut::<BgMoriBigst>(&mut w, h).actor.home_rot.z = 0;
    update(&mut w, h);
    assert_eq!(get::<BgMoriBigst>(&w, h).action, bigst::Action::Fall);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    let mut n = 0;
    while get::<BgMoriBigst>(&w, h).action == bigst::Action::Fall {
        update(&mut w, h);
        n += 1;
        assert!(n < 100);
    }
    let b = get::<BgMoriBigst>(&w, h);
    assert_eq!((b.action, b.actor.world_pos.y, b.wait_timer), (bigst::Action::Landing, 827.0, 18));
    assert_eq!(sfx_at(&w, h, bigst::NA_SE_EV_STONE_BOUND), 1);
    // 18 frames on, the pair.
    for _ in 0..18 {
        update(&mut w, h);
    }
    let b = get::<BgMoriBigst>(&w, h);
    assert_eq!((b.action, b.actor.home_rot.z), (bigst::Action::StalfosPairFight, 2));
    // Both beaten: the flag, but not while Link's held (PLAYER_CSACTION_60, as it landed).
    get_mut::<BgMoriBigst>(&mut w, h).actor.home_rot.z = 0;
    if w.player_in_cs_mode() {
        update(&mut w, h);
        assert!(!w.flags.get_switch(0x15));
        in_control(&mut w, Vec3::new(129.0, 827.0, -3320.0));
        get_mut::<BgMoriBigst>(&mut w, h).actor.home_rot.z = 0;
    }
    // Link on it, too: light setting 6.
    let bg = get::<BgMoriBigst>(&w, h).bg;
    stand(&w, bg, DYNA_INTERACT_PLAYER_ABOVE);
    update(&mut w, h);
    assert!(w.flags.get_switch(0x15));
    assert_eq!(get::<BgMoriBigst>(&w, h).action, bigst::Action::None);
}
