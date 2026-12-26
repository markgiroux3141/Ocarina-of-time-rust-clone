//! GAME-15 against the C: Volvagia in the air (`z_boss_fd.c`) and out of his holes
//! (`z_boss_fd2.c`), his rocks and bones (`z_en_vb_ball.c`) and the platform (`z_bg_vb_sima.c`),
//! in his room (SCENE_FIRE_TEMPLE_BOSS) with `forest-medallion`. No fight is scripted: each case
//! sets his state, puts Link where the case needs him and runs a few frames; the intro and the
//! death, cutscenes, run whole.
//!
//! Expected values are worked out from the C in the comments. A timer set to n in a frame is n - 1
//! at its end, and read as 0 n frames later.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::bg_vb_sima::*;
use oot_actors::boss_fd::{self as fd, *};
use oot_actors::boss_fd2::{self as fd2, *};
use oot_actors::boss_goma::ACTOR_ITEM_B_HEART;
use oot_actors::door_warp1::{DoorWarp1, WARP_DUNGEON_ADULT};
use oot_actors::en_vb_ball::{self as ball, *};
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS_CLEAR, NA_BGM_FIRE_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check as cc;
use oot_game::item::EQUIP_TYPE_TUNIC;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// Where the intro starts (80 of z 0, 60 of x 340), on the island's edge.
const EDGE: Vec3 = Vec3::new(340.0, 100.0, 0.0);
/// Between four holes.
const BETWEEN: Vec3 = Vec3::new(120.0, 100.0, 120.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// His room as an adult in the Goron Tunic, the sounds logged; `change` to the save first.
fn enter(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("forest-medallion").unwrap();
    // EQUIP_VALUE_TUNIC_GORON: no heat.
    let shift = EQUIP_TYPE_TUNIC * 4;
    save.equips.equipment = save.equips.equipment & !(0xF << shift) | 2 << shift;
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 3);
    w
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

/// Both his forms.
#[track_caller]
fn pair(w: &PlayState) -> (ActorHandle, ActorHandle) {
    let (b, h) = (find::<BossFd>(w, |_| true), find::<BossFd2>(w, |_| true));
    assert_eq!((b.len(), h.len()), (1, 1));
    assert_eq!(w.actors.actor(h[0]).unwrap().parent, Some(b[0]));
    (b[0], h[0])
}

#[track_caller]
fn air(w: &PlayState, h: ActorHandle) -> &BossFd {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn air_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossFd {
    w.actors.downcast_mut(h).unwrap()
}

#[track_caller]
fn hole(w: &PlayState, h: ActorHandle) -> &BossFd2 {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn hole_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossFd2 {
    w.actors.downcast_mut(h).unwrap()
}

fn balls(w: &PlayState, pick: impl Fn(i16) -> bool) -> Vec<ActorHandle> {
    find::<EnVbBall>(w, |b| pick(b.actor.params))
}

/// `f` on an actor taken out of the arena, as its update runs.
fn with_actor<T: ActorImpl>(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut T, &mut PlayState)) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    f(a.as_any_mut().downcast_mut::<T>().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn update<T: ActorImpl>(w: &mut PlayState, h: ActorHandle) {
    with_actor::<T>(w, h, |a, play| a.update(play));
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

/// The fight begun and the intro over, the platform gone, both his forms waiting for the other,
/// with `health`; Link between four holes.
fn fight(a: &Arc<GameAssets>, health: u8) -> (PlayState, ActorHandle, ActorHandle) {
    let mut w = enter(a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE));
    let (b, h) = pair(&w);
    let x = air_mut(&mut w, b);
    (x.intro_state, x.action, x.platform_signal, x.fog_mode) = (BFD_CS_NONE, fd::Action::Wait, VBSIMA_KILL, 0);
    (x.action_state, x.actor.col_chk_info.health) = (BOSSFD_BURROW, health);
    w.place_player(BETWEEN, 0);
    idle(&mut w, 2);
    assert!(find::<BgVbSima>(&w, |_| true).is_empty());
    (w, b, h)
}

/// `Boss_Fd2` out of the middle hole and idle, Link at `link`.
fn out_of_hole(a: &Arc<GameAssets>, health: u8, link: Vec3) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, b, h) = fight(a, health);
    air_mut(&mut w, b).handoff_signal = FD2_SIGNAL_GROUND;
    w.place_player(link, 0);
    // BossFd2_Emerge's second state, over the middle hole with no feint left.
    idle(&mut w, 1);
    let x = hole_mut(&mut w, h);
    assert_eq!(x.action, fd2::Action::Emerge);
    (x.action_state, x.timer, x.fakeout_count) = (1, 0, 0);
    (x.actor.world_pos.x, x.actor.world_pos.z) = (0.0, 0.0);
    until(&mut w, 60, |w| hole(w, h).action == fd2::Action::Idle);
    w.place_player(link, 0);
    idle(&mut w, 1);
    (w, b, h)
}

/// An AC hit on element 0 with `dmg_flags`, as the collision check leaves it.
fn hit(player: Option<ActorHandle>, c: &mut cc::ColliderJntSph, dmg_flags: u32) {
    let e = &mut c.elements[0].info;
    e.ac_elem_flags |= cc::ACELEM_HIT;
    e.ac_hit_elem = Some(cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    });
}

fn hit_face(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let p = w.player;
    hit(p, &mut hole_mut(w, h).collider, dmg_flags);
    update::<BossFd2>(w, h);
}

/// Stunned, his face broken, ready to be hit, with `health`.
fn stunned(a: &Arc<GameAssets>, health: u8) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, b, h) = out_of_hole(a, 24, BETWEEN);
    hit_face(&mut w, h, cc::DMG_HAMMER_SWING);
    assert_eq!(hole(&w, h).action, fd2::Action::Vulnerable);
    hole_mut(&mut w, h).invinc_timer = 0;
    air_mut(&mut w, b).actor.col_chk_info.health = health;
    (w, b, h)
}

