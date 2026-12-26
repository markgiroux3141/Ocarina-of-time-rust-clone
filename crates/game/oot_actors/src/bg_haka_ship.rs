//! `Bg_Haka_Ship` (`ovl_Bg_Haka_Ship/z_bg_haka_ship.c`): the Shadow Temple's ferry, of
//! `object_haka_objects`.
//!
//! - **0, the ship** (`object_haka_objects_Col_00E408`, `DL_00D330`, two bells `DL_005A70`):
//!   its switch flag set (Zelda's Lullaby on it, `En_Okarina_Tag`), one-point 3390 shows it, its bells
//!   swinging (`NA_SE_EV_SHIP_BELL`) 130 frames, then it goes, bobbing 50, at up to 4 (the speed's)
//!   a frame, 7,650 down its river. There it stops (message 0x5071: it's going to sink), shakes and
//!   falls, voiding Link out if he's on it 500 down; 2,000 down it's gone.
//! - **Else, its paddle wheel** (`Col_00ED7C`, `DL_00E910`), spawned by the ship and kept 10 ahead
//!   of its middle and 82 up; the ship rolls it as it goes.
//!
//! The whole overlay is ported.
//!
//! The original's: the Shadow Temple's room 21, 0x3800.
//!
//! Params: `type` bits 0 to 7; `switchFlag` bits 8 to 15 (type 0).
//! Flags: type 0 reads switch flag `switchFlag`.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{binang_to_rad, scaled_step_to_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{SFX_FLAG, SfxPos};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::player_on_top;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_mori_rakkatenjo::NA_SE_EV_BLOCKSINK;
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_SHIP` (`actor_table.h`: 0x00B0).
pub const ACTOR_BG_HAKA_SHIP: i16 = 0x00B0;
pub const ONEPOINT_SHIP: i16 = 3390;
/// The ship's sinking.
pub const TEXT_SINKING: u16 = 0x5071;

/// `Bg_Haka_Ship_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_HAKA_SHIP,
    name: "Bg_Haka_Ship",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "the ship"), (1, "its paddle wheel (spawned by it)")]), "0 the ship, else its paddle wheel");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "sends it off").when("type", &[0]);

/// Bg_Haka_Ship's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("type 0: the ship leaves")],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(TEXT_SINKING).cond("the ship at the end of its trip").note("the ship's sinking: get off it")],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaShip_ChildUpdatePosition`.
    ChildUpdatePosition,
    /// `BgHakaShip_WaitForSong`.
    WaitForSong,
    /// `BgHakaShip_CutsceneStationary`.
    CutsceneStationary,
    /// `BgHakaShip_Move`.
    Move,
    /// `BgHakaShip_SetupCrash`.
    SetupCrash,
    /// `BgHakaShip_CrashShake`.
    CrashShake,
    /// `BgHakaShip_CrashFall`.
    CrashFall,
}

pub struct BgHakaShip {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params` past the init: the paddle wheel.
    pub is_child: bool,
    pub switch_flag: i32,
    pub counter: i16,
    /// `yOffset`: the bells' swing.
    pub y_offset: i16,
    pub bell_sfx_pos: Vec3,
}

impl BgHakaShip {
    /// `BgHakaShip_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let is_child = TYPE.get(actor.params) != 0;
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let (col, action) = if is_child { ("object_haka_objects_Col_00ED7C", Action::ChildUpdatePosition) } else { ("object_haka_objects_Col_00E408", Action::WaitForSong) };
        let bg = set_bg_actor(play, &actor, OBJECT, col, DYNA_TRANSFORM_POS);
        actor.world_rot.y = actor.shape_rot.y.wrapping_sub(0x4000);
        if !is_child {
            let pos = actor.world_pos + CHILD_OFFSET;
            if play.actor_spawn_as_child(&mut actor, ACTOR_BG_HAKA_SHIP, pos, [0; 3], 1).is_err() {
                actor.kill();
            }
        }
        Box::new(BgHakaShip { actor, bg, action, is_child, switch_flag, counter: 8, y_offset: 0, bell_sfx_pos: Vec3::ZERO })
    }

    /// `DECR(counter)`.
    fn decr(&mut self) -> i16 {
        if self.counter != 0 {
            self.counter -= 1;
        }
        self.counter
    }

    /// `sinf(counter * (M_PI / 25))`.
    fn wave(&self) -> f32 {
        (self.counter as f32 * (std::f32::consts::PI / 25.0)).sin()
    }

    /// `BgHakaShip_Move`.
    fn go(&mut self, play: &mut PlayState) {
        if self.decr() == 0 {
            self.counter = 50;
        }
        self.actor.world_pos.y = (self.wave() * 50.0) + self.actor.home_pos.y;
        let distance_from_home = self.actor.home_pos.x - self.actor.world_pos.x;
        if distance_from_home > 7650.0 {
            self.actor.world_pos.x = self.actor.home_pos.x - 7650.0;
            self.actor.speed_xz = 0.0;
        }
        if distance_from_home > 7600.0 && !play.play_in_cs_mode() {
            self.counter = 40;
            self.actor.speed_xz = 0.0;
            play.start_textbox(TEXT_SINKING, None);
            self.action = Action::SetupCrash;
        } else {
            step_to_f(&mut self.actor.speed_xz, 4.0, 0.2);
        }
        let speed = self.actor.speed_xz;
        match self.actor.child.and_then(|h| play.actors.actor_mut(h)).filter(|a| !a.killed) {
            Some(child) => child.shape_rot.z = (child.shape_rot.z as f32 + (655.0 / 13.0) * speed) as i32 as i16,
            None => self.actor.child = None,
        }
        self.y_offset = (self.wave() * 6144.0) as i16;
    }

    /// `BgHakaShip_CrashFall`.
    fn crash_fall(&mut self, play: &mut PlayState) {
        let fallen = self.actor.home_pos.y - self.actor.world_pos.y;
        if fallen > 2000.0 {
            self.actor.kill();
            if let Some(child) = self.actor.child.and_then(|h| play.actors.actor_mut(h)) {
                child.kill();
            }
        } else {
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCKSINK - SFX_FLAG);
            if fallen > 500.0 && player_on_top(play, self.bg) {
                play.trigger_void_out();
            }
        }
    }
}

