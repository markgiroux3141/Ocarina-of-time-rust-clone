//! GAME-13 against the C: Phantom Ganon (`z_boss_ganondrof.c`), his horse and the intro
//! (`z_en_fhg.c`) and his magic (`z_en_fhg_fire.c`), in his room (SCENE_FOREST_TEMPLE_BOSS, room 1)
//! with `forest-bow`. No fight is scripted: each case sets his (or his horse's, or a ball's) state,
//! puts Link where the case needs him and runs a few frames; the intro and the death, cutscenes,
//! run whole.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::boss_ganondrof::{self as gnd, *};
use oot_actors::boss_goma::ACTOR_ITEM_B_HEART;
use oot_actors::door_shutter::{ACTOR_DOOR_SHUTTER, DoorShutter, SHUTTER_PG_BARS};
use oot_actors::door_warp1::{DoorWarp1, WARP_DUNGEON_ADULT};
use oot_actors::en_fhg::{self as fhg, *};
use oot_actors::en_fhg_fire::*;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, NA_BGM_OPENING_GANON};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check as cc;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// `GND_BOSSROOM_CENTER_*` (`z_boss_ganondrof.h`).
const CENTER: Vec3 = Vec3::new(14.0, -33.0, -3315.0);
/// Out of the way: by the wall between two paintings, nothing of the fight's near.
const ASIDE: Vec3 = Vec3::new(314.0, -33.0, -3315.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// His room as an adult with `preset`, the sounds logged; `change` to the save first.
fn enter(a: &Arc<GameAssets>, preset: &str, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_BOSS_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 3);
    w
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

/// The real one, and his horse.
fn pair(w: &PlayState) -> (ActorHandle, ActorHandle) {
    let b = find::<BossGanondrof>(w, |b| b.actor.params == GND_REAL_BOSS);
    assert_eq!(b.len(), 1);
    (b[0], w.actors.actor(b[0]).unwrap().child.expect("his horse"))
}

#[track_caller]
fn boss(w: &PlayState, h: ActorHandle) -> &BossGanondrof {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn boss_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossGanondrof {
    w.actors.downcast_mut(h).unwrap()
}

#[track_caller]
fn horse(w: &PlayState, h: ActorHandle) -> &EnfHG {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn horse_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnfHG {
    w.actors.downcast_mut(h).unwrap()
}

#[track_caller]
fn fire(w: &PlayState, h: ActorHandle) -> &EnFhgFire {
    w.actors.downcast(h).unwrap()
}

/// The living fires of a kind.
fn fires(w: &PlayState, params: i16) -> Vec<ActorHandle> {
    find::<EnFhgFire>(w, |f| f.actor.params == params)
}

/// The bars at the way in (`SHUTTER_PG_BARS`; the scene's own door is another).
fn bars_up(w: &PlayState) -> Vec<ActorHandle> {
    find::<DoorShutter>(w, |d| d.actor.params == (SHUTTER_PG_BARS as i16) << 6)
}

/// `f` on an actor taken out of the arena, as its update runs.
fn with_actor<T: ActorImpl>(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut T, &mut PlayState)) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    f(a.as_any_mut().downcast_mut::<T>().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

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

/// The fight begun (`FHG_START_FIGHT`), the horse in `painting`, Link aside.
fn riding(a: &Arc<GameAssets>, painting: i16) -> (PlayState, ActorHandle, ActorHandle) {
    let mut w = enter(a, "forest-bow", |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE));
    w.place_player(ASIDE, 0);
    let (b, h) = pair(&w);
    with_actor::<EnfHG>(&mut w, h, |x, play| {
        x.setup_approach(play, painting);
        x.boss_gnd_signal = FHG_START_FIGHT;
    });
    let hb = w.actors.actor(b).unwrap().child;
    assert_eq!(hb, Some(h));
    update(&mut w, b);
    assert_eq!(boss(&w, b).action, gnd::Action::Paintings);
    (w, b, h)
}

/// The second phase: his horse gone (`EnfHG_Done`), him floating at the room's middle, not
/// about to do anything.
fn floating(a: &Arc<GameAssets>) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, b, h) = riding(a, 0);
    let x = horse_mut(&mut w, h);
    (x.action, x.drawn) = (fhg::Action::Done, false);
    x.actor.world_pos = CENTER + Vec3::Y * 93.0;
    let x = boss_mut(&mut w, b);
    x.fly_mode = GND_FLY_NEUTRAL;
    x.actor.col_chk_info.health = 24;
    idle(&mut w, 1);
    assert_eq!(boss(&w, b).action, gnd::Action::Neutral);
    (w, b, h)
}

/// An AC hit with `dmg_flags`, as the collision check leaves it.
fn hit(player: Option<ActorHandle>, c: &mut cc::ColliderCylinder, dmg_flags: u32) {
    c.base.ac_flags |= cc::AC_HIT;
    c.info.ac_elem_flags |= cc::ACELEM_HIT;
    c.info.ac_hit_elem = Some(cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    });
}

fn hit_boss(w: &mut PlayState, b: ActorHandle, dmg_flags: u32) {
    let p = w.player;
    hit(p, &mut boss_mut(w, b).body_collider, dmg_flags);
    update(w, b);
}

/// An energy ball of his at `pos`, green and past its first two frames.
fn ball(w: &mut PlayState, b: ActorHandle, pos: Vec3) -> ActorHandle {
    let h = w.actor_spawn(ACTOR_EN_FHG_FIRE, pos, [0; 3], FHGFIRE_ENERGY_BALL).expect("a ball");
    let f = w.actors.downcast_mut::<EnFhgFire>(h).unwrap();
    f.actor.parent = Some(b);
    assert_eq!((f.actor.speed_xz, f.timer, f.fx_timer, f.fire_mode), (8.0, 70, 2, FHGFIRE_LIGHT_GREEN));
    f.fx_timer = 0;
    h
}

