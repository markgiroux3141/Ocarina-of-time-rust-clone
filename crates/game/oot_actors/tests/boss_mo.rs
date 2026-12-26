//! GAME-16 against the C: Morpha (`z_boss_mo.c`), her core, her tentacles and her water, in her
//! room (SCENE_WATER_TEMPLE_BOSS) with `fire-medallion`. No fight is scripted: each case sets a
//! state, puts Link where the case needs him and runs a few frames; the intro and the death,
//! cutscenes, run whole.
//!
//! Expected values are worked out from the C in the comments. The core counts its timers down
//! before it reads them (set to n, read as 0 n updates later); a tentacle after (n + 1).

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::boss_goma::ACTOR_ITEM_B_HEART;
use oot_actors::boss_mo::*;
use oot_actors::boss_mo_effects::*;
use oot_actors::door_warp1::{DoorWarp1, WARP_DUNGEON_ADULT};
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check as cc;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::scene_table::{DrawConfigState, PRE_SEGMENT, segment_values};

/// The rim by the door, out of every tentacle's reach.
const RIM: Vec3 = Vec3::new(658.0, 0.0, 0.0);
/// One of the four platforms.
const PLATFORM: Vec3 = Vec3::new(180.0, 0.0, -180.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Her room as an adult, the sounds logged; `change` to the save first.
fn enter(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_WATER_TEMPLE_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fire-medallion").unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    // Her object in, the actors spawned, and their first update.
    idle(&mut w, 3);
    w
}

/// A second try: the fight at once. The core and the first tentacle.
fn fight(a: &Arc<GameAssets>) -> (PlayState, ActorHandle, ActorHandle) {
    let mut w = enter(a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_MORPHA_BATTLE));
    let s = st(&mut w);
    let (c, t) = (s.core.unwrap(), s.tent1.unwrap());
    (w, c, t)
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

#[track_caller]
fn mo(w: &PlayState, h: ActorHandle) -> &BossMo {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn mo_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossMo {
    w.actors.downcast_mut(h).unwrap()
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

/// Her update alone, as the arena runs it.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// The frames until `f` (fails after `max`).
#[track_caller]
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..=max {
        if f(w) {
            return n;
        }
        idle(w, 1);
    }
    panic!("not after {max} frames");
}

fn hit_elem(player: Option<ActorHandle>, dmg_flags: u32) -> Option<cc::HitElem> {
    Some(cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    })
}

/// The core struck, as the collision check leaves it, and its update.
fn hit_core(w: &mut PlayState, c: ActorHandle, dmg_flags: u32) {
    let e = hit_elem(w.player, dmg_flags);
    let x = mo_mut(w, c);
    x.core_collider.base.ac_flags |= cc::AC_HIT;
    x.core_collider.info.ac_hit_elem = e;
    update(w, c);
}

/// A tentacle's sphere `i` struck.
fn hit_tent(w: &mut PlayState, t: ActorHandle, i: usize, dmg_flags: u32) {
    let e = hit_elem(w.player, dmg_flags);
    let info = &mut mo_mut(w, t).tent_collider.elements[i].info;
    info.ac_elem_flags |= cc::ACELEM_HIT;
    info.ac_hit_elem = e;
    update(w, t);
}

/// The first tentacle standing (`MO_TENT_READY`) with its water at `at`.
fn standing(a: &Arc<GameAssets>, at: Vec3) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, c, t) = fight(a);
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.draw_actor, x.base_alpha) = (MO_TENT_READY, 1000, true, 150.0);
    (x.actor.world_pos.x, x.actor.world_pos.z) = (at.x, at.z);
    x.actor.prev_pos = x.actor.world_pos;
    idle(&mut w, 40);
    (w, c, t)
}

/// The core stunned out of the water, over it, with `health`.
fn stunned(w: &mut PlayState, c: ActorHandle, health: u8) {
    let x = mo_mut(w, c);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.work[MO_TENT_INVINC_TIMER]) = (MO_CORE_STUNNED, 100, 0);
    (x.actor.world_pos, x.actor.velocity, x.actor.speed_xz) = (Vec3::new(0.0, 100.0, 0.0), Vec3::ZERO, 0.0);
    x.actor.col_chk_info.health = health;
    // Link on its +z side.
    x.actor.yaw_towards_player = 0;
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}

fn seq_queued(w: &PlayState, cmd: u32) -> bool {
    w.audio.log.as_ref().unwrap().seq_cmds.iter().any(|&(_, c)| c == cmd)
}

fn count(w: &mut PlayState, ty: u8) -> usize {
    st(w).effects.iter().filter(|e| e.ty == ty).count()
}

fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<DrawCmd>, Vec<DrawCmd>) {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    if a.has_draw() {
        a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    (out.opa, out.xlu)
}

fn named(v: &[DrawCmd], bake: &str) -> usize {
    v.iter().filter(|c| c.mesh.name == keys::bake(bake)).count()
}

fn hearts(w: &PlayState) -> Vec<Vec3> {
    w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|x| x.id == ACTOR_ITEM_B_HEART).map(|x| x.home_pos).collect()
}

fn warps(w: &PlayState) -> Vec<Vec3> {
    find::<DoorWarp1>(w, |d| d.actor.params == WARP_DUNGEON_ADULT).iter().map(|&h| w.actors.actor(h).unwrap().home_pos).collect()
}

fn room_alpha(w: &PlayState) -> i16 {
    w.scene.as_ref().unwrap().draw.room_draw_params[0]
}

#[test]
fn a_cleared_room_has_the_warp_and_the_heart_container_and_no_water() {
    let Some(a) = assets() else { return };
    // SCENE_WATER_TEMPLE_BOSS 0x16, room 1.
    let w = enter(&a, |s| s.scene_flags[0x16].clear |= 1 << 1);
    assert_eq!(w.room_ctx.cur.num, 1);
    assert!(find::<BossMo>(&w, |_| true).is_empty());
    assert_eq!(warps(&w), [Vec3::new(0.0, -280.0, 0.0)]);
    assert_eq!(hearts(&w), [Vec3::new(-200.0, -280.0, 0.0)]);
    assert_eq!((water_level(&w), room_alpha(&w)), (-500.0, 0xFF));
    assert!(w.flags.get_switch(0x14));
}

