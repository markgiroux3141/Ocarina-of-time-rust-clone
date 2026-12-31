//! Fire and smoke that belong to a place or a model (`level.json`'s `flames`), and need no thing of
//! their own each.
//!
//! A flame is the original's (`gEffFire1DL`, as torches have it): one card turned to the camera about
//! its foot, on which two pictures slide over each other. What the original doesn't do, and a big fire
//! needs: one with more than one tongue has them side by side, each at its own point of the picture, and
//! each stretches, narrows and leans a little, never two alike. Smoke is a string of the original's
//! puffs of dust (`gEffDustDL`), which grow and thin out as they rise.
//!
//! All of it follows from the frame's number and the place, so nothing is kept between frames.

use anyhow::{Result, bail};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use serde_json::Value;

use crate::effect::{SEG_COLOR, colored, en_fire::flame_draw};
use crate::pack::keys;
use crate::play::ViewInfo;

/// `gEffFire1DL`'s card, which stands on its foot.
const CARD_HALF_WIDTH: f32 = 4000.0;
const CARD_HEIGHT: f32 = 16000.0;
/// How much of the card the flame itself fills, across and up.
const FILLS: (f32, f32) = (0.70, 0.56);
/// `gEffDustDL`'s, about its middle.
const PUFF_HALF: f32 = 19.5;
/// The puffs a column of smoke has.
const PUFFS: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    /// The colour in the middle and at the edge, and how many tongues.
    Fire { inner: [u8; 3], outer: [u8; 3], tongues: u8 },
    /// Its colour, how thick it is at first (0 to 255), and which way it's blown over its whole rise.
    Smoke { color: [u8; 3], thick: u8, drift: [f32; 2] },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Flame {
    /// The middle of its foot.
    pub at: Vec3,
    pub high: f32,
    pub wide: f32,
    pub room: u8,
    pub what: What,
}

fn color(v: &Value, or: [u8; 3]) -> Result<[u8; 3]> {
    let Some(s) = v.as_str() else { return Ok(or) };
    match s.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()) {
        Some(n) => Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8]),
        None => bail!("a flame's colour is written \"#ffff00\", not \"{s}\""),
    }
}

/// `level.json`'s `flames`. `game` turns the builder's axes into the game's.
pub fn read(v: &Value, game: fn([f32; 3]) -> Vec3) -> Result<Vec<Flame>> {
    let Some(all) = v.as_array() else { return Ok(Vec::new()) };
    let number = |f: &Value, key: &str, or: f32| f[key].as_f64().map_or(or, |n| n as f32);
    all.iter()
        .map(|f| {
            let Some(at) = f["at"].as_array().filter(|a| a.len() == 3) else { bail!("a flame has no \"at\"") };
            let at = game([0, 1, 2].map(|k| at[k].as_f64().unwrap_or(0.0) as f32));
            let high = number(f, "high", 40.0);
            let what = match f["kind"].as_str().unwrap_or("fire") {
                "fire" => What::Fire { inner: color(&f["inner"], [255, 255, 0])?, outer: color(&f["outer"], [255, 0, 0])?, tongues: f["tongues"].as_u64().unwrap_or(1).clamp(1, 9) as u8 },
                "smoke" => What::Smoke { color: color(&f["inner"], [70, 64, 62])?, thick: number(f, "thick", 200.0) as u8, drift: [0, 1].map(|k| f["drift"][k].as_f64().unwrap_or(0.0) as f32) },
                k => bail!("a flame's kind is \"fire\" or \"smoke\", not \"{k}\""),
            };
            Ok(Flame { at, high, wide: number(f, "wide", high * 0.55), room: f["room"].as_u64().unwrap_or(0) as u8, what })
        })
        .collect()
}

/// A number from 0 to 1 that's always the same for the same `n`.
pub fn chance(n: u32) -> f32 {
    let n = n.wrapping_mul(0x9E37_79B1);
    let n = (n ^ (n >> 15)).wrapping_mul(0x85EB_CA77);
    ((n ^ (n >> 13)) & 0xFFFF) as f32 / 65536.0
}

