//! `En_Dnt_Demo` (`ovl_En_Dnt_Demo/z_en_dnt_demo.c`): the Forest Stage, the Deku Scrubs' mask contest
//! in the Lost Woods' theatre grotto. Unseen: it spawns the audience, nine `En_Dnt_Nomal`
//! (`ENDNTNOMAL_STAGE`), and the leader, `En_Dnt_Jiji`, and tells them what to do.
//!
//! Link within 30 of it in a mask is judged (`EnDntDemo_Judge`): one-point cutscene 2220 round the
//! audience, up to look at 40 frames, and at 120:
//! - the Skull Mask, before ITEMGETINF_FOREST_STAGE_STICK_UPGRADE: Saria's song, they celebrate and
//!   the leader comes with the Deku Stick upgrade;
//! - the Mask of Truth, before ITEMGETINF_FOREST_STAGE_NUT_UPGRADE: the leader comes up (one-point
//!   2340) with the Deku Nut upgrade;
//! - any other, by `sResultTable` with a random row of nine: rupees thrown (the courtyard's song),
//!   an attack (one-point 2350, the enemies' song), a dance (the shop's song); the ninth row, they
//!   hide one after another, nothing said.
//!
//! The leader's own signal back (`leaderSignal`) ends it (`EnDntDemo_Results`, `EnDntDemo_Prize`),
//! until the room's entered again.
//!
//! `@bug (game)`: `sResultTable` has no column for the Mask of Truth (once its prize is given): it
//! reads the next row's first value, and in the last row `sResultValues`' first, 4, which is no
//! result: the scrubs are told a signal and an action from past the table's end and do nothing.
//!
//! Params: none read.
//! Flags: reads ITEMGETINF_FOREST_STAGE_STICK_UPGRADE and ITEMGETINF_FOREST_STAGE_NUT_UPGRADE (the
//! prizes given).

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, ObjectNeed};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::{NA_SE_EV_CROWD, NA_SE_SY_TRE_BOX_APPEAR, SFX_FLAG, SfxPos};
use oot_game::audio::{NA_BGM_COURTYARD, NA_BGM_ENEMY, NA_BGM_SARIA_THEME, NA_BGM_SHOP, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::face_reaction::*;
use oot_game::item_get_inf;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::actor_base;
use crate::en_dnt_jiji::*;
use crate::en_dnt_nomal::*;

/// `ACTOR_EN_DNT_DEMO` (`actor_table.h`: 0x01A1).
pub const ACTOR_EN_DNT_DEMO: i16 = 0x01A1;

/// `En_Dnt_Demo_Profile`: no draw.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_DNT_DEMO, name: "En_Dnt_Demo", category: ACTORCAT_PROP, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

/// Read by nothing; placed as 0xFFFF.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Dnt_Demo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_FOREST_STAGE_STICK_UPGRADE)).reads().note("the Skull Mask's prize given: it's judged as any other"),
        FlagUse::new(item_get_inf!(ITEMGETINF_FOREST_STAGE_NUT_UPGRADE)).reads().note("the Mask of Truth's prize given: it's judged as any other"),
    ],
    todo: false,
    objects: &[ObjectNeed::new("object_dnk").note("the audience it spawns"), ObjectNeed::new("object_dns").note("the leader it spawns")],
    texts: &[],
};

/// `SUB_CAM_ID_DONE`.
const SUB_CAM_ID_DONE: i16 = 0;

/// `EnDntDemoResults`: indices into `sResultValues`.
const DNT_LIKE: usize = 0;
const DNT_HATE: usize = 1;
const DNT_LOVE: usize = 2;

