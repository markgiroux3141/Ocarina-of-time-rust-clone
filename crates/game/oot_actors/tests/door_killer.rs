//! The Fire Temple's traps against the C: the false door (`z_door_killer.c`) in the maze of fire
//! walls (room 10: the one over the wall to be bombed, switch flag 0x12), and the flying floor
//! tiles (`z_en_yukabyun.c`) in room 19; adult Link on `forest-medallion`. Each case puts Link in
//! place or sets a hit, and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::door_killer::{self, ACTOR_DOOR_KILLER, Action, DoorKiller};
use oot_actors::en_bom::{ACTOR_EN_BOM, EnBom};
use oot_actors::en_yukabyun::{self, ACTOR_EN_YUKABYUN, EnYukabyun};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::collision_check::*;
use oot_game::effect::EFFECT_SS_HAHEN;
use oot_game::interface::DO_ACTION_OPEN;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// The false door over the wall to be bombed (`HIDAN_room_10`: params 0x1200), and the way it
/// faces.
const DOOR: Vec3 = Vec3::new(-2576.0, 2840.0, -245.0);
const DOOR_YAW: i16 = 0x6000;
const FLAG: i32 = 0x12;
/// Link's place on room 19's floor, and a tile's, 250 from him: 8 under the floor, as the room's own.
const FLOOR: f32 = 240.0;
const TILES_LINK: Vec3 = Vec3::new(1250.0, FLOOR, -1560.0);
const TILE: Vec3 = Vec3::new(1250.0, 232.0, -1810.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn press(w: &mut PlayState, button: u16) {
    let p = PadState { button, stick_x: 0, stick_y: 0 };
    w.tick_with(scripted_input(PadState::default(), p));
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Link at `at` in the temple's `room`, its actors in.
fn temple(a: &Arc<GameAssets>, room: i8, at: Vec3, yaw: i16) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("forest-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(at, yaw);
    idle(&mut w, 3);
    w
}

/// `off` in front of the door.
fn in_front(off: f32) -> Vec3 {
    DOOR + Vec3::new(eng_math::sin_s(DOOR_YAW), 0.0, eng_math::cos_s(DOOR_YAW)) * off
}

/// Link `off` in front of the false door, facing it.
fn at_door(a: &Arc<GameAssets>, off: f32) -> (PlayState, ActorHandle) {
    let mut w = temple(a, 10, in_front(off), DOOR_YAW ^ i16::MIN);
    // (The entrance's walk in over.)
    idle(&mut w, 20);
    w.place_player(in_front(off), DOOR_YAW ^ i16::MIN);
    idle(&mut w, 2);
    let h = doors(&w).into_iter().find(|&h| dk(&w, h).actor.home_pos == DOOR).expect("the door");
    (w, h)
}

fn doors(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<DoorKiller>(h).is_some_and(|d| !d.actor.killed)).collect()
}
/// The broken pieces (params 1 to 4).
fn pieces(w: &PlayState) -> Vec<ActorHandle> {
    doors(w).into_iter().filter(|&h| dk(w, h).actor.params & 0xFF != 0).collect()
}

#[track_caller]
fn dk(w: &PlayState, h: ActorHandle) -> &DoorKiller {
    w.actors.downcast::<DoorKiller>(h).unwrap()
}
#[track_caller]
fn tile(w: &PlayState, h: ActorHandle) -> &EnYukabyun {
    w.actors.downcast::<EnYukabyun>(h).unwrap()
}

fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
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

/// Link's hit on the door's cylinder, as the collision check leaves it.
fn hit(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    let c = &mut w.actors.downcast_mut::<DoorKiller>(h).unwrap().collider_cylinder;
    c.base.ac_flags |= AC_HIT;
    c.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: 0, damage: 0 }, ac_dmg_info: Default::default(), elem_material: 0 });
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}
fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}

/// The opaque meshes an actor draws.
fn drawn(w: &PlayState, a: &dyn ActorImpl) -> Vec<String> {
    let mut out = DrawOut::default();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    assert!(out.xlu.is_empty());
    out.opa.iter().map(|c| format!("{:?}", c.mesh)).collect()
}