/// Draws those of `flames` that can be seen. `of`: where what they belong to stands.
pub fn draw<'a>(flames: impl Iterator<Item = &'a Flame>, of: Mat4, frames: u32, view: &ViewInfo, xlu: &mut Vec<DrawCmd>) {
    // the way out of the screen, and to its right
    let (back, right) = (view.billboard.transform_vector3(Vec3::Z), view.billboard.transform_vector3(Vec3::X));
    let turned = Mat4::from_rotation_y(back.x.atan2(back.z));
    let grows = of.transform_vector3(Vec3::Y).length();
    let mut seen: Vec<(f32, DrawCmd)> = Vec::new();
    for f in flames {
        let at = of.transform_point3(f.at);
        let (high, wide) = (f.high * grows, f.wide * grows);
        // behind the camera
        if (at - view.eye).dot(back) > high + wide {
            continue;
        }
        let seed = (at.x.to_bits() ^ at.z.to_bits().rotate_left(11) ^ at.y.to_bits().rotate_left(21)).wrapping_mul(0x27D4_EB2F);
        match f.what {
            What::Fire { inner, outer, tongues } => {
                let n = tongues.max(1) as u32;
                for i in 0..n {
                    let c = |k: u32| chance(seed.wrapping_add(i * 16 + k));
                    let t = frames as f32 + c(0) * 400.0;
                    // the tallest in the middle; neighbours overlap by half
                    let across = if n == 1 { 0.0 } else { (i as f32 / (n - 1) as f32 - 0.5) * 2.0 };
                    let each = if n == 1 { wide } else { wide / (n as f32 * 0.5 + 0.5) };
                    let tall = high * (1.0 - 0.34 * across.abs() * (0.6 + 0.4 * c(1))) * if n > 1 { 0.86 + 0.28 * c(2) } else { 1.0 };
                    // it leaps and sinks, and thins as it leaps
                    let leap = 0.09 * (t * (0.31 + 0.1 * c(3))).sin() + 0.07 * (t * (0.73 + 0.2 * c(4))).sin();
                    let lean = 0.05 * (t * (0.17 + 0.06 * c(5))).sin() + 0.03 * (t * 0.53).sin();
                    let foot = at + right * (across * (wide - each) * 0.5) + back * ((c(6) - 0.5) * each * 0.3);
                    let flip = if c(7) < 0.5 { -1.0 } else { 1.0 };
                    let size = Vec3::new(flip * each * (1.0 - leap * 0.6) / (2.0 * CARD_HALF_WIDTH * FILLS.0), tall * (1.0 + leap) / (CARD_HEIGHT * FILLS.1), 1.0);
                    let m = Mat4::from_translation(foot) * turned * Mat4::from_rotation_z(lean) * Mat4::from_scale(size);
                    // `flameTexScroll * -20`, from where this one is in it
                    let up = (frames.wrapping_mul(18 + (c(8) * 5.0) as u32)).wrapping_add((c(9) * 512.0) as u32).wrapping_neg() & 0x1FF;
                    seen.push(((foot - view.eye).dot(back), flame_draw("EffectSs/fire/1", m, [inner[0], inner[1], inner[2], 255], [outer[0], outer[1], outer[2], 0], up)));
                }
            }
            What::Smoke { color, thick, drift } => {
                for i in 0..PUFFS {
                    let slow = 90.0 + 40.0 * chance(seed);
                    let t = (frames as f32 / slow + (i as f32 + chance(seed.wrapping_add(i))) / PUFFS as f32).fract();
                    let sway = (t * 5.0 + i as f32 * 2.1).sin() * wide * 0.35 * t;
                    let p = at + Vec3::new(drift[0] * grows * t * t + sway, high * t, drift[1] * grows * t * t);
                    let size = wide * (0.6 + 1.5 * t) / PUFF_HALF * 0.5;
                    let a = thick as f32 * (t * 7.0).min(1.0) * (1.0 - t);
                    let turn = Mat4::from_rotation_z(chance(seed.wrapping_add(i + 40)) * 6.28 + t * 1.6);
                    let m = Mat4::from_translation(p) * view.billboard * turn * Mat4::from_scale(Vec3::new(size, size, 1.0));
                    let c = [color[0], color[1], color[2]];
                    seen.push(((p - view.eye).dot(back), colored("EffectSs/dust/0/1", m, SEG_COLOR, [c[0], c[1], c[2], a as u8], [c[0] / 2, c[1] / 2, c[2] / 2, 0])));
                }
            }
        }
    }
    // the furthest first: they're seen through
    seen.sort_by(|a, b| a.0.total_cmp(&b.0));
    xlu.extend(seen.into_iter().map(|(_, mut c)| {
        c.params.together = true;
        c
    }));
}

