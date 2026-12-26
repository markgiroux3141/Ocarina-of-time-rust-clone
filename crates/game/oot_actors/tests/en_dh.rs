//! Dead Hand (`z_en_dh.c`) and its hands (`z_en_dha.c`) against the C, in the Shadow Temple's room 4
//! and the Bottom of the Well's, the room changed to directly. No fight is scripted: each case sets
//! a state or places Link and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use eng_math::sin_s;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_dh::{self, Action, BAKE_DIRT_WAVE, BAKE_OPA, BAKE_XLU, ENDH_DEATH, ENDH_HANDS_KILLED_4, ENDH_START_ATTACK_BOMB, ENDH_START_ATTACK_GRAB, ENDH_WAIT_UNDERGROUND, EnDh};
use oot_actors::en_dha::{self, EnDha};
use oot_actors::player::{Player, STATE2_7};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl};
use oot_game::collision_check::{AC_HIT, AT_HIT, AT_NONE, AT_ON, AT_TYPE_ENEMY};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// The Shadow Temple's room 4: Dead Hand's place (`ootx scene-info`), over 100 from every hand
/// (the nearest are 114 off).
const HOME: Vec3 = Vec3::new(-2424.0, -63.0, -413.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

/// Link in room 4 of `entrance`'s dungeon at `link`, the sounds logged, Dead Hand's init just run.
fn room_4(a: &Arc<GameAssets>, entrance: &str, adult: bool, link: Vec3) -> (PlayState, ActorHandle) {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, adult, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(if adult { "water-longshot" } else { "zora-sapphire" }).unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(4));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(link, 0);
    for _ in 0..20 {
        idle(&mut w, 1);
        if let Some(&h) = all::<EnDh>(&w).first() {
            return (w, h);
        }
    }
    panic!("no Dead Hand");
}

fn shadow(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    room_4(a, "ENTR_SHADOW_TEMPLE_0", true, HOME)
}

fn dh(w: &PlayState, h: ActorHandle) -> &EnDh {
    w.actors.downcast::<EnDh>(h).unwrap()
}
fn dh_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnDh {
    w.actors.downcast_mut::<EnDh>(h).unwrap()
}
fn dha(w: &PlayState, h: ActorHandle) -> &EnDha {
    w.actors.downcast::<EnDha>(h).unwrap()
}
fn dha_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnDha {
    w.actors.downcast_mut::<EnDha>(h).unwrap()
}
fn link(w: &PlayState) -> &Player {
    w.actors.downcast::<Player>(w.player.unwrap()).unwrap()
}

/// Up out of the ground (called by the hands' count) and walking.
fn walking(w: &mut PlayState, h: ActorHandle) {
    dh_mut(w, h).actor.params = ENDH_HANDS_KILLED_4;
    for _ in 0..60 {
        idle(w, 1);
        if dh(w, h).action == Action::Walk {
            return;
        }
    }
    panic!("not up");
}

/// Dead Hand `dist` south of Link (who's at `HOME`), facing him.
fn before_link(w: &mut PlayState, h: ActorHandle, dist: f32) {
    let p = link(w).actor.world_pos;
    let o = dh_mut(w, h);
    o.actor.world_pos = Vec3::new(p.x, HOME.y, p.z - dist);
    o.actor.prev_pos = o.actor.world_pos;
    o.actor.shape_rot.y = 0;
    o.actor.world_rot.y = 0;
}

/// A blow on the head as the collision check leaves it.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let o = dh_mut(w, h);
    o.collider_jnt_sph.base.ac_flags |= AC_HIT;
    o.actor.col_chk_info.damage = damage;
    o.actor.col_chk_info.damage_reaction = reaction;
}

fn hit_hand(w: &mut PlayState, h: ActorHandle, damage: u8) {
    let o = dha_mut(w, h);
    o.collider.base.ac_flags |= AC_HIT;
    o.actor.col_chk_info.damage = damage;
    o.actor.col_chk_info.damage_reaction = 0xF;
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}
fn sfx_since(w: &PlayState, from: usize, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().filter(|&&(_, s, _)| s == id).count()
}

/// The bakes `h` draws, solid then translucent.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<eng_gfx::MeshKey>, Vec<eng_gfx::MeshKey>) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let keys = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| c.mesh.clone()).collect::<Vec<_>>();
    (keys(&out.opa), keys(&out.xlu))
}
fn key(bake: &str) -> eng_gfx::MeshKey {
    eng_gfx::MeshKey::named(keys::bake(bake))
}

