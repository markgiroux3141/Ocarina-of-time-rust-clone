//! GAME-19 against the C: Ganon's Castle's own pieces (`ovl_Bg_Gnd_*`, `ovl_Bg_Gjyo_Bridge`,
//! `ovl_Bg_Heavy_Block`, `ovl_Demo_Kekkai`, `ovl_Object_Kankyo`'s beams, `ovl_Demo_6K`'s bridge and
//! seal, `ovl_Demo_Du`'s last two scenes), as the original places them (`ootx scene-info --scene
//! ganontika`, `ganon_tou`).
//!
//! Link enters on a `castle` save and the room changes to the one tested. Most tests run one actor's
//! update alone (`Actor_UpdateAll`'s call), with the pushes, hits and cues set for it: nothing is
//! walked or fought. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::{IVec3, Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::bg_gjyo_bridge::{self as bridge, BgGjyoBridge};
use oot_actors::bg_gnd_firemeiro::{self as firemeiro, BgGndFiremeiro};
use oot_actors::bg_gnd_iceblock::{self as iceblock, BgGndIceblock, next_action, next_square};
use oot_actors::bg_gnd_nisekabe::BgGndNisekabe;
use oot_actors::bg_gnd_soulmeiro::{self as soulmeiro, BgGndSoulmeiro};
use oot_actors::bg_heavy_block::{self as pillar, ACTOR_BG_HEAVY_BLOCK, BgHeavyBlock};
use oot_actors::demo_6k::{ACTOR_DEMO_6K, Demo6K, Demo6KAction, NA_SE_EN_GANON_FIRE_DEMO, gnd_magic_colors};
use oot_actors::demo_du::{ACTOR_DEMO_DU, CS_CHAMBERAFTERGANON_SUBSCENE_0, CS_CREDITS_SUBSCENE_0, DemoDu};
use oot_actors::demo_kekkai::{self as kekkai, DemoKekkai};
use oot_actors::mir_ray::MirRay;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{EVENTCHKINF_CREATED_RAINBOW_BRIDGE, SaveContext};

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at `entrance` on a `preset` save (`tweak`ed), put at `link` in room `room`.
fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, room: i8, link: Vec3, tweak: impl Fn(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    tweak(&mut save);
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
fn castle(a: &Arc<GameAssets>, room: i8, link: Vec3) -> PlayState {
    enter(a, "ENTR_INSIDE_GANONS_CASTLE_0", "castle", room, link, |_| ())
}

fn idle(w: &mut PlayState, n: usize) {
    press(w, PadState::default(), n);
}
fn press(w: &mut PlayState, p: PadState, n: usize) {
    for i in 0..n {
        w.tick_with(scripted_input(if i == 0 { PadState::default() } else { p }, p));
    }
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn only<T: ActorImpl + 'static>(w: &PlayState) -> ActorHandle {
    let v = all::<T>(w);
    assert_eq!(v.len(), 1);
    v[0]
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
fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}
/// What's drawn: how many in the opaque list, and in the translucent one.
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa.len(), out.xlu.len())
}
/// `cs_id` of the one-point cutscene over the main camera.
fn onepoint(w: &PlayState) -> Option<i16> {
    (1..4).filter_map(|i| w.camera(i)).map(|c| c.cs_id).find(|&i| i != 0)
}
/// A script running at `frame` with `action` on `channel` (frames 100 to 200).
fn cue(w: &mut PlayState, channel: usize, action: u16, frame: u16) {
    w.cs_ctx.state = 2;
    w.cs_ctx.frames = frame;
    w.cs_ctx.npc_actions = Default::default();
    w.cs_ctx.npc_actions[channel] = Some(CsCmdActorCue { action, start_frame: 100, end_frame: 200, rot: [0, 0x1000, 0], start_pos: IVec3::new(10, 20, 30), end_pos: IVec3::new(110, 20, 30), normal: IVec3::ZERO });
}
fn no_script(w: &mut PlayState) {
    w.cs_ctx.state = CS_STATE_IDLE;
    w.cs_ctx.npc_actions = Default::default();
}

