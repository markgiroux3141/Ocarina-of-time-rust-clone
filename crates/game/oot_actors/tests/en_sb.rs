//! The Water Temple's Shell Blade against the C (`z_en_sb.c`): under water in room 18 (its floor at
//! 0, 765 deep) and out of it in room 19 (780). No fight is scripted: each case spawns one or sets
//! its state, keeps Link where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_item00::{ACTOR_EN_ITEM00, ITEM00_ARROWS_SMALL};
use oot_actors::en_part::{ACTOR_EN_PART, EnPart};
use oot_actors::en_sb::{self, Action, Behavior, EnSb, S_DAMAGE_TABLE};
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_IT_SHIELD_REFLECT_SW};
use oot_game::collision_check::*;
use oot_game::effect::{EFFECT_SS_BUBBLE, EFFECT_SS_EN_FIRE};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ID: i16 = en_sb::ACTOR_EN_SB;
const ENTRANCE: &str = "ENTR_WATER_TEMPLE_0";
/// Under water, and out of it: the clam's place; Link goes along +z of it.
const WET: (i8, Vec3) = (18, Vec3::new(1440.0, 0.0, 60.0));
const DRY: (i8, Vec3) = (19, Vec3::new(1460.0, 780.0, 100.0));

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
/// The collectibles lying about, by their kind.
fn drops(w: &PlayState) -> Vec<i16> {
    w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|a| a.id == ACTOR_EN_ITEM00 && !a.killed).map(|a| a.params & 0xFF).collect()
}
#[track_caller]
fn sb(w: &PlayState, h: ActorHandle) -> &EnSb {
    w.actors.downcast::<EnSb>(h).unwrap()
}
#[track_caller]
fn sb_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnSb {
    w.actors.downcast_mut::<EnSb>(h).unwrap()
}
/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = sb(w, h);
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
    let b = sb_mut(w, h);
    b.collider.base.ac_flags |= AC_HIT;
    b.collider.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 1 << bit, hit_special_effect: 0, damage: entry & 0xF }, ac_dmg_info: Default::default(), elem_material: 0 });
    b.collider.info.ac_dmg_info.hit_pos = [at.x as i16, at.y as i16, at.z as i16];
    b.actor.col_chk_info.damage = entry & 0xF;
    b.actor.col_chk_info.damage_reaction = entry >> 4;
}


#[test]
fn room_18s_three_wait_shut() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in en_sb::bakes() {
        assert!(p.bake(&b.name).is_ok(), "{}", b.name);
    }
    let w = enter(&a, ENTRANCE, 18, Vec3::new(1300.0, 0.0, 400.0));
    let three = all(&w);
    assert_eq!(three.len(), 3);
    for h in three {
        // EnSb_Init: health 2, mass 0, NAVI_ENEMY_SHELL_BLADE, scale 0.006, gravity -0.35.
        let b = sb(&w, h);
        assert_eq!((b.actor.col_chk_info.health, b.actor.col_chk_info.mass, b.actor.navi_enemy_id), (2, 0, 0x27));
        assert_eq!((b.actor.scale, b.actor.gravity, b.actor.target_arrow_offset), (Vec3::splat(0.006), -0.35, 30.0));
        assert_eq!((b.action, b.behavior), (Action::WaitClosed, Behavior::WaitClosed));
        let (opa, xlu) = drawn(&w, h);
        assert!(opa.len() == 1 && opa[0].contains(en_sb::SKEL) && xlu.is_empty(), "{opa:?} {xlu:?}");
    }
}

#[test]
fn it_opens_only_for_link_from_40_to_160_off() {
    let Some(a) = assets() else { return };
    let (room, at) = WET;
    for (dist, opens) in [(170.0, false), (30.0, false), (100.0, true)] {
        let (mut w, h) = one(&a, room, at, at + Vec3::Z * 300.0, -1);
        let from = sfx_len(&w);
        hold(&mut w, 2, at + Vec3::Z * dist);
        assert_eq!((sb(&w, h).action == Action::Open, sfx_since(&w, from, en_sb::NA_SE_EN_SHELL_MOUTH)), (opens, opens), "{dist}");
    }
    // Opening or open, Link gone (over 160), it shuts.
    let (mut w, h) = one(&a, room, at, at + Vec3::Z * 100.0, -1);
    assert!(sb(&w, h).skel.is(en_sb::OPEN_ANIM));
    hold(&mut w, 2, at + Vec3::Z * 300.0);
    assert_eq!((sb(&w, h).action, sb(&w, h).behavior), (Action::WaitClosed, Behavior::WaitClosed));
    until(&mut w, 60, at + Vec3::Z * 100.0, |w| sb(w, h).action == Action::WaitOpen);
    assert!(sb(&w, h).timer == 15 && sb(&w, h).skel.is(en_sb::WAIT_OPEN_ANIM));
    hold(&mut w, 2, at + Vec3::Z * 300.0);
    assert_eq!(sb(&w, h).action, Action::WaitClosed);
    // @bug (game): if its 15 frames were over, it turns to leap all the same, shut.
    until(&mut w, 60, at + Vec3::Z * 100.0, |w| sb(w, h).action == Action::WaitOpen);
    sb_mut(&mut w, h).timer = 0;
    w.place_player(at + Vec3::Z * 300.0, 0);
    let b = sb_mut(&mut w, h);
    b.actor.xz_dist_to_player = 300.0;
    until(&mut w, 2, at + Vec3::Z * 300.0, |w| sb(w, h).action != Action::WaitOpen);
    assert_eq!((sb(&w, h).action, sb(&w, h).behavior), (Action::TurnAround, Behavior::WaitClosed));
}

