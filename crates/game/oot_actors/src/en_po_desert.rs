//! `En_Po_Desert` (`ovl_En_Po_Desert/z_en_po_desert.c`): the Poe that leads the way over the Haunted
//! Wasteland, seen through the Lens of Truth: `object_po_field`'s, a Poe's of Hyrule Field.
//!
//! It turns at a point of its path until Link's within 200 (at the first, only with the Lens on), then
//! goes on to the next at 3 to 8 a frame, swaying; the first time it speaks (0x600B). At the path's end
//! it spins and shrinks away. Without the Lens it isn't drawn (its light is) and can't be targeted.
//!
//! The whole overlay is ported. Its light doesn't shade the desert (BACKLOG #80), as the other Poes'.
//!
//! The original's: the Haunted Wasteland, path 0.
//!
//! Params: `pathIdx` bits 8 to 15 (`actor.params` becomes it at init).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_s, cos_s, sin_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{Anim, SkelAnimeStd};

use crate::bg_mori::actor_base;
use crate::en_po_field::{LANTERN_BAKE, NAVI_ENEMY_POE_WASTELAND, PO_FIELD, SEG_ENV, SEG_INFO_ENV, SEG_LIGHT, SEG_SETUP, actor_model, morph_to_loop, morph_to_play_once, setup, to_s16};
use crate::en_poh::{NA_SE_EN_PO_DISAPPEAR, NA_SE_EN_PO_FLY};

/// `ACTOR_EN_PO_DESERT` (`actor_table.h`: 0x01BF).
pub const ACTOR_EN_PO_DESERT: i16 = 0x01BF;

/// `ACTOR_FLAG_IGNORE_QUAKE` (`actor.h`: 1 << 12).
const ACTOR_FLAG_IGNORE_QUAKE: u32 = 1 << 12;

/// `En_Po_Desert_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_PO_DESERT,
    name: "En_Po_Desert",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_REACT_TO_LENS | ACTOR_FLAG_IGNORE_QUAKE,
    object: PO_FIELD,
    schema: &SCHEMA,
};

pub const PATH_IDX: Field = Field::params("pathIdx", 8, 8, Kind::PathIndex, "the way it leads");

/// "I'll show you the way" (`message_data.h`: 0x600B).
pub const TEXT_FOLLOW_ME: u16 = 0x600B;

/// En_Po_Desert's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PATH_IDX],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(TEXT_FOLLOW_ME).cond("Link within 200 of its first point with the Lens on").note("the one who's come so far may follow it"),
        TextLine::new(0x065C).cond("C-Up while it's targeted").note("Navi: a Poe: it doesn't spook easily"),
    ],
};

/// `sColliderCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT3, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 50, y_shift: 20, pos: [0, 0, 0] },
};

/// `baseLightPos`.
const BASE_LIGHT_POS: Vec3 = Vec3::new(0.0, 1400.0, 0.0);

fn body_bake(xlu: bool) -> &'static str {
    if xlu { "En_Po_Desert/xlu" } else { "En_Po_Desert/opa" }
}

/// The skeleton with `EnPoDesert_Draw`'s segments, translucent as it goes.
pub fn bakes() -> Vec<MeshBake> {
    [false, true]
        .map(|xlu| MeshBake {
            name: body_bake(xlu).into(),
            object: PO_FIELD.into(),
            segments: vec![
                (SEG_LIGHT, BakeSegment::DynamicColor { env: true, prim: false }),
                (SEG_INFO_ENV, BakeSegment::DynamicColor { env: true, prim: false }),
                (SEG_SETUP, setup(xlu)),
            ],
            prelude: vec![],
            body: BakeBody::Skeleton { file: PO_FIELD.into(), symbol: "gPoeFieldSkel".into(), limbs: vec![] },
        })
        .into()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForPlayer,
    MoveToNextPoint,
    Disappear,
}

pub struct EnPoDesert {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    /// `gPoeFieldFloatAnim`, `gPoeFieldDisappearAnim`.
    anims: [Option<Anim>; 2],
    pub action: Action,
    pub action_timer: i16,
    pub speed_modifier: i16,
    pub current_path_point: usize,
    pub path: usize,
    pub target_y: f32,
    pub y_diff: f32,
    pub init_dist_to_next_point: f32,
    /// `lightColor`.
    pub light_color: [u8; 4],
    /// The lantern's flicker (`color`, drawn anew each frame).
    pub lantern_color: [u8; 3],
    light_node: Option<LightNode>,
    pub collider: ColliderCylinder,
}

