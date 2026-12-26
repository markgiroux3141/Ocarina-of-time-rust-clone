//! GAME-13 milestone 3 against the C: the Stalfos (`z_en_test.c`), in the Forest Temple's room 6
//! (`Bmori1`, layer 0): its two placed ones (params 0xFFFF at (273, 467, -3378) and (-38, 467,
//! -3382)), and others spawned there with `StalfosType`'s params.
//!
//! An adult enters the temple (`ENTR_FOREST_TEMPLE_0`) on `minuet`; the tests ask for room 6
//! (`Room_RequestNewRoom`) and put him in it. No fight is scripted: each case sets a state or puts
//! Link where the case needs him and runs a few frames. Expected values are worked out from the C
//! in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::en_part::{EnPart, part_bake_name};
use oot_actors::en_test::*;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle};
use oot_game::audio::bgm::start_seq;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::shadow::ShadowDraw;

/// The two placed.
const HOME_A: Vec3 = Vec3::new(273.0, 467.0, -3378.0);
const HOME_B: Vec3 = Vec3::new(-38.0, 467.0, -3382.0);
/// Between them, on the room's floor.
const MIDDLE: Vec3 = Vec3::new(120.0, 467.0, -3380.0);
/// `NA_SE_EN_GOMA_JR_FREEZE` (`enemybank_table.h`: 0x389E).
const NA_SE_EN_GOMA_JR_FREEZE: u16 = 0x389E;
/// `NA_BGM_MINI_BOSS` (`sequence_table.h`: 56).
const NA_BGM_MINI_BOSS: u16 = 0x38;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// The adult in room 6 at `link`, facing south, its Stalfos in (the frame they init); with the music
/// played if `music` (the sequence players' state `func_800F5ACC` and `func_800F5B58` read).
fn room_6(a: &Arc<GameAssets>, link: Vec3, music: bool) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    if music {
        w.audio_side = Some(Box::new(oot_game::audio::offline::OfflineAudio::new(&a.pack.audio_data().unwrap(), false)));
        idle(&mut w, 30);
    }
    idle(&mut w, 2);
    w.place_player(link, 0);
    w.room_request(6);
    idle(&mut w, 2);
    w.room_change_done();
    w.place_player(link, 0);
    for _ in 0..10 {
        if !all(&w).is_empty() {
            break;
        }
        idle(&mut w, 1);
    }
    assert_eq!(all(&w).len(), 2, "room 6's two");
    w
}

/// Room 6 with its two gone and one of `params` spawned at `at` in their place.
fn alone(a: &Arc<GameAssets>, link: Vec3, at: Vec3, params: i16) -> (PlayState, ActorHandle) {
    let mut w = room_6(a, link, false);
    let two = all(&w);
    // (Before the two go: with no enemy left the room's cleared, and Actor_Spawn makes none there.)
    let h = w.actor_spawn(ACTOR_EN_TEST, at, [0; 3], params).expect("spawned");
    for h in two {
        st_mut(&mut w, h).actor.kill();
    }
    idle(&mut w, 1);
    (w, h)
}

fn all(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnTest>(h).is_some_and(|a| !a.actor.killed)).collect()
}

fn st(w: &PlayState, h: ActorHandle) -> &EnTest {
    w.actors.downcast::<EnTest>(h).expect("En_Test")
}

fn st_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnTest {
    w.actors.downcast_mut::<EnTest>(h).expect("En_Test")
}

fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.get(h).is_none_or(|a| a.base().killed)
}

fn parts(w: &PlayState, kind: i16) -> usize {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnPart>(h).is_some_and(|p| !p.actor.killed && p.actor.params == kind)).count()
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

fn seq_cmds(w: &PlayState, cmd: u32) -> usize {
    w.audio.log.as_ref().unwrap().seq_cmds.iter().filter(|&&(_, c)| c == cmd).count()
}

fn anim(s: &EnTest) -> &str {
    s.skel.animation.as_ref().map(|a| a.name.as_str()).unwrap_or("")
}