#[test]
fn it_waits_underground_among_its_hands() {
    let Some(a) = assets() else { return };
    // The placements: 6 hands in the Shadow Temple, 4 in the well; health 14 against an adult, 20
    // against a child.
    for (entrance, adult, at, hands, health) in
        [("ENTR_SHADOW_TEMPLE_0", true, HOME, 6, 14), ("ENTR_BOTTOM_OF_THE_WELL_0", false, Vec3::new(1281.0, -20.0, 211.0), 4, 20)]
    {
        let (mut w, h) = room_4(&a, entrance, adult, at);
        idle(&mut w, 2);
        let o = dh(&w, h);
        assert_eq!(o.actor.home_pos, at);
        assert_eq!((o.actor.col_chk_info.health, o.actor.params, o.action), (health, ENDH_WAIT_UNDERGROUND, Action::Wait));
        // EnDh_SetupWait: 150 down (yOffset -15000 at scale 0.01), Rand_CenteredFloat(600) off.
        assert_eq!(o.actor.shape_y_offset, -15000.0);
        let d = o.actor.world_pos - at;
        assert!(d.x.abs() <= 300.0 && d.z.abs() <= 300.0 && d.x != 0.0, "{d}");
        assert_eq!(o.actor.flags & (ACTOR_FLAG_REACT_TO_LENS | ACTOR_FLAG_ATTENTION_ENABLED), ACTOR_FLAG_REACT_TO_LENS);
        // Each hand found it (Actor_FindNearby), and stands straight up.
        let v = all::<EnDha>(&w);
        assert_eq!(v.len(), hands);
        for e in v {
            assert_eq!(dha(&w, e).actor.parent, Some(h));
            assert_eq!((dha(&w, e).limb_angle_x, dha(&w, e).unk_1cc), ([-0x4000, 0], 0));
        }
    }
}

#[test]
fn four_hands_down_bring_it_up_in_a_wave() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    dh_mut(&mut w, h).actor.params = -3;
    idle(&mut w, 2);
    assert_eq!(dh(&w, h).action_state, 0, "three aren't enough");
    let from = sfx_len(&w);
    dh_mut(&mut w, h).actor.params = ENDH_HANDS_KILLED_4;
    idle(&mut w, 1);
    // Frame 1: targetable, no longer the lens's; the phase 0x3A7, the wave 5 wide, sin × 55 high.
    let o = dh(&w, h);
    assert_eq!(o.actor.flags & (ACTOR_FLAG_REACT_TO_LENS | ACTOR_FLAG_ATTENTION_ENABLED), ACTOR_FLAG_ATTENTION_ENABLED);
    assert_eq!((o.action_state, o.draw_dirt_wave, o.dirt_wave_phase, o.dirt_wave_spread), (1, 1, 0x3A7, 5.0));
    assert_eq!(o.dirt_wave_height, sin_s(0x3A7) * 55.0);
    assert_eq!(sfx_since(&w, from, en_dh::NA_SE_EN_DEADHAND_HIDE), 1);
    // Player_SetAutoLockOnActor: Link turned to it.
    assert_eq!(link(&w).focus_actor, Some(h));
    assert_eq!(drawn(&w, h).1, [key(BAKE_DIRT_WAVE)]);
    // The phase passes 0x12C0 on frame 6 (6 × 935 = 5610): up 500 a frame from then, 0 on frame 35
    // (30 × 500); frame 36 finds it so (the wave over); frame 37 walks.
    idle(&mut w, 4);
    assert_eq!(dh(&w, h).actor.shape_y_offset, -15000.0);
    idle(&mut w, 1);
    assert_eq!(dh(&w, h).actor.shape_y_offset, -14500.0);
    idle(&mut w, 29);
    assert_eq!((dh(&w, h).actor.shape_y_offset, dh(&w, h).draw_dirt_wave), (0.0, 1));
    idle(&mut w, 1);
    assert_eq!((dh(&w, h).draw_dirt_wave, dh(&w, h).action), (0, Action::Wait));
    idle(&mut w, 1);
    let o = dh(&w, h);
    assert_eq!((o.action, o.timer), (Action::Walk, 300));
    assert_eq!(drawn(&w, h), (vec![key(BAKE_OPA)], vec![]));
}

