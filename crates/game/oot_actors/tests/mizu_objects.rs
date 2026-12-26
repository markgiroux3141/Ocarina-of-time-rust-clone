//! GAME-16 against the C: the Water Temple's set pieces (`ovl_Bg_Mizu_*`, `z_en_stream.c`), as the
//! original places them (`ootx scene-info --scene MIZUsin`), and the Iron Boots in its water.
//!
//! Adult Link enters at `ENTR_WATER_TEMPLE_0` on a `water-temple` save, and the room changes to the one
//! tested. Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with the switches and
//! hits set for it: nothing is walked or fought. Expected values are worked out from the C in the
//! comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::bg_mizu_bwall::BgMizuBwall;
use oot_actors::bg_mizu_movebg::BgMizuMovebg;
use oot_actors::bg_mizu_shutter::{self as shutter, BgMizuShutter};
use oot_actors::bg_mizu_water::BgMizuWater;
use oot_actors::en_a_obj::ACTOR_EN_A_OBJ;
use oot_actors::obj_hsblock::ObjHsblock;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::item::EQUIP_TYPE_BOOTS;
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

/// Adult Link in the Water Temple, the sound log on, the switches `flags` set, put at `link` in room
/// `room`.
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_WATER_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("water-temple").unwrap();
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

/// Room 0's middle, over the deep: on the north ledge by the door.
const LEDGE: Vec3 = Vec3::new(-182.0, 780.0, 1200.0);
const WATER: Vec3 = Vec3::new(-180.0, 765.0, -180.0);
/// `WATER_TEMPLE_WATER_F1_FLAG`, `_F2_FLAG`, `_F3_FLAG`.
const F1: i32 = 0x1C;
const F2: i32 = 0x1D;
const F3: i32 = 0x1E;

/// The scene's eight boxes that are the temple's water (`sWaterBoxIndices`).
fn boxes(w: &PlayState) -> Vec<i16> {
    [2, 3, 5, 7, 12, 20, 21, 22].iter().map(|&i| w.col.water_box_surface(i).unwrap()).collect()
}

#[test]
fn a_new_save_s_temple_is_full_and_a_flag_takes_it_down() {
    let Some(a) = assets() else { return };
    // Sram_InitNewSave: sceneFlags[5].swch = 0x40000000, flag 0x1E: the third floor's level.
    let mut w = temple(&a, 0, &[], LEDGE);
    let h = at::<BgMizuWater>(&w, WATER);
    assert_eq!(pos(&w, h).y, 765.0);
    assert_eq!(boxes(&w), [765; 8]);
    assert!(w.flags.get_switch(F3) && !w.flags.get_switch(F1) && !w.flags.get_switch(F2));
    // The platform outside the pillar floats 15 above it (home 780: 780, no lower than 80).
    let p = at::<BgMizuMovebg>(&w, Vec3::new(-180.0, 780.0, 100.0));
    updates(&mut w, p, 1);
    assert_eq!(pos(&w, p).y, 780.0);
    // Zelda's Lullaby at the first floor's triforce sets 0x1C: the old flag cleared, the target
    // -15 - 765 off; the water goes next frame, 5 a frame: 780 / 5 = 156 frames.
    w.flags.set_switch(F1);
    updates(&mut w, h, 1);
    assert!(w.flags.get_switch(F1) && !w.flags.get_switch(F3));
    assert_eq!((get::<BgMizuWater>(&w, h).target_y, pos(&w, h).y), (-15.0, 765.0));
    updates(&mut w, h, 100);
    assert_eq!(pos(&w, h).y, 265.0);
    assert_eq!(boxes(&w), [265; 8]);
    updates(&mut w, p, 1);
    assert_eq!(pos(&w, p).y, 280.0);
    updates(&mut w, h, 56);
    assert_eq!(pos(&w, h).y, -15.0);
    assert_eq!(boxes(&w), [-15; 8]);
    assert!(!get::<BgMizuWater>(&w, h).changing);
    // Its lowest, 700 under home, is over the water now.
    updates(&mut w, p, 1);
    assert_eq!(pos(&w, p).y, 80.0);
    // Up to the second floor's: 445, 92 frames.
    w.flags.set_switch(F2);
    updates(&mut w, h, 93);
    assert_eq!(pos(&w, h).y, 445.0);
    assert!(w.flags.get_switch(F2) && !w.flags.get_switch(F1));
}

