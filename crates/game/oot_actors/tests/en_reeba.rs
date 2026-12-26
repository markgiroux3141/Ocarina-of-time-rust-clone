//! The Leever (`z_en_reeba.c`) and its spawner (`z_en_encount1.c`) in the Desert Colossus (`spot11`
//! room 0: `En_Encount1` params 0x0088 at (-2062, 74, -1260), type 0). Expected values are worked
//! out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_encount1::EnEncount1;
use oot_actors::en_reeba::*;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_LOCK_ON_DISABLED};
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_MISC, ActorHandle, ActorImpl};
use oot_game::collision_check::{AC_HIT, AT_BOUNCED, HIT_SPECIAL_EFFECT_KNOCKBACK};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::surface::SurfaceType;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: u32) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

fn leever(w: &PlayState, h: ActorHandle) -> &EnReeba {
    w.actors.downcast::<EnReeba>(h).expect("En_Reeba")
}

/// Adult Link in the colossus's sand, by the entrance.
fn colossus(a: &Arc<GameAssets>) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_DESERT_COLOSSUS_0").unwrap();
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("gerudo-card").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap();
    // The room's objects in, then its actors.
    idle(&mut w, 3);
    w
}

/// Runs till a Leever's up and off (`EnReeba_Move`): its handle.
fn moving(w: &mut PlayState) -> ActorHandle {
    for _ in 0..600 {
        idle(w, 1);
        if let Some(&h) = all::<EnReeba>(w).iter().find(|&&h| leever(w, h).action == Action::Move) {
            return h;
        }
    }
    panic!("no Leever came up: {:?} on floor type {:?}", w.player().actor.world_pos, w.player().actor.floor_poly.map(|p| w.col.floor_type(p)))
}

/// A hit as `CollisionCheck_AC` and the damage table leave it.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let l = w.actors.downcast_mut::<EnReeba>(h).unwrap();
    l.collider.base.ac_flags |= AC_HIT;
    l.actor.col_chk_info.damage = damage;
    l.actor.col_chk_info.damage_reaction = reaction;
}

