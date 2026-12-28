//! What stands in the place being edited, in the plan and in 3D: its things as the game draws them,
//! where Link can start, and the paths to walk. All of them are picked, dragged, raised, turned,
//! copied and deleted the same way.

use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Vec2};
use glam::{Mat4, Vec3};
use kit_project::names::free_id;
use kit_project::{Facing, Kind, Named, Spawn, Thing};
use kit_world::looks::LookKey;
use overworld::geom::{P2, dist, point_in_poly};

use super::super::actor_ui::ray_box;
use super::super::icons::Icon;
use super::super::{App, Gesture, PICK, Sel, Tool};
use super::still_named;
use crate::captures::Found;
use crate::view3d::{ActorDraw, Camera, actor_transform};
use crate::world::fronts::{Front, Part};
use crate::world::{game, plan, rooms};

pub const WALK_COLOUR: Color32 = Color32::from_rgb(120, 220, 255);
const SPAWN_COLOUR: Color32 = Color32::from_rgb(140, 230, 110);
const SELECTED: Color32 = Color32::from_rgb(255, 150, 50);

/// The kinds of thing as the palette groups them: by the first part of a prefab's name.
pub fn group_of(prefab: &str) -> &str {
    prefab.split('/').next().unwrap_or(prefab)
}

pub fn group_colour(group: &str) -> Color32 {
    match group {
        "people" => Color32::from_rgb(244, 204, 96),
        "enemies" => Color32::from_rgb(240, 104, 92),
        "doors" | "gates" => Color32::from_rgb(232, 150, 84),
        "switches" | "torches" => Color32::from_rgb(250, 222, 130),
        "exits" | "ground" => Color32::from_rgb(172, 146, 255),
        "scripted" => Color32::from_rgb(240, 172, 222),
        "chests" | "pickups" | "items" => Color32::from_rgb(110, 214, 240),
        _ => Color32::from_rgb(214, 176, 128),
    }
}

/// `dig_spot` as a heading has it: `Dig spot`.
pub fn title(id: &str) -> String {
    crate::actors::upper_first(&id.replace('_', " "))
}

/// What a kind of thing is called in a list: `chests/big` is `Big chest`.
pub fn kind_name(prefab: &str) -> String {
    let (group, leaf) = prefab.split_once('/').unwrap_or(("", prefab));
    let one = match group {
        "torches" | "switches" => &group[..group.len() - 2],
        // what it's made of, then its size: `fence_tall` is a tall fence
        "gates" if leaf.contains('_') => return title(&leaf.rsplit('_').collect::<Vec<_>>().join(" ")),
        "chests" | "doors" | "gates" | "pots" | "signs" | "exits" => &group[..group.len() - 1],
        _ => "",
    };
    title(format!("{leaf} {one}").trim())
}

/// Something that stands somewhere, as it is this frame.
pub struct Mark {
    pub sel: Sel,
    pub at: P2,
    pub z: f64,
    /// `None` for what faces nowhere: a path's point.
    facing: Option<Facing>,
    col: Color32,
    pub label: String,
    /// It's there only at times.
    at_times: bool,
    found: Option<Found>,
    /// Its outline from above, in the plan.
    pub(super) outline: Vec<P2>,
    /// The box it watches: width, height, depth.
    area: Option<[f32; 3]>,
}

/// Dragging a mark: moving it, or turning it by its handle.
#[derive(Clone, Copy)]
pub struct MarkDrag {
    sel: Sel,
    /// From the pointer to what's dragged; `None` turns it.
    off: Option<P2>,
    /// How high it is over the floor under it, which it stays at.
    over: Option<f64>,
}

/// Which way `f` is in the plan.
pub(super) fn ahead(f: Facing) -> P2 {
    let (s, c) = (f.0 as f64).to_radians().sin_cos();
    [s, c]
}

impl Mark {
    fn matrix(&self) -> Mat4 {
        actor_transform(Vec3::new(self.at[0] as f32, self.at[1] as f32, self.z as f32), self.facing.unwrap_or_default().game_angle())
    }

    /// The box round what's drawn of it, or the one it watches.
    fn bounds(&self) -> Option<(Vec3, Vec3)> {
        if let Some(f) = &self.found {
            let c = f.capture();
            // a little bigger, so that a flat one can still be picked
            return Some((Vec3::from(c.lo) - 3.0, Vec3::from(c.hi) + 3.0));
        }
        self.area.map(|[w, h, d]| (Vec3::new(-w / 2.0, -1.0, -d / 2.0), Vec3::new(w / 2.0, h, d / 2.0)))
    }

    pub(super) fn facing(&self) -> Facing {
        self.facing.unwrap_or_default()
    }

    /// The box round what's drawn of it.
    pub(super) fn drawn(&self) -> Option<([f32; 3], [f32; 3])> {
        self.found.as_ref().map(|f| (f.capture().lo, f.capture().hi))
    }

    fn edges(&self, cam: &Camera, rect: Rect) -> Vec<[Pos2; 2]> {
        self.edges_at(cam, rect, Vec3::ZERO)
    }

