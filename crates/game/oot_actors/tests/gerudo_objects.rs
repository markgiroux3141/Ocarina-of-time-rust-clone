//! GAME-18 against the C: the desert's, the fortress's and the Training Ground's set pieces, the carpet
//! merchant, his carpet and the witches, as the original places them (`ootx scene-info`).
//!
//! Most tests run one actor's update alone (`Actor_UpdateAll`'s call), with the switches, hits and cues set
//! for it: nothing is walked or fought. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use eng_input::pad::BTN_A;
use glam::{IVec3, Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::bg_menkuri_eye::{self as eye, BgMenkuriEye};
use oot_actors::bg_menkuri_kaiten::BgMenkuriKaiten;
use oot_actors::bg_menkuri_nisekabe::BgMenkuriNisekabe;
use oot_actors::bg_spot11_bakudankabe::BgSpot11Bakudankabe;
use oot_actors::bg_spot11_oasis::{self as oasis, BgSpot11Oasis};
use oot_actors::bg_spot12_gate::{self as gate, BgSpot12Gate};
use oot_actors::bg_spot12_saku::{self as saku, BgSpot12Saku};
use oot_actors::demo_6k::{ACTOR_DEMO_6K, Demo6K, Demo6KAction};
use oot_actors::demo_ext::{ACTOR_DEMO_EXT, DemoExt};
use oot_actors::door_gerudo::{self as cell, DoorGerudo};
use oot_actors::en_js::{self as js, EnJs};
use oot_actors::en_jsjutan::{EnJsjutan, NUM_VERTICES, Weight};
use oot_actors::en_nb::{self as nb, EnNb};
use oot_actors::en_po_desert::{self as poe, EnPoDesert, TEXT_FOLLOW_ME};
use oot_actors::en_tr::{self as tr, ACTOR_EN_TR, EnTr};
use oot_actors::en_yabusame_mark::{ACTOR_EN_YABUSAME_MARK, EnYabusameMark, TARGET_POS};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::cutscene::CsCmdActorCue;
use oot_game::message::*;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at `entrance` on a `gerudo-card` save (an adult), put at `link` in room `room`.
fn enter(a: &Arc<GameAssets>, entrance: &str, room: i8, link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("gerudo-card").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    link_at(&mut w, link);
    if w.room_ctx.cur.num != room {
        assert!(w.room_request(room));
        idle(&mut w, 1);
        link_at(&mut w, link);
        w.room_change_done();
    }
    assert_eq!(w.room_ctx.cur.num, room);
    for _ in 0..3 {
        link_at(&mut w, link);
        idle(&mut w, 1);
    }
    w
}
fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}
/// `OBJECT_FHG` (`object_table.h`).
const OBJECT_FHG: i16 = 0x005A;
fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn get<T: ActorImpl + 'static>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect("its type")
}
fn get_mut<T: ActorImpl + 'static>(w: &mut PlayState, h: ActorHandle) -> &mut T {
    w.actors.downcast_mut::<T>(h).expect("its type")
}
fn pos(w: &PlayState, h: ActorHandle) -> Vec3 {
    w.actors.actor(h).unwrap().world_pos
}

/// The one placed at `x`, `z`.
fn at<T: ActorImpl + 'static>(w: &PlayState, x: f32, z: f32) -> ActorHandle {
    all::<T>(w).into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| (a.home_pos.x, a.home_pos.z) == (x, z))).unwrap_or_else(|| panic!("nothing at {x}, {z}"))
}
fn killed(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}
/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}
fn updates(w: &mut PlayState, h: ActorHandle, n: usize) {
    for _ in 0..n {
        update(w, h);
    }
}
/// What's drawn: how many in the opaque list, and in the translucent one.
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    if o.has_draw() {
        o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    }
    (out.opa.len(), out.xlu.len())
}
/// `CS_STATE_RUN` and a cue on `channel`, over frames 100 to 200, the script at `frame`.
fn cue(w: &mut PlayState, channel: usize, action: u16, start: IVec3, end: IVec3, frame: u16) {
    w.cs_ctx.state = 2;
    w.cs_ctx.frames = frame;
    w.cs_ctx.npc_actions[channel] = Some(CsCmdActorCue { action, start_frame: 100, end_frame: 200, rot: [0, 0x2000, 0], start_pos: start, end_pos: end, normal: IVec3::ZERO });
}

