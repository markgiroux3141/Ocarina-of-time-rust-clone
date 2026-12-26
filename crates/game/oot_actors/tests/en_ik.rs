//! The Iron Knuckle (`z_en_ik.c`) and Nabooru's armour (`z_demo_ik.c`) against the C: the Spirit
//! Temple's (`jyasinzou`) room 10, the silver one's 0x1901 at (-1250, 1003, 1476) facing -0x4000, by an
//! adult on `shadow-medallion`; and `jyasinboss`'s Nabooru, 0x0500 at (-1235, 0, 1268). No fight is
//! scripted: each case sets his state or a hit, or puts Link where it needs him, and runs a few frames.
//!
//! Expected values are worked out from the C in the comments. An actor's speed moves it 1.5 times as
//! far a frame (`R_UPDATE_RATE * 0.5`).

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use eng_input::pad::{BTN_A, BTN_B, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use oot_actors::demo_ik::{self, ACTOR_DEMO_IK, DemoIk};
use oot_actors::en_ik::{self, ACTOR_EN_IK, Action, CsDrawMode, EnIk};
use oot_actors::en_part::{ACTOR_EN_PART, BODYBREAK_STATUS_FINISHED};
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const HOME: Vec3 = Vec3::new(-1250.0, 1003.0, 1476.0);
const SWITCH: i32 = 0x19;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn enter(a: &Arc<GameAssets>, entrance: &str, prep: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    prep(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    w
}

fn find(w: &PlayState) -> Option<ActorHandle> {
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<EnIk>(h).is_some_and(|a| !a.actor.killed))
}

/// Room 10, Link 300 ahead of the throne.
fn throne(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_SPIRIT_TEMPLE_2", |_| ());
    idle(&mut w, 2);
    w.room_request(10);
    idle(&mut w, 1);
    w.room_change_done();
    let link = HOME - Vec3::X * 300.0;
    w.place_player(link, 0x4000);
    until(&mut w, 60, |w| find(w).is_some());
    w.place_player(link, 0x4000);
    idle(&mut w, 2);
    let h = find(&w).unwrap();
    (w, h)
}

/// Him up and about, idle at his place, his armour off or not.
fn up(a: &Arc<GameAssets>, broken: bool) -> (PlayState, ActorHandle) {
    let (mut w, h) = throne(a);
    let ik = ik_mut(&mut w, h);
    ik.armor_status_flag = broken;
    ik.draw_armor_flag = broken;
    ik.body_break.val = BODYBREAK_STATUS_FINISHED;
    if broken {
        ik.actor.col_chk_info.health = 10;
    }
    ik.setup_idle();
    (w, h)
}

#[track_caller]
fn ik(w: &PlayState, h: ActorHandle) -> &EnIk {
    w.actors.downcast(h).unwrap()
}
#[track_caller]
fn ik_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnIk {
    w.actors.downcast_mut(h).unwrap()
}

#[track_caller]
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        idle(w, 1);
    }
    panic!("not after {max} frames");
}

/// `until` through a scene, A put to its texts every tenth frame.
#[track_caller]
fn through(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) {
    for n in 0..max {
        if f(w) {
            return;
        }
        let pad = PadState { button: if n % 10 == 9 { BTN_A } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(PadState::default(), pad));
    }
    panic!("not after {max} frames");
}

