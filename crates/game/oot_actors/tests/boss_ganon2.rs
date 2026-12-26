//! Ganon against the C (`z_boss_ganon2.c`), in the last fight's arena (SCENE_GANON_BOSS) with
//! `ganon`, and the arena's rubble (`z_demo_gj.c`). No fight is scripted: each case sets an action,
//! puts Link where the case needs him and runs a few frames; the intro and the end, cutscenes, run
//! whole.
//!
//! Expected values are worked out from the C in the comments. His timers count down after his
//! action: set to n by one update, they're read as n - 1 by the next.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::boss_ganon2::*;
use oot_actors::boss_ganon2_effects::*;
use oot_actors::bg_spot02_objects::NA_SE_EV_GRAVE_EXPLOSION;
use oot_actors::demo_gj::*;
use oot_actors::en_bom::{ACTOR_EN_BOM, EnBom};
use oot_actors::en_item00::EnItem00;
use oot_actors::en_zl3::EnZl3;
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_GANON_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::collision_check::{self as cc, DMG_ARROW_LIGHT, DMG_JUMP_MASTER, DMG_SLASH_GIANT, DMG_SLASH_MASTER};
use oot_game::item::ITEM_SWORD_MASTER;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{LINK_AGE_CHILD, SaveContext};

/// His body's sphere on his head, and his tail's.
const HEAD: usize = 0;
const TAIL: usize = 15;
const FLOOR: f32 = 1086.0;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn find<T: ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some()).collect()
}

#[track_caller]
fn g(w: &PlayState, h: ActorHandle) -> &BossGanon2 {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn g_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossGanon2 {
    w.actors.downcast_mut(h).unwrap()
}

/// `f` with him out of the arena and `play` beside him, as his update has it.
fn with<R>(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut BossGanon2, &mut PlayState) -> R) -> R {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    let r = f(a.as_any_mut().downcast_mut().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
    r
}

/// His update alone, as the arena runs it.
fn update(w: &mut PlayState, h: ActorHandle) {
    with(w, h, |d, w| ActorImpl::update(d, w));
}

/// The frames until `f` (fails after `max`), A pressed every eighth.
#[track_caller]
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..=max {
        if f(w) {
            return n;
        }
        let pad = PadState { button: if n % 8 == 0 { BTN_A } else { 0 }, ..PadState::default() };
        w.tick_with(scripted_input(PadState::default(), pad));
    }
    panic!("not after {max} frames");
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

fn zelda(w: &PlayState, h: ActorHandle) -> &EnZl3 {
    w.actors.downcast(g(w, h).zelda.unwrap()).unwrap()
}

/// The arena, the sounds logged, and him.
fn enter(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index("ENTR_GANON_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("ganon").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 3);
    let h = find::<BossGanon2>(&w)[0];
    (w, h)
}

/// The arena with the intro over, him on guard at (50, -200) and Link before him, out of reach.
fn fight(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let (mut w, h) = enter(a);
    until(&mut w, 1200, |w| g(w, h).unk_39c == 5);
    w.place_player(Vec3::new(200.0, FLOOR, -200.0), -0x4000);
    until(&mut w, 2500, |w| g(w, h).unk_337 == 1);
    place(&mut w, h, 350.0);
    (w, h)
}

/// Him in the middle of the ring facing +x, Link `dist` that way (behind him under 0); on guard.
fn place(w: &mut PlayState, h: ActorHandle, dist: f32) {
    w.place_player(Vec3::new(-200.0 + dist, FLOOR, -200.0), -0x4000);
    with(w, h, |d, w| {
        d.actor.world_pos = Vec3::new(-200.0, FLOOR, -200.0);
        d.actor.world_rot.y = 0x4000;
        d.actor.speed_xz = 0.0;
        d.func_808ffdb0(w);
        d.unk_1a2 = [100, 100, 0, 0, 0];
        d.unk_316 = 0;
        d.unk_311 = 0;
    });
    idle(w, 1);
}

/// `unk_424`'s element `i` struck, then his update.
fn strike(w: &mut PlayState, h: ActorHandle, i: usize, dmg_flags: u32) {
    let e = cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    };
    let x = &mut g_mut(w, h).unk_424.elements[i].info;
    x.ac_elem_flags |= cc::ACELEM_HIT;
    x.ac_hit_elem = Some(e);
    update(w, h);
}

fn health(w: &PlayState, h: ActorHandle) -> i8 {
    g(w, h).actor.col_chk_info.health as i8
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_count(w: &PlayState, from: usize, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().filter(|&&(_, s, _)| s == id).count()
}

fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<DrawCmd>, Vec<DrawCmd>) {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa, out.xlu)
}

