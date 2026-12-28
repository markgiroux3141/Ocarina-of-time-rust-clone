//! The rooms of a place in a world (docs/adr/0113): which is being edited, drawing one, moving and
//! deleting them, and what of the place's belongs to each. Every tool works on one room at a time;
//! the others are there faded, and what's placed in the place is placed in all of it.

use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2};
use kit_project::{Facing, Place, Spawn, Thing};
use overworld::Doc;
use overworld::geom::{P2, point_in_poly};

use super::chrome::{glass, glass_button};
use super::style::{self, ACCENT, FAINT, MUTED, TEXT};
use super::widgets::{self, field, hint, section};
use super::{App, Gesture, PICK, Sel, Tool, edit};
use crate::edit::Shapes;
use crate::world::fronts::{self, Front, Part};
use crate::world::plan;
use crate::world::rooms::{self, Gap, Plot};

/// A room being dragged: everything as it was, and where the drag began.
pub(super) struct Moving {
    doc: Box<Doc>,
    place: Box<Place>,
    /// Its walls then.
    walls: Vec<P2>,
    from: P2,
}

/// How far a door is drawn to the wall between two rooms.
const TO_WALL: f64 = 60.0;

impl App {
    /// Whether the place being edited is drawn in rooms.
    pub(super) fn in_rooms(&self) -> bool {
        self.world.is_some() && self.drawn() && self.doc.has_rooms()
    }

    /// The place's rooms: their numbers, and what they're called. None if it's all one.
    pub(super) fn room_labels(&self) -> Vec<(u8, String)> {
        let named = |n: u8, name: &str| (n, if name.is_empty() { format!("room {n}") } else { format!("room {n} ({name})") });
        if let Some(s) = self.shape().filter(|s| s.count() > 1) {
            return s.rooms().iter().map(|r| named(r.index as u8, "")).collect();
        }
        if !self.in_rooms() {
            return vec![];
        }
        let name = |at: Option<usize>| at.map_or(&self.doc.room_name, |i| &self.doc.rooms[i].name);
        self.doc.room_numbers().into_iter().map(|(n, at)| named(n, name(at))).collect()
    }

    /// The room of the floor under `at`; where there's none, the nearest.
    fn room_at(&self, at: [f32; 3]) -> u8 {
        if let Some(s) = self.shape() {
            return s.room_at(at);
        }
        let (p, z) = (plan(at), at[1] as f64);
        let built = self.floors.as_ref().and_then(|s| s.rooms_under(p, z).first().copied().or_else(|| s.room_near(p, z)));
        built.filter(|r| self.doc.room_at(*r).is_some()).unwrap_or(self.doc.room)
    }

    /// The rooms something is in, by where it stands; a door or a passage is between two, the one
    /// behind it first, and a hole between the one above and the one below. None in a place of one.
    pub(super) fn rooms_here(&self, prefab: &str, at: [f32; 3], facing: Facing) -> Vec<u8> {
        let shape = self.shape().filter(|s| s.count() > 1);
        if shape.is_none() && !self.in_rooms() {
            return vec![];
        }
        if !rooms::joins(prefab) {
            return vec![self.room_at(at)];
        }
        if rooms::is_hole(prefab) {
            let (above, under) = match shape {
                Some(s) => (s.room_near(at), s.rooms_under(at)),
                None => (self.room_at(at), self.floors.as_ref().map_or(vec![], |s| s.rooms_under(plan(at), at[1] as f64))),
            };
            return vec![above, under.into_iter().find(|r| *r != above).unwrap_or(above)];
        }
        if shape.is_none() {
            // in the wall between two, or a door in the middle of one
            let g = rooms::gap_near(&self.plots, plan(at), 30.0, facing.0 as f64);
            return g.map_or_else(|| vec![self.room_at(at); 2], |g| g.rooms.to_vec());
        }
        let (s, c) = facing.0.to_radians().sin_cos();
        // (The game's z is the plan's y the other way round.)
        let by = |d: f32| self.room_at([at[0] + s * d, at[1] + 20.0, at[2] - c * d]);
        // A passage may be in the middle of a corridor that's all of one of them.
        let two = [60.0, 120.0, 200.0, 300.0, 450.0, 600.0].map(|d| vec![by(-d), by(d)]);
        two.iter().find(|r| r[0] != r[1]).unwrap_or(&two[0]).clone()
    }