    /// The box's edges on the screen, if it stood `by` further.
    pub(super) fn edges_at(&self, cam: &Camera, rect: Rect, by: Vec3) -> Vec<[Pos2; 2]> {
        let Some((lo, hi)) = self.bounds() else { return vec![] };
        let m = Mat4::from_translation(by) * self.matrix();
        let corner = |k: usize| m.transform_point3(Vec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z }));
        let ends = (0..8usize).flat_map(|a| [1, 2, 4].map(|bit| (a, a | bit))).filter(|(a, b)| a != b);
        ends.filter_map(|(a, b)| Some([cam.project(rect, corner(a))?, cam.project(rect, corner(b))?])).collect()
    }

    fn step(&self) -> bool {
        matches!(self.sel, Sel::Step(..))
    }
}

/// `[x, z]` pairs, as the game has them, turned the way `f` faces and put at `at` in the plan.
fn turned(points: impl Iterator<Item = [f32; 2]>, at: P2, f: Facing) -> Vec<P2> {
    let t = f.game_angle() as f64 * std::f64::consts::PI / 32768.0;
    let (sn, cs) = t.sin_cos();
    points.map(|[x, z]| (x as f64, z as f64)).map(|(x, z)| [at[0] + x * cs + z * sn, at[1] - (-x * sn + z * cs)]).collect()
}

pub(super) fn shadowed(painter: &egui::Painter, p: Pos2, text: &str, size: f32, col: Color32) {
    painter.text(p + Vec2::splat(1.0), Align2::LEFT_CENTER, text, FontId::proportional(size), Color32::from_black_alpha(210));
    painter.text(p, Align2::LEFT_CENTER, text, FontId::proportional(size), col);
}

impl App {
    /// Everything that stands here, as it is now.
    pub(super) fn place_marks(&mut self) {
        // what's in the other rooms is fainter
        let front = self.in_rooms().then_some(self.doc.room);
        let shown = |col: Color32, rooms: &[u8]| if front.is_some_and(|r| !rooms.is_empty() && !rooms.contains(&r)) { col.gamma_multiply(0.4) } else { col };
        let Some(w) = self.world.as_mut() else { return };
        let place = &w.project.places[&w.at];
        let start = &w.project.info.start;
        let mut out: Vec<Mark> = vec![];
        for (k, (_, points)) in place.paths.iter().enumerate() {
            for (i, p) in points.iter().enumerate() {
                out.push(Mark {
                    sel: Sel::Step(k, i),
                    at: plan(*p),
                    z: p[1] as f64,
                    facing: None,
                    col: WALK_COLOUR,
                    label: (i + 1).to_string(),
                    at_times: false,
                    found: None,
                    outline: vec![],
                    area: None,
                });
            }
        }
        for (i, (name, s)) in place.spawns.iter().enumerate() {
            let label = if start.place == w.at && start.spawn == *name { format!("{name} (a new game)") } else { name.clone() };
            out.push(Mark { sel: Sel::Spawn(i), at: plan(s.at), z: s.at[1] as f64, facing: Some(s.facing), col: shown(SPAWN_COLOUR, &[s.room]), label, at_times: false, found: None, outline: vec![], area: None });
        }
        for (i, t) in place.things.iter().enumerate() {
            let at = plan(t.at);
            let found = w.looks.find(&LookKey::new(&w.kinds, &t.prefab, &t.settings));
            let size = w.kinds.prefab(&t.prefab).and_then(|p| p.settings.iter().find_map(|s| if let Kind::Size(d) = s.kind { Some((s.name, d)) } else { None }));
            let area = size.map(|(name, d)| t.settings.get(name).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or(d));
            let outline = match (&found, area) {
                (Some(f), _) => turned(self.captures.hull(f).iter().copied(), at, t.facing),
                (None, Some([w, _, d])) => turned([[-w, -d], [w, -d], [w, d], [-w, d]].into_iter().map(|p| p.map(|v: f32| v / 2.0)), at, t.facing),
                _ => vec![],
            };
            out.push(Mark {
                sel: Sel::Thing(i),
                at,
                z: t.at[1] as f64,
                facing: Some(t.facing),
                col: shown(group_colour(group_of(&t.prefab)), &t.rooms),
                label: t.id.clone(),
                at_times: t.when.is_some(),
                found,
                outline,
                area,
            });
        }
        self.wui.marks = out;
    }

    pub(super) fn mark(&self, sel: Sel) -> Option<&Mark> {
        self.wui.marks.iter().find(|m| m.sel == sel)
    }

    pub(in crate::app) fn standing_there(&self, sel: Sel) -> bool {
        let Some(p) = self.world.as_ref().map(|w| w.place()) else { return false };
        match sel {
            Sel::Thing(i) => i < p.things.len(),
            Sel::Spawn(i) => i < p.spawns.len(),
            Sel::Walk(k) => k < p.paths.len(),
            Sel::Step(k, i) => p.paths.values().nth(k).is_some_and(|w| i < w.len()),
            _ => false,
        }
    }

    /// The name of what's selected, and what kind of name it is.
    pub(super) fn named(&self, sel: Sel) -> Option<(Named, String)> {
        let w = self.world.as_ref()?;
        let p = w.place();
        match sel {
            Sel::Thing(i) => p.things.get(i).map(|t| (Named::Thing(w.at.clone()), t.id.clone())),
            Sel::Spawn(i) => p.spawns.keys().nth(i).map(|s| (Named::Spawn(w.at.clone()), s.clone())),
            Sel::Walk(k) | Sel::Step(k, _) => p.paths.keys().nth(k).map(|s| (Named::Path(w.at.clone()), s.clone())),
            _ => None,
        }
    }

