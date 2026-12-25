//! The blade trap against the C (`z_en_trap.c`), in the original's Dodongo's Cavern (`ddan`) room
//! 9, which places three: 0x5F01 at (1747, 351, -155) and 0x6F01 at (1554, 351, -157), turned
//! -0x8000, and 0x5F09 at (1740, 351, -624), turned 0.
//!
//! Link is put where a test needs him and the trap's update is run alone (`Actor_UpdateAll`'s
//! call), with his distance and yaw set as `Actor_UpdateAll` would. Expected values are worked out
//! from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_trap::*;
use oot_game::actor_ctx::ActorHandle;
use oot_game::audio::sfx::SfxPos;
use oot_game::collision_check::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

const HOMES: [Vec3; 3] = [Vec3::new(1747.0, 351.0, -155.0), Vec3::new(1554.0, 351.0, -157.0), Vec3::new(1740.0, 351.0, -624.0)];

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Child Link in room 9, up on the ledge its way in comes to (at y 531), away from the traps.
fn room9(a: &Arc<GameAssets>) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_DODONGOS_CAVERN_0").unwrap();
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fairy-magic").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    assert!(w.room_request(9));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(Vec3::new(1200.0, 531.0, -320.0), 0);
    idle(&mut w, 2);
    w
}

fn trap_at(w: &PlayState, home: Vec3) -> ActorHandle {
    let near = |t: &EnTrap| (t.actor.home_pos.x - home.x).abs() < 1.0 && (t.actor.home_pos.z - home.z).abs() < 1.0;
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<EnTrap>(h).is_some_and(near)).unwrap_or_else(|| {
        let of = |&h: &ActorHandle| w.actors.downcast::<EnTrap>(h).map(|t| (t.actor.home_pos, t.actor.room));
        panic!("no trap at {home}: room {}, {:?}, {} actors", w.room_ctx.cur.num, w.actors.all().iter().filter_map(of).collect::<Vec<_>>(), w.actors.all().len())
    })
}

fn trap(w: &PlayState, h: ActorHandle) -> &EnTrap {
    w.actors.downcast::<EnTrap>(h).unwrap()
}

fn trap_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnTrap {
    w.actors.downcast_mut::<EnTrap>(h).unwrap()
}

/// `Actor_UpdateAll`'s call: the position kept, Link's yaw and distances, the update.
fn step(w: &mut PlayState, h: ActorHandle, yaw_to_link: i16, xz: f32, y: f32) {
    let mut a = w.actors.take(h).expect("in the arena");
    let b = a.base_mut();
    b.prev_pos = b.world_pos;
    (b.yaw_towards_player, b.xz_dist_to_player, b.y_dist_to_player) = (yaw_to_link, xz, y);
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn sfx(w: &PlayState, h: ActorHandle, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, p)| s == id && p == SfxPos::Actor(h)).count()
}

/// A trap of the test's own, in room 9's middle.
fn spawn(w: &mut PlayState, pos: Vec3, yaw: i16, params: i16) -> ActorHandle {
    w.actor_spawn(ACTOR_EN_TRAP, pos, [0, yaw, 0], params).expect("Actor_Spawn")
}

