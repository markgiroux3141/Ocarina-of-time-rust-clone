//! The Forest Temple's exit (GAME-13 milestone 6) against the C: `Door_Warp1`'s adult warp and blue
//! crystal (`z_door_warp1.c`), one-point 9704 (`z_onepointdemo.c`), `Demo_Sa`'s Forest Medallion and
//! her other uses (`z_demo_sa.c`), and the Deku Tree Sprout (`z_obj_dekujr.c`).
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::{IVec3, Vec3};
use oot_actors::PlayExt;
use oot_actors::boss_goma::ACTOR_DOOR_WARP1;
use oot_actors::demo_effect::ACTOR_DEMO_EFFECT;
use oot_actors::demo_sa::*;
use oot_actors::door_warp1::{Action, DoorWarp1, WARP_BLUE_CRYSTAL, WARP_DUNGEON_ADULT, WARP_SAGES};
use oot_actors::obj_dekujr::{ACTOR_OBJ_DEKUJR, ObjDekujr};
use oot_game::actor_ctx::ActorHandle;
use oot_game::audio::sfx::*;
use oot_game::cutscene::CsCmdActorCue;
use oot_game::item::QUEST_MEDALLION_FOREST;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{CHAMBER_CS_FOREST, CHAMBER_CS_WATER, SaveContext};
use oot_game::transition::{TRANS_TRIGGER_START, TRANS_TYPE_FADE_WHITE, TRANS_TYPE_FADE_WHITE_SLOW};

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// `entrance` as an adult with `preset`, the sound log on; `change` to the save first.
fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}

/// The first living `T` that `pick` takes.
fn find<T: oot_game::actor_ctx::ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Option<ActorHandle> {
    w.actors.all().into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick))
}

fn sfx_on(w: &PlayState, frame: u32, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx.iter().any(|&(f, s, _)| f == frame && s == id)
}

fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// `GND_BOSSROOM_CENTER_*` (`z_boss_ganondrof.h`).
const CENTER: Vec3 = Vec3::new(14.0, -33.0, -3315.0);

/// Phantom Ganon's room, him beaten: the warp his init leaves, Link away from it.
fn boss_room(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_FOREST_TEMPLE_BOSS_0", "forest-boss-beaten", change);
    idle(&mut w, 3);
    let warp = |w: &PlayState| find::<DoorWarp1>(w, |d| d.actor.params == WARP_DUNGEON_ADULT);
    let h = warp(&w).unwrap_or_else(|| w.actor_spawn(ACTOR_DOOR_WARP1, CENTER, [0; 3], WARP_DUNGEON_ADULT).expect("the warp"));
    w.place_player(CENTER + Vec3::new(200.0, 0.0, 100.0), 0);
    (w, h)
}

fn warp(w: &PlayState, h: ActorHandle) -> &DoorWarp1 {
    w.actors.downcast::<DoorWarp1>(h).expect("the warp")
}

/// Link into the grown warp; the frame he's taken.
fn step_in(w: &mut PlayState, h: ActorHandle) {
    for _ in 0..100 {
        if warp(w, h).action == Action::AdultWarpIdle {
            break;
        }
        idle(w, 1);
    }
    assert_eq!(warp(w, h).action, Action::AdultWarpIdle);
    w.place_player(CENTER + Vec3::new(20.0, 0.0, 10.0), 0);
    idle(w, 1);
    assert_eq!(warp(w, h).action, Action::Func8099A508);
}