#[test]
fn the_first_time_she_waits_under_the_water_for_link_on_a_platform() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let (c, t) = (st(&mut w).core.unwrap(), st(&mut w).tent1.unwrap());
    // The core updates before the tentacle it spawned.
    let order: Vec<_> = w.actors.all().into_iter().filter(|&h| h == c || h == t).collect();
    assert_eq!(order, [c, t]);
    let (x, y) = (mo(&w, c), mo(&w, t));
    assert_eq!((x.cs_state, x.state(), x.actor.col_chk_info.health, x.actor.world_pos.x), (MO_INTRO_WAIT, MO_CORE_INTRO_WAIT, 20, 1000.0));
    assert_eq!((y.state(), y.draw_actor, y.water_tex_alpha), (MO_TENT_WAIT, false, 90.0));
    assert_eq!((room_alpha(&w), w.flags.get_switch(0x14)), (0xA0, true));
    // timers[0] from 60, Navi's line at 1.
    until(&mut w, 65, |w| w.msg_ctx.text_id == TEXT_INTRO);
    assert_eq!(mo(&w, c).timers[0], 1);
    idle(&mut w, 40);
    // 40 of a platform's middle (180, 180) and not a step further.
    w.place_player(Vec3::new(140.0, 0.0, -180.0), 0);
    update(&mut w, c);
    assert_eq!((mo(&w, c).cs_state, w.active_cam_id), (MO_INTRO_WAIT, CAM_ID_MAIN));
    w.place_player(Vec3::new(141.0, 0.0, -180.0), 0);
    update(&mut w, c);
    assert_eq!(mo(&w, c).cs_state, MO_INTRO_START);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    assert_eq!((mo(&w, t).state(), mo(&w, t).timers[0]), (MO_TENT_READY, 30000));
}

#[test]
fn the_intro_swims_the_room_and_shows_her_behind_link() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let (c, t) = (st(&mut w).core.unwrap(), st(&mut w).tent1.unwrap());
    let state = |s: i16| move |w: &PlayState| mo(w, c).cs_state == s;
    w.place_player(PLATFORM, 0);
    until(&mut w, 2, state(MO_INTRO_START));
    assert!(seq_queued(&w, seq_cmd1(SEQ_PLAYER_BGM_MAIN, 50)));
    let x = mo(&w, c);
    assert_eq!((x.sub_cam.eye, x.sub_cam_fov), (Vec3::new(-424.0, -190.0, 180.0), 80.0));
    let link = |w: &PlayState| player(w).actor.world_pos;
    assert_eq!((link(&w).x, link(&w).z), (180.0, -130.0));
    // timers[2] 50, then MO_TENT_MOVE_TIMER past 540: 541.
    assert_eq!(until(&mut w, 100, state(MO_INTRO_SWIM)), 50);
    let mut stops = vec![mo(&w, c).target_index];
    let mut swim = 0;
    while mo(&w, c).cs_state == MO_INTRO_SWIM {
        // BossMo_DrawCore: the lens' water under the reveal, over the room's own.
        if swim == 200 {
            assert_eq!(named(&drawn(&w, c).1, "Boss_Mo/water"), 2);
            assert_eq!(mo(&w, c).fwork[MO_CORE_INTRO_WATER_ALPHA], 0.0);
        }
        idle(&mut w, 1);
        swim += 1;
        let i = mo(&w, c).target_index;
        if stops.last() != Some(&i) {
            stops.push(i);
        }
    }
    assert_eq!((swim, &stops[..]), (541, &[0i16, 1, 2, 3, 4, 5][..]), "every one of cutsceneTargets");
    let x = mo(&w, c);
    assert_eq!((x.state(), x.fwork[MO_CORE_INTRO_WATER_ALPHA], x.sub_cam_fov), (MO_CORE_INTRO_REVEAL, 100.0, 60.0));
    // Over or under the room's water; just at it (the tentacle's own place) neither draw is made.
    assert_eq!(named(&drawn(&w, c).1, "Boss_Mo/water"), 0);
    assert_eq!((link(&w).x, link(&w).z), (180.0, -210.0));
    assert!(mo(&w, t).draw_actor && (mo(&w, t).actor.world_pos - Vec3::new(180.0, water_level(&w), -360.0)).length() < 1.0);
    // timers[2] from 200: the music at 150, her name and the flag at 130, the end's camera at 50.
    assert_eq!(until(&mut w, 100, |w| seq_queued(w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS))), 50);
    assert!(!w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_MORPHA_BATTLE));
    assert_eq!(until(&mut w, 100, |w| w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_MORPHA_BATTLE)), 20);
    assert!(w.title_ctx.texture.as_deref().is_some_and(|t| t.contains("object_mo")));
    // By now up the tentacle: the core is at one of its rings, swelling them.
    assert!((5..=25).contains(&mo(&w, c).work[MO_CORE_POS_IN_TENT]));
    assert_eq!(until(&mut w, 100, state(MO_INTRO_FINISH)), 80);
    // 110: the tentacle back down at 100, Link's at 20.
    assert_eq!(until(&mut w, 100, |w| mo(w, t).state() == MO_TENT_RETREAT), 10);
    assert_eq!(until(&mut w, 100, state(MO_BATTLE)), 80);
    assert_eq!((w.active_cam_id, mo(&w, c).sub_cam.id), (CAM_ID_MAIN, 0));
    // The core down the tentacle, then out to swim: BossMo_Core's MO_CORE_RETREAT, MAKE_TENT, MOVE.
    until(&mut w, 120, |w| mo(w, c).state() == MO_CORE_MOVE);
}