#[test]
fn a_false_door_offers_itself_and_falls_on_who_opens_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = at_door(&a, 35.0);
    // DoorKiller_Init: the first of sDoorTextures the room has: object_hidan_objects'.
    let d = dk(&w, h);
    assert_eq!((d.action, d.texture_entry_index, d.actor.params), (Action::Wait, 0, 0x1200));
    assert!(drawn(&w, d)[0].contains(&door_killer::door_bake(0)));
    // DoorKiller_Wait: within 20, 20 and 50 and facing it: a door like any other: A says Open.
    // (doorType PLAYER_DOORTYPE_FAKE, which Player's update clears again each frame.)
    assert_eq!((w.interface_ctx.unk_1f0, w.player().door_actor), (DO_ACTION_OPEN, Some(h)));
    let (health, room) = (w.save.health, w.room_ctx.cur.num);
    press(&mut w, BTN_A);
    until(&mut w, 4, |w| dk(w, h).action == Action::WaitBeforeWobble);
    // 10 down to 0 and one more; then the wobble's 16, the same; the fall's 8.
    assert_eq!(until(&mut w, 20, |w| dk(w, h).action == Action::Wobble), 11);
    let from = sfx_len(&w);
    idle(&mut w, 2);
    // Timer 14: every slat Math_SinS(14 × 0x2000) × 14 × 100 about y.
    let d = dk(&w, h);
    let y = (eng_math::sin_s((14 * 0x2000) as i16) * 1400.0) as i16;
    assert_eq!((d.timer, d.joint_table[2][1], d.joint_table[8][1], d.joint_table[1]), (14, y, y, [0x4000, 0, 0x4000]));
    assert!(sfx_since(&w, from, door_killer::NA_SE_EN_KDOOR_WAVE));
    assert_eq!(until(&mut w, 20, |w| dk(w, h).action == Action::FallOver), 15);
    // Link under it (within 100): 0x10 off his health, knocked down.
    idle(&mut w, 1);
    assert_eq!(dk(&w, h).has_hit_player_or_ground & 1, 1);
    assert!(sfx_since(&w, from, door_killer::NA_SE_EN_KDOOR_HIT));
    idle(&mut w, 1);
    assert_eq!(w.save.health, health - 0x10);
    // Flat (0x4000) by timer 4, up again in 16, waiting; no room or exit has come of it.
    until(&mut w, 8, |w| dk(w, h).timer == 3);
    assert_eq!(dk(&w, h).actor.shape_rot.x, 0x4000);
    until(&mut w, 8, |w| dk(w, h).action == Action::RiseBackUp);
    assert_eq!(until(&mut w, 30, |w| dk(w, h).action == Action::Wait), 17);
    assert_eq!((dk(&w, h).actor.shape_rot.x, w.room_ctx.cur.num, w.flags.get_switch(FLAG)), (0, room, false));
    // Link's himself again (no door's camera or lock left on him).
    until(&mut w, 60, |w| !w.player_in_cs_mode() && w.player().actor.bg_check_flags & BGCHECKFLAG_GROUND != 0);
}

#[test]
fn it_offers_nothing_from_afar_or_behind_and_misses_who_is_away() {
    let Some(a) = assets() else { return };
    // 60 off: past the 50.
    let (mut w, h) = at_door(&a, 60.0);
    assert_ne!(w.interface_ctx.unk_1f0, DO_ACTION_OPEN);
    // 35 off with his back to it.
    w.place_player(in_front(35.0), DOOR_YAW);
    idle(&mut w, 2);
    assert_ne!(w.interface_ctx.unk_1f0, DO_ACTION_OPEN);
    // A cut, a stick, an arrow, a seed or the hookshot (DMG_SLASH, DMG_DEKU_STICK, DMG_RANGED):
    // wobbling at once. Link 150 off: it hits the ground.
    w.place_player(in_front(150.0), DOOR_YAW);
    idle(&mut w, 1);
    let from = sfx_len(&w);
    let health = w.save.health;
    for f in [DMG_SLASH_MASTER, DMG_DEKU_STICK, DMG_ARROW_NORMAL, DMG_SLINGSHOT, DMG_HOOKSHOT] {
        w.actors.downcast_mut::<DoorKiller>(h).unwrap().action = Action::Wait;
        hit(&mut w, h, f);
        idle(&mut w, 1);
        assert_eq!((dk(&w, h).action, dk(&w, h).timer), (Action::Wobble, 16), "{f:#x}");
    }
    until(&mut w, 40, |w| dk(w, h).action == Action::RiseBackUp);
    assert!(sfx_since(&w, from, door_killer::NA_SE_EN_KDOOR_HIT_GND) && !sfx_since(&w, from, door_killer::NA_SE_EN_KDOOR_HIT));
    assert_eq!(w.save.health, health);
}

