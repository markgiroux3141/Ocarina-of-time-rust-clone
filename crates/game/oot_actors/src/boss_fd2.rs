//! `Boss_Fd2` (`ovl_Boss_Fd2/z_boss_fd2.c`): Volvagia out of a hole, his other half to `Boss_Fd`,
//! which spawns it and keeps his health, his broken face (`faceExposed`), his lights, his glow and
//! his particles; this one reads and writes them through its `parent`. It waits unseen
//! (`BossFd2_Wait`) for `FD2_SIGNAL_GROUND`, then:
//!
//! - **Out of a hole at random** (`BossFd2_Emerge`): the lava thrown up first, the longer the
//!   healthier he is (30 frames at full health, 25, 20, 10, 5), and with less than 18 health up
//!   to three holes that are only a feint (`FD2_FAKEOUT_COUNT`). Link within 120 is thrown back.
//! - **An attack** after 20 to 50 frames turning to Link (`BossFd2_Idle`): his claws within 200
//!   (`BossFd2_ClawSwipe`), else fire, his head following Link (`BossFd2_BreatheFire`); then back
//!   down (`BossFd2_Burrow`). After three holes, once hurt, it's `Boss_Fd`'s turn
//!   (`FD2_SIGNAL_FLY`).
//! - **The Megaton Hammer** on his face (2, never below 1) breaks its armour and stuns him
//!   (`BossFd2_Vulnerable`): 60 frames in which the hookshot pulls Link to him and a sword does
//!   its damage, anything else 2 (an ice arrow 4) but not the last 2; then he flies.
//! - **The death** (`BossFd2_Death`): back down with the camera on him, `Boss_Fd`'s death
//!   (`FD2_SIGNAL_DEATH`) filmed from here, the blue warp and the room's clear flag as the skull
//!   burns.
//!
//! The manes are three strands of 10 joints that trail his head (`BossFd2_UpdateMane`), worked out
//! by his draw (`draw_update`), as are his spheres, his focus and `headPos`.
//!
//! His limbs draw with two glows (the env alpha: `BFD_HEAD_TEX2_ALPHA` for the jaw, face and top,
//! `BFD_BODY_TEX2_ALPHA` for the rest), so his mesh is two bakes under one pose; limbs 1 to 15,
//! under the floor, aren't drawn.
//!
//! Placed nowhere: spawned by `Boss_Fd`.
//!
//! **Params**: `introState` as `Boss_Fd` spawns it (1): 0 comes out at once (never used: he has
//! no parent yet), anything else waits.
//! **Flags**: sets the room's clear flag at the death.

use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, approach_s, atan2_s, cos_s, f2s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile, actor_set_player_knockback_large, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed, TextLine};
use oot_game::audio::SEQ_PLAYER_BGM_MAIN;
use oot_game::audio::bgm::seq_cmd1;
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use crate::bg_mori::actor_base;
use crate::boss_fd::*;
use crate::boss_ganondrof::player_pos;
use crate::boss_goma::ACTOR_DOOR_WARP1;
use crate::door_warp1::WARP_DUNGEON_ADULT;

/// `ACTOR_BOSS_FD2` (`actor_table.h`).
pub const ACTOR_BOSS_FD2: i16 = 0x00A2;
pub const OBJECT: &str = "object_fd2";
const SKELETON: &str = "gHoleVolvagiaSkel";

/// `BossFd2Signal`: `Boss_Fd`'s `handoffSignal`.
pub const FD2_SIGNAL_NONE: u8 = 0;
pub const FD2_SIGNAL_FLY: u8 = 1;
pub const FD2_SIGNAL_DEATH: u8 = 2;
pub const FD2_SIGNAL_GROUND: u8 = 100;

/// `NA_SE_EN_VALVAISA_*` (`enemybank_table.h`).
pub const NA_SE_EN_VALVAISA_MAHI1: u16 = 0x38D2;
pub const NA_SE_EN_VALVAISA_MAHI2: u16 = 0x38D3;
pub const NA_SE_EN_VALVAISA_KNOCKOUT: u16 = 0x38D4;
pub const NA_SE_EN_VALVAISA_DAMAGE2: u16 = 0x38D6;
pub const NA_SE_EN_VALVAISA_SW_NAIL: u16 = 0x38D8;
pub const NA_SE_EN_VALVAISA_DEAD: u16 = 0x38D9;
pub const NA_SE_EN_VALVAISA_LAND: u16 = 0x3927;

/// `Boss_Fd2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_FD2,
    name: "Boss_Fd2",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params (`BFD_CS_NONE`: out at once).
pub const STATE: Field = Field::whole("params", Kind::Named(&[(BFD_CS_NONE as i32, "comes out at once (never used)"), (BFD_CS_WAIT as i32, "waits for Boss_Fd")]), "Boss_Fd's introState as it spawns him");

/// Boss_Fd2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[STATE],
    flags: &[FlagUse::new(Flag::Clear).sets().note("his death")],
    todo: false,
    objects: &[ObjectNeed::new("object_fd").note("Boss_Fd, whose particles and glow he uses")],
    texts: &[
        TextLine::new(0x0621).cond("C-Up while it's targeted").note("Navi: Volvagia: no known weak point"),
    ],
};

const fn body_sphere(limb: u8, center: [i16; 3], radius: i16) -> ColliderJntSphElementInit {
    sphere(false, limb, center, radius, 0x20, ATELEM_ON | ATELEM_SFX_NORMAL, ACELEM_NONE)
}

/// `sJntSphElementsInit`: his face, the only one that can be hit (and hooked), the only one that
/// doesn't hurt; his arms and his neck.
pub const JNT_SPH_ELEMENTS_INIT: [ColliderJntSphElementInit; 9] = [
    sphere(true, 35, [6000, 0, 0], 21, 0x20, ATELEM_NONE, ACELEM_ON | ACELEM_HOOKABLE),
    body_sphere(18, [4000, 0, 0], 13),
    body_sphere(19, [3000, 0, 0], 13),
    body_sphere(20, [4000, 0, 0], 15),
    body_sphere(24, [4000, 0, 0], 13),
    body_sphere(25, [3000, 0, 0], 13),
    body_sphere(26, [3500, 1500, 0], 15),
    body_sphere(17, [0, 0, 0], 26),
    body_sphere(30, [0, 0, 0], 17),
];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Emerge,
    Idle,
    Burrow,
    BreatheFire,
    ClawSwipe,
    Vulnerable,
    Damaged,
    Death,
    Wait,
}

