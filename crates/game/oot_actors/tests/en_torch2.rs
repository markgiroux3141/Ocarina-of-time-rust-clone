//! GAME-16 against the C: Dark Link (`z_en_torch2.c`) and his room (`z_en_blkobj.c`), Water Temple
//! room 13, on a `water-temple` save. No fight is played: each case puts Link where it needs him, sets
//! what the case is about (a swing, a hit) and runs a few frames. Expected values are worked out from
//! the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_B, BTN_Z, PadState};
use glam::Vec3;
use oot_actors::en_blkobj::{Action as RoomAction, EnBlkobj};
use oot_actors::en_torch2::{ActionState, EnTorch2};
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// The room's middle: `En_Blkobj`'s place, and Dark Link's.
const MIDDLE: Vec3 = Vec3::new(-3120.0, 1040.0, -2680.0);

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn link_at(w: &mut PlayState, pos: Vec3, yaw: i16) {
    let h = w.player.unwrap();
    let a = w.actors.actor_mut(h).unwrap();
    a.world_pos = pos;
    a.world_rot.y = yaw;
    a.shape_rot.y = yaw;
}

fn link(w: &mut PlayState) -> &mut Player {
    let h = w.player.unwrap();
    w.actors.downcast_mut(h).unwrap()
}

fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn dark(w: &mut PlayState) -> &mut EnTorch2 {
    let h = all::<EnTorch2>(w)[0];
    w.actors.downcast_mut(h).unwrap()
}
fn room(w: &mut PlayState) -> &mut EnBlkobj {
    let h = all::<EnBlkobj>(w)[0];
    w.actors.downcast_mut(h).unwrap()
}

/// The room, Link `link` from its middle facing `yaw`.
fn enter(a: &Arc<GameAssets>, link: Vec3, yaw: i16) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_WATER_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("water-temple").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    // The way in done.
    idle(&mut w, 60);
    link_at(&mut w, MIDDLE + link, yaw);
    assert!(w.room_request(13));
    idle(&mut w, 1);
    w.room_change_done();
    for _ in 0..3 {
        link_at(&mut w, MIDDLE + link, yaw);
        idle(&mut w, 1);
    }
    w
}

/// Dark Link out, waiting, Link 300 off (z+) facing him. The camera is turned away for the frame he comes in.
fn waiting(a: &Arc<GameAssets>) -> PlayState {
    let mut w = enter(a, Vec3::new(0.0, 0.0, 300.0), i16::MIN);
    room(&mut w).action = RoomAction::SpawnDarkLink;
    room(&mut w).actor.flags &= !ACTOR_FLAG_INSIDE_CULLING_VOLUME;
    let h = all::<EnBlkobj>(&w)[0];
    let mut act = w.actors.take(h).unwrap();
    w.cur_actor = Some(h);
    act.update(&mut w);
    w.cur_actor = None;
    w.actors.put_back(h, act);
    assert_eq!(all::<EnTorch2>(&w).len(), 1);
    w
}

/// The fight on, him `d` from Link on Link's z- side, the two face to face.
fn fighting(a: &Arc<GameAssets>, d: f32) -> PlayState {
    let mut w = waiting(a);
    idle(&mut w, 2);
    let pos = MIDDLE + Vec3::Z * 300.0;
    link_at(&mut w, pos, i16::MIN);
    let dl = dark(&mut w);
    dl.action_state = ActionState::Attack;
    let b = dl.base_mut();
    b.world_pos = pos - Vec3::Z * d;
    b.world_rot.y = 0;
    b.shape_rot.y = 0;
    b.xz_dist_to_player = d;
    b.yaw_towards_player = 0;
    w
}