fn ball_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnFhgFire {
    w.actors.downcast_mut(h).unwrap()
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

fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<DrawCmd>, Vec<DrawCmd>) {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    if a.has_draw() {
        a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    (out.opa, out.xlu)
}

#[track_caller]
fn near(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 0.01, "{a} {b}");
}

#[test]
fn a_cleared_room_has_the_warp_and_the_heart_container() {
    let Some(a) = assets() else { return };
    let w = enter(&a, "forest-boss-beaten", |_| {});
    // BossGanondrof_Init with Flags_GetClear: killed, no horse; the adult's warp at the middle,
    // the heart container 200 east of it.
    assert!(find::<BossGanondrof>(&w, |_| true).is_empty() && find::<EnfHG>(&w, |_| true).is_empty());
    let warps = find::<DoorWarp1>(&w, |d| d.actor.params == WARP_DUNGEON_ADULT);
    assert_eq!(warps.len(), 1);
    assert_eq!(w.actors.actor(warps[0]).unwrap().home_pos, CENTER);
    let hearts: Vec<_> = w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|x| x.id == ACTOR_ITEM_B_HEART).map(|x| x.home_pos).collect();
    assert_eq!(hearts, [Vec3::new(214.0, -33.0, -3315.0)]);
}

#[test]
fn he_waits_under_the_floor_with_ganondorfs_face() {
    let Some(a) = assets() else { return };
    let w = enter(&a, "forest-bow", |_| {});
    let (b, h) = pair(&w);
    let (x, y) = (boss(&w, b), horse(&w, h));
    // params 0xFFFF become GND_REAL_BOSS; 30 health, not targetable, Navi's 0x2B; the horse with
    // his params, idle 267 under the middle, he on it (BossGanondrof_Intro).
    assert_eq!((x.action, x.actor.col_chk_info.health, x.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (gnd::Action::Intro, 30, 0));
    assert_eq!((x.actor.navi_enemy_id, x.fly_mode, x.death_state), (0x2B, GND_FLY_PAINTING, NOT_DEAD));
    assert!(x.light_node.is_some());
    assert_eq!((y.action, y.cutscene_state, y.actor.params), (fhg::Action::Intro, INTRO_WAIT, GND_REAL_BOSS));
    assert_eq!(y.actor.world_pos, CENTER - Vec3::Y * 267.0);
    assert_eq!(x.actor.world_pos, y.actor.world_pos);
    assert!(w.flags.get_switch(0x14) && !w.flags.get_switch(0x23));
    // His draw: the face in place of the mask, segment 8's env (his eyes' brightness and alpha) 0;
    // the horse's skin; both in a fog of their own.
    let p = pack().unwrap();
    for n in gnd::bakes().iter().chain(&fhg::bakes()).chain(&oot_actors::en_fhg_fire::bakes()) {
        assert!(p.bake(&n.name).is_ok(), "{}", n.name);
    }
    let (opa, xlu) = drawn(&w, b);
    assert_eq!((opa.len(), xlu.len()), (1, 0));
    assert_eq!(opa[0].mesh.name, keys::bake("Boss_Ganondrof/body_face"));
    assert!(opa[0].params.texture_images.is_empty() && opa[0].params.fog.is_some());
    let (opa, _) = drawn(&w, h);
    assert_eq!((opa.len(), &opa[0].mesh.name), (1, &keys::bake("En_fHG/horse")));
    assert!(opa[0].params.fog.is_some() && opa[0].bones.len() > 1);
}

#[test]
fn the_intro_runs_from_the_bars_to_the_paintings() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "forest-bow", |_| {});
    let (b, h) = pair(&w);
    let state = |w: &PlayState| horse(w, h).cutscene_state;
    // INTRO_WAIT: within 150 of the middle; INTRO_READY: then within 100 of 315 south of it.
    w.place_player(CENTER + Vec3::new(0.0, 0.0, 315.0), 0);
    idle(&mut w, 3);
    assert_eq!(state(&w), INTRO_WAIT, "not from the way in");
    w.place_player(CENTER + Vec3::new(149.0, 0.0, 0.0), 0);
    idle(&mut w, 1);
    assert_eq!(state(&w), INTRO_READY);
    idle(&mut w, 3);
    assert_eq!(state(&w), INTRO_READY);
    w.place_player(CENTER + Vec3::new(0.0, 0.0, 220.0), 0);
    idle(&mut w, 1);
    assert_eq!(state(&w), INTRO_START);
    idle(&mut w, 1);
    // INTRO_START falls into INTRO_FENCE: frame 0 of the cutscene.
    assert_eq!((state(&w), horse(&w, h).timers[0]), (INTRO_FENCE, 60));
    assert!(w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE) && w.flags.get_switch(0x23));
    assert!(seq_queued(&w, seq_cmd1(0, 1)));
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    let link = w.actors.actor(w.player.unwrap()).unwrap();
    assert_eq!((link.world_pos.x, link.world_pos.z), (14.0, -3160.0));
    assert_eq!(horse(&w, h).actor.world_pos.y, -40.0);
    assert!(bars_up(&w).is_empty());

    let mut changes = Vec::new();
    let (mut bars, mut title, mut mask, mut warp, mut free) = (None, None, None, None, None);
    let mut last = state(&w);
    for f in 1..=800 {
        idle(&mut w, 1);
        if state(&w) != last {
            last = state(&w);
            changes.push((last, f));
        }
        if !bars_up(&w).is_empty() {
            bars.get_or_insert(f);
        }
        if w.title_ctx.texture.as_deref().is_some_and(|t| t.contains("object_fhg")) {
            title.get_or_insert(f);
        }
        if !boss(&w, b).mask_off {
            mask.get_or_insert(f);
        }
        if !fires(&w, FHGFIRE_WARP_RETREAT).is_empty() {
            warp.get_or_insert(f);
        }
        if w.active_cam_id == CAM_ID_MAIN {
            free = Some(f);
            break;
        }
    }
    // Each state's timer, the last one's frame the next's first: 60, 80, 50, INTRO_CUT one frame,
    // the laugh from 250 down to 2, the title 100. The retreat: 10 a frame at most, reached by
    // 0.05 a frame, over 399.5: 105 in 21 frames, 30 more to its end. Then 75 to the main camera.
    assert_eq!(changes, [(INTRO_BACK, 60), (INTRO_REVEAL, 140), (INTRO_CUT, 190), (INTRO_LAUGH, 191), (INTRO_TITLE, 439), (INTRO_RETREAT, 539), (INTRO_FINISH, 590)]);
    assert_eq!(free, Some(665));
    // The bars at the fence's 25, his name at the title's 75.
    assert_eq!((bars, title), (Some(35), Some(464)));
    // FHG_LIGHTNING at the laugh's 100 (341): his timers[1] 40 the frame after or that one; the
    // mask on at 20.
    assert!(mask.is_some_and(|m| (361..=363).contains(&m)), "{mask:?}");
    // Within 300 of the painting: 99.5 done, by the 21st frame of the retreat (95 then 105).
    assert_eq!(warp, Some(560));
    assert!(seq_queued(&w, start_seq(0, 0, NA_BGM_OPENING_GANON)) && seq_queued(&w, start_seq(0, 0, NA_BGM_BOSS)));
    let bars = bars_up(&w)[0];
    assert_eq!(w.actors.actor(bars).unwrap().id, ACTOR_DOOR_SHUTTER);
    // EnfHG_Retreat, in the painting; he's in BossGanondrof_Paintings; his next ride when the 140
    // from INTRO_FINISH are over.
    assert_eq!((horse(&w, h).action, boss(&w, b).action), (fhg::Action::Retreat, gnd::Action::Paintings));
    let (opa, _) = drawn(&w, b);
    assert_eq!(opa[0].mesh.name, keys::bake("Boss_Ganondrof/body"));
    assert_eq!(opa[0].params.segments.as_ref().unwrap().env[0x0B], Some([255, 255, 255, 255]), "his eyes lit");
    idle(&mut w, 65);
    assert_eq!(horse(&w, h).action, fhg::Action::Approach);
}

