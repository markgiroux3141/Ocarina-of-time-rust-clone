//! `Bg_Haka_Megane` (`ovl_Bg_Haka_Megane/z_bg_haka_megane.c`): the false walls and floors, and the
//! hidden platforms, of the Bottom of the Well (`object_hakach_objects`, types 0 to 2) and the
//! Shadow Temple (`object_haka_objects`, 3 to 12): one model a room.
//!
//! What it does is the room's (`roomCtx.curRoom.lensMode`), not its type's:
//!
//! - **A room whose Lens hides** (`LENS_MODE_HIDE_ACTORS`): it's a false one, drawn and solid until
//!   the Lens is on, when it's gone from the Lens's circle and Link walks through it
//!   (`BgHakaMegane_UpdateState`). Types 2, 5, 8, 10 and 12 have no collision of their own.
//! - **A room whose Lens shows** (`LENS_MODE_SHOW_ACTORS`): it's seen only through the Lens
//!   (`BgHakaMegane_DoNothing`), and has no collision: the room's own floors are there unseen.
//!
//! Type 0 also draws the well's blood (`gBotwBloodSplatterDL`), Lens or not.
//!
//! The whole overlay is ported.
//!
//! The original's: the Bottom of the Well: rooms 0 (0), 3 (1) and 5 (2); the Shadow Temple: room 0
//! (3, five times), 2 (4, 4, 6), 3 (5), 5 (6), 6 (7), 9 (8), 10 (9), 11 (12), 15 (10) and 18 (11).
//!
//! Params: `type`, the whole params (0 to 12).
//! Flags: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::lens::LENS_MODE_SHOW_ACTORS;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_MEGANE` (`actor_table.h`: 0x00AE).
pub const ACTOR_BG_HAKA_MEGANE: i16 = 0x00AE;

/// `Bg_Haka_Megane_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_HAKA_MEGANE,
    name: "Bg_Haka_Megane",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_REACT_TO_LENS,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `BgHakaMeganeType`.
pub const TYPE: Field = Field::whole(
    "type",
    Kind::Named(&[
        (0, "the Well's room 0: false walls and floors, and the blood"),
        (1, "the Well's room 3: three false floors"),
        (2, "the Well's room 5: a hidden platform"),
        (3, "a false crypt wall with a glowing skull"),
        (4, "a false wall with a strange face"),
        (5, "the temple's room 3: hidden platforms"),
        (6, "the temple's room 5: false walls"),
        (7, "the temple's room 6: a false floor"),
        (8, "the temple's room 9: hidden platforms"),
        (9, "the temple's room 10: a false wall"),
        (10, "the temple's room 15: hidden walls"),
        (11, "the temple's room 18: a false wall"),
        (12, "the temple's room 11: hidden objects"),
    ]),
    "which room's model",
);

/// Bg_Haka_Megane's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    // Without it, it's gone at once.
    objects: &[ObjectNeed::new(OBJECT_WELL).when("type", &[0, 1, 2]), ObjectNeed::new(OBJECT).when("type", &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12])],
    texts: &[],
};

/// `sDLists`, `sCollisionHeaders`, by type.
pub const MODELS: [(&str, Option<&str>); 13] = [
    ("gBotwRoom0FakeWallsAndFloorsDL", Some("gBotwRoom0FakeWallsAndFloorsCol")),
    ("gBotwRoom3ThreeFakeFloorsDL", Some("gBotwRoom3ThreeFakeFloorsCol")),
    ("gBotwRoom5HiddenPlatformDL", None),
    ("gShadowTempleFakeCryptWallGlowingSkullDL", Some("gShadowTempleFakeCryptWallGlowingSkullCol")),
    ("gShadowTempleFakeWallStrangeFaceDL", Some("gShadowTempleFakeWallStrangeFaceCol")),
    ("gShadowTempleRoom3HiddenPlatformsDL", None),
    ("gShadowTempleRoom5FakeWallsDL", Some("gShadowTempleRoom5FakeWallsCol")),
    ("gShadowTempleRoom6FakeFloorDL", Some("gShadowTempleRoom6FakeFloorCol")),
    ("gShadowTempleRoom9HiddenPlatformsDL", None),
    ("gShadowTempleRoom10FakeWallDL", Some("gShadowTempleRoom10FakeWallCol")),
    ("gShadowTempleRoom15HiddenWallsDL", None),
    ("gShadowTempleRoom18FakeWallDL", Some("gShadowTempleRoom18FakeWallCol")),
    ("gShadowTempleRoom11HiddenObjectsDL", None),
];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaMegane_WaitForObject`.
    WaitForObject,
    /// `BgHakaMegane_UpdateState`: false.
    UpdateState,
    /// `BgHakaMegane_DoNothing`: hidden.
    DoNothing,
}

pub struct BgHakaMegane {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub required_object_slot: Option<usize>,
}

impl BgHakaMegane {
    pub fn ty(&self) -> usize {
        TYPE.get(self.actor.params).clamp(0, 12) as usize
    }
    fn object(&self) -> &'static str {
        if self.ty() < 3 { OBJECT_WELL } else { OBJECT }
    }

    /// `BgHakaMegane_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let mut this = BgHakaMegane { actor, bg: BG_ACTOR_MAX, action: Action::WaitForObject, required_object_slot: None };
        this.required_object_slot = play.object_ctx.get_index(if this.ty() < 3 { OBJECT_HAKACH_OBJECTS } else { OBJECT_HAKA_OBJECTS });
        if this.required_object_slot.is_none() {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `BgHakaMegane_WaitForObject`.
    fn wait_for_object(&mut self, play: &mut PlayState) {
        if !self.required_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            return;
        }
        self.actor.obj_bank_index = self.required_object_slot;
        if play.room_ctx.cur.lens_mode != LENS_MODE_SHOW_ACTORS {
            self.action = Action::UpdateState;
            if let (_, Some(col)) = MODELS[self.ty()] {
                self.bg = set_bg_actor(play, &self.actor, self.object(), col, 0);
            }
        } else {
            self.action = Action::DoNothing;
        }
    }
}

impl ActorImpl for BgHakaMegane {
    actor_base!();
    dyna_base!();

    /// `BgHakaMegane_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForObject => self.wait_for_object(play),
            Action::UpdateState => {
                let lens = play.actors.lens_active;
                if lens {
                    self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
                } else {
                    self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
                }
                play.col.dyna.set_collision_disabled(self.bg, lens);
            }
            Action::DoNothing => {}
        }
    }

    /// `BgHakaMegane_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.action == Action::WaitForObject {
            return;
        }
        let dl = MODELS[self.ty()].0;
        if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 {
            draw_xlu(out, self.object(), dl, rs);
        } else {
            draw_opa(out, self.object(), dl, rs);
        }
        if self.ty() == 0 {
            draw_xlu(out, OBJECT_WELL, "gBotwBloodSplatterDL", rs);
        }
    }
}
