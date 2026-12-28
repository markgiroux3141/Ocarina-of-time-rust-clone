//! Things, their settings and the facts between them.

use kit_project::*;

static SWITCH: Prefab = Prefab {
    name: "switches/floor",
    about: "",
    settings: &[Setting::new("works", Kind::Choice(&["once", "toggle"]), ""), Setting::new("lasts", Kind::Number(0.5, 60.0, None), ""), REMEMBERED],
    facts: &[Fact::new("on", "")],
    acts: &[],
};
static GATE: Prefab =
    Prefab { name: "gates/grate", about: "", settings: &[Setting::new("opens_when", Kind::When, "what opens it").needed(), Setting::new("camera", Kind::YesNo(true), "")], facts: &[], acts: &[] };
static CHEST: Prefab = Prefab {
    name: "chests/big",
    about: "",
    settings: &[Setting::new("holds", Kind::Item, ""), Setting::new("leads_to", Kind::Way, ""), Setting::new("size", Kind::Size([10.0; 3]), "")],
    facts: &[Fact::new("opened", "")],
    acts: &[],
};

static DIGGER: Prefab = Prefab {
    name: "people/digger",
    about: "",
    settings: &[Setting::new("talks", Kind::Talk, ""), Setting::new("walks", Kind::Path, "").points(2)],
    facts: &[Fact::new("talked", "")],
    acts: &[Act::new("dig", ""), Act::gesture("wave", "")],
};
static SHOP: Prefab = Prefab { name: "people/seller", about: "", settings: &[Setting::new("sells", Kind::Goods, "")], facts: &[], acts: &[] };
static BAT: Prefab = Prefab { name: "enemies/bat", about: "", settings: &[], facts: &[Fact::new("beaten", "")], acts: &[] };

fn kinds() -> Catalogue {
    Catalogue {
        prefabs: vec![&SWITCH, &GATE, &CHEST, &DIGGER, &BAT, &SHOP],
        items: vec!["hookshot", "small_key"],
        has: vec!["hookshot"],
        drops: vec!["heart"],
        mixes: vec![],
        wears: vec!["bunny_hood"],
        sells: vec![("deku_shield", Some(40)), ("hookshot", None)],
    }
}

fn project(things: &str) -> Project {
    let place = |t: &str| serde_json::from_str::<Place>(&format!("{{\"things\": [{t}]}}")).unwrap();
    let info = r#"{"format": 1, "name": "t", "start": {"place": "yard"}, "facts": {"met_zelda": {}, "eggs": {"starts": 2, "lasts": "until_you_leave"}}}"#;
    let mut cave = place("");
    cave.spawns.insert("mouth".into(), Spawn { at: [0.0; 3], facing: Facing(0.0), walks_in: false, room: 0 });
    Project {
        folder: Default::default(),
        info: serde_json::from_str(info).unwrap(),
        places: [("yard".to_string(), place(things)), ("cave".to_string(), cave)].into(),
        conversations: Default::default(),
        scripts: Default::default(),
        models: Default::default(),
        creatures: Default::default(),
    }
}

fn problems(things: &str) -> Vec<String> {
    project(things).check_things(&kinds()).into_iter().map(|p| p.what).collect()
}

const PAIR: &str = r#"{"id": "switch", "prefab": "switches/floor", "at": [0, 0, 0], "settings": {"works": "toggle", "remembered": false}},
    {"id": "gate", "prefab": "gates/grate", "at": [0, 0, -100], "facing": 90, "when": "adult or met_zelda", "settings": {"opens_when": "switch.on and has hookshot"}}"#;

#[test]
fn settings_are_read_with_their_defaults_and_whole_names() {
    let p = project(PAIR);
    assert_eq!(p.check_things(&kinds()), []);
    let things = &p.places["yard"].things;
    let (_, s) = p.settings(&kinds(), "yard", &things[0], &SWITCH, &mut |e| panic!("{e}"));
    assert_eq!((s.choice("works"), s.number("lasts"), s.yes_or("remembered", true)), (1, None, false));
    let (when, s) = p.settings(&kinds(), "yard", &things[1], &GATE, &mut |e| panic!("{e}"));
    assert_eq!(when.unwrap().to_string(), "adult or met_zelda");
    assert_eq!(s.when("opens_when").unwrap().to_string(), "yard.switch.on and has hookshot");
    assert!(s.yes("camera"));

    // From another place, and how long each lasts.
    let k = kinds();
    assert_eq!(p.fact(&k, "cave", "yard.switch.on").unwrap(), ("yard.switch.on".into(), FactInfo { starts: 0, lasts: Lasts::UntilYouLeave }));
    assert_eq!(p.fact(&k, "cave", "eggs").unwrap(), ("eggs".into(), FactInfo { starts: 2, lasts: Lasts::UntilYouLeave }));
}

#[test]
fn a_place_is_written_as_it_was_read() {
    let p = project(PAIR);
    let s = serde_json::to_string(&p.places["yard"]).unwrap();
    assert_eq!(serde_json::from_str::<Place>(&s).unwrap(), p.places["yard"]);
}

