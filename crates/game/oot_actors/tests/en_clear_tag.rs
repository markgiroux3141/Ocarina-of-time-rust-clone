//! `En_Clear_Tag` against the C (`z_en_clear_tag.c`): the Arwing and its lasers, spawned in Lon Lon
//! Ranch (nothing places it): the cutscene's camera, locking on and firing, the hits, the crash and the
//! effects the first one keeps for all.
//!
//! Hits are set as `AC_HIT`. Expected values are worked out from the C in the comments.

mod common;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_clear_tag::*;
use oot_game::actor::ACTOR_FLAG_ATTENTION_ENABLED;
use oot_game::actor_ctx::ActorHandle;
use oot_game::audio::sfx::{NA_SE_EN_FANTOM_THUNDER_GND, NA_SE_IT_BOMB_EXPLOSION, NA_SE_IT_SWORD_REFLECT_MG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::AC_HIT;
use oot_game::play::{PlayState, scripted_input};
use oot_game::save::SaveContext;

const LINK: Vec3 = Vec3::new(0.0, 0.0, -1300.0);

fn ranch() -> Option<PlayState> {
    let assets = oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables");
    let e = assets.scenes.entrance_index("ENTR_LON_LON_RANCH_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("spirit-medallion").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(assets.audio.clone(), assets.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(assets, data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    w.place_player(LINK, 0);
    idle(&mut w, 40);
    Some(w)
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn spawn(w: &mut PlayState, params: i16, pos: Vec3) -> ActorHandle {
    w.actor_spawn(ACTOR_EN_CLEAR_TAG, pos, [0, 0, 0], params).expect("Actor_Spawn")
}
fn tag(w: &PlayState, h: ActorHandle) -> &EnClearTag {
    w.actors.downcast::<EnClearTag>(h).expect("En_Clear_Tag")
}
fn tag_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnClearTag {
    w.actors.downcast_mut::<EnClearTag>(h).expect("En_Clear_Tag")
}
fn effects(w: &mut PlayState, ty: EffectType) -> usize {
    w.overlay_static::<Statics>(ACTOR_EN_CLEAR_TAG).effects.iter().filter(|e| e.ty == ty).count()
}

#[test]
fn the_cutscene_arwing_rolls_in_under_its_own_camera() {
    let Some(mut w) = ranch() else { return };
    let h = spawn(&mut w, CLEAR_TAG_CUTSCENE_ARWING, Vec3::new(0.0, 100.0, -900.0));
    let t = tag(&w, h);
    assert_eq!((t.state, t.draw_mode, t.timers, t.cutscene_timer, t.actor.world_rot.x), (State::Demo, DrawMode::All, [70, 250, 20], 100, 0x4000));
    idle(&mut w, 1);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    assert_eq!((tag(&w, h).cutscene_mode, tag(&w, h).roll), (CutsceneMode::Play, 0.5));
    // cutsceneTimer 1 on the 99th update: the camera's given back.
    idle(&mut w, 97);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    idle(&mut w, 1);
    assert_eq!((w.active_cam_id, tag(&w, h).cutscene_mode, tag(&w, h).sub_cam_id), (CAM_ID_MAIN, CutsceneMode::None, 0));
    // Out of the demo since frame 70, or 100 from (0, 300, 0).
    assert_eq!(tag(&w, h).state, State::Flying);
}

#[test]
fn a_plain_arwing_locks_on_and_fires() {
    let Some(mut w) = ranch() else { return };
    let h = spawn(&mut w, CLEAR_TAG_ARWING, LINK + Vec3::new(0.0, 100.0, 900.0));
    // Both timers at 0: locked on at once, for 300 frames, at Link's chest.
    idle(&mut w, 1);
    let t = tag(&w, h);
    assert_eq!((t.state, t.timers[TIMER_ARWING_UPDATE_STATE], t.actor.speed_xz), (State::TargetLocked, 300, 7.0));
    assert_eq!(t.target_position, w.actors.actor(w.player.unwrap()).unwrap().world_pos + Vec3::Y * 40.0);
    // It turns about (0 to 0x8000) and fires once it's within 0x1000 of its course.
    let mut n = 0;
    let laser = loop {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 120, "never fired");
        if let Some(l) = w.actors.all().into_iter().find(|&l| w.actors.downcast::<EnClearTag>(l).is_some_and(|t| t.state == State::Laser)) {
            break l;
        }
    };
    assert_eq!(sfx(&w, NA_SE_IT_SWORD_REFLECT_MG), 1);
    let t = tag(&w, laser);
    assert_eq!((t.actor.scale, t.actor.speed_xz, t.draw_mode), (Vec3::new(0.4, 0.4, 2.0), 70.0, DrawMode::Arwing));
    // Hitting something it goes, with a sound; timed out, it goes with none.
    w.actors.actor_mut(h).unwrap().kill();
    let far = spawn(&mut w, CLEAR_TAG_LASER, LINK + Vec3::new(0.0, 3000.0, 0.0));
    tag_mut(&mut w, far).timers[TIMER_LASER_DEATH] = 1;
    let before = sfx(&w, NA_SE_EN_FANTOM_THUNDER_GND);
    idle(&mut w, 1);
    assert!(w.actors.actor(far).is_none_or(|a| a.killed));
    assert_eq!(sfx(&w, NA_SE_EN_FANTOM_THUNDER_GND), before);
}

#[test]
fn three_hits_bring_it_down() {
    let Some(mut w) = ranch() else { return };
    let first = spawn(&mut w, CLEAR_TAG_ARWING, LINK + Vec3::new(0.0, 150.0, 600.0));
    let second = spawn(&mut w, CLEAR_TAG_ARWING, LINK + Vec3::new(300.0, 150.0, 600.0));
    // Only the first draws and updates the effects.
    assert_eq!((tag(&w, first).draw_mode, tag(&w, second).draw_mode), (DrawMode::All, DrawMode::Arwing));
    for left in [2, 1, 0] {
        tag_mut(&mut w, first).collider.base.ac_flags |= AC_HIT;
        idle(&mut w, 1);
        assert_eq!(tag(&w, first).actor.col_chk_info.health, left);
    }
    // crashingTimer 20, less the frame's own; a fire left behind each frame.
    assert_eq!((tag(&w, first).state, tag(&w, first).crashing_timer), (State::Crashing, 19));
    assert!(effects(&mut w, EffectType::Fire) >= 1);
    let mut n = 0;
    while tag(&w, first).draw_mode != DrawMode::Effect {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200, "never landed");
    }
    // The flash, the smoke, the fifteen bits; no longer a target; 70 frames for the effects.
    assert_eq!([EffectType::Flash, EffectType::Smoke, EffectType::Debris].map(|t| effects(&mut w, t)), [1, 1, 15]);
    assert_eq!(sfx(&w, NA_SE_IT_BOMB_EXPLOSION), 1);
    assert_eq!((tag(&w, first).death_timer, tag(&w, first).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (69, 0));
    idle(&mut w, 68);
    assert!(!tag(&w, first).actor.killed);
    idle(&mut w, 2);
    assert!(w.actors.downcast::<EnClearTag>(first).is_none());
    // The second is there still, so the overlay is: a third has no effects either. With all of them
    // gone, the next one is a first again.
    let third = spawn(&mut w, CLEAR_TAG_ARWING, LINK + Vec3::new(0.0, 150.0, 600.0));
    assert_eq!(tag(&w, third).draw_mode, DrawMode::Arwing);
    let all: Vec<ActorHandle> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnClearTag>(h).is_some()).collect();
    for h in all {
        w.actors.actor_mut(h).unwrap().kill();
    }
    idle(&mut w, 2);
    let again = spawn(&mut w, CLEAR_TAG_ARWING, LINK + Vec3::new(0.0, 150.0, 600.0));
    assert_eq!(tag(&w, again).draw_mode, DrawMode::All);
}
