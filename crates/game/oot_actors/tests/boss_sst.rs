//! GAME-17 against the C: Bongo Bongo (`z_boss_sst.c`), the head and the hands, and the drum
//! (`z_bg_sst_floor.c`), in their room (SCENE_SHADOW_TEMPLE_BOSS) with `water-longshot`. No fight is
//! scripted: each case sets a state, puts Link where the case needs him and runs a few frames; the
//! intro and the death, cutscenes, run whole.
//!
//! Expected values are worked out from the C in the comments. Every timer is counted down before
//! it's read: set to n, it's 0 at the nth update.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_ATTACHED;
use oot_actors::bg_sst_floor::{BONGOFLOOR_HIT, BgSstFloor, DRUM_COL_VERTICES};
use oot_actors::boss_goma::ACTOR_ITEM_B_HEART;
use oot_actors::boss_sst::*;
use oot_actors::boss_sst_effects::*;
use oot_actors::door_warp1::{DoorWarp1, WARP_DUNGEON_ADULT};
use oot_actors::en_item00::ACTOR_EN_ITEM00;
use oot_actors::player::{Player, STATE2_7};
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check as cc;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::scene_table::{DrawConfigState, segment_values};

/// By the drum's edge, 40 from it, where a strike throws him by 1 at most.
const RIM: Vec3 = Vec3::new(-50.0, 0.0, 560.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Bongo Bongo's room as an adult, the sounds logged; `change` to the save first. Room 1 from the
/// start, as Link falls through its hole.
fn enter(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_SHADOW_TEMPLE_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("water-longshot").unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    // The door's room to the boss's, as the game's --room does it.
    if w.room_request(1) {
        idle(&mut w, 1);
        w.room_change_done();
    }
    idle(&mut w, 3);
    w
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

fn part(w: &PlayState, params: i16) -> ActorHandle {
    find::<BossSst>(w, |s| s.actor.params == params)[0]
}

/// The head, the hands (left, right).
struct Boss {
    head: ActorHandle,
    left: ActorHandle,
    right: ActorHandle,
}

#[track_caller]
fn sst(w: &PlayState, h: ActorHandle) -> &BossSst {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn sst_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossSst {
    w.actors.downcast_mut(h).unwrap()
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

fn floor(w: &PlayState) -> &BgSstFloor {
    w.actors.downcast(find::<BgSstFloor>(w, |_| true)[0]).unwrap()
}

/// `h`'s update alone, as the arena runs it.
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

/// The room with Link falling in.
fn falling(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> (PlayState, Boss) {
    let mut w = enter(a, change);
    w.place_player(Vec3::new(-50.0, 1300.0, 0.0), 0);
    let b = Boss { head: part(&w, BONGO_HEAD), left: part(&w, BONGO_LEFT_HAND), right: part(&w, BONGO_RIGHT_HAND) };
    (w, b)
}

/// The fight just begun (a second try's intro run), Link on the drum's middle.
fn fight(a: &Arc<GameAssets>) -> (PlayState, Boss) {
    let (mut w, b) = falling(a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE));
    until(&mut w, 400, |w| sst(w, b.head).action == Action::HeadNeutral);
    (w, b)
}

/// Hand `h` struck as the collision check leaves it, and its update.
fn strike(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let x = sst_mut(w, h);
    x.collider_jnt_sph.base.ac_flags |= cc::AC_HIT;
    (x.actor.col_chk_info.damage, x.actor.col_chk_info.damage_reaction) = (damage, reaction);
    update(w, h);
}

/// The head's eye struck, and its update.
fn strike_eye(w: &mut PlayState, h: ActorHandle, damage: u8) {
    let x = sst_mut(w, h);
    x.collider_cylinder.base.ac_flags |= cc::AC_HIT;
    (x.actor.col_chk_info.damage, x.actor.col_chk_info.damage_reaction) = (damage, 0);
    update(w, h);
}

/// The head down (`HeadVulnerable`): hit in the eye as a hand is frozen.
fn down(a: &Arc<GameAssets>) -> (PlayState, Boss) {
    let (mut w, b) = fight(a);
    w.place_player(RIM, 0);
    strike(&mut w, b.right, 4, REACTION_ICE);
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadFrozenHand);
    strike_eye(&mut w, b.head, 2);
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadVulnerable);
    (w, b)
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_count(w: &PlayState, from: usize, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().filter(|&&(_, s, _)| s == id).count()
}

fn seq_queued(w: &PlayState, cmd: u32) -> bool {
    w.audio.log.as_ref().unwrap().seq_cmds.iter().any(|&(_, c)| c == cmd)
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

fn items(w: &PlayState) -> usize {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_ITEM00 && !a.killed)).count()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_cleared_room_has_the_warp_and_the_heart_container() {
    let Some(a) = assets() else { return };
    // SCENE_SHADOW_TEMPLE_BOSS 0x18, room 1.
    let w = enter(&a, |s| s.scene_flags[0x18].clear |= 1 << 1);
    assert_eq!(w.room_ctx.cur.num, 1);
    assert!(find::<BossSst>(&w, |_| true).is_empty());
    // The drum stays, spawned before the check.
    assert_eq!(find::<BgSstFloor>(&w, |_| true).len(), 1);
    assert_eq!((warps(&w), hearts(&w)), (vec![Vec3::new(-50.0, 0.0, 400.0)], vec![Vec3::new(-50.0, 0.0, -200.0)]));
    assert!(w.flags.get_switch(0x14));
}

#[test]
fn the_first_intro_runs_whole() {
    let Some(a) = assets() else { return };
    let (mut w, b) = falling(&a, |_| ());
    // Lurking, not drawn, till Link's under 1000 up.
    // Init's x is the middle's + 50; MoveAround then puts the head on its circle (radius -650,
    // yaw 0) and the hands 200 to its sides, 400 ahead.
    assert_eq!((sst(&w, b.head).action, sst(&w, b.head).actor.world_pos), (Action::HeadLurk, Vec3::new(-50.0, 0.0, -650.0)));
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).actor.home_pos), [Vec3::new(150.0, 0.0, -250.0), Vec3::new(-250.0, 0.0, -250.0)]);
    assert!([b.head, b.left, b.right].iter().all(|&h| !w.actors.get(h).unwrap().has_draw()));
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadIntro);
    assert!(player(&w).state1 & PLAYER_STATE1_5 != 0 && w.active_cam_id != CAM_ID_MAIN);
    assert!(seq_queued(&w, seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1)));
    // His first landing strikes the drum, the second sets the timer to 546.
    until(&mut w, 66, |w| sst(w, b.head).ready);
    until(&mut w, 66, |w| sst(w, b.head).timer == 546);
    // Shown at 460, as the right hand beats.
    assert_eq!(until(&mut w, 100, |w| w.actors.get(b.head).unwrap().has_draw()), 546 - 460);
    assert_eq!((sst(&w, b.head).timer, sst(&w, b.right).action), (460, Action::HandDownbeat));
    let home = sst(&w, b.right).actor.home_pos;
    assert_eq!((st(&mut w).cam.at, st(&mut w).cam.eye), (home + Vec3::new(0.0, -20.0, 10.0), home + Vec3::new(150.0, 100.0, 80.0)));
    // 198 - 85: the name, the music and the eye closing, behind the mask till 20.
    idle(&mut w, 460 - 113);
    assert_eq!((sst(&w, b.head).timer, w.title_ctx.duration_timer > 0), (113, true));
    assert!(seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS)));
    assert_eq!(named(&drawn(&w, b.head).1, "Boss_Sst/intro_vanish"), 1);
    idle(&mut w, 113 - 20);
    assert!(sst(&w, b.head).vanished());
    assert_eq!(named(&drawn(&w, b.head).1, "Boss_Sst/intro_vanish"), 0);
    // The fight: 112 of the first 127 to go.
    assert_eq!(until(&mut w, 30, |w| sst(w, b.head).action == Action::HeadNeutral), 20);
    assert_eq!((sst(&w, b.head).timer, w.active_cam_id), (112, CAM_ID_MAIN));
    assert!(player(&w).state1 & PLAYER_STATE1_5 == 0 && w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE));
    for h in [b.left, b.right] {
        let x = sst(&w, h);
        assert!(x.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0 && x.collider_jnt_sph.base.oc_flags1 & cc::OC1_ON != 0);
    }
}