    /// What `sel` stands on, to change.
    fn stands_at(&mut self, sel: Sel) -> Option<&mut [f32; 3]> {
        let p = self.world.as_mut()?.place_mut();
        match sel {
            Sel::Thing(i) => p.things.get_mut(i).map(|t| &mut t.at),
            Sel::Spawn(i) => p.spawns.values_mut().nth(i).map(|s| &mut s.at),
            Sel::Step(k, i) => p.paths.values_mut().nth(k)?.get_mut(i),
            Sel::Walk(k) => p.paths.values_mut().nth(k)?.first_mut(),
            _ => None,
        }
    }

    /// The shape of the place being edited, if the builder doesn't draw it.
    pub(in crate::app) fn shape(&self) -> Option<&std::sync::Arc<crate::world::shape::Fixed>> {
        self.wui.shape.as_ref().filter(|_| !self.drawn())
    }

    pub(super) fn faces(&mut self, sel: Sel) -> Option<&mut Facing> {
        let p = self.world.as_mut()?.place_mut();
        match sel {
            Sel::Thing(i) => p.things.get_mut(i).map(|t| &mut t.facing),
            Sel::Spawn(i) => p.spawns.values_mut().nth(i).map(|s| &mut s.facing),
            _ => None,
        }
    }

    /// Where `sel` is: in the plan, and how high.
    pub(in crate::app) fn mark_point(&self, sel: Sel) -> Option<[f64; 3]> {
        let p = self.world.as_ref()?.place();
        let at = match sel {
            Sel::Thing(i) => p.things.get(i)?.at,
            Sel::Spawn(i) => p.spawns.values().nth(i)?.at,
            Sel::Step(k, i) => *p.paths.values().nth(k)?.get(i)?,
            Sel::Walk(k) => *p.paths.values().nth(k)?.first()?,
            _ => return None,
        };
        let q = plan(at);
        Some([q[0], q[1], at[1] as f64])
    }

    pub(in crate::app) fn walk_points(&self, k: usize) -> Vec<P2> {
        self.world.as_ref().and_then(|w| w.place().paths.values().nth(k)).map_or(vec![], |p| p.iter().map(|&p| plan(p)).collect())
    }

    /// What's placed here, for the outliner: an icon and a heading for each group, and its rows.
    #[allow(clippy::type_complexity)]
    pub(in crate::app) fn placed_rows(&self) -> Vec<(String, Icon, String, Vec<(Sel, String, String, Color32)>)> {
        let Some(place) = self.world.as_ref().map(|w| w.place()) else { return vec![] };
        let mut groups: std::collections::BTreeMap<&str, Vec<_>> = Default::default();
        for (i, t) in place.things.iter().enumerate() {
            let g = group_of(&t.prefab);
            groups.entry(g).or_default().push((Sel::Thing(i), t.id.clone(), kind_name(&t.prefab).to_lowercase(), group_colour(g)));
        }
        let mut out: Vec<_> = groups.into_iter().map(|(g, rows)| (format!("placed {g}"), Icon::Thing, title(g), rows)).collect();
        let starts = place.spawns.keys().enumerate().map(|(i, s)| (Sel::Spawn(i), s.clone(), String::new(), SPAWN_COLOUR)).collect();
        let walks = place.paths.iter().enumerate().map(|(k, (n, p))| (Sel::Walk(k), n.clone(), format!("{} points", p.len()), WALK_COLOUR)).collect();
        out.push(("placed starts".into(), Icon::Spawn, "Where Link can start".into(), starts));
        out.push(("placed walks".into(), Icon::Walk, "Paths to walk".into(), walks));
        out
    }

    /// The floor at `p`: of the storey being edited, if it has one there.
    pub(super) fn floor_here(&self, p: P2) -> Option<f64> {
        [&self.scene, &self.floors].into_iter().find_map(|s| s.as_ref()?.floor_z(p))
    }

    // ---- picking -------------------------------------------------------------------------------

    /// What's at `w` in the plan: the nearest dot, else what `w` is on, else a path it's near.
    pub(in crate::app) fn mark_at(&self, w: P2) -> Option<Sel> {
        let reach = (PICK + 2.0) / self.view.scale;
        let near = |m: &&Mark| dist(w, m.at) <= reach;
        let dot = self.wui.marks.iter().filter(near).min_by(|a, b| dist(w, a.at).total_cmp(&dist(w, b.at)));
        let on = |boxes: bool| self.wui.marks.iter().rev().find(|m| m.found.is_none() == boxes && m.outline.len() >= 3 && point_in_poly(w, &m.outline));
        let select = self.tool == Tool::Select;
        dot.or_else(|| on(false))
            .map(|m| m.sel)
            .or_else(|| self.walk_near(w, PICK / self.view.scale).filter(|_| select).map(|(k, _)| Sel::Walk(k)))
            .or_else(|| on(true).filter(|_| select).map(|m| m.sel))
    }

