//! `Bg_Hidan_Fwbig` (`ovl_Bg_Hidan_Fwbig/z_bg_hidan_fwbig.c`): the Fire Temple's big walls of flame:
//! one a switch puts out for a while, and the one that chases Link round the lava room.
//!
//! - **`direction` 0**: it burns until its switch flag is set; then one-point cutscene 3340 and 35
//!   frames, it sinks (10 a frame, by its height 240), stays down 150 (with the timer's tick), rises,
//!   clears the flag and waits again.
//! - **Else, the chaser** (scale 0.15, 360 high): gone at init unless Link comes in at z beyond 300
//!   or -300 (which sets the way it goes, `direction` -1 or 1). Under the floor, on a circle of 885.4
//!   round (1560, 0), until Link is past x 1150 (one-point 3290); then it rises and goes round after him
//!   (0x20 a frame) until 0x6390 on, or until it catches him: it sinks and comes up again (0x1800
//!   further back when it hit him, at its start when it went all the way). Its room left, it sinks for
//!   good.
//!
//! While it's within 200 of the top its cylinder (30 across; 130 or 230 high) follows Link along it
//! (within 360 or 500 of its middle), 25 to the far side of him: 4 of fire damage, pushing, a hit
//! knocking him back; `NA_SE_EV_BURNING` (in a cutscene layer `NA_SE_EV_FLAME_OF_FIRE`, for the one at x
//! -513: Kakariko's fire).
//!
//! The whole overlay is ported.
//!
//! The original's: the Fire Temple: room 10's at (-2302, 2840, -515) (its switch, 0x39), room 16's
//! chaser.
//!
//! Params: `switchFlag` bits 0 to 7 (`direction` 0: puts it out); `chaser` bits 8 to 15 (0: the
//! switch's; else the chaser).
//! Flags: reads and clears switch flag `switchFlag`.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BURNING, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_hidan::{OBJECT, flame_element};
use crate::bg_mori::{actor_base, player_pos};

/// `ACTOR_BG_HIDAN_FWBIG` (`actor_table.h`: 0x008D).
pub const ACTOR_BG_HIDAN_FWBIG: i16 = 0x008D;
/// `NA_SE_EV_FLAME_OF_FIRE` (`environmentbank_table.h`: 0x28BB).
pub const NA_SE_EV_FLAME_OF_FIRE: u16 = 0x28BB;
pub const ONEPOINT_SWITCH: i16 = 3340;
pub const ONEPOINT_CHASER: i16 = 3290;

/// `Bg_Hidan_Fwbig_Profile`: `ACTORCAT_PROP`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HIDAN_FWBIG, name: "Bg_Hidan_Fwbig", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 8, Kind::SwitchFlag, "puts it out for 150 frames (not the chaser)");
pub const CHASER: Field = Field::params("chaser", 8, 8, Kind::Named(&[(0, "a switch puts it out"), (1, "it chases Link round the lava room")]), "which kind");

/// Bg_Hidan_Fwbig's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, CHASER],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().clears().note("set: out for 150 frames; cleared once it's back")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: flame_element(0xFFCF_FFFF, OCELEM_ON),
    dim: Cylinder16 { radius: 30, height: 130, y_shift: 0, pos: [0, 0, 0] },
};

/// `HidanFwbigMoveState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveState {
    Move,
    Reset,
    Kill,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForSwitch,
    WaitForCs,
    Rise,
    Lower,
    WaitForTimer,
    WaitForPlayer,
    Move,
}

pub struct BgHidanFwbig {
    /// `actor.params` is the switch flag.
    pub actor: Actor,
    pub action: Action,
    pub direction: i8,
    pub move_state: MoveState,
    pub timer: i16,
    pub collider: ColliderCylinder,
    gameplay_frames: u32,
}

const BAKE: &str = "Bg_Hidan_Fwbig/wall";
const SEG_COLOR: u8 = 0x0E;
const SEG_TEX: u8 = 0x08;

/// `Gfx_TwoTexScroll(G_TX_RENDERTILE, frames % 0x80, 0, 0x20, 0x40, 1, 0, (u8)(frames * -15), 0x20,
/// 0x40)`.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, frames % 0x80, 0, 0x20, 0x40, 1, 0, frames.wrapping_mul(-15i32 as u32) as u8 as u32, 0x20, 0x40)
}

