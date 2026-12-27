//! What's wrong with the world as it's being edited, as `kit check` says it: looked for in the
//! background whenever something changed.

use std::sync::mpsc::{Receiver, Sender, channel};

use kit_project::{Problem, Project};
use kit_world::pack::GamePack;

#[derive(Default)]
struct Found {
    problems: Vec<Problem>,
    notes: Vec<Problem>,
}

pub struct Checks {
    tx: Sender<Project>,
    rx: Receiver<Found>,
    sent: Option<Project>,
    pub problems: Vec<Problem>,
    /// Worth knowing, not wrong.
    pub notes: Vec<Problem>,
}

impl Checks {
    pub fn new() -> Checks {
        let (tx, jobs) = channel::<Project>();
        let (done, rx) = channel();
        std::thread::spawn(move || {
            while let Ok(mut p) = jobs.recv() {
                while let Ok(newer) = jobs.try_recv() {
                    p = newer;
                }
                if done.send(check(&p)).is_err() {
                    break;
                }
            }
        });
        Checks { tx, rx, sent: None, problems: vec![], notes: vec![] }
    }

    /// Has the world checked if it isn't as it was. `drawn` says which places the builder draws: their
    /// models are made as the world is saved, so one that isn't there yet is nothing wrong.
    pub fn look(&mut self, project: &Project, drawn: impl Fn(&str) -> bool) {
        if self.sent.as_ref() != Some(project) {
            self.sent = Some(project.clone());
            let _ = self.tx.send(project.clone());
        }
        if let Some(f) = self.rx.try_iter().last() {
            let not_yet = |p: &Problem| p.what.starts_with("there's no level.json") && p.file.split('/').nth(1).is_some_and(&drawn);
            self.problems = f.problems.into_iter().filter(|p| !not_yet(p)).collect();
            self.notes = f.notes;
        }
    }
}

fn check(p: &Project) -> Found {
    let kinds = kit_play::overlays().catalogue();
    let alone = |why: String| {
        let mut problems = p.check();
        problems.extend(p.check_things(&kinds));
        Found { problems, notes: vec![Problem { file: "the asset pack".into(), what: why }] }
    };
    match GamePack::open_default().and_then(|pack| kit_world::places::World::load(pack, kit_play::overlays(), p)) {
        Ok(w) => Found { problems: w.problems, notes: w.notes },
        Err(e) => alone(format!("{e:#}")),
    }
}
