//! GAME-13 milestone 4 against the C: the Forest Temple's Poe sisters (`ovl_En_Po_Sisters`), their
//! paintings and Amy's blocks (`ovl_Bg_Po_Event`) and their torches (`ovl_Bg_Po_Syokudai`), as the
//! original places them (`ootx scene-info --scene Bmori1`).
//!
//! Adult Link enters at `ENTR_FOREST_TEMPLE_0` on a `minuet` save and the room changes to the one
//! tested. Nothing is fought: a hit is set as `CollisionCheck_AC` leaves it, a push as Link's
//! `DynaPolyActor_SetPush` does, a state directly. Expected values are worked out from the C in the
//! comments. `gPoeSistersAppearDisappearAnim` has 30 frames, `gPoeSistersFloatAnim` 16,
//! `gPoeSistersDamagedAnim` 16, `gPoeSistersAttackAnim` 8.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use eng_input::pad::PadState;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::bg_mori_elevator::BgMoriElevator;
use oot_actors::bg_po_event::{self as event, Action as Ev, BgPoEvent};
use oot_actors::bg_po_syokudai::BgPoSyokudai;
use oot_actors::en_po_field::FLAME_BAKE;
use oot_actors::en_po_sisters::{self as sisters, ACTOR_EN_PO_SISTERS, AMY, Action, BETH, EnPoSisters, JOELLE, MEG};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EV_FLAME_IGNITION, NA_SE_EV_TORCH, NA_SE_SY_CORRECT_CHIME, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::env::LIGHT_SETTING_OVERRIDE_NONE;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{SaveContext, TIMER_STATE_STOP};
use oot_game::spawn::Uninit;

const LOBBY: i8 = 2;
/// Out of the sisters' way in the lobby: south of the lift.
const LOBBY_SOUTH: Vec3 = Vec3::new(119.0, 372.0, -1100.0);

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Adult Link in the Forest Temple, the sound log on, `flags` set, in room `room` at `link`.
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_FOREST_TEMPLE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("minuet").unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    for &f in flags {
        w.flags.set_switch(f);
    }
    // His walk in over (Player_InCsMode).
    for _ in 0..200 {
        if !w.player_in_cs_mode() {
            break;
        }
        idle(&mut w, 1);
    }
    assert!(!w.player_in_cs_mode());
    w.place_player(link, 0);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    w.place_player(link, 0);
    // The room's objects loaded and its actors' inits run.
    for _ in 0..10 {
        idle(&mut w, 1);
        if !w.actors.all().into_iter().any(|h| w.actors.downcast::<Uninit>(h).is_some()) {
            break;
        }
    }
    w
}

fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn get<T: ActorImpl + 'static>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect("its type")
}
fn get_mut<T: ActorImpl + 'static>(w: &mut PlayState, h: ActorHandle) -> &mut T {
    w.actors.downcast_mut::<T>(h).expect("its type")
}
fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}
fn po(w: &PlayState, h: ActorHandle) -> &EnPoSisters {
    get(w, h)
}
fn po_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnPoSisters {
    get_mut(w, h)
}
fn ev(w: &PlayState, h: ActorHandle) -> &BgPoEvent {
    get(w, h)
}
fn ev_mut(w: &mut PlayState, h: ActorHandle) -> &mut BgPoEvent {
    get_mut(w, h)
}

/// The actor's update alone (`Actor_UpdateAll`'s call), its distances from Link refreshed.
fn update(w: &mut PlayState, h: ActorHandle) {
    let link = link_pos(w);
    let mut a = w.actors.take(h).expect("in the arena");
    a.base_mut().update_distances(link);
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn link_pos(w: &PlayState) -> Vec3 {
    w.actors.actor(w.player.unwrap()).unwrap().world_pos
}

/// A frame at a time until `done`, at most `max`; the frames it took.
fn until(w: &mut PlayState, max: usize, what: &str, done: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if done(w) {
            return n;
        }
        idle(w, 1);
    }
    panic!("never {what}");
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

/// The one-point cameras' `csId`s now running.
fn one_points(w: &PlayState) -> Vec<i16> {
    w.sub_cameras.iter().flatten().map(|c| c.cs_id).collect()
}

/// A hit as `CollisionCheck_AC` leaves it for the next update.
fn hit(w: &mut PlayState, h: ActorHandle, damage: u8, reaction: u8) {
    let s = po_mut(w, h);
    s.collider.base.ac_flags |= AC_HIT;
    s.actor.col_chk_info.damage = damage;
    s.actor.col_chk_info.damage_reaction = reaction;
}

/// Every actor drawn from the next frame on, wherever the camera looks.
fn uncull(w: &mut PlayState) {
    for h in w.actors.all() {
        w.actors.actor_mut(h).unwrap().flags |= ACTOR_FLAG_DRAW_CULLING_DISABLED;
    }
}

fn draw(w: &PlayState) -> DrawOut {
    let mut out = DrawOut::default();
    let f = w.current_frame();
    w.draw(&f, &ViewInfo::new(f.view.eye, glam::Mat4::IDENTITY), &mut out);
    out
}
fn count(list: &[eng_gfx::DrawCmd], key: String) -> usize {
    let key = MeshKey::named(key);
    list.iter().filter(|c| c.mesh == key).count()
}

/// The lobby with `flags`, and one sister of `params` spawned at `at`, Link at `link`; the torches'
/// own are gone.
fn one(a: &Arc<GameAssets>, room: i8, params: i16, at: Vec3, link: Vec3) -> (PlayState, ActorHandle) {
    let mut w = temple(a, room, &[0x1B], link);
    assert!(all::<EnPoSisters>(&w).is_empty());
    let h = w.actor_spawn(ACTOR_EN_PO_SISTERS, at, [0; 3], params).expect("spawned");
    (w, h)
}

// Bg_Po_Syokudai, and the intro.

#[test]
fn the_intro_steals_the_flames_and_sinks_the_lift() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, LOBBY, &[], LOBBY_SOUTH);
    // BgPoSyokudai_Init with neither 0x1B nor 0x1C set: a sister 52 over each torch, params
    // (flameColor << 8) + flag + 0x1000.
    let torches = [(-22.0, -1704.0), (-22.0, -1416.0), (263.0, -1704.0), (263.0, -1416.0)];
    let hs: Vec<_> = (0..4u8).map(|i| all::<EnPoSisters>(&w).into_iter().find(|&h| po(&w, h).unk_194 == i).expect("a sister")).collect();
    assert_eq!(all::<EnPoSisters>(&w).len(), 4);
    for (i, &h) in hs.iter().enumerate() {
        let s = po(&w, h);
        assert_eq!(s.actor.home_pos, Vec3::new(torches[i].0, 337.0, torches[i].1));
        assert_eq!((s.action, s.actor.category, s.switch_flag(), s.unk_199, s.unk_22e[3]), (Action::Func80ADBC88, ACTORCAT_PROP, 0x1C + i as i32, 0x80, 0));
        assert_eq!(s.actor.navi_enemy_id, 0x50 + i as u8);
    }
    let of = |w: &PlayState| hs.iter().map(|&h| po(w, h).action).collect::<Vec<_>>();
    let lift = all::<BgMoriElevator>(&w)[0];
    // func_80ADBC88: 50 frames; Meg's one-point 3140 as they reach 30.
    until(&mut w, 60, "3140", |w| one_points(w).contains(&3140));
    assert_eq!(po(&w, hs[0]).unk_19a, 30);
    assert!(!w.player_in_cs_mode() || w.active_cam_id != CAM_ID_MAIN);
    idle(&mut w, 30);
    assert_eq!(of(&w), [Action::Func80ADBD38; 4]);
    assert_eq!((po(&w, hs[0]).unk_198, po(&w, hs[0]).unk_19a), (8, 0));
    // func_80ADBD38: 32 frames; then 40 (Meg, Joelle) or 76 till each fades in.
    idle(&mut w, 32);
    assert_eq!(of(&w), [Action::Func80ADBD8C; 4]);
    assert_eq!(hs.iter().map(|&h| po(&w, h).unk_19a).collect::<Vec<_>>(), [40, 40, 76, 76]);
    idle(&mut w, 40);
    assert_eq!(hs.iter().map(|&h| po(&w, h).unk_199 & 0x80 == 0).collect::<Vec<_>>(), [true, true, false, false]);
    // The animation's 30 frames at 0.833 from the frame unk_19A is 0: 29 / 0.833 = 34.8, so 35 and
    // one more whose update is done; Beth's and Amy's 36 later; then D_80ADD784 is 15.
    let n = until(&mut w, 100, "all there", |w| of(w).contains(&Action::Func80ADBEE8));
    assert!((70..=72).contains(&n), "{n}");
    assert!(!w.flags.get_switch(0x1B));
    // func_80ADBEE8: 32 frames; Meg sets 0x1B as they turn to go.
    until(&mut w, 34, "off", |w| of(w) == [Action::Func80ADBF58; 4]);
    assert!(w.flags.get_switch(0x1B));
    assert_eq!(hs.iter().map(|&h| po(&w, h).actor.world_rot.y as u16).collect::<Vec<_>>(), [0xB000, 0xD000, 0x5000, 0x3000]);
    assert_eq!(w.env_ctx.light_setting_override, LIGHT_SETTING_OVERRIDE_NONE);
    // func_80ADBF58: unk_19A 90 down to -121: the lobby dimmed at 0, Joelle's laugh at -70.
    let left = po(&w, hs[0]).unk_19a as usize;
    idle(&mut w, left);
    assert_eq!(w.env_ctx.light_setting_override, 4);
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_LAUGH), 0);
    idle(&mut w, 71);
    assert!(sfx(&w, sisters::NA_SE_EN_PO_LAUGH) > 0);
    idle(&mut w, 52);
    assert!(all::<EnPoSisters>(&w).is_empty());
    // The lift in the floor, no torch lit, Link free again.
    assert_eq!(get::<BgMoriElevator>(&w, lift).actor.world_pos.y, 73.0);
    until(&mut w, 60, "Link free", |w| !w.player_in_cs_mode() && w.active_cam_id == CAM_ID_MAIN);
    assert_eq!(w.sub_cameras.iter().flatten().count(), 0);
    assert_eq!(count(&draw(&w).xlu, keys::bake(FLAME_BAKE)), 0);
    assert!((0x1C..=0x1F).all(|f| !w.flags.get_switch(f)));
}