fn named(v: &[DrawCmd], bake: &str) -> usize {
    v.iter().filter(|c| c.mesh.name == keys::bake(bake)).count()
}

fn rubble(w: &PlayState, ty: std::ops::RangeInclusive<i32>) -> Vec<ActorHandle> {
    find::<DemoGj>(w).into_iter().filter(|&h| ty.contains(&w.actors.downcast::<DemoGj>(h).unwrap().ty())).collect()
}

fn gj(w: &PlayState, h: ActorHandle) -> &DemoGj {
    w.actors.downcast(h).unwrap()
}

/// Where the intro's shots are read: `unk_39C`, each once, in order.
fn shots(w: &mut PlayState, h: ActorHandle, max: usize, f: impl Fn(&PlayState) -> bool) -> Vec<i16> {
    let mut v = vec![g(w, h).unk_39c];
    for n in 0..max {
        if f(w) {
            return v;
        }
        let pad = PadState { button: if n % 8 == 0 { BTN_A } else { 0 }, ..PadState::default() };
        w.tick_with(scripted_input(PadState::default(), pad));
        if v.last() != Some(&g(w, h).unk_39c) {
            v.push(g(w, h).unk_39c);
        }
    }
    panic!("not after {max} frames: {v:?}");
}

#[test]
fn the_arena_as_it_comes() {
    let Some(a) = assets() else { return };
    let (w, h) = enter(&a);
    let d = g(&w, h);
    // BossGanon2_Init, func_808FD5C4, then the intro's first shot.
    assert_eq!((d.actor.world_pos.y, health(&w, h), d.action, d.unk_39c, d.unk_337), (-3000.0, 30, Action::Intro, 1, 0));
    assert_eq!(d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert_ne!(d.cam.id, 0);
    let z = zelda(&w, h);
    assert_eq!((z.actor.params, z.actor.world_pos.x, z.actor.world_pos.z), (1, 970.0, -214.0));
    assert_eq!((player(&w).actor.world_pos.x, player(&w).actor.world_pos.z), (970.0, -186.0));
    // One round the arena, the pile's seven, six to break: those neither seen nor solid yet.
    assert_eq!((rubble(&w, 4..=4).len(), rubble(&w, 8..=14).len(), rubble(&w, 16..=22).len()), (1, 7, 6));
    for &r in &rubble(&w, 16..=22) {
        assert!(drawn(&w, r).0.is_empty() && w.actors.get(r).unwrap().dyna_bg_id().is_none());
    }
    // sJntSphElementsInit1: 30, 30, 30, 20 .. 20, 30; the tail does no harm.
    let r = |i: usize| (d.unk_424.elements[i].dim.model_sphere.radius, d.unk_424.elements[i].info.at_dmg_info.damage);
    assert_eq!([r(0), r(2), r(3), r(14), r(15)], [(30, 0x10), (30, 0x10), (20, 0x10), (20, 0x10), (30, 0)]);
}

#[test]
fn the_intro_runs_whole_to_the_fight() {
    let Some(a) = assets() else { return };
    let (mut w, h) = enter(&a);
    assert_eq!(shots(&mut w, h, 1200, |w| g(w, h).unk_39c == 5), [1, 2, 3, 4, 5]);
    // The camera's back on Link, and nothing comes till he's within 500 of the middle.
    assert_eq!(g(&w, h).cam.id, 0);
    idle(&mut w, 5);
    assert_eq!(g(&w, h).unk_39c, 5);
    w.place_player(Vec3::new(200.0, FLOOR, -200.0), -0x4000);
    until(&mut w, 200, |w| g(w, h).unk_314 == 1);
    // D_80906D78's hundred pieces, and the pile's seven thrown off him.
    assert_eq!(g(&w, h).effects.iter().filter(|e| e.ty == EFF_RUBBLE).count(), 100);
    idle(&mut w, 1);
    assert!(rubble(&w, 8..=14).iter().all(|&r| gj(&w, r).actor.speed_xz == 10.0));
    until(&mut w, 300, |w| g(w, h).unk_314 == 2);
    idle(&mut w, 2);
    // The pile's gone; the six are there, four fifths of 0.1 big.
    assert!(rubble(&w, 8..=14).is_empty());
    for &r in &rubble(&w, 16..=22) {
        assert_eq!((gj(&w, r).actor.scale.x, drawn(&w, r).0.len()), (0.1 * 0.8, 1));
        assert!(w.actors.get(r).unwrap().dyna_bg_id().is_some());
    }
    assert_eq!(w.save.equips.button_items[0], ITEM_SWORD_MASTER);
    let rest = shots(&mut w, h, 2500, |w| g(w, h).unk_337 == 1);
    assert_eq!(rest, [15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 0]);
    let d = g(&w, h);
    assert_eq!((d.action, d.unk_1a2[0], d.unk_1a2[1], d.unk_336, d.unk_224, d.unk_228), (Action::Guard, 39, 49, 1, 1.0, 1.0));
    assert_ne!(d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert_eq!((d.actor.world_pos.x, d.actor.world_pos.y), (50.0, FLOOR));
    assert_eq!(zelda(&w, h).unk_3c8, 7);
    let cmd = start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_GANON_BOSS);
    assert!(w.audio.log.as_ref().unwrap().seq_cmds.iter().any(|&(_, c)| c == cmd));
    // The Master Sword's out of his hand, standing by Zelda, 12 over the ground.
    assert_ne!(w.save.equips.button_items[0], ITEM_SWORD_MASTER);
    let sword = d.effects[0];
    assert_eq!((sword.ty, sword.unk_2e, sword.position.y), (EFF_SWORD, 1, 1098.0));
    assert!((sword.position - Vec3::new(724.0 + 60.0, 1098.0, -186.0 - 25.0)).length() < 1.0, "{}", sword.position);
}

#[test]
fn from_the_front_he_wards_all_but_the_light_arrow_off() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    assert!(g(&w, h).unk_313);
    let from = sfx_len(&w);
    strike(&mut w, h, HEAD, DMG_SLASH_GIANT);
    assert_eq!((g(&w, h).action, g(&w, h).unk_1a2[0], health(&w, h)), (Action::Blocked, 40, 30));
    // 40 counted by that update after his action's: 0 is read on the 41st from there.
    until(&mut w, 60, |w| g(w, h).action == Action::Walk);
    // His tail, Link before him: nothing.
    place(&mut w, h, 350.0);
    strike(&mut w, h, TAIL, DMG_SLASH_MASTER);
    assert_eq!((g(&w, h).action, health(&w, h)), (Action::Guard, 30));
    strike(&mut w, h, HEAD, DMG_ARROW_LIGHT);
    assert_eq!((g(&w, h).action, g(&w, h).unk_1ac), (Action::Stunned, 0));
    assert_eq!(sfx_count(&w, from, NA_SE_EN_FANTOM_HIT_THUNDER), 1);
    until(&mut w, 100, |w| g(w, h).unk_1ac == 1);
    let n = until(&mut w, 100, |w| g(w, h).unk_1ac == 2);
    // 80 set by the update that found the loop, itself counting one.
    assert_eq!(n, 80);
    until(&mut w, 100, |w| g(w, h).action == Action::Walk);
}

