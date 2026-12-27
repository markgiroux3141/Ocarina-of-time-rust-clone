//! What the things look like in the views: the still meshes `kit looks` makes of each, drawn by its
//! own code (`kit_world::looks`). The editor runs the `kit` built beside it in the background, for
//! whatever the world has that isn't there yet.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use kit_world::looks::{Look, LookKey, Looks, WANTED};
use oot_game::actor_capture::{ActorCaptures, Capture, CaptureLight};

use crate::captures::Found;

pub struct ThingLooks {
    folder: PathBuf,
    looks: Option<Looks>,
    /// Those read so far, by name; `None` draws nothing.
    read: HashMap<String, Option<Found>>,
    asked: Vec<LookKey>,
    running: Option<Receiver<Result<(), String>>>,
    again: bool,
    pub error: Option<String>,
    /// Goes up when they're read again.
    pub generation: u64,
}

/// The `kit` built beside the editor, else the default release build's.
pub fn kit_exe(root: &Path) -> PathBuf {
    let name = if cfg!(windows) { "kit.exe" } else { "kit" };
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name))).filter(|p| p.exists());
    beside.unwrap_or_else(|| root.join("target/release").join(name))
}

impl ThingLooks {
    pub fn new(root: &Path) -> ThingLooks {
        let folder = root.join("out/editor/things");
        ThingLooks { looks: Looks::read(&folder), folder, read: HashMap::new(), asked: vec![], running: None, again: true, error: None, generation: 0 }
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    /// Asks for the looks of these too.
    pub fn want(&mut self, keys: impl Iterator<Item = LookKey>) {
        for k in keys {
            if self.looks.as_ref().is_none_or(|l| l.of(&k).is_none()) && !self.asked.contains(&k) {
                self.asked.push(k);
                self.again = true;
            }
        }
    }

    /// Takes in what's been made, and has the rest made.
    pub fn poll(&mut self, root: &Path, repaint: impl Fn() + Send + 'static) {
        if let Some(r) = self.running.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.running = None;
            self.error = r.err();
            self.looks = Looks::read(&self.folder);
            self.read.clear();
            self.generation += 1;
        }
        if self.running.is_none() && std::mem::take(&mut self.again) {
            self.run(root, repaint);
        }
    }

    fn run(&mut self, root: &Path, repaint: impl Fn() + Send + 'static) {
        let exe = kit_exe(root);
        if !exe.exists() {
            self.error = Some("the things' pictures need kit built (cargo build --release -p kit_app)".into());
            return;
        }
        let wanted = std::fs::create_dir_all(&self.folder).and_then(|_| std::fs::write(self.folder.join(WANTED), serde_json::to_string(&self.asked).unwrap_or_default()));
        if let Err(e) = wanted {
            self.error = Some(format!("{}: {e}", self.folder.display()));
            return;
        }
        let mut cmd = Command::new(&exe);
        cmd.arg("looks").arg(&self.folder).current_dir(root).stdout(Stdio::null()).stderr(Stdio::piped()).stdin(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console flashing up
            cmd.creation_flags(0x0800_0000);
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = match cmd.output() {
                Ok(o) if o.status.success() => Ok(()),
                Ok(o) => Err(format!("the things' pictures: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("kit stopped"))),
                Err(e) => Err(format!("the things' pictures: {e}")),
            };
            let _ = tx.send(r);
            repaint();
        });
        self.running = Some(rx);
    }

    /// The light they were drawn in.
    pub fn light(&self) -> Option<CaptureLight> {
        self.looks.as_ref().map(|l| CaptureLight { ambient: l.light.ambient, dirs: l.light.dirs, colors: l.light.colors })
    }

    /// What a thing looks like; as it comes, until how it's set up has been drawn.
    pub fn find(&mut self, key: &LookKey) -> Option<Found> {
        let made = |s: &ThingLooks, k: &LookKey| s.looks.as_ref().is_some_and(|l| l.of(k).is_some());
        let plain = LookKey { prefab: key.prefab.clone(), settings: Default::default() };
        let key = if made(self, key) { key } else { &plain };
        let name = key.name();
        if !self.read.contains_key(&name) {
            let there = self.looks.as_ref().and_then(|l| l.of(key)).is_some_and(|m| m.nothing.is_none());
            let look = there.then(|| Look::read(&self.folder, key).ok()).flatten();
            let found = look.map(|l| {
                // By a name of its own each time they're made: the outlines are kept by it.
                let actor = format!("thing:{name}#{}", self.generation);
                Found {
                    file: Arc::new(ActorCaptures { actor, stamp: Default::default(), captures: vec![Capture { params: 0, rot: [0; 3], mesh: l.mesh, lo: l.lo, hi: l.hi }] }),
                    index: 0,
                    exact: true,
                }
            });
            self.read.insert(name.clone(), found);
        }
        self.read[&name].clone()
    }
}
