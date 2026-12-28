//! Light on whoever comes near: a point light as the original's torches carry one (`kit_world::lights`),
//! without the torch. The original has no such thing. The rooms don't get any lighter by it, as they
//! don't from a torch: their light is painted on them.

use std::sync::Arc;

use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorImpl};
use kit_world::lights::{LIGHTS_BUFFER_SIZE, LightInfo, LightNode};
use kit_world::play::PlayState;
use kit_world::things::{Thing, ThingKind};

/// No actor of the original's.
const ID: i16 = 0x7E03;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "lights/lamp",
        about: "light on Link, people, enemies and things near it, such as a candle's; the room stays as it is. At most some 30 in a place",
        settings: &[
            Setting::new("color", Kind::Color([255, 200, 130]), "its colour; darker is weaker"),
            Setting::new("reach", Kind::Number(1.0, 3000.0, Some(250.0)), "how far it reaches, weaker towards the end"),
            Setting::new("flickers", Kind::YesNo(true), "as a flame does; no: it's steady"),
        ],
        facts: &[],
        acts: &[],
    },
    id: ID,
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: Lamp::init,
}];

pub struct Lamp {
    actor: Actor,
    color: [u8; 3],
    reach: i16,
    flickers: bool,
    node: Option<LightNode>,
    /// Where each one is in its flickering.
    turn: f32,
}

impl Lamp {
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let s = &thing.settings;
        let at = actor.world_pos;
        let (color, reach) = (s.color("color"), s.number("reach").unwrap_or(250.0) as i16);
        let node = play.light_ctx.insert_light(LightInfo::point_no_glow(at.x as i16, at.y as i16, at.z as i16, color, reach));
        if node.is_none() {
            let said = format!("{}: a place has room for {LIGHTS_BUFFER_SIZE} lights, with Navi's and the torches'; this one stays dark", thing.name);
            if !play.troubles.contains(&said) {
                println!("{said}");
                play.troubles.push(said);
            }
        }
        Box::new(Lamp { color, reach, flickers: s.yes("flickers"), node, turn: at.x * 0.37 + at.z * 0.61, actor })
    }
}

impl ActorImpl for Lamp {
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
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.node.take());
    }
    fn update(&mut self, play: &mut PlayState) {
        let mut bright = 1.0;
        if self.flickers {
            self.turn += 0.21;
            let t = self.turn;
            bright = 0.86 + 0.07 * (t * 1.7).sin() + 0.07 * (t * 4.3).sin() * (t * 0.6).sin();
        }
        let at = self.actor.world_pos;
        let color = self.color.map(|c| (c as f32 * bright) as u8);
        play.light_ctx.set_info(self.node, LightInfo::point_no_glow(at.x as i16, at.y as i16, at.z as i16, color, self.reach));
    }
}
