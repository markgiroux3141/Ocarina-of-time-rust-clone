//! `Bg_Haka_Gate` (`ovl_Bg_Haka_Gate/z_bg_haka_gate.c`): the Shadow Temple's riddle of the eye of
//! truth, in room 2: `object_haka_objects`.
//!
//! - **0, the bird statue**: pushed by an arm it turns 60° in place, Link with it
//!   (`BgHakaGate_StatueTurn`), again and again until it points at the true skull.
//! - **1, the floor** round it, two leaves: when Link steps off the ring (110 from its middle along the
//!   statue's side, 40 across), the statue pointing at the true skull sets the switch flag; any other
//!   way, turned at all, the leaves fall open for 60 frames (`BgHakaGate_FloorOpen`).
//! - **2, a gate** that goes up 80 on its switch flag (`OnePointCutscene_Attention`).
//! - **3, the skull torches**: one of those before the statue (`|shape.rot.y| < 0x4000`) is the true
//!   one, drawn by lot at init (a third for the first, then two, then sure); the others are only seen
//!   without the Lens (`ACTOR_FLAG_REACT_TO_LENS` while it's on, in a room whose Lens hides). All light
//!   when the flag is set (`gEffFire1DL`, yellow into red).
//!
//! The whole overlay is ported. The three statics (`sSkullOfTruthRotY`, `sPuzzleState`, and the
//! statue's way and Link's distance from it) are the overlay's, back to their start as the statue goes.
//!
//! The original's: the Shadow Temple's room 2: 0x1B00, 0x1B01, 0x1B03 (five), 0x1B02.
//!
//! Params: `type` bits 0 to 7; `switchFlag` bits 8 to 15.
//! Flags: reads switch flag `switchFlag`; the floor sets it.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, scaled_step_to_s, sin_s, step_to_f, step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_ROCK_SLIDE, NA_SE_SY_ERROR, SFX_FLAG};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_hidan::release_player;
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};
use crate::bg_spot06_objects::{NA_SE_EV_METALDOOR_SLIDE, NA_SE_EV_METALDOOR_STOP};
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_GATE` (`actor_table.h`: 0x00F7).
pub const ACTOR_BG_HAKA_GATE: i16 = 0x00F7;

/// `Bg_Haka_Gate_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HAKA_GATE, name: "Bg_Haka_Gate", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `BGHAKAGATE_*`.
pub const STATUE: i16 = 0;
pub const FLOOR: i16 = 1;
pub const GATE: i16 = 2;
pub const SKULL: i16 = 3;

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "the statue to turn"), (1, "the floor round it"), (2, "a gate"), (3, "a skull torch")]), "which piece of the riddle");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "the riddle solved: set by the floor");

/// Bg_Haka_Gate's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set by the floor (type 1) as Link steps off with the statue at the true skull; the gate opens and the skulls light by it")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `displayLists`: the statue, the floor's first leaf, the gate, a skull; and its second leaf.
pub const DLS: [&str; 4] = ["object_haka_objects_DL_012270", "object_haka_objects_DL_010A10", "object_haka_objects_DL_00A860", "object_haka_objects_DL_00F1B0"];
pub const FLOOR_DL_2: &str = "object_haka_objects_DL_010C10";
const COLS: [&str; 3] = ["object_haka_objects_Col_0131C4", "object_haka_objects_Col_010E10", "object_haka_objects_Col_00A938"];

/// `SKULL_OF_TRUTH_FOUND`.
pub const SKULL_OF_TRUTH_FOUND: u8 = 100;
/// `PLAYER_STATE2_4`: pushing or pulling.
const PLAYER_STATE2_4: u32 = 1 << 4;

/// The overlay's statics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statics {
    /// `sSkullOfTruthRotY`: 0x100 until there's one.
    pub skull_of_truth_rot_y: i16,
    pub puzzle_state: u8,
    pub statue_dist_to_player: f32,
    pub statue_rot_y: i16,
}
impl Default for Statics {
    fn default() -> Self {
        Statics { skull_of_truth_rot_y: 0x100, puzzle_state: 1, statue_dist_to_player: 0.0, statue_rot_y: 0 }
    }
}

