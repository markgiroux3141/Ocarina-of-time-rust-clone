//! The palette of the Things tool, and the inspector for what stands in a place: a thing with its
//! settings and facts, where Link can start, a path to walk.

use eframe::egui::{self, RichText, Vec2};
use kit_project::{Facing, Kind, Lasts, Named, Prefab, REMEMBERED, Spot, room_of};
use kit_world::looks::LookKey;

use super::super::actor_ui::{list_row, pad};
use super::super::icons::Icon;
use super::super::inspector::{Name, Tile, dial, header};
use super::super::style::{self, FAINT, MUTED, TEXT, WARN};
use super::super::widgets::{self, field, hint, section};
use super::super::{App, Sel, Tool};
use super::controls::{self, Ask, Here, Opt, Picked, condition, name_field, pick};
use super::marks::{WALK_COLOUR, group_colour, group_of, kind_name, title};
use crate::world::rooms::{is_hole, joins};
use crate::world::{ON_FLOOR, game};

/// What a new script says.
const NEW_SCRIPT: &str = "-- What this does: see docs/engine/SCRIPTS.md.\n\nfunction on_start(me)\n\t\nend\n\nfunction on_talk(me)\n\tme:say(\"Hello, {NAME}!\")\nend\n";

impl App {
    /// Its picture, as it is with these settings.
    fn thing_thumb(&mut self, prefab: &str, settings: &std::collections::BTreeMap<String, serde_json::Value>) -> Option<egui::TextureId> {
        let w = self.world.as_mut()?;
        let f = w.looks.find(&LookKey::new(&w.kinds, prefab, settings))?;
        let g = self.looks_generation();
        self.v3.as_mut()?.actor_thumb(g, &f)
    }

    // ---- the palette ---------------------------------------------------------------------------

