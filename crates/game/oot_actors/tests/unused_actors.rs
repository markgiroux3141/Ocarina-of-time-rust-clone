//! The actors nothing places, against the C, each spawned with its object in Lon Lon Ranch: `En_Sda`'s
//! shadow, `En_Nwc`'s chicks, `En_Bird`, `En_Lightbox`, `En_Pu_box`, `Bg_Pushbox`, `Item_Inbox`,
//! `En_Arow_Trap`, `En_Vase`, and `En_OE2` and `En_Scene_Change`, which do nothing. (`En_Go` and
//! `En_Clear_Tag` have files of their own.)
//!
//! Expected values are worked out from the C in the comments.

mod common;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_bird::{self, EnBird};
use oot_actors::en_lightbox::EnLightbox;
use oot_actors::en_nwc::EnNwc;
use oot_actors::en_pu_box::EnPubox;
use oot_actors::en_sda::{self, shadow_texture};
use oot_actors::player::BODYPART_MAX;
use oot_actors::{bg_pushbox, en_arow_trap, en_lightbox, en_nwc, en_oe2, en_pu_box, en_scene_change, en_vase, item_inbox};
use oot_game::actor_ctx::ActorHandle;
use oot_game::play::{PlayState, scripted_input};
use oot_game::save::SaveContext;
use oot_game::sys_matrix::MtxF;

const LINK: Vec3 = Vec3::new(0.0, 0.0, -1300.0);
/// In front of Link, clear of him.
const SPOT: Vec3 = Vec3::new(0.0, 0.0, -1000.0);

