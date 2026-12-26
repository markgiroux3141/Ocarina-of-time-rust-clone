//! GAME-19 against the C: Ganon's Tower falling (`z_demo_gt.c`'s six parts), in `ganon_demo`'s layer
//! 4 with `gGanonCastleCollapseCs`. Expected values are worked out from the C and the script in the
//! comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::demo_gt::{ACTOR_DEMO_GT, DemoGt};
use oot_game::actor_ctx::ActorHandle;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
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
/// `ENTR_GANON_BOSS_0`, layer `layer` (4: cutscene index 0xFFF0).
fn enter(a: &Arc<GameAssets>, cutscene: bool) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_GANON_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("castle-escape").unwrap();
    // The first time in, the collapse plays; after it, the fight's layer.
    save.set_event_chk_inf(0xC7);
    if cutscene {
        save.cutscene_index = 0xFFF0;
    }
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}
fn piece(w: &PlayState, params: i16) -> ActorHandle {
    *w.actors.all().iter().find(|&&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_DEMO_GT && a.params == params && !a.killed)).expect("the piece")
}
fn gt(w: &PlayState, params: i16) -> &DemoGt {
    w.actors.downcast(piece(w, params)).unwrap()
}
fn draws(w: &PlayState, params: i16) -> usize {
    let a = w.actors.get(piece(w, params)).unwrap();
    let mut out = DrawOut::default();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, glam::Mat4::IDENTITY), &mut out);
    out.opa.len() + out.xlu.len()
}

/// `DemoGt_IsCutsceneLayer`: gone from the fight's layer, though its room places eleven.
#[test]
fn only_in_the_cutscene() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, false);
    idle(&mut w, 2);
    assert!(w.save.scene_layer < 4, "{} {:x}", w.save.scene_layer, w.save.cutscene_index);
    assert!(!w.actors.all().iter().any(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_DEMO_GT && !a.killed)));
}

/// The script's cues: which piece goes when, how far over, where to.
#[test]
fn the_tower_falls_as_the_script_says() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, true);
    idle(&mut w, 5);
    // Scale 0.1, the shake's half unit: `Math_CosS(0x8000 * n) * 0.5`, so within half of its place.
    let g = gt(&w, 0);
    assert_eq!(g.actor.scale, Vec3::splat(0.1));
    assert_eq!((g.update_mode, g.draw_config), (0, 1));
    assert!((g.actor.world_pos.y - 1625.0).abs() <= 0.5, "{}", g.actor.world_pos.y);
    // func_8097F280 before frame 160: (100, 255, 200) and (255, 120, 100), the scrolls apart by one a frame.
    assert_eq!((g.unk_178, g.unk_188), ([100, 255, 200], [255, 120, 100]));
    assert_eq!(g.unk_198[0], -g.unk_198[1]);
    // The inside's and the outside's channels start at cue 2.
    assert_eq!((gt(&w, 1).update_mode, gt(&w, 2).update_mode), (9, 10));
    assert!(gt(&w, 1).bg < 50 && gt(&w, 2).bg < 50);
    // The tower's two draws, a piece's one.
    assert_eq!([draws(&w, 0), draws(&w, 1), draws(&w, 2), draws(&w, 5), draws(&w, 23)], [2, 1, 1, 1, 1]);
    // Walkway 24 (channel 9): cue 2 from frame 151; 23 (channel 7) from 171.
    let to = |w: &mut PlayState, f: u16| {
        for _ in 0..2000 {
            if w.cs_ctx.frames >= f {
                break;
            }
            idle(w, 1);
        }
        assert_eq!(w.cs_ctx.frames, f);
    };
    to(&mut w, 150);
    assert_eq!((gt(&w, 24).update_mode, gt(&w, 23).update_mode, gt(&w, 24).unk_172), (7, 6, 0));
    to(&mut w, 160);
    assert_eq!((gt(&w, 24).update_mode, gt(&w, 23).update_mode), (15, 6));
    // func_809820E0: 100, then 100 + 100 * 0.048 + 100 = 204, ...: always more.
    let first = gt(&w, 24).unk_172;
    assert!(first >= 204, "{first}");
    to(&mut w, 260);
    // Pillar 5 (channel 4): cue 3 from 250, toppling. Grey after frame 170.
    assert_eq!(gt(&w, 5).update_mode, 16);
    assert_eq!((gt(&w, 0).unk_178, gt(&w, 0).unk_188), ([100; 3], [100; 3]));
    assert_eq!(gt(&w, 24).unk_172, 0x4000);
    // DemoGt_Draw4: drawn till frame 300.
    assert_eq!(draws(&w, 5), 1);
    to(&mut w, 301);
    assert_eq!(draws(&w, 5), 0);
    // The tower, moving from cue 2's start at 521, leans to 0x250 at most, and sinks to 100.
    to(&mut w, 1090);
    let g = gt(&w, 0);
    assert_eq!((g.update_mode, g.unk_172), (8, 0x250));
    assert!((g.actor.world_pos.y - 100.0).abs() <= 0.5, "{}", g.actor.world_pos.y);
    // Pillars 6 and 7: cue 3 from 790 and 930.
    assert_eq!((gt(&w, 6).update_mode, gt(&w, 7).update_mode), (17, 18));
    assert_eq!(gt(&w, 6).unk_172, 0x4000);
}

/// `DemoGt_Update17` and `18` alone: `s16` steps of `(tilt * 0.048 + 50)` and `(tilt * 0.005 + 50)`.
#[test]
fn a_pillar_topples_faster_and_faster() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, true);
    idle(&mut w, 2);
    for (params, mode, want) in [(6, 17, [50, 102, 156]), (7, 18, [50, 100, 150])] {
        let h = piece(&w, params);
        w.actors.downcast_mut::<DemoGt>(h).unwrap().update_mode = mode;
        let got: Vec<i16> = (0..3)
            .map(|_| {
                idle(&mut w, 1);
                gt(&w, params).unk_172
            })
            .collect();
        // 0 -> 50; 50 * 0.048 + 50 = 52.4 -> 52; 102 * 0.048 + 50 = 54.9 -> 54. 50 * 0.005 + 50 = 50.25 -> 50;
        // 100 * 0.005 + 50 = 50.5 -> 50.
        assert_eq!(got, want);
    }
}
