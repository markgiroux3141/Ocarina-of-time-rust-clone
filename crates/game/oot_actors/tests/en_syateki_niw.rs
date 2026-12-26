//! `En_Syateki_Niw` (`z_en_syateki_niw.c`) against the C, in Kakariko (whose cuccos have its object):
//! the cutscene layer's own, and ones spawned as the Bowling Alley's lady does. Expected values are
//! worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::en_niw;
use oot_actors::en_syateki_niw::*;
use oot_game::actor_ctx::ActorHandle;
use oot_game::audio::sfx::SfxPos;
use oot_game::collision_check::{AC_HIT, MASS_IMMOVABLE};
use oot_game::effect::EFFECT_SS_DUST;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::transition::TRANS_TRIGGER_START;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Kakariko by day as a child; `cutscene` the save's cutscene index (0xFFF0: layer 4, an adult).
fn kakariko(a: &Arc<GameAssets>, cutscene: u16) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_KAKARIKO_VILLAGE_0").expect("entrance");
    let adult = cutscene != 0;
    let mut save = SaveContext::new(e, adult, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(if adult { "water-longshot" } else { "zora-sapphire" }).unwrap();
    // EVENTCHKINF_A3: the village's intro seen.
    save.set_event_chk_inf(0xA3);
    save.cutscene_index = cutscene;
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    w
}

/// One of `params` spawned 100 from Link, `scale` written after as `En_Bom_Bowl_Man` does.
fn spawned(w: &mut PlayState, params: i16, scale: f32) -> (ActorHandle, Vec3) {
    let link = w.actors.actor(w.player.unwrap()).unwrap().world_pos;
    let at = link + Vec3::new(100.0, 0.0, 0.0);
    let h = w.actor_spawn(ACTOR_EN_SYATEKI_NIW, at, [0; 3], params).expect("spawned");
    niw_mut(w, h).scale = scale;
    (h, at)
}

fn niw(w: &PlayState, h: ActorHandle) -> &EnSyatekiNiw {
    w.actors.downcast::<EnSyatekiNiw>(h).unwrap()
}
fn niw_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnSyatekiNiw {
    w.actors.downcast_mut::<EnSyatekiNiw>(h).unwrap()
}

/// `h`'s own sounds `id` (the village's cuccos cry too).
fn cries(w: &PlayState, h: ActorHandle, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|s| s.1 == id && s.2 == SfxPos::Actor(h)).count()
}

fn drawn(w: &PlayState, h: ActorHandle) -> DrawOut {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    out
}

#[test]
fn kakariko_s_is_heard_but_has_no_size() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0xFFF0);
    idle(&mut w, 5);
    let v: Vec<_> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<EnSyatekiNiw>(h).is_some()).collect();
    assert_eq!(v.len(), 1);
    let h = v[0];
    let o = niw(&w, h);
    assert_eq!((o.actor.home_pos.x, o.actor.home_pos.z, o.minigame_type), (-872.0, 405.0, SYATEKI_MINIGAME_ALLEY));
    // @bug (game): EnSyatekiNiw_SetupDefault's scale, which nobody set.
    assert_eq!((o.action, o.actor.scale), (Action::Default, Vec3::ZERO));
    assert!(cries(&w, h, NA_SE_EV_CHICKEN_CRY_N) >= 1);
}

#[test]
fn the_alley_s_hops_about_its_place() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, at) = spawned(&mut w, 1, 0.03);
    // EnSyatekiNiw_Init: 0.01 until its first action; not to be pushed; 10 by 20.
    let o = niw(&w, h);
    assert_eq!((o.actor.scale.x, o.actor.col_chk_info.mass, o.collider.dim.radius, o.collider.dim.height), (0.01, MASS_IMMOVABLE, 10, 20));
    idle(&mut w, 1);
    assert_eq!((niw(&w, h).actor.scale.x, niw(&w, h).action), (0.03, Action::Default));
    let (mut hopped, mut targets) = (false, 0);
    let mut last = at;
    for _ in 0..400 {
        idle(&mut w, 1);
        let o = niw(&w, h);
        hopped |= o.actor.velocity.y > 0.0;
        if o.target_pos != last {
            last = o.target_pos;
            targets += 1;
            // Rand_CenteredFloat(50) (25 each way) and 50 further; Rand_CenteredFloat(30) and 30.
            let d = o.target_pos - at;
            assert!((50.0..=75.0).contains(&d.x.abs()) && (30.0..=45.0).contains(&d.z.abs()), "{d}");
        }
    }
    assert!(hopped && targets >= 2, "{targets}");
    // A cluck on its first frame's end or the next, then each 300.
    assert_ne!(cries(&w, h, NA_SE_EV_CHICKEN_CRY_N), 0);
}

