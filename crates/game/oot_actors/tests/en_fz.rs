//! The Ice Cavern's Freezard against the C (`z_en_fz.c`), in the cavern's room 1 (a flat floor at
//! -10). No fight is scripted: each case spawns one or sets its state, keeps Link where the case
//! needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_fz::{self, Action, EnFz, S_DAMAGE_TABLE};
use oot_actors::player::STATE2_14;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle, ActorImpl};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::effect::EFFECT_SS_EN_ICE;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ID: i16 = en_fz::ACTOR_EN_FZ;
const ENTRANCE: &str = "ENTR_ICE_CAVERN_0";
const ROOM: i8 = 1;
/// Its place, in the middle; Link goes along +z of it.
const HERE: Vec3 = Vec3::new(-60.0, -10.0, 1080.0);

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
#[track_caller]
fn fz(w: &PlayState, h: ActorHandle) -> &EnFz {
    w.actors.downcast::<EnFz>(h).unwrap()
}
#[track_caller]
fn fz_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnFz {
    w.actors.downcast_mut::<EnFz>(h).unwrap()
}
/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = fz(w, h);
    b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}
/// One at `at`, the room's own enemies gone, Link at `link`.
fn one(a: &Arc<GameAssets>, room: i8, at: Vec3, link: Vec3, params: i16) -> (PlayState, ActorHandle) {
    let mut w = enter(a, ENTRANCE, room, link);
    // (Spawned first: a cleared room takes no more enemies.)
    let others = w.actors.category(ACTORCAT_ENEMY).to_vec();
    let h = w.actor_spawn(ID, at, [0; 3], params).expect("spawned");
    for h in others {
        w.actors.actor_mut(h).unwrap().kill();
    }
    hold(&mut w, 2, link);
    (w, h)
}
/// A hit by the weapon of bit `bit` of the damage flags at `at`, as the collision check leaves it:
/// the damage and reaction its table gives.
fn hit(w: &mut PlayState, h: ActorHandle, bit: usize, at: Vec3) {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    let entry = S_DAMAGE_TABLE.table[bit];
    let b = fz_mut(w, h);
    b.collider1.base.ac_flags |= AC_HIT;
    b.collider1.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 1 << bit, hit_special_effect: 0, damage: entry & 0xF }, ac_dmg_info: Default::default(), elem_material: 0 });
    b.collider1.info.ac_dmg_info.hit_pos = [at.x as i16, at.y as i16, at.z as i16];
    b.actor.col_chk_info.damage = entry & 0xF;
    b.actor.col_chk_info.damage_reaction = entry >> 4;
}


#[test]
fn room_1s_three_still_and_one_hidden() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in en_fz::bakes() {
        assert!(p.bake(&b.name).is_ok(), "{}", b.name);
    }
    let w = enter(&a, ENTRANCE, ROOM, Vec3::new(0.0, -10.0, 900.0));
    let four = all(&w);
    assert_eq!(four.len(), 4);
    for h in four {
        // EnFz_Init: health 6, MASS_IMMOVABLE, NAVI_ENEMY_FREEZARD; the moving one (-1) flat on the
        // floor, unseen, nothing to lock on to; the still ones out.
        let b = fz(&w, h);
        let moving = b.actor.params < 0;
        assert_eq!((b.actor.col_chk_info.health, b.actor.col_chk_info.mass, b.actor.navi_enemy_id), (6, MASS_IMMOVABLE, 0x3B));
        assert_eq!((b.actor.scale.x, b.actor.scale.y, b.env_alpha), (0.008, if moving { 0.0 } else { 0.008 }, if moving { 0 } else { 255 }));
        assert_eq!((b.action, b.is_freezing), (if moving { Action::Wait } else { Action::BlowSmokeStationary }, !moving));
        assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0, !moving);
        // Whole (health 6), in the translucent list.
        let (opa, xlu) = drawn(&w, h);
        assert!(opa.is_empty() && xlu[0].contains(en_fz::BAKES[0]), "{opa:?} {xlu:?}");
    }
}

