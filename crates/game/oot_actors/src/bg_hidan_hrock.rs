//! `Bg_Hidan_Hrock` (`ovl_Bg_Hidan_Hrock/z_bg_hidan_hrock.c`): the Fire Temple's stone pillars that
//! drop through the floor when their top is struck with the hammer: DynaPoly actors of
//! `object_hidan_objects` (`gFireTempleTallestPillarAboveRoomBeforeBossCol`/`DL`,
//! `gFireTemplePillarInsertedInGroundCol`/`DL`).
//!
//! Two triangles over its top (80 by 80, half as big again for type 0) only the hammer hits
//! (0x40000040); it gives 5 under Link's weight. Struck: its switch flag set, 20 frames of shaking
//! (`NA_SE_EV_BLOCK_SHAKE`), then it falls, 1 a frame faster, by 2800 (type 0), 800 or 240, with
//! `NA_SE_EV_BLOCK_BOUND`. Type 0 falls through to the room below (10): it's in no room as it falls, and
//! in room 10 where it lands, or gone if Link isn't there. Its flag set at init, it's down already.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`).
//!
//! The original's: the Fire Temple: type 0 in rooms 2 and 10 (the same one, at (-1020, 3000, 0)), 1
//! in room 10, 2 in room 13.
//!
//! Params: `switchFlag` bits 0 to 5; bits 6 and 7 not read; `type` bits 8 to 15 (0 the tallest, 1,
//! 2: how far it falls).
//! Flags: reads and sets switch flag `switchFlag`.

use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, NA_SE_EV_BLOCK_BOUND, NA_SE_EV_BLOCK_SHAKE, OBJECT, dyna_base, target_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HIDAN_HROCK` (`actor_table.h`: 0x0041).
pub const ACTOR_BG_HIDAN_HROCK: i16 = 0x0041;

/// `Bg_Hidan_Hrock_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_HROCK, name: "Bg_Hidan_Hrock", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set when it's struck; set at init, it's down");
pub const UNUSED: Field = Field::params("unused", 6, 2, Kind::Unused, "not read");
pub const TYPE: Field = Field::params("type", 8, 8, Kind::Named(&[(0, "the tallest: 2800, to the room below"), (1, "800"), (2, "240")]), "which pillar, and how far it falls");

/// Bg_Hidan_Hrock's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, UNUSED, TYPE],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it's struck; set at init, it's down")],
    todo: false,
    objects: &[],
    texts: &[],
};

const fn element(vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    ColliderTrisElementInit { info: target_element(0x4000_0040, ACELEM_ON | ACELEM_NO_AT_INFO | ACELEM_NO_DAMAGE | ACELEM_NO_SWORD_SFX | ACELEM_NO_HITMARK), vtx }
}

/// `sTrisElementsInit` (world units, from its home).
pub const TRIS_ELEMENTS: [ColliderTrisElementInit; 2] =
    [element([Vec3::new(-40.0, 3.0, -40.0), Vec3::new(-40.0, 3.0, 40.0), Vec3::new(40.0, 3.0, 40.0)]), element([Vec3::new(40.0, 3.0, 40.0), Vec3::new(40.0, 3.0, -40.0), Vec3::new(-40.0, 3.0, -40.0)])];
/// `sTrisInit`.
const TRIS_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_TRIS };

/// How far each type falls.
pub const FALL: [f32; 3] = [2800.0, 800.0, 240.0];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808896B8`: standing.
    Wait,
    /// `func_808894B0`: shaking.
    Shake,
    /// `func_8088960C`: falling.
    Fall,
    /// `func_808894A4`: down.
    Down,
}

pub struct BgHidanHrock {
    /// `dyna.actor`, `dyna.bgId`. `actor.params` is the type.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_168`: the shake's frames.
    pub unk_168: i16,
    /// `unk_16A`: the switch flag.
    pub unk_16a: i32,
    pub collider: ColliderTris,
}