#[test]
fn it_turns_its_back_and_leaps_four_times() {
    let Some(a) = assets() else { return };
    // Under water: 3 up, 5 along, bubbles, no thud. Out of it: 2 up, 6 along, gravity -2, its
    // animation still, a thud each time it comes down.
    for ((room, at), up, speed, gravity, wet) in [(WET, 3.0, 5.0, -0.35, true), (DRY, 2.0, 6.0, -2.0, false)] {
        let (mut w, h) = one(&a, room, at, at + Vec3::Z * 300.0, -1);
        let away = at - Vec3::Z * 100.0;
        sb_mut(&mut w, h).action = Action::TurnAround;
        sb_mut(&mut w, h).actor.shape_rot.y = 0;
        // attackYaw 0 (+z), Link behind it, so it leaps clear of him: 0x8000 round by 0x1F40 a frame:
        // five frames.
        assert_eq!(sb(&w, h).attack_yaw, 0);
        let from = sfx_len(&w);
        assert_eq!(until(&mut w, 10, away, |w| sb(w, h).action == Action::Lunge), 5, "wet {wet}");
        let b = sb(&w, h);
        assert_eq!((b.actor.velocity.y, b.actor.speed_xz, b.actor.gravity, b.bounces_left), (up, speed, gravity, 3));
        assert_eq!((b.actor.shape_rot.y, b.actor.world_rot.y), (i16::MIN, 0));
        assert_eq!(effects(&w, EFFECT_SS_BUBBLE) > 0, wet);
        assert!(sfx_since(&w, from, en_sb::NA_SE_EN_SHELL_MOUTH));
        let first = b.actor.world_pos;
        // Falling at 0.1 or more: 3 - 9 x 0.35 = -0.15; 2 - 2 x 2 (or landed): EnSb_Bounce.
        let frames = until(&mut w, 20, away, |w| sb(w, h).action == Action::Bounce);
        assert_eq!(frames, if wet { 9 } else { 2 });
        assert_eq!(sfx_since(&w, from, NA_SE_EN_DODO_M_GND), !wet);
        assert_eq!(sb(&w, h).skel.cur_frame, 1.0);
        for left in [2, 1, 0] {
            until(&mut w, 40, away, |w| sb(w, h).action == Action::Lunge);
            assert_eq!((sb(&w, h).bounces_left, sb(&w, h).actor.speed_xz), (left, speed));
            if !wet {
                assert_eq!(sb(&w, h).skel.cur_frame, 0.0);
            }
            until(&mut w, 40, away, |w| sb(w, h).action == Action::Bounce);
        }
        until(&mut w, 60, away, |w| sb(w, h).action == Action::WaitClosed);
        let b = sb(&w, h);
        assert!(b.actor.speed_xz == 0.0 && b.actor.world_pos.z > first.z + 60.0, "{} from {first}", b.actor.world_pos);
    }
}

#[test]
fn its_edge_cuts_link_and_throws_it_back() {
    let Some(a) = assets() else { return };
    for ((room, at), speed, wet) in [(WET, -5.0, true), (DRY, -6.0, false)] {
        let (mut w, h) = one(&a, room, at, at + Vec3::Z * 300.0, -1);
        let health = w.save.health;
        // The cylinder's 30 across, Link 20 off: 8 for him (HIT_SPECIAL_EFFECT_KNOCKBACK); it's shut
        // for 60 frames, thrown back (EnSb_SetupCooldown(1)).
        until(&mut w, 4, at + Vec3::Z * 20.0, |w| sb(w, h).action == Action::Cooldown);
        let b = sb(&w, h);
        assert_eq!((b.actor.speed_xz, b.behavior, b.timer), (speed, Behavior::WaitClosed, 60), "wet {wet}");
        hold(&mut w, 1, at + Vec3::Z * 300.0);
        assert_eq!(health - w.save.health, 8);
        // Down, its 60 frames over, it waits again.
        until(&mut w, 80, at + Vec3::Z * 300.0, |w| sb(w, h).action == Action::WaitClosed);
        assert_eq!((sb(&w, h).timer, sb(&w, h).actor.speed_xz), (0, 0.0));
    }
}

