//! Walks through a place of several rooms as the editor makes one, in the game itself. Skipped
//! without the original's assets (`OOT_DATA_DIR`).

use std::path::PathBuf;
use std::sync::Arc;

use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use kit_play::PlayExt;
use kit_project::{Facing, Place, Project};
use kit_world::audio::GameAudio;
use kit_world::facts::Facts;
use kit_world::pack::{GamePack, default_pack_path};
use kit_world::place_model;
use kit_world::places::World;
use kit_world::play::{PlayState, scripted_input};
use overworld::{Doc, Theme, build, export};
use serde_json::json;

/// Gone when the test is over.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn play(p: &Project) -> PlayState {
    let w = World::load(GamePack::open_default().unwrap(), kit_play::overlays(), p).unwrap();
    assert!(w.problems.is_empty(), "{:?}", w.problems);
    let g = w.assets.clone();
    let (data, rules) = (Arc::new(g.pack.game_data().unwrap()), Arc::new(g.pack.player_rules().unwrap()));
    let audio = GameAudio::boot(g.audio.clone(), g.audio_tables.clone());
    PlayState::play_init_knowing(g, data, rules, w.new_game(&p.info.start).unwrap(), audio, kit_world::env::WEATHER_MODE_CLEAR, Facts::default()).unwrap()
}

/// Link goes the way he faces for so many updates, or stands.
fn go(s: &mut PlayState, facing: f32, updates: usize) {
    for _ in 0..updates {
        // The stick is as the camera sees it.
        let turn = eng_math::binang_to_rad(Facing(facing).game_angle().wrapping_sub(s.input_dir_yaw()));
        let pad = PadState { stick_x: (-80.0 * turn.sin()) as i8, stick_y: (80.0 * turn.cos()) as i8, ..Default::default() };
        s.tick_with(scripted_input(pad, pad));
    }
}

fn wait(s: &mut PlayState, updates: usize) {
    for _ in 0..updates {
        s.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn open(s: &mut PlayState) {
    s.tick_with(scripted_input(PadState::default(), PadState { button: BTN_A, ..Default::default() }));
    wait(s, 120);
}

/// The yard has a hall behind a sliding door to its east and a cellar down a passage to its south.
#[test]
fn a_place_of_rooms_plays() {
    if default_pack_path().is_err() {
        return;
    }
    let f = Folder(std::env::temp_dir().join(format!("editor_walk_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&f.0);
    let room = |x: [i32; 2], y: [i32; 2]| json!({ "nodes": [[x[0], y[0], 1], [x[1], y[0], 1], [x[1], y[1], 1], [x[0], y[1], 1]], "ceiling": { "kind": "closed", "height": 300 } });
    let doc: Doc = serde_json::from_value(json!({
        "name": "tomb", "outline": room([-400, 400], [-300, 300]),
        "rooms": [{ "room": 1, "name": "hall", "outline": room([440, 1240], [-300, 300]) }, { "room": 2, "name": "cellar", "outline": room([-400, 400], [-940, -340]) }],
        "settings": { "detail": "low", "edges": "hard", "wall_texture": "stretched" }
    }))
    .unwrap();
    let place: Place = serde_json::from_value(json!({
        "spawns": { "start": { "at": [0, 0, 0], "facing": 90 } },
        "things": [
            { "id": "door", "prefab": "sliding_doors/plain", "at": [420, 0, 0], "facing": 90, "rooms": [0, 1] },
            { "id": "way", "prefab": "passages/open", "at": [0, 0, 320], "facing": 180, "rooms": [0, 2] },
            { "id": "pot", "prefab": "pots/clay", "at": [-200, 0, -200], "rooms": [0] },
            { "id": "jug", "prefab": "pots/clay", "at": [900, 0, -200], "rooms": [1] },
            { "id": "urn", "prefab": "pots/clay", "at": [200, 0, 800], "rooms": [2] },
        ]
    }))
    .unwrap();
    let mut p = Project::create_empty(&f.0.join("world"), "Test", "tomb");
    p.places.insert("tomb".into(), place.clone());
    p.write().unwrap();
    let (doc, theme, model) = (super::rooms::with_doorways(&doc, &place), Theme::kokiri(), p.model_folder("tomb").unwrap());
    let level = build(&doc, &theme).unwrap();
    assert_eq!(level.problems, [""; 0]);
    export::write(&doc, &theme, &level, None, &model).unwrap();

    // whose floor is below
    for (at, is) in [([0.0, 0.0, 0.0], Some(0)), ([800.0, 60.0, 0.0], Some(1)), ([0.0, 10.0, 600.0], Some(2)), ([3000.0, 0.0, 0.0], None), ([0.0, -200.0, 0.0], None)] {
        assert_eq!(place_model::room_at(&model, Vec3::from(at)), is, "{at:?}");
    }

    let mut s = play(&p);
    wait(&mut s, 40);
    let at = |s: &PlayState| s.player().actor.world_pos;
    let room = |s: &PlayState| (s.room_ctx.cur.num, s.room_ctx.prev.num);
    let there = |s: &PlayState| -> Vec<String> {
        let of = s.things.iter().filter(|t| t.actor.is_some_and(|h| s.actors.exists(h)));
        of.map(|t| t.thing.name.split_once('.').unwrap().1.to_string()).filter(|n| !["door", "way"].contains(&n.as_str())).collect()
    };
    let before = |s: &mut PlayState, x: f32, z: f32, facing: f32| {
        s.place_player(Vec3::new(x, 0.0, z), Facing(facing).game_angle());
        wait(s, 5);
    };
    assert_eq!((room(&s), there(&s)), ((0, -1), vec!["pot".to_string()]));

    // the shut door stops him; A takes him through, and back
    before(&mut s, 300.0, 0.0, 90.0);
    go(&mut s, 90.0, 60);
    assert!((370.0..410.0).contains(&at(&s).x) && room(&s) == (0, -1), "{} in {:?}", at(&s), room(&s));
    wait(&mut s, 10);
    open(&mut s);
    assert!(at(&s).x > 430.0, "{}", at(&s));
    assert_eq!((room(&s), there(&s)), ((1, -1), vec!["jug".to_string()]));
    before(&mut s, 540.0, 0.0, -90.0);
    go(&mut s, -90.0, 60);
    assert!((430.0..470.0).contains(&at(&s).x) && room(&s) == (1, -1), "{} in {:?}", at(&s), room(&s));
    wait(&mut s, 10);
    open(&mut s);
    assert!(at(&s).x < 410.0, "{}", at(&s));
    assert_eq!((room(&s), there(&s)), ((0, -1), vec!["pot".to_string()]));

    // the passage he just walks through
    before(&mut s, 0.0, 200.0, 180.0);
    go(&mut s, 180.0, 60);
    wait(&mut s, 20);
    assert!(at(&s).z > 350.0 && at(&s).y.abs() < 2.0, "{}", at(&s));
    assert_eq!((room(&s), there(&s)), ((2, -1), vec!["urn".to_string()]));
}
