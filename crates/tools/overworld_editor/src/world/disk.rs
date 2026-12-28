//! A world's folder: read, written, its places' models exported from their documents in the
//! background, and changes made to it by others seen.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use kit_project::{Place, Project, SCRIPT};
use overworld::pieces::Kit;
use overworld::textures::Library;
use overworld::{Doc, Theme, build_with, export, models, own};

use super::{Checks, Kept, Key, ThingLooks, World, rooms};

/// The builder's document in a place's folder.
pub const SHAPE: &str = "shape.json";

/// Where the folders of deleted places go, in the world's: nothing drawn is ever thrown away.
pub const FOLDER_OF_DELETED: &str = ".deleted";

/// The world as it is on disk, as far as saving has to know.
pub(super) struct Disk {
    /// Each place's folder, by its key, from the world's.
    folders: HashMap<Key, PathBuf>,
    next: Key,
    conversations: BTreeSet<String>,
    /// The document each place's model was last exported from.
    exported: HashMap<Key, Arc<Doc>>,
    /// The places whose documents were newer than their models, or had none, when the world was opened.
    stale: Vec<(String, Arc<Doc>)>,
    seen: Stamp,
    looked: Instant,
}

impl Disk {
    pub fn new_key(&mut self) -> Key {
        self.next += 1;
        self.next
    }
}

/// When each of a world's files changed.
type Stamp = BTreeMap<PathBuf, SystemTime>;

fn stamp(folder: &Path) -> Stamp {
    let mut out = Stamp::new();
    let mut look = |p: PathBuf| {
        if let Ok(t) = std::fs::metadata(&p).and_then(|m| m.modified()) {
            out.insert(p, t);
        }
    };
    look(folder.join("project.json"));
    for (dir, files) in [("conversations", ".json"), ("scripts", ".luau"), (own::FOLDER, ".json"), (own::FOLDER, ".png"), (models::FOLDER, ".json")] {
        for e in std::fs::read_dir(folder.join(dir)).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().ends_with(files) {
                look(e.path());
            }
        }
    }
    for e in std::fs::read_dir(folder.join("places")).into_iter().flatten().flatten() {
        look(e.path().join("place.json"));
        look(e.path().join(SHAPE));
    }
    out
}

/// Of a texture or a model of the world's own.
fn of_own(p: &Path) -> bool {
    p.parent().is_some_and(|d| d.ends_with(own::FOLDER) || d.ends_with(models::FOLDER))
}

fn changed(p: PathBuf) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// When the files of the world's own texture `n` changed.
fn texture_changed(folder: &Path, n: &str) -> Option<SystemTime> {
    let dir = folder.join(own::FOLDER);
    changed(dir.join(format!("{n}.png"))).max(changed(dir.join(format!("{n}.json"))))
}

/// When the file of the world's own model `n` changed, or a texture it's made with.
fn model_changed(folder: &Path, n: &str, m: &models::Model) -> Option<SystemTime> {
    models::textures(m).filter_map(|t| texture_changed(folder, t)).max().max(changed(models::source(folder, n)))
}

/// When what a document uses of the world's own last changed, its textures and its models.
fn own_changed(folder: &Path, doc: &Doc, all: &models::Models) -> Option<SystemTime> {
    let of = |n: String| texture_changed(folder, &n).max(all.all.get(&n).and_then(|m| model_changed(folder, &n, m)));
    own::used(doc).into_iter().filter_map(of).max()
}

/// Makes the world's own models that are missing or older than their files (or `all` of them). What's wrong with
/// each, by its name.
fn make_own(folder: &Path, again: bool, all: &models::Models, own: &own::Set, lib: Option<&Library>) -> Vec<(String, Result<Vec<String>, String>)> {
    let (pieces, problems) = all.pieces(own);
    let mut out: Vec<_> = problems.into_iter().map(|p| { let (n, e) = p.split_once(": ").unwrap_or(("models", &p)); (n.to_string(), Err(e.to_string())) }).collect();
    let lib = lib.map(|l| l.with_own(Arc::new(own.clone())));
    for p in pieces {
        let name = p.name.split_once(':').map_or("", |x| x.1);
        let (m, to) = (&all.all[name], folder.join(models::FOLDER).join(name));
        let made = changed(to.join("level.json"));
        if again || made.is_none() || made < model_changed(folder, name, m) {
            out.push((format!("{}/{name}", models::FOLDER), models::write(m, &p, own, lib.as_ref(), &to)));
        }
    }
    out
}

fn read_doc(path: &Path) -> Result<Doc, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))
}

