//! What the things of a world do that the original's can't, and what the world remembers: played in a
//! project, as a player would. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::{BTN_A, BTN_B, BTN_START, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_play::en_box::{self, EnBox};
use kit_play::en_firefly::EnFirefly;
use kit_play::gate::{self, Gate};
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
    p.add_ready("graveyard", c.place, c.conversations).unwrap();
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