#[test]
fn the_hammer_breaks_it_in_four() {
    let Some(a) = assets() else { return };
    let (mut w, h) = at_door(&a, 60.0);
    // sCylinderInit's 0x0001FFEE: the hammer's swing, not its jump attack (@bug (game)), a slash,
    // not a spin.
    let flags = door_killer::CYLINDER_INIT.info.ac_dmg_info.dmg_flags;
    assert_eq!([DMG_HAMMER_SWING, DMG_HAMMER_JUMP, DMG_SLASH_MASTER, DMG_SPIN_MASTER].map(|f| flags & f != 0), [true, false, true, false]);
    let from = sfx_len(&w);
    hit(&mut w, h, DMG_HAMMER_SWING);
    idle(&mut w, 1);
    assert_eq!(dk(&w, h).action, Action::Die);
    assert!(sfx_since(&w, from, door_killer::NA_SE_EN_KDOOR_BREAK));
    let four = pieces(&w);
    let mut params: Vec<i16> = four.iter().map(|&p| dk(&w, p).actor.params).collect();
    params.sort();
    assert_eq!(params, [1, 2, 3, 4]);
    // DoorKiller_Die: its switch flag, and gone.
    idle(&mut w, 1);
    assert!(gone(&w, h) && w.flags.get_switch(FLAG));
    // The pieces in its picture, thrown forwards at up to 8 (and 4 either side), tumbling.
    for &p in &four {
        let d = dk(&w, p);
        let piece = d.actor.params as usize - 1;
        assert!(drawn(&w, d)[0].contains(&door_killer::rubble_bake(piece, 0)));
        assert!(d.actor.velocity.x.hypot(d.actor.velocity.z) <= 8f32.hypot(4.0));
    }
    // 80 frames, every other one of the last 20 not drawn, and gone.
    until(&mut w, 80, |w| dk(w, four[0]).timer == 19);
    assert!(drawn(&w, dk(&w, four[0])).is_empty());
    idle(&mut w, 1);
    assert_eq!(drawn(&w, dk(&w, four[0])).len(), 1);
    until(&mut w, 30, |w| pieces(w).is_empty());
    // With the flag set there's no door (DoorKiller_Init); 0x3F's never looks.
    let again = w.actor_spawn(ACTOR_DOOR_KILLER, DOOR, [0, DOOR_YAW, 0], 0x1200);
    assert!(again.is_err() || gone(&w, again.unwrap()));
    let other = w.actor_spawn(ACTOR_DOOR_KILLER, DOOR, [0, DOOR_YAW, 0], 0xFF00u16 as i16).unwrap();
    assert!(!gone(&w, other));
}

#[test]
fn a_real_bomb_breaks_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = at_door(&a, 160.0);
    let bomb = w.actor_spawn(ACTOR_EN_BOM, in_front(40.0), [0; 3], 0).unwrap();
    w.actors.downcast_mut::<EnBom>(bomb).unwrap().timer = 2;
    until(&mut w, 20, |w| gone(w, h));
    assert_eq!(pieces(&w).len(), 4);
    assert!(w.flags.get_switch(FLAG));
}

/// A tile of params `params` at `TILE`, the room's own gone, Link 250 before it.
fn one_tile(a: &Arc<GameAssets>, params: i16) -> (PlayState, ActorHandle) {
    let mut w = temple(a, 19, TILES_LINK, 0);
    // (Spawned first: a cleared room takes no more enemies.)
    let others = w.actors.category(ACTORCAT_ENEMY).to_vec();
    let h = w.actor_spawn(ACTOR_EN_YUKABYUN, TILE, [0; 3], params).expect("a tile");
    for o in others {
        w.actors.actor_mut(o).unwrap().kill();
    }
    (w, h)
}

fn hahen(w: &PlayState) -> usize {
    w.effect_ss.table.iter().filter(|e| e.life > -1 && e.ty == EFFECT_SS_HAHEN).count()
}

