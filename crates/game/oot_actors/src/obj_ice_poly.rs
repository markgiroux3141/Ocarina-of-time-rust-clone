//! `Obj_Ice_Poly` (`ovl_Obj_Ice_Poly/z_obj_ice_poly.c`): the block of ice round a frozen switch or
//! hookshot block, its parent, of `gameplay_keep` (`gEffIceFragment3DL`).
//!
//! While it stands its parent's `freezeTimer` is kept at 40, so the parent doesn't update; touching it
//! freezes Link (`HIT_SPECIAL_EFFECT_ICE`), weapons bounce off it, and it glitters. Hit by fire
//! (`0x00020800`: a fire arrow, Din's Fire) it shows itself (one-point 5120, 40 frames), waits as many
//! frames as the hit's damage, then melts over 40 frames (`NA_SE_EV_ICE_MELT`), steaming, and is gone.
//! Its parent gone, it goes too.
//!
//! The whole overlay is ported. Left out: its highlight (`func_8002ED80`), kept as data, as for
//! `En_GirlA`.
//!
//! The original's: no room places it: `Obj_Switch` and `Obj_Hsblock` spawn it (the Forest Temple's
//! room 14's switch 0x2192).
//!
//! Params: `type` bits 0 to 7 (0 half size, 1 whole, 2 one and a half; more: nothing);
//! `switchFlag` bits 8 to 15 (its switch's, kept and not read).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;

/// `ACTOR_OBJ_ICE_POLY` (`actor_table.h`: 0x011E).
pub const ACTOR_OBJ_ICE_POLY: i16 = 0x011E;
const BAKE: &str = "Obj_Ice_Poly/ice";
const SEG_SCROLL: u8 = 0x08;
const SEG_ENV: u8 = 0x0B;
/// `NA_SE_EV_ICE_MELT` (`environmentbank_table.h`: 0x28A2).
pub const NA_SE_EV_ICE_MELT: u16 = 0x28A2;
pub const ONEPOINT_MELT: i16 = 5120;

/// `Obj_Ice_Poly_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_OBJ_ICE_POLY, name: "Obj_Ice_Poly", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// `params & 0xFF`, `PARAMS_GET_U(params, 8, 8)`.
pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "half size"), (1, "whole"), (2, "one and a half")]), "its size (3 and more: nothing)");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::Unused, "its switch's flag: kept, not read");

/// Obj_Ice_Poly's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE, SWITCH_FLAG], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInitIce`: freezes what touches it; taken by fire.
pub const CYLINDER_INIT_ICE: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_ICE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0002_0800, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 50, height: 120, y_shift: 0, pos: [0, 0, 0] },
};
/// `sCylinderInitHard`: what the other weapons bounce off.
pub const CYLINDER_INIT_HARD: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HARD, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x4E01_F7F6, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 50, height: 120, y_shift: 0, pos: [0, 0, 0] },
};
const COL_ICE: u8 = 0;
const COL_HARD: u8 = 1;

/// `sScale`, `sOffsetY`, by type; `sColorWhite`, `sColorGray`.
pub const SCALE: [f32; 3] = [0.5, 1.0, 1.5];
pub const OFFSET_Y: [f32; 3] = [-25.0, 0.0, -20.0];
const COLOR_WHITE: [u8; 4] = [250, 250, 250, 255];
const COLOR_GRAY: [u8; 4] = [180, 180, 180, 255];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Melt,
}

pub struct ObjIcePoly {
    /// `actor.params` is the type.
    pub actor: Actor,
    pub action: Action,
    pub alpha: u8,
    /// `unk_151`: the switch's flag.
    pub unk_151: u8,
    pub melt_timer: i16,
    pub ice_collider: ColliderCylinder,
    pub hard_collider: ColliderCylinder,
}

/// The draw's scroll at `gameplayFrames`.
fn ice_scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, frames % 0x100, 0x20, 0x10, 1, 0, frames.wrapping_mul(2) % 0x100, 0x40, 0x20)
}

/// The ice: its env colour (0, 50, 100, `alpha`) the draw's, its scroll on segment 8.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(ice_scroll(0))), (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_ENV],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffIceFragment3DL".into())]),
    }]
}