/// A until the talk starts, then A whenever the box waits (on a choice: `choice` first) until no box is
/// left for `quiet` frames. The texts shown.
fn talk(w: &mut PlayState, choice: u8, quiet: usize) -> Vec<u16> {
    let mut prev = PadState::default();
    let mut texts = Vec::new();
    let mut none = 0;
    for _ in 0..3000 {
        let st = w.message_state();
        if st == TEXT_STATE_NONE {
            none += 1;
            if !texts.is_empty() && none > quiet {
                return texts;
            }
        } else {
            none = 0;
            if texts.last() != Some(&w.msg_ctx.text_id) {
                texts.push(w.msg_ctx.text_id);
            }
        }
        if st == TEXT_STATE_CHOICE {
            w.msg_ctx.choice_index = choice;
        }
        let waits = matches!(st, TEXT_STATE_AWAITING_NEXT | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_CHOICE | TEXT_STATE_EVENT) || texts.is_empty();
        let pad = PadState { button: if waits && prev.button == 0 { BTN_A } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
    }
    panic!("the talk didn't end: {texts:x?}");
}

/// The merchant, Link before him on his carpet with `rupees`.
fn wares(a: &Arc<GameAssets>, rupees: i16) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_HAUNTED_WASTELAND_0", 1, Vec3::new(1506.0, -300.0, 3460.0));
    w.save.rupees = rupees;
    // He faces -z (0x8000): 50 before him, looking at him. His talk's offered from there (100, 0x1800).
    w.place_player(Vec3::new(1506.0, -350.0, 3509.0), 0);
    idle(&mut w, 20);
    let h = all::<EnJs>(&w)[0];
    (w, h)
}

#[test]
fn the_carpet_merchant_s_sale() {
    let Some(a) = assets() else { return };
    let (mut w, h) = wares(&a, 250);
    let m = get::<EnJs>(&w, h);
    // Placed at (1506, -357, 3559); his carpet his child, 5 under that (EnJsjutan_Draw's first), and he
    // stands on it, not on sand: no sinking.
    let at = m.actor.world_pos;
    assert!((at.y - (-357.0 - 5.0)).abs() < 1.0, "{at}");
    assert_eq!((at.with_y(-357.0), m.actor.shape_y_offset, m.action, m.actor.text_id), (Vec3::new(1506.0, -357.0, 3559.0), 0.0, js::Action::Wait, 0x6077));
    let carpet = all::<EnJsjutan>(&w)[0];
    assert_eq!((m.actor.child, get::<EnJsjutan>(&w, carpet).actor.parent), (Some(carpet), Some(h)));
    // Yes: 200 charged, ten Bombchu, then the talk about them he starts himself (0x6078).
    let texts = talk(&mut w, 0, 60);
    assert_eq!((texts.first(), texts.last()), (Some(&0x6077), Some(&0x6078)), "{texts:x?}");
    assert_eq!(w.save.rupees + w.save.rupee_accumulator, 50);
    assert_eq!(w.save.ammo(oot_game::item::ITEM_BOMBCHU), 10);
    assert_eq!(get::<EnJs>(&w, h).action, js::Action::Wait);
}

#[test]
fn the_carpet_merchant_s_refusals() {
    let Some(a) = assets() else { return };
    // Under 200: 0x6075. No: 0x6074. Nothing charged, nothing given.
    for (rupees, choice, said) in [(199, 0, 0x6075), (250, 1, 0x6074)] {
        let (mut w, _) = wares(&a, rupees);
        assert_eq!(talk(&mut w, choice, 30), vec![0x6077, said]);
        assert_eq!((w.save.rupees + w.save.rupee_accumulator, w.save.ammo(oot_game::item::ITEM_BOMBCHU)), (rupees, 0));
    }
}

#[test]
fn the_magic_carpet_s_cloth() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_HAUNTED_WASTELAND_0", 1, Vec3::new(1506.0, -300.0, 3300.0));
    let h = all::<EnJsjutan>(&w)[0];
    let c = get::<EnJsjutan>(&w, h);
    // EnJsjutan_Draw's first: 60 before him (he faces -z), 5 under; the shadow's vertices on the floor.
    assert_eq!((c.actor.world_pos, c.unk_168), (Vec3::new(1506.0, -362.0, 3499.0), -362.0));
    assert!(c.shadow[0].iter().all(|v| v.ob[1] < -500), "the desert's floor, not itself");
    // The shadow's alpha: at 10:00, dayTime * 0.00275 + 10.
    assert!((c.shadow_alpha - (w.save.day_time as f32 * 0.00275 + 10.0)).abs() < 1.0);
    // Its shadow and itself.
    assert_eq!(drawn(&w, h), (2, 0));
    let c = get_mut::<EnJsjutan>(&mut w, h);
    c.unk_170 = 1000.0;
    // No one near: every vertex at unk_170 - 200 = 800 and its wave, 100 * sin(frame * 4000 + i * 10000).
    let far = [Weight { at: Vec3::new(1.0e6, 0.0, 0.0), reach: 3000.0 }];
    c.wave(8, None, &far);
    for i in 0..NUM_VERTICES {
        let wave = 100.0 * eng_math::sin_s((8 * 4000 + i as i32 * 10000) as i16);
        assert_eq!(c.carpet[1][i].ob[1], (800.0 + wave) as i16, "vertex {i}");
        // Across, half the wave (the shadow's: all of it).
        assert_eq!(c.carpet[1][i].ob[0], c.rest[i][0] + (wave * 0.5) as i16);
        assert_eq!(c.shadow[1][i].ob[2], c.rest[i][1] + wave as i16);
    }
    // Someone 400 up at a vertex: there it's at 400 - 200 (weight 1: unk_170's part gone), and still.
    let [x, z] = c.rest[77];
    c.carpet[1][77].ob = [x, 0, z];
    c.wave(8, Some(Weight { at: Vec3::new(x as f32, 400.0, z as f32), reach: 2500.0 }), &far);
    assert_eq!(c.carpet[1][77].ob, [x, 200, z]);
}