#[test]
fn his_tail_by_what_strikes_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    let mut left = 30;
    for (dmg_flags, damage) in [(DMG_SLASH_MASTER, 2), (DMG_JUMP_MASTER, 4), (DMG_SLASH_GIANT, 1)] {
        // Link behind him: what's targeted is the tail.
        place(&mut w, h, -300.0);
        assert!(!g(&w, h).unk_313);
        let tail = g(&w, h).unk_1c4;
        update(&mut w, h);
        assert_eq!(g(&w, h).actor.focus_pos, tail);
        strike(&mut w, h, TAIL, dmg_flags);
        left -= damage;
        let d = g(&w, h);
        assert_eq!((health(&w, h), d.action, d.unk_316, d.unk_342, d.unk_344), (left, Action::Damaged, 60, 5, 0x32));
        // Not again for 60 frames.
        strike(&mut w, h, TAIL, dmg_flags);
        assert_eq!(health(&w, h), left);
    }
    // At no health by less than 2: 1.
    place(&mut w, h, -300.0);
    g_mut(&mut w, h).actor.col_chk_info.health = 1;
    g_mut(&mut w, h).unk_334 = 1;
    strike(&mut w, h, TAIL, DMG_SLASH_GIANT);
    assert_eq!((health(&w, h), g(&w, h).action), (1, Action::Damaged));
    place(&mut w, h, -300.0);
    strike(&mut w, h, TAIL, DMG_SLASH_MASTER);
    assert_eq!((health(&w, h), g(&w, h).action, g(&w, h).unk_314), (-1, Action::Finished, 4));
}

