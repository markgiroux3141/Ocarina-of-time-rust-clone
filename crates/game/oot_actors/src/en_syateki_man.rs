//! `En_Syateki_Man` (`ovl_En_Syateki_Man/z_en_syateki_man.c`): the shooting gallery's man
//! (`object_ossan`'s `gObjectOssanSkel` with a head of his own, `gObjectOssanEnSyatekiManDL_007E28`),
//! Castle Town's and Kakariko's. The gallery (`En_Syateki_Itm`) spawns him as its child and runs the
//! rounds; the two talk through its `signal`.
//!
//! - **The price** (`EnSyatekiMan_Talk`, within 100): 0x2B, 20 rupees; 0xC8 without them, 0x2D for no.
//!   Paid, 0x2E, and its text read the gallery starts (`ENSYATEKI_START`).
//! - **The end** (`ENSYATEKI_END`): one-point 8002 on him, Link's aim held (`shootingGalleryStatus`
//!   -2), and by the rupees hit: ten, 0x71AF and the prize; eight or nine, 0x71AE and another go for
//!   nothing; fewer, 0x71AD and 0x2B again at once, the camera kept; none shot at all (all 15 shots
//!   left: Link put the bow away), 0x2D.
//! - **The prize**: a child's, the next bullet bag (`ITEMGETINF_0D` once taken: 40 with the 30 one,
//!   else 50); an adult's, the next quiver (`ITEMGETINF_0E`: 40, 50, or 50 rupees without a bow);
//!   from then on 50 rupees. Offered to Link wherever he stands (2000 across, 1000 up).
//!
//! His head and body turn to Link, away from him after a refusal (`turnDirection`). His blinking
//! (`blinkFunc`, `eyeState`) shows nothing: his face is painted on; its `Rand` calls are kept. The
//! debug build's music test (`EnSyatekiMan_SetBgm`, `BREG(80)`) is left out. The whole overlay is
//! ported.
//!
//! Params: `params` whole unused (0 from the gallery).
//! Flags: reads and sets ITEMGETINF_0D (a child's bullet bag won) and ITEMGETINF_0E (an adult's
//! quiver won).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE};
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::{GI_RUPEE_PURPLE, UPG_BULLET_BAG, UPG_QUIVER, rupees_change_by};
use oot_game::item_get_inf;
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request};
use oot_game::pack::{BakeBody, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;

use crate::en_bom_bowl_man::message_close_textbox;
use crate::en_syateki_itm::{ENSYATEKI_END, ENSYATEKI_RESULTS, ENSYATEKI_START, EnSyatekiItm};

/// `ACTOR_EN_SYATEKI_MAN` (`actor_table.h`: 0x00C1).
pub const ACTOR_EN_SYATEKI_MAN: i16 = 0x00C1;
/// `OBJECT_OSSAN`.
pub const OBJECT: &str = "object_ossan";

/// `En_Syateki_Man_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_SYATEKI_MAN,
    name: "En_Syateki_Man",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_LOCK_ON_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "spawned with 0; read by nothing");

/// `ITEMGETINF_0D`, `ITEMGETINF_0E` (`save.h`).
pub const ITEMGETINF_0D: u16 = 0x0D;
pub const ITEMGETINF_0E: u16 = 0x0E;

/// En_Syateki_Man's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_0D)).reads().sets().note("a child's bullet bag won: then 50 rupees"),
        FlagUse::new(item_get_inf!(ITEMGETINF_0E)).reads().sets().note("an adult's quiver won: then 50 rupees"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x002B).cond("no game yet, or fewer than eight hit").note("a game is 20 Rupees"),
        TextLine::new(0x002E).cond("yes with 20 Rupees").note("ten targets, fifteen shots"),
        TextLine::new(0x00C8).cond("yes with fewer than 20 Rupees").note("not enough Rupees"),
        TextLine::new(0x002D).cond("no, or a game left without a shot").note("you don't have to play"),
        TextLine::new(0x71AF).cond("ten hit").note("perfect! a fantastic present"),
        TextLine::new(0x71AE).cond("eight or nine hit").note("almost! one more try for free"),
        TextLine::new(0x71AD).cond("fewer than eight hit").note("too bad! practice hard"),
    ],
};