#[test]
fn an_ice_block_s_squares() {
    // BgGndIceblock_SetNextPosition's switches, the other block nowhere near.
    let free = |_| false;
    let cases = [
        // North (yaw 0x8000, -z), south (0), east (0x4000, +x), west.
        (7, i16::MIN, Some(6)),
        (7, 0, Some(8)),
        (7, 0x4000, Some(17)),
        (7, -0x4000, Some(1)),
        (14, 0, Some(15)),
        (14, i16::MIN, Some(13)),
        (14, 0x4000, Some(18)),
        (14, -0x4000, Some(2)),
        (15, -0x4000, Some(8)),
        // No case: it stays.
        (6, 0, None),
        (8, 0, None),
        (7, 0x2000, None),
    ];
    for (from, yaw, to) in cases {
        assert_eq!(next_square(from, yaw, free), to, "{from} along {yaw:#x}");
    }
    // The hole filled (a block on 8): on over it.
    assert_eq!(next_square(7, 0, |s| s == 8), Some(9));
    assert_eq!(next_square(15, -0x4000, |s| s == 8), Some(3));
    // The other block on 17: 18 doesn't go north.
    assert_eq!(next_square(18, i16::MIN, |s| s == 17), None);
    // Off the ice: 0, 1, 5, 13, 16, 20, 21; the hole: 8.
    for s in 0..22 {
        let want = match s {
            0 | 1 | 5 | 13 | 16 | 20 | 21 => iceblock::Action::Fall,
            8 => iceblock::Action::Hole,
            _ => iceblock::Action::Idle,
        };
        assert_eq!(next_action(s), want, "square {s}");
    }
}

#[test]
fn an_ice_block_slides_falls_and_comes_back() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 3, Vec3::new(2912.0, -320.0, -500.0));
    let h = all::<BgGndIceblock>(&w).into_iter().find(|&h| pos(&w, h).x == 2792.0).expect("the block at 2792");
    assert_eq!(w.actors.actor(h).unwrap().params, 0);
    let push = |w: &mut PlayState, yaw: i16| {
        let bg = get::<BgGndIceblock>(w, h).bg;
        w.col.dyna.func_8002DFA4(bg, 2.0, yaw);
        update(w, h);
    };
    // From square 7 west to 1: x 2552 + 0, z -540 - 4 * 120.
    push(&mut w, -0x4000);
    let b = get::<BgGndIceblock>(&w, h);
    assert_eq!((b.action, b.target_pos.x, b.target_pos.z), (iceblock::Action::Slide, 2552.0, -1020.0));
    // Half a unit faster a frame, to 10: 240 in 0.5 + 1 + .. + 10 (105 over 20) and 14 more.
    updates(&mut w, h, 33);
    assert_eq!(get::<BgGndIceblock>(&w, h).action, iceblock::Action::Slide);
    update(&mut w, h);
    // Off the ice: 300 down by 1, 2, 3 ..: 24 frames; 100 under its place, then 1 a frame up.
    assert_eq!((get::<BgGndIceblock>(&w, h).action, pos(&w, h)), (iceblock::Action::Fall, Vec3::new(2552.0, -320.0, -1020.0)));
    updates(&mut w, h, 24);
    assert_eq!((get::<BgGndIceblock>(&w, h).action, pos(&w, h)), (iceblock::Action::Reset, Vec3::new(2792.0, -420.0, -1020.0)));
    updates(&mut w, h, 100);
    assert_eq!((get::<BgGndIceblock>(&w, h).action, pos(&w, h).y), (iceblock::Action::Idle, -320.0));
    // Home again: the same push works. Into the hole (south): 100 down, there for good.
    push(&mut w, 0);
    let b = get::<BgGndIceblock>(&w, h);
    assert_eq!((b.action, b.target_pos.x, b.target_pos.z), (iceblock::Action::Slide, 2792.0, -780.0));
    for _ in 0..200 {
        update(&mut w, h);
    }
    assert_eq!((get::<BgGndIceblock>(&w, h).action, pos(&w, h)), (iceblock::Action::Idle, Vec3::new(2792.0, -420.0, -780.0)));
}

