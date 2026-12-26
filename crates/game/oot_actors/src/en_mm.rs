//! `En_Mm` (`ovl_En_Mm/z_en_mm.c`): the running man, in Hyrule Field with Link a child (and at the
//! ranch in the credits). From 5:00 to 20:00 he runs his path (`func_80AAE294`,
//! `func_80AADEF0`); at night, once he has stood half a second on flat ground, he sits
//! (`func_80AAE224`) and can be talked to (`func_80AADCD0`), Link's masks read.
//!
//! He wants to be a rabbit: Link wearing the Bunny Hood, he asks for it (0x202A, 0x202B), and
//! answered Yes takes it for 500 Rupees (`Player_UnsetMask`, the slot sold out, ITEMGETINF_3B). From
//! then on he runs at 10 with the hood on, in dust, and knocks Link over
//! (`Actor_SetPlayerKnockbackLargeNoDamage`).
//!
//! Drawn as `EnMm_Draw` does: the skeleton with his mouth on segment 8, the head and torso turned to
//! Link while he sits (`unk_254` 1), and with the hood sold `gLinkChildBunnyHoodDL` on his head, its
//! ears still (Player's bake of it, docs/adr/0012-actor-bakes.md).
//!
//! `@bug (game)`: placed at night, he starts with the running action and the sitting animation
//! (`EnMm_Init`), and slides towards his path's first point sitting until he sits down.
//!
//! Params: bits 0 to 7 his path in the scene's path list.
//! Flags: reads and sets ITEMGETINF_3B (the Bunny Hood sold to him) and INFTABLE_17C (refused him:
//! he goes straight to the question).

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::*;
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, ObjectNeed, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_MORIBLIN_WALK, NA_SE_PL_WALK_GROUND, NA_SE_SY_TRE_BOX_APPEAR};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::env::clock_time;
use oot_game::face_reaction::{MASK_REACTION_SET_RUNNING_MAN, PLAYER_MASK_BUNNY, mask_reaction_get_text_id, player_get_mask};
use oot_game::item::{ITEM_SOLD_OUT, item_give, rupees_change_by};
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::GAMEMODE_END_CREDITS;
use oot_game::skelanime_std::*;
use oot_game::{inf_table, item_get_inf};

use crate::bg_mori::actor_base;
use crate::npc_util::*;

/// `ACTOR_EN_MM` (`actor_table.h`: 0x0162).
pub const ACTOR_EN_MM: i16 = 0x0162;
pub const OBJECT: &str = "object_mm";
/// `OBJECT_LINK_CHILD` (`object_table.h`: 0x0015).
const OBJECT_LINK_CHILD: i16 = 0x0015;

