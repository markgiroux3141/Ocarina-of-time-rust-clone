//! The flying pot against the C (`z_en_tubo_trap.c`), in the Ice Cavern's room 3 (a flat floor at 0),
//! and under water in the Water Temple's room 18. No fight is scripted: each case spawns one or sets
//! its state, keeps Link where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_item00::ACTOR_EN_ITEM00;
use oot_actors::en_tubo_trap::{self, Action, EnTuboTrap};
use oot_actors::obj_tsubo::NA_SE_EV_POT_BROKEN;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EV_BOMB_DROP_WATER, NA_SE_EV_EXPLOSION, NA_SE_IT_SHIELD_REFLECT_SW, NA_SE_PL_BODY_HIT, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::effect::{EFFECT_SS_G_SPLASH, EFFECT_SS_KAKERA};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ID: i16 = en_tubo_trap::ACTOR_EN_TUBO_TRAP;
/// Clear of the scythe's blades (305 round (293, -384)); the pot flies along +x of it.
const HERE: Vec3 = Vec3::new(120.0, 0.0, -720.0);
/// Link's place clear of it and of the scythe.
const AWAY: Vec3 = Vec3::new(620.0, 0.0, -720.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// `n` frames with Link kept at `at`.
fn hold(w: &mut PlayState, n: usize, at: Vec3) {
    for _ in 0..n {
        w.place_player(at, 0);
        idle(w, 1);
    }
}

/// The frames until `f`, Link kept at `at` (fails after `max`).
#[track_caller]
fn until(w: &mut PlayState, max: usize, at: Vec3, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        hold(w, 1, at);
    }
    panic!("not after {max} frames");
}

/// Adult Link at `link` in `room` of `entrance`, its actors in.
fn enter(a: &Arc<GameAssets>, entrance: &str, room: i8, link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fire-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    hold(&mut w, 3, link);
    w
}

fn all(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == ID && !a.killed)).collect()
}
fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}
fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}
fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}
fn effects(w: &PlayState, ty: u8) -> usize {
    w.effect_ss.table.iter().filter(|e| e.life > -1 && e.ty == ty).count()
}
/// The collectibles lying about, by their kind.
fn drops(w: &PlayState) -> Vec<i16> {
    w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|a| a.id == ACTOR_EN_ITEM00 && !a.killed).map(|a| a.params & 0xFF).collect()
}
#[track_caller]
fn pot(w: &PlayState, h: ActorHandle) -> &EnTuboTrap {
    w.actors.downcast::<EnTuboTrap>(h).unwrap()
}
#[track_caller]
fn pot_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnTuboTrap {
    w.actors.downcast_mut::<EnTuboTrap>(h).unwrap()
}
/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = pot(w, h);
    b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}
/// One with a red rupee (2) behind collectible flag 5, at `at` in `room`.
fn one(a: &Arc<GameAssets>, entrance: &str, room: i8, at: Vec3, link: Vec3) -> (PlayState, ActorHandle) {
    let mut w = enter(a, entrance, room, link);
    for h in w.actors.category(ACTORCAT_ENEMY).to_vec() {
        w.actors.actor_mut(h).unwrap().kill();
    }
    let h = w.actor_spawn(ID, at, [0; 3], (2 << 6) | 5).expect("a pot");
    hold(&mut w, 2, link);
    (w, h)
}
/// It's up and flying along +x, 40 up.
fn fly(w: &mut PlayState, h: ActorHandle) {
    let b = pot_mut(w, h);
    b.action = Action::Fly;
    b.origin_pos = b.actor.world_pos;
    b.actor.world_pos.y += 40.0;
    b.actor.world_rot.y = 0x4000;
    b.actor.speed_xz = 10.0;
    b.actor.bg_check_flags = 0;
}


#[test]
fn the_caverns_waits_as_a_pot_and_flies_at_link() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_ICE_CAVERN_0", 3, Vec3::new(300.0, 0.0, -660.0));
    let [h] = all(&w)[..] else { panic!("{}", all(&w).len()) };
    // 0x00EC: dropType 3 (a heart), collectibleFlag 0x2C.
    let p = pot(&w, h).actor.params;
    assert_eq!((p, en_tubo_trap::DROP_TYPE.get(p), en_tubo_trap::COLLECTIBLE_FLAG.get(p)), (0x00EC, 3, 0x2C));
    assert_eq!((pot(&w, h).action, pot(&w, h).actor.category), (Action::WaitForProximity, ACTORCAT_PROP));
    let (opa, _) = drawn(&w, h);
    assert!(opa.len() == 1 && opa[0].contains(en_tubo_trap::POT_DL), "{opa:?}");
    // Link within 200 (at 238 it waited).
    let near = Vec3::new(200.0, 0.0, -660.0);
    let from = sfx_len(&w);
    until(&mut w, 4, near, |w| pot(w, h).action == Action::Levitate);
    // As high as his feet: an enemy, to 40 over them (an adult's).
    let b = pot(&w, h);
    assert_eq!((b.actor.category, b.target_y, b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0), (ACTORCAT_ENEMY, 40.0, true));
    assert!(sfx_since(&w, from, en_tubo_trap::NA_SE_EV_POT_MOVE_START));
    // 3 a frame, till under 10 short: 11 frames; then at him, at 10 (15 a frame: Actor_UpdatePos's
    // speed rate of 1.5).
    assert_eq!(until(&mut w, 20, near, |w| pot(w, h).action == Action::Fly), 11);
    let b = pot(&w, h);
    assert_eq!((b.actor.speed_xz, b.actor.world_rot.y), (10.0, b.actor.yaw_towards_player));
    let x = b.actor.world_pos.x;
    let spin = b.actor.shape_rot.y;
    hold(&mut w, 1, near);
    assert!((pot(&w, h).actor.world_pos.x - x - 15.0).abs() < 0.01 && pot(&w, h).actor.shape_rot.y == spin.wrapping_add(5000));
    assert!(sfx_since(&w, from, en_tubo_trap::NA_SE_EN_TUBOOCK_FLY - SFX_FLAG));
}

