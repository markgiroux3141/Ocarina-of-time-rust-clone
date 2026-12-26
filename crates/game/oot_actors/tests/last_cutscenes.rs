//! GAME-19 against the C: the actors of the last cutscenes: Zelda, grown up (`z_en_zl2.c`), and as a child
//! at the window (`z_en_zl1.c`), the ground's rubble (`z_demo_geff.c`) and the credits' last words
//! (`z_end_title.c`); and the light arrows' cutscene begun (`Cutscene_HandleConditionalTriggers`).
//!
//! One actor's update runs alone (`Actor_UpdateAll`'s call), its cues put on channel 0 by hand, its
//! state set. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use glam::{IVec3, Vec3};
use oot_actors::boss_goma::ACTOR_DOOR_WARP1;
use oot_actors::demo_effect::ACTOR_DEMO_EFFECT;
use oot_actors::demo_geff::{ACTOR_DEMO_GEFF, ACTOR_DEMO_GT, DemoGeff};
use oot_actors::door_warp1::DoorWarp1;
use oot_actors::en_xc::{EnXc, SHEIK_ACTION_53};
use oot_actors::en_zl1::{ACTOR_EN_ZL1, Action, EVENTCHKINF_09, EVENTCHKINF_25, EnZl1};
use oot_actors::en_zl2::{ACTOR_EN_ZL2, EnZl2};
use oot_actors::end_title::{ACTOR_END_TITLE, EndTitle};
use oot_game::actor::ACTOR_FLAG_TALK;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::*;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::item::ITEM_ARROW_LIGHT;
use oot_game::play::PlayState;
use oot_game::play_scene::GameAssets;
use oot_game::save::{SUBTIMER_STATE_OFF, SaveContext};

/// `CS_STATE_RUN` (`cutscene.h`).
const CS_STATE_RUN: u8 = 2;
/// `EVENTCHKINF_C4` (`save.h`): the light arrows' cutscene seen.
const EVENTCHKINF_C4: u16 = 0xC4;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at `entrance` on `preset`, `edit` applied; three frames on.
fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, preset != "child-again", oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    edit(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    for _ in 0..3 {
        w.tick_with(oot_game::play::scripted_input(Default::default(), Default::default()));
    }
    w
}

/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn find<T: ActorImpl>(w: &PlayState) -> ActorHandle {
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<T>(h).is_some()).expect("placed")
}

fn get<T: ActorImpl>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect("its type")
}

fn get_mut<T: ActorImpl>(w: &mut PlayState, h: ActorHandle) -> &mut T {
    w.actors.downcast_mut::<T>(h).expect("its type")
}

fn killed(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}

/// The script at `frame`, with cue `action` on channel 0 over `span`, from `start` to `end`.
fn cue(w: &mut PlayState, frame: u16, action: u16, span: (u16, u16), start: IVec3, end: IVec3) {
    w.cs_ctx.state = CS_STATE_RUN;
    w.cs_ctx.frames = frame;
    w.cs_ctx.npc_actions[0] = Some(CsCmdActorCue { action, start_frame: span.0, end_frame: span.1, rot: [0, 0x2000, 0], start_pos: start, end_pos: end, normal: IVec3::ZERO });
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

/// How many of `id` the arena has.
fn count(w: &PlayState, id: i16) -> usize {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == id && !a.killed)).count()
}

/// The Temple of Time on layer 14 (cutscene 0xFFFA), the arrows' and the crystal's: Zelda is type 0, her animations in.
fn temple(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_TEMPLE_OF_TIME_0", "spirit-medallion", |s| {
        s.set_event_chk_inf(EVENTCHKINF_C4);
        s.cutscene_index = 0xFFFA;
    });
    assert_eq!(w.save.scene_layer, 14);
    w.audio.log = Some(oot_game::audio::AudioLog::default());
    w.cs_ctx.npc_actions[0] = None;
    let h = find::<EnZl2>(&w);
    let z = get_mut::<EnZl2>(&mut w, h);
    assert_eq!(z.actor.params, 0);
    assert!(z.action > 0);
    (z.action, z.cue_id) = (1, 0);
    (w, h)
}

