//! `En_Bom_Bowl_Man` (`ovl_En_Bom_Bowl_Man/z_en_bom_bowl_man.c`): the Bombchu Bowling Alley's
//! shopkeeper (`object_bg`'s `gBowlingGirlSkel`, at 0.013, 60 lower than her place), asleep on her
//! counter. She also stands at Lon Lon Ranch in the credits (`spot20`'s layer 8).
//!
//! She brings the two cuccos that get in the way (`En_Syateki_Niw`, `sCuccoPositions`), at 0.01 and
//! 0.03 with their own bodies.
//!
//! - **Waking her** (within 120, from anywhere but right behind her): 0xC0, then
//!   `gBowlingGirlWakingUpAnim`; from its frame 30, 0xBF, or 0x7058 before the Goron's Ruby
//!   (`EVENTCHKINF_25`), kept from going on until her eyes have shut and opened three times
//!   (`wakingUpTimer`). Not open yet, 0x7058 is all she has to say.
//! - **The game's price** (0x18, 0x1A once played): 30 rupees (0x85 without, 0x2D for no). Paid, both
//!   walls are up again (`wallsState`), `play->bombchuBowlingStatus` is 10 and switch 0x38 is set:
//!   Link's B becomes the Bombchu. 0x19 explains (the first time), then 0x1B with one-point 8010 on
//!   the counter: smoke and the prize on it (`En_Ex_Item`'s counter kind), and 0x405A starts it.
//! - **The prizes** go round (`rewardState`, its start random): the bomb bag, 50 rupees, ten
//!   Bombchus, the piece of heart and a bomb (`sGetItemIdRewards`); the bag and the piece of heart
//!   are 50 rupees once won. `En_Bom_Bowl_Pit` in the last wall's hole (spawned with the first game,
//!   kept) gives them.
//! - **The end**: won, the hole's prize given; lost, `bombchuBowlingStatus` at -1 with nothing left in
//!   `ACTORCAT_EXPLOSIVE` and no wall coming down. Either way 0x1A asks for another.
//!
//! Her torso doesn't turn (`torsoRot` is read by nothing). The debug registers (`BREG(2)`, `BREG(3)`,
//! `BREG(7)`) are 0. The whole overlay is ported.
//!
//! Switch 0x38 stays set after a game until she's told no (or can't be paid): the interface shows B
//! by it.
//!
//! **@bug (game)**: a hole not spawned the first time (no room for it) is written to all the same.
//! Here it's logged.
//!
//! Params: `params` whole unused (0xFFFF in the alley and in the credits).
//! Flags: reads EVENTCHKINF_25 (the Goron's Ruby: open), ITEMGETINF_BOWLING_BOMB_BAG and
//! ITEMGETINF_BOWLING_HEART_PIECE (won already: 50 rupees instead); sets and clears switch 0x38 (a
//! game running).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_EXPLOSIVE, ACTORCAT_NPC, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::NA_SE_IT_GOODS_APPEAR;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::item::rupees_change_by;
use oot_game::message::{MSGMODE_PAUSED, TEXT_STATE_CHOICE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;
use oot_game::{event_chk_inf, item_get_inf};

use crate::en_bom_bowl_pit::{ACTOR_EN_BOM_BOWL_PIT, EN_BOM_BOWL_PIT_REWARD_STATE_REWARD_GIVEN, EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT, EnBomBowlPit, ITEMGETINF_BOWLING_BOMB_BAG, ITEMGETINF_BOWLING_HEART_PIECE};
use crate::en_diving_game::{PLAYER_CSACTION_7, PLAYER_CSACTION_8};
use crate::en_ex_item::{ACTOR_EN_EX_ITEM, EXITEM_BOMB_BAG_BOWLING, EXITEM_BOMB_BAG_COUNTER, EXITEM_BOMBCHUS_BOWLING, EXITEM_BOMBS_BOWLING, EXITEM_HEART_PIECE_BOWLING, EXITEM_PURPLE_RUPEE_BOWLING, EnExItem};
use crate::en_syateki_niw::{ACTOR_EN_SYATEKI_NIW, EnSyatekiNiw, SYATEKI_MINIGAME_ALLEY};

/// `ACTOR_EN_BOM_BOWL_MAN` (`actor_table.h`: 0x014B).
pub const ACTOR_EN_BOM_BOWL_MAN: i16 = 0x014B;
/// `OBJECT_BG`.
pub const OBJECT: &str = "object_bg";

/// `En_Bom_Bowl_Man_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_BOM_BOWL_MAN,
    name: "En_Bom_Bowl_Man",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_LOCK_ON_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params: 0xFFFF in the game's data, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "0xFFFF in the data; read by nothing");

/// `EVENTCHKINF_25` (`save.h`): the Goron's Ruby given.
pub const EVENTCHKINF_25: u16 = 0x25;
/// The switch flag set while the game runs (`Flags_SetSwitch(play, 0x38)`).
pub const GAME_SWITCH_FLAG: i32 = 0x38;

/// En_Bom_Bowl_Man's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_25)).reads().note("the Goron's Ruby given: the alley is open"),
        FlagUse::new(item_get_inf!(ITEMGETINF_BOWLING_BOMB_BAG)).reads().note("the bomb bag won: a purple rupee in its place"),
        FlagUse::new(item_get_inf!(ITEMGETINF_BOWLING_HEART_PIECE)).reads().note("the piece of heart won: a purple rupee in its place"),
        FlagUse::new(Flag::Switch("0x38")).reads().sets().clears().note("paid: Link's B is the Bombchu; cleared when he won't or can't play again"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x00C0).cond("asleep").note("zzzzz..."),
        TextLine::new(0x00BF).cond("woken, open").note("Huh? Wha--! Uh-oh! A customer!"),
        TextLine::new(0x7058).cond("before the Goron's Ruby").note("not open for business yet"),
        TextLine::new(0x0018).cond("not played yet").note("the Bombchu Bowling Alley: 30 Rupees per game"),
        TextLine::new(0x001A).cond("played before, or a game over").note("do you want to play again?"),
        TextLine::new(0x0019).cond("the first yes, and talked to during the game").note("aim for the hole in the center: ten tries"),
        TextLine::new(0x001B).cond("paid").note("here is what you can win"),
        TextLine::new(0x405A).cond("the prize on the counter").note("START!"),
        TextLine::new(0x0085).cond("yes with fewer than 30 Rupees").note("not enough Rupees"),
        TextLine::new(0x002D).cond("no").note("you don't have to play"),
    ],
};

