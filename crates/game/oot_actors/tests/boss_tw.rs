//! The Spirit Temple's boss against the C: Koume, Kotake and the merged Twinrova (`z_boss_tw.c`), in
//! their room (SCENE_SPIRIT_TEMPLE_BOSS, room 3) with `shadow-medallion`. No fight is scripted: each
//! case sets a state, puts Link where the case needs him and runs a few frames; the intro, the merge
//! and the death, cutscenes, run whole.
//!
//! Expected values are worked out from the C in the comments. Every timer of the witches' is counted
//! down before it's read (set to n, it's 0 at the nth update), a blast's after.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::{BTN_R, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use oot_actors::boss_goma::ACTOR_ITEM_B_HEART;
use oot_actors::boss_tw::*;
use oot_actors::boss_tw_effects::*;
use oot_actors::door_warp1::{DoorWarp1, WARP_DUNGEON_ADULT};
use oot_actors::player::{Player, STATE1_29, STATE2_15};
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, NA_BGM_KOTAKE_KOUME, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check as cc;
use oot_game::item::{EQUIP_TYPE_SHIELD, EQUIP_VALUE_SHIELD_HYLIAN, EQUIP_VALUE_SHIELD_MIRROR};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// The platform's middle.
const MIDDLE: Vec3 = Vec3::new(0.0, 240.0, 0.0);
/// Facing +x, where `duel` has the sister who shoots.
const TO_HER: i16 = 0x4000;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle_with(w: &mut PlayState, n: usize, pad: PadState) {
    for _ in 0..n {
        w.tick_with(scripted_input(pad, pad));
    }
}

fn idle(w: &mut PlayState, n: usize) {
    idle_with(w, n, PadState::default());
}

/// Twinrova's room as an adult, the sounds logged; `change` to the save first.
fn enter(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_SPIRIT_TEMPLE_BOSS_2").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    // The boss is there from the second frame, as its object's come, and updates from the third.
    idle(&mut w, 3);
    assert_eq!(w.room_ctx.cur.num, 3);
    w
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

fn of(w: &PlayState, params: i16) -> Vec<ActorHandle> {
    find::<BossTw>(w, |t| t.actor.params == params)
}

/// The three.
#[derive(Clone, Copy)]
struct Boss {
    kotake: ActorHandle,
    koume: ActorHandle,
    twinrova: ActorHandle,
}

fn boss(w: &PlayState) -> Boss {
    Boss { kotake: of(w, TW_KOTAKE)[0], koume: of(w, TW_KOUME)[0], twinrova: of(w, TW_TWINROVA)[0] }
}

#[track_caller]
fn tw(w: &PlayState, h: ActorHandle) -> &BossTw {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn tw_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossTw {
    w.actors.downcast_mut(h).unwrap()
}

/// `h`'s update alone, as the arena runs it.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// The frames until `f` (fails after `max`), `pad` held.
#[track_caller]
fn until_with(w: &mut PlayState, max: usize, pad: PadState, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..=max {
        if f(w) {
            return n;
        }
        idle_with(w, 1, pad);
    }
    panic!("not after {max} frames");
}

#[track_caller]
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    until_with(w, max, PadState::default(), f)
}

/// A second try, the fight on.
fn fight(a: &Arc<GameAssets>, shield: u16) -> (PlayState, Boss) {
    let w = enter(a, |s| {
        // The preset's six hearts are soon burnt.
        (s.health_capacity, s.health) = (0x140, 0x140);
        s.set_event_chk_inf(EVENTCHKINF_BEGAN_TWINROVA_BATTLE);
        s.equip_from_pause_menu(EQUIP_TYPE_SHIELD, shield);
    });
    let b = boss(&w);
    (w, b)
}

/// `shooter` on the pillar at +x about to charge, the other held still on the one at -z, Link in the
/// middle facing her.
fn duel(w: &mut PlayState, shooter: ActorHandle) {
    let other = tw(w, shooter).actor.parent.unwrap();
    let o = tw_mut(w, other);
    (o.action, o.actor.world_pos) = (Action::CSWait, Vec3::new(0.0, 400.0, -600.0));
    let s = tw_mut(w, shooter);
    (s.action, s.timers[0], s.work[CAN_SHOOT]) = (Action::TurnToPlayer, 1, 1);
    s.actor.world_pos = Vec3::new(600.0, 400.0, 0.0);
    s.actor.speed_xz = 0.0;
    s.actor.shape_rot.y = -0x4000;
    w.place_player(MIDDLE, TO_HER);
}

/// The two merged, Twinrova by the pillar at +x, Link in the middle.
fn merged(a: &Arc<GameAssets>, shield: u16) -> (PlayState, Boss) {
    let (mut w, b) = fight(a, shield);
    for h in [b.kotake, b.koume] {
        let s = tw_mut(&mut w, h);
        (s.action, s.visible, s.actor.world_pos.y) = (Action::Wait, false, -2000.0);
    }
    let t = tw_mut(&mut w, b.twinrova);
    (t.action, t.timers[1], t.visible) = (Action::TwinrovaDoneBlastShoot, 1000, true);
    t.actor.scale = Vec3::splat(0.007);
    t.actor.world_pos = TWINROVA_PILLAR_POS[0];
    t.target_pos = TWINROVA_PILLAR_POS[0];
    w.place_player(MIDDLE, TO_HER);
    idle(&mut w, 1);
    (w, b)
}

fn hit_elem(w: &PlayState, dmg_flags: u32) -> Option<cc::HitElem> {
    Some(cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    })
}

/// `h` struck as the collision check leaves it, and its update.
fn strike(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let e = hit_elem(w, dmg_flags);
    let x = tw_mut(w, h);
    x.collider.base.ac_flags |= cc::AC_HIT;
    x.collider.info.ac_hit_elem = e;
    update(w, h);
}