/// `BossFd2CutsceneState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathState {
    Start,
    Retreat,
    Handoff,
    FdBody,
    FdSkull,
    Finish,
}

/// A strand's joints, and the pieces between them that are drawn.
const MANE_JOINTS: usize = 10;
const MANE_PIECES: usize = MANE_JOINTS - 1;
/// `BossFd2_UpdateMane`'s `spE8`: each piece's length, of 25.
const MANE_LENGTH: [f32; MANE_JOINTS] = [0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];

/// `BossFd2Mane`.
#[derive(Debug, Clone, Default)]
pub struct BossFd2Mane {
    /// x and y, radians (z is never set).
    pub rot: [Vec3; MANE_JOINTS],
    pub pos: [Vec3; MANE_JOINTS],
    pub pull: [Vec3; MANE_JOINTS],
    pub scale: [f32; MANE_JOINTS],
    pub head: Vec3,
}

impl BossFd2Mane {
    /// `BossFd2_UpdateMane`, but its draw: the joints pulled along behind `head`, 25 apart, each
    /// kept off the floor, with 0.88 of its move as the next frame's `pull`.
    fn update(&mut self) {
        // sp138, sp110.
        const LIFT: [f32; MANE_JOINTS] = [0.0, 100.0, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        const RISE_MAX: [f32; MANE_JOINTS] = [0.0, 5.0, -10.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0, 500.0];
        self.pos[0] = self.head;
        for p in &mut self.pull[1..] {
            approach_f(&mut p.x, 0.0, 1.0, 1.0);
            approach_f(&mut p.y, 0.0, 1.0, 1.0);
            approach_f(&mut p.z, 0.0, 1.0, 1.0);
        }
        for i in 1..MANE_JOINTS {
            let (prev, cur, pull) = (self.pos[i - 1], self.pos[i], self.pull[i]);
            let mut y = cur.y + pull.y - 2.0 + LIFT[i];
            if y > prev.y + RISE_MAX[i] {
                y = prev.y + RISE_MAX[i];
            }
            if self.head.y >= -910.0 && y < 110.0 {
                y = 110.0;
            }
            let d = Vec3::new(cur.x + pull.x - prev.x, y - prev.y, cur.z + pull.z - prev.z);
            let rot_y = atan2_f(d.z, d.x);
            let rot_x = -atan2_f((d.x * d.x + d.z * d.z).sqrt(), d.y);
            self.rot[i - 1] = Vec3::new(rot_x, rot_y, 0.0);
            let mut m = MtxF::IDENTITY;
            m.rotate_y(rot_y);
            m.rotate_x(rot_x);
            self.pos[i] = prev + m.mult_vec3f(Vec3::new(0.0, 0.0, MANE_LENGTH[i] * 25.0));
            self.pull[i] = (((self.pos[i] - cur) * 88.0) / 100.0).clamp(Vec3::splat(-30.0), Vec3::splat(30.0));
        }
    }
}

/// `Math_Atan2F` (`z_lib.c`): `Math_Atan2S`'s angle in radians.
pub(crate) fn atan2_f(x: f32, y: f32) -> f32 {
    atan2_s(x, y) as f32 * (std::f32::consts::PI / 0x8000 as f32)
}

/// The animations, by their use.
struct Anims {
    idle: Anim,
    turn: Anim,
    emerge: Anim,
    burrow: Anim,
    breathe_fire: Anim,
    claw_swipe: Anim,
    knockout: Anim,
    vulnerable: Anim,
    hit: Anim,
    damaged: Anim,
}

pub struct BossFd2 {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: Anims,
    pub action: Action,
    pub disable_at: bool,
    /// `work[]`, by their `FD2_*` names (`FD2_UNK_TIMER` only counts).
    pub turn_to_link: i16,
    pub action_state: i16,
    pub var_timer: i16,
    pub blink_timer: i16,
    pub scream_timer: i16,
    pub damage_flash_timer: i16,
    pub hole_counter: i16,
    pub invinc_timer: i16,
    pub fakeout_count: i16,
    /// The C has five; only the first is used.
    pub timer: i16,
    pub tex1_scroll: [f32; 2],
    pub tex2_scroll: [f32; 2],
    pub end_frame: f32,
    pub head_pos: Vec3,
    pub head_rot: Rot,
    pub eye_state: u8,
    /// `centerMane`, `rightMane`, `leftMane`.
    pub manes: [BossFd2Mane; 3],
    pub jaw_opening: f32,
    pub death_state: DeathState,
    pub sub_cam: SubCam,
    pub collider: ColliderJntSph,
    /// `actor.draw != NULL`.
    drawn: bool,
    /// What his draw reads of `Boss_Fd`: `faceExposed`, `BFD_BODY_TEX2_ALPHA`,
    /// `BFD_HEAD_TEX2_ALPHA`, `BFD_MANE_COLOR_*`.
    face_exposed: bool,
    glow: [f32; 2],
    mane_color: [f32; 3],
}

impl BossFd2 {
    /// `BossFd2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let Some(assets) = play.assets.clone() else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let loaded = (|| -> anyhow::Result<(Arc<Skeleton>, Anims)> {
            let anim = |name: &str| assets.animation(OBJECT, name);
            Ok((
                assets.skeleton(OBJECT, SKELETON)?,
                Anims {
                    idle: anim("gHoleVolvagiaIdleAnim")?,
                    turn: anim("gHoleVolvagiaTurnAnim")?,
                    emerge: anim("gHoleVolvagiaEmergeAnim")?,
                    burrow: anim("gHoleVolvagiaBurrowAnim")?,
                    breathe_fire: anim("gHoleVolvagiaBreatheFireAnim")?,
                    claw_swipe: anim("gHoleVolvagiaClawSwipeAnim")?,
                    knockout: anim("gHoleVolvagiaKnockoutAnim")?,
                    vulnerable: anim("gHoleVolvagiaVulnerableAnim")?,
                    hit: anim("gHoleVolvagiaHitAnim")?,
                    damaged: anim("gHoleVolvagiaDamagedAnim")?,
                },
            ))
        })();
        let (skeleton, anims) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("Boss_Fd2: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain: ATTENTION_RANGE_5, NAVI_ENEMY_VOLVAGIA, gravity 0, lockOnArrowOffset 0.
        actor.target_mode = 5;
        actor.navi_enemy_id = NAVI_ENEMY_VOLVAGIA;
        actor.gravity = 0.0;
        actor.scale = Vec3::splat(0.0069999993);
        actor.world_pos.y = -850.0;
        actor.shape_init(-580.0 / actor.scale.y, oot_game::shadow::ShadowDraw::None, 0.0);
        let emerge = STATE.get(actor.params) == BFD_CS_NONE;
        let skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anims.idle.clone()));
        let mut this = BossFd2 {
            actor,
            skel,
            skeleton,
            anims,
            action: Action::Wait,
            disable_at: false,
            turn_to_link: 0,
            action_state: 0,
            var_timer: 0,
            blink_timer: 0,
            scream_timer: 0,
            damage_flash_timer: 0,
            hole_counter: 0,
            invinc_timer: 0,
            fakeout_count: 0,
            timer: 0,
            tex1_scroll: [0.0; 2],
            tex2_scroll: [0.0; 2],
            end_frame: 0.0,
            head_pos: Vec3::ZERO,
            head_rot: Rot::default(),
            eye_state: EYE_OPEN,
            manes: Default::default(),
            jaw_opening: 0.0,
            death_state: DeathState::Start,
            sub_cam: SubCam::default(),
            collider: ColliderJntSph::new(&JNT_SPH_BASE, &JNT_SPH_ELEMENTS_INIT),
            drawn: true,
            face_exposed: false,
            glow: [0.0; 2],
            mane_color: [0.0; 3],
        };
        if emerge {
            this.setup_emerge(play);
        }
        Box::new(this)
    }

    /// `(BossFd*)this->actor.parent`.
    fn boss<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut BossFd> {
        self.actor.parent.and_then(|h| play.actors.downcast_mut::<BossFd>(h))
    }

    /// `(s8)bossFd->actor.colChkInfo.health`.
    fn health(&self, play: &mut PlayState) -> Option<i8> {
        self.boss(play).map(|b| b.actor.col_chk_info.health as i8)
    }

    /// `bossFd->timers[4]`: the lava thrown up at `holePosition`.
    fn set_splash(&self, play: &mut PlayState, frames: i16) {
        if let Some(b) = self.boss(play) {
            b.timers[4] = frames;
        }
    }

    /// `Animation_PlayOnce`, with `FD2_END_FRAME` its last.
    fn play_once(&mut self, anim: Anim) {
        self.end_frame = anim.last_frame();
        self.skel.play_once(anim);
    }

    /// `Animation_MorphToPlayOnce`, with `FD2_END_FRAME` its last.
    fn morph_to_once(&mut self, anim: Anim, morph: f32) {
        self.end_frame = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, self.end_frame, ANIMMODE_ONCE, morph);
    }

    /// `Animation_MorphToLoop(.., -5.0f)`.
    fn morph_to_loop(&mut self, anim: Anim) {
        self.skel.change(anim, 1.0, 0.0, 0.0, ANIMMODE_LOOP, -5.0);
    }

    /// `Animation_OnFrame(&this->skelAnime, this->fwork[FD2_END_FRAME])`.
    fn at_end(&self) -> bool {
        self.skel.on_frame(self.end_frame)
    }

    /// Under a hole at random.
    fn random_hole(&mut self, play: &mut PlayState) {
        let hole = HOLE_LOCATIONS[play.rand.zero_float(8.9) as usize];
        self.actor.world_pos.x = hole.x;
        self.actor.world_pos.z = hole.z;
        self.actor.teleported = true;
    }

    /// `BossFd2_SetupEmerge`.
    fn setup_emerge(&mut self, play: &mut PlayState) {
        self.skel.play_once(self.anims.emerge.clone());
        self.action = Action::Emerge;
        self.skel.play_speed = 0.0;
        self.random_hole(play);
        self.action_state = 0;
        self.timer = 10;
        if let Some(health) = self.health(play) {
            self.fakeout_count = match health {
                18.. => 0,
                12.. => 1,
                6.. => 2,
                _ => 3,
            };
        }
    }

    /// `BossFd2_Emerge`.
    fn emerge(&mut self, play: &mut PlayState) {
        self.skel.update();
        match self.action_state {
            0 => {
                let Some(health) = self.health(play) else { return };
                if self.timer == 0 && player_pos(play).y > 70.0 {
                    play.actor_request_quake_with_speed(1, 50, 0x5000);
                    self.action_state = 1;
                    self.hole_counter += 1;
                    self.actor.world_pos.y = -200.0;
                    self.timer = match health {
                        24 => 30,
                        18.. => 25,
                        12.. => 20,
                        6.. => 10,
                        _ => 5,
                    };
                    let (hole, splash) = (self.actor.world_pos, self.timer + 10);
                    if let Some(b) = self.boss(play) {
                        b.face_exposed = false;
                        b.hole_position.x = hole.x;
                        b.hole_position.z = hole.z;
                        b.timers[4] = splash;
                    }
                }
            }
            1 => {
                if self.timer == 0 {
                    if self.fakeout_count != 0 {
                        self.fakeout_count -= 1;
                        self.random_hole(play);
                        self.action_state = 0;
                        self.timer = 10;
                    } else {
                        self.skel.play_speed = 1.0;
                        self.end_frame = self.anims.emerge.last_frame();
                        self.action_state = 2;
                        audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_ROAR);
                        self.actor.shape_rot.y = self.actor.yaw_towards_player;
                        self.timer = 15;
                        self.actor.world_pos.y = 150.0;
                        self.actor.teleported = true;
                        for i in 0..MANE_JOINTS {
                            for m in [MANE_RIGHT, MANE_LEFT] {
                                self.manes[m].pos[i].x += play.rand.centered_float(100.0);
                                self.manes[m].pos[i].z += play.rand.centered_float(100.0);
                            }
                        }
                        if let Some(b) = self.boss(play) {
                            b.splash_timer = 5;
                        }
                    }
                }
            }
            _ => {
                approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 3, 0x7D0);
                if self.timer == 1 && self.actor.xz_dist_to_player < 120.0 {
                    actor_set_player_knockback_large(play, 3.0, self.actor.yaw_towards_player, 2.0, 0x20);
                    player_body_hit(play);
                }
                if self.at_end() {
                    self.setup_idle(play);
                }
            }
        }
    }

    /// `BossFd2_SetupIdle`.
    fn setup_idle(&mut self, play: &mut PlayState) {
        let turn = self.anims.turn.clone();
        let last = turn.last_frame();
        // Animation_PlayLoop.
        self.skel.change(turn, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        self.action = Action::Idle;
        self.timer = match self.health(play).unwrap_or(0) {
            24 => 50,
            12.. => 40,
            6.. => 30,
            _ => 20,
        };
    }

    /// `BossFd2_Idle`.
    fn idle(&mut self) {
        self.skel.update();
        let turning = |v: i16| (v as f32).abs() > 1000.0;
        let was = turning(self.turn_to_link);
        self.turn_to_link = smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 3, 0x7D0, 0);
        match (was, turning(self.turn_to_link)) {
            (false, true) => self.morph_to_loop(self.anims.turn.clone()),
            (true, false) => self.morph_to_loop(self.anims.idle.clone()),
            _ => {}
        }
        if self.timer == 0 {
            if self.actor.xz_dist_to_player < 200.0 {
                // BossFd2_SetupClawSwipe.
                self.morph_to_once(self.anims.claw_swipe.clone(), -5.0);
                self.action = Action::ClawSwipe;
            } else {
                // BossFd2_SetupBreatheFire.
                self.morph_to_once(self.anims.breathe_fire.clone(), -5.0);
                self.action = Action::BreatheFire;
                self.action_state = 0;
            }
        }
    }

    /// `BossFd2_SetupBurrow`.
    fn setup_burrow(&mut self, play: &mut PlayState) {
        self.morph_to_once(self.anims.burrow.clone(), -5.0);
        self.action = Action::Burrow;
        self.set_splash(play, 30);
        self.action_state = 0;
    }

    /// `BossFd2_Burrow`.
    fn burrow(&mut self, play: &mut PlayState) {
        if self.action_state == 0 {
            self.skel.update();
            if self.at_end() {
                self.action_state = 1;
                self.timer = 25;
            }
            return;
        }
        approach_f(&mut self.actor.world_pos.y, -100.0, 1.0, 10.0);
        if self.timer == 0 {
            if self.hole_counter >= 3 && self.health(play).is_some_and(|h| h < 24) {
                self.hole_counter = 0;
                self.hand_off(play, FD2_SIGNAL_FLY);
            } else {
                self.setup_emerge(play);
            }
        }
    }

    /// `BossFd2_Wait` from now on, `Boss_Fd` told so.
    fn hand_off(&mut self, play: &mut PlayState, signal: u8) {
        self.action = Action::Wait;
        if let Some(b) = self.boss(play) {
            b.handoff_signal = signal;
        }
    }

    /// `BossFd2_BreatheFire`.
    fn breathe_fire(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.at_end() {
            self.setup_burrow(play);
        }
        let mut breath_opacity = 0;
        let frame = self.skel.cur_frame;
        if (25.0..70.0).contains(&frame) {
            if frame == 25.0 {
                play.env_ctx.light_blend = 0.0;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_FIRE - SFX_FLAG);
            breath_opacity = if frame > 50.0 { ((70.0 - frame) * 12.0) as i16 } else { 255 };
            let to_link = player_pos(play) - self.head_pos;
            let angle_y = atan2_s(to_link.z, to_link.x).wrapping_sub(self.actor.shape_rot.y).clamp(-0x1F40, 0x1F40);
            let angle_x = atan2_s((to_link.x * to_link.x + to_link.z * to_link.z).sqrt(), to_link.y).wrapping_neg();
            let angle_x = angle_x.wrapping_add(-0x1B58).clamp(-0xFA0, 0x3E8);
            approach_s(&mut self.head_rot.y, angle_y, 5, 0x7D0);
            approach_s(&mut self.head_rot.x, angle_x, 5, 0x7D0);
        } else {
            approach_s(&mut self.head_rot.y, 0, 5, 0x7D0);
            approach_s(&mut self.head_rot.x, 0, 5, 0x7D0);
        }
        if breath_opacity != 0 {
            let yaw = self.actor.shape_rot.y.wrapping_add(self.head_rot.y);
            let pitch = binang_to_rad_alt(self.head_rot.x) + 0.5;
            let (head, var_timer) = (self.head_pos, self.var_timer);
            with_effects(play, self.actor.parent, |fx, rand| breathe(fx, BOSSFD_EFFECT_COUNT, rand, head, binang_to_rad_alt(yaw), pitch, var_timer, breath_opacity, yaw));
            if let Some(b) = self.boss(play) {
                b.fog_mode = 2;
            }
        }
    }

    /// `BossFd2_ClawSwipe`.
    fn claw_swipe(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(5.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_ROAR);
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_SW_NAIL);
        }
        if self.at_end() {
            self.setup_burrow(play);
        }
    }

    /// `BossFd2_Vulnerable`.
    fn vulnerable(&mut self, play: &mut PlayState) {
        self.disable_at = true;
        self.actor.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        self.skel.update();
        if self.action_state == 0 {
            if self.skel.on_frame(13.0) {
                audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_MAHI2);
            }
            if self.skel.on_frame(self.end_frame - 3.0) {
                let focus = self.actor.focus_pos;
                with_effects(play, self.actor.parent, |fx, rand| {
                    for _ in 0..25 {
                        let vel = upward(rand, 8.0, 1.0, 0.0);
                        let pos = centered(rand, 10.0, 10.0, 10.0) + focus;
                        spawn_dust(fx, pos, vel, Vec3::Y * 0.5, rand.zero_float(100.0) + 300.0);
                    }
                });
                audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_LAND);
            }
            if self.at_end() {
                self.morph_to_loop(self.anims.vulnerable.clone());
                self.action_state = 1;
                self.timer = 60;
            }
        } else {
            if self.var_timer & 0xF == 0xF {
                audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_KNOCKOUT);
            }
            if self.timer == 0 {
                self.setup_burrow(play);
            }
        }
    }

    /// `BossFd2_Damaged`.
    fn damaged(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.disable_at = true;
        match self.action_state {
            0 => {
                if self.at_end() {
                    self.play_once(self.anims.damaged.clone());
                    self.action_state = 1;
                }
            }
            1 => {
                if self.skel.on_frame(6.0) {
                    audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_DAMAGE2);
                }
                if self.skel.on_frame(20.0) {
                    self.set_splash(play, 30);
                }
                if self.at_end() {
                    self.action_state = 2;
                    self.timer = 25;
                }
            }
            _ => {
                approach_f(&mut self.actor.world_pos.y, -100.0, 1.0, 10.0);
                if self.timer == 0 {
                    self.hand_off(play, FD2_SIGNAL_FLY);
                }
            }
        }
    }

    /// `BossFd2_SetupDeath`.
    fn setup_death(&mut self) {
        let anim = self.anims.damaged.clone();
        self.end_frame = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, self.end_frame, ANIMMODE_ONCE_INTERP, -3.0);
        self.action = Action::Death;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.death_state = DeathState::Start;
    }

    /// `BossFd2_Death`.
    fn death(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.death_state == DeathState::Start {
            self.death_state = DeathState::Retreat;
            play.start_manual();
            let me = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_1);
            self.sub_cam.start(play);
            self.sub_cam.eye = play.game_camera.eye;
            self.sub_cam.at = play.game_camera.at;
            self.sub_cam.eye_vel = Vec3::splat(100.0);
            self.sub_cam.at_vel = Vec3::splat(100.0);
            self.sub_cam.accel = 0.02;
            self.timer = 0;
            self.hole_counter = 0;
            self.sub_cam.eye_max_vel_frac = Vec3::splat(0.1);
            self.sub_cam.at_max_vel_frac = Vec3::splat(0.1);
        }
        match self.death_state {
            DeathState::Start | DeathState::Retreat => self.death_retreat(play),
            DeathState::Handoff => {
                if self.timer == 0 {
                    self.drawn = false;
                    self.death_state = DeathState::FdBody;
                    if let Some(b) = self.boss(play) {
                        b.handoff_signal = FD2_SIGNAL_DEATH;
                    }
                    self.action_state = 0;
                    self.sub_cam.vel_factor = 0.0;
                } else {
                    approach_f(&mut self.actor.world_pos.y, -100.0, 1.0, 5.0);
                }
            }
            DeathState::FdBody => self.death_fd_body(play),
            DeathState::FdSkull => self.death_fd_skull(play),
            DeathState::Finish => {}
        }
        self.sub_cam.update(play);
    }

    /// `DEATH_RETREAT`: writhing down his hole, for 100 frames (`FD2_HOLE_COUNTER`).
    fn death_retreat(&mut self, play: &mut PlayState) {
        self.hole_counter += 1;
        let retreat_speed = match self.hole_counter {
            ..15 => 1.0,
            15..20 => 0.5,
            _ => 0.25,
        };
        if self.hole_counter == 1 || self.hole_counter == 40 {
            self.scream_timer = 20;
            if self.hole_counter == 40 {
                play.audio.stop_sfx_by_id(NA_SE_EN_VALVAISA_DEAD);
            }
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_DAMAGE2);
        }
        approach_f(&mut self.skel.play_speed, retreat_speed, 1.0, 1.0);
        let mut m = MtxF::IDENTITY;
        m.rotate_y(binang_to_rad_alt(self.actor.yaw_towards_player) + 0.2);
        let off = m.mult_vec3f(Vec3::new(0.0, 0.0, 250.0));
        self.sub_cam.eye_next = Vec3::new(self.actor.world_pos.x + off.x, 140.0, self.actor.world_pos.z + off.z);
        if self.actor.focus_pos.y >= 90.0 {
            self.sub_cam.at_next = self.actor.focus_pos;
        }
        if self.timer == 0 {
            if self.skel.on_frame(20.0) {
                self.set_splash(play, 60);
            }
            if self.hole_counter >= 100 {
                self.death_state = DeathState::Handoff;
                self.timer = 50;
            }
        } else if self.skel.on_frame(15.0) {
            // (Never: the timer is 0 for the whole state. Its end frame stays FD2_END_FRAME's.)
            self.morph_to_once(self.anims.damaged.clone(), -10.0);
        }
    }

    /// `DEATH_FD_BODY`: the camera on `Boss_Fd`, out of the middle hole and round the room, until
    /// the last of his bones fall.
    fn death_fd_body(&mut self, play: &mut PlayState) {
        let Some(b) = self.boss(play) else { return };
        let (pos, rot_x) = (b.actor.world_pos, b.actor.world_rot.x);
        let bones_fallen = b.action_state == BOSSFD_BONES_FALL && b.timers[0] == 5;
        let cam = &mut self.sub_cam;
        if pos.y < 80.0 {
            if rot_x > 0x3000 {
                cam.at_next = Vec3::new(pos.x, 80.0, pos.z);
                cam.eye_next = Vec3::new(pos.x, 150.0, pos.z + 300.0);
            }
        } else {
            cam.at_next = pos;
            cam.eye_next.x = self.actor.world_pos.x;
            approach_f(&mut cam.eye_next.y, 200.0, 1.0, 2.0);
            approach_f(&mut cam.eye_next.z, pos.z + 200.0, 1.0, 3.0);
            if self.action_state == 0 {
                self.action_state += 1;
                cam.vel_factor = 0.0;
                cam.accel = 0.02;
                play.player_set_cs_action_with_halted_actors(self.actor.parent, PLAYER_CSACTION_1);
            }
        }
        if bones_fallen {
            self.death_state = DeathState::FdSkull;
            cam.vel_factor = 0.0;
            cam.accel = 0.02;
            cam.eye_next.y = 150.0;
            cam.eye_next.z = pos.z + 300.0;
        }
    }

    /// `DEATH_FD_SKULL`: the camera on the skull's fall; its burning ends the cutscene.
    fn death_fd_skull(&mut self, play: &mut PlayState) {
        let cam = &mut self.sub_cam;
        approach_f(&mut cam.at_next.y, 100.0, 1.0, 100.0);
        cam.at_next.x = 0.0;
        cam.at_next.z = 0.0;
        cam.eye_next.x = 0.0;
        cam.eye_next.y = 140.0;
        approach_f(&mut cam.eye_next.z, 220.0, 0.5, 1.15);
        let Some(b) = self.boss(play) else { return };
        let skull_burn = b.action_state == BOSSFD_SKULL_BURN;
        if b.cam_shake_timer != 0 {
            b.cam_shake_timer -= 1;
            let shake = (b.cam_shake_timer as f32 / 0.5).min(20.0);
            self.sub_cam.at_y_offset = if b.cam_shake_timer & 1 != 0 { shake } else { -shake };
        }
        if skull_burn {
            self.death_state = DeathState::Finish;
            self.sub_cam.finish(play);
            play.stop_manual();
            let me = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_7);
            if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DOOR_WARP1, Vec3::new(0.0, 100.0, 0.0), [0; 3], WARP_DUNGEON_ADULT) {
                log::warn!("Boss_Fd2: the blue warp not spawned: {e:?}");
            }
            play.flags.set_clear(play.room_ctx.cur.num);
        }
    }

    /// `BossFd2_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        let Some(b) = self.boss(play) else { return };
        if b.handoff_signal == FD2_SIGNAL_GROUND {
            b.handoff_signal = FD2_SIGNAL_NONE;
            self.setup_emerge(play);
            self.timer = 20;
            self.hole_counter = 0;
        }
    }

    /// `BossFd2_CollisionCheck`.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.action == Action::ClawSwipe {
            for e in &mut self.collider.elements {
                if e.info.at_elem_flags & ATELEM_HIT != 0 {
                    e.info.at_elem_flags &= !ATELEM_HIT;
                    player_body_hit(play);
                }
            }
        }
        let Some(b) = self.boss(play) else { return };
        let face_exposed = b.face_exposed;
        let (elem, base) = if face_exposed { (ELEM_MATERIAL_UNK3, COL_MATERIAL_HIT3) } else { (ELEM_MATERIAL_UNK2, COL_MATERIAL_METAL) };
        let face = &mut self.collider.elements[0].info;
        face.elem_material = elem;
        self.collider.base.col_type = base;
        if face.ac_elem_flags & ACELEM_HIT == 0 {
            return;
        }
        face.ac_elem_flags &= !ACELEM_HIT;
        let dmg_flags = face.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags);
        let focus = self.actor.focus_pos;
        let health = &mut b.actor.col_chk_info.health;
        if !face_exposed {
            if dmg_flags & DMG_HAMMER != 0 {
                *health = health.wrapping_sub(2);
                if *health as i8 <= 2 {
                    *health = 1;
                }
                b.face_exposed = true;
                // BossFd2_SetupVulnerable.
                self.play_once(self.anims.knockout.clone());
                self.action = Action::Vulnerable;
                self.action_state = 0;
                self.invinc_timer = 30;
                self.damage_flash_timer = 5;
                audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_MAHI1);
                with_effects(play, self.actor.parent, |fx, rand| {
                    for _ in 0..30 {
                        let vel = upward(rand, 10.0, 5.0, 8.0);
                        let scale = (rand.zero_float(10.0) as i16 + 10) as f32;
                        spawn_debris(fx, rand, focus, vel, -Vec3::Y, scale);
                    }
                });
            }
            return;
        }
        let sword = collision_check_get_sword_damage(dmg_flags);
        let can_kill = sword != 0;
        let mut damage = match sword {
            0 if dmg_flags & DMG_ARROW_ICE != 0 => 4,
            0 => 2,
            d => d,
        };
        if dmg_flags & DMG_HOOKSHOT != 0 {
            damage = 0;
        }
        if *health as i8 > 2 || can_kill {
            *health = health.wrapping_sub(damage);
        }
        if *health as i8 <= 0 {
            *health = 0;
            self.setup_death();
            self.damage_flash_timer = 10;
            self.invinc_timer = 30000;
            play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_DEAD);
            enemy_start_finishing_blow(play, &self.actor);
        } else if damage != 0 {
            // BossFd2_SetupDamaged.
            self.play_once(self.anims.hit.clone());
            self.action = Action::Damaged;
            self.action_state = 0;
            self.damage_flash_timer = 10;
            self.invinc_timer = 100;
            audio_play_actor_sfx2(play, NA_SE_EN_VALVAISA_DAMAGE1);
        }
        if damage != 0 {
            with_effects(play, self.actor.parent, |fx, rand| {
                for _ in 0..30 {
                    let vel = upward(rand, 6.0, 4.0, 6.0);
                    let scale = (rand.zero_float(6.0) as i16 + 10) as f32;
                    spawn_skull_piece(fx, rand, focus, vel, -Vec3::Y, scale);
                }
            });
        }
    }

    /// `BossFd2_UpdateFace`.
    fn update_face(&mut self, play: &mut PlayState) {
        if self.var_timer % 8 == 0 && play.rand.zero_one() < 0.3 {
            self.blink_timer = 4;
        }
        self.eye_state = if matches!(self.action, Action::Vulnerable | Action::Damaged) {
            if self.var_timer & 0x10 != 0 { EYE_HALF } else { EYE_CLOSED }
        } else {
            EYE_STATES[self.blink_timer as usize]
        };
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        let (max_open, open_rate) = if self.scream_timer != 0 { (6000.0, 1300.0) } else { (if self.var_timer & 0x10 != 0 { 1000.0 } else { 0.0 }, 700.0) };
        approach_f(&mut self.jaw_opening, max_open, 0.3, open_rate);
        if self.scream_timer != 0 {
            self.scream_timer -= 1;
        }
    }

    /// The joints as `BossFd2_OverrideLimbDraw` leaves them (entry 0 is the root's translation).
    fn joints(&self) -> Vec<[i16; 3]> {
        let mut j = self.skel.joint_table.clone();
        if j.len() > LIMB_TOP {
            add_rot(&mut j[LIMB_NECK][1], -(self.head_rot.y as f32));
            add_rot(&mut j[LIMB_NECK][2], self.head_rot.x as f32);
            add_rot(&mut j[LIMB_FACE][2], -(self.jaw_opening * 0.1));
            add_rot(&mut j[LIMB_TOP][2], -(self.jaw_opening * 0.1));
            add_rot(&mut j[LIMB_JAW][2], self.jaw_opening);
        }
        j
    }
}