#[test]
fn the_adult_warp_grows_to_a_tenth_and_waits() {
    let Some(a) = assets() else { return };
    let (mut w, h) = boss_room(&a, |_| {});
    // Its lights lit from the setup; func_8099A3A4: scale 2 a frame to 10, unk_1AE and unk_1B0 4 a
    // frame while under 120 and 230 (-140 to 120, -80 to 232), then idle the update after.
    for _ in 0..100 {
        idle(&mut w, 1);
        if warp(&w, h).action == Action::AdultWarpIdle {
            break;
        }
        assert_eq!(warp(&w, h).action, Action::Func8099A3A4);
        if warp(&w, h).unk_1b0 > -80 {
            // (Its first update is the frame after its spawn.)
            assert!(sfx_on(&w, w.audio.frames, NA_SE_EV_WARP_HOLE - SFX_FLAG));
        }
    }
    let d = warp(&w, h);
    assert_eq!((d.scale, d.unk_1ae, d.unk_1b0, d.action), (10, 120, 232, Action::AdultWarpIdle));
    assert_eq!((d.actor.scale, d.crystal_alpha, d.actor.shape_y_offset), (Vec3::splat(0.1), 0.0, -400.0));
    assert!(d.upper_light.is_some() && d.lower_light.is_some());
}

#[test]
fn the_adult_warp_lifts_link_turns_him_and_gives_the_medallion() {
    let Some(a) = assets() else { return };
    let (mut w, h) = boss_room(&a, |_| {});
    step_in(&mut w, h);
    // One-point 9704: its two keyframes on CAM_SET_CS_C; Link walking to the centre; no sound yet.
    let cam = w.camera(w.active_cam_id).unwrap();
    assert_eq!((cam.setting, cam.cs_info.key_frame_cnt), (oot_game::onepoint::CAM_SET_CS_C, 2));
    assert_eq!((w.player().cs_mode, w.player().unk_450.x, w.player().unk_450.z), (10, CENTER.x, CENTER.z));
    assert_eq!(warp(&w, h).unk_1b2, 20);
    // func_8099A508: 20 updates counting down, the 21st the sound and AdultWarpOut.
    idle(&mut w, 20);
    assert_eq!((warp(&w, h).action, warp(&w, h).unk_1b2), (Action::Func8099A508, 0));
    idle(&mut w, 1);
    assert!(sfx_on(&w, w.audio.frames, NA_SE_EV_LINK_WARP));
    assert_eq!((warp(&w, h).action, warp(&w, h).unk_1b2), (Action::AdultWarpOut, 50));
    let ph = w.player.unwrap();
    let mut max_rise: f32 = 0.0;
    for k in 1..=161 {
        let yaw = w.actors.actor(ph).unwrap().shape_rot.y;
        idle(&mut w, 1);
        let p = w.actors.actor(ph).unwrap();
        max_rise = max_rise.max(p.world_pos.y - CENTER.y);
        let d = warp(&w, h);
        assert_eq!(d.warp_timer, k);
        // unk_1B2 under 31 from the 20th: rising; 0 from the 50th: turning, 40 a frame faster.
        if (20..60).contains(&k) {
            assert_eq!(p.gravity, 0.014, "update {k}");
        }
        assert_eq!(d.unk_1b8 as i32, (40 * (k as i32 - 49)).clamp(0, 4000), "update {k}");
        if k > 50 {
            assert_eq!(p.shape_rot.y, yaw.wrapping_sub(d.unk_1b8), "update {k}");
        }
        // 1 - (160 - k) / 100 over 0: the lights and the fog's near down; the room gone under -300.
        let dark = 1.0 - (160 - k as i32) as f32 / 100.0;
        assert_eq!(w.env_ctx.adj_fog_near, if dark > 0.0 { (-500.0 * dark) as i16 } else { 0 }, "update {k}");
        assert_eq!(w.room_ctx.cur.loaded, w.env_ctx.adj_fog_near >= -300, "update {k}");
        // The grey fill from 141, over 20 frames.
        assert_eq!(w.transition.screen_fill, (k >= 141).then(|| [160, 160, 160, (255.0 * ((k as i32 - 140) as f32 / 20.0).min(1.0)) as u8]), "update {k}");
        assert_eq!(w.transition.trigger == TRANS_TRIGGER_START, k == 161, "update {k}");
    }
    // At 35 over it he's stopped (his gravity and speed 0): he's no more than one frame past.
    assert!(max_rise > 35.0 && max_rise < 40.0, "{max_rise}");
    // The Forest Temple's first time: EVENTCHKINF_48, the medallion, the Chamber's Forest cutscene; a
    // white fade out, the slow white in.
    assert!(w.save.get_event_chk_inf(0x48));
    assert!(w.save.check_quest_item(QUEST_MEDALLION_FOREST));
    assert_eq!(w.save.chamber_cutscene_num, CHAMBER_CS_FOREST);
    assert_eq!(Some(w.transition.next_entrance_index), w.entrance_by_name("ENTR_CHAMBER_OF_THE_SAGES_0"));
    // CS_INDEX_NONE (0), not NEXT_CS_INDEX_NONE: the way out is chosen once, though the timer runs on.
    assert_eq!(w.save.next_cutscene_index, 0);
    idle(&mut w, 2);
    assert_eq!(Some(w.transition.next_entrance_index), w.entrance_by_name("ENTR_CHAMBER_OF_THE_SAGES_0"));
    assert_eq!((w.transition.ty, w.save.next_transition_type), (TRANS_TYPE_FADE_WHITE, TRANS_TYPE_FADE_WHITE_SLOW));
}