/// One of the merged Twinrova's blasts, at `pos`.
fn blast(w: &mut PlayState, params: i16, pos: Vec3) -> ActorHandle {
    let h = w.actor_spawn(ACTOR_BOSS_TW, pos, [0; 3], params).unwrap();
    tw_mut(w, h).blast_type = (params == TW_FIRE_BLAST) as i16;
    h
}

/// A blast straight down on Link, landing as the ground's own; Link then `away`. The ground's.
fn land(w: &mut PlayState, params: i16, away: Vec3) -> ActorHandle {
    w.place_player(MIDDLE, TO_HER);
    let h = blast(w, params, MIDDLE + Vec3::new(0.0, 65.0, 0.0));
    // speed 20, 30 a frame (Actor_UpdatePos): at y 275, 245 and 215, where get_floor_y has the
    // platform's top.
    for _ in 0..3 {
        assert_eq!(tw(w, h).cs_state1 & 2, 0);
        update(w, h);
    }
    assert_eq!((tw(w, h).cs_state1, tw(w, h).timers[0]), (2, 19));
    assert!(tw(w, h).ground_blast_pos.distance(MIDDLE) < 0.1);
    w.actors.actor_mut(h).unwrap().killed = true;
    w.place_player(away, 0);
    of(w, params + 1)[0]
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

fn effects(w: &mut PlayState, ty: i16) -> usize {
    st(w).effects.iter().filter(|e| e.ty == ty).count()
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_count(w: &PlayState, from: usize, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().filter(|&&(_, s, _)| s == id).count()
}

fn bgm_queued(w: &PlayState, id: u16) -> bool {
    let cmd = start_seq(SEQ_PLAYER_BGM_MAIN, 0, id);
    w.audio.log.as_ref().unwrap().seq_cmds.iter().any(|&(_, c)| c == cmd)
}

fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<DrawCmd>, Vec<DrawCmd>) {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa, out.xlu)
}

fn named(v: &[DrawCmd], bake: &str) -> usize {
    v.iter().filter(|c| c.mesh.name == keys::bake(&format!("Boss_Tw/{bake}"))).count()
}

fn rewards(w: &PlayState) -> (Vec<Vec3>, Vec<Vec3>) {
    let home = |h: ActorHandle| w.actors.actor(h).unwrap().home_pos;
    let hearts = w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|x| x.id == ACTOR_ITEM_B_HEART)).map(home).collect();
    (find::<DoorWarp1>(w, |d| d.actor.params == WARP_DUNGEON_ADULT).into_iter().map(home).collect(), hearts)
}

/// `Actor_SpawnAsChild(ACTOR_DOOR_WARP1, 600, 230, 0)`, `Actor_Spawn(ACTOR_ITEM_B_HEART, -600, 230, 0)`.
fn on_the_pillars() -> (Vec<Vec3>, Vec<Vec3>) {
    (vec![Vec3::new(600.0, 230.0, 0.0)], vec![Vec3::new(-600.0, 230.0, 0.0)])
}

#[test]
fn a_cleared_room_has_the_warp_and_the_heart_container() {
    let Some(a) = assets() else { return };
    // SCENE_SPIRIT_TEMPLE_BOSS 0x17, room 3.
    let w = enter(&a, |s| s.scene_flags[0x17].clear |= 1 << 3);
    assert!(find::<BossTw>(&w, |_| true).is_empty());
    assert_eq!(rewards(&w), on_the_pillars());
}

#[test]
fn the_floor_is_the_platform_the_pillars_or_the_ground() {
    // BossTw_GetFloorY.
    for (p, y) in [
        ([0.0, 239.0, 0.0], 240.0),
        ([349.0, 201.0, -349.0], 240.0),
        // Its side.
        ([0.0, 200.0, 0.0], 35.0),
        ([0.0, 241.0, 0.0], -100.0),
        // The four pillars', 110 about.
        ([600.0, 229.0, 0.0], 230.0),
        ([0.0, 229.0, -600.0], 230.0),
        ([-600.0, 100.0, 109.0], 35.0),
        ([600.0, 229.0, 111.0], -100.0),
        // The ground, then the walls: 1140 along the axes, 920 across the corners.
        ([500.0, -21.0, 500.0], 0.0),
        ([500.0, -20.0, 500.0], -100.0),
        ([1141.0, 100.0, 0.0], 35.0),
        ([651.0, 100.0, 651.0], 35.0),
        ([650.0, 100.0, 650.0], -100.0),
    ] {
        assert_eq!(get_floor_y(Vec3::from(p)), y, "{p:?}");
    }
}