impl BgHidanHrock {
    /// `actor.params` as `BgHidanHrock_Init` leaves them: the type.
    pub fn ty(&self) -> usize {
        // schema: `type`, written over the params at init.
        self.actor.params as usize
    }

    /// `BgHidanHrock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.gravity = -1.0;
        let unk_16a = SWITCH_FLAG.value(actor.params);
        actor.params = TYPE.get(actor.params);
        let mut this = BgHidanHrock { actor, bg: 0, action: Action::Wait, unk_168: 0, unk_16a, collider: ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS) };
        let ty = this.ty();
        let k = if ty == 0 { 1.5 } else { 1.0 };
        let (s, c) = (sin_s(this.actor.shape_rot.y) * k, cos_s(this.actor.shape_rot.y) * k);
        let home = this.actor.home_pos;
        for (i, e) in TRIS_ELEMENTS.iter().enumerate() {
            let v = e.vtx.map(|v| Vec3::new(v.z * s + (home.x + v.x * c), v.y + home.y, v.z * c + (home.z - v.x * s)));
            this.collider.set_vertices(i, v[0], v[1], v[2]);
        }
        if ty == 0 {
            this.actor.culling_volume_distance = 3000.0;
        }
        if play.flags.get_switch(unk_16a) {
            this.action = Action::Down;
            this.actor.world_pos.y -= FALL.get(ty).copied().unwrap_or(0.0);
        } else if ty == 0 {
            this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED;
        }
        let col = if ty == 0 { "gFireTempleTallestPillarAboveRoomBeforeBossCol" } else { "gFireTemplePillarInsertedInGroundCol" };
        this.bg = set_bg_actor(play, &this.actor, OBJECT, col, 0);
        Box::new(this)
    }

    /// `func_808896B8`.
    fn wait(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            self.action = Action::Shake;
            self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            if self.ty() == 0 {
                self.actor.room = -1;
            }
            self.unk_168 = 20;
            play.flags.set_switch(self.unk_16a);
        } else {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        let y = self.actor.home_pos.y - if bg_hidan::player_on_top(play, self.bg) { 5.0 } else { 0.0 };
        step_to_f(&mut self.actor.world_pos.y, y, 1.0);
    }

    /// `func_808894B0`.
    fn shake(&mut self, play: &mut PlayState) {
        if self.unk_168 != 0 {
            self.unk_168 -= 1;
        }
        (self.actor.world_pos.x, self.actor.world_pos.z) = bg_hidan::shake_xz(self.actor.home_pos, self.actor.world_rot.y, self.unk_168);
        if self.unk_168 % 4 == 0 {
            // not ported: Rumble_Request(xyzDistToPlayerSq, 180, 10, 100).
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_SHAKE);
        }
        if self.unk_168 == 0 {
            self.actor.home_pos.y -= FALL[self.ty().min(2)];
            self.action = Action::Fall;
            self.actor.world_pos.x = self.actor.home_pos.x;
            self.actor.world_pos.z = self.actor.home_pos.z;
        }
    }

    /// `func_8088960C`.
    fn fall(&mut self, play: &mut PlayState) {
        self.actor.velocity.y += 1.0;
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, self.actor.velocity.y) {
            self.actor.flags &= !(ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED);
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            if self.ty() == 0 {
                if play.room_ctx.cur.num == 10 {
                    self.actor.room = 10;
                } else {
                    self.actor.kill();
                }
            }
            self.action = Action::Down;
        }
    }
}

impl ActorImpl for BgHidanHrock {
    actor_base!();
    dyna_base!();

    /// `BgHidanHrock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Shake => self.shake(play),
            Action::Fall => self.fall(play),
            Action::Down => {}
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHidanHrock_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let dl = if self.ty() == 0 { "gFireTempleTallestPillarAboveRoomBeforeBossDL" } else { "gFireTemplePillarInsertedInGroundDL" };
        bg_hidan::draw_opa(out, dl, rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Tris(&mut self.collider))
    }
}
