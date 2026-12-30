//! What the things of a world do that the original's can't, and what the world remembers: played in a
//! project, as a player would. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::{BTN_A, BTN_B, BTN_START, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_play::boss_goma::{self, BossGoma};
use kit_play::door_warp1::DoorWarp1;
use kit_play::en_box::{self, EnBox};
use kit_play::en_firefly::EnFirefly;
use kit_play::en_girla::EnGirlA;
use kit_play::en_zf::{self, EnZf};
use kit_play::gate::{self, Gate};
use kit_play::{en_dekunuts, en_hintnuts, en_sw};
use kit_play::obj_oshihiki::{self, ObjOshihiki};
use kit_project::{Facing, Project, Spawn};
use kit_world::collision_check::AC_HIT;
use kit_world::play::{PlayState, scripted_input};
use serde_json::{Value, json};

/// A project of a yard and a cave, both flat, with `things` in the yard.
fn yard(f: &Folder, things: Value) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    let mut p = Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    p.add_place("cave", &f.0.join("level")).unwrap();
    let spawn = |at, facing, walks_in| Spawn { at, facing: Facing(facing), walks_in, room: 0 };
    p.places.get_mut("cave").unwrap().spawns.insert("mouth".into(), spawn([0.0, 0.0, -500.0], 180.0, true));
    let yard = p.places.get_mut("yard").unwrap();
    yard.spawns.insert("start".into(), spawn([0.0, 0.0, 300.0], 0.0, false));
    yard.things = serde_json::from_value(things).unwrap();
    p.write().unwrap();
    Start { folder, saves: Some(f.0.join("saves")), all_items: true, ..Default::default() }
}

fn play(start: &Start) -> Session {
    let mut s = Session::new(start.clone()).unwrap();
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    run(&mut s, 40, PadState::default());
    s
}

fn run(s: &mut Session, updates: usize, pad: PadState) {
    for _ in 0..updates {
        s.play.tick_with(scripted_input(pad, pad));
    }
}

fn press(s: &mut Session, button: u16) {
    s.play.tick_with(scripted_input(PadState::default(), PadState { button, ..Default::default() }));
}

fn wait(s: &mut Session, updates: usize) {
    run(s, updates, PadState::default());
}

/// The stick held forward.
fn walk(s: &mut Session, updates: usize) {
    run(s, updates, PadState { stick_y: 80, ..Default::default() });
}

fn put(s: &mut Session, x: f32, z: f32) {
    s.play.place_player(Vec3::new(x, 0.0, z), i16::MIN);
}

fn gate(w: &PlayState) -> &Gate {
    w.actors.all().into_iter().find_map(|h| w.actors.downcast::<Gate>(h)).expect("a gate")
}

/// The things that are there now.
fn there(s: &Session) -> Vec<String> {
    s.play.things.iter().filter(|t| t.actor.is_some_and(|h| s.play.actors.get(h).is_some())).map(|t| t.thing.name.clone()).collect()
}

/// The place's name isn't lost, nor how it stands, when it's saved, left and come back to.
#[test]
fn a_gate_stays_open() {
    if no_pack() {
        return;
    }
    let f = Folder::new("gate");
    let start = yard(
        &f,
        json!([
            { "id": "switch", "prefab": "switches/floor", "at": [0, 0, 200] },
            { "id": "gate", "prefab": "gates/bars_small", "at": [0, 0, -100], "settings": { "opens_when": "switch.on" } },
            { "id": "plate", "prefab": "switches/floor", "at": [300, 0, 200], "settings": { "remembered": false } },
        ]),
    );
    let mut s = play(&start);
    assert_eq!(gate(&s.play).action, gate::Action::Shut);
    put(&mut s, 300.0, 200.0);
    wait(&mut s, 200);
    put(&mut s, 0.0, 200.0);
    wait(&mut s, 200);
    assert_eq!((gate(&s.play).action, s.play.fact("yard.switch.on"), s.play.fact("yard.plate.on")), (gate::Action::Open, 1, 1));
    assert_eq!(gate(&s.play).actor.world_pos.y, 100.0);

    // Saved as a player saves it: Start, B, and A at "Yes".
    s.keep_save().unwrap();
    assert!(Session::new(Start { carry_on: true, ..start.clone() }).is_err(), "nothing's saved yet");
    press(&mut s, BTN_START);
    wait(&mut s, 40);
    press(&mut s, BTN_B);
    wait(&mut s, 30);
    press(&mut s, BTN_A);
    wait(&mut s, 5);
    s.keep_save().unwrap();

    let mut s = play(&Start { carry_on: true, ..start.clone() });
    assert_eq!((gate(&s.play).action, gate(&s.play).actor.world_pos.y), (gate::Action::Open, 100.0));
    // What wasn't to be remembered isn't.
    assert_eq!((s.play.fact("yard.switch.on"), s.play.fact("yard.plate.on")), (1, 0));
    assert!(kit_world::item_names::has(&s.play.save, "hookshot"), "Link has what he had");
    // The other age remembers too; a new game doesn't.
    s.change_age().unwrap();
    wait(&mut s, 5);
    assert_eq!(gate(&s.play).action, gate::Action::Open);
    s.restart().unwrap();
    wait(&mut s, 5);
    assert_eq!(gate(&s.play).action, gate::Action::Shut);
}