// `EnSyatekiManGameResult`.
pub const SYATEKI_RESULT_NONE: i16 = 0;
pub const SYATEKI_RESULT_WINNER: i16 = 1;
pub const SYATEKI_RESULT_ALMOST: i16 = 2;
pub const SYATEKI_RESULT_FAILURE: i16 = 3;
pub const SYATEKI_RESULT_REFUSE: i16 = 4;
// `EnSyatekiManTextIdx`.
pub const SYATEKI_TEXT_CHOICE: i16 = 0;
pub const SYATEKI_TEXT_START_GAME: i16 = 1;
pub const SYATEKI_TEXT_NO_RUPEES: i16 = 2;
pub const SYATEKI_TEXT_REFUSE: i16 = 3;

/// `sTextIds` and `sTextBoxCount` (the message state each ends in).
const S_TEXT_IDS: [u16; 4] = [0x2B, 0x2E, 0xC8, 0x2D];
const S_TEXT_BOX_COUNT: [u8; 4] = [TEXT_STATE_CHOICE, TEXT_STATE_EVENT, TEXT_STATE_EVENT, TEXT_STATE_EVENT];

/// `GI_QUIVER_40`, `GI_QUIVER_50`, `GI_BULLET_BAG_40`, `GI_BULLET_BAG_50` (`item.h`).
const GI_QUIVER_40: i16 = 0x30;
const GI_QUIVER_50: i16 = 0x31;
const GI_BULLET_BAG_40: i16 = 0x60;
const GI_BULLET_BAG_50: i16 = 0x7B;
/// `ATTENTION_RANGE_1`.
const ATTENTION_RANGE_1: u8 = 1;
/// The limbs `EnSyatekiMan_OverrideLimbDraw` turns: the body and the head.
const LIMB_BODY: usize = 1;
const LIMB_HEAD: usize = 8;

/// The skeleton with his head.
pub const BAKE: &str = "En_Syateki_Man/skel";

/// The mesh `EnSyatekiMan_Draw` draws.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::Skeleton {
            file: OBJECT.into(),
            symbol: "gObjectOssanSkel".into(),
            limbs: vec![LimbOverride { limb: LIMB_HEAD as u8 - 1, file: OBJECT.into(), symbol: "gObjectOssanEnSyatekiManDL_007E28".into() }],
        },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    SetupIdle,
    Idle,
    Talk,
    StopTalk,
    StartGame,
    WaitForGame,
    EndGame,
    GivePrize,
    FinishPrize,
    RestartGame,
}

/// `blinkFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blink {
    Wait,
    Blink,
}

pub struct EnSyatekiMan {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub anim: Anim,
    pub action: Action,
    pub head_rot: [i16; 3],
    pub body_rot: [i16; 3],
    pub eye_state: i16,
    pub blink_timer: i16,
    /// `textIdx` (`EnSyatekiManTextIdx`).
    pub text_idx: i16,
    /// `numTextBox`: the message state the text's read in.
    pub num_text_box: u8,
    /// `gameResult` (`EnSyatekiManGameResult`).
    pub game_result: i16,
    pub timer: i16,
    pub get_item_id: i16,
    pub camera_hold: bool,
    pub temp_gallery: Option<ActorHandle>,
    pub blink_func: Blink,
    pub sub_cam_id: i16,
}

