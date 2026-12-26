//! GAME-18's runs: the cell (`Route::GerudoCapture`), the Requiem of Spirit (`Route::Requiem`) and
//! its warp, the Silver Gauntlets and Nabooru taken (`Route::NabooruCaptured`), Twinrova's intro,
//! and the way out to the Spirit Medallion.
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

/// `SCENE_DESERT_COLOSSUS`, `SCENE_GERUDOS_FORTRESS` (`scene_table.h`).
const SCENE_DESERT_COLOSSUS: u16 = 0x5C;
const SCENE_GERUDOS_FORTRESS: u16 = 0x5D;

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
fn caught_and_thrown_into_the_cell() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::GerudoCapture, |_| {});
    assert_eq!(steps(&run), vec![Step::CaptureBegun, Step::Captured]);
    // sEntranceCutsceneTable: EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL (0xC7); the script's text.
    assert!(w.save.get_event_chk_inf(0xC7));
    assert!(run.texts.iter().any(|t| format!("{t:x?}").contains("6006")), "{:x?}", run.texts);
    assert_eq!(w.scene_id, SCENE_GERUDOS_FORTRESS);
    // The script drops him from 1147 to the cell's floor, 693.
    assert!((w.player().actor.world_pos.y - 693.0).abs() < 45.0, "{:?}", w.player().actor.world_pos);
}

#[test]
fn sheik_teaches_the_requiem() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::Requiem, |_| {});
    assert_eq!(steps(&run), vec![Step::RequiemLesson, Step::RequiemPlayed, Step::RequiemLearned]);
    // Cutscene_HandleConditionalTriggers' EVENTCHKINF_AC; CS_DEST_DESERT_COLOSSUS_FROM_REQUIEM:
    // ENTR_DESERT_COLOSSUS_4.
    assert!(w.save.get_event_chk_inf(0xAC) && w.save.check_quest_item(oot_game::item::QUEST_SONG_MINUET + 3));
    assert_eq!(Some(w.save.entrance_index), a.scenes.entrance_index("ENTR_DESERT_COLOSSUS_4"));
}

#[test]
fn the_requiem_warps_to_the_colossus() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::RequiemWarp, |_| {});
    assert_eq!(steps(&run), vec![Step::OcarinaOut, Step::RequiemWarpPlayed, Step::RequiemWarpOut, Step::RequiemWarped]);
    assert_eq!((w.scene_id, Some(w.save.entrance_index)), (SCENE_DESERT_COLOSSUS, a.scenes.entrance_index("ENTR_DESERT_COLOSSUS_5")));
}

#[test]
fn the_silver_gauntlets_and_nabooru_taken() {
    let Some(a) = assets() else { return };
    let mut witches = false;
    let (w, run) = run(&a, Route::NabooruCaptured, |w| {
        witches |= w.save.scene_layer == 5 && w.actors.all().into_iter().filter(|&h| w.actors.downcast::<oot_actors::en_tr::EnTr>(h).is_some()).count() == 2;
    });
    assert_eq!(steps(&run), vec![Step::SilverGauntletsTaken, Step::NabooruTaken, Step::AfterNabooru]);
    assert!(witches, "Koume and Kotake");
    // Item_Give(ITEM_STRENGTH_SILVER_GAUNTLETS): UPG_STRENGTH 2.
    assert_eq!(w.save.inventory.upgrades >> 6 & 7, 2);
    // CS_DEST_DESERT_COLOSSUS_FROM_NABOORU_CAPTURE.
    assert_eq!(Some(w.save.entrance_index), a.scenes.entrance_index("ENTR_DESERT_COLOSSUS_6"));
}

#[test]
fn koume_and_kotake_show_themselves() {
    let Some(a) = assets() else { return };
    let (_, run) = run(&a, Route::SpiritBoss, |_| {});
    assert_eq!(steps(&run), vec![Step::TwinrovaIntro, Step::TwinrovaFight]);
}

#[test]
fn the_way_out_to_the_spirit_medallion() {
    let Some(a) = assets() else { return };
    let mut medal = false;
    let (w, run) = run(&a, Route::SpiritMedallion, |w| {
        medal |= w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).any(|x| x.id == oot_actors::demo_effect::ACTOR_DEMO_EFFECT && x.params & 0xFF == 0x0C);
    });
    assert_eq!(steps(&run), vec![Step::WarpEntered, Step::WarpedOut, Step::Chamber, Step::SixMedallions, Step::AfterSpiritTemple]);
    // The Chamber's gSpiritMedallionCs (DEMO_EFFECT_MEDAL_SPIRIT), then, the Shadow Medallion held,
    // CS_INDEX_1 there, and CS_DEST_FROM_RAURU_FINAL_MESSAGE_CONDITIONAL: EVENTCHKINF_C8 not set,
    // ENTR_DESERT_COLOSSUS_8.
    assert!(medal);
    assert!(w.save.check_quest_item(3));
    assert_eq!(w.scene_id, SCENE_DESERT_COLOSSUS);
    assert_eq!(Some(w.save.entrance_index), a.scenes.entrance_index("ENTR_DESERT_COLOSSUS_8"));
}
