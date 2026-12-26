//! `En_Bom_Chu` (`z_en_bom_chu.c`) and Player's side of it (`Player_InitExplosiveIA`,
//! `Player_Action_808464B0`, `play->bombchuBowlingStatus`). Expected values are worked out from the C.

mod common;

use std::sync::Arc;

use common::*;
use eng_collision::bgcheck::CollisionContext;
use eng_collision::collision::CollisionBuilder;
use eng_input::pad::{BTN_A, BTN_B, BTN_CRIGHT, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_bom::EnBom;
use oot_actors::en_bom_chu::{ACTOR_EN_BOM_CHU, Action, EnBomChu, env_color};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, BGCHECKFLAG_WATER};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::env::clock_time;
use oot_game::item::{ITEM_BOMBCHU, slot};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn press(w: &mut PlayState, buttons: u16) {
    w.tick_with(scripted_input(PadState::default(), with(PadState::default(), buttons)));
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some()).collect()
}

fn chu(w: &PlayState, h: ActorHandle) -> &EnBomChu {
    w.actors.downcast::<EnBomChu>(h).expect("the Bombchu")
}

/// Hyrule Field's open grass, a child with 20 Bombchus on C-Right (`spirit-child`).
fn field() -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index("ENTR_HYRULE_FIELD_0").expect("entrance");
    let mut save = SaveContext::new(e, false, clock_time(10, 0) as u16);
    save.apply_preset("spirit-child").unwrap();
    let mut w = oot_actors::play_entrance(a, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.place_player(Vec3::new(1500.0, 0.0, 2000.0), 0x4000);
    idle(&mut w, 2);
    Some(w)
}

fn ammo(w: &PlayState) -> i8 {
    w.save.inventory.ammo[slot(ITEM_BOMBCHU)]
}

/// The button until a Bombchu is out.
fn take_out(w: &mut PlayState, button: u16) -> ActorHandle {
    press(w, button);
    for _ in 0..60 {
        if let Some(&h) = all::<EnBomChu>(w).first() {
            return h;
        }
        idle(w, 1);
    }
    panic!("no Bombchu in hand");
}

/// A room 400 across (x and z from -200 to 200) and 100 high, its floor at 0, all the game's way
/// round; Link in its middle, and a Bombchu let go at once, facing `yaw`.
fn room(yaw: i16) -> Option<(PlayState, ActorHandle)> {
    let mut b = CollisionBuilder::new();
    let s = b.surface(0, 0);
    let v = Vec3::new;
    let (n, p, h) = (-200.0, 200.0, 100.0);
    // Normals up, down, +z, -z, +x, -x.
    b.quad(v(n, 0.0, p), v(p, 0.0, p), v(p, 0.0, n), v(n, 0.0, n), s);
    b.quad(v(n, h, n), v(p, h, n), v(p, h, p), v(n, h, p), s);
    b.quad(v(n, 0.0, n), v(p, 0.0, n), v(p, h, n), v(n, h, n), s);
    b.quad(v(p, 0.0, p), v(n, 0.0, p), v(n, h, p), v(p, h, p), s);
    b.quad(v(n, 0.0, p), v(n, 0.0, n), v(n, h, n), v(n, h, p), s);
    b.quad(v(p, 0.0, n), v(p, 0.0, p), v(p, h, p), v(p, h, n), s);
    let mut w = new_world(data()?, CollisionContext::new(b.finish()), false, Vec3::ZERO, yaw);
    idle(&mut w, 2);
    w.assets = assets();
    w.object_ctx = oot_game::object_ctx::ObjectContext::init_bank();
    let handle = w.actor_spawn(ACTOR_EN_BOM_CHU, Vec3::ZERO, [0; 3], 0).expect("spawned");
    Some((w, handle))
}

