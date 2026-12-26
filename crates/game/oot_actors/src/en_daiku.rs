//! `En_Daiku` (`ovl_En_Daiku/z_en_daiku.c`): Mutoh's four carpenters as Link finds them grown up:
//! jailed by the Gerudos (Ichiro, Sabooro, Jiro and Shiro, types 0 to 3), then in their tent in
//! Gerudo Valley.
//!
//! - **In the cell** (`EnDaiku_Jailed`), until he's been rescued: his plea (0x6007) sets the switch
//!   that brings in his keeper (`En_GeldB`); with her beaten he jumps for joy
//!   (`EnDaiku_WaitFreedom`), and once his door's open (its switch) he thanks Link, by how many are
//!   already free (0x605B to 0x605E: each gives a name, right only if they're freed in the order
//!   Ichiro, Jiro, Sabooro, Shiro).
//! - **His escape** (`EnDaiku_InitEscape`): a fanfare, his flag, and along his path past a camera that
//!   follows him from where it stands (`sEscapeSubCamParams`, 100 to 120 frames) to its end. The
//!   last one free leaves an `En_Ge3` behind, 120 before where he stood, with the membership card.
//! - **In the tent** (`EnDaiku_TentIdle`), once rescued: sitting or at work, with a text of his own,
//!   another once it's been heard (types 1 and 2) and another after the Spirit Temple.
//!
//! The whole overlay is ported. `EnDaiku_Draw` draws the same skeleton, heads and colours as
//! Kakariko's carpenters (`En_Daiku_Kakariko`, whose bakes it uses), the turns of the head and torso
//! added to the joints. The damage table (all 0) is left out: nothing can hit him (`AC_NONE`).
//!
//! Placed by the original in the Thieves' Hideout (`gerudoway`: one in each of rooms 1, 2, 4 and 5)
//! and the carpenters' tent (`tent`: all four).
//!
//! Params: `type` bits 0 to 1; `pathIndex` bits 4 to 7 (the way out); `doorSwitchFlag` bits 8 to 13
//! (his cell's door); the tent's have bits 14 to 15 set, which nothing reads. `startFightSwitchFlag`:
//! the placement's `rot.z`, bits 0 to 5: set after his plea, his keeper's `home.rot.z`.
//! Flags: reads and sets EVENTCHKINF_CARPENTER_0_RESCUED to _3_RESCUED (his own; all four for the
//! thanks and the card); reads the switch `doorSwitchFlag`, sets `startFightSwitchFlag`; in the tent
//! reads and sets INFTABLE_176 (0x6061 heard) and INFTABLE_178 (0x6064 heard).

use std::sync::Arc;

use eng_anim::skeleton::{Skeleton, binang_to_rad};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_NPC, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE, CAM_STAT_ACTIVE, CAM_STAT_WAIT, f_atan2f};
use oot_game::collision_check::*;
use oot_game::message::TEXT_STATE_DONE;
use oot_game::npc::{NpcTrack, offer_talk, process_talk_request, track_point};
use oot_game::pack::keys;
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, SkelAnimeStd};
use oot_game::{event_chk_inf, inf_table};

use crate::en_daiku_kakariko::{INFTABLE_176, INFTABLE_178, NA_SE_EN_MORIBLIN_WALK, OBJECT, bake_name, head_bake_name};
use crate::en_du::NA_BGM_APPEAR;
use crate::en_ge1::{PLAYER_CSACTION_1, carpenters_all_rescued};
use crate::en_ge3::{ACTOR_EN_GE3, PLAYER_CSACTION_7};
use crate::en_geldb::{ACTOR_EN_GELDB, EnGeldB};
use crate::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};

/// `ACTOR_EN_DAIKU` (`actor_table.h`: 0x0133).
pub const ACTOR_EN_DAIKU: i16 = 0x0133;

/// `En_Daiku_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_DAIKU,
    name: "En_Daiku",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `ENDAIKU_GET_TYPE`: `PARAMS_GET_U(params, 0, 2)`.