#[test]
fn leevers_come_up_round_link_on_the_sand() {
    let Some(a) = assets() else { return };
    let mut w = colossus(&a);
    let enc = all::<EnEncount1>(&w)[0];
    // Any already up gone, and the spawner's round from its start.
    w.actors.downcast_mut::<EnEncount1>(enc).unwrap().timer = 5;
    for h in all::<EnReeba>(&w) {
        w.actors.actor_mut(h).unwrap().kill();
    }
    idle(&mut w, 2);
    w.actors.downcast_mut::<EnEncount1>(enc).unwrap().leever_index = 0;
    let first = (0..600).find(|_| {
        idle(&mut w, 1);
        !all::<EnReeba>(&w).is_empty()
    });
    assert!(first.is_some(), "Link on floor type {:?}", w.player().actor.floor_poly.map(|p| w.col.floor_type(p)));
    // (A category's list has its newest first.)
    let mut ls = all::<EnReeba>(&w);
    ls.reverse();
    let link = w.player().actor.world_pos;
    for (i, &h) in ls.iter().enumerate() {
        let l = leever(&w, h);
        // sLeeverDists: 200, 170, 120, 120, 170; aimType its place in the round.
        let d = Vec3::new(l.actor.world_pos.x - link.x, 0.0, l.actor.world_pos.z - link.z).length();
        assert_eq!(l.aim_type, i as i16);
        assert!((d - [200.0, 170.0, 120.0, 120.0, 170.0][i]).abs() < 1.0, "{i}: {d}");
        assert_eq!((l.ty, l.scale, l.actor.category, l.actor.col_chk_info.health), (LEEVER_TYPE_SMALL, 0.04, ACTORCAT_MISC, 4));
        // yOffset: scale * -27500.
        assert_eq!(l.y_offset_target, -1100.0);
        assert_eq!(l.actor.parent, Some(enc));
    }
    assert_eq!(w.actors.downcast::<EnEncount1>(enc).unwrap().cur_num_spawn, ls.len() as i16);

    // Up, then at him: the first (aimType 0) by his yaw, 6 to 10 a frame, 130 frames at most.
    let h = moving(&mut w);
    let l = leever(&w, h);
    assert_eq!(l.actor.shape_y_offset, 0.0);
    assert!((6.0..10.0).contains(&l.actor.speed_xz));
    assert_eq!(l.actor.flags & ACTOR_FLAG_LOCK_ON_DISABLED, 0);
    let mut sank = false;
    for _ in 0..400 {
        idle(&mut w, 1);
        if !w.actors.exists(h) {
            break;
        }
        if leever(&w, h).action == Action::Sink {
            sank = true;
            assert_eq!(leever(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
        }
    }
    assert!(sank && !w.actors.exists(h), "back under the sand and gone");
}

#[test]
fn hit_stunned_and_killed() {
    let Some(a) = assets() else { return };
    let mut w = colossus(&a);
    let enc = all::<EnEncount1>(&w)[0];
    let h = moving(&mut w);
    // The boomerang (1 damage) with more than 1 health: stunned, unhurt; up again after 14, then 66
    // frames, and down.
    hit(&mut w, h, 1, LEEVER_DMG_REACT_BOOMERANG);
    idle(&mut w, 1);
    assert_eq!((leever(&w, h).action, leever(&w, h).stun_type, leever(&w, h).actor.col_chk_info.health), (Action::Stunned, LEEVER_STUN_OTHER, 4));
    idle(&mut w, 20);
    assert_eq!(leever(&w, h).action, Action::StunRecover);
    // The hookshot with only 2 left: its 2 damage kill it.
    w.actors.downcast_mut::<EnReeba>(h).unwrap().actor.col_chk_info.health = 2;
    let kills = w.actors.downcast::<EnEncount1>(enc).unwrap().kill_count;
    hit(&mut w, h, 2, LEEVER_DMG_REACT_HOOKSHOT);
    idle(&mut w, 1);
    assert_eq!(leever(&w, h).action, Action::Die);
    for _ in 0..200 {
        idle(&mut w, 1);
        if !w.actors.exists(h) {
            break;
        }
    }
    assert!(!w.actors.exists(h));
    assert_eq!(w.actors.downcast::<EnEncount1>(enc).unwrap().kill_count, kills + 1);
}

#[test]
fn off_the_shield_and_back_under() {
    let Some(a) = assets() else { return };
    let mut w = colossus(&a);
    let h = moving(&mut w);
    w.actors.downcast_mut::<EnReeba>(h).unwrap().collider.base.at_flags |= AT_BOUNCED;
    let yaw = leever(&w, h).actor.world_rot.y;
    idle(&mut w, 1);
    // The yaw times -1, speed 8 (EnReeba_Update returns before the first slowing).
    let l = leever(&w, h);
    assert_eq!((l.action, l.actor.speed_xz, l.actor.world_rot.y, l.move_timer), (Action::Recoiled, 8.0, (yaw as f32 * -1.0) as i32 as i16, 14));
    // moveTimer out on the 15th update (EnReeba_SetupSink), under on the 16th.
    idle(&mut w, 16);
    assert_eq!(leever(&w, h).action, Action::Sink);
}

#[test]
fn the_tenth_kill_brings_the_big_one() {
    let Some(a) = assets() else { return };
    let mut w = colossus(&a);
    let enc = all::<EnEncount1>(&w)[0];
    w.actors.downcast_mut::<EnEncount1>(enc).unwrap().kill_count = 10;
    let big = |w: &PlayState| all::<EnReeba>(w).into_iter().find(|&h| leever(w, h).ty != LEEVER_TYPE_SMALL);
    assert!((0..600).any(|_| {
        idle(&mut w, 1);
        big(&w).is_some()
    }));
    let h = big(&w).unwrap();
    let e = w.actors.downcast::<EnEncount1>(enc).unwrap();
    assert_eq!((e.kill_count, e.big_leever, e.timer), (0, Some(h), 300));
    let l = leever(&w, h);
    assert_eq!((l.ty, l.actor.params, l.actor.category, l.actor.col_chk_info.health), (LEEVER_TYPE_BIG, 1, ACTORCAT_ENEMY, 20));
    assert_eq!((l.collider.dim.radius, l.collider.dim.height, l.collider.info.at_dmg_info.damage, l.collider.info.at_dmg_info.hit_special_effect), (35, 45, 16, HIT_SPECIAL_EFFECT_KNOCKBACK));
    // After Link at 3 a frame at most, away from him once it's near.
    let mut near = false;
    for _ in 0..300 {
        idle(&mut w, 1);
        if !w.actors.exists(h) {
            break;
        }
        let l = leever(&w, h);
        if l.action == Action::MoveBig {
            assert!(l.actor.speed_xz.abs() <= 3.0);
            near |= l.big_leever_timer > 0;
        }
    }
    assert!(near);
    // Killed: 600 frames till the next (its spawner's timer), and no big one.
    if w.actors.exists(h) {
        w.actors.downcast_mut::<EnReeba>(h).unwrap().actor.kill();
        idle(&mut w, 1);
        let e = w.actors.downcast::<EnEncount1>(enc).unwrap();
        assert!(e.big_leever.is_none() && e.timer >= 599, "{}", e.timer);
    }
}
