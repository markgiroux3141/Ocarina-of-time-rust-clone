//! Editing a whole world (`crate::world`): its places, what's placed in them and what it all does.
//! `marks` shows and moves what stands in a place, `things` is the palette and the inspector,
//! `controls` a control for every kind of setting, `talk` the conversations, `windows` the rest.

mod controls;
mod marks;
mod own_ui;
mod reach_ui;
mod talk;
mod things;
mod windows;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use eframe::egui;
use kit_project::{Age, Place, Spawn, Thing};
use kit_world::looks::LookKey;
use overworld::Doc;
use overworld::geom::P2;

use super::{App, Gesture, Gesture3, ROOT, Sel, Tool, load_doc};
use crate::edit;
use crate::scene::Scene;
use crate::world::{self, Kept, Parts, World, shape};

pub(super) use marks::{MarkDrag, WALK_COLOUR};

/// Where worlds are kept unless you say otherwise.
const WORLDS: &str = "out/worlds";

/// What the panels remember. Nothing here is the world's own.
pub(super) struct WorldUi {
    shapes: world::Shapes,
    /// The place was made before its ground: everything in it comes down on it once it's built.
    landing: bool,
    /// Why the place's shape can't be shown.
    no_shape: Option<String>,
    /// The shape of the place being edited, if the builder doesn't draw it.
    shape: Option<Arc<shape::Fixed>>,
    marks: Vec<marks::Mark>,
    /// What the Things tool places, and which way it faces (degrees clockwise from north).
    prefab: String,
    facing: f32,
    query: String,
    group: Option<String>,
    /// The thing and its setting the path being drawn is for.
    walk_for: Option<(String, &'static str)>,
    /// The windows that are open.
    pub talk: Option<String>,
    pub facts: bool,
    pub settings: bool,
    textures: own_ui::Own,
    adding: Option<windows::Adding>,
    play: PlayWorld,
    /// The game to start once the models are written.
    play_next: Option<Vec<String>>,
    /// The files were changed by another program, and there's something here that isn't saved.
    clash: bool,
    /// Why the world as it is couldn't be saved while it's being played, and what that was.
    stuck: Option<Kept>,
    /// What the original has to name: read when first asked for.
    original: Option<Arc<controls::Original>>,
}

impl Default for WorldUi {
    fn default() -> Self {
        WorldUi {
            shapes: Default::default(),
            landing: false,
            no_shape: None,
            shape: None,
            marks: vec![],
            prefab: "pots/clay".into(),
            facing: 180.0,
            query: String::new(),
            group: None,
            walk_for: None,
            talk: None,
            facts: false,
            settings: false,
            adding: None,
            play: PlayWorld::default(),
            play_next: None,
            clash: false,
            stuck: None,
            original: None,
            textures: Default::default(),
        }
    }
}

/// How ▶ Play starts a world: what's left out is as in a new game.
#[derive(Default, Clone, PartialEq)]
struct PlayWorld {
    /// Where a new game starts, rather than in the place being edited.
    new_game: bool,
    link: Option<Age>,
    time: Option<&'static str>,
    all_items: bool,
}

/// The world `p` is: its folder, or its `project.json`.
pub(super) fn folder_of(p: &Path) -> Option<PathBuf> {
    if p.join("project.json").is_file() {
        return Some(p.to_path_buf());
    }
    (p.file_name()? == "project.json" && p.is_file()).then(|| p.parent().map(Path::to_path_buf)).flatten()
}

impl App {
    /// Whether the builder draws what's being edited: a level file, or a place with a document.
    pub(super) fn drawn(&self) -> bool {
        self.world.as_ref().is_none_or(|w| w.drawn)
    }

    /// What tells the pictures of the actors and the things from those before.
    pub(super) fn looks_generation(&self) -> u64 {
        (self.captures.generation << 20) + self.world.as_ref().map_or(0, |w| w.looks.generation)
    }