impl EnPoDesert {
    /// `EnPoDesert_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_POE_WASTELAND;
        actor.culling_volume_distance = 2000.0;
        actor.target_arrow_offset = 3200.0;
        let mut anims = [None, None];
        let mut skeleton = None;
        if let Some(a) = play.assets.clone() {
            let load = |n: &str| a.animation(PO_FIELD, n).map_err(|e| log::error!("En_Po_Desert: {e:#}")).ok();
            anims = [load("gPoeFieldFloatAnim"), load("gPoeFieldDisappearAnim")];
            skeleton = a.skeleton(PO_FIELD, "gPoeFieldSkel").map_err(|e| log::error!("En_Po_Desert: {e:#}")).ok();
        }
        let limbs = skeleton.as_ref().map_or(9, |s| s.limbs.len());
        let h = actor.home_pos;
        let light_node = play.light_ctx.insert_light(LightInfo::point_no_glow(to_s16(h.x), to_s16(h.y), to_s16(h.z), [255; 3], 200));
        actor.shape_init(0.0, ShadowDraw::Circle, 37.0);
        let path = PATH_IDX.get(actor.params) as usize;
        let mut this = EnPoDesert {
            skel: SkelAnimeStd::init_flex(limbs, anims[0].clone()),
            skeleton,
            anims,
            action: Action::WaitForPlayer,
            action_timer: 0,
            speed_modifier: 0,
            current_path_point: 1,
            path,
            target_y: actor.world_pos.y,
            y_diff: 0.0,
            init_dist_to_next_point: 1.0,
            light_color: [255, 255, 210, 255],
            lantern_color: [255; 3],
            light_node,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            actor,
        };
        this.set_next_path_point(play);
        Box::new(this)
    }

    /// `Actor_WorldDistXZToPoint(&this->actor, &this->actor.home.pos)`.
    fn dist_to_next(&self) -> f32 {
        let d = self.actor.home_pos - self.actor.world_pos;
        (d.x * d.x + d.z * d.z).sqrt()
    }

    /// `EnPoDesert_SetNextPathPoint`.
    fn set_next_path_point(&mut self, play: &PlayState) {
        morph_to_loop(&mut self.skel, &self.anims[1], -6.0);
        let paths = play.setup_path_list();
        let Some(path) = paths.get(self.path) else {
            log::error!("En_Po_Desert: the scene has no path {}", self.path);
            self.actor.kill();
            return;
        };
        self.actor.home_pos = path.point(self.current_path_point);
        self.init_dist_to_next_point = self.dist_to_next().max(1.0);
        self.current_path_point += 1;
        self.y_diff = self.actor.home_pos.y - self.actor.world_pos.y;
        self.actor.speed_xz = 0.0;
        if path.count() == self.current_path_point {
            self.current_path_point = 0;
        }
        self.action = Action::WaitForPlayer;
    }

    /// `EnPoDesert_WaitForPlayer`.
    fn wait_for_player(&mut self, play: &mut PlayState) {
        self.actor.play_sfx_flagged(NA_SE_EN_PO_FLY - SFX_FLAG);
        let first = self.current_path_point == 2;
        if self.actor.xz_dist_to_player < 200.0 && (!first || play.actors.lens_active) {
            if first {
                if play.play_in_cs_mode() {
                    self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x800);
                    return;
                }
                play.start_textbox(TEXT_FOLLOW_ME, None);
            }
            // EnPoDesert_SetupMoveToNextPoint.
            morph_to_loop(&mut self.skel, &self.anims[0], -5.0);
            self.action = Action::MoveToNextPoint;
        } else {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x800);
        }
    }

    /// `EnPoDesert_MoveToNextPoint`.
    fn move_to_next_point(&mut self, play: &mut PlayState) {
        if self.action_timer != 0 {
            self.action_timer -= 1;
        }
        let sway = (self.action_timer as f32 * (std::f32::consts::PI / 20.0)).sin() * 5.0;
        let yaw = self.actor.shape_rot.y;
        self.actor.world_pos.x += sway * cos_s(yaw);
        self.actor.world_pos.z += sway * sin_s(yaw);
        if self.action_timer == 0 {
            self.action_timer = 40;
        }
        let dist = self.dist_to_next();
        self.actor.world_rot.y = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
        approach_s(&mut self.actor.shape_rot.y, self.actor.world_rot.y.wrapping_add(i16::MIN), 5, 0x400);
        self.actor.speed_xz = (self.speed_modifier as f32 * (std::f32::consts::PI / 32.0)).sin() * 2.5 + 5.5;
        self.actor.play_sfx_flagged(NA_SE_EN_PO_FLY - SFX_FLAG);
        self.target_y = self.actor.home_pos.y - ((dist * self.y_diff) / self.init_dist_to_next_point);
        if dist < 40.0 {
            if self.current_path_point != 0 {
                self.set_next_path_point(play);
            } else {
                // EnPoDesert_SetupDisappear.
                morph_to_play_once(&mut self.skel, &self.anims[1], -6.0);
                self.action_timer = 16;
                self.actor.speed_xz = 0.0;
                audio_play_actor_sfx2(play, NA_SE_EN_PO_DISAPPEAR);
                self.action = Action::Disappear;
            }
        }
    }

    /// `EnPoDesert_Disappear`.
    fn disappear(&mut self) {
        if self.action_timer != 0 {
            self.action_timer -= 1;
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x2000);
        self.light_color[3] = (self.action_timer as f32 * 15.9375) as i32 as u8;
        self.actor.shape_shadow_alpha = self.light_color[3];
        if self.action_timer == 0 {
            self.actor.kill();
        }
    }

    fn seen(&self) -> bool {
        self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0
    }

    /// The bones, limb 7 shrinking as it goes (`EnPoDesert_OverrideLimbDraw`), and limb 7's matrix.
    fn pose(&self, skeleton: &Skeleton, joints: &[[i16; 3]], model: Mat4) -> (Vec<Mat4>, Mat4) {
        let shrink = (self.action == Action::Disappear).then(|| self.action_timer as f32 / 16.0);
        let bones = skeleton.pose_override(joints, |limb, _, _| match shrink {
            Some(s) if limb == 7 => Mat4::from_scale(Vec3::splat(s)),
            _ => Mat4::IDENTITY,
        });
        let limb7 = model * bones.get(6).copied().unwrap_or(Mat4::IDENTITY);
        (bones, limb7)
    }
}