/// First down, by a slash on the tail at 22.
fn down(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let (mut w, h) = fight(a);
    place(&mut w, h, -300.0);
    g_mut(&mut w, h).actor.col_chk_info.health = 22;
    strike(&mut w, h, TAIL, DMG_SLASH_MASTER);
    assert_eq!((health(&w, h), g(&w, h).action), (20, Action::Downed));
    (w, h)
}

#[test]
fn first_down_the_ring_falls_and_he_gets_up() {
    let Some(a) = assets() else { return };
    let (mut w, h) = down(&a);
    g_mut(&mut w, h).unk_324 = 255.0;
    let shot = shots(&mut w, h, 800, |w| g(w, h).unk_39c == 3);
    assert_eq!(shot, [0, 1, 2, 3]);
    let d = g(&w, h);
    // 5 a frame while Zelda calls; 300 from her last frame.
    assert_eq!((d.unk_324, d.unk_1ac, d.unk_1a2[0], d.cam.id), (0.0, 1, 299, 0));
    // Nothing strikes him.
    strike(&mut w, h, HEAD, DMG_SLASH_MASTER);
    assert_eq!(health(&w, h), 20);
    // Link out of the ring, he waits for him.
    w.place_player(Vec3::new(700.0, FLOOR, -200.0), 0);
    idle(&mut w, 320);
    assert_eq!((g(&w, h).unk_1ac, g(&w, h).unk_1a2[0]), (1, 0));
    w.place_player(Vec3::new(100.0, FLOOR, -200.0), 0);
    idle(&mut w, 1);
    assert_eq!(g(&w, h).unk_1ac, 2);
    until(&mut w, 200, |w| g(w, h).action == Action::Guard);
    assert_eq!((health(&w, h), g(&w, h).unk_336, g(&w, h).unk_324), (25, 1, 255.0));
}