#[test]
fn room_19s_tiles_get_up_in_turn() {
    let Some(a) = assets() else { return };
    let w = temple(&a, 19, TILES_LINK, 0);
    let mut turns: Vec<i16> = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnYukabyun>(h)).map(|t| t.actor.params).collect();
    turns.sort();
    // EnYukabyun_Init: the params (0xFFFF, 3, 7 .. 0x19) and one.
    assert_eq!(turns, [0, 4, 8, 0xA, 0xE, 0x12, 0x16, 0x1A]);
    // (u8)(params + 1) × 10 + 20 frames: 0xFFFF 20, 3 60, 0x19 280.
    for (params, frames) in [(-1, 20), (3, 60), (0x19, 280)] {
        let (mut w, h) = one_tile(&a, params);
        idle(&mut w, frames - 1);
        assert_eq!((tile(&w, h).action, tile(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (en_yukabyun::Action::Func80B43A94, 0));
        idle(&mut w, 1);
        assert_eq!(tile(&w, h).action, en_yukabyun::Action::Func80B43AD4);
        assert_ne!(tile(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
        assert!(drawn(&w, tile(&w, h))[0].contains(en_yukabyun::BAKE));
    }
}

#[test]
fn a_tile_rises_spins_and_flies_into_link() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one_tile(&a, -1);
    idle(&mut w, 20);
    // Up: Actor_UpdateBgCheckInfo from here on puts it on the floor, 8 over where it lay.
    assert_eq!(tile(&w, h).actor.world_pos.y, FLOOR);
    // func_80B43AD4: 1 a frame, to 30 over its home; its spin 0xA0 more a frame: 0x2000 at the 52nd.
    idle(&mut w, 10);
    assert_eq!((tile(&w, h).actor.world_pos.y, tile(&w, h).unk_150), (FLOOR + 10.0, 0x640));
    assert_eq!(until(&mut w, 60, |w| tile(w, h).action == en_yukabyun::Action::Func80B43B6C), 42);
    let t = tile(&w, h);
    // At Link (+z) at 10 (15 a frame: Actor_UpdatePos's 1.5), 30 up.
    assert_eq!((t.actor.world_pos.y, t.actor.speed_xz, t.actor.world_rot.y, t.unk_150), (TILE.y + 30.0, 10.0, t.actor.yaw_towards_player, 0x2080));
    let z = t.actor.world_pos.z;
    idle(&mut w, 1);
    assert!((tile(&w, h).actor.world_pos.z - z - 15.0).abs() < 0.1);
    // Into him: 4 off his health, 15 bits of it, gone.
    let health = w.save.health;
    until(&mut w, 40, |w| gone(w, h));
    assert_eq!((w.save.health, hahen(&w)), (health - 4, 15));
}

#[test]
fn a_tile_breaks_on_the_shield_a_blow_or_a_wall() {
    let Some(a) = assets() else { return };
    let up = |w: &mut PlayState, h| {
        until(w, 90, |w| tile(w, h).action == en_yukabyun::Action::Func80B43B6C);
    };
    // The shield (AT_HIT, bounced), and any weapon (AC_HIT): EnYukabyun_Break the same frame.
    for (at, ac) in [(AT_HIT | AT_BOUNCED, 0), (0, AC_HIT)] {
        let (mut w, h) = one_tile(&a, -1);
        up(&mut w, h);
        let health = w.save.health;
        let from = sfx_len(&w);
        let t = w.actors.downcast_mut::<EnYukabyun>(h).unwrap();
        t.collider.base.at_flags |= at;
        t.collider.base.ac_flags |= ac;
        idle(&mut w, 1);
        assert!(gone(&w, h) && sfx_since(&w, from, oot_game::audio::sfx::NA_SE_EN_OCTAROCK_ROCK));
        assert_eq!((w.save.health, hahen(&w)), (health, 15));
    }
    // A wall in its way, but only as it flies.
    let (mut w, h) = one_tile(&a, -1);
    until(&mut w, 40, |w| tile(w, h).action == en_yukabyun::Action::Func80B43AD4);
    w.actors.actor_mut(h).unwrap().bg_check_flags |= BGCHECKFLAG_WALL;
    idle(&mut w, 1);
    assert!(!gone(&w, h));
    up(&mut w, h);
    w.actors.actor_mut(h).unwrap().bg_check_flags |= BGCHECKFLAG_WALL;
    idle(&mut w, 1);
    assert!(gone(&w, h));
}