// `EnBomBowlManWallState`.
pub const EN_BOM_BOWL_MAN_WALL_STATE_STANDING: i16 = 0;
pub const EN_BOM_BOWL_MAN_WALL_STATE_HIT: i16 = 1;
pub const EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED: i16 = 2;
// `EnBomBowlManGameStartStatus`.
pub const EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE: u8 = 0;
pub const EN_BOM_BOWL_MAN_GAME_START_STATUS_PAID: u8 = 1;
pub const EN_BOM_BOWL_MAN_GAME_START_STATUS_STARTED: u8 = 2;
// `EnBomBowlManGameEndStatus`.
pub const EN_BOM_BOWL_MAN_GAME_END_STATUS_ONGOING: i16 = 0;
pub const EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_WON: i16 = 1;
pub const EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_LOST: i16 = 2;

/// `ATTENTION_RANGE_1`.
const ATTENTION_RANGE_1: u8 = 1;
/// `sCuccoColliderDims` (radius, height), `sCuccoPositions` and `sCuccoScales`.
pub const S_CUCCO_COLLIDER_DIMS: [(f32, f32); 2] = [(16.0, 46.0), (36.0, 56.0)];
pub const S_CUCCO_POSITIONS: [Vec3; 2] = [Vec3::new(60.0, -60.0, -430.0), Vec3::new(0.0, -120.0, -620.0)];
pub const S_CUCCO_SCALES: [f32; 2] = [0.01, 0.03];
/// `sCounterRewardPosOffset` and `sCounterRewardSpawnYaw`, by the prize.
const S_COUNTER_REWARD_POS_OFFSET: [Vec3; 5] = [Vec3::new(0.0, 22.0, 0.0), Vec3::new(0.0, 22.0, 0.0), Vec3::new(0.0, 8.0, 0.0), Vec3::new(0.0, 9.0, 0.0), Vec3::new(0.0, -2.0, 0.0)];
const S_COUNTER_REWARD_SPAWN_YAW: [i16; 5] = [0x4268, 0x4268, -0x3E8, 0, 0x4268];
/// The counter's shelf, where the prize shows.
const COUNTER_REWARD_POS: Vec3 = Vec3::new(148.0, 40.0, 300.0);
/// Where the hole's actor goes (the last wall's middle).
pub const FINAL_TARGET_POS: Vec3 = Vec3::new(0.0, 90.0, -860.0);

