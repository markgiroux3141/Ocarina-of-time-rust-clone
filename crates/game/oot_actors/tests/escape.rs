//! GAME-19 against the C: Zelda in Ganon's Tower (`z_en_zl3.c`), the bars (`z_bg_zg.c`) and the time's
//! end (`z_en_eg.c`), and what the falling tower has of its own (`func_8009BEEC`,
//! `Play_LoadToLastEntrance`), on the `castle-escape` preset.
//!
//! Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with Link put, the switches set and
//! the boss's commands written for it: nothing is walked or fought. Expected values are worked out from
//! the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::bg_mori_bigst::ACTOR_EN_TEST;
use oot_actors::bg_zg::{ACTOR_BG_ZG, BgZg};
use oot_actors::door_warp1::DoorWarp1;
use oot_actors::en_eg::EnEg;
use oot_actors::en_item00::{EnItem00, ITEM00_RECOVERY_HEART};
use oot_actors::en_zl3::{self as zl3, ACTOR_EN_ZL3, EnZl3};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::*;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::message::{TEXT_STATE_CLOSING, TEXT_STATE_NONE};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE};
use oot_game::transition::TRANS_TRIGGER_START;

const EXTERIOR: &str = "ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0";
/// Room 1 of the tower's rooms, spawn 4: the Stalfos'.
const STALFOS: &str = "ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_4";

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at `entrance` on `castle-escape`, `edit` applied; three frames on: a frame, her
/// object's, her first update.
fn enter(a: &Arc<GameAssets>, entrance: &str, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("castle-escape").unwrap();
    edit(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 3);
    w
}
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
/// Till Link's walked in (`Play_InCsMode` over), and her back at the start, waiting.
fn walked_in(w: &mut PlayState) {
    for _ in 0..100 {
        if !w.play_in_cs_mode() {
            break;
        }
        idle(w, 1);
    }
    assert!(!w.play_in_cs_mode());
    let z = zelda_mut(w);
    (z.action, z.unk_314, z.actor.world_pos, z.actor.prev_pos) = (28, 0, z.actor.home_pos, z.actor.home_pos);
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
#[track_caller]
fn zelda(w: &PlayState) -> (ActorHandle, &EnZl3) {
    let h = zl3::find(w).expect("her");
    (h, w.actors.downcast(h).unwrap())
}
#[track_caller]
fn zelda_mut(w: &mut PlayState) -> &mut EnZl3 {
    let h = zl3::find(w).expect("her");
    w.actors.downcast_mut(h).unwrap()
}
/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    let link = w.player.and_then(|p| w.actors.actor(p)).map(|p| p.world_pos).unwrap();
    let d = link - a.base().world_pos;
    a.base_mut().xz_dist_to_player = d.x.hypot(d.z);
    a.base_mut().yaw_towards_player = eng_math::atan2_s(d.z, d.x);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}
fn updates(w: &mut PlayState, h: ActorHandle, n: usize) {
    for _ in 0..n {
        update(w, h);
    }
}
fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}
fn anim(z: &EnZl3) -> &str {
    z.skel.animation.as_ref().unwrap().name.rsplit("Anim_").next().unwrap()
}
/// How many draws, opaque and translucent, and the first one's bones.
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize, usize) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa.len(), out.xlu.len(), out.opa.iter().chain(&out.xlu).next().map_or(0, |c| c.bones.len()))
}
/// One of her in Ganondorf's room (Boss_Ganon isn't there yet to spawn her), one update on.
fn over_ganondorf(a: &Arc<GameAssets>, params: i16) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_GANONDORF_BOSS_0", |s| {
        s.respawn_flag = 0;
        s.sub_timer_state = oot_game::save::SUBTIMER_STATE_OFF;
        s.sub_timer_seconds = 0;
    });
    let h = w.actor_spawn(ACTOR_EN_ZL3, Vec3::new(0.0, 0.0, -100.0), [0; 3], params).expect("spawned");
    update(&mut w, h);
    (w, h)
}

