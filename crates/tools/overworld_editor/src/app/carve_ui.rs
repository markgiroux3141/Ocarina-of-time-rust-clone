//! The Carve tool (docs/adr/0114): a room's faces pushed, moved, cut and painted in the 3D view. A room
//! is drawn until it's carved; from then on it's its faces (`overworld::carve`), and the drawing tools
//! leave it alone. Whatever can't be done says why beside the pointer, and changes nothing.

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Stroke, Vec2};
use overworld::carve::{Carved, Look, Looks, along, axes, dot3, sub};
use overworld::geom::P3;

use super::icons::Icon;
use super::style::{self, ACCENT, BAD, MUTED, TEXT};
use super::widgets::{self, hint, section};
use super::{App, Layout, Sel, Tool, inspector};
use crate::view3d::Camera;

/// How near the pointer has to be to an edge or a corner to take it, in pixels.
const NEAR: f32 = 11.0;
/// What things are lined up to, and with Shift.
const GRID: f64 = 10.0;
const FINE: f64 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Mode {
    #[default]
    Push,
    Move,
    Panel,
    Cut,
}

#[derive(Default)]
pub(super) struct Carving {
    pub mode: Mode,
    /// The faces picked, by number.
    pub faces: Vec<usize>,
    /// A cut goes upright rather than level.
    pub upright: bool,
    /// A cut goes through everything it meets, all round the room.
    pub round: bool,
    /// The corners of a panel that's being clicked out, and its face.
    points: Vec<P3>,
    on: usize,
    grab: Option<Grab>,
    /// Why what's being done can't be.
    note: Option<String>,
    /// How far the buttons push, and how high they raise a middle.
    pub by: f64,
    pub peak: f64,
    /// The theme whose materials are shown, if not the place's own.
    from: Option<String>,
    /// The theme whose colours they're in, if not their own.
    colours: String,
}

impl Carving {
    pub fn new() -> Carving {
        Carving { by: 50.0, peak: 50.0, ..Default::default() }
    }
}

/// What's being dragged, and the room as it was.
struct Grab {
    was: Carved,
    what: What,
    /// Where it was taken hold of.
    at: P3,
}

enum What {
    /// Faces, along the way the one that was grabbed looks.
    Faces(Vec<usize>, P3),
    Corners(Vec<usize>),
    /// Over the face: a panel from corner to corner, or a cut from edge to edge.
    Over(usize, Option<P3>),
}

/// The 3D view as it stands: what's under a spot on the screen, and where a point is on it.
pub(super) struct Eye<'a> {
    pub cam: &'a Camera,
    pub rect: Rect,
}

impl Eye<'_> {
    pub fn ray(&self, p: Pos2) -> (P3, P3) {
        let r = self.rect;
        let ndc = [(p.x - r.left()) / r.width() * 2.0 - 1.0, 1.0 - (p.y - r.top()) / r.height() * 2.0];
        let (o, d) = self.cam.ray(r.width() / r.height(), ndc);
        (o.to_array().map(f64::from), d.to_array().map(f64::from))
    }

    pub fn see(&self, p: P3) -> Option<Pos2> {
        self.cam.project(self.rect, glam::Vec3::from(p.map(|x| x as f32)))
    }

    /// How far along `n` from `at` the pointer is: where its ray passes nearest that line.
    fn along(&self, at: P3, n: P3, p: Pos2) -> Option<f64> {
        let (o, d) = self.ray(p);
        let (k, w) = (dot3(n, d), sub(at, o));
        // (looked at end on, there's no telling)
        (k.abs() < 0.995).then(|| (k * dot3(d, w) - dot3(n, w)) / (1.0 - k * k))
    }

    /// Where the pointer is on the plane through `at` that looks along `n`.
    fn on_plane(&self, at: P3, n: P3, p: Pos2) -> Option<P3> {
        let (o, d) = self.ray(p);
        let k = dot3(n, d);
        let t = dot3(sub(at, o), n) / k;
        (k.abs() > 0.02 && t > 0.0).then(|| along(o, d, t))
    }
}

/// `v` on the grid, or on one of `lines` if that's as near.
fn catch(v: f64, step: f64, lines: impl Iterator<Item = f64>) -> f64 {
    let near = lines.filter(|l| (l - v).abs() < step * 0.7).min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()));
    near.unwrap_or((v / step).round() * step)
}

