//! GAME-13 milestone 4 against the C: the Bubbles (`z_en_bb.c`), adult Link on `minuet` with the
//! room changed: the blue and the green in the Forest Temple's room 18 (`Bmori1`: a flat floor at
//! 503, and `object_Bb` in its bank), its Floormaster kept still; the red in the Fire Temple's room
//! 1 (`HIDAN`: lava at 0 round islands at 20); the white and the big green on their paths in the
//! Spirit Temple (`jyasinzou`, rooms 26 and 3). No fight is scripted: each case spawns or sets a
//! Bubble, puts Link where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_bb::{self, ACTOR_EN_BB, Action, BBGREEN_FLAME_OFF, BBGREEN_FLAME_ON, BBRED_ATTACK, BBRED_HIDE, BBRED_WAIT, ENBB_BLUE, ENBB_GREEN_BIG, ENBB_KILL_TRAIL, ENBB_WHITE, EnBb, MoveMode};
use oot_actors::en_bom::ACTOR_EN_BOM;
use oot_actors::en_floormas::EnFloormas;
use oot_actors::en_part::EnPart;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::NA_SE_EN_GOMA_JR_FREEZE;
use oot_game::collision_check::{AC_HIT, AT_BOUNCED, AT_HIT};
use oot_game::effect::EFFECT_SS_EN_ICE;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// Room 18 of the Forest Temple: its floor, Link's place, and the Bubbles' 200 off.
const FLOOR: f32 = 503.0;
const LINK: Vec3 = Vec3::new(-2000.0, FLOOR, -2120.0);
const HERE: Vec3 = Vec3::new(-2000.0, FLOOR, -1920.0);
/// The params (`EnBbType` in the low byte).
const BLUE: i16 = 0xFFFFu16 as i16;
const RED: i16 = 0xFFFEu16 as i16;
/// Room 20's green ones': a circle of 20.
const GREEN: i16 = 0x01FC;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Adult Link in `room` of `entrance`'s dungeon at `at` (`minuet`), its actors in, the sounds
/// logged.
fn dungeon(a: &Arc<GameAssets>, entrance: &str, room: i8, at: Vec3) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(at, 0);
    idle(&mut w, 20);
    w.place_player(at, 0);
    idle(&mut w, 2);
    w
}

/// Room 18, its Floormaster's three doing nothing (`EnFloormas_SmallWait`).
fn room_18(a: &Arc<GameAssets>) -> PlayState {
    let mut w = dungeon(a, "ENTR_FOREST_TEMPLE_0", 18, LINK);
    for h in w.actors.category(oot_game::actor_ctx::ACTORCAT_ENEMY).to_vec() {
        w.actors.downcast_mut::<EnFloormas>(h).expect("room 18's enemies are the Floormaster's three").action = oot_actors::en_floormas::Action::SmallWait;
    }
    w.place_player(LINK, 0);
    idle(&mut w, 2);
    w
}

fn spawn(w: &mut PlayState, pos: Vec3, yaw: i16, params: i16) -> ActorHandle {
    let h = w.actor_spawn(ACTOR_EN_BB, pos, [0, yaw, 0], params).expect("a Bubble");
    assert!(w.actors.downcast::<EnBb>(h).is_some(), "its object is in the room's bank");
    h
}

#[track_caller]
fn bb(w: &PlayState, h: ActorHandle) -> &EnBb {
    w.actors.downcast::<EnBb>(h).unwrap()
}

#[track_caller]
fn bb_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnBb {
    w.actors.downcast_mut::<EnBb>(h).unwrap()
}

fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}

/// The Bubbles of a type.
fn of_type(w: &PlayState, ty: i16) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnBb>(h).is_some_and(|b| b.ty() == ty && !b.actor.killed)).collect()
}

/// The frames until `f` (fails after `max`).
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

/// A hit as the collision check leaves it: the flag, the damage, the reaction.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let b = bb_mut(w, h);
    b.collider.base.ac_flags |= AC_HIT;
    b.actor.col_chk_info.damage = damage;
    b.actor.col_chk_info.damage_reaction = reaction;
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

fn parts(w: &PlayState) -> Vec<i16> {
    w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnPart>(h)).filter(|p| !p.actor.killed).map(|p| p.actor.params).collect()
}

fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let mut out = DrawOut::default();
    let b = bb(w, h);
    if b.has_draw() {
        b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    (out.opa.len(), out.xlu.len())
}

#[test]
fn room_11s_are_blue_and_burning() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in [en_bb::BAKE.to_string(), en_bb::FLAME_BAKE.to_string()].into_iter().chain(en_bb::LIMB_DLISTS.iter().flatten().map(|s| oot_actors::en_part::part_bake_name(en_bb::OBJECT, s))) {
        assert!(p.bake(&b).is_ok(), "{b}");
    }
    let w = dungeon(&a, "ENTR_FOREST_TEMPLE_0", 11, Vec3::new(-1578.0, 383.0, -1000.0));
    let all = of_type(&w, ENBB_BLUE);
    assert_eq!(all.len(), 3);
    for h in all {
        let b = bb(&w, h);
        // EnBb_Init: 4 health, NAVI_ENEMY 0x1C, 0.01, 8 damage, a sphere of 4 × 3, arrows carrying
        // it off; its flame full.
        assert_eq!((b.action, b.actor.col_chk_info.health, b.actor.navi_enemy_id, b.actor.scale), (Action::Blue, 4, 0x1C, Vec3::splat(0.01)));
        assert_eq!((b.collider.elements[0].info.at_dmg_info.damage, b.collider.elements[0].dim.world_sphere.radius), (8, 12));
        assert_ne!(b.actor.flags & oot_actors::en_arrow::ACTOR_FLAG_CAN_ATTACH_TO_ARROW, 0);
        assert_eq!((b.flame_scale_y, b.flame_scale_x), (80.0, 100.0));
        assert_eq!((b.flame_prim_blue, b.flame_env_color), (255, [0, 0, 255]));
        // The skull, and the flame in the translucent list.
        assert_eq!(drawn(&w, h), (1, 1));
    }
}

#[test]
fn a_blue_one_darts_at_link() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    // Link 190 off: over 150, within 200.
    let h = spawn(&mut w, LINK + Vec3::Z * 190.0, 0, BLUE);
    idle(&mut w, 1);
    // SetupBlue: 40 to 60 frames.
    assert!((38..=60).contains(&bb(&w, h).timer), "{}", bb(&w, h).timer);
    {
        let b = bb_mut(&mut w, h);
        b.timer = 1;
        b.charge = false;
        b.action_state = 0;
    }
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert!(b.charge);
    assert!((6.0..7.5).contains(&b.max_speed_xz) && (20..25).contains(&b.timer), "{} {}", b.max_speed_xz, b.timer);
    assert_eq!(b.action_var2, b.actor.yaw_towards_player);
    assert!(b.skel.is("object_Bb_Anim_000184"));
    // Its speed by 0.5 a frame; its height towards 50 over the floor (its bob and flyHeightMod
    // over and under it).
    idle(&mut w, 4);
    let b = bb(&w, h);
    assert_eq!(b.actor.speed_xz, 2.0);
    let up = b.actor.world_pos.y - FLOOR;
    assert!((30.0..70.0).contains(&up), "{up} up");
    // Its bite's AT_HIT: NA_SE_EN_BUBLE_BITE, off to the side of him.
    let from = sfx_len(&w);
    bb_mut(&mut w, h).collider.base.at_flags |= AT_HIT;
    idle(&mut w, 1);
    assert!(sfx_since(&w, from, en_bb::NA_SE_EN_BUBLE_BITE));
    let b = bb(&w, h);
    let off = b.actor.world_rot.y.wrapping_sub(b.actor.yaw_towards_player);
    assert_eq!((off as i32).abs(), 0x4000);
}