#[test]
fn gates_close_again() {
    if no_pack() {
        return;
    }
    std::thread::scope(|t| {
        for g in ["bars_small", "bars_large", "great", "fence_slanted", "fence", "fence_tall"] {
            t.spawn(move || {
                let f = Folder::new(g);
                let prefab = format!("gates/{g}");
                let start = yard(
                    &f,
                    json!([
                        { "id": "plate", "prefab": "switches/floor", "at": [0, 0, 250], "settings": { "works": "held", "camera": false } },
                        { "id": "gate", "prefab": prefab, "at": [0, 0, -300], "settings": { "opens_when": "plate.on", "camera": false } },
                    ]),
                );
                let mut s = play(&start);
                let shut = gate(&s.play).actor.world_pos;
                put(&mut s, 0.0, 250.0);
                wait(&mut s, 300);
                let open = gate(&s.play).actor.world_pos;
                assert!(gate(&s.play).action == gate::Action::Open && (99.0..=201.0).contains(&open.distance(shut)), "{g} {open}");
                put(&mut s, 0.0, 500.0);
                wait(&mut s, 300);
                assert_eq!((gate(&s.play).action, gate(&s.play).actor.world_pos), (gate::Action::Shut, shut), "{g}");
                // Turned back halfway, it goes on from where it is.
                put(&mut s, 0.0, 250.0);
                wait(&mut s, 32);
                put(&mut s, 0.0, 500.0);
                wait(&mut s, 200);
                assert_eq!((gate(&s.play).action, gate(&s.play).actor.world_pos), (gate::Action::Shut, shut), "{g}");
            });
        }
    });
}

#[test]
fn a_switch_goes_off_in_time() {
    if no_pack() {
        return;
    }
    let f = Folder::new("time");
    let start = yard(&f, json!([{ "id": "switch", "prefab": "switches/floor", "at": [0, 0, 250], "settings": { "lasts": 5, "camera": false } }]));
    let mut s = play(&start);
    put(&mut s, 0.0, 250.0);
    wait(&mut s, 15);
    put(&mut s, 0.0, 500.0);
    wait(&mut s, 60);
    assert_eq!(s.play.fact("yard.switch.on"), 1);
    wait(&mut s, 60);
    assert_eq!(s.play.fact("yard.switch.on"), 0);
    // And again.
    put(&mut s, 0.0, 250.0);
    wait(&mut s, 15);
    assert_eq!(s.play.fact("yard.switch.on"), 1);
}

#[test]
fn ways_out_and_doors_lead_on() {
    if no_pack() {
        return;
    }
    let f = Folder::new("ways");
    let start = yard(
        &f,
        json!([
            { "id": "road", "prefab": "exits/box", "at": [0, 0, 0], "settings": { "to": "cave.mouth" } },
            { "id": "door", "prefab": "doors/plain", "at": [300, 0, 250], "settings": { "leads_to": "cave.mouth" } },
            { "id": "locked", "prefab": "doors/fire", "at": [-300, 0, 250], "settings": { "leads_to": "cave.mouth", "needs_key": true } },
            { "id": "shop", "prefab": "doors/field", "at": [600, 0, 250], "settings": { "leads_to": "cave", "opens_when": "time from 6:00 to 18:00", "says": "Closed.\n\nCome back in the morning." } },
        ]),
    );
    let mut s = play(&start);
    s.play.save.inventory.dungeon_keys[s.play.save.map_index as usize] = 0;
    walk(&mut s, 60);
    wait(&mut s, 60);
    assert_eq!((s.place(), s.play.player().actor.world_pos.x), ("cave", 0.0), "by the road");
    // He walked in, and stands a little way from the mouth.
    let z = s.play.player().actor.world_pos.z;
    assert!((-495.0..-300.0).contains(&z), "{z}");

    let through = |s: &mut Session, x: f32| {
        s.play.reload_scene(s.world.entrance("yard", "start").unwrap());
        wait(s, 40);
        put(s, x, 280.0);
        wait(s, 5);
        press(s, BTN_A);
        wait(s, 120);
        s.place().to_string()
    };
    assert_eq!(through(&mut s, 300.0), "cave", "by the door");
    assert_eq!(through(&mut s, -300.0), "yard", "it's locked");
    s.play.save.inventory.dungeon_keys[s.play.save.map_index as usize] = 2;
    assert_eq!(through(&mut s, -300.0), "cave");
    assert_eq!((s.play.fact("yard.locked.unlocked"), s.play.save.inventory.dungeon_keys[s.play.save.map_index as usize]), (1, 1));
    assert_eq!(through(&mut s, -300.0), "cave", "it stays unlocked");
    assert_eq!(s.play.save.inventory.dungeon_keys[s.play.save.map_index as usize], 1);
    assert_eq!(through(&mut s, 600.0), "cave", "the shop's open");
    s.play.save.day_time = 0xF000;
    assert_eq!(through(&mut s, 600.0), "yard", "and shut at night");
    assert_ne!(s.play.message_state(), kit_world::message::TEXT_STATE_NONE, "it says so");
}

#[test]
fn things_come_and_go() {
    if no_pack() {
        return;
    }
    let f = Folder::new("when");
    let start = yard(
        &f,
        json!([
            { "id": "by_day", "prefab": "pots/clay", "at": [0, 0, 200], "when": "day" },
            { "id": "by_night", "prefab": "pots/clay", "at": [100, 0, 200], "when": "night and child" },
            { "id": "after", "prefab": "pots/dungeon", "at": [-100, 0, 200], "when": "switch.on or not has hookshot" },
            { "id": "switch", "prefab": "switches/floor", "at": [300, 0, 250], "settings": { "camera": false } },
        ]),
    );
    let mut s = play(&start);
    assert_eq!(there(&s), ["yard.by_day", "yard.switch"]);
    // Out of his sight, the one goes and the other comes.
    s.play.save.day_time = 0xE000;
    s.play.place_player(Vec3::new(0.0, 0.0, 600.0), 0);
    wait(&mut s, 40);
    assert_eq!(there(&s), ["yard.by_night", "yard.switch"]);
    put(&mut s, 300.0, 250.0);
    wait(&mut s, 40);
    assert_eq!(there(&s), ["yard.by_night", "yard.after", "yard.switch"]);
}