fn with(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut EnIk, &mut PlayState)) {
    let mut a = w.actors.take(h).unwrap();
    w.cur_actor = Some(h);
    f(a.as_any_mut().downcast_mut().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// Link `d` ahead of him (behind: less than 0), facing him.
fn before(w: &mut PlayState, h: ActorHandle, d: f32) {
    let a = w.actors.actor(h).unwrap();
    let (p, yaw) = (a.world_pos, a.shape_rot.y);
    let turn = if d < 0.0 { 0 } else { -0x8000 };
    w.place_player(p + Vec3::new(eng_math::sin_s(yaw) * d, 0.0, eng_math::cos_s(yaw) * d), yaw.wrapping_add(turn));
}

/// A hit by Link on his body as the collision check leaves it.
fn hit(w: &mut PlayState, h: ActorHandle, reaction: u8, damage: u8) {
    let player = w.player;
    let ik = ik_mut(w, h);
    ik.body_collider.base.ac_flags |= AC_HIT;
    ik.body_collider.base.ac = player;
    ik.actor.col_chk_info.damage_reaction = reaction;
    ik.actor.col_chk_info.damage = damage;
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

fn draw(w: &PlayState, a: &dyn ActorImpl) -> DrawOut {
    let mut out = DrawOut::default();
    a.draw(&a.render_state(), w, &ViewInfo { eye: Vec3::ZERO, billboard: Mat4::IDENTITY }, &mut out);
    out
}

#[track_caller]
fn key(n: &str) -> MeshKey {
    assert!(pack().unwrap().bake(n).is_ok(), "{n}");
    MeshKey::named(keys::bake(n))
}

#[test]
fn he_sits_until_he_is_hit() {
    let Some(a) = assets() else { return };
    let (mut w, h) = throne(&a);
    // EnIk_InitImpl: 30 health, scale 0.012, an enemy, params down to the type; EnIk_SetupStandUp:
    // the stand-up's first frame, held.
    let k = ik(&w, h);
    assert_eq!((k.actor.params, k.switch_flag, k.actor.col_chk_info.health, k.actor.category), (1, SWITCH, 30, ACTORCAT_ENEMY));
    assert_eq!((k.actor.scale, k.actor.col_chk_info.mass, k.actor.navi_enemy_id), (Vec3::splat(0.012), MASS_HEAVY, 0x35));
    assert_ne!(k.actor.flags & ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER, 0);
    before(&mut w, h, 60.0);
    idle(&mut w, 20);
    let k = ik(&w, h);
    assert_eq!((k.action, k.skel.cur_frame, k.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (Action::StandUp, 0.0, 0));
    // Hit: sparks, no harm (EnIk_UpdateDamage leaves unk_2F8 3 alone), up at speed 1.
    before(&mut w, h, 300.0);
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 4);
    idle(&mut w, 1);
    let k = ik(&w, h);
    assert_eq!((k.actor.col_chk_info.health, k.skel.play_speed, sfx(&w, en_ik::NA_SE_EN_IRONNACK_ARMOR_HIT)), (30, 1.0, 1));
    ik_mut(&mut w, h).body_collider.base.ac_flags &= !AC_HIT;
    // NA_SE_EN_IRONNACK_WAKEUP as frame 5 comes, then the walk, to be targeted.
    until(&mut w, 120, |w| ik(w, h).action == Action::WalkOrRun);
    assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_WAKEUP), 1);
    assert_ne!(ik(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
}

#[test]
fn the_types_and_what_keeps_him_away() {
    let Some(a) = assets() else { return };
    let (mut w, _) = throne(&a);
    let p = HOME - Vec3::X * 150.0;
    // Black and white: standing, on the stand-up's last frame but one.
    for ty in [2, 3] {
        let h = w.actor_spawn(ACTOR_EN_IK, p, [0; 3], 0x3000 | ty).unwrap();
        let k = ik(&w, h);
        assert_eq!((k.actor.params, k.skel.cur_frame), (ty, k.skel.end_frame - 1.0));
    }
    let there = |w: &mut PlayState, params: i16| w.actor_spawn(ACTOR_EN_IK, p, [0; 3], params).ok().is_some_and(|h| w.actors.actor(h).is_some_and(|a| !a.killed));
    // His switch set: not there. Without one (0xFF): once the room's cleared, but for Nabooru.
    w.flags.set_switch(0x30);
    assert!(!there(&mut w, 0x3001));
    w.save.set_event_chk_inf(en_ik::EVENTCHKINF_3B);
    assert!(there(&mut w, 0xFF01u16 as i16));
    w.flags.set_clear(w.room_ctx.cur.num);
    assert!(!there(&mut w, 0xFF01u16 as i16) && there(&mut w, 0xFF00u16 as i16));
    // Nabooru beaten: gone.
    w.save.set_event_chk_inf(en_ik::EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE);
    assert!(!there(&mut w, 0xFF00u16 as i16));
}

#[test]
fn he_walks_in_his_armour_and_runs_without() {
    let Some(a) = assets() else { return };
    for (broken, speed, step) in [(false, 0.9, 0x320), (true, 2.5, 0x4B0)] {
        let (mut w, h) = up(&a, broken);
        // Idle with Link 300 off: on to him at once (EnIk_SetupWalkOrRun).
        idle(&mut w, 1);
        assert_eq!((ik(&w, h).action, ik(&w, h).actor.speed_xz), (Action::WalkOrRun, speed));
        assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_DASH), broken as usize);
        let from = ik(&w, h).actor.world_pos;
        idle(&mut w, 4);
        let moved = (ik(&w, h).actor.world_pos - from).length();
        assert!((moved - speed * 1.5 * 4.0).abs() < 0.2, "{moved}");
        // Turned away, he comes round by the step a frame.
        let yaw = ik(&w, h).actor.shape_rot.y;
        let k = ik_mut(&mut w, h);
        (k.actor.shape_rot.y, k.actor.world_rot.y) = (yaw.wrapping_add(0x3000), yaw.wrapping_add(0x3000));
        idle(&mut w, 1);
        assert_eq!(ik(&w, h).actor.shape_rot.y, yaw.wrapping_add(0x3000 - step));
    }
}

#[test]
fn within_100_he_chops_or_swings_by_the_frame() {
    let Some(a) = assets() else { return };
    // gameplayFrames odd: the chop; even: the two swings (EnIk_Idle).
    let mut seen = Vec::new();
    for wait in 0..2 {
        let (mut w, h) = up(&a, false);
        idle(&mut w, wait);
        before(&mut w, h, 80.0);
        ik_mut(&mut w, h).setup_idle();
        idle(&mut w, 1);
        seen.push(ik(&w, h).action);
    }
    seen.sort_by_key(|a| *a as u8);
    assert_eq!(seen, [Action::VerticalAttack, Action::DoubleHorizontalAttack]);
}

#[test]
fn his_chop_costs_four_hearts_and_sticks_in_the_ground() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    before(&mut w, h, 60.0);
    w.save.health = 0x90;
    ik_mut(&mut w, h).setup_vertical_attack();
    // The quad's on past frame 17 (1.5 a frame): its 0x40, by Link's own cylinder (he updates first).
    until(&mut w, 20, |w| w.save.health != 0x90);
    idle(&mut w, 2);
    assert_eq!(w.save.health, 0x90 - 64);
    assert!(ik(&w, h).skel.cur_frame > 17.0);
    // Into the ground, the axe stuck for its animation, then pulled out and idle.
    before(&mut w, h, 300.0);
    until(&mut w, 20, |w| ik(w, h).action == Action::PullOutAxe);
    assert_eq!((sfx(&w, en_ik::NA_SE_EN_IRONNACK_SWING_AXE), sfx(&w, en_ik::NA_SE_EN_IRONNACK_HIT_GND), sfx(&w, en_ik::NA_SE_EN_IRONNACK_PULLOUT)), (1, 1, 1));
    assert_eq!(ik(&w, h).unk_2f8, 7);
    let stuck = ik(&w, h).animation_timer as usize;
    let n = until(&mut w, 100, |w| ik(w, h).unk_2f8 == 8);
    assert!(n <= stuck, "{n} of {stuck}");
    until(&mut w, 100, |w| ik(w, h).action != Action::PullOutAxe);
}