#[test]
fn a_second_try_has_no_cutscene() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "forest-bow", |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE));
    let (b, h) = pair(&w);
    w.place_player(CENTER, 0);
    idle(&mut w, 1);
    w.place_player(CENTER + Vec3::new(0.0, 0.0, 220.0), 0);
    idle(&mut w, 1);
    assert_eq!((horse(&w, h).cutscene_state, horse(&w, h).timers[0]), (INTRO_START, 57));
    // The bars at 55, the music at 51, a painting at 0; the main camera all along.
    idle(&mut w, 1);
    assert!(bars_up(&w).is_empty());
    idle(&mut w, 1);
    assert_eq!(bars_up(&w).len(), 1);
    idle(&mut w, 3);
    assert!(!seq_queued(&w, start_seq(0, 0, NA_BGM_BOSS)));
    idle(&mut w, 1);
    assert!(seq_queued(&w, start_seq(0, 0, NA_BGM_BOSS)));
    idle(&mut w, 50);
    assert_eq!((horse(&w, h).action, boss(&w, b).action), (fhg::Action::Intro, gnd::Action::Intro));
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
    idle(&mut w, 1);
    assert_eq!((horse(&w, h).action, boss(&w, b).action), (fhg::Action::Approach, gnd::Action::Paintings));
    // GND_MASK_OFF is only cleared in the cutscene, but the draw asks for BossGanondrof_Intro too.
    assert!(boss(&w, b).mask_off);
    assert_eq!(drawn(&w, b).0[0].mesh.name, keys::bake("Boss_Ganondrof/body"));
}

#[test]
fn he_comes_from_a_painting_towards_the_opposite_one() {
    let Some(a) = assets() else { return };
    // sPaintings: north, then round by the west; 1.3 times out from (10, -3325), 60 + 120 up
    // (inPaintingPos 60 + 0), facing the middle.
    let places = [(0.0, -315.0, 0x0000), (-260.0, -145.0, 0x2AAA), (-260.0, 165.0, 0x5554), (0.0, 315.0, 0x7FFE), (260.0, 155.0, 0xAAA8), (260.0, -155.0, 0xD552)];
    let (mut w, _, h) = riding(&a, 0);
    for (i, &(x, z, yaw)) in places.iter().enumerate() {
        with_actor::<EnfHG>(&mut w, h, |e, play| e.setup_approach(play, i as i16));
        let e = horse(&w, h);
        let j = (i + 3) % 6;
        assert_eq!((e.cur_painting, e.target_painting, e.actor.world_rot.y), (i as i16, j as i16, yaw as u16 as i16));
        near(e.actor.world_pos, Vec3::new(1.3 * x + 10.0, 180.0, 1.3 * z - 3325.0));
        near(e.in_painting_pos, Vec3::new(1.3 * places[j].0 + 10.0, 60.0, 1.3 * places[j].1 - 3325.0));
        assert_eq!((e.actor.scale, e.timers[0]), (Vec3::new(0.002, 0.002, 0.001), 100));
    }
}

