//! GAME-13 milestone 4 against the C: the Wallmaster (`z_en_wallmas.c`) in the adult's Forest
//! Temple (`Bmori1`), entered at `ENTR_FOREST_TEMPLE_0` on `minuet` and put in room 18 (the
//! Floormaster's, whose object it shares: a flat floor at 503), its Floormaster kept still, or in room
//! 19, the placed one's. No fight is scripted: each case spawns or sets a Wallmaster, puts Link
//! where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_floormas::EnFloormas;
use oot_actors::en_item00::EnItem00;
use oot_actors::en_wallmas::{self, ACTOR_EN_WALLMAS, Action, EnWallmas, WMT_FLAG, WMT_PROXIMITY, WMT_TIMER};
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EN_GOMA_JR_FREEZE, NA_SE_OC_ABYSS, NA_SE_VO_LI_DAMAGE_S, NA_SE_VO_LI_TAKEN_AWAY};
use oot_game::collision_check::AC_HIT;
use oot_game::effect::{EFFECT_SS_DEAD_DB, EFFECT_SS_FCIRCLE};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// Room 18's floor (x -2100 to -1740, z -2180 to -1720), Link's place in it and another 300 off.
const FLOOR: f32 = 503.0;
const LINK: Vec3 = Vec3::new(-2040.0, FLOOR, -1800.0);
const ASIDE: Vec3 = Vec3::new(-2040.0, FLOOR, -2100.0);
/// Room 19's Wallmaster (params 1).
const ROOM_19: Vec3 = Vec3::new(-1763.0, 1467.0, -3318.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Adult Link in the temple's `room` at `at` (`minuet`), its actors in, the sounds logged.
fn temple(a: &Arc<GameAssets>, room: i8, at: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(at, 0);
    idle(&mut w, 40);
    w.place_player(at, 0);
    idle(&mut w, 2);
    w
}

/// Room 18 with its Floormaster doing nothing (`EnFloormas_SmallWait`; killed, the room would be
/// clear: its chest's cutscene, and `Actor_Spawn` making no more enemies in it).
fn quiet_room(a: &Arc<GameAssets>) -> PlayState {
    let mut w = temple(a, 18, LINK);
    for h in w.actors.category(oot_game::actor_ctx::ACTORCAT_ENEMY).to_vec() {
        w.actors.downcast_mut::<EnFloormas>(h).expect("room 18's enemies are the Floormaster's three").action = oot_actors::en_floormas::Action::SmallWait;
    }
    w.place_player(LINK, 0);
    idle(&mut w, 1);
    assert_eq!(link(&w).actor.world_pos, LINK, "Link on room 18's floor");
    w
}

fn spawn(w: &mut PlayState, pos: Vec3, params: i16) -> ActorHandle {
    let h = w.actor_spawn(ACTOR_EN_WALLMAS, pos, [0; 3], params).expect("a Wallmaster");
    assert!(w.actors.downcast::<EnWallmas>(h).is_some(), "its object is in room 18's bank");
    h
}

#[track_caller]
fn wm(w: &PlayState, h: ActorHandle) -> &EnWallmas {
    w.actors.downcast::<EnWallmas>(h).unwrap()
}

#[track_caller]
fn wm_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnWallmas {
    w.actors.downcast_mut::<EnWallmas>(h).unwrap()
}

fn link(w: &PlayState) -> &Player {
    w.actors.downcast::<Player>(w.player.unwrap()).unwrap()
}

/// The frames until it's in `action` (fails after `max`).
#[track_caller]
fn until(w: &mut PlayState, h: ActorHandle, action: Action, max: usize) -> usize {
    for n in 0..max {
        if wm(w, h).action == action {
            return n;
        }
        idle(w, 1);
    }
    panic!("{} after {max} frames, not {}", wm(w, h).action.decomp_name(), action.decomp_name());
}

/// A hit as the collision check leaves it: the flag, the damage, the reaction.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let o = wm_mut(w, h);
    o.collider.base.ac_flags |= AC_HIT;
    o.actor.col_chk_info.damage = damage;
    o.actor.col_chk_info.damage_reaction = reaction;
}

