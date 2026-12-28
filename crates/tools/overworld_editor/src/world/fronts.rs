//! The doorways of the houses in a place: a door, a way out or a start put near one goes to its spot
//! in it, facing out, and goes along when the house is moved.

use kit_project::{Facing, Place};
use overworld::geom::{P2, dist};
use overworld::pieces::Kit;
use overworld::props::{Placed, transform};

use super::{game, plan};

/// A house's doorway, in the place.
#[derive(Debug, Clone, PartialEq)]
pub struct Front {
    /// Which of the document's props it's of, and its piece.
    pub prop: usize,
    pub piece: String,
    /// Where a door stands in it, and how high its floor is.
    pub at: P2,
    pub z: f64,
    /// Degrees clockwise from north: out of it.
    pub facing: f64,
    pub width: f64,
    pub depth: f64,
    /// Whether the original had a door in it, and not just an open doorway.
    pub door: bool,
}

/// What goes in a doorway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Door,
    /// A box that leads away, over the doorway's floor.
    Exit,
    /// Where Link comes out.
    Start,
}

impl Part {
    pub fn of(prefab: &str) -> Option<Part> {
        match prefab.split('/').next() {
            Some("doors") => Some(Part::Door),
            Some("exits") => Some(Part::Exit),
            _ => None,
        }
    }
}

/// How high the original's doorways are, and its doors.
const TALL: f64 = 100.0;
/// The widest doorway a door fills well enough.
const WIDEST: f64 = 90.0;

/// The doorways of `props`, as they were built.
pub fn fronts(kit: &Kit, props: &[Placed]) -> Vec<Front> {
    let of = |p: &Placed| {
        let f = kit.get(&p.piece)?.door.as_ref()?.front.as_ref()?;
        let at = transform(f.at, p.origin, p.yaw, p.scale);
        // (degrees the other way round, in a project)
        let facing = (-(p.yaw + f.yaw)).rem_euclid(360.0);
        Some(Front { prop: p.index, piece: p.piece.clone(), at: [at[0], at[1]], z: at[2], facing, width: f.width * p.scale[0], depth: f.depth * p.scale[1], door: f.door })
    };
    props.iter().filter_map(of).collect()
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0 + 0.0
}

impl Front {
    /// Where `part` goes.
    pub fn spot(&self, part: Part) -> P2 {
        let out = match part {
            Part::Door => 0.0,
            Part::Exit => -self.depth / 2.0,
            // as the original's do, before a door and before an open doorway
            Part::Start => if self.door { 33.0 } else { 47.0 },
        };
        let (s, c) = self.facing.to_radians().sin_cos();
        [self.at[0] + s * out, self.at[1] + c * out]
    }

    pub fn stands(&self, part: Part) -> ([f32; 3], Facing) {
        (game(self.spot(part), self.z), Facing(round(self.facing) as f32))
    }

    /// A box's size that fills the doorway: width, height, depth.
    pub fn filled(&self) -> [f64; 3] {
        [self.width, TALL, self.depth].map(f64::round)
    }

    fn takes(&self, part: Part) -> bool {
        part != Part::Door || self.width <= WIDEST
    }
}

/// The doorway `part` goes in if it's put down at `p`: the nearest, no further than `reach`.
pub fn near(fronts: &[Front], p: P2, reach: f64, part: Part) -> Option<&Front> {
    let far = |f: &Front| dist(p, f.spot(part));
    fronts.iter().filter(|f| f.takes(part) && far(f) <= reach).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// How far from its spot something still counts as in it: files have been rounded by hand.
const IN_IT: f64 = 2.0;

/// The doorway `part` is in, standing at `at`.
pub fn filled_by(fronts: &[Front], at: [f32; 3], part: Part) -> Option<&Front> {
    near(fronts, plan(at), IN_IT, part).filter(|f| (f.z - at[1] as f64).abs() < 5.0)
}

/// What stood in a doorway of `was` stands in the same one of `now`: its house was moved, turned or
/// raised.
pub fn follow(place: &mut Place, was: &[Front], now: &[Front]) {
    let moved = |at: [f32; 3], part: Part| {
        let f = filled_by(was, at, part)?;
        let to = now.iter().find(|t| t.prop == f.prop && t.piece == f.piece)?;
        (to != f).then(|| (f.clone(), to.clone()))
    };
    // turned from the doorway by hand, it stays turned as much
    let turned = |facing: Facing, f: &Front, t: &Front| Facing(round((facing.0 as f64 + t.facing - f.facing).rem_euclid(360.0)) as f32);
    for t in &mut place.things {
        let Some(part) = Part::of(&t.prefab) else { continue };
        if let Some((f, to)) = moved(t.at, part) {
            (t.at, t.facing) = (to.stands(part).0, turned(t.facing, &f, &to));
        }
    }
    for s in place.spawns.values_mut() {
        if let Some((f, to)) = moved(s.at, Part::Start) {
            (s.at, s.facing) = (to.stands(Part::Start).0, turned(s.facing, &f, &to));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(at: P2, facing: f64) -> Front {
        Front { prop: 0, piece: "hut".into(), at, z: 10.0, facing, width: 60.0, depth: 60.0, door: true }
    }

    #[test]
    fn a_door_an_exit_and_a_start_have_their_spots() {
        // out is east
        let f = [front([100.0, 0.0], 90.0)];
        let d = near(&f, [120.0, 30.0], 60.0, Part::Door).unwrap();
        assert_eq!(d.stands(Part::Door), ([100.0, 10.0, 0.0], Facing(90.0)));
        assert_eq!(d.stands(Part::Exit).0, [70.0, 10.0, 0.0]);
        assert_eq!(d.stands(Part::Start).0, [133.0, 10.0, 0.0]);
        assert!(near(&f, [200.0, 0.0], 60.0, Part::Door).is_none());
        // a temple's mouth takes a way out, but no door
        let wide = [Front { width: 160.0, ..f[0].clone() }];
        assert!(near(&wide, [100.0, 0.0], 60.0, Part::Door).is_none() && near(&wide, [100.0, 0.0], 60.0, Part::Exit).is_some());
    }

    #[test]
    fn what_is_in_a_doorway_goes_along_with_it() {
        let was = [front([100.0, 0.0], 90.0)];
        let now = [front([0.0, 300.0], 180.0)];
        let mut p: Place = serde_json::from_str(
            r#"{ "spawns": { "out": { "at": [133, 10, 0], "facing": 90 }, "start": { "at": [180, 10, 0] } },
                 "things": [ { "id": "in", "prefab": "doors/field", "at": [100, 10, 0], "facing": 100 }, { "id": "by", "prefab": "pots/plain", "at": [100, 10, 0] } ] }"#,
        )
        .unwrap();
        follow(&mut p, &was, &now);
        assert_eq!((p.things[0].at, p.things[0].facing), ([0.0, 10.0, -300.0], Facing(190.0)));
        assert_eq!((p.spawns["out"].at, p.spawns["out"].facing), ([0.0, 10.0, -267.0], Facing(180.0)));
        // what only stood near it stays
        assert_eq!((p.things[1].at, p.spawns["start"].at), ([100.0, 10.0, 0.0], [180.0, 10.0, 0.0]));
    }
}