#[test]
fn a_false_one_comes_from_another_painting_and_turns_back() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = riding(&a, 0);
    // EnfHG_Retreat over, his rider on it: a new painting, and a false one from any other.
    let mut seen = [false; 6];
    for _ in 0..24 {
        let e = horse_mut(&mut w, h);
        (e.action, e.timers[0]) = (fhg::Action::Retreat, 1);
        update(&mut w, h);
        let e = horse(&w, h);
        assert_eq!(e.action, fhg::Action::Approach);
        let real = e.cur_painting;
        let fake = e.actor.child.expect("a false one");
        let x = boss(&w, fake);
        let i = x.actor.params - GND_FAKE_BOSS;
        assert!((0..6).contains(&i) && i != real, "{i} {real}");
        assert_eq!((x.action, x.light_node.is_some()), (gnd::Action::Paintings, false));
        seen[real as usize] = true;
        let mount = x.actor.child.unwrap();
        assert_eq!((horse(&w, mount).action, horse(&w, mount).cur_painting), (fhg::Action::Approach, i));
        boss_mut(&mut w, fake).kill_actor = true;
        horse_mut(&mut w, mount).kill_actor = true;
        idle(&mut w, 1);
        assert!(w.actors.actor(fake).is_none_or(|x| x.killed) && w.actors.actor(mount).is_none_or(|x| x.killed));
    }
    assert!(seen.iter().filter(|&&s| s).count() >= 4, "{seen:?}");
    // One left alone: 100 frames nearer, then turned round and away for 140, and gone.
    let e = horse_mut(&mut w, h);
    (e.action, e.timers[0]) = (fhg::Action::Retreat, 1);
    update(&mut w, h);
    let fake = horse(&w, h).actor.child.unwrap();
    let mount = boss(&w, fake).actor.child.unwrap();
    // The real pair stopped, for its strike not to reach Link.
    horse_mut(&mut w, h).timers[0] = i16::MAX;
    idle(&mut w, 99);
    assert_eq!(horse(&w, mount).action, fhg::Action::Approach);
    idle(&mut w, 1);
    assert_eq!((horse(&w, mount).action, horse(&w, mount).timers[0]), (fhg::Action::Retreat, 140));
    idle(&mut w, 20);
    // approach_s to 0x8000, a fifth of the way at most 2000 a frame.
    let turn = horse(&w, mount).turn_rot as u16 as i32;
    assert!((turn - 0x8000).abs() < 0x1000, "{turn:#x}");
    idle(&mut w, 119);
    assert!(!boss(&w, fake).actor.killed);
    idle(&mut w, 2);
    assert_eq!(find::<BossGanondrof>(&w, |_| true), [b]);
    assert_eq!(find::<EnfHG>(&w, |_| true), [h]);
}

