//! `Bg_Gnd_Iceblock` (`ovl_Bg_Gnd_Iceblock/z_bg_gnd_iceblock.c`): the water trial's two blocks of ice
//! (Inside Ganon's Castle's room 3), which slide once pushed until something stops them: DynaPoly
//! actors of `object_demo_kekkai` (`gWaterTrialIceBlockCol`, `gWaterTrialIceBlockDL`).
//!
//! The room is a grid of 22 squares (`BgGndIceblock_SetPosition`: 120 apart from (2552, -540)); from
//! each, `BgGndIceblock_SetNextPosition` says where a push north, south, east or west ends, the other
//! block and the filled hole counted (`sBlockPositions`, the overlay's). Up to 10 a frame with Link
//! held (`PLAYER_CSACTION_8`), snow flying past 6 (`NA_SE_PL_SLIP_ICE_LEVEL`),
//! `NA_SE_EV_BLOCK_BOUND` as it stops. On squares 0, 1, 5, 13, 16, 20 and 21 it falls off the edge and
//! comes up at its home; on 8 it drops 100 into the hole and fills it.
//!
//! The whole overlay is ported.
//!
//! The original's: (2792, -320, -1020), square 7, and (3032, -320, -900), square 14: the init knows
//! them by their x and sets `params` (0, 1); anywhere else is its `ASSERT` (here logged, on neither's
//! square: it can't be pushed).
//!
//! Params: none (the init's own: which of the two).
//! Flags: none.

use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_gnd_darkmeiro::OBJECT;
use crate::bg_hidan::{dyna_base, release_player};
use crate::bg_ice::{NA_SE_EV_BLOCK_BOUND, NA_SE_PL_SLIP_ICE_LEVEL};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_GND_ICEBLOCK` (`actor_table.h`: 0x01B7).
pub const ACTOR_BG_GND_ICEBLOCK: i16 = 0x01B7;
/// `PLAYER_CSACTION_7`, `PLAYER_CSACTION_8` (`player.h`): let go, held.
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;

/// `Bg_Gnd_Iceblock_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_GND_ICEBLOCK,
    name: "Bg_Gnd_Iceblock",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "set at init by its x: 2792 the first block, 3032 the second; anywhere else it can't be used");

/// Bg_Gnd_Iceblock's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

/// `xPosIdx`, `zPosIdx`: each square's place in the grid.
const X_POS_IDX: [u8; 22] = [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 6, 6, 6, 6, 6, 6];
const Z_POS_IDX: [u8; 22] = [5, 4, 3, 2, 1, 0, 5, 4, 2, 1, 6, 1, 0, 5, 3, 2, 5, 4, 3, 2, 1, 0];

/// The squares the blocks start on (by `params`).
const HOME_SQUARES: [u8; 2] = [7, 14];

/// The overlay's `sBlockPositions`.
#[derive(Debug, Default)]
pub struct Statics {
    pub block_positions: [u8; 2],
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Slide,
    Fall,
    Hole,
    Reset,
}

/// `BgGndIceblock_NextAction`: what it does on the square it stopped on.
pub fn next_action(square: u8) -> Action {
    match square {
        0 | 1 | 5 | 13 | 16 | 20 | 21 => Action::Fall,
        8 => Action::Hole,
        _ => Action::Idle,
    }
}

/// `BgGndIceblock_SetNextPosition`: the square a block on `from`, pushed along `yaw`, ends on (none:
/// it doesn't move). `taken` is `BgGndIceblock_CheckForBlock`.
pub fn next_square(from: u8, yaw: i16, taken: impl Fn(u8) -> bool) -> Option<u8> {
    let past_hole = |beyond: u8| if taken(8) { beyond } else { 8 };
    match (yaw, from) {
        (0, 3 | 4) => Some(5),
        (0, 7) => Some(past_hole(9)),
        (0, 11) => Some(12),
        (0, 14) => Some(15),
        (0, 18 | 19) => Some(20),
        (i16::MIN, 2 | 3) => Some(1),
        (i16::MIN, 7 | 9) => Some(6),
        (i16::MIN, 11) => Some(10),
        (i16::MIN, 14 | 15) => Some(13),
        (i16::MIN, 17) => Some(16),
        (i16::MIN, 18) => (!taken(17)).then_some(16),
        (0x4000, 6) => Some(13),
        (0x4000, 7) => Some(17),
        (0x4000, 9) => Some(11),
        (0x4000, 12) => Some(21),
        (0x4000, 14) => Some(18),
        (0x4000, 15) => Some(19),
        (-0x4000, 6) => Some(0),
        (-0x4000, 7) => Some(1),
        (-0x4000, 9 | 11) => Some(4),
        (-0x4000, 14) => Some(2),
        (-0x4000, 15) => Some(past_hole(3)),
        _ => None,
    }
}

pub struct BgGndIceblock {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub target_pos: Vec3,
}

fn squares(play: &mut PlayState) -> &mut [u8; 2] {
    &mut play.overlay_static::<Statics>(ACTOR_BG_GND_ICEBLOCK).block_positions
}