    pub(in crate::app) fn thing_palette(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &mut self.world else { return };
        let plain = Default::default();
        let all: Vec<&'static Prefab> = w.kinds.prefabs.clone();
        w.looks.want(all.iter().map(|p| LookKey::new(&w.kinds, p.name, &plain)));
        if let Some(e) = &w.looks.error {
            pad(ui, |ui| widgets::callout(ui, e, WARN));
        } else if w.looks.busy() {
            pad(ui, |ui| hint(ui, "Drawing their pictures…"));
        }
        let q = self.wui.query.to_lowercase();
        let found = |p: &&&'static Prefab| q.split_whitespace().all(|w| p.name.contains(w) || p.about.to_lowercase().contains(w));
        let listed: Vec<&'static Prefab> = all.iter().filter(found).copied().collect();
        let mut groups: Vec<(&str, usize)> = vec![];
        for p in &listed {
            match groups.iter_mut().find(|g| g.0 == group_of(p.name)) {
                Some(g) => g.1 += 1,
                None => groups.push((group_of(p.name), 1)),
            }
        }
        groups.sort();
        let mut rows: Vec<&'static Prefab> = listed.into_iter().filter(|p| self.wui.group.as_deref().is_none_or(|g| g == group_of(p.name))).collect();
        rows.sort_by_key(|p| p.name);
        let thumbs: Vec<_> = rows.iter().map(|p| self.thing_thumb(p.name, &plain)).collect();
        let mut choose = None;
        section(ui, "pal things", "Things", Some(rows.len().to_string()), true, |ui| {
            widgets::search(ui, &mut self.wui.query, "Search: pot, chest, door…");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                if widgets::chip(ui, "All", None, self.wui.group.is_none()).clicked() {
                    self.wui.group = None;
                }
                for (g, n) in &groups {
                    let on = self.wui.group.as_deref() == Some(g);
                    if widgets::chip(ui, &title(g), Some(&n.to_string()), on).clicked() {
                        self.wui.group = (!on).then(|| g.to_string());
                    }
                }
            });
            ui.spacing_mut().item_spacing.y = 0.0;
            for (p, thumb) in rows.iter().zip(&thumbs) {
                let label = kind_name(p.name);
                let on = self.wui.prefab == p.name;
                if list_row(ui, &label, p.name, group_colour(group_of(p.name)), 0, on, false, *thumb).on_hover_text(p.about).clicked() {
                    choose = Some(p.name);
                }
            }
            if rows.is_empty() {
                hint(ui, "Nothing matches.");
            }
        });
        if let Some(p) = choose {
            self.wui.prefab = p.into();
        }
        if let Some(p) = all.iter().find(|p| p.name == self.wui.prefab) {
            section(ui, "pal thing", &kind_name(p.name), None, true, |ui| hint(ui, format!("{} Click in the plan or in 3D to put one down.", crate::actors::upper_first(p.about) + ".")));
        }
    }

    /// What the Spawn and Walk tools say of themselves.
    pub(in crate::app) fn spawn_palette(&mut self, ui: &mut egui::Ui) {
        section(ui, "pal spawn", "Where Link can start", None, true, |ui| {
            hint(ui, "Doors and exits lead to one by its name. A new game starts at the one the world says (the world's name, at the top).");
        });
    }

    pub(in crate::app) fn walk_palette(&mut self, ui: &mut egui::Ui) {
        section(ui, "pal walk", "A path to walk", None, true, |ui| {
            if let Some((t, s)) = &self.wui.walk_for {
                widgets::callout(ui, &format!("For {t}: its \"{s}\""), WALK_COLOUR);
            }
            hint(ui, "Who has a path as a setting walks it from its first point to its last, and round again. Double-click its line with the Select tool to add a point.");
        });
    }

    fn sel_name(&self) -> String {
        self.named(self.sel).map_or(String::new(), |n| n.1)
    }

    // ---- the inspector -------------------------------------------------------------------------

    /// The world's problems with something in the place being edited, by its name.
    pub(super) fn problems_of(&self, name: &str) -> Vec<String> {
        let Some(w) = &self.world else { return vec![] };
        let (file, start) = (format!("places/{}/place.json", w.at), format!("{name}: "));
        w.checks.problems.iter().filter(|p| p.file == file).filter_map(|p| p.what.strip_prefix(&start)).map(str::to_string).collect()
    }

    /// Goes to a thing; to the first enemy of a room, for what says when it's cleared.
    pub(super) fn select_thing(&mut self, place: &str, thing: &str) {
        self.go_to_place(place);
        let room = room_of(thing);
        let is = |t: &kit_project::Thing| match room {
            Some(n) => group_of(&t.prefab) == "enemies" && (t.rooms.is_empty() || t.rooms == [n]),
            None => t.id == thing,
        };
        let Some(i) = self.world.as_ref().filter(|w| w.at == place).and_then(|w| w.place().things.iter().position(is)) else { return };
        self.sel = Sel::Thing(i);
        self.frame_sel();
    }

    pub(super) fn go_to_spot(&mut self, s: &Spot) {
        match s {
            Spot::Start => self.wui.settings = true,
            Spot::Thing { place, thing, .. } => self.select_thing(place, thing),
            Spot::Exit(place) => {
                self.go_to_place(place);
                self.show_level = true;
            }
            Spot::Line { conversation, .. } => self.wui.talk = Some(conversation.clone()),
            Spot::Script(s) => self.ask(Ask::Script(s.clone())),
        }
    }

    /// Where a name's used, each to go to.
    pub(super) fn spots(ui: &mut egui::Ui, uses: &[Spot], none: &str) -> Option<Spot> {
        let mut go = None;
        if uses.is_empty() {
            hint(ui, none);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for u in uses {
                if widgets::chip(ui, &u.to_string(), None, false).on_hover_text("Go there").clicked() {
                    go = Some(u.clone());
                }
            }
        });
        go
    }

    pub(super) fn ask(&mut self, a: Ask) {
        match a {
            Ask::Talk(n) => self.open_talk(&n),
            Ask::Place(p) => self.go_to_place(&p),
            Ask::Walk(setting) => {
                if let Sel::Thing(i) = self.sel
                    && let Some(t) = self.thing_at(i)
                {
                    self.wui.walk_for = Some((t.id.clone(), setting));
                    self.drawing.clear();
                    self.tool = Tool::Walk;
                    self.status = format!("click the points {} walks, and double-click the last", self.sel_name());
                }
            }
            Ask::Script(n) => {
                let Some(w) = &mut self.world else { return };
                match w.new_script(&n, NEW_SCRIPT) {
                    Ok(f) => self.open_file(&f),
                    Err(e) => self.status = e,
                }
            }
        }
    }

    pub(in crate::app) fn thing_ui(&mut self, ui: &mut egui::Ui, i: usize) {
        let Some(mut t) = self.thing_at(i).cloned() else { return };
        let was = t.clone();
        let original = self.original();
        let thumb = self.thing_thumb(&t.prefab, &t.settings);
        let problems = self.problems_of(&t.id);
        let floor = self.floors.as_ref().and_then(|s| s.floor_near(crate::world::plan(t.at), t.at[1] as f64));
        let rooms = self.room_labels();
        let drawn = self.drawn();
        let found = if rooms.len() > 1 { self.rooms_here(&t.prefab, t.at, t.facing) } else { vec![] };
        let housed = self.in_front(&t);
        let size = self.size_of(i);
        let Some(w) = &self.world else { return };
        let kind = w.kinds.prefab(&t.prefab);
        let col = group_colour(group_of(&t.prefab));
        let tile = if thumb.is_some() { Tile::Thumb(thumb) } else { Tile::Icon(Icon::Actor) };
        let delete = header(ui, tile, &kind_name(&t.prefab), col, Name::Fixed(t.id.clone()), true);
        let mut to = None;
        pad(ui, |ui| {
            for p in &problems {
                widgets::callout(ui, &crate::actors::upper_first(p), WARN);
            }
            match kind {
                Some(k) => hint(ui, crate::actors::upper_first(k.about) + "."),
                None => widgets::callout(ui, "There's no such kind of thing.", WARN),
            }
            field(ui, "Name", Some("What conditions, conversations and scripts call it. Whatever names it follows"), |ui| to = name_field(ui, ("thing", i), &t.id, ui.available_width()));
        });
        let here = Here { world: w, original: &original, places: vec![&w.at], me: vec![] };
        section(ui, "ins tplace", "Placement", None, true, |ui| {
            stand(ui, &mut t.at, floor);
            face(ui, &mut t.facing);
            if let Some([w, h, d]) = size {
                hint(ui, format!("It's {w:.0} wide, {h:.0} high and {d:.0} deep."));
            }
            if rooms.len() > 1 {
                in_rooms(ui, &t.prefab, &mut t.rooms, &rooms, &found);
                if drawn && joins(&t.prefab) && !is_hole(&t.prefab) && found.first() == found.last() && !housed {
                    hint(ui, "It isn't in a wall between two rooms: drag it to one, and it makes its own opening there.");
                }
            }
            field(ui, "Is there", Some("When it's there at all. One that goes does so once it's out of sight"), |ui| condition(ui, ("when", i), &here, &mut t.when, "always"));
        });
        let mut ask = None;
        let tb = &mut self.text_boxes;
        if let Some(k) = kind.filter(|k| !k.settings.is_empty()) {
            section(ui, "ins tset", "Settings", None, true, |ui| {
                // what it has to have first, and what they nearly all have last
                let mut list: Vec<_> = k.settings.iter().collect();
                list.sort_by_key(|s| (!s.needed, s.name == REMEMBERED.name));
                for s in list {
                    let mut v = t.settings.get(s.name).cloned();
                    let tip = crate::actors::upper_first(s.about) + ".";
                    let mut control = |ui: &mut egui::Ui| ask = controls::setting(ui, &here, tb, s, &mut v, &t.settings).or(ask.take());
                    if matches!(s.kind, Kind::YesNo(_) | Kind::Number(..) | Kind::Choice(_) | Kind::Item | Kind::Drop | Kind::Loot | Kind::Size(_) | Kind::Color(_)) {
                        field(ui, &title(s.name), Some(&tip), |ui| ui.push_id((i, s.name), control));
                    } else {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(RichText::new(title(s.name)).size(12.5).color(if s.needed && !t.settings.contains_key(s.name) { WARN } else { MUTED }));
                            widgets::info(ui, &tip);
                        });
                        ui.push_id((i, s.name), |ui| ui.vertical(|ui| control(ui)));
                    }
                    match v {
                        Some(v) => drop(t.settings.insert(s.name.into(), v)),
                        None => drop(t.settings.remove(s.name)),
                    }
                }
            });
        }
        // settings its kind hasn't: a file written by hand, or for another version
        let odd: Vec<String> = t.settings.keys().filter(|n| kind.is_none_or(|k| !k.settings.iter().any(|s| s.name == **n))).cloned().collect();
        if !odd.is_empty() {
            pad(ui, |ui| {
                for n in odd {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{n}: {}", t.settings[&n])).monospace().size(11.5).color(WARN));
                        if controls::remove(ui) {
                            t.settings.remove(&n);
                        }
                    });
                }
            });
        }
        let mut go = None;
        if let Some(k) = kind.filter(|k| !k.facts.is_empty()) {
            let uses = w.project.fact_uses(&w.kinds);
            section(ui, "ins tfacts", "Its facts", Some(k.facts.len().to_string()), true, |ui| {
                for f in k.facts {
                    let name = format!("{}.{}.{}", w.at, was.id, f.name);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}.{}", was.id, f.name)).monospace().size(12.0).color(TEXT));
                        if ui.button("Copy").on_hover_text("To paste into a condition or a script").clicked() {
                            ui.ctx().copy_text(format!("{}.{}", was.id, f.name));
                        }
                    });
                    let Some(u) = uses.iter().find(|u| u.name == name) else { continue };
                    let lasts = if u.lasts == Lasts::ForGood { "for good" } else { "until Link leaves" };
                    ui.label(RichText::new(format!("{} ({lasts})", crate::actors::upper_first(f.about))).size(11.5).color(FAINT));
                    go = Self::spots(ui, &u.read_by, "Nothing asks for it yet: choose it in any \"when\".").or(go.take());
                }
            });
        }
        let mut dup = false;
        pad(ui, |ui| dup = widgets::button(ui, Some(Icon::Duplicate), "Duplicate  (Ctrl+D)", Some(ui.available_width()), false).clicked());

        if t != was
            && let Some(x) = self.world.as_mut().and_then(|w| w.place_mut().things.get_mut(i))
        {
            if t.facing != was.facing {
                self.wui.facing = t.facing.0;
            }
            *x = t;
        }
        self.sel = Sel::Thing(i);
        if let Some(to) = to {
            let at = self.world.as_ref().map(|w| w.at.clone()).unwrap_or_default();
            self.rename(&Named::Thing(at), &was.id, &to);
        }
        if dup {
            self.duplicate_mark();
        }
        if let Some(a) = ask {
            self.ask(a);
        }
        if let Some(s) = go {
            self.go_to_spot(&s);
        }
        if delete {
            self.delete_mark();
        }
    }

    pub(in crate::app) fn spawn_ui(&mut self, ui: &mut egui::Ui, i: usize) {
        let Some((what, name)) = self.named(Sel::Spawn(i)) else { return };
        let Some(w) = &self.world else { return };
        let mut s = w.place().spawns[&name];
        let was = s;
        let floor = self.floors.as_ref().and_then(|f| f.floor_near(crate::world::plan(s.at), s.at[1] as f64));
        let rooms = self.room_labels();
        let start = &w.project.info.start;
        let mut first = start.place == w.at && start.spawn == name;
        let is_first = first;
        let uses = w.project.uses(&w.kinds, &what, &name);
        let delete = header(ui, Tile::Icon(Icon::Spawn), "Where Link can start", style::ACCENT, Name::Fixed(name.clone()), true);
        let mut to = None;
        let mut go = None;
        section(ui, "ins splace", "Placement", None, true, |ui| {
            field(ui, "Name", Some("Doors and exits lead here by it: place.name"), |ui| to = name_field(ui, ("spawn", i), &name, ui.available_width()));
            stand(ui, &mut s.at, floor);
            face(ui, &mut s.facing);
            field(ui, "Comes in", Some("Walking the way he looks, as through a door, or standing there"), |ui| widgets::segmented(ui, &mut s.walks_in, &[(false, "Standing"), (true, "Walking")]));
            if rooms.len() > 1 {
                field(ui, "Room", Some("Which room he's in there"), |ui| {
                    let now = label_of(&rooms, s.room);
                    if let Some(Picked::One(n)) = pick(ui, "spawn room", &now, false, ui.available_width(), None, || rooms.iter().map(|r| Opt::plain(&r.1)).collect()) {
                        s.room = number_of(&n).unwrap_or(s.room);
                    }
                });
            }
            field(ui, "A new game", Some("The world starts here"), |ui| widgets::toggle(ui, &mut first, "starts here"));
        });
        section(ui, "ins suses", "Leads here", Some(uses.len().to_string()), true, |ui| go = Self::spots(ui, &uses, "Nothing yet: choose it as where a door or an exit leads."));
        let Some(w) = &mut self.world else { return };
        if s != was {
            w.place_mut().spawns.insert(name.clone(), s);
            self.wui.facing = s.facing.0;
        }
        if first && !is_first {
            (w.project.info.start.place, w.project.info.start.spawn) = (w.at.clone(), name.clone());
        }
        if let Some(to) = to
            && self.rename(&what, &name, &to)
        {
            let k = self.world.as_ref().and_then(|w| w.place().spawns.keys().position(|k| *k == to));
            self.sel = k.map_or(Sel::None, Sel::Spawn);
        }
        if let Some(s) = go {
            self.go_to_spot(&s);
        }
        if delete {
            self.delete_mark();
        }
    }

    /// A path, and its point `step` if that's what's selected.
    pub(in crate::app) fn walk_ui(&mut self, ui: &mut egui::Ui, k: usize, step: Option<usize>) {
        let Some((what, name)) = self.named(Sel::Walk(k)) else { return };
        let Some(w) = &self.world else { return };
        let mut points = w.place().paths[&name].clone();
        let was = points.clone();
        let uses = w.project.uses(&w.kinds, &what, &name);
        let floors = self.floors.clone();
        let near = |p: [f32; 3]| floors.as_ref().and_then(|f| f.floor_near(crate::world::plan(p), p[1] as f64));
        let delete = header(ui, Tile::Icon(Icon::Path), "A path to walk", WALK_COLOUR, Name::Fixed(name.clone()), true);
        let (mut to, mut go) = (None, None);
        section(ui, "ins wpath", "Path", Some(points.len().to_string()), true, |ui| {
            field(ui, "Name", None, |ui| to = name_field(ui, ("walk", k), &name, ui.available_width()));
            if let Some(p) = step.and_then(|i| points.get_mut(i)) {
                let floor = near(*p);
                stand(ui, p, floor);
            } else {
                hint(ui, "Drag a point to move it, or the line to move it all. Double-click the line to add a point.");
            }
            ui.horizontal(|ui| {
                if widgets::button(ui, None, "The other way round", None, false).clicked() {
                    points.reverse();
                }
                if widgets::button(ui, None, "On the ground", None, false).on_hover_text("Puts every point on the floor under it").clicked() {
                    points.iter_mut().for_each(|p| p[1] = near(*p).map_or(p[1], |f| f as f32));
                }
            });
        });
        section(ui, "ins wuses", "Walks it", Some(uses.len().to_string()), true, |ui| go = Self::spots(ui, &uses, "Nobody yet: choose it in the settings of who should."));
        if points != was
            && let Some(w) = &mut self.world
        {
            w.place_mut().paths.insert(name.clone(), points);
        }
        if let Some(to) = to
            && self.rename(&what, &name, &to)
        {
            let k = self.world.as_ref().and_then(|w| w.place().paths.keys().position(|k| *k == to));
            self.sel = k.map_or(Sel::None, Sel::Walk);
        }
        if let Some(s) = go {
            self.go_to_spot(&s);
        }
        if delete {
            self.sel = Sel::Walk(k);
            self.delete_mark();
        }
    }
}