const BAKE: &str = "Bg_Haka_Gate/flame";
const SEG_SCROLL: u8 = 0x08;
const SEG_COLORS: u8 = 0x0C;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x40, 1, 0, (vScrollTimer * -20) & 0x1FF, 0x20, 0x80)`.
fn scroll(timer: i16) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, ((timer as i32 * -20) & 0x1FF) as u32, 0x20, 0x80)
}

/// The skulls' flame: `gEffFire1DL` (`Gfx_SetupDL_25Xlu`), prim (128, 128, 255, 255, 0, 255), env
/// (255, 0, 0, 0).
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_COLORS, BakeSegment::Commands(vec![(0xFA00_8080, 0xFFFF_00FF), (0xFB00_0000, 0xFF00_0000), (0xDF00_0000, 0)])), (SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
        prelude: vec![SEG_COLORS],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFire1DL".into())]),
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaGate_DoNothing`.
    DoNothing,
    /// `BgHakaGate_StatueInactive`, `_StatueIdle`, `_StatueTurn`.
    StatueInactive,
    StatueIdle,
    StatueTurn,
    /// `BgHakaGate_FloorClosed`, `_FloorOpen`.
    FloorClosed,
    FloorOpen,
    /// `BgHakaGate_GateWait`, `_GateOpen`.
    GateWait,
    GateOpen,
    /// `BgHakaGate_SkullOfTruth`, `_FalseSkull`.
    SkullOfTruth,
    FalseSkull,
}