/// `Cutscene_HandleConditionalTriggers`: with both Medallions, an adult, C4 not set: layer 12.
#[test]
fn the_light_arrows_cutscene_begins_once() {
    let Some(a) = assets() else { return };
    let w = enter(&a, "ENTR_TEMPLE_OF_TIME_0", "spirit-medallion", |_| {});
    assert!(w.save.get_event_chk_inf(EVENTCHKINF_C4));
    assert_eq!(w.save.scene_layer, 12);
    let sheik = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnXc>(h)).find(|x| x.actor.params == 4).expect("En_Xc 4");
    assert!(sheik.action >= SHEIK_ACTION_53);
    assert_eq!(count(&w, ACTOR_EN_ZL2), 1);
    // Seen: not again.
    let w = enter(&a, "ENTR_TEMPLE_OF_TIME_0", "spirit-medallion", |s| s.set_event_chk_inf(EVENTCHKINF_C4));
    assert!(w.save.scene_layer < 4, "layer {}", w.save.scene_layer);
}

#[test]
fn zelda_gives_the_light_arrows() {
    let Some(a) = assets() else { return };
    let (mut w, h) = temple(&a);
    let at = IVec3::new(10, 70, 20);
    // func_80B50278: at the cue's start, turned as it is, her shadow back.
    cue(&mut w, 10, 2, (0, 100), at, at);
    update(&mut w, h);
    let z = get::<EnZl2>(&w, h);
    assert_eq!((z.action, z.draw_config, z.actor.shape_shadow_alpha), (2, 1, 255));
    assert_eq!((z.actor.world_pos, z.actor.shape_rot.y), (at.as_vec3(), 0x2000));
    // func_80B5042C, func_80B4EA40: her eyes 0 for three frames, 1 for three, 2 for three, then 5.
    cue(&mut w, 11, 4, (0, 100), at, at);
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).action, 5);
    let eyes: Vec<i16> = (0..10).map(|_| { update(&mut w, h); get::<EnZl2>(&w, h).eye_tex_index }).collect();
    assert_eq!(eyes, [0, 0, 0, 1, 1, 1, 2, 2, 2, 5]);
    // EnZl2_GiveLightArrows: once.
    assert!(!w.save.inventory.items.contains(&ITEM_ARROW_LIGHT));
    let effects = count(&w, ACTOR_DEMO_EFFECT);
    get_mut::<EnZl2>(&mut w, h).action = 4;
    cue(&mut w, 12, 7, (0, 100), at, at);
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, get::<EnZl2>(&w, h).unk_244), (11, 1));
    assert!(w.save.inventory.items.contains(&ITEM_ARROW_LIGHT));
    assert_eq!(count(&w, ACTOR_DEMO_EFFECT), effects + 1);
    get_mut::<EnZl2>(&mut w, h).cue_id = 0;
    update(&mut w, h);
    assert_eq!(count(&w, ACTOR_DEMO_EFFECT), effects + 1);
    // func_80B50644: the yellow light under her.
    let warps = count(&w, ACTOR_DOOR_WARP1);
    cue(&mut w, 13, 15, (0, 100), at, at);
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, count(&w, ACTOR_DOOR_WARP1)), (12, warps + 1));
}

#[test]
fn zelda_is_carried_off_in_the_crystal() {
    let Some(a) = assets() else { return };
    let (mut w, h) = temple(&a);
    let at = IVec3::new(0, 100, 0);
    cue(&mut w, 1200, 2, (1200, 1300), at, at);
    update(&mut w, h);
    // func_80B50780: the crystal, her child, 26 under her; eyes 3.
    cue(&mut w, 1300, 10, (1300, 1400), at, at);
    update(&mut w, h);
    let z = get::<EnZl2>(&w, h);
    assert_eq!((z.action, z.eye_tex_index), (16, 3));
    let crystal = z.actor.child.expect("the crystal");
    assert_eq!(get::<DoorWarp1>(&w, crystal).actor.world_pos, z.actor.world_pos - Vec3::new(0.0, 26.0, 0.0));
    // func_80B51250: up along the cue, the crystal with her. (17: the animation's loop, that looks for cues.)
    get_mut::<EnZl2>(&mut w, h).action = 17;
    let up = IVec3::new(0, 300, 0);
    cue(&mut w, 1500, 13, (1500, 1600), at, up);
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).action, 22);
    w.cs_ctx.frames = 1600;
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).actor.world_pos, up.as_vec3());
    assert_eq!(get::<DoorWarp1>(&w, crystal).actor.world_pos, Vec3::new(0.0, 274.0, 0.0));
    // func_80B501E8: (1 - 9 / 19) * 255 = 134.2, the crystal's alpha too.
    cue(&mut w, 1641, 14, (1641, 1660), up, up);
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, get::<EnZl2>(&w, h).draw_config), (23, 2));
    w.cs_ctx.frames = 1650;
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).alpha, get::<EnZl2>(&w, h).actor.shape_shadow_alpha), (134, 134));
    assert_eq!(get::<DoorWarp1>(&w, crystal).crystal_alpha, 134.0);
    // func_80B509A0: gone from sight at the cue's end, with his laugh.
    w.cs_ctx.frames = 1660;
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, get::<EnZl2>(&w, h).draw_config), (24, 0));
    assert_eq!(sfx(&w, NA_SE_EN_GANON_LAUGH), 1);
    update(&mut w, h);
    assert!(!killed(&w, h));
    // func_80B51310: no cue left: both gone.
    w.cs_ctx.npc_actions[0] = None;
    update(&mut w, h);
    assert!(killed(&w, h) && killed(&w, crystal));
}

