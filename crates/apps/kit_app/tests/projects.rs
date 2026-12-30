//! A project made, played, drawn as the port draws the same level, and kept up with as its files
//! change. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use std::path::Path;
use std::time::{Duration, SystemTime};

use common::{Folder, export, no_pack};
use eng_input::pad::PadState;
use glam::Vec3;
use kit_app::session::{Session, Start, load};
use kit_play::PlayExt;
use kit_project::Project;

/// A project of one place, `yard`.
fn yard(f: &Folder) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    Start { folder, ..Default::default() }
}

/// The file's time moved on: two writes in a test can fall in one tick of the disk's clock.
fn touch(p: &Path, n: u64) {
    std::fs::File::options().write(true).open(p).unwrap().set_modified(SystemTime::now() + Duration::from_secs(n)).unwrap();
}

fn stand(s: &mut Session, updates: usize) {
    for _ in 0..updates {
        s.play.tick_with(kit_world::play::scripted_input(PadState::default(), PadState::default()));
    }
}

#[test]
fn a_spawn_of_another_place_is_found() {
    if no_pack() {
        return;
    }
    let f = Folder::new("spawn");
    let start = yard(&f);
    let of = |name: &str| start.folder.join("places").join(name).join("place.json");
    std::fs::create_dir_all(start.folder.join("places/cave")).unwrap();
    std::fs::write(of("yard"), r#"{ "spawns": { "start": { "at": [0, 0, 0] }, "gate": { "at": [10, 0, 0] } } }"#).unwrap();
    std::fs::write(of("cave"), r#"{ "spawns": { "start": { "at": [0, 0, 0] }, "ledge": { "at": [40, 0, 0] } } }"#).unwrap();
    let at = |place: Option<&str>, spawn: &str| {
        let p = load(&Start { place: place.map(Into::into), spawn: Some(spawn.into()), ..start.clone() }).unwrap().0;
        (p.info.start.place, p.info.start.spawn)
    };
    assert_eq!(at(None, "ledge"), ("cave".into(), "ledge".into()));
    // Where a new game starts comes first, and a place that's named stays.
    assert_eq!(at(None, "start"), ("yard".into(), "start".into()));
    assert_eq!(at(None, "gate"), ("yard".into(), "gate".into()));
    assert_eq!(at(Some("yard"), "ledge"), ("yard".into(), "ledge".into()));
}

#[test]
fn a_project_is_played_and_kept_up_with() {
    if no_pack() {
        return;
    }
    let f = Folder::new("live");
    let start = yard(&f);
    let place = start.folder.join("places/yard/place.json");
    let level = start.folder.join("places/yard/model/level.json");
    let mut s = Session::new(start.clone()).unwrap();
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    assert_eq!((s.place(), s.play.scene_id, s.play.player().adult), ("yard", kit_world::places::FIRST_PLACE, false));
    stand(&mut s, 40);
    s.play.place_player(Vec3::new(300.0, 0.0, 200.0), 0x4000);
    stand(&mut s, 5);
    assert!(!s.keep_up(), "nothing has changed");

    // The floor raised: Link stands where he stood, on the new one.
    export(&f.0.join("level"), 50.0);
    s.project.replace_model("yard", &f.0.join("level")).unwrap();
    touch(&level, 1);
    assert!(s.keep_up());
    stand(&mut s, 20);
    assert_eq!(s.play.player().actor.world_pos, Vec3::new(300.0, 50.0, 200.0));
    assert_eq!(s.here(), "\"name\": { \"at\": [300, 50, 200], \"facing\": 90 }");

    // And lowered.
    export(&f.0.join("level"), -80.0);
    s.project.replace_model("yard", &f.0.join("level")).unwrap();
    touch(&level, 2);
    assert!(s.keep_up());
    stand(&mut s, 5);
    assert_eq!(s.play.player().actor.world_pos, Vec3::new(300.0, -80.0, 200.0));

    // A mistake in a file: said, and played on.
    std::fs::write(&place, "{ \"musik\": \"none\" }").unwrap();
    touch(&place, 3);
    assert!(!s.keep_up());
    assert!(s.stuck.as_ref().is_some_and(|e| e.contains("place.json") && e.contains("musik")), "{:?}", s.stuck);
    stand(&mut s, 5);
    // Put right: the music's off.
    std::fs::write(&place, "{ \"music\": \"none\" }").unwrap();
    touch(&place, 4);
    assert!(s.keep_up());
    assert_eq!((s.stuck.as_deref(), s.play.sequence_ctx.seq_id), (None, kit_world::audio::NA_BGM_NO_MUSIC as u8));

    // The other age, in the same spot.
    s.change_age().unwrap();
    stand(&mut s, 5);
    assert!(s.play.player().adult);
    assert_eq!(s.play.player().actor.world_pos, Vec3::new(300.0, -80.0, 200.0));
}

#[test]
fn mistakes_are_named() {
    if no_pack() {
        return;
    }
    let f = Folder::new("mistakes");
    let start = yard(&f);
    let mut p = Project::read(&start.folder).unwrap();
    p.add_place("cave", &f.0.join("level")).unwrap();
    p.add_place("hall", &f.0.join("level")).unwrap();
    let yard = p.places.get_mut("yard").unwrap();
    yard.like = Some("spot4".into());
    yard.music = Some("kakariko_vilage".into());
    p.write().unwrap();
    std::fs::write(p.folder.join("places/cave/model/level.json"), "{").unwrap();
    std::fs::remove_file(p.folder.join("places/hall/model/level.json")).unwrap();
    let (_, w) = load(&start).unwrap();
    let said: Vec<String> = w.problems.iter().map(|p| p.to_string()).collect();
    assert_eq!(said.len(), 4, "{said:#?}");
    assert!(said.iter().any(|s| s.starts_with("places/yard/place.json: like: ") && s.contains("did you mean \"spot")), "{said:#?}");
    assert!(said.iter().any(|s| s.contains("did you mean \"kakariko_village\"")), "{said:#?}");
    assert!(said.iter().any(|s| s.starts_with("places/cave/model/level.json: ")), "{said:#?}");
    assert!(said.iter().any(|s| s.starts_with("places/hall/place.json: there's no level.json")), "{said:#?}");
    // The yard can still be played; a start in the cave can't.
    assert!(Session::new(start.clone()).is_ok());
    assert!(Session::new(Start { place: Some("cave".into()), ..start }).is_err());
}

/// What a place is like, by the original's name for it or by its file, and its own settings.
#[test]
fn a_place_is_like_one_of_the_originals() {
    if no_pack() {
        return;
    }
    let f = Folder::new("like");
    let start = yard(&f);
    let mut p = Project::read(&start.folder).unwrap();
    for (like, id) in [("death_mountain_crater", "yard"), ("spot17", "same")] {
        if id != "yard" {
            p.add_place(id, &f.0.join("level")).unwrap();
        }
        p.places.get_mut(id).unwrap().like = Some(like.into());
    }
    p.add_place("cooler", &f.0.join("level")).unwrap();
    let cooler = p.places.get_mut("cooler").unwrap();
    (cooler.like, cooler.hot, cooler.light) = (Some("spot17".into()), Some(false), Some("spot04".into()));
    // a house: its light and its music, and not its painted walls
    p.add_place("house", &f.0.join("level")).unwrap();
    p.places.get_mut("house").unwrap().like = Some("links_house".into());
    p.write().unwrap();
    let sky = |place: &str| Session::new(Start { place: Some(place.into()), ..start.clone() }).unwrap().play.scene.as_ref().unwrap().layer_data().skybox.skybox_id;
    assert_eq!((sky("house"), sky("cooler")), (kit_world::skybox::SKYBOX_NONE, kit_world::skybox::SKYBOX_UNSET_1D));
    let of = |place: &str| {
        let s = Session::new(Start { place: Some(place.into()), ..start.clone() }).unwrap();
        let (hot, seq, lights) = (
            s.play.scene.as_ref().unwrap().rooms[0].behavior[1] == kit_world::place_model::ROOM_ENV_HOT,
            s.play.sequence_ctx.seq_id,
            s.play.scene.as_ref().unwrap().layer_data().light_settings.clone(),
        );
        (hot, seq, lights)
    };
    let (yard, same, cooler) = (of("yard"), of("same"), of("cooler"));
    assert!(yard.0 && yard == same);
    // Navi doesn't tell the original's story in a place of one's own, here one like Kokiri Forest.
    p.add_place("woods", &f.0.join("level")).unwrap();
    p.places.get_mut("woods").unwrap().like = Some("kokiri_forest".into());
    p.write().unwrap();
    let mut woods = Session::new(Start { place: Some("woods".into()), ..start.clone() }).unwrap();
    assert_eq!((woods.play.c_up_elf_msgs, woods.play.elf_message_get_c_up_text()), (None, 0));
    assert!(!cooler.0 && cooler.1 == yard.1 && cooler.2 != yard.2);
}

/// Wide country is seen from further than the console could draw, in a haze of its own; everywhere else it's as it was.
#[test]
fn a_place_sees_as_far_as_it_says() {
    if no_pack() {
        return;
    }
    let f = Folder::new("sees");
    let start = yard(&f);
    let mut p = Project::read(&start.folder).unwrap();
    for id in ["near", "wide"] {
        p.add_place(id, &f.0.join("level")).unwrap();
        p.places.get_mut(id).unwrap().like = Some("hyrule_field".into());
    }
    let wide = p.places.get_mut("wide").unwrap();
    (wide.sees, wide.haze) = (Some(32000), Some("#93a9c4".parse().unwrap()));
    p.write().unwrap();
    assert_eq!(Project::read(&start.folder).unwrap().places["wide"], p.places["wide"]);
    let of = |place: &str| {
        let mut s = Session::new(Start { place: Some(place.into()), ..start.clone() }).unwrap();
        for _ in 0..5 {
            s.play.tick_with(kit_world::play::scripted_input(Default::default(), Default::default()));
        }
        let l = kit_app::rooms::lighting(&s.play, s.play.scene.as_ref().unwrap());
        let fog = l.fog.unwrap();
        // how much of it is haze, that far off
        let haze = |z: f32| {
            let ndc = (fog.far + fog.near) / (fog.far - fog.near) - 2.0 * fog.near * fog.far / ((fog.far - fog.near) * z);
            ((ndc * fog.multiplier + fog.offset) / 256.0).clamp(0.0, 1.0)
        };
        (fog.far, fog.color, haze(6000.0), haze(12000.0))
    };
    let (near, wide) = (of("near"), of("wide"));
    assert_eq!((near.0, wide.0), (12800.0, 32000.0));
    assert!(near.2 > 0.6 && wide.2 == 0.0 && (wide.3 - 0.583).abs() < 0.01, "{near:?} {wide:?}");
    assert!((wide.1 * 255.0 - glam::Vec3::new(147.0, 169.0, 196.0)).length() < 1.0 && near.1 != wide.1);
}

/// The same level at the same time, by the port's client and by the kit's, is the same picture.
#[test]
fn both_draw_the_same_picture() {
    let Ok((device, queue)) = eng_render::headless_device() else { return };
    if no_pack() {
        return;
    }
    let f = Folder::new("picture");
    let start = yard(&f);
    const SIZE: (u32, u32) = (640, 480);
    const UPDATES: usize = 50;
    let target = eng_render::Target::new(&device, SIZE.0, SIZE.1);

    let o = oot::Options { level: Some(f.0.join("level")), level_in_game: true, child: true, time: "10:00".into(), ..Default::default() };
    let mut a = oot::load_assets(&o).unwrap();
    let mut w = oot::new_play(&a, true);
    let mut gfx = oot::SceneGfx::new(&a);
    for _ in 0..UPDATES {
        w.tick_with(oot_game::play::scripted_input(PadState::default(), PadState::default()));
    }
    let frame = w.current_frame();
    oot::draw_frame(&mut eng_render::Renderer::new(&device, &queue), &device, &queue, &target, &mut a, &mut gfx, &w, &frame, false);
    let port = target.read_rgba(&device, &queue).unwrap();

    let mut s = Session::new(start).unwrap();
    stand(&mut s, UPDATES);
    let mut gfx = kit_app::draw::SceneGfx::new(&s.world.assets.pack).unwrap();
    let frame = s.play.current_frame();
    kit_app::draw::draw_frame(&mut eng_render::Renderer::new(&device, &queue), &device, &queue, &target, &mut gfx, &s.play, &frame, false);
    let kit = target.read_rgba(&device, &queue).unwrap();
    assert!(kit.chunks(4).any(|p| p != &kit[..4]), "a blank picture");
    assert!(port == kit, "{} of {} bytes differ", port.iter().zip(&kit).filter(|(a, b)| a != b).count(), kit.len());
}