/// Link stood `dist` in front of it, facing it.
fn link_ahead(w: &mut PlayState, h: ActorHandle, dist: f32) {
    let a = &st(w, h).actor;
    let r = a.shape_rot.y;
    let at = Vec3::new(a.world_pos.x + sin_s(r) * dist, a.floor_height.max(467.0), a.world_pos.z + cos_s(r) * dist);
    w.place_player(at, r.wrapping_add(-0x8000));
}

/// One frame at a time, Link kept `dist` ahead of it, until its action is `to`.
fn until(w: &mut PlayState, h: ActorHandle, dist: f32, to: Action, max: usize) {
    let mut n = 0;
    while st(w, h).action != to {
        link_ahead(w, h, dist);
        idle(w, 1);
        n += 1;
        assert!(n < max, "never {to:?} ({:?})", st(w, h).action);
    }
}

/// A plain one standing in the middle of the room, idle (`EnTest_SetupIdle`, its time long), facing
/// south, Link 300 ahead of it.
fn standing(a: &Arc<GameAssets>, params: i16) -> (PlayState, ActorHandle) {
    let (mut w, h) = alone(a, MIDDLE + Vec3::Z * 60.0, MIDDLE, params);
    until(&mut w, h, 300.0, Action::Idle, 120);
    st_mut(&mut w, h).timer = 1000;
    (w, h)
}

/// A hit as `CollisionCheck_AC` leaves it for the next update: the body's `AC_HIT`, the damage
/// table's damage and reaction in `colChkInfo`.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let s = st_mut(w, h);
    s.body_collider.base.ac_flags |= AC_HIT;
    s.actor.col_chk_info.damage = damage;
    s.actor.col_chk_info.damage_reaction = reaction;
}

fn draws(w: &PlayState, mesh: &str) -> usize {
    let mut out = DrawOut::default();
    let f = w.current_frame();
    w.draw(&f, &ViewInfo::new(f.view.eye, glam::Mat4::IDENTITY), &mut out);
    let key = eng_gfx::MeshKey::named(oot_game::pack::keys::bake(mesh));
    out.opa.iter().filter(|c| c.mesh == key).count()
}

#[test]
fn the_two_of_room_6_rise_and_start_the_mini_boss_music() {
    let Some(a) = assets() else { return };
    let mut w = room_6(&a, MIDDLE, true);
    for home in [HOME_A, HOME_B] {
        let h = all(&w).into_iter().find(|&h| st(&w, h).actor.home_pos == home).expect("placed");
        let s = st(&w, h);
        // EnTest_Init: params -1 (neither the ceiling's nor invisible): EnTest_SetupWaitGround:
        // scale (0.015, 0, 0.015), 3.5 under its home, not targetable; 10 health, heavy.
        assert_eq!((s.ty(), s.action, s.unk_7c8), (-1, Action::WaitGround, 0));
        assert_eq!(s.actor.scale, Vec3::new(0.015, 0.0, 0.015));
        assert_eq!(s.actor.flags & (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS), 0);
        assert_eq!((s.actor.col_chk_info.health, s.actor.col_chk_info.mass), (10, MASS_HEAVY));
        assert_eq!((s.actor.navi_enemy_id, s.actor.gravity, s.actor.target_arrow_offset), (0x1B, -1.5, 500.0));
    }
    let hs = all(&w);
    let h = hs[0];
    assert_eq!(seq_cmds(&w, start_seq(0, 0, NA_BGM_MINI_BOSS)), 0);
    // timer 15 counts to 0, then (Link within 150 up or down) EnTest_Rise, facing him; then 0.002
    // of scale a frame to 0.015: 8 frames, one more sets it on its home: EnTest_SetupJumpBack.
    let mut wait = 0;
    while st(&w, h).action == Action::WaitGround {
        idle(&mut w, 1);
        wait += 1;
        assert!(wait < 30);
    }
    assert!((15..=17).contains(&wait), "waited {wait}");
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8), (Action::Rise, 3));
    assert_eq!(s.actor.shape_rot.y, s.actor.yaw_towards_player);
    let mut rise = 0;
    while st(&w, h).action == Action::Rise {
        idle(&mut w, 1);
        rise += 1;
        assert!(rise < 30);
    }
    assert_eq!(rise, 9);
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.timer, s.actor.speed_xz), (Action::JumpBack, 0x14, 5, -11.0));
    assert!((s.actor.scale.y - 0.016).abs() < 1e-5, "{}", s.actor.scale.y);
    // func_800F5ACC(NA_BGM_MINI_BOSS) from both, in the same frame: the first's command is still
    // queued as the second reads the player's sequence, so both start it.
    idle(&mut w, 2);
    assert_eq!(seq_cmds(&w, start_seq(0, 0, NA_BGM_MINI_BOSS)), 2);
    // The two go: EnTest_Destroy: the first finds the other among the enemies; the last none:
    // func_800F5B58 puts back what played before.
    let from = w.audio.log.as_ref().unwrap().seq_cmds.len();
    st_mut(&mut w, hs[0]).actor.kill();
    idle(&mut w, 2);
    assert_eq!(w.audio.log.as_ref().unwrap().seq_cmds.len(), from, "one still stands");
    st_mut(&mut w, hs[1]).actor.kill();
    idle(&mut w, 2);
    assert!(w.audio.log.as_ref().unwrap().seq_cmds.len() > from, "the music back");
}