#[test]
fn its_flame_guards_a_blue_one_from_the_sword() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    // Burning: the blow does nothing.
    hit(&mut w, h, 2, 0);
    idle(&mut w, 1);
    assert_eq!((bb(&w, h).action, bb(&w, h).actor.col_chk_info.health), (Action::Blue, 4));
    // The shield (AT_BOUNCED): EnBb_SetupDown, the flame out, 200 frames of hopping.
    let from = sfx_len(&w);
    bb_mut(&mut w, h).collider.base.at_flags |= AT_BOUNCED;
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.timer, b.flame_scale_x, b.actor.gravity, b.actor.speed_xz), (Action::Down, 199, 0.0, -2.0, 3.0));
    assert!(sfx_since(&w, from, en_bb::NA_SE_EN_BUBLE_DOWN));
    // Out: the Master Sword's 2 and EnBb_SetupDamage: red, back at 7 (0.5 less the same frame).
    hit(&mut w, h, 2, 0);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.col_chk_info.health, b.actor.speed_xz, b.actor.shape_y_offset), (Action::Damage, 2, -6.5, 1500.0));
    assert_eq!(b.actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_RED);
    // -6.5 by 0.5: thirteen frames more, then down again.
    assert_eq!(until(&mut w, 40, |w| bb(w, h).action == Action::Down), 13);
    assert_eq!(bb(&w, h).actor.shape_y_offset, 200.0);
    // It hops: 10 up off the floor.
    until(&mut w, 40, |w| bb(w, h).actor.velocity.y == 8.0);
    // 200 frames on it burns again.
    until(&mut w, 210, |w| bb(w, h).action == Action::Blue);
    idle(&mut w, 10);
    assert_eq!((bb(&w, h).flame_scale_y, bb(&w, h).flame_scale_x), (80.0, 100.0));
}

#[test]
fn arrows_hurt_a_burning_one_and_nuts_stun_it() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    // A normal arrow (2, 14): hurt, down, and (its flame out by now) EnBb_SetupDamage too.
    hit(&mut w, h, 2, 14);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.col_chk_info.health, b.flame_scale_x), (Action::Damage, 2, 0.0));
    // The Deku Nut (0, 15): EnBb_SetupStunned, blue for 80 frames, falling.
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    let from = sfx_len(&w);
    hit(&mut w, h, 0, 15);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.col_chk_info.health, b.flame_scale_x, b.actor.gravity, b.actor.speed_xz), (Action::Stunned, 4, 0.0, -2.0, 0.0));
    assert!(sfx_since(&w, from, NA_SE_EN_GOMA_JR_FREEZE));
    let n = until(&mut w, 100, |w| bb(w, h).action == Action::Down);
    assert!((78..=81).contains(&n), "{n} frames stunned");
    // Ice magic (3, 9): the same stun, and its ice.
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    hit(&mut w, h, 3, 9);
    idle(&mut w, 1);
    assert_eq!((bb(&w, h).action, bb(&w, h).actor.col_chk_info.health), (Action::Stunned, 1));
    // EnBb_Draw's fireIceTimer from 0x30: a chunk every four frames.
    assert_eq!(bb(&w, h).fire_ice_timer, 0x2F);
    idle(&mut w, 3);
    assert_eq!((bb(&w, h).fire_ice_timer, effects(&w, EFFECT_SS_EN_ICE)), (0x2C, 1));
}

#[test]
fn killed_it_breaks_into_six() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    // An arrow with 2 health left: EnBb_SetupDeath, back at 7, five frames tumbling.
    bb_mut(&mut w, h).actor.col_chk_info.health = 2;
    hit(&mut w, h, 2, 14);
    idle(&mut w, 1);
    let b = bb(&w, h);
    // (Its first frame of EnBb_Death the same frame: 4, and its pitch back to 0.)
    assert_eq!((b.action, b.timer, b.actor.speed_xz, b.actor.shape_rot.x), (Action::Kill, 4, -7.0, 0));
    assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert!(parts(&w).is_empty());
    // Four frames, the break asked for, the draw's limbs taken, and the pieces: the lists of limbs
    // 4, 8, 9, 13, 14 and 15, En_Part 3.
    let n = until(&mut w, 20, |w| gone(w, h));
    assert!((5..=6).contains(&n), "{n} frames");
    assert_eq!(parts(&w), vec![3; 6]);
}

