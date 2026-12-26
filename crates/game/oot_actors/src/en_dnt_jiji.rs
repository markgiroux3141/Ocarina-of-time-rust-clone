//! `En_Dnt_Jiji` (`ovl_En_Dnt_Jiji/z_en_dnt_jiji.c`): the Deku Scrubs' leader at the Forest Stage,
//! spawned and driven by `En_Dnt_Demo` (`stageSignal`, `timer`, `action`).
//!
//! For the Skull Mask, 300 frames into the celebration and Link within 150, he comes out of the
//! ground (one-point cutscene 2230, Link held), walks to him, hopping walls, and gives the Deku Stick
//! upgrade (0x104D). For the Mask of Truth he comes up (`EnDntJiji_Up`), cowers once Link's within
//! 150 and gives the Deku Nut upgrade when talked to (0x10DB). Then he tells the stage
//! (`leaderSignal`), and hides or walks home.
//!
//! Drawn as `EnDntJiji_Draw` does: the skeleton with his eyes on segment 8 (blinking), and his flower
//! where he landed.
//!
//! `@bug (game)`: `attackFlag` is never set, so he never sends the audience to attack on his return.
//!
//! Params: none read.
//! Flags: sets ITEMGETINF_FOREST_STAGE_STICK_UPGRADE and ITEMGETINF_FOREST_STAGE_NUT_UPGRADE (his
//! prizes given).

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::*;
use oot_game::actor_schema::{ActorSchema, FlagUse, TextLine};
use oot_game::audio::sfx::*;
use oot_game::camera::{CAM_ID_MAIN, f_atan2f};
use oot_game::collision_check::*;
use oot_game::effect::hahen::HAHEN_OBJECT_DEFAULT;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::{UPG_DEKU_NUTS, UPG_DEKU_STICKS};
use oot_game::item_get_inf;
use oot_game::message::{TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{offer_talk, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;
use oot_game::sys_matrix::rad_to_binang;

use crate::bg_mori::actor_base;
use crate::en_dnt_demo::EnDntDemo;
use crate::en_dnt_nomal::*;
use crate::npc_util::*;

/// `ACTOR_EN_DNT_JIJI` (`actor_table.h`: 0x01A2).
pub const ACTOR_EN_DNT_JIJI: i16 = 0x01A2;
pub const OBJECT: &str = "object_dns";

/// `En_Dnt_Jiji_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_DNT_JIJI,
    name: "En_Dnt_Jiji",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `ITEMGETINF_FOREST_STAGE_STICK_UPGRADE`, `ITEMGETINF_FOREST_STAGE_NUT_UPGRADE` (`save.h`).
pub const ITEMGETINF_FOREST_STAGE_STICK_UPGRADE: u16 = 0x1E;
pub const ITEMGETINF_FOREST_STAGE_NUT_UPGRADE: u16 = 0x1F;

/// En_Dnt_Jiji's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_FOREST_STAGE_STICK_UPGRADE)).sets().note("the Deku Stick upgrade given"),
        FlagUse::new(item_get_inf!(ITEMGETINF_FOREST_STAGE_NUT_UPGRADE)).sets().note("the Deku Nut upgrade given"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x104D).cond("the Skull Mask shown").note("you look like our totem: Deku Sticks, and room for more"),
        TextLine::new(0x10DB).cond("the Mask of Truth shown").note("a horrible face! Deku Nuts, and room for more"),
    ],
};

/// `EnDntLeaderAction`.
pub const DNT_LEADER_ACTION_NONE: i16 = 0;
pub const DNT_LEADER_ACTION_UP: i16 = 1;
pub const DNT_LEADER_ACTION_ATTACK: i16 = 3;
/// `EnDntLeaderSignal`.
pub const DNT_LEADER_SIGNAL_NONE: i16 = 0;
pub const DNT_LEADER_SIGNAL_UP: i16 = 1;
pub const DNT_LEADER_SIGNAL_BURROW: i16 = 2;
pub const DNT_LEADER_SIGNAL_RETURN: i16 = 3;

