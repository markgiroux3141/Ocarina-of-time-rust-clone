//! A world's own creatures (`models/*.glb`) and enemies with a script, played in a project as a
//! player would. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::PadState;
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_play::scripted::Scripted;
use kit_project::{Facing, Project, Spawn};
use kit_world::collision_check::{AC_HIT, AC_HARD, AT_BOUNCED, AT_HIT};
use kit_world::play::{DrawOut, ViewInfo, scripted_input};
use serde_json::{Value, json};

/// A post 60 high of two bones, whose upper one leans over by so many degrees in each movement.
fn doll(moves: &[(&str, f32, f32)]) -> Vec<u8> {
    let (mut bin, mut views, mut accessors) = (Vec::<u8>::new(), vec![], vec![]);
    let mut put = |v: &[f32], kind: &str, wide: usize| {
        views.push(json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": v.len() * 4 }));
        accessors.push(json!({ "bufferView": views.len() - 1, "componentType": 5126, "count": v.len() / wide, "type": kind }));
        bin.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        accessors.len() - 1
    };
    let at = put(&[-10., 0., 0., 10., 0., 0., 0., 30., 0., -10., 30., 0., 10., 30., 0., 0., 60., 0.], "VEC3", 3);
    let bones = put(&[[0.0; 4]; 3].into_iter().chain([[1.0, 0.0, 0.0, 0.0]; 3]).flatten().collect::<Vec<_>>(), "VEC4", 4);
    let weights = put(&[[1.0, 0.0, 0.0, 0.0]; 6].concat(), "VEC4", 4);
    let animations: Vec<Value> = moves
        .iter()
        .map(|&(name, seconds, degrees)| {
            let half = degrees.to_radians() / 2.0;
            let (times, turns) = (put(&[0.0, seconds], "SCALAR", 1), put(&[0.0, 0.0, 0.0, 1.0, half.sin(), 0.0, 0.0, half.cos()], "VEC4", 4));
            json!({ "name": name, "samplers": [{ "input": times, "output": turns }], "channels": [{ "sampler": 0, "target": { "node": 1, "path": "rotation" } }] })
        })
        .collect();
    let says = json!({
        "asset": { "version": "2.0" }, "scenes": [{ "nodes": [0, 2] }], "buffers": [{ "byteLength": bin.len() }], "bufferViews": views, "accessors": accessors, "animations": animations,
        "nodes": [{ "name": "foot", "children": [1] }, { "name": "head", "translation": [0, 30, 0] }, { "name": "skin", "mesh": 0, "skin": 0 }],
        "skins": [{ "joints": [0, 1] }], "meshes": [{ "primitives": [{ "attributes": { "POSITION": at, "JOINTS_0": bones, "WEIGHTS_0": weights } }] }]
    });
    let mut text = says.to_string().into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let part = |kind: u32, b: &[u8]| [&(b.len() as u32).to_le_bytes()[..], &kind.to_le_bytes(), b].concat();
    let parts = [part(0x4E4F_534A, &text), part(0x004E_4942, &bin)].concat();
    [&b"glTF"[..], &2u32.to_le_bytes(), &(12 + parts.len() as u32).to_le_bytes(), &parts].concat()
}

/// A flat yard with `things` in it, `script` as `it` and the creature `post`; Link at (0, 0, 300) looks north.
fn yard(f: &Folder, things: Value, script: &str, moves: &[(&str, f32, f32)]) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    let mut p = Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    let yard = p.places.get_mut("yard").unwrap();
    yard.spawns.insert("start".into(), Spawn { at: [0.0, 0.0, 300.0], facing: Facing(0.0), ..Default::default() });
    yard.things = serde_json::from_value(things).unwrap();
    p.write().unwrap();
    for d in ["scripts", "models"] {
        std::fs::create_dir_all(folder.join(d)).unwrap();
    }
    std::fs::write(folder.join("scripts/it.luau"), script).unwrap();
    std::fs::write(folder.join("models/post.glb"), doll(moves)).unwrap();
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

fn foe(s: &mut Session) -> Option<&mut Scripted> {
    let h = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<Scripted>(h).is_some())?;
    s.play.actors.downcast_mut::<Scripted>(h)
}

/// As if a sword had cut it, that takes `damage`.
fn cut(s: &mut Session, damage: u8) {
    let it = foe(s).unwrap();
    it.body.as_mut().unwrap().base.ac_flags |= AC_HIT;
    (it.actor.col_chk_info.damage, it.actor.col_chk_info.damage_reaction) = (damage, 0);
    wait(s, 1);
}