    /// The path `w` is within `tol` of, and the point the stretch there begins at.
    fn walk_near(&self, w: P2, tol: f64) -> Option<(usize, usize)> {
        let place = self.world.as_ref()?.place();
        let mut best = (tol, None);
        for (k, points) in place.paths.values().enumerate() {
            for (i, s) in points.windows(2).enumerate() {
                let (a, b) = (plan(s[0]), plan(s[1]));
                let (d, l) = ([b[0] - a[0], b[1] - a[1]], dist(a, b).max(1e-6));
                let t = (((w[0] - a[0]) * d[0] + (w[1] - a[1]) * d[1]) / (l * l)).clamp(0.0, 1.0);
                let far = dist(w, [a[0] + d[0] * t, a[1] + d[1] * t]);
                if far <= best.0 {
                    best = (far, Some((k, i)));
                }
            }
        }
        best.1
    }

    /// What's under `s` in the 3D view, the nearest first; a box something watches only where there's
    /// nothing else, and not from inside it.
    pub(in crate::app) fn mark_at_3d(&self, cam: &Camera, rect: Rect, s: Pos2) -> Option<Sel> {
        let ndc = [(s.x - rect.left()) / rect.width() * 2.0 - 1.0, 1.0 - (s.y - rect.top()) / rect.height() * 2.0];
        let (o, d) = cam.ray(rect.width() / rect.height(), ndc);
        let hit = |m: &Mark| {
            let foot = Vec3::new(m.at[0] as f32, m.at[1] as f32, m.z as f32);
            if m.found.is_some() {
                let (lo, hi) = m.bounds()?;
                let inv = m.matrix().inverse();
                return ray_box(inv.transform_point3(o), inv.transform_vector3(d), lo, hi);
            }
            let near = |p: Vec3, r: f32| cam.project(rect, p).is_some_and(|q| q.distance(s) <= r);
            let top = foot + Vec3::Z * post(m);
            (near(foot, 8.0) || near(top, 11.0)).then(|| (top - cam.eye()).length())
        };
        let nearest = |of: &dyn Fn(&Mark) -> Option<f32>| self.wui.marks.iter().filter_map(|m| Some((of(m)?, m.sel))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|m| m.1);
        nearest(&hit).or_else(|| {
            nearest(&|m| {
                let (lo, hi) = m.bounds().filter(|_| m.found.is_none() && self.tool == Tool::Select)?;
                let inv = m.matrix().inverse();
                ray_box(inv.transform_point3(o), inv.transform_vector3(d), lo, hi).filter(|&t| t > 0.0)
            })
        })
    }

    fn handle(&self, m: &Mark) -> Option<P2> {
        let (f, len) = (ahead(m.facing?), 30.0 / self.view.scale);
        Some([m.at[0] + f[0] * len, m.at[1] + f[1] * len])
    }

    /// What a drag that starts at `w` in the plan takes hold of; it's selected.
    pub(in crate::app) fn grab_mark(&mut self, w: P2) -> Option<MarkDrag> {
        let can = match self.tool {
            Tool::Select => self.pickable.actors,
            Tool::Thing | Tool::Spawn => true,
            Tool::Walk => self.drawing.is_empty(),
            _ => false,
        };
        if !can {
            return None;
        }
        let tol = PICK / self.view.scale * 1.3;
        if self.mark(self.sel).and_then(|m| self.handle(m)).is_some_and(|h| dist(w, h) <= tol) {
            return Some(MarkDrag { sel: self.sel, off: None, over: None });
        }
        let sel = self.mark_at(w)?;
        self.sel = sel;
        let at = self.mark_point(sel)?;
        Some(self.move_from(sel, [at[0] - w[0], at[1] - w[1]]))
    }

    pub(in crate::app) fn move_from(&self, sel: Sel, off: P2) -> MarkDrag {
        let over = self.mark_point(sel).and_then(|q| Some(q[2] - self.floors.as_ref()?.floor_near([q[0], q[1]], q[2])?));
        MarkDrag { sel, off: Some(off), over }
    }

    /// A drag at `w` (`alt`: to any spot, any angle). What stands on a floor stays on it.
    pub(in crate::app) fn drag_mark(&mut self, d: MarkDrag, w: P2, alt: bool) {
        let Some(at) = self.mark_point(d.sel) else { return };
        let Some(off) = d.off else {
            let a = (w[0] - at[0]).atan2(w[1] - at[1]).to_degrees();
            let a = if alt { a.round() } else { (a / 15.0).round() * 15.0 };
            self.face(d.sel, a as f32);
            return;
        };
        let p = [w[0] + off[0], w[1] + off[1]];
        let p = if alt { p } else { p.map(f64::round) };
        let floors = self.floors.clone();
        let height = |p: P2, y: f64, over: Option<f64>| over.and_then(|o| Some(floors.as_ref()?.floor_near(p, y - o)? + o)).unwrap_or(y);
        if let Sel::Walk(k) = d.sel {
            // the whole path, each point on the floor it comes to
            let by = [p[0] - at[0], p[1] - at[1]];
            let Some(points) = self.world.as_mut().and_then(|w| w.place_mut().paths.values_mut().nth(k)) else { return };
            for q in points {
                let (from, y) = (plan(*q), q[1] as f64);
                let to = [from[0] + by[0], from[1] + by[1]];
                *q = game(to, height(to, y, d.over));
            }
        } else {
            let part = match d.sel {
                Sel::Spawn(_) => Some(Part::Start),
                sel => self.dragged(sel).and_then(|t| Part::of(&t.prefab)),
            };
            if let Some(f) = self.front_for(part, p).filter(|_| !alt) {
                self.put_in_front(d.sel, &f);
                return;
            }
            if let Some(t) = self.dragged(d.sel).filter(|_| !alt)
                && let Some(g) = self.gap_for(&t.prefab, p, t.facing.0)
            {
                let mut t = t.clone();
                self.fit_in(&mut t, &g);
                self.wui.facing = t.facing.0;
                if let (Sel::Thing(i), Some(w)) = (d.sel, &mut self.world) {
                    w.place_mut().things[i] = t;
                }
                return;
            }
            let was = self.rooms_of(d.sel);
            if let Some(q) = self.stands_at(d.sel) {
                *q = game(p, height(p, q[1] as f64, d.over));
            }
            self.follow_rooms(d.sel, was);
        }
    }