#[test]
fn a_second_try_brings_the_tentacle_up_and_down_and_elsewhere() {
    let Some(a) = assets() else { return };
    let (mut w, c, t) = fight(&a);
    assert!(seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS)));
    assert_eq!((mo(&w, c).cs_state, mo(&w, c).state()), (MO_BATTLE, MO_CORE_MOVE));
    // The far rim: swaying, it comes for him (0.75 a frame), from x 200.
    w.place_player(Vec3::new(-600.0, 0.0, 0.0), 0);
    let tent = |s: i16| move |w: &PlayState| mo(w, t).state() == s;
    // MO_CORE_MOVE's timers[0] from 50, and the core under the water.
    let wait = until(&mut w, 200, tent(MO_TENT_SPAWN));
    assert!(wait >= 45, "{wait}");
    assert_eq!(mo(&w, c).state(), MO_CORE_MAKE_TENT);
    // 70, read by the tentacle first as 70: under 20 at the 52nd update, 5 of 150 a frame from
    // there; the first is done.
    assert_eq!(until(&mut w, 200, tent(MO_TENT_READY)), 51 + 30 - 1);
    // 60, read as 0 at the 60th.
    assert_eq!(until(&mut w, 200, tent(MO_TENT_SWING)), 60);
    // 50 and then as ring 28 comes back past upright.
    let swing = until(&mut w, 200, tent(MO_TENT_ATTACK));
    assert!((50..120).contains(&swing), "{swing}");
    assert!(mo(&w, t).tent_rot[28][0] >= 0);
    // The water (the room's, -60) sinks as she's up: waterLevelMod to -5 by 0.1 or 0.4, back by
    // 0.1 or 0.2.
    assert!((-65.0..=-61.0).contains(&water_level(&w)), "{}", water_level(&w));
    // The core in the tentacle from the frame after, a ring a frame to 15 +- 10.
    idle(&mut w, 40);
    let x = mo(&w, c);
    let ring = x.work[MO_CORE_POS_IN_TENT];
    assert!(x.state() == MO_CORE_ATTACK && (5..=25).contains(&ring));
    assert!((x.actor.world_pos - mo(&w, t).tent_pos[ring as usize]).length() < 40.0);
    // The first tentacle's 175; Link over 300 off: down again, 75.
    assert_eq!(until(&mut w, 200, tent(MO_TENT_RETREAT)), 175 - 40);
    let was = mo(&w, t).actor.world_pos;
    assert_eq!(until(&mut w, 200, tent(MO_TENT_DESPAWN)), 75);
    // One of the places within 320 of Link (-600, 0): x -360, z -180, 0 or 180.
    let x = mo(&w, t);
    assert!([5, 8, 13].contains(&x.tent_spawn_pos), "{}", x.tent_spawn_pos);
    let [px, pz] = TENT_SPAWN_POS[x.tent_spawn_pos as usize];
    assert_eq!((px, x.target_pos.x, x.target_pos.z), (-360.0, px, pz));
    assert_eq!((x.actor.world_pos.x, x.actor.world_pos.z), (was.x, was.z), "there once it's gone");
    until(&mut w, 60, tent(MO_TENT_WAIT));
    let x = mo(&w, t);
    assert_eq!((x.actor.world_pos.x, x.actor.world_pos.z, x.base_alpha), (px, pz, 0.0));
}

#[test]
fn a_tentacle_curls_round_link_shakes_and_throws_him() {
    let Some(a) = assets() else { return };
    let (mut w, _, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    // Down at him, and long enough down to lie on the platform.
    w.place_player(RIM, 0);
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.actor.shape_rot.y) = (MO_TENT_ATTACK, 175, 0);
    idle(&mut w, 60);
    // Link too far, or 50 above: up again and swaying.
    let at = mo(&w, t).tent_pos[22];
    w.place_player(at + Vec3::new(0.0, 51.0, 0.0), 0);
    mo_mut(&mut w, t).player_hit_timer = 5;
    update(&mut w, t);
    assert_eq!((mo(&w, t).state(), mo(&w, t).timers[0]), (MO_TENT_READY, 29));
    // By ring 22: curling, for 40.
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.player_hit_timer) = (MO_TENT_ATTACK, 100, 5);
    w.place_player(at + Vec3::new(30.0, 20.0, 0.0), 0);
    update(&mut w, t);
    assert_eq!((mo(&w, t).state(), mo(&w, t).timers[0], mo(&w, t).tent_speed), (MO_TENT_CURL, 39, 0.0));
    // Held, from the next one while playerHitTimer lasts.
    let from = sfx_len(&w);
    mo_mut(&mut w, t).player_hit_timer = 5;
    update(&mut w, t);
    assert_eq!(mo(&w, t).state(), MO_TENT_GRAB);
    assert_eq!((player(&w).actor.parent, player(&w).action_var2), (Some(t), 0xA));
    assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CATCH) && sfx_since(&w, from, NA_SE_VO_LI_DAMAGE_S));
    let hp = w.save.health;
    // timers[0] 38, read as 0 at the 39th; that one shakes already.
    assert_eq!(until(&mut w, 60, |w| mo(w, t).state() == MO_TENT_SHAKE), 39);
    assert!(w.active_cam_id != CAM_ID_MAIN && mo(&w, t).sub_cam.id == w.active_cam_id);
    assert_eq!((mo(&w, t).timers[0], w.save.health), (149, hp));
    // A sixteenth of a heart at 144, 136, .. 80: nine by 80.
    until(&mut w, 100, |w| mo(w, t).timers[0] == 79);
    assert_eq!((w.save.health, player(&w).actor.parent), (hp - 9, Some(t)));
    // Where ring 24 holds him, put there by the tentacle as its last draw left it.
    let (grab, rot) = (mo(&w, t).grab_pos, mo(&w, t).grab_rot);
    update(&mut w, t);
    assert_eq!(player(&w).actor.world_pos, grab);
    assert_eq!([player(&w).actor.shape_rot.x, player(&w).actor.shape_rot.y, player(&w).actor.shape_rot.z], rot);
    // At 0, once ring 15 swings back past upright: thrown behind her.
    let n = until(&mut w, 200, |w| mo(w, t).state() == MO_TENT_RETREAT);
    assert!((79..140).contains(&n), "{n}");
    let (p, x) = (&player(&w).actor, mo(&w, t));
    assert_eq!(p.parent, None);
    assert!(x.tent_rot[15][0] < 0 && x.work[MO_TENT_INVINC_TIMER] == 49);
    // Actor_SetPlayerKnockbackLarge(20, shape.rot.y + 0x8000, 10).
    idle(&mut w, 2);
    let p = &player(&w).actor;
    let away = (p.world_rot.y as u16).wrapping_sub(mo(&w, t).actor.shape_rot.y as u16) as i16;
    assert!(away.unsigned_abs() > 0x6000 && p.speed_xz > 10.0, "{away:x} {}", p.speed_xz);
    // Her camera follows him down to the platforms' height (42).
    until(&mut w, 100, |w| w.active_cam_id == CAM_ID_MAIN);
    assert!(player(&w).actor.world_pos.y <= 42.0);
}

