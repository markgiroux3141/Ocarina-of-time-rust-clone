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
    play_knowing(p, &[])
}

/// With these facts true.
fn play_knowing(p: &Project, facts: &[&str]) -> PlayState {
    let w = World::load(GamePack::open_default().unwrap(), kit_play::overlays(), p).unwrap();
    assert!(w.problems.is_empty(), "{:?}", w.problems);
    let g = w.assets.clone();
    let (data, rules) = (Arc::new(g.pack.game_data().unwrap()), Arc::new(g.pack.player_rules().unwrap()));
    let audio = GameAudio::boot(g.audio.clone(), g.audio_tables.clone());
    PlayState::play_init_knowing(g, data, rules, w.new_game(&p.info.start).unwrap(), audio, kit_world::env::WEATHER_MODE_CLEAR, Facts::saved(facts.iter().map(|f| (f.to_string(), 1)).collect())).unwrap()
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

/// The world in `worlds/showcase`, made from what's kept of it: nothing's wrong with it, and the ways
/// through it that aren't fights can be gone.
#[test]
fn the_showcase_can_be_gone_through() {
    if default_pack_path().is_err() {
        return;
    }
    let f = Folder(std::env::temp_dir().join(format!("editor_showcase_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&f.0);
    let from = std::path::Path::new(crate::app::ROOT).join("worlds/showcase");
    copy(&from, &f.0);
    let parts = crate::app::load_parts(&crate::app::Options { doc: None, theme: None, textures: None, kit: None, select: None }).0;
    for (place, r) in super::make_models(&f.0, true, &parts).unwrap() {
        // (steep banks under water are meant)
        let wrong: Vec<String> = r.unwrap().into_iter().filter(|w| !w.contains("over the walkable")).collect();
        assert_eq!(wrong, [""; 0], "{place}");
    }
    let mut p = Project::read(&f.0).unwrap();
    let start = |p: &mut Project, place: &str, spawn: &str| {
        p.info.start.place = place.into();
        p.info.start.spawn = spawn.into();
    };
    let at = |s: &PlayState| s.player().actor.world_pos;
    let before = |s: &mut PlayState, to: [f32; 3], facing: f32| {
        s.place_player(Vec3::from(to), Facing(facing).game_angle());
        wait(s, 5);
    };

    // up the vines to the switch, which opens the gate
    start(&mut p, "vale", "start");
    let mut s = play(&p);
    wait(&mut s, 40);
    before(&mut s, [-1030.0, 0.0, -770.0], 270.0);
    go(&mut s, 270.0, 160);
    assert!((at(&s).y - 160.0).abs() < 2.0 && at(&s).x < -1100.0, "on the ledge: {}", at(&s));
    before(&mut s, [-1420.0, 200.0, -760.0], 270.0);
    wait(&mut s, 120);
    assert!(s.fact("switch.on") != 0 || s.fact("vale.switch.on") != 0);
    before(&mut s, [0.0, 0.0, -720.0], 0.0);
    go(&mut s, 0.0, 30);
    assert!(at(&s).z < -790.0, "through the gate: {}", at(&s));
    // round the pond's shore, and up the hill
    before(&mut s, [1190.0, 0.0, -520.0], 323.0);
    go(&mut s, 323.0, 130);
    assert!((at(&s).y - 320.0).abs() < 3.0, "on the hill: {}", at(&s));

    // the ladder reaches the balcony, whose door leads on
    start(&mut p, "barrow", "hall");
    let mut s = play_knowing(&p, &["barrow.ladder.down", "barrow.navi.said"]);
    wait(&mut s, 40);
    before(&mut s, [280.0, 0.0, -1170.0], 90.0);
    go(&mut s, 90.0, 140);
    assert!((at(&s).y - 140.0).abs() < 2.0 && at(&s).x > 330.0, "on the balcony: {}", at(&s));
    before(&mut s, [440.0, 140.0, -1170.0], 90.0);
    go(&mut s, 90.0, 40);
    wait(&mut s, 10);
    open(&mut s);
    assert!(at(&s).x > 530.0 && s.room_ctx.cur.num == 5, "{} in {}", at(&s), s.room_ctx.cur.num);

    // the den lets him in, and not out again
    let mut s = play_knowing(&p, &["barrow.navi.said"]);
    wait(&mut s, 40);
    before(&mut s, [440.0, 0.0, -670.0], 90.0);
    go(&mut s, 90.0, 40);
    wait(&mut s, 10);
    open(&mut s);
    assert!(at(&s).x > 530.0 && s.room_ctx.cur.num == 2, "{} in {}", at(&s), s.room_ctx.cur.num);
    before(&mut s, [600.0, 0.0, -670.0], 270.0);
    go(&mut s, 270.0, 40);
    wait(&mut s, 10);
    open(&mut s);
    assert!(at(&s).x > 530.0 && s.room_ctx.cur.num == 2, "{} in {}", at(&s), s.room_ctx.cur.num);
}

/// What's kept of a world: all but the models.
fn copy(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        match e.file_type().unwrap().is_dir() {
            true if e.file_name() == "model" => {}
            true => copy(&e.path(), &to.join(e.file_name())),
            false => drop(std::fs::copy(e.path(), to.join(e.file_name())).unwrap()),
        }
    }
}
