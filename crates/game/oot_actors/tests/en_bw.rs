//! The Fire Temple's Torch Slug against the C (`z_en_bw.c`), in the temple's room 15 (a flat floor
//! at 0), adult Link on `forest-medallion`. No fight is scripted: each case spawns a slug or sets
//! one's state, puts Link where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_bw::{self, ACTOR_EN_BW, Action, EnBw, S_DAMAGE_TABLE};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_EN_GOMA_JR_FREEZE, NA_SE_PL_BODY_HIT};
use oot_game::collision_check::*;
use oot_game::effect::EFFECT_SS_EN_ICE;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ROOM: i8 = 15;
/// The slug's place, clear of the torch in the middle; Link 150 in front of it, and out of its
/// sight.
const HERE: Vec3 = Vec3::new(200.0, 0.0, -683.0);
const BEFORE: Vec3 = Vec3::new(200.0, 0.0, -533.0);
const AWAY: Vec3 = Vec3::new(200.0, 0.0, -383.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Link in room 15 at `AWAY`, its actors in.
fn room_15(a: &Arc<GameAssets>) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("forest-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(ROOM));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(AWAY, 0);
    until(&mut w, 4, |w| !slugs(w).is_empty());
    w
}

/// One slug at `HERE` facing Link's way (+z), the room's own enemies gone, on the ground.
fn one(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = room_15(a);
    // (Spawned first: a cleared room takes no more enemies.)
    let others = w.actors.category(ACTORCAT_ENEMY).to_vec();
    let h = w.actor_spawn(ACTOR_EN_BW, HERE, [0; 3], -1).expect("a slug");
    for h in others {
        w.actors.actor_mut(h).unwrap().kill();
    }
    idle(&mut w, 2);
    assert_ne!(bw(&w, h).actor.bg_check_flags & BGCHECKFLAG_GROUND, 0);
    (w, h)
}

fn slugs(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnBw>(h).is_some_and(|b| !b.actor.killed)).collect()
}

#[track_caller]
fn bw(w: &PlayState, h: ActorHandle) -> &EnBw {
    w.actors.downcast::<EnBw>(h).unwrap()
}
#[track_caller]
fn bw_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnBw {
    w.actors.downcast_mut::<EnBw>(h).unwrap()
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

/// A hit of its body by the weapon of bit `bit` of the damage flags, as the collision check leaves
/// it: the damage and reaction its table gives.
fn hit(w: &mut PlayState, h: ActorHandle, bit: usize) {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    let entry = S_DAMAGE_TABLE.table[bit];
    let b = bw_mut(w, h);
    b.collider2.base.ac_flags |= AC_HIT;
    b.collider2.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 1 << bit, hit_special_effect: 0, damage: entry & 0xF }, ac_dmg_info: Default::default(), elem_material: 0 });
    b.actor.col_chk_info.damage = entry & 0xF;
    b.actor.col_chk_info.damage_reaction = entry >> 4;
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

/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = bw(w, h);
    b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}

#[test]
fn room_15s_four_crawl_burning() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in en_bw::bakes() {
        assert!(p.bake(&b.name).is_ok(), "{}", b.name);
    }
    let mut w = room_15(&a);
    let all = slugs(&w);
    assert_eq!(all.len(), 4);
    // sSlugGroup: each its own frame of four.
    let mut groups: Vec<i16> = all.iter().map(|&h| bw(&w, h).actor.params).collect();
    groups.sort();
    assert_eq!(groups, [0, 1, 2, 3]);
    for &h in &all {
        let b = bw(&w, h);
        // EnBw_Init: 6 health, NAVI_ENEMY_TORCH_SLUG, gravity -2, crawling (2), wandering (3), its
        // fire full.
        assert_eq!((b.actor.col_chk_info.health, b.actor.navi_enemy_id, b.actor.gravity), (6, 0x23, -2.0));
        assert_eq!((b.action, b.unk_220, b.unk_221, b.unk_248), (Action::Func809CEA24, 2, 3, 0.6));
        // The slug, and its fire (gEffFire1DL).
        let (opa, xlu) = drawn(&w, h);
        assert!(opa.len() == 1 && opa[0].contains(en_bw::BAKE_OPA) && xlu.len() == 1 && xlu[0].contains(en_bw::BAKE_FLAME), "{opa:?} {xlu:?}");
    }
    // It creeps, stretching (z) as it narrows (x): 0.026 between them.
    let from: Vec<Vec3> = all.iter().map(|&h| bw(&w, h).actor.world_pos).collect();
    let sounds = sfx_len(&w);
    idle(&mut w, 40);
    for (&h, from) in all.iter().zip(from) {
        let b = bw(&w, h);
        if b.unk_221 == 3 && b.action == Action::Func809CEA24 {
            assert!(b.actor.world_pos.distance(from) > 1.0);
            assert!((b.actor.scale.x + b.actor.scale.z - 0.026).abs() < 1e-5);
        }
    }
    assert!(sfx_since(&w, sounds, en_bw::NA_SE_EN_BUBLEWALK_WALK));
}