/// The entrance the adult warp of `scene_id` leaves by, its timer run out at once.
fn way_out(a: &Arc<GameAssets>, scene_id: u16, change: impl FnOnce(&mut SaveContext)) -> (PlayState, u16) {
    let (mut w, h) = boss_room(a, change);
    step_in(&mut w, h);
    idle(&mut w, 21);
    w.scene_id = scene_id;
    w.actors.downcast_mut::<DoorWarp1>(h).unwrap().warp_timer = 160;
    update(&mut w, h);
    assert_eq!(w.transition.trigger, TRANS_TRIGGER_START);
    let e = w.transition.next_entrance_index;
    (w, e)
}

#[test]
fn each_boss_rooms_way_out() {
    let Some(a) = assets() else { return };
    let e = |w: &PlayState, n: &str| w.entrance_by_name(n).unwrap();
    // The Forest Temple's again: the meadow's spawn 3 for an adult, 2 for a child.
    let (w, out) = way_out(&a, 0x14, |s| s.set_event_chk_inf(0x48));
    assert_eq!(out, e(&w, "ENTR_SACRED_FOREST_MEADOW_3"));
    assert!(!w.save.check_quest_item(QUEST_MEDALLION_FOREST));
    // The Fire Temple's: Kakariko with CS_INDEX_3 (no Chamber).
    let (w, out) = way_out(&a, 0x15, |_| {});
    assert_eq!((out, w.save.next_cutscene_index), (e(&w, "ENTR_KAKARIKO_VILLAGE_0"), 0xFFF3));
    assert!(w.save.get_event_chk_inf(0x49) && w.save.check_quest_item(1));
    // The Water Temple's: the Chamber, Ruto's.
    let (w, out) = way_out(&a, 0x16, |_| {});
    assert_eq!((out, w.save.chamber_cutscene_num), (e(&w, "ENTR_CHAMBER_OF_THE_SAGES_0"), CHAMBER_CS_WATER));
    assert!(w.save.get_event_chk_inf(0x4A) && w.save.check_quest_item(2));
    // The Spirit and Shadow Temples' go by the medallions themselves.
    let (w, out) = way_out(&a, 0x17, |_| {});
    assert_eq!((out, w.save.chamber_cutscene_num, w.save.check_quest_item(3)), (e(&w, "ENTR_CHAMBER_OF_THE_SAGES_0"), 3, true));
    let (w, out) = way_out(&a, 0x18, |s| s.inventory.quest_items |= 1 << 4);
    assert_eq!(out, e(&w, "ENTR_GRAVEYARD_8"));
}