/// `sResultTable`, by the random number and the mask less one.
const RESULT_TABLE: [[usize; 7]; 8] = [
    [DNT_LIKE, DNT_HATE, DNT_LIKE, DNT_HATE, DNT_LOVE, DNT_LIKE, DNT_HATE],
    [DNT_HATE, DNT_LIKE, DNT_HATE, DNT_LIKE, DNT_HATE, DNT_HATE, DNT_LOVE],
    [DNT_LOVE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_LIKE, DNT_LIKE, DNT_LIKE],
    [DNT_HATE, DNT_LOVE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_LIKE],
    [DNT_LIKE, DNT_LIKE, DNT_LOVE, DNT_LIKE, DNT_LIKE, DNT_LIKE, DNT_HATE],
    [DNT_LIKE, DNT_LIKE, DNT_LIKE, DNT_LOVE, DNT_HATE, DNT_LOVE, DNT_LIKE],
    [DNT_HATE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_HATE, DNT_HATE],
    [DNT_LOVE, DNT_LOVE, DNT_LOVE, DNT_LOVE, DNT_LOVE, DNT_LOVE, DNT_LOVE],
];
/// `sResultValues`: the signal, the action.
const RESULT_VALUES: [[i16; 2]; 3] = [[DNT_SIGNAL_HIDE, DNT_ACTION_LOW_RUPEES], [DNT_SIGNAL_HIDE, DNT_ACTION_ATTACK], [DNT_SIGNAL_DANCE, DNT_ACTION_DANCE]];

/// `sResultTable[row][mask]` and its `sResultValues`: the signal and the action.
pub fn result(row: usize, mask: usize) -> (i16, i16) {
    // @bug (game): the module's doc. Past the table, sResultValues[0][0] (DNT_SIGNAL_HIDE, 4), and
    // sResultValues[4] is sScrubPos[0].y, -20.0f (0xC1A00000).
    let index = RESULT_TABLE.as_flattened().get(row * 7 + mask).copied().unwrap_or(DNT_SIGNAL_HIDE as usize);
    RESULT_VALUES.get(index).map_or((0xC1A0_u16 as i16, 0), |v| (v[0], v[1]))
}

/// `sScrubPos`, and the leader's place.
pub const SCRUB_POS: [Vec3; 9] = [
    Vec3::new(3810.0, -20.0, 1010.0),
    Vec3::new(3890.0, -20.0, 990.0),
    Vec3::new(3730.0, -20.0, 950.0),
    Vec3::new(3840.0, -20.0, 930.0),
    Vec3::new(3910.0, -20.0, 870.0),
    Vec3::new(3780.0, -20.0, 860.0),
    Vec3::new(3710.0, -20.0, 840.0),
    Vec3::new(3860.0, -20.0, 790.0),
    Vec3::new(3750.0, -20.0, 750.0),
];
pub const LEADER_POS: Vec3 = Vec3::new(4050.0, -20.0, 1000.0);

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Judge,
    Results,
    Prize,
}

pub struct EnDntDemo {
    pub actor: Actor,
    pub action_func: Action,
    pub judge_timer: i16,
    /// `leaderSignal`, `action`: written by the leader too.
    pub leader_signal: i16,
    pub action: i16,
    pub prize: u8,
    pub sub_cam_id: i16,
    pub scrubs: [Option<ActorHandle>; 9],
    pub leader: Option<ActorHandle>,
}