/// The original's scenes tell 32 chests apart, and its collision holds 50 things.
#[test]
fn a_hundred_chests_remember() {
    if no_pack() {
        return;
    }
    let f = Folder::new("chests");
    let at = |i: i32| [(i % 10) * 120 - 540, 0, (i / 10) * 100 - 700];
    let chests: Vec<Value> = (0..100).map(|i| json!({ "id": format!("chest_{i}"), "prefab": "chests/small", "at": at(i), "facing": 180, "settings": { "holds": "blue_rupee" } })).collect();
    let start = yard(&f, chests.into());
    let mut s = play(&start);
    s.play.save.rupees = 0;
    for i in [0, 37, 99] {
        let [x, _, z] = at(i);
        put(&mut s, x as f32, z as f32 + 30.0);
        wait(&mut s, 5);
        press(&mut s, BTN_A);
        wait(&mut s, 150);
        press(&mut s, BTN_A);
        wait(&mut s, 40);
        assert_eq!(s.play.fact(&format!("yard.chest_{i}.opened")), 1, "chest {i}");
    }
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 40);
    assert_eq!(s.play.save.rupees, 15);
    let chests: Vec<&EnBox> = s.play.actors.all().into_iter().filter_map(|h| s.play.actors.downcast::<EnBox>(h)).collect();
    assert_eq!((chests.len(), chests.iter().filter(|c| c.action == en_box::Action::Open).count()), (100, 3));
    assert!(chests.iter().all(|c| c.actor.world_pos == c.actor.home_pos), "an opened one stays where it is");
    // Every one of them is solid.
    for i in 0..100 {
        let [x, _, z] = at(i);
        let (y, on) = s.play.col.entity_raycast_down(Vec3::new(x as f32, 100.0, z as f32));
        assert!(y > 5.0 && on.is_some(), "chest {i} {y}");
    }
}

/// The slow opening is a big chest's: a small one is kicked open even for a sword.
#[test]
fn a_small_chest_is_kicked_open() {
    if no_pack() {
        return;
    }
    let f = Folder::new("kicked");
    let chest = |id: &str, prefab: &str, x: i32| json!({ "id": id, "prefab": prefab, "at": [x, 0, 0], "facing": 180, "settings": { "holds": "kokiri_sword" } });
    let start = yard(&f, json!([chest("small", "chests/small", -200), chest("big", "chests/big", 200)]));
    let start = Start { all_items: false, ..start };
    for (x, slow, item) in [(-200.0, false, "small"), (200.0, true, "big")] {
        let mut s = play(&start);
        put(&mut s, x, 30.0);
        wait(&mut s, 5);
        press(&mut s, BTN_A);
        wait(&mut s, 5);
        let how = s.play.actors.all().into_iter().filter_map(|h| s.play.actors.downcast::<EnBox>(h)).map(|c| c.unk_1f4).find(|&n| n != 0);
        assert_eq!(how.map(|n| n > 0), Some(slow), "{item}");
        wait(&mut s, 200);
        press(&mut s, BTN_A);
        wait(&mut s, 40);
        assert_eq!(s.play.fact(&format!("yard.{item}.opened")), 1);
        assert_ne!(kit_world::item::item_check_obtainability(&s.play.save, 0x3B), kit_world::item::ITEM_NONE, "he has the sword");
    }
}

/// The original had a second block on the switch for when Link comes back.
#[test]
fn a_block_stays_on_its_switch() {
    if no_pack() {
        return;
    }
    let f = Folder::new("block");
    let start = yard(
        &f,
        json!([
            { "id": "plate", "prefab": "switches/floor", "at": [0, 0, 0], "settings": { "works": "held" } },
            { "id": "block", "prefab": "blocks/small", "at": [-300, 0, 0], "settings": { "stays_on_switch": true } },
            { "id": "loose", "prefab": "blocks/small", "at": [300, 0, 0] },
        ]),
    );
    let mut s = play(&start);
    let blocks = |s: &Session| ["yard.block", "yard.loose"].map(|n| s.play.things.iter().find(|t| t.thing.name == n).unwrap().actor.unwrap());
    let at = |s: &Session| blocks(s).map(|h| s.play.actors.actor(h).unwrap().world_pos);
    // As if Link had pushed them, the one into a hollow with a switch in it.
    for (h, to) in blocks(&s).into_iter().zip([Vec3::new(0.0, 40.0, 0.0), Vec3::new(300.0, 40.0, 200.0)]) {
        let b = s.play.actors.downcast_mut::<ObjOshihiki>(h).unwrap();
        (b.actor.world_pos, b.actor.home_pos, b.action) = (to, to, obj_oshihiki::Action::OnActor);
    }
    wait(&mut s, 60);
    let facts = |s: &Session| ["plate.on", "block.settled", "loose.settled"].map(|n| s.play.fact(&format!("yard.{n}")));
    assert_eq!((facts(&s), at(&s)[1]), ([1, 1, 0], Vec3::new(300.0, 0.0, 200.0)));
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 60);
    let [block, loose] = at(&s);
    assert_eq!((facts(&s), block.x, block.z, loose), ([1, 1, 0], 0.0, 0.0, Vec3::new(300.0, 0.0, 0.0)));
    assert!(block.y < 5.0, "{block}");
}

#[test]
fn a_pot_holds_its_heart_piece_once() {
    if no_pack() {
        return;
    }
    let f = Folder::new("pot");
    let start = yard(&f, json!([{ "id": "pot", "prefab": "pots/clay", "at": [0, 0, 250], "settings": { "holds": "heart_piece" } }]));
    let mut s = play(&start);
    s.play.save.inventory.quest_items &= 0x0FFF_FFFF;
    let pieces = |s: &Session| s.play.save.inventory.quest_items >> 28;
    for _ in 0..2 {
        put(&mut s, 0.0, 300.0);
        press(&mut s, BTN_B);
        wait(&mut s, 20);
        for _ in 0..8 {
            walk(&mut s, 4);
            wait(&mut s, 20);
            press(&mut s, BTN_A);
        }
        wait(&mut s, 60);
        assert_eq!((pieces(&s), s.play.fact("yard.pot.taken")), (1, 1));
        s.play.reload_scene(s.play.save.entrance_index);
        wait(&mut s, 40);
    }
}