#[test]
fn the_chamber_of_the_sages_gives_the_forest_medallion_then_the_sprout() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_CHAMBER_OF_THE_SAGES_0", "forest-medallion", |s| s.inventory.quest_items &= !1);
    let (mut texts, mut held, mut rose, mut medallion, mut warp_seen) = (Vec::new(), false, None, None, false);
    let mut prev = PadState::default();
    let mut actions = Vec::new();
    for f in 0..3000 {
        // A pressed on alternate frames: the texts read.
        let pad = PadState { button: if f % 2 == 0 { BTN_A } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
        let Some(sa) = find::<DemoSa>(&w, |s| s.actor.params == 0) else { continue };
        let s = w.actors.downcast::<DemoSa>(sa).unwrap();
        if actions.last().map(|x: &(i32, u16)| x.0) != Some(s.action) {
            actions.push((s.action, w.cs_ctx.frames as u16));
        }
        if s.action == DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP {
            rose.get_or_insert(f);
            warp_seen |= find::<DoorWarp1>(&w, |d| d.actor.params == WARP_SAGES).is_some();
        }
        if s.action == DEMOSA_ACTION_END_MEDALLION_CS {
            medallion.get_or_insert(w.actors.all().into_iter().any(|h| w.actors.actor(h).is_some_and(|x| x.id == ACTOR_DEMO_EFFECT && x.params & 0xFF == 0xB)));
        }
        // The blue crystal: Link hung 55 over it, the room dark, until it's lit.
        if let Some(c) = find::<DoorWarp1>(&w, |d| d.actor.params == WARP_BLUE_CRYSTAL)
            && matches!(warp(&w, c).action, Action::BlueCrystal)
        {
            held = true;
            assert_eq!(w.env_ctx.adj_fog_near, -500);
        }
        let t = w.msg_ctx.text_id;
        if w.message_state() != 0 && texts.last() != Some(&t) {
            texts.push(t);
        }
        if w.transition.trigger == TRANS_TRIGGER_START {
            break;
        }
    }
    eprintln!("actions {actions:?}; texts {texts:x?}");
    assert!(held && warp_seen);
    // The actions in sActionFuncs' order; the warp on channel 4's cue 2 (frame 165), the arms on its
    // cue 3 (466), the medallion on channel 6's cue 2 (612).
    assert_eq!(actions.iter().map(|x| x.0).collect::<Vec<_>>(), (DEMOSA_ACTION_SETUP_FOREST_MEDALLION_CS..=DEMOSA_ACTION_END_MEDALLION_CS).collect::<Vec<_>>());
    let frame = |act: i32| actions.iter().find(|x| x.0 == act).unwrap().1;
    assert!(frame(DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP).abs_diff(165) <= 2);
    // 10000 / (250 / 3): 120 updates.
    assert!((frame(DEMOSA_ACTION_CHAMBER_OF_SAGES_DIALOG) - frame(DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP)).abs_diff(120) <= 1);
    assert!(frame(DEMOSA_ACTION_RAISE_ARMS_FOR_MEDALLION).abs_diff(466) <= 2);
    assert!(frame(DEMOSA_ACTION_END_MEDALLION_CS).abs_diff(612) <= 2);
    assert_eq!(medallion, Some(true));
    assert!(w.save.check_quest_item(QUEST_MEDALLION_FOREST));
    assert_eq!(texts, [0x106A, 0x108F, 0x1090, 0x003E, 0x106B]);
    // Terminator 100: Kokiri Forest with 0xFFF8 (layer 12): the Sprout.
    assert_eq!(Some(w.transition.next_entrance_index), w.entrance_by_name("ENTR_KOKIRI_FOREST_0"));
    assert_eq!(w.save.cutscene_index, 0xFFF8);
}

fn dekujr(w: &PlayState) -> Option<ActorHandle> {
    find::<ObjDekujr>(w, |_| true)
}