#[test]
fn the_bars_rise_when_the_switch_is_set() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, EXTERIOR, |_| {});
    // All four shut; the first is flag 0x20's.
    let bars = all::<BgZg>(&w);
    assert_eq!(bars.len(), 4);
    let h = *bars.iter().find(|&&h| w.actors.actor(h).unwrap().params == 0x2000).unwrap();
    updates(&mut w, h, 3);
    assert_eq!(w.actors.downcast::<BgZg>(h).unwrap().action, 0);
    w.flags.set_switch(0x20);
    // func_808C0CD4: the sound; then 24 up a frame, gone at 240.
    update(&mut w, h);
    assert_eq!((w.actors.downcast::<BgZg>(h).unwrap().action, sfx(&w, NA_SE_EV_METALDOOR_OPEN)), (1, 1));
    updates(&mut w, h, 9);
    let b = w.actors.actor(h).unwrap();
    assert_eq!((b.world_pos.y - b.home_pos.y, b.killed), (216.0, false));
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
    // BgZg_Init with the switch set: not there. The castle's (8, 9) are larger.
    let gone = w.actor_spawn(ACTOR_BG_ZG, Vec3::ZERO, [0; 3], 0x2000);
    assert!(gone.ok().is_none_or(|h| w.actors.actor(h).is_none_or(|a| a.killed)));
    let w = enter(&a, "ENTR_INSIDE_GANONS_CASTLE_COLLAPSE_0", |_| {});
    let scale = w.actors.actor(all::<BgZg>(&w)[0]).unwrap().scale;
    assert_eq!(scale, Vec3::new(1.3, 1.2, 1.3));
}

#[test]
fn the_time_up_link_starts_over_from_the_top() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_6", |_| {});
    let h = all::<EnEg>(&w)[0];
    update(&mut w, h);
    assert_ne!(w.transition.trigger, TRANS_TRIGGER_START);
    // The clock runs: 20 frames in the middle, 20 on its way to the corner, then a second every 20.
    // The first with the last of the way, as the C falls through to the tick.
    for _ in 0..100 {
        if w.save.sub_timer_state == oot_game::save::SUBTIMER_STATE_DOWN_TICK {
            break;
        }
        assert_eq!(w.save.sub_timer_seconds, 180);
        idle(&mut w, 1);
    }
    assert_eq!(w.save.sub_timer_seconds, 179);
    idle(&mut w, 20);
    assert_eq!(w.save.sub_timer_seconds, 178);
    w.save.sub_timer_seconds = 0;
    w.save.equips.button_items[0] = oot_game::item::ITEM_NONE;
    update(&mut w, h);
    // Play_LoadToLastEntrance: the exterior, whichever scene of the collapse; the Master Sword back.
    let top = a.scenes.entrance_index(EXTERIOR).unwrap();
    assert_eq!((w.transition.trigger, w.transition.next_entrance_index as usize), (TRANS_TRIGGER_START, top as usize));
    assert_eq!((w.save.respawn_flag, w.save.equips.button_items[0]), (-2, oot_game::item::ITEM_SWORD_MASTER));
    // Play_SetupRespawnPoint kept the switches: the tower's still falling there.
    assert_ne!(w.save.respawn[oot_game::save::RESPAWN_MODE_DOWN].temp_swch_flags & 1 << 0x17, 0);
    // sVoided: once.
    update(&mut w, h);
    assert_eq!(sfx(&w, NA_SE_OC_ABYSS), 1);
}

