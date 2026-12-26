//! GAME-17's runs: Kakariko burning and the Nocturne of Shadow (`Route::Nocturne`, on `nocturne`),
//! its warp (`Route::NocturneWarp`, on `shadow-temple`), Bongo Bongo's intro, and the way out to the
//! Shadow Medallion.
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

/// `SCENE_GRAVEYARD` (`scene_table.h`: 0x53).
const SCENE_GRAVEYARD: u16 = 0x53;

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
fn kakariko_burns_and_sheik_teaches_the_nocturne() {
    let Some(a) = assets() else { return };
    let mut sheik = false;
    let (w, run) = run(&a, Route::Nocturne, |w| {
        sheik |= w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<oot_actors::en_xc::EnXc>(h)).any(|x| x.action == oot_actors::en_xc::SHEIK_ACTION_CONTORT);
    });
    assert_eq!(steps(&run), vec![Step::VillageBurning, Step::NocturnePlayed, Step::NocturneLearned]);
    assert!(sheik, "she's thrown about");
    // Cutscene_HandleEntranceTriggers' EVENTCHKINF_AA; the song, and CS_DEST_KAKARIKO_VILLAGE_FROM_NOCTURNE:
    // ENTR_KAKARIKO_VILLAGE_13, EVENTCHKINF_54.
    assert!(w.save.get_event_chk_inf(0xAA) && w.save.get_event_chk_inf(0x54));
    assert!(w.save.check_quest_item(oot_game::item::QUEST_SONG_MINUET + 4));
    assert_eq!(Some(w.save.entrance_index), a.scenes.entrance_index("ENTR_KAKARIKO_VILLAGE_13"));
}

#[test]
fn the_nocturne_warps_to_the_graveyard() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::NocturneWarp, |_| {});
    assert_eq!(steps(&run), vec![Step::OcarinaOut, Step::NocturneWarpPlayed, Step::NocturneWarpOut, Step::NocturneWarped]);
    // sWarpSongEntrances[4]: ENTR_GRAVEYARD_7.
    assert_eq!((w.scene_id, w.save.entrance_index), (SCENE_GRAVEYARD, 0x568));
}

#[test]
fn bongo_bongo_shows_himself() {
    let Some(a) = assets() else { return };
    let (_, run) = run(&a, Route::ShadowBoss, |_| {});
    assert_eq!(steps(&run), vec![Step::BongoIntro, Step::BongoFight]);
}

#[test]
fn the_way_out_to_the_shadow_medallion() {
    let Some(a) = assets() else { return };
    let mut medal = false;
    let (w, run) = run(&a, Route::ShadowMedallion, |w| {
        medal |= w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).any(|x| x.id == oot_actors::demo_effect::ACTOR_DEMO_EFFECT && x.params & 0xFF == 0x0D);
    });
    assert_eq!(steps(&run), vec![Step::HeartTaken, Step::WarpEntered, Step::WarpedOut, Step::Chamber, Step::AfterShadowTemple]);
    // The Chamber's gShadowMedallionCs (DEMO_EFFECT_MEDAL_SHADOW), then
    // CS_DEST_GRAVEYARD_FROM_CHAMBER_OF_SAGES: ENTR_GRAVEYARD_8 (the Spirit Medallion not held).
    assert!(medal);
    assert!(w.save.check_quest_item(4));
    assert_eq!(w.scene_id, SCENE_GRAVEYARD);
    assert_eq!(Some(w.save.entrance_index), a.scenes.entrance_index("ENTR_GRAVEYARD_8"));
}