#[test]
fn a_torch_burns_with_its_sisters_flag() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, LOBBY, &[0x1B], LOBBY_SOUTH);
    // The flames stolen, none beaten: no sister, the light setting 4.
    assert!(all::<EnPoSisters>(&w).is_empty());
    assert_eq!(w.env_ctx.light_setting_override, 4);
    let red = all::<BgPoSyokudai>(&w).into_iter().find(|&h| get::<BgPoSyokudai>(&w, h).flame_color == 1).unwrap();
    let t = get::<BgPoSyokudai>(&w, red);
    assert_eq!((t.switch_flag(), t.light_info.radius, t.light_info.y), (0x1D, 0, 285 + 65));
    uncull(&mut w);
    idle(&mut w, 1);
    let out = draw(&w);
    assert_eq!((count(&out.opa, keys::bake("Obj_Syokudai/golden")), count(&out.xlu, keys::bake(FLAME_BAKE))), (4, 0));

    // Joelle's flag: her flame, humming, its light of 200 between 0.7 and 1 of (255, 200, 0).
    let hum = sfx(&w, NA_SE_EV_TORCH - SFX_FLAG);
    w.flags.set_switch(0x1D);
    idle(&mut w, 3);
    let out = draw(&w);
    assert_eq!(count(&out.xlu, keys::bake(FLAME_BAKE)), 1);
    let flame = out.xlu.iter().find(|c| c.mesh == MeshKey::named(keys::bake(FLAME_BAKE))).unwrap();
    // 52 over the stand, scale 0.0027.
    assert!(flame.transform.w_axis.truncate().distance(Vec3::new(-22.0, 337.0, -1416.0)) < 0.01);
    assert!((flame.transform.y_axis.y - 0.0027).abs() < 1e-6);
    let l = get::<BgPoSyokudai>(&w, red).light_info;
    assert_eq!((l.radius, l.color[2]), (200, 0));
    assert!((178..=255).contains(&l.color[0]) && (139..=200).contains(&l.color[1]), "{:?}", l.color);
    assert!(sfx(&w, NA_SE_EV_TORCH - SFX_FLAG) > hum);
    // BgPoSyokudai_Destroy: the light setting back.
    get_mut::<BgPoSyokudai>(&mut w, red).actor.kill();
    idle(&mut w, 1);
    assert_eq!(w.env_ctx.light_setting_override, LIGHT_SETTING_OVERRIDE_NONE);
}

// Meg.

const MEG_FLAGS: [i32; 4] = [0x1B, 0x1D, 0x1E, 0x1F];

/// Meg and her three fakes (by `unk_195`), Link in the lobby.
fn meg(a: &Arc<GameAssets>) -> (PlayState, [ActorHandle; 4]) {
    let w = temple(a, LOBBY, &MEG_FLAGS, LOBBY_SOUTH);
    let hs = [0, 1, 2, 3].map(|i| all::<EnPoSisters>(&w).into_iter().find(|&h| po(&w, h).unk_195 == i).expect("one of the four"));
    (w, hs)
}

/// Meg's ring just begun (`func_80ADB770`), Link `south` of the lift's place.
fn ring(a: &Arc<GameAssets>) -> (PlayState, [ActorHandle; 4]) {
    let (mut w, hs) = meg(a);
    let floor = w.col.entity_raycast_down(Vec3::new(119.0, 600.0, -1350.0)).0;
    w.place_player(Vec3::new(119.0, floor, -1450.0), 0);
    until(&mut w, 400, "the ring", |w| hs.iter().all(|&h| po(w, h).action == Action::Func80ADB770));
    (w, hs)
}