#[test]
fn a_second_try_has_the_short_intro() {
    let Some(a) = assets() else { return };
    let (mut w, b) = falling(&a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_BONGO_BONGO_BATTLE));
    until(&mut w, 200, |w| sst(w, b.head).timer == 178);
    assert!([b.head, b.left, b.right].iter().all(|&h| w.actors.get(h).unwrap().has_draw()));
    assert_eq!(st(&mut w).cam.at, Vec3::new(-73.0, 0.0, 0.0));
    assert_eq!(until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadNeutral), 178);
    // No name.
    assert_eq!(w.title_ctx.duration_timer, 0);
}

#[test]
fn a_struck_drum_throws_link_and_swings() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    // Nothing else beating.
    for h in [b.head, b.left, b.right] {
        w.actors.actor_mut(h).unwrap().killed = true;
    }
    let f = find::<BgSstFloor>(&w, |_| true)[0];
    until(&mut w, 60, |w| floor(w).drum_amp == 0 && player(w).actor.bg_check_flags & BGCHECKFLAG_GROUND != 0);
    // 500 from the middle, 100 from the rim: 9 * 100 / 350; within 250 of the middle, 9.
    for (z, up) in [(500.0, 9.0 * 100.0 / 350.0), (200.0, 9.0)] {
        w.place_player(Vec3::new(-50.0, 0.0, z), 0);
        idle(&mut w, 2);
        w.actors.actor_mut(f).unwrap().params = BONGOFLOOR_HIT;
        update(&mut w, f);
        assert!(near(player(&w).actor.velocity.y, up), "{} {up}", player(&w).actor.velocity.y);
        // sin(28 * PI/2) = 0; then sin(27 * PI/2) = -1 of -75, and sin(26 * PI/2) = 0.
        assert_eq!((floor(&w).drum_height, floor(&w).drum_amp, floor(&w).drum_phase), (0, 75, 27));
        update(&mut w, f);
        assert_eq!((floor(&w).drum_height, floor(&w).drum_amp), (75, 70));
        let col = floor(&w).col.as_ref().unwrap();
        assert!(DRUM_COL_VERTICES.iter().all(|&i| col.vertices[i][1] == 75));
        idle(&mut w, 30);
        assert_eq!((floor(&w).drum_height, floor(&w).drum_amp, floor(&w).drum_phase), (0, 0, 0));
    }
}