fn health(w: &PlayState, b: ActorHandle) -> u8 {
    air(w, b).actor.col_chk_info.health
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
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

fn count(w: &PlayState, b: ActorHandle, ty: u8) -> usize {
    air(w, b).effects.iter().filter(|e| e.ty == ty).count()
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

#[test]
fn a_cleared_room_has_the_warp_the_heart_container_and_the_platform() {
    let Some(a) = assets() else { return };
    // SCENE_FIRE_TEMPLE_BOSS 0x15, room 1.
    let mut w = enter(&a, |s| s.scene_flags[0x15].clear |= 1 << 1);
    assert_eq!(w.room_ctx.cur.num, 1);
    // BossFd_Init with Flags_GetClear: killed, no other form.
    assert!(find::<BossFd>(&w, |_| true).is_empty() && find::<BossFd2>(&w, |_| true).is_empty());
    assert_eq!(warps(&w), [Vec3::new(0.0, 100.0, 0.0)]);
    assert_eq!(hearts(&w), [Vec3::new(0.0, 100.0, 200.0)]);
    // BgVbSima_Update asks nothing of him there.
    let s = find::<BgVbSima>(&w, |_| true);
    assert_eq!(s.len(), 1);
    idle(&mut w, 30);
    assert_eq!(w.actors.actor(s[0]).unwrap().world_pos, Vec3::new(680.0, -100.0, 0.0));
}

#[test]
fn he_waits_under_the_middle_for_link_to_cross_the_platform() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let (b, h) = pair(&w);
    idle(&mut w, 40);
    let (x, y) = (air(&w, b), hole(&w, h));
    assert_eq!((x.intro_state, x.action_state, x.actor.col_chk_info.health, x.skin_segments), (BFD_CS_WAIT, BOSSFD_WAIT_INTRO, 24, 18));
    // No speed before the intro: at (0, -200, 0) still.
    assert_eq!(x.actor.world_pos, Vec3::new(0.0, -200.0, 0.0));
    assert_eq!((x.actor.navi_enemy_id, x.actor.target_mode, x.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (0x21, 5, 0));
    assert_eq!((y.action, y.actor.params, y.actor.world_pos.y), (fd2::Action::Wait, BFD_CS_WAIT, -850.0));
    assert!(w.flags.get_switch(0x14));
    // fogMode 3: light setting 2, its blend up to 1 by 0.05.
    let e = &w.env_ctx;
    assert_eq!((x.fog_mode, e.light_setting, e.prev_light_setting, e.light_blend), (3, 2, 0, 1.0));
    // Unseen but for the embers of the holes: six a frame, 13 frames each (255 by 20).
    assert!(drawn(&w, h).0.is_empty());
    let (opa, xlu) = drawn(&w, b);
    // His body is drawn under the lava all the same (BossFd_Fly is his action).
    assert_eq!((opa.len(), named(&opa, &body_bake(18))), (4, 1));
    let embers = count(&w, b, BFD_FX_EMBER);
    assert!(embers >= 6 * 11, "{embers}");
    assert_eq!(named(&xlu, "Boss_Fd/ember"), embers);
    let p = pack().unwrap();
    for n in fd::bakes().iter().chain(&fd2::bakes()).chain(&ball::bakes()).chain(&oot_actors::bg_vb_sima::bakes()) {
        assert!(p.bake(&n.name).is_ok(), "{}", n.name);
    }
    // 81 from the middle line, or 61 from x 340: not yet.
    for pos in [EDGE + Vec3::Z * 81.0, EDGE - Vec3::X * 61.0] {
        w.place_player(pos, 0);
        idle(&mut w, 1);
        assert_eq!(air(&w, b).intro_state, BFD_CS_WAIT);
    }
    w.place_player(EDGE + Vec3::Z * 70.0, 0);
    idle(&mut w, 1);
    assert_eq!(air(&w, b).intro_state, BFD_CS_START);
}

#[test]
fn the_intro_runs_from_the_platform_to_his_first_hole() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let (b, h) = pair(&w);
    w.place_player(EDGE, 0);
    idle(&mut w, 1);
    assert_eq!(air(&w, b).intro_state, BFD_CS_START);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    let link = w.actors.actor(w.player.unwrap()).unwrap();
    assert_eq!((link.world_pos.x, link.world_pos.z, link.shape_rot.y), (380.0, 0.0, -0x4000));

    let (mut states, mut flight) = (Vec::new(), Vec::new());
    let (mut last, mut last_flight) = (BFD_CS_START, INTRO_FLY_EMERGE);
    let (mut sinks, mut gone, mut music, mut title, mut breath) = (None, None, None, None, None);
    let mut highest = 0.0f32;
    let mut end = 0;
    for f in 1..=1000 {
        idle(&mut w, 1);
        let x = air(&w, b);
        if x.intro_state != last {
            last = x.intro_state;
            states.push((last, f));
        }
        if x.intro_fly_state != last_flight {
            last_flight = x.intro_fly_state;
            flight.push((last_flight, f));
        }
        if x.platform_signal == VBSIMA_COLLAPSE {
            sinks.get_or_insert(f);
        }
        if x.platform_signal == VBSIMA_KILL {
            gone.get_or_insert(f);
        }
        if x.fire_breath_timer != 0 {
            breath.get_or_insert(f);
        }
        if seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_FIRE_BOSS)) {
            music.get_or_insert(f);
        }
        if w.title_ctx.texture.as_deref().is_some_and(|t| t.contains("object_fd")) {
            title.get_or_insert(f);
        }
        highest = highest.max(x.actor.world_pos.y);
        if x.intro_state == BFD_CS_NONE {
            end = f;
            break;
        }
    }
    // START's next frame sets 100; then 70, 170; EMERGE's timers[2] 470. Each state's first frame
    // is the one its timer reads 0 in.
    assert_eq!(states, [(BFD_CS_LOOK_LINK, 1), (BFD_CS_LOOK_GROUND, 101), (BFD_CS_COLLAPSE, 171), (BFD_CS_EMERGE, 341), (BFD_CS_NONE, 811)]);
    // COLLAPSE's timer at 100; EMERGE's timers[3], from 250, at 190, 160 and 130.
    assert_eq!((sinks, gone, music, title), (Some(241), Some(401), Some(431), Some(461)));
    // BOSSFD_EMERGE's 50 frames, then 50 up out of the hole (FLY_MAIN), the state after it
    // seen a frame later: 442, if he's near his place under the hole at once. 100 round the
    // room, 75 at the camera, breathing at 30 of them; then hole 7.
    let up = flight[0].1;
    assert!((442..460).contains(&up), "{up}");
    assert_eq!(flight, [(INTRO_FLY_HOLE, up), (INTRO_FLY_CAMERA, up + 100), (INTRO_FLY_RETRAT, up + 175), (INTRO_FLY_EMERGE, 811)]);
    assert_eq!(breath, Some(up + 145));
    assert!(highest > 300.0, "{highest}");
    // The end: his other form's turn, Link free.
    assert_eq!((end, w.active_cam_id), (811, CAM_ID_MAIN));
    let x = air(&w, b);
    assert_eq!((x.action, x.handoff_signal, x.sub_cam.id, x.hole_index), (fd::Action::Wait, FD2_SIGNAL_GROUND, 0, 7));
    assert!(w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE));
    assert!(find::<BgVbSima>(&w, |_| true).is_empty());
    // BossFd2_Wait: BossFd2_SetupEmerge with 20 frames; then full health's 30 of lava.
    idle(&mut w, 1);
    assert_eq!((hole(&w, h).action, air(&w, b).handoff_signal), (fd2::Action::Emerge, FD2_SIGNAL_NONE));
    assert_eq!(until(&mut w, 60, |w| hole(w, h).action_state == 1), 20);
    assert_eq!(until(&mut w, 60, |w| hole(w, h).action_state == 2), 30);
    assert_eq!(hole(&w, h).actor.world_pos.y, 150.0);
}

