//! The Weighhouse (worlds/weighhouse): what's in it does what the dungeon needs, played as a player would.
//! Skipped without a current pack (`OOT_DATA_DIR`), or when the world's models aren't made yet
//! (`overworld_editor --build worlds/weighhouse --all`).

#[allow(dead_code)] // No folder of its own here.
mod common;

use common::no_pack;
use eng_input::pad::{BTN_A, BTN_CLEFT, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_world::item::{EQUIP_TYPE_BOOTS, ITEM_BOMB, ITEM_BOW, ITEM_HOOKSHOT, ITEM_SWORD_MASTER};
use kit_world::play::scripted_input;

fn begin(spawn: &str) -> Option<Session> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../worlds/weighhouse");
    if no_pack() || !folder.join("places/weighhouse/model/level.json").exists() || !folder.join("models/pan/level.json").exists() {
        eprintln!("skipped: no pack, or the Weighhouse isn't made");
        return None;
    }
    let saves = std::env::temp_dir().join(format!("weighhouse_{spawn}_{}", std::process::id()));
    let mut s = Session::new(Start { folder, spawn: Some(spawn.into()), link: Some(kit_project::Age::Adult), saves: Some(saves), all_items: true, ..Default::default() }).unwrap();
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    wait(&mut s, 60);
    Some(s)
}

fn hold(s: &mut Session, pad: PadState, updates: usize) {
    let mut prev = PadState::default();
    for _ in 0..updates {
        s.play.tick_with(scripted_input(prev, pad));
        prev = pad;
    }
}

fn wait(s: &mut Session, updates: usize) {
    hold(s, PadState::default(), updates);
}

fn fact(s: &Session, name: &str) -> i32 {
    s.play.fact(&format!("weighhouse.{name}"))
}

/// Until the fact is that, for so many updates at most.
fn until(s: &mut Session, name: &str, is: i32, updates: usize) {
    for _ in 0..updates {
        if fact(s, name) == is {
            return;
        }
        wait(s, 1);
    }
    panic!("{name} isn't {is} but {}; Link at {}; {:?}", fact(s, name), s.play.player().actor.world_pos, s.play.troubles);
}

/// Walks the way Link looks from `from`, opening what's there, and says which room he's in then.
fn through(s: &mut Session, from: [f32; 3], yaw: i32) -> i8 {
    s.play.place_player(Vec3::from(from), yaw as i16);
    wait(s, 5);
    hold(s, PadState { button: BTN_A, ..Default::default() }, 2);
    wait(s, 70);
    s.play.room_ctx.cur.num
}

/// What a new game starts with is what its project says: hearts, things in hand, and no keys it doesn't mention.
#[test]
fn a_new_game_has_what_the_project_says() {
    let folder = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../worlds/weighhouse"));
    if common::no_pack() || !folder.join("places/weighhouse/model/level.json").is_file() {
        return;
    }
    let saves = std::env::temp_dir().join(format!("weighhouse_new_{}", std::process::id()));
    let s = Session::new(Start { folder, saves: Some(saves), ..Default::default() }).unwrap();
    let save = &s.play.save;
    assert_eq!((save.health_capacity, save.health), (0x80, 0x80));
    assert_eq!(save.equips.button_items[1..], [ITEM_BOW, ITEM_HOOKSHOT, ITEM_BOMB]);
    assert_eq!(save.equips.button_items[0], ITEM_SWORD_MASTER);
    assert!(save.inventory.dungeon_keys.iter().all(|k| *k <= 0) && save.inventory.dungeon_items.iter().all(|i| *i == 0));
}

/// Each door is barred from the side it should be, and opens when it should. Facing north, a door's front is in the north.
#[test]
fn the_doors_open_when_they_should() {
    let Some(mut s) = begin("start") else { return };
    let (north, west, east) = (0x8000, -0x4000, 0x4000);
    assert_eq!(through(&mut s, [0.0, 0.0, 52.0], north), 0, "the toll isn't paid");
    s.play.set_fact("weighhouse.toll.on", 1);
    wait(&mut s, 30);
    assert_eq!(through(&mut s, [0.0, 0.0, 52.0], north), 1);

    let Some(mut s) = begin("west") else { return };
    assert_eq!(through(&mut s, [-488.0, -360.0, -380.0], west), 2, "the pan is down");
    assert_eq!(through(&mut s, [-980.0, -360.0, -888.0], north), 3, "to the Lizalfos");
    assert_eq!(through(&mut s, [-980.0, -360.0, -952.0], 0), 3, "not before they're beaten");

    let Some(mut s) = begin("counting") else { return };
    assert_eq!(s.play.save.inventory.dungeon_keys.iter().filter(|k| **k > 0).count(), 0);
    assert_eq!(through(&mut s, [-710.0, -360.0, -252.0], 0), 2, "it's locked");

    let Some(mut s) = begin("landing") else { return };
    assert_eq!(through(&mut s, [-552.0, 0.0, -110.0], east), 4, "the rope still holds");
}

