//! `En_Mm2` (`ovl_En_Mm2/z_en_mm2.c`): the Running Man for an adult, sitting in the carpenters'
//! tent, and again at the end of his race on the Lost Woods' bridge (GAME-18).
//!
//! - **In the tent** (`params` 0, `func_80AAF57C`): with the four carpenters free he offers a race
//!   to the forest's bridge (0x607D, INFTABLE_17F: the record then 158 seconds, 2'38"); "yes"
//!   (0x607F) starts the sub timer counting up (`EVENTINF_MARATHON_ACTIVE`; at four minutes it's
//!   over). A better record asked about again is beaten by a second as he says so (0x6081:
//!   `HS_MARATHON` a second down, for the text, till Link has answered).
//! - **On the bridge** (`params` 1, `func_80AAF668`): only while the race is on. Spoken to, he has
//!   won by a second: 0x6085 if Link's time is a record, else 0x6084; then up, and off at a run for
//!   60 frames (`func_80AAF2BC`), the timer off. The time run out, he's off without a word.
//!
//! There's no beating him: the C has no other end to the race.
//!
//! The whole overlay is ported. His mouth's textures are the C's own order (`RM2_MOUTH_CLOSED`, 0,
//! shows `gRunningManMouthOpenTex`).
//!
//! Params: `params` whole: 1 the race's end (kept only while the race is on), anything else the
//! tent's. Only for an adult.
//! Flags: reads EVENTCHKINF_CARPENTER_0_RESCUED to _3_RESCUED (all four: the race); reads and sets
//! INFTABLE_17F (0x607D heard); reads, sets and clears EVENTINF_MARATHON_ACTIVE (the race is on).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::message::{HS_MARATHON, TEXT_STATE_CHOICE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::SUBTIMER_STATE_OFF;
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};
use oot_game::{event_chk_inf, event_inf, inf_table};

use crate::bg_spot09_obj::carpenters_all_rescued;
use crate::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};
use crate::en_mk::EVENTINF_MARATHON_ACTIVE;

/// `ACTOR_EN_MM2` (`actor_table.h`: 0x01D4).
pub const ACTOR_EN_MM2: i16 = 0x01D4;
pub const OBJECT: &str = "object_mm";
const SKEL: &str = "gRunningManSkel";

