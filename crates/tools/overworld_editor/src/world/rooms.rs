//! The rooms of a place the builder draws (docs/adr/0113), and what joins them. The openings in the
//! walls aren't drawn or kept: they're wherever a door or a passage between two rooms stands, so
//! moving one moves its opening, and there's never one without the other.

use std::sync::Arc;

use kit_project::{Place, Thing};
use overworld::Doc;
use overworld::doorways::Doorway;
use overworld::geom::{P2, dist, point_in_poly};

use super::{ON_FLOOR, plan};
use crate::scene::Scene;

/// Whether it joins two rooms: a door or a passage.
pub fn joins(prefab: &str) -> bool {
    matches!(prefab.split('/').next(), Some("doors" | "sliding_doors" | "passages"))
}

/// Whether it's a passage down.
pub fn is_hole(prefab: &str) -> bool {
    prefab.starts_with("passages/") && (prefab.contains("shaft") || prefab.contains("pit"))
}

/// How wide a passage's opening is when nothing says: most of the original's are 120 to 160.
pub const PASSAGE: f64 = 160.0;

/// How wide and high the opening is that `t` stands in, as the original's are.
fn size(t: &Thing) -> (f64, f64) {
    let width = || t.settings.get("width").and_then(|v| v.as_f64()).unwrap_or(PASSAGE);
    match t.prefab.as_str() {
        "sliding_doors/boss" | "sliding_doors/spirit" => (120.0, 160.0),
        "sliding_doors/cavern" => (160.0, 160.0),
        "sliding_doors/belly" => (160.0, 80.0),
        p if p.starts_with("passages/") => (width(), 160.0),
        _ => (60.0, 100.0),
    }
}

/// How far from `t` the unseen walls stand that only the door leads through, as the original's do.
fn stop(t: &Thing) -> Option<f64> {
    match t.prefab.as_str() {
        "sliding_doors/boss" | "sliding_doors/spirit" => Some(20.0),
        p if p.starts_with("passages/") => None,
        _ => Some(10.0),
    }
}

/// The two rooms `t` leads through a wall between.
pub fn between(t: &Thing) -> Option<[u8; 2]> {
    match t.rooms[..] {
        [a, b] if a != b && joins(&t.prefab) && !is_hole(&t.prefab) => Some([a, b]),
        _ => None,
    }
}

/// The document with the openings the place's doors and passages call for: what's built of it.
pub fn with_doorways(doc: &Doc, place: &Place) -> Doc {
    let mut d = doc.in_order();
    // the room being edited stays the one in the document's own fields: what's built says more of it
    d.to_front(doc.room);
    if doc.has_rooms() {
        let of = |t: &Thing| {
            let (rooms, (width, height), [x, y]) = (between(t)?, size(t), plan(t.at));
            Some(Doorway { name: t.id.clone(), at: [x, y, t.at[1] as f64], yaw: -t.facing.0 as f64, rooms, width, height, stop: stop(t) })
        };
        d.doorways = place.things.iter().filter_map(of).collect();
    }
    d
}

/// The same, sharing what it can.
pub fn shared_with_doorways(doc: &Arc<Doc>, place: &Place) -> Arc<Doc> {
    if doc.has_rooms() { Arc::new(with_doorways(&doc.in_order(), place)) } else { doc.clone() }
}

/// How high what stands in `t`'s opening stands: on the higher of the floors before and behind it.
pub fn sill(t: &Thing, on: &Scene) -> Option<f64> {
    let (rooms, at, y) = (between(t)?, plan(t.at), t.at[1] as f64);
    let (s, c) = (t.facing.0 as f64).to_radians().sin_cos();
    let floor = |room: u8, way: f64| (1..=40).find_map(|k| on.room_floor([at[0] + s * way * 10.0 * k as f64, at[1] + c * way * 10.0 * k as f64], y, room));
    Some(floor(rooms[0], -1.0)?.max(floor(rooms[1], 1.0)?))
}

/// Puts `t` on the floor of `now` beside it, if it stood on that of `was`. False if it isn't between
/// two rooms.
pub fn settle_door(t: &mut Thing, was: &Scene, now: &Scene) -> bool {
    if between(t).is_none() {
        return false;
    }
    if let (Some(was), Some(now)) = (sill(t, was), sill(t, now))
        && (was - t.at[1] as f64).abs() <= ON_FLOOR + 0.5
        && (now - was).abs() > 0.05
    {
        t.at[1] = (now * 100.0).round() as f32 / 100.0;
    }
    true
}

/// A room from above: its number, its floor's height and its ceiling's, and its walls.
pub struct Plot {
    pub room: u8,
    pub heights: (f64, f64),
    pub walls: Vec<P2>,
}