/// `p` on face `f` of `c`, in line with the face's own corners or the grid.
fn catch_on(c: &Carved, f: usize, p: P3, step: f64) -> P3 {
    let (r, u) = axes(c.normal(f));
    let mut q = p;
    for a in [r, u] {
        let v = dot3(p, a);
        let to = catch(v, step, c.faces[f].edges().map(|e| dot3(c.corners[e[0]], a)));
        q = along(q, a, to - v);
    }
    q
}

/// The panel between two corners of it on face `f`.
fn panel(c: &Carved, f: usize, a: P3, b: P3) -> [P3; 4] {
    let (r, _) = axes(c.normal(f));
    let w = dot3(sub(b, a), r);
    let p = along(a, r, w);
    [a, p, b, along(b, r, -w)]
}

/// The point of face `f`'s edges nearest `p`.
fn to_edge(c: &Carved, f: usize, p: P3) -> P3 {
    let nearest = c.faces[f].edges().map(|e| {
        let (a, d) = (c.corners[e[0]], sub(c.corners[e[1]], c.corners[e[0]]));
        along(a, d, (dot3(sub(p, a), d) / dot3(d, d).max(1e-9)).clamp(0.0, 1.0))
    });
    nearest.min_by(|a, b| dot3(sub(*a, p), sub(*a, p)).total_cmp(&dot3(sub(*b, p), sub(*b, p)))).unwrap_or(p)
}

fn far(a: P3, b: P3) -> f64 {
    dot3(sub(a, b), sub(a, b)).sqrt()
}

impl App {
    /// Whether the room being edited is still drawn: its plan is its shape, and not its faces.
    pub(super) fn planned(&self) -> bool {
        self.drawn() && self.doc.carved.is_none()
    }

    pub(super) fn carving(&self) -> bool {
        self.tool == Tool::Carve && self.drawn() && self.doc.carved.is_some()
    }

    pub(super) fn carve_this_room(&mut self) {
        self.commit();
        self.sync_theme();
        match overworld::build::carve(&self.doc, &self.theme) {
            Ok(d) => {
                let n = d.carved.as_ref().map_or(0, |c| c.faces.len());
                self.doc = d;
                (self.sel, self.carve.faces) = (Sel::None, vec![]);
                self.commit();
                self.status = format!("carved: it's {n} faces now. Ctrl+Z makes it drawn again");
                if self.layout == Layout::Plan && self.v3.is_some() {
                    self.layout = Layout::Split;
                }
            }
            Err(e) => self.status = e,
        }
    }

    /// Does something to the room's faces, or says why it can't. `what` returns the faces to have
    /// picked afterwards.
    pub(super) fn carve_do(&mut self, what: impl FnOnce(&mut Carved, &Looks) -> Result<Vec<usize>, String>) -> bool {
        let looks = Looks::of(&self.theme);
        let Some(c) = &self.doc.carved else { return false };
        let mut c = c.clone();
        match what(&mut c, &looks) {
            Ok(faces) => {
                self.doc.carved = Some(c);
                self.doc.follow_carved();
                self.carve.faces = faces;
                self.carve.note = None;
                // (not what was said of the last thing tried)
                self.status.clear();
                true
            }
            Err(e) => {
                self.status = e.clone();
                self.carve.note = Some(e);
                false
            }
        }
    }

    /// The numbers of faces that aren't there any more are forgotten: after an undo, or in another room.
    pub(super) fn fix_carving(&mut self) {
        let n = self.doc.carved.as_ref().map_or(0, |c| c.faces.len());
        self.carve.faces.retain(|f| *f < n);
        if self.carve.on >= n || self.tool != Tool::Carve {
            self.carve.points.clear();
        }
        if self.tool != Tool::Carve {
            self.carve.grab = None;
            self.carve.note = None;
        }
    }

    pub(super) fn push_picked(&mut self, by: f64, on: bool) {
        let fs = self.carve.faces.clone();
        self.carve_do(|c, l| if on { c.push_on(&fs, by, l) } else { c.push(&fs, by, l) });
    }