fn ranch() -> Option<PlayState> {
    let assets = oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables");
    let e = assets.scenes.entrance_index("ENTR_LON_LON_RANCH_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("spirit-medallion").unwrap();
    let mut w = oot_actors::play_entrance(assets, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.place_player(LINK, 0);
    idle(&mut w, 40);
    Some(w)
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// `Actor_Spawn` at `pos`, its object in first.
fn spawn(w: &mut PlayState, id: i16, params: i16, pos: Vec3) -> ActorHandle {
    let object = w.assets.as_ref().unwrap().actors.get(id).and_then(|a| a.init.as_ref()).expect("a profile").object_id;
    if w.object_ctx.get_index(object).is_none() {
        w.object_ctx.spawn(object);
        idle(w, 2);
    }
    w.actor_spawn(id, pos, [0, 0, 0], params).expect("Actor_Spawn")
}

fn get<T: oot_game::actor_ctx::ActorImpl>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect(std::any::type_name::<T>())
}

#[test]
fn the_dynamic_shadow_s_discs() {
    // Every part of him at one point, 1 up less the 16 the C adds: (0, 0, 0) stays put under
    // Matrix_RotateX(0.7), so every disc is at the texture's centre, column 32, row 0 (`(s16)y << 6`).
    // The hat's end and the head aren't: 3 up, 16 + 3 -> 19 * cos 0.7 = 14.53, row 14.
    let pos = Vec3::new(0.0, 16.0, 0.0);
    let parts = [Vec3::ZERO; BODYPART_MAX];
    let tex = shadow_texture(&parts, None, pos);
    // D_80AFA108's lower half (rows 6 to 11 of it at rows 0 to 5): 6, 6, 5, 5, 4, 2 each side.
    let row = |r: usize| (tex[r * 64..(r + 1) * 64].iter().filter(|&&t| t == 255).count(), tex[r * 64..(r + 1) * 64].iter().position(|&t| t != 0));
    assert_eq!(row(0), (12, Some(26)));
    // The head's kind 2 disc, 2 across at its first row, starts six rows above its middle.
    let head = shadow_texture(&parts, None, Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(head[(12 + 6) * 64 + 32], 255);
    // Only 0 and 255 in it; the shield adds its 22 points.
    assert!(tex.iter().all(|&t| t == 0 || t == 255));
    let shield = MtxF::from_mat4(Mat4::from_translation(Vec3::new(20.0, 10.0, 0.0)));
    let lit = |t: &[u8]| t.iter().filter(|&&t| t != 0).count();
    let with = shadow_texture(&parts, Some(&shield), Vec3::ZERO);
    assert!(lit(&with[..]) > lit(&head[..]));
    // Its middle point, at (20, 10 + 16, 0): column 52, row (s16)(26 * cos 0.7) = 19.
    assert_eq!((with[19 * 64 + 52], head[19 * 64 + 52]), (255, 0));
}

#[test]
fn the_dynamic_shadow_puts_link_s_own_out() {
    let Some(mut w) = ranch() else { return };
    let link = w.player.unwrap();
    assert_eq!(w.actors.actor(link).unwrap().shape_shadow_alpha, 255);
    let h = spawn(&mut w, en_sda::ACTOR_EN_SDA, 0, SPOT);
    idle(&mut w, 1);
    assert_eq!(w.actors.actor(link).unwrap().shape_shadow_alpha, 0);
    assert_eq!(w.actors.actor(h).unwrap().world_pos, w.actors.actor(link).unwrap().world_pos);
    // Gone, it doesn't come back.
    w.actors.actor_mut(h).unwrap().kill();
    idle(&mut w, 5);
    assert_eq!(w.actors.actor(link).unwrap().shape_shadow_alpha, 0);
    // With params 1 and no parent it does nothing (the C crashes).
    let h = spawn(&mut w, en_sda::ACTOR_EN_SDA, 1, SPOT);
    idle(&mut w, 2);
    assert_eq!(w.actors.actor(h).unwrap().world_pos, SPOT);
}

#[test]
fn the_chicks_fall_through_the_floor() {
    let Some(mut w) = ranch() else { return };
    let h = spawn(&mut w, en_nwc::ACTOR_EN_NWC, 0, SPOT);
    for c in &get::<EnNwc>(&w, h).chicks {
        assert_eq!(c.pos.y, SPOT.y + 20.0);
        assert!((c.pos.x - SPOT.x).abs() <= 50.0 && (c.pos.z - SPOT.z).abs() <= 50.0);
    }
    // 0.1 faster a frame: 0.1 * (1 + .. + 10) = 5.5 down in ten.
    idle(&mut w, 10);
    assert!((get::<EnNwc>(&w, h).chicks[0].pos.y - (SPOT.y + 14.5)).abs() < 0.01);
    // 110 frames on at their 10 a frame, under the ranch.
    idle(&mut w, 110);
    let n = get::<EnNwc>(&w, h);
    assert!(n.chicks.iter().all(|c| c.vel_y == -10.0 && c.pos.y < SPOT.y - 400.0));
}

#[test]
fn the_bird_wanders_about_its_home() {
    let Some(mut w) = ranch() else { return };
    let h = spawn(&mut w, en_bird::ACTOR_EN_BIRD, 0, SPOT);
    let b = get::<EnBird>(&w, h);
    // Rand_S16Offset(5, 35).
    assert_eq!(b.action, en_bird::Action::Idle);
    assert!((5..40).contains(&b.timer), "{}", b.timer);
    let mut moved = false;
    for _ in 0..300 {
        idle(&mut w, 1);
        let b = get::<EnBird>(&w, h);
        moved |= b.action == en_bird::Action::Move;
        // The C never moves it by its speed (no Actor_MoveXZGravity): it turns where it is.
        assert_eq!((b.actor.world_pos, b.actor.home_pos), (SPOT, SPOT));
        assert!(b.actor.speed_xz <= 1.5);
    }
    assert!(moved);
}

#[test]
fn the_boxes_stand_and_slide() {
    let Some(mut w) = ranch() else { return };
    // The sizes.
    for (k, s) in [0.025, 0.05, 0.075, 0.1, 0.01].into_iter().enumerate() {
        let h = spawn(&mut w, en_lightbox::ACTOR_EN_LIGHTBOX, k as i16, SPOT + Vec3::Y * 1000.0);
        assert_eq!(w.actors.actor(h).unwrap().scale.x, s);
        w.actors.actor_mut(h).unwrap().kill();
    }
    idle(&mut w, 2);
    // The pushed one takes Link's push: 2 a frame, less 1 (Math_SmoothStepToF): 1, along his yaw.
    let h = spawn(&mut w, en_pu_box::ACTOR_EN_PU_BOX, 1, SPOT);
    idle(&mut w, 5);
    let bg = get::<EnPubox>(&w, h).bg;
    let from = w.actors.actor(h).unwrap().world_pos;
    w.col.dyna.func_8002DFA4(bg, 2.0, 0x4000);
    idle(&mut w, 1);
    let a = w.actors.actor(h).unwrap();
    assert_eq!(a.speed_xz, 1.0);
    assert!((a.world_pos.x - from.x - 1.5).abs() < 0.01, "{}", a.world_pos.x - from.x);
    // The one to throw stands on the floor and offers itself.
    let h = spawn(&mut w, en_lightbox::ACTOR_EN_LIGHTBOX, 0, SPOT + Vec3::new(200.0, 30.0, 0.0));
    idle(&mut w, 30);
    let l = get::<EnLightbox>(&w, h);
    assert!((l.actor.world_pos.y - l.actor.floor_height).abs() < 0.5 && !l.carried);
    // Bg_Pushbox crashes the game: here it's got no collision.
    let h = spawn(&mut w, bg_pushbox::ACTOR_BG_PUSHBOX, 0, SPOT);
    idle(&mut w, 3);
    assert!(w.actors.get(h).unwrap().dyna_bg_id().is_none());
}

#[test]
fn the_inbox_goes_with_its_treasure_flag() {
    let Some(mut w) = ranch() else { return };
    // Draw id 2, treasure flag 5.
    let h = spawn(&mut w, item_inbox::ACTOR_ITEM_INBOX, 5 << 8 | 2, SPOT);
    idle(&mut w, 2);
    assert!(w.actors.actor(h).is_some());
    w.flags.set_treasure(5);
    idle(&mut w, 2);
    assert!(w.actors.actor(h).is_none());
}

#[test]
fn the_arrow_trap_shoots_every_80_frames_with_link_near() {
    let Some(mut w) = ranch() else { return };
    let h = spawn(&mut w, en_arow_trap::ACTOR_EN_AROW_TRAP, 0, SPOT);
    idle(&mut w, 1);
    let timer = |w: &PlayState| get::<en_arow_trap::EnArowTrap>(w, h).attack_timer;
    let t = timer(&w);
    idle(&mut w, 10);
    assert_eq!(timer(&w), t - 10);
    // Beyond 400 it waits.
    w.place_player(SPOT + Vec3::new(0.0, 0.0, 500.0), 0);
    idle(&mut w, 1);
    let t = timer(&w);
    idle(&mut w, 10);
    assert_eq!(timer(&w), t);
    w.place_player(LINK, 0);
    w.actors.downcast_mut::<en_arow_trap::EnArowTrap>(h).unwrap().attack_timer = 1;
    idle(&mut w, 1);
    assert_eq!(timer(&w), en_arow_trap::ATTACK_TIME);
}

#[test]
fn the_rest_do_nothing() {
    let Some(mut w) = ranch() else { return };
    let all = [(en_vase::ACTOR_EN_VASE, 0.01), (en_oe2::ACTOR_EN_OE2, 0.01), (en_scene_change::ACTOR_EN_SCENE_CHANGE, 0.01)].map(|(id, s)| (spawn(&mut w, id, 0, SPOT), s));
    idle(&mut w, 20);
    for (h, scale) in all {
        let a = w.actors.actor(h).unwrap();
        assert_eq!((a.world_pos, a.scale.x), (SPOT, scale));
    }
}
