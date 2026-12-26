//! GAME-17 against the C: the Lens of Truth (`Player_UseItem`'s `PLAYER_IA_LENS_OF_TRUTH`,
//! `Actor_DisableLens`, `Actor_DrawAll`'s and `Actor_DrawLensActors`' choices, `Magic_Update`'s
//! `MAGIC_STATE_CONSUME_LENS`) and the rooms' `lensMode` (`Scene_CommandRoomBehavior`).
//!
//! Child Link stands in the Bottom of the Well on a `well-lens` save, the Lens on C-Down.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_CDOWN, PadState};
use oot_actors::bg_haka_megane::BgHakaMegane;
use oot_game::actor_ctx::ActorHandle;
use oot_game::lens::{LENS_MODE_HIDE_ACTORS, LENS_MODE_SHOW_ACTORS, NA_SE_SY_GLASSMODE_OFF, NA_SE_SY_GLASSMODE_ON};
use oot_game::magic::{MAGIC_STATE_CONSUME_LENS, MAGIC_STATE_IDLE};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
/// The Well's room 0, Link in hand.
fn well(a: &Arc<GameAssets>) -> PlayState {
    let mut w = enter(a, "ENTR_BOTTOM_OF_THE_WELL_0", "well-lens");
    idle(&mut w, 60);
    assert!(!w.player_in_cs_mode());
    w
}
/// C-Down pressed and let go.
fn press(w: &mut PlayState) {
    let p = with(PadState::default(), BTN_CDOWN);
    w.tick_with(scripted_input(PadState::default(), p));
    idle(w, 2);
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn walls(w: &PlayState) -> ActorHandle {
    w.actors.all().iter().copied().find(|&h| w.actors.downcast::<BgHakaMegane>(h).is_some()).expect("room 0's false walls")
}

#[test]
fn on_and_off_and_a_point_of_magic_in_eighty_frames() {
    let Some(a) = assets() else { return };
    let mut w = well(&a);
    let magic = w.save.magic;
    assert_eq!((magic, w.save.magic_state), (0x30, MAGIC_STATE_IDLE));
    press(&mut w);
    assert!(w.actors.lens_active && w.lens_drawn == Some(LENS_MODE_HIDE_ACTORS));
    assert_eq!((sfx(&w, NA_SE_SY_GLASSMODE_ON), w.save.magic_state), (1, MAGIC_STATE_CONSUME_LENS));
    // Each point 80 frames after the last (lensMagicConsumptionTimer).
    let mut last = None;
    for f in 0..400 {
        let m = w.save.magic;
        idle(&mut w, 1);
        if w.save.magic != m {
            assert_eq!(m - w.save.magic, 1);
            if let Some(l) = last {
                assert_eq!(f - l, 80);
            }
            last = Some(f);
        }
    }
    assert_eq!(w.save.magic, magic - 5);
    // Off: once by the button (Magic_Reset: not on to MAGIC_STATE_CONSUME_LENS's own end).
    let off = sfx(&w, NA_SE_SY_GLASSMODE_OFF);
    press(&mut w);
    assert!(!w.actors.lens_active && w.lens_drawn.is_none());
    assert_eq!((sfx(&w, NA_SE_SY_GLASSMODE_OFF) - off, w.save.magic_state), (1, MAGIC_STATE_IDLE));
}

#[test]
fn it_goes_off_with_the_magic_and_with_a_cutscene() {
    let Some(a) = assets() else { return };
    let mut w = well(&a);
    press(&mut w);
    w.save.magic = 0;
    idle(&mut w, 1);
    assert!(!w.actors.lens_active);
    idle(&mut w, 1);
    // None left: it won't go on.
    press(&mut w);
    assert!(!w.actors.lens_active && sfx(&w, NA_SE_SY_GLASSMODE_ON) == 1);
    w.save.magic = 10;
    press(&mut w);
    assert!(w.actors.lens_active);
    // Taken off its button.
    let kept = std::mem::replace(&mut w.save.equips.button_items[2], 0xFF);
    idle(&mut w, 1);
    assert!(!w.actors.lens_active);
    w.save.equips.button_items[2] = kept;
    idle(&mut w, 2);
    press(&mut w);
    assert!(w.actors.lens_active);
    // Play_InCsMode: drawn once more, then off.
    w.cs_ctx.state = oot_game::cutscene::CS_STATE_START;
    idle(&mut w, 2);
    assert!(!w.actors.lens_active);
}

#[test]
fn a_false_wall_goes_among_the_lens_s_actors_while_it_s_on() {
    let Some(a) = assets() else { return };
    let mut w = well(&a);
    let h = walls(&w);
    let seen = |w: &PlayState| w.actors.actor(h).map(|a| (a.is_drawn, a.lens_drawn)).unwrap();
    // LENS_MODE_HIDE_ACTORS: seen without it; with it on, drawn under its mask.
    assert_eq!(seen(&w), (true, false));
    press(&mut w);
    assert_eq!(seen(&w), (false, true));
    press(&mut w);
    assert_eq!(seen(&w), (true, false));
    // Out of its room, it's put aside whatever the mode (its flag back on).
    let mut o = w.actors.take(h).unwrap();
    o.base_mut().flags |= oot_game::actor::ACTOR_FLAG_REACT_TO_LENS;
    assert!(!w.is_lens_actor(o.base()));
    o.base_mut().room = 3;
    assert!(w.is_lens_actor(o.base()));
    w.actors.put_back(h, o);
}

#[test]
fn the_rooms_that_hide_things_by_it() {
    let Some(a) = assets() else { return };
    // gpFlag2's bit 8: the rooms with false walls and floors.
    for (e, preset, hide) in [("ENTR_BOTTOM_OF_THE_WELL_0", "well-lens", &[0, 2, 3][..]), ("ENTR_SHADOW_TEMPLE_0", "shadow-temple", &[0, 2, 5, 6, 10, 18])] {
        let w = enter(&a, e, preset);
        let modes: Vec<_> = w.scene.as_ref().unwrap().rooms.iter().map(|r| r.lens_mode).collect();
        let got: Vec<_> = modes.iter().enumerate().filter(|&(_, &m)| m == LENS_MODE_HIDE_ACTORS).map(|(i, _)| i).collect();
        assert_eq!(got, hide, "{e}");
        assert_eq!(w.room_ctx.cur.lens_mode, LENS_MODE_HIDE_ACTORS);
        assert!(modes.iter().all(|&m| m == LENS_MODE_HIDE_ACTORS || m == LENS_MODE_SHOW_ACTORS));
    }
}