    /// Puts a door, a way out or a start in a house's doorway.
    fn put_in_front(&mut self, sel: Sel, f: &Front) {
        match sel {
            Sel::Thing(i) => {
                let Some(mut t) = self.thing_at(i).cloned() else { return };
                self.fill_front(&mut t, f);
                self.wui.facing = t.facing.0;
                if let Some(w) = &mut self.world {
                    w.place_mut().things[i] = t;
                }
            }
            Sel::Spawn(i) => {
                let (at, facing) = f.stands(Part::Start);
                let room = self.rooms_here("", at, facing).first().copied();
                self.wui.facing = facing.0;
                let Some(s) = self.world.as_mut().and_then(|w| w.place_mut().spawns.values_mut().nth(i)) else { return };
                *s = Spawn { at, facing, walks_in: true, room: room.unwrap_or(s.room), ..*s };
            }
            _ => {}
        }
    }

    fn dragged(&self, sel: Sel) -> Option<&Thing> {
        if let Sel::Thing(i) = sel { self.thing_at(i) } else { None }
    }

    /// The rooms `sel` is in, if it's where it stands that says so: they change as it's moved.
    fn rooms_of(&self, sel: Sel) -> Option<Vec<u8>> {
        let place = self.world.as_ref()?.place();
        let (prefab, at, facing, said) = match sel {
            Sel::Thing(i) => place.things.get(i).map(|t| (t.prefab.as_str(), t.at, t.facing, t.rooms.clone()))?,
            Sel::Spawn(i) => place.spawns.values().nth(i).map(|s| ("", s.at, s.facing, vec![s.room]))?,
            _ => return None,
        };
        Some(self.rooms_here(prefab, at, facing)).filter(|r| !r.is_empty() && *r == said)
    }

    fn follow_rooms(&mut self, sel: Sel, was: Option<Vec<u8>>) {
        if was.is_none() {
            return;
        }
        let Some((prefab, at, facing)) = (match sel {
            Sel::Thing(i) => self.thing_at(i).map(|t| (t.prefab.clone(), t.at, t.facing)),
            Sel::Spawn(i) => self.world.as_ref().and_then(|w| w.place().spawns.values().nth(i)).map(|s| (String::new(), s.at, s.facing)),
            _ => None,
        }) else {
            return;
        };
        let now = self.rooms_here(&prefab, at, facing);
        let Some(p) = self.world.as_mut().map(|w| w.place_mut()) else { return };
        match sel {
            Sel::Thing(i) => p.things[i].rooms = now,
            Sel::Spawn(i) => {
                if let (Some(s), Some(r)) = (p.spawns.values_mut().nth(i), now.first()) {
                    s.room = *r;
                }
            }
            _ => {}
        }
    }

    fn face(&mut self, sel: Sel, degrees: f32) {
        let Some(f) = self.faces(sel) else { return };
        *f = Facing(degrees.rem_euclid(360.0));
        self.wui.facing = degrees.rem_euclid(360.0);
    }

    // ---- changing ------------------------------------------------------------------------------

    /// Turns what's selected by `d` degrees, to the left if more than 0.
    pub(in crate::app) fn turn_mark(&mut self, d: f64) {
        if let Some(f) = self.faces(self.sel).map(|f| f.0) {
            self.face(self.sel, f - d as f32);
        }
    }

    pub(in crate::app) fn raise_mark(&mut self, dz: f64) {
        let sel = self.sel;
        if let Some(at) = self.stands_at(sel) {
            at[1] = (at[1] + dz as f32).round();
        }
    }

    pub(in crate::app) fn delete_mark(&mut self) {
        let (sel, named) = (self.sel, self.named(self.sel));
        let (Some(w), Some((what, name))) = (&mut self.world, named) else { return };
        let one_step = matches!(sel, Sel::Step(..)) && w.place().paths.get(&name).is_some_and(|p| p.len() > 1);
        let uses = if one_step { vec![] } else { w.project.uses(&w.kinds, &what, &name) };
        let p = w.place_mut();
        match sel {
            Sel::Thing(i) => {
                p.things.remove(i);
            }
            Sel::Spawn(_) => {
                p.spawns.remove(&name);
            }
            Sel::Step(_, i) if one_step => {
                p.paths.get_mut(&name).unwrap().remove(i);
            }
            _ => {
                p.paths.remove(&name);
            }
        }
        self.sel = Sel::None;
        // what it says of itself isn't left without it
        let uses: Vec<_> = uses.into_iter().filter(|u| !matches!((u, sel), (kit_project::Spot::Thing { thing, .. }, Sel::Thing(_)) if *thing == name)).collect();
        self.status = if one_step { "point deleted".into() } else { format!("{name} deleted{}", still_named(&uses)) };
    }

