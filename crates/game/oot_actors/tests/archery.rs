//! The horseback archery at the Gerudo's Fortress and Gerudo Valley's bridge jump (GAME-18), against
//! the C (`z_en_horse.c`, `z_parameter.c`, `z_play.c`, `z_horse.c`): the ride from its scene to its
//! end, the arrows and the score; the bow on B while riding; the jump over the broken bridge.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::en_horse::*;
use oot_game::actor_ctx::ActorHandle;
use oot_game::horse::{HORSE_PTYPE_1, HORSE_PTYPE_HORSEBACK_ARCHERY, actor_mount_horse};
use oot_game::item::{ITEM_BOW, ITEM_SWORD_MASTER};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, cs: u16) -> PlayState {
    let e = a.scenes.entrance_index(entrance).unwrap();
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    save.cutscene_index = cs;
    // gGerudoValleyIntroCs and gGerudoFortressIntroCs seen (EVENTCHKINF_B2, _B3).
    save.set_event_chk_inf(0xB2);
    save.set_event_chk_inf(0xB3);
    oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).unwrap()
}

fn tick(w: &mut PlayState) {
    w.tick_with(scripted_input(PadState::default(), PadState::default()));
}

/// Epona (not the fortress's own horse, `HORSE_HNI`).
fn horse(w: &PlayState) -> Option<(ActorHandle, &EnHorse)> {
    w.actors.all().into_iter().find_map(|h| w.actors.downcast::<EnHorse>(h).filter(|e| e.ty == HORSE_EPONA).map(|e| (h, e)))
}

#[test]
fn the_ride_runs_round_and_back_to_the_host() {
    let Some(a) = assets() else { return };
    // En_Ge1's entrance and cutscene index: Horse_SetupInCutscene's row for the fortress.
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", "gerudo-card", 0xFFF0);
    // (Her object loads.)
    for _ in 0..4 {
        tick(&mut w);
    }
    let (_, h) = horse(&w).expect("the ride's horse");
    assert_eq!((h.ty, h.actor.params, h.action), (HORSE_EPONA, HORSE_PTYPE_HORSEBACK_ARCHERY, ENHORSE_ACT_HBA));
    // Interface_InitHorsebackArchery.
    assert_eq!((w.save.minigame_state, w.save.minigame_score, w.interface_ctx.hba_ammo), (1, 0, 20));
    // En_Horse_Game_Check starts her past 90 frames; she runs by sHbaWaypoints: down to z -5055 at
    // up to 11 (0.4 a frame: her speed steps past it by less than that), round by x 3100, and back up
    // to z 360.
    let (mut started, mut min_z, mut min_x, mut top) = (0, 0.0f32, 9999.0f32, 0.0f32);
    let mut frames = 0;
    let (mut drew_bow, mut seen) = (false, Vec::new());
    while w.save.minigame_state == 1 {
        tick(&mut w);
        frames += 1;
        assert!(frames < 2500, "the ride doesn't end");
        if w.save.minigame_state != 1 {
            break;
        }
        let Some((_, h)) = horse(&w) else { continue };
        if h.hba_started != 0 && started == 0 {
            started = frames;
        }
        if started == 0 {
            assert_eq!(h.actor.world_pos.x, 3600.0);
            assert_eq!(h.actor.speed_xz, 0.0);
        }
        min_z = min_z.min(h.actor.world_pos.z);
        min_x = min_x.min(h.actor.world_pos.x);
        top = top.max(h.actor.speed_xz);
        if seen.last() != Some(&h.cur_race_waypoint) {
            seen.push(h.cur_race_waypoint);
        }
        // func_80083108: the bow on B.
        drew_bow |= w.save.equips.button_items[0] == ITEM_BOW;
    }
    // (Four frames went by above.)
    assert!((87..100).contains(&started), "{started}");
    assert_eq!(seen, [0, 1, 2, 3, 4, 5]);
    assert!((-5500.0..-5055.0).contains(&min_z) && (2900.0..3200.0).contains(&min_x), "{min_z} {min_x}");
    assert!((11.0..11.41).contains(&top), "{top}");
    assert!(drew_bow);
    // Play_Update: 1 to 3; Horse_SetupInGameplay takes it (0) and leaves Epona by the host at
    // ENTR_GERUDOS_FORTRESS_16.
    assert_eq!(w.save.minigame_state, 0);
    assert_eq!(Some(w.save.entrance_index), w.entrance_by_name("ENTR_GERUDOS_FORTRESS_16"));
    for _ in 0..4 {
        tick(&mut w);
    }
    let (_, h) = horse(&w).expect("Epona by the host");
    assert_eq!((h.actor.params, h.actor.room), (HORSE_PTYPE_1, -1));
    assert!((h.actor.world_pos - Vec3::new(3586.0, 1413.0, -402.0)).length() < 30.0, "{:?}", h.actor.world_pos);
}

#[test]
fn the_ride_ends_46_frames_after_the_last_arrow() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", "gerudo-card", 0xFFF0);
    // (Out of the entrance's fade.)
    for _ in 0..40 {
        tick(&mut w);
    }
    let quiver = w.save.ammo(ITEM_BOW);
    // Effect_Ss_Extra's points (interfaceCtx.unk_23C): added once, then cleared.
    w.interface_ctx.unk_23c = 100;
    tick(&mut w);
    tick(&mut w);
    assert_eq!((w.save.minigame_score, w.interface_ctx.unk_23c), (100, 0));
    // EnHorse_UpdateHorsebackArchery: hbaTimer to 46 with none left, then the way out.
    w.interface_ctx.hba_ammo = 0;
    let mut n = 0;
    while w.transition.trigger != oot_game::transition::TRANS_TRIGGER_START {
        tick(&mut w);
        n += 1;
        assert!(n < 60);
    }
    assert_eq!(n, 46);
    assert_eq!(Some(w.transition.next_entrance_index), w.entrance_by_name("ENTR_GERUDOS_FORTRESS_16"));
    assert_eq!(w.save.ammo(ITEM_BOW), quiver);
}

