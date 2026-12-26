//! The Fire Temple's Flare Dancer against the C: the Dancer (`z_en_fd.c`), its core
//! (`z_en_fw.c`) and its flames (`z_en_fd_fire.c`), in the temple's room 3, adult Link on
//! `forest-medallion`. No fight is scripted: each case sets the Dancer's or its core's state and
//! runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_ATTACHED;
use oot_actors::en_bom::{ACTOR_EN_BOM, EnBom};
use oot_actors::en_fd::{self, ACTOR_EN_FD, Action, EnFd, FdEffectType, NA_BGM_MINI_BOSS};
use oot_actors::en_fd_fire::{self, EnFdFire};
use oot_actors::en_fw::{self, EnFw};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::audio::bgm::start_seq;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ROOM: i8 = 3;
/// The Dancer's place (on the block in the middle of the room), Link's by the wall, and one to stand
/// it on, on the floor round the block, 293 from Link and more than 200 from its own place.
const HOME: Vec3 = Vec3::new(-361.0, 80.0, -1300.0);
const LINK: Vec3 = Vec3::new(-361.0, 0.0, -960.0);
const FLOOR_SPOT: Vec3 = Vec3::new(-161.0, 0.0, -1180.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// `at` on the floor under it.
fn on_floor(w: &PlayState, at: Vec3) -> Vec3 {
    let (y, _) = w.col.entity_raycast_down(Vec3::new(at.x, 100.0, at.z));
    Vec3::new(at.x, y, at.z)
}

/// Link in room 3 at `LINK`, facing away from the Dancer; the Dancer, just come in.
fn room_3(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("forest-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(ROOM));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(LINK, 0);
    until(&mut w, 4, |w| !of::<EnFd>(w).is_empty());
    let h = of::<EnFd>(&w);
    assert_eq!(h.len(), 1);
    (w, h[0])
}

/// The Dancer on the floor in `action`, able to be hit: its spin or its run in hand for 60 frames.
fn standing(a: &Arc<GameAssets>, action: Action) -> (PlayState, ActorHandle) {
    let (mut w, h) = room_3(a);
    until(&mut w, 200, |w| fd(w, h).action == Action::JumpToGround);
    let at = on_floor(&w, FLOOR_SPOT);
    let d = fd_mut(&mut w, h);
    d.actor.world_pos = at;
    d.actor.velocity = Vec3::ZERO;
    d.actor.speed_xz = 0.0;
    d.action = action;
    d.spin_timer = 60;
    d.circles_to_complete = 2;
    d.run_radius = 220.0;
    d.attack_timer = 60;
    idle(&mut w, 1);
    (w, h)
}

/// The living actors of a type.
fn of<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some() && !gone(w, h)).collect()
}

#[track_caller]
fn fd(w: &PlayState, h: ActorHandle) -> &EnFd {
    w.actors.downcast::<EnFd>(h).unwrap()
}
#[track_caller]
fn fd_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnFd {
    w.actors.downcast_mut::<EnFd>(h).unwrap()
}
#[track_caller]
fn fw(w: &PlayState, h: ActorHandle) -> &EnFw {
    w.actors.downcast::<EnFw>(h).unwrap()
}
#[track_caller]
fn fw_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnFw {
    w.actors.downcast_mut::<EnFw>(h).unwrap()
}
#[track_caller]
fn fire(w: &PlayState, h: ActorHandle) -> &EnFdFire {
    w.actors.downcast::<EnFdFire>(h).unwrap()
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

/// Link's hit on a sphere as the collision check leaves it.
fn hit(w: &PlayState, dmg_flags: u32) -> Option<HitElem> {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: 0, damage: 0 }, ac_dmg_info: Default::default(), elem_material: 0 })
}
fn hit_dancer(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let e = hit(w, dmg_flags);
    let d = fd_mut(w, h);
    d.collider.base.ac_flags |= AC_HIT;
    d.collider.elements[0].info.ac_hit_elem = e;
}
fn hit_core(w: &mut PlayState, h: ActorHandle, dmg_flags: u32, damage: u8) {
    let e = hit(w, dmg_flags);
    let c = fw_mut(w, h);
    c.collider.base.ac_flags |= AC_HIT;
    c.collider.elements[0].info.ac_hit_elem = e;
    c.actor.col_chk_info.damage = damage;
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}
fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}