pub const TYPE: Field =
    Field::params("type", 0, 2, Kind::Named(&[(0, "ENDAIKU_TYPE0"), (1, "ENDAIKU_TYPE1"), (2, "ENDAIKU_TYPE2"), (3, "ENDAIKU_TYPE3")]), "which carpenter: his trousers, head, flag, camera and texts");
/// `ENDAIKU_GET_PATH_INDEX`: `PARAMS_GET_U(params, 4, 4)`.
pub const PATH_INDEX: Field = Field::params("pathIndex", 4, 4, Kind::PathIndex, "his way out of the hideout");
/// `ENDAIKU_GET_DOOR_SWITCH_FLAG`: `PARAMS_GET_U(params, 8, 6)`.
pub const DOOR_SWITCH_FLAG: Field = Field::params("doorSwitchFlag", 8, 6, Kind::SwitchFlag, "his cell's door: he can be spoken to once it's open");
/// Bits 14 to 15: set in the tent, read by nothing.
pub const UNUSED: Field = Field::params("unused", 14, 2, Kind::Unused, "read by nothing (3 in the tent)");
/// `startFightSwitchFlag`: `shape.rot.z & 0x3F`.
pub const START_FIGHT_SWITCH_FLAG: Field = Field::rot("startFightSwitchFlag", Source::RotZ, 0, 6, Kind::SwitchFlag, "set after his plea: his keeper (En_GeldB) drops in");

const IN_TENT: &str = "in the tent";
const RESCUED_NOTE: &str = "his own: rescued (gone from the hideout, there in the tent); all four: the thanks, the card";
const RESCUED_BY: &str = "ENDAIKU_IS_CARPENTER_RESCUED, by type from a list of the four";

/// En_Daiku's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, PATH_INDEX, DOOR_SWITCH_FLAG, UNUSED, START_FIGHT_SWITCH_FLAG],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_0_RESCUED)).reads().sets().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_1_RESCUED)).reads().sets().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_2_RESCUED)).reads().sets().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_3_RESCUED)).reads().sets().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(Flag::Switch("doorSwitchFlag")).reads().note("his cell's open"),
        FlagUse::new(Flag::Switch("startFightSwitchFlag")).sets().note("after his plea"),
        FlagUse::new(inf_table!(INFTABLE_176)).reads().sets().note("type 1, in the tent: 0x6061 heard"),
        FlagUse::new(inf_table!(INFTABLE_178)).reads().sets().note("type 2, in the tent: 0x6064 heard"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6007).cond("in the hideout, his keeper not beaten").note("the plea: get me out of here"),
        TextLine::new(0x605B).cond("in the hideout, his cell open, none free yet").note("Ichiro's thanks: we only wanted to join them"),
        TextLine::new(0x605C).cond("in the hideout, his cell open, one free").note("Jiro's thanks: two of my buddies still held"),
        TextLine::new(0x605D).cond("in the hideout, his cell open, two free").note("Sabooro's thanks: one more still held"),
        TextLine::new(0x605E).cond("in the hideout, his cell open, three free").note("Shiro's thanks: how to cross the Haunted Wasteland"),
        TextLine::new(0x605F).when("type", &[0]).cond(IN_TENT).note("Nabooru, brainwashing people in the desert"),
        TextLine::new(0x6060).when("type", &[0]).cond("in the tent, with the Spirit Medallion").note("it was Ganondorf behind the thieves"),
        TextLine::new(0x6061).when("type", &[1]).cond("in the tent, the first time").note("Nabooru"),
        TextLine::new(0x6062).when("type", &[1]).cond("in the tent, 0x6061 heard").note("Nabooru"),
        TextLine::new(0x6063).when("type", &[1]).cond("in the tent, with the Spirit Medallion").note("Nabooru"),
        TextLine::new(0x6064).when("type", &[2]).cond("in the tent, the first time").note("the horseback archery"),
        TextLine::new(0x6065).when("type", &[2]).cond("in the tent, 0x6064 heard").note("the horseback archery"),
        TextLine::new(0x6066).when("type", &[2]).cond("in the tent, with the Spirit Medallion").note("the horseback archery"),
        TextLine::new(0x6067).when("type", &[3]).cond(IN_TENT).note("building a bridge"),
        TextLine::new(0x6068).when("type", &[3]).cond("in the tent, with the Spirit Medallion").note("without the old witches"),
    ],
};