impl EnDntDemo {
    /// `EnDntDemo_Init`: the audience and the leader spawned, its children.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnDntDemo {
            actor,
            action_func: Action::Judge,
            judge_timer: 0,
            leader_signal: DNT_SIGNAL_NONE,
            action: DNT_ACTION_NONE,
            prize: DNT_PRIZE_NONE,
            sub_cam_id: SUB_CAM_ID_DONE,
            scrubs: [None; 9],
            leader: None,
        };
        for (i, &pos) in SCRUB_POS.iter().enumerate() {
            this.scrubs[i] = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_DNT_NOMAL, pos, [0; 3], i as i16 + ENDNTNOMAL_STAGE).ok();
        }
        this.leader = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_DNT_JIJI, LEADER_POS, [0; 3], 0).ok();
        this.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        Box::new(this)
    }

    /// Every scrub of the audience there is, with its number.
    fn each_scrub(&self, play: &mut PlayState, mut f: impl FnMut(usize, &mut EnDntNomal)) {
        for (i, h) in self.scrubs.iter().enumerate() {
            if let Some(s) = h.and_then(|h| play.actors.downcast_mut::<EnDntNomal>(h)) {
                f(i, s);
            }
        }
    }

    fn leader<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnDntJiji> {
        self.leader.and_then(|h| play.actors.downcast_mut::<EnDntJiji>(h))
    }

    /// The audience told `leaderSignal` and `action`, no prize.
    fn pass_signal(&self, play: &mut PlayState) {
        let (signal, action) = (self.leader_signal, self.action);
        self.each_scrub(play, |_, s| {
            s.stage_signal = signal;
            s.action = action;
            s.stage_prize = DNT_PRIZE_NONE;
        });
    }

    /// `OnePointCutscene_Init(play, cs, -99, actor, CAM_ID_MAIN)`.
    fn one_point(play: &mut PlayState, cs: i16, actor: Option<ActorHandle>) -> i16 {
        let actor = actor.and_then(|h| play.cam_actor(h));
        play.onepoint_cutscene_init(cs, -99, actor, CAM_ID_MAIN)
    }

    /// `EnDntDemo_Judge`.
    fn judge(&mut self, play: &mut PlayState) {
        let mask = player_get_mask(play);
        if self.leader_signal != DNT_SIGNAL_NONE {
            self.pass_signal(play);
            if let Some(l) = self.leader(play).filter(|l| l.is_solid) {
                l.stage_signal = DNT_LEADER_SIGNAL_BURROW;
            }
            self.leader_signal = DNT_SIGNAL_NONE;
            self.action_func = Action::Results;
            return;
        }
        if self.actor.xz_dist_to_player > 30.0 || mask == PLAYER_MASK_NONE {
            self.sub_cam_id = SUB_CAM_ID_DONE;
            if self.judge_timer != 0 {
                self.each_scrub(play, |_, s| s.stage_signal = DNT_SIGNAL_HIDE);
                self.judge_timer = 0;
            }
            return;
        }
        if self.sub_cam_id == SUB_CAM_ID_DONE {
            self.sub_cam_id = Self::one_point(play, 2220, self.scrubs[3]);
        }
        if self.judge_timer == 40 {
            self.each_scrub(play, |_, s| s.stage_signal = DNT_SIGNAL_LOOK);
        }
        if self.judge_timer > 40
            && let Some(me) = play.cur_actor
        {
            play.audio.func_800f436c(SfxPos::Actor(me), NA_SE_EV_CROWD - SFX_FLAG, 2.0);
        }
        if self.judge_timer < 120 {
            self.judge_timer += 1;
            return;
        }
        self.verdict(play, mask);
    }

    /// `EnDntDemo_Judge`'s end, 120 frames in: what they make of `mask`.
    fn verdict(&mut self, play: &mut PlayState, mask: u8) {
        let bgm = |play: &mut PlayState, seq: u16| play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, seq));
        let (mut ignore, mut delay) = (0, 0);
        let reaction;
        if mask == PLAYER_MASK_SKULL && !play.save.get_item_get_inf(ITEMGETINF_FOREST_STAGE_STICK_UPGRADE) {
            reaction = DNT_SIGNAL_CELEBRATE;
            self.prize = DNT_PRIZE_STICK;
            bgm(play, NA_BGM_SARIA_THEME);
        } else if mask == PLAYER_MASK_TRUTH && !play.save.get_item_get_inf(ITEMGETINF_FOREST_STAGE_NUT_UPGRADE) {
            play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            self.prize = DNT_PRIZE_NUTS;
            if let Some(l) = self.leader(play) {
                l.stage_signal = DNT_LEADER_SIGNAL_UP;
            }
            reaction = DNT_SIGNAL_LOOK;
            if self.sub_cam_id != SUB_CAM_ID_DONE {
                self.sub_cam_id = SUB_CAM_ID_DONE;
                Self::one_point(play, 2340, self.leader);
            }
        } else {
            let rand9 = play.rand.zero_float(8.99) as i16;
            if rand9 == 8 {
                ignore = 1;
                delay = 8;
                reaction = DNT_SIGNAL_HIDE;
            } else {
                // (maskIdx >= PLAYER_MASK_MAX - 1 is never.)
                (reaction, self.action) = result(rand9 as usize, mask as usize - 1);
                match self.action {
                    DNT_ACTION_LOW_RUPEES => bgm(play, NA_BGM_COURTYARD),
                    DNT_ACTION_ATTACK => {
                        if self.sub_cam_id != SUB_CAM_ID_DONE {
                            self.sub_cam_id = SUB_CAM_ID_DONE;
                            Self::one_point(play, 2350, self.scrubs[3]);
                        }
                        bgm(play, NA_BGM_ENEMY | 0x800);
                    }
                    DNT_ACTION_DANCE => bgm(play, NA_BGM_SHOP),
                    _ => {}
                }
            }
        }
        let (action, prize) = (self.action, self.prize);
        let leader_pos = self.leader.and_then(|h| play.actors.actor(h)).map_or(LEADER_POS, |a| a.world_pos);
        self.each_scrub(play, |i, s| {
            if delay != 0 {
                s.timer3 = delay * i as i16;
            }
            s.action = action;
            s.stage_signal = reaction;
            s.ignore = ignore;
            if prize != DNT_PRIZE_NONE {
                s.timer1 = 300;
                s.stage_prize = prize;
                s.target_pos = leader_pos;
            }
        });
        if let Some(l) = self.leader(play) {
            match prize {
                DNT_PRIZE_NUTS => l.stage_signal = DNT_LEADER_SIGNAL_UP,
                DNT_PRIZE_STICK => l.timer = 300,
                _ => {}
            }
        }
        self.action_func = Action::Results;
    }

    /// `EnDntDemo_Results`: the leader's signal passed on and the leader sent home; the sticks'
    /// celebration told where the leader is, two rows off his sides, 20 apart.
    fn results(&mut self, play: &mut PlayState) {
        if self.leader_signal != DNT_SIGNAL_NONE {
            self.pass_signal(play);
            if let Some(l) = self.leader(play) {
                if l.action == DNT_LEADER_ACTION_UP {
                    l.stage_signal = DNT_LEADER_SIGNAL_BURROW;
                } else if l.unburrow {
                    l.stage_signal = DNT_LEADER_SIGNAL_RETURN;
                } else {
                    l.action = DNT_LEADER_ACTION_ATTACK;
                }
                l.timer = 0;
            }
            self.leader_signal = DNT_SIGNAL_NONE;
            self.action = DNT_ACTION_NONE;
            self.action_func = Action::Prize;
        } else if self.prize == DNT_PRIZE_STICK {
            let Some((pos, yaw)) = self.leader.and_then(|h| play.actors.actor(h)).map(|a| (a.world_pos, a.shape_rot.y)) else { return };
            self.each_scrub(play, |i, s| {
                let mut angle = yaw.wrapping_neg();
                if i & 1 == 0 {
                    angle = angle.wrapping_sub(0x59D8);
                }
                let dist = (i + 1) as f32 * 20.0 + 20.0;
                s.timer2 = 10;
                s.target_pos = pos + Vec3::new(eng_math::sin_s(angle) * dist, 0.0, eng_math::cos_s(angle) * dist);
            });
        }
    }

    /// `EnDntDemo_Prize`: the leader's signals passed on.
    fn prize(&mut self, play: &mut PlayState) {
        if self.leader_signal != DNT_SIGNAL_NONE {
            self.pass_signal(play);
            self.leader_signal = DNT_SIGNAL_NONE;
            self.action = DNT_ACTION_NONE;
        }
    }
}

impl ActorImpl for EnDntDemo {
    actor_base!();

    /// `EnDntDemo_Update` (its debug arrow left out).
    fn update(&mut self, play: &mut PlayState) {
        match self.action_func {
            Action::Judge => self.judge(play),
            Action::Results => self.results(play),
            Action::Prize => self.prize(play),
        }
    }

    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
}