#[test]
fn a_bomb_draws_a_blue_one() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    let h = spawn(&mut w, HERE, 0, BLUE);
    idle(&mut w, 1);
    // En_Bom's params 0 (BOMB_BODY), 100 off: EnBb_FindExplosive within 300; the hop's phase from
    // -0x8000 by 0x1000.
    let bomb = w.actor_spawn(ACTOR_EN_BOM, HERE + Vec3::X * 100.0, [0; 3], 0).unwrap();
    let d = bb(&w, h).actor.world_pos.distance(w.actors.actor(bomb).unwrap().world_pos);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.target_actor, b.action_var1), (Some(bomb), i16::MIN + 0x1000));
    // Sixteen frames of the hop, circling in.
    idle(&mut w, 15);
    let b = bb(&w, h);
    assert_eq!(b.action_var1, 0);
    assert!(b.actor.world_pos.distance(w.actors.actor(bomb).unwrap().world_pos) < d);
}

#[test]
fn a_green_ones_flame_goes_on_and_off() {
    let Some(a) = assets() else { return };
    let mut w = room_18(&a);
    let home = HERE + Vec3::Y * 60.0;
    let h = spawn(&mut w, home, 0, GREEN);
    let b = bb(&w, h);
    // EnBb_InitGreen: 1 health, on its circle: (0, 20, 0) turned by bobPhase about z.
    assert_eq!((b.action, b.actor.col_chk_info.health, b.bob_size, b.flame_env_color), (Action::Green, 1, 20.0, [0, 255, 0]));
    assert!((b.actor.world_pos.distance(home) - 20.0).abs() < 0.01);
    assert!((180..210).contains(&b.action_var2));
    // Round it, in the plane it faces across.
    idle(&mut w, 40);
    let b = bb(&w, h);
    assert!((b.actor.world_pos.distance(home) - 20.0).abs() < 5.0, "{}", b.actor.world_pos);
    assert!((b.actor.world_pos.z - home.z).abs() < 0.1);
    // Burning, the sword does nothing.
    hit(&mut w, h, 2, 0);
    idle(&mut w, 1);
    assert_eq!((bb(&w, h).action, bb(&w, h).actor.col_chk_info.health), (Action::Green, 1));
    bb_mut(&mut w, h).collider.base.ac_flags &= !AC_HIT;
    // The shield: actionVar2 1, the same frame's count 0: the flame off, 60 to 90 frames, 10 a
    // frame smaller.
    let from = sfx_len(&w);
    bb_mut(&mut w, h).collider.base.at_flags |= AT_BOUNCED;
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action_state, b.flame_scale_y, b.flame_scale_x), (BBGREEN_FLAME_OFF, 70.0, 90.0));
    assert!((59..90).contains(&b.timer));
    assert!(sfx_since(&w, from, en_bb::NA_SE_EN_BUBLE_DOWN));
    // On again at its end.
    until(&mut w, 100, |w| bb(w, h).action_state == BBGREEN_FLAME_ON);
    assert!(sfx_since(&w, from, en_bb::NA_SE_EN_BUBLE_UP));
    // Off, one blow kills it.
    {
        let b = bb_mut(&mut w, h);
        b.flame_scale_x = 0.0;
        b.action_state = BBGREEN_FLAME_OFF;
        b.timer = 60;
    }
    hit(&mut w, h, 2, 0);
    idle(&mut w, 1);
    assert_eq!((bb(&w, h).action, bb(&w, h).actor.col_chk_info.health), (Action::Kill, 0));
}

#[test]
fn the_big_green_one_goes_along_its_path() {
    let Some(a) = assets() else { return };
    // Room 3's (0x04FB): path 0 ((-1570, -200, -930), (-1570, 120, -930) and back), a circle of 80.
    let mut w = dungeon(&a, "ENTR_SPIRIT_TEMPLE_0", 3, Vec3::new(-1580.0, 30.0, -620.0));
    let h = of_type(&w, ENBB_GREEN_BIG)[0];
    let b = bb(&w, h);
    assert_eq!((b.path, b.bob_size, b.actor.scale, b.collider.elements[0].dim.world_sphere.radius), (0, 80.0, Vec3::splat(0.03), 66));
    // Its circle's middle (home) up at 10 a frame, the path straight up.
    let y = b.actor.home_pos.y;
    assert!((-200.0..120.0).contains(&y), "{y}");
    let to = b.waypoint_pos.y;
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.actor.home_pos.x, b.actor.home_pos.z), (-1570.0, -930.0));
    assert!(((b.actor.home_pos.y - y).abs() - 10.0).abs() < 0.1 && (to - b.actor.home_pos.y).abs() < (to - y).abs(), "{y} to {}", b.actor.home_pos.y);
}

