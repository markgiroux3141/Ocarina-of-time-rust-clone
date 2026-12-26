//! The spinning scythes against the C (`z_bg_haka_sgami.c`): the Ice Cavern's (room 3), the Shadow
//! Temple's (room 6) and its invisible one (room 16).
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::bg_haka_sgami::{self, Action, BgHakaSgami, TRIS_ELEMENTS};
use oot_actors::player::{Player, STATE1_6, STATE1_29};
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ID: i16 = bg_haka_sgami::ACTOR_BG_HAKA_SGAMI;
/// The cavern's: its place, and Link clear of its blades.
const HERE: Vec3 = Vec3::new(293.0, 0.0, -384.0);
const CLEAR: Vec3 = Vec3::new(293.0, 0.0, -20.0);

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
#[track_caller]
fn sgami(w: &PlayState, h: ActorHandle) -> &BgHakaSgami {
    w.actors.downcast::<BgHakaSgami>(h).unwrap()
}
#[track_caller]
fn sgami_mut(w: &mut PlayState, h: ActorHandle) -> &mut BgHakaSgami {
    w.actors.downcast_mut::<BgHakaSgami>(h).unwrap()
}
/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = sgami(w, h);
    // Put aside (Actor_DrawAll), nothing draws it but the Lens.
    if w.is_lens_actor(&b.actor) && !w.actors.lens_active {
        return (vec![], vec![]);
    }
    b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}
fn placed(w: &PlayState) -> ActorHandle {
    let [h] = all(w)[..] else { panic!("{}", all(w).len()) };
    h
}
/// The edges its two trails have.
fn trail(w: &mut PlayState, h: ActorHandle) -> [u8; 2] {
    sgami(w, h).blure_effect_index.map(|i| w.effect_blure_mut(i).unwrap().num_elements)
}


#[test]
fn the_caverns_goes_round() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_ICE_CAVERN_0", 3, CLEAR);
    let h = placed(&w);
    // 0x0100: params 1, unk_151 0; its post 30 by 70; ATTENTION_RANGE_4; culled once it's going.
    let b = sgami(&w, h);
    assert_eq!((b.kind(), b.unk_151, b.action), (1, 0, Action::Spin));
    assert_eq!((b.scythe_center_collider.dim.radius, b.scythe_center_collider.dim.height, b.actor.target_mode), (30, 70, 4));
    assert_eq!(b.actor.flags & (ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_REACT_TO_LENS), 0);
    assert_eq!((b.actor.focus_pos.y, b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0), (40.0, true));
    let (opa, xlu) = drawn(&w, h);
    assert!(opa.len() == 1 && opa[0].contains(bg_haka_sgami::ICE_DL.1) && xlu.is_empty(), "{opa:?}");
    // ((s16)(512 sin(timer pi / 16)) + 0x400) >> 1 a frame, the timer from 32 down to 0.
    let from = sfx_len(&w);
    for _ in 0..40 {
        let (timer, rot) = (sgami(&w, h).timer, sgami(&w, h).actor.shape_rot.y);
        hold(&mut w, 1, CLEAR);
        let b = sgami(&w, h);
        let t = timer - 1;
        let turn = (((512.0 * (t as f32 * std::f32::consts::PI / 16.0).sin()) as i32 + 0x400) >> 1) as i16;
        assert!((b.actor.shape_rot.y.wrapping_sub(rot) - turn).abs() <= 1, "{timer}");
        assert_eq!(b.timer, if t == 0 { 32 } else { t });
    }
    assert!(sfx_since(&w, from, bg_haka_sgami::NA_SE_EV_ROLLCUTTER_MOTOR - SFX_FLAG));
    // Elements 2 and 3 its blade (turned with it), 0 and 1 the other, across its post.
    let b = sgami(&w, h);
    let yaw = b.actor.shape_rot.y as f32 * std::f32::consts::PI / 32768.0;
    for i in [2, 3] {
        for j in 0..3 {
            let v = Mat4::from_rotation_y(yaw).transform_vector3(TRIS_ELEMENTS[i].vtx[j]);
            let (near, over) = (b.scythe_collider.elements[i].dim.vtx[j], b.scythe_collider.elements[i - 2].dim.vtx[j]);
            assert!((near - (HERE + v)).length() < 0.5, "{near}");
            assert!((over - (HERE + Vec3::new(-v.x, v.y, -v.z))).length() < 0.5, "{over}");
        }
    }
    assert!(trail(&mut w, h).iter().all(|&n| n > 1));
}

#[test]
fn its_blades_cut_link_and_it_stands_while_he_talks() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_ICE_CAVERN_0", 3, CLEAR);
    let h = placed(&w);
    let health = w.save.health;
    // 200 out, the blades (30 to 305) sweep over him within half a turn: 4.
    let link = HERE + Vec3::X * 200.0;
    until(&mut w, 80, link, |w| w.save.health < health);
    assert_eq!(health - w.save.health, 4);
    // Talking (STATE1_6) or in a cutscene (STATE1_29) it stands.
    for state in [STATE1_6, STATE1_29] {
        let rot = sgami(&w, h).actor.shape_rot.y;
        let ph = w.player.unwrap();
        w.actors.downcast_mut::<Player>(ph).unwrap().state1 |= state;
        sgami_mut(&mut w, h).actor.shape_rot.y = rot;
        // (Its own update alone: Link's would drop the state.)
        let mut b = w.actors.take(h).unwrap();
        b.update(&mut w);
        w.actors.put_back(h, b);
        assert_eq!(sgami(&w, h).actor.shape_rot.y, rot);
        w.actors.downcast_mut::<Player>(ph).unwrap().state1 &= !state;
    }
}

#[test]
fn the_shadow_temples_and_the_one_only_the_lens_shows() {
    let Some(a) = assets() else { return };
    // Room 6, 0x0000: its post 80 by 130, nothing to lock on to; its blades elements 0 and 1.
    let mut w = enter(&a, "ENTR_SHADOW_TEMPLE_0", 6, Vec3::ZERO);
    let h = placed(&w);
    let link = sgami(&w, h).actor.world_pos + Vec3::Z * 600.0;
    hold(&mut w, 3, link);
    let b = sgami(&w, h);
    assert_eq!((b.kind(), b.unk_151, b.action, b.scythe_center_collider.dim.radius), (0, 0, Action::Spin, 80));
    assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    assert!(drawn(&w, h).0[0].contains(bg_haka_sgami::HAKA_DL.1));
    // Room 16, 0x0001: hidden, no trail; with the Lens on, in the translucent list, with one.
    let mut w = enter(&a, "ENTR_SHADOW_TEMPLE_0", 16, Vec3::ZERO);
    let h = placed(&w);
    let link = sgami(&w, h).actor.world_pos + Vec3::Z * 600.0;
    hold(&mut w, 5, link);
    let b = sgami(&w, h);
    assert_eq!((b.kind(), b.unk_151, b.action), (0, 1, Action::Spin));
    assert_ne!(b.actor.flags & ACTOR_FLAG_REACT_TO_LENS, 0);
    assert_eq!((drawn(&w, h), trail(&mut w, h)), ((vec![], vec![]), [0, 0]));
    w.actors.lens_active = true;
    hold(&mut w, 1, link);
    let (opa, xlu) = drawn(&w, h);
    assert!(opa.is_empty() && xlu.len() == 1 && xlu[0].contains(bg_haka_sgami::HAKA_DL.1), "{opa:?} {xlu:?}");
    assert_ne!(trail(&mut w, h)[0], 0);
}
