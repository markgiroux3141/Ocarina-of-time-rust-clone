//! GAME-13 milestone 4 against the C: the Floormaster (`z_en_floormas.c`) of the Forest Temple's
//! room 18 (`Bmori1`), entered at `ENTR_FOREST_TEMPLE_0` on `minuet` with the room changed. No
//! fight is scripted: each case sets the Floormaster's state or place, puts Link where the case
//! needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_floormas::{self, ACTOR_EN_FLOORMAS, Action, EnFloormas, MERGE_FOLLOWER, MERGE_LEADER, SPAWN_SMALL};
use oot_actors::player::{Player, STATE2_7};
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::{AC_HARD, AC_HIT, ACELEM_HOOKABLE, AT_HIT, COL_MATERIAL_HARD, COL_MATERIAL_HIT0, ColliderElementDamageInfoAT, ColliderRef, DMG_HOOKSHOT, ElemRef, HitElem, OC1_HIT};
use oot_game::effect::{EFFECT_SS_DEAD_DB, EFFECT_SS_DUST, EFFECT_SS_FCIRCLE};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// Room 18's floor (x -2100 to -1740, z -2180 to -1720); the Floormaster's place in it, facing
/// 21481; Link's, by the south wall.
const FLOOR: f32 = 503.0;
const HOME: Vec3 = Vec3::new(-2065.0, FLOOR, -1855.0);
const LINK: Vec3 = Vec3::new(-2040.0, FLOOR, -2140.0);
/// The middle of the floor's long side, for the cases needing room on every side.
const MIDDLE: Vec3 = Vec3::new(-2010.0, FLOOR, -1900.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Adult Link in room 18 at `LINK`, the sounds logged; the Floormaster back at its place, as it
/// was placed (`EnFloormas_SetupBigDecideAction`'s wait over: its walk to come).
fn room_18(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(18));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(LINK, 0);
    // Until the big one's object is in and its init has run.
    for _ in 0..20 {
        idle(&mut w, 1);
        if big(&w).is_some() {
            break;
        }
    }
    let h = big(&w).expect("room 18's Floormaster");
    // (Held still while Link lands.)
    fm_mut(&mut w, h).action = Action::SmallWait;
    idle(&mut w, 10);
    (w, h)
}

fn all(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnFloormas>(h).is_some_and(|a| !a.actor.killed)).collect()
}

fn big(w: &PlayState) -> Option<ActorHandle> {
    all(w).into_iter().find(|&h| fm(w, h).actor.params == 0)
}

#[track_caller]
fn fm(w: &PlayState, h: ActorHandle) -> &EnFloormas {
    w.actors.downcast::<EnFloormas>(h).unwrap()
}

#[track_caller]
fn fm_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnFloormas {
    w.actors.downcast_mut::<EnFloormas>(h).unwrap()
}

fn link(w: &PlayState) -> &Player {
    w.actors.downcast::<Player>(w.player.unwrap()).unwrap()
}

/// `h` at `pos` facing `yaw`, on its feet, at the end of `EnFloormas_Stand` (its walk next).
fn standing(w: &mut PlayState, h: ActorHandle, pos: Vec3, yaw: i16) {
    let o = fm_mut(w, h);
    o.actor.world_pos = pos;
    o.actor.prev_pos = pos;
    o.actor.shape_rot.y = yaw;
    o.actor.world_rot.y = yaw;
    o.actor.velocity.y = 0.0;
    o.action = Action::Stand;
    // Its animation on its last frame: SkelAnime_Update is true at once.
    o.skel.cur_frame = o.skel.end_frame;
}

/// The frames until it's in `action` (fails after `max`).
#[track_caller]
fn until(w: &mut PlayState, h: ActorHandle, action: Action, max: usize) -> usize {
    for n in 0..max {
        if fm(w, h).action == action {
            return n;
        }
        idle(w, 1);
    }
    panic!("{} after {max} frames, not {}", fm(w, h).action.decomp_name(), action.decomp_name());
}