#[test]
fn the_tables_are_the_cs() {
    // sDamageTable as the C lists it, by DMG_* bit.
    let want: [(u8, u8); 32] = [
        (0, 0x1), (2, 0), (1, 0xD), (2, 0), (0, 0x1), (2, 0), (2, 0), (0, 0x1), // nut, stick, slingshot, explosive, boomerang, arrow, hammer, hookshot
        (1, 0), (2, 0), (4, 0), (2, 0), (4, 0xF), (2, 0xE), (2, 0), (2, 0), // the swords, fire, ice and light arrows, unk 1 and 2
        (2, 0), (0, 0x6), (3, 0xF), (0, 0xE), (0, 0), (0, 0), (1, 0), (4, 0), // unk 3, fire, ice and light magic, shield, ray, spins
        (2, 0), (2, 0), (8, 0), (4, 0), (0, 0), (0, 0), (4, 0), (0, 0), // master spin, the jumps, unknown 1, unblockable, hammer jump, unknown 2
    ];
    for (i, (d, r)) in want.into_iter().enumerate() {
        assert_eq!(S_DAMAGE_TABLE.table[i], dmg_entry(d, r), "bit {i}");
    }
    // sUpperBodyLimbCopyMap: STALFOS_LIMB_CORE_UPPER_ROOT (4) to STALFOS_LIMB_CORE_LOWER (38).
    for (i, &c) in S_UPPER_BODY_LIMB_COPY_MAP.iter().enumerate() {
        assert_eq!(c, (4..=38).contains(&i), "limb {i}");
    }
    // The skeleton's lists are LIMB_DLISTS', and each is baked for En_Part to draw.
    let Some(a) = assets() else { return };
    let skeleton = a.skeleton(OBJECT, "gStalfosSkel").unwrap();
    assert_eq!(skeleton.limbs.len(), STALFOS_LIMB_MAX - 1);
    for (_, sym) in LIMB_DLISTS {
        assert!(pack().unwrap().bake(&part_bake_name(OBJECT, sym)).is_ok(), "{sym}");
    }
    assert!(pack().unwrap().bake(BAKE).is_ok());
}

#[test]
fn the_ceilings_waits_above_and_drops_in() {
    let Some(a) = assets() else { return };
    let (mut w, h) = alone(&a, MIDDLE - Vec3::X * 230.0, MIDDLE, STALFOS_TYPE_CEILING);
    idle(&mut w, 20);
    // EnTest_WaitAbove: 150 above its home at scale 0 while Link's 200 or more away.
    let s = st(&w, h);
    assert_eq!((s.action, s.actor.world_pos.y, s.actor.scale), (Action::WaitAbove, 617.0, Vec3::ZERO));
    assert_eq!(s.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    w.place_player(MIDDLE - Vec3::X * 150.0, 0x4000);
    idle(&mut w, 1);
    let s = st(&w, h);
    assert_eq!((s.action, s.actor.scale), (Action::Fall, Vec3::splat(0.015)));
    assert_ne!(s.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert_eq!(s.actor.shape_rot.y, -0x4000, "Link's west of it");
    // At the floor EnTest_Land (NA_SE_EN_RIZA_DOWN), then idle. No music (EnTest_WaitGround's only).
    let mut n = 0;
    while st(&w, h).action == Action::Fall {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 40);
    }
    assert_eq!((st(&w, h).action, st(&w, h).unk_7c8, st(&w, h).actor.world_pos.y), (Action::Land, 0xC, 467.0));
    assert_eq!(sfx(&w, 0x387A), 1);
    while st(&w, h).action == Action::Land {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 100);
    }
    assert_eq!(st(&w, h).action, Action::Idle);
}