#[test]
fn forty_presses_let_link_go_before_he_is_thrown() {
    let Some(a) = assets() else { return };
    let (mut w, _, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    let at = mo(&w, t).tent_pos[22];
    w.place_player(at, 0);
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.player_hit_timer) = (MO_TENT_CURL, 10, 5);
    update(&mut w, t);
    assert_eq!(mo(&w, t).state(), MO_TENT_GRAB);
    until(&mut w, 20, |w| mo(w, t).state() == MO_TENT_SHAKE);
    let (up, down) = (PadState::default(), PadState { button: BTN_A, ..Default::default() });
    for n in 1..=40 {
        w.tick_with(scripted_input(up, down));
        assert_eq!(mo(&w, t).mash_counter, n);
        if mo(&w, t).state() == MO_TENT_SHAKE {
            w.tick_with(scripted_input(down, up));
        }
    }
    until(&mut w, 60, |w| mo(w, t).state() == MO_TENT_RETREAT);
    // Let go (actionVar2 past 100), not thrown: no knockback.
    assert_eq!(player(&w).actor.parent, None);
    idle(&mut w, 2);
    assert!(player(&w).actor.speed_xz < 5.0, "{}", player(&w).actor.speed_xz);
}

#[test]
fn a_curl_that_misses_uncurls() {
    let Some(a) = assets() else { return };
    let (mut w, _, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    w.place_player(RIM, 0);
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0]) = (MO_TENT_CURL, 40);
    // At timers[0] 4: read 40, 39, .. 4, the 37th.
    assert_eq!(until(&mut w, 60, |w| mo(w, t).state() == MO_TENT_READY), 37);
    assert_eq!(mo(&w, t).timers[0], 29);
}

#[test]
fn a_struck_tentacle_ripples_and_dins_fire_cuts_it() {
    let Some(a) = assets() else { return };
    let (mut w, _, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    // The Kokiri Sword's slash only ripples it; the Master Sword's counts as a touch.
    for (flags, touched) in [(cc::DMG_SLASH_KOKIRI, 0), (cc::DMG_ARROW_NORMAL, 0), (cc::DMG_SLASH_MASTER, 5), (cc::DMG_JUMP_GIANT, 5)] {
        let x = mo_mut(&mut w, t);
        (x.player_hit_timer, x.tent_ripple_size) = (0, 0.0);
        st(&mut w).effects.fill(BossMoEffect::NONE);
        hit_tent(&mut w, t, 6, flags);
        let x = mo(&w, t);
        assert_eq!((x.state(), x.player_hit_timer, x.tent_ripple_size, x.work[MO_TENT_INVINC_TIMER]), (MO_TENT_READY, touched, 0.2, 5), "{flags:x}");
        assert_eq!(count(&mut w, MO_FX_DROPLET), 10);
    }
    let from = sfx_len(&w);
    hit_tent(&mut w, t, 6, cc::DMG_MAGIC_FIRE);
    let x = mo(&w, t);
    assert_eq!((x.state(), x.cut_index, x.melt_index, x.timers[0], x.cut_scale), (MO_TENT_CUT, 15, 16, 40, 1.0));
    assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CUT));
    // The rings 15 to meltIndex shrink away by 0.2 a frame, meltIndex a ring a frame: from 16 to
    // 41 in 25, then down.
    idle(&mut w, 6);
    let (_, xlu) = drawn(&w, t);
    let width = |m: &Mat4| m.x_axis.truncate().length();
    assert!(width(&xlu[0].bones[14]) > 0.0 && width(&xlu[0].bones[15]) == 0.0 && width(&xlu[0].bones[22]) == 0.0 && width(&xlu[0].bones[23]) > 0.0);
    assert_eq!(until(&mut w, 60, |w| mo(w, t).state() == MO_TENT_RETREAT), 25 - 6);
    assert_eq!(mo(&w, t).timers[0], 74);
}

#[test]
fn the_hookshot_pulls_the_core_out_and_cuts_the_tentacle_there() {
    let Some(a) = assets() else { return };
    let (mut w, c, t) = standing(&a, Vec3::new(0.0, -50.0, 0.0));
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0]) = (MO_TENT_ATTACK, 175);
    let x = mo_mut(&mut w, c);
    (x.work[MO_TENT_ACTION_STATE], x.work[MO_CORE_POS_IN_TENT], x.timers[0]) = (MO_CORE_ATTACK, 0, 0);
    idle(&mut w, 12);
    let from = sfx_len(&w);
    // A shield's bash with it does nothing (DMG_SHIELD); a sword neither while it's in there.
    hit_core(&mut w, c, cc::DMG_SLASH_MASTER);
    assert_eq!((mo(&w, c).state(), mo(&w, c).actor.col_chk_info.health), (MO_CORE_ATTACK, 20));
    // Hooked: BossMo_Core moves it on a ring first.
    hit_core(&mut w, c, cc::DMG_HOOKSHOT);
    let (x, y) = (mo(&w, c), mo(&w, t));
    assert_eq!((x.state(), x.timers[0], x.work[MO_TENT_INVINC_TIMER], x.actor.speed_xz), (MO_CORE_STUNNED, 30, 10, 0.0));
    assert_eq!(x.actor.flags & ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR, ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR);
    let ring = x.work[MO_CORE_POS_IN_TENT];
    assert!(ring > 4);
    assert_eq!((y.state(), y.cut_index, y.melt_index, y.timers[0]), (MO_TENT_CUT, ring, ring + 1, 40));
    assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CUT));
    // Din's Fire sends it back down instead.
    let x = mo_mut(&mut w, c);
    (x.work[MO_TENT_ACTION_STATE], x.work[MO_CORE_POS_IN_TENT], x.timers[0], x.work[MO_TENT_INVINC_TIMER]) = (MO_CORE_ATTACK, 10, 0, 0);
    hit_core(&mut w, c, cc::DMG_MAGIC_FIRE);
    assert_eq!(mo(&w, c).state(), MO_CORE_RETREAT);
}

