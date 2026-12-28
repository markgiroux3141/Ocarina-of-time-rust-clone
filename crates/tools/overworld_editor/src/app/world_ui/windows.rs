//! The world's own windows and menus: its places, how it starts, the story's facts, how a place looks
//! and sounds, how Play starts it, and what's wrong with it.

use std::path::PathBuf;

use eframe::egui::{self, Id, Margin, RichText, Sense, Vec2};
use kit_project::names::{as_id, free_id};
use kit_project::{Age, FactInfo, Lasts, Named, Problem};

use super::super::icons::{self, Icon};
use super::super::style::{self, ACCENT, BAD, FAINT, MUTED, TEXT, WARN};
use super::super::widgets::{self, field, hint, section};
use super::super::{App, Sel};
use super::controls::{Opt, Picked, name_field, pick, time_field, ways};
use super::{PlayWorld, new_place, still_named};
use crate::edit;

/// A place being added.
pub struct Adding {
    name: String,
    from: From,
    error: Option<String>,
}

impl Adding {
    pub fn blank() -> Adding {
        Adding { name: String::new(), from: From::Blank, error: None }
    }
}

#[derive(PartialEq, Clone)]
enum From {
    Blank,
    Room,
    Level(PathBuf),
    Original(String),
}

impl App {
    // ---- the top bar ---------------------------------------------------------------------------