#[test]
fn the_intro_runs_whole() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| ());
    let b = boss(&w);
    // Placed as -1, she's TW_TWINROVA from there; the sisters unseen below, each the other's parent.
    assert_eq!((tw(&w, b.twinrova).action, tw(&w, b.twinrova).visible, tw(&w, b.twinrova).actor.col_chk_info.health), (Action::TwinrovaIntroCS, false, 24));
    assert_eq!([b.kotake, b.koume].map(|h| (tw(&w, h).action, tw(&w, h).actor.world_pos.y)), [(Action::CSWait, -2000.0); 2]);
    assert_eq!([b.kotake, b.koume].map(|h| tw(&w, h).actor.parent), [Some(b.koume), Some(b.kotake)]);
    let state = |w: &PlayState| tw(w, b.twinrova).cs_state2;
    // Link 151 from the middle: nothing; under 150, it begins, and he's put on it.
    w.place_player(Vec3::new(0.0, 240.0, 151.0), 0);
    idle(&mut w, 3);
    assert_eq!((state(&w), w.active_cam_id), (0, CAM_ID_MAIN));
    w.place_player(Vec3::new(0.0, 240.0, 140.0), 0);
    idle(&mut w, 1);
    assert_eq!(state(&w), 1);
    // Player takes his cutscene's action up at his next update.
    idle(&mut w, 1);
    assert!(w.active_cam_id != CAM_ID_MAIN && player(&w).state1 & STATE1_29 != 0);
    assert_eq!((player(&w).actor.world_pos.x, player(&w).actor.world_pos.z), (0.0, 0.0));
    // The sigils from 180, Koume at 236.
    idle(&mut w, 190 - 1);
    assert_eq!(named(&drawn(&w, b.twinrova).1, "sigil_koume") + named(&drawn(&w, b.twinrova).1, "sigil_kotake") + named(&drawn(&w, b.twinrova).1, "portal_shadow"), 4);
    assert!(bgm_queued(&w, NA_BGM_KOTAKE_KOUME) && tw(&w, b.koume).actor.world_pos.y == -2000.0);
    // Each: over 50 up out of it, over 80 closer, 100 of her change; the plain head till she's flaming.
    idle(&mut w, 236 - 190);
    for (h, state0) in [(b.koume, 2), (b.kotake, 10)] {
        assert_eq!((state(&w), tw(&w, h).actor.world_pos.y >= 80.0, tw(&w, h).unk_5f8), (state0, true, false));
        idle(&mut w, 51);
        assert_eq!(state(&w), state0 + 1);
        idle(&mut w, 81);
        assert_eq!(state(&w), state0 + 2);
        idle(&mut w, 100);
        assert!(tw(&w, h).unk_5f8);
        assert!((tw(&w, h).actor.scale.x - 0.025).abs() < 0.001);
    }
    assert_eq!(state(&w), 20);
    // The name and the music at 120, FlyTo at 200, the end at 260.
    idle(&mut w, 119);
    assert_eq!((w.title_ctx.duration_timer, bgm_queued(&w, NA_BGM_BOSS)), (0, false));
    idle(&mut w, 1);
    assert!(w.title_ctx.duration_timer > 0 && bgm_queued(&w, NA_BGM_BOSS) && w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_TWINROVA_BATTLE));
    assert_eq!(tw(&w, b.koume).action, Action::CSWait);
    idle(&mut w, 80);
    assert_eq!([b.kotake, b.koume].map(|h| tw(&w, h).action), [Action::FlyTo; 2]);
    idle(&mut w, 60);
    assert_eq!((tw(&w, b.twinrova).action, w.active_cam_id), (Action::Wait, CAM_ID_MAIN));
    // PLAYER_CSACTION_7 lets Link go at his next.
    idle(&mut w, 1);
    assert!(player(&w).state1 & STATE1_29 == 0);
}

#[test]
fn a_second_try_has_no_intro() {
    let Some(a) = assets() else { return };
    let (w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    // Each flies to a pillar picked at random; the one it's at already, and it turns to him.
    assert!([b.kotake, b.koume].iter().all(|&h| matches!(tw(&w, h).action, Action::FlyTo | Action::TurnToPlayer)));
    assert_eq!(tw(&w, b.twinrova).action, Action::Wait);
    // From (-600, 400, 0) and (600, 400, 0), at up to 10 a frame.
    for (h, x) in [(b.kotake, -600.0), (b.koume, 600.0)] {
        assert!(tw(&w, h).actor.world_pos.distance(Vec3::new(x, 400.0, 0.0)) < 5.0 && tw(&w, h).visible);
    }
    assert!(bgm_queued(&w, NA_BGM_BOSS));
    assert_eq!(w.title_ctx.duration_timer, 0);
}

#[test]
fn koumes_beam_burns_link_and_she_laughs() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    duel(&mut w, b.koume);
    idle(&mut w, 1);
    assert_eq!((tw(&w, b.koume).action, tw(&w, b.koume).timers[1], tw(&w, b.koume).work[CAN_SHOOT]), (Action::ShootBeam, 70, 0));
    // At 30: the sigil and its eight flames. From 5 her broom's aflame.
    idle(&mut w, 40);
    let (opa, xlu) = drawn(&w, b.koume);
    assert_eq!((named(&xlu, "sigil_koume"), named(&xlu, "fire"), named(&xlu, "hair_koume"), named(&xlu, "beam")), (1, 8, 1, 0));
    assert_eq!((0..3).map(|e| named(&opa, &format!("koume_flying_{e}"))).sum::<usize>(), 1);
    idle(&mut w, 26);
    assert_eq!((tw(&w, b.koume).timers[1], tw(&w, b.koume).scepter_alpha), (4, 255.0));
    // The beam: 40 more a frame, by Link's 150 frames without another.
    let n = until(&mut w, 60, |w| player(w).body_is_burning);
    assert!(n > 620 / 40, "{n}");
    let (opa, xlu) = drawn(&w, b.koume);
    assert_eq!((named(&xlu, "beam"), named(&xlu, "broom_head_koume")), (1, 1));
    assert_eq!((0..3).map(|e| named(&opa, &format!("koume_shooting_{e}"))).sum::<usize>(), 1);
    // Twinrova updates before her or after, by the arena's order.
    assert!((149..=150).contains(&tw(&w, b.twinrova).timers[2]));
    assert_eq!(st(&mut w).env_type, 2);
    until(&mut w, 140, |w| tw(w, b.koume).action == Action::Laugh);
    until(&mut w, 100, |w| tw(w, b.koume).action == Action::FlyTo);
}

