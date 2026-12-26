//! `En_fHG` (`ovl_En_fHG/z_en_fhg.c`): Phantom Ganon's horse, and what drives his fight's first
//! half: the intro cutscene and the rides out of and back into the paintings. `Boss_Ganondrof`
//! spawns it (its child) and sits on it: he copies its place and yaw, and starts his animations by
//! the signals it leaves (`bossGndSignal`).
//!
//! - **The intro** (`EnfHG_Intro`): under the floor until Link has stood within 150 of the room's
//!   centre and then within 100 of a point 315 south of it. Then the camera: the bars rise behind
//!   him (`Door_Shutter` `SHUTTER_PG_BARS`, its child), he turns, the horse and its rider are
//!   there, the mask comes on (`FHG_LIGHTNING`), his name, and off they ride into the south
//!   painting. A second try (`EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE` set) has the bars and the
//!   boss music only, and starts the fight 57 frames later.
//! - **A ride** (`EnfHG_Approach`): from a random painting of the six, 1.3 times as far out as its
//!   frame, tiny and growing for 100 frames. The real one (params 1) comes through (a warp,
//!   `En_Fhg_Fire` 39), leaps towards the opposite painting and strikes on the way
//!   (`EnfHG_Attack`), and enters it (warp 40); hit by an arrow it turns round and goes back where
//!   it came from (`EnfHG_Damage`). The false one (params 10 and up, 10 more than its painting)
//!   turns back in the picture.
//! - **Away** (`EnfHG_Retreat`): shrinking for 140 frames; then the false pair is gone, and the
//!   real one starts again with a new false `Boss_Ganondrof` in another painting; or, his rider
//!   down to 24 health (`flyMode` set), it stops being drawn (`EnfHG_Done`).
//!
//! Its model is a skin skeleton (`gPhantomHorseSkel`, `crate::en_horse_normal`), `turnRot` turned
//! into its root limb (`SKIN_TRANSFORM_IS_FHG`); its fog is its own (`warpColorFilter`: from the
//! room's to white as it comes through), red while its rider has just been hit in a painting.
//!
//! **@bug (game)**s, kept: after a painting its fog's green and blue go back to the room's fog's
//! red (`fogColor[0]` three times); the damage's `inPaintingPos.y` differs (unused).
//!
//! Its shape has no shadow (`ActorShape_Init`'s draw is NULL).
//!
//! Placed nowhere: spawned in the Forest Temple's boss room by `Boss_Ganondrof`.
//!
//! Params: `Boss_Ganondrof`'s: 1 the real one, 10 to 15 a false one from painting 0 to 5.
//! Flags: sets switch 0x14 when it spawns and 0x23 as the intro starts (nothing ported reads
//! them); reads and sets `EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE` (0x72: a second try).

use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use eng_math::{approach_f, approach_s, approach_zero_f, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, TextLine};
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_OPENING_GANON, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::event_chk_inf;
use oot_game::gbi::gfx_set_fog;
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_LOOP_INTERP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, SkelAnimeStd};
use oot_game::skin::{SkinPlace, SkinSkeleton, apply_anim_transformations, skin_bones, to_mat4};

use crate::bg_mori::actor_base;
use crate::boss_ganondrof::{
    ACTOR_BOSS_GANONDROF, BossGanondrof, GND_BOSSROOM_CENTER_X, GND_BOSSROOM_CENTER_Y, GND_BOSSROOM_CENTER_Z, GND_EYESTATE_BRIGHTEN, GND_EYESTATE_FADE, GND_FAKE_BOSS, GND_FLY_NEUTRAL,
    GND_FLY_PAINTING, GND_REAL_BOSS, NAVI_ENEMY_PHANTOM_GANON_PHASE_2, SUB_CAM_ID_DONE,
};
use crate::door_shutter::{ACTOR_DOOR_SHUTTER, SHUTTER_PG_BARS};
use crate::en_fhg_fire::{ACTOR_EN_FHG_FIRE, FHGFIRE_LIGHTNING_STRIKE, FHGFIRE_WARP_EMERGE, FHGFIRE_WARP_RETREAT};

/// `ACTOR_EN_FHG` (`actor_table.h`).
pub const ACTOR_EN_FHG: i16 = 0x0067;
pub const OBJECT: &str = "object_fhg";
const SKEL: &str = "gPhantomHorseSkel";

/// `EnfHGSignal`.
pub const FHG_NO_SIGNAL: u8 = 0;
pub const FHG_RAISE_SPEAR: u8 = 1;
pub const FHG_REAR: u8 = 2;
pub const FHG_LIGHTNING: u8 = 3;
pub const FHG_RESET: u8 = 4;
pub const FHG_RIDE: u8 = 5;
pub const FHG_SPUR: u8 = 10;
pub const FHG_FINISH: u8 = 11;
pub const FHG_START_FIGHT: u8 = 255;

/// `EnfHGIntroState`.
pub const INTRO_WAIT: i16 = 0;
pub const INTRO_START: i16 = 1;
pub const INTRO_FENCE: i16 = 2;
pub const INTRO_BACK: i16 = 3;
pub const INTRO_REVEAL: i16 = 4;
pub const INTRO_CUT: i16 = 5;
pub const INTRO_LAUGH: i16 = 6;
pub const INTRO_TITLE: i16 = 7;
pub const INTRO_RETREAT: i16 = 8;
pub const INTRO_FINISH: i16 = 9;
pub const INTRO_READY: i16 = 15;

/// `EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE: u16 = 0x72;
/// The switches it sets (the C's literals).
const SWITCH_SPAWNED: i32 = 0x14;
const SWITCH_INTRO: i32 = 0x23;

/// `PLAYER_CSACTION_7`, `_8`, `_9` (`player.h`): the end of a cutscene, held still, turning round.
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;
const PLAYER_CSACTION_9: u8 = 9;

