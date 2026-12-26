//! `Demo_Geff` (`ovl_Demo_Geff/z_demo_geff.c`): the ground's broken pieces round Ganon's falling tower
//! (`ganon_demo`'s layer 4, `gGanonCastleCollapseCs`): `gGanonRubbleDL` at one of three sizes.
//!
//! Its object loaded, a piece looks for the tower it stands by (`func_809781FC`: the `Demo_Gt` of params 1
//! for its own 0 to 2, else 2; the last such) and keeps its place from it as it sinks (`func_809782A0`);
//! 6 to 8 stay where they are. The whole overlay is ported but its prints.
//!
//! Params: `params` whole, 0 to 8 (any other is killed): the size by its remainder by 3, the tower by its
//! third. Its rot x is its pitch.
//! Flags: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, Source};
use oot_game::pack::{BakeBody, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{actor_base, draw_opa};

/// `ACTOR_DEMO_GEFF`, `ACTOR_DEMO_GT` (`actor_table.h`: 0x01B2, 0x0174).
pub const ACTOR_DEMO_GEFF: i16 = 0x01B2;
pub const ACTOR_DEMO_GT: i16 = 0x0174;
const OBJECT: &str = "object_geff";
/// `OBJECT_GEFF` (`object_table.h`: 0x0186).
const OBJECT_GEFF: i16 = 0x0186;

/// `Demo_Geff_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_DEMO_GEFF, name: "Demo_Geff", category: ACTORCAT_BOSS, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params`.
pub const PIECE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (0, "large, with Demo_Gt 1"),
        (1, "tall, with Demo_Gt 1"),
        (2, "small, with Demo_Gt 1"),
        (3, "large, with Demo_Gt 2"),
        (4, "tall, with Demo_Gt 2"),
        (5, "small, with Demo_Gt 2"),
        (6, "large, still"),
        (7, "tall, still"),
        (8, "small, still"),
    ]),
    "its size and the tower it sinks with; any other is killed",
);

/// How it lies.
pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "its pitch (the pieces round Demo_Gt 2 lean)");

/// Demo_Geff's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PIECE, ROT_X], flags: &[], todo: false, objects: &[], texts: &[] };

/// `gGanonRubbleDL`.
pub const BAKE: &str = "Demo_Geff/rubble";

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::DLists(vec![(OBJECT.into(), "gGanonRubbleDL".into())]) }]
}

pub struct DemoGeff {
    pub actor: Actor,
    /// `sActionFuncs`' index, and `sDrawFuncs`': 0 waiting for its object and unseen, 1.
    pub action: i32,
    pub draw_config: i32,
    /// The tower, and its place from it.
    pub demo_gt: Option<ActorHandle>,
    pub delta_pos: Vec3,
}

impl DemoGeff {
    /// `DemoGeff_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        if !(0..9).contains(&PIECE.get(actor.params)) {
            log::warn!("Demo_Geff_Actor_ct: arg_data is strange! ({:#06x})", actor.params); // schema: printed whole
            actor.kill();
        }
        Box::new(DemoGeff { actor, action: 0, draw_config: 0, demo_gt: None, delta_pos: Vec3::ZERO })
    }

    /// `func_80978030`: its size (the `kREG`s 0).
    fn set_scale(&mut self) {
        self.action = 1;
        self.draw_config = 1;
        self.actor.scale = match PIECE.get(self.actor.params) {
            0 | 3 | 6 => Vec3::splat(0.3),
            1 | 4 | 7 => Vec3::new(0.15, 0.29, 0.12),
            _ => Vec3::new(0.1, 0.15, 0.2),
        };
    }

    /// `func_809781FC`: the tower found, and its place from it kept. (No break: the list's last.)
    fn find_tower(&mut self, play: &PlayState) {
        if self.demo_gt.is_some() {
            return;
        }
        let target = if (0..3).contains(&PIECE.get(self.actor.params)) { 1 } else { 2 };
        for &h in play.actors.category(ACTORCAT_PROP) {
            if let Some(a) = play.actors.actor(h)
                && a.id == ACTOR_DEMO_GT
                // schema: another actor's params read whole.
                && a.params == target
            {
                self.delta_pos = self.actor.world_pos - a.world_pos;
                self.demo_gt = Some(h);
            }
        }
    }

    /// `func_809782A0`: with the tower. (The C reads it freed once it's gone; here it stays.)
    fn follow_tower(&mut self, play: &PlayState) {
        if !(6..9).contains(&PIECE.get(self.actor.params))
            && let Some(a) = self.demo_gt.and_then(|h| play.actors.actor(h))
        {
            self.actor.world_pos = a.world_pos + self.delta_pos;
        }
    }
}

impl ActorImpl for DemoGeff {
    actor_base!();

    /// `DemoGeff_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action == 0 {
            // func_809783D4, func_80978370.
            // schema: its profile's object.
            match play.object_ctx.get_index(OBJECT_GEFF) {
                None => {
                    log::warn!("Demo_Geff_main_bank: Bank unreadable arg_data = {}!", self.actor.params); // schema: printed whole
                    self.actor.kill();
                }
                Some(slot) if play.object_ctx.is_loaded(slot) => self.set_scale(),
                Some(_) => {}
            }
        } else {
            // func_80978308 (the size again: DEBUG_FEATURES).
            self.find_tower(play);
            self.follow_tower(play);
            self.set_scale();
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.draw_config as u32];
        rs
    }

    /// `DemoGeff_Draw`: `func_80978344`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if rs.switches.first() == Some(&1) {
            draw_opa(out, BAKE, rs);
        }
    }
}