/// `En_Mm_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_MM,
    name: "En_Mm",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 8)`.
pub const PATH: Field = Field::params("path", 0, 8, Kind::PathIndex, "the scene path he runs");

/// Set with the path in one placement (0xFF01); read by nothing.
pub const UNUSED_8: Field = Field::params("params bits 8 to 15", 8, 8, Kind::Unused, "set in one placement (0xFF01); read by nothing");

/// `ITEMGETINF_3B`, `INFTABLE_17C` (`save.h`).
pub const ITEMGETINF_3B: u16 = 0x3B;
pub const INFTABLE_17C: u16 = 0x17C;

/// En_Mm's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PATH, UNUSED_8],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_3B)).reads().sets().note("the Bunny Hood sold: he runs fast, wearing it"),
        FlagUse::new(inf_table!(INFTABLE_17C)).reads().sets().note("refused him the Bunny Hood: straight to the question"),
    ],
    todo: false,
    objects: &[ObjectNeed::new("object_link_child").note("the Bunny Hood he wears once it's sold (Link's own while a child)")],
    texts: &[
        TextLine::new(0x2029).cond("without a mask he has words for").note("there were wild rabbits once"),
        TextLine::new(0x202A).cond("Link wearing the Bunny Hood, the first time").note("those long ears! goes on to the question"),
        TextLine::new(0x202B).cond("Link wearing the Bunny Hood, refused before").note("sell it to me? (a choice)"),
        TextLine::new(0x202D).cond("answered Yes").note("my dream! he takes the hood"),
        TextLine::new(0x202E).cond("after 0x202D").note("500 Rupees; pay the Mask Shop back 50"),
        TextLine::new(0x202C).cond("answered No").note("not the answer I wanted"),
        TextLine::new(0x204D).cond("the Bunny Hood sold").note("nobody is faster than I am now"),
    ],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = push_cylinder(18, 63, OC2_TYPE_2);

/// `RunningManAnimIndex`.
pub const RM_ANIM_RUN: i32 = 0;
pub const RM_ANIM_SIT: i32 = 1;
pub const RM_ANIM_SIT_WAIT: i32 = 2;
pub const RM_ANIM_STAND: i32 = 3;
pub const RM_ANIM_SPRINT: i32 = 4;
pub const RM_ANIM_EXCITED: i32 = 5;
pub const RM_ANIM_HAPPY: i32 = 6;

/// `sAnimationInfo`: animation, speed, mode, morph frames.
const ANIMATION_INFO: [(&str, f32, u8, f32); 7] = [
    ("gRunningManRunAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManSitStandAnim", -1.0, ANIMMODE_ONCE, -7.0),
    ("gRunningManSitWaitAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManSitStandAnim", 1.0, ANIMMODE_ONCE, -7.0),
    ("gRunningManSprintAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManExcitedAnim", 1.0, ANIMMODE_LOOP, -12.0),
    ("gRunningManHappyAnim", 1.0, ANIMMODE_LOOP, -12.0),
];

/// `RunningManMouthTex`, and `EnMm_Draw`'s `mouthTextures` by it (the decomp's enum and its texture
/// names are the opposite way round: 0 is the texture named open).
pub const RM_MOUTH_CLOSED: usize = 0;
pub const RM_MOUTH_OPEN: usize = 1;
const MOUTH_TEXTURES: [&str; 2] = ["gRunningManMouthOpenTex", "gRunningManMouthClosedTex"];

/// `sPathInfo`: the waypoint's step, the next row at an end, and the ends (0 the first point, 1 the
/// last, 2 `unk_1F0`).
const PATH_INFO: [[i32; 4]; 4] = [[0, 1, 0, 0], [1, 1, 0, 1], [1, 3, 2, 1], [-1, 0, 2, 0]];

/// The torso's and the head's limbs (1-based), and `headOffset`: the focus on the head.
const TORSO_LIMB: usize = 8;
const HEAD_LIMB: usize = 15;
const HEAD_OFFSET: Vec3 = Vec3::new(200.0, 800.0, 0.0);
/// `SCREEN_WIDTH`, `SCREEN_HEIGHT` (0x140, 0xF0).
const SCREEN: (i16, i16) = (320, 240);

/// His mesh with a mouth.
pub fn bake_name(mouth: usize) -> String {
    format!("En_Mm/mouth{mouth}")
}

/// The meshes `EnMm_Draw` draws: the skeleton with each mouth (the hood is Player's).
pub fn bakes() -> Vec<MeshBake> {
    (0..MOUTH_TEXTURES.len())
        .map(|i| MeshBake {
            name: bake_name(i),
            object: OBJECT.into(),
            segments: vec![(0x08, BakeSegment::Texture { file: OBJECT.into(), symbol: MOUTH_TEXTURES[i].into() })],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gRunningManSkel".into(), limbs: Vec::new() },
        })
        .collect()
}

/// `func_80AADA70`: whether he runs, after 5:00 and up to a tick past 20:00.
pub fn is_day(day_time: u16) -> bool {
    day_time as i32 > clock_time(5, 0) as i32 && day_time as i32 <= clock_time(20, 0) as i32 + 1
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80AAE224`: sitting down.
    SittingDown,
    /// `func_80AAE294`: running his path.
    Running,
    /// `func_80AAE50C`: standing up.
    StandingUp,
    /// `func_80AAE598`: sitting.
    Sitting,
}

pub struct EnMm {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action: Action,
    pub collider: ColliderCylinder,
    /// `unk_1E0`: the talk (0 none, 1 talking, 2 the next text, 3 standing up: no talking).
    pub talk_state: i32,
    pub mouth_tex_index: usize,
    /// `unk_1E8`: the row of `sPathInfo`.
    pub path_info: usize,
    pub path: usize,
    /// `unk_1F0`: always 2.
    pub unk_1f0: i32,
    pub waypoint: i32,
    pub yaw_to_waypoint: f32,
    pub dist_to_waypoint: f32,
    /// `speedXZ`: the speed he runs up to.
    pub speed_xz: f32,
    pub head_rot: [i16; 3],
    pub torso_rot: [i16; 3],
    /// `unk_254`: bit 0, the head and torso turned to Link.
    pub tracking: bool,
    pub cur_anim_index: i32,
    pub sit_timer: i32,
}