#[test]
fn a_beam_on_the_platform_sets_it_on_fire() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    duel(&mut w, b.koume);
    idle(&mut w, 1);
    until(&mut w, 100, |w| tw(w, b.koume).beam_shoot_state == 0);
    // Aimed at where he was, 30 up: from y 400 or so at x 600, on the platform past him.
    let away = Vec3::new(0.0, 240.0, 320.0);
    w.place_player(away, 0);
    until(&mut w, 60, |w| tw(w, b.koume).cs_state1 == 1);
    let at = tw(&w, b.koume).ground_blast_pos;
    assert!(at.y == 240.0 && at.x < 0.0 && at.x > -350.0 && at.z.abs() < 30.0, "{at}");
    let fire = of(&w, TW_FIRE_BLAST_GROUND)[0];
    assert!((99..=100).contains(&tw(&w, fire).timers[0]));
    assert_eq!((st(&mut w).env_type, st(&mut w).ground_blast_type, tw(&w, b.koume).ground_blast_pos2), (4, 1, at));
    idle(&mut w, 1);
    let xlu = drawn(&w, b.koume).1;
    assert_eq!(["fire_pool", "smoke", "big_flame"].map(|n| named(&xlu, n)), [1; 3]);
    // It draws nothing itself. Its radius 4550 times its scale, to 0.04: 182.
    assert_eq!(drawn(&w, fire).1.len(), 0);
    idle(&mut w, 30);
    assert!(!player(&w).body_is_burning);
    w.place_player(at + Vec3::new(100.0, 0.0, 0.0), 0);
    idle(&mut w, 2);
    assert!(player(&w).body_is_burning && tw(&w, b.twinrova).timers[2] >= 98);
    // Then it dies down: the smoke's 255 by 3 a frame.
    w.place_player(away, 0);
    until(&mut w, 70, |w| tw(w, fire).timers[0] == 0);
    assert_eq!(st(&mut w).env_type, 0);
    let n = until(&mut w, 90, |w| w.actors.actor(fire).is_none());
    assert!((85..=87).contains(&n), "{n}");
}

#[test]
fn the_mirror_shield_turns_a_beam_on_the_other_sister() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_MIRROR);
    let shield = PadState { button: BTN_R, ..Default::default() };
    duel(&mut w, b.koume);
    until_with(&mut w, 130, shield, |w| tw(w, b.koume).beam_shoot_state == 1);
    assert_eq!((player(&w).current_shield, player(&w).body_is_burning), (3, false));
    // The turned beam 40 more a frame; Kotake 200 along it.
    for _ in 0..30 {
        let k = tw(&w, b.koume);
        let (yaw, pitch) = (k.beam_reflection_yaw, k.beam_reflection_pitch);
        let at = k.beam_reflection_origin + Vec3::new(yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()) * 200.0;
        tw_mut(&mut w, b.kotake).actor.world_pos = at;
        idle_with(&mut w, 1, shield);
        if tw(&w, b.kotake).action == Action::HitByBeam {
            break;
        }
    }
    assert_eq!(named(&drawn(&w, b.koume).1, "beam"), 2);
    let k = tw(&w, b.kotake);
    assert_eq!((k.action, k.actor.col_chk_info.health), (Action::HitByBeam, 1));
    assert!((52..=53).contains(&k.timers[0]) && k.work[FOG_TIMER] >= 19);
    // Let go, the beam's on him again.
    idle(&mut w, 1);
    assert_eq!((tw(&w, b.koume).beam_shoot_state, tw(&w, b.koume).beam_reflection_dist), (0, 0.0));
    // 53 frames, the end's animation, and away; not hit twice.
    let n = until(&mut w, 120, |w| tw(w, b.kotake).action == Action::FlyTo);
    assert!(n > 53, "{n}");
    assert_eq!(tw(&w, b.kotake).actor.col_chk_info.health, 1);
}

#[test]
fn another_shield_splits_a_beam() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    let shield = PadState { button: BTN_R, ..Default::default() };
    duel(&mut w, b.koume);
    until_with(&mut w, 130, shield, |w| tw(w, b.koume).beam_dist > 100.0 && tw(w, b.koume).timers[0] == 10);
    // Eight flames about the shield, the beam over in 10 frames.
    assert_eq!((effects(&mut w, TWEFF_SHLD_DEFL), st(&mut w).beam_divert_timer, tw(&w, b.koume).beam_shoot_state), (8, 1, 0));
    assert!(!player(&w).body_is_burning);
    // Their 16th frame, some 100 behind him (he faces +x) and over the platform: one ground fire.
    idle_with(&mut w, 18, shield);
    assert_eq!((effects(&mut w, TWEFF_SHLD_DEFL), of(&w, TW_FIRE_BLAST_GROUND).len()), (0, 1));
    let at = tw(&w, b.koume).ground_blast_pos2;
    assert!(at.y == 240.0 && at.x < -50.0, "{at}");
    assert!(tw(&w, b.koume).beam_shoot_state != 1);
}

#[test]
fn four_hits_merge_the_sisters() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    w.place_player(MIDDLE, 0);
    let hits = |w: &mut PlayState, kotake, koume| {
        for (h, n) in [(b.kotake, kotake), (b.koume, koume)] {
            let s = tw_mut(w, h);
            (s.action, s.timers[0], s.actor.col_chk_info.health) = (Action::FlyTo, 100, n);
        }
    };
    hits(&mut w, 2, 1);
    update(&mut w, b.twinrova);
    assert_eq!(tw(&w, b.twinrova).action, Action::Wait);
    // Both of them flying.
    hits(&mut w, 2, 2);
    tw_mut(&mut w, b.koume).action = Action::Laugh;
    update(&mut w, b.twinrova);
    assert_eq!(tw(&w, b.twinrova).action, Action::Wait);
    hits(&mut w, 1, 3);
    update(&mut w, b.twinrova);
    assert_eq!([b.kotake, b.koume, b.twinrova].map(|h| tw(&w, h).action), [Action::MergeCS, Action::MergeCS, Action::TwinrovaMergeCS]);
    // One either side of the middle, 400 up, closing from 600.
    idle(&mut w, 2);
    let (p, q) = (tw(&w, b.koume).actor.world_pos, tw(&w, b.kotake).actor.world_pos);
    assert!(w.active_cam_id != CAM_ID_MAIN && (p + q - Vec3::new(0.0, 800.0, 0.0)).length() < 0.01 && p.y == 400.0);
    until(&mut w, 500, |w| tw(w, b.twinrova).visible);
    assert_eq!([b.kotake, b.koume].map(|h| (tw(&w, h).action, tw(&w, h).visible, tw(&w, h).actor.world_pos.y)), [(Action::Wait, false, -2000.0); 2]);
    // 50, then 90 more: Link's face from timers[3] 19 to 1 of them, the wink at timers[1] 8.
    let n = until(&mut w, 60, |w| tw(w, b.twinrova).timers[2] == 90);
    assert_eq!(n, 49);
    assert_eq!((player(&w).actor.world_pos.x, player(&w).actor.world_pos.z), (0.0, 270.0));
    assert_eq!(until(&mut w, 60, |w| tw(w, b.twinrova).unk_5f9), 50 - 19);
    assert_eq!(until(&mut w, 60, |w| tw(w, b.twinrova).left_eye_tex_idx == 1), 65 - 8 - 31);
    assert_eq!(tw(&w, b.twinrova).eye_tex_idx, 0);
    until(&mut w, 60, |w| tw(w, b.twinrova).action == Action::TwinrovaFly);
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
    let t = tw(&w, b.twinrova);
    assert!((t.actor.scale.x - 0.007).abs() < 1e-6 && t.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0);
    until(&mut w, 120, |w| tw(w, b.twinrova).action == Action::TwinrovaArriveAtTarget);
}

