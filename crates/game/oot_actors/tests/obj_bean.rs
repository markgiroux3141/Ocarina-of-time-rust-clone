//! `Obj_Bean`: the magic bean planted, watered, and the adult's beanstalk lift.
//!
//! Expected values from the C: `func_80B8FE00` (60 frames of looking); `func_80B8FEAC` (the leaves up
//! by 0.01 a frame from 0.01 to 0.16672663); `ObjBean_GrowWaterPhase1` to `5` (50 frames shaken, up
//! 0.8 a frame for 100, three fairies 30 frames later, down again); `ObjBean_FollowPath`, its speeds by
//! `rot.z & 3`; `ObjBean_CheckForHorseTrample` (a horse within 100) and its 100 and 30 frames.

mod common;

use std::sync::Arc;

use eng_input::pad::{BTN_CDOWN, PadState};
use glam::Vec3;
use oot_actors::obj_bean::*;
use oot_actors::{PlayExt, en_elf::EnElf};
use oot_game::actor_ctx::ActorHandle;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_BEAN_GENERIC, CAM_SET_BEAN_LOST_WOODS, CAM_SET_NORMAL0};
use oot_game::env::clock_time;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const NONE: PadState = PadState { button: 0, stick_x: 0, stick_y: 0 };

fn enter(entrance: &str, preset: &str) -> Option<(PlayState, ActorHandle)> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    let a: Arc<GameAssets> = oot_actors::game_assets(pack).expect("the pack's tables");
    let e = a.scenes.entrance_index(entrance).unwrap();
    let mut save = SaveContext::new(e, false, clock_time(12, 0) as u16);
    save.apply_preset(preset).unwrap();
    save.day_time = clock_time(12, 0) as u16;
    save.night_flag = false;
    let mut w = oot_actors::play_entrance(a, common::data()?, common::rules()?, save).expect("Play_Init");
    frames(&mut w, NONE, 30);
    let h = w.actors.all().into_iter().find(|&h| w.actors.downcast::<ObjBean>(h).is_some()).expect("Obj_Bean");
    Some((w, h))
}

fn frames(w: &mut PlayState, pad: PadState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(pad, pad));
    }
}

/// One update of the actor alone.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn bean(w: &PlayState, h: ActorHandle) -> &ObjBean {
    w.actors.downcast::<ObjBean>(h).expect("Obj_Bean")
}

fn until(w: &mut PlayState, h: ActorHandle, action: Action, n: usize) -> usize {
    for i in 0..n {
        if bean(w, h).action == action {
            return i;
        }
        frames(w, NONE, 1);
    }
    panic!("not {action:?} but {:?}", bean(w, h).action);
}

#[test]
fn a_bean_is_planted_and_grows_its_leaves() {
    let Some((mut w, h)) = enter("ENTR_ZORAS_RIVER_0", "beans") else { return };
    let at = bean(&w, h).actor.world_pos;
    let beans = w.save.ammo(oot_game::item::ITEM_MAGIC_BEAN);
    assert_eq!((beans, bean(&w, h).action), (10, Action::WaitForBean));
    w.place_player(at + Vec3::new(30.0, 0.0, 0.0), -0x4000);
    frames(&mut w, NONE, 5);
    w.tick_with(scripted_input(NONE, PadState { button: BTN_CDOWN, stick_x: 0, stick_y: 0 }));
    until(&mut w, h, Action::Planted, 60);
    assert_eq!(w.save.ammo(oot_game::item::ITEM_MAGIC_BEAN), 9);
    assert!(w.flags.get_switch(3));
    assert_eq!(until(&mut w, h, Action::LeavesGrow, 100), 60);
    // Across by 0.00113 from 0.01 to 0.03569199: 23 frames, the slower of the two.
    let grown = until(&mut w, h, Action::LeavesFlatten, 60);
    assert_eq!(grown, 23);
    until(&mut w, h, Action::WaitForWater, 60);
    assert_eq!(bean(&w, h).actor.scale.x, 0.1);
    assert_eq!(bean(&w, h).transform_func, Leaves::Still);
}

#[test]
fn the_rain_grows_it_once_for_three_fairies() {
    let Some((mut w, h)) = enter("ENTR_ZORAS_RIVER_0", "beans") else { return };
    w.actors.downcast_mut::<ObjBean>(h).unwrap().action = Action::LeavesSettle;
    until(&mut w, h, Action::WaitForWater, 10);
    let home = bean(&w, h).actor.home_pos;
    w.place_player(home + Vec3::new(40.0, 0.0, 0.0), -0x4000);
    // Item_DropCollectible's ITEM00_FLEXIBLE is a fairy (En_Elf).
    let fairies = |w: &PlayState| w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnElf>(h).is_some()).count();
    frames(&mut w, NONE, 3);
    let before = fairies(&w);
    let rain = |w: &mut PlayState, h, action, n| {
        for i in 0..n {
            if bean(w, h).action == action {
                return i;
            }
            w.flags_set_env(5);
            frames(w, NONE, 1);
        }
        panic!("not {action:?} but {:?}", bean(w, h).action);
    };
    rain(&mut w, h, Action::GrowWaterPhase1, 5);
    assert!(w.active_cam_id != CAM_ID_MAIN, "one-point 2210");
    assert_eq!(rain(&mut w, h, Action::GrowWaterPhase2, 100), 50);
    // 0.001 a frame to 0.1, in f32.
    let up = rain(&mut w, h, Action::GrowWaterPhase3, 120);
    assert!((100..=101).contains(&up), "{up}");
    assert!((bean(&w, h).actor.world_pos.y - home.y - 80.0).abs() < 1.0);
    rain(&mut w, h, Action::GrowWaterPhase4, 80);
    assert_eq!(fairies(&w), before + 3);
    rain(&mut w, h, Action::WaitForWater, 300);
    assert_eq!(bean(&w, h).stalk_size_multiplier, 0.0);
    // Watered: not again.
    for _ in 0..60 {
        w.flags_set_env(5);
        frames(&mut w, NONE, 1);
        assert_eq!(bean(&w, h).action, Action::WaitForWater);
    }
}

