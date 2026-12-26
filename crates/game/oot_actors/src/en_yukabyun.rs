//! `En_Yukabyun` (`ovl_En_Yukabyun/z_en_yukabyun.c`): a floor tile that gets up and flies at Link.
//!
//! Placed in the Fire Temple: five in room 18 and eight in room 19, among the floor's own.
//!
//! - **Lying** (`func_80B43A94`): for 20 frames and ten more for each of `params + 1` (0xFFFF first).
//! - **Rising** (`func_80B43AD4`): to 30 up, a unit a frame, spinning faster and faster (52 frames);
//!   from here it can be locked on to, hurts and can be broken.
//! - **Flying** (`func_80B43B6C`): straight at where Link was, at 10, till he's over 5000 away.
//! - **Broken** (`EnYukabyun_Break`) by anything it meets once it's up: Link (4), his shield, a
//!   weapon, a wall, any actor but another tile: 15 bits of tile.
//!
//! Each is an enemy (`ACTORCAT_ENEMY`): the last one's breaking clears the room.
//!
//! The whole overlay is ported. `unk_152` is never set, so the tile's other picture
//! (`gFloorTileEnemyBottomTex`) is never drawn.
//!
//! Params: `params` its turn, less one, in tens of frames (`(u8)(params + 1)`).
//! Flags: none (the room's clear flag, as every enemy's).

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EN_OCTAROCK_ROCK, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::en_bili::ACTOR_FLAG_IGNORE_QUAKE;

/// `ACTOR_EN_YUKABYUN` (`actor_table.h`: 0x006B).
pub const ACTOR_EN_YUKABYUN: i16 = 0x006B;
/// `OBJECT_YUKABYUN` (`object_table.h`: 0x005F).
pub const OBJECT: &str = "object_yukabyun";
const OBJECT_YUKABYUN: i16 = 0x005F;

/// `En_Yukabyun_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (always updating).
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_YUKABYUN, name: "En_Yukabyun", category: ACTORCAT_ENEMY, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `(u8)(params + 1)`: the tile's turn.
pub const TURN: Field = Field::params("params & 0xFF", 0, 8, Kind::Range(0, 0xFF), "when it gets up: 20 frames and 10 for each of one more than this (0xFF: none)");
/// The rest of 0xFFFF.
pub const HIGH: Field = Field::params("params >> 8 (unread)", 8, 8, Kind::Unused, "nothing: only the low byte's kept");

/// En_Yukabyun's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TURN, HIGH], flags: &[], todo: false, objects: &[], texts: &[] };

/// `NA_SE_EN_YUKABYUN_FLY` (0x3979).
pub const NA_SE_EN_YUKABYUN_FLY: u16 = 0x3979;

/// `sCylinderInit`: hits Link for 4 and is hit by anything; 28 by 8.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_NO_PUSH | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_HARD,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 28, height: 8, y_shift: 0, pos: [0, 0, 0] },
};

/// The tile (`gFloorTileEnemyDL` with `gFloorTileEnemyTopTex`).
pub const BAKE: &str = "En_Yukabyun/tile";
/// A bit of it (`EffectSsHahen_SpawnBurst`'s).
pub const FRAGMENT_DL: &str = "gFloorTileEnemyFragmentDL";

/// The tile.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        // D_80B43F64[unk_152], unk_152 always 0.
        segments: vec![(0x08, BakeSegment::Texture { file: OBJECT.into(), symbol: "gFloorTileEnemyTopTex".into() })],
        prelude: Vec::new(),
        body: BakeBody::DLists(vec![(OBJECT.into(), "gFloorTileEnemyDL".into())]),
    }]
}

/// `actionfunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80B43A94`: lying.
    Func80B43A94,
    /// `func_80B43AD4`: rising.
    Func80B43AD4,
    /// `func_80B43B6C`: flying.
    Func80B43B6C,
    /// `EnYukabyun_Break`.
    Break,
}

pub struct EnYukabyun {
    pub actor: Actor,
    pub action: Action,
    /// The frames it lies yet; then its spin.
    pub unk_150: i16,
    pub collider: ColliderCylinder,
}

impl EnYukabyun {
    /// `EnYukabyun_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(1.0);
        actor.target_arrow_offset = 16.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 0.4);
        actor.params = actor.params.wrapping_add(1); // schema: `params++`, its low byte read below.
        let unk_150 = TURN.get(actor.params) * 0xA + 0x14;
        Box::new(EnYukabyun { actor, action: Action::Func80B43A94, unk_150, collider: ColliderCylinder::new(&CYLINDER_INIT) })
    }

    /// `func_80B43A94`.
    fn func_80b43a94(&mut self) {
        if self.unk_150 != 0 {
            self.unk_150 -= 1;
        }
        if self.unk_150 == 0 {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_IGNORE_QUAKE;
            self.action = Action::Func80B43AD4;
        }
    }

    /// `func_80B43AD4`.
    fn func_80b43ad4(&mut self) {
        self.unk_150 += 0xA0;
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.unk_150);
        if self.unk_150 >= 0x2000 {
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.actor.speed_xz = 10.0;
            self.action = Action::Func80B43B6C;
        }
        step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y + 30.0, 1.0);
        self.actor.play_sfx_flagged(NA_SE_EN_YUKABYUN_FLY - SFX_FLAG);
    }

    /// `func_80B43B6C`.
    fn func_80b43b6c(&mut self) {
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.unk_150);
        if self.actor.xz_dist_to_player > 5000.0 {
            self.actor.kill();
            return;
        }
        self.actor.play_sfx_flagged(NA_SE_EN_YUKABYUN_FLY - SFX_FLAG);
    }

    /// `EnYukabyun_Break`.
    fn break_up(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        play.with_ss(|s| s.hahen_spawn_burst(pos, 8.0, 0, 1300, 300, 15, OBJECT_YUKABYUN, 10, Some((OBJECT, FRAGMENT_DL))));
        self.actor.kill();
    }
}

impl ActorImpl for EnYukabyun {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnYukabyun_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let base = &self.collider.base;
        let touched = base.oc_flags1 & OC1_HIT != 0 && base.oc.and_then(|h| play.actors.actor(h)).is_none_or(|a| a.id != ACTOR_EN_YUKABYUN);
        if base.at_flags & AT_HIT != 0
            || base.ac_flags & AC_HIT != 0
            || touched
            || (self.action == Action::Func80B43B6C && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0)
        {
            self.collider.base.at_flags &= !AT_HIT;
            self.collider.base.ac_flags &= !AC_HIT;
            self.collider.base.oc_flags1 &= !OC1_HIT;
            self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 30, NA_SE_EN_OCTAROCK_ROCK);
            self.action = Action::Break;
        }
        match self.action {
            Action::Func80B43A94 => self.func_80b43a94(),
            Action::Func80B43AD4 => self.func_80b43ad4(),
            Action::Func80B43B6C => self.func_80b43b6c(),
            Action::Break => self.break_up(play),
        }
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        if !matches!(self.action, Action::Func80B43A94 | Action::Break) {
            self.actor.update_bg_check_info(&play.col, 5.0, 20.0, 8.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            self.collider.update(&self.actor);
            self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
        self.actor.set_focus(4.0);
    }

    /// `EnYukabyun_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(BAKE)), actor_draw_matrix(rs)));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