#[test]
fn the_fire_trial_s_platform_shakes_then_sinks() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 14, Vec3::new(-1224.0, 60.0, -2919.0));
    let h = only::<BgGndFiremeiro>(&w);
    let top = get::<BgGndFiremeiro>(&w, h).init_pos;
    assert_eq!(top, Vec3::new(-1224.0, 0.0, -2919.0));
    let bg = get::<BgGndFiremeiro>(&w, h).bg;
    let stand = |w: &mut PlayState| {
        w.col.dyna.set_interact_flag(bg, eng_collision::dyna::DYNA_INTERACT_PLAYER_ON_TOP);
        update(w, h);
    };
    // Not on it: it waits at its height.
    w.col.dyna.unset_all_interact_flags(bg);
    get_mut::<BgGndFiremeiro>(&mut w, h).actor.world_pos = top;
    get_mut::<BgGndFiremeiro>(&mut w, h).action = firemeiro::Action::Rise;
    update(&mut w, h);
    assert_eq!((get::<BgGndFiremeiro>(&w, h).action, pos(&w, h)), (firemeiro::Action::Rise, top));
    // On it: 20 frames' shake, then half a unit down a frame.
    stand(&mut w);
    assert_eq!((get::<BgGndFiremeiro>(&w, h).action, get::<BgGndFiremeiro>(&w, h).timer), (firemeiro::Action::Shake, 20));
    for _ in 0..20 {
        stand(&mut w);
        assert!(pos(&w, h).distance(top) < 3.1);
    }
    stand(&mut w);
    assert_eq!((get::<BgGndFiremeiro>(&w, h).action, pos(&w, h)), (firemeiro::Action::Sink, top));
    for _ in 0..40 {
        stand(&mut w);
    }
    assert_eq!(pos(&w, h).y, top.y - 20.0);
    // Off it: its timer, 10 on the last frame on it, runs out (down all the while), then 2 a frame up, no higher than it was.
    for n in 0..9 {
        w.col.dyna.unset_all_interact_flags(bg);
        update(&mut w, h);
        assert_eq!(get::<BgGndFiremeiro>(&w, h).action, firemeiro::Action::Sink, "{n}");
    }
    for _ in 0..30 {
        w.col.dyna.unset_all_interact_flags(bg);
        update(&mut w, h);
    }
    assert_eq!((get::<BgGndFiremeiro>(&w, h).action, pos(&w, h)), (firemeiro::Action::Rise, top));
}

#[test]
fn the_spirit_trial_s_web_burns_and_lets_the_light_in() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 18, Vec3::new(-1175.0, 150.0, 900.0));
    let of = |w: &PlayState, params: i16| all::<BgGndSoulmeiro>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().params == params).expect("placed");
    let (web, source, floor) = (of(&w, 0x0A00), of(&w, 0x0A01), of(&w, 0x0A02));
    // Switch 0x0A off: the web, no light.
    assert_eq!((drawn(&w, web), get::<BgGndSoulmeiro>(&w, source).drawn, get::<BgGndSoulmeiro>(&w, floor).drawn), ((0, 1), false, false));
    let rays = all::<MirRay>(&w).len();
    get_mut::<BgGndSoulmeiro>(&mut w, web).collider.base.ac_flags |= AC_HIT;
    update(&mut w, web);
    assert_eq!((get::<BgGndSoulmeiro>(&w, web).action, get::<BgGndSoulmeiro>(&w, web).timer), (soulmeiro::Action::Burn, 40));
    updates(&mut w, web, 19);
    assert!(!w.flags.get_switch(0x0A));
    update(&mut w, web);
    // At 20 left it's gone, the switch on: the light.
    assert!(w.flags.get_switch(0x0A) && !get::<BgGndSoulmeiro>(&w, web).drawn);
    update(&mut w, source);
    update(&mut w, floor);
    assert_eq!((drawn(&w, source), drawn(&w, floor)), ((0, 1), (1, 0)));
    updates(&mut w, web, 20);
    assert!(killed(&w, web));
    assert_eq!(all::<MirRay>(&w).len(), rays + 1, "Mir_Ray 9");
}

#[test]
fn a_false_wall_is_there_until_the_lens() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 10, Vec3::new(-3300.0, -210.0, -840.0));
    let h = only::<BgGndNisekabe>(&w);
    // BgGndNisekabe_Draw: opaque without the lens' actors.
    assert_eq!(drawn(&w, h).0, 1);
    update(&mut w, h);
}

