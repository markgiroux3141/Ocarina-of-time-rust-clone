//! `Bg_Jya_Zurerukabe` (`ovl_Bg_Jya_Zurerukabe/z_bg_jya_zurerukabe.c`): the four rows of a wall that
//! slide to and fro as Link climbs them, in the Spirit Temple: `object_jya_obj`'s `gZurerukabeCol`,
//! `gZurerukabeDL`.
//!
//! Which row it is comes from its height (943, 1043, 1243 or 1343). It moves 75 at a time, 8 or 10 a
//! frame, rests, and after four steps to one side comes back; a step starts every 48 or 36 frames. The
//! lowest one also watches Link: climbing (`PLAYER_STATE1_21` alone) over the edge of a moving row,
//! or of two that go different ways, he's knocked off.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 23, one at each height.
//!
//! Params: `params` isn't read.
//! Flags: none.

use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_set_player_knockback_large};
use oot_game::actor_schema::ActorSchema;
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mizu::NA_SE_EV_ELEVATOR_MOVE;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_ZURERUKABE` (`actor_table.h`: 0x00FA).
pub const ACTOR_BG_JYA_ZURERUKABE: i16 = 0x00FA;

/// `Bg_Jya_Zurerukabe_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_ZURERUKABE, name: "Bg_Jya_Zurerukabe", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// Bg_Jya_Zurerukabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// The overlay's static: `D_8089B9C0`, each row's speed now.
#[derive(Debug, Default)]
pub struct Statics {
    pub speeds: [f32; 4],
}

/// `PLAYER_STATE1_21`: climbing.
const PLAYER_STATE1_21: u32 = 1 << 21;

/// `D_8089B9F0`: the rows' heights; `D_8089B9F8`: the way each starts; `D_8089BA00`: the frames from
/// one step's start to the next's; `D_8089BA08`: their speeds.
const HEIGHTS: [i16; 4] = [943, 1043, 1243, 1343];
const START_WAYS: [i16; 4] = [-1, 1, -1, 1];
const PERIODS: [i16; 4] = [48, 48, 36, 36];
pub const SPEEDS: [f32; 4] = [8.0, 8.0, 10.0, 10.0];
/// `D_8089BA18`: the heights Link's feet are at over a row's edge; `D_8089BA30`: whose (1 and 4 are
/// between two rows).
const EDGES: [[i16; 2]; 6] = [[0x0388, 0x0395], [0x03EA, 0x03FF], [0x0454, 0x0467], [0x04B4, 0x04C1], [0x0518, 0x0528], [0x0581, 0x0590]];
const EDGE_ROWS: [usize; 6] = [0, 0, 1, 2, 2, 3];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8089B7C4`.
    Rest,
    /// `func_8089B870`.
    Slide,
}

pub struct BgJyaZurerukabe {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// Its row.
    pub unk_168: usize,
    /// The frames to its next step.
    pub unk_16a: i16,
    /// Its place, in steps of 75.
    pub unk_16c: i16,
    /// Its way.
    pub unk_16e: i16,
}

impl BgJyaZurerukabe {
    /// `BgJyaZurerukabe_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gZurerukabeCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 1200.0;
        actor.culling_volume_downward = 1000.0;
        // At another height unk_168 stays 0 (the C logs it).
        let row = HEIGHTS.iter().position(|&h| (h as f32 - actor.home_pos.y).abs() < 1.0).unwrap_or(0);
        Box::new(BgJyaZurerukabe { actor, bg, action: Action::Rest, unk_168: row, unk_16a: 0, unk_16c: 0, unk_16e: START_WAYS[row] })
    }

    /// `func_8089B4C8`: Link knocked off a moving edge.
    fn func_8089b4c8(&self, play: &mut PlayState) {
        let Some((y, on_wall)) = play.player.and_then(|h| play.actors.actor(h)).map(|a| (a.world_pos.y, a.wall_poly.is_some())) else { return };
        let climbing = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.state_flags1() == PLAYER_STATE1_21);
        if !climbing || !on_wall {
            return;
        }
        let Some(i) = EDGES.iter().position(|e| y >= e[0] as f32 && y <= e[1] as f32) else { return };
        let speeds = play.overlay_static::<Statics>(ACTOR_BG_JYA_ZURERUKABE).speeds;
        let speed = match i {
            1 | 4 => speeds[EDGE_ROWS[i]] - speeds[EDGE_ROWS[i + 1]],
            _ => speeds[EDGE_ROWS[i]],
        };
        if speed.abs() > 1.0 {
            actor_set_player_knockback_large(play, 1.5, self.actor.shape_rot.y, 0.0, 0);
        }
    }
}

impl ActorImpl for BgJyaZurerukabe {
    actor_base!();

    /// `BgJyaZurerukabe_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        play.overlay_static::<Statics>(ACTOR_BG_JYA_ZURERUKABE).speeds[self.unk_168] = 0.0;
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgJyaZurerukabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.unk_16a > 0 {
            self.unk_16a -= 1;
        }
        let row = self.unk_168;
        match self.action {
            Action::Rest => {
                if self.unk_16a <= 0 {
                    // func_8089B80C.
                    self.action = Action::Slide;
                    self.unk_16a = PERIODS[row];
                    if self.unk_16c.abs() == 4 {
                        self.unk_16e = -self.unk_16e;
                    }
                    self.unk_16c += self.unk_16e;
                }
                play.overlay_static::<Statics>(ACTOR_BG_JYA_ZURERUKABE).speeds[row] = 0.0;
            }
            Action::Slide => {
                if step_to_f(&mut self.actor.world_pos.x, self.actor.home_pos.x + (self.unk_16c * 75) as f32, SPEEDS[row]) {
                    self.action = Action::Rest;
                }
                play.overlay_static::<Statics>(ACTOR_BG_JYA_ZURERUKABE).speeds[row] = SPEEDS[row] * self.unk_16e as f32;
                self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
            }
        }
        if row == 0 {
            self.func_8089b4c8(play);
        }
    }

    /// `BgJyaZurerukabe_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "gZurerukabeDL", rs);
    }
}