#[test]
fn one_of_her_waits_by_the_entrance_he_came_in_by() {
    let Some(a) = assets() else { return };
    // func_80B57890: (scene, spawn) -> her switch.
    for (entrance, flag) in [
        (EXTERIOR, 0x20),
        ("ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_2", 0x21),
        ("ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_4", 0x22),
        ("ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_6", 0x23),
        ("ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_0", 0x24),
        ("ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_2", 0x25),
        (STALFOS, 0x26),
        ("ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_6", 0x27),
        ("ENTR_INSIDE_GANONS_CASTLE_COLLAPSE_0", 0x29),
    ] {
        let w = enter(&a, entrance, |_| {});
        let them = all::<EnZl3>(&w);
        assert_eq!(them.len(), 1, "{entrance}");
        let z: &EnZl3 = w.actors.downcast(them[0]).unwrap();
        assert_eq!((z.actor.params >> 8 & 0xFF, z.action, z.draw_config), (flag, 28, 1), "{entrance}");
        // The clock's still going.
        assert!((178..=180).contains(&w.save.sub_timer_seconds), "{entrance}: {}", w.save.sub_timer_seconds);
        assert_eq!(drawn(&w, them[0]), (1, 0, 21));
    }
    // An odd spawn (back through a door), or her bars open already: no one.
    let w = enter(&a, "ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_3", |_| {});
    assert!(all::<EnZl3>(&w).is_empty());
    let w = enter(&a, "ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_2", |s| s.respawn[0].temp_swch_flags |= 1 << 1);
    assert!(all::<EnZl3>(&w).is_empty());
}

#[test]
fn with_no_time_left_the_escape_starts_over() {
    let Some(a) = assets() else { return };
    // func_80B59698: switches 0x20 to 0x2A set, the time up.
    let w = enter(&a, EXTERIOR, |s| {
        s.sub_timer_seconds = 0;
        s.respawn[0].temp_swch_flags |= 0x7FF;
        s.health = 0x10;
        s.magic = 0;
    });
    let (_, z) = zelda(&w);
    assert_eq!((z.actor.params, z.action), (0x2003, 28));
    assert!((0x20..=0x2A).all(|f| !w.flags.get_switch(f)));
    assert!(w.flags.get_switch(0x37));
    assert!((179..=180).contains(&w.save.sub_timer_seconds));
    assert_eq!(w.save.health_accumulator + w.save.health - 0x10, 320);
    // The first bars, which weren't there (their switch was set), are put back with the others.
    let bars: Vec<_> = all::<BgZg>(&w).iter().map(|&h| w.actors.actor(h).unwrap().params).collect();
    assert_eq!(bars, [0x2000]);
    assert_eq!((sfx(&w, NA_SE_OC_REVENGE), all::<EnEg>(&w).len()), (1, 1));
}

#[test]
fn she_runs_on_when_he_is_near_or_ahead() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, EXTERIOR, |_| {});
    let (h, z) = zelda(&w);
    // Facing down her path: point 0 (-1004, -458) to 1 (-1004, -575): -z.
    assert_eq!((z.actor.shape_rot.y, z.unk_310, z.unk_314), (i16::MIN, 8, 0));
    let from = z.actor.world_pos;
    // onward - to Link's = 0x4000: neither ahead nor within 50.
    link_at(&mut w, from + Vec3::new(100.0, 0.0, 0.0));
    let yaw = eng_math::atan2_s(0.0, 100.0);
    assert_eq!(i16::MIN.wrapping_sub(yaw), 0x4000);
    updates(&mut w, h, 2);
    assert_eq!(zelda(&w).1.action, 28);
    assert_eq!(zelda(&w).1.actor.text_id, 0x71A9);
    // @bug (game): on her other side the difference is negative, so he's "ahead", however far.
    link_at(&mut w, from + Vec3::new(-400.0, 0.0, 0.0));
    update(&mut w, h);
    let z = zelda(&w).1;
    // func_80B57AE0: 117 / 8 = 14 frames.
    assert_eq!((z.action, z.unk_314, z.unk_344, z.unk_346, anim(z)), (34, 1, 0, 14, "009BE4"));
    updates(&mut w, h, 13);
    assert_eq!(zelda(&w).1.action, 34);
    update(&mut w, h);
    let z = zelda(&w).1;
    assert_eq!((z.action, anim(z)), (28, "009FBC"));
    assert_eq!((z.actor.world_pos.x, z.actor.world_pos.z), (-1004.0, -575.0));
}