/// The places' documents in a project's folder.
fn read_docs(project: &Project) -> Result<BTreeMap<String, Arc<Doc>>, String> {
    let mut docs = BTreeMap::new();
    for id in project.places.keys() {
        let p = project.place_folder(id).join(SHAPE);
        if p.is_file() {
            docs.insert(id.clone(), Arc::new(read_doc(&p)?));
        }
    }
    Ok(docs)
}

impl World {
    /// Reads the world in `folder`, at the place where a new game starts. With that place's document,
    /// if it has one.
    pub fn open(folder: &Path) -> Result<(World, Option<Doc>), String> {
        // Whole, as a file dialog gives it: the editor may be started in another folder.
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
        let project = Project::read(&folder).map_err(|e| format!("{e:#}"))?;
        World::new(project)
    }

    /// Makes a world in `folder` (empty, or not there yet) with one drawn place.
    pub fn create(folder: &Path, name: &str, id: &str, place: Place, doc: Doc) -> Result<(World, Option<Doc>), String> {
        let there = std::fs::read_dir(folder).ok().and_then(|mut d| d.next()).is_some();
        if there {
            return Err(format!("{} isn't empty", folder.display()));
        }
        let mut project = Project::create_empty(folder, name, id);
        project.info.start.spawn = place.first_spawn().into();
        let (mut w, _) = World::new(project)?;
        w.add(id, place, Some(doc));
        w.at = id.into();
        let doc = w.take_doc();
        Ok((w, doc))
    }

    fn new(project: Project) -> Result<(World, Option<Doc>), String> {
        let docs = read_docs(&project)?;
        let mut disk =
            Disk { folders: HashMap::new(), next: 0, conversations: project.conversations.keys().cloned().collect(), exported: HashMap::new(), stale: vec![], seen: stamp(&project.folder), looked: Instant::now() };
        let mut keys = BTreeMap::new();
        for id in project.places.keys() {
            let k = disk.new_key();
            keys.insert(id.clone(), k);
            disk.folders.insert(k, Path::new("places").join(id));
        }
        let mine = models::Models::read(&project.folder);
        for (id, d) in &docs {
            // A model at least as new as the document is taken to be of it.
            let time = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            let model = project.model_folder(id).and_then(|m| time(m.join("level.json")));
            let old = own_changed(&project.folder, d, &mine).is_some_and(|t| model < Some(t));
            let d = rooms::shared_with_doorways(d, &project.places[id]);
            if !old && model.is_some() && model >= time(project.place_folder(id).join(SHAPE)) {
                disk.exported.insert(keys[id], d);
            } else {
                disk.stale.push((id.clone(), d));
            }
        }
        let start = &project.info.start.place;
        let at = if project.places.contains_key(start) { start.clone() } else { project.places.keys().next().cloned().unwrap_or_default() };
        let mut w = World {
            kinds: kit_play::overlays().catalogue(),
            at,
            docs,
            drawn: false,
            keys,
            disk,
            exports: Exports::new(),
            checks: Checks::new(),
            looks: ThingLooks::new(Path::new(crate::app::ROOT)),
            own: Arc::new(own::Set::read(&project.folder)),
            models: Arc::new(mine),
            project,
        };
        let doc = w.take_doc();
        Ok((w, doc))
    }

    /// Has the models made that were missing or older than their documents when the world was opened: a
    /// world's folder without them is whole, since they're made of it.
    pub fn make_stale(&mut self, parts: &Parts) {
        self.make_own_models(parts);
        for (id, doc) in std::mem::take(&mut self.disk.stale) {
            if let (Some(&key), Some(out)) = (self.keys.get(&id), self.project.model_folder(&id)) {
                self.disk.exported.insert(key, doc.clone());
                self.exports.send(ExportJob { place: id, doc, out, parts: parts.clone(), own: self.own.clone(), models: self.models.clone() });
            }
        }
    }

