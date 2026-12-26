//! `Bg_Hidan_Rock` (`ovl_Bg_Hidan_Rock/z_bg_hidan_rock.c`): the Fire Temple's stone blocks that ride a
//! column of flame: DynaPoly actors of `object_hidan_objects` (`gFireTempleStoneBlock1Col`/`DL`,
//! `gFireTempleStoneBlock2Col`/`DL`).
//!
//! - **Type 0**: a block Link pushes (20 a push, 5 frames between) onto the fire at (3310, 120, 0);
//!   until then the flame there comes and goes over 256 frames (up to 19.625 times its 77, 6.125 with
//!   the block within 100). Pushed over, it falls in, its switch flag is set, and from then it waits 60
//!   frames, goes up 1820 on the flame, waits 20 and drops; the camera `CAM_SET_ELEVATOR_PLATFORM`
//!   with Link on it. Flag set at init, it's in place.
//! - **Else**: with Link on it, it shakes 20 frames, goes up 480, waits 20, drops 15 into its hole and
//!   rises back.
//!
//! The flame's cylinder (45 across, as high as it burns) hurts 4 with fire.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`).
//!
//! The original's: the Fire Temple: type 0 in room 21 (switch flag 0x2F); the other twice in room 1.
//!
//! Params: `type` bits 0 to 7 (0 the block to push; else the one in place); `switchFlag` bits 8 to 15
//! (type 0).
//! Flags: reads and sets switch flag `switchFlag` (type 0).

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_collision::math3d::Cylinder16;
use eng_math::{binang_to_rad, cos_s, sin_s, smooth_step_to_f, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND_TOUCH, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_ROCK_SLIDE, NA_SE_PL_WALK_GROUND, SFX_FLAG, SfxPos};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::surface::SurfaceType;

use crate::bg_hidan::{self, Fire, NA_SE_EV_BLOCK_BOUND, NA_SE_EV_BLOCK_SHAKE, NA_SE_EV_FIRE_PILLAR, OBJECT, flame_element};
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HIDAN_ROCK` (`actor_table.h`: 0x0043).
pub const ACTOR_BG_HIDAN_ROCK: i16 = 0x0043;

/// `Bg_Hidan_Rock_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HIDAN_ROCK, name: "Bg_Hidan_Rock", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "to push onto the flame at (3310, 120, 0)"), (1, "in place on its flame")]), "which kind");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set when it's on the flame; set at init, it's there").when("type", &[0]);
pub const SWITCH_FLAG_1: Field = Field::params("switchFlag (type 1)", 8, 8, Kind::Unused, "0xFF in the data; read by nothing").when("type", &[1]);