#[test]
fn the_dragon_s_mouth_goes_with_the_water() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 0, &[], LEDGE);
    // The boss's room's statue: at home with the water at the third floor, 115.2 down at the first,
    // 1 a frame, its target (`Obj_Hsblock`) with it, not a target of Z.
    let home = Vec3::new(-176.0, 820.0, -1052.0);
    let h = at::<BgMizuMovebg>(&w, home);
    assert_eq!(pos(&w, h), home);
    let target = w.actors.actor(h).unwrap().child.expect("the target in its mouth");
    assert!(w.actors.downcast::<ObjHsblock>(target).is_some());
    let up = pos(&w, target).y;
    w.flags.unset_switch(F3);
    w.flags.set_switch(F1);
    updates(&mut w, h, 100);
    near(pos(&w, h).y, 720.0);
    near(pos(&w, target).y, up - 100.0);
    updates(&mut w, h, 16);
    near(pos(&w, h).y, 820.0 - 115.2);
    updates(&mut w, h, 5);
    near(pos(&w, h).y, 820.0 - 115.2);
}

#[test]
fn a_room_s_own_water_and_its_statue_by_switches() {
    let Some(a) = assets() else { return };
    // Room 3's (0x1A02): 85 up by switch 0x1A, 1 a frame, box 6; the statue (0x4FDA) 115.2 up by it.
    let mut w = temple(&a, 3, &[], Vec3::new(-1500.0, 320.0, 860.0));
    let h = at::<BgMizuWater>(&w, Vec3::new(-1700.0, 125.0, 810.0));
    let s = at::<BgMizuMovebg>(&w, Vec3::new(-1697.0, 174.0, 860.0));
    assert_eq!((pos(&w, h).y, w.col.water_box_surface(6)), (125.0, Some(125)));
    w.flags.set_switch(0x1A);
    // One frame to see the flag.
    updates(&mut w, h, 41);
    updates(&mut w, s, 40);
    assert_eq!((pos(&w, h).y, w.col.water_box_surface(6)), (165.0, Some(165)));
    near(pos(&w, s).y, 214.0);
    updates(&mut w, h, 60);
    updates(&mut w, s, 100);
    assert_eq!(pos(&w, h).y, 210.0);
    near(pos(&w, s).y, 174.0 + 115.2);
    w.flags.unset_switch(0x1A);
    updates(&mut w, h, 86);
    assert_eq!(pos(&w, h).y, 125.0);
}

#[test]
fn a_gate_opens_ticks_and_shuts() {
    let Some(a) = assets() else { return };
    // Room 0's (0x1153: large, 5 twenties, switch 0x13) at (-176, 460, 622), upright.
    let mut w = temple(&a, 0, &[], LEDGE);
    let home = Vec3::new(-176.0, 460.0, 622.0);
    let h = at::<BgMizuShutter>(&w, home);
    assert_eq!(get::<BgMizuShutter>(&w, h).timer_max, 100);
    w.flags.set_switch(0x13);
    // Seen; 30 frames of the camera and one more to start; 140 at 4 a frame.
    updates(&mut w, h, 1 + 31);
    assert_eq!((get::<BgMizuShutter>(&w, h).action, pos(&w, h)), (shutter::Action::Move, home));
    updates(&mut w, h, 34);
    near(pos(&w, h).y, 460.0 + 136.0);
    updates(&mut w, h, 1);
    near(pos(&w, h).y, 600.0);
    assert_eq!(get::<BgMizuShutter>(&w, h).action, shutter::Action::WaitForTimer);
    // 100 ticks, the switch cleared.
    updates(&mut w, h, 99);
    assert!(w.flags.get_switch(0x13));
    updates(&mut w, h, 1);
    assert!(!w.flags.get_switch(0x13));
    // Down at 3, 6, 9, 12, 15, 18, 20...: 63 by the sixth, 140 in 10.
    updates(&mut w, h, 6);
    near(pos(&w, h).y, 600.0 - 63.0);
    updates(&mut w, h, 4);
    assert_eq!((get::<BgMizuShutter>(&w, h).action, pos(&w, h)), (shutter::Action::WaitForSwitch, home));
}