#[test]
fn twinrova_shoots_three_of_a_kind_and_then_the_other() {
    let Some(a) = assets() else { return };
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    (st(&mut w).fixed_blast_type, st(&mut w).fixed_blast_seq) = (0, 2);
    // The third ice; then fire, the count from 1.
    for (health, seq, fire) in [(24, 3, Some(false)), (24, 1, Some(true)), (24, 2, Some(true)), (9, 2, None)] {
        let t = tw_mut(&mut w, b.twinrova);
        (t.action, t.timers[1], t.actor.col_chk_info.health) = (Action::TwinrovaArriveAtTarget, 2, health);
        idle(&mut w, 1);
        assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaChargeBlast);
        until(&mut w, 120, |w| tw(w, b.twinrova).action == Action::TwinrovaShootBlast);
        let kind = st(&mut w).twinrova_blast_type != 0;
        assert_eq!(st(&mut w).fixed_blast_seq, seq);
        // Under 10 health, either.
        assert!(fire.is_none_or(|f| f == kind));
        // Off her scepter at frame 12.
        let params = if kind { TW_FIRE_BLAST } else { TW_ICE_BLAST };
        until(&mut w, 14, |w| !of(w, params).is_empty());
        let h = of(&w, params)[0];
        assert_eq!((tw(&w, h).blast_type, st(&mut w).env_type), (kind as i16, kind as i8 + 1));
        assert_eq!(tw(&w, h).actor.parent, Some(b.twinrova));
        w.actors.actor_mut(h).unwrap().killed = true;
        until(&mut w, 60, |w| tw(w, b.twinrova).action == Action::TwinrovaDoneBlastShoot);
        st(&mut w).env_type = 0;
    }
    // 60 more and she flies, to over 300 from Link; or laughs if he's been hit.
    tw_mut(&mut w, b.twinrova).timers[1] = 1;
    tw_mut(&mut w, b.twinrova).timers[2] = 0;
    w.place_player(Vec3::new(280.0, 240.0, 0.0), 0);
    idle(&mut w, 1);
    assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaFly);
    assert!(tw(&w, b.twinrova).target_pos.x < 500.0 && tw(&w, b.twinrova).target_pos.y > 470.0);
    let t = tw_mut(&mut w, b.twinrova);
    (t.action, t.timers[1], t.timers[2]) = (Action::TwinrovaDoneBlastShoot, 1, 50);
    idle(&mut w, 1);
    assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaLaugh);
}

#[test]
fn the_mirror_shield_takes_in_three_of_a_kind_and_lets_them_go() {
    let Some(a) = assets() else { return };
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_MIRROR);
    let from = Vec3::new(400.0, 380.0, 0.0);
    for n in 1..=3 {
        let h = blast(&mut w, TW_FIRE_BLAST, from);
        update(&mut w, h);
        let t = tw(&w, h);
        // Speed 20: Actor_UpdatePos's 1.5 times.
        assert!(t.cs_state1 == 1 && t.actor.scale.x == 0.03 && (t.actor.world_pos.distance(from) - 30.0).abs() < 0.1);
        assert_eq!(named(&drawn(&w, h).1, "fire"), 10);
        strike(&mut w, h, cc::DMG_SHIELD);
        assert_eq!((st(&mut w).shield_fire_charge, st(&mut w).shield_ice_charge, effects(&mut w, TWEFF_SHLD_HIT)), (n, 0, 8 * n as usize));
        let t = tw(&w, h);
        if n < 3 {
            // 2 * the charge + 8.
            assert_eq!((t.cs_state1, t.timers[0]), (2, 20));
            assert_eq!((st(&mut w).shield_flash_timer, st(&mut w).shield_flash_scroll), (2 * n + 8, -7));
            w.actors.actor_mut(h).unwrap().killed = true;
            continue;
        }
        assert_eq!((t.cs_state1, t.timers[0], st(&mut w).shield_flash_timer), (10, 80, 8));
        // The charge on the shield: its sides, its middle, the flash.
        idle(&mut w, 1);
        let xlu = drawn(&w, b.twinrova).1;
        assert_eq!(["charge_sides_fire", "charge_center_fire", "shield_flash", "charge_center_ice"].map(|n| named(&xlu, n)), [1, 1, 1, 0]);
        // One flame a frame from 50 on, as long as there's room for them.
        st(&mut w).effects.fill(BossTwEffect::NONE);
        while tw(&w, h).timers[0] > 50 {
            update(&mut w, h);
        }
        assert_eq!(effects(&mut w, TWEFF_SHLD_BLST), 0);
        for _ in 0..49 {
            update(&mut w, h);
        }
        assert_eq!((effects(&mut w, TWEFF_SHLD_BLST), st(&mut w).shield_flash_scroll, tw(&w, h).timers[0]), (49, 7, 1));
        update(&mut w, h);
        // At 1 the charge is 4, which only fades.
        assert_eq!((st(&mut w).shield_fire_charge, w.actors.actor(h).unwrap().killed), (4, true));
        for _ in 0..3 {
            idle(&mut w, 10);
        }
        assert_eq!(st(&mut w).shield_fire_charge, 0);
    }
}