pub struct BgHakaGate {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params` past the init.
    pub ty: i16,
    pub switch_flag: i32,
    /// `actionVar1`: `vTimer`; the statue's `vTurnDirection`.
    pub timer: i16,
    /// `actionVar2`: the statue's `vTurnRateDeg10`; the floor's `vOpenAngle`.
    pub rate_or_open: i16,
    /// `actionVar3`: the statue's `vTurnAngleDeg10`; a skull's `vFlameScale`.
    pub angle_or_flame: i16,
    /// `actionVar4`: the statue's `vRotYDeg10`; a skull's `vIsSkullOfTruth`.
    pub rot_or_truth: i16,
    /// `actionVar5`: the statue's `vInitTurnAngle`; a skull's `vScrollTimer`.
    pub init_or_scroll: i16,
}

/// `DEG_TO_BINANG`.
fn deg_to_binang(degrees: f32) -> i16 {
    (degrees * (32768.0 / 180.0)) as i32 as i16
}

impl BgHakaGate {
    fn statics(play: &mut PlayState) -> &mut Statics {
        play.overlay_static::<Statics>(ACTOR_BG_HAKA_GATE)
    }

    /// `BgHakaGate_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let ty = TYPE.get(actor.params);
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let set = play.flags.get_switch(switch_flag);
        let mut this = BgHakaGate { actor, bg: BG_ACTOR_MAX, action: Action::DoNothing, ty, switch_flag, timer: 0, rate_or_open: 0, angle_or_flame: 0, rot_or_truth: 0, init_or_scroll: 0 };
        if ty == SKULL {
            let yaw = this.actor.shape_rot.y;
            this.action = Action::FalseSkull;
            if Self::statics(play).skull_of_truth_rot_y == 0x100 && (yaw as i32).abs() < 0x4000 {
                let lot = play.rand.zero_one() * 3.0;
                let s = Self::statics(play);
                if lot < s.puzzle_state as f32 {
                    s.skull_of_truth_rot_y = yaw.wrapping_add(i16::MIN);
                    this.rot_or_truth = 1;
                    this.action = if set { Action::DoNothing } else { Action::SkullOfTruth };
                } else {
                    s.puzzle_state += 1;
                }
            }
            this.init_or_scroll = (play.rand.zero_one() * 20.0) as i16;
            this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            if set {
                this.angle_or_flame = 350;
            }
        } else {
            let col = match ty {
                STATUE => {
                    Self::statics(play).statue_dist_to_player = 0.0;
                    this.action = if set { Action::StatueInactive } else { Action::StatueIdle };
                    COLS[0]
                }
                FLOOR => {
                    this.action = if set { Action::DoNothing } else { Action::FloorClosed };
                    COLS[1]
                }
                _ => {
                    if set {
                        this.actor.world_pos.y += 80.0;
                    } else {
                        this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                        this.actor.set_focus(30.0);
                        this.action = Action::GateWait;
                    }
                    COLS[2]
                }
            };
            this.bg = set_bg_actor(play, &this.actor, OBJECT, col, 0);
        }
        Box::new(this)
    }

    /// Link let go of, the push taken back.
    fn take_push_back(&self, play: &mut PlayState) {
        release_player(play);
        play.col.dyna.set_unk_150(self.bg, 0.0);
    }

    /// `BgHakaGate_StatueIdle`.
    fn statue_idle(&mut self, play: &mut PlayState) {
        let push = play.col.dyna.unk_150(self.bg);
        if push != 0.0 {
            if self.timer == 0 {
                self.init_or_scroll = self.actor.shape_rot.y.wrapping_sub(self.actor.yaw_towards_player);
                Self::statics(play).statue_dist_to_player = self.actor.xz_dist_to_player;
                let force = if push >= 0.0 { 1 } else { -1 };
                let link_yaw = play.player.and_then(|h| play.actors.actor(h)).map_or(0, |a| a.shape_rot.y);
                let direction = if self.actor.yaw_towards_player.wrapping_sub(link_yaw) > 0 { -1 } else { 1 };
                self.timer = direction * force;
                self.action = Action::StatueTurn;
            } else {
                self.take_push_back(play);
                self.timer -= 1;
            }
        } else if Self::statics(play).puzzle_state == SKULL_OF_TRUTH_FOUND {
            self.action = Action::StatueInactive;
        } else {
            self.timer = 0;
        }
    }

    /// `BgHakaGate_StatueTurn`: 600 tenths of a degree, up to 5 of them a frame.
    fn statue_turn(&mut self, play: &mut PlayState) {
        self.rate_or_open = (self.rate_or_open + 1).min(5);
        let finished = step_to_s(&mut self.angle_or_flame, 600, self.rate_or_open);
        let turn = self.angle_or_flame.wrapping_mul(self.timer);
        self.actor.shape_rot.y = deg_to_binang((self.rot_or_truth as i32 + turn as i32) as f32 * 0.1);
        let yaw = self.actor.shape_rot.y;
        let dist = Self::statics(play).statue_dist_to_player;
        let pushing = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.state_flags2() & PLAYER_STATE2_4 != 0);
        if pushing && dist > 0.0 {
            let a = yaw.wrapping_sub(self.init_or_scroll);
            if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                p.world_pos.x = self.actor.home_pos.x + (sin_s(a) * dist);
                p.world_pos.z = self.actor.home_pos.z + (cos_s(a) * dist);
            }
        } else {
            Self::statics(play).statue_dist_to_player = 0.0;
        }
        Self::statics(play).statue_rot_y = yaw;
        if finished {
            self.rot_or_truth = ((self.rot_or_truth as i32 + turn as i32) % 3600) as i16;
            self.rate_or_open = 0;
            self.angle_or_flame = 0;
            self.timer = 5;
            self.action = Action::StatueIdle;
            self.take_push_back(play);
        }
        self.actor.play_sfx_flagged(NA_SE_EV_ROCK_SLIDE - SFX_FLAG);
    }

    /// `BgHakaGate_FloorClosed`.
    fn floor_closed(&mut self, play: &mut PlayState) {
        let s = *Self::statics(play);
        if s.statue_dist_to_player <= 1.0 || s.statue_rot_y == 0 {
            return;
        }
        let (sin, cos) = (sin_s(s.statue_rot_y), cos_s(s.statue_rot_y));
        let d = player_pos(play) - self.actor.world_pos;
        let radial_dist = d.x * cos - d.z * sin;
        let ang_dist = d.x * sin + d.z * cos;
        if radial_dist > 110.0 || ang_dist.abs() > 40.0 {
            let yaw_diff = s.skull_of_truth_rot_y.wrapping_sub(s.statue_rot_y) as i32;
            Self::statics(play).statue_dist_to_player = 0.0;
            if yaw_diff.abs() < 0x80 {
                play.flags.set_switch(self.switch_flag);
                Self::statics(play).puzzle_state = SKULL_OF_TRUTH_FOUND;
                self.action = Action::DoNothing;
            } else {
                play.audio.play_sfx_centered(NA_SE_SY_ERROR);
                audio_play_actor_sfx2(play, NA_SE_EV_GROUND_GATE_OPEN);
                play.col.dyna.set_collision_disabled(self.bg, true);
                self.timer = 60;
                self.action = Action::FloorOpen;
            }
        }
    }

    /// `BgHakaGate_FloorOpen`.
    fn floor_open(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            if scaled_step_to_s(&mut self.rate_or_open, 0, 0x800) {
                play.col.dyna.set_collision_disabled(self.bg, false);
                self.action = Action::FloorClosed;
            }
        } else {
            scaled_step_to_s(&mut self.rate_or_open, 0x3000, 0x800);
        }
    }

    /// A skull's `vFlameScale`.
    pub fn flame_scale(&self) -> i16 {
        self.angle_or_flame
    }
}