/// A hit as the collision check leaves it: the flag, what hit, the damage, the reaction.
fn hit(w: &mut PlayState, h: ActorHandle, dmg_flags: u32, damage: u8, reaction: u8) {
    let player = w.player;
    let elem = ElemRef { col: ColliderRef { actor: player.unwrap(), id: 0 }, elem: 0 };
    let o = fm_mut(w, h);
    o.collider.base.ac_flags |= AC_HIT;
    o.collider.base.ac = player;
    o.collider.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: 0, damage }, ac_dmg_info: Default::default(), elem_material: 0 });
    o.actor.col_chk_info.damage = damage;
    o.actor.col_chk_info.damage_reaction = reaction;
}

/// The three apart (`EnFloormas_Die` on the big one, standing in the middle of the floor): the
/// big one, its child and its parent, the frame they split.
fn split(w: &mut PlayState, h: ActorHandle) -> [ActorHandle; 3] {
    let (child, parent) = (fm(w, h).actor.child.unwrap(), fm(w, h).actor.parent.unwrap());
    standing(w, h, MIDDLE, 0);
    hit(w, h, 0, 4, en_floormas::DMG_REACT_NONE);
    until(w, h, Action::Split, 100);
    [h, child, parent]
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

fn drawn(w: &PlayState, h: ActorHandle) -> DrawOut {
    let mut out = DrawOut::default();
    let o = fm(w, h);
    // Put aside (Actor_DrawAll), nothing draws it but the Lens.
    if o.has_draw() && (!w.is_lens_actor(&o.actor) || w.actors.lens_active) {
        o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    out
}

#[test]
fn a_floormaster_is_three_linked_in_a_ring() {
    let Some(a) = assets() else { return };
    let (w, h) = room_18(&a);
    assert_eq!(all(&w).len(), 3);
    let o = fm(&w, h);
    // EnFloormas_Init: 4 health, mass 150, NAVI_ENEMY 0x31, the root at -1600, gravity -1.
    assert_eq!((o.actor.home_pos.x, o.actor.home_pos.z), (HOME.x, HOME.z));
    assert_eq!((o.actor.col_chk_info.health, o.actor.col_chk_info.mass, o.actor.navi_enemy_id), (4, 150, 0x31));
    assert_eq!((o.z_offset, o.actor.gravity, o.drawn), (-1600, -1.0, true));
    // Its parent's child and its child's parent are it; the other two each other's.
    let (parent, child) = (o.actor.parent.unwrap(), o.actor.child.unwrap());
    let (p, c) = (fm(&w, parent), fm(&w, child));
    assert_eq!((p.actor.child, p.actor.parent), (Some(h), Some(child)));
    assert_eq!((c.actor.parent, c.actor.child), (Some(h), Some(parent)));
    for s in [p, c] {
        assert_eq!((s.actor.params, s.action, s.drawn), (SPAWN_SMALL, Action::SmallWait, false));
        assert_eq!(s.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    }
    // The hand and its finger more, in the opaque list.
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (2, 0));
    assert!(out.opa.iter().all(|c| c.params.fog.is_none()));
}

#[test]
fn it_walks_runs_at_link_and_rises() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    // Facing Link, 290 off: EnFloormas_SetupBigWalk (1.5), then the run (5) at once: within 320 and
    // 90 degrees; not 280 yet.
    let yaw = eng_math::vec3f_yaw(LINK + Vec3::Z * 290.0, LINK);
    standing(&mut w, h, LINK + Vec3::Z * 290.0, yaw);
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.actor.speed_xz, o.skel.play_speed), (Action::BigWalk, 1.5, 1.5));
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.actor.speed_xz, o.skel.play_speed), (Action::Run, 5.0, 3.0));
    // Within 280, facing him: EnFloormas_SetupHover, hard, no gravity, its attack's sound, dust.
    let from = sfx_len(&w);
    let n = until(&mut w, h, Action::Hover, 10);
    assert!(n <= 3, "{n} frames");
    let o = fm(&w, h);
    assert!(sfx_since(&w, from, en_floormas::NA_SE_EN_FLOORMASTER_ATTACK));
    assert_eq!((o.actor.speed_xz, o.actor.gravity, o.collider.base.col_type), (0.0, 0.0, COL_MATERIAL_HARD));
    assert_ne!(o.collider.base.ac_flags & AC_HARD, 0);
    assert!(effects(&w, EFFECT_SS_DUST) > 0);
    // EnFloormas_Hover: 10 up a frame, 0x140 of pitch, the root 100 along.
    let (y, x, z) = (o.actor.world_pos.y, o.actor.shape_rot.x, o.z_offset);
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.actor.world_pos.y, o.actor.shape_rot.x, o.z_offset), (y + 10.0, x + 0x140, z + 100));
    // Green fog while it's hard.
    assert!(drawn(&w, h).opa.iter().all(|c| c.params.fog.is_some()));
}

