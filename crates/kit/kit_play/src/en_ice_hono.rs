//! `En_Ice_Hono` (`ovl_En_Ice_Hono/z_en_ice_hono.c`): blue fire (`gEffFire1DL` of `gameplay_keep`).
//!
//! - -1: a flame that burns where it stands, to be caught in a bottle (`GI_MAX`, within 60).
//! - 0: let out of the bottle: it falls, growing, and on the floor throws out eight flames (1) and
//!   spreads for 60 frames, ten more (2) after 14, melting red ice (`Bg_Ice_Shelter`) from the 21st
//!   to about the 50th. In the air it goes out after 200 frames.
//! - 1 and 2: the small flames thrown out, 44 frames.
//!
//! -1 and 0 light the room (155, 210, 255), 1400 round, flickering. The flames face the camera.
//!
//! The whole overlay is ported.
//!
//! The original's: the Ice Cavern's rooms 5, 9 and 11, Ganon's Castle's water trial: -1.
//!
//! Params: `kind` (the whole word): -1 the flame to catch, 0 poured out, 1 and 2 its small flames.
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, sin_s, step_to_f};
use glam::{Mat4, Vec3};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use kit_world::actor_schema::{ActorSchema, Field, Kind};
use kit_world::audio::sfx::SFX_FLAG;
use kit_world::collision_check::*;
use kit_world::get_item::{actor_has_parent, offer_get_item_range};
use kit_world::item::GI_MAX;
use kit_world::lights::{LightInfo, LightNode};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::helpers::{FIRE_BAKE, SEG_FIRE_COLORS as SEG_COLORS, SEG_FIRE_SCROLL as SEG_SCROLL, actor_base, fire_scroll, player_pos};

/// `ACTOR_EN_ICE_HONO` (`actor_table.h`: 0x00F0).
pub const ACTOR_EN_ICE_HONO: i16 = 0x00F0;
/// `NA_SE_EV_FIRE_PILLAR_S` (`environmentbank_table.h`: 0x28A3), `NA_SE_IT_FLAME`
/// (`itembank_table.h`: 0x1848).
pub const NA_SE_EV_FIRE_PILLAR_S: u16 = 0x28A3;
pub const NA_SE_IT_FLAME: u16 = 0x1848;

/// `En_Ice_Hono_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_ICE_HONO, name: "En_Ice_Hono", category: ACTORCAT_ITEMACTION, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

pub const KIND: Field = Field::whole(
    "kind",
    Kind::Named(&[(-1, "a flame to catch"), (0, "poured out of a bottle"), (1, "a small flame of the first burst"), (2, "a small flame of the second")]),
    "which flame (only -1 is placed)",
);

/// En_Ice_Hono's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };

pub const CAPTURABLE: i16 = -1;
pub const DROPPED: i16 = 0;

const NO_AC: ColliderElementDamageInfoACInit = ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 };

/// `sCylinderInitCapturableFlame`.
pub const CYLINDER_INIT_CAPTURABLE: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: NO_AC,
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 80, y_shift: 0, pos: [0, 0, 0] },
};
/// `sCylinderInitDroppedFlame`.
pub const CYLINDER_INIT_DROPPED: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_OTHER, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_2, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: NO_AC,
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 12, height: 60, y_shift: 0, pos: [0, 0, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    CapturableFlame,
    DropFlame,
    SpreadFlames,
    SmallFlameMove,
}

pub struct EnIceHono {
    pub actor: Actor,
    /// `None` for a kind the C has no case for (its `actionFunc` stays `NULL`).
    pub action: Option<Action>,
    pub alpha: i16,
    pub timer: i16,
    /// The flicker's two angles.
    pub unk_154: i16,
    pub unk_156: i16,
    pub small_flame_target_y_scale: f32,
    pub collider: ColliderCylinder,
    pub light_node: Option<LightNode>,
}

impl EnIceHono {
    fn kind(&self) -> i16 {
        KIND.get(self.actor.params)
    }

    /// Whether it's one of the two that light the room.
    fn is_lit(&self) -> bool {
        matches!(self.kind(), CAPTURABLE | DROPPED)
    }

    /// `Lights_PointNoGlowSetInfo` at the flame, 10 up.
    fn light(&self, color: [u8; 3], radius: i16) -> LightInfo {
        let p = self.actor.world_pos;
        LightInfo::point_no_glow(p.x as i16, (p.y as i16).wrapping_add(10), p.z as i16, color, radius)
    }