#[test]
fn a_light_arrow_breaks_a_trial_s_barrier() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 4, Vec3::new(3650.0, -240.0, -840.0));
    let h = only::<DemoKekkai>(&w);
    let b = get::<DemoKekkai>(&w, h);
    // sCylinderInit's AC takes only DMG_ARROW_LIGHT (0x2000), on collider 2: radius 32, 51 tall,
    // 95 up (0.1 times 320, 510).
    assert_eq!((b.collider2.info.ac_dmg_info.dmg_flags, b.collider2.dim.radius, b.collider2.dim.height, b.collider2.dim.y_shift), (0x2000, 32, 51, 95));
    assert_eq!((b.collider1.dim.radius, b.collider1.dim.height), (12, 200));
    // The orb, the floor's glow, the column.
    assert_eq!(drawn(&w, h), (0, 3));
    get_mut::<DemoKekkai>(&mut w, h).collider2.base.ac_flags |= AC_HIT;
    update(&mut w, h);
    assert_eq!((get::<DemoKekkai>(&w, h).update, w.save.cutscene_trigger), (kekkai::Update::TrialBarrierDispel, 1));
    assert!(w.cs_ctx.segment.is_some(), "gWaterTrialSageCs");
    // The column fades by 0.05 a frame; the orb swells to 2 by 40 frames ((80 - t) t / 1600 + 1)
    // and is gone from 51.
    updates(&mut w, h, 20);
    let b = get::<DemoKekkai>(&w, h);
    assert!(b.energy_alpha < 0.05, "{}", b.energy_alpha);
    assert!((b.orb_scale - (61.0 * 19.0 * 0.000625 + 1.0)).abs() < 1e-4);
    updates(&mut w, h, 21);
    assert_eq!(get::<DemoKekkai>(&w, h).orb_scale, 2.0);
    updates(&mut w, h, 11);
    assert_eq!(drawn(&w, h), (0, 0));
}

#[test]
fn the_barriers_go_by_their_event_flags() {
    let Some(a) = assets() else { return };
    // EVENTCHKINF_C3 and the trials' (castle-tower): none stands, no beam is drawn.
    for (preset, there) in [("castle", 1), ("castle-tower", 0)] {
        for (room, at) in [(1, Vec3::new(-700.0, -240.0, -840.0)), (15, Vec3::new(-1940.0, 153.0, -4070.0))] {
            let w = enter(&a, "ENTR_INSIDE_GANONS_CASTLE_0", preset, room, at, |_| ());
            assert_eq!(all::<DemoKekkai>(&w).len(), there, "{preset}, room {room}");
        }
    }
    let beams = |tweak: fn(&mut SaveContext)| {
        let mut w = enter(&a, "ENTR_INSIDE_GANONS_CASTLE_0", "castle", 1, Vec3::new(-700.0, -240.0, -840.0), tweak);
        idle(&mut w, 2);
        let h = only::<oot_actors::object_kankyo::ObjectKankyo>(&w);
        drawn(&w, h).1
    };
    // ObjectKankyo_Beams: each fades once its trial's flag is set; two done, four beams at full.
    let six = beams(|_| ());
    assert_eq!(six, 6);
}

#[test]
fn the_tower_s_barrier_falls_on_its_cue() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 1, Vec3::new(-700.0, -240.0, -840.0));
    let h = only::<DemoKekkai>(&w);
    cue(&mut w, 0, 2, 100);
    // Its scroll speeds up from 1 by 0.2 to 7 (30 or 31 frames), then 100 frames; it widens from 41.
    let scale = w.actors.actor(h).unwrap().scale.x;
    updates(&mut w, h, 31 + 40);
    assert!((w.actors.actor(h).unwrap().scale.x - scale).abs() < 0.0031);
    updates(&mut w, h, 59);
    assert!(!killed(&w, h) && !w.save.get_event_chk_inf(0xC3));
    updates(&mut w, h, 3);
    assert!(killed(&w, h) && w.save.get_event_chk_inf(0xC3));
    assert!(w.actors.actor(h).unwrap().scale.x > scale + 0.15);
}