#[test]
fn white_ones_fly_their_paths_and_take_every_blow() {
    let Some(a) = assets() else { return };
    let mut w = dungeon(&a, "ENTR_SPIRIT_TEMPLE_0", 26, Vec3::new(-300.0, 1743.0, -400.0));
    let mut all = of_type(&w, ENBB_WHITE);
    all.sort_by_key(|&h| bb(&w, h).path);
    assert_eq!(all.iter().map(|&h| bb(&w, h).path).collect::<Vec<_>>(), vec![1, 2, 3]);
    let h = all[0];
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.navi_enemy_id, b.actor.col_chk_info.health), (Action::White, 0x1D, 4));
    assert!(b.blure_idx.is_some());
    // No flame drawn.
    assert_eq!(drawn(&w, h), (1, 0));
    // To its next point at 10 a frame through the air (BBMOVE_NOCLIP), and there, spinning 0x1F40 a
    // frame.
    until(&mut w, 120, |w| bb(w, h).max_speed_xz == 0.0);
    let b = bb(&w, h);
    assert_eq!((b.actor.world_pos, b.move_mode), (b.waypoint_pos, MoveMode::Normal));
    let (yaw, point) = (b.actor.world_rot.y, b.waypoint);
    idle(&mut w, 1);
    assert_eq!(bb(&w, h).actor.world_rot.y, yaw.wrapping_add(0x1F40));
    until(&mut w, 80, |w| bb(w, h).waypoint != point);
    // The Master Sword: 2 of 4, thrown back at 8, still white.
    hit(&mut w, h, 2, 14);
    idle(&mut w, 1);
    let b = bb(&w, h);
    // (0.5 less in EnBb_White the same frame.)
    assert_eq!((b.action, b.actor.col_chk_info.health, b.actor.speed_xz), (Action::White, 2, -7.5));
    // The fire arrow (4, 5): dead, its pieces on fire (11), flames on it as it goes.
    hit(&mut w, h, 4, 5);
    idle(&mut w, 1);
    assert_eq!((bb(&w, h).action, bb(&w, h).fire_ice_timer), (Action::Kill, 0x2F));
    until(&mut w, 20, |w| gone(w, h));
    assert_eq!(parts(&w), vec![11; 6]);
}

/// The Fire Temple's room 1, Link on the island at (1560, 20, 20), and a red one of the test's own
/// in the lava 180 south of him, facing him.
fn lava(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = dungeon(a, "ENTR_FIRE_TEMPLE_0", 1, Vec3::new(1560.0, 20.0, 20.0));
    let h = spawn(&mut w, Vec3::new(1560.0, 0.0, 200.0), i16::MIN, RED);
    (w, h)
}