fn enemy(more: Value) -> Value {
    let mut settings = json!({ "script": "it", "model": "own/post", "health": 3, "drops": "nothing" });
    settings.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    json!([{ "id": "it", "prefab": "scripted/enemy", "at": [0, 0, 0], "settings": settings }])
}

/// Its movements are called by their own names, at any speed, and it stands in `idle` by itself.
#[test]
fn a_creature_out_of_a_file_moves() {
    if no_pack() {
        return;
    }
    let f = Folder::new("creature");
    let script = r#"
        function on_start(me)
            wait_until(function() return me:near_link(150) end)
            me:play("walk", 0)
            wait(0.5)
            me:play("walk", 2)
            while me:step_to(link:pos(), 60, 90) > 60 do wait() end
            me:begin("lean")
            me:play_once("lean", 2)
            me:set("count", 1)
            assert(select(2, pcall(me.play, me, "wlak")):find("it has idle, lean, walk") ~= nil)
            assert(me:sees_link())
            me:set("on", me:seen())
        end"#;
    let things = json!([{ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 0], "settings": { "script": "it", "model": "own/post" } }]);
    let mut s = play(&yard(&f, things, script, &[("Idle", 1.0, 0.0), ("Armature|walk", 1.0, 40.0), ("lean", 0.5, 90.0)]));
    let head = |s: &mut Session| {
        use kit_world::actor_ctx::ActorImpl;
        foe(s).unwrap().render_state().joints.unwrap().rot[1 + 1][0]
    };
    assert_eq!(head(&mut s), 0);
    s.play.place_player(Vec3::new(0.0, 0.0, 120.0), i16::MIN);
    wait(&mut s, 8);
    let still = head(&mut s);
    wait(&mut s, 1);
    assert_eq!(head(&mut s), still, "as fast as nought");
    wait(&mut s, 12);
    let mut most = 0;
    for _ in 0..30 {
        wait(&mut s, 1);
        most = most.max(head(&mut s));
    }
    assert!(most > 0x3000, "it leaned as far as {most:#x}");
    wait(&mut s, 30);
    assert_eq!(s.play.troubles, Vec::<String>::new());
    assert_eq!((s.play.fact("yard.it.count"), s.play.fact("yard.it.on")), (1, 1));
    let z = foe(&mut s).unwrap().actor.world_pos.z;
    assert!((50.0..70.0).contains(&z), "it stopped at {z}");
}

/// Blows cost it its health, one at a time; it falls by its own movement, burns away and is beaten.
#[test]
fn an_enemy_of_ones_own_is_beaten() {
    if no_pack() {
        return;
    }
    let f = Folder::new("foe");
    let script = r#"
        function on_hit(me, by, cost)
            me:set("count", me:get("count") + 1)
            if cost == 0 then me:set("on", true) end
            assert(cost == 0 or me:health() == 3 - me:get("count"))
        end"#;
    let mut s = play(&yard(&f, enemy(json!({ "drops": "small_key" })), script, &[("idle", 1.0, 0.0), ("die", 1.0, 90.0)]));
    let at = foe(&mut s).unwrap().actor.world_pos;
    cut(&mut s, 1);
    cut(&mut s, 1);
    assert_eq!(foe(&mut s).unwrap().actor.col_chk_info.health, 1, "both count, if both are felt");
    assert!(!foe(&mut s).unwrap().foe.as_ref().unwrap().guards());
    wait(&mut s, 20);
    let back = foe(&mut s).unwrap().actor.world_pos.distance(at);
    assert!((10.0..60.0).contains(&back), "a blow pushed it back by {back}");
    assert_eq!((s.play.fact("yard.it.count"), s.play.fact("yard.it.on"), s.play.fact("yard.it.beaten")), (2, 0, 0));
    cut(&mut s, 1);
    wait(&mut s, 12);
    assert!(foe(&mut s).is_some(), "it takes its second to fall");
    wait(&mut s, 60);
    assert!(foe(&mut s).is_none());
    assert_eq!((s.play.troubles.clone(), s.play.fact("yard.it.beaten"), s.play.fact("yard.it.count")), (vec![], 1, 2));
    assert!(s.play.actors.all().into_iter().any(|h| s.play.actors.actor(h).unwrap().id == kit_play::en_item00::ACTOR_EN_ITEM00), "it left the key");
}

