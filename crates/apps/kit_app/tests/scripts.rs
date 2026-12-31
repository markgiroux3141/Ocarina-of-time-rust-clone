//! Things that do what a script says, played in a project as a player would. Skipped without a
//! current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_play::scripted::{Scripted, Speech};
use kit_project::{Facing, Project, Spawn};
use kit_world::audio::offline::OfflineAudio;
use kit_world::audio::{NA_BGM_BOSS, NA_BGM_DISABLED, NA_BGM_ENEMY, SEQ_PLAYER_BGM_MAIN, SEQ_PLAYER_BGM_SUB};
use kit_world::collision_check::AC_HIT;
use kit_world::message::{TEXT_STATE_CHOICE, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use kit_world::play::scripted_input;
use serde_json::{Value, json};

const DAMPE: &str = "object_tk/gDampeSkel";

/// A flat yard with `things` in it, and `scripts`; Link stands at (0, 0, 300), looking north.
fn yard(f: &Folder, things: Value, scripts: &[(&str, &str)]) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    let mut p = Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    p.info.facts.insert("awake".into(), Default::default());
    let yard = p.places.get_mut("yard").unwrap();
    yard.spawns.insert("start".into(), Spawn { at: [0.0, 0.0, 300.0], facing: Facing(0.0), ..Default::default() });
    yard.paths.insert("round".into(), vec![[200.0, 0.0, -100.0], [200.0, 0.0, 0.0]]);
    yard.things = serde_json::from_value(things).unwrap();
    p.write().unwrap();
    std::fs::create_dir_all(folder.join("scripts")).unwrap();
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

/// Until `done`, for ten seconds at most.
fn until(s: &mut Session, what: &str, mut done: impl FnMut(&Session) -> bool) {
    for _ in 0..200 {
        if done(s) {
            return;
        }
        wait(s, 1);
    }
    panic!("{what}: never; {:?}, the box at {}", s.play.troubles, s.play.message_state());
}

fn press(s: &mut Session, button: u16) {
    s.play.tick_with(scripted_input(PadState::default(), PadState { button, ..Default::default() }));
}

fn put(s: &mut Session, x: f32, z: f32) {
    s.play.place_player(Vec3::new(x, 0.0, z), i16::MIN);
}

fn it(s: &Session) -> &Scripted {
    s.play.actors.all().into_iter().find_map(|h| s.play.actors.downcast::<Scripted>(h)).expect("a scripted thing")
}

fn stands_free(s: &Session) -> bool {
    let p = s.play.player();
    s.play.message_state() == TEXT_STATE_NONE && p.state1 & (1 << 6 | 1 << 29 | 1 << 10) == 0
}

/// Architecture's own example: it sleeps until Link comes near, speaks, and the world remembers.
#[test]
fn a_giant_wakes() {
    if no_pack() {
        return;
    }
    let f = Folder::new("giant");
    let script = r#"
        function on_start(me)
            me:play("gDampeRestAnim")
            if world.is("awake") then return end
            wait_until(function() return me:near_link(150) end)
            me:say("Who wakes me?")
            local n = me:ask("Shall I open\nthe gate?", { "Yes", "No" })
            if n == 1 then
                me:say("So be it.")
                world.set("awake", true)
            end
            me:set("count", n)
        end"#;
    let things = json!([
        { "id": "giant", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": { "script": "giant", "model": DAMPE, "scale": 0.03, "radius": 60 } },
        { "id": "gate", "prefab": "gates/bars_small", "at": [300, 0, -300], "settings": { "opens_when": "awake", "camera": false } },
    ]);
    let start = yard(&f, things, &[("giant", script)]);
    let mut s = play(&start);
    assert!(stands_free(&s) && s.play.fact("awake") == 0);
    put(&mut s, 0.0, 20.0);
    until(&mut s, "it speaks", |s| s.play.message_state() == TEXT_STATE_EVENT);
    assert_eq!((it(&s).speech.clone(), s.play.fact("yard.giant.count")), (Speech::Said, 0));
    // He's held while he listens.
    assert!(s.play.player().state1 & 1 << 6 != 0);
    press(&mut s, BTN_A);
    until(&mut s, "it asks", |s| s.play.message_state() == TEXT_STATE_CHOICE);
    press(&mut s, BTN_A);
    until(&mut s, "it answers", |s| s.play.message_state() == TEXT_STATE_EVENT);
    assert_eq!(s.play.fact("awake"), 0, "not before he has read it");
    press(&mut s, BTN_A);
    until(&mut s, "it lets him go", stands_free);
    assert_eq!((s.play.fact("awake"), s.play.fact("yard.giant.count")), (1, 1));
    assert_eq!(s.play.troubles, Vec::<String>::new());
    // The place again: it needn't be woken twice.
    s.change_age().unwrap();
    put(&mut s, 0.0, 20.0);
    wait(&mut s, 60);
    assert!(stands_free(&s));
}

/// Link asks; it talks, does something meanwhile, gives him something and talks on. Each time.
#[test]
fn a_shopkeeper_talks() {
    if no_pack() {
        return;
    }
    let f = Folder::new("keeper");
    let script = r#"
        function on_talk(me)
            if me:get("on") == 1 then return end
            me:say("One moment.")
            wait(1)
            me:turn_to(90)
            me:say("Here.")
            me:give(me.values.gift)
            me:say("Goodbye.")
            me:set("on", true)
        end"#;
    let things = json!([{ "id": "keeper", "prefab": "scripted/figure", "at": [0, 0, -100], "facing": 180, "settings": { "script": "keeper", "model": DAMPE, "animation": "gDampeRestAnim", "values": { "gift": "bow" } } }]);
    let mut s = play(&yard(&f, things, &[("keeper", script)]));
    put(&mut s, 0.0, -50.0);
    wait(&mut s, 5);
    assert!(stands_free(&s));
    press(&mut s, BTN_A);
    until(&mut s, "one moment", |s| s.play.message_state() == TEXT_STATE_EVENT);
    press(&mut s, BTN_A);
    wait(&mut s, 10);
    // No box, and he waits for it.
    assert!(it(&s).listening && !stands_free(&s) && s.play.message_state() != TEXT_STATE_EVENT);
    until(&mut s, "here", |s| s.play.message_state() == TEXT_STATE_EVENT);
    assert_eq!(it(&s).actor.shape_rot.y, Facing(90.0).game_angle());
    press(&mut s, BTN_A);
    until(&mut s, "the bow", |s| kit_world::item_names::has(&s.play.save, "bow"));
    for _ in 0..100 {
        wait(&mut s, 5);
        if s.play.message_state() == TEXT_STATE_EVENT {
            break;
        }
        press(&mut s, BTN_A);
    }
    press(&mut s, BTN_A);
    until(&mut s, "goodbye", stands_free);
    assert_eq!((s.play.fact("yard.keeper.on"), it(&s).listening), (1, false));
    // Nothing to say any more, which mustn't keep him.
    put(&mut s, 0.0, -50.0);
    wait(&mut s, 20);
    press(&mut s, BTN_A);
    wait(&mut s, 40);
    assert!(stands_free(&s), "{:?} {}", it(&s).speech, s.play.message_state());
    assert_eq!(s.play.troubles, Vec::<String>::new());
}

#[test]
fn he_pays_what_he_has() {
    if no_pack() {
        return;
    }
    let f = Folder::new("script_pays");
    let things = json!([{ "id": "keeper", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": { "model": DAMPE, "script": "sells" } }]);
    // The second time what's still being counted off would do for it, but isn't his any more.
    let sells = "function on_start(me)\n\twait(3)\n\tif link:pay(30) and not link:pay(30) and link:pay(5) then me:set(\"on\", 1) end\nend\n";
    let mut s = Session::new(yard(&f, things, &[("sells", sells)])).unwrap();
    s.play.save.rupees = 40;
    until(&mut s, "paid", |s| s.play.fact("yard.keeper.on") == 1);
    until(&mut s, "counted down", |s| s.play.save.rupees == 5);
    wait(&mut s, 20);
    assert_eq!(s.play.save.rupees, 5);
}

#[test]
fn it_walks_and_is_struck() {
    if no_pack() {
        return;
    }
    let f = Folder::new("walker");
    let script = r#"
        local struck = 0
        function on_start(me)
            for _, p in me:path() do
                me:turn_to(p, 720)
                assert(me:walk_to(p, 200), "stuck")
            end
            me:play_once("gDampeDigAnim")
            me:drop("green_rupee")
            me:show(false)
            me:set("on", true)
        end
        function on_hit(me)
            struck += 1
            me:sound("NA_SE_EV_DIG_UP")
            me:set("count", struck)
        end"#;
    let things = json!([{ "id": "walker", "prefab": "scripted/figure", "at": [0, 50, -100], "settings": { "script": "walker", "model": DAMPE, "animation": "gDampeWalkAnim", "path": "round" } }]);
    let mut s = play(&yard(&f, things, &[("walker", script)]));
    assert_eq!(it(&s).actor.world_pos.y, 0.0, "it stands on the ground");
    until(&mut s, "round it goes", |s| s.play.fact("yard.walker.on") == 1);
    assert!(it(&s).actor.world_pos.distance(Vec3::new(200.0, 0.0, 0.0)) < 1.0, "{}", it(&s).actor.world_pos);
    assert_eq!(it(&s).actor.shape_rot.y, Facing(180.0).game_angle());
    let h = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<Scripted>(h).is_some()).unwrap();
    for n in 1..=2 {
        s.play.actors.downcast_mut::<Scripted>(h).unwrap().body.as_mut().unwrap().base.ac_flags |= AC_HIT;
        wait(&mut s, 2);
        assert_eq!(s.play.fact("yard.walker.count"), n);
    }
    assert_eq!(s.play.troubles, Vec::<String>::new());
}

#[test]
fn a_lift_carries_link() {
    if no_pack() {
        return;
    }
    let f = Folder::new("lift");
    let script = r#"
        function on_start(me)
            wait_until(function() return world.is("awake") end)
            me:go_to(me:home() + vector.create(0, 100, 60), 100)
        end"#;
    let model = json!({ "script": "lift", "model": "object_hidan_objects/gFireTempleStonePlatform1DL", "shape": "object_hidan_objects/gFireTempleStonePlatform1Col" });
    let start = yard(&f, json!([{ "id": "lift", "prefab": "scripted/ground", "at": [0, 0, 0], "settings": model }]), &[("lift", script)]);
    let mut s = play(&start);
    s.play.place_player(Vec3::new(0.0, 300.0, 0.0), i16::MIN);
    wait(&mut s, 60);
    let on = s.play.player().actor.world_pos;
    s.play.set_fact("awake", 1);
    wait(&mut s, 60);
    let moved = s.play.player().actor.world_pos - on;
    assert!(moved.distance(Vec3::new(0.0, 100.0, 60.0)) < 1.0, "from {on} by {moved}");
}

/// What's wrong is said with its line: before it's played if it can be told, else as it happens;
/// and a script that's put right begins again where Link stands.
#[test]
fn a_script_is_put_right_as_it_runs() {
    if no_pack() {
        return;
    }
    let f = Folder::new("wrong");
    let thing = |id: &str, settings: Value| json!({ "id": id, "prefab": "scripted/figure", "at": [0, 0, -100], "settings": settings });
    let bad = [
        thing("a", json!({ "script": "typo" })),
        thing("b", json!({ "script": "fine", "model": "object_tk/gDampeSkle" })),
        thing("c", json!({ "script": "fien" })),
        thing("d", json!({ "script": "fine", "model": DAMPE, "animation": "gArmosHopAnim" })),
    ];
    let start = yard(&f, json!(bad), &[("typo", "function on_start(me)\n  if me then\nend"), ("fine", "function on_start(me) end"), ("spare", "function on_start(me) end")]);
    let (_, w) = kit_app::session::load(&start).unwrap();
    let said: Vec<String> = w.problems.iter().map(|p| p.to_string()).collect();
    assert_eq!(said.len(), 4, "{said:#?}");
    let has = |s: &str| assert!(said.iter().any(|p| p.contains(s)), "{s}: {said:#?}");
    has("scripts/typo.luau: line 3: Expected 'end'");
    has("b: model: the original has no model \"object_tk/gDampeSkle\"; did you mean \"object_tk/gDampeSkel\"?");
    has("there's no script \"fien\"; did you mean \"fine\"?");
    has("d: animation: the original has no animation \"object_tk/gArmosHopAnim\"; it's object_am/gArmosHopAnim");
    assert!(w.notes.iter().any(|n| n.file == "scripts/spare.luau"));

    let f = Folder::new("righted");
    let start = yard(&f, json!([thing("a", json!({ "script": "a" }))]), &[("a", "function on_start(me)\n  world.set(\"awaek\", true)\nend")]);
    let mut s = play(&start);
    assert_eq!(s.play.troubles, ["scripts/a.luau, line 2: there's no fact \"awaek\"; did you mean \"awake\"?"]);
    put(&mut s, 50.0, 100.0);
    wait(&mut s, 5);
    // (Another time than the last, for a clock that's coarse.)
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(start.folder.join("scripts/a.luau"), "function on_start(me)\n  world.set(\"awake\", true)\nend").unwrap();
    assert!(s.keep_up(), "{:?}", s.stuck);
    wait(&mut s, 3);
    assert_eq!((s.play.fact("awake"), s.play.troubles.len()), (1, 0));
    assert_eq!(s.play.player().actor.world_pos, Vec3::new(50.0, 0.0, 100.0));
}

/// Everything docs/engine/SCRIPTS.md says a script can ask is there, and its examples run.
#[test]
fn scripts_can_all_the_page_says() {
    if no_pack() {
        return;
    }
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/engine/SCRIPTS.md")).unwrap().replace("\r\n", "\n");
    let examples: Vec<&str> = page.split("```lua\n").skip(1).map(|e| e.split("```").next().unwrap()).collect();
    assert_eq!(examples.len(), 3);
    let all = r#"
        local v = vector.create
        function on_start(me)
            assert(me:pos() == me:home() and vector.magnitude(me:home() - v(0, 0, -100)) == 0)
            assert(math.abs(me:facing() - 90) < 0.1)
            me:put(v(10, 50, -100)) wait() assert(me:pos() == v(10, 50, -100), "it falls")
            me:face(180) assert(math.abs(me:facing() - 180) < 0.1)
            me:face(me:pos() + v(100, 0, 0)) assert(math.abs(me:facing() - 90) < 0.1)
            assert(me:go_to(v(10, 90, -100), 200) and me:pos().y == 90)
            me:turn_to(0, 720) assert(me:facing() < 0.1 or me:facing() > 359.9)
            assert(me:link_distance() > 300 and not me:near_link(300) and me:near_link(500))
            assert(#me:path() == 2 and me:path()[1].x == 200)
            me:scale(0.02) me:show(false) me:show(true)
            me:sound("NA_SE_EN_OWL_FLUTTER") world.sound("NA_SE_SY_CORRECT_CHIME")
            assert(link:pos().z == 300 and math.abs(link:facing()) < 0.1)
            me:set("count", 7) assert(me:get("count") == 7 and world.get("me.count") == 7 and world.is("it.count = 7 and me.count > 6"))
            world.set("yard.it.on", true) assert(world.is("it.on and not awake and day and child and not has bow"))
            assert(select(2, pcall(world.is, "has hookshto")):find("did you mean \"hookshot\"") ~= nil)
            assert(not world.is("wears iron_boots or wears bunny_hood") and not pcall(world.is, "wears iron_bots"))
            assert(select(2, pcall(world.is, "day and")) ~= nil)
            assert(not pcall(me.put, me, v(99999, 0, 0)) and not pcall(world.set, "awake", 0.5) and not pcall(me.give, me, "bwo"))
            assert(not pcall(me.ask, me, "One?", { "Only" }))
            me:scale(v(0.02, 0.01, 0.02)) me:tilt(10, -20) me:effect("dust") me:effect("fire", me:pos(), 0.5) me:effect("splash")
            assert(not me:link_on() and not pcall(me.effect, me, "dusk"))
            assert(world.where("it") == me:pos() and world.where("me") == me:pos() and not pcall(world.where, "at"))
            world.shake(5, 0.2) world.watch(v(0, 200, 300), me:pos(), 0.5) world.dark(0.7) assert(not pcall(world.dark))
            world.music("boss") assert(not pcall(world.music, "bosss")) world.music("none") world.music()
            wait(1.5) link:hurt(0.5) wait(1)
            world.set("awake", true)
            me:remove()
        end"#;
    let f = Folder::new("all");
    let settings = json!({ "script": "all", "model": DAMPE, "stands": false, "path": "round" });
    let mut s = play(&yard(&f, json!([{ "id": "it", "prefab": "scripted/figure", "at": [0, 0, -100], "facing": 90, "settings": settings }]), &[("all", all)]));
    wait(&mut s, 80);
    assert_eq!((s.play.troubles.clone(), s.play.fact("awake")), (vec![], 1));
    assert_eq!(s.play.save.health, 0x30 - 8, "half a heart of three");
    assert!(!s.play.actors.all().into_iter().any(|h| s.play.actors.downcast::<Scripted>(h).is_some()), "it's gone");

    for (i, e) in examples.iter().enumerate() {
        let f = Folder::new(&format!("example{i}"));
        let of = |prefab: &str, settings: Value| json!([{ "id": "it", "prefab": prefab, "at": [0, 0, -100], "settings": settings }]);
        let thing = match i {
            1 => of("scripted/ground", json!({ "script": "it", "model": "object_d_lift/gCollapsingPlatformDL", "shape": "object_d_lift/gCollapsingPlatformCol" })),
            _ => of("scripted/figure", json!({ "script": "it", "model": DAMPE, "path": "round" })),
        };
        let mut s = play(&yard(&f, thing, &[("it", e)]));
        put(&mut s, 0.0, 0.0);
        wait(&mut s, 200);
        assert_eq!(s.play.troubles, Vec::<String>::new(), "{e}");
    }
}

/// A boss's music, which an enemy's doesn't come over, and then the place's own again.
#[test]
fn a_script_picks_the_music() {
    if no_pack() {
        return;
    }
    let script = "function on_start(me) wait(4) world.music(\"boss\") wait(3) world.music(\"none\") wait(2) world.music() end";
    let f = Folder::new("music");
    let things = json!([{ "id": "it", "prefab": "scripted/enemy", "at": [0, 0, 0], "settings": { "script": "all", "model": DAMPE } }]);
    let mut s = play(&yard(&f, things, &[("all", script)]));
    let data = s.play.assets.as_ref().unwrap().pack.audio_data().unwrap();
    s.play.audio_side = Some(Box::new(OfflineAudio::new(&data, false)));
    let plays = |s: &Session| {
        let side = s.play.audio_side.as_ref().unwrap().as_any().downcast_ref::<OfflineAudio>().unwrap();
        [SEQ_PLAYER_BGM_MAIN, SEQ_PLAYER_BGM_SUB].map(|p| side.playing(p as usize).map_or(NA_BGM_DISABLED, |id| id as u16))
    };
    let (none, own) = (NA_BGM_DISABLED, s.play.sequence_ctx.seq_id as u16);
    wait(&mut s, 30);
    assert_eq!(plays(&s), [own, NA_BGM_ENEMY], "it's near");
    wait(&mut s, 60);
    assert_eq!(plays(&s), [NA_BGM_BOSS, none]);
    wait(&mut s, 60);
    assert_eq!(plays(&s), [none, none]);
    wait(&mut s, 40);
    assert_eq!(plays(&s), [own, NA_BGM_ENEMY]);
    assert!(s.play.troubles.is_empty(), "{:?}", s.play.troubles);
}

/// A chest says "Open", and once it's open "Check"; whoever doesn't say says "Speak".
/// What comes off his shield goes the way it faces: with him, and further when he leans it.
#[test]
fn his_shield_is_leant() {
    if no_pack() {
        return;
    }
    let f = Folder::new("shield");
    let script = "function on_start(me) while true do me:set(\"count\", math.floor((link:shield() - link:facing() + 540) % 360)) wait() end end";
    let things = json!([{ "id": "asks", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": { "script": "asks" } }]);
    let start = yard(&f, things, &[("asks", script)]);
    let file = start.folder.join("project.json");
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    p["start"]["link"] = json!("child");
    p["start"]["has"] = json!(["kokiri_sword", "deku_shield"]);
    std::fs::write(&file, p.to_string()).unwrap();
    let mut s = play(&start);
    let mut held = |x: i8| {
        for _ in 0..40 {
            let pad = PadState { button: eng_input::pad::BTN_R, stick_x: x, ..Default::default() };
            s.play.tick_with(scripted_input(pad, pad));
        }
        s.play.fact("yard.asks.count") - 180
    };
    let (straight, left, right) = (held(0), held(-60), held(60));
    eprintln!("straight {straight}, left {left}, right {right}");
    assert!(straight.abs() < 30, "{straight}");
    assert!(left < straight - 10 && right > straight + 10, "{left} {straight} {right}");
}

/// Whoever stands before somebody three times as tall sees no head, and speaks to them all the same.
#[test]
fn one_can_speak_to_a_giant() {
    if no_pack() {
        return;
    }
    for height in [60, 300] {
        let f = Folder::new(&format!("tall_{height}"));
        let things = json!([{ "id": "tall", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": { "script": "tall", "model": DAMPE, "height": height } }]);
        let mut s = play(&yard(&f, things, &[("tall", "function on_talk(me) me:say(\"Up here.\") end")]));
        put(&mut s, 0.0, -50.0);
        wait(&mut s, 20);
        assert_eq!(s.play.interface_ctx.unk_1f0, kit_world::interface::DO_ACTION_SPEAK, "{height} tall");
        press(&mut s, BTN_A);
        until(&mut s, "it answers", |s| s.play.message_state() == TEXT_STATE_EVENT);
    }
}

/// Behind a counter: too far off, unless it says from how far. What it drops can come down on his side of it.
#[test]
fn one_can_speak_over_a_counter() {
    use kit_world::interface::DO_ACTION_SPEAK;
    if no_pack() {
        return;
    }
    let script = "function on_talk(me) me:drop(\"purple_rupee\", me:pos() + vector.create(0, 20, 130)) me:say(\"There.\") end";
    for (settings, speaks) in [(json!({ "script": "seller", "model": DAMPE }), false), (json!({ "script": "seller", "model": DAMPE, "reach": 150 }), true)] {
        let f = Folder::new(&format!("counter_{speaks}"));
        let things = json!([{ "id": "seller", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": settings }]);
        let mut s = play(&yard(&f, things, &[("seller", script)]));
        put(&mut s, 0.0, 30.0);
        wait(&mut s, 20);
        assert_eq!(s.play.interface_ctx.unk_1f0 == DO_ACTION_SPEAK, speaks);
        if speaks {
            press(&mut s, BTN_A);
            until(&mut s, "it answers", |s| s.play.message_state() == TEXT_STATE_EVENT);
            press(&mut s, BTN_A);
            until(&mut s, "it's by his feet", |s| s.play.save.rupees == 50);
            assert_eq!(s.play.troubles, Vec::<String>::new());
        }
    }
}

#[test]
fn the_button_says_what_he_can_do() {
    use kit_world::interface::{DO_ACTION_CHECK, DO_ACTION_OPEN, DO_ACTION_SPEAK};
    if no_pack() {
        return;
    }
    let script = r#"
        function on_start(me)
            if me.values.word then me:button(me.values.word) end
        end
        function on_talk(me) me:button("check") end"#;
    for (values, word) in [(json!({}), DO_ACTION_SPEAK), (json!({ "word": "open" }), DO_ACTION_OPEN)] {
        let f = Folder::new(&format!("button_{word}"));
        let things = json!([{ "id": "lid", "prefab": "scripted/figure", "at": [0, 0, -100], "settings": { "script": "lid", "model": DAMPE, "values": values } }]);
        let mut s = play(&yard(&f, things, &[("lid", script)]));
        put(&mut s, 0.0, -50.0);
        wait(&mut s, 20);
        assert_eq!(s.play.interface_ctx.unk_1f0, word);
        press(&mut s, BTN_A);
        wait(&mut s, 40);
        assert_eq!((s.play.interface_ctx.unk_1f0, s.play.troubles.len()), (DO_ACTION_CHECK, 0));
    }
}
