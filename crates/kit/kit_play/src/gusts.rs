//! Wind that comes in gusts across a part of a place, and pushes Link along: over a bridge, along a
//! ledge. The original pushes him the same way (`pushedSpeed` and `pushedYaw`, which its fans, its
//! currents and its conveyor floors set), but has no gusts.
//!
//! One hears and sees it coming for a second before it's strong. Behind something as tall as Link it
//! doesn't reach him.

use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::audio::sfx::SFX_FLAG;
use kit_world::flames::{chance, mote};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};


/// No actor of the original's.
const ID: i16 = 0x7E07;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "air/gusts",
        about: "wind that comes in gusts, and pushes Link the way it faces unless he stands behind something",
        settings: &[
            Setting::new("size", Kind::Size([400.0, 300.0, 400.0]), "how wide, high and deep the part of the place is over which it blows, standing on its spot and turned with it"),
            Setting::new("push", Kind::Number(0.0, 12.0, Some(3.0)), "how far it pushes him in an update at its strongest: he runs about 6 himself"),
            Setting::new("lasts", Kind::Number(0.5, 60.0, Some(2.0)), "for how many seconds it's strong"),
            Setting::new("rests", Kind::Number(0.5, 60.0, Some(4.0)), "for how many seconds it's still in between"),
            Setting::new("snow", Kind::YesNo(true), "whether it carries snow, by which one sees it"),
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
    init: Gusts::init,
}];

/// How many updates it takes to rise, and to die down.
const RISES: f32 = 20.0;
const FALLS: f32 = 14.0;
/// From how high up he feels it: over a low wall it still reaches him.
const FELT: f32 = 46.0;
/// How far up the wind something keeps it off him.
const LEE: f32 = 120.0;
/// How many streaks of snow it carries, and how far beyond its ends they're seen.
const STREAKS: u32 = 110;
const BEYOND: f32 = 130.0;
/// How fast it carries the snow at its strongest.
const CARRIES: f32 = 46.0;

struct Gusts {
    actor: Actor,
    size: [f32; 3],
    push: f32,
    lasts: f32,
    rests: f32,
    snow: bool,
    /// The way it blows.
    way: Vec2,
    /// In updates.
    age: f32,
    /// How far it has carried the snow so far.
    blown: f32,
    howls: Option<u16>,
}

/// How strong it is so many updates on, from 0 to 1. It begins at rest.
fn strength(age: f32, rests: f32, lasts: f32) -> f32 {
    let t = age % (rests + RISES + lasts + FALLS) - rests;
    if t <= 0.0 {
        0.0
    } else if t < RISES {
        (t / RISES).powi(2)
    } else if t < RISES + lasts {
        1.0
    } else {
        1.0 - (t - RISES - lasts) / FALLS
    }
}

impl Gusts {
    fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.room = -1;
        let s = &thing.settings;
        let yaw = actor.shape_rot.y as f32 * std::f32::consts::PI / 32768.0;
        Box::new(Gusts {
            actor,
            size: s.size("size"),
            push: s.number("push").unwrap_or(3.0) as f32,
            lasts: s.number("lasts").unwrap_or(2.0) as f32 * 20.0,
            rests: s.number("rests").unwrap_or(4.0) as f32 * 20.0,
            snow: s.yes("snow"),
            way: Vec2::new(yaw.sin(), yaw.cos()),
            age: 0.0,
            blown: 0.0,
            howls: play.assets.as_ref().and_then(|a| a.audio.sfx_id("NA_SE_EV_WIND_TRAP")),
        })
    }

    fn now(&self) -> f32 {
        strength(self.age, self.rests, self.lasts)
    }

    fn within(&self, p: Vec3, more: f32) -> bool {
        let d = p - self.actor.world_pos;
        let (ahead, aside) = (d.x * self.way.x + d.z * self.way.y, d.x * self.way.y - d.z * self.way.x);
        aside.abs() < self.size[0] * 0.5 + more && ahead.abs() < self.size[2] * 0.5 + more && (-more - 1.0..self.size[1] + more).contains(&d.y)
    }
}

