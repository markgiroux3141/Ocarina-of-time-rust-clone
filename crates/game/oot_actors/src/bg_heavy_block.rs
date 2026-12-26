//! `Bg_Heavy_Block` (`ovl_Bg_Heavy_Block/z_bg_heavy_block.c`): the great stone pillars the Golden
//! Gauntlets lift (`object_heavy_object`: `gHeavyBlockCol`, `gHeavyBlockEntirePillarDL`), and the
//! pieces one breaks into.
//!
//! - **Lifting it** is Player's (`Player_ActionHandler_5`, `Player_Action_80846120`): on his 41st
//!   frame he's its parent, and holds it where his hand touched (`unk_164`). Then
//!   (`BgHeavyBlock_Wait`) its one-point cutscene and a quake; while he holds it
//!   (`BgHeavyBlock_LiftedUp`) dust for 40 frames, `NA_SE_PL_PULL_UP_BIGROCK` on the 11th, Player
//!   held (`PLAYER_CSACTION_8`), and it's drawn from his left hand, pitched with it.
//! - **Thrown** (`NA_SE_EV_HEAVY_THROW`, `BgHeavyBlock_Fly`) it flies pitched along its way until its
//!   top is under the floor: a breakable one (1) bursts into twelve pieces and sets its switch; the
//!   others land (`BgHeavyBlock_Land`: turned to lie, 0x8AD0, dust where the C says) and stay.
//! - **A piece** (2, 3; `BgHeavyBlock_MovePiece`) spins off, bounces once and is gone after 120 frames.
//!
//! Its top (`home.pos`) and its foot (`world.pos`) are what the last draw's matrix made of them, as in
//! the C, and the draw is before Player's: his hand is the last frame's.
//!
//! The whole overlay is ported but the rumble (`Rumble_Request`, BACKLOG #115).
//!
//! The original's: Inside Ganon's Castle, 0x0401 in room 1 (the light trial's door) and 0x0F00 in room
//! 14 (the fire trial's); outside it, 0x0100 at (3004, 1186, 517) (the Great Fairy's fountain).
//!
//! Params: `type` bits 0 to 7 (outside Ganon's Castle always 4); `switchFlag` bits 8 to 13. Its pitch
//! and yaw: how it's thrown.
//! Flags: the switch flag (1: read, set: broken; 4: read, set: thrown).

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{atan2_s, cos_s, sin_s, smooth_step_to_s, step_to_f, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::{
    ACTOR_FLAG_CARRY_X_ROT_INFLUENCE, ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND, Rot, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2,
};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::audio::sfx::{NA_SE_EV_ELECTRIC_EXPLOSION, NA_SE_EV_HEAVY_THROW, NA_SE_EV_ROCK_BROKEN, NA_SE_EV_STONE_BOUND, NA_SE_PL_PULL_UP_BIGROCK};
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::quake::{QUAKE_TYPE_2, QUAKE_TYPE_3};

use crate::bg_bdan_objects::NA_SE_EV_BUYOSTAND_STOP_U;
use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_HEAVY_BLOCK` (`actor_table.h`: 0x0092).
pub const ACTOR_BG_HEAVY_BLOCK: i16 = 0x0092;
/// `OBJECT_HEAVY_OBJECT`.
pub const OBJECT: &str = "object_heavy_object";
/// `SCENE_OUTSIDE_GANONS_CASTLE` (`scene_table.h`: 0x64).
const SCENE_OUTSIDE_GANONS_CASTLE: u16 = 0x64;
/// `PLAYER_CSACTION_8` (`player.h`): held.
const PLAYER_CSACTION_8: u8 = 8;

/// `Bg_Heavy_Block_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HEAVY_BLOCK, name: "Bg_Heavy_Block", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `HEAVYBLOCK_*` (`z_bg_heavy_block.h`).
pub const HEAVYBLOCK_UNBREAKABLE: i16 = 0;
pub const HEAVYBLOCK_BREAKABLE: i16 = 1;
pub const HEAVYBLOCK_BIG_PIECE: i16 = 2;
pub const HEAVYBLOCK_SMALL_PIECE: i16 = 3;
pub const HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE: i16 = 4;

pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[
        (0, "HEAVYBLOCK_UNBREAKABLE"),
        (1, "HEAVYBLOCK_BREAKABLE"),
        (2, "HEAVYBLOCK_BIG_PIECE (a broken one's; only spawned)"),
        (3, "HEAVYBLOCK_SMALL_PIECE (a broken one's; only spawned)"),
        (4, "HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE (whatever is placed there)"),
    ]),
    "what becomes of it once thrown",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "1: set as it breaks; 4: set as it lands");
pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "its lean (none in the original)");
pub const ROT_Y: Field = Field::rot("shape.rot.y", Source::RotY, 0, 16, Kind::Rotation, "which way it's thrown; its collision's side Link lifts from faces the other way");

/// Bg_Heavy_Block's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, ROT_X, ROT_Y],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("1: broken, gone for good; 4: thrown")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    MovePiece,
    Wait,
    LiftedUp,
    Fly,
    Land,
    DoNothing,
}

pub struct BgHeavyBlock {
    /// `dyna.actor`, `dyna.bgId` (none for a piece).
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `unk_164`: where Player's left hand holds it, from it (`Player_Action_80846120`); a piece's
    /// height off the ground (`.y`).
    pub unk_164: Vec3,
    pub timer: i16,
    /// `pieceFlags & PIECE_FLAG_HIT_FLOOR`.
    pub hit_floor: bool,
    /// What the last draw drew it with.
    drawn: (Vec3, Rot),
}

/// `BgHeavyBlock_SpawnDust`: `dustParams` 1 red (landed in fire), 2 thrown any way at 5 to 10, 4 as
/// it's told and small, neither away from the camera; 8 no rise.
fn spawn_dust(play: &mut PlayState, pos: Vec3, vel: Vec3, dust_params: u8) {
    let (prim, env) = if dust_params & 1 != 0 { ([150, 0, 0, 0], [80, 0, 0, 0]) } else { ([170, 130, 90, 255], [100, 60, 20, 255]) };
    let accel = Vec3::new(0.0, if dust_params & 8 != 0 { 0.0 } else { 0.5 }, 0.0);
    let (eye, at) = {
        let c = play.active_camera();
        (c.eye, c.at)
    };
    let (mut pos, mut scale, mut scale_step) = (pos, 1000, 160);
    let velocity = match dust_params & 6 {
        4 | 6 => {
            (scale, scale_step) = (300, 50);
            vel
        }
        2 => {
            let speed = play.rand.zero_float(5.0) + 5.0;
            let yaw = play.rand.centered_float(65280.0) as i32 as i16;
            Vec3::new(sin_s(yaw) * speed + vel.x, vel.y, cos_s(yaw) * speed + vel.z)
        }
        _ => {
            let yaw = vec3f_yaw(eye, at);
            // -Math_Vec3f_Pitch(&eye, &at).
            let d = at - eye;
            let pitch = atan2_s((d.x * d.x + d.z * d.z).sqrt(), eye.y - at.y).wrapping_neg();
            let v = Vec3::new(5.0 * sin_s(yaw) * cos_s(pitch), sin_s(pitch) * 5.0, 5.0 * cos_s(yaw) * cos_s(pitch)) + vel;
            pos -= v * 20.0;
            v
        }
    };
    let life = play.rand.zero_float(10.0) as i32 as i16 + 20;
    play.with_ss(|s| s.func_8002843c(pos, velocity, accel, prim, env, scale, scale_step, life));
}

/// A quake of `ty` on the active camera.
fn quake(play: &mut PlayState, ty: u32, speed: i16, [y, x, fov, roll]: [i16; 4], duration: i16) {
    let q = play.quake_request(CAM_ID_NONE, ty);
    play.quake_set_speed(q, speed);
    play.quake_set_perturbations(q, y, x, fov, roll);
    play.quake_set_duration(q, duration);
}