#[test]
fn meg_cries_where_the_lift_was_once_the_others_are_beaten() {
    let Some(a) = assets() else { return };
    let (mut w, [m, fakes @ ..]) = meg(&a);
    // BgPoSyokudai_Init: at (119, 225, -1566), params her flag; the lobby dimmed.
    let s = po(&w, m);
    assert_eq!((s.unk_194, s.switch_flag(), s.action, s.actor.home_pos), (MEG, 0x1C, Action::Func80ADB2B8, Vec3::new(119.0, 225.0, -1566.0)));
    assert_eq!((s.unk_198, s.unk_199, s.drawn, s.actor.parent), (0, 0xA0, true, None));
    assert_eq!(w.env_ctx.light_setting_override, 4);
    // func_80AD9AA8: the fakes' parent; they're hidden, no hookshot pulls them, a nut hits them.
    for (i, h) in fakes.into_iter().enumerate() {
        let f = po(&w, h);
        assert_eq!((f.unk_194, f.unk_195, f.action, f.drawn, f.actor.parent), (MEG, i as u8 + 1, Action::Func80ADB338, false, Some(m)));
        assert_eq!(f.actor.flags & (ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR | ACTOR_FLAG_ATTENTION_ENABLED), 0);
        assert_eq!((f.collider.base.oc_flags1, f.collider.info.ac_dmg_info.dmg_flags & DMG_DEKU_NUT), (OC1_NONE, DMG_DEKU_NUT));
    }
    // In her list before her init ran (Actor_Spawn), her fakes spawned by it go ahead of her: the
    // third first.
    assert_eq!(w.actors.category(ACTORCAT_ENEMY)[..4], [fakes[2], fakes[1], fakes[0], m]);
    // She cries (gPoeSistersMegCryAnim's 32 frames), turned to Link; no torch, no flame.
    idle(&mut w, 64);
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_CRY), 2);
    let out = draw(&w);
    assert_eq!((count(&out.opa, keys::bake(&sisters::body_bake(MEG, false))), count(&out.opa, keys::bake(sisters::TORCH_BAKE))), (1, 0));

    // Beaten already: nobody, and the light as it was.
    let w = temple(&a, LOBBY, &[0x1C, 0x1D, 0x1E, 0x1F], LOBBY_SOUTH);
    assert!(all::<EnPoSisters>(&w).is_empty());
    assert_eq!(w.env_ctx.light_setting_override, LIGHT_SETTING_OVERRIDE_NONE);
}

#[test]
fn meg_and_her_fakes_part_into_a_ring_round_link() {
    let Some(a) = assets() else { return };
    let (mut w, hs) = meg(&a);
    let [m, fakes @ ..] = hs;
    let floor = w.col.entity_raycast_down(Vec3::new(119.0, 600.0, -1350.0)).0;
    // Within 130 of her: func_80AD9DF0, one-point 3180.
    w.place_player(Vec3::new(119.0, floor, -1450.0), 0);
    idle(&mut w, 1);
    assert_eq!(po(&w, m).action, Action::Func80ADB4B0);
    assert_eq!(one_points(&w), [3180]);
    // The appear animation once (5 frames' morph, 30 of it); func_80AD9E60: 15 * 7 + 7 + 1 frames,
    // the fakes at her place (and a frame less, their parent not NULL).
    until(&mut w, 40, "parting", |w| po(w, m).action == Action::Func80ADB51C);
    assert_eq!(po(&w, m).unk_19a, 113);
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_LAUGH2), 1);
    // The fakes update before her, so they see it on the next frame.
    assert!(fakes.iter().all(|&h| !po(&w, h).drawn));
    idle(&mut w, 1);
    assert!(fakes.iter().all(|&h| po(&w, h).drawn && po(&w, h).unk_19a == 112));
    until(&mut w, 120, "the ring", |w| hs.iter().all(|&h| po(w, h).action == Action::Func80ADB770));
    // func_80AD9F1C: 300 frames, 3 to hit; whole and targetable.
    for h in hs {
        let s = po(&w, h);
        assert_eq!((s.unk_22e[3], s.unk_19c), (255, 3));
        assert_ne!(s.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED, 0);
    }
    idle(&mut w, 3);
    // func_80AD97C8: 110 from Link, each a quarter turn from the last, facing him.
    let link = link_pos(&w);
    // The fakes' turn is from Meg's of the frame before (they go first).
    let yaw = po(&w, fakes[0]).actor.shape_rot.y.wrapping_sub(0x4000);
    for (i, h) in hs.into_iter().enumerate().skip(1) {
        let s = po(&w, h);
        assert_eq!(s.actor.shape_rot.y, yaw.wrapping_add((i as i32 * 0x4000) as i16));
        let r = s.actor.shape_rot.y.wrapping_add(i16::MIN);
        let d = (s.actor.world_pos - link) * Vec3::new(1.0, 0.0, 1.0);
        assert!(d.distance(Vec3::new(sin_s(r) * 110.0, 0.0, cos_s(r) * 110.0)) < 0.1, "{i}: {d}");
    }
    // 0x40, her roll, to frame 284.
    assert_eq!((po(&w, m).unk_199 & 0x40, po(&w, fakes[0]).unk_199 & 0x40), (0x40, 0));
    idle(&mut w, 20);
    assert_eq!(po(&w, m).unk_199 & 0x40, 0);
}

#[test]
fn the_fakes_hit_one_by_one_bring_meg_on() {
    let Some(a) = assets() else { return };
    let (mut w, [m, fakes @ ..]) = ring(&a);
    // func_80ADC10C on a fake: one less for Meg, and it's gone, laughing.
    for (i, h) in fakes.into_iter().enumerate() {
        let laughs = sfx(&w, sisters::NA_SE_EN_PO_LAUGH2);
        hit(&mut w, h, 2, 0xE);
        update(&mut w, h);
        let f = po(&w, h);
        assert_eq!((f.action, f.drawn, f.unk_19c, f.light_info.radius), (Action::Func80ADB338, false, 100, 0));
        assert_eq!(po(&w, m).unk_19c, 2 - i as i16);
        assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_LAUGH2), laughs + 1);
        assert_eq!(f.actor.col_chk_info.health, 10);
    }
    // All three: 15 frames, then func_80AD94E0: at Link at 5, hard.
    update(&mut w, m);
    assert_eq!(po(&w, m).unk_19c, -15);
    for _ in 0..15 {
        update(&mut w, m);
    }
    let s = po(&w, m);
    assert_eq!((s.action, s.actor.speed_xz, s.unk_19a), (Action::Func80ADA8C0, 5.0, 5));
    assert_eq!((s.collider.base.col_type, s.collider.base.ac_flags & AC_HARD), (COL_MATERIAL_METAL, AC_HARD));
    // Hit then, she isn't hurt.
    hit(&mut w, m, 2, 0);
    update(&mut w, m);
    assert_eq!((po(&w, m).action, po(&w, m).actor.col_chk_info.health), (Action::Func80ADA8C0, 10));
}

