//! `En_Syateki_Itm` (`ovl_En_Syateki_Itm/z_en_syateki_itm.c`): the shooting gallery's game, seen by
//! nobody: it spawns the man (`En_Syateki_Man`, at (140, 0, 255)) and the ten small rupees on the
//! counter that show the hits (`En_Ex_Ruppy` type 4, raised with `galleryFlag`), and runs six rounds
//! of target rupees (`En_G_Switch` type 3).
//!
//! - **The start** (`signal`, the man's to set): Link put on the platform, (-12, 20, 182), 15 shots
//!   (`func_8008EF44`), the counts zeroed and the small rupees down.
//! - **The rounds** (`EnSyatekiItm_SpawnTargets`): a green one popping up; two blue ones, the second
//!   60 frames after the first; a green one thrown; two blue at once; two red ones going left, 5 a
//!   frame; two going right, 7 a frame. In that order for a child, in any for an adult
//!   (`Rand_ZeroFloat(5.99)`, drawn again while it's been done). `NA_SE_SY_FOUND`, then 50 frames
//!   before the first round, 30 before the others.
//! - **The end**: the six rounds done, or the shots spent and gone (`shootingGalleryStatus` -1); the
//!   targets left are killed, Link's frozen 10 frames at a time until the man has read out the
//!   result.
//!
//! The debug cube (`BREG(0)`) is left out. The whole overlay is ported.
//!
//! Params: `params` whole unused (0xFFFF in the gallery).
//! Flags: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::NA_SE_SY_FOUND;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::en_ex_ruppy::{ACTOR_EN_EX_RUPPY, EnExRuppy};
use crate::en_g_switch::{ACTOR_EN_G_SWITCH, ENGSWITCH_TARGET_RUPEE, EnGSwitch, GSWITCH_LEFT, GSWITCH_RIGHT, GSWITCH_THROW};
use crate::en_syateki_man::ACTOR_EN_SYATEKI_MAN;

/// `ACTOR_EN_SYATEKI_ITM` (`actor_table.h`: 0x00C0).
pub const ACTOR_EN_SYATEKI_ITM: i16 = 0x00C0;

/// `En_Syateki_Itm_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_SYATEKI_ITM, name: "En_Syateki_Itm", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Syateki_Itm's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

// `EnSyatekiSignal`.
pub const ENSYATEKI_NONE: i16 = 0;
pub const ENSYATEKI_START: i16 = 1;
pub const ENSYATEKI_END: i16 = 2;
pub const ENSYATEKI_RESULTS: i16 = 3;
// `EnSyatekiHitState`.
pub const ENSYATEKIHIT_NONE: i16 = 0;
pub const ENSYATEKIHIT_MISS: i16 = 1;
pub const ENSYATEKIHIT_HIT: i16 = 2;
// `EnSyatekItemRound`.
pub const SYATEKI_ROUND_GREEN_APPEAR: usize = 0;
pub const SYATEKI_ROUND_BLUE_SEQUENTIAL: usize = 1;
pub const SYATEKI_ROUND_GREEN_THROW: usize = 2;
pub const SYATEKI_ROUND_BLUE_SIMUL: usize = 3;
pub const SYATEKI_ROUND_RED_LEFT: usize = 4;
pub const SYATEKI_ROUND_RED_RIGHT: usize = 5;
pub const SYATEKI_ROUND_MAX: usize = 6;