/// While it guards, nothing hurts it; lying low, nothing finds it. Its own `on_beaten` says how it goes.
#[test]
fn an_enemy_guards_and_lies_low() {
    if no_pack() {
        return;
    }
    let f = Folder::new("guards");
    let script = r#"
        function on_start(me)
            me:guard(true)
            wait_until(function() return me:get("count") == 1 end)
            me:guard(false)
            me:heal(2)
            wait_until(function() return me:near_link(100) end)
            me:lie_low(true)
        end
        function on_hit(me, by, cost)
            me:set("count", me:get("count") + 1)
        end
        function on_beaten(me)
            me:set("on", true)
            wait(3)
        end"#;
    let mut s = play(&yard(&f, enemy(json!({ "steady": true })), script, &[("idle", 1.0, 0.0)]));
    let hard = |s: &mut Session| foe(s).unwrap().body.as_ref().unwrap().base.ac_flags & AC_HARD != 0;
    assert!(hard(&mut s));
    cut(&mut s, 2);
    wait(&mut s, 2);
    assert!(!hard(&mut s));
    assert_eq!((foe(&mut s).unwrap().actor.col_chk_info.health, s.play.fact("yard.it.count")), (5, 1));
    let noticed = |s: &mut Session| foe(s).unwrap().actor.flags & kit_world::actor::ACTOR_FLAG_ATTENTION_ENABLED != 0;
    assert!(noticed(&mut s));
    cut(&mut s, 5);
    wait(&mut s, 40);
    assert_eq!((s.play.fact("yard.it.on"), s.play.fact("yard.it.beaten")), (1, 0), "on_beaten takes its three seconds");
    assert!(foe(&mut s).is_some() && !noticed(&mut s));
    wait(&mut s, 60);
    assert_eq!((foe(&mut s).is_none(), s.play.fact("yard.it.beaten"), s.play.troubles.len()), (true, 1, 0));

    let f = Folder::new("low");
    let mut s = play(&yard(&f, enemy(json!({})), script, &[("idle", 1.0, 0.0)]));
    cut(&mut s, 0);
    s.play.place_player(Vec3::new(0.0, 0.0, 70.0), i16::MIN);
    wait(&mut s, 3);
    assert!(!noticed(&mut s));
}

/// What hangs has its body below its spot, and is looked at by its lower end.
#[test]
fn a_body_hangs() {
    if no_pack() {
        return;
    }
    let f = Folder::new("hangs");
    let script = "function on_start(me) wait(1) me:body(-110, -10) end";
    let mut s = play(&yard(&f, enemy(json!({ "height": 60, "steady": true })), script, &[("idle", 1.0, 0.0)]));
    let is = |s: &mut Session| {
        let it = foe(s).unwrap();
        let d = &it.body.as_ref().unwrap().dim;
        (d.y_shift, d.height, it.actor.focus_pos.y.round() as i32)
    };
    let mut before = play(&yard(&Folder::new("stands"), enemy(json!({ "height": 60, "steady": true })), "function on_start(me) end", &[("idle", 1.0, 0.0)]));
    assert_eq!(is(&mut before), (0, 60, 60));
    wait(&mut s, 10);
    assert_eq!((is(&mut s), s.play.troubles.len()), ((-110, 100, -110), 0));
}

/// What its blow does is told to its script: Link is hit, too far off, or behind his shield.
#[test]
fn a_blow_hits_misses_or_is_blocked() {
    if no_pack() {
        return;
    }
    let f = Folder::new("strikes");
    let script = r#"
        local came = { missed = 1, hit = 2, blocked = 3 }
        function on_start(me)
            for i = 1, 3 do
                wait_until(function() return world.get("me.on") == 1 end)
                me:set("on", false)
                me:set("count", came[me:strike(70, 50, 0.3, i == 3 and 0 or 1.5, "knock")])
            end
        end"#;
    let mut s = play(&yard(&f, enemy(json!({ "steady": true })), script, &[("idle", 1.0, 0.0)]));
    // It looks north, as it's placed; Link is behind it.
    foe(&mut s).unwrap().actor.shape_rot.y = 0;
    let had = s.play.save.health;
    let strike = |s: &mut Session, spoil: u8| {
        s.play.set_fact("yard.it.on", 1);
        for _ in 0..12 {
            wait(s, 1);
            if spoil != 0 {
                foe(s).unwrap().foe.as_mut().unwrap().blow.base.at_flags |= spoil;
            }
        }
        s.play.fact("yard.it.count")
    };
    assert_eq!((strike(&mut s, 0), s.play.save.health), (1, had), "300 off");
    s.play.place_player(Vec3::new(0.0, 0.0, 60.0), i16::MIN);
    assert_eq!((strike(&mut s, 0), had - s.play.save.health), (2, 24), "a heart and a half");
    s.play.place_player(Vec3::new(0.0, 0.0, 600.0), i16::MIN);
    assert_eq!(strike(&mut s, AT_HIT | AT_BOUNCED), 3);
    assert_eq!(s.play.troubles, Vec::<String>::new());
}