/// What an actor draws: the opaque and the translucent meshes.
fn drawn(w: &PlayState, a: &dyn ActorImpl) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}

/// The Dancer running with its core just out, by a bomb.
fn core_out(a: &Arc<GameAssets>) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, h) = standing(a, Action::Run);
    hit_dancer(&mut w, h, DMG_EXPLOSIVE);
    idle(&mut w, 1);
    let core = of::<EnFw>(&w);
    assert_eq!(core.len(), 1);
    (w, h, core[0])
}

/// The core on the ground and running (its bounces over).
fn core_running(a: &Arc<GameAssets>) -> (PlayState, ActorHandle, ActorHandle) {
    let (mut w, h, core) = core_out(a);
    until(&mut w, 200, |w| fw(w, core).action == en_fw::Action::Run && fw(w, core).skel.is(en_fw::END_RUN_CYCLE_ANIM));
    (w, h, core)
}

#[test]
fn room_3s_dancer_brings_its_music_and_grows() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in en_fd::bakes().iter().chain(&en_fw::bakes()).chain(&en_fd_fire::bakes()) {
        assert!(p.bake(&b.name).is_ok(), "{}", b.name);
    }
    let (mut w, h) = room_3(&a);
    until(&mut w, 3, |w| fd(w, h).action != Action::Reappear);
    let d = fd(&w, h);
    // EnFd_Init: 24 health, NAVI_ENEMY_FLARE_DANCER (0x22), gravity -1, 0.01; not to be locked on
    // to till it jumps.
    assert_eq!((d.actor.home_pos, d.actor.col_chk_info.health, d.actor.navi_enemy_id, d.actor.gravity, d.actor.scale.x), (HOME, 24, 0x22, -1.0, 0.01));
    assert_eq!(d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert!(d.run_dir.abs() == 1);
    // EnFd_Reappear on its first update: the placed params gone, growing, laughing; the mini boss's
    // music, once.
    assert_eq!((d.action, d.actor.params, d.fade_alpha), (Action::SpinAndGrow, 0, 255.0));
    assert!(sfx_since(&w, 0, en_fd::NA_SE_EN_FLAME_LAUGH));
    let (scale, yaw) = (d.actor.scale.y, d.actor.shape_rot.y);
    // EnFd_SpinAndGrow: an eighth of a turn a frame, its height by the animation's frame.
    idle(&mut w, 1);
    let d = fd(&w, h);
    assert_eq!(d.actor.shape_rot.y, yaw.wrapping_add(0x2000));
    assert!(d.actor.scale.y > scale && d.actor.scale.y < 0.01);
    // At the animation's end: up at 6, off at 8, whole, to be locked on to.
    until(&mut w, 200, |w| fd(w, h).action == Action::JumpToGround);
    let d = fd(&w, h);
    assert_eq!((d.actor.velocity.y, d.actor.speed_xz, d.actor.scale.y), (6.0, 8.0, 0.01));
    assert_ne!(d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    let music = start_seq(0, 0, NA_BGM_MINI_BOSS);
    assert_eq!(w.audio.log.as_ref().unwrap().seq_cmds.iter().filter(|&&(_, c)| c == music).count(), 1);
}

#[test]
fn it_throws_eight_flames_orange_or_blue_by_how_far_link_is() {
    let Some(a) = assets() else { return };
    for (off, blue) in [(200.0, false), (140.0, true)] {
        let (mut w, h) = standing(&a, Action::SpinAndSpawnFire);
        let at = fd(&w, h).actor.world_pos + Vec3::Z * off;
        w.place_player(at, 0);
        idle(&mut w, 1);
        fd_mut(&mut w, h).spin_timer = 32;
        let yaw = fd(&w, h).actor.shape_rot.y;
        // 31: only spinning, an eighth of a turn its way.
        idle(&mut w, 1);
        assert_eq!(of::<EnFdFire>(&w).len(), 0);
        let d = fd(&w, h);
        assert_eq!(d.actor.shape_rot.y, yaw.wrapping_add(d.run_dir.wrapping_mul(0x2000)));
        // 30: EnFd_SpawnChildFire(8, xzDistToPlayer > 160 ? 0 : 1), 45° apart from Link's way.
        let from = sfx_len(&w);
        idle(&mut w, 1);
        let mut fires = of::<EnFdFire>(&w);
        fires.sort_by_key(|&f| fire(&w, f).actor.params & 0x7FFF);
        assert_eq!(fires.len(), 8);
        let to_link = fd(&w, h).actor.yaw_towards_player;
        for (i, &f) in fires.iter().enumerate() {
            let f = fire(&w, f);
            assert_eq!(f.actor.params as u16, i as u16 | if blue { 0x8000 } else { 0 });
            assert_eq!(f.actor.world_rot.y, to_link.wrapping_add((i as i32 * 0x2000) as i16));
            assert_eq!(f.actor.parent, Some(h));
        }
        // From then on the attack's hiss (NA_SE_EN_FLAME_FIRE_ATTACK), not the roll's.
        idle(&mut w, 1);
        assert!(sfx_since(&w, from, en_fd::NA_SE_EN_FLAME_FIRE_ATTACK - 0x800));
    }
}

#[test]
fn an_orange_flame_lands_in_its_ring_and_waits() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::SpinAndSpawnFire);
    fd_mut(&mut w, h).spin_timer = 31;
    idle(&mut w, 1);
    let f = of::<EnFdFire>(&w)[0];
    // EnFdFire_Init: up at 12, out at 5, gravity -0.6, 3.0 big, its ring as far off as Link was.
    assert_eq!((fire(&w, f).scale, fire(&w, f).actor.gravity), (3.0, -0.6));
    let d = fd(&w, h).actor.world_pos;
    assert!((fire(&w, f).spawn_radius - d.distance(w.player().actor.world_pos)).abs() < 12.0);
    until(&mut w, 100, |w| fire(w, f).action != en_fd_fire::Action::Thrown);
    // Landed: still, 300 frames to live (EnFdFire_WaitToDie).
    let x = fire(&w, f);
    assert_eq!((x.action, x.death_timer, x.actor.speed_xz, x.actor.velocity), (en_fd_fire::Action::WaitToDie, 300, 0.0, Vec3::ZERO));
    let at = x.actor.world_pos;
    idle(&mut w, 10);
    assert_eq!((fire(&w, f).death_timer, fire(&w, f).actor.world_pos.x, fire(&w, f).actor.world_pos.z), (290, at.x, at.z));
    // Its time up: EnFdFire_Disappear, shrinking away; it hurts no one now.
    w.actors.downcast_mut::<EnFdFire>(f).unwrap().death_timer = 1;
    idle(&mut w, 1);
    assert_eq!(fire(&w, f).action, en_fd_fire::Action::Disappear);
    idle(&mut w, 1);
    // Math_SmoothStepToF(3, 0, 0.3, 0.1): 0.1 a frame; its shadow 20 × scale / 3.
    assert!((fire(&w, f).scale - 2.9).abs() < 1e-4 && (fire(&w, f).actor.shape_shadow_scale - 20.0 * 2.9 / 3.0).abs() < 1e-3);
    until(&mut w, 60, |w| gone(w, f));
}