    /// The rooms from above, as the document has them.
    pub(super) fn plots_of(doc: &Doc) -> Vec<Plot> {
        if !doc.has_rooms() {
            return vec![];
        }
        let plot = |(room, at): (u8, Option<usize>)| {
            let mut d = doc.room_doc(at);
            let low = d.stack().first().map_or(d.outline.z, |s| s.z);
            let high = match &d.outline.ceiling {
                Some(overworld::doc::Ceiling::Closed(c)) if d.storeys.is_empty() => d.outline.z + c.height + c.rise,
                _ => f64::INFINITY,
            };
            (d.regions, d.paths, d.lines, d.props, d.storeys) = Default::default();
            let walls: Vec<P2> = Shapes::new(&d).loops.first().map_or(vec![], |l| l.iter().map(|q| q.0).collect());
            Plot { room, heights: (low, high), walls: rooms::straight(&walls) }
        };
        doc.room_numbers().into_iter().map(plot).collect()
    }

    // ---- which one -----------------------------------------------------------------------------

    /// Edits the room `n`: it goes into the document's own fields, where every tool works on it. Not an
    /// edit, and no step to undo.
    pub(super) fn go_to_room(&mut self, n: u8) {
        if n == self.doc.room || self.doc.room_at(n).is_none() {
            return;
        }
        self.commit();
        self.doc.to_front(n);
        self.commit();
        if !matches!(self.sel, Sel::Thing(_) | Sel::Spawn(_) | Sel::Walk(_) | Sel::Step(..)) {
            self.sel = Sel::None;
        }
        self.multi.clear();
        self.edge_multi.clear();
        self.drawing.clear();
        self.status = format!("editing {}", self.doc.room_label(None));
        self.refresh_shapes();
        // where it can be seen
        if let Some(r) = self.plot(n).map(|p| self.on_screen(&p.walls)).filter(|r| !self.view.rect.contains(r.center())) {
            let c = self.view.to_world(r.center());
            self.view.center = c;
        }
    }

    fn plot(&self, n: u8) -> Option<&Plot> {
        self.plots.iter().find(|p| p.room == n)
    }

    /// The room at `w` in the plan that isn't the one being edited.
    pub(super) fn other_room_at(&self, w: P2) -> Option<u8> {
        self.plots.iter().filter(|p| p.room != self.doc.room).find(|p| point_in_poly(w, &p.walls)).map(|p| p.room)
    }

    // ---- making and unmaking -------------------------------------------------------------------

    /// A corner of a new room at `w`, in line with the rooms there are.
    pub(super) fn room_corner(&self, w: P2, alt: bool) -> P2 {
        if alt { w.map(f64::round) } else { rooms::line_up(&self.walls(), w, self.catch()) }
    }

    /// How near something has to be to be lined up with.
    fn catch(&self) -> f64 {
        (PICK * 1.5 / self.view.scale).clamp(12.0, 60.0)
    }

    /// Every room's walls: of a place that's all one yet, its own.
    fn walls(&self) -> Vec<Plot> {
        if !self.plots.is_empty() {
            return self.plots.iter().map(|p| Plot { walls: p.walls.clone(), ..*p }).collect();
        }
        vec![Plot { room: self.doc.room, heights: (0.0, 0.0), walls: self.shapes.loops.first().map_or(vec![], |l| l.iter().map(|q| q.0).collect()) }]
    }

