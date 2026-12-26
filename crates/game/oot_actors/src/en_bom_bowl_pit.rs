//! `En_Bom_Bowl_Pit` (`ovl_En_Bom_Bowl_Pit/z_en_bom_bowl_pit.c`): the hole in the Bombchu Bowling
//! Alley's last wall, seen by nobody: the winning throw. The shopkeeper (`En_Bom_Bowl_Man`) spawns it
//! at (0, 90, -860) with the first game and keeps it.
//!
//! - **The hit** (`EnBomBowlPit_WaitHit`, a game started and the lane's camera on,
//!   `CAM_SET_CHU_BOWLING`): a Bombchu within 40 along each axis blows up next frame; 0xF
//!   ("WINNER!!"), and a sub camera goes from the view to the hole, a tenth of the way a frame, at
//!   most a fiftieth of its start.
//! - **The prize** 30 frames after it's there: `En_Ex_Item`'s bowling kind flies out; when it's done
//!   (`hasRewardFinishedAppearing`, its to set) the bag's or the heart's flag is set, the camera is
//!   back, and Link is given it wherever he stands (2000 across, 1000 up: `sGetItemIdRewards`; the
//!   40 bag for one with the 30 already).
//! - Its text read, a piece of heart fills his hearts (`healthAccumulator` 0x140), and the
//!   shopkeeper hears of it (`rewardState`).
//!
//! The debug register `BREG(2)` is 0. The whole overlay is ported (the C's struct has 0x3520 unused
//! bytes, left out).
//!
//! Params: `params` whole unused (0).
//! Flags: sets ITEMGETINF_BOWLING_BOMB_BAG and ITEMGETINF_BOWLING_HEART_PIECE (as the prize is shown,
//! before it's given).

use eng_math::approach_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_EXPLOSIVE, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::NA_SE_EV_HIT_SOUND;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_CHU_BOWLING, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::{GI_HEART_PIECE, GI_RUPEE_PURPLE, UPG_BOMB_BAG};
use oot_game::item_get_inf;
use oot_game::message::{TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::en_bom_bowl_man::message_close_textbox;
use crate::en_bom_chu::{ACTOR_EN_BOM_CHU, EnBomChu};
use crate::en_diving_game::{PLAYER_CSACTION_7, PLAYER_CSACTION_8};
use crate::en_ex_item::{ACTOR_EN_EX_ITEM, EXITEM_BOMB_BAG_BOWLING, EXITEM_HEART_PIECE_BOWLING};
use crate::en_go2::GI_BOMB_BAG_30;
use crate::en_sth::GI_BOMBCHUS_10;

/// `ACTOR_EN_BOM_BOWL_PIT` (`actor_table.h`: 0x014C).
pub const ACTOR_EN_BOM_BOWL_PIT: i16 = 0x014C;

/// `En_Bom_Bowl_Pit_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_BOM_BOWL_PIT, name: "En_Bom_Bowl_Pit", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// The whole params: 0, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "spawned with 0; read by nothing");

/// `ITEMGETINF_BOWLING_BOMB_BAG`, `ITEMGETINF_BOWLING_HEART_PIECE` (`save.h`).
pub const ITEMGETINF_BOWLING_BOMB_BAG: u16 = 0x11;
pub const ITEMGETINF_BOWLING_HEART_PIECE: u16 = 0x12;

/// En_Bom_Bowl_Pit's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_BOWLING_BOMB_BAG)).sets().note("the bomb bag won"),
        FlagUse::new(item_get_inf!(ITEMGETINF_BOWLING_HEART_PIECE)).sets().note("the piece of heart won"),
    ],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(0x000F).cond("the hole hit").note("WINNER!!")],
};

// `EnBomBowlPitRewardState`.
pub const EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT: u8 = 0;
pub const EN_BOM_BOWL_PIT_REWARD_STATE_GIVING_REWARD: u8 = 1;
pub const EN_BOM_BOWL_PIT_REWARD_STATE_REWARD_GIVEN: u8 = 2;

/// `GI_BOMB_BAG_40`, `GI_BOMBS_1` (`item.h`).
const GI_BOMB_BAG_40: i16 = 0x34;
const GI_BOMBS_1: i16 = 0x65;
/// `sGetItemIdRewards`, by `EXITEM_*_BOWLING`.
pub const S_GET_ITEM_ID_REWARDS: [i16; 5] = [GI_BOMB_BAG_30, GI_HEART_PIECE, GI_BOMBCHUS_10, GI_BOMBS_1, GI_RUPEE_PURPLE];
/// Twenty hearts, `healthAccumulator`'s fill (0x140).
const FULL_HEALTH: i16 = 0x140;
/// `PLAYER_STATE1_29` (`player.h`).
const PLAYER_STATE1_29: u32 = 1 << 29;
/// `SUB_CAM_ID_DONE` (`camera.h`: 0).
const SUB_CAM_ID_DONE: i16 = 0;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitGameStarted,
    WaitHit,
    WaitCutscene,
    SpawnReward,
    WaitRewardFinishedAppearing,
    GiveReward,
    WaitRewardGiven,
    WaitRewardText,
}

