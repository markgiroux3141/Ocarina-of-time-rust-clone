//! `Bg_Bowl_Wall` (`ovl_Bg_Bowl_Wall/z_bg_bowl_wall.c`): the Bombchu Bowling Alley's two walls in the
//! way (`object_bowl`), DynaPoly actors that a hit on their target brings down.
//!
//! - **0, the first wall** (`gBowlingFirstWallDL`): its target at its top, (0, 210, -20) from it. Hit,
//!   it falls over backwards (`shape.rot.x` to -0x3E80).
//! - **1, the second** (`gBowlingSecondWallDL`): each time it's up it stands upright, or on its left
//!   or right side (`Rand_ZeroFloat(2.99)`, `sWallRots`), its target 170 out along that side. Hit, it
//!   sinks 450.
//!
//! Down, it bursts (`BgBowlWall_Explode`: 15 clouds of smoke and debris, the camera shaken), and 20
//! frames later it's 450 below its place and the shopkeeper knows (`EnBomBowlMan.wallsState`,
//! `EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED`); when she stands it again (a new game) it rises back
//! and takes a new target (`En_Wall_Tubo`, its child).
//!
//! The whole overlay is ported.
//!
//! **@bug (game)**: without an `En_Bom_Bowl_Man` a wall that's hit crashes the C (`bowlingGirl`
//! NULL). Here it stays down.
//!
//! Params: `params` whole (`BgBowlWallType`: 0 the first wall, else the second; also its place in
//! `wallsState`).
//! Flags: none.

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, smooth_step_to_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::NA_SE_IT_BOMB_EXPLOSION;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::quake::QUAKE_TYPE_1;
use oot_game::scene_table::gfx_tex_scroll;

use crate::en_bom_bowl_man::{EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED, EnBomBowlMan, find_bowling_girl};
use crate::en_wall_tubo::{ACTOR_EN_WALL_TUBO, EnWallTubo};

/// `ACTOR_BG_BOWL_WALL` (`actor_table.h`: 0x01BD).
pub const ACTOR_BG_BOWL_WALL: i16 = 0x01BD;
/// `OBJECT_BOWL`.
pub const OBJECT: &str = "object_bowl";

/// `Bg_Bowl_Wall_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_BOWL_WALL, name: "Bg_Bowl_Wall", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `BgBowlWallType`.
pub const BG_BOWL_WALL_TYPE_FIRST_WALL: i16 = 0;
pub const BG_BOWL_WALL_TYPE_SECOND_WALL: i16 = 1;

/// The whole params: which wall.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "BG_BOWL_WALL_TYPE_FIRST_WALL: falls over backwards"), (1, "BG_BOWL_WALL_TYPE_SECOND_WALL: turned at random, sinks")]), "which wall");

/// Bg_Bowl_Wall's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sWallTargetPositions` and `sWallRots`: the first wall's, then the second's upright, target on the
/// left and target on the right.
pub const S_WALL_TARGET_POSITIONS: [Vec3; 4] = [Vec3::new(0.0, 210.0, -20.0), Vec3::new(0.0, 170.0, -20.0), Vec3::new(-170.0, 0.0, -20.0), Vec3::new(170.0, 0.0, -20.0)];
pub const S_WALL_ROTS: [i16; 4] = [0, 0, 0x3FFF, -0x3FFF];

/// The walls' meshes (`gBowlingFirstWallDL`, `gBowlingSecondWallDL`), segment 8 scrolling.
const BAKES: [(&str, &str); 2] = [("Bg_Bowl_Wall/first", "gBowlingFirstWallDL"), ("Bg_Bowl_Wall/second", "gBowlingSecondWallDL")];

/// `Gfx_TexScroll(gfxCtx, 0, play->state.frames * -2, 16, 16)`.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_tex_scroll(0, frames.wrapping_mul(2).wrapping_neg(), 16, 16)
}

