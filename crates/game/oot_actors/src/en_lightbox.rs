//! `En_Lightbox` (`ovl_En_Lightbox/z_en_lightbox.c`): a box Link can pick up and throw, with a DynaPoly
//! collision he can stand on (`object_lightbox_Col_001F10`), in four sizes.
//!
//! Its slowing and its bounce are debug registers' (`IREG(57)` to `IREG(60)`), 0 in the game: thrown,
//! **it never slows down**, in the air or on the ground, until it meets a wall (0.7 of its speed kept,
//! `NA_SE_EV_BOMB_BOUND`, turned to the wall's yaw), and it lands without a bounce, with the same
//! sound.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: `size` (the whole params): 0 to 3 the scale, any other the actor's 0.01.
//! **Flags**: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::NA_SE_EV_BOMB_BOUND;
use oot_game::get_item::{actor_has_parent, offer_pick_up};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;

use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_EN_LIGHTBOX` (`actor_table.h`: 0x007C).
pub const ACTOR_EN_LIGHTBOX: i16 = 0x007C;
pub const OBJECT: &str = "object_lightbox";

/// `En_Lightbox_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_LIGHTBOX, name: "En_Lightbox", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// The whole params: the size.
pub const SIZE: Field = Field::whole("size", Kind::Named(&[(0, "scale 0.025"), (1, "scale 0.05"), (2, "scale 0.075"), (3, "scale 0.1")]), "how big (any other value: 0.01)");

/// En_Lightbox's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[SIZE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `IREG(57)`, `IREG(58)`: the speed lost a frame, in hundredths, in the air and on the ground;
/// `IREG(59)`: the fall it bounces from; `IREG(60)`: how much of it is kept. Debug registers, 0.
const IREG_57: f32 = 0.0;
const IREG_58: f32 = 0.0;
const IREG_59: f32 = 0.0;
const IREG_60: f32 = 0.0;

pub struct EnLightbox {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `dyna.unk_162`: in someone's hands.
    pub carried: bool,
}

impl EnLightbox {
    /// `EnLightbox_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        match SIZE.get(actor.params) {
            0 => actor.scale = Vec3::splat(0.025),
            1 => actor.scale = Vec3::splat(0.05),
            2 => actor.scale = Vec3::splat(0.075),
            3 => actor.scale = Vec3::splat(0.1),
            _ => {}
        }
        actor.focus_pos = actor.world_pos;
        actor.col_chk_info.cyl_radius = 30;
        actor.col_chk_info.cyl_height = 50;
        actor.shape_init(0.0, ShadowDraw::Circle, 6.0);
        // ATTENTION_RANGE_0.
        actor.target_mode = 0;
        actor.gravity = -2.0;
        let bg = set_bg_actor(play, &actor, OBJECT, "object_lightbox_Col_001F10", 0);
        Box::new(EnLightbox { actor, bg, carried: false })
    }

    /// `EnLightbox_Update` with it out of anyone's hands.
    fn on_its_own(&mut self, play: &mut PlayState) {
        let a = &mut self.actor;
        if a.speed_xz != 0.0 && a.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            // (world.rot.y + wallYaw) - world.rot.y.
            a.world_rot.y = a.wall_yaw;
            audio_play_actor_sfx2(play, NA_SE_EV_BOMB_BOUND);
            a.speed_xz *= 0.7;
            a.bg_check_flags &= !BGCHECKFLAG_WALL;
        }
        if a.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
            step_to_f(&mut a.speed_xz, 0.0, IREG_57 / 100.0);
        } else {
            step_to_f(&mut a.speed_xz, 0.0, IREG_58 / 100.0);
            if a.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 && a.velocity.y < IREG_59 / 100.0 {
                audio_play_actor_sfx2(play, NA_SE_EV_BOMB_BOUND);
                a.velocity.y *= IREG_60 / 100.0;
                a.bg_check_flags &= !BGCHECKFLAG_GROUND;
            } else {
                offer_pick_up(play, &self.actor);
            }
        }
    }
}

impl ActorImpl for EnLightbox {
    actor_base!();

    /// `EnLightbox_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.carried {
            if !actor_has_parent(&self.actor) {
                self.carried = false;
            }
        } else if actor_has_parent(&self.actor) {
            self.carried = true;
        } else {
            self.on_its_own(play);
        }
        self.actor.move_forward();
        let (h, r) = (self.actor.col_chk_info.cyl_height as f32, self.actor.col_chk_info.cyl_radius as f32);
        self.actor.update_bg_check_info_of(&play.col, h, r, r, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4, Some(self.bg));
        self.actor.focus_pos = self.actor.world_pos;
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `EnLightbox_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "object_lightbox_DL_000B70", rs);
    }

    /// `EnLightbox_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
}
