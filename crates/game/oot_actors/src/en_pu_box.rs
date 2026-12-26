//! `En_Pu_box` (`ovl_En_Pu_Box/z_en_pu_box.c`): a stone cube Link pushes and pulls freely (not in steps,
//! as `Obj_Oshihiki`'s blocks), in four sizes: his push on its wall (`dyna.unk_150`, 2 or -2 a frame)
//! goes straight into its speed, up to 2.5, less 1 a frame, along his yaw, with
//! `NA_SE_EV_ROCK_SLIDE` while it moves.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: `size` (the whole params): 0 to 3 the scale, any other the actor's 0.01.
//! **Flags**: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_math::smooth_step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EV_ROCK_SLIDE, SFX_FLAG};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;

use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_EN_PU_BOX` (`actor_table.h`: 0x007D).
pub const ACTOR_EN_PU_BOX: i16 = 0x007D;
pub const OBJECT: &str = "object_pu_box";

/// `En_Pu_box_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_PU_BOX, name: "En_Pu_box", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// The whole params: the size.
pub const SIZE: Field = Field::whole("size", Kind::Named(&[(0, "scale 0.0025"), (1, "scale 0.005"), (2, "scale 0.0075"), (3, "scale 0.01")]), "how big (any other value: 0.01)");

/// En_Pu_box's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[SIZE], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct EnPubox {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl EnPubox {
    /// `EnPubox_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        match SIZE.get(actor.params) {
            0 => actor.scale = Vec3::splat(0.0025),
            1 => actor.scale = Vec3::splat(0.005),
            2 => actor.scale = Vec3::splat(0.0075),
            3 => actor.scale = Vec3::splat(0.01),
            _ => {}
        }
        actor.col_chk_info.cyl_radius = 20;
        actor.col_chk_info.cyl_height = 50;
        actor.culling_volume_downward = 1200.0;
        actor.culling_volume_scale = 720.0;
        actor.shape_init(0.0, ShadowDraw::Circle, 6.0);
        // ATTENTION_RANGE_1.
        actor.target_mode = 1;
        actor.gravity = -2.0;
        let bg = set_bg_actor(play, &actor, OBJECT, "gBlockMediumCol", 0);
        Box::new(EnPubox { actor, bg })
    }
}

impl ActorImpl for EnPubox {
    actor_base!();

    /// `EnPubox_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.speed_xz += play.col.dyna.unk_150(self.bg);
        self.actor.world_rot.y = play.col.dyna.unk_158(self.bg);
        self.actor.speed_xz = self.actor.speed_xz.clamp(-2.5, 2.5);
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 1.0, 0.0);
        if self.actor.speed_xz != 0.0 {
            audio_play_actor_sfx2(play, NA_SE_EV_ROCK_SLIDE - SFX_FLAG);
        }
        play.col.dyna.func_8002DF90(self.bg);
        self.actor.move_forward();
        let (h, r) = (self.actor.col_chk_info.cyl_height as f32, self.actor.col_chk_info.cyl_radius as f32);
        self.actor.update_bg_check_info_of(&play.col, h, r, r, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4, Some(self.bg));
        self.actor.focus_pos = self.actor.world_pos;
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `EnPubox_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gBlockMediumDL", rs);
    }

    /// `EnPubox_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
}