/// One dropped beside Link (moved to `ASIDE` as it falls) and walking on the floor.
fn walking(w: &mut PlayState) -> ActorHandle {
    // (Two frames: on the ground again, or its count starts over.)
    w.place_player(LINK, 0);
    idle(w, 2);
    let h = spawn(w, LINK, WMT_TIMER);
    wm_mut(w, h).timer = 1;
    idle(w, 1);
    assert_eq!(wm(w, h).action, Action::Drop);
    w.place_player(ASIDE, 0);
    until(w, h, Action::Walk, 200);
    h
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}

fn effects(w: &PlayState, ty: u8) -> usize {
    w.effect_ss.table.iter().filter(|e| e.life > -1 && e.ty == ty).count()
}

fn drops(w: &PlayState) -> usize {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnItem00>(h).is_some()).count()
}

fn drawn(w: &PlayState, h: ActorHandle) -> DrawOut {
    let mut out = DrawOut::default();
    let o = wm(w, h);
    if o.has_draw() {
        o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    out
}

#[test]
fn room_19s_waits_for_link_near_its_place() {
    let Some(a) = assets() else { return };
    for b in [en_wallmas::BAKE_HAND, en_wallmas::BAKE_FINGER] {
        assert!(pack().unwrap().bake(b).is_ok(), "{b}");
    }
    // Link 700 north of it, at the corridor's other end.
    let w = temple(&a, 19, Vec3::new(-1763.0, 1228.0, -2600.0));
    let all: Vec<_> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnWallmas>(h).is_some()).collect();
    assert_eq!(all.len(), 1);
    let o = wm(&w, all[0]);
    // EnWallmas_Init: the type alone in the params (1), health 4, mass 150, NAVI_ENEMY 0x30;
    // EnWallmas_ProximityOrSwitchInit: no draw, not targetable.
    assert_eq!(o.actor.home_pos, ROOM_19);
    assert_eq!((o.actor.params, o.action, o.drawn), (WMT_PROXIMITY, Action::WaitForProximity, false));
    assert_eq!((o.actor.col_chk_info.health, o.actor.col_chk_info.mass, o.actor.navi_enemy_id), (4, 150, 0x30));
    assert_eq!(o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
}

#[test]
fn the_shadow_grows_over_link_in_the_last_eighty_frames() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = spawn(&mut w, LINK, WMT_TIMER);
    // EnWallmas_TimerInit: 0x82 frames, not targetable.
    assert_eq!((wm(&w, h).action, wm(&w, h).timer), (Action::WaitToDrop, 0x82));
    let from = sfx_len(&w);
    idle(&mut w, 0x82 - 0x51);
    // At 0x51 (81): no shadow yet, no sound; nothing drawn.
    assert_eq!(wm(&w, h).timer, 0x51);
    assert_eq!(wm(&w, h).actor.world_pos, link(&w).actor.world_pos);
    assert_eq!(wm(&w, h).shadow_scale(), None);
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (0, 0));
    assert!(!sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_AIM));
    // At 0x50 NA_SE_EN_FALL_AIM; the shadow (0x50 - timer) × 0.00625: 0 there, 0.1 at 0x40.
    idle(&mut w, 1);
    assert!(sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_AIM));
    assert_eq!(wm(&w, h).shadow_scale(), Some(0.0));
    idle(&mut w, 0x10);
    assert!((wm(&w, h).shadow_scale().unwrap() - 0.1).abs() < 1e-6);
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (0, 1), "the shadow alone");
    // Its middle on the floor under Link.
    let m = out.xlu[0].transform.w_axis;
    assert!((m.x - LINK.x).abs() < 0.1 && (m.y - FLOOR).abs() < 2.0 && (m.z - LINK.z).abs() < 0.1, "{m}");
}