/// One bright speck at `p`, `size` across with its glow: an ember.
pub fn speck(p: Vec3, size: f32, rgb: [u8; 3], alpha: u8, view: &ViewInfo) -> DrawCmd {
    mote(p, size, [255, 165, 50], rgb, alpha, view)
}

/// The same with a middle of its own colour.
pub fn mote(p: Vec3, size: f32, middle: [u8; 3], rgb: [u8; 3], alpha: u8, view: &ViewInfo) -> DrawCmd {
    /// `Object_Kankyo`'s mote of light, 32 across: its middle takes the one colour, its edge the other.
    const SEG: u8 = 0x0E;
    let mut sv = SegmentValues::default();
    sv.prim[SEG as usize] = Some([middle[0], middle[1], middle[2], alpha]);
    sv.env[SEG as usize] = Some([rgb[0], rgb[1], rgb[2], alpha]);
    let m = Mat4::from_translation(p) * view.billboard * Mat4::from_scale(Vec3::splat(size / 32.0));
    DrawCmd { mesh: MeshKey::named(keys::bake("Object_Kankyo/dust_mote")), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), together: true, ..Default::default() } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn seen_from(z: f32) -> Vec<DrawCmd> {
        let eye = Vec3::new(0.0, 20.0, z);
        let view = ViewInfo::new(eye, glam::camera::rh::view::look_at_mat4(eye, Vec3::new(0.0, 20.0, z - 100.0), Vec3::Y));
        let v = json!([{ "at": [0, 0, 5], "high": 40, "tongues": 3 }, { "at": [10, 0, 5], "high": 90, "kind": "smoke" }]);
        let f = read(&v, |p| Vec3::new(p[0], p[2], -p[1])).unwrap();
        assert_eq!((f[0].at, f[0].wide), (Vec3::new(0.0, 5.0, 0.0), 22.0));
        let mut out = Vec::new();
        draw(f.iter(), Mat4::IDENTITY, 100, &view, &mut out);
        out
    }

    #[test]
    fn a_fire_faces_the_camera_and_stands_on_its_foot() {
        let d = seen_from(300.0);
        assert_eq!(d.len(), 3 + PUFFS as usize);
        for c in d.iter().filter(|c| c.mesh == MeshKey::named(keys::bake("EffectSs/fire/1"))) {
            let foot = c.transform.transform_point3(Vec3::ZERO);
            assert!((foot.y - 5.0).abs() < 0.01 && foot.x.abs() < 12.0, "{foot}");
            let top = c.transform.transform_point3(Vec3::Y * CARD_HEIGHT);
            assert!(top.y > 35.0 && top.y < 105.0, "{top}");
        }
    }

    #[test]
    fn a_model_may_be_nothing_but_a_fire() {
        let dir = std::env::temp_dir().join(format!("oot_only_a_fire_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let level = json!({ "name": "candle", "cameras": [], "materials": [], "objects": [], "surfaces": ["stone"], "start": [0, 0, 0],
            "problems": [], "rim": [0, 0], "flames": [{ "at": [0, 0, -2], "high": 15, "wide": 7.5 }] });
        std::fs::write(dir.join("level.json"), level.to_string()).unwrap();
        let m = crate::place_model::read(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(m.unwrap().flames.len(), 1);
    }

    #[test]
    fn whats_behind_the_camera_isnt_drawn() {
        assert!(seen_from(-300.0).is_empty());
    }

    #[test]
    fn a_colour_that_isnt_one_is_said() {
        assert!(read(&json!([{ "at": [0, 0, 0], "inner": "yellow" }]), |p| p.into()).is_err());
        assert!(read(&json!([{ "high": 3 }]), |p| p.into()).is_err());
    }
}