/// A heart container for a boss of one's own: it comes once something has happened, gives a heart and fills them all, once.
#[test]
fn a_heart_container_is_taken_once() {
    if no_pack() {
        return;
    }
    let f = Folder::new("heart");
    let start = yard(
        &f,
        json!([
            { "id": "heart", "prefab": "bosses/heart_container", "at": [0, 0, 0], "when": "switch.on" },
            { "id": "switch", "prefab": "switches/floor", "at": [300, 0, 250], "settings": { "camera": false } },
        ]),
    );
    let mut s = play(&start);
    let hearts = s.play.save.health_capacity;
    s.play.save.health = 0x18;
    assert_eq!(there(&s), ["yard.switch"]);
    put(&mut s, 300.0, 250.0);
    wait(&mut s, 80);
    assert_eq!(there(&s), ["yard.heart", "yard.switch"]);
    put(&mut s, 0.0, 100.0);
    walk(&mut s, 20);
    for _ in 0..10 {
        wait(&mut s, 20);
        press(&mut s, BTN_A);
    }
    assert_eq!((s.play.save.health_capacity, s.play.save.health, s.play.fact("yard.heart.taken")), (hearts + 0x10, hearts + 0x10, 1));
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 40);
    assert_eq!(there(&s), ["yard.switch"]);
}

/// Dampé, who in the original is only ever in the graveyard, for a child, of an evening.
#[test]
fn dampe_digs_in_any_yard_at_noon() {
    if no_pack() {
        return;
    }
    std::thread::scope(|t| {
        for adult in [false, true] {
            t.spawn(move || dampe_digs(adult));
        }
    });
}

fn dampe_digs(adult: bool) {
    let f = Folder::new(if adult { "dampe_adult" } else { "dampe_child" });
    let mut start = yard(
        &f,
        json!([
            { "id": "sam", "prefab": "people/dampe", "at": [0, 0, 200], "facing": 180, "settings": { "talks": "tour", "treasure": "blue_rupee" } },
            { "id": "walker", "prefab": "people/dampe", "at": [600, 0, 0], "settings": { "walks": "round" } },
            { "id": "spot", "prefab": "ground/dig_spot", "at": [10, 0, 200] },
            { "id": "gate", "prefab": "gates/bars_small", "at": [0, 0, -400], "settings": { "opens_when": "paid_sam" } },
        ]),
    );
    let mut p = Project::read(&start.folder).unwrap();
    p.info.facts.insert("paid_sam".into(), Default::default());
    p.places.get_mut("yard").unwrap().paths.insert("round".into(), vec![[600.0, 0.0, -200.0], [800.0, 0.0, -200.0]]);
    let tour = json!({ "lines": [
        { "when": "not me.talked", "says": "I dig, whatever the hour.", "then": "offer" },
        { "id": "offer", "says": "Shall I?", "choices": [
            { "says": "Yes", "costs": 10, "too_poor": "poor", "sets": { "paid_sam": 1 }, "does": "dig", "then": "dug" },
            { "says": "No", "gives": "deku_nuts_5", "then": "bye" } ] },
        { "id": "poor", "says": "Ten Rupees, or no hole." },
        { "id": "bye", "says": "Some nuts for the road." },
        { "id": "dug", "when": "not me.found", "says": "Nothing." },
        { "id": "dug", "says": "What did I say?" }
    ] });
    p.conversations.insert("tour".into(), serde_json::from_value(tour).unwrap());
    p.write().unwrap();
    start.time = Some("12:00".parse().unwrap());
    start.link = Some(if adult { kit_project::Age::Adult } else { kit_project::Age::Child });
    let mut s = play(&start);
    let words = |s: &Session| {
        let table = s.play.messages.clone().unwrap();
        kit_world::message_text::decode(table.raw(s.play.msg_ctx.text_id).unwrap_or_default())
    };
    // Reads until the box says `what`, answering `choice`.
    let read = |s: &mut Session, choice: u8, what: &str| {
        for _ in 0..60 {
            if s.play.message_state() != kit_world::message::TEXT_STATE_NONE && words(s).starts_with(what) {
                return;
            }
            s.play.msg_ctx.choice_index = choice;
            press(s, BTN_A);
            wait(s, 9);
        }
        panic!("\"{what}\" never comes: {}", words(s));
    };
    put(&mut s, 0.0, 250.0);
    wait(&mut s, 10);
    s.play.save.rupees = 5;
    read(&mut s, 0, "I dig");
    read(&mut s, 0, "Ten Rupees");
    assert_eq!((s.play.fact("yard.sam.talked"), s.play.fact("paid_sam"), s.play.save.rupees), (1, 0, 5));
    wait(&mut s, 30);
    press(&mut s, BTN_A);
    wait(&mut s, 60);

    // He's known now, and goes straight to his offer. "No" gets Link the nuts, and a word after.
    s.play.save.rupees = 50;
    let nuts = |s: &Session| s.play.save.ammo(kit_world::item::ITEM_DEKU_NUT);
    s.play.save.inventory.ammo[kit_world::item::ITEM_DEKU_NUT as usize] = 0;
    read(&mut s, 1, "Shall I?");
    read(&mut s, 1, "Some nuts");
    assert_eq!(nuts(&s), 5);
    wait(&mut s, 30);
    press(&mut s, BTN_A);
    wait(&mut s, 60);

    // "Yes": he digs, finds something, and says so; the gate that asks whether he's paid opens.
    read(&mut s, 0, "Shall I?");
    read(&mut s, 0, "What did I say?");
    wait(&mut s, 30);
    press(&mut s, BTN_A);
    wait(&mut s, 120);
    assert_eq!((s.play.save.rupees, s.play.fact("yard.sam.found"), s.play.fact("paid_sam"), gate(&s.play).action), (40, 1, 1, gate::Action::Open));
    // The other one has walked his round whenever he was in view, and has nothing to say.
    let walker = s.play.things.iter().find(|t| t.thing.name == "yard.walker").unwrap().actor.unwrap();
    assert!(s.play.actors.actor(walker).unwrap().world_pos.distance(Vec3::new(600.0, 0.0, 0.0)) > 20.0);
}