#[test]
fn type_1_stands_on_nothing_at_its_homes_height() {
    let Some(a) = assets() else { return };
    // Bg_Mori_Bigst's, 60 over the floor: world.pos.y and floorHeight held to home.pos.y; a plain
    // one there falls to the floor.
    for (params, y) in [(STALFOS_TYPE_1, 527.0), (-1, 467.0)] {
        let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 100.0, MIDDLE + Vec3::Y * 60.0, params);
        until(&mut w, h, 300.0, Action::Idle, 120);
        idle(&mut w, 1);
        let s = st(&w, h);
        assert_eq!((s.actor.world_pos.y, s.actor.floor_height), (y, y), "params {params}");
    }
}

#[test]
fn type_2_starts_no_music() {
    let Some(a) = assets() else { return };
    // EnTest_WaitGround: func_800F5ACC unless STALFOS_TYPE_2 (queued with nothing playing too).
    for (params, starts) in [(-1, 1), (STALFOS_TYPE_2, 0)] {
        let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 100.0, MIDDLE, params);
        until(&mut w, h, 100.0, Action::JumpBack, 40);
        assert_eq!(seq_cmds(&w, start_seq(0, 0, NA_BGM_MINI_BOSS)), starts, "params {params}");
    }
}

#[test]
fn the_invisible_one_is_seen_only_through_the_lens() {
    let Some(a) = assets() else { return };
    let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 100.0, MIDDLE, STALFOS_TYPE_INVISIBLE);
    until(&mut w, h, 300.0, Action::Idle, 120);
    // EnTest_Update: the Lens off: not targetable, no ACTOR_FLAG_REACT_TO_LENS (its lists NULLed),
    // no shadow.
    let s = st(&w, h);
    assert_eq!(s.actor.flags & (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS), 0);
    assert_eq!(s.actor.shape_shadow_draw, ShadowDraw::None);
    assert_eq!(draws(&w, BAKE), 0);
    // On: all of them.
    w.actors.lens_active = true;
    idle(&mut w, 1);
    assert!(w.actors.lens_active);
    let s = st(&w, h);
    let both = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS;
    assert_eq!(s.actor.flags & both, both);
    assert_eq!(s.actor.shape_shadow_draw, ShadowDraw::Feet);
    assert_eq!(draws(&w, BAKE), 1);
    // Off, its broken limbs have no lists: nothing thrown (BodyBreak_SetInfo takes only limbs with
    // one).
    w.actors.lens_active = false;
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    let mut n = 0;
    while !gone(&w, h) {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 100);
    }
    assert_eq!(parts(&w, 1), 0);
}