/// Walls without the points along them that aren't corners.
pub fn straight(walls: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = vec![];
    let bends = |a: P2, b: P2, c: P2| {
        let (d, e) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        (d[0] * e[1] - d[1] * e[0]).abs() > 1e-3 * d[0].hypot(d[1]) * e[0].hypot(e[1])
    };
    let n = walls.len();
    for (i, &b) in walls.iter().enumerate() {
        let before = out.last().copied().unwrap_or(walls[(i + n - 1) % n]);
        if bends(before, b, walls[(i + 1) % n]) {
            out.push(b);
        }
    }
    out
}

/// A spot in the wall between two rooms, for a door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub at: P2,
    /// Degrees clockwise from north: from the first of the rooms to the second.
    pub facing: f64,
    pub rooms: [u8; 2],
}

/// How far apart two rooms may be for a door between them to be found.
const APART: f64 = 400.0;

/// The spot between two rooms nearest to `p`, no further than `reach`: straight across from one's wall
/// to the other's. `prefer` is which way it had better face, of the two it can.
pub fn gap_near(plots: &[Plot], p: P2, reach: f64, prefer: f64) -> Option<Gap> {
    let mut best: Option<(f64, Gap)> = None;
    for (a, b) in plots.iter().flat_map(|a| plots.iter().filter(|b| b.room > a.room).map(move |b| (a, b))) {
        // one over the other
        if a.heights.1 <= b.heights.0 || b.heights.1 <= a.heights.0 {
            continue;
        }
        for (wall, other) in edges(&a.walls).flat_map(|w| edges(&b.walls).map(move |o| (w, o))) {
            let Some((q, n, far)) = across(&a.walls, wall, other, p) else { continue };
            // the middle of the way, seen from where `p` is along it
            let along = ((p[0] - q[0]) * n[0] + (p[1] - q[1]) * n[1]).clamp(0.0, far);
            let off = dist(p, [q[0] + n[0] * along, q[1] + n[1] * along]);
            // of two walls as near, the way that's the shortest
            let score = off + 0.05 * far;
            if off > reach || best.is_some_and(|b| b.0 <= score) {
                continue;
            }
            let round = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
            let mut g = Gap { at: [q[0] + n[0] * far / 2.0, q[1] + n[1] * far / 2.0].map(round), facing: round(n[0].atan2(n[1]).to_degrees().rem_euclid(360.0)), rooms: [a.room, b.room] };
            let turn = (g.facing - prefer + 540.0).rem_euclid(360.0) - 180.0;
            if turn.abs() > 90.0 {
                g = Gap { facing: (g.facing + 180.0).rem_euclid(360.0), rooms: [b.room, a.room], ..g };
            }
            best = Some((score, g));
        }
    }
    best.map(|b| b.1)
}

fn edges(poly: &[P2]) -> impl Iterator<Item = [P2; 2]> + '_ {
    (0..poly.len()).map(|i| [poly[i], poly[(i + 1) % poly.len()]])
}

/// Where the way straight out through `wall` of the room `poly` to the `other` wall begins, near `p`,
/// with room for a door in both; which way it goes, and how far.
fn across(poly: &[P2], [a, b]: [P2; 2], other: [P2; 2], p: P2) -> Option<(P2, P2, f64)> {
    let l = dist(a, b);
    if l < 1e-6 {
        return None;
    }
    let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let mut n = [d[1], -d[0]];
    if point_in_poly([mid[0] + n[0], mid[1] + n[1]], poly) {
        n = [-n[0], -n[1]];
    }
    // the other wall seen from this one: along it, and out from it
    let [e, f] = other.map(|q| [(q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1], (q[0] - a[0]) * n[0] + (q[1] - a[1]) * n[1]]);
    // (about square on)
    if (f[1] - e[1]).abs() > 0.75 * (f[0] - e[0]).abs() {
        return None;
    }
    let (lo, hi) = (e[0].min(f[0]).max(0.0), e[0].max(f[0]).min(l));
    if hi - lo < 1.0 {
        return None;
    }
    // A round wall is of many short ones: a door goes in the middle of one.
    let end = 40.0f64.min((hi - lo) / 2.0);
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]).clamp(lo + end, hi - end);
    let far = e[1] + (f[1] - e[1]) * (t - e[0]) / (f[0] - e[0]);
    (0.0..=APART).contains(&far).then_some(([a[0] + d[0] * t, a[1] + d[1] * t], n, far))
}

/// `p`, a corner of a new room, moved to line up with the rooms there are, or to a round spot. No
/// further than `reach`.
pub fn line_up(plots: &[Plot], p: P2, reach: f64) -> P2 {
    let to = in_line(plots, p, reach);
    [0, 1].map(|k| to[k].unwrap_or((p[k] / 10.0).round() * 10.0))
}