    /// The keys of the tool. True if there's nothing for the others to do.
    pub(super) fn carve_keys(&mut self, ctx: &egui::Context) -> bool {
        let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
        for (k, m) in [(Key::Num1, Mode::Push), (Key::Num2, Mode::Move), (Key::Num3, Mode::Panel), (Key::Num4, Mode::Cut)] {
            if pressed(k) {
                self.carve.mode = m;
                self.carve.points.clear();
            }
        }
        let step = if ctx.input(|i| i.modifiers.shift) { FINE } else { GRID };
        for (k, by) in [(Key::PageUp, step), (Key::PageDown, -step)] {
            if pressed(k) && !self.carve.faces.is_empty() {
                self.push_picked(by, false);
            }
        }
        if pressed(Key::Enter) && !self.carve.points.is_empty() {
            self.close_panel();
        }
        if pressed(Key::Backspace) {
            self.carve.points.pop();
        }
        if pressed(Key::Escape) {
            if !self.carve.points.is_empty() {
                self.carve.points.clear();
            } else if !self.carve.faces.is_empty() {
                self.carve.faces.clear();
            } else {
                return false;
            }
            return true;
        }
        [Key::PageUp, Key::PageDown, Key::Enter, Key::Backspace, Key::Delete].into_iter().any(pressed)
    }

    fn close_panel(&mut self) {
        let (f, line) = (self.carve.on, std::mem::take(&mut self.carve.points));
        self.new_panel(f, &line);
    }

    /// Draws a panel, and has it ready to be pushed.
    pub(super) fn new_panel(&mut self, f: usize, line: &[P3]) {
        if self.carve_do(|c, _| c.draw(f, line, true).map(|all| all.last().copied().into_iter().collect())) {
            self.carve.mode = Mode::Push;
            self.status = "a panel: drag it out into the room, or back into the wall".into();
        }
    }

    // ---- in the 3D view ------------------------------------------------------------------------

    fn face_under(&self, eye: &Eye, p: Pos2) -> Option<(usize, P3)> {
        let (o, d) = eye.ray(p);
        self.doc.carved.as_ref()?.hit(o, d, false).map(|(f, t)| (f, along(o, d, t)))
    }