/// A round's targets, each `(targetHome, targetFinal, its small rupee)` (`sGreenAppearHome` to
/// `sRedRightFinal2`, `EnSyatekiItm_SpawnTargets`' switch).
type Target = (Vec3, Vec3, usize);
const ROUNDS: [&[Target]; SYATEKI_ROUND_MAX] = [
    &[(Vec3::new(0.0, -10.0, -270.0), Vec3::new(0.0, 53.0, -270.0), 0)],
    &[(Vec3::new(-220.0, 66.0, -320.0), Vec3::new(-60.0, 63.0, -320.0), 1), (Vec3::new(260.0, 66.0, -320.0), Vec3::new(60.0, 63.0, -320.0), 2)],
    &[(Vec3::new(0.0, -10.0, -270.0), Vec3::new(0.0, 0.0, 0.0), 3)],
    &[(Vec3::new(-220.0, 66.0, -320.0), Vec3::new(-60.0, 63.0, -320.0), 4), (Vec3::new(260.0, 66.0, -320.0), Vec3::new(60.0, 63.0, -320.0), 5)],
    &[(Vec3::new(260.0, 100.0, -320.0), Vec3::new(-230.0, 0.0, 0.0), 6), (Vec3::new(360.0, 100.0, -320.0), Vec3::new(-230.0, 0.0, 0.0), 7)],
    &[(Vec3::new(-230.0, 94.0, -360.0), Vec3::new(260.0, 0.0, 0.0), 8), (Vec3::new(-400.0, 94.0, -360.0), Vec3::new(260.0, 0.0, 0.0), 9)],
];
/// `sTargetColors`, by round.
const S_TARGET_COLORS: [i16; SYATEKI_ROUND_MAX] = [0, 1, 0, 1, 2, 2];
/// `sRupeeTypes`, `sRupeePos`: the small rupees.
const S_RUPEE_TYPES: [i16; 10] = [0, 1, 1, 0, 1, 1, 4, 4, 4, 4];
const S_RUPEE_POS: [Vec3; 10] = [
    Vec3::new(-40.0, 0.0, -90.0),
    Vec3::new(-20.0, 0.0, -90.0),
    Vec3::new(0.0, 0.0, -90.0),
    Vec3::new(20.0, 0.0, -90.0),
    Vec3::new(40.0, 0.0, -90.0),
    Vec3::new(-40.0, 0.0, -60.0),
    Vec3::new(-20.0, 0.0, -60.0),
    Vec3::new(0.0, 0.0, -60.0),
    Vec3::new(20.0, 0.0, -60.0),
    Vec3::new(40.0, 0.0, -60.0),
];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// None set (killed in its init).
    None,
    Idle,
    StartRound,
    SpawnTargets,
    CheckTargets,
    CleanupGame,
    EndGame,
}

pub struct EnSyatekiItm {
    pub actor: Actor,
    pub action: Action,
    /// `timer`: before the next round's targets.
    pub timer: i16,
    /// `unkTimer`: never set.
    pub unk_timer: i16,
    /// `signal` (`EnSyatekiSignal`): the man's and its own.
    pub signal: i16,
    /// `hitCount`: the targets' to count up.
    pub hit_count: i16,
    /// `roundNum`: from 1.
    pub round_num: i16,
    /// `roundFlags`: the rounds an adult's had.
    pub round_flags: [bool; SYATEKI_ROUND_MAX],
    /// `targetState` (`EnSyatekiHitState`): the targets' to set.
    pub target_state: [i16; 2],
    pub num_targets: i16,
    pub target_home: [Vec3; 2],
    pub target_final: [Vec3; 2],
    pub markers: [Option<ActorHandle>; 10],
    pub targets: [Option<ActorHandle>; 2],
    pub man: Option<ActorHandle>,
    pub cur_markers: [Option<ActorHandle>; 2],
}