#[test]
fn the_real_one_rides_across_and_strikes() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = riding(&a, 1);
    // EnfHG_Approach: 100 frames; EnfHG_Attack: 40 more in the painting's warp.
    idle(&mut w, 100);
    assert_eq!((horse(&w, h).action, horse(&w, h).timers[0]), (fhg::Action::Attack, 40));
    assert_eq!(fires(&w, FHGFIRE_WARP_EMERGE).len(), 1);
    idle(&mut w, 38);
    assert_eq!(boss(&w, b).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    // Its last frame but one: FHG_RAISE_SPEAR (he's targetable, a light at his spear), 50 to go.
    idle(&mut w, 1);
    assert_ne!(boss(&w, b).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    let light = fires(&w, FHGFIRE_SPEAR_LIGHT);
    assert_eq!(light.len(), 1);
    // 26 on, timers[1] is 24: the lightning, 125 over the horse.
    idle(&mut w, 25);
    assert!(fires(&w, FHGFIRE_LIGHTNING_STRIKE).is_empty());
    idle(&mut w, 1);
    let strike = fires(&w, FHGFIRE_LIGHTNING_STRIKE)[0];
    // EnFhgFire_LightningStrike: 7 frames down, the burst under it and the room lit.
    until(&mut w, 1, |w| fire(w, strike).fire_mode == STRIKE_BURST);
    idle(&mut w, 6);
    assert!(fires(&w, FHGFIRE_LIGHTNING_BURST).is_empty());
    let y = w.actors.actor(strike).unwrap().world_pos.y;
    idle(&mut w, 1);
    let burst = fires(&w, FHGFIRE_LIGHTNING_BURST);
    assert_eq!((burst.len(), w.actors.actor(strike).unwrap().world_pos.y), (1, y - 200.0));
    // world.rot.x 500: 5 big, its cylinder 65.
    let f = fire(&w, burst[0]);
    assert_eq!((f.burst_scale, f.collider.dim.radius, f.collider.dim.height), (5.0, 65, 65));
    // Its first update the frame after (a new actor goes before the one that spawned it): its flare.
    idle(&mut w, 1);
    assert!(w.env_statics.custom_lens_flare.is_some());
    // 7 after the burst, eight trails and eight shocks from there; the shocks 30 a frame out to the
    // walls.
    idle(&mut w, 5);
    let shocks = |w: &PlayState| fires(w, FHGFIRE_LIGHTNING_SHOCK).len();
    assert_eq!(shocks(&w), 0);
    idle(&mut w, 1);
    assert_eq!(shocks(&w), 8);
    assert_eq!(find::<EnFhgFire>(&w, |f| f.actor.params >= FHGFIRE_LIGHTNING_TRAIL).len(), 8);
    // Within 350 of the painting he can't be hit; within 300 its warp opens; there, away again.
    until(&mut w, 40, |w| horse(w, h).action == fhg::Action::Retreat);
    assert!(horse(&w, h).boss_gnd_in_painting);
    assert_eq!(fires(&w, FHGFIRE_WARP_RETREAT).len(), 1);
    idle(&mut w, 1);
    assert_eq!(boss(&w, b).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    idle(&mut w, 45);
    assert_eq!((shocks(&w), fires(&w, FHGFIRE_LIGHTNING_STRIKE).len(), fires(&w, FHGFIRE_LIGHTNING_BURST).len()), (0, 0, 0));
    assert!(w.env_statics.custom_lens_flare.is_none());
    assert_eq!(w.env_ctx.light_setting_override, 0);
}

#[test]
fn an_arrow_as_he_rides_sends_him_back_and_at_24_off_his_horse() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = riding(&a, 0);
    idle(&mut w, 100 + 45);
    assert!(!horse(&w, h).boss_gnd_in_painting);
    // A sword doesn't count on his horse; an arrow is 2 whatever its own damage, 10 frames' grace,
    // the horse's hitTimer 20.
    hit_boss(&mut w, b, cc::DMG_SLASH_MASTER);
    assert_eq!((boss(&w, b).actor.col_chk_info.health, boss(&w, b).invinc_timer), (30, 0));
    let from = sfx_len(&w);
    hit_boss(&mut w, b, cc::DMG_ARROW_FIRE);
    assert_eq!((boss(&w, b).actor.col_chk_info.health, boss(&w, b).invinc_timer, horse(&w, h).hit_timer), (28, 10, 20));
    assert!(sfx_since(&w, from, NA_SE_EN_FANTOM_DAMAGE));
    hit_boss(&mut w, b, cc::DMG_ARROW_NORMAL);
    assert_eq!(boss(&w, b).actor.col_chk_info.health, 28, "not again at once");
    // EnfHG_Damage: stopped in 10 frames, then back to the painting it came from, and he rides on.
    idle(&mut w, 1);
    assert_eq!(horse(&w, h).action, fhg::Action::Damage);
    until(&mut w, 200, |w| horse(w, h).action == fhg::Action::Retreat);
    let e = horse(&w, h);
    assert_eq!((e.target_painting, e.cur_painting, e.drawn), (0, 0, true));
    assert!((e.actor.world_pos.z - (1.3 * -315.0 - 3325.0)).abs() < 0.01);
    assert_eq!(boss(&w, b).fly_mode, GND_FLY_PAINTING);

    // At 26, one more: he leaves the horse, which gallops off alone and is gone.
    with_actor::<EnfHG>(&mut w, h, |x, play| x.setup_approach(play, 0));
    idle(&mut w, 100 + 45);
    boss_mut(&mut w, b).actor.col_chk_info.health = 26;
    hit_boss(&mut w, b, cc::DMG_ARROW_NORMAL);
    let from = sfx_len(&w);
    until(&mut w, 200, |w| horse(w, h).action == fhg::Action::Retreat);
    // BossGanondrof_Paintings the same frame: BossGanondrof_Neutral for 100 frames, his collider
    // smaller, Navi's other text.
    let x = boss(&w, b);
    assert_eq!((x.fly_mode, x.action, x.actor.navi_enemy_id), (GND_FLY_NEUTRAL, gnd::Action::Neutral, 0x1A));
    assert_eq!((x.body_collider.dim.radius, x.body_collider.dim.height, x.body_collider.dim.y_shift), (20, 60, -33));
    assert!(sfx_since(&w, from, NA_SE_EN_FANTOM_LAUGH));
    assert!(x.timers[0] >= 99, "{}", x.timers[0]);
    horse_mut(&mut w, h).timers[0] = 2;
    idle(&mut w, 2);
    assert_eq!((horse(&w, h).action, horse(&w, h).drawn), (fhg::Action::Done, false));
    assert!(drawn(&w, h).0.is_empty());
}

#[test]
fn he_throws_at_link_and_the_sword_sends_it_back() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = floating(&a);
    // The volley's throw: GND_FLY_VOLLEY's 60 frames over.
    let x = boss_mut(&mut w, b);
    (x.fly_mode, x.timers[0]) = (GND_FLY_VOLLEY, 0);
    idle(&mut w, 1);
    let x = boss(&w, b);
    assert_eq!((x.action, x.fly_mode, x.throw_count, x.action_state, x.throw_frame), (gnd::Action::Throw, GND_FLY_RETURN, 1, THROW_NORMAL, 25));
    let n = until(&mut w, 40, |w| !fires(w, FHGFIRE_ENERGY_BALL).is_empty());
    assert!((25..=26).contains(&n), "Animation_OnFrame 25: {n}");
    let h = fires(&w, FHGFIRE_ENERGY_BALL)[0];
    assert_eq!(w.actors.actor(h).unwrap().parent, Some(b));
    assert!(fire(&w, h).light_node.is_some());
    // Hit by a slash (from the frame's collision check): back at him, 1 faster, light blue.
    let p = w.player;
    let from = sfx_len(&w);
    let speed = fire(&w, h).actor.speed_xz;
    assert_eq!(speed, 8.0);
    hit(p, &mut ball_mut(&mut w, h).collider, cc::DMG_SLASH_MASTER);
    update(&mut w, h);
    let f = fire(&w, h);
    assert_eq!((f.fire_mode, f.actor.speed_xz, f.return_count), (FHGFIRE_LIGHT_BLUE, 9.0, 1));
    assert!(sfx_since(&w, from, NA_SE_IT_SWORD_REFLECT_MG));
    let d = boss(&w, b).target_pos - f.actor.world_pos;
    assert!((oot_game::camera::f_atan2f(d.x, d.z) - f.actor.world_rot.y as f32 * std::f32::consts::PI / 32768.0).abs() < 0.2);
    // Within 150 + 8 frames of him (GND_FLY_RETURN): he swings, and 8 frames on it's green and at
    // Link, 2 faster.
    let near_him = boss(&w, b).target_pos + Vec3::new(200.0, 0.0, 0.0);
    ball_mut(&mut w, h).actor.world_pos = near_him;
    update(&mut w, h);
    assert_eq!((fire(&w, h).fire_mode, fire(&w, h).timer), (FHGFIRE_LIGHT_REFLECT, 8));
    assert!(boss(&w, b).return_success);
    ball_mut(&mut w, h).actor.speed_xz = 0.0;
    for _ in 0..7 {
        update(&mut w, h);
    }
    assert_eq!(fire(&w, h).fire_mode, FHGFIRE_LIGHT_REFLECT);
    update(&mut w, h);
    assert_eq!((fire(&w, h).fire_mode, fire(&w, h).actor.speed_xz), (FHGFIRE_LIGHT_GREEN, 2.0));
}

