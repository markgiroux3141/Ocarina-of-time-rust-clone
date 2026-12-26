//! Every DynaPoly actor's collision is where the actor is, in every room of every scene.
//!
//! `DynaPoly_UpdateContext` (`z_bgcheck.c`) reads a bg actor's transform from its actor each frame
//! (`dynaActor->actor.world.pos`, `shape.rot`, `scale`, `shape.yOffset`). The port's actors hand it
//! over (`Dyna::set_source`), so one that changes its transform and doesn't would keep its collision
//! at the old one: here each bg actor in use must match an actor of its scene after a few frames.

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// The bg actors in use that no actor stands at: their bounds and where they are.
fn strays(w: &PlayState) -> Vec<String> {
    let mut out = Vec::new();
    for b in w.col.dyna.actors.iter().filter(|b| b.in_use()) {
        let s = &b.source;
        let owned = w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).any(|a| {
            let r = a.shape_rot;
            a.world_pos == s.pos && [r.x, r.y, r.z] == s.shape_rot && a.scale == s.scale && a.shape_y_offset == s.shape_y_offset
        });
        if !owned {
            // The likeliest owner: the nearest actor.
            let near = w.actors.all().into_iter().filter_map(|h| w.actors.get(h)).min_by(|a, b| a.base().world_pos.distance(s.pos).total_cmp(&b.base().world_pos.distance(s.pos)));
            let near = near.map(|a| format!("{} {:#06x} pos {:?} rot {:?} scale {:?} y {}", a.name(), a.base().params, a.base().world_pos, a.base().shape_rot, a.base().scale, a.base().shape_y_offset));
            out.push(format!("bounds {:?} {:?} {s:?}: nearest {near:?}", b.header.min_bounds, b.header.max_bounds));
        }
    }
    out
}

fn scan(a: &Arc<GameAssets>, adult: bool) -> BTreeSet<String> {
    let mut seen_scenes = BTreeSet::new();
    let mut out = BTreeSet::new();
    let frame = |w: &mut PlayState| w.tick_with(scripted_input(PadState::default(), PadState::default()));
    for (e, row) in a.scenes.entrances.iter().enumerate() {
        if !seen_scenes.insert(row.scene) {
            continue;
        }
        let mut save = SaveContext::new(e as u16, adult, oot_game::env::clock_time(10, 0) as u16);
        save.apply_preset(if adult { "gerudo-valley" } else { "child-again" }).expect("the preset");
        let Ok(mut w) = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save) else { continue };
        let rooms = w.scene.as_ref().map_or(0, |s| s.rooms.len()) as i8;
        for room in 0..rooms {
            if w.room_ctx.cur.num != room && w.room_request(room) {
                w.room_change_done();
            }
            let scene = w.scene_id;
            for _ in 0..6 {
                frame(&mut w);
            }
            if w.scene_id != scene || w.room_ctx.cur.num != room {
                break;
            }
            for s in strays(&w) {
                out.insert(format!("scene {scene:#x} room {room} adult {adult}: {s}"));
            }
        }
    }
    out
}

#[test]
fn every_bg_actor_is_where_its_actor_is() {
    let Ok(pack) = oot_game::pack::GamePack::open_default() else { return };
    let a = oot_actors::game_assets(pack).expect("the pack's tables");
    let found: Vec<String> = std::thread::scope(|s| {
        let runs = [false, true].map(|adult| {
            let a = &a;
            s.spawn(move || scan(a, adult))
        });
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(found.is_empty(), "{} bg actors away from their actors:\n{}", found.len(), found.join("\n"));
}