#[test]
fn koume_and_kotake_by_their_cues() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DESERT_COLOSSUS_0", 0, Vec3::new(0.0, 100.0, 0.0));
    // object_tr isn't the colossus' in this layer: loaded for the test.
    w.object_ctx.spawn(0x00C1);
    idle(&mut w, 2);
    let h = w.actor_spawn(ACTOR_EN_TR, Vec3::ZERO, [0; 3], tr::TR_KOTAKE).expect("spawned");
    idle(&mut w, 1);
    // No cue: not drawn. Kotake's channel is 2; cue 1 stands her at its place.
    assert_eq!((get::<EnTr>(&w, h).cue_channel, drawn(&w, h)), (2, (0, 0)));
    let (from, to) = (IVec3::new(100, 200, 300), IVec3::new(300, 200, 300));
    cue(&mut w, 2, 1, from, to, 100);
    update(&mut w, h);
    let t = get::<EnTr>(&w, h);
    assert_eq!((t.action, t.actor.world_pos, t.actor.shape_rot.y), (tr::Action::TurnLookOverShoulder, from.as_vec3(), 0x2000));
    assert_eq!(drawn(&w, h), (1, 0));
    // 2: over her shoulder; 3: off.
    cue(&mut w, 2, 2, from, to, 100);
    update(&mut w, h);
    assert_eq!(get::<EnTr>(&w, h).action, tr::Action::TakeOff);
    cue(&mut w, 2, 3, from, to, 150);
    update(&mut w, h);
    assert_eq!(get::<EnTr>(&w, h).action, tr::Action::ChooseAction2);
    // func_80B24038 at frame 150: halfway, 100 on in x; a tenth of it is 10, the velocity steps there by 1:
    // 1 then, times 1.5 (R_UPDATE_RATE).
    update(&mut w, h);
    assert_eq!(get::<EnTr>(&w, h).actor.world_pos, Vec3::new(101.5, 200.0, 300.0));
    // 6: the spell, her ball of light (Demo_6K 10), gone after 39.
    cue(&mut w, 2, 6, from, to, 150);
    update(&mut w, h);
    let t = get::<EnTr>(&w, h);
    assert_eq!((t.action, t.timer), (tr::Action::CrySpellcast, 39));
    let ball = t.actor.child.expect("her ball");
    let b = get::<Demo6K>(&w, ball);
    assert_eq!((b.actor.params, b.unk_293, b.init_action), (10, 5, Demo6KAction::WitchMagic));
    updates(&mut w, h, 39);
    assert!(get::<EnTr>(&w, h).actor.child.is_some());
    update(&mut w, h);
    assert!(get::<EnTr>(&w, h).actor.child.is_none());
}

