//! Glowing specks that rise in hot air, all round whoever looks. The original has none that stay in a
//! place: its motes of light (`Object_Kankyo`) drift, and gather round Link.
//!
//! Where each is follows from the frame's number, and from the box round the camera they wrap in, so
//! they stay where they are in the place as the camera moves.

use std::sync::Arc;

use glam::Vec3;
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::flames::{chance, speck};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

/// No actor of the original's.
const ID: i16 = 0x7E05;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "air/embers",
        about: "glowing specks that rise in the air all round, as over a great fire",
        settings: &[
            Setting::new("count", Kind::Number(0.0, 600.0, Some(200.0)), "how many there are round whoever looks; a quarter of them can be seen at once"),
            Setting::new("color", Kind::Color([255, 90, 20]), "their colour"),
            Setting::new("reach", Kind::Number(0.0, 32000.0, Some(0.0)), "how far from it they still rise, thinner towards the end; 0: all over the place"),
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
    init: Embers::init,
}];

/// The box they're in, about the camera.
const BOX: Vec3 = Vec3::new(1100.0, 700.0, 1100.0);

struct Embers {
    actor: Actor,
    count: u32,
    color: [u8; 3],
    reach: f32,
}

impl Embers {
    fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.room = -1;
        let s = &thing.settings;
        Box::new(Embers { actor, count: s.number("count").unwrap_or(200.0) as u32, color: s.color("color"), reach: s.number("reach").unwrap_or(0.0) })
    }
}

/// The `i`th at frame `t`: where, and how bright, from 0 to 1.
fn ember(i: u32, t: f32, eye: Vec3) -> (Vec3, f32) {
    let c = |k: u32| chance(i * 7 + k);
    let rises = 1.6 + 2.6 * c(3);
    let sway = Vec3::new((t * 0.043 + c(4) * 6.3).sin(), 0.0, (t * 0.037 + c(5) * 6.3).cos()) * (14.0 + 26.0 * c(6));
    let p = Vec3::new(c(0), c(1), c(2)) * BOX + Vec3::Y * (rises * t) + sway;
    let q = (p - eye + BOX * 0.5).rem_euclid(BOX) - BOX * 0.5;
    // they come and go at the box's edges, and glimmer
    let edge = (1.0 - (q / (BOX * 0.5)).abs().max_element()).clamp(0.0, 0.2) / 0.2;
    (eye + q, edge * (0.65 + 0.35 * (t * (0.3 + 0.3 * c(2)) + c(0) * 6.3).sin()))
}

impl ActorImpl for Embers {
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
            let (p, mut bright) = ember(i, play.gameplay_frames as f32, view.eye);
            if self.reach > 0.0 {
                bright *= (1.5 - 1.5 * p.distance(self.actor.world_pos) / self.reach).clamp(0.0, 1.0);
            }
            if bright > 0.02 && (p - view.eye).dot(back) < -20.0 {
                let size = 5.0 + 8.0 * ((i * 37 % 100) as f32 / 100.0);
                // now and then one flares up yellow, as Volvagia's do
                let flares = (play.gameplay_frames as u32 / 2 + i * 5) % 7 == 0;
                let rgb = if flares { [255, 220, 90] } else { self.color };
                out.xlu.push(speck(p, size, rgb, (bright * 255.0) as u8, view));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ember_rises_and_stays_put_as_the_camera_moves() {
        let mut moved = 0;
        for i in 0..50 {
            let (a, _) = ember(i, 10.0, Vec3::ZERO);
            let (b, _) = ember(i, 11.0, Vec3::ZERO);
            let (c, _) = ember(i, 10.0, Vec3::new(3.0, 0.0, -2.0));
            if a.distance(c) < 0.01 {
                moved += (b.y > a.y) as u32;
            }
        }
        // but for the few that wrap round just then
        assert!(moved > 40, "{moved}");
    }
}