    pub(in crate::app) fn duplicate_mark(&mut self) {
        let Some((_, name)) = self.named(self.sel) else { return };
        let Some(at) = self.mark_point(self.sel) else { return };
        let to = [at[0] + 60.0, at[1] - 60.0];
        let y = self.floors.as_ref().and_then(|s| Some(s.floor_near(to, at[2])? + at[2] - s.floor_near([at[0], at[1]], at[2])?)).unwrap_or(at[2]);
        let Some(p) = self.world.as_mut().map(|w| w.place_mut()) else { return };
        match self.sel {
            Sel::Thing(i) => {
                let id = free_id(&name, |s| p.things.iter().any(|t| t.id == s));
                p.things.push(Thing { id, at: game(to, y), ..p.things[i].clone() });
                self.sel = Sel::Thing(p.things.len() - 1);
            }
            Sel::Spawn(_) => {
                let id = free_id(&name, |s| p.spawns.contains_key(s));
                let s = Spawn { at: game(to, y), ..p.spawns[&name] };
                p.spawns.insert(id.clone(), s);
                self.sel = Sel::Spawn(p.spawns.keys().position(|k| *k == id).unwrap_or(0));
            }
            _ => {}
        }
    }

    /// Puts what the tool places at `p`, on the floor there or at `z`, and selects it.
    pub(in crate::app) fn place_mark(&mut self, p: P2, z: Option<f64>) {
        let y = z.or_else(|| self.floor_here(p)).unwrap_or(0.0);
        let at = game(p.map(f64::round), y);
        let (prefab, facing) = (self.wui.prefab.clone(), Facing(self.wui.facing));
        let rooms = self.rooms_here(if self.tool == Tool::Spawn { "" } else { &prefab }, at, facing);
        let Some(w) = &mut self.world else { return };
        if self.tool == Tool::Spawn {
            let place = w.place_mut();
            let room = rooms.first().copied().unwrap_or(0);
            let id = free_id(kit_project::DEFAULT_SPAWN, |s| place.spawns.contains_key(s));
            place.spawns.insert(id.clone(), Spawn { at, facing, room, ..Default::default() });
            self.sel = Sel::Spawn(place.spawns.keys().position(|k| *k == id).unwrap_or(0));
            self.status = format!("{id}: Link can start here, or come in here from another place");
            if let Some(f) = self.front_for(Some(Part::Start), p) {
                self.put_in_front(self.sel, &f);
                self.status = format!("{id}: where Link comes out of the door here: the door inside leads to it");
            }
            return;
        }
        let front = self.front_for(Part::of(&prefab), p);
        let gap = self.gap_for(&prefab, p, facing.0).filter(|_| front.is_none());
        let Some(w) = &self.world else { return };
        let Some(kind) = w.kinds.prefab(&prefab) else {
            self.status = "choose what to place in the palette".into();
            return;
        };
        let id = w.project.new_thing_id(&w.at, &prefab);
        let needs = kind.settings.iter().find(|s| s.needed);
        self.status = match needs {
            Some(s) => format!("{id} placed: say {} (\"{}\") in its settings", s.about, s.name),
            None => format!("{id} placed: drag to move, its handle turns it (Q / E), PgUp / PgDn raise it"),
        };
        // one opening's worth: a passage's own width is for the original's great gateways
        let narrow = gap.is_some() && kind.settings.iter().any(|s| s.name == "width");
        let mut t = Thing { id, prefab, at, facing, when: None, rooms, settings: Default::default() };
        if let Some(g) = gap {
            self.fit_in(&mut t, &g);
            if narrow {
                t.settings.insert("width".into(), rooms::PASSAGE.into());
            }
        }
        if let Some(f) = front {
            self.fill_front(&mut t, &f);
        }
        let Some(w) = &mut self.world else { return };
        let things = &mut w.place_mut().things;
        things.push(t);
        self.sel = Sel::Thing(things.len() - 1);
    }

    /// Adds a point to the path near `w`, if there's one.
    pub(in crate::app) fn insert_step(&mut self, w: P2, tol: f64) -> bool {
        let Some((k, i)) = self.walk_near(w, tol) else { return false };
        let y = self.floor_here(w);
        let Some(points) = self.world.as_mut().and_then(|w| w.place_mut().paths.values_mut().nth(k)) else { return false };
        points.insert(i + 1, game(w.map(f64::round), y.unwrap_or(points[i][1] as f64)));
        self.sel = Sel::Step(k, i + 1);
        true
    }