#[test]
fn a_blast_of_the_other_kind_or_another_shield_loses_the_charge() {
    let Some(a) = assets() else { return };
    let from = Vec3::new(400.0, 380.0, 0.0);
    for (shield, charge, fire, sfx) in [(EQUIP_VALUE_SHIELD_MIRROR, [2, 0], false, 0), (EQUIP_VALUE_SHIELD_MIRROR, [0, 1], true, 0), (EQUIP_VALUE_SHIELD_HYLIAN, [2, 0], true, 1)] {
        let (mut w, _) = merged(&a, shield);
        [st(&mut w).shield_fire_charge, st(&mut w).shield_ice_charge] = charge;
        let h = blast(&mut w, if fire { TW_FIRE_BLAST } else { TW_ICE_BLAST }, from);
        update(&mut w, h);
        // Anything else leaves it flying.
        strike(&mut w, h, cc::DMG_ARROW_NORMAL);
        assert_eq!(tw(&w, h).cs_state1, 1);
        let from = sfx_len(&w);
        strike(&mut w, h, cc::DMG_SHIELD);
        assert_eq!((st(&mut w).shield_fire_charge, st(&mut w).shield_ice_charge, effects(&mut w, TWEFF_SHLD_DEFL)), (0, 0, 8));
        assert_eq!((tw(&w, h).cs_state1, tw(&w, h).timers[0], sfx_count(&w, from, NA_SE_IT_SHIELD_REFLECT_MG2)), (2, 20, sfx));
    }
}

#[test]
fn the_charge_stuns_twinrova_and_a_sword_hurts_her() {
    let Some(a) = assets() else { return };
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_MIRROR);
    let health = |w: &PlayState| tw(w, b.twinrova).actor.col_chk_info.health;
    // In the air, nothing does.
    strike(&mut w, b.twinrova, cc::DMG_ARROW_NORMAL);
    strike(&mut w, b.twinrova, cc::DMG_SLASH_MASTER);
    assert_eq!((health(&w), tw(&w, b.twinrova).action), (24, Action::TwinrovaDoneBlastShoot));
    // The charge within 60 of her: her next update.
    let pos = tw(&w, b.twinrova).actor.world_pos + Vec3::new(50.0, 0.0, 0.0);
    st(&mut w).effects[0] = BossTwEffect { ty: TWEFF_SHLD_BLST, pos, args: 1, alpha: 255, scale: 0.05, dist: 0.08, ..BossTwEffect::NONE };
    update(&mut w, b.twinrova);
    assert!(tw(&w, b.twinrova).twinrova_stun && st(&mut w).shield_blasting == 1);
    assert_eq!(effects(&mut w, TWEFF_SHLD_BLST), 0);
    update(&mut w, b.twinrova);
    assert_eq!((tw(&w, b.twinrova).action, tw(&w, b.twinrova).timers[0], health(&w)), (Action::TwinrovaStun, 150, 24));
    // Down, her fires out, the hookshot's to pull to; her hair's buns drawn.
    let y = tw(&w, b.twinrova).actor.world_pos.y;
    for _ in 0..60 {
        update(&mut w, b.twinrova);
    }
    let t = tw(&w, b.twinrova);
    assert!(t.actor.world_pos.y < y - 100.0 && t.unk_5f8 && t.actor.flags & ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER != 0 && t.eye_tex_idx == 1);
    let (opa, xlu) = drawn(&w, b.twinrova);
    assert_eq!((named(&opa, "twinrova_stunned_11"), named(&xlu, "jet_15")), (1, 0));
    // The hookshot's nothing, a sword its own, anything else 2 (none of the last 2).
    for (flags, before, after) in [(cc::DMG_HOOKSHOT, 24, 24), (cc::DMG_SLASH_MASTER, 24, 22), (cc::DMG_JUMP_MASTER, 22, 18), (cc::DMG_ARROW_NORMAL, 18, 16), (cc::DMG_ARROW_LIGHT, 2, 2)] {
        let t = tw_mut(&mut w, b.twinrova);
        (t.work[INVINC_TIMER], t.work[FOG_TIMER], t.actor.col_chk_info.health) = (0, 0, before);
        strike(&mut w, b.twinrova, flags);
        let t = tw(&w, b.twinrova);
        assert_eq!((t.actor.col_chk_info.health, t.action), (after, Action::TwinrovaStun), "{flags:x}");
        let hurt = flags != cc::DMG_HOOKSHOT;
        assert_eq!((t.work[INVINC_TIMER], t.work[FOG_TIMER]), if hurt { (20, 10) } else { (0, 0) });
    }
    // Not while she still flashes.
    strike(&mut w, b.twinrova, cc::DMG_SLASH_MASTER);
    assert_eq!(health(&w), 2);
    // At 0 up again, 50 frames.
    tw_mut(&mut w, b.twinrova).timers[0] = 1;
    update(&mut w, b.twinrova);
    assert_eq!((tw(&w, b.twinrova).action, tw(&w, b.twinrova).timers[0]), (Action::TwinrovaGetUp, 50));
    for _ in 0..50 {
        assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaGetUp);
        update(&mut w, b.twinrova);
    }
    assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaFly);
}

