//! `Demo_Im`'s scenes for the sages (GAME-17) against the C (`z_demo_im.c`): type 0's Shadow
//! Medallion in the Chamber of Sages, type 2's fades and ball of light, type 6's ending.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::{IVec3, Vec3};
use oot_actors::PlayExt;
use oot_actors::demo_6k::ACTOR_DEMO_6K;
use oot_actors::demo_effect::ACTOR_DEMO_EFFECT;
use oot_actors::demo_im::*;
use oot_actors::demo_sa::NA_SE_SY_WHITE_OUT_T;
use oot_actors::door_warp1::{DoorWarp1, WARP_SAGES};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{CHAMBER_CS_SHADOW, SaveContext};
use oot_game::transition::TRANS_TRIGGER_START;

/// `CS_STATE_RUN` (`cutscene.h`).
const CS_STATE_RUN: u8 = 2;
/// `QUEST_MEDALLION_SHADOW` (`item.h`).
const QUEST_MEDALLION_SHADOW: u32 = 4;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

/// The Chamber of Sages (`shadow-medallion`), the medallion not Link's yet; `change` to the save.
fn chamber(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_CHAMBER_OF_THE_SAGES_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    save.inventory.quest_items &= !(1 << QUEST_MEDALLION_SHADOW);
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}

fn impa(w: &PlayState) -> Option<ActorHandle> {
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<DemoIm>(h).is_some())
}

fn im(w: &PlayState, h: ActorHandle) -> &DemoIm {
    w.actors.downcast::<DemoIm>(h).expect("Impa")
}

fn count(w: &PlayState, id: i16, params: i16) -> usize {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == id && a.params & 0xFF == params)).count()
}

fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// Channel 5's cue, at `start`.
fn cue(w: &mut PlayState, action: u16, start: IVec3) {
    w.cs_ctx.state = CS_STATE_RUN;
    w.cs_ctx.npc_actions[5] = Some(CsCmdActorCue { action, start_frame: 0, end_frame: 100, rot: [0, 0x1000, 0], start_pos: start, end_pos: start, normal: IVec3::ZERO });
}

/// How many commands her draw puts down (opaque, translucent).
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let x = im(w, h);
    let view = ViewInfo { eye: Vec3::ZERO, billboard: glam::Mat4::IDENTITY };
    let mut out = DrawOut::default();
    x.draw(&x.render_state(), w, &view, &mut out);
    (out.opa.len(), out.xlu.len())
}