#[test]
fn a_blue_flame_dances_at_link_and_a_bomb_puts_it_out() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::SpinAndSpawnFire);
    let at = fd(&w, h).actor.world_pos + Vec3::Z * 150.0;
    w.place_player(at, 0);
    idle(&mut w, 1);
    fd_mut(&mut w, h).spin_timer = 31;
    idle(&mut w, 1);
    // (Link out of its way.)
    let far = LINK;
    w.place_player(far, 0);
    let f = of::<EnFdFire>(&w)[0];
    until(&mut w, 100, |w| fire(w, f).action != en_fd_fire::Action::Thrown);
    let x = fire(&w, f);
    assert_eq!((x.action, x.death_timer), (en_fd_fire::Action::DanceTowardsPlayer, 200));
    // EnFdFire_DanceTowardsPlayer: off at 5 at once, and nearer him in 40 frames.
    let before = x.actor.world_pos.distance(far);
    idle(&mut w, 1);
    assert_eq!(fire(&w, f).actor.speed_xz, 5.0);
    idle(&mut w, 40);
    assert!(gone(&w, f) || fire(&w, f).actor.world_pos.distance(far) < before.max(140.0));
    // 0x0D840008: a bomb is in it, a slash of the Master Sword isn't, a spin is.
    let flags = en_fd_fire::CYLINDER_INIT.info.ac_dmg_info.dmg_flags;
    assert_eq!((flags & DMG_EXPLOSIVE != 0, flags & DMG_SLASH_MASTER != 0, flags & DMG_SPIN_MASTER != 0, flags & DMG_HAMMER != 0), (true, false, true, false));
    let f = of::<EnFdFire>(&w)[0];
    w.actors.downcast_mut::<EnFdFire>(f).unwrap().collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    assert_eq!(fire(&w, f).action, en_fd_fire::Action::Disappear);
    // The Dancer killed: every flame goes out.
    w.actors.actor_mut(h).unwrap().kill();
    idle(&mut w, 2);
    assert!(of::<EnFdFire>(&w).iter().all(|&f| fire(&w, f).action == en_fd_fire::Action::Disappear));
}