#[test]
fn the_ice_on_the_ground_freezes_link_till_fire_melts_it() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    for h in [b.kotake, b.koume] {
        tw_mut(&mut w, h).action = Action::CSWait;
    }
    let away = Vec3::new(0.0, 240.0, 330.0);
    let ice = land(&mut w, TW_ICE_BLAST, away);
    assert_eq!((tw(&w, ice).timers[0], st(&mut w).env_type, st(&mut w).ground_blast_type), (100, 3, 2));
    // Its alpha 50 and 10 a frame: over 200 (it freezes) at the 16th; its radius 4600 times to 0.04.
    w.place_player(MIDDLE + Vec3::new(50.0, 0.0, 0.0), 0);
    idle(&mut w, 15);
    assert_eq!((tw(&w, b.kotake).workf[UNK_F11], st(&mut w).freeze_state), (200.0, 0));
    let xlu = drawn(&w, b.kotake).1;
    assert_eq!(["ice_pool", "ice_shine", "halo_ground"].map(|n| named(&xlu, n)), [1; 3]);
    idle(&mut w, 2);
    assert_eq!(st(&mut w).freeze_state, 2);
    assert!(tw(&w, b.twinrova).timers[2] >= 98);
    idle(&mut w, 1);
    // 70 crystals from his feet up.
    assert_eq!((effects(&mut w, TWEFF_PLYR_FRZ), named(&drawn(&w, b.twinrova).1, "ice_crystal")), (1, 70));
    // The fire lands: the ice ends at once, three times as fast, and his with it (0.012 by 0.0015).
    w.actors.actor_mut(b.twinrova).unwrap().world_pos.y = -2000.0;
    st(&mut w).ground_blast_type = 1;
    idle(&mut w, 1);
    assert_eq!(tw(&w, ice).timers[0], 0);
    idle(&mut w, 10);
    assert_eq!((st(&mut w).freeze_state, effects(&mut w, TWEFF_PLYR_FRZ), player(&w).state2 & STATE2_15), (0, 0, 0));
    // The halo's alpha from under 250, by 3.
    until(&mut w, 84, |w| w.actors.actor(ice).is_none());
}

#[test]
fn link_in_ice_is_held_and_hurt() {
    let Some(a) = assets() else { return };
    let (mut w, _) = merged(&a, EQUIP_VALUE_SHIELD_MIRROR);
    (st(&mut w).freeze_state, st(&mut w).shield_fire_charge, st(&mut w).shield_charge_alpha) = (1, 2, 255.0);
    let (health, pos) = (w.save.health, player(&w).actor.world_pos);
    let from = sfx_len(&w);
    idle(&mut w, 1);
    // The fire on his shield goes out (4).
    assert_eq!((st(&mut w).freeze_state, st(&mut w).shield_fire_charge, sfx_count(&w, from, NA_SE_PL_FREEZE)), (2, 4, 1));
    // 100 frames, 1 every other; free for one now and then, his stick hard over.
    let stick = PadState { stick_y: 127, ..Default::default() };
    idle_with(&mut w, 100, stick);
    assert_eq!(health - w.save.health, 50);
    let held = player(&w).actor.world_pos;
    assert!(held.distance(pos) < 40.0, "{held}");
    // Then 0.012 by 0.0005: 24 more.
    idle(&mut w, 23);
    assert_eq!(st(&mut w).freeze_state, 2);
    idle(&mut w, 3);
    assert_eq!((st(&mut w).freeze_state, effects(&mut w, TWEFF_PLYR_FRZ), health - w.save.health), (0, 0, 50));
    idle_with(&mut w, 10, stick);
    assert!(player(&w).actor.world_pos.distance(held) > 20.0);
}

#[test]
fn a_shot_at_them_sets_them_spinning() {
    let Some(a) = assets() else { return };
    let (mut w, b) = fight(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    w.place_player(MIDDLE, 0);
    idle(&mut w, 1);
    tw_mut(&mut w, b.koume).action = Action::FlyTo;
    let shoot = |w: &mut PlayState, h: ActorHandle, off: i16| {
        let yaw = w.actors.actor(h).unwrap().yaw_towards_player.wrapping_add(-0x8000).wrapping_add(off);
        let p = w.player_mut();
        (p.actor.shape_rot.y, p.unk_A73) = (yaw, 4);
        update(w, h);
    };
    // Facing 0x1000 off her, no.
    shoot(&mut w, b.koume, 0x1000);
    assert_ne!(tw(&w, b.koume).action, Action::Spin);
    shoot(&mut w, b.koume, 0);
    let t = tw(&w, b.koume);
    assert_eq!((t.action, t.timers[0], t.collider.base.col_type, t.collider.dim.radius), (Action::Spin, 20, cc::COL_MATERIAL_METAL, 90));
    w.player_mut().unk_A73 = 0;
    until(&mut w, 60, |w| tw(w, b.koume).action == Action::FlyTo);
    idle(&mut w, 1);
    assert_eq!((tw(&w, b.koume).collider.base.col_type, tw(&w, b.koume).collider.dim.radius), (cc::COL_MATERIAL_HIT3, 45));
    // The merged one, but as she charges.
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    let t = tw_mut(&mut w, b.twinrova);
    (t.action, t.workf[ANIM_SW_TGT]) = (Action::TwinrovaChargeBlast, 1000.0);
    shoot(&mut w, b.twinrova, 0);
    assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaChargeBlast);
    tw_mut(&mut w, b.twinrova).action = Action::TwinrovaDoneBlastShoot;
    shoot(&mut w, b.twinrova, 0);
    assert_eq!((tw(&w, b.twinrova).action, tw(&w, b.twinrova).collider.dim.radius), (Action::TwinrovaSpin, 70));
    w.player_mut().unk_A73 = 0;
    for _ in 0..20 {
        assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaSpin);
        update(&mut w, b.twinrova);
    }
    assert_eq!(tw(&w, b.twinrova).action, Action::TwinrovaFly);
}