/// Where something stands, and how high.
fn stand(ui: &mut egui::Ui, at: &mut [f32; 3], floor: Option<f64>) {
    let mut p = crate::world::plan(*at);
    let mut y = at[1] as f64;
    let was = (p, y);
    field(ui, "Position", None, |ui| {
        ui.add(egui::DragValue::new(&mut p[0]).speed(2.0).prefix("x ").max_decimals(0));
        ui.add(egui::DragValue::new(&mut p[1]).speed(2.0).prefix("y ").max_decimals(0));
    });
    field(ui, "Height", Some("What stands on the ground stays on it when you move it or change the ground. PgUp / PgDn raise and sink it"), |ui| {
        ui.add(egui::DragValue::new(&mut y).speed(1.0).max_decimals(0));
        match floor {
            Some(f) if (f - y).abs() <= ON_FLOOR => drop(ui.label(RichText::new("on the ground").size(11.5).color(FAINT))),
            Some(f) => {
                let what = if y > f { "over the ground" } else { "under it" };
                if ui.button(RichText::new(format!("{:.0} {what}", (y - f).abs())).size(11.5)).on_hover_text("Put it on the ground").clicked() {
                    y = f;
                }
            }
            None => drop(ui.label(RichText::new("no ground here").size(11.5).color(WARN))),
        }
    });
    if (p, y) != was {
        *at = game(p, y);
    }
}