/// The example of docs/engine/CREATURES.md: it comes, strikes, and Link is hurt.
#[test]
fn the_pages_example_fights() {
    if no_pack() {
        return;
    }
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/engine/CREATURES.md")).unwrap().replace("\r\n", "\n");
    let example = page.split("```lua\n").nth(1).unwrap().split("```").next().unwrap();
    let f = Folder::new("page");
    let mut s = play(&yard(&f, enemy(json!({})), example, &[("idle", 1.0, 0.0), ("walk", 1.0, 5.0), ("raise", 0.6, -30.0), ("blow", 0.4, 60.0)]));
    let had = s.play.save.health;
    wait(&mut s, 160);
    assert_eq!(s.play.troubles, Vec::<String>::new());
    assert!(s.play.save.health < had, "it's at {}", foe(&mut s).unwrap().actor.world_pos);
}

/// Only touching it hurts, if it's to.
#[test]
fn touching_it_hurts() {
    if no_pack() {
        return;
    }
    for (touch, cost) in [(0.0, 0), (0.25, 4)] {
        let f = Folder::new(&format!("touch{cost}"));
        let mut s = play(&yard(&f, enemy(json!({ "touch": touch, "steady": true })), "function on_start(me) end", &[("idle", 1.0, 0.0)]));
        let had = s.play.save.health;
        s.play.place_player(Vec3::new(0.0, 0.0, 26.0), i16::MIN);
        wait(&mut s, 6);
        assert_eq!(had - s.play.save.health, cost, "{touch}");
    }
}

/// A lamp lights whoever is near, as far as it reaches, and is gone with its place.
#[test]
fn a_lamp_lights_whats_near() {
    if no_pack() {
        return;
    }
    let f = Folder::new("lamp");
    let things = json!([{ "id": "lamp", "prefab": "lights/lamp", "at": [0, 50, 0], "settings": { "color": "#804020", "reach": 200, "flickers": false } }]);
    let s = play(&yard(&f, things, "", &[("idle", 1.0, 0.0)]));
    let lit = |z: f32| s.play.light_ctx.bind_all(Some(Vec3::new(0.0, 50.0, z))).into_iter().filter(|l| l.color[0] > l.color[2]).map(|l| l.color).collect::<Vec<_>>();
    assert_eq!(lit(100.0), [[96, 48, 24]], "three quarters of it, half way");
    assert_eq!(lit(-201.0), Vec::<[u8; 3]>::new());
}