#[test]
fn it_is_taken_out_put_down_and_runs_off() {
    let Some(mut w) = field() else { return };
    let start = ammo(&w);
    assert_eq!(start, 20);
    let h = take_out(&mut w, BTN_CRIGHT);
    // Player_InitExplosiveIA: his child, one spent; the fuse runs in his hand from 120.
    assert_eq!((w.player().held_actor, w.player().actor.child, ammo(&w)), (Some(h), Some(h), start - 1));
    let c = chu(&w, h);
    assert_eq!((c.action, c.timer, c.actor.room, c.actor.scale.x, c.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (Action::WaitForRelease, 119, -1, 0.01, 0));
    idle(&mut w, 10);
    assert_eq!(chu(&w, h).timer, 109);
    // Player_CanThrowCarriedActor: put down, never thrown, even at a run. Let go, it starts at
    // Link's feet his way at speed 8 (12 a frame: R_UPDATE_RATE 3 halves), and can be locked on to; Link looks after it (func_8083B8F4).
    press(&mut w, BTN_A);
    let mut n = 0;
    while chu(&w, h).action == Action::WaitForRelease {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 30, "put down");
    }
    let c = chu(&w, h);
    let timer = c.timer;
    assert_eq!((c.actor.speed_xz, c.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (8.0, ACTOR_FLAG_ATTENTION_ENABLED));
    assert!(w.player().held_actor.is_none());
    let from = c.actor.world_pos;
    idle(&mut w, 10);
    let c = chu(&w, h);
    assert_eq!((c.action, c.timer), (Action::Move, timer - 10));
    // Yaw 0x4000: +x, 120 on the field's near flat grass.
    let d = c.actor.world_pos - from;
    assert!((d.length() - 120.0).abs() < 1.0 && d.x > 118.0, "{d}");
}

#[test]
fn it_climbs_the_wall_and_the_ceiling() {
    let Some((mut w, h)) = room(0) else { return };
    // Along +z: axisForwards (0, 0, 1), up (0, 1, 0), left (1, 0, 0).
    idle(&mut w, 1);
    let c = chu(&w, h);
    assert_eq!((c.axis_forwards, c.axis_up, c.axis_left), (Vec3::Z, Vec3::Y, Vec3::X));
    // From 0 at 12 a frame to the wall at 200.
    let mut seen = Vec::new();
    for _ in 0..80 {
        idle(&mut w, 1);
        let Some(c) = w.actors.downcast::<EnBomChu>(h) else { break };
        let up = c.axis_up.round();
        if seen.last().is_none_or(|&(u, _)| u != up) {
            seen.push((up, c.actor.world_pos));
        }
    }
    let ups: Vec<Vec3> = seen.iter().map(|s| s.0).collect();
    // The floor, the wall facing -z, the ceiling, the wall facing +z, and the floor again (800 in
    // all: 67 frames).
    assert_eq!(ups, [Vec3::Y, Vec3::NEG_Z, Vec3::NEG_Y, Vec3::Z, Vec3::Y], "{seen:?}");
    assert!((seen[1].1.z - 200.0).abs() < 1.0 && (seen[2].1.y - 100.0).abs() < 1.0, "{seen:?}");
}

#[test]
fn its_fuse_a_hit_or_a_touch_sets_it_off() {
    let Some((mut w, h)) = room(0) else { return };
    idle(&mut w, 5);
    w.actors.downcast_mut::<EnBomChu>(h).unwrap().timer = 2;
    idle(&mut w, 1);
    assert_eq!(chu(&w, h).action, Action::Move);
    // EnBomChu_Explode: an En_Bom with timer 0, its own timer 1, no speed; gone next frame.
    idle(&mut w, 1);
    assert_eq!((chu(&w, h).action, chu(&w, h).timer, chu(&w, h).actor.speed_xz), (Action::WaitForKill, 1, 0.0));
    let bombs = all::<EnBom>(&w);
    assert_eq!(bombs.len(), 1);
    idle(&mut w, 1);
    assert!(chu(&w, h).actor.killed);
    // En_Bom: BOMB_EXPLOSION, params 1, at once.
    assert_eq!(w.actors.downcast::<EnBom>(bombs[0]).unwrap().actor.params, 1);

    let Some((mut w, h)) = room(0) else { return };
    idle(&mut w, 5);
    w.actors.downcast_mut::<EnBomChu>(h).unwrap().collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    assert_eq!(chu(&w, h).action, Action::WaitForKill);
}

#[test]
fn an_edge_with_nothing_past_it_blows_it() {
    // Off a floor's edge with no face below: backwards, left and right find nothing.
    let mut b = CollisionBuilder::new();
    let s = b.surface(0, 0);
    let v = Vec3::new;
    b.quad(v(-200.0, 0.0, 200.0), v(200.0, 0.0, 200.0), v(200.0, 0.0, -200.0), v(-200.0, 0.0, -200.0), s);
    let Some(d) = data() else { return };
    let mut w = new_world(d, CollisionContext::new(b.finish()), false, Vec3::new(0.0, 0.0, 170.0), 0);
    w.assets = assets();
    w.object_ctx = oot_game::object_ctx::ObjectContext::init_bank();
    idle(&mut w, 2);
    let h = w.actor_spawn(ACTOR_EN_BOM_CHU, Vec3::ZERO, [0; 3], 0).expect("spawned");
    let mut n = 0;
    while chu(&w, h).action != Action::WaitForKill {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 10, "at {}", chu(&w, h).actor.world_pos);
    }
    assert!(chu(&w, h).actor.world_pos.z > 200.0);
    assert_eq!(chu(&w, h).actor.bg_check_flags & BGCHECKFLAG_WATER, 0);
}

#[test]
fn the_colour_blinks_faster_as_the_fuse_runs_out() {
    // blinkTime 0: (9, 9, 35); at the half period (218, 43, 0).
    for (timer, high) in [(120, false), (110, true), (100, false), (40, false), (35, true), (30, false), (10, false), (9, true), (8, false)] {
        assert_eq!(env_color(timer), if high { [218, 43, 0, 255] } else { [9, 9, 35, 255] }, "{timer}");
    }
    // 105: 105 % 20 = 5, half: (113.5, 26, 17.5).
    assert_eq!(env_color(105), [113, 26, 17, 255]);
}

#[test]
fn the_bowling_alleys_bombchus_are_spent_first() {
    let Some(mut w) = field() else { return };
    w.bombchu_bowling_status = 2;
    // Player_GetItemOnButton: any button gives one, B too, and none of his own is spent.
    take_out(&mut w, BTN_B);
    assert_eq!((w.bombchu_bowling_status, ammo(&w)), (1, 20));
    let Some(mut w) = field() else { return };
    w.bombchu_bowling_status = 1;
    take_out(&mut w, BTN_CRIGHT);
    assert_eq!((w.bombchu_bowling_status, ammo(&w)), (-1, 20));
    // -1: every button is ITEM_NONE.
    let Some(mut w) = field() else { return };
    w.bombchu_bowling_status = -1;
    press(&mut w, BTN_CRIGHT);
    idle(&mut w, 40);
    assert!(all::<EnBomChu>(&w).is_empty());
}