#[test]
fn a_sword_hurts_the_core_and_knocks_it_away() {
    let Some(a) = assets() else { return };
    let (mut w, c, _) = fight(&a);
    w.place_player(Vec3::new(0.0, 0.0, 100.0), 0);
    idle(&mut w, 1);
    // CollisionCheck_GetSwordDamage: the Master Sword's slash 2, its jump 4, Biggoron's jump 8.
    let mut health = 20;
    for (hits, (flags, damage)) in [(cc::DMG_SLASH_MASTER, 2), (cc::DMG_JUMP_MASTER, 4), (cc::DMG_JUMP_GIANT, 8)].into_iter().enumerate() {
        stunned(&mut w, c, health);
        let from = sfx_len(&w);
        hit_core(&mut w, c, flags);
        health -= damage;
        let x = mo(&w, c);
        assert_eq!((x.state(), x.timers[0], x.actor.speed_xz, x.actor.col_chk_info.health, x.hit_count), (MO_CORE_STUNNED, 25, 15.0, health, hits as u8 + 1));
        assert_eq!((x.work[MO_CORE_DMG_FLASH_TIMER], x.work[MO_TENT_INVINC_TIMER]), (15, 10));
        assert_eq!(x.actor.world_rot.y, x.actor.yaw_towards_player.wrapping_add(-0x8000));
        assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CORE_DAMAGE));
        // Nothing for the next nine updates.
        hit_core(&mut w, c, flags);
        assert_eq!(mo(&w, c).actor.col_chk_info.health, health);
        // 15 a frame away from Link (at z 100).
        assert!(mo(&w, c).actor.world_pos.z < -14.0);
    }
    // In the water it's after a tentacle again, for 50.
    let x = mo_mut(&mut w, c);
    (x.actor.world_pos.y, x.actor.velocity.y) = (-80.0, -5.0);
    update(&mut w, c);
    assert_eq!((mo(&w, c).state(), mo(&w, c).timers[0]), (MO_CORE_MAKE_TENT, 50));
}

#[test]
fn the_core_bounces_on_a_platform_and_leaps_out_of_the_water() {
    let Some(a) = assets() else { return };
    let (mut w, c, _) = fight(&a);
    let from = sfx_len(&w);
    stunned(&mut w, c, 20);
    let x = mo_mut(&mut w, c);
    (x.actor.world_pos, x.actor.velocity.y, x.actor.speed_xz) = (PLATFORM + Vec3::Y * 12.0, -5.0, 0.0);
    update(&mut w, c);
    // 10 over the ground, still; two frames there (timers[1] 2), then up by 6.
    assert_eq!((mo(&w, c).actor.world_pos.y, mo(&w, c).timers[1]), (10.0, 2));
    assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CORE_LAND));
    update(&mut w, c);
    assert_eq!((mo(&w, c).timers[1], mo(&w, c).actor.velocity.y), (1, 6.0));
    // MO_CORE_MOVE under the water: up at 6, or 15 within 40 of the rim or a platform.
    for (at, up) in [(Vec3::new(0.0, -100.0, 0.0), 6.0), (Vec3::new(420.0, -100.0, 0.0), 15.0)] {
        let x = mo_mut(&mut w, c);
        (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.actor.world_pos, x.actor.velocity.y, x.actor.speed_xz) = (MO_CORE_MOVE, 100, at, 0.0, 0.0);
        update(&mut w, c);
        assert_eq!(mo(&w, c).actor.velocity.y, up);
    }
    // Down through the surface away from the tentacle: ten splashes and three ripples.
    st(&mut w).effects.fill(BossMoEffect::NONE);
    let x = mo_mut(&mut w, c);
    (x.actor.world_pos, x.actor.velocity.y, x.actor.speed_xz, x.timers[3]) = (Vec3::new(0.0, -55.0, 0.0), -10.0, 0.0, 0);
    x.actor.prev_pos = x.actor.world_pos;
    let from = sfx_len(&w);
    update(&mut w, c);
    // Its own update moves the particles after: each splash has a trail by now. The ripples are
    // 800, 600 and 400 * 0.0025 wide at their most (a drop it shed may have left one of 110).
    let wide = st(&mut w).effects.iter().filter(|e| e.ty == MO_FX_SMALL_RIPPLE && e.fwork[0] >= 1.0).count();
    assert_eq!((count(&mut w, MO_FX_SPLASH), count(&mut w, MO_FX_SPLASH_TRAIL), wide), (10, 10, 3));
    assert!(sfx_since(&w, from, NA_SE_EN_MOFER_CORE_SMJUMP) || sfx_since(&w, from, NA_SE_EN_MOFER_CORE_JUMP));
}

#[test]
fn with_link_under_the_water_the_core_comes_for_him() {
    let Some(a) = assets() else { return };
    let (mut w, c, _) = fight(&a);
    let x = mo_mut(&mut w, c);
    (x.actor.world_pos, x.timers[0]) = (Vec3::new(-300.0, -200.0, 0.0), 40);
    let under = Vec3::new(0.0, -200.0, 0.0);
    // 50 under the surface.
    w.place_player(Vec3::new(0.0, water_level(&w) - 50.0, 0.0), 0);
    update(&mut w, c);
    assert_eq!(mo(&w, c).state(), MO_CORE_MOVE);
    w.place_player(under, 0);
    update(&mut w, c);
    assert_eq!((mo(&w, c).state(), mo(&w, c).work[MO_CORE_WAIT_IN_WATER]), (MO_CORE_UNDERWATER, 0));
    mo_mut(&mut w, c).actor.world_pos = Vec3::new(-300.0, -200.0, 0.0);
    let far = (mo(&w, c).actor.world_pos - under).length();
    for _ in 0..30 {
        w.place_player(under, 0);
        update(&mut w, c);
    }
    assert!((mo(&w, c).actor.world_pos - under).length() < far - 100.0);
    // Not to be hurt there; having touched him, still for 150.
    hit_core(&mut w, c, cc::DMG_SLASH_MASTER);
    assert_eq!((mo(&w, c).state(), mo(&w, c).actor.col_chk_info.health), (MO_CORE_UNDERWATER, 20));
    mo_mut(&mut w, c).core_collider.base.at_flags |= cc::AT_HIT;
    update(&mut w, c);
    assert_eq!((mo(&w, c).work[MO_CORE_WAIT_IN_WATER], mo(&w, c).timers[0]), (1, 150));
    // Link out of the water.
    w.place_player(PLATFORM, 0);
    update(&mut w, c);
    assert_eq!(mo(&w, c).state(), MO_CORE_MOVE);
}