#[test]
fn meg_hurt_takes_her_fakes_with_her_and_comes_back() {
    let Some(a) = assets() else { return };
    let (mut w, hs) = ring(&a);
    let [m, fakes @ ..] = hs;
    // A sword (reaction 0xE) in the ring does nothing until the fakes are gone...
    hit(&mut w, m, 2, 0xE);
    update(&mut w, m);
    assert_eq!((po(&w, m).action, po(&w, m).unk_19c, po(&w, m).actor.col_chk_info.health), (Action::Func80ADB770, 3, 10));
    // ...an arrow (0) hurts: 2 of her 10, red, unhittable.
    hit(&mut w, m, 2, 0);
    idle(&mut w, 1);
    let s = po(&w, m);
    assert_eq!((s.action, s.actor.col_chk_info.health, s.unk_199 & 0xB), (Action::Func80ADAAA4, 8, 0));
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_DAMAGE), 1);
    idle(&mut w, 1);
    assert!(fakes.iter().all(|&h| po(&w, h).action == Action::Func80ADAAA4));
    // The damage animation over, all four go (func_80AD9C24)...
    until(&mut w, 30, "hidden", |w| hs.iter().all(|&h| po(w, h).action == Action::Func80ADB338 && !po(w, h).drawn));
    // ...for 100 frames with Link near, and are back at quarter turns.
    let left = po(&w, m).unk_19c as usize;
    idle(&mut w, left);
    let s = po(&w, m);
    assert_eq!((s.action, s.drawn, s.unk_22e[3]), (Action::Func80ADAE6C, true, 0));
    assert_eq!(s.actor.shape_rot.y.wrapping_sub(s.actor.yaw_towards_player) & 0x3FFF, 0);
    idle(&mut w, 1);
    for (i, h) in fakes.into_iter().enumerate() {
        assert_eq!(po(&w, h).action, Action::Func80ADAE6C);
        assert_eq!(po(&w, h).actor.shape_rot.y, po(&w, m).actor.shape_rot.y.wrapping_add(((i as i32 + 1) * 0x4000) as i16));
    }
    until(&mut w, 30, "the ring again", |w| hs.iter().all(|&h| po(w, h).action == Action::Func80ADB770));

    // Link over 600 from her place: they all go.
    w.place_player(Vec3::new(119.0, 372.0, -900.0), 0);
    update(&mut w, m);
    assert_eq!(po(&w, m).action, Action::Func80ADB338);
    // And stay gone: unk_19C back to 100.
    idle(&mut w, 110);
    assert_eq!((po(&w, m).action, po(&w, m).unk_19c), (Action::Func80ADB338, 100));
}

// Joelle, Beth and Amy.

/// Room 12's middle, where Joelle waits, and its floor.
const JOELLES: Vec3 = Vec3::new(-632.0, 827.0, -3440.0);

/// Joelle waiting in room 12 (`func_80ADBBF4`), Link 300 east of her, and `unk_199` as it is there.
fn joelle(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let (mut w, h) = one(a, 12, 0x11D, Vec3::new(-707.0, 850.0, -3380.0), JOELLES + Vec3::X * 300.0);
    until(&mut w, 200, "waiting", |w| po(w, h).action == Action::Func80ADBBF4);
    (w, h)
}

/// Link `dist` from her along x, at her height's floor.
fn link_from(w: &mut PlayState, h: ActorHandle, dist: f32) {
    let p = po(w, h).actor.world_pos;
    w.place_player(Vec3::new(p.x + dist, 827.0, p.z), 0);
}

#[test]
fn joelle_comes_out_of_her_painting_and_waits_for_link() {
    let Some(a) = assets() else { return };
    let (mut w, h) = one(&a, 12, 0x11D, Vec3::new(-707.0, 850.0, -3380.0), JOELLES + Vec3::X * 300.0);
    let s = po(&w, h);
    assert_eq!((s.unk_194, s.switch_flag(), s.action, s.unk_22e[3], s.actor.navi_enemy_id), (JOELLE, 0x1D, Action::Func80ADB9F0, 0, 0x51));
    uncull(&mut w);
    // func_80ADB9F0: the 30 frames at half speed: fading in, its sound at frame 1.
    idle(&mut w, 30);
    let s = po(&w, h);
    let want = 255.0 * s.skel.cur_frame / 29.0;
    assert!((14.5..=15.0).contains(&s.skel.cur_frame) && (s.unk_22e[3] as f32 - want).abs() < 1.0, "{}", s.unk_22e[3]);
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_APPEAR), 1);
    let out = draw(&w);
    assert_eq!((count(&out.xlu, keys::bake(&sisters::body_bake(JOELLE, true))), count(&out.xlu, keys::bake(sisters::limb11_bake(true)))), (1, 1));
    assert_eq!(count(&out.opa, keys::bake(&sisters::body_bake(JOELLE, false))), 0);
    // func_80AD9F90: to (-632, -3440) at 5, about 832 up; there she waits, hittable.
    until(&mut w, 60, "off", |w| po(w, h).action == Action::Func80ADBB6C);
    assert_eq!((po(&w, h).actor.home_pos.x, po(&w, h).actor.home_pos.z), (-632.0, -3440.0));
    until(&mut w, 60, "there", |w| po(w, h).action == Action::Func80ADBBF4);
    let p = po(&w, h).actor.world_pos;
    assert!(Vec3::new(p.x, 827.0, p.z).distance(JOELLES) < 10.0);
    assert_eq!((po(&w, h).unk_199, po(&w, h).unk_22e[3]), (0x3F, 255));
    idle(&mut w, 40);
    assert!((po(&w, h).actor.world_pos.y - 832.0).abs() < 6.0);
    assert_eq!(po(&w, h).action, Action::Func80ADBBF4);
    // Drawn whole, her torch and one flame of her trail.
    let out = draw(&w);
    assert_eq!((count(&out.opa, keys::bake(&sisters::body_bake(JOELLE, false))), count(&out.opa, keys::bake(sisters::limb11_bake(false))), count(&out.opa, keys::bake(sisters::TORCH_BAKE))), (1, 1, 1));
    assert_eq!(count(&out.xlu, keys::bake(FLAME_BAKE)), 1);
    // Within 240: func_80AD93C4.
    link_from(&mut w, h, 230.0);
    idle(&mut w, 1);
    assert_eq!(po(&w, h).action, Action::Func80ADA530);
}

#[test]
fn she_closes_in_spins_and_falls_back_from_a_hit() {
    let Some(a) = assets() else { return };
    let (mut w, h) = joelle(&a);
    link_from(&mut w, h, 190.0);
    idle(&mut w, 2);
    // func_80ADA530 under 200: func_80ADA6A0; under 160: func_80AD944C, metal, 7 * 3 + 3 frames.
    assert_eq!(po(&w, h).action, Action::Func80ADA6A0);
    link_from(&mut w, h, 150.0);
    idle(&mut w, 1);
    let s = po(&w, h);
    assert_eq!((s.action, s.unk_19a, s.actor.speed_xz, s.collider.base.col_type), (Action::Func80ADA7F0, 24, 0.0, COL_MATERIAL_METAL));
    // Each frame 384 * (24 - unk_19A) more: the first 384.
    let yaw = po(&w, h).actor.shape_rot.y;
    idle(&mut w, 1);
    assert_eq!(po(&w, h).actor.shape_rot.y, yaw.wrapping_add(384));
    // Hit while she spins: nothing.
    hit(&mut w, h, 2, 0xE);
    idle(&mut w, 1);
    assert_eq!((po(&w, h).action, po(&w, h).actor.col_chk_info.health), (Action::Func80ADA7F0, 10));
    idle(&mut w, 22);
    let s = po(&w, h);
    assert_eq!((s.action, s.actor.speed_xz, s.actor.world_rot.y), (Action::Func80ADA8C0, 5.0, s.actor.yaw_towards_player));
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_ROLL), 2);
    // Up to eight flames behind her.
    idle(&mut w, 1);
    assert_eq!(po(&w, h).unk_198, 8);
    // Her cylinder hitting (EnPoSisters_Update): func_80AD9568, back the other way, soft again.
    po_mut(&mut w, h).collider.base.at_flags |= AT_HIT;
    update(&mut w, h);
    let s = po(&w, h);
    assert_eq!((s.action, s.collider.base.col_type, s.collider.base.ac_flags & AC_HARD), (Action::Func80ADA9E8, COL_MATERIAL_HIT3, 0));
    assert_eq!(s.actor.world_rot.y, s.actor.yaw_towards_player.wrapping_add(i16::MIN));
    // 5 slowing 0.1 a frame: about 50 frames, then wandering again.
    let n = until(&mut w, 60, "over it", |w| po(w, h).action == Action::Func80ADA530);
    assert!((48..=51).contains(&n), "{n}");
}

