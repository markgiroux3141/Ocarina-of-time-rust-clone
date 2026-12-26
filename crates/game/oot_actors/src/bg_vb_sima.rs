//! `Bg_Vb_Sima` (`ovl_Bg_Vb_Sima/z_bg_vb_sima.c`): the platform between the boss room's door and
//! Volvagia's island, a DynaPoly actor of `object_fd` (`gVolvagiaPlatformCol`,
//! `DYNA_TRANSFORM_POS`). `Boss_Fd`, its `parent`, says when (`platformSignal`): it stands
//! (`VBSIMA_STAND`), then sinks 1.5 a frame shaking as the intro films it (`VBSIMA_COLLAPSE`), lava
//! splashing off its three open edges, and is gone as he comes out (`VBSIMA_KILL`: at the first
//! frame of it, on a second try). In a room already cleared it stands for good.
//!
//! **@bug (game)**: its tilt `(s16)Math_SinS(..) * 0x37` casts the sine before it's scaled, so
//! it's 0 but where the sine is exactly 1 or -1: it only shakes along z.
//!
//! Placed nowhere: `Boss_Fd` spawns it, 100, at (680, -100, 0).
//!
//! **Params**: not read.
//! **Flags**: reads the room's clear flag (set: it stands).

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_math::{cos_s, sin_s, smooth_step_to_f};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::pack::{BakeBody, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{self, actor_base};
use crate::bg_mori_rakkatenjo::NA_SE_EV_BLOCKSINK;
use crate::boss_fd::{BossFd, COLOR_RED, COLOR_YELLOW, OBJECT, ember_accel, spawn_ember, upward, with_effects};

/// `ACTOR_BG_VB_SIMA` (`actor_table.h`).
pub const ACTOR_BG_VB_SIMA: i16 = 0x00AC;
pub const COLLISION: &str = "gVolvagiaPlatformCol";
pub const DL: &str = "gVolvagiaPlatformDL";
const BAKE: &str = "Bg_Vb_Sima/platform";

/// `BgVbSimaSignal`: `Boss_Fd`'s `platformSignal`.
pub const VBSIMA_STAND: u8 = 0;
pub const VBSIMA_COLLAPSE: u8 = 1;
pub const VBSIMA_KILL: u8 = 2;

/// `Bg_Vb_Sima_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_VB_SIMA, name: "Bg_Vb_Sima", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// The whole params: nothing reads them (100 as spawned).
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Bg_Vb_Sima's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema =
    ActorSchema { fields: &[UNUSED], flags: &[FlagUse::new(Flag::Clear).reads().note("Volvagia beaten: it stands")], todo: false, objects: &[], texts: &[] };

pub struct BgVbSima {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub shake_timer: i16,
}

/// Its mesh.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE.into(), object: OBJECT.into(), segments: vec![], prelude: vec![], body: BakeBody::DLists(vec![(OBJECT.into(), DL.into())]) }]
}

impl BgVbSima {
    /// `BgVbSima_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let bg = bg_mori::set_bg_actor(play, &actor, OBJECT, COLLISION, DYNA_TRANSFORM_POS);
        Box::new(BgVbSima { actor, bg, shake_timer: 0 })
    }

    /// The lava off its edges as it sinks: ten splashes, three embers each.
    fn splash(&self, play: &mut PlayState) {
        for _ in 0..10 {
            let (edge_x, edge_z) = if play.rand.zero_one() < 0.33 {
                (-80.0, play.rand.centered_float(160.0))
            } else {
                let z = if play.rand.zero_one() < 0.5 { -80.0 } else { 80.0 };
                (play.rand.centered_float(160.0), z)
            };
            let vel = Vec3::new(edge_x * 0.05, play.rand.zero_float(3.0) + 3.0, edge_z * 0.05);
            let accel = Vec3::new(vel.x, -0.3, vel.z);
            let pos = Vec3::new(self.actor.world_pos.x + edge_x, -80.0, self.actor.world_pos.z + edge_z);
            let scale = play.rand.zero_float(100.0) as i16 + 500;
            play.with_ss(|ss| ss.func_8002836c(pos, vel, accel, COLOR_YELLOW, COLOR_RED, scale, 10, 20));
            with_effects(play, self.actor.parent, |fx, rand| {
                for _ in 0..3 {
                    let ember_vel = Vec3::new(vel.x, rand.zero_float(5.0), vel.z);
                    let ember_accel = ember_accel(rand);
                    let ember_pos = upward(rand, 60.0, 40.0, 0.0) + pos;
                    let scale = (rand.zero_float(2.0) as i16 + 8) as f32;
                    spawn_ember(fx, rand, ember_pos, ember_vel, ember_accel, scale);
                }
            });
        }
    }
}

impl ActorImpl for BgVbSima {
    actor_base!();

    /// `BgVbSima_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.shake_timer = self.shake_timer.wrapping_add(1);
        if !play.flags.get_clear(play.room_ctx.cur.num) {
            let signal = self.actor.parent.and_then(|h| play.actors.downcast::<BossFd>(h)).map_or(VBSIMA_STAND, |b| b.platform_signal);
            let turned = |m: i32| (self.shake_timer as i32 * m) as i16;
            if signal == VBSIMA_COLLAPSE {
                smooth_step_to_f(&mut self.actor.world_pos.y, -1000.0, 1.0, 1.5, 0.0);
                self.actor.world_pos.z += 2.0 * cos_s(turned(0x8000));
                // @bug (game): the sine's whole part.
                self.actor.shape_rot.x = sin_s(turned(0x7000)) as i16 * 0x37;
                self.actor.shape_rot.z = sin_s(turned(0x5000)) as i16 * 0x37;
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCKSINK - SFX_FLAG);
            } else if signal == VBSIMA_KILL {
                self.actor.kill();
            }
            if signal != VBSIMA_STAND {
                self.splash(play);
            }
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgVbSima_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgVbSima_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        bg_mori::draw_opa(out, BAKE, rs);
    }
}