#[test]
fn room_9_places_three() {
    let Some(a) = assets() else { return };
    let w = room9(&a);
    // 0x5F01: 5 * 40 = 200 at 15, ahead only. Turned -0x8000, ahead is -z: z -155 - 200 = -355.
    let t = trap(&w, trap_at(&w, HOMES[0]));
    assert_eq!((MODE.get(t.actor.params), DIRECTIONS.get(t.actor.params), t.actor.params), (0, 1, 1));
    assert!((t.target_pos_fwd - Vec3::new(1747.0, 0.0, -355.0)).length() < 0.1, "{}", t.target_pos_fwd);
    assert!((t.target_pos_back.z - 45.0).abs() < 0.1);
    // Left is x + 200 * cos(-0x8000), right the other side.
    assert!((t.target_pos_left.x - 1547.0).abs() < 0.1 && (t.target_pos_right.x - 1947.0).abs() < 0.1);
    assert_eq!((t.move_speed_forward_back, t.move_speed_left_right), (Vec3::new(0.0, 0.0, 15.0), Vec3::new(15.0, 0.0, 0.0)));
    // 0x6F01: 240.
    let t = trap(&w, trap_at(&w, HOMES[1]));
    assert!((t.target_pos_fwd.z - (-157.0 - 240.0)).abs() < 0.1);
    // 0x5F09: ahead and right; turned 0, right is -x.
    let t = trap(&w, trap_at(&w, HOMES[2]));
    assert_eq!(DIRECTIONS.get(t.actor.params), 9);
    assert!((t.target_pos_fwd.z - -424.0).abs() < 0.1 && (t.target_pos_right.x - 1540.0).abs() < 0.1);
    // Link's 180 up on the ledge and more than 200 away: they haven't moved.
    for home in HOMES {
        let t = trap(&w, trap_at(&w, home));
        assert_eq!((t.actor.world_pos.x, t.actor.world_pos.z, t.movement_metric), (home.x, home.z, 0.0));
        assert_eq!((t.actor.scale, t.actor.col_chk_info.mass, t.actor.target_mode), (Vec3::splat(0.1), MASS_IMMOVABLE, 3));
    }
}

#[test]
fn it_slides_at_link_and_comes_back() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    let h = trap_at(&w, HOMES[2]);
    // 200 away exactly isn't near enough.
    step(&mut w, h, 0, 200.0, 0.0);
    assert_eq!((trap(&w, h).closest_direction, trap(&w, h).movement_metric), (DIR_FWD, 0.0));
    // A yaw of 0x1FFF is still ahead, 0x2000 is left.
    step(&mut w, h, 0x2000, 250.0, 0.0);
    assert_eq!(trap(&w, h).closest_direction, DIR_LEFT);
    step(&mut w, h, 0x1FFF, 199.0, 0.0);
    assert_eq!((trap(&w, h).closest_direction, trap(&w, h).movement_metric), (DIR_FWD, BEGIN_MOVE_OUT));
    assert_eq!((trap(&w, h).actor.world_pos.z, sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE)), (HOMES[2].z, 0));
    // Setting off: the sound once, 15 a frame. 200 / 15: 13 frames leave 5, the 14th ends it.
    step(&mut w, h, 0, 199.0, 0.0);
    assert_eq!(sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE), 1);
    assert!((trap(&w, h).actor.world_pos.z - (HOMES[2].z + 15.0)).abs() < 0.01);
    let mut n = 1;
    while trap(&w, h).movement_metric != 0.0 {
        step(&mut w, h, 0, 199.0, 0.0);
        n += 1;
        assert!(n < 30);
    }
    assert_eq!((n, sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE)), (14, 1));
    assert!((trap(&w, h).actor.world_pos.z - (HOMES[2].z + 200.0)).abs() < 0.01);
    // Back at 3 a frame however near he is: 200 / 3, 67 frames.
    let mut n = 0;
    while trap(&w, h).actor.world_pos.z != trap(&w, h).actor.home_pos.z {
        step(&mut w, h, 0, 100.0, 0.0);
        assert_eq!((trap(&w, h).closest_direction, trap(&w, h).movement_metric), (DIR_BACK, 0.0));
        n += 1;
        assert!(n < 100);
    }
    assert_eq!(n, 67);
}

#[test]
fn it_doesnt_go_a_way_its_params_leave_out() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    // 0x5F09 has no left: it takes it as the nearest way, and drops it the next frame.
    let h = trap_at(&w, HOMES[2]);
    step(&mut w, h, 0x4000, 100.0, 0.0);
    assert_eq!((trap(&w, h).closest_direction, trap(&w, h).movement_metric), (DIR_LEFT, BEGIN_MOVE_OUT));
    step(&mut w, h, 0x4000, 100.0, 0.0);
    let t = trap(&w, h);
    assert_eq!((t.movement_metric, t.actor.world_pos.x, t.actor.world_pos.z), (0.0, HOMES[2].x, HOMES[2].z));
    assert_eq!(sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE), 0);
}