#[test]
fn hit_three_times_she_brings_a_second_tentacle_and_only_one_holds_link() {
    let Some(a) = assets() else { return };
    let (mut w, c, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.tent_spawn_pos) = (MO_TENT_RETREAT, 40, 10);
    mo_mut(&mut w, c).hit_count = 2;
    update(&mut w, t);
    assert!(st(&mut w).tent2.is_none());
    mo_mut(&mut w, c).hit_count = 3;
    update(&mut w, t);
    let t2 = st(&mut w).tent2.expect("the second");
    // tentSpawnPos past 10 one less, else one more.
    let x = mo(&w, t2);
    assert_eq!((x.state(), x.timers[0], x.tent_spawn_pos, x.target_pos.x, x.target_pos.z), (MO_TENT_DESPAWN, 100, 11, 180.0, 0.0));
    assert_eq!((x.other_tent, mo(&w, t).other_tent), (Some(t), Some(t2)));
    // Up by itself: MO_TENT_WAIT makes the second one spawn at once.
    let from = until(&mut w, 120, |w| mo(w, t2).state() == MO_TENT_WAIT);
    assert_eq!(from, 101);
    idle(&mut w, 1);
    assert_eq!((mo(&w, t2).state(), mo(&w, t2).actor.world_pos.x), (MO_TENT_SPAWN, 180.0));
    // HAS_LINK(otherTent): it doesn't swing, nor curl.
    mo_mut(&mut w, t).work[MO_TENT_ACTION_STATE] = MO_TENT_SHAKE;
    let x = mo_mut(&mut w, t2);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0]) = (MO_TENT_READY, 0);
    update(&mut w, t2);
    assert_eq!(mo(&w, t2).state(), MO_TENT_READY);
    let at = mo(&w, t2).tent_pos[22];
    w.place_player(at, 0);
    let x = mo_mut(&mut w, t2);
    (x.work[MO_TENT_ACTION_STATE], x.player_hit_timer) = (MO_TENT_ATTACK, 5);
    update(&mut w, t2);
    assert_eq!(mo(&w, t2).state(), MO_TENT_RETREAT);
    // The second's attack is 55 frames, the first's 175.
    mo_mut(&mut w, t).work[MO_TENT_ACTION_STATE] = MO_TENT_READY;
    for (h, frames) in [(t, 175), (t2, 55)] {
        w.place_player(RIM, 0);
        let x = mo_mut(&mut w, h);
        (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.tent_rot[28][0]) = (MO_TENT_SWING, 0, -1);
        // Ring 28 swung to its positive side, whichever step that takes.
        (x.x_swing, x.tent_max_angle, x.tent_speed) = (0, 1.0, 400.0);
        (x.fwork[MO_TENT_SWING_LAG_X], x.fwork[MO_TENT_SWING_SIZE_X], x.fwork[MO_TENT_SWING_RATE_X]) = (300.0, 3000.0, 0.0);
        update(&mut w, h);
        assert_eq!((mo(&w, h).state(), mo(&w, h).timers[0]), (MO_TENT_ATTACK, frames - 1));
    }
}

#[test]
fn her_last_hit_waits_for_link_to_be_let_go() {
    let Some(a) = assets() else { return };
    let (mut w, c, t) = fight(&a);
    stunned(&mut w, c, 2);
    // A tentacle's camera on (subCamId): one health left.
    mo_mut(&mut w, t).sub_cam.id = 1;
    hit_core(&mut w, c, cc::DMG_SLASH_MASTER);
    assert_eq!((mo(&w, c).actor.col_chk_info.health, mo(&w, c).cs_state), (1, MO_BATTLE));
    mo_mut(&mut w, t).sub_cam.id = 0;
    stunned(&mut w, c, 1);
    hit_core(&mut w, c, cc::DMG_SLASH_MASTER);
    assert_eq!((mo(&w, c).cs_state, mo(&w, t).state(), mo(&w, t).draw_actor), (MO_DEATH_START, MO_TENT_DEATH_START, false));
}

#[test]
fn her_death_drains_the_room_to_the_last_drop() {
    let Some(a) = assets() else { return };
    let (mut w, c, t) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    // Two tentacles.
    mo_mut(&mut w, c).hit_count = 3;
    let x = mo_mut(&mut w, t);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0]) = (MO_TENT_RETREAT, 40);
    update(&mut w, t);
    let t2 = st(&mut w).tent2.unwrap();
    w.place_player(RIM, 0);
    stunned(&mut w, c, 2);
    hit_core(&mut w, c, cc::DMG_SLASH_MASTER);
    assert!(seq_queued(&w, seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1)));
    let state = |s: i16| move |w: &PlayState| mo(w, c).cs_state == s;
    until(&mut w, 10, state(MO_DEATH_MO_CORE_BURST));
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    assert_eq!(mo(&w, c).timers[0], 90);
    // tent2KillTimer from 1 past 20.
    until(&mut w, 25, |w| w.actors.actor(t2).is_none_or(|a| a.killed));
    assert!(st(&mut w).tent2.is_none());
    // At 20 it bursts: 300 drops, as many as find room (290 slots).
    let from = sfx_len(&w);
    until(&mut w, 100, |w| mo(w, c).timers[0] == 20);
    assert!(!mo(&w, c).draw_actor && sfx_since(&w, from, NA_SE_EN_MOFER_CORE_JUMP) && sfx_since(&w, from, NA_SE_EN_MOFER_DEAD - SFX_FLAG));
    assert!(count(&mut w, MO_FX_DROPLET) > 200);
    assert_eq!(until(&mut w, 100, state(MO_DEATH_DRAIN_WATER_1)), 20);
    // The water in one tentacle in the middle: 100, then from the ceiling 125, and 150.
    let x = mo(&w, t);
    assert_eq!((x.actor.world_pos.x, x.actor.world_pos.z, x.state(), x.draw_actor), (0.0, 0.0, MO_TENT_DEATH_3, true));
    assert_eq!(room_alpha(&w), 0xA0);
    assert_eq!(until(&mut w, 200, state(MO_DEATH_DRAIN_WATER_2)), 100);
    assert_eq!(mo(&w, t).state(), MO_TENT_DEATH_1);
    idle(&mut w, 1);
    // waterLevel + 650, upside down.
    let (x, level) = (mo(&w, t), mo(&w, c).water_level);
    assert!((x.actor.world_pos.y - (level + 650.0)).abs() < 2.0 && x.actor.shape_rot.x == -0x8000);
    assert!(x.tent_pos[40].y < x.tent_pos[2].y);
    assert_eq!(until(&mut w, 200, state(MO_DEATH_CEILING)), 124);
    assert_eq!(mo(&w, t).state(), MO_TENT_DEATH_2);
    assert_eq!(until(&mut w, 200, state(MO_DEATH_DROPLET)), 150);
    // Drained: to -295 from the ceiling on; under -200 the room's alpha a frame up to 0xFF; under
    // -250 the surface clears.
    assert!((-300.0..-280.0).contains(&mo(&w, c).water_level), "{}", mo(&w, c).water_level);
    assert_eq!((room_alpha(&w), mo(&w, t).water_tex_alpha), (0xFF, 0.0));
    // 140: the drop at 30, let go 30 on.
    assert_eq!(until(&mut w, 200, |w| mo(w, t).state() == MO_TENT_DEATH_5), 110);
    assert!(warps(&w).is_empty() && hearts(&w).is_empty() && !w.flags.get_clear(1));
    let y = mo(&w, t).actor.world_pos.y;
    // Read as 0 at the 31st, the first of those the one that set it; then down by its velocity (1
    // more each frame) in BossMo_Tentacle, checked there, and by 1.5 times it, 20 at most, in
    // Actor_MoveXZGravity.
    let n = until(&mut w, 200, |w| mo(w, t).state() == MO_TENT_DEATH_6);
    let (mut at, mut v, mut fall) = (y, 0.0, 0);
    while at >= -250.0 {
        fall += 1;
        at += v;
        if at < -250.0 {
            break;
        }
        v = f32::max(v - 1.0, -20.0);
        at += v * 1.5;
    }
    assert_eq!(n, 29 + fall);
    assert!(seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR)));
    assert_eq!((warps(&w), hearts(&w)), (vec![Vec3::new(0.0, -280.0, 0.0)], vec![Vec3::new(200.0, -280.0, 0.0)]));
    assert!(w.flags.get_clear(1) && !mo(&w, t).draw_actor);
    // 60 more, and Link's.
    let n = until(&mut w, 100, state(MO_DEATH_FINISH));
    assert!((59..=61).contains(&n), "{n}");
    assert_eq!((w.active_cam_id, mo(&w, c).sub_cam.id), (CAM_ID_MAIN, 0));
}