/// `sEyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gBowlingGirlEyeOpenTex", "gBowlingGirlEyeHalfTex", "gBowlingGirlEyeClosedTex"];
const SEG_EYES: u8 = 0x08;
/// `BOWLING_GIRL_LIMB_HEAD` (`object_bg.xml`, counted from 1).
const BOWLING_GIRL_LIMB_HEAD: usize = 4;

/// The skeleton with eye `eye` (`En_Bom_Bowl_Man/eye<n>`).
pub fn bake_name(eye: usize) -> String {
    format!("En_Bom_Bowl_Man/eye{eye}")
}

/// The meshes `EnBomBowlMan_Draw` draws: the skeleton with each eye on segment 8.
pub fn bakes() -> Vec<MeshBake> {
    EYE_TEXTURES
        .iter()
        .enumerate()
        .map(|(eye, tex)| MeshBake {
            name: bake_name(eye),
            object: OBJECT.into(),
            segments: vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: (*tex).into() })],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gBowlingGirlSkel".into(), limbs: Vec::new() },
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SetupAsleepWaitTalk,
    AsleepWaitTalk,
    AsleepTalking,
    SetupWakingUpTalking,
    WakingUpTalking,
    FinishWakingUpTalking,
    NotOpenWaitTalk,
    NotOpenTalking,
    SetupWaitGameEndOrTalk,
    WaitGameEndOrTalk,
    WaitPlayAnswer,
    Talking,
    WaitToShowReward,
    ShowReward,
    WaitGameStart,
}

pub struct EnBomBowlMan {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub action: Action,
    pub head_rot: [i16; 3],
    pub torso_rot: [i16; 3],
    pub reward_appear_timer: i16,
    /// `unk_22C`: counts up, read by nothing.
    pub unk_22c: i16,
    pub wait_message_state: u8,
    /// `reward`: the game's prize (`EXITEM_*_BOWLING`).
    pub reward: i16,
    pub has_played_before: bool,
    pub eye_tex_index: i16,
    pub eyes_timer: i16,
    /// `eyesState`: 0 shut, 1 opening, 2 open, 3 blinking and looking at Link.
    pub eyes_state: i16,
    pub waking_up_timer: i16,
    pub is_asking_to_play_again: bool,
    /// `wallsState`: the first two walls' (`EnBomBowlManWallState`), theirs and their targets' to set.
    pub walls_state: [i16; 2],
    /// `rewardState`: whose turn it is among the prizes.
    pub reward_state: i16,
    pub game_end_status: i16,
    /// `gameStartStatus` (`EnBomBowlManGameStartStatus`).
    pub game_start_status: u8,
    /// `finalTargetManager`: the hole.
    pub final_target_manager: Option<ActorHandle>,
    pub reward_item_on_counter: Option<ActorHandle>,
    sleeping_anim: Anim,
    waking_up_anim: Anim,
    hands_on_counter_anim: Anim,
}

