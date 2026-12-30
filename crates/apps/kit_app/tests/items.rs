//! Items of a project's own, given, carried and handed over as a player would; and scripts that lead
//! Link to another place. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::{BTN_A, BTN_B, BTN_START, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start, load};
use kit_play::PlayExt;
use kit_project::{Asked, Facing, Project, Spawn};
use kit_world::message::{TEXT_STATE_EVENT, TEXT_STATE_NONE};
use kit_world::play::scripted_input;
use kit_world::transition::{TRANS_TYPE_FADE_BLACK, TRANS_TYPE_FADE_WHITE};
use serde_json::{Value, json};

const DAMPE: &str = "object_tk/gDampeSkel";

/// A yard with `things` in it and an empty cave; the project has a key and a pie, both the same model.
/// Link stands at (0, 0, 300), looking north.
fn world(f: &Folder, things: Value, conversations: Value, scripts: &[(&str, &str)]) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    let mut p = Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    p.add_place("cave", &f.0.join("level")).unwrap();
    for (place, spawn, z) in [("yard", "start", 300.0), ("yard", "well", -300.0), ("cave", "mouth", 100.0), ("cave", "back", -400.0)] {
        p.places.get_mut(place).unwrap().spawns.insert(spawn.into(), Spawn { at: [0.0, 0.0, z], facing: Facing(0.0), ..Default::default() });
    }
    p.info.facts.insert("mended".into(), Default::default());
    p.info.items = serde_json::from_value(json!({
        "clock_key": { "name": "the clock's key", "model": "own/key", "says": "You got the clock's key!\nIt's as long as your arm.", "icon": "key" },
        "pie": { "name": "a pie", "model": "own/key", "scale": 1.5 },
    }))
    .unwrap();
    p.places.get_mut("yard").unwrap().things = serde_json::from_value(things).unwrap();
    p.conversations = serde_json::from_value(conversations).unwrap();
    p.write().unwrap();
    export(&folder.join("models/key"), 0.0);
    std::fs::write(folder.join("models/key.json"), "{}").unwrap();
    for d in ["scripts", "textures"] {
        std::fs::create_dir_all(folder.join(d)).unwrap();
    }
    image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 160, 40, 255])).save(folder.join("textures/key.png")).unwrap();
    for (name, source) in scripts {
        std::fs::write(folder.join(format!("scripts/{name}.luau")), source).unwrap();
    }
    Start { folder, saves: Some(f.0.join("saves")), ..Default::default() }
}

fn play(start: &Start) -> Session {
    let mut s = Session::new(start.clone()).unwrap();
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    wait(&mut s, 40);
    s
}

