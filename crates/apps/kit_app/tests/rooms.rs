//! The original's places as places of a world: their rooms, what joins them, and where their ground
//! leads. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, no_pack};
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_play::door_shutter::{Action, DoorShutter};
use kit_play::en_firefly::EnFirefly;
use kit_project::{Age, Project, Thing};
use kit_world::collision_check::AC_HIT;
use kit_world::pack::GamePack;
use kit_world::places::{World, place_name};
use kit_world::play::scripted_input;
use serde_json::json;

/// A world of these places of the original's, by the names given.
fn world(f: &Folder, places: &[(&str, &str)]) -> Project {
    let pack = GamePack::open_default().unwrap();
    let mut p = Project::create_empty(&f.0.join("world"), "Test", places[0].0);
    for (id, original) in places {
        let c = kit_convert::place(&pack, original).unwrap();
        p.add_ready(id, c.place, c.conversations, c.facts).unwrap();
    }
    p
}

fn play(p: &Project, spawn: &str) -> Session {
    p.write().unwrap();
    let start = Start {
        folder: p.folder.clone(),
        spawn: Some(spawn.into()),
        place: Some(p.info.start.place.clone()),
        link: Some(Age::Child),
        all_items: true,
        saves: Some(p.folder.join("saves")),
        ..Default::default()
    };
    let mut s = Session::new(start).unwrap();
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    run(&mut s, 40);
    s
}

fn run(s: &mut Session, updates: usize) {
    let pad = PadState::default();
    for _ in 0..updates {
        s.play.tick_with(scripted_input(pad, pad));
    }
}

fn press(s: &mut Session, button: u16) {
    s.play.tick_with(scripted_input(PadState::default(), PadState { button, ..Default::default() }));
}

fn turn_round(s: &mut Session) {
    let (at, yaw) = (s.play.player().actor.world_pos, s.play.player().actor.shape_rot.y);
    s.play.place_player(at, yaw.wrapping_add(i16::MIN));
}

fn there(s: &Session) -> Vec<String> {
    s.play.things.iter().filter(|t| t.actor.is_some_and(|h| s.play.actors.exists(h))).map(|t| t.thing.name.split_once('.').unwrap().1.to_string()).collect()
}

/// Link goes on in the way he's looking until he's somewhere else.
fn leave(s: &mut Session) {
    assert!(leaves(s, false), "still in {}, at {}", s.place(), s.here());
}

/// Whether he got somewhere else, opening what `doors` are in the way.
fn leaves(s: &mut Session, doors: bool) -> bool {
    let from = s.place().to_string();
    let way = s.play.player().actor.shape_rot.y;
    for n in 0..200 {
        // The stick is as the camera sees it.
        let turn = eng_math::binang_to_rad(way.wrapping_sub(s.play.input_dir_yaw()));
        let pad = PadState { stick_x: (-80.0 * turn.sin()) as i8, stick_y: (80.0 * turn.cos()) as i8, ..Default::default() };
        let button = if doors && n % 20 == 19 { BTN_A } else { 0 };
        s.play.tick_with(scripted_input(pad, PadState { button, ..pad }));
        if s.place() != from {
            run(s, 60);
            return true;
        }
    }
    false
}

#[test]
fn every_place_of_the_originals_is_one_of_a_worlds() {
    if no_pack() {
        return;
    }
    let f = Folder::new("every");
    let pack = GamePack::open_default().unwrap();
    let names: Vec<String> = pack.scene_table().unwrap().scenes.iter().map(place_name).collect();
    let p = world(&f, &names.iter().map(|n| (n.as_str(), n.as_str())).collect::<Vec<_>>());
    assert!(names.len() > 100);
    let w = World::load(pack, kit_play::overlays(), &p).unwrap();
    assert!(w.problems.is_empty() && w.notes.is_empty(), "{:?} {:?}", w.problems, w.notes);
}