#[test]
fn an_actor_ahead_stops_it() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    let h = trap_at(&w, HOMES[2]);
    step(&mut w, h, 0, 150.0, 0.0);
    step(&mut w, h, 0, 150.0, 0.0);
    assert!(trap(&w, h).movement_metric != 0.0);
    // Link right ahead of it: from him to it is -0x8000, on top of its yaw (0): past 0x6000.
    let pos = trap(&w, h).actor.world_pos;
    w.place_player(pos + Vec3::new(0.0, 0.0, 35.0), 0);
    let link = w.player.unwrap();
    let c = &mut trap_mut(&mut w, h).collider.base;
    c.oc_flags1 |= OC1_HIT;
    c.oc = Some(link);
    step(&mut w, h, 0, 150.0, 0.0);
    let t = trap(&w, h);
    assert_eq!((t.movement_metric, t.actor.world_pos.z, t.collider.base.oc_flags1 & OC1_HIT), (0.0, pos.z, 0));
}

#[test]
fn it_hurts_link_every_15_frames() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    let h = trap_at(&w, HOMES[2]);
    let health = w.save.health;
    // 21 above it, or 41 away: nothing.
    step(&mut w, h, 0x1000, 40.0, 21.0);
    trap_mut(&mut w, h).movement_metric = 0.0;
    step(&mut w, h, 0x1000, 41.0, 0.0);
    trap_mut(&mut w, h).movement_metric = 0.0;
    assert_eq!((w.save.health, trap(&w, h).player_dmg_timer), (health, 0));
    // At 40 and 20: a quarter heart, pushed to its side. Its way is ahead (0), Link at 0x1000: 0 -
    // 0x1000 is negative, so 0 + 0x4000. (Any depth below counts: -500.)
    step(&mut w, h, 0x1000, 40.0, -500.0);
    assert_eq!((w.save.health, trap(&w, h).player_dmg_timer), (health - 4, 15));
    let p = w.player();
    assert_eq!((p.knockback_rot, p.knockback_speed, p.knockback_y_velocity, p.knockback_damage), (0x4000, 6.0, 6.0, 0));
    // DECR first, then the check: 14 frames hold, the 15th could hurt again.
    for n in (1..15).rev() {
        step(&mut w, h, 0x1000, 40.0, 0.0);
        assert_eq!((w.save.health, trap(&w, h).player_dmg_timer), (health - 4, n));
    }
    step(&mut w, h, 0x1000, 40.0, 0.0);
    assert_eq!(trap(&w, h).player_dmg_timer, 15);
}

#[test]
fn an_ice_arrow_freezes_it() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    let h = trap_at(&w, HOMES[2]);
    let ice = |w: &PlayState| w.effect_ss.table.iter().filter(|e| e.ty == oot_game::effect::EFFECT_SS_EN_ICE && e.life >= 0).count();
    let (before, health) = (ice(&w), w.save.health);
    trap_mut(&mut w, h).collider.base.ac_flags |= AC_HIT;
    step(&mut w, h, 0, 30.0, 0.0);
    assert_eq!(ice(&w), before + 3);
    // Blue, 250 & 0xF8 = 0xF8 << 5 = 0x1F00, 250 frames; and it does nothing to Link.
    let t = trap(&w, h);
    assert_eq!((t.actor.color_filter_params, t.actor.color_filter_timer, t.collider.base.ac_flags & AC_HIT), (0x1F00 | 250, 250, 0));
    assert_eq!((w.save.health, t.movement_metric), (health, 0.0));
    // Thawed (Actor_UpdateAll counts the timer down), it's off again.
    trap_mut(&mut w, h).actor.color_filter_timer = 0;
    step(&mut w, h, 0, 30.0, 0.0);
    assert_eq!((w.save.health, trap(&w, h).movement_metric), (health - 4, BEGIN_MOVE_OUT));
}

#[test]
fn no_speed_and_no_distance_is_10_and_200_every_way() {
    let Some(a) = assets() else { return };
    let mut w = room9(&a);
    let h = spawn(&mut w, Vec3::new(1700.0, 351.0, -400.0), 0, 0x0001);
    let t = trap(&w, h);
    assert_eq!((t.actor.params, t.move_speed_forward_back.z), (0xF, 10.0));
    assert!((t.target_pos_left.x - 1900.0).abs() < 0.1);
}