#[test]
fn a_real_bomb_knocks_its_core_out() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::Run);
    let at = fd(&w, h).actor.world_pos;
    let bomb = w.actor_spawn(ACTOR_EN_BOM, at, [0; 3], 0).unwrap();
    w.actors.downcast_mut::<EnBom>(bomb).unwrap().timer = 2;
    let from = sfx_len(&w);
    until(&mut w, 20, |w| fd(w, h).core_active);
    let d = fd(&w, h);
    // EnFd_ColliderCheck: 30 of invincibility, not to be locked on to, its health untouched; EnFd_Fade
    // the same frame.
    assert_eq!((d.invincibility_timer, d.actor.col_chk_info.health, d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (30, 24, 0));
    assert!(d.fade_alpha < 255.0);
    assert!(sfx_since(&w, from, en_fd::NA_SE_EN_FLAME_DAMAGE));
    // 24 % 8 is 0: 8 health for its core, a child at its body.
    let core = of::<EnFw>(&w);
    assert_eq!(core.len(), 1);
    assert_eq!((fw(&w, core[0]).actor.col_chk_info.health, fw(&w, core[0]).dancer()), (8, Some(h)));
    // Faded by 10 a frame at most (0.3 of the rest): EnFd_WaitForCore, and drawn no more.
    until(&mut w, 60, |w| fd(w, h).action == Action::WaitForCore);
    let d = fd(&w, h);
    assert_eq!((d.invincibility_timer, d.actor.speed_xz), (0, 0.0));
    assert!(!drawn(&w, d).1.iter().any(|m| m.contains("dancer")));
}

#[test]
fn the_hookshot_pulls_its_core_and_the_hammer_shakes_it_out() {
    let Some(a) = assets() else { return };
    // The hookshot's hold (ACTOR_FLAG_HOOKSHOT_ATTACHED, as ArmsHook_Shoot sets it): passed on to
    // the core (Actor_SwapHookshotAttachment), which then doesn't move.
    let (mut w, h) = standing(&a, Action::Run);
    fd_mut(&mut w, h).actor.col_chk_info.health = 20;
    fd_mut(&mut w, h).actor.flags |= ACTOR_FLAG_HOOKSHOT_ATTACHED;
    idle(&mut w, 1);
    let core = of::<EnFw>(&w)[0];
    assert_eq!(fd(&w, h).actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED, 0);
    assert_ne!(fw(&w, core).actor.flags & ACTOR_FLAG_HOOKSHOT_ATTACHED, 0);
    // 20 % 8.
    assert_eq!(fw(&w, core).actor.col_chk_info.health, 4);
    let at = fw(&w, core).actor.world_pos;
    idle(&mut w, 3);
    assert_eq!(fw(&w, core).actor.world_pos, at);

    // The hookshot's own hit (sphere 0's) does nothing.
    let (mut w, h) = standing(&a, Action::Run);
    hit_dancer(&mut w, h, DMG_HOOKSHOT);
    idle(&mut w, 1);
    assert!(!fd(&w, h).core_active);
    // EnFd_CheckHammer (actorCtx.unk_02): over 300 from Link, nothing; within, its core out. Not as
    // it lands from its jump.
    w.actors.unk_02 = 2;
    let at = fd(&w, h).actor.world_pos;
    w.place_player(Vec3::new(at.x, 0.0, -1600.0), 0);
    idle(&mut w, 1);
    assert!(!fd(&w, h).core_active);
    let at = fd(&w, h).actor.world_pos;
    w.place_player(on_floor(&w, at + Vec3::Z * 150.0), 0);
    idle(&mut w, 1);
    w.actors.unk_02 = 2;
    idle(&mut w, 1);
    assert!(fd(&w, h).core_active);
}

