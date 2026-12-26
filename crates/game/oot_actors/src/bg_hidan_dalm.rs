//! `Bg_Hidan_Dalm` (`ovl_Bg_Hidan_Dalm/z_bg_hidan_dalm.c`): a piece of the Fire Temple's totem
//! pole, knocked out from under the rest by the hammer: a DynaPoly actor of `object_hidan_objects`
//! (`gFireTempleHammerableTotemCol`; its body `gFireTempleHammerableTotemBodyDL` or its head
//! `gFireTempleHammerableTotemHeadDL`).
//!
//! Four triangles down its two sides (x -30.5 and 30.5, 60 high, placed by the draw) only the
//! hammer's swing (0x40) hits, and only with Link's `PLAYER_MWA_HAMMER_FORWARD` or `_SIDE`: struck, it
//! turns a quarter away from the side it was hit on, jumps 32.5 that way and slides on at 10 a
//! frame while it shrinks (0.004 a frame, 25 frames), sparkling behind it (four small yellow
//! `EffectSsKiraKira` a frame), Link held with the actors halted (`PLAYER_CSACTION_8`, then `_7`).
//! Its switch flag is set at the hit; set at init, it isn't there. It always falls (gravity -0.2), so
//! the pieces above drop onto the ones below.
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple: three in room 0 at (280, 0 to 120, 190), two in room 13.
//!
//! Params: `type` bits 0 to 7 (0 the body, else the head); `switchFlag` bits 8 to 15.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND_TOUCH, BGCHECKFLAG_WALL, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{self, OBJECT, dyna_base, target_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::player::Player;

/// `ACTOR_BG_HIDAN_DALM` (`actor_table.h`: 0x0040).
pub const ACTOR_BG_HIDAN_DALM: i16 = 0x0040;
/// `NA_SE_IT_HAMMER_HIT` (`itembank_table.h`: 0x180A), `NA_SE_EV_DARUMA_VANISH`
/// (`environmentbank_table.h`: 0x28B7).
pub const NA_SE_IT_HAMMER_HIT: u16 = 0x180A;
pub const NA_SE_EV_DARUMA_VANISH: u16 = 0x28B7;

/// `Bg_Hidan_Dalm_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_DALM, name: "Bg_Hidan_Dalm", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "a piece of the body"), (1, "the head")]), "which piece");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set when it's knocked out; set at init, it's gone");

/// Bg_Hidan_Dalm's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it's knocked out; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

const fn element(vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    ColliderTrisElementInit { info: target_element(0x0000_0040, ACELEM_ON | ACELEM_NO_AT_INFO | ACELEM_NO_DAMAGE | ACELEM_NO_SWORD_SFX | ACELEM_NO_HITMARK), vtx }
}

/// `sTrisElementInit` (model units): two triangles a side.
pub const TRIS_ELEMENTS: [ColliderTrisElementInit; 4] = [
    element([Vec3::new(305.0, 0.0, -300.0), Vec3::new(305.0, 600.0, -300.0), Vec3::new(305.0, 600.0, 300.0)]),
    element([Vec3::new(305.0, 0.0, -300.0), Vec3::new(305.0, 600.0, 300.0), Vec3::new(305.0, 0.0, 300.0)]),
    element([Vec3::new(-305.0, 0.0, -300.0), Vec3::new(-305.0, 600.0, 300.0), Vec3::new(-305.0, 600.0, -300.0)]),
    element([Vec3::new(-305.0, 0.0, -300.0), Vec3::new(-305.0, 0.0, 300.0), Vec3::new(-305.0, 600.0, 300.0)]),
];
/// `sTrisInit`.
const TRIS_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_TRIS };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Shrink,
}

pub struct BgHidanDalm {
    /// `dyna.actor`, `dyna.bgId`. `actor.params` is the type.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub switch_flag: i32,
    pub collider: ColliderTris,
}

