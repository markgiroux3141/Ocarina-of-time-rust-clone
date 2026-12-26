//! The Gerudo thief (`z_en_geldb.c`) against the C: the Thieves' Hideout's (`gerudoway`) room 2,
//! entered at `ENTR_THIEVES_HIDEOUT_0` by an adult on `shadow-medallion`: hers is 0x0C00 at
//! (-178, 300, -2424), `rot.z` 0x11 (her switch), its key's collectible flag 0xC. No fight is
//! scripted: each case sets her state or a hit, or puts Link where it needs him, and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_bom::ACTOR_EN_BOM;
use oot_actors::en_geldb::{self, ACTOR_EN_GELDB, EnGeldB, State};
use oot_actors::en_item00::ITEM00_SMALL_KEY;
use oot_actors::en_zf::NA_SE_EN_RIZA_DOWN;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const HOME: Vec3 = Vec3::new(-178.0, 300.0, -2424.0);
const SWITCH: i32 = 0x11;
const KEY: i32 = 0xC;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn hideout(a: &Arc<GameAssets>) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_THIEVES_HIDEOUT_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 1);
    // (The room's text 0x21C stops everything as Link first comes by: En_Wonder_Talk2.)
    for h in w.actors.all() {
        if w.actors.get(h).is_some_and(|a| a.name() == "En_Wonder_Talk2") {
            w.actors.actor_mut(h).unwrap().kill();
        }
    }
    idle(&mut w, 4);
    w
}

fn find(w: &PlayState) -> Option<ActorHandle> {
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<EnGeldB>(h).is_some_and(|a| !a.actor.killed))
}

#[track_caller]
fn geldb(w: &PlayState, h: ActorHandle) -> &EnGeldB {
    w.actors.downcast(h).unwrap()
}
#[track_caller]
fn geldb_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnGeldB {
    w.actors.downcast_mut(h).unwrap()
}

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

/// Her switch set, Link 200 south of her: dropped in, on guard, facing him.
fn ready(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = hideout(a);
    let h = find(&w).expect("the thief");
    w.place_player(Vec3::new(HOME.x, 0.0, HOME.z - 200.0), 0);
    w.flags.set_switch(SWITCH);
    until(&mut w, 60, |w| geldb(w, h).state == State::Ready);
    (w, h)
}