impl ObjIcePoly {
    /// `ObjIcePoly_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        let unk_151 = SWITCH_FLAG.value(actor.params) as u8;
        let ty = TYPE.get(actor.params);
        let mut this = ObjIcePoly {
            actor,
            action: Action::Idle,
            alpha: 255,
            unk_151,
            melt_timer: 0,
            ice_collider: ColliderCylinder::new(&CYLINDER_INIT_ICE),
            hard_collider: ColliderCylinder::new(&CYLINDER_INIT_HARD),
        };
        this.actor.params = ty;
        let Some(&scale) = SCALE.get(ty as usize) else {
            this.actor.kill();
            return Box::new(this);
        };
        this.actor.scale = Vec3::splat(scale);
        this.actor.world_pos.y = OFFSET_Y[ty as usize] + this.actor.home_pos.y;
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        for c in [&mut this.ice_collider, &mut this.hard_collider] {
            c.update(&this.actor);
            c.dim.radius = (c.dim.radius as f32 * scale) as i16;
            c.dim.height = (c.dim.height as f32 * scale) as i16;
        }
        this.actor.set_focus(scale * 30.0);
        Box::new(this)
    }

    /// `actor.params` as `ObjIcePoly_Init` leaves them: the type.
    pub fn ty(&self) -> i16 {
        // schema: `type`, written over the params at init.
        self.actor.params
    }

    /// `Rand_S16Offset(base, range) * (Rand_ZeroOne() < 0.5f ? -1 : 1)`.
    fn rand_offset(play: &mut PlayState, base: i16, range: i16) -> f32 {
        let v = play.rand.s16_offset(base, range) as f32;
        if play.rand.zero_one() < 0.5 { -v } else { v }
    }

    fn freeze_parent(&self, play: &mut PlayState) {
        if let Some(p) = self.actor.parent.and_then(|h| play.actors.actor_mut(h)) {
            p.freeze_timer = 40;
        }
    }

    /// `ObjIcePoly_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.ice_collider.base.ac_flags & AC_HIT != 0 {
            let damage = self.ice_collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.damage);
            self.melt_timer = -(damage as i16);
            self.actor.focus_rot.y = self.actor.yaw_towards_player;
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(ONEPOINT_MELT, 40, me, CAM_ID_MAIN);
            self.action = Action::Melt;
        } else if self.actor.parent.is_some() {
            self.freeze_parent(play);
            play.collision_check_set_at(&self.actor, COL_ICE, &mut self.ice_collider);
            play.collision_check_set_ac(&self.actor, COL_ICE, &mut self.ice_collider);
            play.collision_check_set_oc(&self.actor, COL_ICE, &mut self.ice_collider);
            play.collision_check_set_ac(&self.actor, COL_HARD, &mut self.hard_collider);
        } else {
            self.actor.kill();
        }
        let (p, s) = (self.actor.world_pos, self.actor.scale);
        let x = p.x + s.x * Self::rand_offset(play, 15, 15);
        let y = p.y + s.y * play.rand.s16_offset(10, 90) as f32;
        let z = p.z + s.z * Self::rand_offset(play, 15, 15);
        if play.gameplay_frames.is_multiple_of(7) {
            play.with_ss(|ss| ss.kirakira_spawn_dispersed(Vec3::new(x, y, z), Vec3::ZERO, Vec3::ZERO, COLOR_WHITE, COLOR_GRAY, 2000, 5));
        }
    }

    /// `ObjIcePoly_Melt`.
    fn melt(&mut self, play: &mut PlayState) {
        let (p, s) = (self.actor.world_pos, self.actor.scale);
        let up = Vec3::Y * s.y;
        for _ in 0..2 {
            let x = p.x + s.x * Self::rand_offset(play, 20, 20);
            let y = p.y + s.y * play.rand.zero_one() * 50.0;
            let z = p.z + s.x * Self::rand_offset(play, 20, 20);
            let scale = (play.rand.s16_offset(0x15E, 0x64) as f32 * s.x) as i16;
            play.with_ss(|ss| ss.func_8002829c(Vec3::new(x, y, z), up, up, COLOR_WHITE, COLOR_GRAY, scale, (s.x * 20.0) as i16));
        }
        if self.melt_timer < 0 {
            self.freeze_parent(play);
            self.melt_timer += 1;
            if self.melt_timer == 0 {
                self.melt_timer = 40;
                audio_play_actor_sfx2(play, NA_SE_EV_ICE_MELT);
            }
        } else {
            if self.melt_timer != 0 {
                self.melt_timer -= 1;
            }
            self.actor.scale.y = SCALE[self.ty() as usize] * (0.5 + (self.melt_timer as f32 * 0.0125));
            self.alpha = self.alpha.wrapping_sub(6);
            if self.melt_timer == 0 {
                self.actor.kill();
            }
        }
    }
}

impl ActorImpl for ObjIcePoly {
    actor_base!();

    /// `ObjIcePoly_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            Action::Melt => self.melt(play),
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_ICE => Some(ColliderMut::Cylinder(&mut self.ice_collider)),
            COL_HARD => Some(ColliderMut::Cylinder(&mut self.hard_collider)),
            _ => None,
        }
    }

    /// `ObjIcePoly_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &ice_scroll(play.gameplay_frames));
        sv.env[SEG_ENV as usize] = Some([0, 50, 100, self.alpha]);
        // Matrix_RotateZYX(0x500, 0, -0x500).
        let m = actor_draw_matrix(rs) * Mat4::from_rotation_z(binang_to_rad(-0x500)) * Mat4::from_rotation_x(binang_to_rad(0x500));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