    pub(super) fn finish_room(&mut self, mut pts: Vec<P2>) {
        pts.dedup();
        if pts.len() > 1 && pts.first() == pts.last() {
            pts.pop();
        }
        let area = overworld::geom::signed_area(&pts).abs();
        if pts.len() < 3 || area < 10_000.0 {
            self.status = "drag out a room, or click its corners: it has to be at least 100 across".into();
            return;
        }
        self.commit();
        let first = !self.doc.has_rooms();
        let Some(i) = edit::add_room(&mut self.doc, &pts) else {
            self.status = format!("a place can't have more than {} rooms", overworld::doc::MAX_ROOMS);
            return;
        };
        let (new, own) = (self.doc.rooms[i].room, self.doc.room);
        if let Some(w) = self.world.as_mut().filter(|_| first) {
            // until now everything was in all there was
            w.place_mut().things.iter_mut().filter(|t| t.rooms.is_empty()).for_each(|t| t.rooms = vec![own]);
        }
        self.commit();
        self.go_to_room(new);
        self.tool = Tool::Select;
        self.sel = Sel::Loop(0);
        self.status = format!("{} added. Put a door or a passage (Things, C) in the wall between two rooms: it makes its own opening", self.doc.room_label(None));
    }

    /// Deletes the room being edited, with what's in it.
    pub(super) fn delete_room(&mut self) {
        self.commit();
        let label = self.doc.room_label(None);
        let Some(gone) = edit::delete_room(&mut self.doc) else {
            self.status = "it's the place's only room".into();
            return;
        };
        self.sel = Sel::None;
        self.refresh_shapes();
        let (left, z) = (self.doc.room, self.doc.outline.z);
        let middle = self.plot(left).map_or([0.0; 2], |p| edit::middle(&p.walls));
        let Some(w) = &mut self.world else { return };
        let place = w.place_mut();
        let were = place.things.len();
        place.things.retain(|t| !t.rooms.contains(&gone));
        let things = were - place.things.len();
        if place.spawns.values().all(|s| s.room == gone) {
            // Link has to start somewhere
            if let Some(s) = place.spawns.get_mut(kit_project::DEFAULT_SPAWN) {
                (s.room, s.at) = (left, crate::world::game(middle, z));
            }
        }
        place.spawns.retain(|_, s| s.room != gone);
        self.commit();
        self.status = format!("{label} deleted{}", if things > 0 { format!(", with the {things} things in it") } else { String::new() });
    }

    // ---- moving --------------------------------------------------------------------------------

    pub(super) fn start_moving_room(&mut self, from: P2) -> Option<Gesture> {
        let (place, walls) = (self.world.as_ref()?.place().clone(), self.plot(self.doc.room)?.walls.clone());
        Some(Gesture::Room(Moving { doc: Box::new(self.doc.clone()), place: Box::new(place), walls, from }))
    }

    /// The room being dragged, with what's in it, now that the pointer's at `w`: in line with the
    /// others (`alt`: to any spot). The doors in its walls stay where there's still a wall across.
    pub(super) fn move_room(&mut self, m: &Moving, w: P2, alt: bool) {
        let mut d = [w[0] - m.from[0], w[1] - m.from[1]].map(|v| if alt { v.round() } else { (v / 10.0).round() * 10.0 });
        let n = m.doc.room;
        if !alt {
            let others: Vec<Plot> = self.walls().into_iter().filter(|p| p.room != n).collect();
            for k in 0..2 {
                let to = [w[0] - m.from[0], w[1] - m.from[1]];
                let fits = m.walls.iter().filter_map(|q| {
                    let at = [q[0] + to[0], q[1] + to[1]];
                    Some(rooms::in_line(&others, at, self.catch())[k]? - q[k])
                });
                if let Some(fit) = fits.min_by(|a, b| (a - to[k]).abs().total_cmp(&(b - to[k]).abs())) {
                    d[k] = fit;
                }
            }
        }
        self.doc = (*m.doc).clone();
        edit::move_room(&mut self.doc, [d[0], d[1], 0.0]);
        self.refresh_shapes();
        let mut place = (*m.place).clone();
        let by = |at: &mut [f32; 3]| (at[0], at[2]) = (at[0] + d[0] as f32, at[2] - d[1] as f32);
        for t in &mut place.things {
            match rooms::between(t) {
                Some(two) if two.contains(&n) => {
                    let mut on = t.clone();
                    by(&mut on.at);
                    let there = [t.at, on.at].into_iter().find_map(|at| rooms::gap_near(&self.plots, plan(at), 150.0, t.facing.0 as f64).filter(|g| g.rooms.iter().all(|r| two.contains(r))));
                    if let Some(g) = there {
                        stand_in(t, &g);
                    }
                }
                Some(_) => {}
                None if !t.rooms.is_empty() && t.rooms.iter().all(|r| *r == n) => by(&mut t.at),
                None => {}
            }
        }
        place.spawns.values_mut().filter(|s| s.room == n).for_each(|s| by(&mut s.at));
        for points in place.paths.values_mut().filter(|p| p.iter().all(|q| point_in_poly(plan(*q), &m.walls))) {
            points.iter_mut().for_each(by);
        }
        if let Some(w) = &mut self.world {
            *w.place_mut() = place;
        }
        self.status = format!("moving {} by {:.0}, {:.0}", self.doc.room_label(None), d[0], d[1]);
    }