    /// `EnIceHono_Init` with `_InitCapturableFlame`, `_InitDroppedFlame`, `_InitSmallFlame`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnIceHono {
            actor,
            action: None,
            alpha: 0,
            timer: 0,
            unk_154: 0,
            unk_156: 0,
            small_flame_target_y_scale: 0.0,
            collider: ColliderCylinder::new(&CYLINDER_INIT_DROPPED),
            light_node: None,
        };
        let kind = this.kind();
        let a = &mut this.actor;
        if matches!(kind, -1..=2) {
            a.culling_volume_distance = 1000.0;
            a.culling_volume_scale = 400.0;
            a.culling_volume_downward = 1000.0;
        }
        match kind {
            CAPTURABLE => {
                a.target_mode = 0; // ATTENTION_RANGE_0
                a.target_arrow_offset = 60.0;
                a.scale = Vec3::splat(0.0074);
                a.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                a.set_focus(10.0);
                this.collider = ColliderCylinder::new(&CYLINDER_INIT_CAPTURABLE);
                this.collider.update(a);
                a.col_chk_info.mass = MASS_IMMOVABLE;
                // EnIceHono_SetupActionCapturableFlame.
                a.shape_y_offset = -1000.0;
                this.action = Some(Action::CapturableFlame);
                this.alpha = 255;
            }
            DROPPED => {
                a.scale = Vec3::splat(0.00002);
                a.gravity = -0.3;
                a.min_velocity_y = -4.0;
                a.shape_y_offset = 0.0;
                a.shape_rot = Default::default();
                a.world_rot = Default::default();
                this.collider.update(a);
                this.collider.dim.radius = (a.scale.x * 4000.4) as i16;
                this.collider.dim.height = (a.scale.y * 8000.2) as i16;
                a.col_chk_info.mass = 253;
                // EnIceHono_SetupActionDroppedFlame.
                this.action = Some(Action::DropFlame);
                this.timer = 200;
                this.alpha = 255;
            }
            1 | 2 => {
                a.scale = Vec3::splat(0.0008);
                a.gravity = -0.3;
                a.min_velocity_y = -4.0;
                a.shape_y_offset = 0.0;
                // EnIceHono_SetupActionSmallFlame.
                this.action = Some(Action::SmallFlameMove);
                this.timer = 44;
                this.alpha = 255;
                let (base, speed) = if kind == 1 { (0.004, 1.6) } else { (0.003, 2.0) };
                this.small_flame_target_y_scale = (play.rand.zero_one() * 0.005) + base;
                this.actor.speed_xz = (play.rand.zero_one() * speed) + 0.5;
            }
            _ => {}
        }
        if this.is_lit() {
            this.light_node = play.light_ctx.insert_light(this.light([155, 210, 255], 0));
            // Rand_ZeroOne() * (0x1FFFF / 2.0f), an s16 of up to 65535.5.
            this.unk_154 = (play.rand.zero_one() * (0x1FFFF as f32 / 2.0)) as i32 as i16;
            this.unk_156 = (play.rand.zero_one() * (0x1FFFF as f32 / 2.0)) as i32 as i16;
        }
        Box::new(this)
    }

    /// `EnIceHono_InBottleRange`: within 60. @bug (game): the second check, within 40 of a point 40
    /// from Link towards the flame, is always met then.
    fn in_bottle_range(&self, play: &PlayState) -> bool {
        if self.actor.xz_dist_to_player < 60.0 {
            let yaw = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
            let p = player_pos(play);
            let (x, z) = (sin_s(yaw) * 40.0 + p.x, cos_s(yaw) * 40.0 + p.z);
            // EnIceHono_XZDistanceSquared.
            let (dx, dz) = (x - self.actor.world_pos.x, z - self.actor.world_pos.z);
            return dx * dx + dz * dz <= 40.0 * 40.0;
        }
        false
    }

    /// `EnIceHono_CapturableFlame`.
    fn capturable_flame(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
        } else if self.in_bottle_range(play) {
            offer_get_item_range(play, &self.actor, GI_MAX, 60.0, 100.0);
        }
        if self.actor.xz_dist_to_player < 200.0 {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
        self.actor.play_sfx_flagged2(NA_SE_EV_FIRE_PILLAR_S - SFX_FLAG);
    }

    /// `n` small flames of `kind` thrown out, `step` apart, each up to 500 off either way.
    fn throw_out(&self, play: &mut PlayState, n: i32, step: i32, kind: i16) {
        for i in 0..n {
            let yaw = (((play.rand.zero_one() * 1000.0) as i32 + i * step) - 0x1F4) as i16;
            let _ = play.actor_spawn(ACTOR_EN_ICE_HONO, self.actor.world_pos, [0, yaw, 0], kind);
        }
    }

    /// `EnIceHono_DropFlame`.
    fn drop_flame(&mut self, play: &mut PlayState) {
        let landed = self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0;
        step_to_f(&mut self.actor.scale.x, 0.0017, 0.00008);
        self.actor.scale.z = self.actor.scale.x;
        step_to_f(&mut self.actor.scale.y, 0.0017, 0.00008);
        if landed {
            self.throw_out(play, 8, 0x2000, 1);
            // EnIceHono_SetupActionSpreadFlames.
            self.action = Some(Action::SpreadFlames);
            self.timer = 60;
            self.alpha = 255;
        }
        self.actor.move_forward();
        let r = self.actor.scale.x * 3500.0;
        self.actor.update_bg_check_info(&play.col, 10.0, r, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        self.collider.update(&self.actor);
        self.collider.dim.radius = (self.actor.scale.x * 4000.0) as i16;
        self.collider.dim.height = (self.actor.scale.y * 8000.0) as i16;
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if self.timer <= 0 {
            self.actor.kill();
        }
    }

    /// The last 25 frames: 10 of alpha a frame.
    fn fade(&mut self) {
        if self.timer < 25 {
            self.alpha = (self.alpha - 10).clamp(0, 255);
        }
    }

    /// `EnIceHono_SpreadFlames`.
    fn spread_flames(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        if self.timer > 20 {
            step_to_f(&mut a.scale.x, 0.011, 0.00014);
            step_to_f(&mut a.scale.y, 0.006, 0.00012);
        } else {
            step_to_f(&mut a.scale.x, 0.0001, 0.00015);
            step_to_f(&mut a.scale.y, 0.0001, 0.00015);
        }
        a.scale.z = a.scale.x;
        a.move_forward();
        let r = a.scale.x * 3500.0;
        a.update_bg_check_info(&play.col, 10.0, r, 0.0, UPDBGCHECKINFO_FLAG_2);
        self.fade();
        if self.alpha > 100 && self.timer < 40 {
            self.collider.update(&self.actor);
            self.collider.dim.radius = (self.actor.scale.x * 6000.0) as i16;
            self.collider.dim.height = (self.actor.scale.y * 8000.0) as i16;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        if self.timer == 46 {
            self.throw_out(play, 10, 0x1999, 2);
        }
        if self.timer <= 0 {
            self.actor.kill();
        }
    }

    /// `EnIceHono_SmallFlameMove`.
    fn small_flame_move(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        if self.timer > 20 {
            step_to_f(&mut a.scale.x, 0.006, 0.00016);
            step_to_f(&mut a.scale.y, self.small_flame_target_y_scale * 0.667, 0.00014);
        } else {
            step_to_f(&mut a.scale.x, 0.0001, 0.00015);
            step_to_f(&mut a.scale.y, 0.0001, 0.00015);
        }
        a.scale.z = a.scale.x;
        step_to_f(&mut a.speed_xz, 0.0, 0.06);
        a.move_forward();
        a.update_bg_check_info(&play.col, 10.0, 10.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        self.fade();
        if self.timer <= 0 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnIceHono {
    actor_base!();

    /// `EnIceHono_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
    }

    /// `EnIceHono_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        }
        if self.kind() == DROPPED {
            self.actor.play_sfx_flagged2(NA_SE_IT_FLAME - SFX_FLAG);
        }
        if self.is_lit() {
            self.unk_154 = self.unk_154.wrapping_add(0x1111);
            self.unk_156 = self.unk_156.wrapping_add(0x4000);
            let (sin156, sin154) = (sin_s(self.unk_156), sin_s(self.unk_154));
            let intensity = (play.rand.zero_one() * 0.05) + ((sin154 * 0.125) + (sin156 * 0.1)) + 0.425;
            let c = |v: f32| (v * intensity) as i32 as u8;
            play.light_ctx.set_info(self.light_node, self.light([c(155.0), c(210.0), c(255.0)], 1400));
        }
        match self.action {
            Some(Action::CapturableFlame) => self.capturable_flame(play),
            Some(Action::DropFlame) => self.drop_flame(play),
            Some(Action::SpreadFlames) => self.spread_flames(play),
            Some(Action::SmallFlameMove) => self.small_flame_move(play),
            None => {}
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    /// `EnIceHono_Draw`: `gEffFire1DL` facing the camera, prim (170, 255, 255, alpha), env (0, 150,
    /// 255, 0).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &fire_scroll(play.gameplay_frames));
        sv.read(SEG_COLORS, &[(0xFA00_8080, u32::from_be_bytes([170, 255, 255, self.alpha as u8])), (0xFB00_0000, 0x0096_FF00), (0xDF00_0000, 0)]);
        let angle = binang_to_rad(play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_add(i16::MIN));
        let transform = actor_draw_matrix(rs) * Mat4::from_rotation_y(angle);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(FIRE_BAKE)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
