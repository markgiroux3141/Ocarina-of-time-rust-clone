//! Every place of a world entered every way there is, as a child and an adult, by day and by night, with
//! a pad that does as it likes: nothing breaks, nothing that should be there stays away, and all that's
//! drawn can be. The world is Kokiri Forest with its houses, the Lost Woods and the Deku Tree as the
//! converter makes it, or `KIT_WALK`'s folder. Skipped without a current pack (`OOT_DATA_DIR`).

mod common;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{Folder, no_pack};
use eng_gfx::{DrawLists, MeshKey};
use eng_input::pad::{BTN_A, BTN_B, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, BTN_CUP, BTN_R, BTN_Z, PadState};
use kit_app::draw::SceneGfx;
use kit_app::session::{Session, Start};
use kit_play::PlayExt;
use kit_project::{Age, Project};
use kit_world::pack::GamePack;
use kit_world::play::{ViewInfo, scripted_input};

const FOREST: [&str; 11] =
    ["kokiri_forest", "links_house", "midos_house", "sarias_house", "twins_house", "know_it_all_bros_house", "kokiri_shop", "lost_woods", "sacred_forest_meadow", "deku_tree", "deku_tree_boss"];
const UPDATES: usize = 300;

thread_local!(static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

struct Said;

impl log::Log for Said {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Warn
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            SAID.with_borrow_mut(|s| s.push(r.args().to_string()));
        }
    }
    fn flush(&self) {}
}

/// Whole numbers that follow from `seed`.
struct Any(u64);

impl Any {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// A pad that runs about, and presses what there is but Start.
fn pad(seed: u64) -> Vec<PadState> {
    let mut any = Any(seed);
    let mut out = Vec::new();
    while out.len() < UPDATES {
        let mut now = PadState::default();
        if any.below(4) != 0 {
            now.stick_x = (any.below(161) as i32 - 80) as _;
            now.stick_y = (any.below(161) as i32 - 80) as _;
        }
        let button = [0, 0, BTN_A, BTN_A, BTN_B, BTN_Z, BTN_R, BTN_CLEFT, BTN_CDOWN, BTN_CRIGHT, BTN_CUP][any.below(11) as usize];
        let held = 10 + any.below(30) as usize;
        for i in 0..held {
            now.button = if i < 3 || matches!(button, BTN_Z | BTN_R) { button } else { 0 };
            out.push(now);
        }
    }
    out.truncate(UPDATES);
    out
}

/// One walk, and what's wrong with it.
fn walk(s: &mut Session, gfx: &SceneGfx, meshes: &mut HashMap<MeshKey, bool>, seed: u64) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut prev = PadState::default();
    for (n, now) in pad(seed).into_iter().enumerate() {
        s.play.tick_with(scripted_input(prev, now));
        prev = now;
        if n % 10 != 0 {
            continue;
        }
        let frame = s.play.current_frame();
        let view = ViewInfo::new(frame.view.eye, glam::camera::rh::view::look_at_mat4(frame.view.eye, frame.view.at, frame.view.up));
        for h in s.play.actors.all() {
            let Some(a) = s.play.actors.get(h).filter(|a| !a.base().killed) else { continue };
            let mut out = DrawLists::default();
            a.draw(&a.render_state(), &s.play, &view, &mut out);
            for c in out.opa.iter().chain(&out.xlu) {
                let there = *meshes.entry(c.mesh.clone()).or_insert_with(|| s.play.assets.as_deref().is_some_and(|assets| gfx.mesh(assets, &c.mesh).is_some()));
                if !there {
                    wrong.push(format!("{} draws {:?}, which isn't there", a.name(), c.mesh));
                }
            }
        }
        let at = s.play.player().actor.world_pos;
        if !at.is_finite() {
            wrong.push("Link is nowhere".into());
        }
    }
    wrong.append(&mut SAID.take());
    wrong
}

#[test]
fn every_place_is_walked_in() {
    if no_pack() {
        return;
    }
    static SAID: Said = Said;
    log::set_logger(&SAID).unwrap();
    log::set_max_level(log::LevelFilter::Warn);

    let f = Folder::new("walk");
    let folder = match std::env::var_os("KIT_WALK") {
        Some(p) => PathBuf::from(p),
        None => {
            let pack = GamePack::open_default().unwrap();
            let mut p = Project::create_empty(&f.0.join("world"), "Test", FOREST[0]);
            for n in FOREST {
                let c = kit_convert::place(&pack, n).unwrap();
                p.add_ready(n, c.place, c.conversations, c.facts).unwrap();
            }
            p.write().unwrap();
            p.folder
        }
    };
    let project = Project::read(&folder).unwrap();
    let walks: Vec<(String, String, Age, &str)> = project
        .places
        .iter()
        .flat_map(|(place, p)| p.spawns.keys().map(move |s| (place.clone(), s.clone())))
        .flat_map(|(p, s)| [(Age::Child, "10:00"), (Age::Child, "23:00"), (Age::Adult, "10:00"), (Age::Adult, "23:00")].map(|(a, t)| (p.clone(), s.clone(), a, t)))
        .collect();
    let (next, drawn) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let wrong: Mutex<BTreeMap<String, (usize, String)>> = Default::default();
    let been: Mutex<HashSet<String>> = Default::default();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let mut meshes: HashMap<MeshKey, bool> = HashMap::new();
                let start = Start { folder: folder.clone(), all_items: true, saves: Some(f.0.join("saves")), ..Default::default() };
                let mut s = Session::new(start).unwrap();
                let gfx = SceneGfx::new(&s.world.assets.pack).unwrap();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((place, spawn, link, time)) = walks.get(i) else { break };
                    let new = &mut s.project.info.start;
                    (new.place, new.spawn, new.link, new.time, new.all_items) = (place.clone(), spawn.clone(), *link, time.parse().unwrap(), true);
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        s.restart().unwrap();
                        walk(&mut s, &gfx, &mut meshes, i as u64)
                    }));
                    let what = made.unwrap_or_else(|e| vec![format!("PANIC {}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())]);
                    let here = format!("{place}.{spawn}, {link:?}, {time}");
                    let mut wrong = wrong.lock().unwrap();
                    for w in what.into_iter().collect::<HashSet<_>>() {
                        wrong.entry(w).or_insert((0, here.clone())).0 += 1;
                    }
                    been.lock().unwrap().insert(s.place().to_string());
                }
                drawn.fetch_max(meshes.values().filter(|there| **there).count(), Ordering::Relaxed);
            });
        }
    });
    let said: Vec<String> = wrong.into_inner().unwrap().into_iter().map(|(w, (n, at))| format!("{w} ({n} times, first in {at})")).collect();
    assert!(said.is_empty(), "{} walks:\n{}", walks.len(), said.join("\n"));
    println!("{} walks, ended in {:?}, {} meshes", walks.len(), been.into_inner().unwrap(), drawn.load(Ordering::Relaxed));
}
