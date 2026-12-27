//! `En_Bom_Chu` (`ovl_En_Bom_Chu/z_en_bom_chu.c`): a Bombchu, the bomb that runs along floors, walls
//! and ceilings. Link takes one out in his hand (`Player_InitExplosiveIA`), and puts it down.
//!
//! In his hand it waits (`EnBomChu_WaitForRelease`), its fuse of 120 frames already running. Let go
//! it starts from Link's feet the way he faces at a speed of 8, can be locked on to, and follows the
//! surface under it (`EnBomChu_Move`): a line along its own up axis finds what it's on, one ahead a
//! wall to climb; past an edge, lines back, left and right under it find the next face, else it
//! blows. Its three axes turn with the surface's normal (`EnBomChu_UpdateFloorPoly`). A hit, a touch
//! (of anything but Link) or the fuse's end sets it off: an `En_Bom` with no fuse left in its place
//! (`EnBomChu_Explode`), with 40 bubbles under water.
//!
//! Its two red trails (`EFFECT_BLURE1`, 16 frames) run from its tail to each side, and it shakes from
//! side to side (`visualJitter`). Its body's colour blinks to red, faster at 40 frames left and at 10.
//! On water it leaves ripples as it goes in and comes out, and bubbles within.
//!
//! **@bug (game)**: `Matrix_RotateAxis` is given an axis that isn't a unit vector, so its left axis
//! shrinks and skews a little at each turn. The other `@bug` (a crash when it's let go with no floor
//! under Link) can't be kept: it blows there instead.
//!
//! Params: none (`Player_InitExplosiveIA` gives 0).
//! Flags: none.

use glam::Vec3;
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_WATER, UPDBGCHECKINFO_FLAG_2};
use kit_world::actor_ctx::{ACTORCAT_EXPLOSIVE, ACTORCAT_PLAYER, ActorImpl, ActorProfile, Handling, actor_play_sfx_surface_bomb};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::{NA_SE_IT_BOMBCHU_MOVE, SFX_FLAG};
use kit_world::collision_check::*;
use kit_world::effect::EffectInit;
use kit_world::effect::blure::{EffectBlureInit, EffectBlureInit1};
use kit_world::pack::{BakeBody, BakeSegment, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::surface::{SurfaceType, WALL_FLAG_CRAWLSPACE};
use kit_world::sys_matrix::MtxF;

use eng_collision::bgcheck::{BGCHECK_SCENE, BGCHECK_Y_MIN, PolyId};
use eng_math::{cos_s, scaled_step_to_s, sin_s};

use crate::en_bom::{ACTOR_EN_BOM, EnBom};
use crate::helpers::f_acosf;

/// `ACTOR_EN_BOM_CHU` (`actor_table.h`: 0x00DA).
pub const ACTOR_EN_BOM_CHU: i16 = 0x00DA;

/// `En_Bom_Chu_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_BOM_CHU, name: "En_Bom_Chu", category: ACTORCAT_EXPLOSIVE, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// En_Bom_Chu's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema::NONE;

/// `BOMBCHU_SCALE`.
const BOMBCHU_SCALE: f32 = 0.01;

/// `sJntSphElementsInit`: 12 across, hit by all but the two of `0xFFCFFFFF`.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 1,
    model_sphere: eng_collision::math3d::Sphere16 { center: [0, 0, 0], radius: 12 },
    scale: 100,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_1 | OC1_TYPE_2, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };

/// The collider's id (`collider_mut`).
const COL_BODY: u8 = 0;