#[test]
fn a_spin_a_bottle_and_a_shield() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = floating(&a);
    let p = w.player;
    let far = CENTER + Vec3::new(-200.0, 200.0, 0.0);
    // Thrown out of the volley: 15 fast, whatever the blow, its aim off by up to 0x1000 each way.
    let h = ball(&mut w, b, far);
    hit(p, &mut ball_mut(&mut w, h).collider, cc::DMG_SLASH_MASTER);
    update(&mut w, h);
    assert_eq!((fire(&w, h).fire_mode, fire(&w, h).actor.speed_xz, fire(&w, h).return_count), (FHGFIRE_LIGHT_BLUE, 15.0, 0));
    ball_mut(&mut w, h).actor.killed = true;
    // In the volley a spin attack: 20 fast, its count 4.
    boss_mut(&mut w, b).fly_mode = GND_FLY_RETURN;
    let h = ball(&mut w, b, far);
    hit(p, &mut ball_mut(&mut w, h).collider, cc::DMG_SPIN_MASTER);
    w.player_mut().melee_weapon_animation = 24;
    update(&mut w, h);
    assert_eq!((fire(&w, h).fire_mode, fire(&w, h).actor.speed_xz, fire(&w, h).return_count), (FHGFIRE_LIGHT_BLUE, 20.0, 4));
    ball_mut(&mut w, h).actor.killed = true;
    // A bottle swung at it within 25 of Link's middle, him facing Phantom Ganon.
    let yaw = boss(&w, b).actor.yaw_towards_player.wrapping_add(i16::MIN);
    w.place_player(ASIDE, yaw);
    let mid = ASIDE + Vec3::Y * 40.0;
    let h = ball(&mut w, b, mid + Vec3::Y * 20.0);
    w.player_mut().state1 |= oot_actors::player::STATE1_1;
    update(&mut w, h);
    let f = fire(&w, h);
    // meleeWeaponAnimation is the spin's still: not for a bottle.
    assert_eq!((f.fire_mode, f.actor.speed_xz, f.return_count, f.kill_timer), (FHGFIRE_LIGHT_BLUE, 9.0, 1, 0));
    ball_mut(&mut w, h).actor.killed = true;
    // Facing away it hits him: a burst (world.rot.x 200) at his feet, and he's knocked back.
    w.place_player(ASIDE, yaw.wrapping_add(i16::MIN));
    let h = ball(&mut w, b, mid + Vec3::Y * 20.0);
    w.player_mut().state1 |= oot_actors::player::STATE1_1;
    update(&mut w, h);
    let f = fire(&w, h);
    assert_eq!((f.kill_timer, f.drawn), (30, false));
    assert_eq!(boss(&w, b).fly_mode, GND_FLY_NEUTRAL);
    let burst = fires(&w, FHGFIRE_LIGHTNING_BURST);
    assert_eq!((burst.len(), fire(&w, burst[0]).burst_scale), (1, 2.0));
    assert_eq!((w.player().knockback_type, w.player().knockback_damage), (oot_actors::player::PLAYER_KNOCKBACK_LARGE_ELECTRIFIED, 0x10));
    // The shield: it breaks, no harm.
    let h = ball(&mut w, b, far);
    hit(p, &mut ball_mut(&mut w, h).collider, cc::DMG_SHIELD);
    let from = sfx_len(&w);
    update(&mut w, h);
    assert_eq!((fire(&w, h).kill_timer, fire(&w, h).fire_mode, fires(&w, FHGFIRE_LIGHTNING_BURST).len()), (30, FHGFIRE_LIGHT_GREEN, 1));
    assert!(sfx_since(&w, from, NA_SE_IT_SHIELD_REFLECT_MG));
    for _ in 0..30 {
        update(&mut w, h);
    }
    assert!(w.actors.actor(h).unwrap().killed);
}

#[test]
fn his_ball_back_stuns_him_and_the_sword_hurts_him_there() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = floating(&a);
    // Its first return: returnCount 1. Not health: BossGanondrof_Stunned for 50 frames.
    let at = boss(&w, b).target_pos;
    let f = ball(&mut w, b, at);
    let e = ball_mut(&mut w, f);
    (e.fire_mode, e.actor.speed_xz) = (FHGFIRE_LIGHT_BLUE, 0.0);
    update(&mut w, f);
    assert_eq!((boss(&w, b).return_count, fire(&w, f).kill_timer), (1, 30));
    update(&mut w, b);
    let x = boss(&w, b);
    assert_eq!((x.action, x.timers[0], x.invinc_timer, x.actor.col_chk_info.health, x.return_count), (gnd::Action::Stunned, 50, 10, 24, 0));
    assert_eq!((x.shock_timer, horse(&w, h).hit_timer), (59, 20));
    assert!(w.effect_ss.table.iter().any(|e| e.life > -1 && e.ty == oot_game::effect::EFFECT_SS_FHG_FLASH));
    // On the floor (5) he kneels, and the hookshot reaches him.
    boss_mut(&mut w, b).actor.world_pos.y = 5.0;
    idle(&mut w, 1);
    let x = boss(&w, b);
    assert_eq!((x.action_state, x.actor.velocity.y), (STUNNED_GROUND, 0.0));
    assert_ne!(x.actor.flags & oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER, 0);
    // The 10 frames' grace, then the Master Sword's slash 2, its jump 4, the hookshot nothing.
    boss_mut(&mut w, b).invinc_timer = 0;
    hit_boss(&mut w, b, cc::DMG_HOOKSHOT);
    assert_eq!((boss(&w, b).actor.col_chk_info.health, boss(&w, b).invinc_timer), (24, 0));
    let t = boss(&w, b).timers[0];
    hit_boss(&mut w, b, cc::DMG_SLASH_MASTER);
    // (his time on the floor goes on)
    assert_eq!((boss(&w, b).actor.col_chk_info.health, boss(&w, b).timers[0], boss(&w, b).invinc_timer), (22, t - 1, 10));
    boss_mut(&mut w, b).invinc_timer = 0;
    hit_boss(&mut w, b, cc::DMG_JUMP_MASTER);
    assert_eq!(boss(&w, b).actor.col_chk_info.health, 18);
    // An arrow's 2 can't take his last 2.
    let x = boss_mut(&mut w, b);
    (x.invinc_timer, x.actor.col_chk_info.health) = (0, 2);
    hit_boss(&mut w, b, cc::DMG_EXPLOSIVE);
    assert_eq!((boss(&w, b).actor.col_chk_info.health, boss(&w, b).action), (2, gnd::Action::Stunned));
    // Up again: 30 frames, and 30 of rising faster.
    boss_mut(&mut w, b).timers[0] = 0;
    update(&mut w, b);
    let x = boss(&w, b);
    assert_eq!((x.action, x.fly_mode, x.timers[0], x.timers[2]), (gnd::Action::Neutral, GND_FLY_NEUTRAL, 29, 29));
    // A second return and on: 120 frames.
    let x = boss_mut(&mut w, b);
    (x.invinc_timer, x.return_count) = (0, 2);
    update(&mut w, b);
    assert_eq!(boss(&w, b).timers[0], 120);
}