    /// The path that was drawn: for the thing it was drawn for, if any.
    pub(in crate::app) fn finish_walk(&mut self, pts: Vec<P2>) {
        let mut points: Vec<[f32; 3]> = pts.iter().map(|&p| game(p.map(f64::round), self.floor_here(p).unwrap_or(0.0))).collect();
        // the double-click that ended it gave its last point twice
        points.dedup();
        let of = self.wui.walk_for.take();
        let Some(w) = &mut self.world else { return };
        let place = w.place_mut();
        let base = of.as_ref().map_or("path".to_string(), |(t, _)| format!("{t}_path"));
        let id = free_id(&base, |s| place.paths.contains_key(s));
        place.paths.insert(id.clone(), points);
        self.tool = Tool::Select;
        self.status = format!("{id} added");
        self.sel = Sel::Walk(place.paths.keys().position(|k| *k == id).unwrap_or(0));
        if let Some((thing, setting)) = of
            && let Some(i) = place.things.iter().position(|t| t.id == thing)
        {
            place.things[i].settings.insert(setting.into(), id.into());
            self.sel = Sel::Thing(i);
        }
    }

    // ---- drawing -------------------------------------------------------------------------------

    pub(in crate::app) fn mark_draws(&self) -> Vec<ActorDraw> {
        self.wui.marks.iter().filter_map(|m| Some(ActorDraw { found: m.found.clone()?, transform: m.matrix() })).collect()
    }

    fn walk_selected(&self, k: usize) -> bool {
        matches!(self.sel, Sel::Walk(j) | Sel::Step(j, _) if j == k)
    }

    pub(in crate::app) fn paint_marks(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        let Some(place) = self.world.as_ref().map(|w| w.place()) else { return };
        let v = self.view;
        let hovered = hover.and_then(|h| self.mark_at(v.to_world(h)));
        for (k, (name, points)) in place.paths.iter().enumerate() {
            let line: Vec<Pos2> = points.iter().map(|&p| v.to_screen(plan(p))).collect();
            let sel = self.walk_selected(k);
            let col = if sel || hovered == Some(Sel::Walk(k)) { WALK_COLOUR } else { WALK_COLOUR.gamma_multiply(0.6) };
            painter.add(Shape::line(line.clone(), Stroke::new(if sel { 3.0 } else { 2.0 }, col)));
            for s in line.windows(2).filter(|s| s[0].distance(s[1]) > 30.0) {
                // which way it goes
                let d = (s[1] - s[0]).normalized() * 5.0;
                painter.arrow(s[0].lerp(s[1], 0.5) - d, d * 2.0, Stroke::new(2.0, col));
            }
            if let Some(p) = line.first().filter(|_| v.scale > 0.12 || sel) {
                shadowed(painter, *p + Vec2::new(8.0, -10.0), name, 11.5, col);
            }
        }
        for m in &self.wui.marks {
            let o = v.to_screen(m.at);
            if !v.rect.expand(200.0).contains(o) {
                continue;
            }
            let (sel, over) = (self.sel == m.sel, hovered == Some(m.sel));
            if let Sel::Step(k, _) = m.sel {
                let r = if sel || over { 6.0 } else { 4.0 };
                painter.circle(o, r, if sel { SELECTED } else { m.col }, Stroke::new(1.0, Color32::BLACK));
                if self.walk_selected(k) {
                    shadowed(painter, o + Vec2::new(r + 4.0, 0.0), &m.label, 11.0, Color32::WHITE);
                }
                continue;
            }
            if m.outline.len() >= 3 {
                let pts: Vec<Pos2> = m.outline.iter().map(|&q| v.to_screen(q)).collect();
                let line = if sel { SELECTED } else { m.col.gamma_multiply(0.75) };
                painter.add(Shape::convex_polygon(pts, m.col.gamma_multiply(if sel { 0.35 } else { 0.22 }), Stroke::new(if sel { 1.5 } else { 1.0 }, line)));
            }
            if sel {
                painter.circle_stroke(o, 12.0, Stroke::new(5.0, Color32::from_black_alpha(110)));
                painter.circle_stroke(o, 12.0, Stroke::new(2.0, SELECTED));
            }
            let r = if over { 8.0 } else { 7.0 };
            if let Some(f) = m.facing {
                let f = ahead(f);
                let d = Vec2::new(f[0] as f32, -f[1] as f32);
                let n = Vec2::new(-d.y, d.x);
                painter.add(Shape::convex_polygon(vec![o + d * (r + 6.0), o + d * (r - 1.0) + n * 4.5, o + d * (r - 1.0) - n * 4.5], m.col, Stroke::new(1.0, Color32::BLACK)));
            }
            painter.circle(o, r, m.col, Stroke::new(1.5, Color32::from_black_alpha(220)));
            if m.at_times {
                painter.circle_filled(o, 2.5, Color32::from_black_alpha(200));
            }
            if v.scale > 0.12 || sel || over {
                shadowed(painter, o + Vec2::new(r + 7.0, 0.0), &m.label, 11.5, m.col.lerp_to_gamma(Color32::WHITE, 0.5));
            }
            if let Some(h) = self.handle(m).filter(|_| sel) {
                let h = v.to_screen(h);
                painter.line_segment([o, h], Stroke::new(1.5, m.col));
                painter.circle(h, 5.5, m.col, Stroke::new(1.0, Color32::BLACK));
            }
        }
        self.paint_reach(painter);
        // what a click would put there
        if let (Some(h), None, Gesture::None) = (hover, hovered, &self.gesture) {
            let (col, what) = match self.tool {
                Tool::Thing => (group_colour(group_of(&self.wui.prefab)), self.wui.prefab.as_str()),
                Tool::Spawn => (SPAWN_COLOUR, "where Link can start"),
                _ => return,
            };
            // in the doorway or the wall it would go to
            let p = v.to_world(h);
            let part = if self.tool == Tool::Spawn { Some(Part::Start) } else { Part::of(&self.wui.prefab) };
            let to = match part.and_then(|part| Some(self.front_for(Some(part), p)?.spot(part))) {
                Some(q) => Some(q),
                None if self.tool == Tool::Thing => self.gap_for(&self.wui.prefab, p, self.wui.facing).map(|g| g.at),
                None => None,
            };
            if let Some(q) = to {
                painter.line_segment([h, v.to_screen(q)], Stroke::new(1.0, col.gamma_multiply(0.6)));
            }
            painter.circle_stroke(to.map_or(h, |q| v.to_screen(q)), 7.0, Stroke::new(2.0, col.gamma_multiply(0.8)));
            shadowed(painter, h + Vec2::new(12.0, 0.0), what, 11.5, col);
        }
    }

