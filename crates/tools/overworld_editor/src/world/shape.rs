//! The shape of a place the builder doesn't draw: one of the original's, or a level exported
//! elsewhere. Only looked at, and stood on: its floors and walls from its collision, for the plan and
//! the pointer, and its rooms for the 3D view.

use std::path::Path;
use std::sync::Arc;

use eng_collision::collision::CollisionHeader;
use eng_gfx::DrawList;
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