#[test]
fn an_invincible_link_is_only_thrown_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    before(&mut w, h, 60.0);
    w.save.health = 0x90;
    let player = w.player.unwrap();
    // EnIk_UpdateEnemy: with invincibilityTimer above 0 no damage; it's as it was after.
    w.actors.downcast_mut::<Player>(player).unwrap().invincibility_timer = 20;
    let k = ik_mut(&mut w, h);
    k.axe_collider.base.at_flags |= AT_HIT;
    k.axe_collider.base.at = Some(player);
    idle(&mut w, 1);
    assert_eq!((w.save.health, ik(&w, h).axe_collider.base.at_flags & AT_HIT), (0x90, 0));
    assert!((19..=20).contains(&w.actors.downcast::<Player>(player).unwrap().invincibility_timer));
    idle(&mut w, 2);
    assert!(w.actors.actor(player).unwrap().speed_xz.abs() > 0.0);
    // At 0 to -39: Play_DamagePlayer(-64), and the axe has done its work (unk_2FE 0). At -40: spared.
    for (timer, health) in [(-40, 0x90), (-10, 0x90 - 64)] {
        let (mut w, h) = up(&a, false);
        before(&mut w, h, 60.0);
        w.save.health = 0x90;
        let player = w.player.unwrap();
        w.actors.downcast_mut::<Player>(player).unwrap().invincibility_timer = timer;
        with(&mut w, h, |k, play| {
            k.unk_2fe = 1;
            k.axe_collider.base.at_flags |= AT_HIT;
            k.axe_collider.base.at = Some(player);
            k.update(play);
        });
        assert_eq!((w.save.health, w.actors.downcast::<Player>(player).unwrap().invincibility_timer), (health, timer));
    }
}