#[test]
fn an_arrow_from_the_saddle_is_one_of_the_twenty() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_GERUDOS_FORTRESS_0", "gerudo-card", 0xFFF0);
    let mut prev = PadState::default();
    let quiver = w.save.ammo(ITEM_BOW);
    // Once she runs: B held to draw, let go to shoot (the second B: the first takes the bow out).
    for i in 0..500 {
        let started = horse(&w).is_some_and(|(_, h)| h.hba_started != 0);
        let pad = PadState { button: if started && i % 40 < 25 { eng_input::pad::BTN_B } else { 0 }, ..Default::default() };
        w.tick_with(scripted_input(pad, prev));
        prev = pad;
        if w.save.minigame_state == 1 && w.interface_ctx.hba_ammo < 20 {
            break;
        }
    }
    assert_eq!((w.interface_ctx.hba_ammo, w.save.ammo(ITEM_BOW)), (19, quiver));
}

/// Gerudo Valley, Link on Epona at `pos` towards `yaw` at `speed`.
fn valley(a: &Arc<GameAssets>, preset: &str, pos: Vec3, yaw: i16, speed: f32) -> (PlayState, ActorHandle) {
    let mut w = enter(a, "ENTR_GERUDO_VALLEY_0", preset, 0);
    // (Out of the entrance's fade.)
    for _ in 0..40 {
        tick(&mut w);
    }
    let h = w.actor_spawn(oot_game::horse::ACTOR_EN_HORSE, pos, [0, yaw, 0], HORSE_PTYPE_1).unwrap();
    actor_mount_horse(&mut w, h);
    tick(&mut w);
    let e = w.actors.downcast_mut::<EnHorse>(h).unwrap();
    // (As galloping, not standing under him yet.)
    e.action = ENHORSE_ACT_MOUNTED_GALLOP;
    e.animation_idx = ENHORSE_ANIM_GALLOP;
    e.no_input_timer = 0;
    e.actor.world_pos = pos;
    e.actor.world_rot.y = yaw;
    e.actor.shape_rot.y = yaw;
    e.actor.speed_xz = speed;
    (w, h)
}

#[test]
fn riding_puts_the_bow_on_b() {
    let Some(a) = assets() else { return };
    let (mut w, _) = valley(&a, "gerudo-valley", Vec3::new(1500.0, 0.0, -100.0), 0x4000, 0.0);
    tick(&mut w);
    // func_80083108: the sword kept in buttonStatus[0], the C buttons disabled, HUD_VISIBILITY_A_B_MINIMAP.
    assert_eq!((w.save.equips.button_items[0], w.save.button_status[0]), (ITEM_BOW, ITEM_SWORD_MASTER));
    assert_eq!(w.save.hud_visibility_mode, 12);
    assert!(w.interface_ctx.riding);
}

#[test]
fn epona_jumps_the_broken_bridge() {
    let Some(a) = assets() else { return };
    // sBridgeJumps[0]: x 225 to 345, z -195 to -40, towards -0x4000 within 0x7D0, at 12.8 and up.
    let start = Vec3::new(330.0, 0.0, -117.0);
    let (mut w, h) = valley(&a, "gerudo-valley", start, -0x4000, 13.5);
    tick(&mut w);
    let e = w.actors.downcast::<EnHorse>(h).unwrap();
    assert_eq!((e.action, e.bridge_jump_idx, e.bridge_jump_timer), (ENHORSE_ACT_BRIDGE_JUMP, 0, 0));
    let from = e.bridge_jump_start;
    // Its first 29 frames across: x steps a thirtieth of the way each.
    for n in 1..30 {
        tick(&mut w);
        let e = w.actors.downcast::<EnHorse>(h).unwrap();
        assert_eq!(e.bridge_jump_timer, n);
        let want = from.x + (-270.0 - from.x) * n as f32 / 30.0;
        assert!((e.actor.world_pos.x - want).abs() < 1.0, "{n}: {} {want}", e.actor.world_pos.x);
    }
    assert_ne!(w.cs_ctx.state, 0, "the valley's script runs");
    // Landed on the far side, the ground at -52.
    let mut n = 0;
    while w.actors.downcast::<EnHorse>(h).unwrap().state_flags & ENHORSE_JUMPING != 0 {
        tick(&mut w);
        n += 1;
        assert!(n < 60);
    }
    let e = w.actors.downcast::<EnHorse>(h).unwrap();
    assert!(e.actor.world_pos.x < -240.0 && (e.actor.world_pos.y + 52.0).abs() < 12.0, "{:?}", e.actor.world_pos);

    // Not at 12.7, nor once the carpenters are free (the bridge is mended).
    for (preset, speed) in [("gerudo-valley", 12.0), ("gerudo-card", 13.5)] {
        let (mut w, h) = valley(&a, preset, start, -0x4000, speed);
        tick(&mut w);
        assert_ne!(w.actors.downcast::<EnHorse>(h).unwrap().action, ENHORSE_ACT_BRIDGE_JUMP, "{preset}");
    }
}