#[test]
fn hit_in_the_alley_it_smokes_100_frames() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, _) = spawned(&mut w, 1, 0.01);
    idle(&mut w, 2);
    let clean = drawn(&w, h);
    assert_eq!((clean.opa.len(), clean.xlu.len(), clean.opa[0].params.fog.is_some()), (1, 0, false));
    assert_eq!(clean.opa[0].mesh, eng_gfx::MeshKey::named(keys::bake(en_niw::BAKE)));
    niw_mut(&mut w, h).collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    let o = niw(&w, h);
    assert_eq!((o.soot_timer, o.movement_timer, o.cluck_timer, o.unk_alley_hit_byte), (100, 100, 30, 1));
    assert_eq!(cries(&w, h, NA_SE_EV_CHICKEN_CRY_A), 1);
    // The feathers the next frame: 20 asked for, 5 slots. Black with soot: func_80026230.
    idle(&mut w, 1);
    let out = drawn(&w, h);
    assert_eq!(out.xlu.len(), EN_SYATEKI_NIW_EFFECT_COUNT);
    assert_eq!(out.opa[0].params.fog, Some(oot_game::gbi::sp_fog_position([0, 0, 0, 255], 0, 4500)));
    let head = niw(&w, h).peck_timer;
    // Smoke every 4 frames.
    idle(&mut w, 8);
    assert!(w.effect_ss.table.iter().any(|e| e.life > -1 && e.ty == EFFECT_SS_DUST));
    assert!(niw(&w, h).peck_timer <= head);
    idle(&mut w, 91);
    assert_eq!(niw(&w, h).soot_timer, 0);
    assert!(drawn(&w, h).opa[0].params.fog.is_none());
}

#[test]
fn feathers_float_at_half() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, _) = spawned(&mut w, 1, 0.01);
    niw_mut(&mut w, h).spawn_feathers = true;
    idle(&mut w, 1);
    // Up at 2 to 3 and 0.15 slower a frame, @bug (game): sent up at 0.5 once under -0.5. Gone past
    // 40 to 59 frames.
    let mut sent_up = false;
    for _ in 0..39 {
        let before = niw(&w, h).effects[0].vel.y;
        idle(&mut w, 1);
        let e = niw(&w, h).effects[0];
        assert!(e.state == 1 && e.vel.y >= -0.5 && (0.008..=0.016).contains(&e.scale));
        sent_up |= before < 0.0 && e.vel.y == 0.5;
    }
    assert!(sent_up);
    idle(&mut w, 22);
    assert!(niw(&w, h).effects.iter().all(|e| e.state == 0));
}

#[test]
fn the_gallery_s_comes_for_link_when_shot() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, _) = spawned(&mut w, -3, 0.0);
    idle(&mut w, 1);
    // A negative type is 0; its own 0.01 kept.
    assert_eq!((niw(&w, h).minigame_type, niw(&w, h).actor.scale.x), (SYATEKI_MINIGAME_ARCHERY, 0.01));
    w.shooting_gallery_status = 10;
    niw_mut(&mut w, h).collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    let o = niw(&w, h);
    assert_eq!((o.action, o.is_falling, o.actor.gravity, o.cluck_timer), (Action::SetupArchery, true, -3.0, 30));
    // Its wings out, then for Link, who can't move: state 0, then 1, and 2 at once here, past the
    // gallery's counter (z over 100): over it at 5, gravity -0.3.
    idle(&mut w, 1);
    assert_eq!((niw(&w, h).action, niw(&w, h).right_wing_rot), (Action::Archery, Vec3::new(-10000.0, 10000.0, 6000.0)));
    idle(&mut w, 2);
    let o = niw(&w, h);
    assert!(o.actor.world_pos.z > 100.0);
    assert_eq!((o.archery_state, o.archery_animation_type, o.actor.speed_xz, o.actor.gravity), (2, 2, 2.0, -0.3));
    assert!((o.actor.velocity.y - 4.7).abs() < 1e-5);
    assert_ne!(w.actors.actor(w.player.unwrap()).unwrap().freeze_timer, 0);
}

#[test]
fn the_gallery_s_end_starts_the_scene_over() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, _) = spawned(&mut w, 0, 0.0);
    idle(&mut w, 1);
    w.shooting_gallery_status = 10;
    let o = niw_mut(&mut w, h);
    o.action = Action::Archery;
    // State 5's end: beside him, its timer out.
    o.archery_state = 5;
    o.archery_timer = 0;
    o.actor.world_pos.z += 200.0;
    idle(&mut w, 1);
    assert_eq!((niw(&w, h).archery_state, niw(&w, h).movement_timer, cries(&w, h, NA_SE_VO_LI_DOWN)), (6, 20, 1));
    idle(&mut w, 18);
    assert_eq!((niw(&w, h).action, w.shooting_gallery_status), (Action::Archery, 10));
    idle(&mut w, 1);
    assert_eq!((niw(&w, h).action, w.shooting_gallery_status), (Action::ExitArchery, 0));
    assert_eq!(w.transition.trigger, TRANS_TRIGGER_START);
    assert_eq!(w.transition.next_entrance_index, w.save.entrance_index);
}

#[test]
fn running_off_it_is_gone_in_100_frames() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let (h, _) = spawned(&mut w, 1, 0.01);
    idle(&mut w, 1);
    // EnSyatekiNiw_SetupRemove (never the game's): not drawn.
    niw_mut(&mut w, h).action = Action::SetupRemove;
    assert!(drawn(&w, h).opa.is_empty());
    let o = niw_mut(&mut w, h);
    o.action = Action::Remove;
    o.movement_timer = 100;
    for _ in 0..101 {
        idle(&mut w, 1);
        if w.actors.downcast::<EnSyatekiNiw>(h).is_none_or(|o| o.actor.killed) {
            return;
        }
    }
    panic!("still there");
}