/// In and out of Link's house by the ground at its door, whatever the two are called.
#[test]
fn the_ground_leads_out_and_back() {
    if no_pack() {
        return;
    }
    let f = Folder::new("houses");
    let mut p = world(&f, &[("home", "links_house"), ("woods", "kokiri_forest"), ("twins", "twins_house")]);
    assert!(p.places["home"].exits.contains(&"woods.entrance_3".to_string()) && p.places["woods"].exits.contains(&"twins".to_string()), "{:?}", p.places["woods"].exits);
    p.rename(&kit_play::overlays().catalogue(), &kit_project::Named::Place, "woods", "village").unwrap();
    let mut s = play(&p, "entrance_1");
    let begun = s.play.player().actor.world_pos;
    turn_round(&mut s);
    leave(&mut s);
    assert_eq!(s.place(), "village");
    let spawn = Vec3::from(p.places["village"].spawns["entrance_3"].at);
    assert!(s.play.player().actor.world_pos.distance(spawn) < 100.0, "{}", s.here());
    turn_round(&mut s);
    leave(&mut s);
    assert_eq!(s.place(), "home");
    // As fast as he came, he goes in a little way.
    assert!(s.play.player().actor.world_pos.distance(begun) < 200.0, "{}", s.here());
    // The way to a place that isn't in the world leads nowhere.
    assert!(p.places["village"].exits.contains(&"lost_woods".to_string()));
}

/// The forest, its houses, the woods and the Deku Tree: wherever one place's ground leads into another,
/// Link turns round and is back where he came from. As an adult: a child is kept in by a boy at the bridge,
/// and stopped by a girl on the shop's awning.
#[test]
fn every_way_through_the_forest_leads_back() {
    if no_pack() {
        return;
    }
    let f = Folder::new("ways");
    let names =
        ["kokiri_forest", "links_house", "midos_house", "sarias_house", "twins_house", "know_it_all_bros_house", "kokiri_shop", "lost_woods", "sacred_forest_meadow", "deku_tree", "deku_tree_boss"];
    let p = world(&f, &names.map(|n| (n, n)));
    p.write().unwrap();
    let mut ways: Vec<(&str, &str, &str)> = Vec::new();
    for (from, place) in &p.places {
        for e in &place.exits {
            let (to, spawn) = e.split_once('.').unwrap_or((e, kit_project::DEFAULT_SPAWN));
            if names.contains(&to) {
                ways.push((from, to, spawn));
            }
        }
    }
    let mut wrong = Vec::new();
    for (from, to, spawn) in &ways {
        let start = Start {
            folder: p.folder.clone(),
            place: Some(to.to_string()),
            spawn: Some(spawn.to_string()),
            link: Some(Age::Adult),
            all_items: true,
            saves: Some(p.folder.join("saves")),
            ..Default::default()
        };
        let mut s = Session::new(start).unwrap();
        // The door to Gohma, which the three Deku Scrubs bar.
        s.play.set_fact("deku_tree.room_9.cleared", 1);
        run(&mut s, 60);
        turn_round(&mut s);
        if !leaves(&mut s, to.starts_with("deku_tree")) || s.place() != *from {
            wrong.push(format!("{to}.{spawn}, out of {from}: he's in {}, at {}", s.place(), s.here()));
        }
    }
    assert!(wrong.is_empty(), "{} of {} ways:\n{}", wrong.len(), ways.len(), wrong.join("\n"));
}