#[test]
fn two_swings_at_a_sines_speed() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    ik_mut(&mut w, h).setup_double_horizontal_attack();
    idle(&mut w, 1);
    // unk_300 += 0x1C2 a frame, the animation's speed |sin| of it.
    let k = ik(&w, h);
    assert_eq!((k.unk_300, k.skel.play_speed), (0x1C2, eng_math::sin_s(0x1C2)));
    // The axe hurts in frames 1 to 9 and 13 to 18: two swings heard.
    let mut on = Vec::new();
    while ik(&w, h).action == Action::DoubleHorizontalAttack {
        let frame = ik(&w, h).skel.cur_frame;
        idle(&mut w, 1);
        if ik(&w, h).unk_2fe > 0 {
            on.push(frame);
        }
        assert!(on.len() < 200);
    }
    assert!(on.iter().all(|&f| (f > 1.0 && f < 9.0) || (f > 13.0 && f < 18.0)) && on.iter().any(|&f| f < 9.0) && on.iter().any(|&f| f > 13.0), "{on:?}");
    assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_SWING_AXE), 2);
    assert_eq!(ik(&w, h).action, Action::RecoverFromHorizontalAttack);
    until(&mut w, 60, |w| ik(w, h).action != Action::RecoverFromHorizontalAttack);
}

#[test]
fn behind_him_40_frames_he_swings_round() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    before(&mut w, h, -90.0);
    with(&mut w, h, |k, play| k.setup_walk_or_run(play));
    // In front of him unk_300 is 40; behind (over 0x4000) it counts down. He turns 0x320 a frame, so
    // he's kept with his back to him.
    ik_mut(&mut w, h).unk_300 = 3;
    let yaw = ik(&w, h).actor.shape_rot.y;
    let n = until(&mut w, 10, |w| ik(w, h).action == Action::SingleHorizontalAttack);
    assert_eq!(n, 3);
    assert_eq!((ik(&w, h).unk_2f8, ik(&w, h).skel.play_speed), (1, 0.5));
    // Math_StepUntilS: 0x7D0 a frame, up, until it's Link's yaw.
    let at = ik(&w, h).actor.shape_rot.y;
    assert_ne!(at, yaw);
    idle(&mut w, 1);
    assert_eq!(ik(&w, h).actor.shape_rot.y, at.wrapping_add(0x7D0));
    until(&mut w, 60, |w| ik(w, h).action == Action::RecoverFromHorizontalAttack);
    assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_SWING_AXE), 1);
}

#[test]
fn his_armour_turns_all_but_a_blade_and_its_kin() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    // sDamageTable: a nut, the boomerang and the hookshot 0xD, an arrow 0xE: sparks, no damage, no
    // red; in his armour a blade's 2 count, and he doesn't flinch.
    for (reaction, health) in [(en_ik::EN_IK_DMG_REACT_SPARKS_NO_DMG, 30), (en_ik::EN_IK_DMG_REACT_PROJECTILE, 30), (en_ik::EN_IK_DMG_REACT_DAMAGE, 28)] {
        hit(&mut w, h, reaction, 2);
        idle(&mut w, 1);
        let k = ik(&w, h);
        assert_eq!((k.actor.col_chk_info.health, k.action), (health, Action::WalkOrRun));
        assert_eq!(k.actor.color_filter_timer != 0, health == 28);
    }
    assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_DAMAGE), 1);
    // The armour gone, arrows hurt him.
    let (mut w, h) = up(&a, true);
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_PROJECTILE, 2);
    idle(&mut w, 1);
    assert_eq!((ik(&w, h).actor.col_chk_info.health, ik(&w, h).action), (8, Action::ReactToAttack));
}

/// `draw_update` as the frame's draw runs it.
fn drawn(w: &mut PlayState, h: ActorHandle) {
    with(w, h, |k, play| k.draw_update(play));
}