#[test]
fn the_hands_beat_until_one_is_told_to_attack() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    let from = sfx_len(&w);
    until(&mut w, 40, |w| sst(w, b.head).timer == 28 * 3 + 12);
    assert_eq!(sst(&w, b.right).action, Action::HandDownbeat);
    // The strike, 12 on: the drum's struck.
    until(&mut w, 12, |w| sst(w, b.head).timer == 28 * 3);
    assert_eq!((sst(&w, b.right).action, floor(&w).actor.params), (Action::HandDownbeatEnd, BONGOFLOOR_HIT));
    until(&mut w, 100, |w| sst(w, b.head).timer == 1);
    // The right's at 84, 56 and 28; the prayer at 84 and 28.
    assert_eq!((sfx_count(&w, from, NA_SE_EN_SHADEST_TAIKO_HIGH), sfx_count(&w, from, NA_SE_EN_SHADEST_PRAY)), (3, 2));
    assert!(sfx_count(&w, from, NA_SE_EN_SHADEST_TAIKO_LOW) >= 8);
    // At 0, Link hanging or dead, 28 more.
    w.place_player(Vec3::new(-50.0, -60.0, 560.0), 0);
    update(&mut w, b.head);
    assert_eq!((sst(&w, b.head).action, sst(&w, b.head).timer), (Action::HeadNeutral, 28));
    // Else one of the hands' ready.
    sst_mut(&mut w, b.head).timer = 1;
    w.place_player(RIM, 0);
    update(&mut w, b.head);
    assert_eq!(sst(&w, b.head).action, Action::HeadWait);
    assert!(sst(&w, b.left).ready != sst(&w, b.right).ready);
    // Which attacks at the end of its beat; the other waits.
    let attacks = |s: HandState| matches!(s, HandState::Slam | HandState::Sweep | HandState::Punch | HandState::Clap | HandState::Grab);
    until(&mut w, 40, |w| [b.left, b.right].iter().any(|&h| attacks(sst(w, h).hand_state)));
}