    // ---- doors ---------------------------------------------------------------------------------

    /// Where a door put down at `p` goes, facing about `prefer`: in the wall between two rooms, if it's
    /// near one.
    pub(super) fn gap_for(&self, prefab: &str, p: P2, prefer: f32) -> Option<Gap> {
        if !self.in_rooms() || !rooms::joins(prefab) || rooms::is_hole(prefab) {
            return None;
        }
        rooms::gap_near(&self.plots, p, TO_WALL.max(PICK * 1.5 / self.view.scale), prefer as f64)
    }

    /// The doorways of the houses here, as they were last built.
    pub(super) fn fronts(&self) -> Vec<Front> {
        self.level.as_ref().zip(self.kit.as_ref()).map_or(vec![], |(l, k)| fronts::fronts(k, &l.props))
    }

    /// The house's doorway that `part` goes in if it's put down at `p`.
    pub(super) fn front_for(&self, part: Option<Part>, p: P2) -> Option<Front> {
        // a start may well be just near a door: it has to be meant
        let reach = if part? == Part::Start { 40.0 } else { TO_WALL };
        fronts::near(&self.fronts(), p, reach.max(PICK * 1.5 / self.view.scale), part?).cloned()
    }

    /// The doorway of the house that's the prop `i`, in a world, and whether there's a way through it.
    pub(super) fn front_of(&self, i: usize) -> Option<(Front, bool)> {
        let place = self.world.as_ref()?.place();
        let f = self.fronts().into_iter().find(|f| f.prop == i)?;
        let its = |t: &Thing| Part::of(&t.prefab).is_some_and(|part| fronts::filled_by(std::slice::from_ref(&f), t.at, part).is_some());
        let taken = place.things.iter().any(its);
        Some((f, taken))
    }

    /// Puts a way through a house's doorway: a door if the original had one there, else a box that
    /// leads away; and a start before it, of the same name.
    pub(super) fn furnish(&mut self, f: &Front) {
        let prefab = if f.door { "doors/field" } else { "exits/box" };
        let (at, facing) = f.stands(Part::Start);
        let room = self.rooms_here("", at, facing).first().copied().unwrap_or(0);
        let Some(w) = &mut self.world else { return };
        let id = w.project.new_thing_id(&w.at, prefab);
        let mut t = Thing { id: id.clone(), prefab: prefab.into(), at, facing, when: None, rooms: vec![], settings: Default::default() };
        self.fill_front(&mut t, f);
        let Some(p) = self.world.as_mut().map(|w| w.place_mut()) else { return };
        p.things.push(t);
        let out = kit_project::names::free_id(&id, |s| p.spawns.contains_key(s));
        p.spawns.insert(out.clone(), Spawn { at, facing, walks_in: true, room });
        self.sel = Sel::Thing(p.things.len() - 1);
        self.status = format!("{id} placed: say where it leads. The way back leads to {out} here");
    }

    /// Whether `t` is in a house's doorway.
    pub(super) fn in_front(&self, t: &Thing) -> bool {
        Part::of(&t.prefab).is_some_and(|part| fronts::filled_by(&self.fronts(), t.at, part).is_some())
    }