/// Bg_Hidan_Rock's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, SWITCH_FLAG_1],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("type 0: set as it drops onto the flame; set at init, it's there")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `D_8088BF60`: type 0's flame.
pub const D_8088BF60: Vec3 = Vec3::new(3310.0, 120.0, 0.0);

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: flame_element(0xFFCF_FFFF, OCELEM_NONE),
    dim: Cylinder16 { radius: 45, height: 77, y_shift: -40, pos: [3310, 120, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8088B268`: type 0, being pushed.
    Push,
    /// `func_8088B5F4`: type 0, waiting to go up.
    WaitUp,
    /// `func_8088B634`: the other, waiting for Link.
    WaitForPlayer,
    /// `func_8088B69C`: shaking.
    Shake,
    /// `func_8088B79C`: falling.
    Fall,
    /// `func_8088B90C`: rising back out of its hole.
    Settle,
    /// `func_8088B954`: at the top.
    Top,
    /// `func_8088B990`: going up.
    Rise,
}

/// The overlay's static.
#[derive(Default)]
struct Statics {
    /// `D_8088BFC0`: how far the push has gone.
    d_8088bfc0: f32,
}

pub struct BgHidanRock {
    /// `dyna.actor`, `dyna.bgId`. `actor.params` is the switch flag.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub ty: u8,
    /// `unk_169`: the camera's setting.
    pub unk_169: i16,
    pub timer: i16,
    /// `unk_16C`: the flame's height.
    pub unk_16c: f32,
    /// `unk_170`: the flame, projected (its sound's place).
    pub unk_170: Vec3,
    pub collider: ColliderCylinder,
    gameplay_frames: u32,
}

impl BgHidanRock {
    /// `BgHidanRock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.gravity = -0.6;
        let ty = TYPE.get(actor.params) as u8;
        actor.params = SWITCH_FLAG.get(actor.params);
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        let (action, col) = if ty == 0 {
            actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED;
            // schema: `switchFlag`, moved down at init.
            let action = if play.flags.get_switch(actor.params as i32) {
                actor.home_pos = D_8088BF60;
                actor.world_pos = D_8088BF60;
                // The C's timer of 60 is zeroed again below.
                Action::WaitUp
            } else {
                Action::Push
            };
            (action, "gFireTempleStoneBlock1Col")
        } else {
            let h = actor.home_pos;
            collider.dim.pos = [h.x as i16, h.y as i16, h.z as i16];
            (Action::WaitForPlayer, "gFireTempleStoneBlock2Col")
        };
        let bg = set_bg_actor(play, &actor, OBJECT, col, DYNA_TRANSFORM_POS);
        Box::new(BgHidanRock { actor, bg, action, ty, unk_169: 0, timer: 0, unk_16c: 0.0, unk_170: Vec3::ZERO, collider, gameplay_frames: play.gameplay_frames })
    }

    /// `func_8088B24C`.
    fn func_8088b24c(&mut self) {
        self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED;
        self.action = Action::Rise;
    }

    /// `DECR(timer)`.
    fn decr(&mut self) -> i16 {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.timer
    }

    /// `func_8088B268`.
    fn push(&mut self, play: &mut PlayState) {
        let unk_150 = play.col.dyna.unk_150(self.bg);
        if unk_150 != 0.0 {
            if self.timer == 0 {
                let mut d = play.overlay_static::<Statics>(ACTOR_BG_HIDAN_ROCK).d_8088bfc0;
                if d == 0.0 {
                    d += if unk_150 > 0.0 { 0.01 } else { -0.01 };
                }
                self.actor.speed_xz = (self.actor.speed_xz + 0.05).min(2.0);
                let end = if d > 0.0 { 20.0 } else { -20.0 };
                let done = step_to_f(&mut d, end, self.actor.speed_xz);
                let yaw = play.col.dyna.unk_158(self.bg);
                self.actor.world_pos.x = (sin_s(yaw) * d) + self.actor.home_pos.x;
                self.actor.world_pos.z = (cos_s(yaw) * d) + self.actor.home_pos.z;
                if done {
                    bg_hidan::release_player(play);
                    play.col.dyna.set_unk_150(self.bg, 0.0);
                    self.actor.home_pos.x = self.actor.world_pos.x;
                    self.actor.home_pos.z = self.actor.world_pos.z;
                    d = 0.0;
                    self.actor.speed_xz = 0.0;
                    self.timer = 5;
                }
                play.overlay_static::<Statics>(ACTOR_BG_HIDAN_ROCK).d_8088bfc0 = d;
                self.actor.play_sfx_flagged(NA_SE_EV_ROCK_SLIDE - SFX_FLAG);
            } else {
                bg_hidan::release_player(play);
                play.col.dyna.set_unk_150(self.bg, 0.0);
                self.decr();
            }
        } else {
            self.timer = 0;
        }
        let to_flame = self.actor.world_pos.z - D_8088BF60.z;
        if to_flame < 0.5 {
            // schema: `switchFlag`, moved down at init.
            play.flags.set_switch(self.actor.params as i32);
            self.actor.home_pos = D_8088BF60;
            self.actor.world_pos.x = D_8088BF60.x;
            self.actor.world_pos.z = D_8088BF60.z;
            self.actor.speed_xz = 0.0;
            play.overlay_static::<Statics>(ACTOR_BG_HIDAN_ROCK).d_8088bfc0 = 0.0;
            bg_hidan::release_player(play);
            self.action = Action::Fall;
        }
        let frame = play.gameplay_frames & 0xFF;
        if play.gameplay_frames & 0x100 != 0 {
            self.unk_16c = 0.0;
        } else if frame < 128 {
            self.unk_16c = (frame as f32 * (4.0 * 0.001 * std::f32::consts::PI)).sin() * 19.625;
        } else if frame < 230 {
            self.unk_16c = 19.625;
        } else {
            self.unk_16c = (self.unk_16c - 1.0).max(0.0);
        }
        if to_flame < 100.0 {
            self.unk_16c = self.unk_16c.min(6.125);
        }
    }

    /// `func_8088B69C`.
    fn shake(&mut self, play: &mut PlayState) {
        if self.decr() != 0 {
            (self.actor.world_pos.x, self.actor.world_pos.z) = bg_hidan::shake_xz(self.actor.home_pos, self.actor.world_rot.y, self.timer);
        } else {
            self.actor.world_pos.x = self.actor.home_pos.x;
            self.actor.world_pos.z = self.actor.home_pos.z;
            self.func_8088b24c();
        }
        if self.timer % 4 == 0 {
            // not ported: Rumble_Request(xyzDistToPlayerSq, 180, 10, 100).
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_SHAKE);
        }
    }

    /// `func_8088B79C`.
    fn fall(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_sub(1);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            if self.ty == 0 {
                self.timer = 60;
                self.action = Action::WaitUp;
            } else {
                self.actor.world_pos.y = self.actor.home_pos.y - 15.0;
                self.action = Action::Settle;
                self.actor.flags &= !(ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED);
            }
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            let offset = play.audio.tables.surface_sfx_id(self.actor.floor_poly.map(|p| play.col.sfx_type(p)).unwrap_or(0));
            audio_play_actor_sfx2(play, NA_SE_PL_WALK_GROUND.wrapping_add(offset));
        }
        self.unk_16c = (self.unk_16c - 0.5).max(0.0);
        if self.ty == 0 {
            bg_hidan::elevator_camera(play, self.bg, &mut self.unk_169);
        }
    }

    /// `func_8088B990`.
    fn rise(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_add(1);
        if play.col.dyna.unk_150(self.bg) != 0.0 {
            self.actor.speed_xz = 0.0;
            bg_hidan::release_player(play);
        }
        let height = if self.ty == 0 { 1820.0 } else { 480.0 };
        if smooth_step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y + height, 0.25, 20.0, 0.5) < 0.1 {
            if self.ty == 0 {
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            }
            self.timer = 20;
            self.action = Action::Top;
        }
        self.unk_16c = (self.actor.world_pos.y + 50.0 - self.actor.home_pos.y + 40.0) / 80.0;
        if self.ty == 0 {
            bg_hidan::elevator_camera(play, self.bg, &mut self.unk_169);
        }
    }

    /// Where its flame is.
    fn flame_pos(&self) -> Vec3 {
        if self.ty == 0 { D_8088BF60 } else { self.actor.home_pos }
    }
}