/// `GI_*` (`item.h`).
pub const GI_DEKU_STICK_UPGRADE_20: i16 = 0x77;
pub const GI_DEKU_STICK_UPGRADE_30: i16 = 0x78;
pub const GI_DEKU_NUT_UPGRADE_30: i16 = 0x79;
pub const GI_DEKU_NUT_UPGRADE_40: i16 = 0x7A;

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = push_cylinder(30, 80, OC2_TYPE_2);

const SKEL: &str = "gDntJijiSkel";
const BURROW: &str = "gDntJijiBurrowAnim";
const UNBURROW: &str = "gDntJijiUnburrowAnim";
const UP: &str = "gDntJijiUpAnim";
const WALK: &str = "gDntJijiWalkAnim";
const COWER: &str = "gDntJijiCowerAnim";
const TALK: &str = "gDntJijiTalkAnim";
const HIDE: &str = "gDntJijiHideAnim";
/// `EnDntJiji_Draw`'s `blinkTex`.
const BLINK_TEX: [&str; 3] = ["gDntJijiEyeOpenTex", "gDntJijiEyeHalfTex", "gDntJijiEyeShutTex"];

/// His mesh with an eye.
pub fn bake_name(eye: usize) -> String {
    format!("En_Dnt_Jiji/eye{eye}")
}