#[test]
fn the_still_one_breathes_a_quarter_of_the_time() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::Z * 150.0;
    let (mut w, h) = one(&a, ROOM, HERE, link, 0);
    // counter & 0xC0: it turns to Link, no breath.
    fz_mut(&mut w, h).counter = 0x40;
    fz_mut(&mut w, h).actor.shape_rot.y = 0x4000;
    fz_mut(&mut w, h).effects.iter_mut().for_each(|e| e.type_ = 0);
    let from = sfx_len(&w);
    hold(&mut w, 1, link);
    // (0x4000 / 10 = 1638 a frame, 2000 at the most.)
    assert_eq!(fz(&w, h).actor.shape_rot.y, 0x4000 - 1638);
    assert!(!sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_BREATH - SFX_FLAG));
    // counter 1 to 0x3F: two puffs a frame, 20 a frame along its facing (the second half a frame on).
    fz_mut(&mut w, h).actor.shape_rot.y = 0;
    fz_mut(&mut w, h).counter = 0;
    hold(&mut w, 1, HERE - Vec3::Z * 150.0);
    let b = fz(&w, h);
    let puffs: Vec<_> = b.effects.iter().filter(|e| e.type_ == 2).collect();
    assert_eq!(puffs.len(), 2);
    // (Moved once already: 20 up and 2 down; then its velocity up by 0.6.)
    assert!((puffs[0].pos - (b.actor.world_pos + Vec3::new(0.0, 18.0, 20.0))).length() < 0.01, "{}", puffs[0].pos);
    assert!((puffs[1].pos - (b.actor.world_pos + Vec3::new(0.0, 17.0, 30.0))).length() < 0.01, "{}", puffs[1].pos);
    assert_eq!((puffs[0].prim_alpha, puffs[0].timer), (150, 1));
    assert!(sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_BREATH - SFX_FLAG));
    // Thinner over the last 16: 630 - 10 n.
    fz_mut(&mut w, h).counter = 59;
    fz_mut(&mut w, h).effects.iter_mut().for_each(|e| e.type_ = 0);
    hold(&mut w, 1, HERE - Vec3::Z * 150.0);
    assert_eq!(fz(&w, h).effects.iter().find(|e| e.type_ == 2).unwrap().prim_alpha, 30);
}

#[test]
fn its_breath_freezes_link() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::Z * 80.0;
    let (mut w, h) = one(&a, ROOM, HERE, HERE + Vec3::Z * 300.0, 0);
    fz_mut(&mut w, h).actor.shape_rot.y = 0;
    fz_mut(&mut w, h).counter = 7;
    let health = w.save.health;
    // Every eighth frame's puff carries the collider (20 by 30): 8 for him, and he's frozen.
    until(&mut w, 12, link, |w| w.player().state2 & STATE2_14 != 0);
    assert!(health - w.save.health >= 8, "{health} {}", w.save.health);
    // 220 at the most (EnFz_UpdateTargetPos), or a wall: a puff past it stops and only thins.
    let b = fz_mut(&mut w, h);
    b.dist_to_target_sq = 50.0 * 50.0;
    hold(&mut w, 5, HERE + Vec3::Z * 400.0);
    let b = fz(&w, h);
    let stopped: Vec<_> = b.effects.iter().filter(|e| e.type_ == 2 && e.prim_alpha_state == 2).collect();
    assert!(!stopped.is_empty() && stopped.iter().all(|e| e.velocity.x == 0.0 && e.velocity.z == 0.0));
}

#[test]
fn the_moving_one_comes_at_him_and_goes_home() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::Z * 250.0;
    let (mut w, h) = one(&a, ROOM, HERE, link, -1);
    // EnFz_SetupWait's 100 frames (two gone), Link within 400: up out of the floor.
    assert_eq!((fz(&w, h).action, fz(&w, h).timer), (Action::Wait, 98));
    fz_mut(&mut w, h).timer = 0;
    hold(&mut w, 1, link);
    assert_eq!((fz(&w, h).action, fz(&w, h).timer), (Action::Appear, 20));
    // The 20th frame its time's over and it grows, 0.0005 a frame to 0.008: 16 of them: 19 + 16.
    assert_eq!(until(&mut w, 60, link, |w| fz(w, h).action == Action::AimForMove), 35);
    let b = fz(&w, h);
    assert!((b.actor.scale.y - 0.008).abs() < 1e-6 && b.is_freezing && b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0);
    // 40 frames to aim, then at him: up to 4 a frame by 0.2.
    assert_eq!(until(&mut w, 60, link, |w| fz(w, h).action == Action::MoveTowardsPlayer), 40);
    hold(&mut w, 25, link);
    let b = fz(&w, h);
    assert!((b.actor.speed_xz - 4.0).abs() < 1e-5 && b.actor.world_pos.z > HERE.z + 40.0, "{}", b.actor.world_pos);
    // A wall (or the floor's edge) in its way ends it: EnFz_AimForFreeze, 40 frames, then its breath,
    // 80 frames, 70 of them breathing.
    fz_mut(&mut w, h).actor.bg_check_flags |= BGCHECKFLAG_WALL;
    let far = HERE - Vec3::Z * 60.0;
    hold(&mut w, 1, far);
    assert_eq!((fz(&w, h).action, fz(&w, h).timer, fz(&w, h).is_moving, fz(&w, h).actor.speed_xz), (Action::AimForFreeze, 40, false, 0.0));
    assert_eq!(until(&mut w, 60, far, |w| fz(w, h).action == Action::BlowSmoke), 40);
    fz_mut(&mut w, h).timer = 12;
    let from = sfx_len(&w);
    hold(&mut w, 1, far);
    assert!(sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_BREATH - SFX_FLAG));
    let from = sfx_len(&w);
    assert_eq!(until(&mut w, 20, far, |w| fz(w, h).action == Action::Disappear), 11);
    assert!(!sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_BREATH - SFX_FLAG));
    assert!(!fz(&w, h).is_freezing);
    // Down again, back to its place, 100 frames to the next.
    until(&mut w, 40, far, |w| fz(w, h).action == Action::Wait);
    let b = fz(&w, h);
    assert_eq!((b.timer, b.env_alpha), (100, 0));
    assert!((b.actor.world_pos - HERE).length() < 1.0, "{}", b.actor.world_pos);
}