#[test]
fn it_walks_at_link_behind_its_shield() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, -1);
    // EnTest_WalkAndBlock on from idle: its time out facing Link more than 220 away: by chance the
    // walk or round him, both raise the shield (unk_7DE 1, then 2 the frame after).
    st_mut(&mut w, h).timer = 0;
    until(&mut w, h, 300.0, Action::WalkAndBlock, 200);
    for _ in 0..4 {
        link_ahead(&mut w, h, 300.0);
        idle(&mut w, 1);
    }
    let s = st(&w, h);
    assert_eq!((s.unk_7c8, s.unk_7de), (0xD, 2));
    // More than 110 away: 0.8 more a frame.
    assert!(s.actor.speed_xz > 0.0 && s.actor.speed_xz <= 5.0);
    // SkelAnime_CopyFrameTableTrue: the upper body's joints over the walk's, 4 to 38 only.
    for i in 4..=38 {
        assert_eq!(s.skel.joint_table[i], s.upper_skel.joint_table[i], "limb {i}");
    }
    assert_ne!(s.skel.joint_table[44], s.upper_skel.joint_table[44], "the legs are the walk's");
    // EnTest_PostLimbDraw: the shield's cylinder on its limb, within its arm's reach of it.
    let p = s.shield_collider.dim.pos;
    let d = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) - s.actor.world_pos;
    assert!(d.length() < 90.0 && d.y > 20.0, "the shield at {d}");
    // Its blow bounced off the shield (AC_BOUNCED): pushed back at 4, no damage.
    {
        let s = st_mut(&mut w, h);
        s.shield_collider.base.ac_flags |= AC_BOUNCED;
        s.actor.world_rot.y = s.actor.shape_rot.y;
    }
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    let before = st(&w, h).actor.world_pos;
    idle(&mut w, 1);
    let s = st(&w, h);
    assert_eq!(s.actor.col_chk_info.health, 10);
    assert_eq!((s.shield_collider.base.ac_flags & AC_BOUNCED, s.body_collider.base.ac_flags & AC_HIT), (0, 0));
    let r = s.actor.world_rot.y;
    let moved = (s.actor.world_pos - before).dot(Vec3::new(sin_s(r), 0.0, cos_s(r)));
    assert!(moved < -3.0, "moved {moved}");
}

#[test]
fn a_slash_hurts_link_for_a_heart() {
    let Some(a) = assets() else { return };
    let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 60.0, MIDDLE, -1);
    // EnTest_JumpBack's end with Link within 100 ahead: EnTest_SetupSlashDown (16).
    until(&mut w, h, 70.0, Action::SlashDown, 80);
    let s = st(&w, h);
    assert_eq!((s.unk_7c8, s.sword_collider.info.at_dmg_info.damage, anim(s)), (0x10, 16, "gStalfosDownSlashAnim"));
    link_ahead(&mut w, h, 70.0);
    let health = w.save.health;
    // EnTest_SlashDown: swordState 1 only with the frame over 7 and under 11 before its update.
    let mut hurting = Vec::new();
    while st(&w, h).action == Action::SlashDown {
        let frame = st(&w, h).skel.cur_frame;
        idle(&mut w, 1);
        if st(&w, h).sword_state >= 1 {
            hurting.push(frame);
        }
    }
    assert_eq!(hurting, vec![8.0, 9.0, 10.0]);
    assert_eq!(w.save.health, health - 16, "a heart");
    assert_eq!(sfx(&w, NA_SE_EN_STAL_SAKEBI), 1);
}

#[test]
fn a_slash_off_the_shield_recoils() {
    let Some(a) = assets() else { return };
    let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 60.0, MIDDLE, -1);
    until(&mut w, h, 70.0, Action::SlashDown, 80);
    // Link out of its reach, so only the flag set here counts.
    link_ahead(&mut w, h, 200.0);
    while st(&w, h).sword_state < 1 {
        idle(&mut w, 1);
    }
    st_mut(&mut w, h).sword_collider.base.at_flags |= AT_BOUNCED;
    idle(&mut w, 1);
    // EnTest_SetupRecoil: the slash back from where it was, to frame 0.
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.sword_state <= 0), (Action::Recoil, 0x13, true));
    assert_eq!((s.skel.play_speed, s.skel.end_frame, s.sword_collider.base.at_flags & AT_BOUNCED), (-1.0, 0.0, 0));
    let n = s.skel.cur_frame as usize;
    idle(&mut w, n);
    assert_eq!((st(&w, h).action, st(&w, h).skel.cur_frame), (Action::Recoil, 0.0));
    idle(&mut w, 1);
    assert_ne!(st(&w, h).action, Action::Recoil);
}

