//! GAME-16's runs: Sheik's Serenade of Water in the Ice Cavern (`Route::Serenade`, a debug start on
//! `ice-cavern`), its warp (`Route::SerenadeWarp`, on `water-temple`), Ruto in the Water Temple, the
//! water down by Zelda's Lullaby, Morpha's intro, and the way out to the Water Medallion.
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

/// `SCENE_LAKE_HYLIA` (`scene_table.h`: 0x57).
const SCENE_LAKE_HYLIA: u16 = 0x57;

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
fn sheik_teaches_the_serenade_over_the_boots() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::Serenade, |_| {});
    assert_eq!(steps(&run), vec![Step::IronBootsTaken, Step::SerenadeLesson, Step::SerenadePlayed, Step::SerenadeLearned]);
    // GI_BOOTS_IRON's OWNED_EQUIP_FLAG(EQUIP_TYPE_BOOTS, EQUIP_INV_BOOTS_IRON); EnXc_SerenadeCS'
    // EVENTCHKINF_52 and song.
    assert!(w.save.get_event_chk_inf(0x52));
    assert_ne!(w.save.inventory.equipment & 1 << 13, 0);
    assert!(w.save.check_quest_item(oot_game::item::QUEST_SONG_MINUET + 2));
}

#[test]
fn the_serenade_warps_to_the_lake() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::SerenadeWarp, |_| {});
    assert_eq!(steps(&run), vec![Step::OcarinaOut, Step::SerenadeWarpPlayed, Step::SerenadeWarpOut, Step::SerenadeWarped]);
    // sWarpSongEntrances[2]: ENTR_LAKE_HYLIA_8.
    assert_eq!((w.scene_id, w.save.entrance_index), (SCENE_LAKE_HYLIA, 0x604));
}

#[test]
fn ruto_goes_up_ahead() {
    use oot_actors::en_ru2::EnRu2;
    let Some(a) = assets() else { return };
    let mut top = f32::MIN;
    let (w, run) = run(&a, Route::WaterRuto, |w| {
        for r in w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnRu2>(h)) {
            top = top.max(r.actor.world_pos.y);
        }
    });
    assert_eq!(steps(&run), vec![Step::AdultRutoMet]);
    assert!(top > 200.0, "she swims up: {top}");
    assert!(w.flags.get_switch(0x10));
}

#[test]
fn the_lullaby_takes_the_water_down() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::WaterLevel, |_| {});
    assert_eq!(steps(&run), vec![Step::OcarinaOut, Step::LullabyAtTheTriforce, Step::WaterDown]);
    // En_Okarina_Tag 0x1C9C's flag 0x1C, and BgMizuWater's own clear of 0x1E.
    assert!(w.flags.get_switch(0x1C) && !w.flags.get_switch(0x1E));
    assert_eq!(w.col.water_box_surface(2), Some(-15));
}

#[test]
fn morpha_shows_herself() {
    let Some(a) = assets() else { return };
    let (_, run) = run(&a, Route::WaterBoss, |_| {});
    assert_eq!(steps(&run), vec![Step::MorphaIntro, Step::MorphaFight]);
}

#[test]
fn the_way_out_to_the_water_medallion() {
    let Some(a) = assets() else { return };
    let mut medal = false;
    let (w, run) = run(&a, Route::WaterMedallion, |w| {
        medal |= w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).any(|x| x.id == oot_actors::demo_effect::ACTOR_DEMO_EFFECT && x.params & 0xFF == 0x0A);
    });
    assert_eq!(
        steps(&run),
        vec![Step::HeartTaken, Step::WarpEntered, Step::WarpedOut, Step::Chamber, Step::LakeRestored, Step::AfterWaterTemple]
    );
    // The Chamber's gWaterMedallionCs (DEMO_EFFECT_MEDAL_WATER), then the lake's layer 4 script
    // (CS_MISC_SET_FLAG_RESTORED_LAKE_HYLIA: EVENTCHKINF_69), then ENTR_LAKE_HYLIA_5.
    assert!(medal);
    assert!(w.save.check_quest_item(2) && w.save.get_event_chk_inf(0x4A) && w.save.get_event_chk_inf(0x69));
    assert_eq!(w.save.entrance_index, 0x4E6);
}
