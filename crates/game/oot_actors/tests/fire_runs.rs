//! GAME-15's runs: Sheik's Bolero of Fire in the crater (`Route::Bolero`, a debug start on
//! `forest-medallion`), the Bolero's warp (`Route::BoleroWarp`, on `fire-temple`), into the Fire Temple
//! and Darunia there, the hammer on the totem, Volvagia's intro and the way out to the Fire
//! Medallion.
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

/// `SCENE_DEATH_MOUNTAIN_CRATER` (`scene_table.h`: 0x61).
const SCENE_DEATH_MOUNTAIN_CRATER: u16 = 0x61;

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
fn sheik_teaches_the_bolero_in_the_crater() {
    use oot_actors::en_xc::{EnXc, SHEIK_ACTION_FADE};
    let Some(a) = assets() else { return };
    let (mut flame, mut faded, mut gone) = (false, false, false);
    let (w, run) = run(&a, Route::Bolero, |w| {
        for x in w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnXc>(h)) {
            flame |= x.flame_actor.is_some();
            faded |= x.action == SHEIK_ACTION_FADE;
        }
        gone |= flame && !w.actors.all().into_iter().any(|h| w.actors.downcast::<EnXc>(h).is_some());
    });
    assert_eq!(steps(&run), vec![Step::BoleroLesson, Step::BoleroPlayed, Step::BoleroLearned]);
    // EnXc_InitFlame: the script's flame, and Sheik gone with it (EnXc_DestroyFlame, frame 1249)
    // before cue 9 (1281) would fade her (EnXc_SetupDisappear).
    assert!(flame && gone && !faded);
    assert!(w.save.get_event_chk_inf(0x51));
    assert!(w.save.check_quest_item(oot_game::item::QUEST_SONG_MINUET + 1));
}

#[test]
fn the_bolero_warps_to_the_crater() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::BoleroWarp, |_| {});
    assert_eq!(steps(&run), vec![Step::OcarinaOut, Step::BoleroWarpPlayed, Step::BoleroWarpOut, Step::BoleroWarped]);
    // sWarpSongEntrances[1]: ENTR_DEATH_MOUNTAIN_CRATER_4, spawn 4 at (0, 441, 0).
    assert_eq!(w.scene_id, SCENE_DEATH_MOUNTAIN_CRATER);
    let p = w.player().actor.world_pos;
    assert!(p.x.abs() < 40.0 && p.z.abs() < 40.0 && (p.y - 441.0).abs() < 40.0, "{p}");
}

#[test]
fn into_the_fire_temple() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::FireTemple, |_| {});
    assert_eq!(steps(&run), vec![Step::FireTempleEntered]);
    // SCENE_FIRE_TEMPLE (0x04): the Goron Tunic on, so no heat timer.
    assert_eq!(w.scene_id, 0x04);
}

#[test]
fn darunia_goes_on_ahead() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::FireDarunia, |_| {});
    assert_eq!(steps(&run), vec![Step::DaruniaGone]);
    assert_eq!(run.texts, [0x3039]);
    assert!(w.save.get_inf_table(0x11A));
}

#[test]
fn the_hammer_knocks_the_totem_away() {
    let Some(a) = assets() else { return };
    let mut shocks = 0;
    let (w, run) = run(&a, Route::FireHammer, |w| shocks += (w.actors.unk_02 == 4) as i32);
    assert_eq!(steps(&run), vec![Step::HammerOut, Step::TotemDown]);
    eprintln!("shocks {shocks}");
    // The totem's flags 0x06 (the head), 0x0C, 0x0D: all three pieces gone.
    let left = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<oot_actors::bg_hidan_dalm::BgHidanDalm>(h).is_some()).count();
    assert_eq!(left, 0);
}

#[test]
fn volvagia_comes_out_of_the_lava() {
    let Some(a) = assets() else { return };
    let (w, run) = run(&a, Route::FireBoss, |_| {});
    assert_eq!(steps(&run), vec![Step::VolvagiaIntro, Step::VolvagiaFight]);
    assert!(w.save.get_event_chk_inf(oot_actors::boss_fd::EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE));
}

#[test]
fn the_way_out_to_the_fire_medallion() {
    let Some(a) = assets() else { return };
    let (mut rubble, mut medal) = (false, false);
    let (w, run) = run(&a, Route::FireMedallion, |w| {
        for x in w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)) {
            rubble |= x.id == oot_actors::efc_erupc::ACTOR_EFC_ERUPC;
            medal |= x.id == oot_actors::demo_effect::ACTOR_DEMO_EFFECT && x.params & 0xFF == 0x09;
        }
    });
    assert_eq!(
        steps(&run),
        vec![Step::HeartTaken, Step::WarpEntered, Step::WarpedOut, Step::AfterVolvagia, Step::Chamber, Step::AfterFireTemple]
    );
    // Kakariko's layer 7 (Efc_Erupc), then the Chamber's gFireMedallionCs (DEMO_EFFECT_MEDAL_FIRE,
    // the medallion), then ENTR_DEATH_MOUNTAIN_CRATER_5.
    assert!(rubble && medal);
    assert!(w.save.check_quest_item(1) && w.save.get_event_chk_inf(0x49));
    assert_eq!(w.save.entrance_index, 0x564);
}