#[test]
fn hurt_she_flees_and_vanishes_at_a_wall() {
    let Some(a) = assets() else { return };
    let (mut w, h) = joelle(&a);
    hit(&mut w, h, 2, 0xE);
    idle(&mut w, 1);
    let s = po(&w, h);
    // func_80AD95D8: thrown at 10, slowing 0.5 from the same frame; red for 16.
    assert_eq!((s.action, s.actor.col_chk_info.health, s.actor.speed_xz), (Action::Func80ADAAA4, 8, 9.5));
    assert_eq!((s.actor.color_filter_timer, s.unk_199 & 0xB), (16, 0));
    until(&mut w, 30, "fleeing", |w| po(w, h).action == Action::Func80ADAC70);
    // func_80AD96A4: 5 loops at 5, facing Link as she goes.
    let s = po(&w, h);
    assert_eq!((s.unk_19a, s.unk_199 & 0xB), (5, 0xB));
    assert_eq!(s.actor.shape_rot.y, s.actor.world_rot.y.wrapping_add(i16::MIN));
    // At a wall: func_80AD9718: unhittable, gone in the appear animation at 1.5.
    po_mut(&mut w, h).actor.bg_check_flags |= BGCHECKFLAG_WALL;
    update(&mut w, h);
    let s = po(&w, h);
    assert_eq!((s.action, s.unk_19c, s.unk_199 & 5), (Action::Func80ADAD54, 100, 0));
    // Alpha 0 as the animation gets to its end, over the frame after.
    until(&mut w, 40, "gone", |w| po(w, h).action != Action::Func80ADAD54);
    let s = po(&w, h);
    assert_eq!(s.unk_22e[3], 0);
    // Magic and nuts only.
    assert_eq!((s.action, s.collider.info.ac_dmg_info.dmg_flags), (Action::Func80ADA530, DMG_MAGIC_ICE | DMG_MAGIC_FIRE | DMG_DEKU_NUT));
    // Invisible but for her torch and flame.
    let out = draw(&w);
    assert_eq!((count(&out.opa, keys::bake(&sisters::body_bake(JOELLE, false))), count(&out.opa, keys::bake(sisters::TORCH_BAKE))), (0, 1));
    // func_80ADC034: 100 frames, and she appears.
    let n = until(&mut w, 110, "back", |w| po(w, h).action == Action::Func80ADAE6C);
    assert!((99..=101).contains(&n), "{n}");
    // A nut (reaction 0xF) would have done it too.
    po_mut(&mut w, h).action = Action::Func80ADA530;
    hit(&mut w, h, 0, 0xF);
    update(&mut w, h);
    assert_eq!((po(&w, h).action, po(&w, h).actor.col_chk_info.health), (Action::Func80ADAE6C, 8));
}

#[test]
fn targeted_for_twenty_frames_she_vanishes() {
    let Some(a) = assets() else { return };
    let (mut w, h) = joelle(&a);
    po_mut(&mut w, h).unk_197 = 20;
    for i in 0..20 {
        assert_eq!(po(&w, h).unk_197, 20 - i);
        assert_eq!(po(&w, h).action, Action::Func80ADBBF4);
        po_mut(&mut w, h).actor.is_targeted = true;
        update(&mut w, h);
    }
    assert_eq!(po(&w, h).action, Action::Func80ADAD54);
    assert_eq!(sfx(&w, sisters::NA_SE_EN_PO_DISAPPEAR), 1);
}

#[test]
fn each_beaten_sister_lights_her_torch() {
    let Some(a) = assets() else { return };
    let floor = Vec3::new(1992.0, 463.0, -1440.0);
    for (sister, flag, room, at) in [(MEG, 0x1C, LOBBY, None), (JOELLE, 0x1D, 12, Some(JOELLES)), (BETH, 0x1E, 13, Some(Vec3::new(752.0, 827.0, -3440.0))), (AMY, 0x1F, 16, Some(floor))] {
        let (mut w, h) = match at {
            None => {
                let (w, hs) = ring(&a);
                (w, hs[0])
            }
            Some(p) => {
                let (mut w, h) = one(&a, room, flag as i16 + ((sister as i16) << 8), p + Vec3::Y * 20.0, p + Vec3::X * 60.0);
                until(&mut w, 200, "out", |w| matches!(po(w, h).action, Action::Func80ADBBF4 | Action::Func80ADA530));
                (w, h)
            }
        };
        assert!(!w.flags.get_switch(flag) && w.flags.get_switch(0x1B));
        w.env_ctx.light_setting_override = 4;
        // The last of her health: Enemy_StartFinishingBlow, her cry.
        po_mut(&mut w, h).actor.col_chk_info.health = 2;
        hit(&mut w, h, 2, 0);
        idle(&mut w, 1);
        assert_eq!((po(&w, h).action, sfx(&w, sisters::NA_SE_EN_PO_SISTER_DEAD)), (Action::Func80ADAAA4, 1), "{sister}");
        // func_80AD99D4: one-point 3190 on her (CAM_SET_FOREST_DEFEAT_POE: Camera_Demo6).
        until(&mut w, 40, "dying", |w| po(w, h).action == Action::Func80ADAFC0);
        assert_eq!(one_points(&w), [3190]);
        let dying = po(&w, h).actor.world_pos;
        idle(&mut w, 1);
        let cam = w.camera(w.active_cam_id).unwrap();
        assert_eq!(cam.fov, 60.0);
        assert!((cam.at - dying).distance(Vec3::Y * 20.0) < 1.0, "{} {dying}", cam.at);
        assert!((cam.eye.distance(cam.at) - 200.0).abs() < 1.0);
        assert!(w.player_in_cs_mode());
        // Burning from frame 8, shrinking from 16: 0.007 by 0.001, 7 or 8 frames; then
        // func_80ADB17C, 64 frames, over her torch from the 32nd.
        idle(&mut w, 8);
        let out = draw(&w);
        assert_eq!((count(&out.opa, keys::mesh(sisters::OBJECT, "gPoSistersBurnDL")), count(&out.opa, keys::bake(&sisters::body_bake(sister, false)))), (1, 0));
        until(&mut w, 30, "her flame", |w| po(w, h).action == Action::Func80ADB17C);
        until(&mut w, 40, "at her torch", |w| po(w, h).unk_19a == 32);
        assert_eq!(po(&w, h).actor.world_pos, sisters::D_80ADD7A4[sister as usize]);
        assert!(!w.flags.get_switch(flag));
        idle(&mut w, 32);
        assert!(gone(&w, h));
        assert!(w.flags.get_switch(flag));
        assert_eq!(w.env_ctx.light_setting_override, LIGHT_SETTING_OVERRIDE_NONE);
        assert_eq!((sfx(&w, NA_SE_EV_FLAME_IGNITION) > 0, sfx(&w, NA_SE_SY_CORRECT_CHIME)), (true, 1));
        // Meg's 0x1B cleared: the lift may rise. Her fakes are gone.
        assert_eq!(w.flags.get_switch(0x1B), sister != MEG);
        idle(&mut w, 2);
        assert!(all::<EnPoSisters>(&w).is_empty());
        // Camera_Demo6 let Link go past its 55th frame and is over past its 90th.
        assert!(!one_points(&w).contains(&3190) || w.active_cam_id != CAM_ID_MAIN);
        until(&mut w, 200, "over", |w| w.active_cam_id == CAM_ID_MAIN && !w.player_in_cs_mode());
    }
}