#[test]
fn the_sword_picked_up_begins_the_second_half() {
    let Some(a) = assets() else { return };
    let (mut w, h) = down(&a);
    until(&mut w, 800, |w| g(w, h).unk_39c == 3);
    let sword = g(&w, h).effects[0].position;
    // 26 away: not yet.
    w.place_player(Vec3::new(sword.x + 26.0, FLOOR, sword.z), 0);
    update(&mut w, h);
    assert_eq!(g(&w, h).effects[0].ty, EFF_SWORD);
    w.place_player(Vec3::new(sword.x + 20.0, FLOOR, sword.z), 0);
    update(&mut w, h);
    assert_eq!((g(&w, h).effects[0].ty, g(&w, h).unk_39c, g(&w, h).unk_334), (EFF_NONE, 10, 0));
    update(&mut w, h);
    assert_eq!((g(&w, h).unk_39c, g(&w, h).unk_334), (11, 1));
    let n = until(&mut w, 200, |w| g(w, h).unk_39c == 3);
    // unk_398 0 at the first, 80 at the last.
    assert_eq!(n, 80);
    assert_eq!(w.save.equips.button_items[0], ITEM_SWORD_MASTER);
    // Down still, and his head can be struck now.
    w.place_player(Vec3::new(700.0, FLOOR, -200.0), 0);
    let health_was = health(&w, h);
    g_mut(&mut w, h).unk_316 = 0;
    let yaw = {
        idle(&mut w, 1);
        g(&w, h).actor.yaw_towards_player
    };
    g_mut(&mut w, h).actor.shape_rot.y = yaw;
    g_mut(&mut w, h).actor.world_rot.y = yaw;
    strike(&mut w, h, HEAD, DMG_SLASH_MASTER);
    assert_eq!((health(&w, h), g(&w, h).action), (health_was - 2, Action::Damaged));
}

#[test]
fn he_strikes_left_then_right_with_a_trail() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    place(&mut w, h, 140.0);
    let from = sfx_len(&w);
    g_mut(&mut w, h).unk_1a2 = [100, 0, 0, 0, 0];
    idle(&mut w, 1);
    assert_eq!((g(&w, h).action, g(&w, h).unk_311), (Action::Swing, 0));
    let strike_frame = g(&w, h).unk_198;
    assert_eq!(strike_frame, g(&w, h).unk_194 - 20.0);
    let mut live = vec![];
    let mut trail = 0;
    for _ in 0..200 {
        // Link stays there, whatever strikes him.
        w.place_player(Vec3::new(-60.0, FLOOR, -200.0), -0x4000);
        idle(&mut w, 1);
        let d = g(&w, h);
        if d.unk_312 != 0 {
            // The sword's sphere at its middle; the other's away.
            let (on, off) = if d.unk_312 == 1 { (0, 1) } else { (1, 0) };
            assert_eq!(d.unk_444.elements[off].dim.world_sphere.center, [0, -2000, 0]);
            assert_eq!(d.unk_444.elements[on].dim.world_sphere.center, d.unk_218.to_array().map(|v| v as i32 as i16));
        }
        if live.last() != Some(&d.unk_312) {
            live.push(d.unk_312);
        }
        let xlu = drawn(&w, h).1;
        if let Some(t) = xlu.iter().find(|c| c.mesh.name == keys::bake("Boss_Ganon2/sword_trail")) {
            assert_eq!(t.bones.len(), 22);
            trail += 1;
        }
        if live.ends_with(&[2, 0]) {
            break;
        }
    }
    assert_eq!(live, [0, 1, 0, 2, 0]);
    assert!(trail > 5, "{trail}");
    assert_eq!(sfx_count(&w, from, NA_SE_EN_MGANON_ROAR), 2);
}

#[test]
fn a_sword_on_link_and_the_ring_of_fire() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    // func_80902348: an element's AT_HIT throws Link down and hurts Zelda.
    g_mut(&mut w, h).unk_444.elements[0].info.at_elem_flags |= cc::ATELEM_HIT;
    update(&mut w, h);
    assert_eq!((g(&w, h).unk_316, zelda(&w, h).unk_3c8), (10, 8));
    // 784 from the middle: within, nothing; without, burning and 0x10 of health.
    place(&mut w, h, 780.0);
    idle(&mut w, 30);
    g_mut(&mut w, h).unk_324 = 255.0;
    w.place_player(Vec3::new(-200.0 + 783.0, FLOOR, -200.0), 0);
    update(&mut w, h);
    assert!(!player(&w).body_is_burning);
    w.place_player(Vec3::new(-200.0 + 786.0, FLOOR, -200.0), 0);
    let had = w.save.health;
    update(&mut w, h);
    assert!(player(&w).body_is_burning);
    idle(&mut w, 2);
    assert!(w.save.health <= had - 0x10, "{} of {had}", w.save.health);
    // Out of the way of nothing while it's down.
    w.actors.downcast_mut::<Player>(w.player.unwrap()).unwrap().body_is_burning = false;
    g_mut(&mut w, h).unk_324 = 0.0;
    w.place_player(Vec3::new(-200.0 + 786.0, FLOOR, -200.0), 0);
    update(&mut w, h);
    assert!(!player(&w).body_is_burning);
}