#[test]
fn a_blast_brings_it_up_unlocked_on() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    dh_mut(&mut w, h).actor.params = ENDH_START_ATTACK_BOMB;
    idle(&mut w, 2);
    assert_eq!(dh(&w, h).action_state, 1);
    assert_ne!(link(&w).focus_actor, Some(h));
}

#[test]
fn it_bends_down_and_bites() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    walking(&mut w, h);
    before_link(&mut w, h, 80.0);
    let from = sfx_len(&w);
    let health = w.save.health;
    // Within 100, facing him: the neck down at once.
    idle(&mut w, 1);
    assert_eq!((dh(&w, h).action, dh(&w, h).action_state, dh(&w, h).actor.speed_xz), (Action::Attack, 0, 0.0));
    let mut bitten = false;
    for _ in 0..120 {
        idle(&mut w, 1);
        let o = dh(&w, h);
        if o.action_state == 2 {
            bitten = true;
            // Its head hurts for 8 from the bite's frame 4 (AT_HIT may be added since).
            let hurts = o.skel.cur_frame >= 4.0;
            assert_eq!(o.collider_jnt_sph.base.at_flags & !AT_HIT & (AT_ON | AT_TYPE_ENEMY) != 0, hurts, "at frame {}", o.skel.cur_frame);
            if hurts {
                assert_eq!(o.collider_jnt_sph.elements[0].info.at_dmg_info.damage, 8);
            }
        } else if bitten {
            break;
        }
    }
    assert!(bitten);
    assert_eq!(sfx_since(&w, from, en_dh::NA_SE_EN_DEADHAND_BITE), 1);
    // The head met him: 8, half a heart.
    assert_eq!(health - w.save.health, 8);
}

#[test]
fn unanswered_it_digs_in_and_waits_elsewhere() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    walking(&mut w, h);
    before_link(&mut w, h, 200.0);
    dh_mut(&mut w, h).timer = 1;
    idle(&mut w, 1);
    assert_eq!((dh(&w, h).action, dh(&w, h).actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (Action::Burrow, 0));
    idle(&mut w, 1);
    // The wave 8 wider a frame, its cylinder 0.6 of it ((s16)4.8), hurting for 4.
    let o = dh(&w, h);
    assert_eq!((o.dirt_wave_spread, o.collider1.dim.radius, o.collider1.info.at_dmg_info.damage), (8.0, 4, 4));
    assert_ne!(o.collider1.base.at_flags & AT_ON, 0);
    let before = o.actor.world_pos;
    for _ in 0..100 {
        idle(&mut w, 1);
        if dh(&w, h).action == Action::Wait {
            break;
        }
    }
    let o = dh(&w, h);
    assert_eq!((o.action, o.actor.params, o.actor.shape_y_offset, o.draw_dirt_wave), (Action::Wait, ENDH_WAIT_UNDERGROUND, -15000.0, 0));
    assert_eq!((o.collider1.dim.radius, o.collider1.base.at_flags), (35, AT_NONE));
    assert_ne!(o.actor.world_pos, before);
}

#[test]
fn a_blow_on_the_head_and_the_retreat() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    walking(&mut w, h);
    before_link(&mut w, h, 150.0);
    // Reaction 0 (an arrow, a bomb): nothing.
    hit(&mut w, h, 0, 0);
    idle(&mut w, 1);
    assert_eq!((dh(&w, h).action, dh(&w, h).actor.col_chk_info.health), (Action::Walk, 14));
    // A sword, 14 to 12: past none of 15, 9 and 3; back at 1, 0.15 slower a frame.
    hit(&mut w, h, 2, 0xF);
    idle(&mut w, 1);
    let o = dh(&w, h);
    assert_eq!((o.action, o.actor.col_chk_info.health, o.retreat), (Action::Damage, 12, 0));
    assert!((o.actor.speed_xz + 0.85).abs() < 1e-5, "{}", o.actor.speed_xz);
    // 10 to 8 passes 9: after the flinch it walks off, its back to him, for 70 frames.
    dh_mut(&mut w, h).actor.col_chk_info.health = 10;
    hit(&mut w, h, 2, 0xF);
    idle(&mut w, 1);
    assert_eq!((dh(&w, h).actor.col_chk_info.health, dh(&w, h).retreat), (8, 1));
    for _ in 0..60 {
        idle(&mut w, 1);
        if dh(&w, h).action == Action::Retreat {
            break;
        }
    }
    assert_eq!((dh(&w, h).action, dh(&w, h).timer), (Action::Retreat, 70));
    // Not hurt meanwhile.
    hit(&mut w, h, 2, 0xF);
    idle(&mut w, 68);
    let o = dh(&w, h);
    assert_eq!(o.actor.col_chk_info.health, 8);
    let away = o.actor.shape_rot.y.wrapping_sub(o.actor.yaw_towards_player) as i32;
    assert!(away.abs() > 0x7000, "{away:#x}");
    idle(&mut w, 2);
    assert_eq!((dh(&w, h).action, dh(&w, h).retreat), (Action::Burrow, 0));
}