#[test]
fn from_170_off_it_jumps_and_slashes_for_two_hearts() {
    let Some(a) = assets() else { return };
    let (mut w, h) = alone(&a, MIDDLE + Vec3::Z * 60.0, MIDDLE, -1);
    // EnTest_JumpBack's end with Link 100 to 220 away ahead: EnTest_SetupJumpslash.
    until(&mut w, h, 150.0, Action::Jumpslash, 80);
    let s = st(&w, h);
    assert_eq!((s.unk_7c8, s.sword_collider.info.at_dmg_info.damage), (0x17, 32));
    assert_eq!((s.actor.velocity.y, s.actor.speed_xz), (10.0, 8.0));
    // The jump's end: the slash (timer 1, swordState 1), and the floor stops it.
    let mut n = 0;
    while st(&w, h).timer == 0 {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 60);
    }
    assert_eq!((anim(st(&w, h)), st(&w, h).sword_state), ("gStalfosJumpslashAnim", 1));
    while st(&w, h).action == Action::Jumpslash {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 100);
    }
    let s = st(&w, h);
    assert_eq!((s.action, s.actor.speed_xz, s.actor.world_pos.y), (Action::Idle, 0.0, 467.0));
}

#[test]
fn a_hit_makes_it_flinch_forwards_or_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, -1);
    // From the front (Actor_IsFacingPlayer 0x4000): func_80862154: red 8 frames.
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 1);
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.actor.col_chk_info.health), (Action::Func808621D4, 8, 8));
    assert_eq!((s.actor.color_filter_timer, s.actor.color_filter_params & 0x4000), (8, 0x4000));
    assert_eq!(anim(s), "gStalfosFlinchFromHitFrontAnim");
    assert_eq!(sfx(&w, NA_SE_EN_STAL_DAMAGE), 1);
    // From behind: func_80862398.
    let (mut w, h) = standing(&a, -1);
    let at = st(&w, h).actor.world_pos - Vec3::new(sin_s(st(&w, h).actor.shape_rot.y), 0.0, cos_s(st(&w, h).actor.shape_rot.y)) * 80.0;
    w.place_player(at, 0);
    hit(&mut w, h, 1, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 1);
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.actor.col_chk_info.health), (Action::Func80862418, 9, 9));
    // A seed and fire magic do nothing (STALFOS_DMG_REACT_SLING, _FIREMAGIC).
    let (mut w, h) = standing(&a, -1);
    for reaction in [STALFOS_DMG_REACT_SLING, STALFOS_DMG_REACT_FIREMAGIC] {
        hit(&mut w, h, 1, reaction);
        idle(&mut w, 1);
        assert_eq!((st(&w, h).action, st(&w, h).actor.col_chk_info.health), (Action::Idle, 10), "{reaction:#x}");
    }
}

#[test]
fn nuts_stun_it_ice_freezes_it_light_greys_it() {
    let Some(a) = assets() else { return };
    for (reaction, damage, params) in [(STALFOS_DMG_REACT_STUN, 0, 0x0000), (STALFOS_DMG_REACT_FREEZE, 4, 0x0000), (STALFOS_DMG_REACT_LIGHT, 2, 0x8000)] {
        let (mut w, h) = standing(&a, -1);
        hit(&mut w, h, damage, reaction);
        idle(&mut w, 1);
        // EnTest_SetupStunned: 80 frames of blue (light: grey), thrown back at 4; the ice's own
        // 36, each draw counting one and holding the colour a frame more.
        let s = st(&w, h);
        assert_eq!((s.action, s.unk_7c8, s.unk_7de), (Action::Stunned, 0xB, 0));
        assert_eq!(s.actor.col_chk_info.health, 10 - damage);
        assert_eq!(s.actor.color_filter_params & 0xC000, params);
        let ice = reaction == STALFOS_DMG_REACT_FREEZE;
        assert_eq!((s.ice_timer, s.actor.color_filter_timer), if ice { (35, 81) } else { (0, 80) });
        assert_eq!(sfx(&w, NA_SE_EN_GOMA_JR_FREEZE), 1);
        if ice {
            // EnTest_PostLimbDraw: the head's and the feet's places.
            let (head, foot) = (s.body_parts_pos[0], s.body_parts_pos[7]);
            assert!(head.y - foot.y > 30.0, "head {head}, foot {foot}");
        }
        // A second nut does nothing while it's stunned.
        hit(&mut w, h, 0, STALFOS_DMG_REACT_STUN);
        idle(&mut w, 1);
        assert_eq!(sfx(&w, NA_SE_EN_GOMA_JR_FREEZE), 1);
        // Until its colour's gone: 80 frames in all (116 frozen).
        let mut n = 2;
        while st(&w, h).action == Action::Stunned {
            idle(&mut w, 1);
            n += 1;
            assert!(n < 200);
        }
        assert_eq!(n, if ice { 117 } else { 81 }, "reaction {reaction:#x}");
    }
}

