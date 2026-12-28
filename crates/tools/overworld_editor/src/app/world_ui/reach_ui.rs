//! How far what's selected gets, and how near Link has to come to it (`kit_play::reach`), drawn in the
//! plan and in 3D; and how big it is, in words.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use glam::Vec3;
use kit_play::reach::{Reach, reaches};
use overworld::geom::P2;

use super::super::{App, Sel};
use super::marks::{Mark, ahead, shadowed};
use crate::view3d::Camera;

const COLOUR: Color32 = Color32::from_rgb(120, 220, 255);

impl App {
    /// The mark of the selected thing, and what it reaches.
    fn reach_here(&self) -> Option<(&Mark, Vec<Reach>)> {
        let Sel::Thing(i) = self.sel else { return None };
        let (w, m) = (self.world.as_ref()?, self.mark(self.sel)?);
        let t = w.place().things.get(i)?;
        Some((m, reaches(w.kinds.prefab(&t.prefab)?, &t.settings)))
    }

    pub(super) fn paint_reach(&self, painter: &Painter) {
        let Some((m, all)) = self.reach_here() else { return };
        let v = self.view;
        let line = Stroke::new(1.5, COLOUR);
        for (k, r) in all.iter().enumerate() {
            let (at, about) = match r {
                Reach::Goes { by, about } => {
                    let d = sideways(m, *by);
                    let to: Vec<Pos2> = m.outline.iter().map(|q| v.to_screen([q[0] + d[0], q[1] + d[1]])).collect();
                    let (a, b) = (v.to_screen(m.at), v.to_screen([m.at[0] + d[0], m.at[1] + d[1]]));
                    if a.distance(b) > 4.0 {
                        painter.extend(Shape::dashed_line(&closed(to), line, 5.0, 4.0));
                        painter.arrow(a, b - a, line);
                    }
                    (b, about)
                }
                Reach::Counts { within, square, about, .. } => {
                    painter.extend(Shape::dashed_line(&closed(round(m.at, *within as f64, *square).into_iter().map(|q| v.to_screen(q)).collect()), line, 5.0, 4.0));
                    (v.to_screen([m.at[0], m.at[1] - *within as f64]), about)
                }
            };
            // under the thing's own name; one that goes both ways says so once
            if !all[..k].iter().any(|r| said(r) == about) {
                shadowed(painter, at + Vec2::new(14.0, 16.0 + 14.0 * k as f32), about, 11.5, COLOUR);
            }
        }
    }

    pub(super) fn paint_reach_3d(&self, painter: &Painter, cam: &Camera, rect: Rect) {
        let Some((m, all)) = self.reach_here() else { return };
        let line = Stroke::new(1.5, COLOUR);
        let foot = Vec3::new(m.at[0] as f32, m.at[1] as f32, m.z as f32);
        let ring = |q: Vec<P2>, z: f32| -> Vec<Option<Pos2>> { closed(q).into_iter().map(|q| cam.project(rect, Vec3::new(q[0] as f32, q[1] as f32, z))).collect() };
        for (k, r) in all.iter().enumerate() {
            let (at, about) = match r {
                Reach::Goes { by, about } => {
                    let d = sideways(m, *by);
                    let d = Vec3::new(d[0] as f32, d[1] as f32, by[1]);
                    for e in m.edges_at(cam, rect, d) {
                        painter.extend(Shape::dashed_line(&e, line, 6.0, 4.0));
                    }
                    let (a, b) = (cam.project(rect, foot), cam.project(rect, foot + d));
                    if let (Some(a), Some(b)) = (a, b) {
                        painter.arrow(a, b - a, line);
                    }
                    (b, about)
                }
                Reach::Counts { within, square, heights, about } => {
                    let walls = round(m.at, *within as f64, *square);
                    let levels = heights.map_or(vec![1.0], |[below, above]| vec![-below, above]);
                    for z in &levels {
                        for s in ring(walls.clone(), m.z as f32 + z).windows(2) {
                            if let [Some(a), Some(b)] = s {
                                painter.line_segment([*a, *b], line);
                            }
                        }
                    }
                    (cam.project(rect, foot + Vec3::new(0.0, -*within, levels[levels.len() - 1])), about)
                }
            };
            if let Some(at) = at.filter(|_| !all[..k].iter().any(|r| said(r) == about)) {
                shadowed(painter, at + Vec2::new(10.0, 14.0 * k as f32), about, 12.0, COLOUR);
            }
        }
    }

    /// How big the thing `i` is as it's drawn: width, height and depth.
    pub(super) fn size_of(&self, i: usize) -> Option<[f32; 3]> {
        let c = self.mark(Sel::Thing(i))?.drawn()?;
        let size = Vec3::from(c.1) - Vec3::from(c.0);
        (size.max_element() >= 1.0).then(|| size.to_array())
    }
}

fn said(r: &Reach) -> &String {
    match r {
        Reach::Goes { about, .. } | Reach::Counts { about, .. } => about,
    }
}

/// How far to its right and ahead `by` is, in the plan.
fn sideways(m: &Mark, by: [f32; 3]) -> P2 {
    let f = ahead(m.facing());
    let (right, on) = (by[0] as f64, by[2] as f64);
    [f[1] * right + f[0] * on, -f[0] * right + f[1] * on]
}

fn round(at: P2, r: f64, square: bool) -> Vec<P2> {
    if square {
        return [[-r, -r], [r, -r], [r, r], [-r, r]].map(|q| [at[0] + q[0], at[1] + q[1]]).to_vec();
    }
    (0..48).map(|k| (k as f64 / 48.0 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| [at[0] + r * s, at[1] + r * c]).collect()
}

fn closed<T: Copy>(mut line: Vec<T>) -> Vec<T> {
    line.extend(line.first().copied());
    line
}