impl EnMm {
    /// `EnMm_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_distance = 4000.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 21.0);
        let anims = ANIMATION_INFO.map(|a| (OBJECT, a.0));
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, "gRunningManSkel"), &anims) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        // sDamageTable is all zeroes.
        actor.col_chk_info.set_info2(None, &IMMOVABLE);
        actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        let mut skel = SkelAnimeStd::init_flex(model.skeleton.limbs.len(), None);
        let run = model.anim(ANIMATION_INFO[0].0);
        let last = run.last_frame();
        skel.change(run, 1.0, 0.0, last, ANIMATION_INFO[0].2, ANIMATION_INFO[0].3);
        actor.target_mode = ATTENTION_RANGE_2;
        actor.gravity = -1.0;
        let mut this = EnMm {
            path: PATH.get(actor.params) as usize,
            actor,
            skel,
            model,
            action: Action::Sitting,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            talk_state: 0,
            mouth_tex_index: RM_MOUTH_CLOSED,
            path_info: 0,
            unk_1f0: 2,
            waypoint: 0,
            yaw_to_waypoint: 0.0,
            dist_to_waypoint: 0.0,
            speed_xz: 3.0,
            head_rot: [0; 3],
            torso_rot: [0; 3],
            tracking: false,
            cur_anim_index: 0,
            sit_timer: 0,
        };
        if is_day(play.save.day_time) {
            this.mouth_tex_index = RM_MOUTH_OPEN;
            this.change_anim(RM_ANIM_RUN);
            this.action = Action::Sitting;
        } else {
            // @bug (game): the module's doc.
            this.mouth_tex_index = RM_MOUTH_CLOSED;
            this.change_anim(RM_ANIM_SIT_WAIT);
            this.action = Action::Running;
        }
        Box::new(this)
    }

    /// `EnMm_ChangeAnim`.
    fn change_anim(&mut self, index: i32) {
        let (name, speed, mode, morph) = ANIMATION_INFO[index as usize];
        let morph = if self.cur_anim_index < 0 || index == self.cur_anim_index { 0.0 } else { morph };
        let anim = self.model.anim(name);
        let last = anim.last_frame();
        let (start, end) = if speed >= 0.0 { (0.0, last) } else { (last, 0.0) };
        self.skel.change(anim, speed, start, end, mode, morph);
        self.cur_anim_index = index;
    }

    /// `func_80AADAA0`: the text on.
    fn talk(&mut self, play: &mut PlayState) -> i32 {
        match play.message_state() {
            TEXT_STATE_CHOICE if play.message_should_advance() => {
                if play.msg_ctx.choice_index == 0 {
                    set_player_text(play, 0x202D);
                    self.tracking = false;
                    self.change_anim(RM_ANIM_HAPPY);
                } else {
                    set_player_text(play, 0x202C);
                    play.save.set_inf_table(INFTABLE_17C);
                }
                2
            }
            TEXT_STATE_EVENT if play.message_should_advance() => {
                // Player_UnsetMask.
                if let Some(p) = player_mut(play) {
                    p.unset_mask();
                }
                item_give(&mut play.save, Some(&mut play.audio), ITEM_SOLD_OUT);
                play.save.set_item_get_inf(ITEMGETINF_3B);
                rupees_change_by(&mut play.save, 500);
                set_player_text(play, 0x202E);
                2
            }
            TEXT_STATE_DONE if play.message_should_advance() => {
                if matches!(player_text(play), 0x202E | 0x202C) {
                    self.tracking = true;
                    self.change_anim(RM_ANIM_SIT_WAIT);
                }
                0
            }
            _ => 1,
        }
    }

    /// `EnMm_GetTextId`.
    pub fn get_text_id(play: &PlayState) -> u16 {
        let text_id = mask_reaction_get_text_id(play, MASK_REACTION_SET_RUNNING_MAN);
        if play.save.get_item_get_inf(ITEMGETINF_3B) {
            if text_id == 0 { 0x204D } else { text_id }
        } else if player_get_mask(play) == PLAYER_MASK_BUNNY {
            if play.save.get_inf_table(INFTABLE_17C) { 0x202B } else { 0x202A }
        } else if text_id == 0 {
            0x2029
        } else {
            text_id
        }
    }

    /// `func_80AADCD0`: talking, or offering to while he's on the screen and Link in front.
    fn update_talk(&mut self, play: &mut PlayState) {
        if self.talk_state == 2 {
            let text = player_text(play);
            play.continue_textbox(text);
            self.talk_state = 1;
        } else if self.talk_state == 1 {
            self.talk_state = self.talk(play);
        } else if process_talk_request(&mut self.actor) {
            self.talk_state = 1;
            if self.cur_anim_index != 5 && matches!(self.actor.text_id, 0x202A | 0x202B) {
                self.change_anim(RM_ANIM_EXCITED);
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            }
        } else {
            let (x, y) = oot_game::target::actor_screen_pos(play.view_proj, &self.actor);
            let yaw_diff = (self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32).abs() as f32;
            if (0..=SCREEN.0).contains(&x) && (0..=SCREEN.1).contains(&y) && yaw_diff <= 17152.0 && self.talk_state != 3 {
                let a = self.actor.clone();
                if offer_talk(play, &a, 100.0) {
                    self.actor.text_id = Self::get_text_id(play);
                }
            }
        }
    }

    /// `EnMm_GetPointCount(play->pathList, this->path) - 1`.
    fn last_point(&self, play: &PlayState) -> i32 {
        play.setup_path_list().get(self.path).map_or(0, |p| p.count() as i32 - 1)
    }

    /// `func_80AADE60` and the yaw and the distance to the waypoint.
    fn aim_at_waypoint(&mut self, play: &PlayState) {
        let Some(path) = play.setup_path_list().get(self.path) else { return };
        let p = path.point((self.waypoint.max(0) as usize).min(path.count() - 1));
        let (dx, dz) = (p.x - self.actor.world_pos.x, p.z - self.actor.world_pos.z);
        self.yaw_to_waypoint = eng_math::rad_to_binang(f_atan2f(dx, dz)) as f32;
        self.dist_to_waypoint = (dx * dx + dz * dz).sqrt();
    }

    /// `func_80AADEF0`: along the path, the next point within 10.44 of this one.
    fn run_path(&mut self, play: &mut PlayState) {
        self.aim_at_waypoint(play);
        while self.dist_to_waypoint <= 10.44 && self.path_info != 0 {
            let [step, next, start, end] = PATH_INFO[self.path_info];
            self.waypoint += step;
            let point = |this: &Self, i: i32| match i {
                0 => 0,
                1 => this.last_point(play),
                _ => this.unk_1f0,
            };
            let (start, end) = (point(self, start), point(self, end));
            if (step >= 0 && (self.waypoint < start || end < self.waypoint)) || (step < 0 && (start < self.waypoint || self.waypoint < end)) {
                self.path_info = next as usize;
                self.waypoint = PATH_INFO[self.path_info][2];
            }
            self.aim_at_waypoint(play);
        }
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.yaw_to_waypoint as i32 as i16, 1, 2500, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        smooth_step_to_f(&mut self.actor.speed_xz, self.speed_xz, 0.6, self.dist_to_waypoint, 0.0);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
    }

    /// `func_80AAE224`: down.
    fn sitting_down(&mut self) {
        if self.skel.update() {
            self.action = Action::Sitting;
            self.path_info = 0;
            self.mouth_tex_index = RM_MOUTH_CLOSED;
            self.tracking = true;
            self.talk_state = 0;
            self.actor.speed_xz = 0.0;
            self.change_anim(RM_ANIM_SIT_WAIT);
        }
    }

    /// `func_80AAE294`: running, outside cutscenes: his steps, his speed (10 with the hood, else 3),
    /// the path, at night on flat ground 31 frames running sitting down, and with the hood his dust and
    /// Link knocked over.
    fn running(&mut self, play: &mut PlayState) {
        if play.player_in_cs_mode() {
            return;
        }
        self.skel.update();
        let (cur, speed) = (self.skel.cur_frame, self.skel.play_speed);
        if self.cur_anim_index == RM_ANIM_RUN && matches!(cur as i32, 1 | 6) {
            audio_play_actor_sfx2(play, NA_SE_PL_WALK_GROUND);
        }
        if self.cur_anim_index == RM_ANIM_SPRINT && [9.0, 19.0].iter().any(|&f| cur - speed < f && cur >= f) {
            audio_play_actor_sfx2(play, NA_SE_EN_MORIBLIN_WALK);
        }
        let hood = play.save.get_item_get_inf(ITEMGETINF_3B);
        (self.speed_xz, self.skel.play_speed) = if hood { (10.0, 2.0) } else { (3.0, 1.0) };
        self.run_path(play);
        if !is_day(play.save.day_time)
            && let Some(poly) = self.actor.floor_poly
        {
            let ny = play.col.poly_normal(poly).y;
            if !(-0.9848..=0.9848).contains(&ny) {
                if self.sit_timer > 30 {
                    self.change_anim(RM_ANIM_SIT);
                    self.action = Action::SittingDown;
                } else {
                    self.sit_timer += 1;
                }
            } else {
                self.sit_timer = 0;
            }
        }
        if hood {
            if play.save.game_mode != GAMEMODE_END_CREDITS {
                func_80033480(play, self.actor.world_pos, 50.0, 2, 350, 20, 0);
            }
            if self.collider.base.oc_flags2 & OC2_HIT_PLAYER != 0 {
                actor_set_player_knockback_large_no_damage(play, 3.0, self.actor.yaw_towards_player, 4.0);
            }
        }
    }

    /// `func_80AAE50C`: up, and off.
    fn standing_up(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.sit_timer = 0;
            self.action = Action::Running;
            if play.save.get_item_get_inf(ITEMGETINF_3B) {
                self.change_anim(RM_ANIM_SPRINT);
                self.mouth_tex_index = RM_MOUTH_CLOSED;
            } else {
                self.change_anim(RM_ANIM_RUN);
                self.mouth_tex_index = RM_MOUTH_OPEN;
            }
            self.path_info = 1;
        }
    }

    /// `func_80AAE598`: sitting, looking at Link, until the day.
    fn sitting(&mut self, play: &mut PlayState) {
        let focus = self.actor.focus_pos;
        actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.torso_rot, focus);
        self.skel.update();
        if is_day(play.save.day_time) && self.talk_state == 0 {
            self.talk_state = 3;
            self.action = Action::StandingUp;
            self.tracking = false;
            self.change_anim(RM_ANIM_STAND);
        }
    }

    /// The pose with `EnMm_OverrideLimbDraw`'s turns (`unk_254` 1).
    fn pose(&self, joints: &[[i16; 3]], turns: Option<[i16; 4]>) -> Vec<Mat4> {
        self.model.skeleton.pose_override(joints, |limb, _pos, rot| {
            if let Some([head_x, head_y, torso_x, torso_y]) = turns {
                if limb == TORSO_LIMB {
                    rot[0] = rot[0].wrapping_add(torso_y);
                    rot[1] = rot[1].wrapping_sub(torso_x);
                }
                if limb == HEAD_LIMB {
                    rot[0] = rot[0].wrapping_add(head_y);
                    rot[2] = rot[2].wrapping_add(head_x.wrapping_add(0xFA0));
                }
            }
            Mat4::IDENTITY
        })
    }

    fn turns(&self) -> [i16; 4] {
        [self.head_rot[0], self.head_rot[1], self.torso_rot[0], self.torso_rot[1]]
    }
}