#[test]
fn it_burns_link_and_then_leaves_him_for_30_frames() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::Run);
    let d = fd_mut(&mut w, h);
    d.attack_timer = 0;
    d.collider.base.at_flags |= AT_HIT;
    let from = sfx_len(&w);
    idle(&mut w, 1);
    // attackTimer 30; Actor_SetPlayerKnockbackLargeNoDamage: his own burning's the collider's.
    assert_eq!(fd(&w, h).attack_timer, 30);
    assert!(sfx_since(&w, from, oot_game::audio::sfx::NA_SE_PL_BODY_HIT));
    // Counted down once a frame, no AT while it runs.
    fd_mut(&mut w, h).collider.base.at_flags &= !AT_HIT;
    idle(&mut w, 1);
    assert_eq!(fd(&w, h).attack_timer, 29);
    // sJntSphElementsInit: 12 spheres of 4 with fire.
    assert!(en_fd::JNT_SPH_ELEMENTS.iter().all(|e| (e.info.at_dmg_info.damage, e.info.at_dmg_info.hit_special_effect) == (4, HIT_SPECIAL_EFFECT_FIRE)));
}

#[test]
fn it_runs_round_its_place_as_wide_as_a_bomb_is_far() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::Run);
    // No threat it can see (attackTimer: Link's none): the radius to 200, by 0.3 of the rest.
    let r = fd(&w, h).run_radius;
    idle(&mut w, 1);
    let r2 = fd(&w, h).run_radius;
    assert!((r2 - (r + (200.0 - r) * 0.3)).abs() < 0.01, "{r} {r2}");
    // Its speed towards 8 by a tenth of the rest.
    let v = fd(&w, h).actor.speed_xz;
    idle(&mut w, 1);
    assert!((fd(&w, h).actor.speed_xz - (v + (8.0 - v) * 0.1)).abs() < 1e-3);
    // EnFd_FindBomb: a bomb before it: as wide as that is from its home.
    let d = fd(&w, h);
    let yaw = d.actor.shape_rot.y;
    let at = d.actor.world_pos + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * 60.0;
    let bomb = w.actor_spawn(ACTOR_EN_BOM, on_floor(&w, at), [0; 3], 0).unwrap();
    let r = fd(&w, h).run_radius;
    let far = w.actors.actor(bomb).unwrap().world_pos.distance(HOME);
    idle(&mut w, 1);
    let step = ((far - r) * 0.3).clamp(-100.0, 100.0);
    assert!((fd(&w, h).run_radius - (r + step)).abs() < 1.5, "{r} to {far}: {}", fd(&w, h).run_radius);
    // Its flames' trail: EnFd_SpawnDot's one a frame, eight frames each.
    idle(&mut w, 8);
    let d = fd(&w, h);
    let flames = d.effects.iter().filter(|e| e.type_ == FdEffectType::Flame).count();
    assert!((7..=8).contains(&flames), "{flames}");
    assert!(d.effects.iter().any(|e| e.type_ == FdEffectType::Dot));
    // Its circles and time run out: it leaps again (up at 6, its back to where it went).
    let d = fd_mut(&mut w, h);
    d.circles_to_complete = 0;
    d.spin_timer = 1;
    idle(&mut w, 1);
    assert_eq!((fd(&w, h).action, fd(&w, h).actor.velocity.y, fd(&w, h).actor.speed_xz), (Action::JumpToGround, 6.0, 0.0));
}