/// `En_Mm2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_MM2,
    name: "En_Mm2",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`.
pub const PLACE: Field = Field::whole("params", Kind::Named(&[(0, "in the tent"), (1, "at the race's end")]), "where he is: 1 the race's end, anything else the tent");
/// `INFTABLE_17F` (`save.h`): 0x607D heard, the record set.
pub const INFTABLE_17F: u16 = 0x17F;

const CARPENTERS: &str = "GET_EVENTCHKINF_CARPENTERS_ALL_RESCUED, through a table of the four";

/// En_Mm2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PLACE],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_0_RESCUED)).reads().note("all four: he offers the race").indirect(CARPENTERS),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_1_RESCUED)).reads().note("all four: he offers the race").indirect(CARPENTERS),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_2_RESCUED)).reads().note("all four: he offers the race").indirect(CARPENTERS),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_3_RESCUED)).reads().note("all four: he offers the race").indirect(CARPENTERS),
        FlagUse::new(inf_table!(INFTABLE_17F)).reads().sets().note("0x607D heard: the record's 158 seconds"),
        FlagUse::new(event_inf!(EVENTINF_MARATHON_ACTIVE)).reads().sets().clears().note("the race is on"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6086).cond("the carpenters not all free"),
        TextLine::new(0x6076).cond("a sub timer running").note("another race's, an item's"),
        TextLine::new(0x607D).cond("the first time").note("the race, a choice; then 0x607E"),
        TextLine::new(0x607E).cond("his own record standing, or after 0x6081").note("the race, a choice"),
        TextLine::new(0x607F).cond("yes").note("the race is on"),
        TextLine::new(0x6080).cond("no"),
        TextLine::new(0x6081).cond("Link's record").note("he has beaten it by a second"),
        TextLine::new(0x6082).cond("the race on"),
        TextLine::new(0x6084).cond("params 1, no record"),
        TextLine::new(0x6085).cond("params 1, a record"),
    ],
};

/// `ATTENTION_RANGE_6`; the race's record at first (2'38").
const ATTENTION_RANGE_6: u8 = 6;
const MARATHON_RECORD: i32 = 158;

/// `RunningManAnimIndex`.
pub const RM2_ANIM_RUN: usize = 0;
pub const RM2_ANIM_SIT_WAIT: usize = 2;
pub const RM2_ANIM_STAND: usize = 3;
/// `RunningManMouthTex`.
pub const RM2_MOUTH_CLOSED: u32 = 0;
pub const RM2_MOUTH_OPEN: u32 = 1;

/// `sAnimationInfo`: the animation, its speed, its mode, its morph.
const ANIMATION_INFO: [(&str, f32, u8, f32); 7] = [
    ("gRunningManRunAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManSitStandAnim", -1.0, ANIMMODE_ONCE, -7.0),
    ("gRunningManSitWaitAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManSitStandAnim", 1.0, ANIMMODE_ONCE, -7.0),
    ("gRunningManSprintAnim", 1.0, ANIMMODE_LOOP, -7.0),
    ("gRunningManExcitedAnim", 1.0, ANIMMODE_LOOP, -12.0),
    ("gRunningManHappyAnim", 1.0, ANIMMODE_LOOP, -12.0),
];

/// `sCylinderInit`: 18 by 63.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0004, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 18, height: 63, y_shift: 0, pos: [0, 0, 0] },
};

/// `mouthTextures`, on segment 8.
const MOUTH_TEXTURES: [&str; 2] = ["gRunningManMouthOpenTex", "gRunningManMouthClosedTex"];
const SEG_MOUTH: u8 = 0x08;
const BAKES: [&str; 2] = ["En_Mm2/mouth0", "En_Mm2/mouth1"];
/// The torso's limb and the head's (`EnMm2_OverrideLimbDraw`), and the focus on the head
/// (`headOffset`).
const LIMB_TORSO: usize = 8;
const LIMB_HEAD: usize = 15;
const HEAD_OFFSET: Vec3 = Vec3::new(200.0, 800.0, 0.0);

pub fn bakes() -> Vec<MeshBake> {
    BAKES
        .iter()
        .zip(MOUTH_TEXTURES)
        .map(|(name, tex)| MeshBake {
            name: (*name).into(),
            object: OBJECT.into(),
            segments: vec![(SEG_MOUTH, BakeSegment::Texture { file: OBJECT.into(), symbol: tex.into() })],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80AAF57C`: in the tent.
    Tent,
    /// `func_80AAF3C0`: talking there.
    Talk,
    /// `func_80AAF668`: at the race's end.
    Finish,
    /// `func_80AAF5EC`: talking there.
    FinishTalk,
    /// `func_80AAF330`: getting up.
    StandUp,
    /// `func_80AAF2BC`: off at a run.
    RunOff,
}

pub struct EnMm2 {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: Vec<Anim>,
    pub action: Action,
    pub mouth_tex_index: u32,
    /// `unk_1E8`, `unk_1EE`: the head's turn and the torso's.
    pub unk_1e8: [i16; 3],
    pub unk_1ee: [i16; 3],
    /// `unk_1F4`: 1 following Link with his head, 2 off without a word, 4 the record a second down.
    pub unk_1f4: u16,
    /// `unk_1F6`: the frames he has run.
    pub unk_1f6: i16,
    pub previous_animation: i32,
}