fn wait(s: &mut Session, updates: usize) {
    for _ in 0..updates {
        s.play.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn press(s: &mut Session, button: u16) {
    s.play.tick_with(scripted_input(PadState::default(), PadState { button, ..Default::default() }));
}

fn put(s: &mut Session, x: f32, z: f32) {
    s.play.place_player(Vec3::new(x, 0.0, z), i16::MIN);
}

/// What the box says, if it's up.
fn words(s: &Session) -> String {
    if s.play.message_state() == TEXT_STATE_NONE {
        return String::new();
    }
    kit_world::message_text::decode(s.play.messages.clone().unwrap().raw(s.play.msg_ctx.text_id).unwrap_or_default())
}

/// Reads on, answering `choice`, until the box says `what`.
fn read(s: &mut Session, choice: u8, what: &str) {
    for _ in 0..60 {
        if words(s).starts_with(what) {
            return;
        }
        s.play.msg_ctx.choice_index = choice;
        press(s, BTN_A);
        wait(s, 9);
    }
    panic!("\"{what}\" never comes: {:?}, {:?}", words(s), s.play.troubles);
}

/// Reads what's left, until Link stands free.
fn read_out(s: &mut Session) {
    for _ in 0..40 {
        if s.play.message_state() == TEXT_STATE_NONE && s.play.player().state1 & (1 << 6 | 1 << 29 | 1 << 10) == 0 {
            return;
        }
        press(s, BTN_A);
        wait(s, 9);
    }
    panic!("he never gets away: {:?}", words(s));
}

fn sam(talks: &str) -> Value {
    json!({ "id": "sam", "prefab": "people/dampe", "at": [0, 0, 200], "facing": 180, "settings": { "talks": talks } })
}

/// Somebody gives Link the key and he holds it up; it's saved, goes with him, and somebody else takes it.
#[test]
fn a_key_is_given_carried_and_handed_over() {
    if no_pack() {
        return;
    }
    let f = Folder::new("own_key");
    let talk = json!({
        "sam": { "lines": [
            { "when": "has clock_key", "says": "You have it already." },
            { "says": "Take this to the smith.", "gives": "clock_key", "then": "go" },
            { "id": "go", "says": "Off with you." } ] },
        "smith": { "lines": [
            { "when": "mended", "says": "It ticks." },
            { "when": "has clock_key", "says": "Is that the key?", "choices": [
                { "says": "Here", "takes": "clock_key", "sets": { "mended": 1 }, "gives": "pie", "then": "thanks" },
                { "says": "No" } ] },
            { "id": "thanks", "when": "not has clock_key and has pie", "says": "Eat well." },
            { "says": "No key, no clock." } ] },
    });
    let smith = json!({ "id": "smith", "prefab": "people/dampe", "at": [400, 0, 200], "facing": 180, "settings": { "talks": "smith" } });
    let crow = json!({ "id": "sign", "prefab": "chests/big", "at": [-400, 0, 0], "when": "has clock_key", "settings": { "holds": "bow" } });
    let start = world(&f, json!([sam("sam"), smith, crow]), talk, &[]);
    let mut s = play(&start);
    let crow = |s: &Session| s.play.things.iter().find(|t| t.thing.name == "yard.sign").unwrap().actor.is_some_and(|h| s.play.actors.get(h).is_some());

    put(&mut s, 400.0, 250.0);
    wait(&mut s, 10);
    read(&mut s, 0, "No key");
    read_out(&mut s);
    assert!(!s.play.has("clock_key") && !crow(&s));

    put(&mut s, 0.0, 250.0);
    wait(&mut s, 10);
    read(&mut s, 0, "Take this");
    // From there to the key's own words Link has it over his head.
    let mut held = false;
    for _ in 0..200 {
        if words(&s).starts_with("You got the clock's key!") {
            break;
        }
        held |= s.play.player().unk_862 == kit_world::own_items::GI_OWN;
        if words(&s).starts_with("Take this") { press(&mut s, BTN_A) } else { wait(&mut s, 1) }
    }
    assert!(held && s.play.player().state1 & 1 << 10 != 0, "he holds it up: {:?}", words(&s));
    assert_eq!(words(&s), "You got the clock's key!\nIt's as long as your arm.");
    assert!(s.play.has("clock_key") && !s.play.has("pie"));
    read(&mut s, 0, "Off with you");
    read_out(&mut s);
    assert_eq!(s.play.player().unk_862, 0);
    wait(&mut s, 5);
    assert!(crow(&s), "a place's `when` knows of it");
    read(&mut s, 0, "You have it");
    read_out(&mut s);

    // Saved as a player saves it: Start, B, and A at "Yes".
    press(&mut s, BTN_START);
    wait(&mut s, 40);
    press(&mut s, BTN_B);
    wait(&mut s, 30);
    press(&mut s, BTN_A);
    wait(&mut s, 5);
    s.keep_save().unwrap();
    let mut s = play(&Start { carry_on: true, ..start.clone() });
    assert!(s.play.has("clock_key"));
    s.change_age().unwrap();
    wait(&mut s, 40);
    assert!(s.play.has("clock_key"));

    put(&mut s, 400.0, 250.0);
    wait(&mut s, 10);
    read(&mut s, 0, "Is that the key?");
    read(&mut s, 0, "You got a pie!");
    assert!(!s.play.has("clock_key") && s.play.has("pie"));
    read(&mut s, 0, "Eat well");
    read_out(&mut s);
    read(&mut s, 0, "It ticks");
    // A new game has neither.
    s.restart().unwrap();
    assert!(!s.play.has("clock_key") && !s.play.has("pie"));
}

/// A big chest holds one, and a new game starts with another.
#[test]
fn a_key_is_found_in_a_chest() {
    if no_pack() {
        return;
    }
    let f = Folder::new("own_chest");
    let start = world(&f, json!([{ "id": "chest", "prefab": "chests/big", "at": [0, 0, 100], "settings": { "holds": "clock_key" } }]), json!({}), &[]);
    let mut p = Project::read(&start.folder).unwrap();
    p.info.start.has = vec!["pie".into(), "bow".into()];
    p.write().unwrap();
    let mut s = play(&start);
    assert!(s.play.has("pie") && s.play.has("bow") && !s.play.has("clock_key"));
    // Its front is where it faces: north.
    s.play.place_player(Vec3::new(0.0, 0.0, 65.0), 0);
    wait(&mut s, 10);
    press(&mut s, BTN_A);
    for _ in 0..400 {
        wait(&mut s, 1);
        if !words(&s).is_empty() {
            break;
        }
    }
    assert!(words(&s).starts_with("You got the clock's key!"), "{:?}", words(&s));
    assert!(s.play.has("clock_key") && s.play.fact("yard.chest.opened") == 1);
}

/// A script gives and takes them; and its values can be lists of lists.
#[test]
fn a_script_gives_and_takes() {
    if no_pack() {
        return;
    }
    let f = Folder::new("own_script");
    let script = r#"
        function on_talk(me)
            assert(not link:take("clock_key"), "he hasn't got it")
            me:give("clock_key")
            assert(world.is("has clock_key and not has pie"))
            for _, line in me.values.lines do
                assert(me:ask(line.says, line.answers) == line.right)
            end
            assert(me.values.deep.er[2][1].name == "x" and me.values.deep.yes == true)
            assert(link:take("clock_key") and not link:take("clock_key") and not world.is("has clock_key"))
            assert(select(2, pcall(link.take, link, "clock_kye")):find("did you mean \"clock_key\"") ~= nil)
            assert(select(2, pcall(link.take, link, "bow")):find("only items of the project's own") ~= nil)
            assert(select(2, pcall(world.is, "has pi")):find("did you mean \"pie\"") ~= nil)
            me:set("on", true)
        end"#;
    let values = json!({
        "lines": [{ "says": "One?", "answers": ["Yes", "No"], "right": 1 }, { "says": "Two?", "answers": ["A", "B", "C"], "right": 1 }],
        "deep": { "er": [1, [{ "name": "x" }]], "yes": true },
    });
    let it = json!({ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 200], "facing": 180, "settings": { "script": "it", "model": DAMPE, "values": values } });
    let mut s = play(&world(&f, json!([it]), json!({}), &[("it", script)]));
    put(&mut s, 0.0, 250.0);
    wait(&mut s, 10);
    read(&mut s, 0, "You got the clock's key!");
    for what in ["One?", "Two?"] {
        for _ in 0..60 {
            if words(&s).starts_with(what) {
                break;
            }
            wait(&mut s, 5);
            if !words(&s).starts_with(what) {
                press(&mut s, BTN_A);
            }
        }
        assert!(words(&s).starts_with(what), "{what}: {:?} {:?}", words(&s), s.play.troubles);
    }
    read_out(&mut s);
    wait(&mut s, 5);
    assert_eq!((s.play.troubles.clone(), s.play.fact("yard.it.on")), (vec![], 1));
    assert!(!s.play.has("clock_key"));
}

/// Somebody's script takes Link to another place, by name; the way is dark, or white.
#[test]
fn a_script_leads_him_away() {
    if no_pack() {
        return;
    }
    for (way, at, fade) in [(r#""cave.back""#, ("cave", -400.0), TRANS_TYPE_FADE_BLACK), (r#""cave", "white""#, ("cave", 0.0), TRANS_TYPE_FADE_WHITE), (r#""yard.well", "black""#, ("yard", -300.0), TRANS_TYPE_FADE_BLACK)] {
        let f = Folder::new("go_to");
        let script = format!("function on_talk(me)\n me:say(\"Come.\")\n link:go_to({way})\n world.set(\"mended\", 1)\nend");
        let it = json!({ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 200], "facing": 180, "settings": { "script": "it", "model": DAMPE } });
        let start = world(&f, json!([it]), json!({}), &[("it", &script)]);
        // `cave` alone is its `start`.
        let mut p = Project::read(&start.folder).unwrap();
        p.places.get_mut("cave").unwrap().spawns.insert("start".into(), Spawn::default());
        p.write().unwrap();
        let mut s = play(&start);
        put(&mut s, 0.0, 250.0);
        wait(&mut s, 10);
        read(&mut s, 0, "Come.");
        let (mut left, mut faded) = (0, Vec::new());
        while left < 200 && !(s.play.player().actor.world_pos.z - at.1).abs().lt(&1.0) {
            if s.play.message_state() == TEXT_STATE_EVENT { press(&mut s, BTN_A) } else { wait(&mut s, 1) }
            if s.play.transition.trigger != 0 {
                faded.push(s.play.transition.ty);
            }
            left += 1;
        }
        assert_eq!((s.place(), s.play.fact("mended"), s.play.troubles.clone()), (at.0, 0, vec![]), "{way}");
        assert!(!faded.is_empty() && faded.iter().all(|t| *t == fade), "{way}: {faded:?}");
        // Both ways of the fade: he can go on once he's there.
        wait(&mut s, 60);
        assert!(s.play.transition.trigger == 0 && s.play.player().state1 & 1 << 29 == 0, "{way}");
        let from = s.play.player().actor.world_pos;
        for _ in 0..20 {
            s.play.tick_with(scripted_input(PadState::default(), PadState { stick_y: 80, ..Default::default() }));
        }
        assert!(s.play.player().actor.world_pos.distance(from) > 40.0, "{way}");
    }

    // As he comes in, and to a place whose name is put together wrong.
    let f = Folder::new("go_to_at_once");
    let script = "function on_start(me)\n if me.values.to then link:go_to(me.values.to) end\nend";
    let of = |to: &str| json!([{ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 200], "settings": { "script": "it", "values": { "to": to } } }]);
    let start = world(&f, of("cave.mouth"), json!({}), &[("it", script)]);
    let mut p = Project::read(&start.folder).unwrap();
    p.places.get_mut("cave").unwrap().spawns.get_mut("mouth").unwrap().walks_in = true;
    p.write().unwrap();
    let mut s = play(&start);
    wait(&mut s, 100);
    // He walks in, as he would out of a way he walked into.
    let z = s.play.player().actor.world_pos.z;
    assert!(s.place() == "cave" && (-150.0..60.0).contains(&z), "{} {z}", s.place());
    for (to, says) in [("cave.moth", "did you mean \"cave.mouth\"?"), ("cvae", "there's no place \"cvae\"")] {
        let f = Folder::new("go_nowhere");
        let s = play(&world(&f, of(to), json!({}), &[("it", script)]));
        assert!(s.play.troubles.len() == 1 && s.play.troubles[0].starts_with("scripts/it.luau, line 2: ") && s.play.troubles[0].contains(says), "{:?}", s.play.troubles);
    }
}