impl BgGndIceblock {
    /// `BgGndIceblock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let target_pos = actor.home_pos;
        let bg = set_bg_actor(play, &actor, OBJECT, "gWaterTrialIceBlockCol", 0);
        if actor.world_pos.x == 2792.0 {
            actor.params = 0;
        } else if actor.world_pos.x == 3032.0 {
            actor.params = 1;
        } else {
            log::error!("Bg_Gnd_Iceblock: thisx->world.position.x {} (the C's ASSERT)", actor.world_pos.x);
            actor.params = -1;
        }
        let which = UNUSED.get(actor.params);
        if let Some(home) = HOME_SQUARES.get(which as usize) {
            squares(play)[which as usize] = *home;
        }
        Box::new(BgGndIceblock { actor, bg, action: Action::Idle, target_pos })
    }

    /// `sBlockPositions[params]`, if it is one of the two.
    fn square(&self, play: &mut PlayState) -> Option<u8> {
        squares(play).get(UNUSED.get(self.actor.params) as usize).copied()
    }

    /// `BgGndIceblock_SetNextPosition`, `BgGndIceblock_SetPosition`.
    fn set_next_position(&mut self, play: &mut PlayState) {
        let yaw = play.col.dyna.unk_158(self.bg);
        let Some(from) = self.square(play) else { return };
        let all = *squares(play);
        if let Some(to) = next_square(from, yaw, |s| all.contains(&s)) {
            squares(play)[UNUSED.get(self.actor.params) as usize] = to;
            self.target_pos.x = 2552.0 + (X_POS_IDX[to as usize] as f32 * 120.0);
            self.target_pos.z = -540.0 - (Z_POS_IDX[to as usize] as f32 * 120.0);
        }
    }

    /// `if (dyna.unk_150 != 0.0f)`: Link let go of the push; the push.
    fn take_push(&mut self, play: &mut PlayState) -> f32 {
        let push = play.col.dyna.unk_150(self.bg);
        if push != 0.0 {
            release_player(play);
            play.col.dyna.set_unk_150(self.bg, 0.0);
        }
        push
    }

    /// `BgGndIceblock_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.take_push(play) > 0.0 {
            self.set_next_position(play);
            // Actor_WorldDistXZToPoint.
            let d = self.target_pos - self.actor.world_pos;
            if (d.x * d.x + d.z * d.z).sqrt() > 1.0 {
                play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_8);
                self.action = Action::Slide;
            }
        }
    }

    /// `BgGndIceblock_Reset`.
    fn reset(&mut self, play: &mut PlayState) {
        self.take_push(play);
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 1.0) {
            self.target_pos = self.actor.home_pos;
            self.actor.speed_xz = 0.0;
            self.action = Action::Idle;
            let which = UNUSED.get(self.actor.params) as usize;
            if let Some(home) = HOME_SQUARES.get(which) {
                squares(play)[which] = *home;
            }
        }
    }

    /// `if (Player_InCsMode(play)) Player_SetCsActionWithHaltedActors(.., PLAYER_CSACTION_7)`.
    fn let_go(&self, play: &mut PlayState) {
        if play.player_in_cs_mode() {
            play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
        }
    }

    /// `BgGndIceblock_Fall`: 300 down, then 100 under its home.
    fn fall(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        a.velocity.y += 1.0;
        if step_to_f(&mut a.world_pos.y, a.home_pos.y - 300.0, a.velocity.y) {
            a.velocity.y = 0.0;
            a.world_pos = a.home_pos - Vec3::Y * 100.0;
            self.let_go(play);
            self.action = Action::Reset;
        }
    }

    /// `BgGndIceblock_Hole`: 100 down, there for good.
    fn hole(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        a.velocity.y += 1.0;
        if step_to_f(&mut a.world_pos.y, a.home_pos.y - 100.0, a.velocity.y) {
            a.velocity.y = 0.0;
            self.let_go(play);
            self.action = Action::Idle;
        }
    }

    /// `BgGndIceblock_Slide`.
    fn slide(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.speed_xz, 10.0, 0.5);
        let speed = self.actor.speed_xz;
        let at_x = step_to_f(&mut self.actor.world_pos.x, self.target_pos.x, speed);
        let at_z = step_to_f(&mut self.actor.world_pos.z, self.target_pos.z, speed);
        if at_x & at_z {
            self.actor.speed_xz = 0.0;
            self.target_pos.x = self.actor.world_pos.x;
            self.target_pos.z = self.actor.world_pos.z;
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            self.action = self.square(play).map_or(Action::Idle, next_action);
            if self.action == Action::Idle {
                play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
            }
        } else if speed > 6.0 {
            crate::bg_ice::slide_snow(play, self.actor.world_pos, self.bg);
            self.actor.play_sfx_flagged(NA_SE_PL_SLIP_ICE_LEVEL - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgGndIceblock {
    actor_base!();
    dyna_base!();

    /// `BgGndIceblock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            Action::Slide => self.slide(play),
            Action::Fall => self.fall(play),
            Action::Hole => self.hole(play),
            Action::Reset => self.reset(play),
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgGndIceblock_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gWaterTrialIceBlockDL", rs);
    }
}