/// The room a scene's entrance is in, played in by a child, and the trap at `home`.
fn enter(a: &Arc<GameAssets>, entrance: &str, room: i8, home: Vec3) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index(entrance).unwrap();
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fairy-magic").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    if w.room_ctx.cur.num != room {
        assert!(w.room_request(room));
    }
    // Its object loads over a few frames, then it's spawned.
    for _ in 0..10 {
        idle(&mut w, 1);
        if w.actors.all().into_iter().any(|h| w.actors.downcast::<EnTrap>(h).is_some()) {
            break;
        }
    }
    let h = trap_at(&w, home);
    (w, h)
}

#[test]
fn the_linear_one_goes_to_and_fro() {
    let Some(a) = assets() else { return };
    // The bowling alley's 0x0410 at (-135, -87, -176), turned 0x4000 (+x): 4 a frame.
    let (mut w, h) = enter(&a, "ENTR_BOMBCHU_BOWLING_ALLEY_0", 0, Vec3::new(-135.0, -87.0, -176.0));
    assert_eq!(trap(&w, h).actor.speed_xz, 4.0);
    let (start, mut yaw) = (trap(&w, h).actor.world_pos, trap(&w, h).actor.world_rot.y);
    step(&mut w, h, 0, 500.0, 0.0);
    // Its init's sound.
    assert_eq!(sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE), 1);
    // Actor_UpdatePos moves 1.5 times the speed a frame.
    assert!((trap(&w, h).actor.world_pos.x - (start.x + 6.0)).abs() < 0.01);
    let (mut turns, mut lo, mut hi) = (0, start.x, start.x);
    for _ in 0..600 {
        step(&mut w, h, 0, 500.0, 0.0);
        let p = &trap(&w, h).actor;
        if p.world_rot.y != yaw {
            assert_eq!(p.world_rot.y, yaw.wrapping_add(-0x8000));
            (yaw, turns) = (p.world_rot.y, turns + 1);
        }
        // Never off its line (its own bg check's x and z are thrown away), its shape never turned.
        assert!((p.world_pos.z - start.z).abs() < 0.1 && p.shape_rot.y == 0x4000);
        (lo, hi) = (lo.min(p.world_pos.x), hi.max(p.world_pos.x));
    }
    println!("{turns} turns, x {lo} to {hi}");
    assert!(turns >= 2 && hi - lo > 100.0, "{turns} turns, {lo} to {hi}");
    assert_eq!(sfx(&w, h, NA_SE_EV_SPINE_TRAP_MOVE), 1 + turns);
}

#[test]
fn the_circular_one_goes_round_its_home() {
    let Some(a) = assets() else { return };
    // The Ice Cavern's 0x2620 at (1, -10, 1195): 6 * 40 = 240 across, (2 + 1) * 0x200 = 0x600.
    let home = Vec3::new(1.0, -10.0, 1195.0);
    let (mut w, h) = enter(&a, "ENTR_ICE_CAVERN_0", 1, home);
    let t = trap(&w, h);
    assert_eq!((t.radius, t.angular_vel), (240.0, 0x600));
    let (from, sounds) = (t.angular_pos, sfx(&w, h, NA_SE_EV_ROUND_TRAP_MOVE));
    for n in 1..=128i32 {
        step(&mut w, h, 0, 500.0, 0.0);
        let t = trap(&w, h);
        let angle = (from as i32 + n * 0x600) as i16;
        assert_eq!(t.angular_pos, angle);
        let at = home + Vec3::new(eng_math::sin_s(angle), 0.0, eng_math::cos_s(angle)) * 240.0;
        assert!((t.actor.world_pos.x - at.x).abs() < 0.5 && (t.actor.world_pos.z - at.z).abs() < 0.5, "frame {n}: {} for {at}", t.actor.world_pos);
        // On the cavern's floor, about its home's height.
        assert!((t.actor.world_pos.y - home.y).abs() < 30.0, "frame {n}: y {}", t.actor.world_pos.y);
    }
    // 128 * 0x600 = 3 turns: a sound each.
    assert_eq!(sfx(&w, h, NA_SE_EV_ROUND_TRAP_MOVE) - sounds, 3);
}