    /// Writes the world as it is `now`, and has the models exported of the places whose documents
    /// changed since theirs were.
    pub fn save(&mut self, now: &Kept, parts: &Parts) -> Result<(), String> {
        let folder = self.project.folder.clone();
        let fail = |what: &Path, e: std::io::Error| format!("{}: {e}", what.display());
        std::fs::create_dir_all(folder.join("places")).map_err(|e| fail(&folder, e))?;
        self.move_folders()?;
        for (id, d) in &now.docs {
            let to = self.project.place_folder(id).join(SHAPE);
            // As it's kept, unless it says the same already.
            let d = d.in_order();
            if read_doc(&to).is_ok_and(|old| old == d) {
                continue;
            }
            std::fs::create_dir_all(self.project.place_folder(id)).map_err(|e| fail(&to, e))?;
            let tmp = to.with_extension("json.tmp");
            std::fs::write(&tmp, crate::edit::to_json(&d)).and_then(|_| std::fs::rename(&tmp, &to)).map_err(|e| fail(&to, e))?;
        }
        self.project.write().map_err(|e| format!("{e:#}"))?;
        for gone in self.disk.conversations.iter().filter(|c| !self.project.conversations.contains_key(*c)) {
            let f = folder.join("conversations").join(format!("{gone}.json"));
            match std::fs::remove_file(&f) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(&f, e)),
                _ => {}
            }
        }
        self.disk.conversations = self.project.conversations.keys().cloned().collect();
        self.disk.seen = stamp(&folder);
        for (id, d) in &now.docs {
            let key = self.keys[id];
            // with the openings its doors stand in: one that's moved is a wall that's changed
            let d = &rooms::shared_with_doorways(d, &self.project.places[id]);
            if self.disk.exported.get(&key).is_some_and(|e| Arc::ptr_eq(e, d) || e == d) {
                continue;
            }
            if let Some(out) = self.project.model_folder(id) {
                self.exports.send(ExportJob { place: id.clone(), doc: d.clone(), out, parts: parts.clone(), own: self.own.clone(), models: self.models.clone() });
                self.disk.exported.insert(key, d.clone());
            }
        }
        Ok(())
    }

    /// Moves the places' folders to where their names say, and those of deleted places out of the way.
    fn move_folders(&mut self) -> Result<(), String> {
        let folder = &self.project.folder;
        let mut moves: Vec<(Key, PathBuf, PathBuf)> = Vec::new();
        for (&key, from) in &self.disk.folders {
            let to = match self.keys.iter().find(|(_, k)| **k == key) {
                Some((id, _)) => Path::new("places").join(id),
                None if from.starts_with(FOLDER_OF_DELETED) => continue,
                None => {
                    let name = from.file_name().unwrap_or_default().to_string_lossy();
                    let free = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name}_{n}") }).map(|n| Path::new(FOLDER_OF_DELETED).join(n)).find(|p| !folder.join(p).exists());
                    free.unwrap_or_default()
                }
            };
            if to != *from {
                moves.push((key, from.clone(), to));
            }
        }
        // Two may have swapped names: all of them aside first.
        let aside = |key: Key| Path::new("places").join(format!(".moving_{key}"));
        let rename = |a: &Path, b: &Path| -> Result<(), String> {
            let (a, b) = (folder.join(a), folder.join(b));
            if let Some(d) = b.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            std::fs::rename(&a, &b).map_err(|e| format!("moving {} to {}: {e}", a.display(), b.display()))
        };
        for (key, from, _) in &moves {
            rename(from, &aside(*key))?;
            self.disk.folders.insert(*key, aside(*key));
        }
        for (key, _, to) in &moves {
            rename(&aside(*key), to)?;
            self.disk.folders.insert(*key, to.clone());
        }
        for (id, &key) in &self.keys {
            self.disk.folders.entry(key).or_insert_with(|| Path::new("places").join(id));
        }
        Ok(())
    }

    /// Whether another program changed the world's files since they were read or written. Looks once a
    /// second.
    pub fn changed_outside(&mut self) -> bool {
        if self.disk.looked.elapsed() < Duration::from_secs(1) {
            return false;
        }
        self.disk.looked = Instant::now();
        stamp(&self.project.folder) != self.disk.seen
    }

    /// The same, now: for once the scripts have been read.
    pub fn changed_since_read(&self) -> bool {
        stamp(&self.project.folder) != self.disk.seen
    }

    /// The scripts as they are now: they're written elsewhere.
    pub fn read_scripts(&mut self) {
        let mut scripts = BTreeMap::new();
        for e in std::fs::read_dir(self.project.folder.join("scripts")).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == SCRIPT)
                && let Ok(s) = std::fs::read_to_string(&p)
            {
                scripts.insert(p.file_stem().unwrap_or_default().to_string_lossy().into_owned(), s.trim_start_matches('\u{feff}').to_string());
            }
        }
        self.project.scripts = scripts;
        let now = stamp(&self.project.folder);
        self.disk.seen.retain(|p, _| p.extension().is_none_or(|x| x != SCRIPT));
        self.disk.seen.extend(now.into_iter().filter(|(p, _)| p.extension().is_some_and(|x| x == SCRIPT)));
    }

    /// Makes the world's own models that aren't made yet, or not as they are now: it takes a moment.
    fn make_own_models(&mut self, parts: &Parts) {
        for (n, r) in make_own(&self.project.folder, false, &self.models, &self.own, parts.lib.as_deref()) {
            match r {
                Ok(_) => self.exports.failed.remove(&n),
                Err(e) => self.exports.failed.insert(n, e),
            };
        }
    }

    /// The world's own textures and models as they are now: they're made elsewhere. True if they've changed.
    pub fn read_textures(&mut self) -> bool {
        let now: Stamp = stamp(&self.project.folder).into_iter().filter(|(p, _)| of_own(p)).collect();
        if self.disk.seen.iter().filter(|(p, _)| of_own(p)).eq(now.iter()) {
            return false;
        }
        self.disk.seen.retain(|p, _| !of_own(p));
        self.disk.seen.extend(now);
        let was = self.own.mark();
        self.own = Arc::new(own::Set::read(&self.project.folder));
        let mine = models::Models::read(&self.project.folder);
        let same = mine.all == self.models.all && mine.problems == self.models.problems;
        if !same {
            self.models = Arc::new(mine);
        }
        !same || self.own.mark() != was
    }

    /// Writes how the texture `name` is used, or drawn. (Its picture is a file of its own.)
    pub fn write_texture(&mut self, name: &str) -> Result<(), String> {
        let Some(t) = self.own.all.get(name) else { return Ok(()) };
        let to = self.project.folder.join(own::FOLDER).join(format!("{name}.json"));
        let s = serde_json::to_string_pretty(t).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(to.parent().unwrap()).and_then(|_| std::fs::write(&to, s + "\n")).map_err(|e| format!("{}: {e}", to.display()))?;
        self.seen_textures();
        Ok(())
    }

    /// The files as they are now were written here.
    fn seen_textures(&mut self) {
        let now = stamp(&self.project.folder);
        self.disk.seen.retain(|p, _| !of_own(p));
        self.disk.seen.extend(now.into_iter().filter(|(p, _)| of_own(p)));
    }

    /// Puts the texture `name`'s files with the deleted places' folders.
    pub fn delete_texture(&mut self, name: &str) -> Result<(), String> {
        let (from, to) = (self.project.folder.join(own::FOLDER), self.project.folder.join(FOLDER_OF_DELETED).join(own::FOLDER));
        let free = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name}_{n}") }).find(|n| ["png", "json"].iter().all(|x| !to.join(format!("{n}.{x}")).exists())).unwrap();
        std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
        for x in ["png", "json"] {
            let f = from.join(format!("{name}.{x}"));
            if f.exists() {
                std::fs::rename(&f, to.join(format!("{free}.{x}"))).map_err(|e| format!("{}: {e}", f.display()))?;
            }
        }
        Arc::make_mut(&mut self.own).remove(name);
        self.seen_textures();
        Ok(())
    }

    /// Has the models made again of the places that use the world's own textures and models, which changed.
    pub fn make_again(&mut self, parts: &Parts) {
        self.make_own_models(parts);
        for (id, key) in &self.keys {
            let (Some(doc), Some(out)) = (self.disk.exported.get(key).cloned(), self.project.model_folder(id)) else { continue };
            if !own::used(&doc).is_empty() {
                self.exports.send(ExportJob { place: id.clone(), doc, out, parts: parts.clone(), own: self.own.clone(), models: self.models.clone() });
            }
        }
    }

    /// Reads everything again, as another program left it, at the same place if it's still there.
    /// Returns that place's document.
    pub fn read_again(&mut self) -> Result<Option<Doc>, String> {
        let project = Project::read(&self.project.folder).map_err(|e| format!("{e:#}"))?;
        self.docs = read_docs(&project)?;
        self.own = Arc::new(own::Set::read(&project.folder));
        self.models = Arc::new(models::Models::read(&project.folder));
        self.project = project;
        let mut keys = BTreeMap::new();
        for id in self.project.places.keys() {
            let there = self.disk.folders.iter().find(|(_, f)| **f == Path::new("places").join(id)).map(|(k, _)| *k);
            let key = there.unwrap_or_else(|| self.disk.new_key());
            self.disk.folders.insert(key, Path::new("places").join(id));
            keys.insert(id.clone(), key);
        }
        self.disk.folders.retain(|k, f| keys.values().any(|x| x == k) || f.starts_with(FOLDER_OF_DELETED));
        self.keys = keys;
        self.disk.conversations = self.project.conversations.keys().cloned().collect();
        self.disk.seen = stamp(&self.project.folder);
        if !self.project.places.contains_key(&self.at) {
            self.at = self.project.places.keys().next().cloned().unwrap_or_default();
        }
        Ok(self.take_doc())
    }

    /// Leaves the files as another program left them: the next save writes over them.
    pub fn keep_mine(&mut self) {
        self.disk.seen = stamp(&self.project.folder);
    }

    /// Makes a script's file, if there's none of that name.
    pub fn new_script(&mut self, name: &str, source: &str) -> Result<PathBuf, String> {
        let f = self.script_file(name);
        if !f.exists() {
            let dir = self.project.folder.join("scripts");
            std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&f, source)).map_err(|e| format!("{}: {e}", f.display()))?;
        }
        self.read_scripts();
        Ok(f)
    }

    pub fn script_file(&self, name: &str) -> PathBuf {
        self.project.folder.join("scripts").join(format!("{name}.{SCRIPT}"))
    }
}