// Bg_Po_Event: the paintings.

const PAINTINGS_12: [Vec3; 3] = [Vec3::new(-707.0, 1308.0, -3380.0), Vec3::new(-1302.0, 1107.0, -3384.0), Vec3::new(-866.0, 1091.0, -3252.0)];

/// Room 12's three paintings by index, the Poe in the first, Link out of their way.
fn paintings(a: &Arc<GameAssets>) -> (PlayState, [ActorHandle; 3]) {
    let mut w = temple(a, 12, &[0x1B], JOELLES);
    let hs = [0, 1, 2].map(|i| all::<BgPoEvent>(&w).into_iter().find(|&h| ev(&w, h).index == i).expect("a painting"));
    event::statics(&mut w).puzzle_state = 0;
    for h in hs {
        let p = ev_mut(&mut w, h);
        p.action = Some(Ev::PaintingEmpty);
        p.timer = 0;
    }
    (w, hs)
}

#[test]
fn three_paintings_in_a_ring_and_the_poe_in_one() {
    let Some(a) = assets() else { return };
    let (mut w, [p0, p1, p2]) = paintings(&a);
    // BgPoEvent_InitPaintings: 0 spawns 1, 1 spawns 2, each turned half round; 0 closes the ring.
    for (h, pos, yaw) in [(p0, PAINTINGS_12[0], -16384), (p1, PAINTINGS_12[1], 16384), (p2, PAINTINGS_12[2], -16384)] {
        let p = ev(&w, h);
        assert_eq!((p.actor.home_pos, p.actor.shape_rot.y, p.ty, p.switch_flag()), (pos, yaw, event::PAINTING_JOELLE, 0x1D));
    }
    let links = |h| (ev(&w, h).actor.parent, ev(&w, h).actor.child);
    assert_eq!([links(p0), links(p1), links(p2)], [(Some(p2), Some(p1)), (Some(p0), Some(p2)), (Some(p1), Some(p0))]);
    // The first's: 255 down by 20 to below 0 (13 frames), then 1000 frames there.
    update(&mut w, p0);
    assert_eq!((ev(&w, p0).action, ev(&w, p0).timer), (Some(Ev::PaintingAppear), 255));
    for _ in 0..13 {
        update(&mut w, p0);
        update(&mut w, p1);
    }
    assert_eq!((ev(&w, p0).action, ev(&w, p0).timer, ev(&w, p1).action), (Some(Ev::PaintingPresent), 1000, Some(Ev::PaintingEmpty)));
    // Its time up, it goes, laughing, to a neighbour.
    ev_mut(&mut w, p0).timer = 1;
    update(&mut w, p0);
    assert_eq!((ev(&w, p0).action, sfx(&w, sisters::NA_SE_EN_PO_LAUGH)), (Some(Ev::PaintingVanish), 1));
    for _ in 0..13 {
        update(&mut w, p0);
    }
    assert_eq!(ev(&w, p0).action, Some(Ev::PaintingEmpty));
    assert!([1, 2].contains(&event::statics(&mut w).puzzle_state));

    // Loaded with Joelle beaten: none.
    let w = temple(&a, 12, &[0x1B, 0x1D], JOELLES);
    assert!(all::<BgPoEvent>(&w).is_empty());
}

#[test]
fn the_poe_leaves_when_link_comes_near() {
    let Some(a) = assets() else { return };
    let (mut w, [p0, ..]) = paintings(&a);
    ev_mut(&mut w, p0).action = Some(Ev::PaintingPresent);
    ev_mut(&mut w, p0).timer = 1000;
    let at = PAINTINGS_12[0];
    // 160 off in front, not aiming: it stays.
    w.place_player(at + Vec3::new(-160.0, -40.0, 0.0), 0x4000);
    update(&mut w, p0);
    assert_eq!((ev(&w, p0).action, ev(&w, p0).timer), (Some(Ev::PaintingPresent), 999));
    // 140 off but 60 above it (yDistToPlayer 50 or more): it stays; no higher than it, it goes.
    w.place_player(at + Vec3::new(-140.0, 60.0, 0.0), 0x4000);
    update(&mut w, p0);
    assert_eq!(ev(&w, p0).action, Some(Ev::PaintingPresent));
    w.place_player(at + Vec3::new(-140.0, 0.0, 0.0), 0x4000);
    update(&mut w, p0);
    assert_eq!((ev(&w, p0).action, ev(&w, p0).timer), (Some(Ev::PaintingVanish), 0));
    // The last one left has nowhere to go.
    let p = ev_mut(&mut w, p0);
    (p.action, p.actor.parent, p.actor.child) = (Some(Ev::PaintingPresent), None, None);
    update(&mut w, p0);
    assert_eq!(ev(&w, p0).action, Some(Ev::PaintingPresent));
}