#[test]
fn it_sees_link_and_goes_for_him() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    // Behind it nothing comes of it.
    bw_mut(&mut w, h).actor.world_rot.y = i16::MIN;
    bw_mut(&mut w, h).actor.shape_rot.y = i16::MIN;
    w.place_player(BEFORE, 0);
    idle(&mut w, 3);
    assert_eq!(bw(&w, h).unk_221, 3);
    // 150 in front (under 200, within 0x1C70): func_809CF72C: its eyes up, 3000 on the clock.
    let from = sfx_len(&w);
    let b = bw_mut(&mut w, h);
    (b.actor.world_rot.y, b.actor.shape_rot.y, b.actor.world_pos) = (0, 0, HERE);
    w.place_player(BEFORE, 0);
    until(&mut w, 3, |w| bw(w, h).unk_220 == 3);
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_221, b.unk_222, b.unk_224, b.actor.speed_xz), (Action::Func809CF7AC, 0, 20, 0xBB8, 0.0));
    assert!(b.skel.is(en_bw::RAISE_ANIM) && sfx_since(&w, from, en_bw::NA_SE_EN_BUBLEWALK_AIM));
    // It rears up: 0.013 + sin(2.75) × 0.0245 tall.
    idle(&mut w, 1);
    let b = bw(&w, h);
    assert_eq!(b.unk_224, 2750);
    assert!((b.actor.scale.y - (0.013 + 2.75f32.sin() * 0.0245)).abs() < 1e-4, "{}", b.actor.scale.y);
    // Down again: after him for 200 frames, quicker (0.1 + 0.6 a frame on the stretch).
    until(&mut w, 60, |w| bw(w, h).action == Action::Func809CEA24);
    assert_eq!((bw(&w, h).unk_221, bw(&w, h).unk_224), (0, 200));
    let d = bw(&w, h).actor.world_pos.distance(BEFORE);
    idle(&mut w, 6);
    assert!((bw(&w, h).unk_244 - 0.7).abs() < 1e-6);
    assert!(bw(&w, h).actor.world_pos.distance(BEFORE) < d);
}

#[test]
fn it_leaps_at_link_and_burns_him() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    let b = bw_mut(&mut w, h);
    (b.unk_221, b.unk_224, b.unk_250) = (0, 200, 0.6);
    let at = b.actor.world_pos;
    w.place_player(at + Vec3::Z * 80.0, 0);
    let from = sfx_len(&w);
    let health = w.save.health;
    // Within 90 and 0x1554: func_809CF8F0: at him, 7 along and 11 up (9 after a frame's gravity).
    until(&mut w, 6, |w| bw(w, h).action == Action::Func809CF984);
    let b = bw(&w, h);
    assert_eq!((b.unk_220, b.actor.velocity.y, b.actor.speed_xz), (4, 9.0, 7.0));
    assert!(b.skel.is(en_bw::FLAIL_ANIM) && sfx_since(&w, from, en_bw::NA_SE_EN_STAL_JUMP));
    // The fire (30 by 65) on him: thrown back at -6 (then towards 0 by 0.5), his body's sound.
    until(&mut w, 20, |w| sfx_since(w, from, NA_SE_PL_BODY_HIT));
    assert!(bw(&w, h).actor.speed_xz < 0.0);
    idle(&mut w, 1);
    assert!(w.save.health < health && w.player().body_is_burning, "{}", w.save.health);
    // Landed: a ring of dust, 12 frames of bouncing back into shape (3000 by 250), crawling.
    until(&mut w, 20, |w| bw(w, h).action == Action::Func809CE884);
    assert!(sfx_since(&w, from, NA_SE_EN_DODO_M_GND));
    assert_eq!(until(&mut w, 20, |w| bw(w, h).action == Action::Func809CEA24), 12);
}