#[test]
fn it_turns_to_a_link_behind_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    // Link 240 behind it: the walk's next frame, EnFloormas_SetupTurn: 0x8000 is -32768, not over
    // 0, so the turn backwards, 15 steps of -32768 / 15 = -2184.
    standing(&mut w, h, MIDDLE, 0);
    let yaw = {
        let o = fm(&w, h);
        eng_math::vec3f_yaw(o.actor.world_pos, link(&w).actor.world_pos)
    };
    fm_mut(&mut w, h).actor.shape_rot.y = yaw.wrapping_add(i16::MIN);
    idle(&mut w, 2);
    let o = fm(&w, h);
    assert_eq!(o.action, Action::Turn);
    assert_eq!(o.actor.speed_xz, 0.0);
    assert!((o.action_target.unsigned_abs() as i32 - 2184).abs() <= 1, "{}", o.action_target);
    assert_eq!(o.skel.play_speed.signum() as i16, o.action_target.signum());
    // Over, it stands facing him.
    until(&mut w, h, Action::Stand, 60);
    let o = fm(&w, h);
    let off = (o.actor.yaw_towards_player.wrapping_sub(o.actor.shape_rot.y) as i32).abs();
    assert!(off < 0x2000, "{off:#x} off him");
}

#[test]
fn its_charge_slides_and_ends_in_a_landing() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    // From the end of the hover, 15 over the floor, at the wall opposite Link: EnFloormas_SetupCharge.
    standing(&mut w, h, MIDDLE + Vec3::Y * 15.0, 0);
    {
        let o = fm_mut(&mut w, h);
        o.action = Action::Hover;
        o.actor.gravity = 0.0;
        o.collider.base.col_type = COL_MATERIAL_HARD;
        o.collider.base.ac_flags |= AC_HARD;
        o.action_target = 0x28;
    }
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.action_timer, o.actor.speed_xz, o.actor.gravity), (Action::Charge, 25, 0.5, -0.15));
    // Its speed by its square's third a frame: 0.5 + 0.0833.
    idle(&mut w, 1);
    assert!((fm(&w, h).actor.speed_xz - (0.5 + 0.25 / 3.0)).abs() < 1e-5);
    // A blow on it while it's hard: nothing.
    hit(&mut w, h, 0, 4, en_floormas::DMG_REACT_NONE);
    let from = sfx_len(&w);
    idle(&mut w, 1);
    assert_eq!((fm(&w, h).action, fm(&w, h).actor.col_chk_info.health), (Action::Charge, 4));
    // By 25 frames (or a wall) EnFloormas_SetupLand; sliding by then.
    until(&mut w, h, Action::Land, 25);
    assert_eq!(fm(&w, h).actor.gravity, -1.0);
    assert!(sfx_since(&w, from, en_floormas::NA_SE_EN_FLOORMASTER_SLIDING - SFX_FLAG));
    // On the ground it's soft again; stood up, it walks.
    until(&mut w, h, Action::Stand, 120);
    let o = fm(&w, h);
    assert_eq!((o.collider.base.col_type, o.collider.base.ac_flags & AC_HARD, o.small_action_timer), (COL_MATERIAL_HIT0, 0, 50));
}

#[test]
fn hitting_link_throws_it_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    // The collision's AT_HIT on a charge at 12: -0.5 of it is -6, under -5 as it is; 5 up;
    // EnFloormas_SetupLand's 30 frames.
    standing(&mut w, h, MIDDLE + Vec3::Y * 10.0, 0);
    {
        let o = fm_mut(&mut w, h);
        o.action = Action::Charge;
        o.action_timer = 20;
        o.actor.speed_xz = 12.0;
        o.collider.base.at_flags |= AT_HIT;
    }
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.actor.speed_xz, o.action_timer), (Action::Land, -6.0, 30));
    // 5 less the gravity of 1.
    assert_eq!(o.actor.velocity.y, 4.0);
}