#[test]
fn a_witch_vanishes_and_comes_back() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DESERT_COLOSSUS_0", 0, Vec3::new(0.0, 100.0, 0.0));
    w.object_ctx.spawn(0x00C1);
    idle(&mut w, 2);
    let h = w.actor_spawn(ACTOR_EN_TR, Vec3::ZERO, [0; 3], tr::TR_KOUME).expect("spawned");
    idle(&mut w, 1);
    let here = IVec3::new(100, 200, 300);
    // Koume's channel is 3. Flying, then cue 4: 24 frames spinning, the last 16 a tenth smaller each.
    cue(&mut w, 3, 3, here, here, 100);
    update(&mut w, h);
    cue(&mut w, 3, 4, here, here, 100);
    update(&mut w, h);
    assert_eq!((get::<EnTr>(&w, h).action, get::<EnTr>(&w, h).timer), (tr::Action::ShrinkVanish, 24));
    updates(&mut w, h, 24);
    let t = get::<EnTr>(&w, h);
    assert!((t.actor.scale.x - 0.01 * 0.9f32.powi(16)).abs() < 1e-6 && t.has_draw());
    update(&mut w, h);
    assert_eq!((get::<EnTr>(&w, h).action, get::<EnTr>(&w, h).has_draw()), (tr::Action::WaitToReappear, false));
    // Cue 5: back over 34, drawn from 30 on.
    let there = IVec3::new(0, 300, 0);
    cue(&mut w, 3, 5, there, there, 100);
    update(&mut w, h);
    let t = get::<EnTr>(&w, h);
    assert_eq!((t.action, t.timer, t.actor.world_pos), (tr::Action::Reappear, 34, there.as_vec3()));
    updates(&mut w, h, 4);
    assert!(!get::<EnTr>(&w, h).has_draw());
    update(&mut w, h);
    assert!(get::<EnTr>(&w, h).has_draw());
    updates(&mut w, h, 30);
    let t = get::<EnTr>(&w, h);
    assert_eq!((t.action, t.actor.scale.x), (tr::Action::ChooseAction2, 0.01));
}

#[test]
fn the_witches_magic() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DESERT_COLOSSUS_0", 0, Vec3::new(0.0, 100.0, 0.0));
    // 9: growing by 0.005 to 0.05, then beating; from 40 on to the Iron Knuckle at (-1611, 19, 1613), there
    // at 47 and gone at 48.
    let h = w.actor_spawn(ACTOR_DEMO_6K, Vec3::ZERO, [0; 3], 9).expect("spawned");
    update(&mut w, h);
    updates(&mut w, h, 5);
    assert!((get::<Demo6K>(&w, h).actor.scale.x - 0.025).abs() < 1e-6);
    assert_eq!(get::<Demo6K>(&w, h).light_info.color, [255, 50, 0]);
    updates(&mut w, h, 34);
    assert_eq!(get::<Demo6K>(&w, h).actor.world_pos, Vec3::ZERO);
    updates(&mut w, h, 8);
    assert!((get::<Demo6K>(&w, h).actor.world_pos - Vec3::new(-1611.0, 19.0, 1613.0)).length() < 0.01);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
    // 11: beating 4 frames, then up: velocity 0.12 more each frame, 1 + 2 + .. 20 of them; gone at 25.
    let h = w.actor_spawn(ACTOR_DEMO_6K, Vec3::ZERO, [0; 3], 11).expect("spawned");
    updates(&mut w, h, 1 + 24);
    let b = get::<Demo6K>(&w, h);
    assert!((b.actor.world_pos.y - 0.12 * 210.0).abs() < 0.01, "{}", b.actor.world_pos.y);
    update(&mut w, h);
    assert!(killed(&w, h));
}

#[test]
fn the_statue_s_four_eyes() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDO_TRAINING_GROUND_0", 4, Vec3::new(-77.0, 60.0, -2400.0));
    let eyes = all::<BgMenkuriEye>(&w);
    let statue = all::<BgMenkuriKaiten>(&w)[0];
    assert_eq!(eyes.len(), 4);
    // The ring round it turns 0x80 a frame with Link over it, until switch 0x15.
    let yaw = |w: &PlayState| w.actors.actor(statue).unwrap().shape_rot.y;
    let ring = w.actors.get(statue).unwrap().dyna_bg_id().unwrap();
    let over = |w: &PlayState| w.col.dyna.set_interact_flag(ring, eng_collision::dyna::DYNA_INTERACT_PLAYER_ABOVE);
    let y0 = yaw(&w);
    over(&w);
    update(&mut w, statue);
    assert_eq!(yaw(&w).wrapping_sub(y0), 0x80);
    // An arrow from in front: the eye shut 416 frames; four within them set the switch.
    let arrow = w.player.unwrap();
    for (i, &h) in eyes.iter().enumerate() {
        let facing = get::<BgMenkuriEye>(&w, h).actor.shape_rot.y;
        w.actors.actor_mut(arrow).unwrap().world_rot.y = facing.wrapping_add(i16::MIN);
        let e = get_mut::<BgMenkuriEye>(&mut w, h);
        e.collider.base.ac_flags |= AC_HIT;
        e.collider.base.ac = Some(arrow);
        update(&mut w, h);
        assert_eq!(get::<BgMenkuriEye>(&w, h).frames_until_disable, 416);
        assert_eq!((w.overlay_static::<eye::Statics>(eye::ACTOR_BG_MENKURI_EYE).num_eyes_shot, w.flags.get_switch(0x15)), (i as i32 + 1, i == 3));
    }
    let y0 = yaw(&w);
    over(&w);
    update(&mut w, statue);
    assert_eq!(yaw(&w), y0);
}