#[test]
fn at_10_health_his_armour_comes_off_in_two_pieces() {
    let Some(a) = assets() else { return };
    let (mut w, h) = throne(&a);
    ik_mut(&mut w, h).setup_idle();
    idle(&mut w, 1);
    let parts = |w: &PlayState| w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|a| a.id == ACTOR_EN_PART).map(|a| a.params).collect::<Vec<_>>();
    ik_mut(&mut w, h).actor.col_chk_info.health = 12;
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 2);
    idle(&mut w, 1);
    // Link's before him: gIronKnuckleFrontHitAnim, -6 stepped to 0 by 1 a frame.
    let k = ik(&w, h);
    assert_eq!((k.armor_status_flag, k.action, k.actor.speed_xz), (true, Action::ReactToAttack, -5.0));
    assert_eq!(sfx(&w, en_ik::NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO), 1);
    // The draw takes the chest's front and back; the next frame they're En_Parts of type + 4.
    drawn(&mut w, h);
    until(&mut w, 4, |w| !parts(w).is_empty());
    assert_eq!((parts(&w), ik(&w, h).body_break.val), (vec![5, 5], BODYBREAK_STATUS_FINISHED));
    let part = w.actors.all().into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_PART)).unwrap();
    let meshes: Vec<_> = draw(&w, w.actors.get(part).unwrap()).opa.into_iter().map(|c| c.mesh).collect();
    let pieces = ["En_Part/object_ik/object_ik_DL_0151F0/5", "En_Part/object_ik/object_ik_DL_015380/5"].map(key);
    assert!(meshes.len() == 1 && pieces.contains(&meshes[0]));
}

#[test]
fn hit_from_behind_he_stumbles_on_and_swings_round() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, true);
    before(&mut w, h, -90.0);
    let yaw = ik(&w, h).actor.shape_rot.y;
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 2);
    idle(&mut w, 1);
    // gIronKnuckleBackHitAnim at 6 (5 after the first step); not hittable the while (unk_2F8 0).
    let k = ik(&w, h);
    assert_eq!((k.action, k.actor.speed_xz, k.unk_2f8), (Action::ReactToAttack, 5.0, 0));
    assert_eq!(k.actor.shape_rot.y, yaw);
    // Link still behind as it ends: EnIk_SetupSingleHorizontalAttack.
    until(&mut w, 60, |w| ik(w, h).action != Action::ReactToAttack);
    assert_eq!(ik(&w, h).action, Action::SingleHorizontalAttack);
}

#[test]
fn he_blocks_with_the_axe() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, true);
    before(&mut w, h, 90.0);
    ik_mut(&mut w, h).setup_stop_and_block();
    idle(&mut w, 1);
    drawn(&mut w, h);
    assert_eq!((ik(&w, h).unk_2f8, ik(&w, h).actor.speed_xz), (9, 0.0));
    // The axe's triangles, in the world, near him.
    let p = ik(&w, h).actor.world_pos;
    assert!(ik(&w, h).shield_collider.elements.iter().flat_map(|e| e.dim.vtx).all(|v| (v - p).length() < 150.0));
    // AC_BOUNCED: the hit on his body is nothing, the block near its end (last frame - 2).
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 4);
    ik_mut(&mut w, h).shield_collider.base.ac_flags |= AC_BOUNCED;
    idle(&mut w, 1);
    let k = ik(&w, h);
    assert_eq!((k.actor.col_chk_info.health, k.action), (10, Action::StopAndBlock));
    assert!(k.skel.cur_frame >= k.skel.end_frame - 2.0, "{}", k.skel.cur_frame);
    // Link before him still: a blow back.
    until(&mut w, 5, |w| ik(w, h).action != Action::StopAndBlock);
    assert!(matches!(ik(&w, h).action, Action::VerticalAttack | Action::DoubleHorizontalAttack));
}