#[test]
fn only_its_muscle_can_be_hurt() {
    let Some(a) = assets() else { return };
    let (room, at) = WET;
    let link = at + Vec3::Z * 100.0;
    let (mut w, h) = one(&a, room, at, link, -1);
    // Open (EnSb_WaitOpen), facing Link: the Kokiri Sword's (bit 8: 1, 0xD) up it at 5 and at 35, or
    // from behind, clanks; at 20 it's hurt, shuts for 60 frames, and isn't thrown back.
    let open = |w: &mut PlayState| {
        until(w, 80, link, |w| sb(w, h).action == Action::WaitOpen);
        let b = sb_mut(w, h);
        b.actor.shape_rot.y = 0;
        b.timer = 15;
    };
    for (y, yaw, hurt) in [(5.0, 0, false), (35.0, 0, false), (20.0, 0x4000, false), (20.0, 0, true)] {
        open(&mut w);
        sb_mut(&mut w, h).actor.shape_rot.y = yaw;
        let (health, from) = (sb(&w, h).actor.col_chk_info.health, sfx_len(&w));
        hit(&mut w, h, 8, at + Vec3::Y * y);
        hold(&mut w, 1, link);
        let b = sb(&w, h);
        assert_eq!((health - b.actor.col_chk_info.health, b.action == Action::Cooldown), (hurt as u8, hurt), "{y} {yaw}");
        assert_eq!(sfx_since(&w, from, NA_SE_IT_SHIELD_REFLECT_SW), !hurt, "{y} {yaw}");
    }
    assert_eq!((sb(&w, h).timer, sb(&w, h).actor.speed_xz), (60, 0.0));
    // EnSb_IsVulnerable's frames of each animation.
    for (behavior, from, to) in [(Behavior::Open, 2.0, 5.0), (Behavior::WaitClosed, 0.0, 1.0), (Behavior::WaitOpen, 0.0, 19.0), (Behavior::Lunge, 0.0, 0.0), (Behavior::Bounce, 3.0, 5.0)] {
        let b = sb_mut(&mut w, h);
        b.behavior = behavior;
        for (frame, open) in [(from, true), (to, true), (to + 1.0, false), (from - 1.0, false)] {
            b.skel.cur_frame = frame;
            assert_eq!(b.is_vulnerable(), open, "{behavior:?} {frame}");
        }
    }
    // Nuts, the stick, the slingshot, the boomerang, ice and light magic, the shield: nothing.
    for bit in [0, 1, 2, 4, 18, 19, 20] {
        open(&mut w);
        let from = sfx_len(&w);
        hit(&mut w, h, bit, at + Vec3::Y * 20.0);
        hold(&mut w, 1, link);
        assert_eq!((sb(&w, h).actor.col_chk_info.health, sfx_since(&w, from, NA_SE_IT_SHIELD_REFLECT_SW)), (1, true), "bit {bit}");
    }
}

#[test]
fn it_breaks_into_its_shells() {
    let Some(a) = assets() else { return };
    // An arrow (bit 5: 2, 0xF) in its muscle; Din's Fire (17: 4, 2), shut; the wind arrow (14: 4,
    // 0xE), which drops small arrows. Its parts are of kind 4 under water, 1 out of it.
    for ((room, at), bit, kind) in [(WET, 5, 4), (DRY, 17, 1), (WET, 14, 4)] {
        let link = at + Vec3::Z * if bit == 17 { 200.0 } else { 100.0 };
        let (mut w, h) = one(&a, room, at, link, -1);
        if bit != 17 {
            until(&mut w, 80, link, |w| sb(w, h).action == Action::WaitOpen);
            sb_mut(&mut w, h).actor.shape_rot.y = 0;
        }
        let (from, items) = (sfx_len(&w), drops(&w).iter().filter(|&&d| d == ITEM00_ARROWS_SMALL).count());
        hit(&mut w, h, bit, at + Vec3::Y * 20.0);
        hold(&mut w, 1, link);
        let b = sb(&w, h);
        assert!(b.is_dead && b.actor.col_chk_info.health == 0 && sfx_since(&w, from, en_sb::NA_SE_EN_SHELL_DEAD), "bit {bit}");
        assert_eq!((b.hit_by_wind_arrow, b.fire), (bit == 14, if bit == 17 { 4 } else { 0 }));
        // The freeze flash over (5 frames), its limbs taken as it's drawn, and it's gone.
        until(&mut w, 15, link, |w| gone(w, h));
        let parts: Vec<_> = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<EnPart>(h)).map(|p| (p.actor.id, p.actor.params, p.display_list.unwrap().1)).collect();
        // Of limbs 1 to 6 (EnSb_PostLimbDraw), the 4th and the 6th have a list: its two shells.
        let mut lists: Vec<_> = parts.iter().map(|p| p.2).collect();
        lists.sort();
        assert_eq!(lists, en_sb::PART_DLISTS);
        assert!(parts.iter().all(|p| (p.0, p.1) == (ACTOR_EN_PART, kind)), "{parts:?}");
        let arrows = drops(&w).iter().filter(|&&d| d == ITEM00_ARROWS_SMALL).count();
        if bit == 14 {
            assert_eq!(arrows, items + 1);
        }
        hold(&mut w, 2, link);
        // @bug (game): burnt or not, no flames.
        assert_eq!(effects(&w, EFFECT_SS_EN_FIRE), 0);
    }
}
