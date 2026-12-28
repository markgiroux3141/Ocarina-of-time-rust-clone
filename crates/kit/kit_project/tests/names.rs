//! Giving things other names, and who uses them.

use kit_project::*;

static SWITCH: Prefab = Prefab { name: "switches/floor", about: "", settings: &[], facts: &[Fact::new("on", "")], acts: &[] };
static GATE: Prefab = Prefab { name: "gates/grate", about: "", settings: &[Setting::new("opens_when", Kind::When, "")], facts: &[], acts: &[] };
static DOOR: Prefab = Prefab { name: "doors/plain", about: "", settings: &[Setting::new("leads_to", Kind::Way, "")], facts: &[], acts: &[] };
static OWL: Prefab = Prefab {
    name: "people/owl",
    about: "",
    settings: &[Setting::new("talks", Kind::Talk, ""), Setting::new("walks", Kind::Path, ""), Setting::new("script", Kind::Script, "")],
    facts: &[Fact::new("talked", "")],
    acts: &[],
};

fn kinds() -> Catalogue {
    Catalogue { prefabs: vec![&SWITCH, &GATE, &DOOR, &OWL], ..Default::default() }
}

fn project() -> Project {
    let place = |s: &str| serde_json::from_str::<Place>(s).unwrap();
    let info = r#"{"format": 1, "name": "t", "start": {"place": "yard", "spawn": "road"}, "facts": {"eggs": {"starts": 2}}}"#;
    let yard = r#"{"spawns": {"road": {"at": [0, 0, 0]}}, "paths": {"round": [[0, 0, 0]]}, "things": [
        {"id": "switch", "prefab": "switches/floor", "at": [0, 0, 0]},
        {"id": "gate", "prefab": "gates/grate", "at": [0, 0, 0], "when": "eggs > 1", "settings": {"opens_when": "( switch.on )  or cave.switch.on"}},
        {"id": "owl", "prefab": "people/owl", "at": [0, 0, 0], "settings": {"talks": "hoot", "walks": "round", "script": "fly"}}]}"#;
    let cave = r#"{"spawns": {"mouth": {"at": [0, 0, 0]}}, "things": [
        {"id": "switch", "prefab": "switches/floor", "at": [0, 0, 0]},
        {"id": "door", "prefab": "doors/plain", "at": [0, 0, 0], "settings": {"leads_to": "yard.road"}},
        {"id": "back", "prefab": "doors/plain", "at": [0, 0, 0], "settings": {"leads_to": "yard"}}]}"#;
    let hoot = r#"{"lines": [{"when": "not me.talked and switch.on", "says": "Hoo.", "sets": {"eggs": 3}}]}"#;
    Project {
        folder: Default::default(),
        info: serde_json::from_str(info).unwrap(),
        places: [("yard".to_string(), place(yard)), ("cave".to_string(), place(cave))].into(),
        conversations: [("hoot".to_string(), serde_json::from_str(hoot).unwrap())].into(),
        scripts: [("fly".to_string(), "if world.is(\"night and switch.on\") then world.set(\"eggs\", 0) end".to_string())].into(),
        models: Default::default(),
        creatures: Default::default(),
    }
}

fn setting(p: &Project, place: &str, thing: &str, name: &str) -> String {
    p.places[place].things.iter().find(|t| t.id == thing).unwrap().settings[name].as_str().unwrap().to_string()
}

