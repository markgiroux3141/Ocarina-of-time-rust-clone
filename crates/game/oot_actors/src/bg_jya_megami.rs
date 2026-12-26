//! `Bg_Jya_Megami` (`ovl_Bg_Jya_Megami/z_bg_jya_megami.c`): the goddess's face in the Spirit Temple's great
//! hall, before Twinrova's rooms: `object_jya_obj`'s `GMegamiCol`, `gMegami1DL` with a texture for each
//! side of the face, and its 13 pieces (`gMegamiPiece1DL` on).
//!
//! The light the mirror shield throws on it (0x00200000) counts up, and down when it's off; past 40
//! frames its switch flag is set, one-point 3440 watches, and it falls apart, each piece in its time,
//! and is gone a hundred frames later. On the way there its textures crack in five steps and dust
//! falls. Set at init, it's gone.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 5, 0x0004.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_SY_CORRECT_CHIME, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::sys_matrix::{MtxF, binang_to_rad};

use crate::bg_hidan::{dyna_base, model_matrix};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_MEGAMI` (`actor_table.h`: 0x0156).
pub const ACTOR_BG_JYA_MEGAMI: i16 = 0x0156;

/// `Bg_Jya_Megami_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_MEGAMI, name: "Bg_Jya_Megami", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set when it falls apart; set at init, it's gone");

/// Bg_Jya_Megami's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set after 41 frames of light; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `BgJyaMegamiPieceInit`.
pub struct PieceInit {
    /// `unk_00`: its place in the face.
    pub pos: Vec3,
    pub vel_x: f32,
    pub rot_vel_x: i16,
    pub rot_vel_y: i16,
    pub delay: i16,
}
const fn piece(x: f32, y: f32, z: f32, vel_x: f32, rot_vel_x: u16, rot_vel_y: u16, delay: i16) -> PieceInit {
    PieceInit { pos: Vec3::new(x, y, z), vel_x, rot_vel_x: rot_vel_x as i16, rot_vel_y: rot_vel_y as i16, delay }
}
/// `sPiecesInit`.
pub const PIECES_INIT: [PieceInit; 13] = [
    piece(-50.0, -21.28, -38.92, -1.6, 0xFED4, 0xFE70, 40),
    piece(-4.32, -13.44, -13.76, 0.0, 0x04B0, 0x0190, 42),
    piece(30.92, -20.480001, -28.84, 1.6, 0xFCE0, 0x0320, 44),
    piece(-24.08, -40.960003, -21.359999, -1.0, 0xFD44, 0x01F4, 36),
    piece(-44.8, -73.92, -49.76, -3.2, 0x03E8, 0xFF38, 30),
    piece(-9.0, -76.479996, -13.24, -1.0, 0xFC18, 0x0258, 26),
    piece(-10.240001, -52.56, -13.400001, 1.6, 0x0258, 0xFE70, 34),
    piece(34.04, -61.72, -37.04, 1.5, 0x0258, 0x0258, 28),
    piece(59.48, -38.399998, -49.4, 1.8, 0x01F4, 0x0000, 38),
    piece(-19.04, -112.24, -35.120003, -1.6, 0x012C, 0x0320, 22),
    piece(12.24, -99.04, -31.64, 1.8, 0xFC18, 0xFE70, 24),
    piece(49.16, -81.24, -55.52, 2.4, 0x02BC, 0x012C, 32),
    piece(14.759999, -125.8, -44.16, 0.2, 0x0320, 0x0258, 20),
];
/// `D_8089B14C` (the fragments' scales), `D_8089B15C` (their lives), `D_8089B16C`, `D_8089B17C` (how
/// many of the eight kinds a call takes).
const SCALES: [i16; 8] = [0x05, 0x08, 0x0B, 0x0E, 0x11, 0x14, 0x17, 0x1A];
const LIVES: [i16; 8] = [0x12, 0x1A, 0x22, 0x2A, 0x32, 0x3C, 0x46, 0x50];
const ARG6S: [i16; 8] = [0x30, 0x2A, 0x24, 0x20, 0x1C, 0x18, 0x14, 0x10];
const MASKS: [usize; 3] = [0x1, 0x3, 0x7];