pub struct EnBomBowlPit {
    pub actor: Actor,
    pub action: Action,
    pub sub_cam_id: i16,
    pub wait_message_state: u8,
    /// `hasRewardFinishedAppearing`: `En_Ex_Item`'s to set.
    pub has_reward_finished_appearing: bool,
    pub timer: i16,
    /// `reward`, `gameStarted`: the shopkeeper's to set.
    pub reward: i16,
    pub game_started: bool,
    pub reward_get_item_id: i16,
    /// `rewardState` (`EnBomBowlPitRewardState`).
    pub reward_state: u8,
    pub sub_cam_at: Vec3,
    pub sub_cam_eye: Vec3,
    pub sub_cam_eye_next: Vec3,
    pub sub_cam_eye_max_vel_frac: Vec3,
    pub sub_cam_eye_vel: Vec3,
    pub sub_cam_at_next: Vec3,
    pub sub_cam_at_max_vel_frac: Vec3,
    pub sub_cam_at_vel: Vec3,
    pub reward_item: Option<ActorHandle>,
}

/// The first Bombchu in `ACTORCAT_EXPLOSIVE` within 40 of `pos` along each axis (the hole's and the
/// walls' targets' search).
pub(crate) fn bombchu_near(play: &PlayState, pos: Vec3) -> Option<ActorHandle> {
    play.actors.category(ACTORCAT_EXPLOSIVE).iter().copied().find(|&h| {
        play.actors.actor(h).is_some_and(|a| {
            let diff = (a.world_pos - pos).abs();
            a.id == ACTOR_EN_BOM_CHU && diff.x < 40.0 && diff.y < 40.0 && diff.z < 40.0
        })
    })
}

/// `Math_ApproachF` on each axis.
fn approach_vec(v: &mut Vec3, target: Vec3, frac: Vec3, step: Vec3) {
    approach_f(&mut v.x, target.x, frac.x, step.x);
    approach_f(&mut v.y, target.y, frac.y, step.y);
    approach_f(&mut v.z, target.z, frac.z, step.z);
}