/// In the original's graveyard he keeps the original's hours, which are a line of its file there.
#[test]
fn dampe_keeps_his_hours_in_the_graveyard() {
    if no_pack() {
        return;
    }
    let f = Folder::new("graveyard");
    let mut start = yard(&f, json!([]));
    let mut p = Project::read(&start.folder).unwrap();
    let c = kit_convert::place(&kit_world::pack::GamePack::open_default().unwrap(), "graveyard").unwrap();
    p.add_ready("graveyard", c.place, c.conversations, c.facts).unwrap();
    p.write().unwrap();
    start.place = Some("graveyard".into());
    let dampe = |s: &Session| there(s).contains(&"graveyard.dampe".to_string());
    for (time, age, is) in [
        ("17:50", kit_project::Age::Child, false),
        ("18:10", kit_project::Age::Child, true),
        ("20:50", kit_project::Age::Child, true),
        ("21:10", kit_project::Age::Child, false),
        ("12:00", kit_project::Age::Child, false),
        ("19:00", kit_project::Age::Adult, false),
    ] {
        (start.time, start.link) = (Some(time.parse().unwrap()), Some(age));
        assert_eq!(dampe(&play(&start)), is, "{time} {age:?}");
    }
    // He goes home at nine, and not only for who comes in later.
    (start.time, start.link) = (Some("20:55".parse().unwrap()), Some(kit_project::Age::Child));
    let mut s = play(&start);
    assert!(dampe(&s));
    s.play.save.day_time = 0xE200;
    wait(&mut s, 40);
    assert!(dampe(&s), "not before Link's eyes");
    let at = s.play.player().actor.world_pos;
    s.play.place_player(at, -0x4000);
    walk(&mut s, 3);
    s.play.place_player(at, -0x4000);
    wait(&mut s, 60);
    assert!(!dampe(&s));
}

/// A Keese with more in it than the original's, that guards a gate and carries the key.
#[test]
fn an_enemy_guards_a_gate_and_carries_a_key() {
    if no_pack() {
        return;
    }
    let f = Folder::new("keese");
    let start = yard(
        &f,
        json!([
            { "id": "guard", "prefab": "enemies/keese", "at": [0, 60, 0], "settings": { "perches": true, "health": 2, "hurts": 0, "drops": "small_key" } },
            { "id": "gate", "prefab": "gates/bars_small", "at": [0, 0, -400], "settings": { "opens_when": "guard.beaten", "camera": false } },
        ]),
    );
    let mut s = play(&start);
    let guard = |s: &Session| s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<EnFirefly>(h).is_some());
    // As if the Kokiri Sword had cut it.
    let cut = |s: &mut Session| {
        let k = s.play.actors.downcast_mut::<EnFirefly>(guard(s).unwrap()).unwrap();
        k.collider.base.ac_flags |= AC_HIT;
        (k.actor.col_chk_info.damage, k.actor.col_chk_info.damage_reaction) = (1, 0);
        wait(s, 90);
    };
    let keys = |s: &Session| s.play.actors.all().into_iter().filter(|&h| s.play.actors.actor(h).unwrap().id == kit_play::en_item00::ACTOR_EN_ITEM00).collect::<Vec<_>>();
    for time in 0..2 {
        assert_eq!((gate(&s.play).action, s.play.fact("yard.guard.beaten")), (gate::Action::Shut, 0), "{time}");
        cut(&mut s);
        assert!(guard(&s).is_some(), "it takes two");
        cut(&mut s);
        assert_eq!((guard(&s), s.play.fact("yard.guard.beaten")), (None, 1));
        wait(&mut s, 60);
        assert_eq!(gate(&s.play).action, gate::Action::Open);
        // The key is there until he has taken it, and only once.
        assert_eq!(keys(&s).len(), 1 - time);
        if let Some(&k) = keys(&s).first() {
            let at = s.play.actors.actor(k).unwrap().world_pos;
            put(&mut s, at.x, at.z);
            wait(&mut s, 20);
            assert_eq!(keys(&s).len(), 0);
        }
        // It's back when he comes again.
        s.play.reload_scene(s.play.save.entrance_index);
        wait(&mut s, 40);
    }
}

/// Two torches that burn for a while each, and for good once both do.
#[test]
fn torches_keep_each_other_lit() {
    if no_pack() {
        return;
    }
    let f = Folder::new("torches");
    let torch = |id: &str, x: i32| json!({ "id": id, "prefab": "torches/timed", "at": [x, 0, 200], "settings": { "lasts": 10, "lit_when": "left.lit and right.lit", "camera": false } });
    let start = yard(&f, json!([torch("left", -60), torch("right", 60), { "id": "gate", "prefab": "gates/bars_small", "at": [0, 0, -400], "settings": { "opens_when": "left.lit and right.lit", "camera": false } }]));
    let mut s = play(&start);
    // One alone goes out.
    s.play.set_fact("yard.left.lit", 1);
    wait(&mut s, 2);
    assert_eq!(s.play.fact("yard.left.lit"), 0);
    // Din's Fire on C-Left, between the two.
    put(&mut s, 0.0, 200.0);
    s.play.save.equip_item_on_c(0, 0x05);
    press(&mut s, eng_input::pad::BTN_CLEFT);
    wait(&mut s, 400);
    assert_eq!((s.play.fact("yard.left.lit"), s.play.fact("yard.right.lit"), gate(&s.play).action), (1, 1, gate::Action::Open));
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 40);
    assert_eq!((s.play.fact("yard.left.lit"), s.play.fact("yard.right.lit"), gate(&s.play).action), (1, 1, gate::Action::Open));
}