/// `En_fHG_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_FHG, name: "En_fHG", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `params`: `Boss_Ganondrof`'s.
pub const PARAMS: Field = crate::boss_ganondrof::PARAMS;

/// En_fHG's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(Flag::Switch("0x14")).sets().note("the horse spawned (read by nothing ported)"),
        FlagUse::new(Flag::Switch("0x23")).sets().note("the intro started (read by nothing ported)"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE)).reads().sets().note("the fight begun: a second try has no intro cutscene"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x061A).cond("C-Up while it's targeted").note("Navi: Phantom Ganon: answer his magic"),
    ],
};

/// `sPaintings`: each painting's place around the room's centre and its yaw.
pub const PAINTINGS: [(Vec3, u16); 6] = [
    (Vec3::new(0.0, 60.0, -315.0), 0x0000),
    (Vec3::new(-260.0, 60.0, -145.0), 0x2AAA),
    (Vec3::new(-260.0, 60.0, 165.0), 0x5554),
    (Vec3::new(0.0, 60.0, 315.0), 0x7FFE),
    (Vec3::new(260.0, 60.0, 155.0), 0xAAA8),
    (Vec3::new(260.0, 60.0, -155.0), 0xD552),
];
/// `EnfHG_SetupApproach`'s `oppositeIndex`.
pub const OPPOSITE_INDEX: [i16; 6] = [3, 4, 5, 0, 1, 2];

/// Its full scale (`0.011499999f`).
const SCALE: f32 = 0.011499999;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Intro,
    Approach,
    Attack,
    Damage,
    Retreat,
    Done,
}

struct Anims {
    running: Anim,
    idle: Anim,
    rearing: Anim,
    leap: Anim,
    land: Anim,
    air: Anim,
}

pub struct EnfHG {
    pub actor: Actor,
    pub action: Action,
    /// `skin.skelAnime`.
    pub skel: SkelAnimeStd,
    skeleton: Arc<SkinSkeleton>,
    anims: Anims,
    /// `actor.draw != NULL`.
    pub drawn: bool,
    /// `bossGndSignal` (`EnfHGSignal`): what its rider should do.
    pub boss_gnd_signal: u8,
    /// `bossGndInPainting`: its rider can't be hit.
    pub boss_gnd_in_painting: bool,
    pub kill_actor: bool,
    /// `fhgFireKillWarp`: the warp it came out of closes.
    pub fhg_fire_kill_warp: bool,
    pub sub_cam_eye: Vec3,
    pub sub_cam_at: Vec3,
    pub sub_cam_eye_vel: Vec3,
    pub sub_cam_at_vel: Vec3,
    /// `hoofSfxPos`: `projectedPos` farther off the smaller it is.
    pub hoof_sfx_pos: Vec3,
    pub in_painting_pos: Vec3,
    pub in_painting_vel_x: f32,
    pub in_painting_vel_z: f32,
    pub damage_speed_mod: f32,
    pub approach_rate: f32,
    pub sub_cam_vel_factor: f32,
    pub sub_cam_pan_z: f32,
    pub gallop_timer: i16,
    pub cur_painting: i16,
    pub target_painting: i16,
    pub turn_target: i16,
    pub spawned_warp: bool,
    pub cutscene_state: i16,
    pub sub_cam_id: i16,
    pub timers: [i16; 5],
    pub hit_timer: i16,
    pub turn_rot: i16,
    /// `warpColorFilterR`, `G`, `B`, `Unk1` (its fog's near), `Unk2` (its far, 0).
    pub warp_color_filter: [f32; 5],
}

/// `play->lightCtx.fogColor`.
fn fog_color(play: &PlayState) -> [f32; 3] {
    play.scene.as_ref().map_or([0.0; 3], |s| s.lights.fog_color.map(|c| c as f32))
}

/// Its fog as its draw and its rider's set it: (r, g, b, 0) from `Unk1` + 995 to `Unk2` + 1000.
pub fn warp_fog(f: &[f32; 5]) -> eng_gfx::FogOverride {
    gfx_set_fog(f[0] as u32 as u8, f[1] as u32 as u8, f[2] as u32 as u8, 0, f[3] as i32 + 995, f[4] as i32 + 1000)
}

/// Its fog and its rider's just hit.
pub fn hit_fog() -> eng_gfx::FogOverride {
    gfx_set_fog(255, 50, 0, 0, 900, 1099)
}