/// `EnBomChu_Update`'s `blureP1Model`, `blureP2LeftModel` and `blureP2RightModel`.
const BLURE_P1_MODEL: Vec3 = Vec3::new(0.0, 7.0, -6.0);
const BLURE_P2_LEFT_MODEL: Vec3 = Vec3::new(12.0, 0.0, -5.0);
const BLURE_P2_RIGHT_MODEL: Vec3 = Vec3::new(-12.0, 0.0, -5.0);

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnBomChu_WaitForRelease`.
    WaitForRelease,
    /// `EnBomChu_Move`.
    Move,
    /// `EnBomChu_WaitForKill`.
    WaitForKill,
}

/// `EnBomChu`.
pub struct EnBomChu {
    pub actor: Actor,
    pub action: Action,
    /// `timer`: the fuse, from 120; 1 once it has blown.
    pub timer: i16,
    pub axis_forwards: Vec3,
    pub axis_up: Vec3,
    pub axis_left: Vec3,
    pub visual_jitter: f32,
    /// `blure1Index`, `blure2Index`: the left and right trails.
    pub blure1_index: usize,
    pub blure2_index: usize,
    pub collider: ColliderJntSph,
}

/// `EnBomChu_CrossProduct`.
fn cross_product(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new((a.y * b.z) - (a.z * b.y), (a.z * b.x) - (a.x * b.z), (a.x * b.y) - (a.y * b.x))
}

/// `BgCheck_EntityLineTest1` (walls, floors and ceilings, one face), the poly met unless it's a
/// crawlspace's or lets projectiles by.
fn line_test(play: &PlayState, a: Vec3, b: Vec3) -> Option<(Vec3, PolyId)> {
    let (pos, poly) = play.col.entity_line_test(a, b, true, true, true, true)?;
    (play.col.wall_flags(poly) & WALL_FLAG_CRAWLSPACE == 0 && !play.col.is_ignored_by_projectiles(poly)).then_some((pos, poly))
}

impl EnBomChu {
    /// `EnBomChu_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // Actor_ProcessInitChain: ATTENTION_RANGE_2, scale 0.01.
        actor.target_mode = 2;
        actor.scale = Vec3::splat(BOMBCHU_SCALE);
        let mut collider = ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS);
        collider.elements[0].dim.world_sphere.radius = collider.elements[0].dim.model_sphere.radius;
        let blure = EffectBlureInit1 {
            p1_start_color: [250, 0, 0, 250],
            p2_start_color: [200, 0, 0, 130],
            p1_end_color: [150, 0, 0, 100],
            p2_end_color: [100, 0, 0, 50],
            elem_duration: 16,
            unk_flag: 0,
            calc_mode: 0,
        };
        let blure1_index = play.effect_add(EffectInit::Blure(EffectBlureInit::One(blure)));
        let blure2_index = play.effect_add(EffectInit::Blure(EffectBlureInit::One(blure)));
        actor.room = -1;
        Box::new(EnBomChu {
            actor,
            action: Action::WaitForRelease,
            timer: 120,
            axis_forwards: Vec3::ZERO,
            axis_up: Vec3::ZERO,
            axis_left: Vec3::ZERO,
            visual_jitter: 0.0,
            blure1_index,
            blure2_index,
            collider,
        })
    }

    /// `EnBomChu_Explode`: an `En_Bom` with its fuse out in its place, 40 bubbles in water; gone
    /// next frame.
    fn explode(&mut self, play: &mut PlayState) {
        match play.actor_spawn(ACTOR_EN_BOM, self.actor.world_pos, [0, 0, 0], 0) {
            Ok(h) => {
                if let Some(bomb) = play.actors.downcast_mut::<EnBom>(h) {
                    bomb.timer = 0;
                }
            }
            Err(e) => log::debug!("En_Bom_Chu: En_Bom: {e:?}"),
        }
        self.timer = 1;
        self.actor.speed_xz = 0.0;
        if self.actor.y_dist_to_water > 0.0 {
            let pos = self.actor.world_pos;
            for _ in 0..40 {
                play.with_ss(|s| s.bubble_spawn(pos, 1.0, 5.0, 30.0, 0.25));
            }
        }
        self.action = Action::WaitForKill;
    }

    /// `EnBomChu_UpdateFloorPoly`: its axes and `world.rot` turned to the surface `floor_poly`.
    fn update_floor_poly(&mut self, floor_poly: PolyId, play: &mut PlayState) {
        self.actor.floor_poly = Some(floor_poly);
        // COLPOLY_GET_NORMAL.
        let n = play.col.poly(floor_poly).normal;
        let normal = Vec3::new(n[0] as f32 * (1.0 / 32767.0), n[1] as f32 * (1.0 / 32767.0), n[2] as f32 * (1.0 / 32767.0));
        let norm_dot_up = normal.x * self.axis_up.x + normal.y * self.axis_up.y + normal.z * self.axis_up.z;
        if norm_dot_up.abs() >= 1.0 {
            return;
        }
        let angle = f_acosf(norm_dot_up);
        if angle < 0.001 {
            return;
        }
        // @bug (game): the axis isn't normalized.
        let vec = cross_product(self.axis_up, normal);
        self.axis_left = MtxF::rotate_axis(angle, vec).mult_vec3f(self.axis_left);
        self.axis_forwards = cross_product(self.axis_left, normal);
        // Math3D_Vec3fMagnitude.
        let f = self.axis_forwards;
        let magnitude = (f.x * f.x + f.y * f.y + f.z * f.z).sqrt();
        if magnitude < 0.001 {
            self.explode(play);
            return;
        }
        self.axis_forwards *= 1.0 / magnitude;
        self.axis_up = normal;
        let (l, f) = (self.axis_left, self.axis_forwards);
        let mf = MtxF { xx: l.x, yx: l.y, zx: l.z, xy: normal.x, yy: normal.y, zy: normal.z, xz: f.x, yz: f.y, zz: f.z, ..MtxF::IDENTITY };
        let [x, y, z] = mf.to_yxz_rot_s(false);
        // The C's hack against sticking to ledges: x negated (shape.rot.x negates it back).
        self.actor.world_rot.x = x.wrapping_neg();
        self.actor.world_rot.y = y;
        self.actor.world_rot.z = z;
    }

    /// `EnBomChu_WaitForRelease`.
    fn wait_for_release(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            self.explode(play);
            return;
        }
        // Actor_HasNoParent.
        if self.actor.parent.is_none() {
            let Some((pos, yaw)) = play.player.and_then(|h| play.actors.actor(h)).map(|p| (p.world_pos, p.shape_rot.y)) else { return };
            self.actor.world_pos = pos;
            self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
            self.actor.shape_rot.y = yaw;
            self.axis_forwards = Vec3::new(sin_s(yaw), 0.0, cos_s(yaw));
            self.axis_up = Vec3::Y;
            let left = (yaw as i32 + 0x4000) as i16;
            self.axis_left = Vec3::new(sin_s(left), 0.0, cos_s(left));
            self.actor.speed_xz = 8.0;
            // @bug (game): no NULL check on the floor poly, a crash out of bounds. It blows here.
            let Some(floor) = self.actor.floor_poly else {
                log::warn!("En_Bom_Chu: let go with no floor (the C crashes)");
                self.explode(play);
                return;
            };
            self.update_floor_poly(floor, play);
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            actor_play_sfx_surface_bomb(play, &self.actor);
            self.action = Action::Move;
        }
    }

    /// `EnBomChu_Move`.
    fn move_(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 8.0;
        let mut line_length = self.actor.speed_xz * 2.0;
        if self.timer != 0 {
            self.timer -= 1;
        }
        let touched = self.collider.base.oc_flags1 & OC1_HIT != 0 && self.collider.base.oc.and_then(|h| play.actors.actor(h)).is_some_and(|a| a.category != ACTORCAT_PLAYER);
        if self.timer == 0 || self.collider.base.ac_flags & AC_HIT != 0 || touched {
            self.explode(play);
            return;
        }
        let mut pos_a = self.actor.world_pos + self.axis_up * 2.0;
        let mut pos_b = self.actor.world_pos - self.axis_up * 4.0;
        if let Some((pos_up_down, poly_up_down)) = line_test(play, pos_a, pos_b) {
            // Forwards.
            pos_b = self.axis_forwards * line_length + pos_a;
            if let Some((pos_side, poly_side)) = line_test(play, pos_a, pos_b) {
                self.update_floor_poly(poly_side, play);
                self.actor.world_pos = pos_side;
                self.actor.floor_bg_id = poly_side.bg;
                self.actor.speed_xz = 0.0;
            } else {
                if self.actor.floor_poly != Some(poly_up_down) {
                    self.update_floor_poly(poly_up_down, play);
                }
                self.actor.world_pos = pos_up_down;
                self.actor.floor_bg_id = poly_up_down.bg;
            }
        } else {
            self.actor.speed_xz = 0.0;
            line_length *= 3.0;
            pos_a = pos_b;
            let mut found = false;
            for i in 0..3 {
                pos_b = match i {
                    // Backwards, left, right.
                    0 => pos_a - self.axis_forwards * line_length,
                    1 => pos_a + self.axis_left * line_length,
                    _ => pos_a - self.axis_left * line_length,
                };
                if let Some((pos_side, poly_side)) = line_test(play, pos_a, pos_b) {
                    self.update_floor_poly(poly_side, play);
                    self.actor.world_pos = pos_side;
                    self.actor.floor_bg_id = poly_side.bg;
                    found = true;
                    break;
                }
            }
            if !found {
                // No collision nearby.
                self.explode(play);
            }
        }
        let world = self.actor.world_rot;
        scaled_step_to_s(&mut self.actor.shape_rot.x, world.x.wrapping_neg(), 0x800);
        scaled_step_to_s(&mut self.actor.shape_rot.y, world.y, 0x800);
        scaled_step_to_s(&mut self.actor.shape_rot.z, world.z, 0x800);
        self.actor.play_sfx_flagged(NA_SE_IT_BOMBCHU_MOVE - SFX_FLAG);
    }

    /// `EnBomChu_WaitForKill`.
    fn wait_for_kill(&mut self) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            self.actor.kill();
        }
    }

    /// `EnBomChu_ModelToWorld`: a point of the model (at the world's scale), shaken with it.
    fn model_to_world(&self, model_pos: Vec3) -> Vec3 {
        let x = model_pos.x + self.visual_jitter;
        self.actor.world_pos + self.axis_left * x + self.axis_up * model_pos.y + self.axis_forwards * model_pos.z
    }

    /// `EnBomChu_SpawnRipples`.
    fn spawn_ripples(&self, play: &mut PlayState, y: f32) {
        let pos = Vec3::new(self.actor.world_pos.x, y, self.actor.world_pos.z);
        for life in [0, 4, 8] {
            play.with_ss(|s| s.g_ripple_spawn(pos, 70, 500, life));
        }
    }

    /// `EnBomChu_Update`'s ride on a bg actor (`DynaPolyActor_TransformCarriedActor`), its axes
    /// turned with it.
    fn ride(&mut self, play: &PlayState) {
        let yaw = self.actor.shape_rot.y;
        if let Some((pos, dyaw)) = play.col.dyna.carry(self.actor.floor_bg_id, self.actor.world_pos) {
            self.actor.world_pos = pos;
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(dyaw);
            self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(dyaw);
        }
        if yaw != self.actor.shape_rot.y {
            let yaw = self.actor.shape_rot.y.wrapping_sub(yaw);
            let (sin, cos) = (sin_s(yaw), cos_s(yaw));
            for axis in [&mut self.axis_forwards, &mut self.axis_up, &mut self.axis_left] {
                let x = axis.x;
                axis.x = (axis.z * sin) + (cos * x);
                axis.z = (axis.z * cos) - (sin * x);
            }
        }
    }
}