/// `f` on her with the play (her setups draw random numbers and play sounds).
fn with(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut EnGeldB, &mut PlayState)) {
    let mut a = w.actors.take(h).unwrap();
    w.cur_actor = Some(h);
    f(a.as_any_mut().downcast_mut().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

/// Link `d` ahead of her, facing her.
fn before(w: &mut PlayState, h: ActorHandle, d: f32) {
    let a = w.actors.actor(h).unwrap();
    let (p, yaw) = (a.world_pos, a.shape_rot.y);
    w.place_player(p + Vec3::new(eng_math::sin_s(yaw) * d, 0.0, eng_math::cos_s(yaw) * d), yaw.wrapping_add(-0x8000));
}

/// A hit on her body as the collision check leaves it.
fn hit(w: &mut PlayState, h: ActorHandle, reaction: u8, damage: u8) {
    let g = geldb_mut(w, h);
    g.body_collider.base.ac_flags |= AC_HIT;
    g.actor.col_chk_info.damage_reaction = reaction;
    g.actor.col_chk_info.damage = damage;
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

#[test]
fn she_waits_above_until_her_switch() {
    let Some(a) = assets() else { return };
    let mut w = hideout(&a);
    let h = find(&w).expect("the thief");
    // EnGeldB_Init, _SetupWait: 20 health, scale 0.0125, heavy, unseen, not to be targeted.
    let g = geldb(&w, h);
    assert_eq!((g.key_flag, g.actor.params, g.actor.col_chk_info.health), (0x0C00, 0, 20));
    assert_eq!((g.actor.scale, g.actor.col_chk_info.mass, g.actor.navi_enemy_id), (Vec3::splat(0.0125), MASS_HEAVY, 0x54));
    assert!(g.invisible && !g.drawn());
    // Link beside her without the switch: EnGeldB_Wait keeps her 120 above the floor, less her fall in
    // a frame (gravity -2: Actor_MoveXZGravity after the last one's set).
    w.place_player(Vec3::new(HOME.x, 0.0, HOME.z - 200.0), 0);
    idle(&mut w, 10);
    let g = geldb(&w, h);
    assert_eq!(g.actor.world_pos.y, g.actor.floor_height + 120.0);
    assert!(g.invisible && g.state == State::Wait && g.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED == 0);
    // The switch set, but Link over 300 off: still there.
    w.place_player(Vec3::new(-296.0, 0.0, -2951.0), 0);
    w.flags.set_switch(SWITCH);
    idle(&mut w, 5);
    assert!(geldb(&w, h).invisible);
    // Within 300: down, NA_SE_EN_RIZA_DOWN, to be targeted; the jump's end, then ready.
    w.place_player(Vec3::new(HOME.x, 0.0, HOME.z - 200.0), 0);
    idle(&mut w, 1);
    assert!(geldb(&w, h).drawn());
    until(&mut w, 60, |w| geldb(w, h).state == State::Ready);
    let g = geldb(&w, h);
    assert_eq!((sfx(&w, NA_SE_EN_RIZA_DOWN), g.actor.world_pos.y), (1, g.actor.floor_height));
    assert_ne!(g.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert!((5..15).contains(&g.timer), "Rand_ZeroOne() * 10 + 5: {}", g.timer);
}

#[test]
fn once_her_key_is_taken_she_is_not_there() {
    let Some(a) = assets() else { return };
    let mut w = hideout(&a);
    w.flags.set_collectible(KEY);
    let spawned = w.actor_spawn(ACTOR_EN_GELDB, HOME, [0, 0, 0x11], 0x0C00).ok();
    assert!(spawned.is_none_or(|h| w.actors.actor(h).is_none_or(|a| a.killed)));
    // keyFlag 0 isn't looked up.
    let h = w.actor_spawn(ACTOR_EN_GELDB, HOME, [0, 0, 0x11], 0).unwrap();
    assert!(!geldb(&w, h).actor.killed);
}

#[test]
fn ready_she_makes_her_next_move() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    // Facing Link 200 off (Actor_IsFacingPlayer, 0x1555): the roll or the spin (from 150 to 210),
    // her advance or her circling.
    before(&mut w, h, 200.0);
    until(&mut w, 20, |w| geldb(w, h).state != State::Ready);
    assert!(matches!(geldb(&w, h).state, State::Advance | State::Circle | State::RollForward | State::SpinAttack), "{:?}", geldb(&w, h).state);
    // Her back to him: EnGeldB_Pivot, 2000 and a quarter of the way a frame, then on.
    let (mut w, h) = ready(&a);
    let g = w.actors.actor(h).unwrap();
    let p = g.world_pos;
    geldb_mut(&mut w, h).actor.shape_rot.y = 0;
    geldb_mut(&mut w, h).timer = 1;
    w.place_player(p + Vec3::new(0.0, 0.0, -120.0), 0);
    idle(&mut w, 1);
    assert_eq!(geldb(&w, h).state, State::Pivot);
    let (yaw, target) = (geldb(&w, h).actor.shape_rot.y, geldb(&w, h).actor.yaw_towards_player);
    idle(&mut w, 1);
    let turned = geldb(&w, h).actor.shape_rot.y.wrapping_sub(yaw);
    let to = target.wrapping_sub(yaw) as f32;
    assert!((turned as f32 - (to * 0.25 + 2000.0 * to.signum())).abs() < 200.0, "{turned} for {to}");
    until(&mut w, 20, |w| geldb(w, h).state != State::Pivot);
}

#[test]
fn a_bomb_beside_her_sends_her_rolling_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 180.0);
    // Actor_FindNearby(.., ACTORCAT_EXPLOSIVE, 80), no wall: EnGeldB_SetupRollBack: -8, facing Link.
    let p = geldb(&w, h).actor.world_pos;
    w.actor_spawn(ACTOR_EN_BOM, p + Vec3::new(50.0, 0.0, 0.0), [0; 3], 0).unwrap();
    idle(&mut w, 1);
    let g = geldb(&w, h);
    assert_eq!((g.state, g.actor.speed_xz, g.invisible), (State::RollBack, -8.0, true));
    assert_eq!(g.actor.world_rot.y, g.actor.yaw_towards_player);
    assert!(g.drawn());
}

#[test]
fn her_slash_costs_link_half_a_heart_and_bounces_off_his_shield() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 40.0);
    with(&mut w, h, |g, play| g.setup_slash(play));
    let health = w.save.health;
    // Frame 1: NA_SE_EN_GERUDOFT_ATTACK, the sword's quad on until frame 6: 8.
    let n = until(&mut w, 10, |w| w.save.health != health);
    assert!((1..=7).contains(&n), "{n}");
    assert_eq!((w.save.health, sfx(&w, en_geldb::NA_SE_EN_GERUDOFT_ATTACK)), (health - 8, 1));
    // AT_BOUNCED (his shield): the sword off, a roll back.
    let (mut w, h) = ready(&a);
    before(&mut w, h, 120.0);
    with(&mut w, h, |g, play| g.setup_slash(play));
    geldb_mut(&mut w, h).sword_collider.base.at_flags |= AT_BOUNCED | AT_HIT;
    idle(&mut w, 1);
    let g = geldb(&w, h);
    assert_eq!((g.state, g.sword_collider.base.at_flags & (AT_BOUNCED | AT_HIT)), (State::RollBack, 0));
}

