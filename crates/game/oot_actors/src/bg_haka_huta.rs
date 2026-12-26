//! `Bg_Haka_Huta` (`ovl_Bg_Haka_Huta/z_bg_haka_huta.c`): a coffin's lid in the Bottom of the Well,
//! `gBotwCoffinLidCol`/`DL` of `object_hakach_objects`.
//!
//! Its switch flag set (the torches of room 2 lit), one-point 6001 shows it, it creeps 4 to the
//! side for 25 frames, slides on to 24 in dust (`func_8002829C`) for 37, tips over its edge in six
//! frames with a quake (`func_8087D720`) and lies there. With it, by `unk_16A`: 2, two Fire Keese; 1, a
//! Gibdo rising from it. Set at init: it's off, with nothing in it.
//!
//! The whole overlay is ported.
//!
//! The original's: the Bottom of the Well's room 2: 0x020E, 0x000F, 0x0110, 0x0211, 0x0212.
//!
//! Params: `switchFlag` bits 0 to 7; `unk_16A` bits 8 to 15.
//! Flags: reads switch flag `switchFlag`.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::{binang_to_rad, cos_s, sin_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::NA_SE_EV_COFFIN_CAP_BOUND;
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;
use oot_game::sys_matrix::MtxF;

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::en_firefly::ACTOR_EN_FIREFLY;
use crate::en_rd::ACTOR_EN_RD;
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_HUTA` (`actor_table.h`: 0x00BD).
pub const ACTOR_BG_HAKA_HUTA: i16 = 0x00BD;
pub const ONEPOINT_COFFIN: i16 = 6001;
/// `REDEAD_TYPE_GIBDO_RISING_OUT_OF_COFFIN` (-3), as the `u8` it's spawned with.
pub const GIBDO_RISING_OUT_OF_COFFIN: i16 = 0xFD;

/// `Bg_Haka_Huta_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HAKA_HUTA, name: "Bg_Haka_Huta", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT_WELL, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 8, Kind::SwitchFlag, "opens it; set at init, it's off");
pub const UNK_16A: Field = Field::params("unk_16A", 8, 8, Kind::Named(&[(0, "nothing"), (1, "a Gibdo"), (2, "two Fire Keese")]), "what comes out of the coffin");

/// Bg_Haka_Huta's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, UNK_16A],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("the lid comes off; off at init if it's set")],
    todo: false,
    objects: &[ObjectNeed::new("object_firefly").when("unk_16A", &[2]), ObjectNeed::new("object_rd").when("unk_16A", &[1])],
    texts: &[],
};