/// Indices into the render state's switches.
mod rs {
    /// `mouthTexIndex`, `unk_254 & 1`, whether the hood is drawn.
    pub const MOUTH: usize = 0;
    pub const TRACKING: usize = 1;
}

impl ActorImpl for EnMm {
    actor_base!();

    /// `EnMm_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SittingDown => self.sitting_down(),
            Action::Running => self.running(play),
            Action::StandingUp => self.standing_up(play),
            Action::Sitting => self.sitting(play),
        }
        self.update_talk(play);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `EnMm_PostLimbDraw`, limb 15: the focus.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = self.pose(&self.skel.joint_table, self.tracking.then(|| self.turns()));
        let m = actor_draw_matrix(&RenderState::of(&self.actor));
        self.actor.focus_pos = (m * bones[HEAD_LIMB - 1]).transform_point3(HEAD_OFFSET);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.turns().to_vec();
        rs.switches = vec![self.mouth_tex_index as u32, self.tracking as u32];
        rs
    }

    /// `EnMm_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[a, b, c, d]) = (&rs.joints, rs.angles.as_slice()) else { return };
        let bones = self.pose(&joints.rot, (rs.switches[rs::TRACKING] != 0).then_some([a, b, c, d]));
        let model = actor_draw_matrix(rs);
        let head = bones[HEAD_LIMB - 1];
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(rs.switches[rs::MOUTH] as usize))), transform: model, bones, params: Default::default() });
        // The hood, while Link's object is in a slot (a child's).
        if play.save.get_item_get_inf(ITEMGETINF_3B) && play.object_ctx.get_index(OBJECT_LINK_CHILD).is_some() {
            // Matrix_Put(&this->unk_208): his head's, moved to the hood's place.
            let hood = head
                * Mat4::from_translation(Vec3::new(260.0, 20.0, 0.0))
                * Mat4::from_rotation_z(4.0 * std::f32::consts::PI / 5.0)
                * Mat4::from_translation(Vec3::new(-260.0, 58.0, 10.0));
            out.opa.push(crate::player::bunny_hood_draw(play, model, hood));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