#[test]
fn a_second_try_goes_straight_to_his_flight() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_VOLVAGIA_BATTLE));
    let (b, _) = pair(&w);
    w.place_player(EDGE, 0);
    idle(&mut w, 1);
    let x = air(&w, b);
    assert_eq!((x.intro_state, x.action_state, x.hole_index), (BFD_CS_EMERGE, BOSSFD_EMERGE, 1));
    assert_eq!((x.timers[0], x.timers[3], x.timers[2]), (49, 249, 469));
    let from = sfx_len(&w);
    let mut title = false;
    for _ in 0..470 {
        idle(&mut w, 1);
        title |= w.title_ctx.texture.as_deref().is_some_and(|t| t.contains("object_fd"));
    }
    // No rumble, no name; over 470 frames on.
    assert!(!title && !sfx_since(&w, from, NA_SE_EN_DODO_K_ROLL - SFX_FLAG));
    assert_eq!((air(&w, b).intro_state, air(&w, b).handoff_signal), (BFD_CS_NONE, FD2_SIGNAL_GROUND));
}

#[test]
fn the_platform_sinks_and_goes() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let (b, _) = pair(&w);
    let s = find::<BgVbSima>(&w, |_| true)[0];
    let before = w.actors.actor(s).unwrap().world_pos;
    assert_eq!((w.actors.actor(s).unwrap().scale, w.actors.actor(s).unwrap().parent), (Vec3::splat(0.1), Some(b)));
    assert_eq!(named(&drawn(&w, s).0, "Bg_Vb_Sima/platform"), 1);
    let from = sfx_len(&w);
    air_mut(&mut w, b).platform_signal = VBSIMA_COLLAPSE;
    let mut zs = Vec::new();
    for _ in 0..10 {
        idle(&mut w, 1);
        let x = w.actors.actor(s).unwrap();
        zs.push(x.world_pos.z);
        // @bug (game): the s16 of a sine; 0x7000 and 0x5000 times a count are never a quarter
        // turn before the count is 4 (0x7000 * 4 = 0xC000: -1).
        assert!([0, 0x37, -0x37].contains(&x.shape_rot.x) && [0, 0x37, -0x37].contains(&x.shape_rot.z));
    }
    // 1.5 a frame down; 2 and -2 along z by turns.
    assert_eq!(w.actors.actor(s).unwrap().world_pos.y, before.y - 15.0);
    assert!(zs.windows(2).all(|z| (z[0] - z[1]).abs() == 2.0), "{zs:?}");
    assert!(sfx_since(&w, from, oot_actors::bg_mori_rakkatenjo::NA_SE_EV_BLOCKSINK - SFX_FLAG));
    // Thirty embers a frame on top of the holes' six: his 180 slots fill.
    assert!(count(&w, b, BFD_FX_EMBER) > 150);
    air_mut(&mut w, b).platform_signal = VBSIMA_KILL;
    idle(&mut w, 1);
    assert!(find::<BgVbSima>(&w, |_| true).is_empty());
}