#[test]
fn a_wall_breaks_under_his_sword_or_a_bomb() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    let walls = rubble(&w, 16..=22);
    let items = |w: &PlayState| find::<EnItem00>(w).len();
    // Within 100 of where the live sword strikes: broken, once, and what it holds.
    let one = walls[0];
    let (at, params, ty) = (gj(&w, one).actor.world_pos, gj(&w, one).actor.params, gj(&w, one).ty());
    let had = items(&w);
    let from = sfx_len(&w);
    // As his action sets it as it strikes, on the frame that the update reads: Swing, mid-blow.
    with(&mut w, h, |d, _| {
        d.func_80900580();
        d.unk_218 = at + Vec3::new(60.0, 0.0, 60.0);
        d.skel.cur_frame = d.unk_198;
    });
    update(&mut w, h);
    assert!(gj(&w, one).kill_flag);
    assert_eq!(g(&w, h).unk_392, 6);
    idle(&mut w, 1);
    assert_eq!(rubble(&w, 16..=22), walls[1..]);
    assert_eq!((items(&w) - had) as i32, AMOUNT.value(params));
    // The tall one's explosion is a double one (DemoGj_DirectedDoubleExplosion).
    let n = if ty == DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL { 2 } else { 1 };
    assert_eq!(sfx_count(&w, from, NA_SE_EV_GRAVE_EXPLOSION), n);
    // A bomb by the next.
    let (at, params) = (gj(&w, walls[1]).actor.world_pos, gj(&w, walls[1]).actor.params);
    let had = items(&w);
    let bomb = w.actor_spawn(ACTOR_EN_BOM, at + Vec3::X * 40.0, [0; 3], 0).unwrap();
    idle(&mut w, 1);
    w.actors.downcast_mut::<EnBom>(bomb).unwrap().timer = 2;
    idle(&mut w, 8);
    assert_eq!(rubble(&w, 16..=22), walls[2..]);
    assert_eq!((items(&w) - had) as i32, AMOUNT.value(params));
    // As he falls for the last time (unk_314 4), the others go, dropping nothing.
    let had = items(&w);
    g_mut(&mut w, h).unk_314 = 4;
    idle(&mut w, 1);
    assert!(rubble(&w, 16..=22).is_empty());
    assert_eq!(items(&w), had);
}