#[test]
fn the_count_starts_over_off_the_ground_and_out_of_reach() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = spawn(&mut w, LINK, WMT_TIMER);
    wm_mut(&mut w, h).timer = 0x30;
    // Link in the air: back to 0x82.
    w.place_player(LINK + Vec3::Y * 120.0, 0);
    idle(&mut w, 2);
    assert_eq!(wm(&w, h).timer, 0x82);
    assert_eq!(wm(&w, h).action, Action::WaitToDrop);
    // The proximity kind: waits hidden for Link within 200 of its home, then counts while he's
    // within 320 of it.
    w.place_player(LINK, 0);
    idle(&mut w, 2);
    let far = spawn(&mut w, LINK + Vec3::X * 210.0, WMT_PROXIMITY);
    idle(&mut w, 2);
    assert_eq!(wm(&w, far).action, Action::WaitForProximity);
    let near = spawn(&mut w, LINK + Vec3::X * 190.0, WMT_PROXIMITY);
    idle(&mut w, 1);
    assert_eq!((wm(&w, near).action, wm(&w, near).drawn, wm(&w, near).timer), (Action::WaitToDrop, true, 0x82));
    // 190 off: it counts.
    idle(&mut w, 5);
    assert_eq!(wm(&w, near).timer, 0x82 - 5);
    // Its home 330 off: it starts over.
    wm_mut(&mut w, near).actor.home_pos.x = LINK.x + 330.0;
    idle(&mut w, 1);
    assert_eq!(wm(&w, near).timer, 0x82);
}

#[test]
fn it_takes_link_back_to_the_entrance() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = spawn(&mut w, LINK, WMT_TIMER);
    wm_mut(&mut w, h).timer = 1;
    idle(&mut w, 1);
    // EnWallmas_SetupDrop: 300 over Link's feet, facing him, targetable; it falls at once at
    // -1.5 (Actor_MoveXZGravity the same frame: 1.5 frames' worth, 2.25).
    let o = wm(&w, h);
    assert_eq!((o.action, o.y_target), (Action::Drop, FLOOR));
    assert_eq!(o.actor.world_pos.y, FLOOR + 300.0 - 2.25);
    assert_eq!(o.actor.world_rot.y, link(&w).actor.shape_rot.y.wrapping_add(i16::MIN));
    assert_ne!(o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    // The hand and its finger more; the shadow at scale.x × 50 = 0.5.
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (2, 1));
    assert_eq!(wm(&w, h).shadow_scale(), Some(0.5));
    // Within his height + 10 of his feet: EnWallmas_SetupTakePlayer, the timer at -30, Link's
    // cutscene mode 37.
    let from = sfx_len(&w);
    until(&mut w, h, Action::TakePlayer, 30);
    assert_eq!(wm(&w, h).timer, -0x1E);
    assert_eq!(wm(&w, h).actor.speed_xz, 0.0);
    let above = wm(&w, h).actor.world_pos.y - FLOOR;
    assert!(above > 5.0 && above < link(&w).cylinder.dim.height as f32 + 10.0, "caught {above} over his feet");
    idle(&mut w, 1);
    assert_eq!(link(&w).cs_mode, en_wallmas::PLAYER_CSACTION_37);
    // The hover's end: his cries, then up 2 a frame for 15 frames and 10 for 15, him 50 under it.
    while wm(&w, h).timer < 0 {
        idle(&mut w, 1);
    }
    assert!(sfx_since(&w, from, NA_SE_VO_LI_DAMAGE_S) && sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_CATCH) && sfx_since(&w, from, NA_SE_VO_LI_TAKEN_AWAY));
    let low = wm(&w, h).actor.world_pos.y;
    assert_eq!(w.transition.trigger, 0);
    idle(&mut w, 15);
    let o = wm(&w, h);
    assert_eq!((o.timer, o.actor.world_pos.y), (0x1E, low + 150.0));
    // At 30: Play_TriggerRespawn, a fade to the entrance's.
    assert!(sfx_since(&w, from, NA_SE_OC_ABYSS));
    assert_ne!(w.transition.trigger, 0);
    assert_eq!(w.transition.next_entrance_index, a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").unwrap());
    assert_eq!(w.save.respawn_flag, -1);
}