impl EnfHG {
    /// `EnfHG_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let Some(assets) = play.assets.clone() else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let loaded = (|| -> anyhow::Result<_> {
            let a = |name: &str| assets.animation(OBJECT, name);
            Ok((
                assets.pack.skin_skeleton(OBJECT, SKEL)?,
                Anims {
                    running: a("gPhantomHorseRunningAnim")?,
                    idle: a("gPhantomHorseIdleAnim")?,
                    rearing: a("gPhantomHorseRearingAnim")?,
                    leap: a("gPhantomHorseLeapAnim")?,
                    land: a("gPhantomHorseLandAnim")?,
                    air: a("gPhantomHorseAirAnim")?,
                },
            ))
        })();
        let (skeleton, anims) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_fHG: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_PHANTOM_GANON_PHASE_2;
        actor.culling_volume_scale = 1200.0;
        play.flags.set_switch(SWITCH_SPAWNED);
        actor.scale = Vec3::splat(SCALE);
        actor.gravity = -3.5;
        actor.shape_init(-2600.0, oot_game::shadow::ShadowDraw::None, 20.0);
        actor.speed_xz = 0.0;
        actor.focus_pos = actor.world_pos + Vec3::Y * 70.0;
        // Skin_Init(play, &this->skin, &gPhantomHorseSkel, &gPhantomHorseRunningAnim).
        let skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anims.running.clone()));
        let mut this = EnfHG {
            actor,
            action: Action::Intro,
            skel,
            skeleton: Arc::new(skeleton),
            anims,
            drawn: true,
            boss_gnd_signal: FHG_NO_SIGNAL,
            boss_gnd_in_painting: false,
            kill_actor: false,
            fhg_fire_kill_warp: false,
            sub_cam_eye: Vec3::ZERO,
            sub_cam_at: Vec3::ZERO,
            sub_cam_eye_vel: Vec3::ZERO,
            sub_cam_at_vel: Vec3::ZERO,
            hoof_sfx_pos: Vec3::ZERO,
            in_painting_pos: Vec3::ZERO,
            in_painting_vel_x: 0.0,
            in_painting_vel_z: 0.0,
            damage_speed_mod: 0.0,
            approach_rate: 0.0,
            sub_cam_vel_factor: 0.0,
            sub_cam_pan_z: 0.0,
            gallop_timer: 0,
            cur_painting: 0,
            target_painting: 0,
            turn_target: 0,
            spawned_warp: false,
            cutscene_state: INTRO_WAIT,
            sub_cam_id: SUB_CAM_ID_DONE,
            timers: [0; 5],
            hit_timer: 0,
            turn_rot: 0,
            warp_color_filter: [0.0; 5],
        };
        let params = this.params();
        if params >= GND_FAKE_BOSS {
            this.setup_approach(play, params - GND_FAKE_BOSS);
        } else {
            this.setup_intro();
        }
        Box::new(this)
    }

    /// `this->actor.params`.
    pub fn params(&self) -> i16 {
        PARAMS.get(self.actor.params)
    }

    /// `(BossGanondrof*)this->actor.parent`, its rider.
    fn boss<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut BossGanondrof> {
        self.actor.parent.and_then(|h| play.actors.downcast_mut::<BossGanondrof>(h))
    }

    /// `Animation_MorphToLoop`.
    fn morph_to_loop(&mut self, a: Anim, morph: f32) {
        self.skel.change(a, 1.0, 0.0, 0.0, ANIMMODE_LOOP, morph);
    }

    /// `Animation_MorphToPlayOnce`.
    fn morph_to_play_once(&mut self, a: Anim, morph: f32) {
        let last = a.last_frame();
        self.skel.change(a, 1.0, 0.0, last, ANIMMODE_ONCE, morph);
    }

    /// `Animation_Change(.., anim, speed, 0, Animation_GetLastFrame(anim), mode, morph)`.
    fn change(&mut self, a: Anim, speed: f32, mode: u8, morph: f32) {
        let last = a.last_frame();
        self.skel.change(a, speed, 0.0, last, mode, morph);
    }

    fn spawn_child(&mut self, play: &mut PlayState, id: i16, pos: Vec3, rot: [i16; 3], params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, id, pos, rot, params) {
            log::warn!("En_fHG: actor {id:#x} not spawned: {e:?}");
        }
    }

    /// The bars at the room's way in (`DOORSHUTTER_PARAMS(SHUTTER_PG_BARS, 0)`).
    fn spawn_bars(&mut self, play: &mut PlayState) {
        let pos = Vec3::new(GND_BOSSROOM_CENTER_X, GND_BOSSROOM_CENTER_Y - 97.0, GND_BOSSROOM_CENTER_Z + 308.0);
        self.spawn_child(play, ACTOR_DOOR_SHUTTER, pos, [0; 3], (SHUTTER_PG_BARS as i16 & 0xF) << 6);
    }

    /// `Actor_PlaySfx(this->actor.child, NA_SE_EV_SPEAR_FENCE)`.
    fn play_bars_sfx(&self, play: &mut PlayState) {
        if let Some(h) = self.actor.child {
            play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_EV_SPEAR_FENCE);
        }
    }

    /// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
    fn player_cs(play: &mut PlayState, mode: u8) {
        let me = play.cur_actor;
        play.player_set_cs_action_with_halted_actors(me, mode);
    }

    /// `Sfx_PlaySfxAtPos(&audioVec, sfxId)`: the static (0, 0, 50) in front of the screen.
    fn play_audio_vec_sfx(play: &mut PlayState, sfx_id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_AUDIO), sfx_id);
        }
    }

    /// `Math_ApproachF` of the sub camera's eye and at towards points around the room's centre.
    fn approach_cam(&mut self, eye: Vec3, at: Vec3, fraction: f32, eye_step: Vec3, at_step: Vec3) {
        let c = ROOM_CENTER;
        for (v, target, step) in [(&mut self.sub_cam_eye, c + eye, eye_step), (&mut self.sub_cam_at, c + at, at_step)] {
            approach_f(&mut v.x, target.x, fraction, step.x);
            approach_f(&mut v.y, target.y, fraction, step.y);
            approach_f(&mut v.z, target.z, fraction, step.z);
        }
    }

    /// `EnfHG_SetupIntro`: idle under the room's middle.
    fn setup_intro(&mut self) {
        let a = self.anims.idle.clone();
        self.change(a, 1.0, ANIMMODE_LOOP, 0.0);
        self.action = Action::Intro;
        self.actor.world_pos = ROOM_CENTER - Vec3::new(0.0, 267.0, 0.0);
    }

    /// `EnfHG_Intro`.
    fn intro(&mut self, play: &mut PlayState) {
        let player_pos = crate::boss_ganondrof::player_pos(play);
        if self.cutscene_state != INTRO_FINISH {
            self.skel.update();
        }
        let mut state = self.cutscene_state;
        if state == INTRO_START {
            if play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE) {
                self.second_try(play);
                return;
            }
            play.start_manual();
            Self::player_cs(play, PLAYER_CSACTION_8);
            self.sub_cam_id = play.create_sub_camera();
            play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
            play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
            self.cutscene_state = INTRO_FENCE;
            self.timers[0] = 60;
            self.actor.world_pos.y = GND_BOSSROOM_CENTER_Y - 7.0;
            self.actor.teleported = true;
            play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
            play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE);
            play.flags.set_switch(SWITCH_INTRO);
            // FALLTHROUGH
            state = INTRO_FENCE;
        } else if state == INTRO_CUT {
            self.cutscene_state = INTRO_LAUGH;
            self.sub_cam_eye = ROOM_CENTER + Vec3::new(50.0, 17.0, 110.0);
            self.sub_cam_at = ROOM_CENTER + Vec3::new(-150.0, 207.0, -155.0);
            self.sub_cam_eye_vel = (self.sub_cam_eye - (ROOM_CENTER + Vec3::new(20.0, 102.0, 25.0))).abs();
            self.sub_cam_at_vel = (self.sub_cam_at - (ROOM_CENTER + Vec3::new(-150.0, 197.0, -65.0))).abs();
            self.timers[0] = 250;
            // FALLTHROUGH
            state = INTRO_LAUGH;
        }
        let near = |p: Vec3, z: f32, d: f32| (p.x - GND_BOSSROOM_CENTER_X).abs() < d && (p.z - (GND_BOSSROOM_CENTER_Z + z)).abs() < d;
        match state {
            INTRO_WAIT => {
                if near(player_pos, 0.0, 150.0) {
                    self.cutscene_state = INTRO_READY;
                }
            }
            INTRO_READY => {
                if near(player_pos, 315.0, 100.0) {
                    self.cutscene_state = INTRO_START;
                    if play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_PHANTOM_GANON_BATTLE) {
                        self.timers[0] = 57;
                    }
                }
            }
            INTRO_FENCE => {
                if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                    p.world_pos = ROOM_CENTER + Vec3::new(0.0, 7.0, 155.0);
                    p.world_rot.y = 0;
                    p.shape_rot.y = 0;
                    p.speed_xz = 0.0;
                }
                self.sub_cam_eye = ROOM_CENTER + Vec3::new(0.0, 37.0, 170.0);
                self.sub_cam_at = ROOM_CENTER + Vec3::new(0.0, 47.0, 315.0);
                if self.timers[0] == 25 {
                    self.spawn_bars(play);
                }
                if self.timers[0] == 21 {
                    self.play_bars_sfx(play);
                }
                if self.timers[0] == 0 {
                    self.cutscene_state = INTRO_BACK;
                    self.timers[0] = 80;
                }
            }
            INTRO_BACK => {
                if self.timers[0] == 25 {
                    audio_play_actor_sfx2(play, NA_SE_EV_GANON_HORSE_GROAN);
                }
                if self.timers[0] == 20 {
                    Self::player_cs(play, PLAYER_CSACTION_9);
                }
                if self.timers[0] == 1 {
                    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_OPENING_GANON));
                }
                let step = Vec3::splat(self.sub_cam_vel_factor * 20.0);
                self.approach_cam(Vec3::new(40.0, 37.0, 80.0), Vec3::new(-100.0, 47.0, 335.0), 0.05, step, step);
                approach_f(&mut self.sub_cam_vel_factor, 1.0, 1.0, 0.01);
                if self.timers[0] == 0 {
                    self.cutscene_state = INTRO_REVEAL;
                    self.timers[0] = 50;
                    self.sub_cam_vel_factor = 0.0;
                }
            }
            INTRO_REVEAL => {
                let f = self.sub_cam_vel_factor;
                self.approach_cam(Vec3::new(70.0, 7.0, 200.0), Vec3::new(-150.0, 107.0, -65.0), 0.1, Vec3::splat(f * 20.0), Vec3::new(f * 20.0, f * 20.0, f * 40.0));
                approach_f(&mut self.sub_cam_vel_factor, 1.0, 1.0, 0.05);
                if self.timers[0] == 5 {
                    audio_play_actor_sfx2(play, NA_SE_EV_HORSE_SANDDUST);
                }
                if self.timers[0] == 0 {
                    self.cutscene_state = INTRO_CUT;
                    self.timers[0] = 50;
                    self.sub_cam_vel_factor = 0.0;
                }
            }
            INTRO_LAUGH => self.intro_laugh(play),
            INTRO_TITLE => self.intro_title(play),
            INTRO_RETREAT => self.intro_retreat(play),
            INTRO_FINISH => {
                self.retreat(play);
                approach_f(&mut self.sub_cam_eye.z, self.sub_cam_pan_z + (GND_BOSSROOM_CENTER_Z + 100.0), 0.1, self.sub_cam_vel_factor * 1.5);
                approach_f(&mut self.sub_cam_pan_z, -100.0, 0.1, 1.0);
                approach_f(&mut self.sub_cam_at.y, (self.actor.world_pos.y + 70.0) - 20.0, 0.1, self.sub_cam_vel_factor * 10.0);
                if self.timers[1] == 0 {
                    play.game_camera.eye = self.sub_cam_eye;
                    play.game_camera.eye_next = self.sub_cam_eye;
                    play.game_camera.at = self.sub_cam_at;
                    play.play_return_to_main_cam(self.sub_cam_id, 0);
                    self.sub_cam_id = SUB_CAM_ID_DONE;
                    play.stop_manual();
                    Self::player_cs(play, PLAYER_CSACTION_7);
                    self.action = Action::Retreat;
                }
            }
            _ => {}
        }
        if self.sub_cam_id != SUB_CAM_ID_DONE {
            play.camera_set_at_eye(self.sub_cam_id, self.sub_cam_at, self.sub_cam_eye);
        }
    }

    /// `INTRO_START` with the fight begun before: the bars, the music, and a ride at once.
    fn second_try(&mut self, play: &mut PlayState) {
        if self.timers[0] == 55 {
            self.spawn_bars(play);
        }
        if self.timers[0] == 51 {
            self.play_bars_sfx(play);
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS));
        }
        if self.timers[0] == 0 {
            let painting = (play.rand.zero_one() * 5.99) as i16;
            self.setup_approach(play, painting);
            self.boss_gnd_signal = FHG_START_FIGHT;
        }
    }

    /// `INTRO_LAUGH`: 250 frames up at him, by `timers[0]`.
    fn intro_laugh(&mut self, play: &mut PlayState) {
        let f = self.sub_cam_vel_factor;
        self.approach_cam(Vec3::new(20.0, 102.0, 25.0), Vec3::new(-150.0, 197.0, -65.0), 0.05, self.sub_cam_eye_vel * f, self.sub_cam_at_vel * f);
        approach_f(&mut self.sub_cam_vel_factor, 0.01, 1.0, 0.001);
        match self.timers[0] {
            245 | 3 => {
                let a = self.anims.rearing.clone();
                self.morph_to_play_once(a, -8.0);
                self.boss_gnd_signal = FHG_REAR;
                audio_play_actor_sfx2(play, NA_SE_EV_GANON_HORSE_NEIGH);
                if self.timers[0] == 3 {
                    audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_VOICE);
                }
            }
            212 => {
                audio_play_actor_sfx2(play, NA_SE_EV_HORSE_LAND2);
                self.skel.change(self.anims.idle.clone(), 0.3, 0.0, 5.0, ANIMMODE_LOOP_INTERP, -10.0);
            }
            192 => audio_play_actor_sfx2(play, NA_SE_EV_HORSE_SANDDUST),
            130 => {
                play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 80));
                if let Some(b) = self.boss(play) {
                    b.eye_state = GND_EYESTATE_FADE;
                }
                Self::play_audio_vec_sfx(play, NA_SE_EN_FANTOM_ST_LAUGH);
            }
            100 => self.boss_gnd_signal = FHG_LIGHTNING,
            90 => {
                play.env_ctx.light_setting_override = 2;
                play.env_ctx.light_blend_rate_override = 20;
            }
            60 => self.boss_gnd_signal = FHG_RIDE,
            35 => Self::play_audio_vec_sfx(play, NA_SE_EN_FANTOM_EYE),
            30 => {
                if let Some(b) = self.boss(play) {
                    b.eye_state = GND_EYESTATE_BRIGHTEN;
                }
            }
            20 => play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS)),
            2 => {
                self.sub_cam_vel_factor = 0.0;
                self.cutscene_state = INTRO_TITLE;
                self.sub_cam_eye_vel = (self.sub_cam_eye - (ROOM_CENTER + Vec3::new(180.0, 7.0, 140.0))).abs();
                self.timers[0] = 100;
                self.timers[1] = 34;
                let w = self.actor.world_pos;
                self.sub_cam_at_vel = (self.sub_cam_at - Vec3::new(w.x, (w.y + 70.0) - 20.0, w.z)).abs();
            }
            _ => {}
        }
    }

    /// `INTRO_TITLE`: rising, the camera round to its side, his name at 75, the leap at the end.
    fn intro_title(&mut self, play: &mut PlayState) {
        if self.timers[1] == 1 {
            let a = self.anims.idle.clone();
            self.change(a, 0.5, ANIMMODE_LOOP_INTERP, -3.0);
        }
        let f = self.sub_cam_vel_factor;
        approach_f(&mut self.sub_cam_eye.x, GND_BOSSROOM_CENTER_X + 180.0, 0.1, f * self.sub_cam_eye_vel.x);
        approach_f(&mut self.sub_cam_eye.y, GND_BOSSROOM_CENTER_Y + 7.0, 0.1, f * self.sub_cam_eye_vel.y);
        approach_f(&mut self.sub_cam_eye.z, self.sub_cam_pan_z + (GND_BOSSROOM_CENTER_Z + 140.0), 0.1, f * self.sub_cam_eye_vel.z);
        approach_f(&mut self.sub_cam_pan_z, -100.0, 0.1, 1.0);
        let w = self.actor.world_pos;
        approach_f(&mut self.sub_cam_at.x, w.x, 0.1, f * 10.0);
        approach_f(&mut self.sub_cam_at.y, (w.y + 70.0) - 20.0, 0.1, f * 10.0);
        approach_f(&mut self.sub_cam_at.z, w.z, 0.1, f * 10.0);
        approach_f(&mut self.actor.world_pos.y, 60.0, 0.1, 2.0);
        self.actor.world_pos.y += 2.0 * sin_s(self.gallop_timer.wrapping_mul(0x5DC));
        approach_f(&mut self.sub_cam_vel_factor, 1.0, 1.0, 0.05);
        if self.timers[0] == 75 {
            // TitleCard_InitBossName(gPhantomGanonTitleCardTex, 160, 180, 128, 40).
            if let Some(&(object, offset, w, h)) = oot_game::title_card::BOSS_NAMES.iter().find(|n| n.0 == OBJECT) {
                play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
            }
        }
        if self.timers[0] == 0 {
            self.cutscene_state = INTRO_RETREAT;
            self.timers[0] = 200;
            self.timers[1] = 23;
            self.sub_cam_vel_factor = 0.0;
            let a = self.anims.leap.clone();
            self.change(a, 1.0, ANIMMODE_ONCE_INTERP, -4.0);
            self.boss_gnd_signal = FHG_SPUR;
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_VOICE);
            audio_play_actor_sfx2(play, NA_SE_EV_GANON_HORSE_NEIGH);
        }
    }

    /// `INTRO_RETREAT`: into the south painting (z 400 out), its warp opening within 300.
    fn intro_retreat(&mut self, play: &mut PlayState) {
        const PAINTING_Z: f32 = GND_BOSSROOM_CENTER_Z + 400.0 - 0.5;
        if self.timers[1] == 1 {
            let a = self.anims.land.clone();
            self.change(a, 0.5, ANIMMODE_ONCE_INTERP, -3.0);
            self.boss_gnd_signal = FHG_FINISH;
        }
        if self.timers[0] == 170 {
            Self::player_cs(play, PLAYER_CSACTION_8);
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_MASIC2);
        }
        approach_f(&mut self.sub_cam_eye.z, self.sub_cam_pan_z + (GND_BOSSROOM_CENTER_Z + 100.0), 0.1, self.sub_cam_vel_factor * 1.5);
        approach_f(&mut self.sub_cam_pan_z, -100.0, 0.1, 1.0);
        approach_f(&mut self.actor.world_pos.z, PAINTING_Z, 1.0, self.sub_cam_vel_factor * 10.0);
        approach_f(&mut self.sub_cam_vel_factor, 1.0, 1.0, 0.05);
        if (self.actor.world_pos.z - PAINTING_Z).abs() < 300.0 && !self.spawned_warp {
            self.spawned_warp = true;
            let pos = Vec3::new(GND_BOSSROOM_CENTER_X, self.actor.world_pos.y + 50.0, PAINTING_Z);
            self.spawn_child(play, ACTOR_EN_FHG_FIRE, pos, [0, self.actor.shape_rot.y, 0], FHGFIRE_WARP_RETREAT);
            self.fhg_fire_kill_warp = true;
        }
        approach_f(&mut self.sub_cam_at.x, self.actor.world_pos.x, 0.2, 50.0);
        approach_f(&mut self.sub_cam_at.z, self.actor.world_pos.z, 0.2, 50.0);
        if (self.actor.world_pos.z - PAINTING_Z).abs() < 1.0 {
            play.env_ctx.light_setting_override = 0;
            play.env_ctx.light_blend_rate_override = 20;
            self.cutscene_state = INTRO_FINISH;
            let a = self.anims.running.clone();
            self.morph_to_loop(a, -3.0);
            self.boss_gnd_signal = FHG_START_FIGHT;
            self.timers[1] = 75;
            self.timers[0] = 140;
        }
    }

    /// A painting's place 1.3 times out (`sPaintings[i].pos * 1.3` around (10, -3325)), its height
    /// `y`.
    fn painting_pos(i: i16, y: f32) -> Vec3 {
        let p = PAINTINGS[i as usize].0;
        Vec3::new((1.3 * p.x) + (GND_BOSSROOM_CENTER_X - 4.0), y, (1.3 * p.z) - -(GND_BOSSROOM_CENTER_Z - 10.0))
    }

    /// `EnfHG_SetupApproach`: tiny in painting `painting_index`, for the opposite one.
    pub fn setup_approach(&mut self, play: &mut PlayState, painting_index: i16) {
        let a = self.anims.running.clone();
        self.morph_to_loop(a, 0.0);
        self.action = Action::Approach;
        // Out of the table with other params (the C reads past it).
        self.cur_painting = painting_index.clamp(0, 5);
        self.target_painting = OPPOSITE_INDEX[self.cur_painting as usize];
        self.actor.world_pos = Self::painting_pos(self.cur_painting, PAINTINGS[self.cur_painting as usize].0.y + (GND_BOSSROOM_CENTER_Y + 153.0));
        self.actor.world_rot.y = PAINTINGS[self.cur_painting as usize].1 as i16;
        self.actor.teleported = true;
        self.in_painting_pos = Self::painting_pos(self.target_painting, PAINTINGS[self.target_painting as usize].0.y + (GND_BOSSROOM_CENTER_Y + 33.0));
        self.in_painting_vel_x = (((self.in_painting_pos.x - self.actor.world_pos.x).abs() * 2.0) * 0.01).max(1.0);
        self.in_painting_vel_z = (((self.in_painting_pos.z - self.actor.world_pos.z).abs() * 2.0) * 0.01).max(1.0);
        self.timers[0] = 100;
        self.actor.scale = Vec3::new(0.002, 0.002, 0.001);
        self.approach_rate = 0.0;
        let f = fog_color(play);
        self.warp_color_filter = [f[0], f[1], f[2], 0.0, 0.0];
        self.turn_rot = 0;
        self.turn_target = 0;
        self.spawned_warp = false;
    }

    /// The real one's gallop, every eighth frame, at `hoofSfxPos`.
    fn gallop_sfx(&mut self, play: &mut PlayState) {
        if self.params() == GND_REAL_BOSS {
            self.hoof_sfx_pos = self.actor.projected_pos / (self.actor.scale.x * 100.0);
            if self.gallop_timer % 8 == 0
                && let Some(h) = play.cur_actor
            {
                play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_VEC_HOOF), NA_SE_EV_HORSE_RUN);
            }
        }
    }

    /// `EnfHG_Approach`.
    fn approach(&mut self, play: &mut PlayState) {
        self.gallop_sfx(play);
        self.skel.update();
        approach_f(&mut self.actor.scale.x, SCALE, 1.0, self.approach_rate);
        approach_f(&mut self.approach_rate, 0.0002, 1.0, 0.0000015);
        approach_f(&mut self.actor.world_pos.y, 60.0, 0.1, 1.0);
        self.actor.scale.y = self.actor.scale.x;
        if self.timers[0] == 0 {
            if self.params() != GND_REAL_BOSS {
                self.timers[0] = 140;
                self.action = Action::Retreat;
                let a = self.anims.running.clone();
                self.morph_to_loop(a, 0.0);
                self.turn_target = i16::MIN;
            } else {
                self.action = Action::Attack;
                audio_play_actor_sfx2(play, NA_SE_EV_GANON_HORSE_NEIGH);
                self.timers[0] = 40;
                let pos = self.actor.world_pos + Vec3::Y * 50.0;
                self.spawn_child(play, ACTOR_EN_FHG_FIRE, pos, [0, self.actor.shape_rot.y.wrapping_add(i16::MIN), 0], FHGFIRE_WARP_EMERGE);
                self.fhg_fire_kill_warp = false;
            }
        }
    }

    /// Its fog back to the room's (@bug (game): the red for all three).
    fn fog_back(&mut self, play: &PlayState) {
        let r = fog_color(play)[0];
        for c in &mut self.warp_color_filter[..3] {
            approach_f(c, r, 1.0, 10.0);
        }
        approach_f(&mut self.warp_color_filter[3], 0.0, 1.0, 5.0);
    }

    /// `EnfHG_Attack`: out through the painting, across the room with his strike, in at the other.
    fn attack(&mut self, play: &mut PlayState) {
        self.boss_gnd_in_painting = false;
        self.skel.update();
        if self.timers[0] != 0 {
            approach_f(&mut self.actor.scale.z, SCALE, 1.0, 0.0002);
            if self.timers[0] == 1 {
                self.boss_gnd_signal = FHG_RAISE_SPEAR;
                self.timers[1] = 50;
                let a = self.anims.leap.clone();
                self.morph_to_play_once(a, 0.0);
            }
            for c in &mut self.warp_color_filter[..3] {
                approach_f(c, 255.0, 1.0, 10.0);
            }
            approach_f(&mut self.warp_color_filter[3], -60.0, 1.0, 5.0);
        } else {
            self.fog_back(play);
            if self.timers[1] == 29 {
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_MASIC2);
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_VOICE);
            }
            if self.hit_timer == 0 {
                if self.timers[1] == 24 {
                    let w = self.actor.world_pos;
                    self.spawn_child(play, ACTOR_EN_FHG_FIRE, Vec3::new(w.x, (w.y + 100.0) + 25.0, w.z), [0; 3], FHGFIRE_LIGHTNING_STRIKE);
                }
                if self.timers[1] == 45 {
                    let a = self.anims.air.clone();
                    self.morph_to_loop(a, 0.0);
                }
                if self.timers[1] == 38 {
                    self.boss_gnd_signal = FHG_LIGHTNING;
                }
                if self.timers[1] == 16 {
                    let a = self.anims.land.clone();
                    self.morph_to_play_once(a, 0.0);
                    self.boss_gnd_signal = FHG_RESET;
                }
            }
            approach_f(&mut self.actor.scale.z, SCALE, 1.0, 0.002);
            approach_f(&mut self.actor.world_pos.x, self.in_painting_pos.x, 1.0, self.in_painting_vel_x);
            approach_f(&mut self.actor.world_pos.y, 60.0, 0.1, 1.0);
            approach_f(&mut self.actor.world_pos.z, self.in_painting_pos.z, 1.0, self.in_painting_vel_z);
        }
        if self.hit_timer == 20 {
            self.action = Action::Damage;
            self.spawned_warp = false;
            let a = self.anims.land.clone();
            self.change(a, -1.0, ANIMMODE_ONCE, -5.0);
            self.timers[0] = 10;
            self.boss_gnd_signal = FHG_RESET;
            self.damage_speed_mod = 1.0;
        } else {
            let dxz = self.dist_to_painting();
            if dxz < 350.0 {
                self.boss_gnd_in_painting = true;
            }
            if dxz < 300.0 && !self.spawned_warp {
                self.spawned_warp = true;
                self.spawn_retreat_warp(play, 0);
                self.fhg_fire_kill_warp = true;
            }
            if dxz == 0.0 {
                self.timers[0] = 140;
                self.action = Action::Retreat;
                let a = self.anims.running.clone();
                self.morph_to_loop(a, 0.0);
                self.boss_gnd_signal = FHG_RIDE;
            }
        }
    }

    /// `dxz` to `inPaintingPos`.
    fn dist_to_painting(&self) -> f32 {
        let dx = self.actor.world_pos.x - self.in_painting_pos.x;
        let dz = self.actor.world_pos.z - self.in_painting_pos.z;
        (dx * dx + dz * dz).sqrt()
    }

    /// The warp into the painting ahead (`FHGFIRE_WARP_RETREAT`).
    fn spawn_retreat_warp(&mut self, play: &mut PlayState, turn: i16) {
        let pos = Vec3::new(self.in_painting_pos.x, self.actor.world_pos.y + 50.0, self.in_painting_pos.z);
        self.spawn_child(play, ACTOR_EN_FHG_FIRE, pos, [0, self.actor.shape_rot.y.wrapping_add(turn), 0], FHGFIRE_WARP_RETREAT);
    }

    /// `EnfHG_Damage`: slowed to a stop in 10 frames, then backwards into the painting it came
    /// from; there his rider stays on or, at 24 health or less, leaves it.
    fn damage(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.fog_back(play);
        approach_f(&mut self.actor.scale.z, SCALE, 1.0, 0.002);
        if self.timers[0] != 0 {
            approach_zero_f(&mut self.damage_speed_mod, 1.0, 0.1);
            if self.timers[0] == 1 {
                self.target_painting = self.cur_painting;
                self.in_painting_pos = Self::painting_pos(self.target_painting, PAINTINGS[self.target_painting as usize].0.y);
            }
        } else {
            approach_f(&mut self.damage_speed_mod, 1.0, 1.0, 0.1);
        }
        approach_f(&mut self.actor.world_pos.x, self.in_painting_pos.x, 1.0, self.damage_speed_mod * self.in_painting_vel_x);
        approach_f(&mut self.actor.world_pos.y, 60.0, 0.1, 1.0);
        approach_f(&mut self.actor.world_pos.z, self.in_painting_pos.z, 1.0, self.damage_speed_mod * self.in_painting_vel_z);
        let dxz2 = self.dist_to_painting();
        if dxz2 < 300.0 && !self.spawned_warp {
            self.spawned_warp = true;
            self.spawn_retreat_warp(play, i16::MIN);
        }
        if dxz2 == 0.0 {
            self.timers[0] = 140;
            self.action = Action::Retreat;
            let a = self.anims.running.clone();
            self.morph_to_loop(a, 0.0);
            let stays = self.boss(play).is_none_or(|b| {
                let stays = b.actor.col_chk_info.health > 24;
                if !stays {
                    b.fly_mode = GND_FLY_NEUTRAL;
                }
                stays
            });
            if stays {
                self.boss_gnd_signal = FHG_RIDE;
            }
            self.turn_target = i16::MIN;
        }
    }

    /// `EnfHG_Retreat`.
    fn retreat(&mut self, play: &mut PlayState) {
        if self.turn_target != 0 {
            approach_s(&mut self.turn_rot, self.turn_target, 5, 2000);
        }
        self.gallop_sfx(play);
        self.skel.update();
        approach_f(&mut self.actor.scale.z, 0.001, 1.0, 0.001);
        approach_f(&mut self.actor.scale.x, 0.002, 0.05, 0.0001);
        approach_f(&mut self.actor.world_pos.y, 200.0, 0.05, 1.0);
        self.actor.scale.y = self.actor.scale.x;
        let real = self.params() == GND_REAL_BOSS;
        if self.timers[0] == 80 && real {
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_LAUGH);
        }
        if self.timers[0] != 0 {
            return;
        }
        if !real {
            self.kill_actor = true;
            if let Some(b) = self.boss(play) {
                b.kill_actor = true;
            }
        } else if self.boss(play).is_some_and(|b| b.fly_mode != GND_FLY_PAINTING) {
            self.action = Action::Done;
            self.drawn = false;
        } else {
            let painting_idx_real = (play.rand.zero_one() * 5.99) as i16;
            self.setup_approach(play, painting_idx_real);
            let mut painting_idx_fake;
            loop {
                painting_idx_fake = (play.rand.zero_one() * 5.99) as i16;
                if painting_idx_fake != painting_idx_real {
                    break;
                }
            }
            let pos = self.actor.world_pos;
            self.spawn_child(play, ACTOR_BOSS_GANONDROF, pos, [0; 3], painting_idx_fake + GND_FAKE_BOSS);
        }
    }
}