#[test]
fn zelda_in_the_ending_and_in_the_castles_fall() {
    let Some(a) = assets() else { return };
    // Hyrule Field's layer 11 (cutscene 0xFFF7): type 1.
    let mut w = enter(&a, "ENTR_HYRULE_FIELD_0", "spirit-medallion", |s| s.cutscene_index = 0xFFF7);
    assert_eq!(w.save.scene_layer, 11);
    let h = find::<EnZl2>(&w);
    let z = get_mut::<EnZl2>(&mut w, h);
    assert_eq!((z.actor.params, z.unk_254), (1, 1));
    (z.action, z.cue_id) = (25, 0);
    let at = IVec3::new(0, 500, 0);
    cue(&mut w, 430, 2, (0, 600), at, at);
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).action, 26);
    // func_80B51418: her mouth 1 before frame 431.
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).mouth_tex_index, 1);
    w.cs_ctx.frames = 431;
    update(&mut w, h);
    assert_eq!(get::<EnZl2>(&w, h).mouth_tex_index, 0);
    // EnZl2_PostLimbDraw: the ocarina hers from frame 900.
    w.cs_ctx.frames = 899;
    assert!(!get::<EnZl2>(&w, h).has_ocarina(&w));
    w.cs_ctx.frames = 900;
    assert!(get::<EnZl2>(&w, h).has_ocarina(&w));
    // func_80B513A8: the light under Link, and she goes on as she was.
    let warps = count(&w, ACTOR_DOOR_WARP1);
    cue(&mut w, 1600, 21, (1600, 1700), at, at);
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, count(&w, ACTOR_DOOR_WARP1)), (26, warps + 1));

    // ganon_demo's layer 4: type 4: no timer (EnZl2_Init), running by cue 2, gone at 14.
    let mut w = enter(&a, "ENTR_GANON_BOSS_0", "spirit-medallion", |s| s.cutscene_index = 0xFFF0);
    let h = find::<EnZl2>(&w);
    assert_eq!(get::<EnZl2>(&w, h).actor.params, 4);
    assert_eq!(w.save.sub_timer_state, SUBTIMER_STATE_OFF);
    let z = get_mut::<EnZl2>(&mut w, h);
    (z.action, z.cue_id) = (33, 0);
    cue(&mut w, 10, 2, (0, 100), at, at);
    update(&mut w, h);
    assert_eq!((get::<EnZl2>(&w, h).action, get::<EnZl2>(&w, h).draw_config), (34, 1));
    get_mut::<EnZl2>(&mut w, h).action = 33;
    cue(&mut w, 20, 14, (0, 100), at, at);
    update(&mut w, h);
    assert!(killed(&w, h));
}