#[test]
fn the_training_ground_s_false_walls() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDO_TRAINING_GROUND_0", 3, Vec3::new(-1157.0, 100.0, -2600.0));
    let wall = all::<BgMenkuriNisekabe>(&w)[0];
    // Opaque without the Lens of Truth; seen through with it.
    assert_eq!(drawn(&w, wall), (1, 0));
    w.actors.lens_active = true;
    update(&mut w, wall);
    assert_eq!(drawn(&w, wall), (0, 1));
}

#[test]
fn the_colossus_wall_and_oasis() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DESERT_COLOSSUS_0", 0, Vec3::new(0.0, 100.0, 0.0));
    // A bomb by the wall: broken for good (switch 0x1D).
    let h = all::<BgSpot11Bakudankabe>(&w)[0];
    get_mut::<BgSpot11Bakudankabe>(&mut w, h).collider.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    assert!(killed(&w, h) && w.flags.get_switch(0x1D));
    // The dry oasis: its water 100 down until the Song of Storms is played in it.
    let h = all::<BgSpot11Oasis>(&w)[0];
    assert_eq!((pos(&w, h).y, get::<BgSpot11Oasis>(&w, h).action, drawn(&w, h)), (-100.0, oasis::Action::Wait, (0, 0)));
    assert!(oasis::is_inside_oasis(Vec3::new(1180.0, 0.0, 1950.0)) && !oasis::is_inside_oasis(Vec3::new(814.0, 0.0, 2207.0)));
    // It rises 0.7 a frame, times 1 (Math_StepToF): 100 in 143, then the fairies.
    get_mut::<BgSpot11Oasis>(&mut w, h).action = oasis::Action::Rise;
    updates(&mut w, h, 142);
    assert_eq!(get::<BgSpot11Oasis>(&w, h).action, oasis::Action::Rise);
    updates(&mut w, h, 1);
    assert_eq!((get::<BgSpot11Oasis>(&w, h).action, pos(&w, h).y, drawn(&w, h)), (oasis::Action::Full, 0.0, (0, 1)));
}

#[test]
fn the_fortress_gates() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", 0, Vec3::new(-1134.0, 200.0, -2800.0));
    // The Wasteland's gate: switch 3, 40 frames on, up 200.
    let h = at::<BgSpot12Gate>(&w, -1134.0, -3075.0);
    let y = pos(&w, h).y;
    update(&mut w, h);
    assert_eq!(get::<BgSpot12Gate>(&w, h).action, gate::Action::Shut);
    w.flags.set_switch(3);
    updates(&mut w, h, 41);
    assert_eq!((get::<BgSpot12Gate>(&w, h).action, pos(&w, h).y), (gate::Action::Rise, y));
    // The velocity 0.03 more a frame to 1.6: the first n move 0.015 n (n + 1), 42.9 in 53; 157.1 left at 1.6.
    updates(&mut w, h, 53 + 98);
    assert_eq!(get::<BgSpot12Gate>(&w, h).action, gate::Action::Rise);
    updates(&mut w, h, 2);
    assert_eq!((get::<BgSpot12Gate>(&w, h).action, pos(&w, h).y), (gate::Action::Open, y + 200.0));
    // The Training Ground's: switch 2 here, folded aside: 78 along from where it hung.
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", 0, Vec3::new(86.0, 350.0, -900.0));
    let h = all::<BgSpot12Saku>(&w)[0];
    let flag = saku::SWITCH_FLAG.value(w.actors.actor(h).unwrap().params);
    w.flags.set_switch(flag);
    updates(&mut w, h, 200);
    let s = get::<BgSpot12Saku>(&w, h);
    assert_eq!(s.action, saku::Action::Open);
    assert!((s.actor.world_pos - s.actor.home_pos).length() - 78.0 < 0.01);
}