#[test]
fn blows_knock_it_back_and_nuts_stun_it() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    standing(&mut w, h, MIDDLE, 0);
    // The Master Sword (2): EnFloormas_SetupTakeDamage, away from Link, 5 (less 0.2) and 5.5 up
    // (less 1).
    hit(&mut w, h, 0, 2, en_floormas::DMG_REACT_NONE);
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.actor.col_chk_info.health, o.actor.speed_xz, o.actor.velocity.y), (Action::TakeDamage, 2, 4.8, 4.5));
    assert_eq!(o.actor.world_rot.y, eng_math::vec3f_yaw(MIDDLE, link(&w).actor.world_pos).wrapping_add(i16::MIN));
    until(&mut w, h, Action::Recover, 60);
    until(&mut w, h, Action::Stand, 60);
    // A Deku Nut: EnFloormas_SetupFreeze, 80 frames, blue.
    hit(&mut w, h, 0, 0, en_floormas::DMG_REACT_STUN);
    idle(&mut w, 1);
    let o = fm(&w, h);
    assert_eq!((o.action, o.action_timer, o.actor.col_chk_info.health), (Action::Freeze, 79, 2));
    assert_eq!(o.actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_BLUE);
    assert_eq!(until(&mut w, h, Action::Stand, 100), 79);
    // Fire: its ring, 0.01 × 4000 = 40 across.
    hit(&mut w, h, 0, 1, en_floormas::DMG_REACT_FIRE);
    idle(&mut w, 1);
    assert_eq!(effects(&w, EFFECT_SS_FCIRCLE), 1);
    assert_eq!(fm(&w, h).action, Action::TakeDamage);
}

#[test]
fn killed_it_comes_apart_into_three() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    let from = sfx_len(&w);
    let three = split(&mut w, h);
    assert!(sfx_since(&w, from, en_floormas::NA_SE_EN_FLOORMASTER_SPLIT));
    // EnFloormas_SetupSplit on the child (its parent the big one: a third of a turn on from it), the
    // parent (its parent the child) and itself (its parent the parent).
    let y0 = fm(&w, h).actor.yaw_towards_player.wrapping_add(i16::MIN);
    let yaws = three.map(|h| fm(&w, h).actor.shape_rot.y);
    assert_eq!([yaws[1], yaws[2], yaws[0]], [y0.wrapping_add(0x5555), y0.wrapping_add(0xAAAAu16 as i16), y0.wrapping_sub(1)]);
    // 4 out (the big one's the rest of EnFloormas_TakeDamage after it: 0.2 less).
    assert_eq!(three.map(|h| fm(&w, h).actor.speed_xz), [3.8, 4.0, 4.0]);
    for h in three {
        let o = fm(&w, h);
        assert_eq!((o.action, o.actor.params, o.actor.scale), (Action::Split, SPAWN_SMALL, Vec3::splat(0.004)));
        assert_eq!((o.actor.col_chk_info.health, o.drawn), (2, true));
        // 25 × 0.6 and 40 × 0.6; not hookable.
        assert_eq!((o.collider.dim.radius, o.collider.dim.height, o.collider.info.ac_elem_flags & ACELEM_HOOKABLE), (15, 24, 0));
        assert_ne!(o.actor.flags & ACTOR_FLAG_UPDATE_CULLING_DISABLED, 0);
    }
    // Landed, up, and off: 50 frames of EnFloormas_SmallWalk at 5.
    until(&mut w, three[1], Action::SmallWalk, 120);
    let o = fm(&w, three[1]);
    assert_eq!((o.actor.speed_xz, o.skel.play_speed), (5.0, 4.5));
    assert_ne!(o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
}