    /// The place being edited, with the others to go to.
    pub(in crate::app) fn places_menu(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &self.world else { return };
        let (at, start) = (w.at.clone(), w.project.info.start.place.clone());
        let places: Vec<(String, bool, usize)> = w.project.places.iter().map(|(id, p)| (id.clone(), w.docs.contains_key(id) || (w.drawn && *id == at), p.things.len())).collect();
        ui.menu_button(RichText::new(format!("{at} ⏷")).font(style::semibold(13.0)).color(ACCENT), |ui| {
            ui.set_min_width(260.0);
            ui.label(RichText::new("PLACES").size(10.5).color(FAINT));
            egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                for (id, drawn, things) in &places {
                    let mut about = format!("{things} things");
                    if !drawn {
                        about += " · the original's shape";
                    }
                    if *id == start {
                        about += " · a new game";
                    }
                    let b = egui::Button::selectable(*id == at, id.as_str()).shortcut_text(about).min_size(Vec2::new(250.0, 24.0));
                    if ui.add(b).clicked() {
                        self.go_to_place(id);
                        ui.close();
                    }
                }
            });
            ui.separator();
            if ui.button("Add a place…").clicked() {
                self.wui.adding = Some(Adding::blank());
                ui.close();
            }
            if ui.button("This place's settings…").clicked() {
                self.show_level = true;
                ui.close();
            }
            if ui.button(RichText::new(format!("Delete {at}")).color(BAD)).on_hover_text("Undo brings it back; its folder goes to the world's .deleted when it's saved").clicked() {
                self.delete_place();
                ui.close();
            }
        })
        .response
        .on_hover_text("The place being edited, and the world's others");
        if ui.add(egui::Button::selectable(self.wui.settings, "World…")).on_hover_text("Its name, and how a new game starts").clicked() {
            self.wui.settings = !self.wui.settings;
        }
        if ui.add(egui::Button::selectable(self.wui.textures.open, "Textures…")).on_hover_text("The world's own: pictures of yours, and ones drawn from a few settings").clicked() {
            self.wui.textures.open = !self.wui.textures.open;
        }
        if ui.add(egui::Button::selectable(self.wui.facts, "Story…")).on_hover_text("Every fact and conversation, and what has to do with each").clicked() {
            self.wui.facts = !self.wui.facts;
        }
    }

    pub(in crate::app) fn play_world_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(230.0);
        let Some(w) = &self.world else { return };
        let (at, start) = (w.at.clone(), w.project.info.start.clone());
        let PlayWorld { new_game, link, time, all_items } = &mut self.wui.play;
        let small = |s: &str| RichText::new(s).size(10.5).color(FAINT);
        ui.label(small("START"));
        ui.radio_value(new_game, false, format!("In {at}"));
        ui.radio_value(new_game, true, format!("As a new game ({}.{})", start.place, start.spawn));
        ui.separator();
        ui.label(small("LINK"));
        let age = if start.link == Age::Child { "child" } else { "adult" };
        for (v, name) in [(None, format!("As a new game ({age})")), (Some(Age::Child), "Child".into()), (Some(Age::Adult), "Adult".into())] {
            ui.radio_value(link, v, name);
        }
        ui.separator();
        ui.label(small("TIME OF DAY"));
        ui.radio_value(time, None, format!("As a new game ({})", start.time));
        for (name, t) in super::super::PLAY_TIMES {
            ui.radio_value(time, Some(t), name);
        }
        ui.separator();
        ui.checkbox(all_items, "Every item, upgrade and song");
    }

    // ---- problems ------------------------------------------------------------------------------

    /// Everything wrong with the world: what `kit check` says, and the models that couldn't be made.
    pub(in crate::app) fn world_problems(&self) -> Vec<Problem> {
        let Some(w) = &self.world else { return vec![] };
        let models = w.exports.failed.iter().map(|(p, e)| Problem { file: format!("places/{p}/model"), what: e.clone() });
        let shape = self.wui.no_shape.iter().map(|e| Problem { file: format!("places/{}", w.at), what: format!("its shape can't be shown: {e}") });
        let own = w.own.problems.iter().map(|e| Problem { file: "textures".into(), what: e.clone() });
        w.checks.problems.iter().cloned().chain(own).chain(models).chain(shape).collect()
    }

    /// Goes to what a problem is about.
    pub(in crate::app) fn go_to_problem(&mut self, p: &Problem) {
        let parts: Vec<&str> = p.file.split('/').collect();
        match parts[..] {
            ["places", place, ..] => {
                let thing = p.what.split(": ").next().unwrap_or_default();
                let there = self.world.as_ref().is_some_and(|w| w.project.places.get(place).is_some_and(|x| x.things.iter().any(|t| t.id == thing)));
                if there {
                    self.select_thing(place, thing);
                } else {
                    self.go_to_place(place);
                }
            }
            ["conversations", f] => self.wui.talk = Some(f.trim_end_matches(".json").into()),
            ["scripts", _] => {
                if let Some(f) = self.world.as_ref().map(|w| w.project.folder.join(&p.file)) {
                    self.open_file(&f);
                }
            }
            ["textures"] => self.wui.textures.open = true,
            _ => self.wui.settings = true,
        }
    }

    /// Whether the outliner marks `sel`.
    pub(in crate::app) fn flagged(&self) -> Vec<Sel> {
        let Some(w) = &self.world else { return vec![] };
        let file = format!("places/{}/place.json", w.at);
        let named: Vec<&str> = w.checks.problems.iter().filter(|p| p.file == file).filter_map(|p| p.what.split(": ").next()).collect();
        w.place().things.iter().enumerate().filter(|(_, t)| named.contains(&t.id.as_str())).map(|(i, _)| Sel::Thing(i)).collect()
    }

    // ---- windows -------------------------------------------------------------------------------

    pub(in crate::app) fn world_windows(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            return;
        }
        self.talk_window(ctx);
        self.adding_window(ctx);
        let window = |title: &str, w: f32, at: [f32; 2]| {
            egui::Window::new(RichText::new(title).font(style::semibold(15.0)))
                .id(Id::new(title))
                .collapsible(false)
                .default_width(w)
                .default_pos(at)
                .frame(egui::Frame::window(&ctx.global_style()).inner_margin(Margin::same(0)))
        };
        let mut open = self.wui.settings;
        window("The world", 360.0, [360.0, 90.0]).open(&mut open).resizable(false).show(ctx, |ui| {
            ui.set_width(360.0);
            self.world_settings(ui);
        });
        self.wui.settings &= open;
        let mut open = self.wui.textures.open;
        window("Textures", 400.0, [380.0, 100.0]).default_height(620.0).open(&mut open).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.own_textures(ui));
        });
        self.wui.textures.open &= open;
        let mut open = self.wui.facts;
        window("Story", 460.0, [420.0, 110.0]).default_height(560.0).open(&mut open).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.story(ui));
        });
        self.wui.facts &= open;
    }

    fn world_settings(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &mut self.world else { return };
        let all = ways(w);
        let folder = w.project.folder.clone();
        let mut open_folder = false;
        section(ui, "world", "World", None, true, |ui| {
            let i = &mut w.project.info;
            field(ui, "Name", Some("As the file select has it"), |ui| ui.add(egui::TextEdit::singleline(&mut i.name).desired_width(ui.available_width())));
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(folder.display().to_string()).size(11.0).color(FAINT)).truncate());
            });
            open_folder = widgets::button(ui, None, "Open its folder", None, false).clicked();
        });
        section(ui, "world start", "A new game", None, true, |ui| {
            let s = &mut w.project.info.start;
            field(ui, "Starts in", Some("A place, and where Link stands in it"), |ui| {
                if let Some(Picked::One(to)) = pick(ui, "start", &format!("{}.{}", s.place, s.spawn), false, ui.available_width(), None, || all) {
                    let (p, spawn) = to.split_once('.').unwrap_or((&to, kit_project::DEFAULT_SPAWN));
                    (s.place, s.spawn) = (p.into(), spawn.into());
                }
            });
            field(ui, "Link", None, |ui| widgets::segmented(ui, &mut s.link, &[(Age::Child, "Child"), (Age::Adult, "Adult")]));
            field(ui, "Time", None, |ui| time_field(ui, &mut s.time));
            field(ui, "Items", Some("Every item, upgrade and song from the start, for trying things out"), |ui| widgets::toggle(ui, &mut s.all_items, "all of them"));
        });
        if open_folder {
            self.open_folder(&folder);
        }
    }

    pub(super) fn open_folder(&mut self, folder: &std::path::Path) {
        let r = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(folder).spawn();
        if let Err(e) = r {
            self.status = format!("{}: {e}", folder.display());
        }
    }

    fn story(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &self.world else { return };
        let uses = w.project.fact_uses(&w.kinds);
        let mut facts = w.project.info.facts.clone();
        let was = facts.clone();
        let talks: Vec<(String, usize)> = w.project.conversations.keys().map(|c| (c.clone(), w.project.speakers(&w.kinds, c).len())).collect();
        let scripts: Vec<String> = w.project.scripts.keys().cloned().collect();
        let (mut go, mut rename, mut talk, mut script) = (None, None, None, None);
        section(ui, "story facts", "The story's facts", Some(facts.len().to_string()), true, |ui| {
            hint(ui, "What the story remembers that no thing does. Conversations and scripts change them; any \"when\" can ask for them.");
            for (name, f) in &was {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if let Some(to) = name_field(ui, ("fact", name), name, 150.0) {
                        rename = Some((name.clone(), to));
                    }
                    let mut n = *f;
                    ui.add(egui::DragValue::new(&mut n.starts).prefix("starts ").speed(0.1));
                    let mut leaves = n.lasts == Lasts::UntilYouLeave;
                    widgets::toggle(ui, &mut leaves, "forgotten on leaving").on_hover_text("It's as it starts again whenever Link leaves the place");
                    n.lasts = if leaves { Lasts::UntilYouLeave } else { Lasts::ForGood };
                    if n != *f {
                        facts.insert(name.clone(), n);
                    }
                    if super::controls::remove(ui) {
                        facts.remove(name);
                    }
                });
                if let Some(u) = uses.iter().find(|u| u.name == *name) {
                    used(ui, u, &mut go);
                }
            }
            if widgets::button(ui, None, "+ Fact", None, false).clicked() {
                facts.insert(free_id("fact", |s| facts.contains_key(s)), FactInfo::default());
            }
        });
        section(ui, "story talks", "Conversations", Some(talks.len().to_string()), true, |ui| {
            for (c, n) in &talks {
                let about = if *n == 0 { "nobody says it".into() } else { format!("said by {n}") };
                if ui.add(egui::Button::new(c.as_str()).shortcut_text(about).min_size(Vec2::new(ui.available_width(), 24.0))).clicked() {
                    talk = Some(c.clone());
                }
            }
            if widgets::button(ui, None, "+ Conversation", None, false).clicked() {
                talk = Some(free_id("talk", |s| talks.iter().any(|t| t.0 == s)));
            }
        });
        section(ui, "story scripts", "Scripts", Some(scripts.len().to_string()), true, |ui| {
            for s in &scripts {
                if ui.add(egui::Button::new(s.as_str()).shortcut_text("opens in VS Code").min_size(Vec2::new(ui.available_width(), 24.0))).clicked() {
                    script = Some(s.clone());
                }
            }
            if widgets::button(ui, None, "+ Script", None, false).clicked() {
                script = Some(free_id("script", |s| scripts.iter().any(|t| t == s)));
            }
        });
        section(ui, "story things", "The things' facts", Some(uses.iter().filter(|u| u.of.is_some()).count().to_string()), true, |ui| {
            for u in uses.iter().filter(|u| u.of.is_some()) {
                let (place, thing, f) = u.of.as_ref().unwrap();
                ui.horizontal(|ui| {
                    if ui.add(egui::Label::new(RichText::new(&u.name).monospace().size(12.0).color(TEXT)).sense(Sense::click())).on_hover_text("Go to it").clicked() {
                        go = Some(kit_project::Spot::Thing { place: place.clone(), thing: thing.clone(), setting: None });
                    }
                    ui.label(RichText::new(f.about).size(11.5).color(FAINT));
                });
                if !u.read_by.is_empty() {
                    used(ui, u, &mut go);
                }
            }
        });
        let gone: Vec<String> = was.keys().filter(|f| !facts.contains_key(*f)).cloned().collect();
        let Some(w) = &mut self.world else { return };
        if facts != was {
            if let [f] = &gone[..] {
                self.status = format!("the fact {f} deleted{}", still_named(&w.project.uses(&w.kinds, &Named::Fact, f)));
            }
            w.project.info.facts = facts;
        }
        if let Some((from, to)) = rename {
            self.rename(&Named::Fact, &from, &to);
        }
        if let Some(s) = go {
            self.go_to_spot(&s);
        }
        if let Some(t) = talk {
            self.open_talk(&t);
        }
        if let Some(s) = script {
            self.ask(super::controls::Ask::Script(s));
        }
    }

    // ---- the place's settings ------------------------------------------------------------------

    /// What the "Level settings" window says of a place in a world, in place of how a level plays in
    /// the original game.
    pub(in crate::app) fn place_settings(&mut self, ui: &mut egui::Ui) {
        let original = self.original();
        let Some(w) = &self.world else { return };
        let all = super::controls::ways(w);
        let shape = self.shape().cloned();
        let Some(w) = &mut self.world else { return };
        let at = w.at.clone();
        let (mut to, mut show, mut go) = (None, None, None);
        let p = w.place_mut();
        let places = || original.places.iter().map(|(n, t)| Opt::about(n, t.clone())).collect::<Vec<_>>();
        let one = |ui: &mut egui::Ui, id: &str, v: &mut Option<String>, none: &str, more: Option<Opt>| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let w = ui.available_width() - if v.is_some() { 24.0 } else { 0.0 };
                if let Some(Picked::One(n)) = pick(ui, id, v.as_deref().unwrap_or(none), v.is_none(), w, None, || more.into_iter().chain(places()).collect()) {
                    *v = Some(n);
                }
                if v.is_some() && super::controls::remove(ui) {
                    *v = None;
                }
            });
        };
        section(ui, "place", "Place", None, true, |ui| {
            field(ui, "Name", Some("Ways lead to it by its name, and its folder is called so"), |ui| to = name_field(ui, "place", &at, ui.available_width()));
            if let Some(o) = &p.original {
                field(ui, "Shape", Some("It has the shape of this place of the original's, which the builder can't change"), |ui| ui.label(o));
            }
            let own = p.original.clone().unwrap_or_else(|| "a plain field".into());
            field(ui, "Like", Some("The place of the original's whose light, sky, music and echo it has"), |ui| one(ui, "like", &mut p.like, &own, None));
            field(ui, "Light", Some("Another's light and sky"), |ui| one(ui, "light", &mut p.light, "the same", None));
            field(ui, "Music", Some("Another's music and sounds of nature, or none"), |ui| one(ui, "music", &mut p.music, "the same", Some(Opt::about("none", "silence"))));
            let tri = [(None, "The same"), (Some(true), "Yes"), (Some(false), "No")];
            field(ui, "Hot", Some("Link can't stay long without the red tunic"), |ui| widgets::segmented(ui, &mut p.hot, &tri));
            field(ui, "Sky", Some("The sky is drawn (no for a cave)"), |ui| widgets::segmented(ui, &mut p.sky, &tri));
            field(ui, "Time passes", None, |ui| widgets::segmented(ui, &mut p.time_passes, &tri));
        });
        if !p.exits.is_empty() {
            section(ui, "place exits", "Where its ground leads", Some(p.exits.len().to_string()), true, |ui| {
                hint(ui, "Some of the original's ground takes Link elsewhere when he steps on it: a gate, a cave, a door's threshold.");
                egui::ScrollArea::vertical().id_salt("exits").max_height(260.0).min_scrolled_height(260.0).show(ui, |ui| {
                    for (i, e) in p.exits.iter_mut().enumerate() {
                        let there = e.is_empty() || all.iter().any(|o| o.value == *e || o.value.split('.').next() == Some(e.as_str()));
                        let tip = if there { "Where Link comes to" } else { "The world has no such place, or no such way into it: it leads nowhere until it has" };
                        field(ui, &format!("Ground {}", i + 1), Some(tip), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if ui.button("Show").clicked() {
                                show = Some(i + 1);
                            }
                            let to = e.split('.').next().unwrap_or_default().to_string();
                            if ui.add_enabled(there && !to.is_empty(), egui::Button::new("Go")).on_hover_text("Go to the place it leads to").clicked() {
                                go = Some(to);
                            }
                            let shown = if e.is_empty() { "nowhere".to_string() } else if there { e.clone() } else { format!("{e} (not there)") };
                            let w = ui.available_width() - if e.is_empty() { 0.0 } else { 24.0 };
                            if let Some(Picked::One(n)) = pick(ui, ("exit", i), &shown, e.is_empty() || !there, w, None, || all.clone()) {
                                *e = n;
                            }
                            if !e.is_empty() && super::controls::remove(ui) {
                                e.clear();
                            }
                        });
                    }
                });
            });
        }
        if let (Some(n), Some(s)) = (show, shape) {
            let ground = s.exit(n);
            if ground.is_empty() {
                self.status = format!("no ground of {at} has the number {n}");
            } else {
                let z = ground.iter().map(|p| p.y as f64).sum::<f64>() / ground.len() as f64;
                self.frame_points(&ground.iter().map(|p| crate::world::plan(p.to_array())).collect::<Vec<_>>(), z);
            }
        }
        if let Some(p) = go {
            self.go_to_place(&p);
        }
        if let Some(to) = to {
            self.rename(&Named::Place, &at, &to);
        }
    }

    // ---- adding a place ------------------------------------------------------------------------

    fn adding_window(&mut self, ctx: &egui::Context) {
        let Some(mut a) = self.wui.adding.take() else { return };
        let original = self.original();
        let Some(w) = &self.world else { return };
        let taken = |s: &str| w.project.places.contains_key(s);
        let suggested = match &a.from {
            From::Blank | From::Room => "place".into(),
            From::Level(f) => as_id(&f.file_stem().unwrap_or_default().to_string_lossy()),
            From::Original(o) => as_id(o),
        };
        let suggested = free_id(&suggested, taken);
        let (mut open, mut add) = (true, false);
        egui::Window::new(RichText::new("Add a place").font(style::semibold(15.0))).id(Id::new("add a place")).open(&mut open).collapsible(false).resizable(false).default_pos([380.0, 120.0]).show(
            ctx,
            |ui| {
                ui.set_width(340.0);
                let mut which = match a.from {
                    From::Blank => 0,
                    From::Room => 3,
                    From::Level(_) => 1,
                    From::Original(_) => 2,
                };
                if widgets::segmented(ui, &mut which, &[(0, "A field"), (3, "A room"), (1, "A level"), (2, "The original's")]) {
                    a.error = None;
                    a.from = match which {
                        0 => From::Blank,
                        3 => From::Room,
                        1 => rfd::FileDialog::new().add_filter("level", &["json"]).pick_file().map_or(From::Blank, From::Level),
                        _ => From::Original("kokiri_forest".into()),
                    };
                }
                ui.add_space(4.0);
                match &mut a.from {
                    From::Blank => hint(ui, "An open field to draw in, with somewhere for Link to start."),
                    From::Room => hint(ui, "One room with walls and a ceiling, for a dungeon, a cave or a house. More are drawn beside it (M), with doors and passages between them."),
                    From::Level(f) => hint(ui, format!("{}: a copy, which the world keeps. The file stays as it is.", f.display())),
                    From::Original(o) => {
                        if let Some(Picked::One(n)) = pick(ui, "original", o, false, ui.available_width(), None, || original.places.iter().map(|(n, t)| Opt::about(n, t.clone())).collect()) {
                            *o = n;
                        }
                        hint(ui, "Its shape, with what's in it that the kit has yet, to change as you like. The shape itself can't be redrawn.");
                    }
                }
                field(ui, "Name", None, |ui| ui.add(egui::TextEdit::singleline(&mut a.name).hint_text(RichText::new(&suggested).color(FAINT)).desired_width(ui.available_width())));
                if let Some(e) = &a.error {
                    widgets::callout(ui, e, BAD);
                }
                ui.add_space(4.0);
                add = widgets::button(ui, None, "Add it", Some(ui.available_width()), false).clicked();
            },
        );
        if !add {
            self.wui.adding = open.then_some(a);
            return;
        }
        let id = if a.name.trim().is_empty() { suggested } else { as_id(&a.name) };
        let r = if id.is_empty() {
            Err("a name has to start with a letter".to_string())
        } else if taken(&id) {
            Err(format!("there's already a {id}"))
        } else {
            match &a.from {
                From::Blank => {
                    self.add_place(&id, new_place(), Some(edit::blank_doc()));
                    Ok(())
                }
                From::Room => {
                    self.add_place(&id, new_place(), Some(edit::blank_room()));
                    Ok(())
                }
                From::Level(f) => self.add_place_of(f, &id),
                From::Original(o) => self.add_original(&id, o),
            }
        };
        if let Err(e) = r {
            a.error = Some(e);
            self.wui.adding = Some(a);
        }
    }

    pub(super) fn add_original(&mut self, id: &str, name: &str) -> Result<(), String> {
        let c = kit_world::pack::GamePack::open_default().and_then(|p| kit_convert::place(&p, name)).map_err(|e| format!("{e:#}"))?;
        let left: usize = c.left_out.values().sum();
        let things = c.place.things.len();
        self.commit();
        let Some(w) = &mut self.world else { return Ok(()) };
        w.add_ready(id, c.place, c.conversations, c.facts)?;
        self.commit();
        self.go_to_place(id);
        self.status = format!("{id} added with {things} things; {left} of the original's aren't in the kit yet");
        if let [l, more @ ..] = &c.loose[..] {
            self.status += &format!(". {l}{}", if more.is_empty() { String::new() } else { format!(", and {} more like it", more.len()) });
        }
        Ok(())
    }
}

/// Who changes a fact and who asks for it.
fn used(ui: &mut egui::Ui, u: &kit_project::FactUse, go: &mut Option<kit_project::Spot>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
        ui.add_space(12.0);
        for (what, list) in [("set by", &u.set_by), ("asked by", &u.read_by)] {
            if list.is_empty() {
                continue;
            }
            ui.label(RichText::new(what).size(11.5).color(MUTED));
            for s in list {
                if widgets::chip(ui, &s.to_string(), None, false).on_hover_text("Go there").clicked() {
                    *go = Some(s.clone());
                }
            }
        }
        if u.of.is_none() && u.set_by.is_empty() {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            icons::paint(ui.painter(), r, Icon::Warn, WARN, 1.9);
            ui.label(RichText::new("nothing changes it").size(11.5).color(WARN));
        }
    });
}
