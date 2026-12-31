//! What stands in a place many times over (`level.json`'s `copies`): its trees. Each kind is a few of the
//! world's own models of one and the same thing, from the full one to a picture of it, and every copy is
//! drawn with the one its distance asks for. The models are of one material each, so that all copies with
//! the same model are one draw (`eng_gfx::DrawParams::together`).
//!
//! `{"models": ["oak_1", "oak_1_b", "oak_1_c"], "from": [1700, 4500], "high": 420,
//! "at": [[x, y, z, turn, size, r, g, b], ...]}`: the second model from 1700 away on, for one of size 1; one
//! twice as large keeps its first twice as far. `high`: how far it reaches from its foot. The last three,
//! 0 to 255, are times its colours; its model says `"tinted": true` for that.
//!
//! One gives way to the other in half a second (`"fade"`: in so many), a few samples of each pixel at a time
//! (`eng_gfx::G_GIVES_WAY`), and going away it does so a little farther off than coming back (`GAP`).
//! With `"fade": 0` it's the other one from one picture to the next.
//!
//! They're only drawn: what one bumps into is in the place's own shape.

use anyhow::{Result, ensure};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::pack::keys;
use crate::place_model::FADE_SEGMENT;
use crate::play::ViewInfo;

#[derive(Debug, Clone, PartialEq)]
pub struct Copies {
    /// Each model, and from how far away it's the one.
    pub levels: Vec<(f32, MeshKey)>,
    pub high: f32,
    /// How many seconds one gives way to the next in; `None`: at once.
    pub fade: Option<f32>,
    pub at: Vec<Copy>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Copy {
    pub foot: Vec3,
    pub size: f32,
    pub tint: [u8; 3],
    place: Mat4,
}

/// `game` turns the builder's axes into the game's.
pub fn read(v: &Value, game: fn([f32; 3]) -> Vec3) -> Result<Vec<Copies>> {
    let number = |v: &Value, or: f32| v.as_f64().map_or(or, |n| n as f32);
    let kind = |k: &Value| {
        let names: Vec<&str> = k["models"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        ensure!(!names.is_empty(), "copies without \"models\"");
        let from: Vec<f32> = k["from"].as_array().into_iter().flatten().map(|f| number(f, 0.0)).collect();
        ensure!(from.len() + 1 == names.len(), "the copies of \"{}\": \"from\" has a distance for each model but the first", names[0]);
        ensure!(from.is_sorted(), "the copies of \"{}\": \"from\" goes from near to far", names[0]);
        let levels = std::iter::once(0.0).chain(from).zip(names).map(|(f, n)| (f, MeshKey::named(keys::mesh(kit_project::OWN, n)))).collect();
        let at = k["at"].as_array().into_iter().flatten().map(|c| {
            let n = |i: usize, or: f32| number(&c[i], or);
            let foot = game([n(0, 0.0), n(1, 0.0), n(2, 0.0)]);
            let size = n(4, 1.0);
            let place = Mat4::from_translation(foot) * Mat4::from_rotation_y(n(3, 0.0).to_radians()) * Mat4::from_scale(Vec3::splat(size));
            Copy { foot, size, tint: [5, 6, 7].map(|i| n(i, 255.0) as u8), place }
        });
        Ok(Copies { levels, high: number(&k["high"], 400.0), fade: Some(number(&k["fade"], FADE)).filter(|f| *f > 0.0), at: at.collect() })
    };
    v.as_array().into_iter().flatten().map(kind).collect()
}

/// How many seconds one gives way to the next in, unless the level says otherwise.
const FADE: f32 = 0.5;

/// With `fade`: how much farther than its distance the lighter one begins as one goes away, and how much
/// nearer it ends as one comes back. Whoever stands in between, or turns the view there, changes nothing.
const GAP: f32 = 0.08;

impl Copies {
    /// The model for a copy that far away.
    fn plain(&self, far: f32) -> usize {
        self.levels.iter().rposition(|l| far >= l.0).unwrap_or(0)
    }

    /// The model for a copy that far away that's shown with this one.
    fn wanted(&self, shown: usize, far: f32) -> usize {
        let mut i = shown;
        while self.levels.get(i + 1).is_some_and(|l| far >= l.0 * (1.0 + GAP)) {
            i += 1;
        }
        while i > 0 && far < self.levels[i].0 * (1.0 - GAP) {
            i -= 1;
        }
        i
    }
}

impl Copy {
    fn far(&self, eye: Vec3) -> f32 {
        self.foot.distance(eye) / self.size.max(0.01)
    }

    /// A ball round it, against a cone round where the view goes.
    fn in_view(&self, high: f32, eye: Vec3, ahead: Vec3) -> bool {
        /// Half the widest angle the game's view has from corner to corner, and some more.
        const ASIDE: f32 = 52.0;
        let (sin, cos) = ASIDE.to_radians().sin_cos();
        let to = self.foot - eye;
        let along = to.dot(ahead);
        let off = (to.length_squared() - along * along).max(0.0).sqrt();
        off * cos - along * sin <= high * self.size
    }
}

/// What a copy is shown with: `now`, which took over from `was` at `since`.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    now: usize,
    was: usize,
    since: f32,
}

/// What a place's copies are shown with, for those with a `fade`: kept from one game frame to the next.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    /// Seconds of game frames so far.
    pub clock: f32,
    /// For each kind, each copy's.
    of: Vec<Vec<Seen>>,
}

