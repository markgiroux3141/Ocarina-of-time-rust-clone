//! `En_Syateki_Niw` (`ovl_En_Syateki_Niw/z_en_syateki_niw.c`): the minigames' hopping cucco: the
//! Bombchu Bowling Alley's, in the way of the bombchus, and one for the shooting gallery that the
//! game never uses.
//!
//! The original places one, in Kakariko Village's (`spot01`) layer 4 (the Nocturne of Shadow's
//! cutscene) at (-872, 0, 405), params 1. The Bowling Alley's two are spawned by its lady
//! (`En_Bom_Bowl_Man`, params 1), who then writes their `scale` and their collider's size: (60, -60,
//! -430) at 0.01, 16 by 46, and (0, -120, -620) at 0.03, 36 by 56. Nothing places or spawns params 0.
//!
//! - **About its place** (`EnSyatekiNiw_Default`): up to 8 hops towards a point 50 to 75 off in x
//!   and 30 to 45 in z (the gallery's: 100 to 150 each, kept between -150 and 150, -60 and -40), then
//!   up to 30 frames' rest, pecking; a cluck each 300 frames.
//! - **Hit in the alley** (`SYATEKI_MINIGAME_ALLEY`: any of Player's weapons): a cry, 20 feathers
//!   asked for (there's room for 5) and 100 frames black with soot, smoking, its head and wings
//!   still.
//! - **Hit in the gallery** (`SYATEKI_MINIGAME_ARCHERY`, only while `shootingGalleryStatus` isn't 0):
//!   a cry, feathers, and it comes for Link, frozen where he stands (`EnSyatekiNiw_Archery`): hops
//!   weaving to him, over the counter, walks up, looks at him, crows, and with Link's cry the scene
//!   starts over.
//! - `EnSyatekiNiw_SetupRemove` and `EnSyatekiNiw_Remove`: running off the screen. Nothing starts
//!   them.
//!
//! The whole overlay is ported. Its meshes are En_Niw's bakes (docs/adr/0012-actor-bakes.md).
//!
//! **@bug (game)**: the alley's takes its size from `scale`, which only the bowling lady sets:
//! Kakariko's has 0 and is never seen, only heard.
//! **@bug (game)**: a feather falling faster than 0.5 is sent up at 0.5 (`vel.y = 0.5f`, for -0.5):
//! they bob.
//!
//! Params: `params` whole (`EnSyatekiMinigame`: 0, or any negative, the shooting gallery's, 1 the
//! Bowling Alley's).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::SfxPos;
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::TIMER_STATE_OFF;
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, SkelAnimeStd};
use oot_game::target::actor_screen_pos;
use oot_game::transition::TRANS_TRIGGER_START;

use crate::en_niw::{self, OBJECT};

/// `ACTOR_EN_SYATEKI_NIW` (`actor_table.h`: 0x0143).
pub const ACTOR_EN_SYATEKI_NIW: i16 = 0x0143;

/// `En_Syateki_Niw_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_SYATEKI_NIW, name: "En_Syateki_Niw", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `EnSyatekiMinigame`.
pub const SYATEKI_MINIGAME_ARCHERY: i16 = 0;
pub const SYATEKI_MINIGAME_ALLEY: i16 = 1;

/// `minigameType`.
pub const MINIGAME: Field =
    Field::whole("params", Kind::Named(&[(0, "SYATEKI_MINIGAME_ARCHERY: the shooting gallery's (unused)"), (1, "SYATEKI_MINIGAME_ALLEY: the Bombchu Bowling Alley's")]), "whose cucco (a negative one: the shooting gallery's)");

/// En_Syateki_Niw's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[MINIGAME], flags: &[], todo: false, objects: &[], texts: &[] };