#[test]
fn links_sword_brings_the_block_once_the_armour_is_off() {
    let Some(a) = assets() else { return };
    // EnIk_HandleBlocking: Link's sword out within 100 before him, on an odd gameplayFrames; not in
    // his armour (but Nabooru does).
    for (broken, blocks) in [(true, 1), (false, 0)] {
        let mut n = 0;
        for wait in 0..2 {
            let (mut w, h) = up(&a, broken);
            before(&mut w, h, 90.0);
            w.tick_with(scripted_input(PadState::default(), PadState { button: BTN_B, ..Default::default() }));
            let player = w.player.unwrap();
            until(&mut w, 30, |w| w.actors.downcast::<Player>(player).unwrap().melee_weapon_state > 0);
            idle(&mut w, wait);
            assert!(w.actors.downcast::<Player>(player).unwrap().melee_weapon_state > 0);
            with(&mut w, h, |k, play| {
                k.setup_idle();
                k.update(play);
            });
            n += (ik(&w, h).action == Action::StopAndBlock) as usize;
        }
        assert_eq!(n, blocks);
    }
}

#[test]
fn he_falls_burns_away_and_sets_his_switch() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, true);
    ik_mut(&mut w, h).actor.col_chk_info.health = 2;
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 2);
    idle(&mut w, 1);
    assert_eq!((ik(&w, h).action, ik(&w, h).animation_timer, sfx(&w, en_ik::NA_SE_EN_IRONNACK_DEAD)), (Action::Die, 24, 1));
    // Down, then 24 frames of flames, the first being the animation's last.
    until(&mut w, 200, |w| ik(w, h).animation_timer < 24);
    assert!(!w.flags.get_switch(SWITCH));
    let n = until(&mut w, 40, |w| w.flags.get_switch(SWITCH));
    assert_eq!(n, 23);
    until(&mut w, 5, |w| w.actors.get(h).is_none());
}

#[test]
fn each_type_is_drawn_in_its_colours() {
    let Some(a) = assets() else { return };
    let (mut w, h) = up(&a, false);
    let meshes = |v: Vec<eng_gfx::DrawCmd>| v.into_iter().map(|c| c.mesh).collect::<Vec<_>>();
    // Four shoulder and chest marks and the helmet's; the chest's go with the armour.
    for (ty, broken, body, helmet, marks) in [
        (1, false, "En_Ik/armor1", "gIronKnuckleHelmetMarkingDL", 5),
        (1, true, "En_Ik/broken1", "gIronKnuckleHelmetMarkingDL", 3),
        (2, false, "En_Ik/armor2", "gIronKnuckleHelmetMarkingDL", 5),
        (3, true, "En_Ik/broken3", "gIronKnuckleHelmetMarkingDL", 3),
        (0, false, "En_Ik/armor0", "object_ik_DL_016D88", 5),
    ] {
        let k = ik_mut(&mut w, h);
        k.actor.params = ty;
        k.draw_armor_flag = broken;
        let out = draw(&w, ik(&w, h));
        assert_eq!(meshes(out.opa), [key(body)]);
        let xlu = meshes(out.xlu);
        assert!(xlu.len() == marks && xlu.contains(&key(&format!("En_Ik/marking/{helmet}"))), "type {ty}");
    }
}

#[test]
fn nabooru_wakes_calls_her_axe_and_fights() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_SPIRIT_TEMPLE_BOSS_0", |_| ());
    idle(&mut w, 2);
    let h = find(&w).expect("Nabooru");
    // EnIk_CsInit: EVENTCHKINF_3B unset: played by her cues, a boss, 50 health, scale 0.01.
    let k = ik(&w, h);
    assert_eq!((k.in_cutscene, k.actor.category, k.actor.col_chk_info.health, k.actor.scale), (true, ACTORCAT_BOSS, 50, Vec3::splat(0.01)));
    // Sat (cue 2), then rising (cue 3), her axe called at frame 120 in a cloud, once.
    until(&mut w, 10, |w| ik(w, h).cs_draw_mode == CsDrawMode::Intro);
    assert_eq!(draw(&w, ik(&w, h)).opa[0].mesh, key("En_Ik/intro"));
    through(&mut w, 2000, |w| ik(w, h).skel.cur_frame >= 120.0);
    drawn(&mut w, h);
    assert_eq!(draw(&w, ik(&w, h)).opa[0].mesh, key("En_Ik/intro_axe"));
    drawn(&mut w, h);
    assert_eq!((ik(&w, h).is_axe_summoned, sfx(&w, en_ik::NA_SE_EN_TWINROBA_TRANSFORM)), (true, 1));
    // EnIk_ChangeToEnemy.
    through(&mut w, 200, |w| !ik(w, h).in_cutscene);
    assert!(w.save.get_event_chk_inf(en_ik::EVENTCHKINF_3B));
    assert_eq!(ik(&w, h).actor.scale, Vec3::splat(0.012));
    assert_eq!(draw(&w, ik(&w, h)).opa[0].mesh, key("En_Ik/armor0"));
}