/// The meshes `BgBowlWall_Draw` draws.
pub fn bakes() -> Vec<MeshBake> {
    BAKES
        .iter()
        .map(|(name, dl)| MeshBake {
            name: (*name).into(),
            object: OBJECT.into(),
            segments: vec![(0x08, BakeSegment::Dynamic(scroll(0)))],
            prelude: Vec::new(),
            body: BakeBody::DLists(vec![(OBJECT.into(), (*dl).into())]),
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    InitImpl,
    WaitTargetHit,
    Explode,
    Disappear,
    WaitReappear,
}

pub struct BgBowlWall {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub home_pos: Vec3,
    pub eff_center_pos: Vec3,
    /// `targetHit`: its target's to set.
    pub target_hit: bool,
    pub timer: i16,
    pub bowling_girl: Option<ActorHandle>,
}

fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

impl BgBowlWall {
    /// `BgBowlWall_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let home_pos = actor.world_pos;
        let mut this = BgBowlWall { actor, bg: BG_ACTOR_MAX, action: Action::InitImpl, home_pos, eff_center_pos: Vec3::ZERO, target_hit: false, timer: 0, bowling_girl: None };
        let col = if this.is_first() { "gBowlingFirstWallCol" } else { "gBowlingSecondWallCol" };
        this.actor.scale = Vec3::ONE;
        if let Some(h) = crate::obj_kibako2::load_collision(play, OBJECT, col) {
            this.bg = play.col.dyna.set_bg_actor(h, source(&this.actor), 0);
        }
        Box::new(this)
    }

    fn is_first(&self) -> bool {
        TYPE.get(self.actor.params) as i16 == BG_BOWL_WALL_TYPE_FIRST_WALL
    }

    /// `this->bowlingGirl->wallsState[this->dyna.actor.params]`.
    fn walls_state<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut i16> {
        let i = TYPE.get(self.actor.params) as usize;
        play.actors.downcast_mut::<EnBomBowlMan>(self.bowling_girl?)?.walls_state.get_mut(i)
    }

    /// `BgBowlWall_InitImpl`: the second wall's turn drawn, the target.
    fn init_impl(&mut self, play: &mut PlayState) {
        let mut type_ = TYPE.get(self.actor.params) as i16;
        if type_ != BG_BOWL_WALL_TYPE_FIRST_WALL {
            type_ += play.rand.zero_float(2.99) as i16;
            let rot = S_WALL_ROTS.get(type_ as usize).copied().unwrap_or(0);
            self.actor.world_rot.z = rot;
            self.actor.shape_rot.z = rot;
        }
        self.eff_center_pos = S_WALL_TARGET_POSITIONS.get(type_ as usize).copied().unwrap_or(Vec3::ZERO) + self.actor.world_pos;
        let params = TYPE.get(self.actor.params) as i16;
        let Ok(h) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_WALL_TUBO, self.eff_center_pos, [0; 3], params) else { return };
        if type_ != BG_BOWL_WALL_TYPE_FIRST_WALL {
            self.eff_center_pos = self.actor.world_pos;
        }
        if let Some(target) = play.actors.downcast_mut::<EnWallTubo>(h) {
            target.eff_center_pos = self.eff_center_pos;
        }
        if self.bowling_girl.is_none() {
            self.bowling_girl = find_bowling_girl(play);
        }
        self.action = Action::WaitTargetHit;
    }

    /// `BgBowlWall_Explode`: over or down, then the burst.
    fn explode(&mut self, play: &mut PlayState) {
        let explode;
        if self.is_first() {
            smooth_step_to_s(&mut self.actor.shape_rot.x, -0x3E80, 3, 0x1F4, 0);
            self.actor.world_rot.x = self.actor.shape_rot.x;
            explode = self.actor.shape_rot.x < -0x3C1E;
        } else {
            approach_f(&mut self.actor.world_pos.y, self.home_pos.y - 450.0, 0.3, 10.0);
            explode = self.actor.world_pos.y < self.home_pos.y - 400.0;
        }
        if explode {
            for _ in 0..15 {
                let x = play.rand.centered_float(300.0) + self.eff_center_pos.x;
                let z = play.rand.centered_float(400.0) + self.eff_center_pos.z;
                play.with_ss(|s| {
                    s.bomb2_spawn_layered(Vec3::new(x, -100.0, z), Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), 100, 30);
                    s.hahen_spawn_burst(Vec3::new(x, -50.0, z), 10.0, 0, 50, 15, 3, -1, 10, None);
                });
                audio_play_actor_sfx2(play, NA_SE_IT_BOMB_EXPLOSION);
            }
            let quake = play.quake_request(play.active_cam_id, QUAKE_TYPE_1);
            play.quake_set_speed(quake, 0x7FFF);
            play.quake_set_perturbations(quake, 300, 0, 0, 0);
            play.quake_set_duration(quake, 30);
            self.timer = 20;
            self.action = Action::Disappear;
        }
    }

    /// `BgBowlWall_Disappear`.
    fn disappear(&mut self, play: &mut PlayState) {
        if self.timer >= 2 {
            if self.is_first() {
                smooth_step_to_s(&mut self.actor.shape_rot.x, -0x3E80, 1, 0xC8, 0);
            } else {
                approach_f(&mut self.actor.world_pos.y, self.home_pos.y - 450.0, 0.3, 10.0);
            }
        } else if self.timer == 1 {
            self.actor.world_pos.y = self.home_pos.y - 450.0;
            self.actor.world_rot.x = 0;
            self.actor.shape_rot.x = 0;
            // @bug (game): no NULL check.
            match self.walls_state(play) {
                Some(state) => *state = EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED,
                None => log::warn!("Bg_Bowl_Wall: no En_Bom_Bowl_Man (the C crashes)"),
            }
            self.action = Action::WaitReappear;
        }
    }

    /// `BgBowlWall_WaitReappear`: up again with a new game.
    fn wait_reappear(&mut self, play: &mut PlayState) {
        if self.walls_state(play).is_some_and(|s| *s != EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED) {
            approach_f(&mut self.actor.world_pos.y, self.home_pos.y, 0.3, 50.0);
            if (self.actor.world_pos.y - self.home_pos.y).abs() <= 10.0 {
                self.actor.world_pos.y = self.home_pos.y;
                self.target_hit = false;
                self.action = Action::InitImpl;
            }
        }
    }
}

impl ActorImpl for BgBowlWall {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `BgBowlWall_Update`; the new transform for `DynaPoly_UpdateContext`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        match self.action {
            Action::InitImpl => self.init_impl(play),
            // BgBowlWall_WaitTargetHit.
            Action::WaitTargetHit => {
                if self.target_hit {
                    self.action = Action::Explode;
                }
            }
            Action::Explode => self.explode(play),
            Action::Disappear => self.disappear(play),
            Action::WaitReappear => self.wait_reappear(play),
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }
    /// `BgBowlWall_Destroy`: `DynaPoly_DeleteBgActor`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// `BgBowlWall_Draw`: opaque, segment 8 scrolling two texels a frame.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(0x08, &scroll(play.state_frames));
        let name = BAKES[if self.is_first() { 0 } else { 1 }].0;
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(name)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