/// The meshes `EnDntJiji_Draw` draws: the skeleton with each eye (the flower is the object's own).
pub fn bakes() -> Vec<MeshBake> {
    (0..BLINK_TEX.len())
        .map(|i| MeshBake {
            name: bake_name(i),
            object: OBJECT.into(),
            segments: vec![(0x08, BakeSegment::Texture { file: OBJECT.into(), symbol: BLINK_TEX[i].into() })],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SetFlower,
    SetupWait,
    Wait,
    SetupUp,
    Up,
    SetupUnburrow,
    Unburrow,
    SetupWalk,
    Walk,
    SetupBurrow,
    Burrow,
    SetupCower,
    Cower,
    SetupTalk,
    Talk,
    SetupGivePrize,
    GivePrize,
    SetupHide,
    Hide,
    SetupReturn,
    Return,
}

pub struct EnDntJiji {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action_func: Action,
    pub flower_pos: Vec3,
    pub is_solid: bool,
    /// `action`, `timer`, `stageSignal`: written by the stage too.
    pub action: i16,
    pub timer: i16,
    pub stage_signal: i16,
    pub sfx_timer: i16,
    pub blink_timer: i16,
    pub end_frame: i16,
    pub unburrow: bool,
    pub eye_state: i16,
    /// `attackFlag`: never set.
    pub attack_flag: bool,
    pub get_item_id: i16,
    /// `stage`: the `En_Dnt_Demo` that spawned him.
    pub stage: Option<ActorHandle>,
    pub collider: ColliderCylinder,
}

impl EnDntJiji {
    /// `EnDntJiji_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 0.0);
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, SKEL), &[BURROW, UNBURROW, UP, WALK, COWER, TALK, HIDE].map(|a| (OBJECT, a))) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.target_mode = ATTENTION_RANGE_6;
        actor.gravity = -2.0;
        Box::new(EnDntJiji {
            stage: actor.parent,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), Some(model.anim(BURROW))),
            actor,
            model,
            action_func: Action::SetFlower,
            flower_pos: Vec3::ZERO,
            is_solid: false,
            action: DNT_LEADER_ACTION_NONE,
            timer: 0,
            stage_signal: DNT_LEADER_SIGNAL_NONE,
            sfx_timer: 0,
            blink_timer: 0,
            end_frame: 0,
            unburrow: false,
            eye_state: 0,
            attack_flag: false,
            get_item_id: 0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
        })
    }

    /// `endFrame = Animation_GetLastFrame(anim)`, `Animation_Change(.., speed, 0, endFrame, mode, -10)`.
    fn change(&mut self, name: &str, speed: f32, mode: u8) {
        let anim = self.model.anim(name);
        self.end_frame = anim.last_frame() as i16;
        self.skel.change(anim, speed, 0.0, self.end_frame as f32, mode, -10.0);
    }

    /// `EffectSsHahen_SpawnBurst(play, &world.pos, scale, 0, 15 or 9, 5 or 3, 20 or 10, ..)` and
    /// `NA_SE_EN_NUTS_UP`.
    fn burst(&self, play: &mut PlayState, scale: f32, size: (i16, i16, i16)) {
        let pos = self.actor.world_pos;
        play.with_ss(|s| s.hahen_spawn_burst(pos, scale, 0, size.0, size.1, size.2, HAHEN_OBJECT_DEFAULT, 10, None));
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_UP);
    }

    fn face_player(&mut self, scale: i16, step: i16) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, scale, step, 0);
    }

    /// Against a wall on the ground: a hop.
    fn hop_walls(&mut self) {
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.actor.velocity.y = 9.0;
            self.actor.speed_xz = 3.0;
        }
    }

    fn walk_sfx(&mut self, play: &mut PlayState, every: i16) {
        if self.sfx_timer == 0 {
            self.sfx_timer = every;
            audio_play_actor_sfx2(play, NA_SE_EN_NUTS_WALK);
        }
    }

    /// `EnDntJiji_Wait`: in the ground; the celebration's 300 frames out, Link within 150 (not in a
    /// cutscene, nor carrying anything), out he comes.
    fn wait(&mut self, play: &mut PlayState) {
        self.skel.update();
        let carrying = player_mut(play).is_some_and(|p| p.state1 & crate::player::STATE1_11 != 0);
        if self.timer == 1 && self.actor.xz_dist_to_player < 150.0 && !play.play_in_cs_mode() && !carrying {
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(2230, -99, me, CAM_ID_MAIN);
            self.timer = 0;
            // PLAYER_CSACTION_8.
            play.player_set_cs_action_with_halted_actors(None, 8);
            self.action_func = Action::SetupUnburrow;
        }
    }

    /// `EnDntJiji_Walk`: to within 100 of Link, then the Deku Sticks' text.
    fn walk(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.face_player(5, 0x3E8);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        approach_f(&mut self.actor.speed_xz, 1.0, 0.2, 0.4);
        self.walk_sfx(play, 5);
        self.hop_walls();
        if self.actor.xz_dist_to_player < 100.0 {
            self.get_item_id = if play.save.cur_upg_value(UPG_DEKU_STICKS) == 1 { GI_DEKU_STICK_UPGRADE_20 } else { GI_DEKU_STICK_UPGRADE_30 };
            self.actor.text_id = 0x104D;
            play.start_textbox(self.actor.text_id, None);
            self.actor.speed_xz = 0.0;
            self.action_func = Action::Talk;
        }
    }

    /// `EnDntJiji_SetupCower`: targetable, the Deku Nuts' text.
    fn setup_cower(&mut self, play: &mut PlayState) {
        self.change(COWER, 1.0, ANIMMODE_ONCE);
        self.burst(play, 3.0, (9, 3, 10));
        self.get_item_id = if play.save.cur_upg_value(UPG_DEKU_NUTS) <= 1 { GI_DEKU_NUT_UPGRADE_30 } else { GI_DEKU_NUT_UPGRADE_40 };
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.text_id = 0x10DB;
        self.action_func = Action::Cower;
    }

    /// `EnDntJiji_Cower`.
    fn cower(&mut self, play: &mut PlayState) {
        let frame = self.skel.cur_frame;
        self.skel.update();
        self.face_player(3, 0x1388);
        if frame >= self.end_frame as f32 {
            if process_talk_request(&mut self.actor) {
                self.action_func = Action::SetupTalk;
            } else {
                let a = self.actor.clone();
                offer_talk(play, &a, 100.0);
            }
        }
    }

    /// `Actor_OfferGetItem(.., getItemId, 400, 200)`.
    fn offer_prize(&self, play: &mut PlayState) {
        offer_get_item_range(play, &self.actor, self.get_item_id, 400.0, 200.0);
    }

    /// `EnDntJiji_Talk`: his text's event: the camera ended, Link freed (`PLAYER_CSACTION_7`), the
    /// prize offered.
    fn talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.face_player(3, 0x1388);
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            let cam = play.active_cam_id;
            play.camera_set_finished_flag(cam);
            play.with_msg(|m, f| m.close_textbox(f.audio));
            play.player_set_cs_action_with_halted_actors(None, 7);
            self.actor.parent = None;
            self.offer_prize(play);
            self.action_func = Action::SetupGivePrize;
        }
    }

    /// `EnDntJiji_SetupGivePrize`.
    fn setup_give_prize(&mut self, play: &mut PlayState) {
        self.skel.update();
        if actor_has_parent(&self.actor) {
            self.action_func = Action::GivePrize;
        } else {
            self.offer_prize(play);
        }
    }

    /// `EnDntJiji_GivePrize`: the item's text read: its flag, the stage told, and home.
    fn give_prize(&mut self, play: &mut PlayState) {
        self.skel.update();
        if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
            let nuts = matches!(self.get_item_id, GI_DEKU_NUT_UPGRADE_30 | GI_DEKU_NUT_UPGRADE_40);
            if nuts {
                play.save.set_item_get_inf(ITEMGETINF_FOREST_STAGE_NUT_UPGRADE);
            } else {
                play.save.set_item_get_inf(ITEMGETINF_FOREST_STAGE_STICK_UPGRADE);
            }
            self.actor.text_id = 0;
            let signal = if self.unburrow { DNT_SIGNAL_RETURN } else { DNT_SIGNAL_HIDE };
            if let Some(s) = self.stage(play) {
                s.action = DNT_ACTION_NONE;
                s.leader_signal = signal;
            }
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            self.action_func = if self.unburrow { Action::SetupReturn } else { Action::SetupHide };
        }
    }

    fn stage<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnDntDemo> {
        self.stage.and_then(|h| play.actors.downcast_mut::<EnDntDemo>(h))
    }

    /// `EnDntJiji_Return`: home to his flower, then into the ground.
    fn return_home(&mut self, play: &mut PlayState) {
        self.skel.update();
        let (dx, dz) = (self.flower_pos.x - self.actor.world_pos.x, self.flower_pos.z - self.actor.world_pos.z);
        smooth_step_to_s(&mut self.actor.shape_rot.y, rad_to_binang(f_atan2f(dx, dz)), 1, 0xBB8, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.hop_walls();
        self.walk_sfx(play, 3);
        if dx.abs() < 5.0 && dz.abs() < 5.0 {
            self.actor.world_pos.x = self.flower_pos.x;
            self.actor.world_pos.z = self.flower_pos.z;
            if self.attack_flag
                && let Some(s) = self.stage(play).filter(|s| s.leader_signal == DNT_SIGNAL_NONE)
            {
                s.leader_signal = DNT_SIGNAL_HIDE;
                s.action = DNT_ACTION_ATTACK;
                use oot_game::audio::{NA_BGM_ENEMY, SEQ_PLAYER_BGM_MAIN};
                play.audio.queue_seq_cmd(oot_game::audio::bgm::start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_ENEMY | 0x800));
            }
            self.actor.speed_xz = 0.0;
            self.is_solid = false;
            self.action_func = Action::SetupBurrow;
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action_func {
            Action::SetFlower => {
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    self.flower_pos = self.actor.world_pos;
                    self.action_func = Action::SetupWait;
                }
            }
            Action::SetupWait => {
                self.change(BURROW, 0.0, ANIMMODE_LOOP);
                self.skel.cur_frame = 8.0;
                self.is_solid = false;
                self.action = DNT_LEADER_ACTION_NONE;
                self.action_func = Action::Wait;
            }
            Action::Wait => self.wait(play),
            Action::SetupUp => {
                self.change(UP, 1.0, ANIMMODE_ONCE);
                self.burst(play, 6.0, (15, 5, 20));
                self.action_func = Action::Up;
            }
            Action::Up => {
                self.skel.update();
                self.face_player(3, 0x1388);
                if self.actor.xz_dist_to_player < 150.0 {
                    self.action_func = Action::SetupCower;
                }
            }
            Action::SetupUnburrow => {
                self.change(UNBURROW, 1.0, ANIMMODE_ONCE);
                self.burst(play, 6.0, (15, 5, 20));
                self.action_func = Action::Unburrow;
            }
            Action::Unburrow => {
                let frame = self.skel.cur_frame;
                self.skel.update();
                if self.end_frame as f32 <= frame {
                    self.action_func = if self.action != DNT_LEADER_ACTION_ATTACK { Action::SetupWalk } else { Action::SetupReturn };
                }
            }
            Action::SetupWalk => {
                self.change(WALK, 1.0, ANIMMODE_LOOP);
                self.actor.speed_xz = 1.0;
                self.is_solid = true;
                self.unburrow = true;
                self.action_func = Action::Walk;
            }
            Action::Walk => self.walk(play),
            Action::SetupBurrow => {
                self.change(BURROW, 1.0, ANIMMODE_ONCE);
                self.burst(play, 6.0, (15, 5, 20));
                audio_play_actor_sfx2(play, NA_SE_EN_NUTS_DOWN);
                self.action_func = Action::Burrow;
            }
            Action::Burrow => {
                self.skel.update();
            }
            Action::SetupCower => self.setup_cower(play),
            Action::Cower => self.cower(play),
            Action::SetupTalk => {
                self.change(TALK, 1.0, ANIMMODE_LOOP);
                self.action_func = Action::Talk;
            }
            Action::Talk => self.talk(play),
            Action::SetupGivePrize => self.setup_give_prize(play),
            Action::GivePrize => self.give_prize(play),
            Action::SetupHide => {
                self.change(HIDE, 1.0, ANIMMODE_ONCE);
                self.action_func = Action::Hide;
            }
            Action::Hide => {
                let frame = self.skel.cur_frame;
                self.skel.update();
                if self.end_frame as f32 <= frame {
                    self.action_func = Action::SetupWait;
                }
            }
            Action::SetupReturn => {
                self.change(WALK, 1.0, ANIMMODE_LOOP);
                self.actor.speed_xz = 2.0;
                self.is_solid = true;
                self.unburrow = true;
                self.action_func = Action::Return;
            }
            Action::Return => self.return_home(play),
        }
    }
}