#[test]
fn she_stops_while_he_is_hurt() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, EXTERIOR, |_| {});
    let h = zelda(&w).0;
    let from = zelda(&w).1.actor.world_pos;
    link_at(&mut w, from + Vec3::new(100.0, 0.0, 0.0));
    w.player_mut().invincibility_timer = 20;
    update(&mut w, h);
    // func_80B58014's cowering, then func_80B58268.
    let z = zelda(&w).1;
    assert_eq!((z.action, anim(z), sfx(&w, NA_SE_VO_Z1_PAIN)), (30, "007664", 1));
    updates(&mut w, h, 3);
    assert_eq!(zelda(&w).1.action, 30);
    w.player_mut().invincibility_timer = 0;
    w.player_mut().fall_distance = 0;
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, anim(zelda(&w).1)), (28, "009FBC"));
}

#[test]
fn she_opens_the_bars_and_runs_through() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, EXTERIOR, |_| {});
    walked_in(&mut w);
    let h = zelda(&w).0;
    // One point from the end of her path (8 points): func_80B57C8C.
    let z = zelda_mut(&mut w);
    z.unk_314 = 6;
    // prevPos too, or the wall check on the way there puts her back.
    (z.actor.world_pos, z.actor.prev_pos) = (Vec3::new(-119.0, 3544.0, -18.0), Vec3::new(-119.0, 3544.0, -18.0));
    link_at(&mut w, Vec3::new(-119.0, 3544.0, 72.0));
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, w.active_cam_id), (28, CAM_ID_MAIN));
    link_at(&mut w, Vec3::new(-119.0, 3544.0, 22.0));
    update(&mut w, h);
    assert_eq!(zelda(&w).1.action, 36);
    // One-point 4000: D_8012345C's four keyframes.
    let c = w.camera(w.active_cam_id).unwrap();
    assert_eq!((c.cs_id, c.cs_info.key_frame_cnt), (4000, 4));
    // func_80B58AAC: 24 her power and arms up, 50 the switch, 56 arms down, 82 off.
    updates(&mut w, h, 23);
    assert_eq!((zelda(&w).1.action, sfx(&w, NA_SE_EV_ZELDA_POWER)), (36, 0));
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, sfx(&w, NA_SE_EV_ZELDA_POWER)), (37, 1));
    updates(&mut w, h, 25);
    assert!(!w.flags.get_switch(0x20));
    update(&mut w, h);
    assert!(w.flags.get_switch(0x20));
    updates(&mut w, h, 5);
    assert_eq!(zelda(&w).1.action, 37);
    update(&mut w, h);
    let z = zelda(&w).1;
    // Animation 0x38C0 backwards.
    assert_eq!((z.action, anim(z), z.skel.play_speed), (38, "0038C0", -1.0));
    updates(&mut w, h, 26);
    let z = zelda(&w).1;
    // To the last point: sqrt(126² + 127²) / 8 = 22 frames.
    assert_eq!((z.action, z.unk_314, z.unk_346), (39, 7, 22));
    updates(&mut w, h, 19);
    assert_eq!(drawn(&w, h), (1, 0, 21));
    // Two frames from the end: alpha 255, half, 0 and gone.
    update(&mut w, h);
    assert_eq!((zelda(&w).1.alpha, drawn(&w, h)), (255, (0, 1, 21)));
    update(&mut w, h);
    assert_eq!((zelda(&w).1.alpha, zelda(&w).1.actor.killed), (127, false));
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn two_stalfos_come_between_them() {
    let Some(a) = assets() else { return };
    // Hurt: at full health her hearts would be green rupees (Item_DropCollectible).
    let mut w = enter(&a, STALFOS, |s| s.health = 0x20);
    let h = zelda(&w).0;
    // rot.z 56: the fire's switch.
    assert_eq!((zelda(&w).1.unk_3c4, zelda(&w).1.actor.world_rot.z), (0x38, 0));
    walked_in(&mut w);
    // On her way to it the camera's held (one-point 1000: D_801232A4, the view as it is).
    link_at(&mut w, Vec3::new(-150.0, 260.0, 40.0));
    update(&mut w, h);
    let c = w.camera(w.active_cam_id).unwrap();
    assert_eq!((zelda(&w).1.action, c.cs_id, c.cs_info.key_frame_cnt), (34, 1000, 1));
    // sqrt(150² + 141²) / 8 = 25 frames there; the camera back after 40, and Link let go.
    idle(&mut w, 1);
    while w.play_in_cs_mode() {
        idle(&mut w, 1);
    }
    let z = zelda(&w).1;
    assert_eq!((z.action, z.unk_314, z.actor.world_pos, w.active_cam_id), (28, 1, Vec3::new(0.0, 260.0, 150.0), CAM_ID_MAIN));
    link_at(&mut w, Vec3::new(0.0, 260.0, 10.0));
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, w.camera(w.active_cam_id).unwrap().cs_id), (31, 4010));
    // func_80B582C8: unk_3CC 10 the fire, 30 the Stalfos, 40 the camera, 41 on.
    updates(&mut w, h, 10);
    assert!(!w.flags.get_switch(0x38));
    update(&mut w, h);
    assert!(w.flags.get_switch(0x38));
    updates(&mut w, h, 20);
    let stalfos: Vec<_> = w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_TEST)).collect();
    assert_eq!(stalfos.iter().map(|&h| w.actors.actor(h).unwrap().params).collect::<Vec<_>>(), [5, 5]);
    updates(&mut w, h, 11);
    assert_eq!(zelda(&w).1.action, 32);
    // func_80B584B4: she cries out as he's hurt; the two of them gone, 4011.
    w.player_mut().invincibility_timer = 10;
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, anim(zelda(&w).1)), (32, "003FF8"));
    w.player_mut().invincibility_timer = 0;
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, anim(zelda(&w).1)), (32, "007664"));
    for s in stalfos {
        w.actors.actor_mut(s).unwrap().kill();
    }
    // The dead ones out of the list, and the camera's cutscene over.
    for _ in 0..200 {
        if zelda(&w).1.action == 33 {
            break;
        }
        idle(&mut w, 1);
    }
    assert_eq!((zelda(&w).1.action, w.camera(w.active_cam_id).unwrap().cs_id), (33, 4011));
    // func_80B58624: the fire out, then 0x71AC (nothing goes on till it closes), five hearts, waiting.
    while w.message_state() == TEXT_STATE_NONE {
        idle(&mut w, 1);
        assert!(zelda(&w).1.unk_3cc <= 21.0);
    }
    assert_eq!((w.flags.get_switch(0x38), w.msg_ctx.text_id), (false, 0x71AC));
    idle(&mut w, 20);
    assert_eq!(zelda(&w).1.unk_3cc, 21.0);
    w.with_msg(|m, f| m.close_textbox(f.audio));
    for _ in 0..60 {
        if w.message_state() == TEXT_STATE_CLOSING || zelda(&w).1.unk_3cc > 21.0 {
            break;
        }
        idle(&mut w, 1);
    }
    updates(&mut w, h, 1);
    let hearts = w.actors.all().iter().filter(|&&h| w.actors.downcast::<EnItem00>(h).is_some_and(|i| i.actor.params & 0xFF == ITEM00_RECOVERY_HEART)).count();
    assert_eq!(hearts, 5);
    // 22 to 30, one a frame, then waiting.
    updates(&mut w, h, 8);
    assert_eq!(zelda(&w).1.action, 33);
    update(&mut w, h);
    let z = zelda(&w).1;
    assert_eq!((z.action, z.unk_3d8), (28, 1));
}