/// `ATTENTION_RANGE_1`.
const ATTENTION_RANGE_1: u8 = 1;
/// `SCREEN_WIDTH`, `SCREEN_HEIGHT`.
const SCREEN_WIDTH: i16 = 320;
const SCREEN_HEIGHT: i16 = 240;
/// `EN_SYATEKI_NIW_EFFECT_COUNT`.
pub const EN_SYATEKI_NIW_EFFECT_COUNT: usize = 5;

// Sound effects (`sfx/environmentbank_table.h`, `voicebank_table.h`).
pub const NA_SE_EV_CHICKEN_CRY_N: u16 = 0x2811;
pub const NA_SE_EV_CHICKEN_CRY_A: u16 = 0x2812;
pub const NA_SE_EV_CHICKEN_CRY_M: u16 = 0x2813;
pub const NA_SE_VO_LI_DOWN: u16 = 0x680B;

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT5, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 10, height: 20, y_shift: 4, pos: [0; 3] },
};

/// `EnSyatekiNiwEffect`: a feather.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnSyatekiNiwEffect {
    pub state: u8,
    pub pos: Vec3,
    pub vel: Vec3,
    pub accel: Vec3,
    pub lifespan: i16,
    pub rot_pulse: i16,
    pub scale: f32,
    pub rot: f32,
    pub timer: u8,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SetupDefault,
    Default,
    SetupArchery,
    Archery,
    ExitArchery,
    /// Never set by the game.
    SetupRemove,
    Remove,
}

pub struct EnSyatekiNiw {
    pub actor: Actor,
    /// Never updated: `gCuccoAnim`'s first frame.
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub anim: Anim,
    pub action: Action,
    pub peck_timer: i16,
    /// Set beside `peck_timer`, never read.
    pub timer1: i16,
    pub flap_timer: i16,
    pub archery_timer: i16,
    pub hop_timer: i16,
    pub movement_timer: i16,
    /// Black with soot, smoking.
    pub soot_timer: i16,
    pub cluck_timer: i16,
    pub head_rot_x_target: f32,
    pub right_wing_rot_target: Vec3,
    pub left_wing_rot_target: Vec3,
    /// Set, never read.
    pub unk_archery_float: f32,
    /// Counts up, never read.
    pub lifetime: i16,
    pub head_rot_x_state: i16,
    /// Set to 0, never read.
    pub unk_290: i16,
    pub wings_rot_state: i16,
    pub target_pos_timer: i16,
    pub archery_animation_type: i16,
    pub rot_y_flip: i16,
    pub archery_state: i16,
    /// Hit in the shooting gallery.
    pub is_falling: bool,
    pub minigame_type: i16,
    pub spawn_feathers: bool,
    pub left_wing_rot: Vec3,
    pub right_wing_rot: Vec3,
    pub head_rot: Vec3,
    pub pos_rot_step: Vec3,
    /// Never set: 0.
    pub focus_y_offset: f32,
    pub remove_state_yaw: f32,
    pub init_pos: Vec3,
    pub target_pos: Vec3,
    /// The alley's size, `En_Bom_Bowl_Man`'s to set once it's spawned.
    pub scale: f32,
    /// Hit in the alley; never read.
    pub unk_alley_hit_byte: u8,
    /// The alley's two are given their own size, too.
    pub collider: ColliderCylinder,
    pub effects: [EnSyatekiNiwEffect; EN_SYATEKI_NIW_EFFECT_COUNT],
}

/// `(s16)f`: a float to `s16` as the MIPS does it (truncated to `s32`, the low 16 bits).
fn f_to_s16(f: f32) -> i16 {
    f as i32 as i16
}