#[test]
fn the_sprout_comes_up_on_its_cue() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_KOKIRI_FOREST_0", "forest-medallion", |s| s.cutscene_index = 0xFFF8);
    assert_eq!(w.save.scene_layer, 12);
    for _ in 0..30 {
        idle(&mut w, 1);
        if dekujr(&w).is_some() {
            break;
        }
    }
    let h = dekujr(&w).expect("the Sprout on layer 12");
    let d = w.actors.downcast::<ObjDekujr>(h).unwrap();
    assert_eq!((d.unk_19b, d.actor.scale), (1, Vec3::splat(0.4)));
    // A cue from (0, 0, 0) to (100, 200, -50) over 100 frames: at its start the first time, then a
    // 100th of the way each update.
    let cue = CsCmdActorCue { action: 1, start_frame: 0, end_frame: 100, rot: [1, 2, 3], start_pos: IVec3::new(10, 20, 30), end_pos: IVec3::new(110, 220, -20), normal: IVec3::ZERO };
    w.cs_ctx.state = 2;
    w.cs_ctx.npc_actions[1] = Some(cue);
    w.cs_ctx.frames = 50;
    w.actors.downcast_mut::<ObjDekujr>(h).unwrap().unk_19c = 0;
    update(&mut w, h);
    let d = w.actors.actor(h).unwrap();
    assert!(d.world_pos.distance(Vec3::new(11.0, 22.0, 29.5)) < 1e-4, "{}", d.world_pos);
    assert_eq!([d.shape_rot.x, d.shape_rot.y, d.shape_rot.z], [1, 2, 3]);
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().world_pos.distance(Vec3::new(12.0, 24.0, 29.0)) < 1e-4);
    // Past the cue's end: still.
    w.cs_ctx.frames = 101;
    update(&mut w, h);
    assert_eq!(w.actors.actor(h).unwrap().velocity, Vec3::ZERO);
    // The script over: talking.
    w.cs_ctx.state = 0;
    w.save.cutscene_index = 0;
    update(&mut w, h);
    let d = w.actors.downcast::<ObjDekujr>(h).unwrap();
    assert_eq!((d.unk_19b, d.unk_19c), (0, 2));
}

#[test]
fn the_sprout_needs_the_medallion_and_an_adult_and_talks() {
    let Some(a) = assets() else { return };
    let settle = |change: fn(&mut SaveContext)| {
        // Beside the Deku Tree (room 1).
        let mut w = enter(&a, "ENTR_KOKIRI_FOREST_1", "forest-medallion", change);
        idle(&mut w, 5);
        w
    };
    assert!(dekujr(&settle(|s| s.inventory.quest_items &= !1)).is_none(), "no medallion");
    // func_80035BFC(15): its story, then 0x1066 (INFTABLE_66), then 0x1078 (EVENTCHKINF_5C).
    let text = |w: &PlayState| dekujr(w).and_then(|h| w.actors.actor(h)).map(|x| x.text_id);
    let w = settle(|_| {});
    assert_eq!(w.save.scene_layer, 3);
    assert_eq!(text(&w), Some(0x1062));
    assert_eq!(text(&settle(|s| s.set_inf_table(0x66))), Some(0x1066));
    assert_eq!(text(&settle(|s| s.set_event_chk_inf(0x5C))), Some(0x1078));
    // Beside it: A talks: 0x1062 (no choice in it), INFTABLE_66 as it closes, so 0x1066 next.
    let mut w = settle(|_| {});
    let h = dekujr(&w).unwrap();
    let (pos, yaw) = w.actors.actor(h).map(|x| (x.world_pos, x.shape_rot.y)).unwrap();
    let dir = Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw));
    w.place_player(pos + dir * 75.0, yaw.wrapping_add(i16::MIN));
    let mut texts = Vec::new();
    let mut prev = PadState::default();
    for f in 0..900 {
        let pad = PadState { button: if f > 5 && f % 4 == 0 { BTN_A } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
        if w.message_state() != 0 && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
        if texts.len() >= 2 && w.message_state() == 0 {
            break;
        }
    }
    assert_eq!(texts, [0x1062, 0x1066]);
    assert_eq!(w.actors.actor(h).unwrap().id, ACTOR_OBJ_DEKUJR);
}

/// Saria spawned with `params` in the Chamber, her cue on channel 4 set by hand.
fn saria(a: &Arc<GameAssets>, params: i16) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_CHAMBER_OF_THE_SAGES_0", "forest-medallion", |s| s.chamber_cutscene_num = CHAMBER_CS_WATER);
    idle(&mut w, 3);
    let h = w.actor_spawn(ACTOR_DEMO_SA, Vec3::new(0.0, 6.0, 0.0), [0; 3], params).expect("Saria");
    (w, h)
}