#[test]
fn a_red_one_jumps_out_with_its_flames() {
    let Some(a) = assets() else { return };
    let (mut w, h) = lava(&a);
    let b = bb(&w, h);
    // EnBb_SetupRed: hidden 80 under, not targetable, its bite on fire.
    assert_eq!((b.action, b.action_state, b.move_mode, b.actor.world_pos.y, b.actor.home_pos.y), (Action::Red, BBRED_WAIT, MoveMode::Hidden, -80.0, -80.0));
    assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert_eq!(b.collider.elements[0].info.at_dmg_info.hit_special_effect, oot_game::collision_check::HIT_SPECIAL_EFFECT_FIRE);
    assert_eq!(drawn(&w, h), (0, 0));
    // Link within 250 in front: up at 18 (less 1), 5 along, the trail out.
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action_state, b.move_mode, b.actor.velocity.y, b.actor.speed_xz, b.timer), (BBRED_ATTACK, MoveMode::NoClip, 17.0, 5.0, 7));
    let mut trail = Vec::new();
    let mut next = b.actor.child;
    let mut parent = Some(h);
    while let Some(c) = next {
        let f = bb(&w, c);
        assert_eq!((f.actor.parent, f.target_actor, f.action), (parent, Some(h), Action::FlameTrail));
        trail.push(c);
        parent = Some(c);
        next = f.actor.child;
    }
    assert_eq!(trail.len(), 5);
    // Each smaller and fainter: alpha 255 - 40 i, 0.8 - 0.075 i, 1 - 0.094 i.
    for (i, &c) in trail.iter().enumerate() {
        let (f, k) = (bb(&w, c), i as f32);
        assert_eq!((f.action_var1, f.flame_prim_alpha, f.action_var2), (i as i16 + 1, 255 - 40 * i as u8, 255 - 40 * i as i16));
        assert!((f.actor.scale.y - (0.8 - 0.075 * k)).abs() < 1e-6 && (f.actor.scale.z - (1.0 - 0.094 * k)).abs() < 1e-6);
        assert_eq!(drawn(&w, c), (0, 1));
    }
    // Their 2, 4 .. 10 frames over, each where the one before was.
    idle(&mut w, 12);
    let prev = w.actors.actor(trail[0]).unwrap().prev_pos;
    assert_ne!(prev, bb(&w, h).actor.world_pos);
    // (trail[1] updates before or after trail[0], a frame's difference at the most.)
    let d = bb(&w, trail[1]).actor.world_pos.distance(prev);
    assert!(d < 40.0, "{d} off");
    // Out of the lava it can be targeted.
    assert_ne!(bb(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
}

#[test]
fn a_red_one_back_in_the_lava_hides_and_goes_home() {
    let Some(a) = assets() else { return };
    let (mut w, h) = lava(&a);
    idle(&mut w, 1);
    let trail = bb(&w, h).actor.child.unwrap();
    // Dropped back over lava: BBRED_HIDE for 10 frames, home, and 120 frames' wait; the trail told
    // to go.
    until(&mut w, 5, |w| bb(w, h).action_state == BBRED_ATTACK);
    {
        let b = bb_mut(&mut w, h);
        b.timer = 0;
        b.actor.world_pos = Vec3::new(1560.0, 6.0, 260.0);
        b.actor.prev_pos = b.actor.world_pos;
        b.actor.speed_xz = 0.0;
        b.actor.velocity.y = -10.0;
    }
    until(&mut w, 6, |w| bb(w, h).action_state == BBRED_HIDE);
    assert_eq!((bb(&w, h).move_mode, bb(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (MoveMode::Hidden, 0));
    until(&mut w, 12, |w| bb(w, h).action_state == BBRED_WAIT);
    let b = bb(&w, h);
    assert_eq!((b.actor.world_pos, b.timer, b.actor.child), (Vec3::new(1560.0, -80.0, 200.0), 120, None));
    assert_eq!(bb(&w, trail).ty(), ENBB_KILL_TRAIL);
    // 255 by 20: the first flame gone in 14 frames or so.
    let n = until(&mut w, 20, |w| gone(w, trail));
    assert!(n >= 12, "{n} frames");
    // Link still in front: not before its 120 frames.
    assert_eq!(bb(&w, h).action_state, BBRED_WAIT);
}

#[test]
fn a_red_one_shrugs_nuts_off_and_loses_its_trail_to_a_sword() {
    let Some(a) = assets() else { return };
    let (mut w, h) = lava(&a);
    idle(&mut w, 1);
    until(&mut w, 12, |w| bb(w, h).move_mode == MoveMode::Normal);
    // A Deku Nut (13): one frame held, nothing else.
    let at = bb(&w, h).actor.world_pos;
    hit(&mut w, h, 0, 13);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.col_chk_info.health, b.actor.world_pos), (Action::Red, 4, at));
    idle(&mut w, 1);
    assert_ne!(bb(&w, h).actor.world_pos, at);
    // The Master Sword (2, 14): hurt though it burns, down, its trail gone.
    hit(&mut w, h, 2, 14);
    idle(&mut w, 1);
    let b = bb(&w, h);
    assert_eq!((b.action, b.actor.col_chk_info.health, b.actor.child), (Action::Damage, 2, None));
    until(&mut w, 40, |w| of_type(w, ENBB_KILL_TRAIL).is_empty());
}