#[test]
fn out_of_a_hole_the_lava_first_and_feints_as_he_weakens() {
    let Some(a) = assets() else { return };
    // (health, FD2_FAKEOUT_COUNT, holeTime, idleTime).
    for (hp, feints, lava, waits) in [(24, 0, 30, 50), (18, 0, 25, 40), (12, 1, 20, 40), (6, 2, 10, 30), (5, 3, 5, 20)] {
        let (mut w, b, h) = fight(&a, hp);
        // Up on the island's edge, 120 or more from every hole he can come out of.
        w.place_player(Vec3::new(120.0, 100.0, 120.0), 0);
        air_mut(&mut w, b).handoff_signal = FD2_SIGNAL_GROUND;
        idle(&mut w, 1);
        assert_eq!((hole(&w, h).action, hole(&w, h).fakeout_count, hole(&w, h).timer), (fd2::Action::Emerge, feints, 19), "{hp}");
        until(&mut w, 30, |w| hole(w, h).action_state == 1);
        for n in 0..=feints {
            let x = hole(&w, h);
            let at = Vec3::new(x.actor.world_pos.x, 90.0, x.actor.world_pos.z);
            assert!(HOLE_LOCATIONS.contains(&at), "{at}");
            assert_eq!((x.actor.world_pos.y, x.hole_counter), (-200.0, n + 1));
            // The lava at the same hole, 10 frames longer.
            let y = air(&w, b);
            assert_eq!((y.hole_position.x, y.hole_position.z, y.timers[4]), (at.x, at.z, lava + 9));
            assert_eq!(until(&mut w, 60, |w| hole(w, h).action_state != 1), lava as usize, "{hp}");
            if n < feints {
                // Another hole, 10 frames on.
                assert_eq!(hole(&w, h).action_state, 0);
                assert_eq!(until(&mut w, 60, |w| hole(w, h).action_state == 1), 10);
            }
        }
        let x = hole(&w, h);
        assert_eq!((x.action_state, x.actor.world_pos.y), (2, 150.0));
        until(&mut w, 60, |w| hole(w, h).action == fd2::Action::Idle);
        assert_eq!(hole(&w, h).timer, waits - 1, "{hp}");
    }
    // Link off the island (not above 70): he stays down.
    let (mut w, b, h) = fight(&a, 24);
    air_mut(&mut w, b).handoff_signal = FD2_SIGNAL_GROUND;
    for _ in 0..40 {
        w.place_player(Vec3::new(120.0, 60.0, 120.0), 0);
        update::<BossFd2>(&mut w, h);
    }
    assert_eq!((hole(&w, h).action, hole(&w, h).action_state), (fd2::Action::Emerge, 0));
}

#[test]
fn coming_out_throws_link_back() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = fight(&a, 24);
    air_mut(&mut w, b).handoff_signal = FD2_SIGNAL_GROUND;
    idle(&mut w, 1);
    let x = hole_mut(&mut w, h);
    (x.action_state, x.timer) = (1, 0);
    (x.actor.world_pos.x, x.actor.world_pos.z) = (0.0, 0.0);
    let hp = w.save.health;
    // Within 120, but out of his spheres' reach: `timers[0]` from 15, at 1.
    w.place_player(Vec3::new(110.0, 100.0, 0.0), 0);
    idle(&mut w, 1);
    assert_eq!(hole(&w, h).action_state, 2);
    let from = sfx_len(&w);
    until(&mut w, 20, |w| w.save.health < hp);
    assert_eq!(hp - w.save.health, 0x20);
    assert!(sfx_since(&w, from, NA_SE_PL_BODY_HIT));
}

#[test]
fn his_claws_near_and_his_fire_far() {
    let Some(a) = assets() else { return };
    // Under 200 (Link 170 away): BossFd2_ClawSwipe, to its animation's last frame.
    let (mut w, _, h) = out_of_hole(&a, 24, BETWEEN);
    let from = sfx_len(&w);
    until(&mut w, 60, |w| hole(w, h).action == fd2::Action::ClawSwipe);
    let last = hole(&w, h).end_frame as usize;
    assert_eq!(until(&mut w, 60, |w| hole(w, h).action != fd2::Action::ClawSwipe), last);
    assert_eq!(hole(&w, h).action, fd2::Action::Burrow);
    assert!(sfx_since(&w, from, NA_SE_EN_VALVAISA_SW_NAIL));
    // Again with Link within his arms' reach as they swing: their spheres' 0x20.
    let (mut w, _, h) = out_of_hole(&a, 24, BETWEEN);
    until(&mut w, 60, |w| hole(w, h).action == fd2::Action::ClawSwipe);
    w.place_player(Vec3::new(60.0, 100.0, 60.0), 0);
    let hp = w.save.health;
    let from = sfx_len(&w);
    until(&mut w, last, |w| w.save.health < hp);
    assert_eq!(hp - w.save.health, 0x20);
    idle(&mut w, 1);
    assert!(sfx_since(&w, from, NA_SE_PL_BODY_HIT));

    // From 200: BossFd2_BreatheFire. His head turned to Link, at most 0x1F40 either way.
    let link = Vec3::new(60.0, 100.0, 240.0);
    let (mut w, b, h) = out_of_hole(&a, 24, link);
    let hp = w.save.health;
    let from = sfx_len(&w);
    until(&mut w, 60, |w| hole(w, h).action == fd2::Action::BreatheFire);
    until(&mut w, 60, |w| hole(w, h).skel.cur_frame == 25.0 && hole(w, h).skel.morph_weight == 0.0);
    assert!(sfx_since(&w, from, NA_SE_EN_VALVAISA_FIRE - SFX_FLAG));
    // Two puffs a frame.
    assert_eq!(count(&w, b, BFD_FX_FIRE_BREATH), 2);
    // (fogMode 2, back to 1 by his own update.)
    assert_eq!((air(&w, b).fog_mode, w.env_ctx.light_setting), (1, 3));
    until(&mut w, 60, |w| w.save.health < hp);
    // BossFd_UpdateEffects: 0x30, Link on fire, not again for 50 frames.
    assert_eq!(hp - w.save.health, 0x30);
    assert!(player(&w).body_is_burning && air(&w, b).timers[3] > 45);
    until(&mut w, 200, |w| hole(w, h).action == fd2::Action::Burrow);
}