impl EnMm2 {
    /// `EnMm2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().and_then(|a| {
            (|| -> anyhow::Result<(Arc<Skeleton>, Vec<Anim>)> { Ok((a.skeleton(OBJECT, SKEL)?, ANIMATION_INFO.iter().map(|i| a.animation(OBJECT, i.0)).collect::<Result<_, _>>()?)) })()
                .map_err(|e| log::error!("En_Mm2: {e:#}"))
                .ok()
        });
        let Some((skeleton, anims)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        // sInitChain.
        actor.culling_volume_distance = 4000.0;
        actor.shape_init(0.0, ShadowDraw::Circle, 21.0);
        let mut skel = SkelAnimeStd::init_flex(15, None);
        let (_, _, mode, morph) = ANIMATION_INFO[RM2_ANIM_SIT_WAIT];
        let sit = anims[RM2_ANIM_SIT_WAIT].clone();
        let last = sit.last_frame();
        skel.change(sit, 1.0, 0.0, last, mode, morph);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.target_mode = ATTENTION_RANGE_6;
        actor.gravity = -1.0;
        let finish = PLACE.get(actor.params) == 1;
        let mut this = EnMm2 {
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            skel,
            skeleton,
            anims,
            action: if finish { Action::Finish } else { Action::Tent },
            mouth_tex_index: RM2_MOUTH_CLOSED,
            unk_1e8: [0; 3],
            unk_1ee: [0; 3],
            unk_1f4: 1,
            unk_1f6: 0,
            previous_animation: RM2_ANIM_SIT_WAIT as i32,
            actor,
        };
        if !finish {
            this.func_80aaef70(play);
        }
        if !play.save.adult {
            this.actor.kill();
        }
        if finish && !(play.save.get_inf_table(INFTABLE_17F) && play.save.get_event_inf(EVENTINF_MARATHON_ACTIVE)) {
            log::debug!("En_Mm2: Marathon not started");
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `EnMm2_ChangeAnim`.
    fn change_anim(&mut self, index: usize) {
        let (_, speed, mode, morph) = ANIMATION_INFO[index];
        let morph = if self.previous_animation < 0 || index as i32 == self.previous_animation { 0.0 } else { morph };
        let anim = self.anims[index].clone();
        let last = anim.last_frame();
        let (start, end) = if speed >= 0.0 { (0.0, last) } else { (last, 0.0) };
        self.skel.change(anim, speed, start, end, mode, morph);
        self.previous_animation = index as i32;
    }

    /// `func_80AAEF70`: what he says in the tent; the first time, the record is his.
    fn func_80aaef70(&mut self, play: &mut PlayState) {
        let sub_timer = play.save.sub_timer_state != SUBTIMER_STATE_OFF;
        self.actor.text_id = if !carpenters_all_rescued(play) {
            0x6086
        } else if play.save.get_inf_table(INFTABLE_17F) {
            if play.save.get_event_inf(EVENTINF_MARATHON_ACTIVE) {
                0x6082
            } else if sub_timer {
                0x6076
            } else if play.save.high_scores[HS_MARATHON as usize] == MARATHON_RECORD {
                0x607E
            } else {
                0x6081
            }
        } else if sub_timer {
            0x6076
        } else {
            play.save.clear_event_inf(EVENTINF_MARATHON_ACTIVE);
            play.save.high_scores[HS_MARATHON as usize] = MARATHON_RECORD;
            0x607D
        };
    }

    /// `func_80AAF224`: spoken to (`action` next), else within 100 on his front side, he can be.
    fn func_80aaf224(&mut self, play: &mut PlayState, action: Action) -> bool {
        if process_talk_request(&mut self.actor) {
            self.action = action;
            return true;
        }
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32;
        if yaw_diff.abs() <= 0x4300 && self.actor.xz_dist_to_player < 100.0 {
            let a = self.actor.clone();
            offer_talk(play, &a, 100.0);
        }
        false
    }

    /// `func_80AAF2BC`.
    fn run_off(&mut self) {
        if self.unk_1f6 > 60 {
            self.actor.kill();
        }
        self.skel.update();
        self.unk_1f6 += 1;
        smooth_step_to_f(&mut self.actor.speed_xz, 10.0, 0.6, 2.0, 0.0);
    }

    /// `func_80AAF330`.
    fn stand_up(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.action = Action::RunOff;
            self.change_anim(RM2_ANIM_RUN);
            self.mouth_tex_index = RM2_MOUTH_OPEN;
            if self.unk_1f4 & 2 == 0 {
                // Message_CloseTextbox.
                play.with_msg(|m, f| m.close_textbox(f.audio));
            }
            play.save.sub_timer_state = SUBTIMER_STATE_OFF;
            play.save.clear_event_inf(EVENTINF_MARATHON_ACTIVE);
        }
    }

    /// `func_80AAF3C0`.
    fn talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        match self.actor.text_id {
            0x607D | 0x607E => {
                if play.message_state() == TEXT_STATE_CHOICE && play.message_should_advance() {
                    match play.msg_ctx.choice_index {
                        0 => {
                            play.continue_textbox(0x607F);
                            self.actor.text_id = 0x607F;
                            play.save.set_event_inf(EVENTINF_MARATHON_ACTIVE);
                        }
                        1 => {
                            play.continue_textbox(0x6080);
                            self.actor.text_id = 0x6080;
                        }
                        _ => {}
                    }
                    if self.unk_1f4 & 4 != 0 {
                        self.unk_1f4 &= !4;
                        play.save.high_scores[HS_MARATHON as usize] += 1;
                    }
                }
            }
            0x6081 => {
                if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
                    self.unk_1f4 |= 4;
                    play.save.high_scores[HS_MARATHON as usize] -= 1;
                    play.continue_textbox(0x607E);
                    self.actor.text_id = 0x607E;
                }
            }
            _ => {
                if textbox_is_closing(play) {
                    if self.actor.text_id == 0x607F {
                        play.interface_set_sub_timer(0);
                    }
                    self.action = Action::Tent;
                    self.func_80aaef70(play);
                }
            }
        }
    }

    /// `func_80AAF57C`.
    fn tent(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.func_80aaef70(play);
        if self.func_80aaf224(play, Action::Talk) && self.actor.text_id == 0x607D {
            play.save.set_inf_table(INFTABLE_17F);
        }
    }

    /// `func_80AAF5EC`.
    fn finish_talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            self.unk_1f4 &= !1;
            self.change_anim(RM2_ANIM_STAND);
            self.action = Action::StandUp;
        }
    }

    /// `func_80AAF668`.
    fn finish(&mut self, play: &mut PlayState) {
        self.actor.world_rot.y = -0x3E80;
        self.actor.shape_rot.y = self.actor.world_rot.y;
        self.skel.update();
        let time = play.save.sub_timer_seconds as i32;
        self.actor.text_id = if time < play.save.high_scores[HS_MARATHON as usize] { 0x6085 } else { 0x6084 };
        if self.func_80aaf224(play, Action::FinishTalk) {
            self.unk_1f6 = 0;
            if time < play.save.high_scores[HS_MARATHON as usize] {
                play.save.high_scores[HS_MARATHON as usize] = time;
            }
        } else if !play.save.get_event_inf(EVENTINF_MARATHON_ACTIVE) {
            self.unk_1f4 |= 2;
            self.unk_1f4 &= !1;
            self.change_anim(RM2_ANIM_STAND);
            self.action = Action::StandUp;
        }
    }

    /// `EnMm2_OverrideLimbDraw`.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 2], torso: [i16; 2]) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _, rot| {
            match limb {
                LIMB_TORSO => {
                    rot[0] = rot[0].wrapping_add(torso[1]);
                    rot[1] = rot[1].wrapping_sub(torso[0]);
                }
                LIMB_HEAD => {
                    rot[0] = rot[0].wrapping_add(head[1]);
                    rot[2] = rot[2].wrapping_add(head[0]).wrapping_add(0xFA0);
                }
                _ => {}
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnMm2 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnMm2_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.unk_1f4 & 1 != 0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.unk_1e8, &mut self.unk_1ee, focus);
        } else {
            smooth_step_to_s(&mut self.unk_1e8[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_1e8[1], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_1ee[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_1ee[1], 0, 6, 6200, 100);
        }
        match self.action {
            Action::Tent => self.tent(play),
            Action::Talk => self.talk(play),
            Action::Finish => self.finish(play),
            Action::FinishTalk => self.finish_talk(play),
            Action::StandUp => self.stand_up(play),
            Action::RunOff => self.run_off(),
        }
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
    }

    /// `EnMm2_PostLimbDraw`: the focus on his head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, [self.unk_1e8[0], self.unk_1e8[1]], [self.unk_1ee[0], self.unk_1ee[1]]);
        if let Some(head) = bones.get(LIMB_HEAD - 1) {
            self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * *head).transform_point3(HEAD_OFFSET);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.unk_1e8[0], self.unk_1e8[1], self.unk_1ee[0], self.unk_1ee[1]];
        rs.switches = vec![self.mouth_tex_index];
        rs
    }

    /// `EnMm2_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let (&[hx, hy, tx, ty], &[mouth]) = (rs.angles.as_slice(), rs.switches.as_slice()) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, [hx, hy], [tx, ty]);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKES[mouth as usize])), transform: actor_draw_matrix(rs), bones, params: Default::default() });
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