#[test]
fn beaten_nabooru_kneels_and_her_armour_falls() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_SPIRIT_TEMPLE_BOSS_0", |s| {
        // The intro seen and she fought: no scene first.
        s.set_event_chk_inf(0xC0);
        s.set_event_chk_inf(en_ik::EVENTCHKINF_3B);
    });
    idle(&mut w, 2);
    let h = find(&w).expect("Nabooru");
    assert!(!ik(&w, h).in_cutscene);
    until(&mut w, 200, |w| !w.play_in_cs_mode());
    // The first blow makes her an enemy (prevHealth 50), without a flinch or the armour off.
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 2);
    idle(&mut w, 2);
    let k = ik(&w, h);
    assert_eq!((k.actor.category, k.actor.col_chk_info.health, k.armor_status_flag), (ACTORCAT_ENEMY, 48, false));
    // At 10: her switch (5), EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE, the defeat's scene.
    ik_mut(&mut w, h).actor.col_chk_info.health = 12;
    hit(&mut w, h, en_ik::EN_IK_DMG_REACT_DAMAGE, 2);
    idle(&mut w, 1);
    assert!(w.flags.get_switch(5) && w.save.get_event_chk_inf(en_ik::EVENTCHKINF_DEFEATED_NABOORU_KNUCKLE));
    let k = ik(&w, h);
    assert_eq!((k.in_cutscene, k.cs_draw_mode, k.actor.scale), (true, CsDrawMode::Defeat, Vec3::splat(0.01)));
    assert_eq!(draw(&w, k).opa[0].mesh, key("En_Ik/defeat"));
    // Cue 6: from frame 30 her helmet and chest are Demo_Ik's (params 3 to 6), the plates on the
    // floor (0 to 2) from the start; cue 7 takes all of her away, the plates burn off after, and she's
    // gone with her cue, the scene over.
    until(&mut w, 60, |w| ik(w, h).cs_draw_mode == CsDrawMode::Defeat && ik(w, h).skel.cur_frame >= 30.0);
    assert_eq!(draw(&w, ik(&w, h)).opa[0].mesh, key("En_Ik/defeat_off"));
    let pieces = |w: &PlayState| {
        let mut v: Vec<i16> = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<DemoIk>(h)).filter(|d| d.visible()).map(|d| d.actor.params).collect();
        v.sort();
        v
    };
    until(&mut w, 3, |w| pieces(w).iter().filter(|&&p| p >= 3).count() == 4);
    until(&mut w, 40, |w| ik(w, h).cs_draw_mode == CsDrawMode::Nothing);
    assert!(draw(&w, ik(&w, h)).opa.is_empty());
    until(&mut w, 2, |w| pieces(w) == [0, 1, 2]);
    until(&mut w, 200, |w| pieces(w).is_empty());
    through(&mut w, 1500, |w| w.actors.get(h).is_none());
}

#[test]
fn the_pieces_wait_unseen_for_their_cues() {
    let Some(a) = assets() else { return };
    let (mut w, _) = throne(&a);
    for piece in 0..7 {
        let h = w.actor_spawn(ACTOR_DEMO_IK, HOME, [0; 3], piece).unwrap();
        idle(&mut w, 2);
        let d = w.actors.downcast_mut::<DemoIk>(h).unwrap();
        // DemoIk_GetCueChannel: 5, 6, 7; the helmet's and chest's En_Ik's own, 4.
        assert_eq!(d.cue_channel(), [5, 6, 7, 4, 4, 4, 4][piece as usize]);
        assert!(!d.visible());
        // Drawn: the falling plates at once, the others from frame 30.
        d.drawn = true;
        assert_eq!(d.visible(), piece < 3);
        d.skel.cur_frame = 30.0;
        assert!(d.visible());
        let out = draw(&w, w.actors.get(h).unwrap());
        assert_eq!(out.opa[0].mesh, key(&demo_ik::bake_name(piece as usize)));
        // Each its mark but the shoulder plate's lower half.
        assert_eq!(out.xlu.len(), (piece != 1) as usize);
    }
}
