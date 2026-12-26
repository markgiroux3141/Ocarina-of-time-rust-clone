//! `Obj_Warp2block` (`ovl_Obj_Warp2block/z_obj_warp2block.c`): the Song of Time blocks that change
//! places. Two are placed for each: the block (params bit 15 set: a DynaPoly actor,
//! `gSongOfTimeBlockCol`), and the empty spot it goes to (bit 15 clear: never drawn, and doing
//! nothing: `ObjWarp2block_SetInactive`), with the same switch flag.
//!
//! The block looks its spot up in the `ACTORCAT_ITEMACTION` list (`func_80BA24F8`; not found in 60
//! frames, it's gone), and with the flag set starts on it. Then as `Obj_Timeblock` it listens
//! (`func_80BA2610`): Link near it or its spot, by each one's range, off the top of it and
//! outside both their squares, gets the ocarina's prompt; the Song of Time played there puts, 110
//! frames after the staff has read it, a `Demo_Effect` at both, the attention camera on the block,
//! and 12 frames later swaps the two (`ObjWarp2block_SwapWithChild`: place, turn, colour, scale,
//! focus, and params but for bit 15). Back at its home the flag's cleared, away from it set. The
//! chime 110 frames after the effect began.
//!
//! The original's: the Fire Temple's rooms 1 (0xB820 and 0x3820) and 11 (0xB021 and 0x3021).
//!
//! `@bug (game)`: only the block's own top keeps the prompt off (`DynaPolyActor_IsPlayerAbove`),
//! and the C's `child` is read with no check once it's been found.
//!
//! The whole overlay is ported; its bake is `Obj_Timeblock`'s.
//!
//! Params: `switchFlag` bits 0 to 5 (`PARAMS_GET_U(params, 0, 6)`: what pairs the two, and where the
//! block is); bits 6 and 7 unused; `size` bit 8 (`sSpawnData`: 0 large, 1 small); bits 9 and 10
//! unused; `range` bits 11 to 13 (`sDistances`: 60 to 300); bit 14 unused; `block` bit 15 (1 the
//! block, 0 its empty spot). `home.rot.z & 7` (`primColor`): its colour (`sColors`).
//! Flags: reads switch flag `switchFlag`, sets it with the block on its spot and clears it with the
//! block at home.

use eng_collision::dyna::BG_ACTOR_MAX;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::audio::sfx::NA_SE_SY_TRE_BOX_APPEAR;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use glam::Vec3;

use crate::bg_hidan;
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::obj_timeblock::{self, ACTOR_DEMO_EFFECT, OBJECT, OCARINA_ACTION_FREE_PLAY, OCARINA_MODE_04, OCARINA_SONG_TIME, PLAYER_STATE2_23, PLAYER_STATE2_24, RANGES, SIZE_OPTIONS, SizeOptions};

/// `ACTOR_OBJ_WARP2BLOCK` (`actor_table.h`: 0x01D6).
pub const ACTOR_OBJ_WARP2BLOCK: i16 = 0x01D6;

/// `Obj_Warp2block_Profile`: the flags are `Obj_Timeblock`'s.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_OBJ_WARP2BLOCK, name: "Obj_Warp2block", category: ACTORCAT_ITEMACTION, flags: obj_timeblock::PROFILE.flags, object: OBJECT, schema: &SCHEMA };

/// `PARAMS_GET_U(params, 0, 6)`: the switch flag.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "pairs the block with its spot; set with the block on the spot");
/// `PARAMS_GET_U(params, 8, 1)`: the size, an index into `sSpawnData`.
pub const SIZE: Field = Field::params("size", 8, 1, Kind::Named(&[(0, "large (scale 1, Demo_Effect 0x18)"), (1, "small (scale 0.6, Demo_Effect 0x19)")]), "the block's size");
/// `PARAMS_GET_U(params, 11, 3)`: the range, an index into `sDistances`.
pub const RANGE: Field = Field::params(
    "range",
    11,
    3,
    Kind::Named(&[(0, "60"), (1, "100"), (2, "140"), (3, "180"), (4, "220"), (5, "260"), (6, "300"), (7, "300")]),
    "how far Link can be from this one to play the song to the pair",
);
/// `PARAMS_GET_U(params, 15, 1)`.
pub const BLOCK: Field = Field::params("block", 15, 1, Kind::Named(&[(0, "the empty spot"), (1, "the block")]), "which of the pair");
/// `home.rot.z & 7`: the colour, an index into `sColors`.
pub const PRIM_COLOR: Field = Field::rot("primColor", Source::RotZ, 0, 3, Kind::Range(0, 7), "its colour (sColors)");