/// The east and the north nearest to `p` that line up with the rooms there are: a doorway's depth from
/// their walls, or level with them. No further than `reach`.
pub fn in_line(plots: &[Plot], p: P2, reach: f64) -> [Option<f64>; 2] {
    use overworld::doorways::GAP;
    [0, 1].map(|k| {
        let mut best: Option<f64> = None;
        for [a, b] in plots.iter().flat_map(|r| edges(&r.walls)) {
            // a wall across this way
            if (a[k] - b[k]).abs() > 0.5 || (a[1 - k] - b[1 - k]).abs() < 20.0 {
                continue;
            }
            let (lo, hi) = (a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k]));
            let beside = (lo - GAP / 2.0..=hi + GAP / 2.0).contains(&p[1 - k]);
            // level with a wall only from past its end: beside it there has to be room for a door
            for to in [a[k], a[k] - GAP, a[k] + GAP].into_iter().skip(beside as usize) {
                if (to - p[k]).abs() < best.map_or(reach, |b| (b - p[k]).abs()) {
                    best = Some(to);
                }
            }
        }
        best
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(room: u8, x: f64, y: f64, w: f64, h: f64) -> Plot {
        Plot { room, heights: (0.0, 300.0), walls: vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]] }
    }

    #[test]
    fn a_door_finds_the_wall_between_two_rooms() {
        let plots = [square(0, 0.0, 0.0, 400.0, 400.0), square(3, 440.0, 100.0, 400.0, 600.0), square(5, 0.0, 440.0, 400.0, 300.0)];
        // from either side, wherever it is along the wall
        for p in [[405.0, 250.0], [380.0, 250.0], [470.0, 250.0]] {
            assert_eq!(gap_near(&plots, p, 60.0, 90.0), Some(Gap { at: [420.0, 250.0], facing: 90.0, rooms: [0, 3] }));
        }
        assert_eq!(gap_near(&plots, [420.0, 250.0], 60.0, 200.0), Some(Gap { at: [420.0, 250.0], facing: 270.0, rooms: [3, 0] }));
        assert_eq!(gap_near(&plots, [200.0, 430.0], 60.0, 0.0), Some(Gap { at: [200.0, 420.0], facing: 0.0, rooms: [0, 5] }));
        // a room up on the roof is none to go to
        let over = [square(0, 0.0, 0.0, 400.0, 400.0), Plot { heights: (400.0, 700.0), ..square(3, 440.0, 0.0, 400.0, 400.0) }];
        assert_eq!(gap_near(&over, [420.0, 250.0], 60.0, 0.0), None);
        // not where there's no room on the other side, nor in the middle of one
        assert_eq!(gap_near(&plots, [200.0, -5.0], 60.0, 0.0), None);
        assert_eq!(gap_near(&plots, [200.0, 200.0], 60.0, 0.0), None);
        // past the end of the shared wall it goes as far along as there's room for one
        let g = gap_near(&plots, [420.0, 120.0], 60.0, 90.0).unwrap();
        assert_eq!((g.rooms, g.at), ([0, 3], [420.0, 140.0]));
    }

    #[test]
    fn only_corners_are_kept() {
        let walls = [[200.0, 0.0], [400.0, 0.0], [400.0, 100.0], [400.0, 300.0], [0.0, 300.0], [0.0, 0.0], [100.0, 0.0]];
        assert_eq!(straight(&walls), [[400.0, 0.0], [400.0, 300.0], [0.0, 300.0], [0.0, 0.0]]);
    }

    #[test]
    fn a_new_room_lines_up() {
        let plots = [square(0, 0.0, 0.0, 400.0, 400.0)];
        assert_eq!(line_up(&plots, [452.0, 8.0], 20.0), [440.0, 0.0]);
        assert_eq!(line_up(&plots, [447.0, 203.0], 20.0), [440.0, 200.0]);
        assert_eq!(line_up(&plots, [388.0, 446.0], 20.0), [400.0, 440.0]);
        assert_eq!(line_up(&plots, [903.0, 996.0], 20.0), [900.0, 1000.0]);
    }

    /// The openings are where the doors are.
    #[test]
    fn doors_make_their_openings() {
        let doc: Doc = serde_json::from_value(serde_json::json!({ "outline": { "nodes": [] }, "rooms": [{ "room": 1, "outline": { "nodes": [] } }] })).unwrap();
        let place: Place = serde_json::from_value(serde_json::json!({ "things": [
            { "id": "a", "prefab": "sliding_doors/plain", "at": [20, 5, -50], "facing": 90, "rooms": [0, 1] },
            { "id": "b", "prefab": "passages/open", "at": [0, 0, 0], "rooms": [1, 0], "settings": { "width": 200 } },
            { "id": "c", "prefab": "doors/plain", "at": [0, 0, 0], "rooms": [1, 1] },
            { "id": "d", "prefab": "passages/shaft", "at": [0, 0, 0], "rooms": [1, 0] },
            { "id": "e", "prefab": "pots/clay", "at": [0, 0, 0], "rooms": [1] },
        ]}))
        .unwrap();
        let d = with_doorways(&doc, &place).doorways;
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].name.as_str(), d[0].at, d[0].yaw, d[0].rooms, d[0].width, d[0].height), ("a", [20.0, 50.0, 5.0], -90.0, [0, 1], 60.0, 100.0));
        assert_eq!((d[1].rooms, d[1].width, d[1].height), ([1, 0], 200.0, 160.0));
    }
}