impl EnSyatekiMan {
    /// `EnSyatekiMan_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no pack")).and_then(|a| Ok((a.skeleton(OBJECT, "gObjectOssanSkel")?, a.animation(OBJECT, "gObjectOssanAnim_000338")?)));
        let (skeleton, anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Syateki_Man: {e:#}");
                let mut a = actor;
                a.kill();
                return oot_game::spawn::Placeholder::init(a, play);
            }
        };
        let mut this = EnSyatekiMan {
            actor,
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anim.clone())),
            skeleton,
            anim,
            action: Action::Start,
            head_rot: [0, 0, if play.save.adult { 0 } else { 20 }],
            body_rot: [0; 3],
            eye_state: 0,
            blink_timer: 20,
            text_idx: SYATEKI_TEXT_CHOICE,
            num_text_box: 0,
            game_result: SYATEKI_RESULT_NONE,
            timer: 0,
            get_item_id: 0,
            camera_hold: false,
            temp_gallery: None,
            blink_func: Blink::Wait,
            sub_cam_id: 0,
        };
        this.actor.target_mode = ATTENTION_RANGE_1;
        this.actor.scale = Vec3::splat(0.01);
        this.actor.col_chk_info.cyl_radius = 100;
        Box::new(this)
    }

    /// `(numTextBox == Message_GetState(&play->msgCtx)) && Message_ShouldAdvance(play)`.
    fn text_advanced(&self, play: &mut PlayState) -> bool {
        self.num_text_box == play.message_state() && play.message_should_advance()
    }

    /// `this->actor.textId`, `this->numTextBox` for `idx`.
    fn set_text(&mut self, idx: i16) {
        self.actor.text_id = S_TEXT_IDS[idx as usize];
        self.num_text_box = S_TEXT_BOX_COUNT[idx as usize];
    }

    /// `(EnSyatekiItm*)this->actor.parent`, while it's alive.
    fn gallery<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnSyatekiItm> {
        play.actors.downcast_mut::<EnSyatekiItm>(self.actor.parent?).filter(|g| !g.actor.killed)
    }

    /// `OnePointCutscene_EndCutscene(play, this->subCamId)`, the camera his no more.
    fn end_cutscene(&mut self, play: &mut PlayState) {
        play.onepoint_end_cutscene(self.sub_cam_id);
        self.sub_cam_id = CAM_ID_NONE;
    }

    /// `if (this->cameraHold) play->shootingGalleryStatus = -2`.
    fn hold_aim(&self, play: &mut PlayState) {
        if self.camera_hold {
            play.shooting_gallery_status = -2;
        }
    }

    /// `EnSyatekiMan_Start`.
    fn start(&mut self) {
        let last_frame = self.anim.last_frame() as i16 as f32;
        self.skel.change(self.anim.clone(), 1.0, 0.0, last_frame, ANIMMODE_LOOP, -10.0);
        self.action = Action::SetupIdle;
    }

    /// `EnSyatekiMan_SetupIdle`.
    fn setup_idle(&mut self) {
        if self.game_result == SYATEKI_RESULT_REFUSE {
            self.text_idx = SYATEKI_TEXT_REFUSE;
        }
        self.set_text(self.text_idx);
        self.action = Action::Idle;
    }

    /// `EnSyatekiMan_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        self.skel.update();
        if process_talk_request(&mut self.actor) {
            self.action = Action::Talk;
        } else {
            offer_talk(play, &self.actor, 100.0);
        }
    }

    /// `EnSyatekiMan_Talk`.
    fn talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.hold_aim(play);
        if !self.text_advanced(play) {
            return;
        }
        let mut next_state = 0;
        if self.text_idx == SYATEKI_TEXT_CHOICE {
            match play.msg_ctx.choice_index {
                // Yes.
                0 => {
                    if play.save.rupees >= 20 {
                        rupees_change_by(&mut play.save, -20);
                        self.text_idx = SYATEKI_TEXT_START_GAME;
                        next_state = 1;
                    } else {
                        self.text_idx = SYATEKI_TEXT_NO_RUPEES;
                        next_state = 2;
                    }
                    self.set_text(self.text_idx);
                }
                // No.
                1 => {
                    self.set_text(SYATEKI_TEXT_REFUSE);
                    next_state = 2;
                }
                _ => {}
            }
            play.continue_textbox(self.actor.text_id);
        } else {
            message_close_textbox(play);
        }
        self.action = match next_state {
            0 => Action::SetupIdle,
            1 => Action::StartGame,
            _ => Action::StopTalk,
        };
    }

    /// `EnSyatekiMan_StopTalk`.
    fn stop_talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.hold_aim(play);
        if self.text_advanced(play) {
            if self.camera_hold {
                self.end_cutscene(play);
                self.camera_hold = false;
            }
            message_close_textbox(play);
            self.action = Action::SetupIdle;
        }
    }

    /// `EnSyatekiMan_StartGame`.
    fn start_game(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.hold_aim(play);
        if self.text_advanced(play) {
            if self.camera_hold {
                self.end_cutscene(play);
                self.camera_hold = false;
            }
            message_close_textbox(play);
            if let Some(gallery) = self.gallery(play) {
                gallery.signal = ENSYATEKI_START;
                self.action = Action::WaitForGame;
            }
        }
    }

    /// `EnSyatekiMan_WaitForGame`.
    fn wait_for_game(&mut self, play: &mut PlayState) {
        self.skel.update();
        let hit_count = match self.gallery(play) {
            Some(g) if g.signal == ENSYATEKI_END => g.hit_count,
            _ => return,
        };
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        self.sub_cam_id = play.onepoint_cutscene_init(8002, -99, me, CAM_ID_MAIN);
        match hit_count {
            10 => {
                self.game_result = SYATEKI_RESULT_WINNER;
                self.actor.text_id = 0x71AF;
            }
            8 | 9 => {
                self.game_result = SYATEKI_RESULT_ALMOST;
                self.actor.text_id = 0x71AE;
            }
            _ => {
                self.game_result = SYATEKI_RESULT_FAILURE;
                self.actor.text_id = 0x71AD;
                if play.shooting_gallery_status == 15 + 1 {
                    self.game_result = SYATEKI_RESULT_REFUSE;
                    self.actor.text_id = 0x2D;
                }
            }
        }
        play.shooting_gallery_status = -2;
        play.start_textbox(self.actor.text_id, None);
        self.action = Action::EndGame;
    }

    /// A perfect score's prize, by age and what's worn (`EnSyatekiMan_EndGame`'s
    /// `SYATEKI_RESULT_WINNER`); an upgrade the C's switch doesn't know leaves the last.
    fn prize(&self, play: &PlayState) -> i16 {
        if !play.save.adult {
            if play.save.get_item_get_inf(ITEMGETINF_0D) {
                GI_RUPEE_PURPLE
            } else if play.save.cur_upg_value(UPG_BULLET_BAG) == 1 {
                GI_BULLET_BAG_40
            } else {
                GI_BULLET_BAG_50
            }
        } else if play.save.get_item_get_inf(ITEMGETINF_0E) {
            GI_RUPEE_PURPLE
        } else {
            match play.save.cur_upg_value(UPG_QUIVER) {
                0 => GI_RUPEE_PURPLE,
                1 => GI_QUIVER_40,
                2 => GI_QUIVER_50,
                _ => self.get_item_id,
            }
        }
    }

    /// `EnSyatekiMan_EndGame`.
    fn end_game(&mut self, play: &mut PlayState) {
        self.skel.update();
        if !self.text_advanced(play) {
            return;
        }
        if self.game_result != SYATEKI_RESULT_FAILURE {
            self.end_cutscene(play);
        }
        message_close_textbox(play);
        let Some(gallery) = self.gallery(play) else { return };
        gallery.signal = ENSYATEKI_RESULTS;
        self.text_idx = SYATEKI_TEXT_CHOICE;
        match self.game_result {
            SYATEKI_RESULT_WINNER => {
                self.temp_gallery = self.actor.parent.take();
                self.get_item_id = self.prize(play);
                offer_get_item_range(play, &self.actor, self.get_item_id, 2000.0, 1000.0);
                self.action = Action::GivePrize;
            }
            SYATEKI_RESULT_ALMOST => {
                self.timer = 20;
                play.func_8008ef44(15);
                self.action = Action::RestartGame;
            }
            SYATEKI_RESULT_REFUSE => self.action = Action::SetupIdle,
            _ => {
                self.camera_hold = true;
                self.set_text(self.text_idx);
                play.start_textbox(self.actor.text_id, None);
                self.action = Action::Talk;
            }
        }
    }

    /// `EnSyatekiMan_GivePrize`.
    fn give_prize(&mut self, play: &mut PlayState) {
        self.skel.update();
        if actor_has_parent(&self.actor) {
            self.action = Action::FinishPrize;
        } else {
            offer_get_item_range(play, &self.actor, self.get_item_id, 2000.0, 1000.0);
        }
    }

    /// `EnSyatekiMan_FinishPrize`.
    fn finish_prize(&mut self, play: &mut PlayState) {
        self.skel.update();
        if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
            log::debug!("☆☆☆☆☆ Normal termination ☆☆☆☆☆");
            if !play.save.adult {
                play.save.set_item_get_inf(ITEMGETINF_0D);
            } else if self.get_item_id == GI_QUIVER_40 || self.get_item_id == GI_QUIVER_50 {
                play.save.set_item_get_inf(ITEMGETINF_0E);
            }
            self.game_result = SYATEKI_RESULT_NONE;
            self.actor.parent = self.temp_gallery;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.action = Action::SetupIdle;
        }
    }

    /// `EnSyatekiMan_RestartGame`.
    fn restart_game(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer == 0
            && let Some(gallery) = self.gallery(play)
        {
            gallery.signal = ENSYATEKI_START;
            self.game_result = SYATEKI_RESULT_NONE;
            self.action = Action::WaitForGame;
            log::debug!("Let's try again! Baby!");
        }
    }

    /// `EnSyatekiMan_BlinkWait` and `EnSyatekiMan_Blink`.
    fn blink(&mut self, play: &mut PlayState) {
        let decr_blink_timer = self.blink_timer.wrapping_sub(1);
        if decr_blink_timer != 0 {
            self.blink_timer = decr_blink_timer;
            return;
        }
        match self.blink_func {
            Blink::Wait => self.blink_func = Blink::Blink,
            Blink::Blink => {
                let next_eye_state = self.eye_state + 1;
                if next_eye_state >= 3 {
                    self.eye_state = 0;
                    self.blink_timer = 20 + (play.rand.zero_one() * 60.0) as i16;
                    self.blink_func = Blink::Wait;
                } else {
                    self.eye_state = next_eye_state;
                    self.blink_timer = 1;
                }
            }
        }
    }
}