impl EnSyatekiNiw {
    /// `EnSyatekiNiw_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no pack")).and_then(|a| Ok((a.skeleton(OBJECT, "gCuccoSkel")?, a.animation(OBJECT, "gCuccoAnim")?)));
        let (skeleton, anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Syateki_Niw: {e:#}");
                let mut a = actor;
                a.kill();
                return oot_game::spawn::Placeholder::init(a, play);
            }
        };
        let mut this = EnSyatekiNiw {
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anim.clone())),
            skeleton,
            anim,
            action: Action::SetupDefault,
            peck_timer: 0,
            timer1: 0,
            flap_timer: 0,
            archery_timer: 0,
            hop_timer: 0,
            movement_timer: 0,
            soot_timer: 0,
            cluck_timer: 0,
            head_rot_x_target: 0.0,
            right_wing_rot_target: Vec3::ZERO,
            left_wing_rot_target: Vec3::ZERO,
            unk_archery_float: 0.0,
            lifetime: 0,
            head_rot_x_state: 0,
            unk_290: 0,
            wings_rot_state: 0,
            target_pos_timer: 0,
            archery_animation_type: 0,
            rot_y_flip: 0,
            archery_state: 0,
            is_falling: false,
            minigame_type: 0,
            spawn_feathers: false,
            left_wing_rot: Vec3::ZERO,
            right_wing_rot: Vec3::ZERO,
            head_rot: Vec3::ZERO,
            pos_rot_step: Vec3::ZERO,
            focus_y_offset: 0.0,
            remove_state_yaw: 0.0,
            init_pos: Vec3::ZERO,
            target_pos: Vec3::ZERO,
            scale: 0.0,
            unk_alley_hit_byte: 0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            effects: Default::default(),
            actor,
        };
        let a = &mut this.actor;
        // sInitChain.
        a.target_mode = ATTENTION_RANGE_1;
        a.gravity = -1.0;
        a.target_arrow_offset = 0.0;
        a.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        a.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 25.0);

        this.minigame_type = MINIGAME.get(a.params) as i16;
        if this.minigame_type < 0 {
            this.minigame_type = SYATEKI_MINIGAME_ARCHERY;
        }
        if this.minigame_type != SYATEKI_MINIGAME_ARCHERY {
            a.col_chk_info.mass = MASS_IMMOVABLE;
        }
        a.scale = Vec3::splat(0.01);

        this.init_pos = a.world_pos;
        this.target_pos = a.world_pos;
        Box::new(this)
    }

    /// `EnSyatekiNiw_UpdateRotations`: the head and wings, by `animation_type` (0 pecking, 1
    /// hopping, 2 and 3 flapping, 4 still, 5 half open).
    fn update_rotations(&mut self, play: &mut PlayState, animation_type: i16) {
        if self.peck_timer == 0 {
            self.head_rot_x_target = if animation_type == 0 { 0.0 } else { -10000.0 };
            self.head_rot_x_state = self.head_rot_x_state.wrapping_add(1);
            self.peck_timer = 3;
            if self.head_rot_x_state & 1 == 0 {
                self.head_rot_x_target = 0.0;
                if animation_type == 0 {
                    self.peck_timer = play.rand.zero_float(30.0) as i16;
                }
            }
        }

        if self.flap_timer == 0 {
            self.wings_rot_state = self.wings_rot_state.wrapping_add(1) & 1;
            let up = self.wings_rot_state == 0;
            let (left, right) = (&mut self.left_wing_rot_target, &mut self.right_wing_rot_target);
            match animation_type {
                0 => {
                    left.x = 0.0;
                    right.x = 0.0;
                }
                1 => {
                    self.flap_timer = 3;
                    let x = if up { 0.0 } else { 7000.0 };
                    left.x = x;
                    right.x = x;
                }
                2 => {
                    self.flap_timer = 2;
                    let to = Vec3::new(-10000.0, if up { 8000.0 } else { 25000.0 }, 6000.0);
                    *left = to;
                    *right = to;
                }
                3 => {
                    self.flap_timer = 2;
                    let y = if up { 3000.0 } else { 10000.0 };
                    left.y = y;
                    right.y = y;
                }
                4 => {
                    self.timer1 = 5;
                    self.peck_timer = 5;
                }
                5 => {
                    self.flap_timer = 5;
                    let y = if up { 10000.0 } else { 14000.0 };
                    left.y = y;
                    right.y = y;
                }
                _ => {}
            }
        }

        if self.head_rot_x_target != self.head_rot.x {
            approach_f(&mut self.head_rot.x, self.head_rot_x_target, 0.5, 4000.0);
        }
        for (rot, to) in [(&mut self.left_wing_rot, self.left_wing_rot_target), (&mut self.right_wing_rot, self.right_wing_rot_target)] {
            for i in 0..3 {
                if to[i] != rot[i] {
                    approach_f(&mut rot[i], to[i], 0.8, 7000.0);
                }
            }
        }
    }

    /// `Animation_Change(&gCuccoAnim, 1.0f, 0.0f, lastFrame, ANIMMODE_LOOP, -10.0f)`.
    fn change_anim(&mut self) {
        let last = self.anim.last_frame();
        self.skel.change(self.anim.clone(), 1.0, 0.0, last, ANIMMODE_LOOP, -10.0);
    }

    /// `EnSyatekiNiw_SetupDefault`.
    fn setup_default(&mut self) {
        self.change_anim();
        if self.minigame_type != SYATEKI_MINIGAME_ARCHERY {
            self.actor.scale = Vec3::splat(self.scale);
        }
        self.action = Action::Default;
    }

    /// `Rand_CenteredFloat(range)`, `least` further from 0.
    fn offset(play: &mut PlayState, range: f32, least: f32) -> f32 {
        let f = play.rand.centered_float(range);
        if f < 0.0 { f - least } else { f + least }
    }

    /// `EnSyatekiNiw_Default`: about its place, or black with soot.
    fn default(&mut self, play: &mut PlayState) {
        if self.is_falling && self.minigame_type == SYATEKI_MINIGAME_ARCHERY && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.is_falling = false;
            self.action = Action::SetupArchery;
            return;
        }

        let mut animation_type = 0;
        if self.movement_timer == 0 && self.hop_timer == 0 {
            self.target_pos_timer = self.target_pos_timer.wrapping_add(1);
            if self.target_pos_timer >= 8 {
                self.movement_timer = play.rand.zero_float(30.0) as i16;
                self.target_pos_timer = play.rand.zero_float(3.99) as i16;
                match self.minigame_type {
                    SYATEKI_MINIGAME_ARCHERY => {
                        let x = Self::offset(play, 100.0, 100.0);
                        let z = Self::offset(play, 100.0, 100.0);
                        self.target_pos.x = (self.init_pos.x + x).clamp(-150.0, 150.0);
                        self.target_pos.z = (self.init_pos.z + z).clamp(-60.0, -40.0);
                    }
                    SYATEKI_MINIGAME_ALLEY => {
                        let x = Self::offset(play, 50.0, 50.0);
                        let z = Self::offset(play, 30.0, 30.0);
                        self.target_pos.x = self.init_pos.x + x;
                        self.target_pos.z = self.init_pos.z + z;
                    }
                    _ => {}
                }
            } else {
                self.hop_timer = 4;
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    self.actor.velocity.y = 2.5;
                    if play.rand.zero_float(10.0) < 1.0 && self.minigame_type == SYATEKI_MINIGAME_ARCHERY {
                        self.hop_timer = 12;
                        self.actor.velocity.y = 10.0;
                    }
                }
            }
        }

        if self.hop_timer != 0 {
            animation_type = 1;
            approach_f(&mut self.actor.world_pos.x, self.target_pos.x, 1.0, self.pos_rot_step.y);
            approach_f(&mut self.actor.world_pos.z, self.target_pos.z, 1.0, self.pos_rot_step.y);
            approach_f(&mut self.pos_rot_step.y, 3.0, 1.0, 0.3);
            let mut x = self.target_pos.x - self.actor.world_pos.x;
            let mut z = self.target_pos.z - self.actor.world_pos.z;
            if x.abs() < 10.0 {
                x = 0.0;
            }
            if z.abs() < 10.0 {
                z = 0.0;
            }
            if x == 0.0 && z == 0.0 {
                self.hop_timer = 0;
                self.target_pos_timer = 7;
            }
            smooth_step_to_s(&mut self.actor.world_rot.y, rad_to_binang_trunc(f_atan2f(x, z)), 3, f_to_s16(self.pos_rot_step.z), 0);
            approach_f(&mut self.pos_rot_step.z, 10000.0, 1.0, 1000.0);
        }

        if self.soot_timer == 0 {
            self.update_rotations(play, animation_type);
        } else if play.gameplay_frames % 4 == 0 {
            let vel = Vec3::new(0.0, play.rand.centered_float(5.0), 0.0);
            let pos = self.actor.world_pos;
            play.with_ss(|s| s.func_8002836c(pos, vel, Vec3::new(0.0, 0.2, 0.0), [0, 0, 0, 255], [0, 0, 0, 255], 600, 40, 30));
        }
    }

    /// `EnSyatekiNiw_SetupArchery`: its wings out.
    fn setup_archery(&mut self) {
        self.change_anim();
        self.unk_archery_float = -10000.0;
        self.right_wing_rot = Vec3::new(-10000.0, 10000.0, 6000.0);
        self.right_wing_rot_target.x = -10000.0;
        self.right_wing_rot_target.z = 6000.0;
        self.left_wing_rot = Vec3::new(-10000.0, -10000.0, 6000.0);
        self.left_wing_rot_target.x = -10000.0;
        self.left_wing_rot_target.z = 6000.0;
        self.action = Action::Archery;
    }

    /// `EnSyatekiNiw_Archery`: coming for Link.
    fn archery(&mut self, play: &mut PlayState) {
        let Some(player) = play.player.and_then(|h| play.actors.actor_mut(h)) else { return };
        player.freeze_timer = 10;
        let player_pos = player.world_pos;
        let mut rot_y_target_offset = 0.0;
        match self.archery_state {
            0 => {
                self.archery_animation_type = 2;
                self.pos_rot_step.y = 0.0;
                self.archery_state = 1;
            }
            1 => {
                self.actor.speed_xz = 2.0;
                if self.hop_timer == 0 {
                    self.hop_timer = 3;
                    self.actor.velocity.y = 3.5;
                }
                if self.archery_timer == 0 {
                    self.rot_y_flip = self.rot_y_flip.wrapping_add(1) & 1;
                    self.archery_timer = 5;
                }
                rot_y_target_offset = if self.rot_y_flip == 0 { 5000.0 } else { -5000.0 };
                if self.actor.world_pos.z > 100.0 {
                    self.actor.speed_xz = 2.0;
                    self.actor.gravity = -0.3;
                    self.actor.velocity.y = 5.0;
                    self.archery_state = 2;
                }
            }
            2 => {
                if player_pos.z - 40.0 < self.actor.world_pos.z {
                    self.actor.speed_xz = 0.0;
                }
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && self.actor.world_pos.z > 110.0 {
                    self.actor.velocity.y = 0.0;
                    self.actor.gravity = 0.0;
                    self.left_wing_rot_target.z = 0.0;
                    self.right_wing_rot_target.z = 0.0;
                    self.right_wing_rot_target.y = 0.0;
                    self.left_wing_rot_target.y = 0.0;
                    self.unk_archery_float = 0.0;
                    self.actor.speed_xz = 0.5;
                    self.timer1 = 0;
                    self.peck_timer = 0;
                    self.unk_290 = 0;
                    self.head_rot_x_state = 0;
                    self.archery_animation_type = 1;
                    self.archery_state = 3;
                }
            }
            3 => {
                if player_pos.z - 50.0 < self.actor.world_pos.z {
                    self.actor.speed_xz = 0.0;
                    self.cluck_timer = 60;
                    self.archery_timer = 20;
                    self.head_rot_x_target = 10000.0;
                    self.archery_state = 4;
                }
            }
            4 => {
                if self.archery_timer == 0 {
                    self.archery_animation_type = 4;
                    self.head_rot_x_target = 5000.0;
                    self.left_wing_rot_target = Vec3::new(0.0, 14000.0, 0.0);
                    self.right_wing_rot_target = Vec3::new(0.0, 14000.0, 0.0);
                    audio_play_actor_sfx2(play, NA_SE_EV_CHICKEN_CRY_M);
                    self.archery_timer = 30;
                    self.timer1 = 30;
                    self.peck_timer = 30;
                    self.archery_state = 5;
                }
            }
            5 => {
                if self.archery_timer == 1 {
                    self.flap_timer = 0;
                    self.archery_animation_type = 5;
                    self.timer1 = 0;
                    self.peck_timer = 0;
                    self.actor.speed_xz = 1.0;
                }
                if self.archery_timer == 0 && player_pos.z - 30.0 < self.actor.world_pos.z {
                    if let Some(me) = play.cur_actor {
                        play.audio.play_sfx_at_pos(SfxPos::Actor(me), NA_SE_VO_LI_DOWN);
                    }
                    self.movement_timer = 20;
                    self.archery_state = 6;
                    self.actor.speed_xz = 0.0;
                }
            }
            6 => {
                if self.movement_timer == 1 {
                    play.transition.trigger = TRANS_TRIGGER_START;
                    play.transition.next_entrance_index = play.save.entrance_index;
                    play.shooting_gallery_status = 0;
                    if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                        p.freeze_timer = 20;
                    }
                    self.movement_timer = 20;
                    self.action = Action::ExitArchery;
                }
            }
            _ => {}
        }

        let to_player = rad_to_binang_trunc(f_atan2f(player_pos.x - self.actor.world_pos.x, player_pos.z - self.actor.world_pos.z));
        smooth_step_to_s(&mut self.actor.world_rot.y, f_to_s16(to_player as f32 + rot_y_target_offset), 5, f_to_s16(self.pos_rot_step.y), 0);
        approach_f(&mut self.pos_rot_step.y, 3000.0, 1.0, 500.0);
        if self.archery_animation_type == 2 {
            self.timer1 = 10;
            self.peck_timer = 10;
        }
        self.update_rotations(play, self.archery_animation_type);
    }

    /// `EnSyatekiNiw_ExitArchery`: the timer stopped as the scene goes.
    fn exit_archery(&mut self, play: &mut PlayState) {
        if self.movement_timer == 1 {
            play.save.timer_state = TIMER_STATE_OFF;
        }
    }

    /// `EnSyatekiNiw_SetupRemove`: once it's on the screen, 200 to 800 away, off it runs.
    fn setup_remove(&mut self, play: &mut PlayState) {
        self.actor.set_focus(self.focus_y_offset);
        let (screen_x, screen_y) = actor_screen_pos(play.view_proj, &self.actor);
        let z = self.actor.projected_pos.z;
        if z > 200.0 && z < 800.0 && screen_x > 0 && screen_x < SCREEN_WIDTH && screen_y > 0 && screen_y < SCREEN_HEIGHT {
            self.actor.speed_xz = 5.0;
            self.rot_y_flip = play.rand.zero_float(1.99) as i16;
            self.remove_state_yaw = play.rand.centered_float(8000.0) + -10000.0;
            self.cluck_timer = 30;
            self.movement_timer = 100;
            self.action = Action::Remove;
        }
    }

    /// `EnSyatekiNiw_Remove`: running, until it's off the screen or 100 frames are up.
    fn remove(&mut self, play: &mut PlayState) {
        self.actor.set_focus(self.focus_y_offset);
        let (screen_x, screen_y) = actor_screen_pos(play.view_proj, &self.actor);
        if self.movement_timer == 0 || self.actor.projected_pos.z < -70.0 || screen_x < 0 || screen_x > SCREEN_WIDTH || screen_y < 0 || screen_y > SCREEN_HEIGHT {
            self.actor.kill();
            return;
        }

        self.spawn_feathers = true;
        if self.hop_timer == 0 {
            self.rot_y_flip = self.rot_y_flip.wrapping_add(1) & 1;
            self.hop_timer = play.rand.centered_float(4.0) as i16 + 5;
            if play.rand.zero_float(5.0) < 1.0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                self.actor.velocity.y = 4.0;
            }
        }

        let rot_y_target = self.remove_state_yaw + if self.rot_y_flip == 0 { 5000.0 } else { -5000.0 };
        smooth_step_to_s(&mut self.actor.world_rot.y, f_to_s16(rot_y_target), 3, f_to_s16(self.pos_rot_step.y), 0);
        approach_f(&mut self.pos_rot_step.y, 3000.0, 1.0, 500.0);
        self.update_rotations(play, 2);
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SetupDefault => self.setup_default(),
            Action::Default => self.default(play),
            Action::SetupArchery => self.setup_archery(),
            Action::Archery => self.archery(play),
            Action::ExitArchery => self.exit_archery(play),
            Action::SetupRemove => self.setup_remove(play),
            Action::Remove => self.remove(play),
        }
    }

    /// `EnSyatekiNiw_CheckHit`.
    fn check_hit(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        match self.minigame_type {
            SYATEKI_MINIGAME_ARCHERY => {
                if !self.is_falling {
                    self.cluck_timer = 30;
                    audio_play_actor_sfx2(play, NA_SE_EV_CHICKEN_CRY_A);
                    self.is_falling = true;
                    self.spawn_feathers = true;
                    self.action = Action::SetupArchery;
                    self.actor.gravity = -3.0;
                }
            }
            SYATEKI_MINIGAME_ALLEY => {
                self.cluck_timer = 30;
                self.unk_alley_hit_byte = 1;
                audio_play_actor_sfx2(play, NA_SE_EV_CHICKEN_CRY_A);
                self.soot_timer = 100;
                self.spawn_feathers = true;
                self.movement_timer = self.soot_timer;
            }
            _ => {}
        }
    }

    /// `EnSyatekiNiw_SpawnFeather`: in the first free slot.
    fn spawn_feather(&mut self, play: &mut PlayState, pos: Vec3, vel: Vec3, accel: Vec3, scale: f32) {
        if let Some(effect) = self.effects.iter_mut().find(|e| e.state == 0) {
            *effect = EnSyatekiNiwEffect {
                state: 1,
                pos,
                vel,
                accel,
                timer: 0,
                scale: scale / 1000.0,
                lifespan: play.rand.zero_float(20.0) as i16 + 40,
                rot_pulse: play.rand.zero_float(1000.0) as i16,
                rot: effect.rot,
            };
        }
    }

    /// `EnSyatekiNiw_UpdateEffects`: the feathers float down, swaying.
    fn update_effects(&mut self) {
        for effect in self.effects.iter_mut().filter(|e| e.state != 0) {
            effect.pos += effect.vel;
            effect.timer = effect.timer.wrapping_add(1);
            effect.vel += effect.accel;
            if effect.state == 1 {
                effect.rot_pulse = effect.rot_pulse.wrapping_add(1);
                approach_f(&mut effect.vel.x, 0.0, 1.0, 0.05);
                approach_f(&mut effect.vel.z, 0.0, 1.0, 0.05);
                // @bug (game): for -0.5.
                if effect.vel.y < -0.5 {
                    effect.vel.y = 0.5;
                }
                effect.rot = sin_s(effect.rot_pulse.wrapping_mul(3000)) * std::f32::consts::PI * 0.2;
                if effect.lifespan < effect.timer as i16 {
                    effect.state = 0;
                }
            }
        }
    }

    /// `SyatekiNiw_OverrideLimbDraw`'s turns: the head (limb 13), the right wing (11), the left (7).
    fn turns(&self) -> [i16; 7] {
        let (r, l) = (self.right_wing_rot, self.left_wing_rot);
        [self.head_rot.x, r.x, r.y, r.z, l.x, l.y, l.z].map(f_to_s16)
    }

    /// The limb matrices `EnSyatekiNiw_Draw` draws with; `t` is [`Self::turns`].
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], t: [i16; 7]) -> Vec<Mat4> {
        let [head, rx, ry, rz, lx, ly, lz] = t;
        skeleton.pose_override(joints, |limb, _pos, rot| {
            let add = match limb {
                13 => [0, head, 0],
                11 => [rz, ry, rx],
                7 => [lz, ly, lx],
                _ => return Mat4::IDENTITY,
            };
            for i in 0..3 {
                rot[i] = rot[i].wrapping_add(add[i]);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnSyatekiNiw {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnSyatekiNiw_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.update_effects();
        self.lifetime = self.lifetime.wrapping_add(1);
        for t in [&mut self.peck_timer, &mut self.flap_timer, &mut self.archery_timer, &mut self.hop_timer, &mut self.movement_timer, &mut self.cluck_timer, &mut self.soot_timer] {
            if *t != 0 {
                *t -= 1;
            }
        }
        self.actor.shape_rot = self.actor.world_rot;
        self.actor.shape_shadow_scale = 15.0;

        self.run_action(play);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 60.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);

        if self.spawn_feathers {
            for _ in 0..20 {
                let x = play.rand.centered_float(10.0) + self.actor.world_pos.x;
                let y = play.rand.centered_float(10.0) + (self.actor.world_pos.y + 20.0);
                let z = play.rand.centered_float(10.0) + self.actor.world_pos.z;
                let vx = play.rand.centered_float(3.0);
                let vy = play.rand.zero_float(2.0) * 0.5 + 2.0;
                let vz = play.rand.centered_float(3.0);
                let scale = play.rand.zero_float(8.0) + 8.0;
                self.spawn_feather(play, Vec3::new(x, y, z), Vec3::new(vx, vy, vz), Vec3::new(0.0, -0.15, 0.0), scale);
            }
            self.spawn_feathers = false;
        }

        self.check_hit(play);
        if self.cluck_timer == 0 {
            if self.action == Action::Default {
                self.cluck_timer = 300;
                audio_play_actor_sfx2(play, NA_SE_EV_CHICKEN_CRY_N);
            } else {
                self.cluck_timer = 30;
                audio_play_actor_sfx2(play, NA_SE_EV_CHICKEN_CRY_A);
            }
        }

        let collides = match self.minigame_type {
            SYATEKI_MINIGAME_ARCHERY => play.shooting_gallery_status != 0,
            SYATEKI_MINIGAME_ALLEY => true,
            _ => false,
        };
        if collides {
            self.collider.update(&self.actor);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.turns().to_vec();
        rs
    }
    /// `EnSyatekiNiw_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if self.action == Action::SetupRemove {
            return;
        }
        let Some(joints) = &rs.joints else { return };
        let Ok(t) = <[i16; 7]>::try_from(rs.angles.as_slice()) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, t);
        let mut c = DrawCmd { mesh: MeshKey::named(keys::bake(en_niw::BAKE)), transform: actor_draw_matrix(rs), bones, params: Default::default() };
        if self.soot_timer != 0 {
            // func_80026230(play, &sootShade, 0, 20): from 0 to |cos(0)| × 3000 + 1500.
            c.params.fog = Some(oot_game::gbi::sp_fog_position([0, 0, 0, 255], 0, 3000 + 1500));
        }
        out.opa.push(c);
        // EnSyatekiNiw_DrawEffects.
        for e in self.effects.iter().filter(|e| e.state == 1) {
            let m = Mat4::from_translation(e.pos)
                * view.billboard
                * Mat4::from_scale(Vec3::new(e.scale, e.scale, 1.0))
                * Mat4::from_rotation_z(e.rot)
                * Mat4::from_translation(Vec3::new(0.0, -1000.0, 0.0));
            out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(en_niw::FEATHER_BAKE)), m));
        }
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