impl Shown {
    /// A game frame of so many seconds, seen from `eye` towards `ahead`. After a `cut` everything is as it
    /// should be at once, as is what's out of view.
    pub fn update(&mut self, all: &[Copies], eye: Vec3, ahead: Vec3, cut: bool, seconds: f32) {
        let cut = cut || self.of.len() != all.len();
        self.of.resize_with(all.len(), Vec::new);
        // when the last frame was, from which the picture is blended to this one
        let last = self.clock;
        self.clock += seconds;
        for (k, of) in all.iter().zip(&mut self.of) {
            let Some(fade) = k.fade else { continue };
            if cut || of.len() != k.at.len() {
                *of = k.at.iter().map(|c| k.plain(c.far(eye))).map(|i| Seen { now: i, was: i, since: last }).collect();
                continue;
            }
            for (c, s) in k.at.iter().zip(of) {
                let i = k.wanted(s.now, c.far(eye));
                if i == s.now {
                    continue;
                }
                let gone = last - s.since;
                if !c.in_view(k.high, eye, ahead) {
                    *s = Seen { now: i, was: i, since: last };
                } else if s.was == s.now || gone >= fade {
                    *s = Seen { now: i, was: s.now, since: last };
                } else if i == s.was {
                    // back again from as far as it got
                    *s = Seen { now: i, was: s.now, since: last - (fade - gone) };
                }
                // else the one after next: once this one's there
            }
        }
    }
}

/// Which models one is drawn with at that time, and how much of each is there (the prim colour's alpha).
fn both(s: &Seen, fade: f32, clock: f32) -> impl Iterator<Item = (usize, u8)> + use<> {
    let n = ((clock - s.since) / fade * 126.0).max(0.0) as u8;
    let change = s.was != s.now && n < 126;
    change.then_some((s.was, n)).into_iter().chain(std::iter::once((s.now, if change { 128 + n } else { 255 })))
}