impl EnBomBowlPit {
    /// `EnBomBowlPit_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnBomBowlPit {
            actor,
            action: Action::WaitGameStarted,
            sub_cam_id: 0,
            wait_message_state: 0,
            has_reward_finished_appearing: false,
            timer: 0,
            reward: 0,
            game_started: false,
            reward_get_item_id: 0,
            reward_state: EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT,
            sub_cam_at: Vec3::ZERO,
            sub_cam_eye: Vec3::ZERO,
            sub_cam_eye_next: Vec3::ZERO,
            sub_cam_eye_max_vel_frac: Vec3::ZERO,
            sub_cam_eye_vel: Vec3::ZERO,
            sub_cam_at_next: Vec3::ZERO,
            sub_cam_at_max_vel_frac: Vec3::ZERO,
            sub_cam_at_vel: Vec3::ZERO,
            reward_item: None,
        })
    }

    /// `EnBomBowlPit_WaitGameStarted`.
    fn wait_game_started(&mut self) {
        if self.game_started {
            self.game_started = false;
            self.reward_state = EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT;
            self.action = Action::WaitHit;
        }
    }

    /// `EnBomBowlPit_WaitHit`.
    fn wait_hit(&mut self, play: &mut PlayState) {
        if play.game_camera.setting != CAM_SET_CHU_BOWLING {
            return;
        }
        let Some(h) = bombchu_near(play, self.actor.world_pos) else { return };
        play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_8);
        if let Some(bombchu) = play.actors.downcast_mut::<EnBomChu>(h) {
            bombchu.timer = 1;
        }
        self.sub_cam_id = play.create_sub_camera();
        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
        play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
        self.sub_cam_at_max_vel_frac = Vec3::splat(0.1);
        self.sub_cam_eye_max_vel_frac = Vec3::splat(0.1);
        self.sub_cam_at = play.view.at;
        self.sub_cam_eye = play.view.eye;
        self.sub_cam_at_next = Vec3::new(20.0, 100.0, -800.0);
        self.sub_cam_eye_next = Vec3::new(20.0, 50.0, -485.0);
        self.sub_cam_eye_vel = (self.sub_cam_eye - self.sub_cam_eye_next).abs() * 0.02;
        self.sub_cam_at_vel = (self.sub_cam_at - self.sub_cam_at_next).abs() * 0.02;
        play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        self.actor.text_id = 0xF;
        play.start_textbox(self.actor.text_id, None);
        self.wait_message_state = TEXT_STATE_EVENT;
        play.audio.play_sfx_centered(NA_SE_EV_HIT_SOUND);
        play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_8);
        self.reward_state = EN_BOM_BOWL_PIT_REWARD_STATE_GIVING_REWARD;
        self.action = Action::WaitCutscene;
    }

    /// `EnBomBowlPit_WaitCutscene`: the camera to the hole.
    fn wait_cutscene(&mut self, play: &mut PlayState) {
        if self.sub_cam_id != SUB_CAM_ID_DONE {
            approach_vec(&mut self.sub_cam_at, self.sub_cam_at_next, self.sub_cam_at_max_vel_frac, self.sub_cam_at_vel);
            approach_vec(&mut self.sub_cam_eye, self.sub_cam_eye_next, self.sub_cam_eye_max_vel_frac, self.sub_cam_eye_vel);
        }
        play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        if self.wait_message_state == play.message_state() && play.message_should_advance() {
            message_close_textbox(play);
        }
        let eye = (self.sub_cam_eye - self.sub_cam_eye_next).abs();
        let at = (self.sub_cam_at - self.sub_cam_at_next).abs();
        if eye.max(at).max_element() < 5.0 {
            message_close_textbox(play);
            self.timer = 30;
            self.action = Action::SpawnReward;
        }
    }

    /// `EnBomBowlPit_SpawnReward`.
    fn spawn_reward(&mut self, play: &mut PlayState) {
        if self.timer == 0 {
            let pos = self.actor.world_pos - Vec3::new(0.0, 0.0, 70.0);
            self.reward_item = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_EX_ITEM, pos, [0; 3], self.reward).ok();
            if self.reward_item.is_some() {
                self.action = Action::WaitRewardFinishedAppearing;
            }
        }
    }

    /// `EnBomBowlPit_WaitRewardFinishedAppearing`.
    fn wait_reward_finished_appearing(&mut self, play: &mut PlayState) {
        if self.has_reward_finished_appearing {
            match self.reward {
                EXITEM_BOMB_BAG_BOWLING => play.save.set_item_get_inf(ITEMGETINF_BOWLING_BOMB_BAG),
                EXITEM_HEART_PIECE_BOWLING => play.save.set_item_get_inf(ITEMGETINF_BOWLING_HEART_PIECE),
                _ => {}
            }
            play.clear_camera(self.sub_cam_id);
            play.change_camera_status(CAM_ID_MAIN, CAM_STAT_ACTIVE);
            play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_8);
            self.action = Action::GiveReward;
        }
    }

    /// `player->stateFlags1 |= set`, `&= ~clear`.
    fn player_state1(play: &mut PlayState, set: u32, clear: u32) {
        if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
            p.change_state_flags1(set, clear);
        }
    }

    /// `EnBomBowlPit_GiveReward`: Link let go; the prize offered with `PLAYER_STATE1_29` off for the
    /// offer.
    fn give_reward(&mut self, play: &mut PlayState) {
        play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_7);
        self.reward_get_item_id = usize::try_from(self.reward).ok().and_then(|i| S_GET_ITEM_ID_REWARDS.get(i)).copied().unwrap_or(0);
        if self.reward_get_item_id == GI_BOMB_BAG_30 && play.save.cur_capacity(UPG_BOMB_BAG) == 30 {
            self.reward_get_item_id = GI_BOMB_BAG_40;
        }
        Self::player_state1(play, 0, PLAYER_STATE1_29);
        self.actor.parent = None;
        offer_get_item_range(play, &self.actor, self.reward_get_item_id, 2000.0, 1000.0);
        Self::player_state1(play, PLAYER_STATE1_29, 0);
        self.action = Action::WaitRewardGiven;
    }

    /// `EnBomBowlPit_WaitRewardGiven`.
    fn wait_reward_given(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.action = Action::WaitRewardText;
            return;
        }
        offer_get_item_range(play, &self.actor, self.reward_get_item_id, 2000.0, 1000.0);
    }

    /// `EnBomBowlPit_WaitRewardText`.
    fn wait_reward_text(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
            log::debug!("☆☆☆☆☆ Normal termination ☆☆☆☆☆");
            if self.reward_get_item_id == GI_HEART_PIECE {
                play.save.health_accumulator = FULL_HEALTH;
            }
            self.has_reward_finished_appearing = false;
            self.reward_state = EN_BOM_BOWL_PIT_REWARD_STATE_REWARD_GIVEN;
            self.action = Action::WaitGameStarted;
        }
    }
}

impl ActorImpl for EnBomBowlPit {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBomBowlPit_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitGameStarted => self.wait_game_started(),
            Action::WaitHit => self.wait_hit(play),
            Action::WaitCutscene => self.wait_cutscene(play),
            Action::SpawnReward => self.spawn_reward(play),
            Action::WaitRewardFinishedAppearing => self.wait_reward_finished_appearing(play),
            Action::GiveReward => self.give_reward(play),
            Action::WaitRewardGiven => self.wait_reward_given(play),
            Action::WaitRewardText => self.wait_reward_text(play),
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// No draw (NULL in the profile).
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