#[test]
fn a_shield_throws_it_back_unhurt() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    w.place_player(BEFORE, 0);
    let me = w.player;
    let b = bw_mut(&mut w, h);
    (b.action, b.unk_220, b.unk_221, b.unk_222, b.unk_224) = (Action::Func809CF984, 4, 0, 1000, 200);
    (b.actor.velocity.y, b.actor.speed_xz) = (11.0, 7.0);
    b.actor.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH);
    b.collider1.base.at_flags |= AT_HIT | AT_BOUNCED;
    b.collider1.base.at = me;
    let from = sfx_len(&w);
    idle(&mut w, 1);
    let b = bw(&w, h);
    // AT_HIT with AT_BOUNCED: back at 6, no blow's sound; its fire and health as they were.
    assert_eq!((b.actor.speed_xz, b.actor.world_rot.y, b.unk_248, b.actor.col_chk_info.health), (-6.0, b.actor.yaw_towards_player, 0.6, 6));
    assert!(!sfx_since(&w, from, NA_SE_PL_BODY_HIT));
    assert!(b.actor.world_pos.z < HERE.z);
}

#[test]
fn a_blow_puts_its_fire_out_and_only_then_do_blows_count() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    let from = sfx_len(&w);
    // The Master Sword (bit 9: 2, 0xF), burning: no damage, its fire out, stunned 25 frames (one
    // gone), red for 8.
    hit(&mut w, h, 9);
    idle(&mut w, 1);
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_220, b.unk_222, b.unk_248, b.actor.col_chk_info.health), (Action::Func809D0268, 1, 24, 0.0, 6));
    assert!(sfx_since(&w, from, en_bw::NA_SE_EN_BUBLEWALK_DAMAGE));
    assert_eq!(b.collider1.info.at_dmg_info.hit_special_effect, HIT_SPECIAL_EFFECT_NONE);
    // Then blue, running from him, 600 frames, quicker still.
    assert_eq!(until(&mut w, 40, |w| bw(w, h).action == Action::Func809CEA24), 24);
    let b = bw(&w, h);
    assert_eq!((b.unk_221, b.unk_224, b.unk_250, b.color1), (1, 0x258, 0.7, [200, 200, 255, 255]));
    // Now they count: 2, then the Biggoron's Sword's 4: gone (func_809D014C): 40 frames of sinking
    // and fading by 6, nothing to lock on to.
    hit(&mut w, h, 9);
    idle(&mut w, 1);
    assert_eq!(bw(&w, h).actor.col_chk_info.health, 4);
    until(&mut w, 40, |w| bw(w, h).action == Action::Func809CEA24);
    hit(&mut w, h, 10);
    let tall = bw(&w, h).actor.scale.y;
    idle(&mut w, 1);
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_220, b.unk_222, b.unk_230, b.color1[3]), (Action::Func809D014C, 0, 39, 1, 249));
    assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert!(b.actor.scale.y < tall && sfx_since(&w, from, en_bw::NA_SE_EN_BUBLEWALK_DEAD));
    // Fading: in the translucent list.
    let (opa, xlu) = drawn(&w, h);
    assert!(opa.is_empty() && xlu[0].contains(en_bw::BAKE_XLU), "{opa:?} {xlu:?}");
    assert_eq!(until(&mut w, 60, |w| gone(w, h)), 39);
}