#[test]
fn mistakes_are_said_with_a_hint() {
    let one = |prefab: &str, settings: &str| {
        problems(&format!(r#"{{"id": "a", "prefab": "{prefab}", "at": [0, 0, 0], "settings": {{{settings}}}}}, {{"id": "switch", "prefab": "switches/floor", "at": [0, 0, 0]}}"#))
    };
    for (prefab, settings, says) in [
        ("gates/grat", "", "there's no prefab \"gates/grat\"; did you mean \"gates/grate\"?"),
        ("gates/grate", "", "needs its setting \"opens_when\": what opens it"),
        ("gates/grate", r#""opens_when": "swich.on""#, "there's no thing \"swich\" in \"yard\"; did you mean \"switch\"?"),
        ("gates/grate", r#""opens_when": "switch""#, "it's a thing: ask for one of its facts, such as switch.on"),
        ("gates/grate", r#""opens_when": "switch.open""#, "has no fact \"open\", only on"),
        ("gates/grate", r#""opens_when": "met_zelds""#, "did you mean \"met_zelda\"?"),
        ("gates/grate", r#""opens_when": "has hookshoot""#, "did you mean \"hookshot\"?"),
        ("gates/grate", r#""opens_when": "day and""#, "a condition should come after \"and\""),
        ("switches/floor", r#""works": "twice""#, "isn't one of once, toggle"),
        ("switches/floor", r#""lasts": 100"#, "should be a number from 0.5 to 60"),
        ("switches/floor", r#""last": 10"#, "there's no setting \"last\"; did you mean \"lasts\"?"),
        ("switches/floor", r#""remembered": "no""#, "should be true or false"),
        ("chests/big", r#""holds": "hokshot""#, "did you mean \"hookshot\"?"),
        ("chests/big", r#""leads_to": "cave.moth""#, "\"cave\" has no spawn \"moth\"; did you mean \"mouth\"?"),
        ("chests/big", r#""size": [1, 0, 1]"#, "each more than 0"),
    ] {
        let p = one(prefab, settings);
        assert!(p.len() == 1 && p[0].starts_with("a: ") && p[0].contains(says), "{settings}: {p:?}");
    }
    assert_eq!(one("chests/big", r#""leads_to": "cave""#), [""; 0]);
    let twice = problems(r#"{"id": "a", "prefab": "chests/big", "at": [0, 0, 0]}, {"id": "a", "prefab": "chests/big", "at": [0, 40000, 0]}"#);
    assert!(twice.len() == 2 && twice[0].contains("two things of this name") && twice[1].contains("too far out"), "{twice:?}");
}

#[test]
fn a_shops_shelves_are_checked_spot_by_spot() {
    let shop = |sells: &str| format!(r#"{{"id": "shop", "prefab": "people/seller", "at": [0, 0, 0], "settings": {{"sells": {sells}}}}}"#);
    for (sells, says) in [
        (r#""deku_shield""#, "should be a list of what's sold"),
        (r#"["deku_sheild"]"#, "spot 1: there's no thing to sell \"deku_sheild\"; did you mean \"deku_shield\"?"),
        (r#"[null, "hookshot"]"#, "spot 2: no shop of the original's sells hookshot, so it needs a price"),
        (r#"[{"item": "hookshot", "price": 501}]"#, "from 0 to 500"),
        (r#"[{"item": "deku_shield", "left": 0}]"#, "none left of it"),
        (r#"[{"item": "deku_shield", "cost": 3}]"#, "unknown field `cost`"),
        (r#"[{"item": "deku_shield", "when": "eggz >= 3"}]"#, "spot 1: when: "),
        ("[null, null, null, null, null, null, null, null, null]", "room for 8 things, not 9"),
    ] {
        let p = problems(&shop(sells));
        assert!(p.len() == 1 && p[0].starts_with("shop: ") && p[0].contains(says), "{sells}: {p:?}");
    }
    let sells = r#"["deku_shield", null, {"item": "hookshot", "price": 120, "name": "Old Hookshot", "left": 1, "when": "eggs >= 3"}]"#;
    let mut p = project(&shop(sells));
    assert_eq!(p.check_things(&kinds()), []);
    assert!(p.fact_uses(&kinds()).iter().any(|u| u.name == "eggs" && !u.read_by.is_empty()));
    // Written as short as it was, and asking the fact by its new name.
    let good = |p: &Project| Good::read(&p.places["yard"].things[0].settings["sells"][2]).unwrap().unwrap();
    assert_eq!(good(&p).write()["left"], 1);
    assert_eq!(Good::read(&"deku_shield".into()).unwrap().unwrap().write(), "deku_shield");
    p.rename(&kinds(), &names::Named::Fact, "eggs", "shells").unwrap();
    assert_eq!(good(&p).when.unwrap().to_string(), "shells >= 3");
}

/// A room's cleared where there's something to beat in it: asked for, listed, and nowhere else.
#[test]
fn a_rooms_cleared_when_it_has_something_to_beat() {
    let gate = |of: &str| format!(r#"{{"id": "gate", "prefab": "gates/grate", "at": [0, 0, 0], "settings": {{"opens_when": "{of}.cleared"}}}}, "#);
    let bat = |rooms: &str| format!(r#"{{"id": "bat", "prefab": "enemies/bat", "at": [0, 0, 0]{rooms}}}"#);
    for (of, rooms, fine) in [("room_0", "", true), ("yard.room_0", "", true), ("room_1", "", false), ("room_2", r#", "rooms": [2]"#, true), ("room_0", r#", "rooms": [2]"#, false)] {
        let things = gate(of) + &bat(rooms);
        let p = problems(&things);
        assert_eq!(p.is_empty(), fine, "{of}{rooms}: {p:?}");
        assert!(fine || p[0].contains("there's nothing to beat in room"), "{p:?}");
        let uses = project(&things).fact_uses(&kinds());
        assert_eq!(uses.iter().any(|u| of.ends_with(u.name.trim_start_matches("yard.").trim_end_matches(".cleared")) && !u.read_by.is_empty()), fine, "{uses:?}");
    }
}

/// A digger in the yard with a path, who says `lines`.
fn digger(settings: &str, lines: &str) -> Project {
    let mut p = project(&format!(r#"{{"id": "sam", "prefab": "people/digger", "at": [0, 0, 0], "settings": {settings}}}"#));
    p.places.get_mut("yard").unwrap().paths.insert("round".into(), vec![[0.0; 3], [100.0, 0.0, 0.0]]);
    p.conversations.insert("tour".into(), serde_json::from_str(&format!(r#"{{"lines": [{lines}]}}"#)).unwrap());
    p
}

#[test]
fn a_conversation_is_whoever_says_its() {
    let lines = r#"{"when": "me.talked and not wears bunny_hood", "says": "Again?", "then": "offer"},
        {"id": "offer", "says": "Dig?", "choices": [{"says": "Yes", "costs": 10, "too_poor": "poor", "does": "dig", "sets": {"eggs": 3}}, {"says": "No"}]},
        {"id": "poor", "says": "{ORIGINAL:0x85}", "gives": "hookshot"}"#;
    let p = digger(r#"{"talks": "tour", "walks": "round"}"#, lines);
    assert_eq!(p.check_things(&kinds()), []);
    let whens = p.said_by(&kinds(), "yard", &p.places["yard"].things[0], &p.conversations["tour"], &mut |e| panic!("{e}"));
    let whens: Vec<Option<String>> = whens.iter().map(|w| w.as_ref().map(|w| w.to_string())).collect();
    assert_eq!(whens, [Some("yard.sam.talked and not wears bunny_hood".to_string()), None, None]);
    assert_eq!(conversation::original_text(&p.conversations["tour"].lines[2].says), Some(0x85));
}

#[test]
fn a_conversations_mistakes_are_said() {
    let whats = |settings: &str, lines: &str| digger(settings, lines).check_things(&kinds()).into_iter().map(|p| format!("{}: {}", p.file, p.what)).collect::<Vec<_>>();
    assert_eq!(
        whats(r#"{"talks": "tuor", "walks": "rond"}"#, r#"{"says": "Hi."}"#),
        [
            "places/yard/place.json: sam: talks: there's no conversation \"tuor\"; did you mean \"tour\"? (they're the files in conversations)",
            "places/yard/place.json: sam: walks: this place has no path \"rond\"; did you mean \"round\"?",
        ]
    );
    let mut p = digger(r#"{"walks": "round"}"#, r#"{"says": "Hi."}"#);
    p.places.get_mut("yard").unwrap().paths.get_mut("round").unwrap().pop();
    assert_eq!(p.check_things(&kinds())[0].what, "sam: walks: the path \"round\" needs 2 points or more");
    let lines = r#"{"id": "a", "when": "me.taked", "says": "Hi.", "then": "b", "sets": {"yard.sam.talked": 1}},
        {"says": "One?", "does": "dance", "choices": [{"says": "Yes", "then": "a"}]},
        {"says": "Two?", "choices": [{"says": "Yes"}, {"gives": "hokshot"}]}"#;
    assert_eq!(
        whats(r#"{"talks": "tour"}"#, lines),
        [
            "conversations/tour.json: line 1 (\"a\"): it can't set \"yard.sam.talked\": a thing's facts are its own to change. Name one in project.json's facts",
            "conversations/tour.json: line 1 (\"a\"): there's no line \"b\"; did you mean \"a\"?",
            "conversations/tour.json: line 2: it has 1 choices: the message box shows two or three",
            "conversations/tour.json: line 2: what comes of it is for its choices to say",
            "conversations/tour.json: line 3: a choice has no words",
            "conversations/tour.json: line 3: there's no item \"hokshot\"; did you mean \"hookshot\"?",
            "places/yard/place.json: sam: talks: tour, line 1 (\"a\"): when: sam.taked: a people/digger has no fact \"taked\", only talked",
            "places/yard/place.json: sam: talks: tour, line 2: a people/digger can't \"dance\", only dig",
        ]
    );
}
