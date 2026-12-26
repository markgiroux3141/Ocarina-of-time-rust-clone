//! GAME-19 milestone 1 against the C: the three spells (`Player_UseItem`, `func_8083AF44`,
//! `Player_Action_808507F4`, `Magic_Fire`, `Magic_Wind`, `Magic_Dark`, the Farore's Wind pointer) and
//! the magic arrows (`func_8083442C`, `Arrow_Fire`, `Arrow_Ice`, `Arrow_Light`).
//!
//! Adult Link just inside the Spirit Temple (Farore's Wind works in dungeons), on the `spells` and
//! `magic-arrows` saves: a double meter, 0x60 (96) of magic.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, PadState};
use oot_actors::PlayExt;
use oot_actors::arrow_elements::ArrowElement;
use oot_actors::en_arrow::EnArrow;
use oot_actors::magic_dark::MagicDark;
use oot_actors::magic_fire::MagicFire;
use oot_actors::magic_wind::MagicWind;
use oot_actors::player::Action;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::*;
use oot_game::magic::MAGIC_STATE_IDLE;
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_NONE};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{RESPAWN_MODE_DOWN, RESPAWN_MODE_TOP, SaveContext};

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
/// The Spirit Temple's entrance on `preset`, Link in hand.
fn temple(a: &Arc<GameAssets>, preset: &str) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_SPIRIT_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 60);
    assert!(!w.player_in_cs_mode());
    assert_eq!((w.save.magic, w.save.magic_state), (0x60, MAGIC_STATE_IDLE));
    w
}
/// `button` pressed for a frame.
fn press(w: &mut PlayState, button: u16) {
    w.tick_with(scripted_input(PadState::default(), with(PadState::default(), button)));
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn find<T: ActorImpl + 'static>(w: &PlayState) -> Option<ActorHandle> {
    w.actors.all().iter().copied().find(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed))
}
/// Frames until `f`, at most `max`.
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        idle(w, 1);
    }
    panic!("not in {max} frames: Link {:?}, magic {} state {}", w.player().action, w.save.magic, w.save.magic_state);
}

#[test]
fn dins_fire_swells_to_118_and_costs_twelve() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, "spells");
    press(&mut w, BTN_CRIGHT);
    idle(&mut w, 1);
    assert_eq!(w.player().action, Action::CastSpell);
    assert!(w.player_in_cs_mode());
    // Its one-point cutscene, 1100, has the camera.
    assert_eq!(w.active_camera().cs_id, 1100);
    // Spawned when the wind-up ends; its 20 frames, then the sound.
    until(&mut w, 100, |w| find::<MagicFire>(w).is_some());
    assert_eq!(sfx(&w, NA_SE_PL_MAGIC_FIRE), 0);
    let n = until(&mut w, 40, |w| sfx(w, NA_SE_PL_MAGIC_FIRE) == 1);
    assert_eq!(n, 20);
    let h = find::<MagicFire>(&w).unwrap();
    let state = |w: &PlayState| {
        let f = w.actors.downcast::<MagicFire>(h).unwrap();
        (f.action, f.action_timer, f.collider.dim.radius, f.collider.info.at_dmg_info.damage, f.actor.scale.x)
    };
    // MagicFire_Update's first: DF_ACTION_INITIALIZE sets the timer to 30, counted down once.
    idle(&mut w, 1);
    assert_eq!(state(&w), (1, 29, 0, 1, 0.0));
    // The damage is actionTimer + 25 before the frame's step.
    idle(&mut w, 1);
    assert_eq!((state(&w).1, state(&w).3), (28, 54));
    // actionTimer 0: DF_ACTION_STOP_EXPANDING, 25 frames; 29 steps of 0.08 towards 0.4 have brought
    // the scale to 0.4 * (1 - 0.92^29) = 0.3644, the radius (325 of it) to 118.
    until(&mut w, 40, |w| state(w).0 == 2);
    assert!((state(&w).4 - 0.3644).abs() < 0.0001, "scale {}", state(&w).4);
    idle(&mut w, 1);
    assert_eq!((state(&w).1, state(&w).2, state(&w).3), (23, 118, 24));
    until(&mut w, 40, |w| state(w).0 == 3);
    // The burst fades by 8 / 119 a frame: 15 frames.
    let n = until(&mut w, 40, |w| w.actors.downcast::<MagicFire>(h).is_none());
    assert!((15..=17).contains(&n), "{n}");
    // Magic_Update takes 2 a frame: 96 - 12 = 84.
    until(&mut w, 60, |w| w.save.magic_state == MAGIC_STATE_IDLE && w.player().action != Action::CastSpell);
    assert_eq!(w.save.magic, 84);
    idle(&mut w, 30);
    assert!(!w.player_in_cs_mode());
    assert_eq!(w.active_cam_id, oot_game::camera::CAM_ID_MAIN);
}