#[test]
fn a_slam_spreads_a_shock_wave() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    let x = sst_mut(&mut w, b.right);
    x.hand_setup_ready_slam();
    // (The arena works the distance out, not `update`.)
    (x.actor.world_pos, x.actor.xz_dist_to_player) = (Vec3::new(-50.0, 290.0, 500.0), 60.0);
    // Over Link: 20 frames, then down.
    update(&mut w, b.right);
    assert_eq!((sst(&w, b.right).timer, sst(&w, b.right).actor.world_pos.y), (20, 300.0));
    for _ in 0..20 {
        update(&mut w, b.right);
    }
    let x = sst(&w, b.right);
    assert_eq!((x.action, x.collider_jnt_sph.elements[3].info.at_dmg_info.damage), (Action::HandSlam, 0x20));
    assert!(x.collider_jnt_sph.base.at_flags & cc::AT_ON != 0);
    let from = sfx_len(&w);
    for _ in 0..40 {
        if sst(&w, b.right).ready {
            break;
        }
        update(&mut w, b.right);
    }
    // Landed: the rings of 18, 20 and 22 frames (one gone), 120, 70 and 20 wide, grown by 20 + i.
    let x = sst(&w, b.right);
    assert_eq!((x.effect_mode, x.actor.world_pos.y), (EffectMode::Shockwave, x.actor.floor_height));
    assert_eq!([0, 1, 2].map(|i| (x.effects[i].mov, x.effects[i].scale)), [(17, 140), (19, 91), (21, 42)]);
    assert_eq!((sfx_count(&w, from, NA_SE_EN_SHADEST_TAIKO_LOW), sfx_count(&w, from, NA_SE_EN_SHADEST_HAND_WAVE)), (1, 1));
    assert_eq!(named(&drawn(&w, b.right).1, BAKE_SHOCKWAVE), 3);
    // Its collider, 0x10, as wide as the first ring; off with 5 of its frames left.
    assert!(x.collider_cylinder.base.at_flags & cc::AT_ON != 0 && x.collider_cylinder.info.at_dmg_info.damage == 0x10);
    sst_mut(&mut w, b.right).actor.xz_dist_to_player = 1000.0;
    update(&mut w, b.right);
    assert_eq!(sst(&w, b.right).collider_cylinder.dim.radius, (140.0 * 0.01 * 85.0) as i16);
    for _ in 0..13 {
        update(&mut w, b.right);
    }
    assert!(sst(&w, b.right).collider_cylinder.base.at_flags & cc::AT_ON == 0);
}

#[test]
fn a_sweep_passes_over_a_crouched_link_and_a_punch_ends_at_the_wall() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    // The left hand's sweep, vParity -1: from a quarter turn's half to one side, to the other.
    let x = sst_mut(&mut w, b.left);
    x.hand_set_damage(0x10);
    let home = x.actor.home_rot.y;
    (x.action, x.hand_state, x.radius, x.ready) = (Action::HandSweep, HandState::Sweep, 700.0, false);
    (x.target_yaw, x.actor.shape_rot.y, x.hand_max_speed, x.hand_ang_speed) = (home + 0x2000, home - 0x2000, 0x300, 0);
    w.actors.downcast_mut::<Player>(w.player.unwrap()).unwrap().cylinder.dim.height = 30;
    update(&mut w, b.left);
    let base = &sst(&w, b.left).collider_jnt_sph.base;
    assert!(base.at_flags & cc::AT_ON == 0 && base.oc_flags1 & cc::OC1_NO_PUSH != 0);
    w.actors.downcast_mut::<Player>(w.player.unwrap()).unwrap().cylinder.dim.height = 60;
    update(&mut w, b.left);
    let base = &sst(&w, b.left).collider_jnt_sph.base;
    assert!(base.at_flags & cc::AT_ON != 0 && base.oc_flags1 & cc::OC1_NO_PUSH == 0);
    // Its hit: once.
    sst_mut(&mut w, b.left).collider_jnt_sph.base.at_flags |= cc::AT_HIT;
    update(&mut w, b.left);
    assert!(sst(&w, b.left).ready && sst(&w, b.left).collider_jnt_sph.base.at_flags & cc::AT_ON == 0);

    // The right hand's punch from its place, across the room: 80 up, hard, 1.25 times faster a
    // frame; home once at the wall.
    let x = sst_mut(&mut w, b.right);
    x.hand_setup_ready_punch();
    let from = x.actor.world_pos;
    until(&mut w, 60, |w| sst(w, b.right).action == Action::HandPunch);
    assert_eq!(sst(&w, b.right).collider_jnt_sph.base.col_type, cc::COL_MATERIAL_HARD);
    until(&mut w, 120, |w| sst(w, b.right).action != Action::HandPunch);
    let x = sst(&w, b.right);
    assert_eq!((x.action, x.collider_jnt_sph.base.col_type), (Action::HandRetreat, cc::COL_MATERIAL_HIT0));
    assert!((x.actor.world_pos - from).length() > 400.0, "{}", x.actor.world_pos);
    // And there, 8 frames down in an arc.
    until(&mut w, 150, |w| sst(w, b.right).action == Action::HandWait);
}