/// `SCENE_THIEVES_HIDEOUT` (`scene_table.h`: 0x0C, `gerudoway_scene`).
pub const SCENE_THIEVES_HIDEOUT: u16 = 0x0C;
/// `SCENE_CARPENTERS_TENT` (0x39, `tent_scene`).
pub const SCENE_CARPENTERS_TENT: u16 = 0x39;
/// `QUEST_MEDALLION_SPIRIT` (`item.h`: 3).
const QUEST_MEDALLION_SPIRIT: u32 = 3;

/// `ENDAIKU_STATEFLAG_*`.
pub const ENDAIKU_STATEFLAG_TRACK_PLAYER: u16 = 1 << 1;
pub const ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY: u16 = 1 << 2;
pub const ENDAIKU_STATEFLAG_GERUDOFIGHTING: u16 = 1 << 3;
pub const ENDAIKU_STATEFLAG_GERUDODEFEATED: u16 = 1 << 4;

/// `EnDaikuTalkState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TalkState {
    CanTalk,
    Talking,
    NoTalk,
}

/// `ATTENTION_RANGE_6`.
const ATTENTION_RANGE_6: u8 = 6;
/// `NPC_TRACKING_HEAD_AND_TORSO`, `NPC_TRACKING_FULL_BODY` (`actor.h`).
const NPC_TRACKING_HEAD_AND_TORSO: i16 = 2;
const NPC_TRACKING_FULL_BODY: i16 = 4;
/// `SCREEN_WIDTH`, `SCREEN_HEIGHT`.
const SCREEN_WIDTH: i16 = 320;
const SCREEN_HEIGHT: i16 = 240;

/// `sCylinderInit`: 18 by 66.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 18, height: 66, y_shift: 0, pos: [0, 0, 0] },
};
/// `sColChkInfoInit2`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 0, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

/// `EnDaikuAnimation`: `sAnimationInfo`'s, all looped at speed 1 without morphing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaikuAnim {
    Shout,
    Stand,
    Celebrate,
    Run,
    Sit,
}
const ANIMATIONS: [&str; 5] = ["object_daiku_Anim_001AB0", "object_daiku_Anim_007DE0", "object_daiku_Anim_00885C", "object_daiku_Anim_000C44", "object_daiku_Anim_008164"];
const SKEL: &str = "object_daiku_Skel_007958";

/// `sEscapeSubCamParams`: where the camera stands from him (turned with him) and for how long.
pub const ESCAPE_SUB_CAM_PARAMS: [(Vec3, i32); 4] =
    [(Vec3::new(0.0, 130.0, 220.0), 100), (Vec3::new(-20.0, 22.0, 280.0), 110), (Vec3::new(50.0, 180.0, 350.0), 100), (Vec3::new(-40.0, 60.0, 60.0), 120)];
/// `D_809E4148`: the Gerudo with the card, from where he stood.
const D_809E4148: Vec3 = Vec3::new(0.0, 0.0, 120.0);
/// The torso's and the head's limbs (1-based).
const TORSO_LIMB: usize = 8;
const HEAD_LIMB: usize = 15;
/// `targetPosHeadLocal`: the focus on limb 15.
const TARGET_POS_HEAD_LOCAL: Vec3 = Vec3::new(700.0, 1100.0, 0.0);

/// `EVENTCHKINF_CARPENTERS_RESCUED`'s bits by type.
const CARPENTERS_RESCUED: [u16; 4] = [EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED];

/// `ENDAIKU_IS_CARPENTER_RESCUED`.
fn is_carpenter_rescued(play: &PlayState, ty: usize) -> bool {
    play.save.get_event_chk_inf(CARPENTERS_RESCUED[ty]) // schema: the four flags from a list
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TentIdle,
    Jailed,
    WaitFreedom,
    InitEscape,
    EscapeRotate,
    EscapeRun,
}