#[test]
fn three_holes_then_he_flies_if_hurt() {
    let Some(a) = assets() else { return };
    for (hp, holes, flies) in [(24, 3, false), (22, 2, false), (22, 3, true)] {
        let (mut w, b, h) = out_of_hole(&a, hp, BETWEEN);
        let x = hole_mut(&mut w, h);
        (x.action, x.action_state, x.timer, x.hole_counter) = (fd2::Action::Burrow, 1, 2, holes);
        let y = x.actor.world_pos.y;
        update::<BossFd2>(&mut w, h);
        // 10 a frame down to -100.
        assert_eq!(hole(&w, h).actor.world_pos.y, y - 10.0);
        update::<BossFd2>(&mut w, h);
        update::<BossFd2>(&mut w, h);
        assert_eq!(hole(&w, h).action, if flies { fd2::Action::Wait } else { fd2::Action::Emerge }, "{hp} {holes}");
        assert_eq!(air(&w, b).handoff_signal, if flies { FD2_SIGNAL_FLY } else { FD2_SIGNAL_NONE });
    }
}

#[test]
fn the_hammer_breaks_his_face_and_nothing_else_does() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = out_of_hole(&a, 24, BETWEEN);
    assert_eq!(hole(&w, h).collider.base.col_type, cc::COL_MATERIAL_METAL);
    for flags in [cc::DMG_SLASH_MASTER, cc::DMG_ARROW_NORMAL, cc::DMG_HOOKSHOT, cc::DMG_ARROW_ICE] {
        hit_face(&mut w, h, flags);
        assert_eq!((health(&w, b), hole(&w, h).action), (24, fd2::Action::Idle));
    }
    let from = sfx_len(&w);
    let debris = count(&w, b, BFD_FX_DEBRIS);
    hit_face(&mut w, h, cc::DMG_HAMMER_SWING);
    let x = hole(&w, h);
    assert_eq!((health(&w, b), x.action, air(&w, b).face_exposed), (22, fd2::Action::Vulnerable, true));
    // Set after the timers' count: as set.
    assert_eq!((x.invinc_timer, x.damage_flash_timer), (30, 5));
    assert!(sfx_since(&w, from, NA_SE_EN_VALVAISA_MAHI1));
    assert_eq!(count(&w, b, BFD_FX_DEBRIS), debris + 30);
    // His face broken, and hookable; he doesn't hurt.
    idle(&mut w, 1);
    let (opa, xlu) = drawn(&w, h);
    let eye = hole(&w, h).eye_state as usize;
    assert_eq!((opa.len(), named(&opa, &fd2::head_bake(true, eye)), xlu.len()), (2, 1, 27));
    assert!(hole(&w, h).disable_at);
    assert_ne!(hole(&w, h).actor.flags & oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER, 0);
    idle(&mut w, 30);
    assert_eq!((hole(&w, h).collider.base.col_type, hole(&w, h).collider.elements[0].info.elem_material), (cc::COL_MATERIAL_HIT3, cc::ELEM_MATERIAL_UNK3));
    // 60 frames once down, then back into his hole.
    until(&mut w, 60, |w| hole(w, h).action_state == 1);
    assert_eq!(until(&mut w, 90, |w| hole(w, h).action == fd2::Action::Burrow), 60);
    // Never under 1 by the hammer: (s8)health <= 2 is 1.
    for (hp, left) in [(4, 1), (1, 1), (5, 3)] {
        let (mut w, b, h) = out_of_hole(&a, hp, BETWEEN);
        hit_face(&mut w, h, cc::DMG_HAMMER_JUMP);
        assert_eq!((health(&w, b), hole(&w, h).action), (left, fd2::Action::Vulnerable), "{hp}");
    }
}

#[test]
fn a_sword_on_his_broken_face_sends_him_flying() {
    let Some(a) = assets() else { return };
    // CollisionCheck_GetSwordDamage; else 4 with ice, 2; the hookshot none. With 2 or less only a
    // sword (or the hammer or a stick, in its table) takes any.
    for (flags, hp, left) in [
        (cc::DMG_SLASH_MASTER, 20, 18),
        (cc::DMG_JUMP_MASTER, 20, 16),
        (cc::DMG_JUMP_GIANT, 20, 12),
        (cc::DMG_ARROW_NORMAL, 20, 18),
        (cc::DMG_ARROW_ICE, 20, 16),
        (cc::DMG_ARROW_NORMAL, 2, 2),
    ] {
        let (mut w, b, h) = stunned(&a, hp);
        hit_face(&mut w, h, flags);
        let x = hole(&w, h);
        assert_eq!((health(&w, b), x.action, x.invinc_timer), (left, fd2::Action::Damaged, 100), "{flags:x}");
        assert_eq!(count(&w, b, BFD_FX_SKULL_PIECE), 30);
    }
    let (mut w, b, h) = stunned(&a, 20);
    hit_face(&mut w, h, cc::DMG_HOOKSHOT);
    assert_eq!((health(&w, b), hole(&w, h).action, count(&w, b, BFD_FX_SKULL_PIECE)), (20, fd2::Action::Vulnerable, 0));
    // Damaged, he writhes, sinks 25 frames and flies, whatever his holes.
    hit_face(&mut w, h, cc::DMG_SLASH_MASTER);
    until(&mut w, 200, |w| hole(w, h).action_state == 2);
    assert_eq!(until(&mut w, 60, |w| hole(w, h).action == fd2::Action::Wait), 25);
    // (Boss_Fd's turn the same frame: he updates after.)
    let x = air(&w, b);
    assert_eq!((x.action, x.action_state, x.start_attack), (fd::Action::Fly, BOSSFD_EMERGE, true));
}

