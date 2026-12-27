//! The shape of a place the builder doesn't draw: one of the original's, or a level exported
//! elsewhere. Only looked at, and stood on: its floors and walls from its collision, for the plan and
//! the pointer, and its rooms for the 3D view.

use std::path::Path;
use std::sync::Arc;

use eng_collision::collision::CollisionHeader;
use eng_gfx::DrawList;
use glam::Vec3;
use kit_project::Project;

use super::Shapes;
use crate::reference::{self, Loaded};
use crate::scene::Scene;

pub enum Rooms {
    /// With the scene's own lights and moving textures.
    Original(Box<Loaded>),
    /// A level's opaque and its see-through triangles, lit already.
    Level(Vec<DrawList>, Vec<DrawList>),
}

pub struct Fixed {
    pub scene: Arc<Scene>,
    pub rooms: Rooms,
}

impl Fixed {
    /// How many rooms it has.
    pub fn count(&self) -> usize {
        match &self.rooms {
            Rooms::Original(l) => l.rooms.len(),
            Rooms::Level(..) => 1,
        }
    }

    /// The room of the floor under `at`, in the game's axes; where there's none, of the wall or the
    /// ceiling nearest.
    pub fn room_at(&self, at: [f32; 3]) -> u8 {
        self.rooms_under(at).first().copied().unwrap_or_else(|| self.room_near(at))
    }

    /// The rooms with a floor under `at`, from the highest down.
    pub fn rooms_under(&self, at: [f32; 3]) -> Vec<u8> {
        let Rooms::Original(l) = &self.rooms else { return vec![] };
        // From a little higher: what stands on a floor may be a hair under it.
        let from = Vec3::from(at) + Vec3::Y * 10.0;
        let under = l.rooms.iter().filter_map(|r| {
            let shown: Vec<bool> = (0..=r.index).map(|i| i == r.index).collect();
            Some((l.raycast(&shown, from, Vec3::NEG_Y, None)?, r.index as u8))
        });
        let mut under: Vec<(f32, u8)> = under.collect();
        under.sort_by(|a, b| a.0.total_cmp(&b.0));
        under.into_iter().map(|u| u.1).collect()
    }

    /// The room whose walls and floors are nearest to `at`.
    pub fn room_near(&self, at: [f32; 3]) -> u8 {
        let Rooms::Original(l) = &self.rooms else { return 0 };
        let at = Vec3::from(at);
        let mut best = (f32::INFINITY, 0);
        for r in &l.rooms {
            if at.distance_squared(at.clamp(r.lo, r.hi)) >= best.0 {
                continue;
            }
            for v in r.opa.iter().chain(&r.xlu).flat_map(|l| &l.batches).flat_map(|b| b.vertices.chunks_exact(3)) {
                let d = at.distance_squared(nearest(at, v[0].pos, v[1].pos, v[2].pos));
                if d < best.0 {
                    best = (d, r.index as u8);
                }
            }
        }
        best.1
    }

    /// The ground of the original's that leads out of it, by its number: where it is, in the game's
    /// axes.
    pub fn exit(&self, number: usize) -> Vec<Vec3> {
        let Rooms::Original(l) = &self.rooms else { return vec![] };
        l.polys.iter().filter(|p| p.bits.exit as usize == number).flat_map(|p| p.tri).collect()
    }
}

/// The point of a triangle nearest to `p`.
fn nearest(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let on = |a: Vec3, b: Vec3| a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
    let n = (b - a).cross(c - a);
    let within = |a: Vec3, b: Vec3| (b - a).cross(p - a).dot(n) >= 0.0;
    if n.length_squared() > 1e-6 && within(a, b) && within(b, c) && within(c, a) {
        return p - n * ((p - a).dot(n) / n.length_squared());
    }
    let ends = [on(a, b), on(b, c), on(c, a)];
    ends.into_iter().min_by(|x, y| p.distance_squared(*x).total_cmp(&p.distance_squared(*y))).unwrap_or(a)
}

/// The shape of the place `id`, which the builder doesn't draw. Read once.
pub fn fixed(shapes: &mut Shapes, project: &Project, id: &str) -> Result<Arc<Fixed>, String> {
    let place = project.places.get(id).ok_or("there's no such place")?;
    let model = project.model_folder(id).unwrap_or_default();
    // a model made elsewhere may be made again
    let made = || std::fs::metadata(model.join("level.json")).and_then(|m| m.modified()).ok();
    let of = place.original.clone().unwrap_or_else(|| format!("{} {:?}", model.display(), made()));
    if let Some(f) = shapes.get(&of) {
        return Ok(f.clone());
    }
    let mut f = match &place.original {
        Some(name) => original(name)?,
        None => level(&model)?,
    };
    // the tops of walls count as floors: they'd have the snow, with all there is to see under it in green
    if let Some(s) = Arc::get_mut(&mut f.scene) {
        s.widen_heights(0.7);
    }
    let f = Arc::new(f);
    shapes.insert(of, f.clone());
    Ok(f)
}

fn original(name: &str) -> Result<Fixed, String> {
    let e = |e: anyhow::Error| format!("{name}: {e:#}");
    let table = kit_world::pack::GamePack::open_default().and_then(|p| p.scene_table()).map_err(e)?;
    let entry = kit_world::places::like(&table, name).ok_or_else(|| format!("the original has no place \"{name}\""))?;
    let pack = oot_game::pack::GamePack::open_default().map_err(e)?;
    let (loaded, collision) = reference::load_scene(&pack, &entry.file, true)?;
    Ok(Fixed { scene: Arc::new(Scene::of_collision(&collision)), rooms: Rooms::Original(Box::new(loaded)) })
}

fn level(folder: &Path) -> Result<Fixed, String> {
    let m = kit_world::place_model::read(folder).map_err(|e| format!("{e:#}"))?;
    let (mut opa, mut xlu) = (vec![], vec![]);
    for e in m.room.entries {
        opa.extend(e.opa);
        xlu.extend(e.xlu);
    }
    let col: &CollisionHeader = &m.collision;
    Ok(Fixed { scene: Arc::new(Scene::of_collision(col)), rooms: Rooms::Level(opa, xlu) })
}