#[test]
fn in_the_air_he_shrugs_arrows_off_and_blocks_a_swing() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = floating(&a);
    hit_boss(&mut w, b, cc::DMG_ARROW_NORMAL);
    let x = boss(&w, b);
    assert_eq!((x.action, x.actor.col_chk_info.health, x.invinc_timer), (gnd::Action::Neutral, 24, 0));
    // player->unk_A73 (a swing begun): BossGanondrof_Block for 10 frames, his collider metal.
    w.player_mut().unk_A73 = 4;
    update(&mut w, b);
    assert_eq!((boss(&w, b).action, boss(&w, b).timers[0]), (gnd::Action::Block, 9));
    w.player_mut().unk_A73 = 0;
    update(&mut w, b);
    assert_eq!(boss(&w, b).body_collider.base.col_type, cc::COL_MATERIAL_METAL);
    for _ in 0..8 {
        assert_eq!(boss(&w, b).action, gnd::Action::Block);
        update(&mut w, b);
    }
    update(&mut w, b);
    let x = boss(&w, b);
    assert_eq!((x.action, x.timers[0], x.fly_mode), (gnd::Action::Neutral, 9, GND_FLY_NEUTRAL));
}

#[test]
fn his_charge() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = floating(&a);
    let x = boss_mut(&mut w, b);
    (x.fly_mode, x.timers[0]) = (GND_FLY_CHARGE, 0);
    x.actor.world_pos = CENTER + Vec3::new(-200.0, 100.0, 0.0);
    idle(&mut w, 1);
    assert_eq!((boss(&w, b).action, boss(&w, b).action_state, boss(&w, b).timers[0]), (gnd::Action::Charge, CHARGE_WINDUP, 19));
    // 20 frames of winding up (the frame that set it counts one), then off at him: 0.5 faster a
    // frame, 10 at most, a light at his spear every eighth.
    idle(&mut w, 18);
    assert_eq!(boss(&w, b).action_state, CHARGE_WINDUP);
    until(&mut w, 2, |w| boss(w, b).action_state == CHARGE_START);
    let from = boss(&w, b).actor.world_pos;
    idle(&mut w, 8);
    let x = boss(&w, b);
    assert!(x.actor.speed_xz > 3.0 && x.actor.world_pos.x > from.x + 5.0, "{} {}", x.actor.speed_xz, x.actor.world_pos);
    assert!(x.actor.world_pos.y < from.y);
    assert!(!fires(&w, FHGFIRE_SPEAR_LIGHT).is_empty());
    assert_eq!(x.body_collider.base.col_type, cc::COL_MATERIAL_METAL);
    // By Link (100) or 280 out: past him and to a stop, then as before.
    until(&mut w, 80, |w| boss(w, b).action_state == CHARGE_FINISH);
    until(&mut w, 80, |w| boss(w, b).action == gnd::Action::Neutral);
    assert_eq!(boss(&w, b).fly_mode, GND_FLY_NEUTRAL);
}