    /// Puts a door or a way out in a house's doorway, which it fills.
    pub(super) fn fill_front(&self, t: &mut Thing, f: &Front) {
        let Some(part) = Part::of(&t.prefab) else { return };
        (t.at, t.facing) = f.stands(part);
        t.rooms = self.rooms_here(&t.prefab, t.at, t.facing);
        if part == Part::Exit {
            t.settings.insert("size".into(), f.filled().to_vec().into());
        }
    }

    /// What's in the houses' doorways goes along with them: `was` is where they were.
    pub(super) fn follow_houses(&mut self, was: &[Front], now: &[Front]) {
        if was.is_empty() || was == now {
            return;
        }
        let Some(w) = &mut self.world else { return };
        let at = w.at.clone();
        fronts::follow(w.place_mut(), was, now);
        self.committed.change_place(&at, |p| fronts::follow(p, was, now));
    }

    /// Puts a door in the wall between two rooms, on the higher of their floors.
    pub(super) fn fit_in(&self, t: &mut Thing, g: &Gap) {
        stand_in(t, g);
        // (its height is the old spot's: any floor of theirs will do to begin with)
        if let Some(y) = self.floors.as_ref().and_then(|s| rooms::sill(t, s)) {
            t.at[1] = (y * 100.0).round() as f32 / 100.0;
        }
    }

    // ---- in the plan ---------------------------------------------------------------------------

    fn on_screen(&self, walls: &[P2]) -> Rect {
        Rect::from_points(&walls.iter().map(|q| self.view.to_screen(*q)).collect::<Vec<_>>())
    }

    /// Where a room's name is, over its walls: to go there, and to drag it by.
    fn tag(&self, p: &Plot, painter: &egui::Painter) -> (Rect, Arc<egui::Galley>) {
        let r = self.on_screen(&p.walls);
        let name = self.doc.room_label(self.doc.room_at(p.room).flatten());
        let on = p.room == self.doc.room;
        let g = painter.layout_no_wrap(name, FontId::proportional(12.0), if on { ACCENT } else { MUTED });
        (Rect::from_center_size(Pos2::new(r.center().x, r.top() - 14.0), g.size() + Vec2::new(14.0, 6.0)), g)
    }

    /// The room whose name is at `s` on the screen.
    pub(super) fn tag_at(&self, s: Pos2, painter: &egui::Painter) -> Option<u8> {
        self.plots.iter().find(|p| self.tag(p, painter).0.contains(s)).map(|p| p.room)
    }

    pub(super) fn paint_tags(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        for p in &self.plots {
            let (r, g) = self.tag(p, painter);
            let on = p.room == self.doc.room;
            let over = hover.is_some_and(|h| r.contains(h));
            let line = if on || over { ACCENT } else { style::LINE2 };
            painter.rect(r, 6.0, Color32::from_rgba_unmultiplied(18, 23, 21, 225), Stroke::new(1.0, line), StrokeKind::Inside);
            painter.galley(r.center() - g.size() / 2.0, g, TEXT);
        }
    }

    /// The other rooms, darker than the one being edited, which is drawn over them.
    pub(super) fn paint_others(&self, painter: &egui::Painter, ids: &[Option<egui::TextureId>]) {
        if self.plots.len() < 2 {
            return;
        }
        if let Some(s) = &self.others {
            s.paint(painter, &self.view, self.shading, &|m| ids.get(m).copied().flatten());
            painter.rect_filled(self.view.rect, 0.0, style::soft(style::VIEW_BG, 0.62));
        }
        for p in self.plots.iter().filter(|p| p.room != self.doc.room && p.walls.len() > 2) {
            let pts: Vec<Pos2> = p.walls.iter().map(|q| self.view.to_screen(*q)).collect();
            painter.add(egui::Shape::closed_line(pts, Stroke::new(1.4, Color32::from_white_alpha(110))));
        }
    }