#[test]
fn the_core_bounces_runs_and_goes_back() {
    let Some(a) = assets() else { return };
    let (mut w, h, core) = core_out(&a);
    assert_eq!(fw(&w, core).action, en_fw::Action::Bounce);
    // EnFw_DoBounce(3, 8): bounceCnt 3 (up at 8), 2 (8 × 2/3), 1 (8 / 3), 0.
    let mut ups = Vec::new();
    for _ in 0..200 {
        let before = fw(&w, core).bounce_cnt;
        idle(&mut w, 1);
        let c = fw(&w, core);
        if c.bounce_cnt != before {
            ups.push((c.bounce_cnt, c.actor.velocity.y));
        }
        if c.action == en_fw::Action::Run {
            break;
        }
    }
    assert_eq!(ups, [(3, 8.0), (2, 8.0 * (2.0f32 / 3.0)), (1, 8.0 * (1.0f32 / 3.0)), (0, 0.0)]);
    // Rand_S16Offset(300, 150).
    assert!((300..450).contains(&fw(&w, core).return_to_parent_timer));
    until(&mut w, 10, |w| fw(w, core).skel.is(en_fw::END_RUN_CYCLE_ANIM));
    // Round the Dancer's place, 200 off, towards 6.
    idle(&mut w, 60);
    let c = fw(&w, core);
    assert!((200.0 - c.run_radius) < 0.9);
    assert!(c.actor.speed_xz > 3.0 || c.slide_timer != 0 || c.turn_around, "{}", c.actor.speed_xz);
    // Its time up: it turns to its place, leaps up at 14 and lands there; the Dancer's params
    // FLG_COREDONE: it's back (EnFd_Reappear) with its health.
    fw_mut(&mut w, core).return_to_parent_timer = 1;
    until(&mut w, 3, |w| fw(w, core).action == en_fw::Action::TurnToParentInitPos);
    let from = sfx_len(&w);
    until(&mut w, 60, |w| fw(w, core).action == en_fw::Action::JumpToParentInitPos);
    assert_eq!(fw(&w, core).actor.velocity.y, 14.0);
    assert_eq!(fd(&w, h).action, Action::WaitForCore);
    until(&mut w, 100, |w| gone(w, core));
    until(&mut w, 4, |w| fd(w, h).action == Action::SpinAndGrow);
    let d = fd(&w, h);
    assert_eq!((d.actor.world_pos, d.core_active, d.actor.col_chk_info.health, d.fade_alpha), (HOME, false, 24, 255.0));
    assert!(sfx_since(&w, from, en_fd::NA_SE_EN_FLAME_LAUGH));
}

#[test]
fn the_core_slides_and_turns_from_link() {
    let Some(a) = assets() else { return };
    let (mut w, _, core) = core_running(&a);
    idle(&mut w, 20);
    // Link 100 before it: EnFw_PlayerInRange (300, 40°): NA_SE_EN_FLAME_MAN_SURP and 8 frames of
    // sliding, the first of them now.
    let c = fw_mut(&mut w, core);
    (c.slide_timer, c.turn_around) = (0, false);
    let (at, yaw, dir) = (c.actor.world_pos, c.actor.shape_rot.y, c.run_direction);
    let link = on_floor(&w, at + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * 100.0);
    w.place_player(link, 0);
    let from = sfx_len(&w);
    until(&mut w, 3, |w| fw(w, core).slide_timer != 0);
    let c = fw(&w, core);
    assert_eq!((c.slide_timer, c.skel.play_speed), (7, 0.0));
    assert!(sfx_since(&w, from, en_fw::NA_SE_EN_FLAME_MAN_SURP));
    // EnFw_SpawnDust(.., 3, ..): four puffs a frame.
    assert!(c.effects.iter().filter(|e| e.type_ == 1).count() >= 4);
    // Then the other way round.
    idle(&mut w, 7);
    let c = fw(&w, core);
    assert_eq!((c.slide_timer, c.turn_around, c.run_direction), (0, true, -dir));
}

#[test]
fn a_blow_stops_the_core_and_its_death_sends_it_back() {
    let Some(a) = assets() else { return };
    let (mut w, h, core) = core_running(&a);
    let stop = |w: &mut PlayState| {
        until(w, 60, |w| fw(w, core).damage_timer == 0 && fw(w, core).actor.bg_check_flags & BGCHECKFLAG_GROUND != 0);
    };
    // The Master Sword's 2 (DamageTable_Get(0x10)): 8 to 6, up at 6, 20 frames.
    assert_eq!(en_fw::S_DAMAGE_TABLE_PRESET_16.table[9] & 0xF, 2);
    stop(&mut w);
    let from = sfx_len(&w);
    hit_core(&mut w, core, DMG_SLASH_MASTER, 2);
    idle(&mut w, 1);
    let c = fw(&w, core);
    assert_eq!((c.actor.col_chk_info.health, c.damage_timer, c.actor.velocity.y, c.actor.speed_xz), (6, 20, 6.0, 0.0));
    assert!(sfx_since(&w, from, en_fw::NA_SE_EN_FLAME_MAN_DAMAGE));
    // In the air it's red for as long; hit no more meanwhile.
    idle(&mut w, 1);
    assert_eq!(fw(&w, core).actor.color_filter_params & 0xC000, COLORFILTER_COLORFLAG_RED & 0xC000);
    // The hookshot's: it doesn't jump.
    stop(&mut w);
    hit_core(&mut w, core, DMG_HOOKSHOT, 2);
    idle(&mut w, 1);
    let c = fw(&w, core);
    assert!(c.last_dmg_hook && c.actor.velocity.y <= 0.0 && c.actor.col_chk_info.health == 4);
    // Its health gone with the Dancer's at 24: 8 off that, and it goes back to it.
    stop(&mut w);
    hit_core(&mut w, core, DMG_SLASH_MASTER, 4);
    idle(&mut w, 1);
    assert_eq!((fw(&w, core).actor.col_chk_info.health, fw(&w, core).explosion_timer, fd(&w, h).actor.col_chk_info.health), (0, 0, 16));
    until(&mut w, 120, |w| gone(w, core));
    until(&mut w, 4, |w| fd(w, h).action == Action::SpinAndGrow);
    assert_eq!(fd(&w, h).actor.col_chk_info.health, 16);
}