/// What a document is built and drawn with.
#[derive(Clone)]
pub struct Parts {
    pub lib: Option<Arc<Library>>,
    pub kit: Option<Arc<Kit>>,
}

struct ExportJob {
    place: String,
    doc: Arc<Doc>,
    out: PathBuf,
    parts: Parts,
    own: Arc<own::Set>,
    models: Arc<models::Models>,
}

/// Builds places' models on a thread of its own, one after another.
pub struct Exports {
    tx: Sender<ExportJob>,
    rx: Receiver<(String, Result<(), String>)>,
    left: usize,
    /// The places whose last export failed, and why.
    pub failed: BTreeMap<String, String>,
}

impl Exports {
    fn new() -> Exports {
        let (tx, jobs) = channel::<ExportJob>();
        let (done, rx) = channel();
        std::thread::spawn(move || {
            for j in jobs {
                let r = export_place(&j).map(|_| ());
                if done.send((j.place, r)).is_err() {
                    break;
                }
            }
        });
        Exports { tx, rx, left: 0, failed: BTreeMap::new() }
    }

    fn send(&mut self, job: ExportJob) {
        self.left += self.tx.send(job).is_ok() as usize;
    }

    pub fn busy(&mut self) -> bool {
        for (place, r) in self.rx.try_iter() {
            self.left -= 1;
            match r {
                Ok(()) => self.failed.remove(&place),
                Err(e) => self.failed.insert(place, e),
            };
        }
        self.left > 0
    }
}