/// Where the thing is.
fn at(s: &Session, name: &str) -> Vec3 {
    let h = s.play.things.iter().find(|p| p.thing.name == format!("weighhouse.{name}")).and_then(|p| p.actor).unwrap_or_else(|| panic!("no {name}"));
    s.play.actors.actor(h).unwrap().world_pos
}

#[test]
fn the_block_pays_the_toll() {
    let Some(mut s) = begin("start") else { return };
    s.play.place_player(Vec3::new(-161.0, 0.0, 385.0), i16::MIN);
    wait(&mut s, 5);
    hold(&mut s, PadState { stick_y: 40, ..Default::default() }, 6);
    wait(&mut s, 5);
    hold(&mut s, PadState { button: BTN_A, ..Default::default() }, 10);
    let push = PadState { stick_y: 80, button: BTN_A, ..Default::default() };
    hold(&mut s, push, 700);
    until(&mut s, "toll.on", 1, 60);
    wait(&mut s, 20);
    let block = at(&s, "block");
    assert!((block - Vec3::new(-161.0, -22.0, 95.0)).length() < 2.0, "it lies in the pan and goes no further: {block}");
    assert!(s.play.troubles.is_empty(), "{:?}", s.play.troubles);
}

#[test]
fn an_arrow_through_the_flame_brings_the_weight_down() {
    let Some(mut s) = begin("landing") else { return };
    s.play.save.equips.button_items[1] = ITEM_BOW;
    assert_eq!(fact(&s, "rope.on"), 0);
    let bow = PadState { button: BTN_CLEFT, ..Default::default() };
    hold(&mut s, bow, 3);
    wait(&mut s, 20);
    s.play.place_player(Vec3::new(-600.0, 0.0, -60.0), -0x4000);
    hold(&mut s, bow, 25);
    until(&mut s, "rope.on", 1, 40);
    // nothing falls where he can't see it
    wait(&mut s, 60);
    assert_eq!(fact(&s, "weight_b.on"), 0);
    s.play.place_player(Vec3::new(-552.0, 0.0, -110.0), 0x4000);
    wait(&mut s, 5);
    hold(&mut s, PadState { button: BTN_A, ..Default::default() }, 2);
    wait(&mut s, 80);
    hold(&mut s, PadState { stick_y: 80, ..Default::default() }, 15);
    until(&mut s, "weight_b.on", 1, 200);
    assert!(s.play.player().actor.world_pos.x > -460.0, "Link at {}", s.play.player().actor.world_pos);
    assert!(s.play.troubles.is_empty(), "{:?}", s.play.troubles);
}

#[test]
fn the_pans_hang_as_they_are_weighed() {
    let Some(mut s) = begin("hall") else { return };
    until(&mut s, "pan_w.count", -1, 5);
    until(&mut s, "pan_e.count", 1, 5);
    assert_eq!(at(&s, "weight_b"), Vec3::new(410.0, 580.0, -560.0));
    s.play.set_fact("weighhouse.rope.on", 1);
    until(&mut s, "weight_b.on", 1, 200);
    until(&mut s, "pan_w.count", 0, 100);
    until(&mut s, "pan_e.count", 0, 5);
    wait(&mut s, 60);
    let (pan, weight) = (at(&s, "pan_e"), at(&s, "weight_b"));
    assert!(pan.y.abs() < 1.0 && (weight - pan - Vec3::new(60.0, 0.0, -75.0)).length() < 1.0, "{pan} {weight}");
    // Link counts in the Iron Boots only
    s.play.place_player(Vec3::new(-350.0, 5.0, -485.0), i16::MIN);
    wait(&mut s, 60);
    assert_eq!(fact(&s, "pan_w.count"), 0);
    s.play.save.equip_from_pause_menu(EQUIP_TYPE_BOOTS, 2);
    wait(&mut s, 20);
    until(&mut s, "pan_w.count", -1, 120);
    let link = s.play.player().actor.world_pos;
    assert!((link.y + 360.0).abs() < 3.0, "Link rides it down: {link}");
    s.play.save.equip_from_pause_menu(EQUIP_TYPE_BOOTS, 1);
    wait(&mut s, 20);
    until(&mut s, "pan_w.count", 0, 120);
    assert!(s.play.troubles.is_empty(), "{:?}", s.play.troubles);
}
