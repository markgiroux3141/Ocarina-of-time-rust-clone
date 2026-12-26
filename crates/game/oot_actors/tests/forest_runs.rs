//! GAME-13 milestones 3 and 4's runs in the Forest Temple, each a debug start in the room it's
//! about: the lift down (`Route::ForestLift`), the bow's chest (`Route::ForestBow`), the eye that
//! straightens the corridor (`Route::ForestTwist`), the well drained (`Route::ForestWell`), the
//! basement's walls and a gate (`Route::ForestBasement`), Phantom Ganon's intro
//! (`Route::ForestBoss`), and his room after him to the Deku Tree Sprout (`Route::ForestMedallion`).
//! No fight is scripted.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use oot_actors::PlayExt;
use oot_actors::playthrough::{Playthrough, Route, Step};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn run(a: &Arc<GameAssets>, route: Route, mut watch: impl FnMut(&PlayState)) -> (PlayState, Playthrough) {
    let e = a.scenes.entrance_index(route.entrance()).unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), route.save(e)).unwrap();
    w.audio.log = Some(Default::default());
    if route.needs_audio() {
        w.audio_side = Some(Box::new(oot_game::audio::offline::OfflineAudio::new(&a.pack.audio_data().unwrap(), false)));
    }
    route.debug_start(&mut w);
    let mut run = Playthrough::for_route(route);
    let mut prev = PadState::default();
    while let Some(p) = run.next(&w) {
        w.tick_with(scripted_input(prev, p));
        prev = p;
        watch(&w);
    }
    eprintln!("steps {:?}", run.steps);
    eprintln!("texts {:x?}", run.texts);
    eprintln!("at {:?} scene {:#x} action {:?} state1 {:#x} cs {}", w.player().actor.world_pos, w.scene_id, w.player().action, w.player().state1, w.player().cs_mode);
    assert!(run.failure.is_none(), "{:?}", run.failure);
    (w, run)
}

fn steps(run: &Playthrough) -> Vec<Step> {
    run.steps.iter().map(|s| s.0).collect()
}

#[test]
fn the_lift_takes_link_to_the_basement() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestLift, |_| {});
    assert_eq!(steps(&run), vec![Step::LiftBoarded, Step::LiftDown]);
    // BgMoriElevator_StopMovement(-779) in room 2; En_Holl 20's plane changes the room on the way.
    assert_eq!(w.room_ctx.cur.num, 17);
    // On its deck, 20 over its origin.
    assert_eq!(w.player().actor.world_pos.y, -759.0);
}

#[test]
fn the_bow_is_in_room_6s_chest() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestBow, |_| {});
    assert_eq!(steps(&run), vec![Step::BowTaken]);
    // En_Box 0xB08C: GI_BOW, treasure flag 0x0C. sGetItemTable's GI_BOW: text 0x31.
    assert!(run.texts.contains(&0x31), "{:x?}", run.texts);
    assert!(w.flags.get_treasure(0x0C));
    assert_eq!(w.save.inv_content(oot_game::item::ITEM_BOW), oot_game::item::ITEM_BOW);
    assert_eq!(w.save.ammo(oot_game::item::ITEM_BOW), 30);
}

#[test]
fn an_arrow_in_the_eye_straightens_the_corridor() {
    let Some(a) = assets() else { return };
    let mut cameras = std::collections::BTreeSet::new();
    let (w, run) = run(&a, Route::ForestTwist, |w| {
        cameras.insert(w.active_cam_id);
    });
    assert_eq!(steps(&run), vec![Step::BowDrawn, Step::TowerEyeShot, Step::CorridorStraight]);
    assert!(w.flags.get_switch(0x20));
    assert!(w.save.ammo(oot_game::item::ITEM_BOW) < 30);
    // One-points 3260 and 3261, one after the other.
    assert!(cameras.len() >= 2, "{cameras:?}");
}

#[test]
fn the_switch_drains_the_well() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestWell, |_| {});
    assert_eq!(steps(&run), vec![Step::WellSwitch, Step::WellDrained]);
    assert_eq!([2, 3, 4].map(|i| w.col.water_box_surface(i)), [Some(-282); 3]);
}

#[test]
fn the_basements_walls_and_a_gate() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestBasement, |_| {});
    assert_eq!(steps(&run), vec![Step::WallsTurned, Step::GateSwitch, Step::BasementGateOpen]);
    assert!(w.flags.get_switch(0x12));
}

#[test]
fn phantom_ganons_intro_starts_on_the_way_back_from_the_middle() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestBoss, |_| {});
    assert_eq!(steps(&run), vec![Step::PhantomGanonIntro, Step::PhantomGanonFight]);
    // 60 + 80 + 50 + 1 + 248 + 100 + 51 + 75 frames (boss_ganondrof's intro test).
    let of = |s: Step| run.steps.iter().find(|x| x.0 == s).unwrap().1;
    let n = of(Step::PhantomGanonFight) - of(Step::PhantomGanonIntro);
    assert!((663..=668).contains(&n), "{n}");
    assert_eq!(w.scene_id, 0x14);
}

#[test]
fn from_his_room_to_the_sprout() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::ForestMedallion, |_| {});
    assert_eq!(steps(&run), vec![Step::HeartTaken, Step::WarpEntered, Step::WarpedOut, Step::Chamber, Step::Sprout, Step::AfterForestTemple]);
    // DoorWarp1_AdultWarpOut: the medallion and EVENTCHKINF_48.
    assert!(w.save.check_quest_item(oot_game::item::QUEST_MEDALLION_FOREST) && w.save.get_event_chk_inf(0x48));
    // Saria's texts (z_demo_sa.c, gForestMedallionCs), the medallion's.
    for t in [0x106A, 0x108F, 0x1090, 0x003E, 0x106B] {
        assert!(run.texts.contains(&t), "{t:x} in {:x?}", run.texts);
    }
    assert_eq!(w.scene_id, 0x55);
}