/// His update alone (`Actor_UpdateAll`'s call).
fn update(w: &mut PlayState) {
    let h = all::<EnTorch2>(w)[0];
    let mut a = w.actors.take(h).unwrap();
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

#[test]
fn the_middle_brings_him_once_it_s_out_of_sight() {
    let Some(a) = assets() else { return };
    // Past 120 from the middle the room waits, and Link's reflection is on the water.
    let mut w = enter(&a, Vec3::new(0.0, 0.0, 130.0), 0);
    assert_eq!(room(&mut w).action, RoomAction::Wait);
    assert_eq!(room(&mut w).alpha, 0);
    // Within it, the middle on screen: ready, nobody yet.
    link_at(&mut w, MIDDLE + Vec3::Z * 110.0, 0);
    idle(&mut w, 2);
    assert_eq!(room(&mut w).action, RoomAction::SpawnDarkLink);
    idle(&mut w, 5);
    assert_eq!(all::<EnTorch2>(&w).len(), 0, "in view");
}

#[test]
fn he_waits_then_the_fight() {
    let Some(a) = assets() else { return };
    let mut w = waiting(&a);
    // Init: alpha 95, health healthCapacity / 8, the scene's place his.
    let hearts = (w.save.health_capacity >> 3) as u8;
    let d = dark(&mut w);
    assert_eq!((d.alpha, d.action_state, d.base().col_chk_info.health), (95, ActionState::Wait, hearts));
    idle(&mut w, 3);
    let d = dark(&mut w);
    // 25 from his place on Link's side (z+), facing him; Player's update then has the tree push him a
    // few off its trunk.
    assert!((d.base().world_pos.x - MIDDLE.x).abs() < 5.0 && (d.base().world_pos.z - (MIDDLE.z + 25.0)).abs() < 5.0, "{:?}", d.base().world_pos);
    assert_eq!((d.action_state, d.z_target_flag), (ActionState::Wait, false));
    // Within 120 of him the fight's on, and he holds Z on Link.
    link_at(&mut w, MIDDLE + Vec3::Z * 140.0, i16::MIN);
    idle(&mut w, 2);
    let d = dark(&mut w);
    assert_eq!((d.action_state, d.z_target_flag), (ActionState::Attack, true));
    idle(&mut w, 1);
    assert_ne!(dark(&mut w).input.cur.button & BTN_Z, 0);
}

#[test]
fn he_closes_in_as_player_does() {
    let Some(a) = assets() else { return };
    let mut w = fighting(&a, 300.0);
    let z0 = dark(&mut w).base().world_pos.z;
    let mut fastest = 0.0f32;
    for _ in 0..12 {
        idle(&mut w, 1);
        fastest = fastest.max(dark(&mut w).player.linear_velocity);
    }
    let d = dark(&mut w);
    // The stick is hard over (127): he walks toward Link by Player's own action, under Player's run limit.
    assert!(d.base().world_pos.z > z0 + 15.0, "{} from {z0}", d.base().world_pos.z);
    assert!(fastest > 2.0 && fastest < 9.0, "{fastest}");
    // Player's own Link hasn't been moved by it, nor taken his input.
    assert_eq!(link(&mut w).linear_velocity, 0.0);
}

#[test]
fn he_mirrors_a_slash_and_steps_on_to_a_stab() {
    let Some(a) = assets() else { return };
    // A forward slash (PLAYER_MWA_FORWARD_SLASH_1H, 0) at 60: B, his stick still: his own slash begins
    // (its action first runs the next frame), and by the end of that the counter's on (sCounterState
    // 1 then 2).
    let mut w = fighting(&a, 60.0);
    link(&mut w).melee_weapon_state = 1;
    link(&mut w).melee_weapon_animation = 0;
    update(&mut w);
    let d = dark(&mut w);
    assert_eq!(d.input.press.button & (BTN_A | BTN_B), BTN_B);
    assert_eq!((d.input.cur.stick_x, d.input.cur.stick_y, d.counter_state), (0, 0, 0));
    update(&mut w);
    let d = dark(&mut w);
    assert_eq!((d.counter_state, d.player.melee_weapon_state), (2, 1));
    // A stab (12) with Link locked on: on to the blade, Link held (PLAYER_STATE3_2), not targetable.
    let mut w = fighting(&a, 60.0);
    {
        let l = link(&mut w);
        l.melee_weapon_state = 1;
        l.melee_weapon_animation = 12;
        l.state1 |= 1 << 4; // PLAYER_STATE1_HOSTILE_LOCK_ON
    }
    dark(&mut w).base_mut().is_targeted = true;
    update(&mut w);
    let l = link(&mut w);
    assert_eq!((l.melee_weapon_state, l.linear_velocity), (0, 0.0));
    assert_ne!(l.state3 & 1 << 2, 0);
    let d = dark(&mut w);
    assert_eq!((d.sword_jump_state, d.sword_jump_timer, d.player.linear_velocity), (1, 27, 0.0));
    assert_eq!(d.base().flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    // The drawn height: 2000 a frame up to 2630.
    assert_eq!(d.base().shape_y_offset, 2000.0);
    // Not locked on: a backflip (A, the stick away).
    let mut w = fighting(&a, 60.0);
    link(&mut w).melee_weapon_state = 1;
    link(&mut w).melee_weapon_animation = 12;
    update(&mut w);
    let d = dark(&mut w);
    assert_ne!(d.input.press.button & BTN_A, 0);
    assert_eq!((d.sword_jump_state, d.stick_tilt, d.stick_angle), (0, 127.0, i16::MIN));
}

/// Puts a hit of `damage` on him.
fn hit(w: &mut PlayState, damage: u8) {
    let d = dark(w);
    d.player.invincibility_timer = 0;
    d.player.cylinder.base.ac_flags |= AC_HIT;
    d.base_mut().col_chk_info.damage = damage;
    d.base_mut().col_chk_info.damage_reaction = 0;
}

#[test]
fn a_hit_sends_him_through_the_floor_and_up_behind_link() {
    let Some(a) = assets() else { return };
    let mut w = fighting(&a, 200.0);
    let hearts = dark(&mut w).base().col_chk_info.health;
    hit(&mut w, 2);
    update(&mut w);
    let d = dark(&mut w);
    assert_eq!((d.action_state, d.base().col_chk_info.health), (ActionState::Damage, hearts - 2));
    assert_ne!(d.player.state3 & 1, 0);
    // Down past 160 under the floor, then on it 120 behind Link's back (Link faces z-).
    let mut lowest = f32::MAX;
    for _ in 0..80 {
        idle(&mut w, 1);
        let y = dark(&mut w).base().world_pos.y;
        lowest = lowest.min(y);
        if dark(&mut w).action_state != ActionState::Damage {
            break;
        }
    }
    assert!(lowest < MIDDLE.y - 100.0, "{lowest}");
    let l = link(&mut w).actor.world_pos;
    let d = dark(&mut w);
    assert_eq!(d.action_state, ActionState::Attack);
    // (Then his own fall and knockback of that frame.)
    let off = d.base().world_pos - (l + Vec3::Z * 120.0);
    assert!(off.x.abs() < 1.0 && off.z.abs() < 10.0 && off.y.abs() < 30.0, "{} by {l}", d.base().world_pos);
}

#[test]
fn beaten_he_fades_and_the_room_is_itself() {
    let Some(a) = assets() else { return };
    let mut w = fighting(&a, 200.0);
    let hearts = dark(&mut w).base().col_chk_info.health;
    hit(&mut w, hearts);
    update(&mut w);
    assert_eq!(dark(&mut w).action_state, ActionState::Death);
    // Enemy_StartFinishingBlow holds everyone 4 frames; then sAlpha 95 - 13 a frame: 4 after 7, gone in
    // the 8th.
    idle(&mut w, 4 + 7);
    assert_eq!(dark(&mut w).alpha, 4);
    assert!(!w.flags.get_clear(13));
    idle(&mut w, 2);
    assert_eq!(all::<EnTorch2>(&w).len(), 0);
    // The room's clear flag, then (after 100) the illusion fades, at most 5 a frame: 255 in 51 to 70 more.
    idle(&mut w, 1);
    assert!(w.flags.get_clear(13));
    assert_eq!(room(&mut w).alpha, 0);
    idle(&mut w, 99);
    assert!(room(&mut w).alpha <= 1 && room(&mut w).bg.is_some());
    idle(&mut w, 75);
    assert_eq!((room(&mut w).alpha, room(&mut w).action), (255, RoomAction::DoNothing));
    assert_eq!(room(&mut w).bg, None);
}