/// `BgHidanFwbig_Draw`'s mesh: `gFireTempleBigFireWallDL` after `Gfx_SetupDL_25Xlu`, `gEffUnknown4Tex`
/// and `gEffUnknown5Tex` on segments 9 and 0xA, its colours and its scroll dynamic.
pub fn bakes() -> Vec<MeshBake> {
    let keep = |symbol: &str| BakeSegment::Texture { file: "gameplay_keep".into(), symbol: symbol.into() };
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![
            (SEG_COLOR, BakeSegment::Dynamic(vec![(0xFA00_8080, 0xFFDC_00FF), (0xFB00_0000, 0xFF00_0000), (0xDF00_0000, 0)])),
            (SEG_TEX, BakeSegment::Dynamic(scroll(0))),
            (0x09, keep("gEffUnknown4Tex")),
            (0x0A, keep("gEffUnknown5Tex")),
        ],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gFireTempleBigFireWallDL".into())]),
    }]
}

impl BgHidanFwbig {
    /// `BgHidanFwbig_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1000.0;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        let direction = CHASER.get(actor.params) as i8;
        actor.params &= 0xFF; // schema: the C's write: the params are the switch flag from here
        let mut this = BgHidanFwbig { actor, action: Action::WaitForSwitch, direction, move_state: MoveState::Move, timer: 0, collider: ColliderCylinder::new(&CYLINDER_INIT), gameplay_frames: play.gameplay_frames };
        if direction == 0 {
            this.actor.scale = Vec3::splat(0.1);
            return Box::new(this);
        }
        this.actor.home_pos.x = 1560.0;
        this.actor.home_pos.z = 0.0;
        let player_z = player_pos(play).z;
        if player_z > 300.0 {
            this.direction = -1;
            this.actor.home_rot.y = -0x4E38;
        } else if player_z < -300.0 {
            this.direction = 1;
            this.actor.home_rot.y = -0x31C8;
        } else {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.shape_rot.y = this.actor.home_rot.y;
        this.update_position();
        this.actor.scale = Vec3::splat(0.15);
        this.collider.dim.height = 230;
        this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        this.action = Action::WaitForPlayer;
        this.actor.world_pos.y = this.lowered_y();
        Box::new(this)
    }

    /// `BgHidanFwbig_UpdatePosition`: on its circle, a quarter turn from its facing.
    fn update_position(&mut self) {
        let start_angle = self.actor.shape_rot.y.wrapping_add((self.direction as i32 * -0x4000) as i16);
        self.actor.world_pos.x = (sin_s(start_angle) * 885.4) + self.actor.home_pos.x;
        self.actor.world_pos.z = (cos_s(start_angle) * 885.4) + self.actor.home_pos.z;
    }