impl ActorImpl for Gusts {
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
    fn update(&mut self, play: &mut PlayState) {
        self.age += 1.0;
        let now = self.now();
        self.blown += 5.0 + CARRIES * now;
        let Some(link) = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return };
        if now > 0.0 && self.within(link, 700.0)
            && let Some(id) = self.howls
        {
            self.actor.play_sfx_flagged(id & !SFX_FLAG);
        }
        // the first half of its rise only warns
        let push = self.push * ((now - 0.3) / 0.7).max(0.0);
        if push > 0.0 && self.within(link, 0.0) {
            let at = link + Vec3::Y * FELT;
            let from = at - Vec3::new(self.way.x, 0.0, self.way.y) * LEE;
            let sheltered = play.col.entity_line_test(at, from, true, false, false, false).is_some();
            let yaw = self.actor.shape_rot.y;
            if !sheltered && let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
                p.set_pushed(yaw, push);
            }
        }
    }
    fn draw(&self, _rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let now = self.now();
        if !self.snow || now <= 0.0 {
            return;
        }
        let back = view.billboard.transform_vector3(Vec3::Z);
        // Each is one mote drawn long: a streak; every other one is darker than snow, or nobody would see them in front of it. They fill what it blows through and a little on either side, so that one sees from
        // outside where it blows, and more of them are low down.
        let (ahead, aside) = (Vec3::new(self.way.x, 0.0, self.way.y), Vec3::new(self.way.y, 0.0, -self.way.x));
        let long = self.size[2] + 2.0 * BEYOND;
        for i in 0..STREAKS {
            let gone = (chance(i * 5 + 1) * long + self.blown * (0.7 + 0.6 * chance(i * 5 + 2))) % long;
            let there = (gone.min(long - gone) / BEYOND).min(1.0) * now;
            let high = chance(i * 5 + 4).powf(1.5) * self.size[1] + 6.0 * (self.age * 0.35 + i as f32).sin();
            let p = self.actor.world_pos + ahead * (gone - long * 0.5) + aside * ((chance(i * 5 + 3) - 0.5) * self.size[0]) + Vec3::Y * high;
            if there <= 0.02 || (p - view.eye).dot(back) > -60.0 {
                continue;
            }
            // and among them what it takes off the ground: broad, thin and low
            if i % 4 == 0 {
                out.xlu.push(mote(p - Vec3::Y * high * 0.6, 110.0 + 70.0 * chance(i * 5 + 5), [214, 224, 244], [176, 194, 228], (there * 120.0) as u8, view));
            }
            let (inner, outer) = if i % 2 == 0 { ([255; 3], [225, 235, 255]) } else { ([158, 180, 220], [126, 150, 204]) };
            let mut streak = mote(p, 1.0, inner, outer, (there * 230.0) as u8, view);
            let thin = back.cross(ahead).normalize_or(Vec3::Y) * (0.16 + 0.12 * chance(i * 5 + 6));
            streak.transform = Mat4::from_cols((ahead * (1.2 + 2.6 * now)).extend(0.0), thin.extend(0.0), back.extend(0.0), p.extend(1.0));
            out.xlu.push(streak);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rests_rises_blows_and_dies_down_again() {
        let at = |t: f32| strength(t, 80.0, 40.0);
        assert_eq!(at(0.0), 0.0);
        assert_eq!(at(79.0), 0.0);
        assert!(at(85.0) > 0.0 && at(85.0) < at(95.0));
        assert_eq!(at(110.0), 1.0);
        assert!(at(147.0) < 1.0 && at(147.0) > 0.0);
        // and from the beginning
        assert_eq!(at(154.0), 0.0);
        assert_eq!(at(154.0 + 110.0), 1.0);
    }
}