impl ActorImpl for BgHakaGate {
    actor_base!();

    /// `BgHakaGate_Destroy`: the statue's resets the riddle.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        if self.ty == STATUE {
            let s = Self::statics(play);
            s.skull_of_truth_rot_y = 0x100;
            s.puzzle_state = 1;
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgHakaGate_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::DoNothing => {}
            Action::StatueInactive => {
                if play.col.dyna.unk_150(self.bg) != 0.0 {
                    self.take_push_back(play);
                }
            }
            Action::StatueIdle => self.statue_idle(play),
            Action::StatueTurn => self.statue_turn(play),
            Action::FloorClosed => self.floor_closed(play),
            Action::FloorOpen => self.floor_open(play),
            Action::GateWait => {
                if play.flags.get_switch(self.switch_flag) {
                    if let Some(h) = play.cur_actor {
                        play.onepoint_attention(play.cam_actor_of(h, &self.actor));
                    }
                    self.action = Action::GateOpen;
                }
            }
            Action::GateOpen => {
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y + 80.0, 1.0) {
                    audio_play_actor_sfx2(play, NA_SE_EV_METALDOOR_STOP);
                    self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                    self.action = Action::DoNothing;
                } else {
                    self.actor.play_sfx_flagged(NA_SE_EV_METALDOOR_SLIDE - SFX_FLAG);
                }
            }
            Action::SkullOfTruth => {
                if play.flags.get_switch(self.switch_flag) && step_to_s(&mut self.angle_or_flame, 350, 20) {
                    self.action = Action::DoNothing;
                }
            }
            Action::FalseSkull => {
                if play.flags.get_switch(self.switch_flag) {
                    step_to_s(&mut self.angle_or_flame, 350, 20);
                }
                if play.actors.lens_active {
                    self.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
                } else {
                    self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
                }
            }
        }
        if self.ty == SKULL {
            self.init_or_scroll = self.init_or_scroll.wrapping_add(1);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if self.ty == FLOOR {
            rs.angles = vec![self.rate_or_open];
        }
        rs
    }

    /// `BgHakaGate_Draw`, `BgHakaGate_DrawFlame`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 {
            draw_xlu(out, OBJECT, DLS[3], rs);
        } else if self.ty == FLOOR {
            let open = binang_to_rad(rs.angles.first().copied().unwrap_or(0));
            let model = actor_draw_matrix(rs);
            // Each leaf turned about its outer edge.
            for (dl, z, angle) in [(DLS[1], -2000.0, open), (FLOOR_DL_2, 2000.0, -open)] {
                let m = model * Mat4::from_translation(Vec3::Z * z) * Mat4::from_rotation_x(angle) * Mat4::from_translation(Vec3::Z * -z);
                out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), m));
            }
        } else {
            draw_opa(out, OBJECT, DLS[self.ty.clamp(0, 3) as usize], rs);
        }
        if self.ty == SKULL && self.flame_scale() > 0 {
            let m = Mat4::from_translation(rs.pos + Vec3::Y * 15.0)
                * Mat4::from_rotation_y(binang_to_rad(play.cam_dir_yaw()))
                * Mat4::from_scale(Vec3::splat(self.flame_scale() as f32 * 0.00001));
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &scroll(self.init_or_scroll));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }
}