#[test]
fn he_flies_out_of_another_hole_to_chase_and_to_the_ceiling_by_turns() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = fight(&a, 20);
    for (turn, state) in [(1, BOSSFD_FLY_CHASE), (2, BOSSFD_FLY_CEILING), (3, BOSSFD_FLY_CHASE)] {
        let last = 4;
        let x = air_mut(&mut w, b);
        (x.action, x.handoff_signal, x.hole_index) = (fd::Action::Wait, FD2_SIGNAL_FLY, last);
        update::<BossFd>(&mut w, b);
        let x = air(&w, b);
        assert_ne!(x.hole_index, last);
        assert_eq!((x.action, x.action_state, x.timers[0]), (fd::Action::Fly, BOSSFD_EMERGE, 9));
        assert_eq!(x.actor.world_pos, HOLE_LOCATIONS[x.hole_index as usize] - Vec3::Y * 200.0);
        // Up after 10 frames, 50 frames of it (BOSSFD_FLY_MAIN), then his attack.
        let up = until(&mut w, 200, |w| air(w, b).action_state == BOSSFD_FLY_MAIN);
        assert!(up >= 9);
        assert_eq!(until(&mut w, 60, |w| air(w, b).action_state != BOSSFD_FLY_MAIN), 50);
        let x = air(&w, b);
        assert_eq!((x.action_state, x.fly_count, x.start_attack), (state, turn, false));
    }
    // The chase: 300 frames at most; over at once with Link off the island. Then down a hole.
    let x = air_mut(&mut w, b);
    assert_eq!((x.timers[0], x.turn_rate_max), (299, 900.0));
    w.place_player(BETWEEN - Vec3::Y * 40.0, 0);
    update::<BossFd>(&mut w, b);
    assert_eq!(air(&w, b).action_state, BOSSFD_FLY_MAIN);
    w.place_player(BETWEEN, 0);
    idle(&mut w, 1);
    assert_eq!(air(&w, b).action_state, BOSSFD_FLY_HOLE);
    until(&mut w, 600, |w| air(w, b).action_state == BOSSFD_BURROW);
    // 150 frames, his whole body gone by then, and his other form's turn.
    assert_eq!(until(&mut w, 200, |w| air(w, b).action == fd::Action::Wait), 150);
    assert!(air(&w, b).actor.world_pos.y < 90.0);
}

#[test]
fn his_head_can_be_hit_in_the_air_but_not_to_death() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = fight(&a, 20);
    for (flags, hp, left) in [(cc::DMG_ARROW_NORMAL, 20, 18), (cc::DMG_ARROW_ICE, 20, 16), (cc::DMG_ARROW_NORMAL, 3, 2), (cc::DMG_JUMP_GIANT, 2, 2)] {
        let p = w.player;
        let x = air_mut(&mut w, b);
        (x.action, x.action_state, x.timers[0]) = (fd::Action::Fly, BOSSFD_FLY_CHASE, 100);
        (x.invinc_timer, x.actor.col_chk_info.health, x.damage_flash_timer) = (0, hp, 0);
        x.actor.world_pos = Vec3::new(-200.0, 300.0, 0.0);
        hit(p, &mut x.collider, flags);
        update::<BossFd>(&mut w, b);
        let x = air(&w, b);
        assert_eq!((health(&w, b), x.damage_flash_timer, x.invinc_timer), (left, 10, 20));
        // The chase given up the next frame.
        update::<BossFd>(&mut w, b);
        assert_eq!(air(&w, b).action_state, BOSSFD_FLY_MAIN);
        // `Gfx_SetFog`'s white while the count & 2 is set (9 isn't, 7 is).
        idle(&mut w, 2);
        assert_eq!(air(&w, b).damage_flash_timer, 7);
        assert!(drawn(&w, b).0.iter().filter(|c| c.mesh.name.contains("Boss_Fd/body")).all(|c| c.params.fog.is_some()));
    }
}

#[test]
fn his_fire_in_the_air_burns_link() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = fight(&a, 20);
    w.place_player(Vec3::new(0.0, 100.0, 120.0), 0);
    // A chase's 64 frames' beat (timers[0] % 64), over the middle, facing Link (yaw 0): 20
    // frames, fire from 16 on.
    let x = air_mut(&mut w, b);
    (x.action, x.action_state, x.timers[0], x.target_y_offset) = (fd::Action::Fly, BOSSFD_FLY_CHASE, 128, 50.0);
    x.actor.world_pos = Vec3::new(0.0, 200.0, -150.0);
    (x.actor.world_rot.x, x.actor.world_rot.y) = (-0x1000, 0);
    idle(&mut w, 1);
    assert_eq!((air(&w, b).fire_breath_timer, air(&w, b).roar_timer), (19, 39));
    assert_ne!(air(&w, b).actor.flags & ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT, 0);
    let hp = w.save.health;
    assert_eq!(until(&mut w, 10, |w| count(w, b, BFD_FX_FIRE_BREATH) > 0), 3);
    until(&mut w, 40, |w| w.save.health < hp);
    assert_eq!((hp - w.save.health, player(&w).body_is_burning), (0x30, true));
}