/// Makes the models of the world in `folder` that are missing or older than their documents (or `all` of
/// them), without a window. Says what's wrong with each place, by its name.
pub fn make_models(folder: &Path, all: bool, parts: &Parts) -> Result<Vec<(String, Result<Vec<String>, String>)>, String> {
    let project = Project::read(folder).map_err(|e| format!("{e:#}"))?;
    let time = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let own = Arc::new(own::Set::read(folder));
    let mine = Arc::new(models::Models::read(folder));
    let mut out = make_own(folder, all, &mine, &own, parts.lib.as_deref());
    for (id, doc) in read_docs(&project)? {
        let (place, Some(model)) = (project.place_folder(&id), project.model_folder(&id)) else { continue };
        let made = time(model.join("level.json"));
        // (its doors make openings, so what's in it counts too)
        let old = own_changed(folder, &doc, &mine).is_some_and(|t| made < Some(t));
        if !all && !old && made.is_some() && made >= time(place.join(SHAPE)) && made >= time(place.join("place.json")) {
            continue;
        }
        let doc = rooms::shared_with_doorways(&doc, &project.places[&id]);
        out.push((id.clone(), export_place(&ExportJob { place: id, doc, out: model, parts: parts.clone(), own: own.clone(), models: mine.clone() })));
    }
    Ok(out)
}

/// Builds a place's model and writes it. With what the builder found wrong.
fn export_place(j: &ExportJob) -> Result<Vec<String>, String> {
    let theme = Theme::for_world(&j.doc, None, &j.own)?;
    let lib = j.parts.lib.as_ref().map(|l| l.with_own(j.own.clone()));
    // (all the pieces there are, copied: not for nothing)
    let stands = own::used(&j.doc).iter().any(|n| j.models.all.contains_key(n));
    let kit = if stands { j.models.with(j.parts.kit.as_ref(), &j.own) } else { j.parts.kit.clone() };
    let level = build_with(&j.doc, &theme, kit.as_deref())?;
    std::fs::create_dir_all(&j.out).map_err(|e| format!("{}: {e}", j.out.display()))?;
    export::write(&j.doc, &theme, &level, lib.as_ref(), &j.out)?;
    // For other programs: a world has no use for them.
    for f in ["level.obj", "level.mtl"] {
        let _ = std::fs::remove_file(j.out.join(f));
    }
    Ok(level.problems)
}
