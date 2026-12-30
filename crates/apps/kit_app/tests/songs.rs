//! Songs in a project: one of its own in the place of one of the original's, taught by something with a
//! script, played by Link and heard by whoever listens. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, export, no_pack};
use eng_input::pad::{BTN_A, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, BTN_CUP, PadState};
use glam::Vec3;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_project::songs::OwnSong;
use kit_project::{Facing, Project, Spawn};
use kit_world::audio::offline::OfflineAudio;
use kit_world::audio::sfx::NA_SE_OC_OCARINA;
use kit_world::play::scripted_input;
use serde_json::json;

const SONG: [(&str, u16); 6] = [("left", BTN_CLEFT), ("down", BTN_CDOWN), ("right", BTN_CRIGHT), ("left", BTN_CLEFT), ("up", BTN_CUP), ("a", BTN_A)];

/// A yard with a stone 60 units before Link that teaches the song, and what says it heard one.
fn yard(f: &Folder, song: OwnSong) -> Start {
    export(&f.0.join("level"), 0.0);
    let folder = f.0.join("world");
    let mut p = Project::create(&folder, "Test", "yard", &f.0.join("level")).unwrap();
    for fact in ["learned", "heard", "wrong"] {
        p.info.facts.insert(fact.into(), Default::default());
    }
    p.info.start.has = vec!["fairy_ocarina".into()];
    p.info.songs.insert("lullaby".into(), song);
    let yard = p.places.get_mut("yard").unwrap();
    yard.spawns.insert("start".into(), Spawn { at: [0.0, 0.0, 300.0], facing: Facing(0.0), ..Default::default() });
    yard.things = serde_json::from_value(json!([
        { "id": "stone", "prefab": "scripted/figure", "at": [0, 0, 240], "settings": { "script": "stone" } },
        { "id": "ear", "prefab": "scripted/figure", "at": [900, 0, 0], "settings": { "script": "ear" } },
    ]))
    .unwrap();
    p.write().unwrap();
    std::fs::create_dir_all(folder.join("scripts")).unwrap();
    std::fs::write(folder.join("scripts/stone.luau"), "function on_start(me)\n\tme:teach(\"lullaby\", 100)\n\tworld.set(\"learned\", true)\nend").unwrap();
    let ear = "function on_start(me)\n\tme:note(\"left\", 3000)\n\twait(0.5)\n\tme:note()\nend\nfunction on_song(me, song)\n\tworld.set(if song == \"lullaby\" then \"heard\" else \"wrong\", true)\nend";
    std::fs::write(folder.join("scripts/ear.luau"), ear).unwrap();
    Start { folder, saves: Some(f.0.join("saves")), ..Default::default() }
}

fn own() -> OwnSong {
    OwnSong { name: "the Test's Lullaby".into(), notes: SONG.iter().map(|(n, _)| (n.to_string(), 0.3)).collect(), title: None }
}

fn wait(s: &mut Session, updates: usize) {
    hold(s, 0, updates);
}

fn hold(s: &mut Session, button: u16, updates: usize) {
    for i in 0..updates {
        // Down since the last update, but for the first.
        let before = if i == 0 { 0 } else { button };
        s.play.tick_with(scripted_input(PadState { button: before, ..Default::default() }, PadState { button, ..Default::default() }));
    }
}

fn until(s: &mut Session, what: &str, done: impl Fn(&Session) -> bool) {
    for _ in 0..600 {
        if done(s) {
            return;
        }
        wait(s, 1);
    }
    panic!("{what}: never; {:?}, mode {}, box {}", s.play.troubles, s.play.msg_ctx.msg_mode, s.play.message_state());
}

fn plays(s: &mut Session) {
    for (_, b) in SONG {
        hold(s, b, 4);
        wait(s, 3);
    }
}

fn session(start: &Start) -> Session {
    let mut s = Session::new(start.clone()).unwrap();
    // The ocarina is played by the audio's updates.
    let data = s.play.assets.as_ref().unwrap().pack.audio_data().unwrap();
    s.play.audio_side = Some(Box::new(OfflineAudio::new(&data, false)));
    assert!(s.problems().is_empty(), "{:?}", s.problems());
    wait(&mut s, 40);
    s
}

#[test]
fn a_song_of_its_own_is_taught_played_and_heard() {
    if no_pack() {
        return;
    }
    let f = Folder::new("songs-own");
    let start = yard(&f, own());
    let mut s = session(&start);
    // Before he knows it nobody hears it.
    s.play.place_player(Vec3::new(0.0, 0.0, 900.0), i16::MIN);
    hold(&mut s, BTN_CLEFT, 1);
    wait(&mut s, 30);
    plays(&mut s);
    wait(&mut s, 60);
    assert_eq!((s.play.fact("learned"), s.play.fact("heard")), (0, 0));
    let mut s = session(&start);
    hold(&mut s, BTN_CLEFT, 1);
    use kit_world::message::{MSGMODE_SONG_DEMONSTRATION, MSGMODE_SONG_PLAYBACK};
    until(&mut s, "it's played for him", |s| s.play.msg_ctx.msg_mode == MSGMODE_SONG_DEMONSTRATION);
    until(&mut s, "his turn", |s| s.play.msg_ctx.msg_mode == MSGMODE_SONG_PLAYBACK);
    wait(&mut s, 5);
    plays(&mut s);
    until(&mut s, "he has learned it", |s| s.play.fact("learned") == 1);
    assert!(s.play.save.check_quest_item(0x0C));
    assert!(s.play.troubles.is_empty(), "{:?}", s.play.troubles);
    // On his own, somewhere else.
    until(&mut s, "the box closed", |s| s.play.message_state() == 0);
    wait(&mut s, 40);
    let heard = s.play.fact("heard");
    s.play.set_fact("heard", 0);
    s.play.place_player(Vec3::new(0.0, 0.0, 900.0), i16::MIN);
    wait(&mut s, 10);
    hold(&mut s, BTN_CLEFT, 1);
    wait(&mut s, 30);
    plays(&mut s);
    until(&mut s, "it's heard", |s| s.play.fact("heard") == 1);
    assert_eq!((heard, s.play.fact("wrong")), (1, 0));
}

#[test]
fn somebody_plays_a_note_and_stops() {
    if no_pack() {
        return;
    }
    let f = Folder::new("songs-note");
    let mut s = Session::new(yard(&f, own())).unwrap();
    s.play.audio.log = Some(Default::default());
    wait(&mut s, 5);
    let log = s.play.audio.log.as_ref().unwrap();
    assert_eq!(log.sfx.iter().filter(|x| x.1 == NA_SE_OC_OCARINA).count(), 1);
    let loud = s.play.audio.ocarina.other_volume;
    assert!((0.3..0.9).contains(&loud), "{loud}");
}

#[test]
fn what_is_wrong_with_a_song_is_said() {
    let f = Folder::new("songs-wrong");
    let mut song = own();
    song.notes[1].0 = "sideways".into();
    song.notes[2].1 = 99.0;
    song.title = Some("nowhere".into());
    let start = yard(&f, song);
    let mut p = Project::read(&start.folder).unwrap();
    let s = p.info.songs["lullaby"].clone();
    p.info.songs.insert("lullabye".into(), s);
    let said: Vec<String> = p.check_things(&kit_play::overlays().catalogue()).into_iter().map(|p| p.what).collect();
    for part in ["\"sideways\"", "not 99", "textures/nowhere.png", "\"lullabye\""] {
        assert!(said.iter().any(|s| s.contains(part)), "{part}: {said:#?}");
    }
}