#[test]
fn blows_chip_it_and_arrows_bounce_off() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::Z * 250.0;
    let (mut w, h) = one(&a, ROOM, HERE, link, 0);
    // What collider2 (AC_HARD) takes bounces off, and the body's hit with it is dropped.
    hit(&mut w, h, 9, HERE);
    fz_mut(&mut w, h).collider2.base.ac_flags |= AC_BOUNCED;
    hold(&mut w, 1, link);
    assert_eq!((fz(&w, h).actor.col_chk_info.health, fz(&w, h).collider1.base.ac_flags & AC_HIT), (6, 0));
    // The Kokiri Sword (bit 8: 0, 0xF): its sound, no harm. The Master Sword (9): 2: its horn, then
    // its head, red for 8 frames.
    for (bit, health, look) in [(8, 6, 0), (9, 4, 1), (9, 2, 2)] {
        let from = sfx_len(&w);
        hit(&mut w, h, bit, HERE);
        hold(&mut w, 1, link);
        assert_eq!((fz(&w, h).actor.col_chk_info.health, fz(&w, h).look()), (health, look));
        assert!(drawn(&w, h).1[0].contains(en_fz::BAKES[look]));
        assert!(sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_DAMAGE) && effects(&w, EFFECT_SS_EN_ICE) > 0);
        hold(&mut w, 9, link);
    }
    // Beaten: to bits; its last effects 60 frames more (one gone at once: put among the props, which
    // come after the enemies, it's updated again this frame), and gone.
    let from = sfx_len(&w);
    hit(&mut w, h, 9, HERE);
    hold(&mut w, 1, link);
    let b = fz(&w, h);
    assert_eq!((b.action, b.is_active, b.timer, b.actor.category), (Action::Despawn, false, 59, ACTORCAT_PROP));
    assert!(sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_DEAD) && sfx_since(&w, from, en_fz::NA_SE_EV_ICE_BROKEN));
    assert!(!drawn(&w, h).1.iter().any(|m| m.contains(en_fz::BAKES[2])));
    assert_eq!(until(&mut w, 80, link, |w| gone(w, h)), 59);
}

#[test]
fn fire_melts_it() {
    let Some(a) = assets() else { return };
    let link = HERE + Vec3::Z * 250.0;
    let (mut w, h) = one(&a, ROOM, HERE, link, 0);
    // A fire arrow (bit 11: 4, 2) leaves 2; Din's Fire (17: 4) melts it: flatter by 0.0002 a frame to
    // 0.0006, wider by 0.0004 from 0.006 down, fading by 8 from 0.004 down.
    hit(&mut w, h, 11, HERE);
    hold(&mut w, 1, link);
    assert_eq!((fz(&w, h).actor.col_chk_info.health, fz(&w, h).action), (2, Action::BlowSmokeStationary));
    hold(&mut w, 9, link);
    let from = sfx_len(&w);
    hit(&mut w, h, 17, HERE);
    hold(&mut w, 1, link);
    assert_eq!((fz(&w, h).action, fz(&w, h).state), (Action::Melt, 3));
    assert!(sfx_since(&w, from, en_fz::NA_SE_EN_FREEZAD_DEAD) && !sfx_since(&w, from, en_fz::NA_SE_EV_ICE_BROKEN));
    // 0.008 to under 0.004: 21 frames or so, then 255 / 8 = 32.
    let n = until(&mut w, 80, link, |w| fz(w, h).action == Action::Despawn);
    assert!((50..=54).contains(&n), "{n}");
    let b = fz(&w, h);
    assert!(b.actor.scale.x > 0.015 && b.actor.scale.y < 0.001, "{}", b.actor.scale);
}