#[test]
fn a_small_one_clings_to_link_and_drains_him() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    let three = split(&mut w, h);
    for &o in &three[1..] {
        fm_mut(&mut w, o).action = Action::SmallWait;
    }
    // Coming down on him (its jump past frame 20), touching: EnFloormas_JumpAtLink's grab.
    let me = three[0];
    let player = w.player;
    let at = link(&w).actor.world_pos;
    {
        let o = fm_mut(&mut w, me);
        o.action = Action::JumpAtLink;
        o.actor.world_pos = at + Vec3::new(0.0, 40.0, 5.0);
        o.actor.prev_pos = o.actor.world_pos;
        o.actor.y_dist_to_player = -40.0;
        o.actor.velocity.y = 0.0;
        o.actor.speed_xz = 0.0;
        o.actor.bg_check_flags = 0;
        o.skel.cur_frame = 30.0;
        o.collider.base.oc_flags1 |= OC1_HIT;
        o.collider.base.oc = player;
    }
    let health = w.save.health;
    let from = sfx_len(&w);
    idle(&mut w, 1);
    let o = fm(&w, me);
    assert_eq!(o.action, Action::GrabLink);
    assert_eq!((o.actor.shape_rot.x, o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (-0x4CE0, 0));
    assert_ne!(link(&w).state2 & STATE2_7, 0, "Link is held");
    // actionTarget 0x28, counted down to 0x27 the frame of the grab: 20 nineteen frames on, and the
    // bite the frame after: 8.
    idle(&mut w, 19);
    assert_eq!((fm(&w, me).action, fm(&w, me).action_target, w.save.health), (Action::GrabLink, 20, health));
    idle(&mut w, 1);
    assert_eq!(w.save.health, health - 8);
    assert!(sfx_since(&w, from, oot_game::audio::sfx::NA_SE_VO_LI_DAMAGE_S));
    // On his chest: 25 to 45 up (its own height over his feet), 3 behind its facing.
    let (o, p) = (fm(&w, me), link(&w).actor.world_pos);
    let up = o.actor.world_pos.y - p.y;
    assert!((25.0..=45.0).contains(&up), "{up} up");
    assert!((Vec3::new(o.actor.world_pos.x - p.x, 0.0, o.actor.world_pos.z - p.z).length() - 3.0).abs() < 0.1);
    // Let go (PLAYER_STATE2_7 gone) with the other two waiting: the merge's leader, they its
    // followers; thrown back at -3.
    w.actors.downcast_mut::<Player>(player.unwrap()).unwrap().state2 &= !STATE2_7;
    fm_mut(&mut w, me).action_target = 0x15;
    idle(&mut w, 1);
    assert_eq!(three.map(|h| fm(&w, h).actor.params), [MERGE_LEADER, MERGE_FOLLOWER, MERGE_FOLLOWER]);
    let o = fm(&w, me);
    assert_eq!((o.action, o.actor.shape_rot.x, o.actor.speed_xz), (Action::Land, 0, -3.0));
    // Landed it's still hard, and merges.
    until(&mut w, me, Action::Merge, 120);
    assert_eq!(fm(&w, me).collider.base.col_type, COL_MATERIAL_HARD);
}