/// `sRightSideCrumbles`, `sLeftSideCrumbles` on segments 8 and 9, by `crumbleIndex`.
fn face_bake(i: usize) -> String {
    format!("Bg_Jya_Megami/face{i}")
}
/// The face, cracked five ways.
pub fn bakes() -> Vec<MeshBake> {
    let tex = |side: &str, i: usize| BakeSegment::Texture { file: OBJECT.into(), symbol: format!("gMegami{side}Crumble{}Tex", i + 1) };
    (0..5)
        .map(|i| MeshBake {
            name: face_bake(i),
            object: OBJECT.into(),
            segments: vec![(0x08, tex("Right", i)), (0x09, tex("Left", i))],
            prelude: vec![],
            body: BakeBody::DLists(vec![(OBJECT.into(), "gMegami1DL".into())]),
        })
        .collect()
}

/// `BgJyaMegamiPiece`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Piece {
    pub pos: Vec3,
    pub vel: Vec3,
    /// `rotVelX`, `rotVelY`: its angles.
    pub rot_x: i16,
    pub rot_y: i16,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    DetectLight,
    Explode,
}

pub struct BgJyaMegami {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub collider: ColliderJntSph,
    pub light_timer: i16,
    pub explosion_timer: i16,
    pub crumble_index: i16,
    pub pieces: [Piece; 13],
}

/// `BgJyaMegami_SpawnEffect`.
fn spawn_effect(play: &mut PlayState, pos: Vec3, velocity: Vec3, num: i32, arg4: usize) {
    for _ in 0..num {
        let idx = (play.rand.zero_one() * 8.0) as i16 as usize & MASKS[arg4];
        let arg5 = if idx < 5 && play.rand.zero_one() < 0.7 { 0x40 } else { 0x20 };
        play.with_ss(|ss| {
            ss.kakera_spawn(pos, velocity, pos, -90, arg5, ARG6S[idx], 4, 0, SCALES[idx], 0, 5, LIVES[idx] as i32, KAKERA_COLOR_NONE, OBJECT_JYA_OBJ, Some((OBJECT, "gMegami2DL")));
        });
        if play.rand.zero_one() < 0.45 {
            func_80033480(play, pos + Vec3::Z * 25.0, 60.0, 0, SCALES[idx] * 4 + 50, SCALES[idx] * 4 + 70, 1);
        }
    }
}

