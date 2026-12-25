//! The debug starts of `scripts/run/game-*.bat` in the three child dungeons, read from the scripts
//! themselves (`--entrance`, `--preset`, `--room`, `--clear`, `--switch`, `--at`): in the original
//! game's layouts Link stands where each puts him, in its room, and stays there.
//!
//! The enemies are taken away (they'd move him at `Rand`'s times): their fights are the hand tests'.

mod common;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

const DUNGEONS: [&str; 3] = ["ENTR_DEKU_TREE_", "ENTR_DODONGOS_CAVERN_", "ENTR_JABU_JABU_"];

#[derive(Debug, Clone, Default)]
struct Start {
    script: String,
    name: String,
    entrance: String,
    preset: String,
    room: Option<i8>,
    clears: Vec<i8>,
    switches: Vec<i32>,
    at: Option<(Vec3, i16)>,
}

fn number(s: &str) -> i32 {
    s.strip_prefix("0x").map_or_else(|| s.parse().unwrap(), |h| i32::from_str_radix(h, 16).unwrap())
}

/// A command line's start (`--at=x,y,z,yaw` or `--at x,y,z,yaw`).
fn parse(script: &str, name: &str, line: &str) -> Start {
    let mut s = Start { script: script.into(), name: name.into(), ..Start::default() };
    let line = line.replace('=', " ");
    let mut words = line.split_whitespace();
    while let Some(w) = words.next() {
        match w {
            "--entrance" => s.entrance = words.next().unwrap().into(),
            "--preset" => s.preset = words.next().unwrap().into(),
            "--room" => s.room = Some(words.next().unwrap().parse().unwrap()),
            "--clear" => s.clears = words.next().unwrap().split(',').map(|v| number(v) as i8).collect(),
            "--switch" => s.switches = words.next().unwrap().split(',').map(number).collect(),
            "--at" => {
                let v: Vec<f32> = words.next().unwrap().split(',').map(|v| v.parse().unwrap()).collect();
                s.at = Some((Vec3::new(v[0], v[1], v[2]), v[3] as i32 as i16));
            }
            _ => {}
        }
    }
    s
}

/// Every start of every `game-*.bat` in the dungeons: the `oot.exe` line with each value the
/// script gives `%START%`, `%args%` or `%PRESET%`.
fn starts() -> Vec<Start> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../scripts/run");
    let quoted = |line: &str, var: &str| line.split(&format!("set \"{var}=")).nth(1).map(|v| v.split('"').next().unwrap().to_string()).filter(|v| !v.is_empty());
    let mut out = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(dir).expect("scripts/run").map(|e| e.unwrap().path()).collect();
    files.sort();
    for f in files {
        let script = f.file_stem().unwrap().to_string_lossy().to_string();
        if !script.starts_with("game-") || f.extension().is_none_or(|e| e != "bat") {
            continue;
        }
        let text = std::fs::read_to_string(&f).unwrap();
        let Some(command) = text.lines().find(|l| l.contains("oot.exe")) else { continue };
        let preset = text.lines().find_map(|l| quoted(l, "PRESET")).unwrap_or_default();
        let command = command.replace("%PRESET%", &preset);
        let mut name = String::from("default");
        let mut values = Vec::new();
        for l in text.lines() {
            if let Some(n) = l.split("\"==\"").nth(1) {
                name = n.split('"').next().unwrap().to_string();
            }
            for var in ["START", "args"] {
                if let Some(v) = quoted(l, var) {
                    values.push((name.clone(), command.replace(&format!("%{var}%"), &v)));
                }
            }
        }
        if values.is_empty() {
            values.push((name, command));
        }
        let in_dungeon = |c: &str| DUNGEONS.iter().any(|d| c.contains(d)) && !c.contains("BOSS");
        out.extend(values.iter().filter(|(_, c)| in_dungeon(c)).map(|(n, c)| parse(&script, n, c)));
    }
    out
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// The start as the game makes it (`oot --room --clear --switch --at`).
fn begin(a: &Arc<GameAssets>, s: &Start) -> PlayState {
    let e = a.scenes.entrance_index(&s.entrance).unwrap_or_else(|| panic!("{s:?}"));
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(&s.preset).unwrap_or_else(|m| panic!("{} {}: {m}", s.script, s.name));
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, oot_game::audio::GameAudio::default()).expect("Play_Init");
    for &c in &s.clears {
        w.flags.set_clear(c);
    }
    idle(&mut w, 1);
    if let Some(room) = s.room
        && room != w.room_ctx.cur.num
    {
        assert!(w.room_request(room), "{} {}: room {room}", s.script, s.name);
        idle(&mut w, 1);
        w.room_change_done();
    }
    for &f in &s.switches {
        w.flags.set_switch(f);
    }
    if let Some((pos, yaw)) = s.at {
        w.place_player(pos, yaw);
    }
    w
}

#[test]
fn link_stands_at_every_start() {
    let Some(a) = assets() else { return };
    let starts = starts();
    // The scripts are read: each dungeon has its own.
    for (d, at_least) in DUNGEONS.iter().zip([20, 20, 20]) {
        let n = starts.iter().filter(|s| s.entrance.starts_with(d) && s.at.is_some()).count();
        assert!(n >= at_least, "{d}: {n} starts");
    }
    let mut wrong = Vec::new();
    for s in &starts {
        let Some((pos, _)) = s.at else { continue };
        let mut w = begin(&a, s);
        for h in w.actors.category(oot_game::actor_ctx::ACTORCAT_ENEMY).to_vec() {
            if let Some(a) = w.actors.actor_mut(h) {
                a.kill();
            }
        }
        let room = w.room_ctx.cur.num;
        let floor = w.col.entity_raycast_down(pos + Vec3::Y * 50.0).0;
        // On the lift that shakes and falls: a few frames; else 30.
        let lift = (s.script.as_str(), s.name.as_str()) == ("game-sticks", "room2");
        idle(&mut w, if lift { 3 } else { 30 });
        let p = w.player();
        let at = p.actor.world_pos;
        let ok = p.grounded() && (at - pos).length() < 4.0 && (w.room_ctx.cur.num, w.room_ctx.prev.num) == (room, -1);
        if !ok {
            wrong.push(format!("{} {}: room {room} {pos} (floor {floor:.0}) -> {at} {:?} rooms {} {}", s.script, s.name, p.action, w.room_ctx.cur.num, w.room_ctx.prev.num));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), starts.len(), wrong.join("\n"));
}

/// Every actor the three dungeons place, in every room, is ported (a placeholder stands for one
/// that isn't).
#[test]
fn no_room_of_the_three_dungeons_has_an_unported_actor() {
    let Some(a) = assets() else { return };
    for (entrance, preset, rooms) in [("ENTR_DEKU_TREE_0", "deku-tree-inside", 12i8), ("ENTR_DODONGOS_CAVERN_0", "cavern-lobby", 17), ("ENTR_JABU_JABU_0", "jabu-room-1", 16)] {
        for room in 0..rooms {
            let s = Start { entrance: entrance.into(), preset: preset.into(), room: Some(room), ..Start::default() };
            let mut w = begin(&a, &s);
            idle(&mut w, 2);
            let unported: BTreeSet<String> = w
                .actors
                .all()
                .into_iter()
                .filter(|&h| w.actors.get(h).is_some_and(|i| i.name() == "Placeholder"))
                .map(|h| format!("{:#06x} in room {}", w.actors.actor(h).unwrap().id, w.actors.actor(h).unwrap().room))
                .collect();
            assert!(unported.is_empty(), "{entrance} room {room}: {unported:?}");
        }
    }
}