#[test]
fn nayrus_love_shields_for_1200_frames_from_scene_to_scene() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, "spells");
    press(&mut w, BTN_CDOWN);
    until(&mut w, 100, |w| find::<MagicDark>(w).is_some());
    let h = find::<MagicDark>(&w).unwrap();
    // MagicDark_OrbUpdate: the 56th sets the diamond up (timer 55).
    let n = until(&mut w, 80, |w| w.actors.downcast::<MagicDark>(h).unwrap().diamond);
    assert!((55..=56).contains(&n), "{n}");
    until(&mut w, 100, |w| w.player().action != Action::CastSpell);
    assert_eq!(w.save.magic, 72);
    let t = w.save.nayrus_love_timer;
    idle(&mut w, 10);
    assert_eq!(w.save.nayrus_love_timer, t + 10);
    assert_eq!(w.player().invincibility_timer, -100);
    // The meter stays busy, so nothing else can be cast.
    assert_ne!(w.save.magic_state, MAGIC_STATE_IDLE);
    press(&mut w, BTN_CRIGHT);
    idle(&mut w, 2);
    assert_ne!(w.player().action, Action::CastSpell);
    // Another scene: Player_Init brings it back, the timer going on.
    let save = w.save.clone();
    let t = save.nayrus_love_timer;
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap();
    idle(&mut w, 60);
    let h = find::<MagicDark>(&w).expect("back");
    assert!(w.actors.downcast::<MagicDark>(h).unwrap().diamond);
    assert!((t + 58..=t + 60).contains(&w.save.nayrus_love_timer));
    // At 1200 it's over: nayrusLoveTimer 0, Magic_Reset, and Link can be hurt.
    w.save.nayrus_love_timer = 1195;
    until(&mut w, 10, |w| w.save.nayrus_love_timer == 0);
    idle(&mut w, 2);
    assert!(w.actors.downcast::<MagicDark>(h).is_none());
    assert_eq!((w.player().invincibility_timer, w.save.magic_state), (0, MAGIC_STATE_IDLE));
}

/// Farore's Wind cast where Link stands, and all of it over.
fn set_point(w: &mut PlayState) {
    press(w, BTN_CLEFT);
    until(w, 100, |w| find::<MagicWind>(w).is_some());
    assert_eq!(w.save.respawn[RESPAWN_MODE_TOP].data, 0);
    until(w, 200, |w| w.save.respawn[RESPAWN_MODE_TOP].data > 0);
    until(w, 300, |w| w.player().action != Action::CastSpell && w.save.magic_state == MAGIC_STATE_IDLE);
}

#[test]
fn farores_wind_sets_a_point_and_goes_back_to_it() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, "spells");
    let entrance = w.save.entrance_index;
    set_point(&mut w);
    assert_eq!(w.save.magic, 84);
    // The save's is the last entrance's place, in whole units.
    let down = w.save.respawn[RESPAWN_MODE_DOWN];
    assert_eq!((w.save.fw.set, w.save.fw.player_params, w.save.fw.entrance_index), (1, 0x6FF, entrance as i32));
    assert_eq!(w.save.fw.pos, [down.pos.x as i32, down.pos.y as i32, down.pos.z as i32]);
    // The light gathers over 39 frames, waits 60 and flies to the entrance's place.
    until(&mut w, 300, |w| w.save.respawn[RESPAWN_MODE_TOP].data == 40 && w.save.respawn[RESPAWN_MODE_TOP].pos == down.pos && w.farores_wind.remaining == 0.0);
    // Used again, the question (0x3B).
    press(&mut w, BTN_CLEFT);
    until(&mut w, 200, |w| w.message_state() == TEXT_STATE_CHOICE);
    assert_eq!((w.player().action, w.msg_ctx.text_id), (Action::FaroresWindAsk, 0x3B));
    idle(&mut w, 1);
    press(&mut w, BTN_A);
    let gone = w.save.respawn[RESPAWN_MODE_TOP];
    until(&mut w, 60, |w| w.save.respawn_flag == 3);
    assert_eq!(w.transition.next_entrance_index, entrance);
    // The point's scene again: unseen 21 frames, then 60 up, hanging until the light is out.
    let mut save = w.save.clone();
    save.entrance_index = entrance;
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap();
    assert_eq!((w.player().action, w.player().hidden), (Action::FaroresWindArrive, true));
    idle(&mut w, 21);
    assert_eq!((w.player().hidden, w.player().actor.world_pos), (true, gone.pos));
    idle(&mut w, 1);
    assert_eq!((w.player().hidden, w.player().action), (false, Action::Midair));
    until(&mut w, 60, |w| w.save.respawn[RESPAWN_MODE_TOP].data == 0);
    assert_eq!(w.save.fw.set, 0);
    until(&mut w, 60, |w| w.player().actor.bg_check_flags & oot_game::actor::BGCHECKFLAG_GROUND != 0);
}