/// What `kit check` says of them.
#[test]
fn mistakes_with_items_are_named() {
    if no_pack() {
        return;
    }
    let f = Folder::new("own_mistakes");
    let talk = json!({ "sam": { "lines": [
        { "says": "a", "gives": "clock_kye" },
        { "says": "b", "takes": "pi" },
        { "says": "c", "takes": "hookshot" },
        { "says": "d", "when": "has clok_key" },
        { "says": "e", "takes": "pie", "choices": [{ "says": "y" }, { "says": "n", "takes": "pi" }] } ] } });
    let script = "function on_start(me)\n link:go_to(\"cave.moth\")\n link:go_to('cvae')\n me:give(\"pye\")\n link:take(\"hookshot\")\nend";
    let it = json!({ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 100], "settings": { "script": "it" } });
    let start = world(&f, json!([sam("sam"), it]), talk, &[("it", script)]);
    let mut p = Project::read(&start.folder).unwrap();
    p.info.start.has = vec!["pi".into()];
    p.info.items.extend(
        serde_json::from_value::<std::collections::BTreeMap<String, kit_project::OwnItem>>(json!({
            "bow": { "name": "a bow", "model": "own/key" },
            "has": { "name": "a has", "model": "own/key" },
            "lost": { "name": "a loss", "model": "own/keys", "icon": "nothing" },
            "theirs": { "name": "theirs", "model": "object_tk/gDampeSkel", "scale": 0 },
            "odd": { "name": "odd", "model": "own/key", "says": "\u{4e00}" },
        }))
        .unwrap(),
    );
    p.write().unwrap();
    let (_, w) = load(&start).unwrap();
    let said: Vec<String> = w.problems.iter().map(|p| p.to_string()).collect();
    let all = [
        "conversations/sam.json: line 1: there's no item \"clock_kye\"; did you mean \"clock_key\"?",
        "conversations/sam.json: line 2: there's no item \"pi\" in project.json's items; did you mean \"pie\"?",
        "conversations/sam.json: line 3: it can't take \"hookshot\": only items of the project's own can be taken",
        "conversations/sam.json: line 5: what comes of it is for its choices to say",
        "conversations/sam.json: line 5: there's no item \"pi\" in project.json's items",
        "scripts/it.luau: line 2: link:go_to: \"cave\" has no spawn \"moth\"; did you mean \"mouth\"?",
        "scripts/it.luau: line 3: link:go_to: there's no place \"cvae\"",
        "scripts/it.luau: line 4: me:give: there's no item \"pye\"",
        "scripts/it.luau: line 5: link:take: it can't take \"hookshot\"",
        "project.json: start: has: there's no item \"pi\"",
        "project.json: the item \"bow\": the original has an item of this name",
        "project.json: the item \"has\": this can't be an item's name",
        "project.json: the item \"lost\": there's no model \"own/keys\"; did you mean \"key\"?",
        "project.json: the item \"lost\": there's no picture textures/nothing.png",
        "project.json: the item \"theirs\": its model \"object_tk/gDampeSkel\" should be one of the project's own",
        "project.json: the item \"theirs\": its scale should be more than 0",
        "project.json: the item \"odd\": says: ",
    ];
    for what in all {
        assert!(said.iter().any(|s| s.starts_with(what)), "{what}: {said:#?}");
    }
    assert!(said.iter().any(|s| s.contains("when: ") && s.contains("did you mean \"clock_key\"?")), "{said:#?}");
}