#[test]
fn her_spin_attack_beats_him_outright() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 80.0);
    geldb_mut(&mut w, h).setup_spin_attack();
    let health = w.save.health;
    // From frame 13 at 10 a frame, the quad on: it lands: knockback, PLAYER_CSACTION_24, her laugh,
    // 0x6003.
    until(&mut w, 40, |w| geldb(w, h).spin_attack_state >= 2);
    assert_eq!((w.msg_ctx.text_id, sfx(&w, en_geldb::NA_SE_EN_TWINROBA_YOUNG_LAUGH), geldb(&w, h).actor.speed_xz), (0x6003, 1, 0.0));
    assert!(w.save.health <= health);
    // She can't be hit now.
    hit(&mut w, h, en_geldb::GELDB_DMG_REACT_NORMAL, 4);
    idle(&mut w, 1);
    assert_eq!(geldb(&w, h).actor.col_chk_info.health, 20);
    // EnGeldB_Draw: the spin's end, 0 to 12 at half speed (state 3), then 30 frames: with the hookshot,
    // for the first time, ENTR_GERUDOS_FORTRESS_17.
    until(&mut w, 60, |w| geldb(w, h).spin_attack_state == 3);
    assert_eq!(geldb(&w, h).timer, 30);
    until(&mut w, 80, |w| w.transition.next_entrance_index == 0x3B4);
}

#[test]
fn a_shielded_spin_attack_only_stops_her() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 180.0);
    let g = geldb_mut(&mut w, h);
    g.setup_spin_attack();
    g.sword_collider.base.at_flags |= AT_BOUNCED | AT_HIT;
    idle(&mut w, 1);
    let g = geldb(&w, h);
    assert_eq!((g.spin_attack_state, g.skel.play_speed, g.state), (1, 1.5, State::SpinAttack));
}

#[test]
fn her_crossed_swords_take_the_blow() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 80.0);
    with(&mut w, h, |g, play| g.setup_block(play));
    idle(&mut w, 1);
    // Held (speed 0) 5 to 14 frames, her two triangles 0.0125 * 1600 = 20 ahead of her.
    let g = geldb(&w, h);
    assert_eq!((g.state, g.skel.cur_frame), (State::Block, 0.0));
    let ahead = Vec3::new(eng_math::sin_s(g.actor.shape_rot.y), 0.0, eng_math::cos_s(g.actor.shape_rot.y));
    for v in g.block_collider.elements.iter().flat_map(|e| e.dim.vtx) {
        let d = (v - g.actor.world_pos).dot(ahead);
        assert!((d - 20.0).abs() < 0.5, "{d}");
    }
    // AC_BOUNCED on them: the hit on her body doesn't count.
    hit(&mut w, h, en_geldb::GELDB_DMG_REACT_NORMAL, 4);
    geldb_mut(&mut w, h).block_collider.base.ac_flags |= AC_BOUNCED;
    idle(&mut w, 1);
    assert_eq!((geldb(&w, h).actor.col_chk_info.health, geldb(&w, h).state), (20, State::Block));
}