#[test]
fn shot_paintings_burn_and_the_last_lets_joelle_out() {
    let Some(a) = assets() else { return };
    let (mut w, [p0, p1, p2]) = paintings(&a);
    // Out of BgPoEvent_PaintingPresent's 150 round them all.
    w.place_player(JOELLES + Vec3::Z * 1000.0, 0);
    let shoot = |w: &mut PlayState, h| {
        let p = ev_mut(w, h);
        p.action = Some(Ev::PaintingPresent);
        p.timer = 1000;
        p.collider.base.ac_flags |= AC_HIT;
        update(w, h);
    };
    // The canvas: 50 by 66, at arrows only.
    let e = &ev(&w, p0).collider.elements;
    assert_eq!(e[0].info.ac_dmg_info.dmg_flags, 0x1F820);
    let (lo, hi) = e.iter().flat_map(|e| e.dim.vtx).fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(v), h.max(v)));
    assert!((hi - lo).distance(Vec3::new(0.0, 66.0, 50.0)) < 0.1, "{}", hi - lo);

    shoot(&mut w, p0);
    // Out of the ring; the Poe in one of the others; one-point 3160 for 35.
    assert_eq!((ev(&w, p0).action, ev(&w, p0).timer), (Some(Ev::PaintingBurn), 20));
    assert_eq!((ev(&w, p0).actor.parent, ev(&w, p0).actor.child), (None, None));
    assert_eq!(((ev(&w, p1).actor.parent, ev(&w, p1).actor.child), (ev(&w, p2).actor.parent, ev(&w, p2).actor.child)), ((None, Some(p2)), (Some(p1), None)));
    assert!([1, 2].contains(&event::statics(&mut w).puzzle_state));
    assert_eq!(one_points(&w), [3160]);
    assert!(all::<EnPoSisters>(&w).is_empty());
    // 20 frames of flames, then not drawn, gone below -60.
    for _ in 0..20 {
        update(&mut w, p0);
    }
    assert!(!ev(&w, p0).drawn);
    for _ in 0..60 {
        update(&mut w, p0);
    }
    assert!(!ev(&w, p0).actor.killed);
    update(&mut w, p0);
    assert!(ev(&w, p0).actor.killed);

    shoot(&mut w, p1);
    assert_eq!(event::statics(&mut w).puzzle_state, 2);
    assert!(all::<EnPoSisters>(&w).is_empty());
    shoot(&mut w, p2);
    // BgPoEvent_NextPainting false: Joelle, 40 under it, with its flag.
    let j = all::<EnPoSisters>(&w);
    assert_eq!(j.len(), 1);
    let s = po(&w, j[0]);
    assert_eq!((s.unk_194, s.switch_flag(), s.actor.home_pos), (JOELLE, 0x1D, PAINTINGS_12[2] - Vec3::Y * 40.0));
    assert_eq!(sfx(&w, NA_SE_SY_CORRECT_CHIME), 1);
}

// Bg_Po_Event: Amy's blocks.

/// Room 16's floor by the door, off the blocks' places.
const AMYS: Vec3 = Vec3::new(1760.0, 463.0, -1700.0);

/// Room 16's four blocks by index, the fifth, and the painting.
fn blocks(a: &Arc<GameAssets>) -> (PlayState, [ActorHandle; 4], ActorHandle, ActorHandle) {
    let w = temple(a, 16, &[0x1B], AMYS);
    let find = |ty: u8, i: u8| all::<BgPoEvent>(&w).into_iter().find(|&h| ev(&w, h).ty == ty && ev(&w, h).index == i).expect("a block");
    let four = [0, 1, 2, 3].map(|i| find(event::BLOCK_AMY, i));
    let fifth = find(event::BLOCK_BETH, 0);
    let painting = find(event::PAINTING_AMY, 0);
    (w, four, fifth, painting)
}

/// The five at rest on the floor for the first time.
fn fallen(a: &Arc<GameAssets>) -> (PlayState, [ActorHandle; 4], ActorHandle, ActorHandle) {
    let (mut w, four, fifth, painting) = blocks(a);
    ev_mut(&mut w, painting).collider.base.ac_flags |= AC_HIT;
    update(&mut w, painting);
    until(&mut w, 200, "fallen", |w| four.iter().chain([&fifth]).all(|&h| ev(w, h).action == Some(Ev::BlockIdle)));
    until(&mut w, 200, "Link free", |w| !w.player_in_cs_mode());
    (w, four, fifth, painting)
}

#[test]
fn amys_blocks_wait_for_her_painting_and_fall() {
    let Some(a) = assets() else { return };
    let (mut w, four, fifth, painting) = blocks(&a);
    // BgPoEvent_InitBlocks: a ring of four, each a quarter turn on; all up at 833.
    for i in 0..4 {
        let b = ev(&w, four[i]);
        assert_eq!((b.actor.parent, b.actor.child), (Some(four[(i + 3) % 4]), Some(four[(i + 1) % 4])));
        assert_eq!((b.actor.shape_rot.z, b.actor.world_pos.y), ((i as i32 * -0x4000) as i16, 833.0));
    }
    assert_eq!((ev(&w, fifth).actor.parent, ev(&w, fifth).actor.child), (None, None));
    // Link off them all (over 50): 0x1F. Under the third, its bit goes.
    idle(&mut w, 1);
    assert_eq!(event::statics(&mut w).puzzle_state, 0x1F);
    let under = ev(&w, four[2]).actor.world_pos;
    w.place_player(Vec3::new(under.x, 463.0, under.z), 0);
    idle(&mut w, 1);
    assert_eq!(event::statics(&mut w).puzzle_state, 0x1B);
    w.place_player(AMYS, 0);
    // BgPoEvent_AmyWait: the painting shot: 0x3F: 45 frames (one-point 3150), then they fall.
    ev_mut(&mut w, painting).collider.base.ac_flags |= AC_HIT;
    update(&mut w, painting);
    assert_eq!(ev(&w, painting).action, Some(Ev::AmyPuzzle));
    until(&mut w, 3, "shaking", |w| four.iter().chain([&fifth]).all(|&h| ev(w, h).action == Some(Ev::BlockShake)));
    assert_eq!(one_points(&w), [3150]);
    let n = until(&mut w, 60, "falling", |w| ev(w, fifth).action == Some(Ev::BlockFall));
    assert!((44..=45).contains(&n), "{n}");
    // 1 + 2 + .. + 28 = 406 is the first past 400.
    let n = until(&mut w, 40, "down", |w| ev(w, fifth).action == Some(Ev::BlockIdle));
    assert!((27..=28).contains(&n), "{n}");
    idle(&mut w, 1);
    assert_eq!(ev(&w, fifth).actor.world_pos.y, 433.0);
    // Its landing: Interface_SetTimer(60), the first time without PLAYER_CSACTION_7.
    let st = *event::statics(&mut w);
    assert_eq!((st.blocks_at_rest, st.first_fall), (5, 1));
    assert!((59..=60).contains(&w.save.timer_seconds), "{}", w.save.timer_seconds);
}

#[test]
fn a_block_goes_twenty_at_a_push() {
    let Some(a) = assets() else { return };
    let (mut w, four, ..) = fallen(&a);
    let h = four[0];
    // Away from the other four: 1000 off, no walls (its own collision's not looked at).
    let bg = ev(&w, h).bg;
    let from = ev(&w, h).actor.world_pos;
    assert_eq!(event::statics(&mut w).blocks_at_rest, 5);
    // Link pushing north (func_8002DFA4).
    w.col.dyna.func_8002DFA4(bg, 2.0, i16::MIN);
    update(&mut w, h);
    assert_eq!((ev(&w, h).action, ev(&w, h).direction, event::statics(&mut w).blocks_at_rest), (Some(Ev::BlockPush), 1, 4));
    // The speed 0.1 more a frame: 0.1 * n(n+1)/2 past 20 at n = 20 (21.0).
    let mut n = 0;
    while ev(&w, h).action == Some(Ev::BlockPush) {
        w.col.dyna.set_unk_150(bg, 1.0);
        update(&mut w, h);
        n += 1;
        assert!(n < 40);
    }
    assert_eq!(n, 20);
    let b = ev(&w, h);
    assert!(b.actor.world_pos.distance(from - Vec3::Z * 20.0) < 0.01, "{}", b.actor.world_pos);
    assert_eq!((b.actor.home_pos.z, b.direction, b.actor.speed_xz), (b.actor.world_pos.z, 5, 0.0));
    assert_eq!((event::statics(&mut w).blocks_at_rest, w.col.dyna.unk_150(bg)), (5, 0.0));
    // The next push only after 5 frames of trying.
    for d in (0..5).rev() {
        w.col.dyna.set_unk_150(bg, 1.0);
        update(&mut w, h);
        assert_eq!((ev(&w, h).direction, w.col.dyna.unk_150(bg)), (d, 0.0));
    }
}