#[test]
fn the_ceiling_sheds_rocks_that_break_in_two_and_two() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = fight(&a, 20);
    let x = air_mut(&mut w, b);
    (x.action, x.action_state) = (fd::Action::Fly, BOSSFD_FLY_CEILING);
    x.actor.world_pos = Vec3::new(0.0, 650.0, 0.0);
    x.actor.world_rot.x = 0x3000;
    until(&mut w, 100, |w| air(w, b).action_state == BOSSFD_DROP_ROCKS);
    let from = sfx_len(&w);
    until(&mut w, 150, |w| air(w, b).rock_timer != 0);
    assert!(sfx_since(&w, from, NA_SE_EV_EXPLOSION));
    // A rock each 16 frames of the 300 (299 left now), from 1000 up over him, 130 to 179 of size.
    until(&mut w, 20, |w| !balls(w, |p| p == ROCK).is_empty());
    let r = balls(&w, |p| p == ROCK)[0];
    let x = w.actors.downcast::<EnVbBall>(r).unwrap();
    let size = x.actor.world_rot.z;
    assert!((130..=179).contains(&size));
    assert_eq!(x.actor.scale, Vec3::splat(size as f32 / 10000.0));
    // sCylinderInit's size by its scale: 3000, 5000, -2500.
    assert_eq!((x.collider.dim.radius, x.collider.dim.height), ((x.actor.scale.y * 3000.0) as i16, (x.actor.scale.y * 5000.0) as i16));
    let (opa, xlu) = drawn(&w, r);
    assert_eq!((named(&opa, "En_Vb_Ball/rock"), xlu.len()), (1, 1));
    // On the island it breaks in two halves, theirs in two of params 102, which only shatter.
    let x = w.actors.downcast_mut::<EnVbBall>(r).unwrap();
    x.actor.world_pos = Vec3::new(-120.0, 400.0, 120.0);
    let from = sfx_len(&w);
    until(&mut w, 60, |w| !balls(w, |p| p == HALF_ROCK).is_empty());
    let halves = balls(&w, |p| p == HALF_ROCK);
    assert_eq!(halves.len(), 2);
    assert!(sfx_since(&w, from, NA_SE_EN_VALVAISA_ROCK));
    for &h in &halves {
        let x = w.actors.actor(h).unwrap();
        assert_eq!((x.world_rot.z, x.parent), ((size as f32 * 0.5) as i16, Some(b)));
    }
    until(&mut w, 60, |w| !balls(w, |p| p == 102).is_empty());
    assert!(count(&w, b, BFD_FX_DEBRIS) > 0);
}

#[test]
fn a_rock_hits_link() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = fight(&a, 20);
    let link = w.actors.actor(w.player.unwrap()).unwrap().world_pos;
    let r = w.actor_spawn(ACTOR_EN_VB_BALL, link + Vec3::Y * 200.0, [0, 0, 150], ROCK).unwrap();
    w.actors.actor_mut(r).unwrap().parent = Some(b);
    let hp = w.save.health;
    let from = sfx_len(&w);
    until(&mut w, 40, |w| w.save.health < hp);
    assert_eq!(hp - w.save.health, 0x20);
    idle(&mut w, 1);
    assert!(sfx_since(&w, from, NA_SE_PL_BODY_HIT));
}

#[test]
fn his_own_particles_fill_only_150_of_the_180() {
    let mut rand = oot_game::play::Rand::default();
    let mut fx = vec![BossFdEffect::NONE; BOSSFD_EFFECT_COUNT];
    // BossFd_SpawnEmber's loop to 150 (@bug (game)); BossFd2's to 180.
    for _ in 0..200 {
        spawn_ember(&mut fx[..150], &mut rand, Vec3::ONE, Vec3::ZERO, Vec3::ZERO, 8.0);
    }
    assert_eq!(fx.iter().filter(|e| e.ty == BFD_FX_EMBER).count(), 150);
    // A flame starts a frame back along its way, `scale / 400`.
    spawn_fire_breath(&mut fx, &mut rand, Vec3::ZERO, Vec3::Z * 30.0, Vec3::ZERO, 300.0, 255, 0x1000);
    let e = fx[150];
    assert_eq!((e.ty, e.pos, e.scale, e.timer2, e.kb_angle), (BFD_FX_FIRE_BREATH, Vec3::Z * -30.0, 0.75, 0, 0x1000));
}

#[test]
fn his_body_follows_his_head_and_goes_from_the_tail() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = fight(&a, 20);
    assert!(drawn(&w, b).0.iter().all(|c| !c.mesh.name.contains("body")) && drawn(&w, h).0.is_empty(), "both waiting");
    let x = air_mut(&mut w, b);
    (x.action, x.action_state, x.timers[0]) = (fd::Action::Fly, BOSSFD_FLY_HOLE, 1000);
    x.actor.world_pos = Vec3::new(0.0, 400.0, 0.0);
    x.target_position = Vec3::new(200.0, 400.0, 0.0);
    x.fly_wobble_amp = 100.0;
    idle(&mut w, 100);
    // sBodyIndex: segment k where he was 5k frames ago, 35 ahead: bones 0 to 17 of the body.
    let x = air(&w, b);
    let at = |ago: usize| x.body_segs_pos[(x.lead_body_seg as usize + 100 - ago) % 100];
    assert_eq!(at(0), x.actor.world_pos);
    let (opa, xlu) = drawn(&w, b);
    let body = opa.iter().find(|c| c.mesh.name == keys::bake(&body_bake(18))).unwrap();
    for k in 0..18 {
        let d = (body.bones[k].w_axis.truncate() - at(5 * (k + 1))).length();
        assert!((d - 35.0).abs() < 0.01, "segment {k}: {d}");
    }
    // The head and two arms; three strands of 10.
    assert_eq!((opa.iter().filter(|c| c.mesh.name.contains("Boss_Fd/")).count() - named(&opa, "Boss_Fd/debris"), named(&xlu, "Boss_Fd/mane")), (4, 30));
    // The spheres on them, but the first's (@bug (game): the draw updates from the second on).
    let s = &x.collider.elements;
    assert_eq!(s[1].dim.world_sphere.radius, 0);
    let c = s[2].dim.world_sphere.center;
    assert!((Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) - body.bones[1].w_axis.truncate()).length() < 2.0);

    // With 5 segments of skin: 13 ribs, strands of 5; with none, a skull and no mane.
    for (skin, ribs, manes) in [(5, 13, 15), (0, 18, 0)] {
        air_mut(&mut w, b).skin_segments = skin;
        idle(&mut w, 1);
        let (opa, xlu) = drawn(&w, b);
        assert_eq!((named(&opa, "Boss_Fd/ribs"), named(&xlu, "Boss_Fd/mane")), (ribs, manes));
        assert_eq!(named(&opa, &body_bake(5)), (skin == 5) as usize);
        assert_eq!(named(&opa, "Boss_Fd/skull"), (skin == 0) as usize);
    }
}