    pub(in crate::app) fn paint_marks_3d(&self, painter: &egui::Painter, cam: &Camera, rect: Rect, hover: Option<Pos2>) {
        let Some(place) = self.world.as_ref().map(|w| w.place()) else { return };
        let eye = cam.eye();
        let hovered = hover.and_then(|h| self.mark_at_3d(cam, rect, h));
        for (k, points) in place.paths.values().enumerate() {
            let col = if self.walk_selected(k) { WALK_COLOUR } else { WALK_COLOUR.gamma_multiply(0.5) };
            for s in points.windows(2) {
                let on = |p: [f32; 3]| cam.project(rect, Vec3::new(p[0], -p[2], p[1] + 2.0));
                if let (Some(a), Some(b)) = (on(s[0]), on(s[1])) {
                    painter.line_segment([a, b], Stroke::new(2.0, col));
                }
            }
        }
        let mut marks: Vec<(f32, &Mark)> = self.wui.marks.iter().map(|m| ((Vec3::new(m.at[0] as f32, m.at[1] as f32, m.z as f32) - eye).length(), m)).collect();
        // far ones first, so that near ones are over them
        marks.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (far, m) in marks {
            let foot = Vec3::new(m.at[0] as f32, m.at[1] as f32, m.z as f32);
            let top = foot + Vec3::Z * post(m);
            let (sel, over) = (self.sel == m.sel, hovered == Some(m.sel));
            let (Some(f), Some(t)) = (cam.project(rect, foot), cam.project(rect, top)) else { continue };
            let hidden = !sel && (m.found.is_none() || over) && self.behind(eye, top);
            let col = if hidden { m.col.gamma_multiply(0.35) } else { m.col };
            if sel || over || m.area.is_some() && m.found.is_none() {
                let stroke = if sel {
                    Stroke::new(1.5, SELECTED)
                } else if over {
                    Stroke::new(1.0, Color32::from_white_alpha(170))
                } else {
                    Stroke::new(1.0, col.gamma_multiply(0.7))
                };
                for e in m.edges(cam, rect) {
                    painter.line_segment(e, stroke);
                }
            }
            let r = (900.0 / far).clamp(4.0, 9.0) + if over { 1.5 } else { 0.0 };
            if m.found.is_none() {
                let r = if m.step() { r * 0.7 } else { r };
                if !m.step() {
                    painter.line_segment([f, t], Stroke::new(2.0, col));
                }
                if sel {
                    painter.circle_stroke(t, r + 4.0, Stroke::new(2.0, SELECTED));
                }
                painter.circle(t, r, col, Stroke::new(1.5, Color32::from_black_alpha(if hidden { 90 } else { 220 })));
            }
            if let Some(d) = m.facing.map(ahead).filter(|_| sel || matches!(m.sel, Sel::Spawn(_)) && !hidden) {
                let up = Vec3::Z * 1.0;
                if let (Some(a), Some(b)) = (cam.project(rect, foot + up), cam.project(rect, foot + up + Vec3::new(d[0] as f32, d[1] as f32, 0.0) * 60.0)) {
                    painter.arrow(a, b - a, Stroke::new(2.0, col));
                }
            }
            if sel || over {
                shadowed(painter, t + Vec2::new(r + 5.0, 0.0), &m.label, 12.5, Color32::WHITE);
            }
        }
        self.paint_reach_3d(painter, cam, rect);
    }

    /// Whether the level is in the way of `p`.
    fn behind(&self, eye: Vec3, p: Vec3) -> bool {
        let far = (p - eye).length().max(1e-3) as f64;
        let d = (p - eye).as_dvec3() / far;
        let (o, d) = (eye.as_dvec3().to_array(), d.to_array());
        self.scene.as_ref().is_some_and(|s: &Arc<_>| s.raycast(o, d).is_some_and(|h| h.0 < far - 8.0) || s.raycast_wall(o, d).is_some_and(|h| h.0 < far - 8.0))
    }
}

/// How high its marker is on its post, if nothing's drawn of it.
fn post(m: &Mark) -> f32 {
    if m.step() { 2.0 } else { 70.0 }
}