#[test]
fn the_rainbow_bridge_needs_the_last_medallions_and_the_light_arrows() {
    let Some(a) = assets() else { return };
    let at = Vec3::new(89.0, 1359.0, 1464.0);
    let outside = |preset: &str, link: Vec3| enter(&a, "ENTR_HYRULE_CASTLE_2", preset, 0, link, |_| ());
    let started = |w: &mut PlayState| {
        let h = only::<BgGjyoBridge>(w);
        for _ in 0..200 {
            if !w.play_in_cs_mode() {
                break;
            }
            link_at(w, at);
            idle(w, 1);
        }
        (get::<BgGjyoBridge>(w, h).action, h)
    };
    // spirit-medallion has no Light Arrows.
    let mut w = outside("spirit-mirror", at);
    let (action, h) = started(&mut w);
    update(&mut w, h);
    assert_eq!((action, get::<BgGjyoBridge>(&w, h).action), (bridge::Action::TriggerCutscene, bridge::Action::TriggerCutscene));
    // With them, by the ledge (x -70 to 300, y above 1340, z 1340 to 1662): the script; its cue 2 on
    // channel 2 makes the bridge.
    let mut w = outside("magic-arrows", at);
    let (_, h) = started(&mut w);
    assert_eq!(get::<BgGjyoBridge>(&w, h).action, bridge::Action::SpawnBridge);
    assert!(!get::<BgGjyoBridge>(&w, h).drawn);
    cue(&mut w, 2, 1, 269);
    update(&mut w, h);
    assert!(!get::<BgGjyoBridge>(&w, h).drawn);
    cue(&mut w, 2, 2, 270);
    update(&mut w, h);
    assert!(get::<BgGjyoBridge>(&w, h).drawn && w.save.get_event_chk_inf(EVENTCHKINF_CREATED_RAINBOW_BRIDGE));
    // Made once: there from then on.
    let w = outside("castle", at);
    let h = only::<BgGjyoBridge>(&w);
    assert_eq!((get::<BgGjyoBridge>(&w, h).action, get::<BgGjyoBridge>(&w, h).drawn), (bridge::Action::There, true));
}

#[test]
fn golden_gauntlets_throw_a_pillar() {
    let Some(a) = assets() else { return };
    // The breakable one of room 1 (0x0401: switch 4) stands across the west way, Link east of it.
    let at = Vec3::new(-1100.0, -240.0, -840.0);
    for gold in [false, true] {
        let mut w = castle(&a, 1, at);
        if !gold {
            w.save.inventory_change_upgrade(oot_game::item::UPG_STRENGTH, 2);
        }
        let h = only::<BgHeavyBlock>(&w);
        for _ in 0..200 {
            if !w.player_in_cs_mode() {
                break;
            }
            link_at(&mut w, at);
            idle(&mut w, 1);
        }
        w.place_player(at, -0x4000);
        idle(&mut w, 2);
        // Against it, then A.
        let west = |b: u16| with(stick(0, 80), b);
        press(&mut w, west(0), 25);
        press(&mut w, west(BTN_A), 6);
        // His 41st frame of the lift makes him its parent.
        for _ in 0..60 {
            idle(&mut w, 1);
            if get::<BgHeavyBlock>(&w, h).action != pillar::Action::Wait {
                break;
            }
        }
        let action = get::<BgHeavyBlock>(&w, h).action;
        if !gold {
            assert_eq!(action, pillar::Action::Wait, "the silver ones don't");
            continue;
        }
        assert_eq!((action, onepoint(&w)), (pillar::Action::LiftedUp, Some(4020)));
        // Up, thrown, down: broken in six big pieces and six small, its switch on.
        let mut most = 0;
        for _ in 0..300 {
            idle(&mut w, 1);
            most = most.max(all::<BgHeavyBlock>(&w).len());
            if w.flags.get_switch(4) && most >= 12 {
                break;
            }
        }
        assert!(w.flags.get_switch(4) && killed(&w, h), "broken");
        assert_eq!(most, 12);
    }
}

#[test]
fn a_thrown_pillar_s_pieces_fly_for_two_seconds() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 1, Vec3::new(-700.0, -240.0, -840.0));
    // HEAVYBLOCK_BIG_PIECE, _SMALL_PIECE (2, 3): 120 frames, then gone.
    for params in [pillar::HEAVYBLOCK_BIG_PIECE, pillar::HEAVYBLOCK_SMALL_PIECE] {
        let h = w.actor_spawn(ACTOR_BG_HEAVY_BLOCK, Vec3::new(-700.0, 100.0, -840.0), [0; 3], params).unwrap();
        assert_eq!(get::<BgHeavyBlock>(&w, h).timer, 120);
        updates(&mut w, h, 120);
        assert!(!killed(&w, h) && get::<BgHeavyBlock>(&w, h).hit_floor);
        update(&mut w, h);
        assert!(killed(&w, h));
    }
}