#[test]
fn drops_leave_wet_spots_on_the_stone_and_ripples_on_the_water() {
    // BossMo_NearLand: the rim from 450, a platform 90 about its middle.
    for (x, z, margin, near) in [(449.0, 0.0, 0.0, false), (450.0, 0.0, 0.0, true), (0.0, -410.0, 40.0, true), (180.0, 91.0, 0.0, true), (180.0, 90.0, 0.0, false), (180.0, 0.0, 0.0, false), (-269.0, 269.0, 0.0, true)] {
        assert_eq!(near_land(Vec3::new(x, 0.0, z), margin), near, "{x} {z}");
    }
    // The spawners' limits: 290, 280, and the big ripples' 300.
    let mut fx = vec![BossMoEffect::NONE; BOSS_MO_EFFECT_COUNT];
    let kinds = |fx: &[BossMoEffect], ty: u8| fx.iter().filter(|e| e.ty == ty).count();
    for _ in 0..400 {
        spawn_bubble(&mut fx, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.1, None);
    }
    for _ in 0..400 {
        spawn_droplet(&mut fx, MO_FX_DROPLET, Vec3::ZERO, Vec3::ZERO, 0.1);
    }
    for _ in 0..400 {
        spawn_ripple(&mut fx, Vec3::ZERO, 400.0, 1200.0, 100, BOSS_MO_EFFECT_COUNT, MO_FX_BIG_RIPPLE);
    }
    assert_eq!((kinds(&fx, MO_FX_BUBBLE), kinds(&fx, MO_FX_DROPLET), kinds(&fx, MO_FX_BIG_RIPPLE)), (280, 10, 10));
    // 400 fades in to 100 as it spreads from 1 to 3; the droplet falls by gravity 1.
    let big = &fx[295];
    assert_eq!((big.scale, big.alpha, big.max_alpha, big.ripple_mode), (1.0, 0, 100, 0));

    let Some(a) = assets() else { return };
    let (mut w, c, _) = fight(&a);
    let clear = |w: &mut PlayState| {
        st(w).effects.fill(BossMoEffect::NONE);
        // Out of the way, idle: its own bubbles and drops are past the first slot.
        let x = mo_mut(w, c);
        (x.work[MO_TENT_ACTION_STATE], x.timers[0]) = (MO_CORE_INTRO_WAIT, 0);
        x.cs_state = MO_INTRO_WAIT;
    };
    for (at, ty, y) in [(PLATFORM + Vec3::Y * 3.0, MO_FX_WET_SPOT, 0.0), (Vec3::new(500.0, 3.0, 0.0), MO_FX_WET_SPOT, 0.0)] {
        clear(&mut w);
        spawn_droplet(&mut st(&mut w).effects, MO_FX_DROPLET, at, Vec3::ZERO, 0.2);
        for _ in 0..4 {
            w.place_player(RIM, 0);
            update(&mut w, c);
        }
        // 3 down as 0, 1, 2 (its velocity after its place): at the third update, 0.
        let e = &st(&mut w).effects[0];
        assert_eq!((e.ty, e.pos.y, e.vel, e.alpha), (ty, y, Vec3::ZERO, 150 - 15));
    }
    clear(&mut w);
    let level = water_level(&w);
    spawn_droplet(&mut st(&mut w).effects, MO_FX_DROPLET, Vec3::new(0.0, level + 1.0, 0.0), Vec3::ZERO, 0.2);
    update(&mut w, c);
    assert_eq!(st(&mut w).effects[0].ty, MO_FX_DROPLET);
    update(&mut w, c);
    // On the water: gone, a small ripple (40 to 110, 80) in the next slot, moved the same frame.
    let fx = &st(&mut w).effects;
    assert_eq!((fx[0].ty, fx[1].ty, fx[1].pos.y, fx[1].alpha), (MO_FX_NONE, MO_FX_SMALL_RIPPLE, level, 75));
}

