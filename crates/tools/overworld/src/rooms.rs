//! A place of several rooms (docs/adr/0113): each is built on its own, as a level without others,
//! and their meshes put side by side, every object with its room's number. Then the doorways are cut
//! (`doorways.rs`), through whatever walls the rooms came out with: nothing here asks how a room was
//! made.

use crate::build::{Level, build_room};
use crate::doc::Doc;
use crate::doorways;
use crate::pieces::Kit;
use crate::theme::Theme;

/// Builds every room, at the same time. What the level says beside its mesh is of the room in the
/// document's own fields.
pub(crate) fn build(doc: &Doc, theme: &Theme, kit: Option<&Kit>) -> Result<Level, String> {
    let all = doc.room_numbers();
    let mut twice: Vec<String> = all.windows(2).filter(|w| w[0].0 == w[1].0).map(|w| format!("{} and {} both have the number {}", doc.room_label(w[0].1), doc.room_label(w[1].1), w[0].0)).collect();
    if let Some(t) = twice.pop() {
        return Err(t);
    }
    let made: Vec<Result<Level, String>> = std::thread::scope(|s| {
        let hands: Vec<_> = all
            .iter()
            .map(|(_, at)| {
                let d = doc.room_doc(*at);
                s.spawn(move || build_room(&d, theme, kit))
            })
            .collect();
        hands.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("the builder broke down over it".into()))).collect()
    });
    let mut rooms = vec![];
    for ((n, at), l) in all.iter().zip(made) {
        let l = l.map_err(|e| format!("{}: {e}", doc.room_label(*at)))?;
        rooms.push((*n, *at, l));
    }
    let mut doors = vec![];
    for d in &doc.doorways {
        let two = d.rooms.map(|r| rooms.iter().position(|x| x.0 == r));
        let r = match two {
            [Some(a), Some(b)] if a != b => {
                let [a, b] = rooms.get_disjoint_mut([a, b]).expect("two rooms");
                let labels = [doc.room_label(a.1), doc.room_label(b.1)];
                doorways::cut(d, [&mut a.2.mesh, &mut b.2.mesh], [&labels[0], &labels[1]])
            }
            // One that isn't between two rooms yet is only a door.
            _ => Ok(()),
        };
        if let Err(e) = r {
            doors.push(format!("{}: {e}", d.name));
        }
    }
    let mut out: Option<Level> = None;
    let mut others = vec![];
    let mut mesh = crate::mesh::Mesh::default();
    let mut faces = 0;
    for (n, at, mut l) in rooms {
        for o in &mut l.mesh.objects {
            o.room = n;
        }
        mesh.append(std::mem::take(&mut l.mesh));
        faces += l.faces;
        let label = doc.room_label(at);
        others.extend(l.problems.drain(..).map(|p| format!("{label}: {p}")));
        if at.is_none() {
            out = Some(l);
        }
    }
    let mut lvl = out.expect("the document's own room is one of them");
    lvl.mesh = mesh;
    lvl.faces = faces;
    lvl.problems = others;
    lvl.problems.extend(doors);
    lvl.collision_vertices = lvl.mesh.collision_vertices();
    lvl.rooms = all.iter().map(|r| r.0).collect();
    Ok(lvl)
}