#[test]
fn a_grab_crushes_or_swings_link() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    // Out of the intro's cutscene mode (PLAYER_CSACTION_7, till he stands), in which he can't be
    // held.
    until(&mut w, 60, |w| player(w).cs_mode == 0);
    // Caught: AT_HIT in HandGrab.
    let x = sst_mut(&mut w, b.right);
    x.hand_set_damage(0x20);
    x.collider_jnt_sph.base.at_flags |= cc::AT_HIT;
    (x.action, x.hand_state, x.timer, x.actor.speed_xz) = (Action::HandGrab, HandState::Grab, 20, 0.5);
    x.actor.world_pos = Vec3::new(-50.0, 95.0, 0.0);
    update(&mut w, b.right);
    assert!(player(&w).state2 & STATE2_7 != 0 && player(&w).actor.parent == Some(b.right));
    let x = sst(&w, b.right);
    assert_eq!((x.timer, x.collider_jnt_sph.base.oc_flags1 & cc::OC1_ON, player(&w).actor.world_pos), (5, 0, x.actor.world_pos));
    // Crushed: half a heart each 20 frames.
    sst_mut(&mut w, b.right).hand_setup_crush();
    let health = w.save.health;
    for _ in 0..19 {
        update(&mut w, b.right);
    }
    assert_eq!(w.save.health, health);
    update(&mut w, b.right);
    idle(&mut w, 1);
    assert_eq!(w.save.health, health - 8);
    // Swung: three times and thrown, forward at 15.
    sst_mut(&mut w, b.right).hand_setup_swing();
    let mut n = 0;
    while player(&w).state2 & STATE2_7 != 0 && n < 400 {
        update(&mut w, b.right);
        n += 1;
        if player(&w).actor.parent.is_none() {
            break;
        }
    }
    assert_eq!((sst(&w, b.right).timer, player(&w).actor.parent, player(&w).action_var2), (4, None, 100));
    assert!(sst(&w, b.left).collider_jnt_sph.base.oc_flags1 & cc::OC1_ON != 0);
}

#[test]
fn a_clap_that_misses_leaves_an_item() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(Vec3::new(-50.0, 0.0, 0.0), 0);
    let had = items(&w);
    for h in [b.left, b.right] {
        let x = sst_mut(&mut w, h);
        x.hand_setup_wait();
    }
    // Both at once, from the right hand's choice.
    let mut hand = w.actors.take(b.right).unwrap();
    w.cur_actor = Some(b.right);
    hand.as_any_mut().downcast_mut::<BossSst>().unwrap().hand_setup_ready_clap(&mut w);
    w.cur_actor = None;
    w.actors.put_back(b.right, hand);
    assert_eq!([b.left, b.right].map(|h| (sst(&w, h).action, sst(&w, h).hand_state)), [(Action::HandReadyClap, HandState::Clap); 2]);
    until(&mut w, 100, |w| sst(w, b.right).action == Action::HandClap && sst(w, b.left).action == Action::HandClap);
    // Out of their reach.
    let from = sfx_len(&w);
    for _ in 0..80 {
        if sst(&w, b.left).action != Action::HandClap && sst(&w, b.right).action != Action::HandClap {
            break;
        }
        w.place_player(RIM, 0);
        idle(&mut w, 1);
    }
    // The left's sound, one item from the first to be done.
    assert_eq!((sfx_count(&w, from, NA_SE_EN_SHADEST_CLAP), items(&w), st(&mut w).drop_flag), (1, had + 1, false));
}

#[test]
fn a_hand_hit_reels_shakes_and_slams() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    let had = items(&w);
    let from = sfx_len(&w);
    // Hard, nothing; then an arrow.
    sst_mut(&mut w, b.left).hand_set_invulnerable(true);
    strike(&mut w, b.left, 2, 0);
    assert_ne!(sst(&w, b.left).hand_state, HandState::Damaged);
    sst_mut(&mut w, b.left).hand_set_invulnerable(false);
    strike(&mut w, b.left, 2, 0);
    let x = sst(&w, b.left);
    assert_eq!((x.action, x.hand_state, x.collider_jnt_sph.base.ac_flags & cc::AC_ON), (Action::HandReel, HandState::Damaged, 0));
    assert_eq!((items(&w), sfx_count(&w, from, NA_SE_EN_SHADEST_DAMAGE_HAND)), (had + 1, 1));
    assert_eq!(sst(&w, b.head).action, Action::HeadDamagedHand);
    // One already counted in strike's own update.
    assert_eq!(until(&mut w, 60, |w| sst(w, b.left).action == Action::HandReadyShake), 35);
    until(&mut w, 60, |w| sst(w, b.left).action == Action::HandShake);
    let x = sst(&w, b.left);
    // Over its place, hung by the wrist (vParity -1).
    assert_eq!((x.timer, x.actor.shape_rot.x, x.hand_y_rot_mod, x.hand_z_pos_mod), (200, 0x4000, 0x2000, -0x5DC));
    // The head's back to the beat when the left's alone; and 200 on it slams, able to be hit again.
    sst_mut(&mut w, b.left).timer = 1;
    update(&mut w, b.left);
    assert_eq!((sst(&w, b.left).action, sst(&w, b.left).hand_state), (Action::HandSlam, HandState::Slam));
}

