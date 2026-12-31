//! Snow that falls round whoever looks. The original's (`Object_Kankyo` with its snow, before the Ice
//! Cavern and in Kakariko's ending) is 64 flakes that belong to a cutscene's or a scene's weather.
//!
//! As with `embers.rs`, where each is follows from the frame's number and the box round the camera it
//! wraps in. `size` keeps it out of what has a roof.

use std::sync::Arc;

use glam::{Vec2, Vec3};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::flames::{chance, mote};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

/// No actor of the original's.
const ID: i16 = 0x7E06;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "air/snow",
        about: "snow that falls all round",
        settings: &[
            Setting::new("count", Kind::Number(0.0, 600.0, Some(240.0)), "how many flakes there are round whoever looks; a quarter of them can be seen at once"),
            Setting::new("size", Kind::Size([20000.0, 20000.0, 20000.0]), "how wide, high and deep the part of the place is in which it falls, standing on its spot"),
            Setting::new("wind", Kind::Number(0.0, 30.0, Some(3.0)), "how far the wind carries it in an update, the way it faces"),
        ],
        facts: &[],
        acts: &[],
    },
    id: ID,
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: Snow::init,
}];

/// The box they're in, about the camera.
const BOX: Vec3 = Vec3::new(1000.0, 640.0, 1000.0);

struct Snow {
    actor: Actor,
    count: u32,
    size: [f32; 3],
    /// How far it's carried in an update, east and south.
    wind: Vec2,
}

impl Snow {
    fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.room = -1;
        let s = &thing.settings;
        let way = actor.shape_rot.y as f32 * std::f32::consts::PI / 32768.0;
        let wind = Vec2::new(way.sin(), way.cos()) * s.number("wind").unwrap_or(3.0);
        Box::new(Snow { actor, count: s.number("count").unwrap_or(240.0) as u32, size: s.size("size"), wind })
    }

    /// Whether it falls there.
    fn open(&self, p: Vec3) -> bool {
        let d = p - self.actor.world_pos;
        d.x.abs() < self.size[0] * 0.5 && d.z.abs() < self.size[2] * 0.5 && (0.0..self.size[1]).contains(&d.y)
    }
}

/// The `i`th at frame `t`: where, and how much of it there is, from 0 to 1.
fn flake(i: u32, t: f32, wind: Vec2, eye: Vec3) -> (Vec3, f32) {
    let c = |k: u32| chance(i * 7 + k);
    let falls = 3.2 + 2.4 * c(3);
    let sway = Vec3::new((t * 0.051 + c(4) * 6.3).sin(), 0.0, (t * 0.043 + c(5) * 6.3).cos()) * (8.0 + 16.0 * c(6));
    let blown = wind * (t * (0.7 + 0.6 * c(3)));
    let p = Vec3::new(c(0), c(1), c(2)) * BOX + Vec3::new(blown.x, -falls * t, blown.y) + sway;
    let q = (p - eye + BOX * 0.5).rem_euclid(BOX) - BOX * 0.5;
    (eye + q, (1.0 - (q / (BOX * 0.5)).abs().max_element()).clamp(0.0, 0.2) / 0.2)
}

impl ActorImpl for Snow {
    fn name(&self) -> &'static str {
        KINDS[0].prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn update(&mut self, _play: &mut PlayState) {}
    fn draw(&self, _rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let back = view.billboard.transform_vector3(Vec3::Z);
        for i in 0..self.count {
            let (p, there) = flake(i, play.gameplay_frames as f32, self.wind, view.eye);
            if there > 0.02 && (p - view.eye).dot(back) < -90.0 && self.open(p) {
                out.xlu.push(mote(p, 2.5 + 3.5 * chance(i * 7 + 9), [255; 3], [225, 235, 255], (there * 235.0) as u8, view));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flake_falls_with_the_wind_and_stays_put_as_the_camera_moves() {
        let wind = Vec2::new(4.0, 0.0);
        let mut right = 0;
        for i in 0..50 {
            let (a, _) = flake(i, 10.0, wind, Vec3::ZERO);
            let (b, _) = flake(i, 11.0, wind, Vec3::ZERO);
            let (c, _) = flake(i, 10.0, wind, Vec3::new(3.0, 0.0, -2.0));
            right += (a.distance(c) < 0.01 && b.y < a.y && b.x > a.x) as u32;
        }
        // but for the few that wrap round just then
        assert!(right > 40, "{right}");
    }
}