/// "Continue?", "No": the original goes to its title screen, which a project hasn't got.
#[test]
fn a_game_given_up_starts_again() {
    if no_pack() {
        return;
    }
    let f = Folder::new("over");
    let mut s = play(&yard(&f, json!([])));
    put(&mut s, 200.0, 200.0);
    s.play.save.health = 0;
    for _ in 0..1000 {
        // The stick at "No".
        s.play.pause_ctx.prompt_choice = 1;
        press(&mut s, BTN_A);
        s.after_update().unwrap();
        if s.play.save.health > 0 {
            break;
        }
    }
    wait(&mut s, 40);
    assert!(s.play.save.health > 0 && !s.play.given_up);
    assert_eq!(s.play.player().actor.world_pos.z, 300.0, "where a new game starts");
}

/// How many of an actor there are.
fn count(s: &Session, id: i16) -> usize {
    s.play.actors.all().into_iter().filter(|&h| s.play.actors.actor(h).is_some_and(|a| a.id == id)).count()
}

/// A bug let out by soft soil brings its Gold Skulltula, and once Link has the token neither is there.
#[test]
fn a_bug_in_the_soil_brings_a_gold_skulltula() {
    if no_pack() {
        return;
    }
    let f = Folder::new("soil");
    let start = yard(
        &f,
        json!([
            { "id": "soil", "prefab": "ground/bug_soil", "at": [0, 0, 200], "when": "not spider.taken" },
            { "id": "spider", "prefab": "skulltulas/gold", "at": [0, 0, 200], "when": "soil.fed", "settings": { "comes": "out_of_the_ground" } },
        ]),
    );
    let mut s = play(&start);
    let spiders = |s: &Session| count(s, en_sw::ACTOR_EN_SW);
    // A bottle of bugs on C-Left.
    let bugs = |s: &mut Session| {
        put(s, 0.0, 240.0);
        s.play.save.equip_item_on_c(0, 0x1D);
        press(s, eng_input::pad::BTN_CLEFT);
        wait(s, 500);
    };
    // Nothing for one that isn't fed, however often he comes.
    assert_eq!((spiders(&s), s.play.fact("yard.soil.fed")), (0, 0));
    bugs(&mut s);
    assert_eq!((spiders(&s), s.play.fact("yard.soil.fed")), (1, 1));
    // Leaving it there, he has to feed it again.
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 40);
    assert_eq!((spiders(&s), s.play.fact("yard.soil.fed")), (0, 0));
    bugs(&mut s);
    s.play.set_fact("yard.spider.taken", 1);
    s.play.reload_scene(s.play.save.entrance_index);
    wait(&mut s, 40);
    bugs(&mut s);
    assert_eq!((spiders(&s), there(&s)), (0, vec![]));
}

/// A scrub that isn't wanted any more takes its flower with it, and comes back with one.
#[test]
fn a_scrub_and_its_flower_go_together() {
    if no_pack() {
        return;
    }
    let f = Folder::new("flower");
    let start = yard(
        &f,
        json!([
            { "id": "switch", "prefab": "switches/floor", "at": [500, 0, 200] },
            { "id": "mad", "prefab": "enemies/mad_scrub", "at": [-100, 0, 900], "when": "not switch.on" },
            { "id": "scrub", "prefab": "enemies/deku_scrub", "at": [100, 0, 900], "when": "not switch.on" },
        ]),
    );
    let mut s = play(&start);
    let both = |s: &Session| (count(s, en_dekunuts::ACTOR_EN_DEKUNUTS), count(s, en_hintnuts::ACTOR_EN_HINTNUTS));
    assert_eq!(both(&s), (2, 2));
    s.play.set_fact("yard.switch.on", 1);
    wait(&mut s, 10);
    assert_eq!(both(&s), (0, 0));
    s.play.set_fact("yard.switch.on", 0);
    wait(&mut s, 10);
    assert_eq!(both(&s), (2, 2));
}

