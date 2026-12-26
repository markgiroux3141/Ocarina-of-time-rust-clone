//! `Demo_Shd` (`z_demo_shd.c`) against the C, in Kakariko: its placement in the Nocturne's layer, and
//! its answers to cues set by hand. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use glam::{IVec3, Mat4, Vec3};
use oot_actors::demo_shd::{ACTOR_DEMO_SHD, BAKE_1, BAKE_2, DemoShd};
use oot_game::actor_ctx::ActorHandle;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// `CS_STATE_RUN` (`cutscene.h`).
const CS_STATE_RUN: u8 = 2;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

/// Kakariko, as an adult; `cutscene` the save's cutscene index (0xFFF0: layer 4).
fn kakariko(a: &Arc<GameAssets>, cutscene: u16) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_KAKARIKO_VILLAGE_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("water-longshot").unwrap();
    save.cutscene_index = cutscene;
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    for _ in 0..2 {
        w.tick_with(scripted_input(Default::default(), Default::default()));
    }
    w
}

fn shd(w: &PlayState, h: ActorHandle) -> &DemoShd {
    w.actors.downcast::<DemoShd>(h).unwrap()
}

/// The actor's update alone, as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}

fn cue(action: u16, x: i32) -> Option<CsCmdActorCue> {
    Some(CsCmdActorCue { action, start_frame: 0, end_frame: 2000, rot: [0; 3], start_pos: IVec3::new(x, 0, 0), end_pos: IVec3::ZERO, normal: IVec3::ZERO })
}

fn drawn(w: &PlayState, h: ActorHandle) -> DrawOut {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    out
}

#[test]
fn it_is_in_the_nocturne_s_layer() {
    let Some(a) = assets() else { return };
    let w = kakariko(&a, 0xFFF0);
    assert_eq!(w.save.scene_layer, 4);
    let v: Vec<_> = w.actors.all().into_iter().filter(|&h| w.actors.downcast::<DemoShd>(h).is_some()).collect();
    assert_eq!(v.len(), 1);
    let s = shd(&w, v[0]);
    assert_eq!((s.actor.world_pos, s.actor.scale, s.unk_14c), (Vec3::ZERO, Vec3::splat(0.4), 0));
}

#[test]
fn a_trail_follows_its_channel_s_cue() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    assert_eq!(w.cs_ctx.state, CS_STATE_IDLE);
    // DemoShd_Init: x and y made 0, z kept.
    let h = w.actor_spawn(ACTOR_DEMO_SHD, Vec3::new(5.0, 6.0, 7.0), [0; 3], 0).expect("spawned");
    assert_eq!(shd(&w, h).actor.world_pos, Vec3::new(0.0, 0.0, 7.0));
    // A cue with no script running: nothing; unk_14E counts all the same.
    w.cs_ctx.npc_actions[0] = cue(2, 100);
    update(&mut w, h);
    assert_eq!((shd(&w, h).unk_14c, shd(&w, h).unk_14e), (0, 1));
    assert!(drawn(&w, h).xlu.is_empty());
    // Channel 0's cue 2: from its start x, then one on a frame.
    w.cs_ctx.state = CS_STATE_RUN;
    update(&mut w, h);
    assert_eq!((shd(&w, h).unk_14c, shd(&w, h).unk_14e), (1, 101));
    update(&mut w, h);
    assert_eq!(shd(&w, h).unk_14e, 102);
    assert_eq!(drawn(&w, h).xlu.iter().map(|c| c.mesh.clone()).collect::<Vec<_>>(), [MeshKey::named(keys::bake(BAKE_1))]);
    // Channel 1's too: channel 0's is the one drawn; unk_14E is started over by it.
    w.cs_ctx.npc_actions[1] = cue(2, 500);
    update(&mut w, h);
    assert_eq!((shd(&w, h).unk_14c, shd(&w, h).unk_14e), (3, 501));
    assert_eq!(drawn(&w, h).xlu[0].mesh, MeshKey::named(keys::bake(BAKE_1)));
    // Channel 0 without a cue: its trail stays; with another cue: gone, channel 1's drawn.
    w.cs_ctx.npc_actions[0] = None;
    update(&mut w, h);
    assert_eq!(shd(&w, h).unk_14c, 3);
    w.cs_ctx.npc_actions[0] = cue(1, 0);
    update(&mut w, h);
    assert_eq!(shd(&w, h).unk_14c, 2);
    let out = drawn(&w, h);
    assert_eq!((out.opa.len(), out.xlu.len()), (0, 1));
    assert_eq!(out.xlu[0].mesh, MeshKey::named(keys::bake(BAKE_2)));
}

#[test]
fn its_sounds_come_at_two_frames_of_the_script() {
    let Some(a) = assets() else { return };
    let mut w = kakariko(&a, 0);
    let h = w.actor_spawn(ACTOR_DEMO_SHD, Vec3::ZERO, [0; 3], 0).expect("spawned");
    w.audio.log = Some(Default::default());
    // The sequence command 8 (an IO port's value) on the sub player: SEQ_CS_EFFECTS_* in its low byte.
    let mut at = |frame: u16, cued: bool| {
        w.cs_ctx.state = CS_STATE_RUN;
        w.cs_ctx.frames = frame;
        w.cs_ctx.npc_actions = Default::default();
        w.cs_ctx.npc_actions[1] = cue(1, 0).filter(|_| cued);
        w.audio.log.as_mut().unwrap().seq_cmds.clear();
        update(&mut w, h);
        w.audio.log.as_ref().unwrap().seq_cmds.iter().map(|c| c.1 & 0xFF).next_back()
    };
    // 0x9 SEQ_CS_EFFECTS_BONGO_EMERGES, 0x8 SEQ_CS_EFFECTS_BONGO_HOVER.
    assert_eq!([at(799, true), at(800, true), at(801, true), at(1069, true), at(800, false)], [None, Some(9), None, Some(8), None]);
}