#[test]
fn farores_winds_point_let_go() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, "spells");
    set_point(&mut w);
    press(&mut w, BTN_CLEFT);
    until(&mut w, 200, |w| w.message_state() == TEXT_STATE_CHOICE);
    // The second answer.
    idle(&mut w, 1);
    let down = PadState { stick_y: -80, ..Default::default() };
    w.tick_with(scripted_input(PadState::default(), down));
    idle(&mut w, 1);
    assert_eq!(w.msg_ctx.choice_index, 1);
    press(&mut w, BTN_A);
    until(&mut w, 60, |w| w.message_state() == TEXT_STATE_NONE);
    assert_eq!((w.save.fw.set, sfx(&w, NA_SE_PL_MAGIC_WIND_VANISH)), (0, 1));
    // -data counts up to 0.
    assert!(w.save.respawn[RESPAWN_MODE_TOP].data < 0);
    until(&mut w, 60, |w| w.save.respawn[RESPAWN_MODE_TOP].data == 0);
    until(&mut w, 60, |w| !w.player_in_cs_mode());
}

#[test]
fn the_magic_arrows_cost_their_magic_and_carry_their_element() {
    let Some(a) = assets() else { return };
    // sMagicArrowCosts, the arrows' params (ARROW_FIRE 3, _ICE 4, _LIGHT 5).
    for (button, name, params, cost) in [(BTN_CLEFT, "Arrow_Fire", 3, 4), (BTN_CDOWN, "Arrow_Ice", 4, 4), (BTN_CRIGHT, "Arrow_Light", 5, 8)] {
        let mut w = temple(&a, "magic-arrows");
        let on = with(PadState::default(), button);
        let mut prev = PadState::default();
        for _ in 0..40 {
            w.tick_with(scripted_input(prev, on));
            prev = on;
        }
        let arrow = w.player().held_actor.expect("an arrow in hand");
        assert_eq!(w.actors.actor(arrow).unwrap().params, params, "{name}");
        assert_eq!(w.save.magic, 0x60 - cost, "{name}");
        let h = find::<ArrowElement>(&w).expect(name);
        assert_eq!(w.actors.get(h).unwrap().name(), name);
        // Drawn back: the radius grows to 10.
        assert_eq!(w.actors.downcast::<ArrowElement>(h).unwrap().radius, 10);
        // The meter's busy until the element is gone.
        assert_ne!(w.save.magic_state, MAGIC_STATE_IDLE);
        // Shot: it goes with the arrow, into the wall ahead or gone with it.
        w.tick_with(scripted_input(on, PadState::default()));
        idle(&mut w, 2);
        assert!(w.actors.downcast::<EnArrow>(arrow).unwrap().actor.parent.is_none());
        until(&mut w, 200, |w| w.actors.downcast::<ArrowElement>(h).is_none());
        until(&mut w, 30, |w| w.save.magic_state == MAGIC_STATE_IDLE);
    }
}

#[test]
fn without_the_magic_a_spell_gives_the_error_and_an_arrow_is_plain() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, "spells");
    w.save.magic = 11;
    press(&mut w, BTN_CRIGHT);
    idle(&mut w, 3);
    assert_eq!((w.player().action == Action::CastSpell, sfx(&w, NA_SE_SY_ERROR)), (false, 1));
    let mut w = temple(&a, "magic-arrows");
    w.save.magic = 3;
    let on = with(PadState::default(), BTN_CLEFT);
    let mut prev = PadState::default();
    for _ in 0..30 {
        w.tick_with(scripted_input(prev, on));
        prev = on;
    }
    // ARROW_NORMAL.
    let arrow = w.player().held_actor.expect("an arrow in hand");
    assert_eq!((w.actors.actor(arrow).unwrap().params, w.save.magic), (2, 3));
}