#[test]
fn hit_she_flinches_and_nuts_and_ice_stop_her() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 180.0);
    // The Master Sword's 2: red for 8 frames, back at -4 (away from Link: world.rot.y to him).
    hit(&mut w, h, en_geldb::GELDB_DMG_REACT_NORMAL, 2);
    idle(&mut w, 1);
    let g = geldb(&w, h);
    assert_eq!((g.state, g.actor.col_chk_info.health, sfx(&w, en_geldb::NA_SE_EN_GERUDOFT_DAMAGE)), (State::Damaged, 18, 1));
    assert!(g.actor.speed_xz < -3.9 && g.actor.color_filter_params & COLORFILTER_COLORFLAG_RED != 0);
    // A Deku nut: blue 80 frames; ice (1 health off by 2) 36 frames of chunks besides, her filter held
    // at its count meanwhile (EnGeldB_Draw).
    for (reaction, damage, ice) in [(en_geldb::GELDB_DMG_REACT_STUN, 0, false), (en_geldb::GELDB_DMG_REACT_FREEZE, 2, true)] {
        let (mut w, h) = ready(&a);
        before(&mut w, h, 180.0);
        hit(&mut w, h, reaction, damage);
        idle(&mut w, 1);
        let g = geldb(&w, h);
        assert_eq!((g.state, g.actor.col_chk_info.health, g.ice_timer != 0), (State::Stunned, 20 - damage, ice));
        let left = g.actor.color_filter_timer;
        assert!((79..=81).contains(&left), "{left}");
        idle(&mut w, 35);
        let t = geldb(&w, h).actor.color_filter_timer;
        assert_eq!(t > left - 5, ice, "{left} to {t}");
        // Then her next move.
        until(&mut w, 100, |w| geldb(w, h).state != State::Stunned);
    }
}

#[test]
fn beaten_she_drops_the_key_and_leaps_away() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    before(&mut w, h, 180.0);
    geldb_mut(&mut w, h).actor.col_chk_info.health = 2;
    hit(&mut w, h, en_geldb::GELDB_DMG_REACT_NORMAL, 2);
    idle(&mut w, 1);
    // Item_DropCollectible(keyFlag | ITEM00_SMALL_KEY): flag 0xC, thrown towards her home at 6.
    let g = geldb(&w, h);
    assert_eq!((g.state, sfx(&w, en_geldb::NA_SE_EN_GERUDOFT_DEAD), sfx(&w, en_geldb::NA_SE_SY_TRE_BOX_APPEAR)), (State::Defeat, 1, 1));
    assert_eq!(g.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    let keys = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<oot_actors::en_item00::EnItem00>(h)).filter(|i| i.actor.params & 0xFF == ITEM00_SMALL_KEY).count();
    assert_eq!(keys, 1);
    // EnGeldB_Flee: the leap, 20 frames of rising 20.5 a frame, gone.
    until(&mut w, 200, |w| w.actors.get(h).is_none() || w.actors.actor(h).unwrap().world_pos.y > w.actors.actor(h).unwrap().floor_height + 100.0);
    assert_eq!(sfx(&w, en_geldb::NA_SE_EN_STAL_JUMP), 1);
    until(&mut w, 60, |w| w.actors.get(h).is_none());
}

#[test]
fn she_is_drawn_in_three_colours() {
    let Some(a) = assets() else { return };
    let (mut w, h) = ready(&a);
    let view = ViewInfo { eye: Vec3::ZERO, billboard: Mat4::IDENTITY };
    let drawn = |w: &PlayState| {
        let g = geldb(w, h);
        let mut out = DrawOut::default();
        g.draw(&g.render_state(), w, &view, &mut out);
        out.opa.into_iter().map(|c| c.mesh).collect::<Vec<_>>()
    };
    let key = |n: &str| {
        assert!(pack().unwrap().bake(n).is_ok(), "{n}");
        MeshKey::named(keys::bake(n))
    };
    // eyeTextures: open, half, shut, half.
    for (blink, head) in [(0, "En_GeldB/head0"), (1, "En_GeldB/head1"), (2, "En_GeldB/head2"), (3, "En_GeldB/head1")] {
        geldb_mut(&mut w, h).blink_state = blink;
        assert_eq!(drawn(&w), [key("En_GeldB/body"), key(head), key("En_GeldB/swords")]);
    }
    let g = geldb_mut(&mut w, h);
    (g.state, g.invisible) = (State::Wait, true);
    assert!(drawn(&w).is_empty());
}