#[test]
fn each_weapon_by_its_damage_table() {
    let Some(a) = assets() else { return };
    // Bits of the damage flags: the stick, the slingshot, the boomerang, the Kokiri Sword, the
    // shield: 0 and no reaction: nothing.
    let (mut w, h) = one(&a);
    for bit in [1, 2, 4, 8, 20] {
        hit(&mut w, h, bit);
        idle(&mut w, 1);
        assert_eq!((bw(&w, h).unk_220, bw(&w, h).unk_248), (2, 0.6), "bit {bit}");
    }
    // A nut, the hookshot (1), the ice arrow and ice magic (0xE): blue for 80 frames, its fire out;
    // ice throws chunks of ice too. The ice's damage counts, the fire lit or not.
    for (bit, health, ice) in [(0, 6, false), (7, 6, false), (12, 2, true), (18, 3, true)] {
        let (mut w, h) = one(&a);
        let from = sfx_len(&w);
        hit(&mut w, h, bit);
        idle(&mut w, 1);
        let b = bw(&w, h);
        assert_eq!((b.action, b.unk_248, b.unk_23c, b.actor.col_chk_info.health, b.ice_timer > 0), (Action::Func809D0424, 0.0, 80, health, ice), "bit {bit}");
        assert_eq!(b.actor.color_filter_params & COLORFILTER_COLORFLAG_RED, 0);
        assert!(sfx_since(&w, from, NA_SE_EN_GOMA_JR_FREEZE));
        idle(&mut w, 8);
        assert_eq!(effects(&w, EFFECT_SS_EN_ICE) > 0, ice);
        until(&mut w, 130, |w| bw(w, h).action == Action::Func809CEA24);
        assert_eq!(bw(&w, h).unk_221, 1);
    }
    // Every sword's blow, spin and jump but the Kokiri Sword's slash, arrows, explosions and the
    // hammer (0xF): its fire out, no harm yet.
    for bit in [3, 5, 6, 9, 10, 11, 13, 22, 23, 24, 25, 26, 27, 30] {
        let (mut w, h) = one(&a);
        hit(&mut w, h, bit);
        idle(&mut w, 1);
        let b = bw(&w, h);
        assert_eq!((b.action, b.unk_248, b.actor.col_chk_info.health), (Action::Func809D0268, 0.0, 6), "bit {bit}");
    }
    // Din's Fire (6): the same, but its update held for the frame (25 left, not 24).
    let (mut w, h) = one(&a);
    hit(&mut w, h, 17);
    idle(&mut w, 1);
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_222, b.unk_248, b.actor.col_chk_info.health), (Action::Func809D0268, 25, 0.0, 6));
}

#[test]
fn the_hammers_shake_turns_it_over_and_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    let from = sfx_len(&w);
    // actorCtx.unk_02 (counted down before it's read), Link within 400, on the ground:
    // func_809CFBA8: up at 11, 1000 frames, its fire going out by 0.05.
    w.actors.unk_02 = 2;
    idle(&mut w, 1);
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_220, b.actor.velocity.y), (Action::Func809CFC4C, 5, 9.0));
    assert!(sfx_since(&w, from, en_bw::NA_SE_EN_BUBLEWALK_REVERSE));
    idle(&mut w, 1);
    until(&mut w, 30, |w| bw(w, h).unk_221 == 4);
    idle(&mut w, 12);
    let b = bw(&w, h);
    // On its back: 0x7FFF about z, 1000 up its own height, blue, its fire out; no AT.
    assert_eq!((b.actor.shape_rot.z, b.actor.shape_y_offset, b.unk_248), (0x7FFF, 1000.0, 0.0));
    assert_eq!(b.color1, [200, 200, 255, 255]);
    assert_eq!(b.collider1.base.at_flags & AT_HIT, 0);
    // A blow now counts, and it stays on its back.
    hit(&mut w, h, 9);
    idle(&mut w, 1);
    assert_eq!((bw(&w, h).actor.col_chk_info.health, bw(&w, h).unk_220), (4, 5));
    // The next shake rights it: its fire back, its colour back to red.
    w.actors.unk_02 = 2;
    idle(&mut w, 1);
    assert_eq!((bw(&w, h).action, bw(&w, h).unk_220, bw(&w, h).unk_221), (Action::Func809CFF98, 6, 3));
    until(&mut w, 40, |w| bw(w, h).action == Action::Func809CEA24);
    let b = bw(&w, h);
    assert_eq!((b.actor.shape_rot.z, b.actor.shape_y_offset, b.color1[0], b.color1[2]), (0, 0.0, 255, 0));
    // Over 400 off, nothing.
    w.actors.unk_02 = 2;
    let at = bw(&w, h).actor.world_pos;
    w.place_player(at + Vec3::Z * 420.0, 0);
    idle(&mut w, 1);
    assert_eq!(bw(&w, h).unk_220, 2);
}

#[test]
fn a_ceiling_on_it_flattens_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a);
    let tall = bw(&w, h).actor.scale.y;
    bw_mut(&mut w, h).actor.bg_check_flags |= BGCHECKFLAG_CEILING | BGCHECKFLAG_GROUND;
    idle(&mut w, 1);
    // func_809D0584: 0.009 less, and dying with no sinking (unk_230 0), its fire lit or not.
    let b = bw(&w, h);
    assert_eq!((b.action, b.unk_230, b.unk_222), (Action::Func809D014C, 0, 39));
    assert!((b.actor.scale.y - (tall - 0.009)).abs() < 1e-6);
    until(&mut w, 60, |w| gone(w, h));
}