/// `D_8087D964`: the axis it tips about.
const D_8087D964: Vec3 = Vec3::new(0.03258, 0.3258, -0.9449);

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaHuta_SpawnEnemies`.
    SpawnEnemies,
    /// `BgHakaHuta_Open`.
    Open,
    /// `BgHakaHuta_SlideOpen`.
    SlideOpen,
    /// `func_8087D720`: tipping.
    Tip,
    /// `BgHakaHuta_DoNothing`.
    DoNothing,
}

pub struct BgHakaHuta {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub unk_16a: i16,
    pub counter: i16,
}

impl BgHakaHuta {
    /// `BgHakaHuta_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT_WELL, "gBotwCoffinLidCol", DYNA_TRANSFORM_POS);
        let unk_16a = UNK_16A.get(actor.params);
        let open = play.flags.get_switch(SWITCH_FLAG.value(actor.params));
        Box::new(BgHakaHuta { actor, bg, action: if open { Action::Tip } else { Action::SpawnEnemies }, unk_16a, counter: if open { -1 } else { 0 } })
    }

    /// Which way it slides.
    fn side(&self) -> f32 {
        if self.actor.world_rot.y == 0 { 1.0 } else { -1.0 }
    }

    /// `BgHakaHuta_SpawnDust`.
    fn spawn_dust(&self, play: &mut PlayState) {
        let side = self.side();
        let a = &self.actor;
        let velocity = Vec3::new(-0.5 * side, 0.0, 0.0);
        let x_pos_offset = (50.0 - ((a.world_pos.x - a.home_pos.x) * side)) * side;
        for i in 0..4 {
            let z = a.world_pos.z + if i >= 2 { 120.0 * side } else { 0.0 };
            let pos = Vec3::new(a.home_pos.x - (play.rand.zero_one() * x_pos_offset), a.world_pos.y, z);
            let scale = ((play.rand.zero_one() * 10.0) + 50.0) as i16;
            play.with_ss(|s| s.func_8002829c(pos, velocity, Vec3::ZERO, [30, 20, 50, 255], [0, 0, 0, 255], scale, 0xA));
        }
    }

    /// `BgHakaHuta_PlaySfx`: at the coffin's foot.
    fn play_sfx(&self, play: &mut PlayState, sfx: u16) {
        let pos = self.actor.world_pos + Vec3::Z * if self.actor.shape_rot.y == 0 { 120.0 } else { -120.0 };
        play.sfx_source_play_sfx_at_fixed_world_pos(pos, 30, sfx);
    }

    /// `from`, 25 across the coffin, `along` down it, `down` under.
    fn inside(&self, from: Vec3, along: f32, down: f32) -> Vec3 {
        let (sin, cos) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        Vec3::new(from.x + (-25.0) * cos + sin * along, from.y - down, from.z - (-25.0) * sin + cos * along)
    }

    /// `BgHakaHuta_SpawnEnemies`.
    fn spawn_enemies(&mut self, play: &mut PlayState) {
        if !play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) || play.player_in_cs_mode() {
            return;
        }
        self.counter = 25;
        self.action = Action::Open;
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(ONEPOINT_COFFIN, 999, me, CAM_ID_MAIN);
        let yaw = self.actor.shape_rot.y;
        if self.unk_16a == 2 {
            for (along, yaw) in [(40.0, yaw.wrapping_add(i16::MIN)), (80.0, yaw)] {
                let _ = play.actor_spawn(ACTOR_EN_FIREFLY, self.inside(self.actor.world_pos, along, 10.0), [0, yaw, 0], 2);
            }
        } else if self.unk_16a == 1 {
            let _ = play.actor_spawn(ACTOR_EN_RD, self.inside(self.actor.home_pos, 100.0, 40.0), [0, yaw, 0], GIBDO_RISING_OUT_OF_COFFIN);
        }
    }

    /// `DECR(counter)`.
    fn decr(&mut self) -> i16 {
        if self.counter != 0 {
            self.counter -= 1;
        }
        self.counter
    }

    /// `func_8087D720`.
    fn tip(&mut self, play: &mut PlayState) {
        self.counter += 1;
        if self.counter == 6 {
            self.action = Action::DoNothing;
            let i = play.quake_request(CAM_ID_NONE, QUAKE_TYPE_3);
            play.quake_set_speed(i, 0x7530);
            play.quake_set_perturbations(i, 4, 0, 0, 0);
            play.quake_set_duration(i, 2);
        } else if self.counter == 0 {
            self.counter = 6;
            self.action = Action::DoNothing;
        }
        let edge = Vec3::X * (self.counter as f32 + 24.0).min(30.0);
        let tipped = MtxF::rotate_axis(self.counter as f32 * (191.0 * std::f32::consts::PI / 3750.0), D_8087D964).to_mat4();
        let m = MtxF::from_mat4(Mat4::from_rotation_y(binang_to_rad(self.actor.world_rot.y)) * tipped);
        self.actor.world_pos = self.actor.home_pos + m.mult_vec3f(edge);
        let [x, y, z] = m.to_yxz_rot_s(false);
        self.actor.shape_rot = Rot { x, y, z };
    }
}

impl ActorImpl for BgHakaHuta {
    actor_base!();
    dyna_base!();

    /// `BgHakaHuta_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SpawnEnemies => self.spawn_enemies(play),
            Action::Open => {
                let left = self.decr();
                let to = self.actor.home_pos.x + 4.0 * self.side();
                step_to_f(&mut self.actor.world_pos.x, to, 2.0);
                if left == 0 {
                    self.counter = 37;
                    self.play_sfx(play, NA_SE_EV_COFFIN_CAP_OPEN);
                    self.action = Action::SlideOpen;
                }
            }
            Action::SlideOpen => {
                let left = self.decr();
                let to = self.actor.home_pos.x + 24.0 * self.side();
                if !step_to_f(&mut self.actor.world_pos.x, to, 0.5) {
                    self.spawn_dust(play);
                }
                if left == 0 {
                    self.play_sfx(play, NA_SE_EV_COFFIN_CAP_BOUND);
                    self.action = Action::Tip;
                }
            }
            Action::Tip => self.tip(play),
            Action::DoNothing => {}
        }
    }

    /// `BgHakaHuta_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, OBJECT_WELL, "gBotwCoffinLidDL", rs);
    }
}