/// `Actor_PlaySfx(&player->actor, NA_SE_PL_BODY_HIT)`.
pub(crate) fn player_body_hit(play: &mut PlayState) {
    if let Some(h) = play.player {
        play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_PL_BODY_HIT);
    }
}

/// The limbs (1-based) his override and his post-draw know: the neck's top, the jaw, the face
/// and the head's top.
const LIMB_NECK: usize = 31;
const LIMB_JAW: usize = 32;
const LIMB_FACE: usize = 35;
const LIMB_TOP: usize = 36;

/// `eyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gHoleVolvagiaEyeOpenTex", "gHoleVolvagiaEyeHalfTex", "gHoleVolvagiaEyeClosedTex"];
const BAKE_BODY: &str = "Boss_Fd2/body";
const BAKE_MANE: &str = "Boss_Fd2/mane";

/// His jaw, face and top by his eyes, the face armoured or broken (`gHoleVolvagiaBrokenFaceDL`).
pub fn head_bake(broken: bool, eye: usize) -> String {
    format!("Boss_Fd2/{}_{eye}", if broken { "broken_head" } else { "head" })
}

/// His meshes: the body and arms, the head (each eye, armoured and broken), a piece of the mane.
pub fn bakes() -> Vec<MeshBake> {
    let is_head = |limb: usize| matches!(limb, LIMB_JAW | LIMB_FACE | LIMB_TOP);
    let bake = |name: String, eye: Option<usize>, broken: bool| {
        let (mut segments, prelude) = glow_segments();
        if let Some(e) = eye {
            segments.push((SEG_EYE, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[e].into() }));
        }
        let mut limbs = Vec::new();
        for limb in 1..=LIMB_TOP {
            let symbol = match limb {
                // OverrideLimbDraw's NULL lists, and the other bake's.
                1..16 => "",
                _ if is_head(limb) != eye.is_some() => "",
                LIMB_FACE if broken => "gHoleVolvagiaBrokenFaceDL",
                _ => continue,
            };
            limbs.push(LimbOverride { limb: (limb - 1) as u8, file: OBJECT.into(), symbol: symbol.into() });
        }
        MeshBake { name, object: OBJECT.into(), segments, prelude, body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKELETON.into(), limbs } }
    };
    let mut v = vec![bake(BAKE_BODY.into(), None, false)];
    for eye in 0..EYE_TEXTURES.len() {
        v.push(bake(head_bake(false, eye), Some(eye), false));
        v.push(bake(head_bake(true, eye), Some(eye), true));
    }
    v.push(material_bake(BAKE_MANE, OBJECT, "gHoleVolvagiaManeMaterialDL", "gHoleVolvagiaManeModelDL", true));
    v
}