/// The Deku Tree: what's in a room is there while Link is, and in a cleared one what he has beaten
/// stays so.
#[test]
fn rooms_come_and_go() {
    if no_pack() {
        return;
    }
    let f = Folder::new("tree");
    let mut p = world(&f, &[("tree", "deku_tree")]);
    let tree = p.places.get_mut("tree").unwrap();
    let door = tree.things.iter_mut().find(|t| t.id == "sliding_door").unwrap();
    let (at, yaw) = (Vec3::from(door.at), eng_math::binang_to_rad(door.facing.game_angle()));
    assert_eq!(door.rooms, [0, 1]);
    door.settings.remove("opens_when");
    door.settings.insert("opens_behind_when".into(), "room_0.cleared".into());
    let put = |id: &str, prefab: &str, rooms: serde_json::Value, along: f32| -> Thing {
        let at = at + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * along + Vec3::Y * if prefab.starts_with("enemies") { 60.0 } else { 0.0 };
        serde_json::from_value(json!({ "id": id, "prefab": prefab, "at": at.to_array(), "rooms": rooms })).unwrap()
    };
    // Behind the door is room 0, its own enemies out of it, and nothing bars the way back.
    tree.things.retain(|t| !t.prefab.starts_with("enemies/") || t.rooms != [0]);
    tree.things.extend([put("keese", "enemies/keese", json!([0]), -250.0), put("pot", "pots/dungeon", json!([1]), 100.0), put("jug", "pots/clay", json!([]), -100.0)]);
    let mut s = play(&p, "start");
    let door = |s: &Session| s.play.actors.all().into_iter().filter_map(|h| s.play.actors.downcast::<DoorShutter>(h)).find(|d| d.actor.world_pos.distance(at) < 1.0).map(|d| d.action);
    let has = |s: &Session, id: &str| there(s).contains(&id.to_string());
    let before = |s: &mut Session, along: f32, facing: i32| {
        let to = at + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * along;
        s.play.place_player(to, (kit_project::Facing::from_game_angle(0).game_angle() as i32 + (yaw / std::f32::consts::PI * 32768.0) as i32 + facing) as i16);
        run(s, 5);
    };
    before(&mut s, -45.0, 0);
    assert_eq!((has(&s, "keese"), has(&s, "pot"), has(&s, "jug"), door(&s)), (true, false, true, Some(Action::Barred)));
    press(&mut s, BTN_A);
    run(&mut s, 60);
    assert_eq!((s.play.room_ctx.cur.num, s.play.fact("tree.room_0.cleared")), (0, 0));
    // As if the Master Sword had cut it.
    let k = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<EnFirefly>(h).is_some()).unwrap();
    let k = s.play.actors.downcast_mut::<EnFirefly>(k).unwrap();
    k.collider.base.ac_flags |= AC_HIT;
    (k.actor.col_chk_info.damage, k.actor.col_chk_info.damage_reaction) = (2, 0);
    run(&mut s, 200);
    assert_eq!((s.play.fact("tree.room_0.cleared"), door(&s)), (1, Some(Action::Unbarred)));

    // Through, and the room is gone; back, and it's there but for the Keese.
    before(&mut s, -45.0, 0);
    press(&mut s, BTN_A);
    run(&mut s, 120);
    assert_eq!((s.play.room_ctx.cur.num, s.play.room_ctx.prev.num, has(&s, "pot"), has(&s, "jug"), has(&s, "sliding_door"), has(&s, "sliding_door_7")), (1, -1, true, true, true, false));
    before(&mut s, 45.0, 0x8000);
    press(&mut s, BTN_A);
    run(&mut s, 120);
    assert_eq!((s.play.room_ctx.cur.num, has(&s, "pot"), has(&s, "keese"), has(&s, "sliding_door_7")), (0, false, false, true));
}

/// A thing of one room said to be in another, and names that are the rooms'.
#[test]
fn what_cant_be_is_said() {
    if no_pack() {
        return;
    }
    let f = Folder::new("wrong");
    let mut p = world(&f, &[("home", "links_house")]);
    let pot = |id: &str, rooms: serde_json::Value| -> Thing { serde_json::from_value(json!({ "id": id, "prefab": "pots/clay", "at": [0, 0, 0], "rooms": rooms })).unwrap() };
    p.places.get_mut("home").unwrap().things.extend([pot("far", json!([3])), pot("room_2", json!([])), pot("many", json!([0, 0, 0]))]);
    let w = World::load(GamePack::open_default().unwrap(), kit_play::overlays(), &p).unwrap();
    let said: Vec<&str> = w.problems.iter().map(|p| p.what.as_str()).collect();
    for part in ["far: it can't be in room 3: the place has only room 0", "room_2: this can't be a thing's name", "many: a thing is in one room, or between two"] {
        assert!(said.iter().any(|s| s.contains(part)), "{part}: {said:?}");
    }
}