    /// Something else is being edited now: another level, or another place of the world.
    pub(super) fn arrive(&mut self) {
        self.sel = Sel::None;
        self.multi.clear();
        self.edge_multi.clear();
        self.drawing.clear();
        (self.gesture, self.gesture3) = (Gesture::None, Gesture3::None);
        (self.scene, self.floors, self.level, self.ground) = (None, None, None, None);
        self.others = None;
        (self.built, self.sent, self.build_error) = (None, None, None);
        self.problems.clear();
        self.fit_pending = true;
        self.wui.no_shape = None;
        self.wui.shape = None;
        self.wui.landing = false;
        self.wui.walk_for = None;
        if let Some(v) = &mut self.v3 {
            v.framed = false;
            v.clear_level();
            v.clear_rooms();
        }
        let Some(w) = self.world.as_ref().filter(|w| !w.drawn) else {
            if self.world.is_none() && super::chrome::PLACING.contains(&self.tool) {
                self.tool = Tool::Select;
            } else if self.world.is_some() && self.tool == Tool::Actor {
                self.tool = Tool::Thing;
            }
            return;
        };
        if !super::chrome::PLACING.contains(&self.tool) {
            self.tool = Tool::Select;
        }
        match shape::fixed(&mut self.wui.shapes, &w.project, &w.at) {
            Ok(f) => {
                if let Some(v) = &mut self.v3 {
                    match &f.rooms {
                        shape::Rooms::Original(l) => v.set_rooms(l),
                        shape::Rooms::Level(rooms) => v.set_level_rooms(rooms),
                    }
                }
                self.scene = Some(f.scene.clone());
                self.floors = Some(f.scene.clone());
                self.wui.shape = Some(f);
            }
            Err(e) => self.wui.no_shape = Some(e),
        }
    }

    /// The ground was built again: what stood on it still does. No edit of its own, but part of the one
    /// that moved the ground.
    pub(super) fn stand_on(&mut self, now: &Arc<Scene>) {
        let Some(w) = &mut self.world else { return };
        let at = w.at.clone();
        if std::mem::take(&mut self.wui.landing) {
            world::land(w.place_mut(), now);
            self.committed.change_place(&at, |p| world::land(p, now));
        } else if let Some(was) = &self.floors {
            world::settle(w.place_mut(), was, now);
            self.committed.change_place(&at, |p| world::settle(p, was, now));
        }
    }

    // ---- the files -----------------------------------------------------------------------------

    pub(super) fn set_world(&mut self, w: World, doc: Option<Doc>) {
        self.status = format!("opened {}", w.project.info.name);
        self.world = Some(w);
        self.wui = WorldUi::default();
        self.doc = doc.unwrap_or_else(edit::blank_doc);
        self.file = None;
        self.live = false;
        self.undo.clear();
        self.redo.clear();
        self.keep_as_saved();
        self.arrive();
    }