#[test]
fn the_lift_flies_its_path_and_waits_for_him_to_step_off() {
    let Some((mut w, h)) = enter("ENTR_ZORAS_RIVER_0", "beanstalks") else { return };
    let b = bean(&w, h);
    // spot03's rot.z 2: BEAN_SPEEDS[2], 30 a frame.
    assert_eq!((b.action, b.unk_1f6, b.path_count as usize), (Action::WaitForPlayer, 2, w.setup_path_list()[2].count() - 1));
    let start = b.path_points;
    let on = b.actor.world_pos + Vec3::Y * 20.0;
    w.place_player(on, 0);
    until(&mut w, h, Action::Fly, 20);
    assert_eq!(w.camera_mut(CAM_ID_MAIN).unwrap().setting, CAM_SET_BEAN_GENERIC);
    let mut fastest = 0.0_f32;
    let mut far = 0.0_f32;
    for _ in 0..4000 {
        if bean(&w, h).action != Action::Fly {
            break;
        }
        let b = bean(&w, h);
        fastest = fastest.max(b.actor.speed_xz);
        far = far.max(b.path_points.distance(start));
        assert!(w.player().actor.world_pos.distance(b.actor.world_pos) < 80.0, "Link carried");
        frames(&mut w, NONE, 1);
    }
    let b = bean(&w, h);
    assert_eq!((b.action, b.path_points), (Action::WaitForStepOff, start));
    assert!(fastest > 10.0 && fastest <= 30.0 && far > 300.0, "{fastest} {far}");
    assert_eq!(w.camera_mut(CAM_ID_MAIN).unwrap().setting, CAM_SET_NORMAL0);
}

#[test]
fn the_lost_woods_have_their_own_camera() {
    // Spawned as room 5's (0x0204, rot.z 1), its room not beside the entrance's.
    let Some((mut w, _)) = enter("ENTR_KOKIRI_FOREST_0", "beanstalks") else { return };
    w.scene_id = 0x5B;
    let start = w.player().actor.world_pos;
    w.flags.set_switch(4);
    let h = w.actor_spawn(ACTOR_OBJ_BEAN, start, [0, 0, 1], 0x0004).unwrap();
    let on = bean(&w, h).actor.world_pos + Vec3::Y * 20.0;
    w.place_player(on, 0);
    until(&mut w, h, Action::Fly, 20);
    assert_eq!(w.camera_mut(CAM_ID_MAIN).unwrap().setting, CAM_SET_BEAN_LOST_WOODS);
}

#[test]
fn a_horse_tramples_it_and_it_grows_back() {
    let Some((mut w, h)) = enter("ENTR_LAKE_HYLIA_0", "beanstalks") else { return };
    let at = bean(&w, h).actor.world_pos;
    w.object_ctx.spawn(w.assets.as_ref().unwrap().scenes.object_id("object_horse").unwrap());
    let horse = w.actor_spawn(oot_game::horse::ACTOR_EN_HORSE, at + Vec3::new(60.0, 0.0, 0.0), [0; 3], 1).expect("En_Horse");
    // The lift is far from Link and culled: update it where it is.
    let step = |w: &mut PlayState, n: usize| {
        for _ in 0..n {
            update(w, h);
        }
    };
    step(&mut w, 1);
    assert_eq!((bean(&w, h).action, bean(&w, h).state_flags & BEAN_STATE_DRAW_PLANT), (Action::Trampled, 0));
    step(&mut w, 1);
    assert_eq!((bean(&w, h).action, bean(&w, h).timer), (Action::Gone, 100));
    // The horse there: its 100 frames start again each frame.
    step(&mut w, 150);
    assert_eq!((bean(&w, h).action, bean(&w, h).timer), (Action::Gone, 100));
    w.actors.actor_mut(horse).unwrap().world_pos += Vec3::X * 1000.0;
    step(&mut w, 100);
    assert_eq!((bean(&w, h).action, bean(&w, h).timer), (Action::GrowBack, 30));
    step(&mut w, 30);
    assert_eq!(bean(&w, h).action, Action::WaitForPlayer);
}