pub struct EnDaiku {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: Vec<Anim>,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub state_flags: u16,
    pub talk_state: TalkState,
    pub waypoint: usize,
    pub run_speed: f32,
    pub current_anim: Option<DaikuAnim>,
    pub interact_info: NpcTrack,
    pub init_rot: Rot,
    pub init_pos: Vec3,
    pub sub_cam_active: bool,
    pub sub_cam_id: i16,
    pub escape_sub_cam_timer: i32,
    pub sub_cam_eye: Vec3,
    pub sub_cam_at: Vec3,
    pub rot_y_towards_path: i16,
    pub start_fight_switch_flag: i32,
}

impl EnDaiku {
    pub fn ty(&self) -> usize {
        TYPE.get(self.actor.params) as usize
    }

    /// `EnDaiku_ChangeAnim`.
    fn change_anim(&mut self, index: DaikuAnim) {
        let anim = self.anims[index as usize].clone();
        let last = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        self.current_anim = Some(index);
    }

    /// `EnDaiku_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().and_then(|a| {
            (|| -> anyhow::Result<_> { Ok((a.skeleton(OBJECT, SKEL)?, ANIMATIONS.iter().map(|n| a.animation(OBJECT, n)).collect::<anyhow::Result<Vec<_>>>()?)) })()
                .map_err(|e| log::error!("En_Daiku: {e:#}"))
                .ok()
        });
        let Some((skeleton, anims)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let start_fight_switch_flag = START_FIGHT_SWITCH_FLAG.value(actor.shape_rot.z);
        actor.shape_rot.z = 0;
        actor.shape_init(0.0, ShadowDraw::Circle, 40.0);
        actor.col_chk_info.set_info2(None, &COL_CHK_INFO_INIT);
        let mut this = EnDaiku {
            // SkelAnime_InitFlex(.., &object_daiku_Skel_007958, NULL, .., 17).
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), None),
            skeleton,
            anims,
            action: Action::TentIdle,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            state_flags: 0,
            talk_state: TalkState::CanTalk,
            waypoint: 0,
            run_speed: 5.0,
            current_anim: None,
            interact_info: NpcTrack::default(),
            init_rot: actor.world_rot,
            init_pos: actor.world_pos,
            sub_cam_active: false,
            sub_cam_id: CAM_ID_NONE,
            escape_sub_cam_timer: 0,
            sub_cam_eye: Vec3::ZERO,
            sub_cam_at: Vec3::ZERO,
            rot_y_towards_path: 0,
            start_fight_switch_flag,
            actor,
        };
        let is_rescued = is_carpenter_rescued(play, this.ty());
        if (is_rescued && play.scene_id == SCENE_THIEVES_HIDEOUT) || (!is_rescued && play.scene_id == SCENE_CARPENTERS_TENT) {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        this.actor.target_mode = ATTENTION_RANGE_6;
        // (initRot and initPos: the bg check's floor taken into account.)
        this.init_rot = this.actor.world_rot;
        this.init_pos = this.actor.world_pos;
        if play.scene_id == SCENE_THIEVES_HIDEOUT {
            this.change_anim(DaikuAnim::Stand);
            this.state_flags |= ENDAIKU_STATEFLAG_TRACK_PLAYER | ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY;
            this.action = Action::Jailed;
        } else {
            if matches!(this.ty(), 1 | 3) {
                this.change_anim(DaikuAnim::Sit);
                this.state_flags |= ENDAIKU_STATEFLAG_TRACK_PLAYER;
            } else {
                this.change_anim(DaikuAnim::Shout);
                this.state_flags |= ENDAIKU_STATEFLAG_TRACK_PLAYER | ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY;
            }
            this.skel.cur_frame = (play.rand.zero_one() * this.skel.end_frame) as i32 as f32;
            this.action = Action::TentIdle;
        }
        Box::new(this)
    }

    /// `EnDaiku_UpdateTalking`.
    fn update_talking(&mut self, play: &mut PlayState) -> TalkState {
        if play.message_state() == TEXT_STATE_DONE {
            if play.scene_id == SCENE_THIEVES_HIDEOUT {
                if play.message_should_advance() {
                    if self.actor.text_id == 0x6007 {
                        play.flags.set_switch(self.start_fight_switch_flag);
                        return TalkState::CanTalk;
                    }
                    self.action = Action::InitEscape;
                    return TalkState::NoTalk;
                }
            } else if play.scene_id == SCENE_CARPENTERS_TENT && play.message_should_advance() {
                match self.actor.text_id {
                    0x6061 => play.save.set_inf_table(INFTABLE_176),
                    0x6064 => play.save.set_inf_table(INFTABLE_178),
                    _ => {}
                }
                return TalkState::CanTalk;
            }
        }
        TalkState::Talking
    }

    /// The text `EnDaiku_UpdateText` picks in the scene (none: as it was).
    fn text_id(&self, play: &PlayState) -> Option<u16> {
        if play.scene_id == SCENE_THIEVES_HIDEOUT {
            if self.state_flags & ENDAIKU_STATEFLAG_GERUDODEFEATED != 0 {
                let rescued_count = (0..4).filter(|&ty| is_carpenter_rescued(play, ty)).count();
                [0x605B, 0x605C, 0x605D, 0x605E].get(rescued_count).copied()
            } else {
                (self.state_flags & ENDAIKU_STATEFLAG_GERUDOFIGHTING == 0).then_some(0x6007)
            }
        } else if play.scene_id == SCENE_CARPENTERS_TENT {
            let spirit = play.save.check_quest_item(QUEST_MEDALLION_SPIRIT);
            Some(match self.ty() {
                0 if spirit => 0x6060,
                0 => 0x605F,
                1 if spirit => 0x6063,
                1 if !play.save.get_inf_table(INFTABLE_176) => 0x6061,
                1 => 0x6062,
                2 if spirit => 0x6066,
                2 if !play.save.get_inf_table(INFTABLE_178) => 0x6064,
                2 => 0x6065,
                _ if spirit => 0x6068,
                _ => 0x6067,
            })
        } else {
            None
        }
    }

    /// `EnDaiku_UpdateText`.
    fn update_text(&mut self, play: &mut PlayState) {
        if self.talk_state == TalkState::Talking {
            self.talk_state = self.update_talking(play);
        } else if process_talk_request(&mut self.actor) {
            self.talk_state = TalkState::Talking;
        } else {
            let (screen_x, screen_y) = oot_game::target::actor_screen_pos(play.view_proj, &self.actor);
            if (0..=SCREEN_WIDTH).contains(&screen_x) && (0..=SCREEN_HEIGHT).contains(&screen_y) && self.talk_state == TalkState::CanTalk {
                let a = self.actor.clone();
                if offer_talk(play, &a, 100.0)
                    && let Some(text) = self.text_id(play)
                {
                    self.actor.text_id = text;
                }
            }
        }
    }

    /// `EnDaiku_Jailed`.
    fn jailed(&mut self, play: &mut PlayState) {
        if self.state_flags & ENDAIKU_STATEFLAG_GERUDOFIGHTING == 0 {
            self.update_text(play);
        }
        self.skel.update();
        let gerudo = play.actors.find(ACTOR_EN_GELDB, ACTORCAT_ENEMY).map(|h| play.actors.downcast::<EnGeldB>(h).is_some_and(|g| g.invisible));
        match gerudo {
            None => {
                self.state_flags |= ENDAIKU_STATEFLAG_GERUDODEFEATED;
                self.state_flags &= !ENDAIKU_STATEFLAG_GERUDOFIGHTING;
                self.change_anim(DaikuAnim::Celebrate);
                self.action = Action::WaitFreedom;
            }
            Some(false) if self.state_flags & ENDAIKU_STATEFLAG_GERUDOFIGHTING == 0 => {
                self.state_flags |= ENDAIKU_STATEFLAG_GERUDOFIGHTING;
                self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY);
            }
            Some(_) => {}
        }
    }

    /// `EnDaiku_WaitFreedom`.
    fn wait_freedom(&mut self, play: &mut PlayState) {
        self.skel.update();
        if play.flags.get_switch(DOOR_SWITCH_FLAG.value(self.actor.params)) {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
            self.update_text(play);
        }
    }

    /// The way to a point of his path: its yaw and how far; `None` past its end.
    fn to_waypoint(&self, play: &PlayState) -> Option<(i16, f32)> {
        let path = play.setup_path_list().get(PATH_INDEX.get(self.actor.params) as usize)?;
        if self.waypoint >= path.count() {
            return None;
        }
        let p = path.point(self.waypoint);
        let (dx, dz) = (p.x - self.actor.world_pos.x, p.z - self.actor.world_pos.z);
        Some((rad_to_binang_trunc(f_atan2f(dx, dz)), (dx * dx + dz * dz).sqrt()))
    }

    /// `EnDaiku_InitEscape`.
    fn init_escape(&mut self, play: &mut PlayState) {
        play.audio.play_fanfare(NA_BGM_APPEAR);
        self.change_anim(DaikuAnim::Run);
        self.state_flags &= !(ENDAIKU_STATEFLAG_TRACK_PLAYER | ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY);
        play.save.set_event_chk_inf(CARPENTERS_RESCUED[self.ty()]); // schema: his own, from a list of the four
        self.actor.gravity = -1.0;
        self.init_sub_camera(play);
        while let Some((yaw, dist)) = self.to_waypoint(play) {
            self.rot_y_towards_path = yaw;
            if dist > 10.0 {
                break;
            }
            self.waypoint += 1;
        }
        self.action = Action::EscapeRotate;
    }

    /// `EnDaiku_EscapeRotate`.
    fn escape_rotate(&mut self, play: &mut PlayState) {
        let diff = smooth_step_to_s(&mut self.actor.shape_rot.y, self.rot_y_towards_path, 1, 0x1388, 0);
        self.skel.update();
        if diff == 0 {
            self.action = Action::EscapeRun;
            self.escape_run(play);
        }
    }

    /// `EnDaiku_InitSubCamera`.
    fn init_sub_camera(&mut self, play: &mut PlayState) {
        let (eye_pos_delta_local, max_frames_active) = ESCAPE_SUB_CAM_PARAMS[self.ty()];
        self.sub_cam_active = true;
        self.escape_sub_cam_timer = max_frames_active;
        self.sub_cam_eye = self.actor.world_pos + Mat4::from_rotation_y(binang_to_rad(self.actor.world_rot.y)).transform_point3(eye_pos_delta_local);
        self.sub_cam_at = self.actor.world_pos + Vec3::new(0.0, 60.0, 0.0);
        self.sub_cam_id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
        play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        let fov = play.game_camera.fov;
        play.camera_set_fov(self.sub_cam_id, fov);
        play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_1);
    }

    /// `EnDaiku_UpdateSubCamera`: following him from where it is.
    fn update_sub_camera(&mut self, play: &mut PlayState) {
        let next = self.actor.world_pos + Vec3::new(0.0, 60.0, 0.0);
        smooth_step_to_f(&mut self.sub_cam_at.x, next.x, 1.0, 1000.0, 0.0);
        smooth_step_to_f(&mut self.sub_cam_at.y, next.y, 1.0, 1000.0, 0.0);
        smooth_step_to_f(&mut self.sub_cam_at.z, next.z, 1.0, 1000.0, 0.0);
        play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
    }

    /// `EnDaiku_EscapeSuccess`.
    fn escape_success(&mut self, play: &mut PlayState) {
        play.clear_camera(self.sub_cam_id);
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_ACTIVE);
        self.sub_cam_active = false;
        if carpenters_all_rescued(play) {
            let vec = Mat4::from_rotation_y(binang_to_rad(self.init_rot.y)).transform_point3(D_809E4148);
            let yaw = rad_to_binang_trunc(f_atan2f(-vec.x, -vec.z));
            if play.actor_spawn(ACTOR_EN_GE3, self.init_pos + vec, [0, yaw, 0], 2).is_err() {
                self.actor.kill();
            }
            return;
        }
        play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
    }

    /// `EnDaiku_EscapeRun`.
    fn escape_run(&mut self, play: &mut PlayState) {
        let way = self.to_waypoint(play);
        if way.is_none_or(|(_, dist)| dist <= 20.88) {
            self.waypoint += 1;
            let count = play.setup_path_list().get(PATH_INDEX.get(self.actor.params) as usize).map_or(0, |p| p.count());
            if self.waypoint >= count {
                if self.sub_cam_active {
                    self.escape_success(play);
                }
                self.actor.kill();
                return;
            }
        }
        let Some((ry, dxz)) = way else { return };
        smooth_step_to_s(&mut self.actor.shape_rot.y, ry, 1, 0xFA0, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        smooth_step_to_f(&mut self.actor.speed_xz, self.run_speed, 0.6, dxz, 0.0);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        if self.sub_cam_active {
            self.update_sub_camera(play);
            let timer = self.escape_sub_cam_timer;
            self.escape_sub_cam_timer -= 1;
            if timer <= 0 {
                self.escape_success(play);
            }
        }
        self.skel.update();
    }

    /// `EnDaiku_OverrideLimbDraw`: `a` the head's x and y, the torso's x and y.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], a: [i16; 4]) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _, rot| {
            match limb {
                TORSO_LIMB => {
                    rot[0] = rot[0].wrapping_add(a[3]);
                    rot[1] = rot[1].wrapping_sub(a[2]);
                }
                HEAD_LIMB => {
                    rot[0] = rot[0].wrapping_add(a[1]);
                    rot[2] = rot[2].wrapping_add(a[0]);
                }
                _ => {}
            }
            Mat4::IDENTITY
        })
    }

    fn pose_angles(&self) -> [i16; 4] {
        let t = &self.interact_info;
        [t.head[0], t.head[1], t.torso[0], t.torso[1]]
    }
}