#[test]
fn the_manes_trail_his_head_out_of_the_hole() {
    let Some(a) = assets() else { return };
    let (mut w, _, h) = out_of_hole(&a, 24, BETWEEN);
    for _ in 0..20 {
        idle(&mut w, 1);
        for m in &hole(&w, h).manes {
            near(m.pos[0], m.head);
            // spE8's lengths of 25, and nothing pulled by more than 30.
            for i in 1..10 {
                let len = [0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0][i] * 25.0;
                assert!(((m.pos[i] - m.pos[i - 1]).length() - len).abs() < 0.05, "{i}");
                assert!(m.pull[i].abs().max_element() <= 30.0);
            }
        }
    }
    let (opa, xlu) = drawn(&w, h);
    let eye = hole(&w, h).eye_state as usize;
    assert_eq!((named(&opa, "Boss_Fd2/body"), named(&opa, &fd2::head_bake(false, eye)), named(&xlu, "Boss_Fd2/mane")), (1, 1, 27));
}

#[track_caller]
fn near(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 0.01, "{a} {b}");
}

#[test]
fn his_death_burns_him_to_the_skull_and_leaves_the_warp_and_the_heart() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = stunned(&a, 2);
    hit_face(&mut w, h, cc::DMG_SLASH_MASTER);
    let x = hole(&w, h);
    assert_eq!((health(&w, b), x.action, x.death_state), (0, fd2::Action::Death, DeathState::Start));
    assert!(seq_queued(&w, seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1)));
    // DEATH_START falls into DEATH_RETREAT, whose count is 100 frames; then 50 and Boss_Fd's.
    idle(&mut w, 1);
    assert_eq!((hole(&w, h).death_state, hole(&w, h).hole_counter), (DeathState::Retreat, 1));
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    // (Enemy_StartFinishingBlow stops the game for 4 of them.)
    assert_eq!(until(&mut w, 200, |w| hole(w, h).death_state == DeathState::Handoff), 99 + 4);
    assert_eq!(until(&mut w, 200, |w| hole(w, h).death_state == DeathState::FdBody), 50);
    let x = air(&w, b);
    assert_eq!((x.action, x.action_state, x.hole_index, x.handoff_signal), (fd::Action::Fly, BOSSFD_EMERGE, 1, FD2_SIGNAL_NONE));
    assert!(!w.actors.get(h).unwrap().has_draw());

    until(&mut w, 300, |w| air(w, b).action_state == BOSSFD_DEATH_START);
    let state = |s: i16| move |w: &PlayState| air(w, b).action_state == s;
    // timers[1] 100; 30, then a segment every 4 frames of BFD_MOVE_TIMER and one more to stop;
    // 30 of bones, 15.
    assert_eq!(until(&mut w, 200, state(BOSSFD_SKIN_BURN)), 100);
    let gone = until(&mut w, 200, |w| air(w, b).skin_segments == 17);
    assert!((30..34).contains(&gone), "{gone}");
    assert_eq!(until(&mut w, 200, |w| air(w, b).skin_segments == 0), 17 * 4);
    assert!(seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR)));
    assert_eq!(until(&mut w, 10, state(BOSSFD_BONES_FALL)), 4);
    let mut bones = std::collections::BTreeSet::new();
    let mut frames = 0;
    while air(&w, b).action_state == BOSSFD_BONES_FALL {
        idle(&mut w, 1);
        frames += 1;
        bones.extend(balls(&w, |p| p >= BONES).iter().map(|&h| w.actors.actor(h).unwrap().params));
    }
    assert_eq!(frames, 30);
    // Every segment's, by BossFd_DrawBody (17 at timers[0] 17, the last at 0).
    assert_eq!(bones.into_iter().collect::<Vec<_>>(), (200..218).collect::<Vec<_>>());
    let link = w.actors.actor(w.player.unwrap()).unwrap().world_pos;
    assert_eq!((link.x, link.z), (40.0, 150.0));
    // The camera on the skull since timers[0] 5.
    assert_eq!(hole(&w, h).death_state, DeathState::FdSkull);
    assert_eq!(until(&mut w, 100, state(BOSSFD_SKULL_FALL)), 15);
    let from = sfx_len(&w);
    until(&mut w, 200, |w| air(w, b).ceiling_target == 1);
    assert_eq!(air(&w, b).actor.world_pos, Vec3::new(0.0, 110.0, 150.0));
    assert!(sfx_since(&w, from, NA_SE_EN_VALVAISA_LAND2));
    let (opa, _) = drawn(&w, b);
    assert_eq!((named(&opa, "Boss_Fd/skull"), named(&opa, "Boss_Fd/ribs")), (1, 0));
    assert!(warps(&w).is_empty() && !w.flags.get_clear(1));
    // timers[1] 60, read as 1.
    assert_eq!(until(&mut w, 100, state(BOSSFD_SKULL_BURN)), 59);
    assert!(hearts(&w).is_empty());
    // BossFd2_Death's end, a frame later (he updates first): Link free, the warp, the clear flag.
    idle(&mut w, 1);
    assert_eq!((hole(&w, h).death_state, w.active_cam_id), (DeathState::Finish, CAM_ID_MAIN));
    assert_eq!(warps(&w), [Vec3::new(0.0, 100.0, 0.0)]);
    assert!(w.flags.get_clear(1));
    // The heart container at timers[0] 7 of 70, where the skull was; he's gone at 0.
    assert_eq!(until(&mut w, 100, |w| !hearts(w).is_empty()), 62);
    assert_eq!(hearts(&w), [Vec3::new(0.0, 110.0, 150.0)]);
    assert_eq!(until(&mut w, 100, |w| air(w, b).action == fd::Action::Wait), 7);
    assert!(balls(&w, |p| p >= BONES).is_empty(), "the bones in the lava");
}