impl BgHidanDalm {
    /// `BgHidanDalm_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.gravity = -0.2;
        let bg = set_bg_actor(play, &actor, OBJECT, "gFireTempleHammerableTotemCol", 0);
        let switch_flag = SWITCH_FLAG.value(actor.params);
        actor.params = TYPE.get(actor.params);
        let mut this = BgHidanDalm { actor, bg, action: Action::Wait, switch_flag, collider: ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS) };
        if play.flags.get_switch(switch_flag) {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `BgHidanDalm_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        // PLAYER_MWA_HAMMER_FORWARD, PLAYER_MWA_HAMMER_SIDE.
        let hammer = [play.data.items.mwa("HAMMER_FORWARD"), play.data.items.mwa("HAMMER_SIDE")];
        let swinging = play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| hammer.contains(&p.melee_weapon_animation));
        if self.collider.base.ac_flags & AC_HIT == 0 || play.player_in_cs_mode() || !swinging {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let hit = |i: usize| self.collider.elements[i].info.ac_elem_flags & ACELEM_HIT != 0;
        let turn = if hit(0) || hit(1) { -0x4000 } else { 0x4000 };
        let a = &mut self.actor;
        a.world_rot.y = a.world_rot.y.wrapping_add(turn);
        a.world_pos.x += 32.5 * sin_s(a.world_rot.y);
        a.world_pos.z += 32.5 * cos_s(a.world_rot.y);
        play.player_set_cs_action_with_halted_actors(play.cur_actor, 8);
        a.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        self.action = Action::Shrink;
        a.bg_check_flags &= !(BGCHECKFLAG_GROUND_TOUCH | BGCHECKFLAG_WALL);
        a.speed_xz = 10.0;
        play.flags.set_switch(self.switch_flag);
        if let Some(p) = play.player {
            player_play_sfx(play, p, NA_SE_IT_HAMMER_HIT);
        }
        audio_play_actor_sfx2(play, NA_SE_EV_DARUMA_VANISH);
    }

    /// `BgHidanDalm_Shrink`.
    fn shrink(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        if step_to_f(&mut a.scale.x, 0.0, 0.004) {
            play.player_set_cs_action_with_halted_actors(play.cur_actor, 7);
            a.kill();
        }
        a.scale.y = a.scale.x;
        a.scale.z = a.scale.x;
        let pos = a.world_pos + Vec3::Y * (a.scale.x * 160.0);
        let back = a.world_rot.y.wrapping_add(i16::MIN);
        play.with_ss(|ss| {
            for _ in 0..4 {
                let x = 5.0 * sin_s(back) + (ss.rand.zero_one() - 0.5) * 5.0;
                let z = 5.0 * cos_s(back) + (ss.rand.zero_one() - 0.5) * 5.0;
                let y = (ss.rand.zero_one() - 0.5) * 1.5;
                ss.kirakira_spawn_small_yellow(pos, Vec3::new(x, y, z), Vec3::ZERO);
            }
        });
    }

    /// `BgHidanDalm_UpdateCollider`: the triangles at the draw's matrix (their corners in the C's
    /// order).
    fn update_collider(&mut self) {
        let m = bg_hidan::model_matrix(&self.actor);
        let at = |e: usize, v: usize| m.transform_point3(TRIS_ELEMENTS[e].vtx[v]);
        self.collider.set_vertices(0, at(0, 0), at(0, 1), at(0, 2));
        self.collider.set_vertices(1, at(0, 0), at(0, 2), at(1, 2));
        self.collider.set_vertices(2, at(2, 0), at(2, 1), at(2, 2));
        self.collider.set_vertices(3, at(2, 0), at(3, 1), at(2, 1));
    }
}

impl ActorImpl for BgHidanDalm {
    actor_base!();
    dyna_base!();

    /// `BgHidanDalm_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Shrink => self.shrink(play),
        }
        self.actor.move_forward();
        self.actor.update_bg_check_info_of(&play.col, 10.0, 15.0, 32.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2, Some(self.bg));
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.action == Action::Wait {
            self.update_collider();
        }
    }

    /// `BgHidanDalm_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        // schema: `type`, written over the params at init.
        let dl = if self.actor.params == 0 { "gFireTempleHammerableTotemBodyDL" } else { "gFireTempleHammerableTotemHeadDL" };
        bg_hidan::draw_opa(out, dl, rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Tris(&mut self.collider))
    }
}