impl BgHeavyBlock {
    fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }
    fn switch(&self) -> i32 {
        SWITCH_FLAG.get(self.actor.params) as i32
    }

    /// `BgHeavyBlock_SetPieceRandRot`: how it spins.
    fn set_piece_rand_rot(&mut self, play: &mut PlayState, scale: f32) {
        let mut r = || (play.rand.centered_float(1024.0) * scale) as i32 as i16;
        self.actor.world_rot = Rot { x: r(), y: r(), z: r() };
    }

    /// `BgHeavyBlock_InitPiece`.
    fn init_piece(&mut self, play: &mut PlayState, scale: f32) {
        let a = &mut self.actor;
        a.gravity = -0.6;
        a.min_velocity_y = -12.0;
        let choice = play.rand.centered_float(12.0 * scale);
        let side = if choice < 0.0 { choice - 2.0 } else { choice + 2.0 };
        a.velocity.y = (play.rand.zero_float(8.0) + 4.0) * scale;
        let back = play.rand.zero_float(-8.0 * scale);
        let (sin, cos) = (sin_s(a.world_rot.y), cos_s(a.world_rot.y));
        a.velocity.x = sin * back + cos * side;
        a.velocity.z = cos * back - sin * side;
        self.set_piece_rand_rot(play, scale);
        self.actor.scale = Vec3::splat(play.rand.centered_float(0.2) + 1.0);
    }

    /// `BgHeavyBlock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_downward = 400.0;
        if play.scene_id == SCENE_OUTSIDE_GANONS_CASTLE {
            // schema: `type` replaced (params &= 0xFF00, |= 4)
            actor.params = (actor.params & 0xFF00u16 as i16) | HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE;
        }
        let drawn = (actor.world_pos, actor.shape_rot);
        let mut this = BgHeavyBlock { actor, bg: eng_collision::dyna::BG_ACTOR_MAX, action: Action::Wait, unk_164: Vec3::ZERO, timer: 0, hit_floor: false, drawn };
        let ty = this.ty();
        if ty == HEAVYBLOCK_BIG_PIECE || ty == HEAVYBLOCK_SMALL_PIECE {
            let big = ty == HEAVYBLOCK_BIG_PIECE;
            this.action = Action::MovePiece;
            this.init_piece(play, if big { 1.0 } else { 2.0 });
            this.timer = 120;
            this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            this.unk_164.y = if big { -50.0 } else { -20.0 };
            return Box::new(this);
        }
        // BgHeavyBlock_SetupDynapoly.
        this.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_CARRY_X_ROT_INFLUENCE;
        this.bg = set_bg_actor(play, &this.actor, OBJECT, "gHeavyBlockCol", 0);
        if play.flags.get_switch(this.switch()) {
            if ty == HEAVYBLOCK_BREAKABLE {
                this.actor.kill();
            } else if ty == HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE {
                // Lying where it was thrown. @bug (game): its BgHeavyBlock_DoNothing is replaced by
                // BgHeavyBlock_Wait right after.
                this.actor.shape_rot = Rot { x: 0x8AD0u16 as i16, y: 0xC000u16 as i16, z: 0 };
                this.actor.world_rot = this.actor.shape_rot;
                this.actor.world_pos = Vec3::new(1704.0, 1504.0, 516.0);
                play.col.dyna.set_source(this.bg, source(&this.actor));
            }
        }
        Box::new(this)
    }

    /// `BgHeavyBlock_MovePiece`.
    fn move_piece(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        a.velocity.y = (a.velocity.y + a.gravity).max(a.min_velocity_y);
        a.velocity.x *= 0.98;
        a.velocity.z *= 0.98;
        a.update_pos();
        a.shape_rot = Rot { x: a.shape_rot.x.wrapping_add(a.world_rot.x), y: a.shape_rot.y.wrapping_add(a.world_rot.y), z: a.shape_rot.z.wrapping_add(a.world_rot.z) };
        if !self.hit_floor {
            let y = self.unk_164.y;
            a.world_pos.y += y;
            a.prev_pos.y += y;
            a.update_bg_check_info(&play.col, 50.0, 50.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            a.world_pos.y -= y;
            a.prev_pos.y -= y;
            if a.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                self.hit_floor = true;
                a.velocity.y = play.rand.zero_float(4.0) + 2.0;
                a.velocity.x = play.rand.centered_float(8.0);
                a.velocity.z = play.rand.centered_float(8.0);
                self.set_piece_rand_rot(play, 1.0);
                audio_play_actor_sfx2(play, NA_SE_EV_ROCK_BROKEN);
                // not ported: Rumble_Request(xzDistToPlayer, 150, 10, 8).
            }
        }
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.actor.kill();
        }
    }

    /// `BgHeavyBlock_SpawnPieces`: a big and a small one, and dust, at six places along it.
    fn spawn_pieces(&mut self, play: &mut PlayState) {
        const PLACES: [[f32; 3]; 6] = [[0.0, 300.0, -20.0], [50.0, 200.0, -20.0], [-50.0, 200.0, -20.0], [0.0, 100.0, 30.0], [0.0, 100.0, -70.0], [0.0, 0.0, -20.0]];
        let (w, wr, sr) = (self.actor.world_pos, self.actor.world_rot, self.actor.shape_rot);
        let (sp, cp, sy, cy) = (sin_s(wr.x), cos_s(wr.x), sin_s(wr.y), cos_s(wr.y));
        for [x, y, z] in PLACES {
            let ahead = y * sp + z * cp;
            let pos = w + Vec3::new(x * cy + sy * ahead, y * cp - z * sp, x * -sy + cy * ahead);
            for piece in [HEAVYBLOCK_BIG_PIECE, HEAVYBLOCK_SMALL_PIECE] {
                if let Err(e) = play.actor_spawn(ACTOR_BG_HEAVY_BLOCK, pos, [sr.x, sr.y, 0], piece) {
                    log::debug!("Bg_Heavy_Block: a piece: {e:?}");
                }
            }
            spawn_dust(play, pos, Vec3::ZERO, 0);
        }
    }

    /// `BgHeavyBlock_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        if self.actor.parent.is_none() {
            return;
        }
        self.timer = 0;
        let me = crate::jya_objects::me(play, &self.actor);
        match self.ty() {
            HEAVYBLOCK_BREAKABLE => play.onepoint_cutscene_init(4020, 270, me, CAM_ID_MAIN),
            HEAVYBLOCK_UNBREAKABLE => play.onepoint_cutscene_init(4021, 220, me, CAM_ID_MAIN),
            HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE => play.onepoint_cutscene_init(4022, 210, me, CAM_ID_MAIN),
            _ => CAM_ID_NONE,
        };
        quake(play, QUAKE_TYPE_3, 25000, [1, 1, 5, 0], 10);
        self.action = Action::LiftedUp;
    }

    /// `BgHeavyBlock_LiftedUp`.
    fn lifted_up(&mut self, play: &mut PlayState) {
        if self.timer == 11
            && let Some(p) = play.player
        {
            // not ported: Rumble_Request(0, 255, 20, 20).
            player_play_sfx(play, p, NA_SE_PL_PULL_UP_BIGROCK);
        }
        if self.timer < 40 {
            let x = play.rand.centered_float(110.0);
            let z = play.rand.centered_float(110.0);
            let yaw = self.actor.shape_rot.y;
            let pos = self.actor.world_pos + Vec3::new(sin_s(yaw) * -70.0 + x, 10.0, cos_s(yaw) * -70.0 + z);
            spawn_dust(play, pos, Vec3::new(0.0, -1.0, 0.0), 0xC);
        }
        self.timer += 1;
        play.player_set_cs_action_with_halted_actors(play.player, PLAYER_CSACTION_8);
        // No parent: Player threw it.
        if self.actor.parent.is_none() {
            audio_play_actor_sfx2(play, NA_SE_EV_HEAVY_THROW);
            self.action = Action::Fly;
        }
    }

    /// `BgHeavyBlock_Fly`.
    fn fly(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        let (y, poly) = play.col.entity_raycast_down_actor(self.actor.home_pos + Vec3::Y * 1000.0, self.bg);
        self.actor.floor_height = y;
        self.actor.floor_poly = poly;
        if self.actor.home_pos.y <= y {
            // not ported: Rumble_Request(0, 255, 60, 4).
            match self.ty() {
                HEAVYBLOCK_BREAKABLE => {
                    self.spawn_pieces(play);
                    play.flags.set_switch(self.switch());
                    self.actor.kill();
                    quake(play, QUAKE_TYPE_3, 28000, [14, 2, 100, 0], 30);
                    quake(play, QUAKE_TYPE_2, 12000, [5, 0, 0, 0], 999);
                    play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 30, NA_SE_EV_ELECTRIC_EXPLOSION);
                    return;
                }
                HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE => {
                    audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
                    quake(play, QUAKE_TYPE_3, 28000, [16, 2, 120, 0], 40);
                    play.flags.set_switch(self.switch());
                }
                ty => {
                    if ty == HEAVYBLOCK_UNBREAKABLE {
                        audio_play_actor_sfx2(play, NA_SE_EV_BUYOSTAND_STOP_U);
                    }
                    quake(play, QUAKE_TYPE_3, 28000, [14, 2, 100, 0], 40);
                }
            }
            self.action = Action::Land;
        }
        self.actor.shape_rot.x = atan2_s(self.actor.velocity.y, self.actor.speed_xz);
    }

    /// `BgHeavyBlock_Land`: its top slides to a stop as it falls flat.
    fn land(&mut self, play: &mut PlayState) {
        if smooth_step_to_s(&mut self.actor.shape_rot.x, 0x8AD0u16 as i16, 6, 2000, 100) == 0 {
            self.actor.flags &= !(ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED);
            self.action = Action::DoNothing;
            return;
        }
        let a = &mut self.actor;
        step_to_f(&mut a.speed_xz, 0.0, 20.0);
        step_to_f(&mut a.velocity.y, 0.0, 3.0);
        a.gravity = 0.0;
        a.world_pos = a.home_pos;
        a.move_forward();
        a.home_pos = a.world_pos;
        match self.ty() {
            HEAVYBLOCK_UNBREAKABLE_OUTSIDE_CASTLE => {
                for [x, y, height, z] in [[1678.0, 1286.0, 100.0, 552.0], [1729.0, 1269.0, 80.0, 600.0]] {
                    let px = play.rand.centered_float(30.0) + x;
                    let py = play.rand.zero_float(height) + y;
                    let pz = play.rand.centered_float(30.0) + z;
                    spawn_dust(play, Vec3::new(px, py, pz), Vec3::ZERO, 0);
                }
            }
            HEAVYBLOCK_UNBREAKABLE => {
                let x = play.rand.centered_float(100.0) - 735.0;
                let z = play.rand.centered_float(100.0) - 3418.0;
                spawn_dust(play, Vec3::new(x, 29.0, z), Vec3::ZERO, 3);
            }
            _ => {}
        }
    }
}