/// The courtyard after the opening, a new `En_Zl1` at the window with `flags`.
fn courtyard(a: &Arc<GameAssets>, flags: &[u16]) -> (PlayState, ActorHandle) {
    // (Entered on layer 5, where her object is; then as on layer 0.)
    let mut w = enter(a, "ENTR_CASTLE_COURTYARD_ZELDA_0", "castle-courtyard", |s| s.cutscene_index = 0xFFF1);
    let h = find::<EnZl1>(&w);
    assert_eq!(get::<EnZl1>(&w, h).action, Action::Cues);
    w.save.scene_layer = 0;
    w.cs_ctx.state = CS_STATE_IDLE;
    w.cs_ctx.npc_actions[0] = None;
    w.save.event_chk_inf = Default::default();
    for &f in flags {
        w.save.set_event_chk_inf(f);
    }
    w.audio.log = Some(oot_game::audio::AudioLog::default());
    let at = get::<EnZl1>(&w, h).actor.world_pos;
    let h = w.actor_spawn(ACTOR_EN_ZL1, at, [0; 3], 0).expect("En_Zl1");
    (w, h)
}

/// `EnZl1_Init`'s flags.
#[test]
fn child_zelda_by_the_flags() {
    let Some(a) = assets() else { return };
    let letter = oot_actors::en_zl4::EVENTCHKINF_OBTAINED_ZELDAS_LETTER;
    for (flags, action, text) in [
        (&[][..], Action::Wait, 0xFFFF),
        (&[EVENTCHKINF_09], Action::Wait, 0xFFFF),
        (&[EVENTCHKINF_25, 0x37], Action::Wait, 0xFFFF),
        (&[letter], Action::Talk, 0x703C),
        (&[letter, EVENTCHKINF_09, EVENTCHKINF_25], Action::Talk, 0x703D),
        (&[EVENTCHKINF_09, 0x37], Action::Talk, 0x703D),
    ] {
        let (w, h) = courtyard(&a, flags);
        let z = get::<EnZl1>(&w, h);
        assert_eq!((z.action, z.actor.text_id), (action, text), "{flags:x?}");
    }
    let (w, h) = courtyard(&a, &[EVENTCHKINF_09, EVENTCHKINF_25, 0x37]);
    assert!(killed(&w, h));
}

#[test]
fn child_zeldas_meeting_and_letter() {
    let Some(a) = assets() else { return };
    let (mut w, h) = courtyard(&a, &[]);
    // func_80B4B010: spoken to: her own camera, Link before her.
    get_mut::<EnZl1>(&mut w, h).actor.flags |= ACTOR_FLAG_TALK;
    update(&mut w, h);
    assert_eq!(get::<EnZl1>(&w, h).action, Action::Meet);
    assert!(get::<EnZl1>(&w, h).sub_cam_id > 0);
    let link = w.actors.actor(w.player.unwrap()).unwrap();
    assert_eq!((link.world_pos, link.speed_xz), (Vec3::new(-398.0, 84.0, 0.0), 0.0));
    // func_80B4B240: 0x702E at her animation's frame 64.
    for _ in 0..70 {
        update(&mut w, h);
        if get::<EnZl1>(&w, h).unk_1e2 == 1 {
            break;
        }
    }
    assert_eq!((get::<EnZl1>(&w, h).unk_1e2, w.msg_ctx.text_id), (1, 0x702E));
    // Step 9: _132D8 over, the Triforce's story.
    get_mut::<EnZl1>(&mut w, h).unk_1e2 = 9;
    for _ in 0..200 {
        update(&mut w, h);
        if get::<EnZl1>(&w, h).action != Action::Meet {
            break;
        }
    }
    assert_eq!(get::<EnZl1>(&w, h).action, Action::Story);
    assert_eq!(w.cs_ctx.segment.as_ref().unwrap().name, "gTriforceCreationStartCs");
    assert_eq!(w.save.cutscene_trigger, 1);
    // func_80B4B8B4, func_80B4BBC4: the script over (never begun here): 0x7039.
    update(&mut w, h);
    assert_eq!(get::<EnZl1>(&w, h).action, Action::StoryOver);
    update(&mut w, h);
    assert_eq!((get::<EnZl1>(&w, h).action, get::<EnZl1>(&w, h).unk_1e2, w.msg_ctx.text_id), (Action::Letter, 0, 0x7039));
    // func_80B4BF2C's step 2: the letter offered till she has a parent, then the camera's Link's.
    let cam = get::<EnZl1>(&w, h).sub_cam_id;
    assert_eq!(w.active_cam_id, cam);
    let link = w.player;
    let z = get_mut::<EnZl1>(&mut w, h);
    (z.unk_1e2, z.actor.parent) = (2, link);
    update(&mut w, h);
    let z = get::<EnZl1>(&w, h);
    assert_eq!((z.unk_1e2, z.actor.parent, w.active_cam_id), (3, None, 0));
}