    /// The corner by the pointer, or the edge, of the face under it.
    fn corners_under(&self, eye: &Eye, p: Pos2) -> Option<Vec<usize>> {
        let c = self.doc.carved.as_ref()?;
        let (f, _) = self.face_under(eye, p)?;
        let at = |k: usize| eye.see(c.corners[k]);
        let corner = c.faces[f].edges().filter_map(|e| Some((at(e[0])?.distance(p), e[0]))).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, k)) = corner.filter(|x| x.0 < NEAR) {
            return Some(vec![k]);
        }
        let edge = c.faces[f].edges().filter_map(|e| {
            let (a, b) = (at(e[0])?, at(e[1])?);
            let t = ((p - a).dot(b - a) / (b - a).length_sq().max(1e-6)).clamp(0.0, 1.0);
            Some((a.lerp(b, t).distance(p), e))
        });
        edge.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 < NEAR).map(|(_, e)| e.to_vec())
    }

    /// The primary button goes down at `p` to drag. False if there's nothing there: the view turns then.
    pub(super) fn carve_grab(&mut self, eye: &Eye, p: Pos2, step: f64) -> bool {
        let (Some((f, at)), Some(was)) = (self.face_under(eye, p), self.doc.carved.clone()) else { return false };
        let (what, at) = match self.carve.mode {
            Mode::Push => {
                if !self.carve.faces.contains(&f) {
                    self.carve.faces = was.whole(f, &Looks::of(&self.theme));
                }
                (What::Faces(self.carve.faces.clone(), was.normal(f)), at)
            }
            Mode::Move => {
                let Some(k) = self.corners_under(eye, p) else { return false };
                // by the end that's nearer
                let end = k.iter().map(|&k| was.corners[k]).min_by(|a, b| far(*a, at).total_cmp(&far(*b, at))).unwrap();
                (What::Corners(k), end)
            }
            Mode::Panel => (What::Over(f, None), catch_on(&was, f, at, step)),
            Mode::Cut => (What::Over(f, None), to_edge(&was, f, at)),
        };
        self.carve.points.clear();
        self.carve.note = None;
        self.carve.grab = Some(Grab { was, what, at });
        true
    }

    /// The pointer's at `p` now. `more` is Ctrl: a push has sides of its own, a corner goes up and down.
    pub(super) fn carve_drag(&mut self, eye: &Eye, p: Pos2, step: f64, more: bool) {
        let Some(mut g) = self.carve.grab.take() else { return };
        let looks = Looks::of(&self.theme);
        let mut c = g.was.clone();
        let done = match &mut g.what {
            What::Faces(fs, n) => {
                let Some(by) = eye.along(g.at, *n, p) else {
                    self.carve.note = Some("turn the view to see it from the side".into());
                    self.carve.grab = Some(g);
                    return;
                };
                let by = (by / step).round() * step;
                self.status = format!("pushed {by:.0}");
                match by {
                    0.0 => Ok(fs.clone()),
                    _ if more => c.push_on(fs, by, &looks),
                    _ => c.push(fs, by, &looks),
                }
            }
            What::Corners(ks) => {
                let up = [0.0, 0.0, 1.0];
                // onto a corner that's there, if the pointer's on one
                let on = g.was.corners.iter().enumerate().filter(|(k, _)| !ks.contains(k)).filter_map(|(_, &q)| Some((eye.see(q)?.distance(p), q)));
                let on = on.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 < NEAR).map(|x| sub(x.1, g.at));
                let by = on.or_else(|| {
                    let round = |v: f64| (v / step).round() * step;
                    if more { Some([0.0, 0.0, round(eye.along(g.at, up, p)?)]) } else { Some(sub(eye.on_plane(g.at, up, p)?, g.at).map(round)) }
                });
                let by = by.unwrap_or([0.0; 3]);
                self.status = format!("moved {:.0}, {:.0}, up {:.0}", by[0], by[1], by[2]);
                if by == [0.0; 3] { Ok(vec![]) } else { c.drag(ks, by).map(|_| vec![]) }
            }
            What::Over(f, to) => {
                let q = eye.on_plane(g.at, g.was.normal(*f), p);
                *to = q.map(|q| if self.carve.mode == Mode::Panel { catch_on(&g.was, *f, q, step) } else { to_edge(&g.was, *f, q) });
                self.carve.grab = Some(g);
                return;
            }
        };
        match done {
            Ok(faces) => {
                self.carve.faces = faces;
                self.carve.note = None;
                self.doc.carved = Some(c);
                self.doc.follow_carved();
            }
            // it stays where it last could be
            Err(e) => self.carve.note = Some(e),
        }
        self.carve.grab = Some(g);
    }

    pub(super) fn carve_drop(&mut self) {
        let Some(g) = self.carve.grab.take() else { return };
        self.carve.note = None;
        if let What::Over(f, Some(to)) = g.what
            && far(to, g.at) > 1.0
        {
            match self.carve.mode {
                Mode::Panel => self.new_panel(f, &panel(&g.was, f, g.at, to)),
                _ => {
                    self.carve_do(|c, _| c.draw(f, &[g.at, to], false).map(|_| vec![]));
                }
            }
        }
    }

    pub(super) fn carve_click(&mut self, eye: &Eye, p: Pos2, step: f64, shift: bool) {
        self.carve.note = None;
        let under = self.face_under(eye, p);
        match (self.carve.mode, under) {
            (Mode::Push | Mode::Move, None) => self.carve.faces.clear(),
            (Mode::Push | Mode::Move, Some((f, _))) => {
                // a wall comes with its foot and its trim; clicked again, it's that face alone
                let Some(c) = &self.doc.carved else { return };
                let whole = c.whole(f, &Looks::of(&self.theme));
                let picked = &mut self.carve.faces;
                match (shift, picked.contains(&f)) {
                    (true, true) => picked.retain(|x| !whole.contains(x)),
                    (true, false) => picked.extend(whole),
                    (false, true) if picked.len() > 1 && picked.len() == whole.len() && whole.iter().all(|x| picked.contains(x)) => *picked = vec![f],
                    _ => *picked = whole,
                }
            }
            (Mode::Panel, Some((f, at))) => {
                let Some(c) = &self.doc.carved else { return };
                if self.carve.points.is_empty() {
                    self.carve.on = f;
                }
                let f = self.carve.on;
                let Some(q) = (if self.carve.points.is_empty() { Some(at) } else { eye.on_plane(self.carve.points[0], c.normal(f), p) }) else { return };
                let first = self.carve.points.first().and_then(|q| eye.see(*q));
                if self.carve.points.len() > 2 && first.is_some_and(|q| q.distance(p) < NEAR) {
                    self.close_panel();
                    return;
                }
                self.carve.points.push(catch_on(c, f, q, step));
            }
            (Mode::Cut, Some((f, at))) => {
                let Some(c) = &self.doc.carved else { return };
                let (at, n) = self.cut_at(c, f, at, step);
                let fs = self.cut_faces(c, f);
                self.carve_do(|c, _| c.slice_all(&fs, at, n).map(|_| vec![]));
            }
            _ => {}
        }
    }

    /// The plane a cut at `at` on face `f` goes along.
    fn cut_at(&self, c: &Carved, f: usize, at: P3, step: f64) -> (P3, P3) {
        let (r, u) = axes(c.normal(f));
        (catch_on(c, f, at, step), if self.carve.upright { r } else { u })
    }

    fn cut_faces(&self, c: &Carved, f: usize) -> Vec<usize> {
        if self.carve.round {
            (0..c.faces.len()).collect()
        } else if self.carve.faces.contains(&f) {
            self.carve.faces.clone()
        } else {
            vec![f]
        }
    }

    pub(super) fn paint_carving(&self, painter: &egui::Painter, eye: &Eye, hover: Option<Pos2>, step: f64) {
        let Some(c) = &self.doc.carved else { return };
        let line = |a: P3, b: P3, s: Stroke| {
            if let (Some(a), Some(b)) = (eye.see(a), eye.see(b)) {
                painter.line_segment([a, b], s);
            }
        };
        let from = eye.cam.eye().to_array().map(f64::from);
        let round = |f: usize, s: Stroke| c.faces[f].edges().for_each(|e| line(c.corners[e[0]], c.corners[e[1]], s));
        (0..c.faces.len()).filter(|&f| c.before(f, from) > 0.0).for_each(|f| round(f, Stroke::new(1.0, Color32::from_white_alpha(46))));
        for &f in self.carve.faces.iter().filter(|f| **f < c.faces.len()) {
            let mut mesh = egui::epaint::Mesh::default();
            for t in c.triangles(f) {
                let s: Vec<Pos2> = t.iter().filter_map(|&k| eye.see(c.corners[k])).collect();
                if s.len() == 3 {
                    let i = mesh.vertices.len() as u32;
                    s.into_iter().for_each(|p| mesh.colored_vertex(p, Color32::from_rgba_unmultiplied(255, 150, 50, 44)));
                    mesh.add_triangle(i, i + 1, i + 2);
                }
            }
            painter.add(egui::Shape::mesh(mesh));
            round(f, Stroke::new(4.0, Color32::from_black_alpha(120)));
            round(f, Stroke::new(2.0, Color32::from_rgb(255, 150, 50)));
        }
        let say = |at: Pos2, text: &str, col: Color32| {
            // to the left of the pointer where there's no room on its right
            let left = at.x > eye.rect.center().x;
            let (off, align) = if left { (-14.0, Align2::RIGHT_BOTTOM) } else { (16.0, Align2::LEFT_BOTTOM) };
            for (by, col) in [(1.0, Color32::from_black_alpha(220)), (0.0, col)] {
                painter.text(at + Vec2::new(off + by, by), align, text, FontId::proportional(13.0), col);
            }
        };
        let strong = Stroke::new(2.5, ACCENT);
        let dot = |p: P3| {
            if let Some(q) = eye.see(p) {
                painter.circle(q, 4.5, ACCENT, Stroke::new(1.5, Color32::BLACK));
            }
        };
        if let Some(note) = hover.and(self.carve.note.as_ref()) {
            say(hover.unwrap(), note, BAD);
        }
        let ring = |all: &[P3], closed: bool| (0..all.len() - usize::from(!closed)).for_each(|i| line(all[i], all[(i + 1) % all.len()], strong));
        match (&self.carve.grab, hover) {
            (Some(Grab { what: What::Over(f, Some(to)), at, was }), Some(h)) => {
                if self.carve.mode == Mode::Panel {
                    let p = panel(was, *f, *at, *to);
                    ring(&p, true);
                    say(h, &format!("{:.0} × {:.0}", far(p[0], p[1]), far(p[1], p[2])), TEXT);
                } else {
                    ring(&[*at, *to], false);
                }
            }
            (Some(Grab { what: What::Corners(ks), .. }), Some(h)) => {
                ks.iter().filter(|k| **k < c.corners.len()).for_each(|&k| dot(c.corners[k]));
                if self.carve.note.is_none() {
                    say(h, &self.status, TEXT);
                }
            }
            (Some(_), Some(h)) if self.carve.note.is_none() => say(h, &self.status, TEXT),
            (None, Some(h)) => {
                let Some((f, at)) = self.face_under(eye, h) else { return };
                match self.carve.mode {
                    Mode::Push => round(f, strong),
                    Mode::Move => match self.corners_under(eye, h).as_deref() {
                        Some([k]) => dot(c.corners[*k]),
                        Some([a, b]) => ring(&[c.corners[*a], c.corners[*b]], false),
                        _ => round(f, Stroke::new(1.5, style::soft(ACCENT, 0.5))),
                    },
                    Mode::Panel => {
                        let on = if self.carve.points.is_empty() { f } else { self.carve.on.min(c.faces.len() - 1) };
                        round(on, Stroke::new(1.5, style::soft(ACCENT, 0.5)));
                        let mut all = self.carve.points.clone();
                        let at = all.first().and_then(|p| eye.on_plane(*p, c.normal(on), h)).unwrap_or(at);
                        all.push(catch_on(c, on, at, step));
                        ring(&all, false);
                        all.iter().for_each(|p| dot(*p));
                    }
                    Mode::Cut => {
                        let (p, n) = self.cut_at(c, f, at, step);
                        for g in self.cut_faces(c, f).into_iter().filter(|&g| c.before(g, from) > 0.0) {
                            c.cut_lines(g, p, n).iter().for_each(|w| ring(w, false));
                        }
                        say(h, &if self.carve.upright { "click: cut here".to_string() } else { format!("click: cut at {:.0}", p[2]) }, TEXT);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn carve_hint(&self) -> &'static str {
        match self.carve.mode {
            _ if self.doc.carved.is_none() => "this room is drawn: Carve this room, on the left, to push and cut it",
            Mode::Push => "click: pick (Shift: several) · drag: push · Alt-drag: orbit · right-drag: pan",
            Mode::Move => "drag an edge or a corner: level · with Ctrl: up and down · Alt-drag: orbit",
            Mode::Panel => "drag: a panel · or click its corners, then Enter · Alt-drag: orbit",
            Mode::Cut => "click: a straight cut · drag from edge to edge: any cut · Alt-drag: orbit",
        }
    }

    // ---- the panels ----------------------------------------------------------------------------

    pub(super) fn carve_palette(&mut self, ui: &mut egui::Ui) {
        if self.doc.carved.is_none() {
            section(ui, "pal carve", "This room is drawn", None, true, |ui| {
                hint(ui, "It follows its plan: move a corner and its walls come along. Carved, it's the faces it has now, to push, cut and paint one by one in 3D, and the plan's tools leave it alone.");
                hint(ui, "There's no way back but undo, so draw what you can first: its walls, floors, ledges and stairs. The strips along its walls' edges and feet stay behind.");
                if !overworld::build::has_ceiling(&self.doc) {
                    widgets::callout(ui, "Only a room with a ceiling can be carved. Give it one in its settings: click its outline.", style::WARN);
                } else if widgets::button(ui, Some(Icon::Carve), "Carve this room", None, false).clicked() {
                    self.carve_this_room();
                }
            });
            return;
        }
        section(ui, "pal carve mode", "What the pointer does", None, true, |ui| {
            let modes = [(Mode::Push, "Push"), (Mode::Move, "Move"), (Mode::Panel, "Panel"), (Mode::Cut, "Cut")];
            if widgets::segmented(ui, &mut self.carve.mode, &modes) {
                self.carve.points.clear();
            }
            hint(ui, match self.carve.mode {
                Mode::Push => "Drag a face into the room or back into the rock. A whole wall slides along the ones beside it; a panel becomes a block or an alcove. Several faces picked go together, and stay joined at the corners: that's how a ledge goes right round a tower.",
                Mode::Move => "Drag an edge or a corner: that makes slopes. It goes level, or up and down with Ctrl, and joins the corner you drop it on. What it bends is folded into flat faces.",
                Mode::Panel => "Draw a shape on a face, then push it: a doorway, a window, a block, a pillar. Drag one with square corners, or click its corners one after another and the first again.",
                Mode::Cut => "Cut a face in two, to push or tilt or paint one half of it.",
            });
            if self.carve.mode == Mode::Cut {
                ui.horizontal_wrapped(|ui| {
                    for (upright, name) in [(false, "Level"), (true, "Upright")] {
                        if widgets::chip(ui, name, None, self.carve.upright == upright).clicked() {
                            self.carve.upright = upright;
                        }
                    }
                });
                widgets::toggle(ui, &mut self.carve.round, "All the way round").on_hover_text("Through every face it meets, not only the one under the pointer. With faces picked, a cut on one of them goes through them all");
            }
        });
        section(ui, "pal carve keys", "Keys", None, true, |ui| {
            for (keys, what) in [
                (&["1–4"][..], "push, move, panel, cut"),
                (&["Ctrl", "drag"][..], "new sides, or up and down"),
                (&["Shift", "drag"][..], "by 1 rather than 10"),
                (&["Alt", "drag"][..], "turn the view"),
                (&["PgUp", "PgDn"][..], "push the picked faces 10"),
            ] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    keys.iter().for_each(|k| {
                        widgets::kbd(ui, k);
                    });
                    ui.label(RichText::new(what).size(12.0).color(MUTED));
                });
            }
        });
    }

    /// The picked faces' settings.
    pub(super) fn carve_inspector(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.doc.carved.clone() else { return };
        let fs = self.carve.faces.clone();
        let name = match fs[..] {
            [] => format!("{} faces", c.faces.len()),
            [f] => {
                let n = c.normal(f);
                let kind = if n[2] > 0.5 { "Floor" } else if n[2] < -0.5 { "Ceiling" } else { "Wall" };
                format!("{kind} · {:.0} square", c.area(f))
            }
            _ => format!("{} faces picked", fs.len()),
        };
        inspector::icon_header(ui, Icon::Carve, "Carved room", ACCENT, name, false);
        let (Some(&first), looks) = (fs.first(), Looks::of(&self.theme)) else {
            section(ui, "carve none", "Nothing picked", None, true, |ui| hint(ui, "Click a face in 3D to change it: push it, open it through, or say what it's made of. Shift-click picks several. A wall comes with its foot and trim: click it again for the one face."));
            let o = &mut self.doc.outline;
            section(ui, "carve strips", "Walls", None, true, |ui| inspector::strips_ui(ui, "carved", &self.theme, &mut o.wall_edge, &mut o.wall_foot, "none"));
            self.growth_section(ui);
            return;
        };
        section(ui, "carve shape", "Its shape", None, true, |ui| {
            let half = (ui.available_width() - 8.0) / 2.0;
            let two = |ui: &mut egui::Ui, a: (&str, &str), b: (&str, &str)| -> [bool; 2] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    [a, b].map(|(t, tip)| widgets::button(ui, None, t, Some(half), false).on_hover_text(tip).clicked())
                })
                .inner
            };
            widgets::field(ui, "How far", None, |ui| ui.add(egui::DragValue::new(&mut self.carve.by).speed(1.0).range(1.0..=2000.0)));
            let by = self.carve.by;
            let [out, back] = two(ui, ("Push out", "Into the room"), ("Push back", "Into the rock"));
            if out || back {
                self.push_picked(if out { by } else { -by }, false);
            }
            let [less, more] = two(ui, ("Smaller", "To nine tenths, what's round it following: a ceiling that draws in"), ("Larger", "To ten ninths"));
            if less || more {
                self.carve_do(|c, _| {
                    let (p, n) = (c.middle(first), c.normal(first));
                    c.resize(first, if less { 0.9 } else { 1.0 / 0.9 }, 0.0)?;
                    Ok(c.face_at(p, n).into_iter().collect())
                });
            }
            if fs.len() == 1 {
                widgets::field(ui, "Middle", Some("How far to raise its middle, the rest falling away from it: a roof, a heap. Less than nothing: a hollow"), |ui| ui.add(egui::DragValue::new(&mut self.carve.peak).speed(1.0).range(-2000.0..=2000.0)));
                let peak = self.carve.peak;
                let [up, open] = two(ui, ("Raise its middle", "The face becomes as many as it has sides"), ("Open it through", "To the face behind it: an arch, a window, a passage"));
                if up {
                    self.carve_do(|c, _| c.peak(first, c.middle(first), peak).map(|_| vec![]));
                }
                if open {
                    self.carve_do(|c, l| c.through(first, l).map(|_| vec![]));
                }
                if widgets::button(ui, None, "Take it across", Some(half * 2.0 + 8.0), false).on_hover_text("To the face before it, however that slants: a pillar from the floor to the ceiling, a beam from wall to wall").clicked() {
                    self.carve_do(|c, l| c.across(first, l).map(|_| vec![]));
                }
            } else if widgets::button(ui, None, "Make them one face", Some(half * 2.0 + 8.0), false).on_hover_text("Neighbours in the same plane").clicked() {
                self.carve_do(|c, _| join_all(c, &fs));
            }
        });
        section(ui, "carve look", "Made of", None, true, |ui| {
            let w = (ui.available_width() - 8.0) / 2.0;
            // (a theme may call the same thing by two names)
            let mut all: Vec<&Look> = vec![];
            let mut from = self.carve.from.clone().unwrap_or_else(|| self.theme.name.clone());
            widgets::field(ui, "From", Some("Whose materials to choose from: this place's theme, any other's, or the world's own"), |ui| super::palette::theme_combo_or(ui, "carve from", &mut from, !self.own().all.is_empty()));
            self.carve.from = (from != self.theme.name).then_some(from);
            widgets::field(ui, "Colours", Some("Whose colours to choose them in"), |ui| super::palette::colours_combo(ui, "carve colours", &mut self.carve.colours, "their own"));
            let colours = self.carve.colours.clone();
            let of = Some(colours.as_str()).filter(|c| !c.is_empty());
            let theirs = |l: &&Look| match &self.carve.from {
                Some(t) => l.name.split_once(':').is_some_and(|x| x.0 == t),
                None => !l.name.contains(':'),
            };
            for l in looks.all.iter().filter(theirs) {
                if !all.iter().any(|x| x.material == l.material && x.surface == l.surface) {
                    all.push(l);
                }
            }
            // a wall that's picked with its foot and trim keeps those
            let strip = |f: &usize| looks.strips.contains(&c.faces[*f].material);
            let made: Vec<usize> = if fs.iter().all(strip) { fs.clone() } else { fs.iter().copied().filter(|f| !strip(f)).collect() };
            for two in all.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for l in two {
                        let l = &match of {
                            Some(_) => Look { material: overworld::theme::in_colours(&l.material, of), ..(*l).clone() },
                            None => (*l).clone(),
                        };
                        let tex = self.lib_texture(ui.ctx(), &self.theme.texture_name(&l.material));
                        let on = made.iter().all(|&f| c.faces[f].material == l.material && c.faces[f].surface == l.surface);
                        let what = if l.surface == "wall" { "" } else { &l.surface };
                        if widgets::card(ui, w, on, l.name.rsplit(':').next().unwrap_or_default(), what, |p, r| widgets::texture_swatch(p, r, tex, 1.5, Color32::WHITE, style::PANEL2)).clicked() {
                            self.carve_do(|c, _| {
                                c.paint(&made, l);
                                Ok(fs.clone())
                            });
                        }
                    }
                });
            }
        });
        section(ui, "carve lay", "How its texture lies", None, false, |ui| {
            let half = (ui.available_width() - 8.0) / 2.0;
            let moves: [(&str, [f64; 2], f64, f64); 8] = [
                ("Left", [-0.125, 0.0], 0.0, 1.0),
                ("Right", [0.125, 0.0], 0.0, 1.0),
                ("Up", [0.0, 0.125], 0.0, 1.0),
                ("Down", [0.0, -0.125], 0.0, 1.0),
                ("Turn 90°", [0.0; 2], 90.0, 1.0),
                ("Turn 15°", [0.0; 2], 15.0, 1.0),
                ("Bigger", [0.0; 2], 0.0, 1.25),
                ("Smaller again", [0.0; 2], 0.0, 0.8),
            ];
            for two in moves.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (name, by, turn, size) in two {
                        if widgets::button(ui, None, name, Some(half), false).clicked() {
                            self.carve_do(|c, _| {
                                fs.iter().for_each(|&f| c.relay(f, *by, *turn, *size));
                                Ok(fs.clone())
                            });
                        }
                    }
                });
            }
        });
    }
}

/// Joins whichever of `fs` can be, one after another.
fn join_all(c: &mut Carved, fs: &[usize]) -> Result<Vec<usize>, String> {
    let mut left: Vec<usize> = fs[1..].to_vec();
    let mut a = fs[0];
    let mut why = String::new();
    while !left.is_empty() {
        let mut done = None;
        for (i, &b) in left.iter().enumerate() {
            match c.join(a, b) {
                Ok(()) => {
                    done = Some((i, b));
                    break;
                }
                Err(e) => why = e,
            }
        }
        let (i, b) = done.ok_or(why.clone())?;
        left.remove(i);
        left.iter_mut().chain([&mut a]).filter(|x| **x > b).for_each(|x| *x -= 1);
    }
    Ok(vec![a])
}