impl ActorImpl for BgHeavyBlock {
    actor_base!();
    dyna_base!();

    /// `BgHeavyBlock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::MovePiece => return self.move_piece(play),
            Action::Wait => self.wait(play),
            Action::LiftedUp => self.lifted_up(play),
            Action::Fly => self.fly(play),
            Action::Land => self.land(play),
            Action::DoNothing => {}
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgHeavyBlock_Draw`'s matrix, and the foot and the top it makes: held, by Player's hand;
    /// landing, by its top.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.action != Action::MovePiece {
            let mut still = RenderState::of(&self.actor);
            still.pos = Vec3::ZERO;
            let turned = actor_draw_matrix(&still);
            let turn = |v: Vec3| turned.transform_vector3(v);
            let top = Vec3::new(0.0, 400.0, 0.0);
            let hand = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_any().downcast_ref::<crate::player::Player>()).map(|p| p.left_hand_pos);
            let foot = match (self.action, hand) {
                (Action::LiftedUp, Some(hand)) => hand - turn(self.unk_164),
                (Action::Land, _) if self.actor.gravity == 0.0 => self.actor.home_pos - turn(top),
                _ => self.actor.world_pos,
            };
            self.actor.world_pos = foot;
            self.actor.home_pos = foot + turn(top);
        }
        // (Player's draw, after this one, moves what he holds.)
        self.drawn = (self.actor.world_pos, self.actor.shape_rot);
    }

    fn render_state(&self) -> RenderState {
        let (pos, r) = self.drawn;
        RenderState { pos, rot: [r.x, r.y, r.z], ..RenderState::of(&self.actor) }
    }

    /// `BgHeavyBlock_Draw`, `BgHeavyBlock_DrawPiece`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (dl, offset) = match self.ty() {
            HEAVYBLOCK_BIG_PIECE => ("gHeavyBlockBigPieceDL", Vec3::new(50.0, -260.0, -20.0)),
            HEAVYBLOCK_SMALL_PIECE => ("gHeavyBlockSmallPieceDL", Vec3::new(45.0, -280.0, -5.0)),
            _ => ("gHeavyBlockEntirePillarDL", Vec3::ZERO),
        };
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), actor_draw_matrix(rs) * Mat4::from_translation(offset)));
    }
}