fn cue(w: &mut PlayState, action: Option<u16>) {
    w.cs_ctx.state = 2;
    w.cs_ctx.npc_actions[4] = action.map(|action| CsCmdActorCue { action, start_frame: 0, end_frame: 100, rot: [0, 0x1000, 0], start_pos: IVec3::new(5, 6, 7), end_pos: IVec3::ZERO, normal: IVec3::ZERO });
}

fn sa(w: &PlayState, h: ActorHandle) -> &DemoSa {
    w.actors.downcast::<DemoSa>(h).unwrap()
}

#[test]
fn the_sages_magic_fades_in_and_out_and_starts_over_with_the_script() {
    let Some(a) = assets() else { return };
    let (mut w, h) = saria(&a, 2);
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config, sa(&w, h).eye_index), (DEMOSA_ACTION_SAGE_INVISIBLE, DEMOSA_DRAW_NOTHING, SARIA_EYE_CLOSED));
    // Cue 4: the fade, 10 frames (kREG(5) + 10).
    cue(&mut w, Some(4));
    update(&mut w, h);
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config, sa(&w, h).alpha), (DEMOSA_ACTION_SAGE_FADE, DEMOSA_DRAW_XLU, 0));
    for k in 1..=9 {
        update(&mut w, h);
        assert_eq!(sa(&w, h).alpha, (k as f32 / 10.0 * 255.0) as i32);
    }
    update(&mut w, h);
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config, sa(&w, h).alpha), (DEMOSA_ACTION_AWAIT_LIGHT_BALL, DEMOSA_DRAW_OPA, 255));
    // From frame 32 of gSariaSealGanonAnim her eyes are lowered.
    for _ in 0..40 {
        update(&mut w, h);
    }
    assert_eq!((sa(&w, h).eye_index, sa(&w, h).mouth_index), (SARIA_EYE_HALF, SARIA_MOUTH_CLOSED2));
    // Another cue: out, her ball of light once.
    cue(&mut w, Some(5));
    update(&mut w, h);
    assert_eq!((sa(&w, h).action, sa(&w, h).is_light_ball), (DEMOSA_ACTION_SAGE_FADE, true));
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config), (DEMOSA_ACTION_SAGE_INVISIBLE, DEMOSA_DRAW_NOTHING));
    assert!(sa(&w, h).is_light_ball);
    // func_8098E554: the script over, she can do it again.
    w.cs_ctx.state = 0;
    update(&mut w, h);
    assert!(!sa(&w, h).is_light_ball);
}

#[test]
fn the_credits_saria_sits_looks_down_and_up() {
    let Some(a) = assets() else { return };
    let (mut w, h) = saria(&a, 4);
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config), (DEMOSA_ACTION_CREDITS_INVISIBLE, DEMOSA_DRAW_NOTHING));
    cue(&mut w, Some(7));
    update(&mut w, h);
    let s = sa(&w, h);
    assert_eq!((s.action, s.draw_config, s.actor.world_pos, s.actor.shape_rot.y), (DEMOSA_ACTION_CREDITS_FADE_IN, DEMOSA_DRAW_XLU, Vec3::new(5.0, 6.0, 7.0), 0x1000));
    for _ in 0..10 {
        update(&mut w, h);
    }
    assert_eq!((sa(&w, h).action, sa(&w, h).draw_config, sa(&w, h).alpha), (DEMOSA_ACTION_CREDITS_FACING_FORWARD, DEMOSA_DRAW_OPA, 255));
    cue(&mut w, Some(8));
    update(&mut w, h);
    assert!(sa(&w, h).skel.is("gSariaSitting1Anim"));
    assert_eq!(sa(&w, h).action, DEMOSA_ACTION_CREDITS_LOOK_DOWN_AT_DARUNIA);
    cue(&mut w, Some(9));
    update(&mut w, h);
    assert!(sa(&w, h).skel.is("gSariaSitting2Anim"));
    for _ in 0..200 {
        if sa(&w, h).action == DEMOSA_ACTION_CREDITS_FACING_FORWARD {
            break;
        }
        update(&mut w, h);
    }
    assert!(sa(&w, h).skel.is("gSariaSitting3Anim"));
}