#[test]
fn the_end_waits_for_the_master_sword() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    // The sword's back in Link's hand (the second half).
    let sword = g(&w, h).effects[0].position;
    with(&mut w, h, |d, w| d.func_80900818(w));
    until(&mut w, 800, |w| g(w, h).unk_39c == 3);
    w.place_player(Vec3::new(sword.x, FLOOR, sword.z), 0);
    until(&mut w, 300, |w| g(w, h).unk_334 == 1 && g(w, h).unk_39c == 3);
    place(&mut w, h, -300.0);
    g_mut(&mut w, h).actor.col_chk_info.health = 2;
    strike(&mut w, h, TAIL, DMG_SLASH_MASTER);
    assert_eq!((health(&w, h), g(&w, h).action), (0, Action::Finished));
    let shot = shots(&mut w, h, 2000, |w| g(w, h).unk_39c == 6);
    assert_eq!(shot, [0, 1, 2, 3, 4, 5, 6]);
    // The camera's Link's, him before Ganon at (250, 30), the two in their places.
    assert_eq!((g(&w, h).cam.id, g(&w, h).actor.world_pos.x, g(&w, h).actor.world_pos.z), (0, 0.0, 0.0));
    assert_eq!((player(&w).actor.world_pos.x, player(&w).actor.world_pos.z), (250.0, 30.0));
    idle(&mut w, 10);
    assert_eq!(g(&w, h).unk_39c, 6);
    // Within 70 of his neck, facing it, a swing: of another sword nothing, of the Master Sword the blow.
    let neck = g(&w, h).unk_1b8;
    w.place_player(Vec3::new(neck.x + 60.0, FLOOR, neck.z), -0x4000);
    let master = data().unwrap().items.ap("SWORD_MASTER");
    let swing = |w: &mut PlayState, ap: i32| {
        let p = w.actors.downcast_mut::<Player>(w.player.unwrap()).unwrap();
        (p.melee_weapon_state, p.held_item_ap) = (1, ap);
        update(w, h);
    };
    swing(&mut w, data().unwrap().items.ap("SWORD_BIGGORON"));
    assert_eq!(g(&w, h).unk_39c, 6);
    swing(&mut w, master);
    assert_eq!((g(&w, h).unk_39c, g(&w, h).unk_398), (7, 0));
    let from = sfx_len(&w);
    let shot = shots(&mut w, h, 1500, |w| w.transition.next_entrance_index == 0x6B);
    assert_eq!(shot, [7, 75, 8, 9, 10]);
    // The four strokes; case 10's sound of her falling.
    assert_eq!(sfx_count(&w, from, NA_SE_IT_SWORD_SWING_HARD), 4);
    assert_eq!(sfx_count(&w, from, NA_SE_EV_HUMAN_BOUND), 1);
    assert_eq!((w.save.next_cutscene_index, w.link_age_on_load, g(&w, h).unk_398), (0xFFF2, LINK_AGE_CHILD, 160));
    assert_eq!(zelda(&w, h).unk_3c8, 13);
}

#[test]
fn what_he_draws() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    idle(&mut w, 1);
    let (opa, xlu) = drawn(&w, h);
    let body: Vec<_> = opa.iter().filter(|c| ["open", "half", "closed"].iter().any(|e| c.mesh.name == keys::bake(&format!("Boss_Ganon2/ganon_{e}")))).collect();
    assert_eq!((body.len(), body[0].bones.len(), body[0].params.fog.is_some()), (1, 46, false));
    // The shadow's picture has him in it; the ring of fire; the sword standing, and its shadow.
    let shadow: Vec<_> = opa.iter().filter(|c| !c.params.texture_images.is_empty()).collect();
    assert!(shadow.len() == 1 && shadow[0].params.texture_images[0].image.rgba.iter().any(|&b| b != 0));
    assert_eq!((named(&xlu, "Boss_Ganon2/fire_ring"), named(&opa, "Boss_Ganon2/master_sword"), named(&xlu, "Boss_Ganon2/master_sword_shadow")), (1, 1, 1));
    // unk_30C's orbs, fifteen of them; unk_342 odd: red. The lightning's five bolts.
    let d = g_mut(&mut w, h);
    (d.unk_30c, d.unk_342, d.unk_332) = (10.0, 6, 0);
    idle(&mut w, 1);
    let (opa, xlu) = drawn(&w, h);
    assert_eq!((named(&xlu, "Boss_Ganon2/light_orb"), named(&xlu, "Boss_Ganon2/lightning")), (15, 5));
    assert_eq!(opa.iter().filter(|c| c.params.fog.is_some()).count(), 1);
    // Every mesh he draws is in the pack.
    let pack = &w.assets.as_ref().unwrap().pack;
    for b in oot_actors::boss_ganon2::bakes() {
        assert!(!pack.bake(&b.name).unwrap().batches.is_empty(), "{}", b.name);
    }
}