    /// Down: its height (2400 model units) under its home.
    fn lowered_y(&self) -> f32 {
        self.actor.home_pos.y - (2400.0 * self.actor.scale.y)
    }

    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.get(self.actor.params) as i32
    }

    /// `OnePointCutscene_Init(play, cs_id, -99, &this->actor, CAM_ID_MAIN)`.
    fn onepoint(&self, play: &mut PlayState, cs_id: i16) {
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(cs_id, -99, me, CAM_ID_MAIN);
    }

    /// `BgHidanFwbig_Lower`.
    fn lower(&mut self) {
        let y = self.lowered_y();
        if !step_to_f(&mut self.actor.world_pos.y, y, 10.0) {
            return;
        }
        if self.direction == 0 {
            self.action = Action::WaitForTimer;
            self.timer = 150;
        } else if self.move_state == MoveState::Kill {
            self.actor.kill();
        } else {
            if self.move_state == MoveState::Move {
                self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_sub((self.direction as i32 * 0x1800) as i16);
            } else {
                self.move_state = MoveState::Move;
                self.actor.shape_rot.y = self.actor.home_rot.y;
            }
            self.update_position();
            self.action = Action::Rise;
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            // BgHidanFwbig_WaitForSwitch.
            Action::WaitForSwitch => {
                if play.flags.get_switch(self.switch_flag()) {
                    self.action = Action::WaitForCs;
                    self.onepoint(play, ONEPOINT_SWITCH);
                    self.timer = 35;
                }
            }
            // BgHidanFwbig_WaitForCs.
            Action::WaitForCs => {
                let t = self.timer;
                self.timer -= 1;
                if t == 0 {
                    self.action = Action::Lower;
                }
            }
            // BgHidanFwbig_Rise.
            Action::Rise => {
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 10.0) {
                    if self.direction == 0 {
                        let flag = self.switch_flag();
                        play.flags.unset_switch(flag);
                        self.action = Action::WaitForSwitch;
                    } else {
                        self.action = Action::Move;
                    }
                }
            }
            Action::Lower => self.lower(),
            // BgHidanFwbig_WaitForTimer.
            Action::WaitForTimer => {
                if self.timer != 0 {
                    self.timer -= 1;
                }
                if self.timer == 0 {
                    self.action = Action::Rise;
                }
                self.actor.play_sfx_flagged_timer(self.timer as i32);
            }
            // BgHidanFwbig_WaitForPlayer.
            Action::WaitForPlayer => {
                if player_pos(play).x < 1150.0 {
                    self.action = Action::Rise;
                    self.onepoint(play, ONEPOINT_CHASER);
                }
            }
            // BgHidanFwbig_Move.
            Action::Move => {
                if !play.player_in_cs_mode() {
                    let target = self.actor.home_rot.y.wrapping_add((self.direction as i32 * 0x6390) as i16);
                    if scaled_step_to_s(&mut self.actor.shape_rot.y, target, 0x20) {
                        self.move_state = MoveState::Reset;
                        self.action = Action::Lower;
                    } else {
                        self.update_position();
                    }
                }
            }
        }
    }

    /// `BgHidanFwbig_MoveCollider`: beside Link, on the far side of the wall; the way it knocks him in
    /// `world.rot.y`.
    fn move_collider(&mut self, play: &PlayState) {
        let mut rel = self.actor.world_to_actor_coords(player_pos(play));
        rel.z = if rel.z >= 0.0 { 1.0 } else { -1.0 } * 25.0 * -1.0;
        let half = if self.direction == 0 { 360.0 } else { 500.0 };
        rel.x = rel.x.clamp(-half, half);
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let w = self.actor.world_pos;
        self.collider.dim.pos = [(w.x + (rel.x * cs) + (rel.z * sn)) as i16, w.y as i16, (w.z - (rel.x * sn) + (rel.z * cs)) as i16];
        self.actor.world_rot.y = if rel.z < 0.0 { self.actor.shape_rot.y } else { self.actor.shape_rot.y.wrapping_add(i16::MIN) };
    }
}

impl ActorImpl for BgHidanFwbig {
    actor_base!();

    /// `BgHidanFwbig_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.gameplay_frames = play.gameplay_frames;
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            actor_set_player_knockback_large_no_damage(play, 5.0, self.actor.world_rot.y, 1.0);
            if self.direction != 0 {
                self.action = Action::Lower;
            }
        }
        if self.direction != 0 && play.room_ctx.prev.num == self.actor.room {
            self.move_state = MoveState::Kill;
            self.action = Action::Lower;
        }
        self.run_action(play);
        if (self.actor.home_pos.y - 200.0) < self.actor.world_pos.y {
            if !play.is_cutscene_layer() {
                self.actor.play_sfx_flagged(NA_SE_EV_BURNING - SFX_FLAG);
            } else if self.actor.world_pos.x as i16 == -513 {
                self.actor.play_sfx_flagged(NA_SE_EV_FLAME_OF_FIRE - SFX_FLAG);
            }
            self.move_collider(play);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        let height = self.actor.scale.y * 2400.0;
        rs.values = vec![((height - (self.actor.home_pos.y - self.actor.world_pos.y)) * 255.0) / height];
        rs.switches = vec![self.gameplay_frames];
        rs
    }

    /// `BgHidanFwbig_Draw`: prim (255, 220, 0) as opaque as it's risen, env (255, 0, 0, 0).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let ([alpha], [frames]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        let mut sv = SegmentValues::default();
        sv.read(SEG_TEX, &scroll(*frames));
        sv.prim[SEG_COLOR as usize] = Some([255, 220, 0, *alpha as i32 as u8]);
        sv.env[SEG_COLOR as usize] = Some([255, 0, 0, 0]);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