impl ActorImpl for EnDaiku {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnDaiku_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.current_anim == Some(DaikuAnim::Run) && matches!(self.skel.cur_frame as i32, 6 | 15) {
            audio_play_actor_sfx2(play, NA_SE_EN_MORIBLIN_WALK);
        }
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        match self.action {
            // EnDaiku_TentIdle.
            Action::TentIdle => {
                self.skel.update();
                self.update_text(play);
            }
            Action::Jailed => self.jailed(play),
            Action::WaitFreedom => self.wait_freedom(play),
            Action::InitEscape => self.init_escape(play),
            Action::EscapeRotate => self.escape_rotate(play),
            Action::EscapeRun => self.escape_run(play),
        }
        if self.state_flags & ENDAIKU_STATEFLAG_TRACK_PLAYER != 0 {
            if let Some(player) = play.player.and_then(|h| play.actors.actor(h)) {
                self.interact_info.target = player.focus_pos;
            }
            let mode = if self.state_flags & ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY != 0 { NPC_TRACKING_FULL_BODY } else { NPC_TRACKING_HEAD_AND_TORSO };
            track_point(play, &mut self.actor, &mut self.interact_info, 0, mode);
        }
    }

    /// `EnDaiku_PostLimbDraw`: the focus on his head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, self.pose_angles());
        if let Some(head) = bones.get(HEAD_LIMB - 1) {
            self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * *head).transform_point3(TARGET_POS_HEAD_LOCAL);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.pose_angles().to_vec();
        rs
    }

    /// `EnDaiku_Draw`: after the type's env colour, the skeleton and (after limb 15's list) his head.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let Ok(angles) = <[i16; 4]>::try_from(rs.angles.as_slice()) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, angles);
        let m = actor_draw_matrix(rs);
        let head = bones.get(HEAD_LIMB - 1).copied();
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(self.ty()))), transform: m, bones, params: Default::default() });
        if let Some(head) = head {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&head_bake_name(self.ty()))), m * head));
        }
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