#[test]
fn over_ganondorfs_room_she_does_what_the_boss_says() {
    let Some(a) = assets() else { return };
    let (mut w, h) = over_ganondorf(&a, 0x2000);
    // func_80B54FB4: in her crystal, 26 up.
    let z = zelda(&w).1;
    assert_eq!((z.action, z.draw_config, z.eye_tex_index, z.mouth_tex_index, anim(z)), (1, 1, 4, 2, "008AD0"));
    let crystal = z.actor.child.expect("the crystal");
    assert!(w.actors.downcast::<DoorWarp1>(crystal).is_some());
    let z = zelda_mut(&mut w);
    z.actor.world_pos.y = 80.0;
    z.unk_3c8 = 1;
    update(&mut w, h);
    assert_eq!((w.actors.actor(crystal).unwrap().world_pos.y, zelda(&w).1.eye_tex_index, sfx(&w, NA_SE_VO_Z1_PAIN)), (54.0, 3, 1));
    // unk_3c8 -> action, animation, played once.
    for (command, action, name, mode) in [(3, 2, "0091D8", ANIMMODE_ONCE), (4, 3, "0091D8", ANIMMODE_ONCE), (5, 4, "00A598", ANIMMODE_ONCE), (6, 5, "00A334", ANIMMODE_ONCE), (0, 1, "008AD0", ANIMMODE_LOOP)] {
        zelda_mut(&mut w).unk_3c8 = command;
        update(&mut w, h);
        let z = zelda(&w).1;
        assert_eq!((z.action, anim(z), z.skel.mode), (action, name, mode), "{command}");
    }
    // 8, let down (3): the crystal's alpha (20 - n) * 12.75, gone on the 20th.
    zelda_mut(&mut w).unk_3c8 = 3;
    update(&mut w, h);
    zelda_mut(&mut w).unk_3c8 = 8;
    updates(&mut w, h, 2);
    assert_eq!(w.actors.downcast::<DoorWarp1>(crystal).unwrap().crystal_alpha, 255.0);
    updates(&mut w, h, 18);
    assert_eq!(w.actors.downcast::<DoorWarp1>(crystal).unwrap().crystal_alpha, 25.5);
    update(&mut w, h);
    assert!(w.actors.actor(crystal).unwrap().killed && zelda(&w).1.actor.child.is_none());
    // 7: the escape begins (func_80B59AD0). (No path in this scene: she's off 200 ahead.)
    zelda_mut(&mut w).unk_3c8 = 7;
    w.save.set_event_chk_inf(0xC7);
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, w.flags.get_switch(0x36), w.save.get_event_chk_inf(0xC7), w.save.health_accumulator), (27, true, false, 320));
    assert_eq!(all::<EnEg>(&w).len(), 1);
    assert!(w.save.sub_timer_seconds == 180);
    // 2 (from a state that listens): gone.
    let z = zelda_mut(&mut w);
    (z.action, z.unk_3c8) = (1, 2);
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn at_the_last_fight_too() {
    let Some(a) = assets() else { return };
    let (mut w, h) = over_ganondorf(&a, 1);
    let z = zelda(&w).1;
    assert_eq!((z.action, z.mouth_tex_index, anim(z)), (7, 1, "005A0C"));
    // unk_3c8 -> action, animation (func_80B564A8).
    for (command, action, name) in [
        (1, 8, "00499C"),
        (2, 9, "006508"),
        (4, 12, "008684"),
        (5, 14, "006AB0"),
        (6, 15, "007A78"),
        (7, 16, "0082F8"),
        (9, 19, "0001D8"),
        (10, 20, "001110"),
        (11, 22, "002348"),
        (12, 23, "002E54"),
        (13, 24, "001D8C"),
        (0, 7, "005A0C"),
    ] {
        zelda_mut(&mut w).unk_3c8 = command;
        update(&mut w, h);
        let z = zelda(&w).1;
        assert_eq!((z.action, anim(z)), (action, name), "{command}");
    }
    // 8 waits ten frames, then 0x7664 and a cry; that over, she's standing (16) with 7 done.
    zelda_mut(&mut w).unk_3c8 = 8;
    updates(&mut w, h, 11);
    assert_eq!(zelda(&w).1.action, 7);
    update(&mut w, h);
    assert_eq!((zelda(&w).1.action, sfx(&w, NA_SE_VO_Z1_CRY_0) + sfx(&w, NA_SE_VO_Z1_CRY_1)), (17, 1));
    for _ in 0..200 {
        update(&mut w, h);
        if zelda(&w).1.action != 17 {
            break;
        }
    }
    assert_eq!((zelda(&w).1.action, zelda(&w).1.unk_3c8, zelda(&w).1.unk_2f0), (16, 7, 7));
    // 3: thrown back (func_80B558A8: at yaw 0, 3.162 along x and -1.6074 along z), then 11, deaf till then.
    let z = zelda_mut(&mut w);
    (z.action, z.unk_3c8, z.actor.world_rot.y) = (7, 3, 0);
    let from = z.actor.world_pos;
    update(&mut w, h);
    assert_eq!(zelda(&w).1.action, 10);
    zelda_mut(&mut w).unk_3c8 = 14;
    while zelda(&w).1.action == 10 {
        update(&mut w, h);
    }
    let d = zelda(&w).1.actor.world_pos - from;
    assert!((d.x - 3.162).abs() < 0.01 && (d.z + 1.6074).abs() < 0.01, "{d}");
    assert_eq!((zelda(&w).1.action, anim(zelda(&w).1)), (11, "0054E0"));
    // 14: gone.
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
    // Any other kind is killed.
    let h = w.actor_spawn(ACTOR_EN_ZL3, Vec3::ZERO, [0; 3], 2).unwrap();
    update(&mut w, h);
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn her_hair_hangs_and_swings() {
    let Some(a) = assets() else { return };
    // func_80B5944C's rigid offsets are the hair's at no angle.
    let rest = zl3::hair_at_rest();
    let near = |a: Vec3, b: [f32; 3]| (a - Vec3::from(b)).length() < 0.001;
    assert!(near(rest[0], [174.0, -317.0, 0.0]) && near(rest[2], [174.0 - 410.0 - 1019.0, -317.0 - 184.0 - 26.0, 0.0]));
    assert!(near(rest[3], [40.0, 264.0, 386.0]) && near(rest[6], [40.0 - 446.0, 264.0 - 52.0, -386.0 - 84.0]));
    let mut w = enter(&a, EXTERIOR, |_| {});
    let h = zelda(&w).0;
    let draw = |w: &mut PlayState| {
        let mut o = w.actors.take(h).unwrap();
        o.draw_update(w);
        w.actors.put_back(h, o);
    };
    // Still, each piece settles where func_80B53B64 pulls it: phi_a1 (15000 down her back, 0x4000 at
    // her sides) about z in the world, that is phi_a1 less her head's own turn, and still about y.
    for _ in 0..400 {
        draw(&mut w);
    }
    let z = zelda(&w).1;
    for (idx, to) in [(2, 15000), (11, 0x4000), (17, 0x4000)] {
        assert_eq!(z.unk_28c[idx].wrapping_add(z.unk_2bc[idx]), to, "{idx}");
        assert_eq!(z.unk_25c[idx], 0);
    }
    assert_eq!((z.unk_28c[0], z.unk_28c[9]), (0, 0));
    // The angles the C never updates.
    assert_eq!([4, 5, 6, 8].map(|i| z.unk_28c[i]), [0; 4]);
    // Turned a quarter round, it's left behind: (0x4000 - 0) / 16, less a tenth.
    let at = z.unk_2bc[9];
    let z = zelda_mut(&mut w);
    z.actor.shape_rot.y = z.actor.shape_rot.y.wrapping_add(0x4000);
    draw(&mut w);
    let z = zelda(&w).1;
    let turned = z.unk_2bc[9].wrapping_sub(at) as i32;
    let speed = turned / 16 - turned / 16 / 10;
    assert_eq!((z.unk_25c[9] as i32, z.unk_28c[9] as i32), (speed, speed));
    assert!((turned - 0x4000).abs() < 0x10);
}

#[test]
fn the_falling_tower_shakes_the_camera() {
    let Some(a) = assets() else { return };
    // func_8009BEEC: at gameplayFrames % 128 == 13 a QUAKE_TYPE_2 of speed 10000 and 4 up; the
    // exterior's only with switch 0x37.
    for (entrance, falling, shakes) in [("ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_0", false, true), (EXTERIOR, true, true), (EXTERIOR, false, false)] {
        let mut w = enter(&a, entrance, |_| {});
        if !falling {
            w.flags.unset_switch(0x37);
        }
        let mut shook = false;
        for _ in 0..20 {
            idle(&mut w, 1);
            shook |= w.quake.requests.iter().any(|q| (q.type_, q.speed, q.y) == (oot_game::quake::QUAKE_TYPE_2, 10000, 4));
        }
        assert_eq!(shook, shakes, "{entrance} {falling}");
    }
}