    /// The new room's walls as they're dragged out, with how big it is.
    pub(super) fn paint_new_room(&self, painter: &egui::Painter) {
        let pts: Vec<Pos2> = self.drawing.iter().map(|q| self.view.to_screen(*q)).collect();
        painter.add(egui::Shape::closed_line(pts.clone(), Stroke::new(2.0, ACCENT)));
        if let [a, _, b, _] = self.drawing[..] {
            let r = Rect::from_points(&pts);
            painter.text(r.center(), Align2::CENTER_CENTER, format!("{:.0} × {:.0}", (a[0] - b[0]).abs(), (a[1] - b[1]).abs()), FontId::proportional(13.0), TEXT);
        }
    }

    // ---- the panels ----------------------------------------------------------------------------

    /// The rooms down the plan's left side: click one to edit it, right-click for its name and height.
    /// Returns how wide it is.
    pub(super) fn room_bar(&mut self, ui: &mut egui::Ui, at: Pos2) -> f32 {
        if self.world.is_none() {
            return 0.0;
        }
        let r = egui::Area::new(Id::new(("overlay", "rooms"))).pivot(Align2::LEFT_TOP).fixed_pos(at).order(egui::Order::Middle).show(ui.ctx(), |ui| {
            glass().show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let numbers = if self.doc.has_rooms() { self.doc.room_numbers() } else { vec![] };
                egui::ScrollArea::vertical().id_salt("rooms").max_height((self.view.rect.height() - 160.0).max(120.0)).show(ui, |ui| {
                    for (n, at) in numbers {
                        let name = self.doc.room_label(at);
                        let r = glass_button(ui, &name, at.is_none(), true);
                        if at.is_none() {
                            r.on_hover_text(format!("Editing {name}: conditions call it room_{n}. Right-click: its name and height, or delete it")).context_menu(|ui| self.room_menu(ui));
                        } else if r.on_hover_text(format!("Edit {name}. In the plan: click its name, or double-click in it")).clicked() {
                            self.go_to_room(n);
                        }
                    }
                });
                let tip = "Another room for this place, beside this one: drag it out in the plan. Link is in one room at a time, and what's in the others isn't there";
                if glass_button(ui, "+ Room", self.tool == Tool::Room, true).on_hover_text(tip).clicked() {
                    self.set_tool(Tool::Room);
                }
            });
        });
        r.response.rect.width() + 4.0
    }

    fn room_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(230.0);
        field(ui, "Name", Some("Yours to know it by. Conditions and scripts call it by its number"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.doc.room_name).hint_text(RichText::new(format!("room {}", self.doc.room)).color(FAINT)).desired_width(120.0));
        });
        let was = self.doc.outline.z;
        let mut z = was;
        field(ui, "Floor", Some("Its floor's height: moving it moves everything in the room"), |ui| {
            ui.add(egui::DragValue::new(&mut z).speed(5.0));
        });
        if z != was {
            edit::move_room(&mut self.doc, [0.0, 0.0, z - was]);
        }
        let carved = self.doc.carved.is_some();
        let tip = if carved { "It's carved: with the Carve tool, in 3D" } else { "In the panel on the right" };
        if widgets::button(ui, None, "Its walls and ceiling", None, false).on_hover_text(tip).clicked() {
            if carved {
                self.set_tool(Tool::Carve);
            } else {
                self.click_select(Sel::Loop(0), false);
            }
            ui.close();
        }
        ui.separator();
        if widgets::button(ui, None, "Delete this room", None, true).on_hover_text("With everything in it, and the doors that led there (Ctrl+Z brings it back)").clicked() {
            self.delete_room();
            ui.close();
        }
    }

    pub(super) fn room_palette(&mut self, ui: &mut egui::Ui) {
        section(ui, "pal room", "A new room", None, true, |ui| {
            hint(ui, "Drag from corner to corner, or click its corners one after another and the first again. It lines up with the rooms there are, a doorway's depth away from them; Alt: anywhere.");
            hint(ui, "It has walls and a ceiling as high as the room you came from: change them once it's there. Doors and passages (Things) go in the walls between two rooms and make their own openings.");
        });
    }
}

/// Puts a door where `g` says, facing the way it does.
fn stand_in(t: &mut Thing, g: &Gap) {
    let y = t.at[1];
    t.at = crate::world::game(g.at, y as f64);
    t.facing = Facing(g.facing as f32);
    t.rooms = g.rooms.to_vec();
}