impl ActorImpl for BgHidanRock {
    actor_base!();

    /// `BgHidanRock_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        if let Some(h) = play.cur_actor {
            play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, 0));
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgHidanRock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.gameplay_frames = play.gameplay_frames;
        match self.action {
            Action::Push => self.push(play),
            Action::WaitUp => {
                if self.decr() == 0 {
                    self.func_8088b24c();
                }
            }
            Action::WaitForPlayer => {
                if bg_hidan::player_on_top(play, self.bg) {
                    self.timer = 20;
                    self.actor.world_rot.y = play.cam_dir_yaw().wrapping_add(0x4000);
                    self.action = Action::Shake;
                }
            }
            Action::Shake => self.shake(play),
            Action::Fall => self.fall(play),
            Action::Settle => {
                if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 1.0) {
                    self.action = Action::WaitForPlayer;
                }
            }
            Action::Top => {
                if self.decr() == 0 {
                    self.action = Action::Fall;
                    self.actor.velocity.y = 0.0;
                }
            }
            Action::Rise => self.rise(play),
        }
        if self.action == Action::Fall {
            self.actor.move_forward();
            self.actor.update_bg_check_info_of(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2, Some(self.bg));
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
        if self.unk_16c > 0.0 {
            self.collider.dim.height = (CYLINDER_INIT.dim.height as f32 * self.unk_16c) as i16;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
    }

    /// `BgHidanRock_Draw`'s sound, at the flame.
    fn draw_sfx(&mut self, play: &mut PlayState) {
        if self.unk_16c > 0.0
            && let Some(h) = play.cur_actor
        {
            self.unk_170 = oot_game::target::project_pos(play.view_proj, self.flame_pos()).0;
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), NA_SE_EV_FIRE_PILLAR - SFX_FLAG);
        }
    }

    fn sfx_pos(&self, _i: u8) -> Vec3 {
        self.unk_170
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = vec![self.unk_16c];
        rs.switches = vec![self.gameplay_frames];
        rs
    }

    /// `BgHidanRock_Draw`, and the flame's `func_8088BC40`: turned to the camera, 6 wide, 40 under it.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_hidan::draw_opa(out, if self.ty == 0 { "gFireTempleStoneBlock1DL" } else { "gFireTempleStoneBlock2DL" }, rs);
        let ([height], [frames]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        if *height > 0.0 {
            let m = Mat4::from_translation(self.flame_pos() - Vec3::Y * 40.0)
                * Mat4::from_rotation_y(binang_to_rad(play.cam_dir_yaw().wrapping_add(i16::MIN)))
                * Mat4::from_translation(Vec3::new(-10.5, 0.0, 0.0))
                * Mat4::from_scale(Vec3::new(6.0, *height, 6.0));
            Fire::BigVerticalFlame.draw(out, (*frames & 7) as usize, m);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