#[test]
fn a_tentacle_draws_its_rings_and_places_its_spheres() {
    let Some(a) = assets() else { return };
    let (mut w, _, t) = fight(&a);
    assert!(drawn(&w, t).1.is_empty(), "not up yet");
    let (w2, _, t2) = standing(&a, Vec3::new(180.0, -50.0, -360.0));
    (w, _) = (w2, t);
    let t = t2;
    let (opa, xlu) = drawn(&w, t);
    let x = mo(&w, t);
    // One mesh on 41 matrices, prim alpha baseAlpha * 12 / 10, env's baseAlpha.
    assert_eq!((named(&xlu, "Boss_Mo/tentacle"), xlu[0].bones.len()), (1, 41));
    let sv = xlu[0].params.segments.as_ref().unwrap();
    assert!(sv.prim.contains(&Some([200, 255, 255, 180])) && sv.env.contains(&Some([0, 100, 255, 150])));
    // The first two rings have no width; the others tentScale + tentRipple by actor.scale, about
    // tentPos. A bubble in each from the third to the 38th (noBubbles + 38).
    let width = |i: usize| xlu[0].bones[i].x_axis.truncate().length();
    assert_eq!((width(0), width(1)), (0.0, 0.0));
    for i in 2..RINGS {
        let want = (x.tent_scale[i - 2] + x.tent_ripple[i - 2]) * 0.01;
        assert!((width(i) - want).abs() < 1e-4, "{i}: {} {want}", width(i));
        assert!((xlu[0].bones[i].w_axis.truncate() - x.tent_pos[i]).length() < 0.01);
    }
    assert_eq!(named(&opa, "Boss_Mo/bubble"), 36);
    // Ring 2 at her place, each one tentStretch over the last; the focus at ring 36.
    assert!((x.tent_pos[2] - x.actor.world_pos).length() < 0.01);
    assert!(x.tent_pos[40].y > x.tent_pos[2].y + 100.0 && x.actor.focus_pos == x.tent_pos[36]);
    // The odd rings' spheres.
    for (i, e) in x.tent_collider.elements.iter().enumerate() {
        let p = x.tent_pos[2 * i + 1];
        assert_eq!(e.dim.world_sphere.center, [p.x as i16, p.y as i16, p.z as i16]);
        assert_eq!(e.dim.world_sphere.radius, JNT_SPH_ELEMENTS_INIT[i].model_sphere.radius);
    }
    // At the ceiling they have none.
    mo_mut(&mut w, t).work[MO_TENT_ACTION_STATE] = MO_TENT_DEATH_2;
    idle(&mut w, 1);
    assert!(mo(&w, t).tent_collider.elements.iter().all(|e| e.dim.world_sphere.radius == 0));
}

#[test]
fn the_core_draws_itself_and_the_water() {
    let Some(a) = assets() else { return };
    let (mut w, c, _) = fight(&a);
    let order = |w: &PlayState| -> Vec<String> { drawn(w, c).1.iter().map(|x| x.mesh.name.clone()).take(4).collect() };
    let [water, membrane, nucleus, shadow] = ["water", "core_membrane", "core_nucleus", "shadow"].map(|b| keys::bake(&format!("Boss_Mo/{b}")));
    // Over the water, clear of land: the surface first, no shadow.
    stunned(&mut w, c, 20);
    idle(&mut w, 1);
    let v = order(&w);
    assert_eq!(v[..3], [water.clone(), membrane.clone(), nucleus.clone()]);
    assert!(!drawn(&w, c).1.iter().take(4).any(|x| x.mesh.name == shadow));
    // Under it: a shadow on the bottom (-280), the surface last.
    let x = mo_mut(&mut w, c);
    (x.work[MO_TENT_ACTION_STATE], x.timers[0], x.actor.world_pos) = (MO_CORE_MAKE_TENT, 100, Vec3::new(0.0, -200.0, 0.0));
    idle(&mut w, 1);
    assert_eq!(order(&w), [membrane, nucleus.clone(), shadow, water]);
    let (_, xlu) = drawn(&w, c);
    assert_eq!(xlu[2].transform.w_axis.y, -280.0);
    // The water where the box's surface is, 0.5 of its mesh along x and z.
    assert_eq!((xlu[3].transform.w_axis.y, xlu[3].transform.x_axis.x), (water_level(&w), 0.5));
    // Struck, the nucleus red every other frame.
    let red = |w: &PlayState| drawn(w, c).1.iter().find(|x| x.mesh.name == nucleus).unwrap().params.segments.as_ref().unwrap().prim.contains(&Some([255, 60, 0, 255]));
    assert!(!red(&w));
    mo_mut(&mut w, c).work[MO_CORE_DMG_FLASH_TIMER] = 6;
    idle(&mut w, 1);
    assert!(red(&w));
    idle(&mut w, 1);
    assert!(!red(&w));
}

#[test]
fn the_tentacles_mesh_reflects_at_its_texture_scale() {
    let Ok(pack) = oot_game::pack::GamePack::open_default() else { return };
    let d: eng_gfx::DrawList = pack.assets.get(&keys::bake("Boss_Mo/tentacle")).expect("the tentacle");
    assert!(d.stats.unresolved_addresses.is_empty());
    let v: Vec<_> = d.batches.iter().flat_map(|b| &b.vertices).collect();
    let bones: std::collections::BTreeSet<u16> = v.iter().map(|v| v.bone).collect();
    // Each part loads the matrix before its own (gMorphaTentaclePart2DL starts with segment 0x0C's
    // second, gMorphaTentaclePart40DL with its fortieth), so the last is never used.
    assert_eq!(bones, (0..40).collect());
    // G_TEXTURE_GEN: 0 to 1024 texels times gSPTexture's 350 / 0x10000, over a tile that wraps at 64
    // (gMorphaTentacleBaseDL's G_SETTILE 00018060: masks and maskt 6).
    let want = 1024.0 * 350.0 / 65536.0 / 64.0;
    assert!(v.iter().all(|v| (v.uv[0].x - want).abs() < 1e-4), "{:?}", v[0].uv);
}

#[test]
fn her_rooms_draw_config_scrolls_and_takes_the_alpha_she_sets() {
    // Scene_DrawConfigWaterTempleBoss: segment 8 by the frames along x, and the environment
    // colour's alpha roomCtx.drawParams[0].
    let at = |frames: u32, alpha: i16| segment_values("SDC_WATER_TEMPLE_BOSS", &mut DrawConfigState { gameplay_frames: frames, room_draw_params: [alpha, 0], ..Default::default() }).expect("ported");
    let v = at(3, 0xA0);
    assert_eq!(v[0].env[PRE_SEGMENT as usize], Some([128, 128, 128, 0xA0]));
    assert_eq!(at(3, 0xFF)[0].env[PRE_SEGMENT as usize], Some([128, 128, 128, 0xFF]));
    assert_ne!(at(4, 0xA0)[0], v[0]);
}