#[test]
fn both_hands_hurt_the_head_charges() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    strike(&mut w, b.left, 2, 0);
    strike(&mut w, b.right, 2, 0);
    // Both: the eye opens, and it's there to be hit.
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadReadyCharge);
    assert!(sst(&w, b.head).collider_cylinder.base.ac_flags & cc::AC_ON != 0);
    // Not seen without the lens: no lock-on.
    assert!(sst(&w, b.head).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED == 0);
    until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadCharge);
    for h in [b.left, b.right] {
        let x = sst(&w, h);
        assert_eq!((x.action, x.collider_jnt_sph.elements[0].info.at_dmg_info.damage), (Action::HandReadyCharge, 0x20));
    }
    let at = sst(&w, b.head).actor.world_pos;
    // From 650 on one side to 650 on the other: 180 down till it's within 60 of there, then up
    // again by 3 times what's left.
    until(&mut w, 200, |w| sst(w, b.head).radius > 0.0);
    assert_eq!(sst(&w, b.head).actor.world_pos.y, -180.0);
    until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadEndCharge);
    let x = sst(&w, b.head);
    let d = x.actor.world_pos - at;
    assert!(d.x.hypot(d.z) > 1200.0 && x.actor.world_pos.y > -180.0, "{at} {}", x.actor.world_pos);
    assert!(x.collider_cylinder.base.ac_flags & cc::AC_ON == 0 && near(x.radius, -650.0));
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadNeutral);
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).hand_state), [HandState::Retreat; 2]);
}

#[test]
fn a_frozen_hand_is_freed_by_the_other() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    w.place_player(RIM, 0);
    let from = sfx_len(&w);
    strike(&mut w, b.right, 4, REACTION_ICE);
    let x = sst(&w, b.right);
    assert_eq!((x.action, x.hand_state, x.effect_mode, x.effects[0].mov), (Action::HandFrozen, HandState::Frozen, EffectMode::Ice, 1));
    assert_eq!((sst(&w, b.left).hand_state, sst(&w, b.left).collider_jnt_sph.base.col_type), (HandState::BreakIce, cc::COL_MATERIAL_HARD));
    // A crystal each odd timer from 33 to 1: 17 more.
    until(&mut w, 40, |w| sst(w, b.right).timer == 0);
    assert!(sst(&w, b.right).effects.iter().all(|e| e.mov == 1));
    assert_eq!(named(&drawn(&w, b.right).1, BAKE_ICE), 18);
    // Five blows of the other's fist: four with the crack's sound.
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadFrozenHand);
    until(&mut w, 400, |w| sst(w, b.right).hand_state != HandState::Frozen);
    assert_eq!(sfx_count(&w, from, oot_actors::bg_ice::NA_SE_EV_ICE_BROKEN), 4);
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).hand_state), [HandState::Retreat; 2]);
    // The crystals fly, and the head shuts its eye.
    assert_eq!(sst(&w, b.right).effects[0].status, 1);
    until(&mut w, 2, |w| sst(w, b.head).action == Action::HeadUnfreezeHand);
    until(&mut w, 60, |w| sst(w, b.right).effect_mode == EffectMode::Null);
}