/// `render_state`'s layout.
mod rs {
    /// `values`: each drawn piece of the three strands' place and thickness.
    pub const V_LEN: usize = 3 * super::MANE_PIECES * 4;
    /// `angles`: their x and y.
    pub const A_LEN: usize = 3 * super::MANE_PIECES * 2;
    /// `switches`: flags, the eyes, the body's and head's glow, the strands' greens, the scrolls.
    pub const S_FLAGS: usize = 0;
    pub const S_EYE: usize = 1;
    pub const S_ALPHA: usize = 2;
    pub const S_MANE: usize = 3;
    pub const S_SCROLL: usize = 4;
    pub const S_LEN: usize = 6;
    pub const DRAWN: u32 = 1;
    pub const FLASH: u32 = 2;
    pub const BROKEN: u32 = 4;
}

impl ActorImpl for BossFd2 {
    actor_base!();

    /// `BossFd2_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.disable_at = false;
        self.actor.flags &= !ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        self.var_timer = self.var_timer.wrapping_add(1);
        match self.action {
            Action::Emerge => self.emerge(play),
            Action::Idle => self.idle(),
            Action::Burrow => self.burrow(play),
            Action::BreatheFire => self.breathe_fire(play),
            Action::ClawSwipe => self.claw_swipe(play),
            Action::Vulnerable => self.vulnerable(play),
            Action::Damaged => self.damaged(play),
            Action::Death => self.death(play),
            Action::Wait => self.wait(play),
        }
        for t in [&mut self.timer, &mut self.damage_flash_timer, &mut self.invinc_timer] {
            if *t != 0 {
                *t -= 1;
            }
        }
        if self.death_state == DeathState::Start {
            if self.invinc_timer == 0 {
                self.collision_check(play);
            }
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            if !self.disable_at {
                play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            }
        }
        self.update_face(play);
        self.tex1_scroll[0] += 4.0;
        self.tex1_scroll[1] = 120.0;
        self.tex2_scroll[0] += 3.0;
        self.tex2_scroll[1] -= 2.0;
        if self.actor.focus_pos.y < 90.0 {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        }
    }

    /// `BossFd2_Draw`'s effects on the game: `BossFd2_PostLimbDraw`'s points and spheres, the
    /// manes' simulation (`BossFd2_DrawMane`); and what it reads of `Boss_Fd`.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.action == Action::Wait || self.actor.killed {
            return;
        }
        if let Some(b) = self.boss(play) {
            (self.face_exposed, self.glow, self.mane_color) = (b.face_exposed, [b.body_tex2_alpha, b.head_tex2_alpha], b.mane_color);
        }
        let a = &self.actor;
        let mut model = MtxF::set_translate_rotate_yxz(a.world_pos.x, a.world_pos.y + a.shape_y_offset * a.scale.y, a.world_pos.z, [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z]);
        model.scale(a.scale.x, a.scale.y, a.scale.z);
        let limbs = limb_matrices(&self.skeleton, &self.joints(), model);
        if let Some(face) = limbs.get(LIMB_FACE - 1) {
            self.actor.focus_pos = face.mult_vec3f(Vec3::new(4500.0, 0.0, 0.0));
            self.head_pos = face.mult_vec3f(Vec3::new(4000.0, 0.0, 0.0));
            self.manes[MANE_CENTER].head = face.mult_vec3f(Vec3::new(4000.0, -2900.0, 2000.0));
            self.manes[MANE_RIGHT].head = face.mult_vec3f(Vec3::new(4000.0, -1600.0, 0.0));
            self.manes[MANE_LEFT].head = face.mult_vec3f(Vec3::new(4000.0, -1600.0, -2000.0));
        }
        for (i, m) in limbs.iter().enumerate() {
            self.collider.update_spheres(i as u8 + 1, &m.to_mat4());
        }
        let swell = |m: f32, i: usize| f2s(m * self.var_timer as f32 + (i as i32 * 0x3200) as f32);
        for i in 0..MANE_JOINTS {
            let s = [sin_s(swell(5596.0, i)), sin_s(swell(5496.0, i)), cos_s(swell(5696.0, i))];
            for (m, s) in self.manes.iter_mut().zip(s) {
                m.scale[i] = 1.5 + 0.3 * s;
            }
        }
        self.manes.iter_mut().for_each(BossFd2Mane::update);
    }

    /// `actor.draw = NULL` once `Boss_Fd` has the death.
    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.joints = Some(JointTable { rot: self.joints(), face: 0 });
        for m in &self.manes {
            for i in 0..MANE_PIECES {
                r.values.extend(m.pos[i].to_array());
                r.values.push(m.scale[i]);
                r.angles.extend([rad_to_angle(m.rot[i].x), rad_to_angle(m.rot[i].y)]);
            }
        }
        let mut flags = 0;
        for (on, bit) in [(self.action != Action::Wait, rs::DRAWN), (self.damage_flash_timer & 2 != 0, rs::FLASH), (self.face_exposed, rs::BROKEN)] {
            if on {
                flags |= bit;
            }
        }
        let [body, head] = self.glow.map(|a| a as i32 as u8 as u32);
        let [cr, rt, lt] = self.mane_color.map(|c| c as i32 as u8 as u32);
        let s = scroll_values(self.tex1_scroll, self.tex2_scroll).map(|v| v as u16 as u32);
        r.switches = vec![flags, self.eye_state as u32, body | head << 8, cr | rt << 8 | lt << 16, s[0] | s[1] << 16, s[2] | s[3] << 16];
        r
    }

    /// `BossFd2_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (v, a, sw) = (&rs.values[..], &rs.angles[..], &rs.switches[..]);
        if v.len() < rs::V_LEN || a.len() < rs::A_LEN || sw.len() < rs::S_LEN || sw[rs::S_FLAGS] & rs::DRAWN == 0 {
            return;
        }
        let Some(joints) = &rs.joints else { return };
        let bones = self.skeleton.pose_override(&joints.rot, |_, _, _| Mat4::IDENTITY);
        let (s1, s2) = (sw[rs::S_SCROLL], sw[rs::S_SCROLL + 1]);
        let mut glow = SegmentValues::default();
        glow.read(SEG_SCROLL, &scroll([s1 as i16, (s1 >> 16) as i16, s2 as i16, (s2 >> 16) as i16]));
        let fog = flash_fog(sw[rs::S_FLAGS] & rs::FLASH != 0);
        let transform = actor_draw_matrix(rs);
        let head = head_bake(sw[rs::S_FLAGS] & rs::BROKEN != 0, (sw[rs::S_EYE] as usize).min(EYE_TEXTURES.len() - 1));
        for (bake, alpha) in [(BAKE_BODY, sw[rs::S_ALPHA] as u8), (head.as_str(), (sw[rs::S_ALPHA] >> 8) as u8)] {
            let mut sv = glow.clone();
            sv.env[SEG_ENV as usize] = Some([255, 255, 255, alpha]);
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: bones.clone(), params: DrawParams { segments: Some(sv), fog, ..Default::default() } });
        }
        // BossFd2_UpdateMane's pieces.
        for mode in [MANE_CENTER, MANE_RIGHT, MANE_LEFT] {
            for i in 0..MANE_PIECES {
                let k = mode * MANE_PIECES + i;
                let mut m = MtxF::set_translate(v[k * 4], v[k * 4 + 1], v[k * 4 + 2]);
                m.rotate_y(binang_to_rad_alt(a[k * 2 + 1]));
                m.rotate_x(binang_to_rad_alt(a[k * 2]));
                let xy = (0.01 - (i as f32 * 0.0009)) * MANE_LENGTH[i] * v[k * 4 + 3];
                m.scale(xy, xy, 0.01 * MANE_LENGTH[i]);
                m.rotate_x(std::f32::consts::PI / 2.0);
                out.xlu.push(mane_cmd(BAKE_MANE, m, (sw[rs::S_MANE] >> (mode * 8)) as u8));
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
