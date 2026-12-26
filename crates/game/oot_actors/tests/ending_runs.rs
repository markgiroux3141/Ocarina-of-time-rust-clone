//! GAME-19's runs: the Light Arrows in the Temple of Time (`Route::LightArrows`), and the ending
//! (`Route::Ending`) from the Chamber after Ganon to "The End", each script's destination leading to
//! the next.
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
fn zelda_unveiled_and_the_light_arrows() {
    let Some(a) = assets() else { return };
    let mut layers: Vec<u32> = Vec::new();
    let (w, run) = run(&a, Route::LightArrows, |w| {
        if layers.last() != Some(&(w.save.scene_layer as u32)) {
            layers.push(w.save.scene_layer as u32);
        }
    });
    assert_eq!(steps(&run), vec![Step::SheikUnveiled, Step::LightArrowsGiven, Step::AfterLightArrows]);
    // Cutscene_HandleConditionalTriggers: EVENTCHKINF_C4. The arrows on layer 14, then the adult's own 2.
    assert!(w.save.get_event_chk_inf(0xC4));
    assert_eq!((layers.first(), layers.contains(&14)), (Some(&12), true), "{layers:?}");
}

#[test]
fn the_ending_plays_to_the_end() {
    let Some(a) = assets() else { return };
    let mut seen: Vec<String> = Vec::new();
    let (w, run) = run(&a, Route::Ending, |w| {
        let at = format!("{} {}", w.scene.as_ref().map(|s| s.short_name().to_string()).unwrap_or_default(), w.save.scene_layer);
        if seen.last() != Some(&at) {
            seen.push(at);
        }
    });
    assert_eq!(steps(&run), vec![Step::GanonSealed, Step::OcarinaReturned, Step::CreditsRoll, Step::RanchDance, Step::TheEnd]);
    // The Chamber, the clouds, the ocarina given back; then the credits' stops in the order of
    // their destinations, the ranch's dance in five shots, the Temple of Time and the courtyard.
    let stops = [
        "kenjyanoma 6", "hiral_demo 12", "spot00 11", "spot09 6", "spot12 5", "spot01 8", "spot16 7", "spot18 5", "spot06 5", "spot07 4",
        "spot04 10", "spot04 11", "spot00 9", "spot20 6", "spot20 7", "spot20 8", "spot20 9", "spot20 11", "spot20 10", "spot16 8",
        "tokinoma 5", "nakaniwa 4",
    ];
    assert_eq!(seen, stops);
    // The courtyard's script never ends: it holds "The End" until the console is turned off.
    assert_ne!(w.cs_ctx.state, 0);
}