#[test]
fn an_invincible_link_isnt_taken() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = spawn(&mut w, LINK, WMT_TIMER);
    wm_mut(&mut w, h).timer = 1;
    idle(&mut w, 1);
    // invincibilityTimer < 0: it falls through him to the floor (EnWallmas_SetupLand).
    let p = w.player.unwrap();
    for _ in 0..40 {
        w.actors.downcast_mut::<Player>(p).unwrap().invincibility_timer = -20;
        idle(&mut w, 1);
        assert_ne!(wm(&w, h).action, Action::TakePlayer);
        if wm(&w, h).action == Action::Land {
            break;
        }
    }
    assert_eq!((wm(&w, h).action, wm(&w, h).actor.world_pos.y), (Action::Land, FLOOR));
}

#[test]
fn missing_him_it_lands_walks_and_goes_back_up() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let from = sfx_len(&w);
    let h = walking(&mut w);
    // EnWallmas_SetupLand: at Link's height, its thud; then the stand-up, and EnWallmas_SetupWalk
    // at 3, its back turning to him.
    assert!(sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_LAND));
    let o = wm(&w, h);
    assert_eq!((o.actor.speed_xz, o.actor.world_pos.y, o.skel.play_speed), (3.0, FLOOR, 3.0));
    let away = o.actor.yaw_towards_player.wrapping_add(i16::MIN);
    let d0 = (away.wrapping_sub(o.actor.world_rot.y) as i32).abs();
    idle(&mut w, 4);
    let o = wm(&w, h);
    let d1 = (away.wrapping_sub(o.actor.world_rot.y) as i32).abs();
    assert!(d1 <= d0, "turning away: {d0} then {d1}");
    assert_eq!(o.actor.shape_rot.y, o.actor.world_rot.y);
    assert!(sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_WALK));
    // One turn of the walk, EnWallmas_JumpToCeiling, then up 30 a frame once past the jump's frame
    // 20.
    until(&mut w, h, Action::JumpToCeiling, 40);
    assert_eq!(wm(&w, h).actor.speed_xz, 0.0);
    until(&mut w, h, Action::ReturnToCeiling, 60);
    while wm(&w, h).skel.cur_frame <= 20.0 {
        idle(&mut w, 1);
    }
    let (y, t) = (wm(&w, h).actor.world_pos.y, wm(&w, h).timer);
    idle(&mut w, 1);
    assert_eq!((wm(&w, h).actor.world_pos.y, wm(&w, h).timer), (y + 30.0, t + 9));
    // Over 900 above him: over Link again, 0x82 frames.
    let n = until(&mut w, h, Action::WaitToDrop, 60);
    assert!(n >= 28, "{n} frames up");
    assert_eq!((wm(&w, h).timer, wm(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (0x82, 0));
}

#[test]
fn the_flag_kind_drops_once_for_its_switch() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    // Switch flag 0x3A in the high byte.
    let params = (0x3A << 8) | WMT_FLAG;
    let h = spawn(&mut w, LINK, params);
    idle(&mut w, 3);
    assert_eq!((wm(&w, h).action, wm(&w, h).switch_flag, wm(&w, h).drawn), (Action::WaitForSwitchFlag, 0x3A, false));
    w.flags.set_switch(0x3A);
    idle(&mut w, 1);
    // EnWallmas_TimerInit, then 0x51.
    assert_eq!((wm(&w, h).action, wm(&w, h).timer), (Action::WaitToDrop, 0x51));
    // Placed again with the flag set: gone.
    let again = w.actor_spawn(ACTOR_EN_WALLMAS, LINK, [0; 3], params).unwrap();
    assert!(w.actors.actor(again).is_none_or(|a| a.killed));
    // Back over 900 above Link: gone for good.
    {
        let o = wm_mut(&mut w, h);
        o.action = Action::ReturnToCeiling;
        o.actor.world_pos.y = FLOOR + 1000.0;
        o.actor.y_dist_to_player = -1000.0;
    }
    idle(&mut w, 2);
    assert!(w.actors.actor(h).is_none_or(|a| a.killed));
}