/// A shop in a yard: the last of something is sold, and stays so; something comes when it should.
#[test]
fn a_shop_sells_the_last_of_something() {
    if no_pack() {
        return;
    }
    let f = Folder::new("shop");
    let sells = json!([null, null, {"item": "heart_piece", "price": 7, "name": "Odd Stone", "says": "It beats.", "left": 1}, null, "deku_nuts_5", null, null, {"item": "bow", "price": 3, "when": "shop.sold_3"}]);
    let start = yard(&f, json!([{"id": "shop", "prefab": "people/goron_shopkeeper", "at": [0, 0, 100], "facing": 180, "settings": {"sells": sells, "welcome": "Hey!"}},
        {"id": "flag", "prefab": "signs/square", "at": [300, 0, 0], "when": "shop.sold_3", "settings": {"says": "Sold!"}}]));
    let mut s = play(&start);
    let goods = |s: &Session| s.play.actors.all().iter().filter_map(|h| s.play.actors.downcast::<EnGirlA>(*h)).map(|g| (g.thing.goods[0].as_ref().unwrap().item, g.sold_out)).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(goods(&s), [("heart_piece", false), ("deku_nuts_5", false)].into());
    // He's asked, the right shelf looked at, and its upper left spot chosen and bought.
    put(&mut s, 0.0, 170.0);
    s.play.save.rupees = 10;
    let buy = "n10,a1,n50,a1,n50,r3,n40,u3,n30,a1,n40,a1,n100,a1,n60,a1,n60,a1,n60,b1,n40,b1,n60";
    let mut prev = PadState::default();
    let mut seen = std::collections::BTreeSet::new();
    for now in eng_input::pad::script(buy).unwrap() {
        s.play.tick_with(scripted_input(prev, now));
        prev = now;
        seen.insert(s.play.msg_ctx.text_id);
    }
    assert_eq!((s.play.save.rupees, s.play.fact("yard.shop.sold_3")), (3, 1), "{seen:x?}");
    assert_eq!(goods(&s), [("heart_piece", true), ("deku_nuts_5", false), ("bow", false)].into());
    s.play.sram.writes += 1;
    s.keep_save().unwrap();
    // Whatever asks what's remembered finds it at once.
    let start = Start { carry_on: true, ..start };
    let mut s = Session::new(start.clone()).unwrap();
    wait(&mut s, 2);
    assert!(there(&s).iter().any(|t| t == "yard.flag"), "{:?}", there(&s));
    let s = play(&start);
    assert!(goods(&s).contains(&("heart_piece", true)));
}

/// Queen Gohma in a yard, turned a quarter from how her own room is: she's met, fought, beaten and left
/// by a blue warp that leads where the project says.
#[test]
fn queen_gohma_fights_in_a_yard() {
    if no_pack() {
        return;
    }
    let f = Folder::new("gohma");
    let start = yard(
        &f,
        json!([
            { "id": "gohma", "prefab": "bosses/gohma", "at": [-200, 0, 0], "settings": { "meets_at": "met", "leads_to": "cave.mouth", "gives": "kokiris_emerald", "health": 1 } },
            { "id": "slab", "prefab": "gates/slab", "at": [520, 0, -300], "facing": 270, "settings": { "opens_when": "not gohma.awake" } },
        ]),
    );
    // 300 and 650 from her in her own room, a quarter turn on, and so is the way he looks.
    let looks = -0x705C + 0x4000;
    let mut p = Project::read(&start.folder).unwrap();
    p.places.get_mut("yard").unwrap().spawns.insert("met".into(), Spawn { at: [450.0, 0.0, -300.0], facing: Facing::from_game_angle(looks), ..Default::default() });
    p.info.start.link = kit_project::Age::Child;
    p.write().unwrap();
    let mut s = play(&start);
    let pad = |s: &mut Session, pad: &str| {
        let mut prev = PadState::default();
        for p in eng_input::pad::script(pad).unwrap() {
            s.play.tick_with(scripted_input(prev, p));
            prev = p;
        }
    };
    let has = |s: &Session, name: &str| s.play.actors.all().iter().any(|&h| s.play.actors.get(h).is_some_and(|a| a.name() == name));
    let slab = |s: &Session| s.play.actors.all().iter().find_map(|&h| Some(s.play.actors.downcast::<Gate>(h)?.action)).unwrap();
    assert_eq!((s.play.fact("yard.gohma.awake"), slab(&s)), (0, gate::Action::Open));
    put(&mut s, 500.0, -300.0);
    wait(&mut s, 300);
    let a = &s.play.player().actor;
    assert_eq!((a.world_pos.x, a.world_pos.z, a.shape_rot.y), (450.0, -300.0, looks));
    assert_eq!((s.play.fact("yard.gohma.awake"), s.play.fact("yard.gohma.met"), slab(&s)), (1, 0, gate::Action::Shut));
    // Up at her, and she comes down.
    s.play.place_player(Vec3::new(330.0, 0.0, -220.0), looks);
    pad(&mut s, "n20,^2");
    run(&mut s, 60, PadState { stick_y: -25, ..Default::default() });
    wait(&mut s, 300);
    assert_eq!(s.play.fact("yard.gohma.met"), 1);
    fn she(s: &mut Session) -> &mut BossGoma {
        let h = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<BossGoma>(h).is_some()).expect("she's there");
        s.play.actors.downcast_mut::<BossGoma>(h).unwrap()
    }
    let g = she(&mut s);
    assert_eq!(g.actor.world_pos.y, 0.0, "she's on the floor");
    (g.action, g.frames_until_next_action, g.patience_timer) = (boss_goma::Action::FloorStunned, 300, 0);
    let (at, yaw) = (g.actor.world_pos, g.actor.world_rot.y);
    let r = eng_math::binang_to_rad(yaw);
    s.play.place_player(at + Vec3::new(r.sin(), 0.0, r.cos()) * 110.0, yaw.wrapping_add(i16::MIN));
    // The sword drawn, then a leap at her eye: a flat swing goes under it.
    pad(&mut s, "n10,b1,n30,z10,za1,z20,n1000");
    assert_eq!((s.play.fact("yard.gohma.beaten"), s.play.fact("yard.gohma.taken")), (1, 0));
    assert!(has(&s, "bosses/heart_container"));

    let warp = |s: &Session| s.play.actors.all().iter().find_map(|&h| Some(s.play.actors.downcast::<DoorWarp1>(h)?.actor.world_pos));
    let at = warp(&s).expect("she's left a warp");
    put(&mut s, at.x + 20.0, at.z);
    for _ in 0..300 {
        if s.place() == "cave" {
            break;
        }
        wait(&mut s, 1);
    }
    assert_eq!(s.place(), "cave");
    wait(&mut s, 2);
    assert!(s.play.holds(Some(&"has kokiris_emerald".parse().unwrap())));
    let y = s.play.player().actor.world_pos.y;
    assert!(y > 100.0, "he comes down out of the air, not from {y}");
    wait(&mut s, 200);
    let a = s.play.player().actor.world_pos;
    assert_eq!((a.x, a.y), (0.0, 0.0));

    // She stays beaten, and what she left is there.
    s.play.reload_scene(s.world.entrance("yard", "start").unwrap());
    wait(&mut s, 60);
    assert_eq!((has(&s, "bosses/gohma"), has(&s, "bosses/heart_container")), (false, true));
    assert_eq!((warp(&s).is_some(), slab(&s)), (true, gate::Action::Open));
    assert_ne!(s.play.player().action, kit_play::player::Action::BlueWarpArrive);
}