/// Obj_Warp2block's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, SIZE, RANGE, BLOCK, PRIM_COLOR],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().clears().note("the block on its spot")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `ObjWarp2block_DoNothing`: the empty spot.
    DoNothing,
    /// `func_80BA24F8`: looking for its spot.
    FindSpot,
    /// `func_80BA2610`: listening.
    Listen,
}

/// `func_168`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongObserver {
    /// `func_80BA2218`.
    WaitForOcarina,
    /// `func_80BA228C`.
    WaitForSong,
}

pub struct ObjWarp2block {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub func_168: SongObserver,
    /// `unk_16C`: the effect's frames left.
    pub unk_16c: i16,
    /// `unk_16E`: the song's.
    pub unk_16e: i16,
    /// `unk_170`: to the swap.
    pub unk_170: i16,
    /// `unk_172`: last frame's `msgCtx.lastPlayedSong`.
    pub unk_172: u16,
    /// `unk_174`: frames spent looking for its spot.
    pub unk_174: i16,
    /// `actor.child`: its spot.
    pub child: Option<ActorHandle>,
    /// `actor.draw != NULL`.
    pub drawn: bool,
}

/// `sSpawnData[PARAMS_GET_U(params, 8, 1)]`.
fn spawn_data(a: &Actor) -> SizeOptions {
    SIZE_OPTIONS[SIZE.get(a.params) as usize]
}

/// Whether `pos` is within `a`'s square (its half-size, `scale.x × 50 + 6`, in its frame).
fn in_square(a: &Actor, pos: Vec3) -> bool {
    let rel = a.world_to_actor_coords(pos);
    let half = a.scale.x * 50.0 + 6.0;
    // `!(half < fabsf(x))`: as the C writes it.
    !(half < rel.x.abs()) && !(half < rel.z.abs())
}