impl ActorImpl for EnSyatekiMan {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnSyatekiMan_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        match self.action {
            Action::Start => self.start(),
            Action::SetupIdle => self.setup_idle(),
            Action::Idle => self.idle(play),
            Action::Talk => self.talk(play),
            Action::StopTalk => self.stop_talk(play),
            Action::StartGame => self.start_game(play),
            Action::WaitForGame => self.wait_for_game(play),
            Action::EndGame => self.end_game(play),
            Action::GivePrize => self.give_prize(play),
            Action::FinishPrize => self.finish_prize(play),
            Action::RestartGame => self.restart_game(play),
        }
        self.blink(play);
        self.actor.set_focus(70.0);
        let focus = self.actor.focus_pos;
        actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.body_rot, focus);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        // turnDirection: away after a refusal.
        let head_yaw = if self.game_result == SYATEKI_RESULT_REFUSE { self.head_rot[1].wrapping_neg() } else { self.head_rot[1] };
        rs.angles = vec![self.body_rot[1], head_yaw, self.head_rot[2]];
        rs
    }

    /// `EnSyatekiMan_Draw`, through `EnSyatekiMan_OverrideLimbDraw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let [body, head_x, head_z] = rs.angles.as_slice() else { return };
        let bones = self.skeleton.pose_override(&joints.rot, |limb, _pos, rot| {
            if limb == LIMB_BODY {
                rot[0] = rot[0].wrapping_add(*body);
            }
            if limb == LIMB_HEAD {
                rot[0] = rot[0].wrapping_add(*head_x);
                rot[2] = rot[2].wrapping_add(*head_z);
            }
            Mat4::IDENTITY
        });
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
