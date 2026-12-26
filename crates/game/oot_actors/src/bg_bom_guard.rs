//! `Bg_Bom_Guard` (`ovl_Bg_Bom_Guard/z_bg_bom_guard.c`): the Bombchu Bowling Alley's fence nobody
//! sees (`gBowlingBgBomGuardCol`): it keeps Link off the lane while a game runs.
//!
//! Each frame, with the game paid for (`EnBomBowlMan.gameStartStatus`) and the camera's eye more than
//! 110 up or down, it stands at 0; else it's 200 under the floor.
//!
//! The whole overlay is ported (`sREG(64)`, a debug register, is 0).
//!
//! **@bug (game)**: `fabsf(eye.x) > -20.0f` is always true; only the eye's height counts.
//!
//! Params: `params` whole unused (0xFFFF in the alley).
//! Flags: none.

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_bowl_wall::OBJECT;
use crate::en_bom_bowl_man::{EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE, EnBomBowlMan, find_bowling_girl};

/// `ACTOR_BG_BOM_GUARD` (`actor_table.h`: 0x01A5).
pub const ACTOR_BG_BOM_GUARD: i16 = 0x01A5;

/// `Bg_Bom_Guard_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_BOM_GUARD, name: "Bg_Bom_Guard", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// Bg_Bom_Guard's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct BgBomGuard {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub is_active: bool,
}

fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

impl BgBomGuard {
    /// `BgBomGuard_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::ONE;
        let mut this = BgBomGuard { actor, bg: BG_ACTOR_MAX, is_active: false };
        if let Some(h) = crate::obj_kibako2::load_collision(play, OBJECT, "gBowlingBgBomGuardCol") {
            this.bg = play.col.dyna.set_bg_actor(h, source(&this.actor), 0);
        }
        Box::new(this)
    }
}

impl ActorImpl for BgBomGuard {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `BgBomGuard_Update` (`BgBomGuard_UpdateImpl`).
    fn update(&mut self, play: &mut PlayState) {
        let started = find_bowling_girl(play).and_then(|h| play.actors.downcast::<EnBomBowlMan>(h)).is_some_and(|g| g.game_start_status != EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE);
        let eye = play.view.eye;
        // @bug (game): the x test is always true.
        self.is_active = started && eye.x.abs() > -20.0 && eye.y.abs() > 110.0;
        self.actor.world_pos.y = if self.is_active { 0.0 } else { -200.0 };
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }
    /// `BgBomGuard_Destroy`: `DynaPoly_DeleteBgActor`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// No draw (NULL in the profile).
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