/// `SfxPos::ActorVec` indices: `hoofSfxPos`, `EnfHG_Intro`'s static `audioVec`.
const SFX_VEC_HOOF: u8 = 0;
const SFX_VEC_AUDIO: u8 = 1;

/// `GND_BOSSROOM_CENTER_X`, `_Y`, `_Z`.
const ROOM_CENTER: Vec3 = Vec3::new(GND_BOSSROOM_CENTER_X, GND_BOSSROOM_CENTER_Y, GND_BOSSROOM_CENTER_Z);

const BAKE: &str = "En_fHG/horse";

/// The skin's bake (`Gfx_SetupDL_25Opa`, the bake's start).
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::Skin { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() } }]
}

impl ActorImpl for EnfHG {
    actor_base!();

    /// `EnfHG_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.kill_actor {
            self.actor.kill();
            return;
        }
        self.gallop_timer = self.gallop_timer.wrapping_add(1);
        self.boss_gnd_in_painting = true;
        for t in &mut self.timers {
            if *t != 0 {
                *t -= 1;
            }
        }
        match self.action {
            Action::Intro => self.intro(play),
            Action::Approach => self.approach(play),
            Action::Attack => self.attack(play),
            Action::Damage => self.damage(play),
            Action::Retreat => self.retreat(play),
            // EnfHG_Done.
            Action::Done => self.boss_gnd_in_painting = false,
        }
        if self.hit_timer != 0 {
            self.hit_timer -= 1;
        }
        self.actor.focus_pos = self.actor.world_pos + Vec3::Y * 70.0;
        self.actor.shape_rot.y = self.actor.world_rot.y;
        let hit = self.hit_timer as f32 / 20.0;
        self.actor.shape_y_offset = sin_s((self.hit_timer as i32 * 0x9000) as i16) * 700.0 * hit;
        self.actor.shape_rot.z = ((sin_s((self.hit_timer as i32 * 0x7000) as i16) * 1500.0) as i16 as f32 * hit) as i16;
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn sfx_pos(&self, i: u8) -> Vec3 {
        if i == SFX_VEC_HOOF { self.hoof_sfx_pos } else { Vec3::new(0.0, 0.0, 50.0) }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.turn_rot];
        rs.values = self.warp_color_filter.to_vec();
        rs
    }

    /// `EnfHG_Draw`: the skin (`func_800A6330`, `SKIN_TRANSFORM_IS_FHG`: `turnRot` on its root's
    /// yaw) in its own fog, or the hit's.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[turn_rot], Ok(filter)) = (&rs.joints, &rs.angles[..], <&[f32; 5]>::try_from(&rs.values[..])) else { return };
        let hit = self.actor.parent.and_then(|h| play.actors.downcast::<BossGanondrof>(h)).is_some_and(|b| b.invinc_timer & 4 != 0 && b.fly_mode == GND_FLY_PAINTING);
        let mut joints = joints.rot.clone();
        if let Some(root) = joints.get_mut(1) {
            root[1] = root[1].wrapping_add(turn_rot);
        }
        let place = SkinPlace { scale: rs.scale, rot: rs.rot, pos: rs.pos, y_offset: rs.y_offset };
        let (mats, skin_mtx) = apply_anim_transformations(&self.skeleton, &joints, &place, true);
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKE)),
            transform: to_mat4(&skin_mtx),
            bones: skin_bones(&self.skeleton, &mats, false),
            params: DrawParams { fog: Some(if hit { hit_fog() } else { warp_fog(filter) }), ..Default::default() },
        });
    }
}