#[test]
fn dead_it_falls_apart_and_its_parent_counts_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, -1);
    // Its parent (Bg_Mori_Bigst's home.rot.z counts its Stalfos): here the room's chest.
    let parent = w.actors.all().into_iter().find(|&p| w.actors.actor(p).is_some_and(|b| b.id == 0x000A)).expect("En_Box");
    w.actors.actor_mut(parent).unwrap().home_rot.z = 2;
    st_mut(&mut w, h).actor.parent = Some(parent);
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 1);
    // func_80862FA8: fallen over backwards, not targetable.
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, anim(s)), (Action::Func80863044, 5, "gStalfosFallOverBackwardsAnim"));
    assert_eq!((s.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, s.actor.color_filter_timer), (0, 0));
    assert_eq!(sfx(&w, NA_SE_EN_STAL_DEAD), 1);
    // The fall's end: BodyBreak_Alloc(60); that frame's draw takes the 24 limbs with lists, and the
    // next update (func_808633E8, type 1 from then) throws them off as kind 1 and goes.
    let mut n = 0;
    while st(&w, h).action == Action::Func80863044 {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 100);
    }
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8), (Action::Func808633E8, 7));
    assert_eq!((s.body_break.val, s.body_break.count), (-1, 24));
    assert_eq!(w.actors.actor(parent).unwrap().home_rot.z, 2);
    idle(&mut w, 1);
    assert!(gone(&w, h));
    assert_eq!(parts(&w, 1), 24);
    assert_eq!(w.actors.actor(parent).unwrap().home_rot.z, 1);
}

#[test]
fn type_5_gets_up_while_another_stands() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, STALFOS_TYPE_5);
    let other = w.actor_spawn(ACTOR_EN_TEST, HOME_B, [0; 3], STALFOS_TYPE_5).expect("spawned");
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 1);
    // func_80862DBC at once: a prop; the frame after the draw took its limbs, 24 parts of kind 13.
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.actor.category), (Action::Func80862E6C, 2, ACTORCAT_PROP));
    // (Enemy_StartFinishingBlow's flash, 5 frames, holds BodyBreak_SetInfo.)
    let mut n = 0;
    while parts(&w, 13) == 0 {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 12);
    }
    assert_eq!(parts(&w, 13), 24);
    let s = st(&w, h);
    assert_eq!((s.actor.home_rot.x, s.actor.child), (24, Some(h)));
    assert_eq!(draws(&w, BAKE), 1, "only the other's drawn");
    // The other keeps standing: each part back home counts home.rot.x down; at 0 it's up again: an
    // enemy, 10 health, jumping back; its parts gone (their maker's health).
    while st(&w, h).action == Action::Func80862E6C {
        w.save.health = 0x30;
        idle(&mut w, 1);
        n += 1;
        assert!(n < 1200, "{} parts out", st(&w, h).actor.home_rot.x);
    }
    let s = st(&w, h);
    assert_eq!((s.action, s.actor.category, s.actor.col_chk_info.health), (Action::JumpBack, ACTORCAT_ENEMY, 10));
    assert_eq!((s.ty(), s.actor.child), (STALFOS_TYPE_5, None));
    idle(&mut w, 1);
    assert_eq!(parts(&w, 13), 0);
    // Again, and the other gone: no En_Test among the enemies: it goes too.
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    until(&mut w, h, 300.0, Action::Idle, 60);
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 10);
    assert_eq!((st(&w, h).action, parts(&w, 13)), (Action::Func80862E6C, 24));
    st_mut(&mut w, other).actor.kill();
    idle(&mut w, 2);
    assert!(gone(&w, h));
}