/// The bake: `gBombchuDL`, its env colour dynamic.
const BAKE: &str = "En_Bom_Chu/body";
/// The env colour's segment.
const SEG_COLOR: u8 = 0x0B;

/// `EnBomChu_Draw`'s list after `Gfx_SetupDL_25Opa`.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gBombchuDL".into())]),
    }]
}

/// `EnBomChu_Draw`'s env colour at `timer`: from (9, 9, 35) to (218, 43, 0), a blink every 20 frames,
/// every 10 below 40, every other frame below 10.
pub fn env_color(timer: i16) -> [u8; 4] {
    let (mut blink_time, blink_half_period) = if timer >= 40 {
        (timer as i32 % 20, 10)
    } else if timer >= 10 {
        (timer as i32 % 10, 5)
    } else {
        (timer as i32 & 1, 1)
    };
    if blink_time > blink_half_period {
        blink_time = 2 * blink_half_period - blink_time;
    }
    let color_intensity = blink_time as f32 / blink_half_period as f32;
    [(9.0 + (color_intensity * 209.0)) as u8, (9.0 + (color_intensity * 34.0)) as u8, (35.0 + (color_intensity * -35.0)) as u8, 255]
}

impl ActorImpl for EnBomChu {
    fn handling(&self) -> Handling {
        Handling { always_put_down: true, ..Default::default() }
    }
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBomChu_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.actor.floor_bg_id != BGCHECK_SCENE {
            self.ride(play);
        }
        match self.action {
            Action::WaitForRelease => self.wait_for_release(play),
            Action::Move => self.move_(play),
            Action::WaitForKill => self.wait_for_kill(),
        }
        self.actor.move_xyz();
        let p = self.actor.world_pos;
        self.collider.elements[0].dim.world_sphere.center = [p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16];
        play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.collider);
        if self.action != Action::WaitForRelease {
            play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.collider);
        }
        self.actor.set_focus(0.0);
        if self.action == Action::Move {
            let width = 5.0 + (play.rand.zero_one() * 3.0);
            self.visual_jitter = width * sin_s((((play.rand.zero_one() * 0x200 as f32) + 0x3000 as f32) * self.timer as f32) as i32 as i16);
            let p1 = self.model_to_world(BLURE_P1_MODEL);
            for (index, model) in [(self.blure1_index, BLURE_P2_LEFT_MODEL), (self.blure2_index, BLURE_P2_RIGHT_MODEL)] {
                let p2 = self.model_to_world(model);
                if let Some(b) = play.effect_blure_mut(index) {
                    b.add_vertex(p1, p2);
                }
            }
            let p = self.actor.world_pos;
            if let Some(water_y) = play.bg_check_get_water_surface_all_hack(p.x, p.z, p.y) {
                self.actor.y_dist_to_water = water_y - p.y;
                if self.actor.y_dist_to_water < 0.0 {
                    if self.actor.bg_check_flags & BGCHECKFLAG_WATER != 0 {
                        self.spawn_ripples(play, water_y);
                    }
                    self.actor.bg_check_flags &= !BGCHECKFLAG_WATER;
                } else {
                    if self.actor.bg_check_flags & BGCHECKFLAG_WATER == 0 && self.timer != 120 {
                        self.spawn_ripples(play, water_y);
                    } else {
                        play.with_ss(|s| s.bubble_spawn(p, 0.0, 3.0, 15.0, 0.25));
                    }
                    self.actor.bg_check_flags |= BGCHECKFLAG_WATER;
                }
            } else {
                self.actor.bg_check_flags &= !BGCHECKFLAG_WATER;
                self.actor.y_dist_to_water = BGCHECK_Y_MIN;
            }
        }
    }

    /// `EnBomChu_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.effect_delete(self.blure1_index);
        play.effect_delete(self.blure2_index);
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.values = vec![self.visual_jitter];
        r.switches = vec![self.timer as u16 as u32];
        r
    }

    /// `EnBomChu_Draw`: shifted by the jitter, `gBombchuDL`. (`func_8002EBCC`'s look-at is the mesh's
    /// texgen.)
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let jitter = rs.values.first().copied().unwrap_or(0.0);
        let timer = rs.switches.first().copied().unwrap_or(0) as u16 as i16;
        let transform = kit_world::play::actor_draw_matrix(rs) * glam::Mat4::from_translation(Vec3::new(jitter * (1.0 / BOMBCHU_SCALE), 0.0, 0.0));
        let mut sv = eng_gfx::SegmentValues::default();
        sv.env[SEG_COLOR as usize] = Some(env_color(timer));
        out.opa.push(eng_gfx::DrawCmd { mesh: eng_gfx::MeshKey::named(keys::bake(BAKE)), transform, bones: Vec::new(), params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == COL_BODY).then_some(ColliderMut::JntSph(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