#[test]
fn a_blow_knocks_it_back_and_up_to_the_ceiling() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = walking(&mut w);
    let from = sfx_len(&w);
    // The Master Sword: 2 of 4. EnWallmas_SetupTakeDamage: 5 along (slowed 0.2 the same frame),
    // 10 up (-1.5), red for 20.
    hit(&mut w, h, 2, en_wallmas::WALLMAS_DMG_REACT_NONE);
    idle(&mut w, 1);
    let o = wm(&w, h);
    assert_eq!((o.action, o.actor.col_chk_info.health), (Action::TakeDamage, 2));
    assert_eq!((o.actor.speed_xz, o.actor.velocity.y), (4.8, 8.5));
    assert_eq!(o.actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_RED);
    assert!(sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_DAMAGE));
    until(&mut w, h, Action::Cooldown, 60);
    assert_eq!(wm(&w, h).actor.speed_xz, 0.0);
    until(&mut w, h, Action::ReturnToCeiling, 60);
}

#[test]
fn killed_it_burns_blue_shrinks_and_drops() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = walking(&mut w);
    let from = sfx_len(&w);
    hit(&mut w, h, 4, en_wallmas::WALLMAS_DMG_REACT_NONE);
    idle(&mut w, 1);
    let o = wm(&w, h);
    assert_eq!((o.action, o.actor.col_chk_info.health, o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (Action::TakeDamage, 0, 0));
    assert!(sfx_since(&w, from, en_wallmas::NA_SE_EN_FALL_DEAD));
    // The damage animation's end: EnWallmas_SetupDie, the flame.
    until(&mut w, h, Action::Die, 60);
    assert_eq!(effects(&w, EFFECT_SS_DEAD_DB), 1);
    let with_flame = drops(&w);
    // 0.01 by 0.0015: 0 on the seventh step.
    let mut n = 0;
    while w.actors.actor(h).is_some_and(|a| !a.killed) {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 20);
    }
    assert_eq!(n, 7);
    // @bug (game): two drops for it: one with the flame, one as it goes (this run's rolls of table
    // 12 give something both times).
    assert!(with_flame > 0 && drops(&w) > with_flame, "{with_flame} with the flame, {} in all", drops(&w));
}

#[test]
fn nuts_and_light_stun_it_and_fire_burns_it() {
    let Some(a) = assets() else { return };
    let mut w = quiet_room(&a);
    let h = walking(&mut w);
    let from = sfx_len(&w);
    // A Deku Nut: no damage, EnWallmas_SetupStun: 0x50 frames, blue, the freeze's sound.
    hit(&mut w, h, 0, en_wallmas::WALLMAS_DMG_REACT_STUN_BLUE);
    idle(&mut w, 1);
    let o = wm(&w, h);
    // (The action runs the same frame: 0x4F.)
    assert_eq!((o.action, o.timer, o.actor.col_chk_info.health), (Action::Stun, 0x4F, 4));
    assert_eq!(o.actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_BLUE);
    assert!(sfx_since(&w, from, NA_SE_EN_GOMA_JR_FREEZE));
    // A second one doesn't start it over.
    hit(&mut w, h, 0, en_wallmas::WALLMAS_DMG_REACT_STUN_BLUE);
    idle(&mut w, 1);
    assert_eq!(wm(&w, h).timer, 0x4E);
    // Fire (4): the ring, and the knock-back out of the stun, its health gone.
    hit(&mut w, h, 4, en_wallmas::WALLMAS_DMG_REACT_BURN);
    idle(&mut w, 1);
    assert_eq!((wm(&w, h).action, wm(&w, h).actor.col_chk_info.health), (Action::TakeDamage, 0));
    assert_eq!(effects(&w, EFFECT_SS_FCIRCLE), 1);
    wm_mut(&mut w, h).actor.kill();
    // (Enemy_StartFinishingBlow holds the actors a few frames.)
    idle(&mut w, 10);
    // Light (4): white, and dead once the stun is over.
    let h = walking(&mut w);
    hit(&mut w, h, 4, en_wallmas::WALLMAS_DMG_REACT_STUN_WHITE);
    idle(&mut w, 1);
    assert_eq!((wm(&w, h).action, wm(&w, h).actor.col_chk_info.health), (Action::Stun, 0));
    assert_eq!(wm(&w, h).actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_GRAY);
    // (freezeFlashTimer, 5, holds it four frames more.)
    assert_eq!(until(&mut w, h, Action::Die, 100), 0x4F + 4);
}