impl ObjWarp2block {
    /// `PARAMS_GET_U(params, 0, 6)`.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `ObjWarp2block_Init`: `rot.z` zeroed (`home.rot.z`, the colour, kept), the size's scale and
    /// focus; the block its collision, not drawn yet if the flag's set (it's at home until its
    /// first update); the empty spot nothing.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.world_rot.z = 0;
        actor.shape_rot.z = 0;
        // sInitChain.
        actor.culling_volume_distance = 1800.0;
        actor.culling_volume_scale = 300.0;
        actor.culling_volume_downward = 1500.0;
        let data = spawn_data(&actor);
        actor.scale = Vec3::splat(data.scale);
        actor.set_focus(data.height);
        let mut this = ObjWarp2block {
            actor,
            bg: BG_ACTOR_MAX,
            action: Action::DoNothing,
            func_168: SongObserver::WaitForOcarina,
            unk_16c: 0,
            unk_16e: 0,
            unk_170: 0,
            unk_172: 0,
            unk_174: 0,
            child: None,
            drawn: false,
        };
        if BLOCK.get(this.actor.params) != 0 {
            this.action = Action::FindSpot;
            this.drawn = !play.flags.get_switch(this.switch_flag());
            this.bg = set_bg_actor(play, &this.actor, OBJECT, "gSongOfTimeBlockCol", 0);
        }
        Box::new(this)
    }

    /// `ObjWarp2block_Spawn`: a `Demo_Effect` at each, of its size.
    fn spawn(&self, play: &mut PlayState) {
        let _ = play.actor_spawn(ACTOR_DEMO_EFFECT, self.actor.world_pos, [0, 0, 0], spawn_data(&self.actor).demo_effect_params);
        if let Some((pos, params)) = self.child.and_then(|h| play.actors.actor(h)).map(|c| (c.world_pos, spawn_data(c).demo_effect_params)) {
            let _ = play.actor_spawn(ACTOR_DEMO_EFFECT, pos, [0, 0, 0], params);
        }
    }

    /// `func_80BA1ECC`: Link near enough to one of the two to play to them.
    pub fn func_80ba1ecc(&self, play: &PlayState) -> bool {
        if bg_hidan::player_above(play, self.bg) {
            return false;
        }
        let Some(child) = self.child.and_then(|h| play.actors.actor(h)) else { return false };
        let Some(player_pos) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos) else { return false };
        let near = |a: &Actor| a.xz_dist_to_player <= RANGES[RANGE.get(a.params) as usize];
        (near(&self.actor) || near(child)) && !in_square(&self.actor, player_pos) && !in_square(child, player_pos)
    }

    /// `ObjWarp2block_SwapWithChild`.
    pub fn swap_with_child(&mut self, play: &mut PlayState) {
        let me = &mut self.actor;
        if let Some(child) = self.child.and_then(|h| play.actors.actor_mut(h)) {
            std::mem::swap(&mut me.world_pos, &mut child.world_pos);
            std::mem::swap(&mut me.world_rot.y, &mut child.world_rot.y);
            std::mem::swap(&mut me.shape_rot.y, &mut child.shape_rot.y);
            std::mem::swap(&mut me.home_rot.z, &mut child.home_rot.z);
            std::mem::swap(&mut me.scale, &mut child.scale);
            std::mem::swap(&mut me.focus_pos, &mut child.focus_pos);
            std::mem::swap(&mut me.focus_rot, &mut child.focus_rot);
            // The params but for bit 15.
            let (mine, its) = (me.params, child.params); // schema: the two's params are swapped whole.
            me.params = (mine & i16::MIN) | (its & i16::MAX); // schema: as above.
            child.params = (its & i16::MIN) | (mine & i16::MAX); // schema: as above.
            me.teleported = true;
        }
        let flag = self.switch_flag();
        if self.actor.world_pos.distance_squared(self.actor.home_pos) < 0.01 {
            play.flags.unset_switch(flag);
        } else {
            play.flags.set_switch(flag);
        }
    }

    /// `func_80BA2304`: the song's observer (`func_80BA2218`, `func_80BA228C`), then this frame's
    /// song kept.
    fn func_80ba2304(&mut self, play: &mut PlayState) -> bool {
        let mut ret = false;
        match self.func_168 {
            SongObserver::WaitForOcarina => {
                if self.func_80ba1ecc(play)
                    && let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut())
                {
                    if p.state_flags2() & PLAYER_STATE2_24 != 0 {
                        play.message_start_ocarina(OCARINA_ACTION_FREE_PLAY);
                        self.func_168 = SongObserver::WaitForSong;
                    } else {
                        p.change_state_flags2(PLAYER_STATE2_23, 0);
                    }
                }
            }
            SongObserver::WaitForSong => {
                if play.msg_ctx.ocarina_mode == OCARINA_MODE_04 {
                    self.func_168 = SongObserver::WaitForOcarina;
                }
                if play.msg_ctx.last_played_song == OCARINA_SONG_TIME {
                    if self.unk_172 == 0xFE {
                        self.unk_16e = 0x6E;
                    } else {
                        self.unk_16e = self.unk_16e.wrapping_sub(1);
                        ret = self.unk_16e == 0;
                    }
                }
            }
        }
        self.unk_172 = play.msg_ctx.last_played_song;
        ret
    }

    /// `func_80BA24F8`.
    fn find_spot(&mut self, play: &mut PlayState) {
        let flag = self.switch_flag();
        let spot = play.actors.category(ACTORCAT_ITEMACTION).iter().copied().find(|&h| {
            play.actors.actor(h).is_some_and(|a| a.id == ACTOR_OBJ_WARP2BLOCK && BLOCK.get(a.params) == 0 && SWITCH_FLAG.value(a.params) == flag)
        });
        if spot.is_some() {
            self.child = spot;
            if play.flags.get_switch(flag) {
                self.swap_with_child(play);
                self.drawn = true;
            }
            self.action = Action::Listen;
            return;
        }
        self.unk_174 += 1;
        if self.unk_174 > 60 {
            log::error!("Error : Time Blocks (Warp 2) are not set in pairs");
            self.actor.kill();
        }
    }

    /// `func_80BA2610`.
    fn listen(&mut self, play: &mut PlayState) {
        if self.func_80ba2304(play) && self.unk_16c <= 0 {
            self.spawn(play);
            self.unk_16c = 0xA0;
            if let Some(h) = play.cur_actor {
                let me = play.cam_actor_of(h, &self.actor);
                play.onepoint_attention(me);
            }
            self.unk_170 = 0xC;
        }
        if self.unk_170 > 0 {
            self.unk_170 -= 1;
            if self.unk_170 == 0 {
                self.swap_with_child(play);
            }
        }
        if self.unk_16c == 0x32 {
            play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
        }
    }
}

impl ActorImpl for ObjWarp2block {
    actor_base!();
    bg_hidan::dyna_base!();

    /// `ObjWarp2block_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::DoNothing => {}
            Action::FindSpot => self.find_spot(play),
            Action::Listen => self.listen(play),
        }
        if self.unk_16c > 0 {
            self.unk_16c -= 1;
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// Whether it's drawn, and its colour (`home.rot.z & 7`).
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.drawn as u32, PRIM_COLOR.get(self.actor.home_rot.z) as u32];
        rs
    }

    /// `ObjWarp2block_Draw`: `Obj_Timeblock`'s.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        obj_timeblock::draw_block(rs, out);
    }
}