/// One of the original's items with the project's words, and beside it one with its own.
#[test]
fn an_item_of_the_originals_has_words_of_the_projects() {
    if no_pack() {
        return;
    }
    let f = Folder::new("own_words");
    let gives = "function on_start(me)\n\tme:give(\"fairy_ocarina\")\n\tme:give(\"clock_key\")\nend";
    let start = world(&f, json!([{ "id": "stone", "prefab": "scripted/figure", "at": [0, 0, 250], "settings": { "script": "stone" } }]), json!({}), &[("stone", gives)]);
    let mut p = Project::read(&start.folder).unwrap();
    p.info.words.insert("fairy_ocarina".into(), "It's still warm.".into());
    p.write().unwrap();
    let mut s = play(&start);
    let mut said = Vec::new();
    for _ in 0..600 {
        let w = words(&s);
        if !w.is_empty() && said.last() != Some(&w) {
            said.push(w);
        }
        if words(&s).is_empty() { wait(&mut s, 1) } else { press(&mut s, BTN_A) }
    }
    assert!(said.iter().any(|w| w == "It's still warm."), "{said:?}");
    assert!(said.iter().any(|w| w.starts_with("You got the clock's key!")), "{said:?}");
    assert!(s.play.has("fairy_ocarina") && s.play.has("clock_key"));

    p.info.words.insert("fairy_ocarena".into(), "What?".into());
    let wrong: Vec<String> = p.check_things(&kit_play::overlays().catalogue()).into_iter().map(|p| p.what).collect();
    assert!(wrong.iter().any(|w| w.contains("fairy_ocarena")), "{wrong:?}");
}

/// A box takes him in the air, too: he needn't come down first.
#[test]
fn a_way_out_takes_link_as_he_falls() {
    if no_pack() {
        return;
    }
    let f = Folder::new("way_in_the_air");
    let way = json!({ "id": "way", "prefab": "exits/box", "at": [0, 300, 0], "settings": { "to": "cave.mouth", "size": [100, 60, 100] } });
    let mut s = play(&world(&f, json!([way]), json!({}), &[]));
    s.play.place_player(Vec3::new(0.0, 420.0, 0.0), 0);
    for _ in 0..12 {
        wait(&mut s, 1);
        if s.play.transition.trigger != 0 {
            break;
        }
    }
    let y = s.play.player().actor.world_pos.y;
    assert!(s.play.transition.trigger != 0 && y > 200.0, "he's at {y}");
}