/// `Message_CloseTextbox`.
pub(crate) fn message_close_textbox(play: &mut PlayState) {
    play.with_msg(|m, f| m.close_textbox(f.audio));
}

/// The first `En_Bom_Bowl_Man` in `ACTORCAT_NPC` (the walls, their targets and the guard look for
/// her so).
pub fn find_bowling_girl(play: &PlayState) -> Option<ActorHandle> {
    play.actors.category(ACTORCAT_NPC).iter().copied().find(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_BOM_BOWL_MAN))
}

impl EnBomBowlMan {
    /// `EnBomBowlMan_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no pack")).and_then(|a| {
            Ok((a.skeleton(OBJECT, "gBowlingGirlSkel")?, a.animation(OBJECT, "gBowlingGirlSleepingAnim")?, a.animation(OBJECT, "gBowlingGirlWakingUpAnim")?, a.animation(OBJECT, "gBowlingGirlHandsOnCounterAnim")?))
        });
        let (skeleton, sleeping_anim, waking_up_anim, hands_on_counter_anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Bom_Bowl_Man: {e:#}");
                let mut a = actor;
                a.kill();
                return oot_game::spawn::Placeholder::init(a, play);
            }
        };
        let mut this = EnBomBowlMan {
            actor,
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(sleeping_anim.clone())),
            skeleton,
            action: Action::SetupAsleepWaitTalk,
            head_rot: [0; 3],
            torso_rot: [0; 3],
            reward_appear_timer: 0,
            unk_22c: 0,
            wait_message_state: 0,
            reward: 0,
            has_played_before: false,
            eye_tex_index: 0,
            eyes_timer: 0,
            eyes_state: 0,
            waking_up_timer: 0,
            is_asking_to_play_again: false,
            walls_state: [EN_BOM_BOWL_MAN_WALL_STATE_STANDING; 2],
            reward_state: 0,
            game_end_status: EN_BOM_BOWL_MAN_GAME_END_STATUS_ONGOING,
            game_start_status: EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE,
            final_target_manager: None,
            reward_item_on_counter: None,
            sleeping_anim,
            waking_up_anim,
            hands_on_counter_anim,
        };
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
        this.actor.shape_y_offset = -60.0;
        this.actor.scale = Vec3::splat(0.013);
        for i in 0..2 {
            match play.actor_spawn(ACTOR_EN_SYATEKI_NIW, S_CUCCO_POSITIONS[i], [0; 3], SYATEKI_MINIGAME_ALLEY) {
                Ok(h) => {
                    if let Some(cucco) = play.actors.downcast_mut::<EnSyatekiNiw>(h) {
                        cucco.scale = S_CUCCO_SCALES[i];
                        cucco.collider.dim.radius = S_CUCCO_COLLIDER_DIMS[i].0 as i16;
                        cucco.collider.dim.height = S_CUCCO_COLLIDER_DIMS[i].1 as i16;
                    }
                }
                Err(e) => log::debug!("En_Bom_Bowl_Man: En_Syateki_Niw: {e:?}"),
            }
        }
        this.reward_state = play.rand.zero_float(4.99) as i16;
        this.actor.target_mode = ATTENTION_RANGE_1;
        Box::new(this)
    }

    /// `(waitMessageState == Message_GetState(&play->msgCtx)) && Message_ShouldAdvance(play)`.
    fn text_advanced(&self, play: &mut PlayState) -> bool {
        self.wait_message_state == play.message_state() && play.message_should_advance()
    }

    /// `Animation_Change(.., anim, 1.0f, 0.0f, Animation_GetLastFrame(anim), mode, -10.0f)`.
    fn change_anim(&mut self, anim: Anim, mode: u8) {
        let frames = anim.last_frame() as f32;
        self.skel.change(anim, 1.0, 0.0, frames, mode, -10.0);
    }

    /// The hole's actor.
    fn pit<'a>(&self, play: &'a PlayState) -> Option<&'a EnBomBowlPit> {
        play.actors.downcast::<EnBomBowlPit>(self.final_target_manager?)
    }
    fn pit_mut<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnBomBowlPit> {
        play.actors.downcast_mut::<EnBomBowlPit>(self.final_target_manager?)
    }

    /// The talk offered within 120 and not from right behind her.
    fn offer_talk_in_front(&self, play: &mut PlayState) {
        let rel_yaw = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        // ABS of an s16 into an s16: -0x8000 stays itself.
        let abs_rel_yaw = (rel_yaw as i32).abs() as i16;
        if self.actor.xz_dist_to_player <= 120.0 && abs_rel_yaw < 0x4300 {
            offer_talk(play, &self.actor, 120.0);
        }
    }

    /// `EnBomBowlMan_SetupAsleepWaitTalk`.
    fn setup_asleep_wait_talk(&mut self) {
        self.change_anim(self.sleeping_anim.clone(), ANIMMODE_LOOP);
        self.actor.text_id = 0xC0;
        self.wait_message_state = TEXT_STATE_EVENT;
        self.action = Action::AsleepWaitTalk;
    }

    /// `EnBomBowlMan_AsleepWaitTalk`.
    fn asleep_wait_talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        if process_talk_request(&mut self.actor) {
            self.action = Action::AsleepTalking;
        } else {
            self.offer_talk_in_front(play);
        }
    }

    /// `EnBomBowlMan_AsleepTalking`.
    fn asleep_talking(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            play.msg_ctx.msg_mode = MSGMODE_PAUSED;
            self.action = Action::SetupWakingUpTalking;
        }
    }

    /// `EnBomBowlMan_SetupWakingUpTalking`.
    fn setup_waking_up_talking(&mut self) {
        self.change_anim(self.waking_up_anim.clone(), ANIMMODE_ONCE);
        self.eyes_state = 1;
        self.action = Action::WakingUpTalking;
    }

    /// `EnBomBowlMan_WakingUpTalking`: the text started over every frame until her eyes are open.
    fn waking_up_talking(&mut self, play: &mut PlayState) {
        let prev_frame = self.skel.cur_frame;
        self.skel.update();
        if prev_frame == 30.0 {
            self.wait_message_state = TEXT_STATE_EVENT;
            self.actor.text_id = if play.save.get_event_chk_inf(EVENTCHKINF_25) { 0xBF } else { 0x7058 };
        }
        play.continue_textbox(self.actor.text_id);
        if self.eye_tex_index == 0 && self.eyes_state == 2 && self.eyes_timer == 0 {
            self.eye_tex_index = 2;
            self.waking_up_timer += 1;
            if self.waking_up_timer >= 3 {
                self.action = Action::FinishWakingUpTalking;
            }
        }
    }

    /// `EnBomBowlMan_FinishWakingUpTalking`.
    fn finish_waking_up_talking(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            message_close_textbox(play);
            self.change_anim(self.hands_on_counter_anim.clone(), ANIMMODE_LOOP);
            self.eyes_state = 3;
            self.eyes_timer = (play.rand.zero_float(60.0) as i16) + 20;
            if !play.save.get_event_chk_inf(EVENTCHKINF_25) {
                self.action = Action::NotOpenWaitTalk;
            } else {
                self.actor.text_id = 0x18;
                self.wait_message_state = TEXT_STATE_CHOICE;
                play.continue_textbox(self.actor.text_id);
                self.action = Action::WaitPlayAnswer;
            }
        }
    }

    /// `EnBomBowlMan_NotOpenWaitTalk`.
    fn not_open_wait_talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        if process_talk_request(&mut self.actor) {
            self.action = Action::NotOpenTalking;
        } else {
            offer_talk(play, &self.actor, 120.0);
        }
    }

    /// `EnBomBowlMan_NotOpenTalking`.
    fn not_open_talking(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            message_close_textbox(play);
            self.action = Action::NotOpenWaitTalk;
        }
    }

    /// `EnBomBowlMan_SetupWaitGameEndOrTalk`.
    fn setup_wait_game_end_or_talk(&mut self) {
        self.skel.update();
        if self.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE {
            self.actor.text_id = if !self.has_played_before { 0x18 } else { 0x1A };
            self.wait_message_state = TEXT_STATE_CHOICE;
        } else {
            self.actor.text_id = 0x19;
            self.wait_message_state = TEXT_STATE_EVENT;
        }
        self.action = Action::WaitGameEndOrTalk;
    }

    /// `EnBomBowlMan_WaitGameEndOrTalk`: the prize given (won), or the last Bombchu gone (lost); else
    /// a talk.
    fn wait_game_end_or_talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.game_end_status = EN_BOM_BOWL_MAN_GAME_END_STATUS_ONGOING;
        let no_wall_hit = self.walls_state[0] != EN_BOM_BOWL_MAN_WALL_STATE_HIT && self.walls_state[1] != EN_BOM_BOWL_MAN_WALL_STATE_HIT;
        let bowling_status = play.bombchu_bowling_status;
        let no_explosives = play.actors.category(ACTORCAT_EXPLOSIVE).is_empty();
        if let Some(pit) = self.pit_mut(play) {
            if no_wall_hit && pit.reward_state == EN_BOM_BOWL_PIT_REWARD_STATE_REWARD_GIVEN {
                self.game_end_status = EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_WON;
                pit.reward_state = EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT;
                log::debug!("☆☆☆☆☆ Center HIT!!!! ☆☆☆☆☆");
            }
            if bowling_status == -1 && no_explosives && pit.reward_state == EN_BOM_BOWL_PIT_REWARD_STATE_WAIT_HIT && no_wall_hit {
                self.game_end_status = EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_LOST;
                log::debug!("☆☆☆☆☆ Bombchu used up ☆☆☆☆☆");
            }
        }
        if self.game_end_status != EN_BOM_BOWL_MAN_GAME_END_STATUS_ONGOING {
            self.actor.text_id = 0x1A;
            self.wait_message_state = TEXT_STATE_CHOICE;
            self.game_start_status = EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE;
            if let Some(item) = self.reward_item_on_counter.and_then(|h| play.actors.downcast_mut::<EnExItem>(h))
                && !item.actor.killed
            {
                item.kill_item = 1;
                self.reward_item_on_counter = None;
            }
            play.bombchu_bowling_status = 0;
            self.is_asking_to_play_again = true;
            play.start_textbox(self.actor.text_id, None);
            if self.game_end_status == EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_LOST {
                play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_8);
            }
            self.action = Action::WaitPlayAnswer;
        } else if process_talk_request(&mut self.actor) {
            self.action = if self.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE { Action::WaitPlayAnswer } else { Action::Talking };
        } else {
            self.offer_talk_in_front(play);
        }
    }

    /// 0x1B with one-point 8010 on the counter, Link held: the prize is next.
    fn start_showing_reward(&mut self, play: &mut PlayState) {
        self.actor.text_id = 0x1B;
        play.continue_textbox(self.actor.text_id);
        self.wait_message_state = TEXT_STATE_EVENT;
        play.onepoint_cutscene_init(8010, -99, None, CAM_ID_MAIN);
        play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_8);
        self.action = Action::WaitToShowReward;
    }

    /// `EnBomBowlMan_WaitPlayAnswer`.
    fn wait_play_answer(&mut self, play: &mut PlayState) {
        self.skel.update();
        if !self.text_advanced(play) {
            return;
        }
        message_close_textbox(play);
        match play.msg_ctx.choice_index {
            // Yes.
            0 => {
                if play.save.rupees >= 30 {
                    rupees_change_by(&mut play.save, -30);
                    self.game_start_status = EN_BOM_BOWL_MAN_GAME_START_STATUS_PAID;
                    self.walls_state = [EN_BOM_BOWL_MAN_WALL_STATE_STANDING; 2];
                    play.bombchu_bowling_status = 10;
                    play.flags.set_switch(GAME_SWITCH_FLAG);
                    if !self.has_played_before && !self.is_asking_to_play_again {
                        self.actor.text_id = 0x19;
                        play.continue_textbox(self.actor.text_id);
                        self.wait_message_state = TEXT_STATE_EVENT;
                        self.action = Action::Talking;
                    } else {
                        self.start_showing_reward(play);
                    }
                } else {
                    self.is_asking_to_play_again = false;
                    self.actor.text_id = 0x85;
                    play.continue_textbox(self.actor.text_id);
                    self.wait_message_state = TEXT_STATE_EVENT;
                    self.action = Action::Talking;
                }
            }
            // No.
            1 => {
                self.is_asking_to_play_again = false;
                self.actor.text_id = 0x2D;
                play.continue_textbox(self.actor.text_id);
                self.wait_message_state = TEXT_STATE_EVENT;
                self.action = Action::Talking;
            }
            _ => {}
        }
    }

    /// `EnBomBowlMan_Talking`.
    fn talking(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            message_close_textbox(play);
            if (self.actor.text_id == 0x2D || self.actor.text_id == 0x85) && play.flags.get_switch(GAME_SWITCH_FLAG) {
                play.flags.unset_switch(GAME_SWITCH_FLAG);
            }
            if self.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_PAID {
                self.start_showing_reward(play);
            } else {
                if self.game_end_status == EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_LOST {
                    play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_7);
                }
                self.action = Action::SetupWaitGameEndOrTalk;
            }
        }
    }

    /// `EnBomBowlMan_WaitToShowReward`: 0x1B read: smoke on the counter.
    fn wait_to_show_reward(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            play.with_ss(|s| s.bomb2_spawn_layered(COUNTER_REWARD_POS, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), 50, 15));
            audio_play_actor_sfx2(play, NA_SE_IT_GOODS_APPEAR);
            self.reward_appear_timer = 10;
            self.action = Action::ShowReward;
        }
    }

    /// `EnBomBowlMan_ShowReward`: the prize on the counter and in the hole, 0x405A.
    fn show_reward(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.reward_appear_timer != 0 {
            return;
        }
        self.reward = match self.reward_state {
            0 if !play.save.get_item_get_inf(ITEMGETINF_BOWLING_BOMB_BAG) => EXITEM_BOMB_BAG_BOWLING,
            2 => EXITEM_BOMBCHUS_BOWLING,
            3 if !play.save.get_item_get_inf(ITEMGETINF_BOWLING_HEART_PIECE) => EXITEM_HEART_PIECE_BOWLING,
            4 => EXITEM_BOMBS_BOWLING,
            _ => EXITEM_PURPLE_RUPEE_BOWLING,
        };
        let i = self.reward as usize;
        let pos = S_COUNTER_REWARD_POS_OFFSET[i] + COUNTER_REWARD_POS;
        self.reward_item_on_counter = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_EX_ITEM, pos, [0, S_COUNTER_REWARD_SPAWN_YAW[i], 0], self.reward + EXITEM_BOMB_BAG_COUNTER).ok();
        if !self.has_played_before {
            // In the center of the final wall's target.
            self.final_target_manager = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_BOM_BOWL_PIT, FINAL_TARGET_POS, [0; 3], 0).ok();
        }
        let reward = self.reward;
        // @bug (game): written to without a check.
        match self.pit_mut(play) {
            Some(pit) => {
                pit.reward = reward;
                pit.game_started = true;
            }
            None => log::warn!("En_Bom_Bowl_Man: no En_Bom_Bowl_Pit (the C writes to NULL)"),
        }
        self.game_start_status = EN_BOM_BOWL_MAN_GAME_START_STATUS_STARTED;
        self.actor.text_id = 0x405A;
        play.continue_textbox(self.actor.text_id);
        self.wait_message_state = TEXT_STATE_EVENT;
        self.reward_state += 1;
        if self.reward_state >= 5 {
            self.reward_state = 0;
        }
        self.action = Action::WaitGameStart;
    }

    /// `EnBomBowlMan_WaitGameStart`: 0x405A read: the camera back, Link let go.
    fn wait_game_start(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.text_advanced(play) {
            message_close_textbox(play);
            play.camera_set_finished_flag(play.active_cam_id);
            self.has_played_before = true;
            play.player_set_cs_action_with_halted_actors(None, PLAYER_CSACTION_7);
            self.action = Action::SetupWaitGameEndOrTalk;
        }
    }

    /// The hole, for the tests and the apps.
    pub fn final_target<'a>(&self, play: &'a PlayState) -> Option<&'a EnBomBowlPit> {
        self.pit(play)
    }
}