    pub(super) fn open_world(&mut self, folder: &Path) {
        match World::open(folder) {
            Ok((mut w, d)) => {
                w.make_stale(&Parts { lib: self.lib.clone(), kit: self.kit.clone() });
                self.set_world(w, d);
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn ask_open_world(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        if let Some(d) = rfd::FileDialog::new().set_title("The world's folder").set_directory(worlds()).pick_folder() {
            match folder_of(&d) {
                Some(f) => self.open_world(&f),
                None => self.status = format!("{} isn't a world: it has no project.json", d.display()),
            }
        }
    }

    pub(super) fn ask_new_world(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        if let Some(d) = rfd::FileDialog::new().set_title("Name the new world").set_directory(worlds()).set_file_name("my_world").save_file() {
            self.new_world(&d);
        }
    }

    pub(super) fn new_world(&mut self, folder: &Path) {
        let name = folder.file_name().unwrap_or_default().to_string_lossy().replace('_', " ");
        let mut doc = edit::blank_doc();
        doc.name = "start".into();
        match World::create(folder, &name, "start", new_place(), doc) {
            Ok((w, d)) => {
                self.set_world(w, d);
                self.save_world();
                self.status = format!("made {}: it has one place, \"start\"", folder.display());
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn save_world(&mut self) {
        self.commit();
        if self.wui.clash {
            let answer = rfd::MessageDialog::new()
                .set_title("The world's files were changed")
                .set_description(
                    "Another program changed this world's files since you opened it. Save yours over them?\n\nNo reads the files again, and what you changed here goes back a step in Undo.",
                )
                .set_buttons(rfd::MessageButtons::YesNoCancel)
                .show();
            match answer {
                rfd::MessageDialogResult::Yes => self.wui.clash = false,
                rfd::MessageDialogResult::No => {
                    self.read_world_again();
                    return;
                }
                _ => return,
            }
        }
        let parts = Parts { lib: self.lib.clone(), kit: self.kit.clone() };
        let Some(w) = &mut self.world else { return };
        match w.save(&self.committed, &parts) {
            Ok(()) => {
                self.saved = self.committed.clone();
                self.wui.stuck = None;
                self.status = format!("saved {}", w.project.info.name);
            }
            Err(e) => {
                self.status = format!("not saved: {e}");
                self.wui.stuck = Some(self.committed.clone());
            }
        }
    }

    /// The files as another program left them, in place of what's here: a step that can be undone.
    fn read_world_again(&mut self) {
        let Some(w) = &mut self.world else { return };
        let was = (w.key(), w.drawn);
        match w.read_again() {
            Ok(doc) => {
                let moved = !w.drawn || (w.key(), w.drawn) != was;
                let room = self.doc.room;
                self.doc = doc.unwrap_or_else(edit::blank_doc);
                self.doc.to_front(room);
                self.commit();
                self.saved = self.committed.clone();
                self.wui.clash = false;
                self.status = "read the files again: another program changed them".into();
                if moved {
                    self.arrive();
                }
                self.fix_sel();
            }
            // Half written, or written wrong: it's looked at again once it changes.
            Err(e) => {
                w.keep_mine();
                self.wui.clash = true;
                self.status = format!("changed by another program, and it can't be read: {e}");
            }
        }
    }

    // ---- the places ----------------------------------------------------------------------------

    /// Edits another place. Not an edit: it's no step to undo.
    pub(super) fn go_to_place(&mut self, id: &str) {
        self.commit();
        let Some(w) = self.world.as_mut().filter(|w| w.at != id && w.project.places.contains_key(id)) else { return };
        self.doc = w.go(&self.doc, id).unwrap_or_else(edit::blank_doc);
        self.committed = self.now();
        self.arrive();
        self.status = format!("editing {id}");
    }

    /// Adds a place and goes to it.
    pub(super) fn add_place(&mut self, id: &str, place: Place, doc: Option<Doc>) {
        self.commit();
        let landing = doc.is_some();
        let Some(w) = &mut self.world else { return };
        w.add(id, place, doc);
        self.commit();
        self.go_to_place(id);
        self.wui.landing = landing;
    }

    /// A level file's document as a place. What it says of itself as the game's level goes with it.
    pub(super) fn add_place_of(&mut self, file: &Path, id: &str) -> Result<(), String> {
        let mut doc = load_doc(file)?;
        let left = doc.actors.len() + doc.storeys.iter().map(|s| s.actors.len()).sum::<usize>();
        doc.actors.clear();
        doc.storeys.iter_mut().for_each(|s| s.actors.clear());
        doc.texts.clear();
        self.add_place(id, new_place(), Some(doc));
        self.status = match left {
            0 => format!("{id} added"),
            n => format!("{id} added, without the {n} actors placed in the level: the Things tool places the world's own"),
        };
        Ok(())
    }

    pub(super) fn delete_place(&mut self) {
        self.commit();
        let Some(w) = &self.world else { return };
        let gone = w.at.clone();
        let Some(next) = w.project.places.keys().find(|p| **p != gone).cloned() else {
            self.status = "a world needs a place: add another before you delete this one".into();
            return;
        };
        let uses = w.project.uses(&w.kinds, &kit_project::Named::Place, &gone);
        self.go_to_place(&next);
        if let Some(w) = &mut self.world {
            w.remove(&gone);
        }
        self.commit();
        self.status = format!("{gone} deleted{}", still_named(&uses));
    }

    // ---- playing -------------------------------------------------------------------------------

    fn playing(&mut self) -> bool {
        self.walker.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }

    /// Saves the world and plays it, from `at` in this place if given. While the game runs, what you
    /// change is saved as you go, and it follows.
    pub(super) fn play_world(&mut self, at: Option<P2>) {
        let exe = world::kit_exe(Path::new(ROOT));
        if !exe.exists() {
            self.status = "the game isn't built: run cargo build --release -p kit_app".into();
            return;
        }
        self.save_world();
        if self.wui.stuck.is_some() || self.wui.clash {
            return;
        }
        let Some(w) = &self.world else { return };
        let o = &self.wui.play;
        let mut args = vec!["play".to_string(), w.project.folder.display().to_string()];
        if at.is_some() || !o.new_game {
            args.extend(["--place".into(), w.at.clone()]);
        }
        match o.link {
            Some(Age::Child) => args.push("--child".into()),
            Some(Age::Adult) => args.push("--adult".into()),
            None => {}
        }
        if let Some(t) = o.time {
            args.extend(["--time".into(), t.into()]);
        }
        if o.all_items {
            args.push("--all-items".into());
        }
        if let Some(p) = at {
            let y = self.floors.as_ref().and_then(|s| s.floor_z(p)).unwrap_or(0.0);
            let g = world::game(p, y);
            args.push(format!("--at={},{},{},0", g[0], g[1], g[2]));
        }
        if self.playing() && at.is_none() && args == self.walker_args {
            self.status = "the game is open: it follows what you change".into();
            return;
        }
        self.wui.play_next = Some(args);
        self.status = "writing the world out…".into();
    }

    fn start_game(&mut self, args: Vec<String>) {
        if let Some(mut c) = self.walker.take() {
            let _ = c.kill();
        }
        match Command::new(world::kit_exe(Path::new(ROOT))).args(&args).current_dir(ROOT).spawn() {
            Ok(c) => {
                self.walker = Some(c);
                self.walker_args = args;
                self.status = "playing: it follows what you change (pad or keyboard: WASD, Space A, E B, Q Z-target)".into();
            }
            Err(e) => self.status = format!("the game: {e}"),
        }
    }

    // ---- every frame ---------------------------------------------------------------------------

    pub(super) fn refresh_world(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            return;
        }
        let quiet = !ctx.input(|i| i.pointer.any_down()) && !ctx.egui_wants_keyboard_input();
        // Changes made elsewhere: a script saved in its editor, a file written by hand.
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        let settled = self.now().same(&self.committed);
        let dirty = !settled || self.dirty();
        let w = self.world.as_mut().unwrap();
        if quiet && w.changed_outside() {
            w.read_scripts();
            if w.read_textures() {
                w.make_again(&Parts { lib: self.lib.clone(), kit: self.kit.clone() });
            }
            if w.changed_since_read() {
                if dirty {
                    self.wui.clash = true;
                    self.status = "another program changed this world's files: saving asks which to keep".into();
                } else {
                    self.read_world_again();
                }
            }
        }
        let w = self.world.as_mut().unwrap();
        let (at, drawn, docs) = (&w.at, w.drawn, &w.docs);
        w.checks.look(&w.project, |id| docs.contains_key(id) || (drawn && id == at));
        let place = &w.project.places[&w.at];
        let keys: Vec<LookKey> = if quiet { place.things.iter().map(|t| LookKey::new(&w.kinds, &t.prefab, &t.settings)).collect() } else { vec![] };
        w.looks.want(keys.into_iter());
        let c = ctx.clone();
        w.looks.poll(Path::new(ROOT), move || c.request_repaint());

        let exporting = w.exports.busy();
        if exporting {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if let Some(args) = self.wui.play_next.take() {
            self.start_game(args);
        }
        let tried = self.wui.stuck.as_ref().is_some_and(|k| k.same(&self.committed));
        if quiet && settled && !exporting && !tried && !self.wui.clash && self.dirty() && self.playing() {
            self.save_world();
        }
        self.place_marks();
    }

    /// Opens a file of the world's in VS Code, or in whatever Windows opens it with.
    pub(super) fn open_file(&mut self, file: &Path) {
        let Some(w) = &self.world else { return };
        let quiet = |c: &mut Command| {
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                c.creation_flags(0x0800_0000);
            }
            c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
        };
        let (folder, file) = (w.project.folder.clone(), file.to_path_buf());
        self.status = format!("opening {}", file.display());
        std::thread::spawn(move || {
            // `code` is a script on Windows
            let (mut code, mut any) = if cfg!(windows) { (Command::new("cmd"), Command::new("explorer")) } else { (Command::new("code"), Command::new("xdg-open")) };
            if cfg!(windows) {
                code.args(["/C", "code"]);
            }
            if !quiet(code.arg(&folder).arg("-g").arg(&file)) {
                quiet(any.arg(&file));
            }
        });
    }

    /// The thing with this name here, if it's there.
    fn thing_at(&self, i: usize) -> Option<&Thing> {
        self.world.as_ref()?.place().things.get(i)
    }
}

fn worlds() -> PathBuf {
    // Made if it's not there: a dialog can't open in a folder that isn't.
    let d = Path::new(ROOT).join(WORLDS);
    let _ = std::fs::create_dir_all(&d);
    std::fs::canonicalize(&d).map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").into()).unwrap_or(d)
}

/// A place to begin with: Link can start in the middle of it.
fn new_place() -> Place {
    Place { model: "model".into(), spawns: [(kit_project::DEFAULT_SPAWN.to_string(), Spawn::default())].into(), ..Default::default() }
}

/// What to say of something deleted that's still named.
fn still_named(uses: &[kit_project::Spot]) -> String {
    match uses {
        [] => String::new(),
        [one] => format!(". It's still named by {one}"),
        [one, more @ ..] => format!(". It's still named by {one} and {} more: see the problems", more.len()),
    }
}