#[test]
fn a_cell_door() {
    let Some(a) = assets() else { return };
    // ENTR_THIEVES_HIDEOUT_0, room 2: the first cell's, switch 1, its guard's key collectible 0xC.
    let mut w = enter(&a, "ENTR_THIEVES_HIDEOUT_0", 2, Vec3::new(-200.0, 0.0, -2509.0));
    let h = at::<DoorGerudo>(&w, -44.0, -2509.0);
    assert_eq!(drawn(&w, h).0, 6, "the door and its lock (four chains and a padlock)");
    // Link at it, facing it (-90 degrees: from x less).
    let map = w.save.map_index as usize;
    let near = |w: &mut PlayState| {
        let (at, yaw) = (Vec3::new(-44.0 - 30.0, 0.0, -2509.0), 0x4000);
        w.place_player(at, yaw);
        w.player_mut().door_type = 0;
        w.player_mut().navi_text_id = 0;
        update(w, h);
    };
    w.save.inventory.dungeon_keys[map] = 0;
    near(&mut w);
    assert_eq!((w.player().door_type, w.player().navi_text_id), (0, -0x203));
    w.save.inventory.dungeon_keys[map] = 1;
    near(&mut w);
    assert_eq!(w.player().navi_text_id, -0x225);
    w.flags.set_collectible(0xC);
    near(&mut w);
    assert_ne!(w.player().door_type, 0);
    // Taken: the key spent, the lock 10 frames, then up 200.
    get_mut::<DoorGerudo>(&mut w, h).is_active = 1;
    update(&mut w, h);
    assert_eq!((get::<DoorGerudo>(&w, h).action, w.save.inventory.dungeon_keys[map], w.flags.get_switch(1)), (cell::Action::Unlock, 0, true));
    updates(&mut w, h, 10);
    assert_eq!(get::<DoorGerudo>(&w, h).action, cell::Action::Open);
    updates(&mut w, h, 20);
    assert_eq!(pos(&w, h).y, 200.0);
}

#[test]
fn the_archery_targets_score() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", 0, Vec3::new(0.0, 400.0, 0.0));
    // Only in layer 4.
    let h = w.actor_spawn(ACTOR_EN_YABUSAME_MARK, Vec3::new(4490.0, 1720.0, -2295.0), [0; 3], 2).expect("spawned");
    assert!(killed(&w, h));
    w.save.scene_layer = 4;
    // The middle one (type 2): 40, 120 and 160 about (4522, 1727, -2296), by the furthest axis.
    let h = w.actor_spawn(ACTOR_EN_YABUSAME_MARK, Vec3::new(4490.0, 1720.0, -2295.0), [0; 3], 2).expect("spawned");
    let m = get::<EnYabusameMark>(&w, h);
    assert_eq!((m.type_index, m.sub_type_index), (2, 4));
    let off = |d: f32| m.score(TARGET_POS[4] + Vec3::new(0.0, d, d * 0.5));
    assert_eq!([off(40.0), off(41.0), off(120.0), off(121.0), off(160.0), off(161.0)], [Some(2), Some(1), Some(1), Some(0), Some(0), None]);
}

#[test]
fn the_guide_s_way() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_HAUNTED_WASTELAND_0", 1, Vec3::new(642.0, 300.0, -2000.0));
    let h = all::<EnPoDesert>(&w)[0];
    // Link's entrance over.
    idle(&mut w, 40);
    // Path 0 from its second point; nothing happens near him without the Lens of Truth.
    let near = pos(&w, h) + Vec3::X * 100.0;
    link_at(&mut w, near);
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 100.0;
    update(&mut w, h);
    let p = get::<EnPoDesert>(&w, h);
    assert_eq!((p.action, p.current_path_point), (poe::Action::WaitForPlayer, 2));
    w.actors.lens_active = true;
    w.cs_ctx.state = 0;
    update(&mut w, h);
    assert_eq!((get::<EnPoDesert>(&w, h).action, w.msg_ctx.text_id), (poe::Action::MoveToNextPoint, TEXT_FOLLOW_ME));
}

#[test]
fn the_vortex_takes_nabooru() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DESERT_COLOSSUS_0", 0, Vec3::new(0.0, 100.0, 0.0));
    w.object_ctx.spawn(OBJECT_FHG);
    idle(&mut w, 2);
    let h = w.actor_spawn(ACTOR_DEMO_EXT, Vec3::ZERO, [0; 3], 0).expect("spawned");
    idle(&mut w, 1);
    assert_eq!(drawn(&w, h), (0, 0));
    let here = IVec3::new(-893, -30, 2);
    cue(&mut w, 5, 2, here, here, 100);
    update(&mut w, h);
    assert_eq!((pos(&w, h), drawn(&w, h)), (here.as_vec3(), (0, 1)));
    // Cue 3: gone in 40 frames.
    cue(&mut w, 5, 3, here, here, 100);
    updates(&mut w, h, 30);
    assert!(!killed(&w, h) && get::<DemoExt>(&w, h).prim_alpha < 100);
    updates(&mut w, h, 15);
    assert!(killed(&w, h));
}