#[test]
fn it_waits_for_link_near_and_no_lower_than_it() {
    let Some(a) = assets() else { return };
    for (up, dist, child, target) in [(0.0, 210.0, false, None), (30.0, 100.0, false, None), (0.0, 100.0, false, Some(40.0)), (0.0, 100.0, true, Some(30.0))] {
                let (mut w, h) = one(&a, "ENTR_ICE_CAVERN_0", 3, HERE, AWAY);
        assert_eq!(pot(&w, h).action, Action::WaitForProximity);
        // linkAge: a child's 30 over his feet.
        w.save.adult = !child;
        for _ in 0..3 {
            if pot(&w, h).action == Action::WaitForProximity {
                pot_mut(&mut w, h).actor.world_pos.y = up;
            }
            hold(&mut w, 1, HERE + Vec3::X * dist);
        }
        let b = pot(&w, h);
        assert_eq!(b.action == Action::Levitate, target.is_some(), "{up} {dist}");
        if let Some(t) = target {
            assert_eq!(b.target_y, t);
        }
    }
}

#[test]
fn it_breaks_on_what_it_meets() {
    let Some(a) = assets() else { return };
    let far = AWAY;
    let drop_item = |w: &PlayState| drops(w).iter().filter(|&&d| d == 2).count();
    // Each way: 15 pieces, its sounds, and the red rupee.
    for (way, sounds) in [
        ("shield", vec![NA_SE_IT_SHIELD_REFLECT_SW, NA_SE_EV_POT_BROKEN]),
        ("blow", vec![NA_SE_EV_EXPLOSION, NA_SE_EV_POT_BROKEN]),
        ("wall", vec![NA_SE_EV_POT_BROKEN]),
        ("Link", vec![NA_SE_EV_POT_BROKEN, NA_SE_PL_BODY_HIT]),
    ] {
        let (mut w, h) = one(&a, "ENTR_ICE_CAVERN_0", 3, HERE, far);
        fly(&mut w, h);
        let link = w.player;
        let b = pot_mut(&mut w, h);
        match way {
            "shield" => b.collider.base.at_flags |= AT_BOUNCED,
            "blow" => b.collider.base.ac_flags |= AC_HIT,
            "wall" => b.actor.bg_check_flags |= BGCHECKFLAG_WALL,
            _ => (b.collider.base.at_flags, b.collider.base.at) = (b.collider.base.at_flags | AT_HIT, link),
        }
        let (from, before) = (sfx_len(&w), drop_item(&w));
        hold(&mut w, 1, far);
        assert!(gone(&w, h), "{way}");
        assert_eq!(effects(&w, EFFECT_SS_KAKERA), 15, "{way}");
        assert!(sounds.iter().all(|&s| sfx_since(&w, from, s)), "{way}");
        assert_eq!(drop_item(&w), before + 1, "{way}");
    }
    // Up but not flying yet, a blow does nothing.
    let (mut w, h) = one(&a, "ENTR_ICE_CAVERN_0", 3, HERE, far);
    pot_mut(&mut w, h).collider.base.ac_flags |= AC_HIT;
    hold(&mut w, 1, far);
    assert!(!gone(&w, h));
}

#[test]
fn it_hurts_link_and_falls_past_240() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::X * 60.0;
    let (mut w, h) = one(&a, "ENTR_ICE_CAVERN_0", 3, HERE, AWAY);
    fly(&mut w, h);
    let health = w.save.health;
    until(&mut w, 10, link, |w| gone(w, h));
    hold(&mut w, 1, link);
    assert_eq!(health - w.save.health, 4);
    // 240 from where it rose, it falls: gravity by 0.2 of the way to -3, 0.5 at the most.
    let (mut w, h) = one(&a, "ENTR_ICE_CAVERN_0", 3, HERE, AWAY);
    fly(&mut w, h);
    pot_mut(&mut w, h).origin_pos.x -= 235.0;
    hold(&mut w, 1, AWAY);
    assert_eq!(pot(&w, h).actor.gravity, 0.0);
    until(&mut w, 3, AWAY, |w| pot(w, h).actor.gravity == -0.5);
    // And breaks on the floor.
    until(&mut w, 30, AWAY, |w| gone(w, h));
}

#[test]
fn under_water_it_breaks_with_a_splash() {
    let Some(a) = assets() else { return };
    let at = Vec3::new(1440.0, 0.0, 60.0);
    let (mut w, h) = one(&a, "ENTR_WATER_TEMPLE_0", 18, at, at + Vec3::Z * 300.0);
    fly(&mut w, h);
    let from = sfx_len(&w);
    // (BGCHECKFLAG_WATER is set by its first frame's check.)
    until(&mut w, 3, at + Vec3::Z * 300.0, |w| gone(w, h));
    assert!(sfx_since(&w, from, NA_SE_EV_BOMB_DROP_WATER) && !sfx_since(&w, from, NA_SE_EV_POT_BROKEN));
    assert_eq!((effects(&w, EFFECT_SS_KAKERA), effects(&w, EFFECT_SS_G_SPLASH) > 0), (15, true));
}