#[test]
fn the_floor_breaks_for_good() {
    let Some(a) = assets() else { return };
    // Room 3's floor (0x1600), switch 0x16.
    let home = Vec3::new(-540.0, 0.0, 860.0);
    let mut w = temple(&a, 3, &[], Vec3::new(-540.0, 20.0, 700.0));
    let h = at::<BgMizuBwall>(&w, home);
    let pieces = |w: &PlayState| w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_A_OBJ && a.home_pos.distance(home) < 80.0)).count();
    let before = pieces(&w);
    get_mut::<BgMizuBwall>(&mut w, h).collider.base.ac_flags |= AC_HIT;
    updates(&mut w, h, 1);
    assert!(w.flags.get_switch(0x16) && !get::<BgMizuBwall>(&w, h).drawn);
    assert_eq!(pieces(&w), before + 15);
    // As the room is next entered: gone already.
    let w = temple(&a, 3, &[0x16], Vec3::new(-540.0, 20.0, 700.0));
    assert!(!get::<BgMizuBwall>(&w, at::<BgMizuBwall>(&w, home)).drawn);
}

#[test]
fn a_hookshot_platform_rides_its_path() {
    let Some(a) = assets() else { return };
    // Room 5's 0x7100: speed 0 (it stands still); 0x76A0 (speed 10 tenths, path 6 from its start).
    let mut w = temple(&a, 5, &[], Vec3::new(-2900.0, 800.0, -180.0));
    let all_: Vec<ActorHandle> = all::<BgMizuMovebg>(&w);
    assert_eq!(all_.len(), 8);
    for h in all_ {
        // schema: the speed's field, checked against what it does.
        let speed = ((w.actors.actor(h).unwrap().params >> 4) & 0xF) as f32 * 0.1;
        let from = pos(&w, h);
        updates(&mut w, h, 1);
        let d = pos(&w, h).distance(from);
        // At most its speed (by the update rate, 3 / 2), or back from its path's end at once.
        assert!(d <= speed * 1.5 + 0.01 || d > 100.0, "{d} by {speed}");
    }
}

#[test]
fn iron_boots_sink_and_walk_the_bottom() {
    let Some(a) = assets() else { return };
    // Out over the deep, north of the pillar, on the water (765; the floor is at -66).
    let mut w = temple(&a, 0, &[], LEDGE);
    // The way in done (PLAYER_CSMODE's walk).
    idle(&mut w, 60);
    let over = Vec3::new(0.0, 765.0, -600.0);
    link_at(&mut w, over);
    let h = w.player.unwrap();
    // Player_UpdateCommon's last position: actor.home.pos.
    w.actors.actor_mut(h).unwrap().home_pos = over;
    idle(&mut w, 40);
    let floats = pos(&w, w.player.unwrap()).y;
    assert!(floats > 690.0, "he swims: {:?} {floats}", w.player().action);
    // The Iron Boots on (EQUIP_VALUE_BOOTS_IRON 2, as the pause menu puts them on).
    let shift = EQUIP_TYPE_BOOTS * 4;
    w.save.equips.equipment = w.save.equips.equipment & !(0xF << shift) | 2 << shift;
    w.player_set_equipment_data();
    idle(&mut w, 60);
    let sunk = pos(&w, w.player.unwrap()).y;
    assert!(sunk < floats - 100.0, "he sinks: {sunk} from {floats}");
    idle(&mut w, 400);
    let p = w.player();
    assert!(p.grounded(), "on the bottom at {}", p.actor.world_pos.y);
    let from = p.actor.world_pos;
    // He walks there, to R_RUN_SPEED_LIMIT 550 (PLAYER_BOOTS_IRON_UNDERWATER's).
    let mut top = 0.0f32;
    for f in run(&mut w, &repeat(stick(0, 80), 30)) {
        top = top.max(f.speed);
    }
    let went = w.player().actor.world_pos.distance(from);
    assert!(went > 20.0 && top > 1.0 && top <= 5.5, "{went} at {top}");
}
