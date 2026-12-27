//! Soil for bugs: `Obj_Makekinsuta` (`ovl_Obj_Makekinsuta/z_obj_makekinsuta.c`), the soft soil a bug
//! let out of a bottle nearby digs into (`En_Insect`). 60 frames after one is in it (longer while
//! Link is in a cutscene, or dead), whatever waits for `fed` comes: in the original, a Gold Skulltula.
//!
//! There's nothing of it to see: the soil is the ground's, or a plant's.

use std::sync::Arc;

use kit_project::{Fact, Prefab};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl};
use kit_world::play::PlayState;
use kit_world::things::{Thing, ThingKind};

use crate::player::{STATE1_7, STATE1_29};

/// `ACTOR_OBJ_MAKEKINSUTA` (`actor_table.h`: 0x01CF).
pub const ACTOR_OBJ_MAKEKINSUTA: i16 = 0x01CF;

const FED: Fact = Fact::new("fed", "Link's bugs have dug into it since he came");

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "ground/bug_soil",
        about: "soil that bugs let out of a bottle within 80 of it dig into: something else can come then, a Gold Skulltula out of the ground, say. There's nothing to see of it",
        settings: &[],
        facts: &[FED],
        acts: &[],
    },
    id: ACTOR_OBJ_MAKEKINSUTA,
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: "gameplay_keep",
    needs: &[],
    look: 0,
    init: ObjMakekinsuta::init,
}];

/// The frames `func_80B98320` counts once a bug is in.
pub const SPAWN_DELAY: i16 = 60;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80B98320`: waiting for a bug, then the count.
    Func80B98320,
    /// `ObjMakekinsuta_DoNothing`: it's fed.
    DoNothing,
}

pub struct ObjMakekinsuta {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub action: Action,
    /// `timer`: frames since a bug came (0 while none).
    pub timer: i16,
    /// `unk_152`: a bug is in the soil. Written by `En_Insect` (`z_en_insect.c`): a released bug
    /// finds the nearest soil in its room within 80 (`EnInsect_TryFindNearbySoil`, its
    /// `soilActor`), walks to it and digs in (`EnInsect_Dig`); at the dig's end, within 8 of the
    /// soil, it sets `soilActor->unk_152 = 1`.
    pub unk_152: i16,
}

/// `func_8002DEEC` (`z_actor.c`): Link dead (`PLAYER_STATE1_DEAD`), in `PLAYER_STATE1_29`, or in
/// a cutscene action (`csAction != PLAYER_CSACTION_NONE`).
pub fn func_8002deec(play: &PlayState) -> bool {
    let Some(p) = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()) else { return false };
    p.state_flags1() & (STATE1_7 | STATE1_29) != 0 || p.cs_mode() != 0
}

impl ObjMakekinsuta {
    /// `ObjMakekinsuta_Init`.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        play.set_thing_fact(&thing, FED.name, false);
        Box::new(ObjMakekinsuta { actor, thing, action: Action::Func80B98320, timer: 0, unk_152: 0 })
    }

    /// `func_80B98320`.
    fn func_80b98320(&mut self, play: &mut PlayState) {
        if self.unk_152 != 0 {
            if self.timer >= SPAWN_DELAY && !func_8002deec(play) {
                play.set_thing_fact(&self.thing, FED.name, true);
                self.action = Action::DoNothing;
            } else {
                self.timer = self.timer.wrapping_add(1);
            }
        } else {
            self.timer = 0;
        }
    }
}

impl ActorImpl for ObjMakekinsuta {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn takes_bugs(&self, _play: &PlayState) -> Option<bool> {
        Some(true)
    }
    fn bugs_dug_in(&mut self) {
        self.unk_152 = 1;
    }
    fn unseen(&self) -> bool {
        true
    }
    /// `ObjMakekinsuta_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Func80B98320 => self.func_80b98320(play),
            Action::DoNothing => {}
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