#[test]
fn dead_it_fades_and_takes_its_hands() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    walking(&mut w, h);
    before_link(&mut w, h, 150.0);
    let from = sfx_len(&w);
    dh_mut(&mut w, h).actor.col_chk_info.health = 2;
    hit(&mut w, h, 2, 0xF);
    idle(&mut w, 1);
    let o = dh(&w, h);
    assert_eq!((o.action, o.actor.params, o.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (Action::Death, ENDH_DEATH, 0));
    assert_eq!(sfx_since(&w, from, en_dh::NA_SE_EN_DEADHAND_DEAD), 1);
    let mut fading = 0;
    for _ in 0..400 {
        idle(&mut w, 1);
        let Some(o) = w.actors.downcast::<EnDh>(h).filter(|o| !o.actor.killed) else { break };
        if o.alpha < 255 {
            fading += 1;
            assert_eq!(o.actor.category, ACTORCAT_PROP, "out of the room's enemies");
            assert_eq!(drawn(&w, h), (vec![], vec![key(BAKE_XLU)]));
        }
    }
    assert!(all::<EnDh>(&w).is_empty());
    // 255 down by 5 a frame: 51 frames, gone on the next.
    assert_eq!(fading, 51);
    assert!(all::<EnDha>(&w).is_empty());
}

/// Link `off` from the hand at (-2424, -63, -275), away from the others, and the hand.
fn by_a_hand(a: &Arc<GameAssets>, off: f32) -> (PlayState, ActorHandle, ActorHandle) {
    let base = Vec3::new(-2424.0, -63.0, -275.0);
    let (w, h) = room_4(a, "ENTR_SHADOW_TEMPLE_0", true, base + Vec3::Z * off);
    let e = all::<EnDha>(&w).into_iter().find(|&e| dha(&w, e).actor.world_pos.distance(base) < 1.0).expect("the hand");
    (w, h, e)
}

/// Until the hand has him.
fn grabbed(w: &mut PlayState, e: ActorHandle) {
    for _ in 0..40 {
        idle(w, 1);
        if dha(w, e).unk_1cc != 0 {
            return;
        }
    }
    panic!("not grabbed");
}

#[test]
fn a_hand_takes_him_and_calls_it() {
    let Some(a) = assets() else { return };
    let (mut w, h, e) = by_a_hand(&a, 50.0);
    let from = sfx_len(&w);
    grabbed(&mut w, e);
    // (play->grabPlayer)
    assert_ne!(link(&w).state2 & STATE2_7, 0);
    assert_eq!(dh(&w, h).actor.params, ENDH_START_ATTACK_GRAB);
    assert!(sfx_since(&w, from, en_dha::NA_SE_EN_DEADHAND_GRIP) >= 1);
    // Its palm at his head: an adult's 56 up, 5 behind.
    idle(&mut w, 2);
    let l = &link(&w).actor;
    let head = l.world_pos + Vec3::new(sin_s(l.shape_rot.y) * -5.0, 56.0, eng_math::cos_s(l.shape_rot.y) * -5.0);
    assert!(dha(&w, e).hand_pos[0].distance(head) < 20.0, "{} {head}", dha(&w, e).hand_pos[0]);
    // The buttons free him: 5 a press, past 100, so 21 presses; the hand draws back 15 frames.
    let press = PadState { button: BTN_A, ..Default::default() };
    let mut presses = 0;
    while link(&w).state2 & STATE2_7 != 0 {
        w.tick_with(scripted_input(PadState::default(), press));
        w.tick_with(scripted_input(press, PadState::default()));
        presses += 1;
        assert!(presses < 40);
    }
    assert_eq!(presses, 21);
    assert_eq!((dha(&w, e).action, dha(&w, e).unk_1cc), (en_dha::Action::TakeDamage, 0));
}