#[test]
fn everything_that_names_it_follows() {
    let k = kinds();
    let mut p = project();
    // A thing: only this place's; the scripts that name it are said.
    assert_eq!(p.rename(&k, &Named::Thing("yard".into()), "switch", "lever").unwrap(), ["fly"]);
    assert_eq!(setting(&p, "yard", "gate", "opens_when"), "lever.on or cave.switch.on");
    assert_eq!(p.conversations["hoot"].lines[0].when.as_ref().unwrap().to_string(), "not me.talked and lever.on");
    p.rename(&k, &Named::Place, "cave", "grotto").unwrap();
    assert_eq!(setting(&p, "yard", "gate", "opens_when"), "lever.on or grotto.switch.on");
    p.rename(&k, &Named::Spawn("yard".into()), "road", "path").unwrap();
    assert_eq!((p.info.start.spawn.as_str(), setting(&p, "grotto", "door", "leads_to").as_str()), ("path", "yard.path"));
    p.rename(&k, &Named::Place, "yard", "garden").unwrap();
    assert_eq!((p.info.start.place.as_str(), setting(&p, "grotto", "door", "leads_to").as_str(), setting(&p, "grotto", "back", "leads_to").as_str()), ("garden", "garden.path", "garden"));
    p.rename(&k, &Named::Path("garden".into()), "round", "loop").unwrap();
    p.rename(&k, &Named::Conversation, "hoot", "hello").unwrap();
    p.rename(&k, &Named::Fact, "eggs", "cuccos").unwrap();
    assert_eq!((setting(&p, "garden", "owl", "walks"), setting(&p, "garden", "owl", "talks")), ("loop".into(), "hello".into()));
    assert_eq!((p.conversations["hello"].lines[0].sets["cuccos"], p.places["garden"].things[1].when.as_ref().unwrap().to_string()), (3, "cuccos > 1".into()));
    // Nothing is left that isn't there, but for the script, which is the author's.
    assert_eq!(p.check_things(&k), []);

    let mut refused = |to: &str| p.rename(&k, &Named::Thing("garden".into()), "lever", to).unwrap_err();
    assert!(refused("gate").contains("already"));
    assert!(refused("2x").contains("can't be a name") && refused("me").contains("can't be a name"));
    assert!(p.rename(&k, &Named::Fact, "cuccos", "night").is_err());
}

#[test]
fn what_isnt_renamed_stays_as_it_was_written() {
    let mut p = project();
    p.rename(&kinds(), &Named::Path("yard".into()), "round", "loop").unwrap();
    assert_eq!(setting(&p, "yard", "gate", "opens_when"), "( switch.on )  or cave.switch.on");
}

#[test]
fn who_uses_what() {
    let (k, p) = (kinds(), project());
    let uses = |w: Named, n: &str| p.uses(&k, &w, n).iter().map(Spot::to_string).collect::<Vec<_>>();
    assert_eq!(uses(Named::Thing("yard".into()), "switch"), ["yard.gate, opens_when", "hoot, line 1"]);
    assert_eq!(uses(Named::Thing("cave".into()), "switch"), ["yard.gate, opens_when"]);
    assert_eq!(uses(Named::Spawn("yard".into()), "road"), ["where a new game starts", "cave.door, leads_to"]);
    assert_eq!(uses(Named::Script, "fly"), ["yard.owl, script"]);

    let facts = p.fact_uses(&k);
    let of = |n: &str| facts.iter().find(|f| f.name == n).unwrap();
    let said = |s: &[Spot]| s.iter().map(Spot::to_string).collect::<Vec<_>>();
    assert_eq!(facts[0].name, "eggs");
    assert_eq!((said(&of("eggs").set_by), said(&of("eggs").read_by)), (vec!["hoot, line 1".to_string(), "the script fly".into()], vec!["yard.gate, when".to_string()]));
    assert_eq!(said(&of("yard.switch.on").read_by), ["yard.gate, opens_when", "hoot, line 1", "the script fly"]);
    assert_eq!(said(&of("yard.owl.talked").read_by), ["hoot, line 1"]);
    assert_eq!(said(&of("cave.switch.on").read_by), ["yard.gate, opens_when"]);
}

#[test]
fn new_things_have_names_of_their_own() {
    let p = project();
    let id = |k: &str| p.new_thing_id("yard", k);
    assert_eq!([id("switches/floor"), id("gates/grate"), id("torches/timed"), id("people/dampe"), id("chests/big")], ["switch_2", "gate_2", "torch", "dampe", "chest"]);
}