impl ActorImpl for EnDntJiji {
    actor_base!();

    /// `EnDntJiji_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.scale = Vec3::splat(0.015);
        if self.timer > 1 {
            self.timer -= 1;
        }
        for t in [&mut self.sfx_timer, &mut self.blink_timer] {
            if *t != 0 {
                *t -= 1;
            }
        }
        match self.stage_signal {
            DNT_LEADER_SIGNAL_UP => {
                self.is_solid = true;
                self.action = DNT_LEADER_ACTION_UP;
                self.action_func = Action::SetupUp;
            }
            DNT_LEADER_SIGNAL_BURROW => {
                self.is_solid = false;
                self.action = DNT_LEADER_ACTION_NONE;
                self.action_func = Action::SetupBurrow;
            }
            DNT_LEADER_SIGNAL_RETURN => self.action_func = Action::SetupReturn,
            _ => {}
        }
        if self.actor.text_id != 0 {
            self.actor.set_focus(30.0);
        }
        self.stage_signal = DNT_LEADER_SIGNAL_NONE;
        if self.blink_timer == 0 {
            self.eye_state += 1;
            if self.eye_state > 2 {
                self.eye_state = 0;
                self.blink_timer = play.rand.zero_float(60.0) as i16 + 20;
            }
        }
        self.run_action(play);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 60.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        self.collider.update(&self.actor);
        if self.is_solid {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.eye_state as u32];
        rs.values = self.flower_pos.to_array().to_vec();
        rs
    }

    /// `EnDntJiji_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[x, y, z]) = (&rs.joints, rs.values.as_slice()) else { return };
        let mesh = MeshKey::named(keys::bake(&bake_name(rs.switches[0] as usize)));
        out.opa.push(DrawCmd { mesh, transform: actor_draw_matrix(rs), bones: self.model.skeleton.pose(joints), params: Default::default() });
        let flower = Mat4::from_translation(Vec3::new(x, y, z)) * Mat4::from_scale(Vec3::splat(0.01));
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gDntJijiFlowerDL")), flower));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