#[test]
fn hit_in_the_eye_it_falls_and_is_hurt_for_50_frames() {
    let Some(a) = assets() else { return };
    let (mut w, b) = down(&a);
    let x = sst(&w, b.head);
    assert!(!x.vanished() && x.timer == 50 && x.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0);
    // The eye to the sword and the stick; its sphere to the hookshot, the head's own off.
    assert_eq!(x.collider_cylinder.info.ac_dmg_info.dmg_flags, cc::DMG_SWORD | cc::DMG_DEKU_STICK);
    let on = |i: usize| x.collider_jnt_sph.elements[i].info.ac_elem_flags & (cc::ACELEM_ON | cc::ACELEM_HOOKABLE);
    assert_eq!((on(10), on(0)), (cc::ACELEM_ON | cc::ACELEM_HOOKABLE, 0));
    // sHands[]'s ice went with the hit.
    assert_eq!(sst(&w, b.right).effects[0].status, 1);
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).action), [Action::HandStunned; 2]);
    // The Longshot's holding on: two more a frame, to 50.
    sst_mut(&mut w, b.head).timer = 47;
    sst_mut(&mut w, b.head).actor.flags |= ACTOR_FLAG_HOOKSHOT_ATTACHED;
    update(&mut w, b.head);
    update(&mut w, b.head);
    assert_eq!(sst(&w, b.head).timer, 50);
    sst_mut(&mut w, b.head).actor.flags &= !ACTOR_FLAG_HOOKSHOT_ATTACHED;
    // Struck: 36 to 32, the time running on.
    strike_eye(&mut w, b.head, 4);
    let x = sst(&w, b.head);
    assert_eq!((x.action, x.actor.col_chk_info.health, x.timer), (Action::HeadDamage, 32, 49));
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).action), [Action::HandDamage; 2]);
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadVulnerable);
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadRecover);
    assert!(sst(&w, b.head).vanished());
    until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadNeutral);
    let x = sst(&w, b.head);
    assert_eq!((x.radius, x.actor.world_pos.y), (-650.0, 0.0));
}

#[test]
fn the_last_hit_ends_it_with_the_warp_and_the_heart() {
    let Some(a) = assets() else { return };
    let (mut w, b) = down(&a);
    sst_mut(&mut w, b.head).actor.col_chk_info.health = 4;
    strike_eye(&mut w, b.head, 4);
    assert_eq!(sst(&w, b.head).action, Action::HeadDeath);
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    // 60 (one in the hit's own update), with the finishing blow's freeze (freezeFlashTimer 5: the
    // frames it's read as 4 to 1); 160 of thrashing, 160 darkening.
    assert_eq!(until(&mut w, 100, |w| sst(w, b.head).action == Action::HeadThrash), 59 + 4);
    assert_eq!([b.left, b.right].map(|h| sst(&w, h).hand_state), [HandState::Death; 2]);
    assert_eq!(until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadDarken), 160);
    idle(&mut w, 80);
    // Black, then its static.
    assert_eq!((st(&mut w).body_static, st(&mut w).body_color), (true, [0, 0, 0, 255]));
    assert_eq!(named(&drawn(&w, b.head).0, &body_bake(BONGO_HEAD, true)), 1);
    idle(&mut w, 40);
    // 40 to go: 40 of blue, 5 of the others.
    assert_eq!((st(&mut w).body_color, st(&mut w).static_color), ([5, 5, 40, 255], [5, 5, 5, 255]));
    assert_eq!(until(&mut w, 200, |w| sst(w, b.head).action == Action::HeadFall), 40);
    until(&mut w, 60, |w| sst(w, b.head).action == Action::HeadMelt);
    assert_eq!(sst(&w, b.head).effect_mode, EffectMode::Shadow);
    assert_eq!(until(&mut w, 100, |w| sst(w, b.head).action == Action::HeadFinish), 80);
    assert!(seq_queued(&w, start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR)));
    let (opa, xlu) = drawn(&w, b.head);
    assert_eq!((opa.len(), named(&xlu, BAKE_SHADOW)), (0, 3));
    let yaw = sst(&w, b.head).actor.shape_rot.y;
    assert!(warps(&w).is_empty() && !w.flags.get_clear(1));
    // At 40 the shadow's alpha 254 goes by 2 a frame, the first in that frame's own update: 127,
    // and seen the frame after.
    assert_eq!(until(&mut w, 400, |w| !warps(w).is_empty()), 40 + 127);
    assert_eq!(warps(&w), [Vec3::new(-50.0, 0.0, 0.0)]);
    let heart = hearts(&w)[0];
    assert!((heart - Vec3::new(-50.0 + 200.0 * eng_math::sin_s(yaw), 0.0, 200.0 * eng_math::cos_s(yaw))).length() < 0.01);
    // At -171 (the warp came at 40 - 167 = -127) they're gone and the room's cleared.
    assert_eq!(until(&mut w, 100, |w| w.flags.get_clear(1)), 171 - 127);
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
    idle(&mut w, 1);
    assert!(find::<BossSst>(&w, |_| true).is_empty());
}