#[test]
fn the_last_blow_blows_the_core_up_and_clears_the_room() {
    let Some(a) = assets() else { return };
    let (mut w, h, core) = core_running(&a);
    until(&mut w, 60, |w| fw(w, core).actor.bg_check_flags & BGCHECKFLAG_GROUND != 0);
    until(&mut w, 60, |w| fd(w, h).action == Action::WaitForCore);
    fd_mut(&mut w, h).actor.col_chk_info.health = 8;
    hit_core(&mut w, core, DMG_SLASH_GIANT, 8);
    idle(&mut w, 1);
    // The Dancer's health 0: explosionTimer 6, less one the same frame, swelling and flashing.
    let c = fw(&w, core);
    assert_eq!((fd(&w, h).actor.col_chk_info.health, c.explosion_timer, c.damage_timer), (0, 5, 0));
    assert!(c.actor.scale.x > 0.01);
    assert!(!w.flags.get_clear(ROOM));
    // 6 + 5 + 4 + 3 + 2 frames of flashes (and one more frame each at most), then a bomb at its body.
    let n = until(&mut w, 60, |w| gone(w, core));
    assert!((18..=26).contains(&n), "{n}");
    assert_eq!(of::<EnBom>(&w).len(), 1);
    // FLG_COREDEAD: 30 frames, and the Dancer's gone; with it the last enemy (its flames were none).
    assert_eq!(w.actors.category(ACTORCAT_ENEMY).iter().filter(|&&e| !gone(&w, e)).count(), 1);
    let n = until(&mut w, 60, |w| gone(w, h));
    assert!((30..=32).contains(&n), "{n}");
    until(&mut w, 40, |w| w.flags.get_clear(ROOM));
}

#[test]
fn the_dancer_its_core_and_its_flames_are_drawn() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing(&a, Action::SpinAndSpawnFire);
    fd_mut(&mut w, h).spin_timer = 40;
    idle(&mut w, 12);
    let d = fd(&w, h);
    let (opa, xlu) = drawn(&w, d);
    // All of it translucent: the dots, the flames at its feet (gDust8Tex to gDust1Tex by their
    // age), then itself, whole.
    assert!(opa.is_empty());
    assert!(xlu.iter().any(|m| m.contains(en_fd::BAKE_DOT)) && xlu.iter().any(|m| m.contains("En_Fw/dust")));
    let last = xlu.last().unwrap();
    assert!(last.contains(en_fd::BAKE) && !last.contains(en_fd::BAKE_CORELESS), "{last}");
    let f = fire(&w, of::<EnFdFire>(&w)[0]);
    assert!(drawn(&w, f).1[0].contains(en_fd_fire::BAKE));
    // EnFd_PostLimbDraw: corePos is limb 21's place, off the floor; the core comes out there. Its
    // body's without limbs 13 and 21 while it fades.
    let body = d.core_pos;
    assert!(body.y > d.actor.world_pos.y);
    hit_dancer(&mut w, h, DMG_EXPLOSIVE);
    idle(&mut w, 1);
    assert!(drawn(&w, fd(&w, h)).1.last().unwrap().contains(en_fd::BAKE_CORELESS));
    let c = fw(&w, of::<EnFw>(&w)[0]);
    assert_eq!(c.actor.home_pos, body);
    assert!(drawn(&w, c).0[0].contains(en_fw::BAKE));
    assert_eq!(fd(&w, h).actor.id, ACTOR_EN_FD);
}
