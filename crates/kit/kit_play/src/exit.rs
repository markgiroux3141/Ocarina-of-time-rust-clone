//! The way out of a place: a box that takes Link to another once he's in it. He runs on as the screen
//! darkens, as over a floor that leads out in the original, where the way is written into the
//! ground's collision.
//!
//! It counts only once he has been outside it, so that he can come in at a spawn that's inside.

use std::sync::Arc;

use eng_math::{cos_s, sin_s};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_SWITCH, ActorImpl};
use kit_world::play::PlayState;
use kit_world::things::{Thing, ThingKind};

use crate::helpers::player_pos;

/// No actor of the original's.
const ID: i16 = 0x7E01;

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "exits/box",
        about: "a way out: walking into the box leads to another place",
        settings: &[
            Setting::new("to", Kind::Way, "where it leads: a place, or place.spawn").needed(),
            Setting::new("size", Kind::Size([200.0, 200.0, 100.0]), "how wide, high and deep the box is, standing on its spot"),
        ],
        facts: &[],
        acts: &[],
    },
    id: ID,
    category: ACTORCAT_SWITCH,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: Exit::init,
}];

pub struct Exit {
    pub actor: Actor,
    /// Link has been outside it.
    pub armed: bool,
    size: [f32; 3],
    thing: Arc<Thing>,
}

impl Exit {
    pub fn init(actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        Box::new(Exit { actor, armed: false, size: thing.settings.size("size"), thing })
    }

    fn holds_link(&self, play: &PlayState) -> bool {
        let d = player_pos(play) - self.actor.world_pos;
        let (s, c) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let (across, through) = (d.x * c - d.z * s, d.x * s + d.z * c);
        let [w, h, depth] = self.size;
        across.abs() < w / 2.0 && through.abs() < depth / 2.0 && (-1.0..h).contains(&d.y)
    }
}

impl ActorImpl for Exit {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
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
        if !self.holds_link(play) {
            self.armed = true;
        } else if self.armed {
            play.way_out = self.thing.way("to");
        }
    }
}