#[test]
fn the_scenes_draw_configs() {
    use oot_game::scene_table::{DrawConfigState, segment_textures, segment_values};
    let at = |sdc: &str, f: u32| segment_values(sdc, &mut DrawConfigState { gameplay_frames: f, ..Default::default() }).expect("ported");
    let none = eng_gfx::SegmentValues::default();
    // Thieves' Hideout: segment 9 (OPA), 3 a frame over 128. Desert Colossus: 8 (OPA), 128 frames round.
    // Both: nothing translucent. The Wasteland's sand and the Training Ground's lava: both lists, 128 round.
    for (sdc, both, round) in [("SDC_THIEVES_HIDEOUT", false, 128), ("SDC_DESERT_COLOSSUS", false, 128), ("SDC_HAUNTED_WASTELAND", true, 128), ("SDC_GERUDO_TRAINING_GROUND", true, 128)] {
        let ([opa, xlu], [opa2, _]) = (at(sdc, 3), at(sdc, 4));
        assert!(opa != none && opa != opa2 && (xlu != none) == both, "{sdc}");
        assert!(at(sdc, 3 + round) == [opa, xlu], "{sdc}");
    }
    // By day and night: the ways in (translucent), the fortress' walls (whose names are the wrong way round).
    for (sdc, xlu, day, night) in [
        ("SDC_THIEVES_HIDEOUT", true, "gThievesHideoutDayEntranceTex", "gThievesHideoutNightEntranceTex"),
        ("SDC_SPIRIT_TEMPLE", true, "gSpiritTempleDayEntranceTex", "gSpiritTempleNightEntranceTex"),
        ("SDC_GERUDO_TRAINING_GROUND", true, "gGTGDayEntranceTex", "gGTGNightEntranceTex"),
        ("SDC_GERUDOS_FORTRESS", false, "gGerudoFortressNightWallTex", "gGerudoFortressDayWallTex"),
    ] {
        for (n, name) in [(false, day), (true, night)] {
            let t = segment_textures(sdc, &DrawConfigState { night: n, ..Default::default() });
            assert_eq!((t.len(), t[0].segment, t[0].xlu, t[0].symbol), (1, 8, xlu, name));
        }
    }
}

/// A child in the Spirit Temple's front hall, `link` away from Nabooru's hole.
fn crawlspace(a: &Arc<GameAssets>, flags: &[u16], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_SPIRIT_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("spirit-child").unwrap();
    for &f in flags {
        save.set_event_chk_inf(f);
    }
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    let mut n = 0;
    while n < 3 || w.player_in_cs_mode() {
        link_at(&mut w, link);
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200, "Link's still in a cutscene");
    }
    w
}

#[test]
fn nabooru_at_the_crawlspace() {
    let Some(a) = assets() else { return };
    let mut w = crawlspace(&a, &[], Vec3::new(-300.0, -50.0, -1.0));
    let h = at::<EnNb>(&w, -494.0, -1.0);
    assert_eq!(get::<EnNb>(&w, h).action, nb::Action::CrouchCrawlspace);
    // Path 4: (-486, -50, -1) to (-403, -50, -44).
    let n = get::<EnNb>(&w, h);
    assert_eq!((n.initial_pos, n.final_pos), (Vec3::new(-486.0, -50.0, -1.0), Vec3::new(-403.0, -50.0, -44.0)));
    // Link within 80: up, then waiting to talk.
    w.place_player(Vec3::new(-444.0, -50.0, -1.0), -0x4000);
    idle(&mut w, 1);
    assert_eq!(get::<EnNb>(&w, h).action, nb::Action::NoticePlayer);
    idle(&mut w, 60);
    assert_eq!(get::<EnNb>(&w, h).action, nb::Action::IdleCrawlspace);
    // The last of each three or two choices: refused for good.
    let texts = talk(&mut w, 1, 10);
    assert_eq!(texts[0], 0x601D);
    assert!(w.save.get_inf_table(nb::INFTABLE_16C) == (texts.last() == Some(&0x6027)), "{texts:x?}");
    // Yes: she walks her path in 25 frames and lets him by.
    w.save.set_inf_table(nb::INFTABLE_16C);
    idle(&mut w, 5);
    let texts = talk(&mut w, 0, 10);
    // 0x6025 runs on into 0x6026 itself.
    assert_eq!(texts, [0x6024, 0x6025, 0x6026]);
    assert!(w.save.get_event_chk_inf(nb::EVENTCHKINF_94));
    idle(&mut w, 30);
    let n = get::<EnNb>(&w, h);
    assert_eq!(n.action, nb::Action::IdleAfterTalk);
    assert!((n.actor.world_pos.x + 403.0).abs() < 0.01 && (n.actor.world_pos.z + 44.0).abs() < 0.01);
}