/// The paddle wheel from the ship.
const CHILD_OFFSET: Vec3 = Vec3::new(-10.0, 82.0, 0.0);

impl ActorImpl for BgHakaShip {
    actor_base!();

    /// `BgHakaShip_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        if let Some(h) = play.cur_actor {
            play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, 0));
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgHakaShip_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::ChildUpdatePosition => match self.actor.parent.and_then(|h| play.actors.actor(h)).filter(|a| !a.killed) {
                Some(p) => self.actor.world_pos = p.world_pos + CHILD_OFFSET,
                None => self.actor.parent = None,
            },
            Action::WaitForSong => {
                if play.flags.get_switch(self.switch_flag) && self.decr() == 0 {
                    self.counter = 130;
                    self.action = Action::CutsceneStationary;
                    let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
                    play.onepoint_cutscene_init(ONEPOINT_SHIP, 999, me, CAM_ID_MAIN);
                }
            }
            Action::CutsceneStationary => {
                let left = self.decr();
                self.y_offset = (self.wave() * 6144.0) as i16;
                if left == 0 {
                    self.counter = 50;
                    self.action = Action::Move;
                }
            }
            Action::Move => self.go(play),
            Action::SetupCrash => {
                if self.decr() == 0 {
                    self.counter = 40;
                    self.action = Action::CrashShake;
                }
                scaled_step_to_s(&mut self.y_offset, 0, 128);
            }
            Action::CrashShake => {
                let left = self.decr();
                self.actor.world_pos.y = (left % 4 * 3 - 6) as f32 + self.actor.home_pos.y;
                if left == 0 {
                    self.actor.gravity = -1.0;
                    self.action = Action::CrashFall;
                }
                self.actor.play_sfx_flagged(NA_SE_EV_BLOCKSINK - SFX_FLAG);
            }
            Action::CrashFall => self.crash_fall(play),
        }
        if !self.is_child {
            self.actor.move_forward();
        }
    }

    /// `BgHakaShip_Draw`'s bell.
    fn draw_sfx(&mut self, play: &mut PlayState) {
        if matches!(self.action, Action::CutsceneStationary | Action::Move)
            && let Some(h) = play.cur_actor
        {
            self.bell_sfx_pos = oot_game::target::project_pos(play.view_proj, self.actor.world_pos + Vec3::new(-367.0, 62.0, 0.0)).0;
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), NA_SE_EV_SHIP_BELL - SFX_FLAG);
        }
    }
    fn sfx_pos(&self, _i: u8) -> Vec3 {
        self.bell_sfx_pos
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.angles = vec![self.y_offset];
        rs
    }

    /// `BgHakaShip_Draw`: the bells swing opposite ways.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut dl = |name: &str, m: Mat4| out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, name)), m));
        let model = actor_draw_matrix(rs);
        if self.is_child {
            dl("object_haka_objects_DL_00E910", model);
            return;
        }
        dl("object_haka_objects_DL_00D330", model);
        let turn = binang_to_rad(rs.angles.first().copied().unwrap_or(0));
        let bell = model * Mat4::from_translation(Vec3::new(-3670.0, 620.0, 1150.0)) * Mat4::from_rotation_z(turn);
        dl("object_haka_objects_DL_005A70", bell);
        dl("object_haka_objects_DL_005A70", bell * Mat4::from_translation(Vec3::Z * -2300.0) * Mat4::from_rotation_z(-(2.0 * turn)));
    }
}