#[test]
fn type_4_gets_up_once() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, STALFOS_TYPE_4);
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 8);
    // Kind 12 (its 60 frames, not 460); alone, and still an enemy: it needs no other.
    assert_eq!((parts(&w, 12), st(&w, h).actor.category), (24, ACTORCAT_ENEMY));
    let mut n = 0;
    while st(&w, h).action == Action::Func80862E6C {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 400);
    }
    // Up as a plain one (params -1), which dies for good.
    let s = st(&w, h);
    assert_eq!((s.action, s.ty(), s.actor.col_chk_info.health), (Action::JumpBack, -1, 10));
    st_mut(&mut w, h).actor.col_chk_info.health = 1;
    until(&mut w, h, 300.0, Action::Idle, 60);
    hit(&mut w, h, 2, STALFOS_DMG_REACT_NORMAL);
    idle(&mut w, 1);
    assert_eq!(st(&w, h).action, Action::Func80863044);
}

#[test]
fn an_arrow_from_ahead_is_blocked_and_the_hookshot_seen() {
    let Some(a) = assets() else { return };
    // An arrow 150 ahead of it, flying at it at 60: EnTest_ReactToProjectile (under 200, within
    // 0x2000 of its facing): EnTest_SetupStopAndBlock.
    let (mut w, h) = standing(&a, -1);
    let (pos, r) = (st(&w, h).actor.world_pos, st(&w, h).actor.shape_rot.y);
    let from = pos + Vec3::new(sin_s(r), 0.0, cos_s(r)) * 150.0 + Vec3::Y * 50.0;
    let arrow = w.actor_spawn(oot_actors::en_arrow::ACTOR_EN_ARROW, from, [0, r.wrapping_add(-0x8000), 0], 2).expect("an arrow");
    {
        let e = w.actors.downcast_mut::<oot_actors::en_arrow::EnArrow>(arrow).unwrap();
        e.unk_210 = from;
        e.actor.speed_xz = 60.0;
        e.actor.world_pos = from;
    }
    assert!(oot_actors::actor_get_projectile_actor(&w, &st(&w, h).actor, Some(h), 300.0).is_some());
    idle(&mut w, 1);
    let s = st(&w, h);
    assert_eq!((s.action, s.unk_7c8, s.unk_7de), (Action::StopAndBlock, 0x15, 5));
    assert_eq!(anim(s), "gStalfosBlockWithShieldAnim");
    // The hookshot's tip in flight (its timer not 0) is seen the same; done (0), not.
    let (mut w, h) = standing(&a, -1);
    let hook = w.actor_spawn(oot_actors::ACTOR_ARMS_HOOK, from, [0, r.wrapping_add(-0x8000), 0], 0).expect("the tip");
    for (timer, seen) in [(10, true), (0, false)] {
        let e = w.actors.downcast_mut::<oot_actors::arms_hook::ArmsHook>(hook).unwrap();
        e.timer = timer;
        e.actor.speed_xz = 20.0;
        e.actor.world_pos = from;
        assert_eq!(oot_actors::actor_get_projectile_actor(&w, &st(&w, h).actor, Some(h), 300.0).is_some(), seen, "timer {timer}");
    }
}

#[test]
fn it_is_drawn_whole_its_eyes_pulsing() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, -1);
    assert_eq!(draws(&w, BAKE), 1);
    // EnTest_OverrideLimbDraw: 80 + |sin(gameplayFrames * 2000) * 175|: 80 at frame 0; at 8 (16000,
    // 87.9 degrees) 80 + 174.
    assert_eq!((eye_red(0), eye_red(8)), (80, 254));
    // EnTest_UpdateHeadRot: Link 45 degrees to its left: the head 0x7D0 a frame towards him.
    st_mut(&mut w, h).head_rot = Rot::default();
    let (pos, r) = (st(&w, h).actor.world_pos, st(&w, h).actor.shape_rot.y);
    w.place_player(pos + Vec3::new(sin_s(r.wrapping_add(0x2000)), 0.0, cos_s(r.wrapping_add(0x2000))) * 250.0, 0);
    idle(&mut w, 1);
    assert_eq!(st(&w, h).head_rot.y, 0x7D0);
    idle(&mut w, 1);
    assert_eq!(st(&w, h).head_rot.y, 0xFA0);
    // The feet's places from the draw, either side of it on the floor.
    let f = st(&w, h).actor.shape_feet_pos;
    assert!(f[0].distance(f[1]) > 5.0 && f.iter().all(|p| p.distance(pos) < 60.0 && (p.y - 467.0).abs() < 20.0), "{f:?}");
}