#[test]
fn cutting_the_hand_that_holds_him_does_not_free_him() {
    let Some(a) = assets() else { return };
    let (mut w, _, e) = by_a_hand(&a, 50.0);
    grabbed(&mut w, e);
    hit_hand(&mut w, e, 8);
    idle(&mut w, 3);
    // @bug (game): it lets go only of a Link whose parent it is.
    assert_eq!(dha(&w, e).action, en_dha::Action::Die);
    assert_ne!(link(&w).state2 & STATE2_7, 0);
}

#[test]
fn a_struck_hand_draws_back() {
    let Some(a) = assets() else { return };
    let (mut w, _) = shadow(&a);
    idle(&mut w, 2);
    let e = all::<EnDha>(&w)[0];
    hit_hand(&mut w, e, 2);
    idle(&mut w, 1);
    // unk_1C0 9 until it stands again; 15 frames, the first this one.
    let o = dha(&w, e);
    assert_eq!((o.action, o.actor.col_chk_info.health, o.unk_1c0, o.action_timer), (en_dha::Action::TakeDamage, 6, 9, 14));
    hit_hand(&mut w, e, 2);
    idle(&mut w, 13);
    assert_eq!((dha(&w, e).action, dha(&w, e).actor.col_chk_info.health), (en_dha::Action::TakeDamage, 6));
    dha_mut(&mut w, e).collider.base.ac_flags &= !AC_HIT;
    idle(&mut w, 1);
    assert_eq!((dha(&w, e).action, dha(&w, e).unk_1c0), (en_dha::Action::Wait, 0));
}

#[test]
fn cut_down_hands_sink_grow_again_and_count() {
    let Some(a) = assets() else { return };
    let (mut w, h) = shadow(&a);
    idle(&mut w, 2);
    let v = all::<EnDha>(&w);
    hit_hand(&mut w, v[0], 8);
    idle(&mut w, 1);
    // Already upright, it sinks from this frame: 1000 a frame, 12 of them; whole again at once.
    let o = dha(&w, v[0]);
    assert_eq!((o.action, o.actor.col_chk_info.health, o.actor.shape_y_offset), (en_dha::Action::Die, 8, -1000.0));
    assert_eq!(dh(&w, h).actor.params, -1);
    idle(&mut w, 11);
    assert_eq!((dha(&w, v[0]).actor.shape_y_offset, dha(&w, v[0]).action_timer), (-12000.0, 300));
    // 300 frames there, then 24 up at 500.
    idle(&mut w, 300);
    assert_eq!((dha(&w, v[0]).actor.shape_y_offset, dha(&w, v[0]).action_timer), (-12000.0, 0));
    idle(&mut w, 23);
    assert_eq!((dha(&w, v[0]).actor.shape_y_offset, dha(&w, v[0]).action), (-500.0, en_dha::Action::Die));
    idle(&mut w, 1);
    assert_eq!((dha(&w, v[0]).actor.shape_y_offset, dha(&w, v[0]).action), (0.0, en_dha::Action::Wait));
    // Three more: up comes Dead Hand.
    assert_eq!(dh(&w, h).action_state, 0);
    for &e in &v[1..4] {
        hit_hand(&mut w, e, 8);
    }
    idle(&mut w, 2);
    assert_eq!((dh(&w, h).actor.params, dh(&w, h).action_state), (ENDH_HANDS_KILLED_4, 1));
}

#[test]
fn a_hand_is_three_limbs_turned() {
    let Some(a) = assets() else { return };
    let (mut w, _, e) = by_a_hand(&a, 50.0);
    idle(&mut w, 3);
    let mut out = DrawOut::default();
    let o = dha(&w, e);
    o.draw(&o.render_state(), &w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    assert_eq!((out.opa.len(), out.xlu.len()), (1, 0));
    assert_eq!((out.opa[0].mesh.clone(), out.opa[0].bones.len()), (key(en_dha::BAKE), 3));
    // EnDha_PostLimbDraw: the drawn palm (1100 along the hand's limb) is handPos[0].
    let palm = (out.opa[0].transform * out.opa[0].bones[2]).transform_point3(Vec3::new(1100.0, 0.0, 0.0));
    assert!(palm.distance(o.hand_pos[0]) < 0.1, "{palm} {}", o.hand_pos[0]);
}