impl BgJyaMegami {
    /// `BgJyaMegami_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "GMegamiCol", 0);
        let collider = ColliderJntSph::new(&target_base(OC1_NONE, OC2_NONE), &[target_sphere(DMG_MIR_RAY, OCELEM_NONE, [0, -600, -200], 60)]);
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.kill();
        } else {
            // sInitChain.
            actor.scale = Vec3::splat(0.1);
            actor.culling_volume_distance = 1200.0;
            actor.culling_volume_scale = 800.0;
            actor.culling_volume_downward = 1200.0;
            actor.set_focus(-50.0);
        }
        Box::new(BgJyaMegami { actor, bg, action: Action::DetectLight, collider, light_timer: 0, explosion_timer: 0, crumble_index: 0, pieces: Default::default() })
    }

    /// `BgJyaMegami_DetectLight`.
    fn detect_light(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.light_timer += 1;
            self.collider.base.ac_flags &= !AC_HIT;
            if play.gameplay_frames.is_multiple_of(4) {
                // BgJyaMegami_SetupSpawnEffect.
                let chance = (self.crumble_index as f32 * 0.04) + 0.05;
                for p in &PIECES_INIT {
                    if play.rand.zero_one() < chance {
                        spawn_effect(play, self.actor.world_pos + p.pos + Vec3::Z * 15.0, Vec3::new(0.0, 0.0, 0.8), 1, 0);
                    }
                }
            }
            self.actor.play_sfx_flagged(NA_SE_EV_FACE_CRUMBLE_SLOW - SFX_FLAG);
        } else if self.light_timer > 0 {
            self.light_timer -= 1;
        }
        if self.light_timer > 40 {
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            // BgJyaMegami_SetupExplode.
            self.action = Action::Explode;
            for (p, init) in self.pieces.iter_mut().zip(&PIECES_INIT) {
                p.pos = self.actor.world_pos;
                p.vel.x = init.vel_x;
            }
            self.explosion_timer = 0;
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 100, NA_SE_EV_FACE_EXPLOSION);
            let me = me(play, &self.actor);
            play.onepoint_cutscene_init(3440, -99, me, CAM_ID_MAIN);
        } else {
            self.crumble_index = (self.light_timer / 8).min(4);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }

    /// `BgJyaMegami_Explode`.
    fn explode(&mut self, play: &mut PlayState) {
        let wp = self.actor.world_pos;
        self.explosion_timer += 1;
        let timer = self.explosion_timer;
        if timer == 30 {
            play.sfx_source_play_sfx_at_fixed_world_pos(wp, 100, NA_SE_EV_FACE_BREAKDOWN);
        }
        for (p, init) in self.pieces.iter_mut().zip(&PIECES_INIT) {
            if timer > init.delay {
                p.vel.y = (p.vel.y - 0.6).max(-18.0);
                p.vel.x *= 0.995;
                p.pos.x += p.vel.x;
                p.pos.y += p.vel.y;
                p.rot_x = p.rot_x.wrapping_add(init.rot_vel_x);
                p.rot_y = p.rot_y.wrapping_add(init.rot_vel_y);
                if play.rand.zero_one() < 0.067 {
                    spawn_effect(play, p.pos + init.pos + Vec3::Z * 10.0, p.vel, 3, 2);
                }
            } else if timer == init.delay {
                spawn_effect(play, p.pos + init.pos + Vec3::Z * 10.0, p.vel, 4, 2);
            }
        }
        if timer % 4 == 0 && timer < 80 && timer > 40 {
            let x = ((play.rand.zero_one() - 0.5) * 90.0) + wp.x;
            let y = (wp.y - (play.rand.zero_one() * 80.0)) - 20.0;
            let z = wp.z - (play.rand.zero_one() - 0.5) * 50.0;
            spawn_effect(play, Vec3::new(x, y, z), Vec3::ZERO, 1, 0);
        }
        if timer < PIECES_INIT.len() as i16 {
            func_80033480(play, wp - Vec3::Y * 60.0, 100.0, 1, 150, 100, 1);
        }
        if timer == 60 {
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
        }
        if timer >= 100 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for BgJyaMegami {
    actor_base!();
    dyna_base!();

    /// `BgJyaMegami_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::DetectLight => self.detect_light(play),
            Action::Explode => self.explode(play),
        }
    }

    /// `BgJyaMegami_Draw`'s `Collider_UpdateSpheres`.
    fn draw_update(&mut self, _play: &mut PlayState) {
        self.collider.update_spheres(0, &model_matrix(&self.actor));
    }

    /// `BgJyaMegami_Draw`: `_DrawFace` or `_DrawExplode`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.action == Action::DetectLight {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&face_bake(self.crumble_index as usize))), actor_draw_matrix(rs)));
            return;
        }
        for (i, (p, init)) in self.pieces.iter().zip(&PIECES_INIT).enumerate() {
            let at = p.pos + init.pos;
            let mut m = MtxF::set_translate(at.x, at.y, at.z);
            m.rotate_y(binang_to_rad(p.rot_y));
            m.rotate_x(binang_to_rad(p.rot_x));
            m.scale(0.1, 0.1, 0.1);
            m.translate(init.pos.x * -10.0, init.pos.y * -10.0, init.pos.z * -10.0);
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, &format!("gMegamiPiece{}DL", i + 1))), m.to_mat4()));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