#[test]
fn the_death_ends_at_the_warp() {
    let Some(a) = assets() else { return };
    let (mut w, b, h) = floating(&a);
    let x = boss_mut(&mut w, b);
    x.actor.col_chk_info.health = 2;
    x.actor.world_pos = CENTER + Vec3::Y * 38.0;
    x.action = gnd::Action::Stunned;
    x.timers[0] = 40;
    w.actors.actor_mut(b).unwrap().teleported = true;
    let p = w.player;
    let from = sfx_len(&w);
    hit(p, &mut boss_mut(&mut w, b).body_collider, cc::DMG_SLASH_MASTER);
    idle(&mut w, 1);
    assert_eq!((boss(&w, b).action, boss(&w, b).death_state), (gnd::Action::Death, DEATH_START));
    assert!(sfx_since(&w, from, NA_SE_EN_FANTOM_DEAD) && seq_queued(&w, seq_cmd1(0, 1)));
    assert_eq!(boss(&w, b).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    idle(&mut w, 1);
    // DEATH_THROES from here (frame 0): 150, DEATH_WARP 350, _SCREAM 50, _DISINTEGRATE 40,
    // _FINISH 250; the timers count down after the update, so the frame that sees 0 is the
    // timer's own length later. Enemy_StartFinishingBlow's freezeFlashTimer (5 at the blow, 4 after
    // this frame) stops the next 4 (Play_Update).
    const FREEZE: i32 = 4;
    assert_eq!((boss(&w, b).death_state, boss(&w, b).timers[0]), (DEATH_THROES, 149));
    assert_ne!(w.active_cam_id, CAM_ID_MAIN);
    let (mut changes, mut text, mut warp, mut blue, mut decay, mut gone) = (Vec::new(), None, None, None, None, None);
    let mut last = DEATH_THROES;
    let warps = |w: &PlayState| find::<DoorWarp1>(w, |d| d.actor.params == WARP_DUNGEON_ADULT);
    let mut f = 0;
    while w.actors.actor(b).is_some_and(|x| !x.killed) {
        f += 1;
        assert!(f < 1000);
        idle(&mut w, 1);
        if let Some(x) = w.actors.downcast::<BossGanondrof>(b).filter(|x| !x.actor.killed) {
            if x.death_state != last {
                last = x.death_state;
                changes.push((last, f));
            }
            if x.death_state == DEATH_FINISH && x.body_decay_index == 0x100 {
                if gone.is_none() {
                    gone = Some(f);
                    // His textures all erased.
                    let (opa, _) = drawn(&w, b);
                    assert_eq!(opa[0].mesh.name, keys::bake("Boss_Ganondrof/body_decay"));
                    let imgs = &opa[0].params.texture_images;
                    assert_eq!(imgs.len(), DECAY_TEXTURES.len());
                    for i in imgs {
                        assert!(i.image.rgba.iter().skip(3).step_by(4).all(|&a| a == 0), "{:#x}", i.source);
                    }
                }
            } else {
                assert!(gone.is_none());
            }
            if x.body_decay_flag && decay.is_none() {
                decay = Some(f);
                // Five steps of sDecayMaskLow: some texels gone, most not.
                let (opa, _) = drawn(&w, b);
                let clear: usize = opa[0].params.texture_images.iter().map(|i| i.image.rgba.iter().skip(3).step_by(4).filter(|&&a| a == 0).count()).sum();
                let all: usize = DECAY_TEXTURES.iter().map(|t| (t.1 * t.2) as usize).sum();
                assert!(clear < all / 4, "{clear} of {all}");
            }
        }
        if w.msg_ctx.text_id == 0x108E {
            text.get_or_insert(f);
        }
        if !fires(&w, FHGFIRE_WARP_DEATH).is_empty() {
            warp.get_or_insert(f);
        }
        if !warps(&w).is_empty() {
            blue.get_or_insert(f);
        }
    }
    assert_eq!(changes, [(DEATH_WARP, 150 + FREEZE), (DEATH_SCREAM, 500 + FREEZE), (DEATH_DISINTEGRATE, 550 + FREEZE), (DEATH_FINISH, 590 + FREEZE)]);
    assert!(decay.is_some_and(|d| d < 150));
    // Five steps a frame, 256 in all, from the scream's last frame (550: bodyDecayIndex put back to
    // 0, then that frame's five, sDecayMaskHigh's): the 52nd.
    assert_eq!(gone, Some(601 + FREEZE));
    // timers[1] 50 at 150: 1 at 199. The blue warp at _FINISH's 150: 690.
    assert_eq!((text, warp, blue), (Some(199 + FREEZE), Some(199 + FREEZE), Some(690 + FREEZE)));
    // 840 its end; he and the horse go the update after.
    assert_eq!(f, 841 + FREEZE);
    assert!(w.actors.actor(h).is_none_or(|x| x.killed));
    assert!(w.flags.get_clear(w.room_ctx.cur.num) && w.flags.get_switch(0x22));
    assert_eq!(w.active_cam_id, CAM_ID_MAIN);
    assert!(seq_queued(&w, start_seq(0, 0, NA_BGM_BOSS_CLEAR)));
    assert_eq!(w.actors.actor(warps(&w)[0]).unwrap().home_pos, CENTER);
    let hearts: Vec<_> = w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|x| x.id == ACTOR_ITEM_B_HEART).map(|x| x.home_pos).collect();
    assert_eq!(hearts, [Vec3::new(14.0, -33.0, -3115.0)]);
    assert_eq!(w.env_ctx.light_setting_override, 0);
}

#[test]
fn his_magics_draws() {
    let Some(a) = assets() else { return };
    let (mut w, b, _) = floating(&a);
    // A ball: one translucent list, white on green; light blue once sent back.
    let h = ball(&mut w, b, CENTER + Vec3::Y * 200.0);
    let (opa, xlu) = drawn(&w, h);
    assert_eq!((opa.len(), xlu.len(), &xlu[0].mesh.name), (0, 1, &keys::bake("En_Fhg_Fire/energy_ball")));
    let color = |c: &DrawCmd| (c.params.segments.as_ref().unwrap().prim[0x0E], c.params.segments.as_ref().unwrap().env[0x0E].unwrap());
    assert_eq!(color(&xlu[0]).1, [165, 255, 75, 0]);
    ball_mut(&mut w, h).fire_mode = FHGFIRE_LIGHT_BLUE;
    assert_eq!(color(&drawn(&w, h).1[0]).1, [0, 255, 255, 0]);
    // The lightning, the burst and the warp each their own; a shock none (its effects are).
    for (params, name) in [
        (FHGFIRE_LIGHTNING_STRIKE, "En_Fhg_Fire/lightning"),
        (FHGFIRE_LIGHTNING_TRAIL + 3, "En_Fhg_Fire/lightning"),
        (FHGFIRE_LIGHTNING_BURST, "En_Fhg_Fire/lightning_blast"),
        (FHGFIRE_SPEAR_LIGHT, "En_Fhg_Fire/energy_ball"),
        (FHGFIRE_WARP_DEATH, "En_Fhg_Fire/warp"),
    ] {
        let h = w.actor_spawn(ACTOR_EN_FHG_FIRE, CENTER, [0; 3], params).unwrap();
        assert_eq!(drawn(&w, h).1[0].mesh.name, keys::bake(name), "{params}");
        w.actors.actor_mut(h).unwrap().killed = true;
    }
    let h = w.actor_spawn(ACTOR_EN_FHG_FIRE, CENTER, [0; 3], FHGFIRE_LIGHTNING_SHOCK).unwrap();
    assert!(drawn(&w, h).1.is_empty() && !w.actors.get(h).unwrap().has_draw());
}