#[test]
fn the_leader_grows_as_the_others_come_back() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    let [lead, near, far] = split(&mut w, h);
    until(&mut w, near, Action::Stand, 120);
    let lead_at = Vec3::new(-2000.0, FLOOR, -1800.0);
    // The leader landed, about to merge; one follower 70 from it, facing it; the other held.
    standing(&mut w, lead, lead_at, 0);
    {
        let o = fm_mut(&mut w, lead);
        o.actor.params = MERGE_LEADER;
        o.actor.speed_xz = 0.0;
        o.action = Action::Land;
        o.action_timer = 0;
        o.small_action_timer = 0;
        o.skel.end_frame = 60.0;
        o.skel.cur_frame = 60.0;
    }
    let near_at = lead_at + Vec3::new(0.0, 0.0, -70.0);
    standing(&mut w, near, near_at, 0);
    fm_mut(&mut w, near).actor.params = MERGE_FOLLOWER;
    fm_mut(&mut w, far).actor.params = MERGE_FOLLOWER;
    fm_mut(&mut w, far).action = Action::Freeze;
    fm_mut(&mut w, far).action_timer = 30000;
    idle(&mut w, 2);
    // EnFloormas_SetupMerge: 1500 frames. Two still out: it doesn't grow.
    let o = fm(&w, lead);
    assert_eq!((o.action, o.actor.scale.x), (Action::Merge, 0.004));
    assert!((1498..=1500).contains(&o.small_action_timer), "{}", o.small_action_timer);
    // The follower, within 80, jumps, and coming down inside it waits hidden.
    let from = sfx_len(&w);
    until(&mut w, near, Action::SmallFollowerJumpAtLeader, 10);
    until(&mut w, near, Action::SmallWait, 80);
    assert!(!fm(&w, near).drawn);
    // One out: to 0.007, 0.0005 a frame, and no more.
    idle(&mut w, 12);
    assert!(sfx_since(&w, from, en_floormas::NA_SE_EN_FLOORMASTER_EXPAND));
    let o = fm(&w, lead);
    assert_eq!((o.actor.scale.x, o.collider.dim.radius), (0.007, (25.0f32 * 100.0 * 0.007) as i16));
    // The other's 1500 frames up: it shrinks away (its flame each frame), and the leader grows to
    // 0.01, whole again.
    fm_mut(&mut w, lead).small_action_timer = 1;
    idle(&mut w, 1);
    assert_eq!(fm(&w, far).action, Action::SmallShrink);
    assert!(effects(&w, EFFECT_SS_DEAD_DB) > 0);
    until(&mut w, far, Action::SmallWait, 10);
    until(&mut w, lead, Action::Stand, 120);
    let o = fm(&w, lead);
    assert_eq!((o.actor.params, o.actor.scale.x, o.actor.col_chk_info.health), (0, 0.01, 4));
    assert_eq!((o.collider.base.col_type, o.collider.dim.radius, o.collider.dim.height), (COL_MATERIAL_HIT0, 25, 40));
    assert_ne!(o.collider.info.ac_elem_flags & ACELEM_HOOKABLE, 0);
}

#[test]
fn the_last_small_one_dead_all_are_gone() {
    let Some(a) = assets() else { return };
    let (mut w, h) = room_18(&a);
    let three = split(&mut w, h);
    until(&mut w, three[1], Action::Stand, 120);
    // The hookshot on a small one: 2 damage in place of the stun, NA_SE_EN_FLOORMASTER_SM_DEAD.
    let from = sfx_len(&w);
    standing(&mut w, three[1], MIDDLE, 0);
    hit(&mut w, three[1], DMG_HOOKSHOT, 0, en_floormas::DMG_REACT_STUN);
    idle(&mut w, 1);
    let o = fm(&w, three[1]);
    assert_eq!((o.action, o.actor.col_chk_info.health), (Action::TakeDamage, 0));
    assert!(sfx_since(&w, from, en_floormas::NA_SE_EN_FLOORMASTER_SM_DEAD));
    // Its fall over: EnFloormas_Die's drop and shrink, 0.004 by 0.0015: three frames, then hidden.
    until(&mut w, three[1], Action::SmallShrink, 100);
    assert_eq!(until(&mut w, three[1], Action::SmallWait, 10), 3);
    assert_eq!((all(&w).len(), fm(&w, three[1]).drawn), (3, false));
    // The other two shrinking: the first waits, the last takes all three with it.
    fm_mut(&mut w, three[2]).action = Action::SmallShrink;
    idle(&mut w, 3);
    assert_eq!(all(&w).len(), 3);
    fm_mut(&mut w, three[0]).action = Action::SmallShrink;
    idle(&mut w, 4);
    assert_eq!(all(&w).len(), 0);
}

#[test]
fn the_invisible_one_is_seen_through_the_lens_alone() {
    let Some(a) = assets() else { return };
    let (mut w, _) = room_18(&a);
    let h = w.actor_spawn(ACTOR_EN_FLOORMAS, MIDDLE, [0; 3], i16::MIN).unwrap();
    // SPAWN_INVISIBLE cleared from the params, its small ones invisible too.
    let o = fm(&w, h);
    assert_eq!(o.actor.params, 0);
    for s in [h, o.actor.parent.unwrap(), o.actor.child.unwrap()] {
        assert_ne!(fm(&w, s).actor.flags & ACTOR_FLAG_REACT_TO_LENS, 0);
    }
    // No lens: nothing (LENS_MODE_SHOW_ACTORS).
    assert_eq!(w.room_ctx.cur.lens_mode, 0);
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (0, 0));
    // Through it: EnFloormas_DrawHighlighted, in the translucent list.
    w.actors.lens_active = true;
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (0, 2));
}