#[test]
fn nabooru_after_the_crawlspace_and_gone() {
    let Some(a) = assets() else { return };
    let link = Vec3::new(-300.0, -50.0, -1.0);
    let w = crawlspace(&a, &[nb::EVENTCHKINF_94], link);
    let h = at::<EnNb>(&w, -494.0, -1.0);
    assert_eq!((get::<EnNb>(&w, h).action, pos(&w, h).x), (nb::Action::IdleAfterTalk, -403.0));
    let w = crawlspace(&a, &[nb::EVENTCHKINF_95], link);
    assert!(all::<EnNb>(&w).is_empty());
}

/// Nabooru with `params`, her object in.
fn nabooru(a: &Arc<GameAssets>, params: i16) -> (PlayState, ActorHandle) {
    let mut w = crawlspace(a, &[], Vec3::new(-300.0, -50.0, -1.0));
    let h = w.actor_spawn(nb::ACTOR_EN_NB, Vec3::new(-300.0, -50.0, 50.0), [0; 3], params).expect("her object's in");
    (w, h)
}

#[test]
fn nabooru_in_the_vortex() {
    let Some(a) = assets() else { return };
    let (mut w, h) = nabooru(&a, 3);
    assert!(w.save.get_event_chk_inf(nb::EVENTCHKINF_95));
    let (from, to) = (IVec3::new(0, 0, 0), IVec3::new(0, -100, 0));
    cue(&mut w, 1, 1, from, to, 100);
    update(&mut w, h);
    assert_eq!((pos(&w, h), drawn(&w, h)), (Vec3::ZERO, (0, 0)));
    cue(&mut w, 1, 7, from, to, 100);
    update(&mut w, h);
    assert_eq!((get::<EnNb>(&w, h).action, drawn(&w, h)), (nb::Action::KidnappedLookAround, (1, 0)));
    cue(&mut w, 1, 8, from, to, 150);
    updates(&mut w, h, 2);
    // Half way: the ends' speeding up and slowing down (4 frames each) are the same.
    assert_eq!(get::<EnNb>(&w, h).action, nb::Action::PortalFallthrough);
    assert!((pos(&w, h).y + 50.0).abs() < 0.01);
    cue(&mut w, 1, 9, from, to, 150);
    update(&mut w, h);
    assert!(killed(&w, h));
}

#[test]
fn nabooru_out_of_the_armour() {
    let Some(a) = assets() else { return };
    let (mut w, h) = nabooru(&a, 4);
    let here = IVec3::new(-300, -50, 50);
    let mode = |w: &PlayState| (get::<EnNb>(w, h).action, get::<EnNb>(w, h).draw_mode);
    for (id, want) in [
        (1, (nb::Action::InConfrontation, nb::DrawMode::Nothing)),
        (10, (nb::Action::Standing, nb::DrawMode::Kneel)),
        (11, (nb::Action::Kneel, nb::DrawMode::Kneel)),
        (12, (nb::Action::LookRight, nb::DrawMode::Default)),
        (13, (nb::Action::LookLeft, nb::DrawMode::LookDirection)),
        (14, (nb::Action::Run, nb::DrawMode::LookDirection)),
    ] {
        cue(&mut w, 1, id, here, here, 100);
        update(&mut w, h);
        assert_eq!(mode(&w), want, "cue {id}");
    }
    // Her run over, the witches' magic where she was, once.
    let is_ball = |w: &PlayState| all::<Demo6K>(w).len();
    let n = (1..200).find(|_| {
        update(&mut w, h);
        is_ball(&w) == 1
    });
    assert!(n.is_some());
    updates(&mut w, h, 5);
    assert_eq!(is_ball(&w), 1);
    // Gone 61 frames after cue 9.
    cue(&mut w, 1, 9, here, here, 100);
    updates(&mut w, h, 61);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
}

#[test]
fn nabooru_s_light() {
    let Some(a) = assets() else { return };
    let (mut w, h) = nabooru(&a, 2);
    let here = IVec3::new(-300, -50, 50);
    cue(&mut w, 1, 4, here, here, 100);
    // In over 10 frames after the first.
    updates(&mut w, h, 6);
    assert_eq!((get::<EnNb>(&w, h).alpha, drawn(&w, h)), (127, (0, 1)));
    updates(&mut w, h, 5);
    assert_eq!((get::<EnNb>(&w, h).action, drawn(&w, h)), (nb::Action::CreateLightOrb, (1, 0)));
    cue(&mut w, 1, 5, here, here, 100);
    update(&mut w, h);
    assert_eq!(all::<Demo6K>(&w).len(), 1);
    updates(&mut w, h, 10);
    assert_eq!((get::<EnNb>(&w, h).action, drawn(&w, h)), (nb::Action::Hidden, (0, 0)));
}