/// What a list calls the room `n`.
fn label_of(all: &[(u8, String)], n: u8) -> String {
    all.iter().find(|r| r.0 == n).map_or_else(|| format!("room {n}"), |r| r.1.clone())
}

/// The number of the room a list calls so.
fn number_of(label: &str) -> Option<u8> {
    label.strip_prefix("room ")?.split(' ').next()?.parse().ok()
}

/// Which of the place's rooms it's in, or between; `found` is what it seems to be by where it stands.
fn in_rooms(ui: &mut egui::Ui, prefab: &str, rooms: &mut Vec<u8>, every: &[(u8, String)], found: &[u8]) {
    const EVERY: &str = "every room";
    let name = |r: u8| label_of(every, r);
    let one = |ui: &mut egui::Ui, id: &str, now: Option<u8>| {
        let all = || std::iter::once(EVERY.to_string()).chain(every.iter().map(|r| r.1.clone())).map(|s| Opt::plain(&s)).collect();
        match pick(ui, id, &now.map_or(EVERY.into(), name), now.is_none(), ui.available_width(), None, all) {
            Some(Picked::One(s)) => Some(number_of(&s)),
            _ => None,
        }
    };
    if joins(prefab) {
        let hole = is_hole(prefab);
        let (first, second) = if hole { ("Above", "Below") } else { ("Behind it", "Before it") };
        for (k, (label, tip)) in [(first, "The room on that side. It's there while Link is in either, and the way through leads from one to the other"), (second, "The room on that side: the one it faces")].into_iter().enumerate() {
            let now = rooms.get(k).or(rooms.first()).copied();
            field(ui, label, Some(if hole { "The room there. Falling through leads from one to the other" } else { tip }), |ui| {
                match one(ui, label, now) {
                    Some(Some(r)) => {
                        let mut both = [rooms.first().copied().unwrap_or(r), rooms.last().copied().unwrap_or(r)];
                        both[k] = r;
                        *rooms = both.to_vec();
                    }
                    Some(None) => rooms.clear(),
                    None => {}
                }
            });
        }
    } else {
        field(ui, "Room", Some("It's there while Link is in this room, or goes out of it"), |ui| match one(ui, "room", rooms.first().copied()) {
            Some(Some(r)) => *rooms = vec![r],
            Some(None) => rooms.clear(),
            None => {}
        });
    }
    if found != &rooms[..] && !rooms.is_empty() {
        let what = match found {
            [a, b] => format!("It stands between {a} and {b}"),
            _ => format!("It stands in {}", found.first().map_or(String::new(), |r| name(*r))),
        };
        if ui.button(RichText::new(what).size(11.5)).on_hover_text("By the walls and floors nearest to it. Click if that's right").clicked() {
            *rooms = found.to_vec();
        }
    }
}

fn face(ui: &mut egui::Ui, f: &mut Facing) {
    field(ui, "Facing", Some("Degrees clockwise from north, as on a map: 90 is east. Drag the dial (15° steps; Shift: 1°), or Q / E"), |ui| {
        let mut yaw = -f.0 as f64;
        let mut d = f.0 as f64;
        if dial(ui, &mut yaw) {
            d = -yaw;
        }
        ui.add(egui::DragValue::new(&mut d).speed(1.0).suffix("°").max_decimals(0));
        let d = (d.rem_euclid(360.0) * 100.0).round() as f32 / 100.0;
        if (d - f.0.rem_euclid(360.0)).abs() > 0.005 {
            *f = Facing(d);
        }
    });
}