/// Where the four make the picture: `BgPoEvent_CheckBlock`: 0 to 1 is 60 along z, 1 to 2 60 back
/// along x, 2 to 3 60 back along z, 3 to 0 60 along x.
fn solve(w: &mut PlayState, four: &[ActorHandle; 4]) {
    for &h in four {
        let [x, z] = [[0.0, 0.0], [0.0, 60.0], [-60.0, 60.0], [-60.0, 0.0]][ev(w, h).index as usize];
        let b = ev_mut(w, h);
        b.actor.world_pos = Vec3::new(2000.0 + x, event::FLOOR_Y, -1450.0 + z);
        b.actor.home_pos = b.actor.world_pos;
    }
    let mut state = event::statics(w).puzzle_state;
    for &h in four {
        let b = ev(w, h);
        event::check_block(&mut state, b.index, b.actor.world_pos, ev(w, b.actor.child.unwrap()).actor.world_pos);
    }
    event::statics(w).puzzle_state = state;
}

#[test]
fn the_picture_whole_amy_comes() {
    let Some(a) = assets() else { return };
    let (mut w, four, fifth, painting) = fallen(&a);
    assert_ne!(event::statics(&mut w).puzzle_state, 0xF);
    solve(&mut w, &four);
    assert_eq!(event::statics(&mut w).puzzle_state, 0xF);
    // A block 1 off isn't in line.
    let mut state = 0xF;
    event::check_block(&mut state, 0, Vec3::new(2000.0, 0.0, -1450.0), Vec3::new(2001.0, 0.0, -1390.0));
    assert_eq!(state, 0xE);

    idle(&mut w, 1);
    assert!(four.iter().chain([&fifth]).all(|&h| ev(&w, h).action == Some(Ev::BlockSolved)));
    // The clock stopped; Amy in the middle of them, one-point 3170.
    assert_eq!(w.save.timer_state, TIMER_STATE_STOP);
    let amy = all::<EnPoSisters>(&w);
    assert_eq!(amy.len(), 1);
    let s = po(&w, amy[0]);
    assert_eq!((s.unk_194, s.switch_flag(), s.actor.home_pos), (AMY, 0x1F, Vec3::new(2030.0, 403.0, -1420.0)));
    assert_eq!(one_points(&w), [3170]);
    // They sink 64 at 2 a frame, and the painting goes with them.
    idle(&mut w, 40);
    assert!(all::<BgPoEvent>(&w).is_empty(), "{:?}", all::<BgPoEvent>(&w).len());
    assert!(gone(&w, painting));
    // Amy goes for Link at once, floating at his height.
    until(&mut w, 80, "Amy", |w| po(w, amy[0]).action == Action::Func80ADA530);
    assert_eq!((po(&w, amy[0]).actor.home_pos.x, po(&w, amy[0]).actor.home_pos.z), (1992.0, -1440.0));
}

#[test]
fn out_of_time_the_blocks_turn_and_fall_again() {
    let Some(a) = assets() else { return };
    let (mut w, four, fifth, _) = fallen(&a);
    let rot = ev(&w, four[1]).actor.shape_rot.z;
    w.save.timer_seconds = 0;
    w.save.timer_state = oot_game::save::TIMER_STATE_OFF;
    // BgPoEvent_BlockIdle with the five at rest: 0x10, then (Link free) 0x40: all of them.
    idle(&mut w, 2);
    assert!(four.iter().chain([&fifth]).all(|&h| ev(&w, h).action == Some(Ev::BlockReset)));
    assert_eq!((event::statics(&mut w).puzzle_state, event::statics(&mut w).blocks_at_rest), (0x40, 0));
    assert_eq!(sfx(&w, event::NA_SE_EV_BLOCK_RISING), 1);
    // Up 60 at 1 a frame, 16 frames' quarter turn, and down: the next of the picture, 70 seconds.
    until(&mut w, 85, "falling", |w| ev(w, fifth).action == Some(Ev::BlockFall));
    idle(&mut w, 1);
    assert_eq!((ev(&w, four[1]).index, ev(&w, four[3]).index, ev(&w, fifth).timer), (2, 0, 70));
    assert_eq!(ev(&w, four[1]).actor.shape_rot.z, rot.wrapping_sub(0x4000));
    until(&mut w, 40, "down", |w| four.iter().chain([&fifth]).all(|&h| ev(w, h).action == Some(Ev::BlockIdle)));
    assert_eq!(event::statics(&mut w).blocks_at_rest, 5);
    assert!((69..=70).contains(&w.save.timer_seconds));
    // The room left with the clock running: the fifth stops it (TIMER_STATE_STOP, off by the
    // frame's end: Interface_Draw).
    assert_ne!(w.save.timer_state, oot_game::save::TIMER_STATE_OFF);
    ev_mut(&mut w, fifth).actor.kill();
    idle(&mut w, 1);
    assert_eq!(w.save.timer_state, oot_game::save::TIMER_STATE_OFF);
    assert!(w.save.timer_seconds > 0);
}

#[test]
fn the_pack_has_what_they_draw() {
    let Some(a) = assets() else { return };
    for b in oot_actors::en_po_sisters::bakes().iter().chain(&event::bakes()) {
        assert!(a.pack.bake(&b.name).is_ok(), "{}", b.name);
    }
    for dl in ["gPoSistersBurnDL", "gPoSistersAmyBlockDL", "gPoSistersAmyBethBlockDL", "gPoSistersAmyPaintingDL"] {
        assert!(a.pack.mesh(sisters::OBJECT, dl).is_ok(), "{dl}");
    }
    // BgPoEvent_Draw: the environment's alpha 255 with the painting empty, 0 with the Poe in it.
    let (mut w, [p0, ..]) = paintings(&a);
    let p = ev_mut(&mut w, p0);
    (p.action, p.timer) = (Some(Ev::PaintingPresent), 1000);
    w.place_player(JOELLES + Vec3::X * 300.0, 0);
    uncull(&mut w);
    idle(&mut w, 1);
    let mut alphas: Vec<u8> = draw(&w).opa.iter().filter(|c| c.mesh == MeshKey::named(keys::bake(event::painting_bake(2)))).map(|c| c.params.segments.as_ref().unwrap().env[0x0B].unwrap()[3]).collect();
    alphas.sort();
    assert_eq!(alphas, [0, 255, 255]);
}