#[test]
fn the_bridge_s_lights_rain_on_their_cue() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 1, Vec3::new(-700.0, -240.0, -840.0));
    let h = w.actor_spawn(ACTOR_DEMO_6K, Vec3::ZERO, [0; 3], 0).unwrap();
    let d = |w: &PlayState| (get::<Demo6K>(w, h).unk_170, get::<Demo6K>(w, h).lights);
    // 16 in a row from -80, 10 apart, all at 0.
    for (i, l) in d(&w).1.iter().enumerate() {
        assert_eq!((l.x, l.y), (i as f32 * 10.0 - 80.0, 0.0));
        assert!((-9.0..=-3.0).contains(&l.speed) && (0.01..=0.03).contains(&l.scale) && l.color < 6);
    }
    update(&mut w, h);
    // Cue 1: along with it, unseen, none falling.
    cue(&mut w, 1, 1, 150);
    update(&mut w, h);
    assert_eq!((d(&w).0, pos(&w, h), drawn(&w, h)), (0.0, Vec3::new(60.0, 20.0, 30.0), (0, 0)));
    // Cue 2: one more a frame, the first one below 0 at once: up at 100 to 200 again. 16 flashes and
    // the last a second time.
    cue(&mut w, 1, 2, 150);
    update(&mut w, h);
    let (n, lights) = d(&w);
    assert_eq!((n, drawn(&w, h)), (1.0, (0, 17)));
    assert!((100.0..=200.0).contains(&lights[0].y) && lights[1].y == 0.0);
    updates(&mut w, h, 20);
    assert_eq!(d(&w).0, 21.0);
    assert!(d(&w).1.iter().all(|l| l.y >= 0.0));
}

#[test]
fn the_sages_power_gathers_then_seals() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 4, Vec3::new(3650.0, -240.0, -840.0));
    let h = w.actor_spawn(ACTOR_DEMO_6K, Vec3::new(0.0, 100.0, 0.0), [0; 3], 1).unwrap();
    updates(&mut w, h, 2);
    assert_eq!((get::<Demo6K>(&w, h).action, drawn(&w, h)), (Demo6KAction::Gathering, (0, 6)));
    cue(&mut w, 6, 2, 300);
    update(&mut w, h);
    assert_eq!(get::<Demo6K>(&w, h).action, Demo6KAction::GatheringEnd);
    // timer1 39: the seal, 10 above; gone at 64.
    let seals = |w: &PlayState| all::<Demo6K>(w).into_iter().filter(|&s| w.actors.actor(s).unwrap().params == 2).collect::<Vec<_>>();
    updates(&mut w, h, 39);
    assert!(seals(&w).is_empty());
    update(&mut w, h);
    let s = seals(&w)[0];
    assert_eq!(pos(&w, s), Vec3::new(0.0, 110.0, 0.0));
    updates(&mut w, h, 24);
    assert!(!killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
    // The seal: 5 frames' beat, 10 growing by 0.012 as the dark comes to 0.5, then the vortex by
    // 0.02 a frame.
    updates(&mut w, s, 1 + 15);
    let d = get::<Demo6K>(&w, s);
    assert!((d.actor.scale.x - 0.22).abs() < 1e-5 && (d.unk_170 - 0.5).abs() < 1e-5 && d.unk_16c == 0.0, "{} {} {}", d.actor.scale.x, d.unk_170, d.unk_16c);
    updates(&mut w, s, 10);
    assert!((get::<Demo6K>(&w, s).unk_16c - 0.2).abs() < 1e-5);
    // The dark, the vortex, the light.
    assert_eq!(drawn(&w, s), (0, 3));
}