fn zf<'a>(s: &'a mut Session, thing: &str) -> &'a mut EnZf {
    let h = s.play.things.iter().find(|t| t.thing.name == thing).and_then(|t| t.actor).unwrap();
    s.play.actors.downcast_mut::<EnZf>(h).unwrap_or_else(|| panic!("no {thing}"))
}

/// Waits until `what` holds of it, Link well all the while.
fn until(s: &mut Session, thing: &str, updates: usize, what: impl Fn(&EnZf) -> bool) {
    for _ in 0..updates {
        s.play.save.health = 0x140;
        wait(s, 1);
        if what(zf(s, thing)) {
            return;
        }
    }
    let z = zf(s, thing);
    panic!("{thing} still does {:?} at {}", z.func, z.actor.world_pos);
}

/// As if a sword had cut it, once it can be.
fn cut(s: &mut Session, thing: &str, damage: u8) {
    until(s, thing, 400, |z| z.action < en_zf::ENZF_ACTION_STUNNED && z.alpha == 255);
    let z = zf(s, thing);
    z.body_collider.base.ac_flags |= AC_HIT;
    (z.actor.col_chk_info.damage, z.actor.col_chk_info.damage_reaction) = (damage, 0);
    wait(s, 1);
}

/// A Lizalfos goes for Link where it's placed, and a Dinolfos falls in when he comes near.
#[test]
fn a_lizalfos_fights_where_its_placed() {
    if no_pack() {
        return;
    }
    let f = Folder::new("lizalfos");
    let start = yard(
        &f,
        json!([
            { "id": "liz", "prefab": "enemies/lizalfos", "at": [0, 0, 0], "settings": { "health": 2, "hurts": 1 } },
            { "id": "din", "prefab": "enemies/dinolfos", "at": [0, 0, -700], "settings": { "drops_in": true, "health": 1 } },
        ]),
    );
    let mut s = play(&start);
    let health = s.play.save.health;
    for _ in 0..600 {
        wait(&mut s, 1);
        if s.play.save.health < health {
            break;
        }
    }
    assert_eq!((health - s.play.save.health, zf(&mut s, "yard.liz").action), (16, en_zf::ENZF_ACTION_ATTACK));
    cut(&mut s, "yard.liz", 1);
    assert_eq!((zf(&mut s, "yard.liz").func, s.play.fact("yard.liz.beaten")), (en_zf::Func::Damaged, 0));
    cut(&mut s, "yard.liz", 1);
    assert_eq!((zf(&mut s, "yard.liz").func, s.play.fact("yard.liz.beaten")), (en_zf::Func::Die, 1));
    wait(&mut s, 120);
    assert_eq!(there(&s), ["yard.din"]);

    let din = zf(&mut s, "yard.din");
    assert_eq!((din.func, din.alpha, din.actor.world_pos.y), (en_zf::Func::WaitAppear, 0, 300.0));
    put(&mut s, 0.0, -600.0);
    until(&mut s, "yard.din", 60, |z| z.func != en_zf::Func::WaitAppear);
    let din = zf(&mut s, "yard.din");
    assert_eq!((din.alpha, din.actor.world_pos.y), (255, 0.0));
    cut(&mut s, "yard.din", 1);
    assert_eq!(s.play.fact("yard.din.beaten"), 1);
}

/// Two that take turns: one keeps away until the other has had enough, or is beaten.
#[test]
fn two_lizalfos_take_turns() {
    if no_pack() {
        return;
    }
    let f = Folder::new("turns");
    let one = |id, x| json!({ "id": id, "prefab": "enemies/lizalfos", "at": [x, 0, 100], "settings": { "takes_turns": true, "hurts": 0 } });
    let mut s = play(&yard(&f, json!([one("a", -80), one("b", 80)])));
    let (mut fights, mut waits) = ("yard.a", "yard.b");
    if zf(&mut s, fights).waits {
        (fights, waits) = (waits, fights);
    }
    until(&mut s, waits, 400, |z| z.func == en_zf::Func::PairedIdleHop && z.actor.xz_dist_to_player >= 550.0);
    assert!(zf(&mut s, waits).is_sword_sheathed);
    // Followed to the yard's edge it stays on the ground.
    for _ in 0..12 {
        let at = zf(&mut s, waits).actor.world_pos;
        put(&mut s, at.x * 0.8, at.z * 0.8);
        wait(&mut s, 40);
    }
    let z = zf(&mut s, waits);
    assert!(z.waits && z.actor.world_pos.x.abs().max(z.actor.world_pos.z.abs()) > 700.0 && (-1.0..200.0).contains(&z.actor.world_pos.y), "{}", z.actor.world_pos);
    // From 6 under 4.
    cut(&mut s, fights, 3);
    until(&mut s, fights, 60, |z| z.waits);
    until(&mut s, waits, 400, |z| !z.waits && !z.is_sword_sheathed);
    assert!(zf(&mut s, fights).waits);
    zf(&mut s, fights).actor.col_chk_info.health = 1;
    cut(&mut s, waits, 6);
    until(&mut s, fights, 400, |z| !z.waits && !z.is_sword_sheathed);
    assert_eq!((zf(&mut s, fights).actor.col_chk_info.health, s.play.fact(&format!("{waits}.beaten"))), (3, 1));
}