impl EnSyatekiItm {
    /// `EnSyatekiItm_Init`: the man and the small rupees; without one of them it's gone.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnSyatekiItm {
            actor,
            action: Action::None,
            timer: 0,
            unk_timer: 0,
            signal: ENSYATEKI_NONE,
            hit_count: 0,
            round_num: 0,
            round_flags: [false; SYATEKI_ROUND_MAX],
            target_state: [ENSYATEKIHIT_NONE; 2],
            num_targets: 0,
            target_home: [Vec3::ZERO; 2],
            target_final: [Vec3::ZERO; 2],
            markers: [None; 10],
            targets: [None; 2],
            man: None,
            cur_markers: [None; 2],
        };
        this.man = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_SYATEKI_MAN, Vec3::new(140.0, 0.0, 255.0), [0, -0x4000, 0], 0).ok();
        if this.man.is_none() {
            log::warn!("☆☆☆☆☆ Error -Hara ☆☆☆☆");
            this.actor.kill();
            return Box::new(this);
        }
        for i in 0..10 {
            this.markers[i] = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_EX_RUPPY, S_RUPEE_POS[i], [0; 3], 4).ok();
            let Some(marker) = this.markers[i].and_then(|h| play.actors.downcast_mut::<EnExRuppy>(h)) else {
                log::warn!("☆☆☆☆☆ Second error -Hara ☆☆☆☆");
                this.actor.kill();
                return Box::new(this);
            };
            marker.color_idx = S_RUPEE_TYPES[i];
        }
        this.action = Action::Idle;
        Box::new(this)
    }

    /// `player->actor.freezeTimer = 10`.
    fn freeze_player(play: &mut PlayState) {
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.freeze_timer = 10;
        }
    }

    /// The game over: Link frozen, the man told.
    fn finish(&mut self, play: &mut PlayState) {
        Self::freeze_player(play);
        self.signal = ENSYATEKI_END;
        self.action = Action::CleanupGame;
    }

    /// `EnSyatekiItm_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.signal != ENSYATEKI_START {
            return;
        }
        const YAW: i16 = 0x7F03;
        if let Some(h) = play.player {
            if let Some(a) = play.actors.actor_mut(h) {
                a.world_pos = Vec3::new(-12.0, 20.0, 182.0);
                a.world_rot.y = YAW;
                a.shape_rot.y = YAW;
                a.world_rot.x = 0;
                a.shape_rot.x = 0;
                a.world_rot.z = 0;
                a.shape_rot.z = 0;
            }
            if let Some(p) = play.actors.get_mut(h).and_then(|p| p.as_player_mut()) {
                p.set_yaw(YAW);
            }
        }
        play.func_8008ef44(15);
        self.round_num = 0;
        self.hit_count = 0;
        self.round_flags = [false; SYATEKI_ROUND_MAX];
        for h in self.markers.into_iter().flatten() {
            if let Some(m) = play.actors.downcast_mut::<EnExRuppy>(h) {
                m.gallery_flag = 0;
            }
        }
        self.action = Action::StartRound;
    }

    /// `EnSyatekiItm_StartRound`.
    fn start_round(&mut self, play: &mut PlayState) {
        if self.unk_timer != 0 {
            return;
        }
        if play.save.adult {
            if self.round_flags.iter().all(|&f| f) {
                self.finish(play);
                return;
            }
            let mut i = play.rand.zero_float(5.99) as usize;
            while self.round_flags[i] {
                i = play.rand.zero_float(5.99) as usize;
            }
            self.round_num = i as i16 + 1;
            self.round_flags[i] = true;
        } else {
            self.round_num += 1;
            if self.round_num > SYATEKI_ROUND_MAX as i16 {
                self.finish(play);
                return;
            }
        }
        self.timer = if self.round_num == 1 { 50 } else { 30 };
        play.audio.play_sfx_centered(NA_SE_SY_FOUND);
        self.action = Action::SpawnTargets;
    }

    /// `EnSyatekiItm_SpawnTargets`.
    fn spawn_targets(&mut self, play: &mut PlayState) {
        if play.shooting_gallery_status == -1 {
            self.finish(play);
            return;
        }
        if self.timer != 0 {
            return;
        }
        self.target_home = [Vec3::ZERO; 2];
        self.target_final = [Vec3::ZERO; 2];
        self.targets = [None; 2];
        self.cur_markers = [None; 2];
        let round_idx = (self.round_num - 1) as usize;
        let round = ROUNDS[round_idx];
        self.num_targets = round.len() as i16;
        for (i, &(home, final_, marker)) in round.iter().enumerate() {
            self.target_home[i] = home;
            self.target_final[i] = final_;
            self.cur_markers[i] = self.markers[marker];
        }
        for i in 0..round.len() {
            self.targets[i] = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_G_SWITCH, self.target_home[i], [0; 3], (ENGSWITCH_TARGET_RUPEE << 0xC) | 0x3F).ok();
            let Some(target) = self.targets[i].and_then(|h| play.actors.downcast_mut::<EnGSwitch>(h)) else {
                log::warn!("☆☆☆☆☆ Rupee error -Hara ☆☆☆☆");
                self.actor.kill();
                return;
            };
            target.index = i as i16;
            target.color_idx = S_TARGET_COLORS[round_idx];
            target.target_pos = self.target_final[i];
            match round_idx {
                SYATEKI_ROUND_BLUE_SEQUENTIAL if i == 1 => target.delay_timer = 60,
                SYATEKI_ROUND_GREEN_THROW => {
                    target.actor.velocity.y = 15.0;
                    target.actor.gravity = -1.0;
                    target.move_mode = GSWITCH_THROW;
                }
                SYATEKI_ROUND_RED_LEFT => {
                    target.actor.velocity.x = -5.0;
                    target.move_mode = GSWITCH_LEFT;
                }
                SYATEKI_ROUND_RED_RIGHT => {
                    target.actor.velocity.x = 7.0;
                    target.move_mode = GSWITCH_RIGHT;
                }
                _ => {}
            }
        }
        self.target_state = [ENSYATEKIHIT_NONE; 2];
        self.action = Action::CheckTargets;
    }

    /// `EnSyatekiItm_CheckTargets`: each hit's small rupee up; all of them hit or gone, the next
    /// round.
    fn check_targets(&mut self, play: &mut PlayState) {
        if play.shooting_gallery_status == -1 {
            self.finish(play);
            return;
        }
        let mut j = 0;
        for i in 0..2 {
            if self.target_state[i] != ENSYATEKIHIT_NONE {
                if self.target_state[i] == ENSYATEKIHIT_HIT
                    && let Some(m) = self.cur_markers[i].and_then(|h| play.actors.downcast_mut::<EnExRuppy>(h))
                {
                    m.gallery_flag = 1;
                }
                j += 1;
            }
        }
        if j == self.num_targets {
            self.action = Action::StartRound;
        }
    }

    /// `EnSyatekiItm_CleanupGame`.
    fn cleanup_game(&mut self, play: &mut PlayState) {
        for i in 0..2 {
            if self.target_state[i] == ENSYATEKIHIT_NONE
                && let Some(t) = self.targets[i].and_then(|h| play.actors.actor_mut(h))
            {
                t.kill();
            }
        }
        self.action = Action::EndGame;
    }

    /// `EnSyatekiItm_EndGame`.
    fn end_game(&mut self, play: &mut PlayState) {
        Self::freeze_player(play);
        if self.signal == ENSYATEKI_RESULTS {
            self.signal = ENSYATEKI_NONE;
            self.action = Action::Idle;
        }
        if self.signal == ENSYATEKI_START {
            log::warn!("☆☆☆☆☆ 1 frame attack and defense! ☆☆☆☆");
            self.signal = ENSYATEKI_NONE;
            self.action = Action::Idle;
        }
    }
}

impl ActorImpl for EnSyatekiItm {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnSyatekiItm_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::None => return,
            Action::Idle => self.idle(play),
            Action::StartRound => self.start_round(play),
            Action::SpawnTargets => self.spawn_targets(play),
            Action::CheckTargets => self.check_targets(play),
            Action::CleanupGame => self.cleanup_game(play),
            Action::EndGame => self.end_game(play),
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.unk_timer != 0 {
            self.unk_timer -= 1;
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