#[test]
fn only_the_lens_shows_the_head() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    let head = body_bake(BONGO_HEAD, false);
    idle(&mut w, 1);
    // Off: its limbs' lists are NULL, but placed.
    let x = sst(&w, b.head);
    assert!(x.vanished() && x.actor.flags & ACTOR_FLAG_REACT_TO_LENS == 0);
    let (opa, xlu) = drawn(&w, b.head);
    assert_eq!((named(&opa, &head), named(&xlu, &head)), (0, 0));
    assert!((x.actor.focus_pos - x.actor.world_pos).length() > 50.0);
    let c = x.collider_cylinder.dim.pos.map(f32::from);
    assert!((Vec3::from(c) - x.actor.focus_pos).length() < 25.0, "{c:?} {}", x.actor.focus_pos);
    // On: the flag, for Actor_DrawAll, and translucent in white.
    w.actors.lens_active = true;
    update(&mut w, b.head);
    assert!(sst(&w, b.head).actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0);
    let (opa, xlu) = drawn(&w, b.head);
    assert_eq!((named(&opa, &head), named(&xlu, &head)), (0, 1));
    assert!(xlu[0].params.segments.as_ref().unwrap().prim.contains(&Some([255; 4])));
    // Not with a colour filter on.
    sst_mut(&mut w, b.head).actor.color_filter_timer = 5;
    update(&mut w, b.head);
    assert!(sst(&w, b.head).actor.flags & ACTOR_FLAG_REACT_TO_LENS == 0);
}

#[test]
fn a_fast_hand_leaves_trails() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a);
    let trail = trail_bake(BONGO_RIGHT_HAND);
    assert_eq!(named(&drawn(&w, b.right).1, &trail), 0);
    let x = sst_mut(&mut w, b.right);
    // 40 a frame along z: seven places, the newest at index 6 (trailIndex 0 next).
    for (i, t) in x.hand_trails.iter_mut().enumerate() {
        *t = HandTrail { pos: Vec3::new(0.0, 0.0, 40.0 * i as f32), rot: [0; 3], z_pos_mod: -3500.0, y_rot_mod: 0 };
    }
    (x.trail_index, x.trail_count) = (0, 7);
    let (opa, xlu) = drawn(&w, b.right);
    assert_eq!((named(&opa, &body_bake(BONGO_RIGHT_HAND, false)), named(&xlu, &trail)), (1, 3));
    // (0 + 4) % 7 = 4, then two older each: 2, 0; darker.
    let seen: Vec<_> = xlu.iter().filter(|c| c.mesh.name == keys::bake(&trail)).map(|c| (c.transform.w_axis.z, c.params.segments.as_ref().unwrap().prim[0x0A].unwrap())).collect();
    assert_eq!(seen, [(160.0, [50, 0, 110, 160]), (80.0, [40, 0, 90, 130]), (0.0, [30, 0, 70, 100])]);
    // Three frames: one of them. Still: none.
    sst_mut(&mut w, b.right).trail_count = 3;
    assert_eq!(named(&drawn(&w, b.right).1, &trail), 1);
    sst_mut(&mut w, b.right).hand_trails = [HandTrail::default(); 7];
    assert_eq!(named(&drawn(&w, b.right).1, &trail), 0);
}

#[test]
fn the_meshes_and_the_rooms_draw_config_are_whole() {
    let Ok(pack) = oot_game::pack::GamePack::open_default() else { return };
    for m in oot_actors::boss_sst::bakes().into_iter().chain(oot_actors::bg_sst_floor::bakes()) {
        let d: eng_gfx::DrawList = pack.assets.get(&keys::bake(&m.name)).unwrap_or_else(|e| panic!("{}: {e:#}", m.name));
        assert!(!d.batches.is_empty() && d.stats.unresolved_addresses.is_empty(), "{}", m.name);
    }
    // Scene_DrawConfigShadowTempleAndWell: segment 8 in the OPA buffer in Bongo Bongo's room
    // (0x18), in the XLU one in the temple (0x07); 2 a frame along x, over 128.
    let at = |scene_id: u16, f: u32| segment_values("SDC_SHADOW_TEMPLE_AND_WELL", &mut DrawConfigState { gameplay_frames: f, scene_id, ..Default::default() }).expect("ported");
    let none = eng_gfx::SegmentValues::default();
    let ([opa, xlu], [t_opa, t_xlu]) = (at(0x18, 3), at(0x07, 3));
    assert!(opa != none && xlu == none && t_opa == none && t_xlu == opa);
    assert!(at(0x18, 4)[0] != opa && at(0x18, 67)[0] == opa);
}