#[test]
fn the_grounds_pieces() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GANON_BOSS_0", "spirit-medallion", |s| s.cutscene_index = 0xFFF0);
    assert_eq!(w.save.scene_layer, 4);
    // func_80978030's sizes, by the piece's number in its three.
    let mut seen = 0;
    for h in w.actors.all() {
        let Some(g) = w.actors.downcast::<DemoGeff>(h) else { continue };
        let scale = [Vec3::splat(0.3), Vec3::new(0.15, 0.29, 0.12), Vec3::new(0.1, 0.15, 0.2)][g.actor.params as usize % 3];
        assert_eq!((g.action, g.draw_config, g.actor.scale), (1, 1, scale));
        seen += 1;
    }
    assert_eq!(seen, count(&w, ACTOR_DEMO_GEFF));
    assert!(seen > 0);
    // DemoGeff_Init: 0 to 8 only.
    let h = w.actor_spawn(ACTOR_DEMO_GEFF, Vec3::ZERO, [0; 3], 9).unwrap();
    assert!(killed(&w, h));
    // func_809781FC, func_809782A0: 0 to 2 with Demo_Gt 1, 3 to 5 with 2, 6 to 8 left where they are.
    for (piece, tower) in [(0, 1), (4, 2), (7, 2)] {
        let t = w.actors.all().into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_DEMO_GT && a.params == tower && !a.killed)).expect("Demo_Gt");
        let base = w.actors.actor(t).unwrap().world_pos;
        let at = base + Vec3::new(5.0, 6.0, 7.0);
        let h = w.actor_spawn(ACTOR_DEMO_GEFF, at, [0; 3], piece).unwrap();
        update(&mut w, h);
        update(&mut w, h);
        assert_eq!((get::<DemoGeff>(&w, h).demo_gt, get::<DemoGeff>(&w, h).delta_pos), (Some(t), Vec3::new(5.0, 6.0, 7.0)));
        w.actors.actor_mut(t).unwrap().world_pos.y -= 100.0;
        update(&mut w, h);
        let moved = if piece == 7 { 0.0 } else { 100.0 };
        assert_eq!(get::<DemoGeff>(&w, h).actor.world_pos, at - Vec3::new(0.0, moved, 0.0));
        w.actors.actor_mut(t).unwrap().world_pos = base;
    }
}

/// `EndTitle_DrawFull`, `EndTitle_DrawNintendoLogo`: each word's alpha, a step a drawn frame.
#[test]
fn the_last_words_fade_in() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_CASTLE_COURTYARD_ZELDA_0", "castle-courtyard", |s| s.cutscene_index = 0xFFF0);
    let words = |w: &mut PlayState, h: ActorHandle, frame: u16| {
        w.cs_ctx.frames = frame;
        let mut t = w.actors.take(h).unwrap();
        t.draw_update(w);
        w.actors.put_back(h, t);
        let t = get::<EndTitle>(w, h);
        (t.end_alpha, t.tloz_alpha, t.oot_alpha)
    };
    let h = find::<EndTitle>(&w);
    let t = get_mut::<EndTitle>(&mut w, h);
    (t.end_alpha, t.tloz_alpha, t.oot_alpha) = (0, 0, 0);
    assert_eq!(words(&mut w, h, 810), (0, 0, 0));
    assert_eq!(words(&mut w, h, 811), (0, 15, 0));
    assert_eq!(words(&mut w, h, 851), (0, 30, 15));
    assert_eq!(words(&mut w, h, 891), (7, 45, 30));
    // Till 200 or over: 29 sevens, 14 fifteens.
    for f in 892..950 {
        words(&mut w, h, f);
    }
    assert_eq!(words(&mut w, h, 950), (203, 210, 210));
    // "Presented by Nintendo": from 1101, by 3, to 255.
    let h = w.actor_spawn(ACTOR_END_TITLE, Vec3::ZERO, [0; 3], 1).unwrap();
    assert_eq!(words(&mut w, h, 1100).0, 0);
    assert_eq!(words(&mut w, h, 1101).0, 3);
    for f in 1102..1200 {
        words(&mut w, h, f);
    }
    assert_eq!(words(&mut w, h, 1200).0, 255);
}