/// Draws those that can be in view; `clock` is the picture's, between two of `shown`'s.
pub fn draw(all: &[Copies], shown: &Shown, clock: f32, view: &ViewInfo, opa: &mut Vec<DrawCmd>) {
    let ahead = -view.billboard.transform_vector3(Vec3::Z);
    for (n, k) in all.iter().enumerate() {
        for (i, c) in k.at.iter().enumerate().filter(|(_, c)| c.in_view(k.high, view.eye, ahead)) {
            let mut one = |(level, there): (usize, u8)| {
                let mut sv = SegmentValues::default();
                sv.prim[FADE_SEGMENT] = Some([c.tint[0], c.tint[1], c.tint[2], there]);
                opa.push(DrawCmd { mesh: k.levels[level].1.clone(), transform: c.place, bones: Vec::new(), params: DrawParams { segments: Some(sv), together: true, ..Default::default() } });
            };
            match (k.fade, shown.of.get(n).and_then(|of| of.get(i))) {
                (Some(fade), Some(s)) => both(s, fade, clock).for_each(one),
                _ => one((k.plain(c.far(view.eye)), 255)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn all() -> Vec<Copies> {
        let v = json!([{ "models": ["a", "b", "c"], "from": [1000, 3000], "high": 300, "at": [[0, 500, 0], [0, 2000, 0, 90, 1, 255, 128, 0], [0, 2000, 0, 0, 3], [0, 5000, 0], [0, -2000, 0], [4000, 500, 0]] }]);
        read(&v, |p| Vec3::new(p[0], p[2], -p[1])).unwrap()
    }

    #[test]
    fn each_is_drawn_with_the_model_for_its_distance() {
        let view = ViewInfo::new(Vec3::ZERO, glam::camera::rh::view::look_at_mat4(Vec3::ZERO, -Vec3::Z, Vec3::Y));
        let mut out = Vec::new();
        draw(&all(), &Shown::default(), 0.0, &view, &mut out);
        let of = |n: &str| MeshKey::named(keys::mesh(kit_project::OWN, n));
        // the one behind and the one far to the side aren't there, and a large one keeps its first for longer
        assert_eq!(out.iter().map(|c| c.mesh.clone()).collect::<Vec<_>>(), ["a", "b", "a", "c"].map(of));
        assert_eq!(out[1].params.segments.as_ref().unwrap().prim[FADE_SEGMENT], Some([255, 128, 0, 255]));
        assert_eq!(out[1].transform.transform_point3(Vec3::ZERO), Vec3::new(0.0, 0.0, -2000.0));
    }

    /// How much of the second model is there, of 126.
    fn second(s: &[(usize, u8)]) -> i32 {
        s.iter().find(|s| s.0 == 1).map_or(0, |s| if s.1 >= 128 { (s.1 as i32 - 128).min(126) } else { 126 - s.1 as i32 })
    }

    /// What the first copy is drawn with as one goes from distance to distance, a frame of 0.05 s each.
    fn walk(k: &[Copies], shown: &mut Shown, far: impl IntoIterator<Item = f32>) -> Vec<Vec<(usize, u8)>> {
        far.into_iter()
            .map(|f| {
                let (eye, last) = (k[0].at[0].foot + Vec3::Z * f, shown.clock);
                let ended = shown.of.first().map(|of| second(&both(&of[0], 0.5, last).collect::<Vec<_>>()));
                shown.update(k, eye, -Vec3::Z, false, 0.05);
                // a frame's blending begins where the last one's ended
                let s = &shown.of[0][0];
                let begins = second(&both(s, 0.5, last).collect::<Vec<_>>());
                assert!((begins - ended.unwrap_or(begins)).abs() <= 1, "{ended:?} {begins}");
                both(s, 0.5, shown.clock).collect()
            })
            .collect()
    }

    fn fading() -> Vec<Copies> {
        let mut all = all();
        all.truncate(1);
        all
    }

    #[test]
    fn one_gives_way_to_the_next_in_half_a_second() {
        let (k, mut shown) = (fading(), Shown::default());
        assert_eq!(walk(&k, &mut shown, [500.0, 1079.0]), [[(0, 255)], [(0, 255)]]);
        // however far one goes in one frame, or stands still then
        let steps = walk(&k, &mut shown, [1081.0; 11]);
        for (n, s) in steps.iter().take(9).enumerate() {
            let [(0, a), (1, b)] = s[..] else { panic!("{s:?}") };
            assert!((a as f32 - (n + 1) as f32 * 12.6).abs() < 1.5 && b == a + 128, "{n}: {a} {b}");
        }
        assert_eq!(steps[10], [(1, 255)]);
        // and back only when it's a good deal nearer
        assert!(walk(&k, &mut shown, [1081.0, 1000.0, 921.0, 1079.0].repeat(5)).iter().all(|s| *s == [(1, 255)]));
        assert!(matches!(walk(&k, &mut shown, [919.0])[0][..], [(1, 11..=13), (0, 139..=141)]));
    }

    #[test]
    fn one_who_turns_back_meanwhile_sees_it_go_back() {
        let (k, mut shown) = (fading(), Shown::default());
        walk(&k, &mut shown, [500.0]);
        let there = walk(&k, &mut shown, [1100.0; 4]);
        let back = walk(&k, &mut shown, [900.0; 5]);
        let all: Vec<i32> = there.iter().chain(&back).map(|s| second(s)).collect();
        assert!(all.windows(2).all(|w| (w[0] - w[1]).abs() <= 14), "no jump: {all:?}");
        assert_eq!((back[3].len(), &back[4]), (1, &vec![(0, 255)]));
    }

    #[test]
    fn nothing_fades_after_a_cut_or_out_of_view() {
        let (k, mut shown) = (fading(), Shown::default());
        walk(&k, &mut shown, [500.0]);
        shown.update(&k, k[0].at[0].foot + Vec3::Z * 1500.0, -Vec3::Z, true, 0.05);
        assert_eq!(shown.of[0][0].was, 1);
        shown.update(&k, k[0].at[0].foot + Vec3::Z * 800.0, Vec3::Z, false, 0.05);
        assert_eq!((shown.of[0][0].now, shown.of[0][0].was), (0, 0));
    }

    #[test]
    fn they_fade_unless_told_not_to() {
        let of = |v: Value| read(&json!([v]), |p| Vec3::from(p)).unwrap()[0].fade;
        assert_eq!(of(json!({ "models": ["a"] })), Some(0.5));
        assert_eq!(of(json!({ "models": ["a"], "fade": 2 })), Some(2.0));
        assert_eq!(of(json!({ "models": ["a"], "fade": 0 })), None);
    }

    #[test]
    fn distances_go_with_the_models() {
        let no = json!([{ "models": ["a", "b"], "at": [] }]);
        assert!(read(&no, |p| Vec3::from(p)).unwrap_err().to_string().contains("\"from\""));
        assert!(read(&Value::Null, |p| Vec3::from(p)).unwrap().is_empty());
    }
}