#[test]
fn ganondorf_s_ball_strikes_after_a_hundred_frames() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 1, Vec3::new(-700.0, -240.0, -840.0));
    // Type 13 is set going by its init; type 12's object is only in the scenes that show it.
    let h = w.actor_spawn(ACTOR_DEMO_6K, Vec3::ZERO, [0; 3], 13).unwrap();
    let d = |w: &PlayState| (get::<Demo6K>(w, h).unk_293, w.actors.actor(h).unwrap().scale.x);
    updates(&mut w, h, 44);
    assert_eq!(d(&w), (0, 0.14));
    // From 45: 20 a frame to 240, then 255; from 95 it grows by 0.03.
    updates(&mut w, h, 12);
    assert_eq!(d(&w).0, 240);
    updates(&mut w, h, 38);
    assert_eq!(d(&w), (255, 0.14));
    let n = w.audio.log.as_ref().unwrap().sfx.len();
    updates(&mut w, h, 10);
    assert!((d(&w).1 - 0.44).abs() < 1e-5);
    assert!(w.audio.log.as_ref().unwrap().sfx[n..].iter().any(|&(_, s, _)| s == NA_SE_EN_GANON_FIRE_DEMO));
    update(&mut w, h);
    assert!(killed(&w, h));
    // func_80968B70's colours: violet from nothing, red at 45, yellow at 60.
    assert_eq!(gnd_magic_colors(0.0), ([100, 0, 100, 0], [0, 0, 0]));
    assert_eq!(gnd_magic_colors(45.0), ([25, 0, 0, 255], [75, 50, 100]));
    assert_eq!(gnd_magic_colors(60.0), ([150, 150, 50, 255], [150, 50, 0]));
    assert_eq!(ACTORCAT_ITEMACTION, 7);
}

#[test]
fn darunia_fades_in_for_the_barrier_and_leaves_his_light() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 15, Vec3::new(-1940.0, 153.0, -4070.0));
    let h = only::<DemoDu>(&w);
    let s = |w: &PlayState| (get::<DemoDu>(w, h).update_index - CS_CHAMBERAFTERGANON_SUBSCENE_0, get::<DemoDu>(w, h).draw_index, get::<DemoDu>(w, h).shadow_alpha);
    assert_eq!((w.actors.actor(h).unwrap().params, s(&w)), (2, (0, 0, 0)));
    // Channel 2's cue 4: ten frames in, translucent, then solid.
    cue(&mut w, 2, 4, 120);
    update(&mut w, h);
    assert_eq!((s(&w), drawn(&w, h)), ((1, 2, 0), (0, 1)));
    updates(&mut w, h, 5);
    assert_eq!(s(&w), (1, 2, 127));
    updates(&mut w, h, 5);
    assert_eq!((s(&w), drawn(&w, h)), ((2, 1, 255), (1, 0)));
    // Cue 5: out again, Demo_6K 3 (red) left 22 above him, once.
    cue(&mut w, 2, 5, 180);
    update(&mut w, h);
    let balls: Vec<_> = all::<Demo6K>(&w);
    assert_eq!((s(&w), balls.len()), ((1, 2, 255), 1));
    assert_eq!((w.actors.actor(balls[0]).unwrap().params, pos(&w, balls[0])), (3, pos(&w, h) + Vec3::new(0.0, 22.0, 0.0)));
    updates(&mut w, h, 10);
    assert_eq!(s(&w), (0, 0, 0));
    // DemoDu_CsAfterGanon_CheckIfShouldReset, the script over: the ball may be left again.
    no_script(&mut w);
    update(&mut w, h);
    assert_eq!(get::<DemoDu>(&w, h).demo6k_spawned, 0);
}

#[test]
fn darunia_sits_with_the_sages_in_the_credits() {
    let Some(a) = assets() else { return };
    let mut w = castle(&a, 15, Vec3::new(-1940.0, 153.0, -4070.0));
    let h = w.actor_spawn(ACTOR_DEMO_DU, Vec3::new(-1940.0, 153.0, -4070.0), [0; 3], 3).unwrap();
    let s = |w: &PlayState| (get::<DemoDu>(w, h).update_index - CS_CREDITS_SUBSCENE_0, get::<DemoDu>(w, h).draw_index);
    assert_eq!((s(&w), get::<DemoDu>(&w, h).mouth_tex_index), ((0, 0), 3));
    // Cue 9: at its start, facing its way, in over ten frames.
    cue(&mut w, 2, 9, 120);
    update(&mut w, h);
    assert_eq!((s(&w), pos(&w, h), w.actors.actor(h).unwrap().shape_rot.y), ((1, 2), Vec3::new(10.0, 20.0, 30.0), 0x1000));
    updates(&mut w, h, 10);
    assert_eq!(s(&w), (2, 1));
    // 10: up at Saria. 11: his chest, then sitting again.
    cue(&mut w, 2, 10, 130);
    update(&mut w, h);
    assert_eq!(s(&w).0, 3);
    cue(&mut w, 2, 11, 140);
    update(&mut w, h);
    assert_eq!(s(&w).0, 4);
    for _ in 0..300 {
        update(&mut w, h);
    }
    assert_eq!(s(&w), (2, 1));
}