impl ActorImpl for EnPoDesert {
    actor_base!();

    /// `EnPoDesert_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
    }

    /// `EnPoDesert_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.skel.update();
        match self.action {
            Action::WaitForPlayer => self.wait_for_player(play),
            Action::MoveToNextPoint => self.move_to_next_point(play),
            Action::Disappear => self.disappear(),
        }
        self.actor.move_forward();
        // EnPoDesert_UpdateSpeedModifier.
        if self.speed_modifier == 0 {
            self.speed_modifier = 32;
        }
        self.speed_modifier -= 1;
        self.actor.world_pos.y = sin_s(self.speed_modifier.wrapping_mul(0x800)) * 13.0 + self.target_y;
        self.actor.update_bg_check_info(&play.col, 0.0, 27.0, 60.0, UPDBGCHECKINFO_FLAG_2);
        self.actor.set_focus(42.0);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if play.actors.lens_active {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS;
            self.actor.shape_shadow_draw = ShadowDraw::Circle;
        } else {
            self.actor.shape_shadow_draw = ShadowDraw::None;
            self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_REACT_TO_LENS);
        }
    }

    /// `EnPoDesert_PostLimbDraw`'s light, 1400 up limb 7, its colour drawn anew.
    fn draw_update(&mut self, play: &mut PlayState) {
        let Some(skeleton) = self.skeleton.clone() else { return };
        let model = actor_model(&RenderState::of(&self.actor), self.actor.flags, play.game_camera.quake_offset);
        let (_, limb7) = self.pose(&skeleton, &self.skel.joint_table, model);
        let at = limb7.transform_point3(BASE_LIGHT_POS);
        let rand = play.rand.zero_one();
        self.lantern_color = [(rand * 30.0) as i16 as u8 + 225, (rand * 100.0) as i16 as u8 + 155, (rand * 160.0) as i16 as u8 + 95];
        play.light_ctx.set_info(self.light_node, LightInfo::point_no_glow(to_s16(at.x), to_s16(at.y), to_s16(at.z), self.lantern_color, 200));
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnPoDesert_Draw`: all translucent's list, through the Lens only.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton), true) = (&rs.joints, &self.skeleton, self.seen()) else { return };
        let model = actor_model(rs, self.actor.flags, play.game_camera.quake_offset);
        let (bones, limb7) = self.pose(skeleton, &joints.rot, model);
        let mut sv = SegmentValues::default();
        sv.env[SEG_LIGHT as usize] = Some(self.light_color);
        sv.env[SEG_INFO_ENV as usize] = Some([255, 85, 0, 255]);
        let bake = body_bake(self.action == Action::Disappear);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: model, bones, params: DrawParams { segments: Some(sv), ..Default::default() } });
        let c = self.lantern_color;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([c[0], c[1], c[2], 255]);
        sv.env[SEG_INFO_ENV as usize] = Some([255, 85, 0, 255]);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(LANTERN_BAKE)), transform: limb7, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