#[test]
fn her_death_gives_the_sisters_back_and_the_way_out() {
    let Some(a) = assets() else { return };
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_MIRROR);
    let t = tw_mut(&mut w, b.twinrova);
    (t.action, t.timers[0], t.actor.col_chk_info.health) = (Action::TwinrovaStun, 100, 2);
    strike(&mut w, b.twinrova, cc::DMG_SLASH_MASTER);
    assert_eq!([b.kotake, b.koume, b.twinrova].map(|h| tw(&w, h).action), [Action::DeathCS, Action::DeathCS, Action::TwinrovaDeathCS]);
    // Smaller from 55, two balls at 135.
    // (The finishing blow's flash holds the game 4 frames.)
    assert_eq!(until(&mut w, 150, |w| tw(w, b.twinrova).work[CS_TIMER_1] == 134), 134 + 4);
    assert!(w.active_cam_id != CAM_ID_MAIN && tw(&w, b.twinrova).visible && tw(&w, b.twinrova).actor.scale.x < 0.007);
    idle(&mut w, 1);
    let balls = [of(&w, TW_DEATHBALL_KOTAKE)[0], of(&w, TW_DEATHBALL_KOUME)[0]];
    assert!(!tw(&w, b.twinrova).visible);
    idle(&mut w, 1);
    assert_eq!(balls.map(|h| (named(&drawn(&w, h).1, "ice"), named(&drawn(&w, h).1, "fire"))), [(10, 0), (0, 10)]);
    // 170: the platform; 100 on, the sisters, whom the balls have reached.
    idle(&mut w, 33);
    assert_eq!(tw(&w, b.twinrova).cs_state2, 1);
    idle(&mut w, 1);
    assert_eq!((tw(&w, b.twinrova).cs_state2, player(&w).actor.world_pos), (2, Vec3::new(-40.0, 240.0, 90.0)));
    assert_eq!([b.kotake, b.koume].map(|h| tw(&w, h).actor.world_pos), [Vec3::new(37.0, 263.0, 0.0), Vec3::new(-37.0, 263.0, 0.0)]);
    idle(&mut w, 100);
    assert_eq!((tw(&w, b.twinrova).cs_state2, tw(&w, b.kotake).visible, tw(&w, b.koume).visible), (3, true, true));
    assert!(bgm_queued(&w, NA_BGM_KOTAKE_KOUME));
    // Quarrelling with halos (from 150) under heaven's light (from 120).
    idle(&mut w, 600);
    let (opa, xlu) = drawn(&w, b.kotake);
    assert_eq!(((0..3).map(|e| named(&opa, &format!("kotake_dead_{e}"))).sum::<usize>(), named(&xlu, "halo"), named(&xlu, "shadow")), (1, 1, 1));
    assert_eq!(["light_circle", "light_rays", "light_pillar"].map(|n| named(&drawn(&w, b.twinrova).1, n)), [1; 3]);
    assert!(balls.iter().all(|&h| w.actors.actor(h).is_none()));
    assert_eq!(w.msg_ctx.text_id, 0x6051);
    // Up from 880, and at 1020 it's over.
    idle(&mut w, 419);
    assert!(tw(&w, b.koume).actor.world_pos.y > 600.0 && w.active_cam_id != CAM_ID_MAIN && !w.flags.get_clear(3));
    assert_eq!(rewards(&w), (vec![], vec![]));
    idle(&mut w, 1);
    assert_eq!((tw(&w, b.twinrova).cs_state2, w.active_cam_id, w.flags.get_clear(3)), (4, CAM_ID_MAIN, true));
    assert_eq!(rewards(&w), on_the_pillars());
    assert!(bgm_queued(&w, NA_BGM_BOSS_CLEAR) && !tw(&w, b.koume).visible && !tw(&w, b.kotake).visible);
}

#[test]
fn the_merged_twinrova_draws_her_jets_and_particles() {
    let Some(a) = assets() else { return };
    let (mut w, b) = merged(&a, EQUIP_VALUE_SHIELD_HYLIAN);
    // Her jets grow 0.05 a frame; sparks at both scepters.
    idle(&mut w, 5);
    let t = tw_mut(&mut w, b.twinrova);
    (t.eye_tex_idx, t.left_eye_tex_idx) = (0, 0);
    let (opa, xlu) = drawn(&w, b.twinrova);
    assert_eq!(named(&opa, "twinrova_00"), 1);
    assert_eq!([15, 16, 17, 18, 31, 32, 41, 42].map(|l| named(&xlu, &format!("jet_{l}"))), [1; 8]);
    assert!(named(&xlu, "dot") > 10);
    // No charge on a shield that isn't the mirror's.
    st(&mut w).shield_ice_charge = 1;
    idle(&mut w, 1);
    assert_eq!(named(&drawn(&w, b.twinrova).1, "charge_center_ice"), 0);
    // The kinds of particle, each with its mesh. (The clouds' alpha doesn't matter: the C draws them.)
    st(&mut w).effects.fill(BossTwEffect::NONE);
    for (i, (ty, args)) in [(TWEFF_2, 0), (TWEFF_3, 0), (TWEFF_RING, 1), (TWEFF_FLAME, 1), (TWEFF_FLAME, 0), (TWEFF_MERGEFLAME, 0)].into_iter().enumerate() {
        st(&mut w).effects[i] = BossTwEffect { ty, args, alpha: 200, scale: 0.01, ..BossTwEffect::NONE };
    }
    idle(&mut w, 1);
    let xlu = drawn(&w, b.twinrova).1;
    assert_eq!((named(&xlu, "fire"), named(&xlu, "ice"), named(&xlu, "halo_ring")), (2, 3, 1));
    // Unseen, only the particles.
    tw_mut(&mut w, b.twinrova).visible = false;
    assert_eq!(drawn(&w, b.twinrova).0.len(), 0);
}