/// What's wrong with a creature's file is said by its name, and a model can't be both kinds of file.
#[test]
fn a_bad_file_is_said() {
    if no_pack() {
        return;
    }
    let f = Folder::new("bad");
    let start = yard(&f, enemy(json!({})), "function on_start(me) end", &[("idle", 1.0, 0.0)]);
    let models = start.folder.join("models");
    std::fs::write(models.join("post.json"), r#"{ "parts": [{ "box": [4, 4, 4], "material": "shadow_temple:wall" }] }"#).unwrap();
    let said = |start: &Start| match Session::new(start.clone()) {
        Ok(s) => s.problems().iter().map(|p| format!("{p:?}")).collect::<Vec<_>>().join("\n"),
        Err(e) => format!("{e:#}"),
    };
    assert!(said(&start).contains("post"), "{}", said(&start));
    std::fs::remove_file(models.join("post.json")).unwrap();
    assert_eq!(said(&start), "");
    std::fs::write(models.join("post.glb"), b"not a model").unwrap();
    assert!(said(&start).contains("models/post.glb"), "{}", said(&start));
}

/// A model of one's own whose material flows and is seen through: a script fades it, and it's drawn no more once it's gone.
#[test]
fn water_of_its_own_flows_and_fades() {
    use kit_world::actor_ctx::ActorImpl;
    use kit_world::place_model::FADE_SEGMENT;
    if no_pack() {
        return;
    }
    let f = Folder::new("water");
    let script = r#"
        function on_start(me)
            wait_until(function() return me:near_link(150) end)
            me:fade(0.5)
            wait_until(function() return not me:near_link(200) end)
            me:fade(0)
        end"#;
    let things = json!([{ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 0], "settings": { "script": "it", "model": "own/water" } }]);
    let start = yard(&f, things, script, &[]);
    let dir = start.folder.join("models/water");
    export(&dir, 10.0);
    let mut level: Value = serde_json::from_slice(&std::fs::read(dir.join("level.json")).unwrap()).unwrap();
    let m = level["materials"][0].as_object_mut().unwrap();
    m.extend([("alpha".into(), json!("blend")), ("opacity".into(), json!(0.8)), ("scroll".into(), json!([3, -2]))]);
    std::fs::write(dir.join("level.json"), level.to_string()).unwrap();
    std::fs::write(start.folder.join("models/water.json"), json!({ "parts": [{ "box": [4, 4, 4], "material": "kokiri:wall" }] }).to_string()).unwrap();
    let mut s = play(&start);
    // How much of it there is and how far it has flowed, in the list of what's seen through.
    let seen = |s: &mut Session| {
        let state = foe(s).unwrap().render_state();
        let h = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<Scripted>(h).is_some()).unwrap();
        let mut out = DrawOut::default();
        s.play.actors.downcast::<Scripted>(h).unwrap().draw(&state, &s.play, &ViewInfo::new(Vec3::ZERO, glam::Mat4::IDENTITY), &mut out);
        assert!(out.opa.is_empty(), "nothing of it is solid");
        out.xlu.first().map(|d| {
            let v = d.params.segments.as_ref().unwrap();
            (v.prim[FADE_SEGMENT].unwrap()[3], v.tiles[8][0].unwrap())
        })
    };
    let (all, at) = seen(&mut s).expect("it's drawn");
    assert_eq!(all, 255);
    wait(&mut s, 5);
    let (_, then) = seen(&mut s).unwrap();
    assert_eq!(((then.0 + 256 - at.0) % 256, (then.1 + 256 - at.1) % 256), (15, 246), "five updates of 3 and -2");
    s.play.place_player(Vec3::new(0.0, 0.0, 120.0), i16::MIN);
    wait(&mut s, 4);
    assert_eq!(seen(&mut s).unwrap().0, 128);
    s.play.place_player(Vec3::new(0.0, 0.0, 600.0), i16::MIN);
    wait(&mut s, 4);
    assert_eq!(seen(&mut s), None);
}

#[test]
fn a_model_that_is_nothing_but_a_fire_is_drawn() {
    use kit_world::actor_ctx::ActorImpl;
    if no_pack() {
        return;
    }
    let f = Folder::new("flame");
    let things = json!([{ "id": "it", "prefab": "scripted/figure", "at": [0, 0, 0], "settings": { "script": "it", "model": "own/flame" } }]);
    let start = yard(&f, things, "function on_start(me) end", &[]);
    let dir = start.folder.join("models/flame");
    std::fs::create_dir_all(&dir).unwrap();
    let level = json!({ "name": "", "cameras": [], "materials": [], "objects": [], "surfaces": ["stone"], "start": [0, 0, 0], "problems": [], "rim": [0, 0],
        "flames": [{ "at": [0, 0, 0], "high": 15 }] });
    std::fs::write(dir.join("level.json"), level.to_string()).unwrap();
    std::fs::write(start.folder.join("models/flame.json"), json!({ "parts": [{ "box": [4, 4, 4], "material": "kokiri:wall" }] }).to_string()).unwrap();
    let mut s = play(&start);
    let state = foe(&mut s).unwrap().render_state();
    let h = s.play.actors.all().into_iter().find(|&h| s.play.actors.downcast::<Scripted>(h).is_some()).unwrap();
    let mut out = DrawOut::default();
    let eye = Vec3::new(0.0, 20.0, 100.0);
    let view = ViewInfo::new(eye, glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y));
    s.play.actors.downcast::<Scripted>(h).unwrap().draw(&state, &s.play, &view, &mut out);
    assert!(out.opa.is_empty() && !out.xlu.is_empty(), "a flame and nothing else");
}