/// The chamber with no scene of its own and Impa of type `ty` spawned in it (her object is the
/// room's).
fn spawned(a: &Arc<GameAssets>, ty: i16) -> (PlayState, ActorHandle) {
    let mut w = chamber(a, |s| s.chamber_cutscene_num = 0xFF);
    for _ in 0..10 {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
    let h = w.actor_spawn(ACTOR_DEMO_IM, Vec3::new(0.0, 6.0, 0.0), [0; 3], ty).expect("Demo_Im");
    assert!(w.actors.downcast::<DemoIm>(h).is_some());
    w.cs_ctx.state = CS_STATE_IDLE;
    w.cs_ctx.npc_actions[5] = None;
    w.cs_ctx.npc_actions[6] = None;
    (w, h)
}

#[test]
fn the_chamber_gives_the_shadow_medallion() {
    let Some(a) = assets() else { return };
    let mut w = chamber(&a, |s| assert_eq!(s.chamber_cutscene_num, CHAMBER_CS_SHADOW));
    let mut prev = PadState::default();
    let mut actions: Vec<(i32, u16)> = Vec::new();
    let (mut warp, mut medal) = (false, false);
    for f in 0..3000 {
        // A pressed on alternate frames: the texts read.
        let pad = PadState { button: if f % 2 == 0 { BTN_A } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
        if let Some(h) = impa(&w) {
            let x = im(&w, h);
            if actions.last().map(|x| x.0) != Some(x.action) {
                actions.push((x.action, w.cs_ctx.frames as u16));
            }
            warp |= x.action == 2 && w.actors.all().into_iter().any(|d| w.actors.downcast::<DoorWarp1>(d).is_some_and(|d| d.actor.params == WARP_SAGES));
            // DEMO_EFFECT_MEDAL_SHADOW.
            medal |= x.action == 6 && count(&w, ACTOR_DEMO_EFFECT, 0x0D) == 1;
        }
        if w.transition.trigger == TRANS_TRIGGER_START {
            break;
        }
    }
    eprintln!("actions {actions:?}");
    // func_809856F8 .. func_80985830 in order; the rise of 10000 at 250 / 3 a frame: 120 updates.
    assert_eq!(actions.iter().map(|x| x.0).collect::<Vec<_>>(), (0..=6).collect::<Vec<_>>());
    let frame = |n: i32| actions[n as usize].1;
    assert!((frame(3) - frame(2)).abs_diff(120) <= 1);
    assert!(warp && medal);
    assert!(w.save.check_quest_item(QUEST_MEDALLION_SHADOW));
    assert_eq!(w.transition.trigger, TRANS_TRIGGER_START);
}

#[test]
fn without_the_shadow_cutscene_she_stays_under_the_floor() {
    let Some(a) = assets() else { return };
    let (mut w, h) = spawned(&a, 0);
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!((im(&w, h).action, im(&w, h).actor.shape_y_offset, drawn(&w, h)), (0, -10000.0, (0, 0)));
    assert!(!w.save.check_quest_item(QUEST_MEDALLION_SHADOW));
}

#[test]
fn type_2_fades_in_on_cue_4_and_out_leaving_her_light() {
    let Some(a) = assets() else { return };
    let (mut w, h) = spawned(&a, 2);
    update(&mut w, h);
    assert_eq!((im(&w, h).action, drawn(&w, h)), (7, (0, 0)));
    // func_80985948: the white-out sound, the fade from nothing.
    cue(&mut w, 4, IVec3::ZERO);
    update(&mut w, h);
    assert_eq!((im(&w, h).action, im(&w, h).draw_config, im(&w, h).alpha), (8, 2, 0));
    assert!(w.audio.log.as_ref().unwrap().sfx.iter().any(|&(_, s, _)| s == NA_SE_SY_WHITE_OUT_T));
    // func_809859E0: 255 / 10 a frame, solid on the 10th.
    for n in 1..10 {
        update(&mut w, h);
        assert_eq!(im(&w, h).alpha, (n as f32 / 10.0 * 255.0) as i32);
        assert_eq!(drawn(&w, h), (0, 1));
    }
    update(&mut w, h);
    assert_eq!((im(&w, h).action, im(&w, h).alpha, drawn(&w, h)), (9, 255, (1, 0)));
    // func_80985B34: another cue: her ball of light (Demo_6K 6) once, and out over 10.
    cue(&mut w, 5, IVec3::ZERO);
    update(&mut w, h);
    assert_eq!((im(&w, h).action, im(&w, h).draw_config, count(&w, ACTOR_DEMO_6K, 6)), (8, 2, 1));
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!((im(&w, h).action, im(&w, h).draw_config, im(&w, h).alpha), (7, 0, 0));
    // Again: in and out, no second ball.
    cue(&mut w, 4, IVec3::ZERO);
    for _ in 0..11 {
        update(&mut w, h);
    }
    cue(&mut w, 5, IVec3::ZERO);
    update(&mut w, h);
    assert_eq!((im(&w, h).action, count(&w, ACTOR_DEMO_6K, 6)), (8, 1));
    // func_80984C8C (DEBUG_FEATURES): the script over, she starts again.
    w.cs_ctx.state = CS_STATE_IDLE;
    update(&mut w, h);
    assert_eq!((im(&w, h).action, im(&w, h).draw_config, im(&w, h).unk_270), (7, 0, 0));
}

#[test]
fn type_6_appears_at_cue_12_and_turns_on_13() {
    let Some(a) = assets() else { return };
    let (mut w, h) = spawned(&a, 6);
    assert_eq!((im(&w, h).action, drawn(&w, h)), (27, (0, 0)));
    cue(&mut w, 12, IVec3::new(20, 6, 30));
    update(&mut w, h);
    let x = im(&w, h);
    assert_eq!((x.action, x.draw_config, x.actor.world_pos, x.actor.shape_rot.y), (28, 2, Vec3::new(20.0, 6.0, 30.0), 0x1000));
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!((im(&w, h).action, im(&w, h).alpha, drawn(&w, h)), (29, 255, (1, 0)));
    // func_80987174 (object_im_Anim_0101C8), then object_im_Anim_00FB10 looped.
    cue(&mut w, 13, IVec3::ZERO);
    update(&mut w, h);
    assert_eq!(im(&w, h).action, 30);
    assert!(im(&w, h).skel.is("object_im_Anim_0101C8"));
    for _ in 0..300 {
        update(&mut w, h);
    }
    assert!(im(&w, h).skel.is("object_im_Anim_00FB10"));
}