impl ActorImpl for EnBomBowlMan {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBomBowlMan_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.unk_22c = self.unk_22c.wrapping_add(1);
        self.actor.set_focus(60.0);
        match self.eyes_state {
            0 => self.eye_tex_index = 2,
            1 => {
                if self.eye_tex_index > 0 {
                    self.eye_tex_index -= 1;
                } else {
                    self.eyes_timer = 30;
                    self.eyes_state = 2;
                }
            }
            2 => {
                if self.eyes_timer == 0 && self.eye_tex_index > 0 {
                    self.eye_tex_index -= 1;
                }
            }
            _ => {
                if self.eyes_timer == 0 {
                    self.eye_tex_index += 1;
                    if self.eye_tex_index >= 3 {
                        self.eye_tex_index = 0;
                        self.eyes_timer = (play.rand.zero_float(60.0) as i16) + 20;
                    }
                }
                let focus = self.actor.focus_pos;
                actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.torso_rot, focus);
            }
        }
        if self.reward_appear_timer != 0 {
            self.reward_appear_timer -= 1;
        }
        if self.eyes_timer != 0 {
            self.eyes_timer -= 1;
        }
        match self.action {
            Action::SetupAsleepWaitTalk => self.setup_asleep_wait_talk(),
            Action::AsleepWaitTalk => self.asleep_wait_talk(play),
            Action::AsleepTalking => self.asleep_talking(play),
            Action::SetupWakingUpTalking => self.setup_waking_up_talking(),
            Action::WakingUpTalking => self.waking_up_talking(play),
            Action::FinishWakingUpTalking => self.finish_waking_up_talking(play),
            Action::NotOpenWaitTalk => self.not_open_wait_talk(play),
            Action::NotOpenTalking => self.not_open_talking(play),
            Action::SetupWaitGameEndOrTalk => self.setup_wait_game_end_or_talk(),
            Action::WaitGameEndOrTalk => self.wait_game_end_or_talk(play),
            Action::WaitPlayAnswer => self.wait_play_answer(play),
            Action::Talking => self.talking(play),
            Action::WaitToShowReward => self.wait_to_show_reward(play),
            Action::ShowReward => self.show_reward(play),
            Action::WaitGameStart => self.wait_game_start(play),
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.head_rot.to_vec();
        rs.switches = vec![self.eye_tex_index as u32];
        rs
    }

    /// `EnBomBowlMan_Draw`: the eye on segment 8, the skeleton through
    /// `EnBomBowlMan_OverrideLimbDraw` (the head's yaw on x, its z on z).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let ([eye], [_, h1, h2]) = (rs.switches.as_slice(), rs.angles.as_slice()) else { return };
        let bones = self.skeleton.pose_override(&joints.rot, |limb, _pos, rot| {
            if limb == BOWLING_GIRL_LIMB_HEAD {
                rot[0] = rot[0].wrapping_add(*h1);
                rot[2] = rot[2].wrapping_add(*h2);
            }
            Mat4::IDENTITY
        });
        let eye = (*eye as usize).min(EYE_TEXTURES.len() - 1);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(eye))), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
