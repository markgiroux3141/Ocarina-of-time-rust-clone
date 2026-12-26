//! `En_Tr` (`ovl_En_Tr/z_en_tr.c`): Koume and Kotake in the cutscenes, before they're `Boss_Tw`: over the
//! desert as Nabooru is taken (Desert Colossus, layer 5) and in Twinrova's room as they set the Iron
//! Knuckle on Link (`jyasinboss`).
//!
//! The cutscene's cues run each (channel 3 for Koume, 2 for Kotake). Waiting (`EnTr_ChooseAction1`): cue 1
//! stands her at its place, cue 2 has her look over her shoulder and laugh, cue 3 take off (or, first, set
//! her flying), cue 4 hides her until 3 or 5, cue 7 circles the vortex 150 out, a quarter turn in 16 frames.
//! Flying (`EnTr_ChooseAction2`): along the cue, up to 20 a frame; cue 4 spins and shrinks her away in puffs
//! of her colours (24 frames) until cue 3 or 5 brings her back spinning (34); cue 6 casts: a ball of light
//! (`Demo_6K` 9 or 10) in her right hand, gone at the Iron Knuckle.
//!
//! The whole overlay is ported. She's drawn only while a cutscene has a cue for her.
//!
//! Params: `params` (0 Koume, 1 Kotake; any other is the C's `ASSERT`).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{atan2_s, cos_s, sin_s, smooth_step_to_s, step_to_f, vec3f_pitch, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EN_FANTOM_MASIC1, SFX_FLAG};
use oot_game::cutscene::CsCmdActorCue;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::bg_mori::actor_base;
use crate::demo_6k::ACTOR_DEMO_6K;
use crate::demo_effect::cue_on;
use crate::en_bb::NA_SE_EN_BUBLE_DOWN;
use crate::en_poh::NA_SE_EN_PO_DEAD2;

/// `ACTOR_EN_TR` (`actor_table.h`: 0x00CC).
pub const ACTOR_EN_TR: i16 = 0x00CC;
/// `OBJECT_TR`.
pub const OBJECT: &str = "object_tr";
/// `TR_KOUME`, `TR_KOTAKE`.
pub const TR_KOUME: i16 = 0;
pub const TR_KOTAKE: i16 = 1;

/// `enemybank_table.h`.
const NA_SE_EN_TWINROBA_TRANSFORM: u16 = 0x390D;
const NA_SE_EN_TWINROBA_FLY_DEMO: u16 = 0x397B;
const NA_SE_EN_TWINROBA_LAUGH: u16 = 0x39B0;
const NA_SE_EN_TWINROBA_LAUGH2: u16 = 0x39B1;
const NA_SE_EN_TWINROBA_SHOOT_VOICE: u16 = 0x39B3;

/// `En_Tr_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_TR, name: "En_Tr", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "Koume (fire; cue channel 3)"), (1, "Kotake (ice; cue channel 2)")]), "which sister");

/// En_Tr's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// The first of each is Koume's, the second Kotake's: `EnTr_Init`'s, `D_80B24368`, `D_80B24370`.
const STANDING: [&str; 2] = ["gKotakeKoumeStandingBroomOverRightShoulderAnim", "gKotakeKoumeStandingBroomOverLeftShoulderAnim"];
const LOOK: [&str; 2] = ["gKotakeKoumeLookOverLeftShoulderAnim", "gKotakeKoumeLookOverRightShoulderAnim"];
const LOOKING: [&str; 2] = ["gKotakeKoumeLookingOverLeftShoulderAnim", "gKotakeKoumeLookingOverRightShoulderAnim"];
/// `D_80B24378`, `D_80B24380` (both sisters').
const FLY: &str = "gKotakeKoumeFlyAnim";
const CAST: &str = "gKotakeKoumeCastMagicAnim";

/// `D_80B24388`, `D_80B243A4`: the puffs' places around her.
const PUFF_X: [f32; 7] = [0.0, 20.0, -30.0, 20.0, -20.0, -20.0, 30.0];
const PUFF_Y: [f32; 7] = [0.0, 30.0, 0.0, -30.0, 30.0, -30.0, 0.0];
/// `D_80B243C0`: prim and env, Koume's then Kotake's.
const PUFF_COLORS: [[u8; 4]; 4] = [[255, 200, 0, 255], [255, 0, 0, 255], [255, 255, 255, 255], [0, 0, 255, 255]];

/// `KOTAKE_KOUME_LIMB_RIGHT_HAND`.
const LIMB_RIGHT_HAND: usize = 19;
const SKELS: [&str; 2] = ["gKoumeSkel", "gKotakeSkel"];
/// `sEyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gKotakeKoumeEyeOpenTex", "gKotakeKoumeEyeHalfTex", "gKotakeKoumeEyeClosedTex"];
const SEG_EYES: u8 = 0x08;
const SEG_SETUP: u8 = 0x0C;

/// The bake of a sister with an eye.
pub fn bake_name(sister: usize, eye: usize) -> String {
    format!("En_Tr/{}_eye{eye}", ["koume", "kotake"][sister])
}

/// Its bakes: `Gfx_SetupDL_37Opa`, each sister's skeleton with each eye.
pub fn bakes() -> Vec<MeshBake> {
    (0..2)
        .flat_map(|sister| {
            (0..3).map(move |eye| MeshBake {
                name: bake_name(sister, eye),
                object: OBJECT.into(),
                segments: vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye].into() }), (SEG_SETUP, BakeSegment::Commands(crate::en_owl::setup_dl_37()))],
                prelude: vec![SEG_SETUP],
                body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKELS[sister].into(), limbs: Vec::new() },
            })
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnTr_ChooseAction1`: until her first cue.
    ChooseAction1,
    /// `EnTr_TurnLookOverShoulder`: standing, until cue 2.
    TurnLookOverShoulder,
    /// `EnTr_TakeOff`: looking, until cue 3.
    TakeOff,
    /// `EnTr_ChooseAction2`: flying along her cue.
    ChooseAction2,
    /// `EnTr_CrySpellcast`.
    CrySpellcast,
    /// `EnTr_FlyKidnapCutscene`: around the vortex.
    FlyKidnapCutscene,
    /// `EnTr_ShrinkVanish`.
    ShrinkVanish,
    /// `EnTr_WaitToReappear`: gone, until cue 3 or 5.
    WaitToReappear,
    /// `EnTr_Reappear`.
    Reappear,
}

pub struct EnTr {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    pub action: Action,
    /// `timer`: also the angle around the vortex.
    pub timer: u16,
    pub cue_channel: usize,
    pub eye_index: i16,
    pub blink_timer: i16,
    /// `animation`: what's looped once this one ends.
    pub animation: Option<&'static str>,
    /// `actor.draw`.
    pub drawn: bool,
}

/// A cue's place.
fn place(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
}

impl EnTr {
    fn anim(play: &PlayState, name: &str) -> Option<Anim> {
        play.assets.as_ref()?.animation(OBJECT, name).map_err(|e| log::error!("En_Tr: {e:#}")).ok()
    }

    /// `EnTr_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let sister = TYPE.get(actor.params);
        let skeleton = if (0..2).contains(&sister) {
            play.assets.as_ref().and_then(|a| a.skeleton(OBJECT, SKELS[sister as usize]).map_err(|e| log::error!("En_Tr: {e:#}")).ok())
        } else {
            log::error!("En_Tr: params {sister} (the C's ASSERT)");
            None
        };
        let anim = Self::anim(play, STANDING[(sister & 1) as usize]);
        let (Some(skeleton), Some(anim)) = (skeleton, anim) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        actor.child = None;
        actor.scale = Vec3::splat(0.01);
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anim.clone()));
        skel.play_once(anim);
        Box::new(EnTr {
            actor,
            skel,
            skeleton,
            action: Action::ChooseAction1,
            timer: 0,
            cue_channel: if sister as i16 == TR_KOUME { 3 } else { 2 },
            eye_index: 0,
            blink_timer: 0,
            animation: None,
            drawn: true,
        })
    }

    fn sister(&self) -> usize {
        (TYPE.get(self.actor.params) & 1) as usize
    }

    fn is_koume(&self) -> bool {
        self.sister() as i16 == TR_KOUME
    }

    /// `Animation_Change(&this->skelAnime, anim, 1.0f, 0.0f, last, mode, morph)`.
    fn change(&mut self, play: &PlayState, anim: &str, mode: u8, morph: f32) {
        if let Some(a) = Self::anim(play, anim) {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, mode, morph);
        }
    }

    /// Her cue, with a cutscene on.
    fn cue(&self, play: &PlayState) -> Option<CsCmdActorCue> {
        cue_on(play, self.cue_channel)
    }

    /// `EnTr_SetStartPosRotFromCue`.
    fn set_start_pos_rot_from_cue(&mut self, cue: &CsCmdActorCue) {
        self.actor.world_pos = place(cue.start_pos.into());
        self.actor.world_rot.y = cue.rot[1];
        self.actor.shape_rot.y = cue.rot[1];
    }

    /// `EnTr_SetRotFromCue`: a tenth of the way round, the shorter way.
    fn set_rot_from_cue(&mut self, cue: &CsCmdActorCue) {
        let mut diff = self.actor.world_rot.y as i32 - cue.rot[1] as i32;
        let mut sign = -1;
        if diff < 0 {
            diff = -diff;
            sign = 1;
        }
        if diff >= 0x8000 {
            sign = -sign;
            diff = 0x10000 - diff;
        }
        diff = (diff as f32 * 0.1) as i32;
        self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add((diff * sign) as i16);
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `func_80B24038`: toward the cue's place by the script's frame, a tenth of the way and at most 20,
    /// the velocity stepping to it by 1 each way.
    fn func_80b24038(&mut self, play: &PlayState, cue: &CsCmdActorCue) {
        let (start, end) = (place(cue.start_pos.into()), place(cue.end_pos.into()));
        // func_80B23FDC.
        let t = oot_game::env::lerp_weight(cue.end_frame, cue.start_frame, play.cs_ctx.frames).min(1.0);
        let at = Vec3::new((end.x - start.x) * t + start.x, (end.y - start.y) * t + start.y, (end.z - start.z) * t + start.z);
        let mut v = (at - self.actor.world_pos) * 0.1;
        let speed = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
        let capped = speed.clamp(0.0, 20.0);
        if speed != capped && speed != 0.0 {
            v *= capped / speed;
        }
        step_to_f(&mut self.actor.velocity.x, v.x, 1.0);
        step_to_f(&mut self.actor.velocity.y, v.y, 1.0);
        step_to_f(&mut self.actor.velocity.z, v.z, 1.0);
        self.actor.update_pos();
    }

    /// `EnTr_CrySpellcast`.
    fn cry_spellcast(&mut self, play: &mut PlayState) {
        // Both cry in the title screen's cutscene, only Kotake in the game's.
        if self.timer == 11 && (!self.is_koume() || play.save.scene_layer == 6) {
            play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_SHOOT_VOICE);
        }
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.actor.child = None;
        }
        self.fly_sfx();
    }

    fn fly_sfx(&mut self) {
        self.actor.play_sfx_flagged(NA_SE_EN_TWINROBA_FLY_DEMO - SFX_FLAG);
    }

    /// `EnTr_ChooseAction2`.
    fn choose_action2(&mut self, play: &mut PlayState) {
        let Some(cue) = self.cue(play) else { return };
        match cue.action {
            4 => {
                self.actor.scale = Vec3::splat(0.01);
                self.action = Action::ShrinkVanish;
                self.timer = 24;
                audio_play_actor_sfx2(play, NA_SE_EN_PO_DEAD2);
            }
            6 => {
                self.change(play, CAST, ANIMMODE_ONCE, -5.0);
                self.action = Action::CrySpellcast;
                self.animation = Some(FLY);
                self.timer = 39;
                let (pos, params) = (self.actor.world_pos, self.sister() as i16 + 9);
                if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DEMO_6K, pos, [0; 3], params) {
                    log::debug!("En_Tr: Demo_6K: {e:?}");
                }
                audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_MASIC1);
            }
            _ => {
                self.func_80b24038(play, &cue);
                self.set_rot_from_cue(&cue);
            }
        }
        self.fly_sfx();
    }

    /// `EnTr_FlyKidnapCutscene`.
    fn fly_kidnap_cutscene(&mut self, play: &mut PlayState) {
        let original = self.actor.world_pos;
        let Some(cue) = self.cue(play) else { return };
        if cue.action == 8 {
            self.func_80b24038(play, &cue);
            self.actor.world_rot.y = atan2_s(self.actor.velocity.z, self.actor.velocity.x);
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.world_rot.y, 10, 0x400, 0x100);
            self.actor.world_rot.y = self.actor.shape_rot.y;
        } else {
            self.set_start_pos_rot_from_cue(&cue);
            self.actor.world_pos += Vec3::new(sin_s(self.timer as i16) * 150.0, -100.0, cos_s(self.timer as i16) * 150.0);
            self.actor.shape_rot.y = (self.timer as i16).wrapping_add(0x4000);
            self.timer = self.timer.wrapping_add(0x400);
            self.actor.velocity = self.actor.world_pos - original;
        }
        if play.cs_ctx.frames < 670 {
            self.fly_sfx();
        }
    }

    /// `func_80B23254`: a puff in her colours at `which` of the seven places, behind her from the camera and
    /// away from it.
    fn puff(&self, play: &mut PlayState, which: usize, speed: f32, scale: f32) {
        let eye = play.active_camera().eye;
        let yaw = vec3f_yaw(eye, self.actor.world_pos);
        let reverse_pitch = vec3f_pitch(eye, self.actor.world_pos).wrapping_neg();
        let velocity = Vec3::new(cos_s(reverse_pitch) * (speed * sin_s(yaw)), sin_s(reverse_pitch) * speed, cos_s(reverse_pitch) * (speed * cos_s(yaw)));
        let from = self.actor.world_pos - velocity * 10.0;
        let pos = Vec3::new(from.x + (PUFF_X[which] * scale) * cos_s(yaw), from.y + PUFF_Y[which] * scale, from.z - (PUFF_X[which] * scale) * sin_s(yaw));
        let c = 2 * self.sister();
        play.with_ss(|ss| ss.func_8002829c(pos, velocity, Vec3::new(0.0, 0.5, 0.0), PUFF_COLORS[c], PUFF_COLORS[c + 1], (800.0 * scale) as i32 as i16, (80.0 * scale) as i32 as i16));
    }

    /// Two puffs a frame, a different two of the seven.
    fn puffs(&self, play: &mut PlayState, scale: f32) {
        let which = (self.timer as usize * 2) % 7;
        self.puff(play, which, 5.0, scale);
        self.puff(play, (which + 1) % 7, 5.0, scale);
    }

    /// `EnTr_ShrinkVanish`.
    fn shrink_vanish(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            if self.timer < 17 {
                if self.timer < 5 {
                    self.puffs(play, 0.2);
                }
                self.actor.scale = Vec3::splat(self.actor.scale.x * 0.9);
            }
            self.actor.shape_rot.y = (self.actor.shape_rot.y as i32 - self.timer as i32 * 0x28F + 0x3D68) as i16;
        } else {
            self.action = Action::WaitToReappear;
            self.drawn = false;
        }
        if self.timer == 4 {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLE_DOWN);
        }
        self.timer = self.timer.saturating_sub(1);
    }

    /// `EnTr_WaitToReappear`.
    fn wait_to_reappear(&mut self, play: &mut PlayState) {
        if let Some(cue) = self.cue(play).filter(|c| c.action == 3 || c.action == 5) {
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_TRANSFORM);
            self.timer = 34;
            self.set_start_pos_rot_from_cue(&cue);
            self.action = Action::Reappear;
            self.change(play, FLY, ANIMMODE_LOOP, 0.0);
            self.animation = None;
            self.actor.scale = Vec3::splat(0.003);
        }
    }

    /// `EnTr_Reappear`.
    fn reappear(&mut self, play: &mut PlayState) {
        let turn = (self.timer as i32 * 0x1A6) as i16;
        if self.timer >= 31 {
            self.puffs(play, 1.0);
        } else if self.timer == 30 {
            self.drawn = true;
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(turn);
        } else if self.timer > 0 {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(turn);
            self.actor.scale = Vec3::splat(self.actor.scale.x * 0.8 + 0.002);
        } else {
            self.action = Action::ChooseAction2;
            self.actor.scale = Vec3::splat(0.01);
        }
        self.timer = self.timer.saturating_sub(1);
        self.fly_sfx();
    }

    /// `EnTr_ChooseAction1`.
    fn choose_action1(&mut self, play: &PlayState) {
        let Some(cue) = self.cue(play) else { return };
        match cue.action {
            1 => {
                self.set_start_pos_rot_from_cue(&cue);
                self.action = Action::TurnLookOverShoulder;
            }
            3 => {
                self.set_start_pos_rot_from_cue(&cue);
                self.action = Action::ChooseAction2;
                self.change(play, FLY, ANIMMODE_LOOP, 0.0);
                self.animation = None;
            }
            4 => {
                self.action = Action::WaitToReappear;
                self.drawn = false;
            }
            7 => {
                self.action = Action::FlyKidnapCutscene;
                self.change(play, FLY, ANIMMODE_LOOP, 0.0);
                self.animation = None;
                let at = (play.gameplay_frames as u8 as u16).wrapping_mul(0x400);
                self.timer = if !self.is_koume() { at.wrapping_add(0x8000) } else { at };
            }
            _ => {}
        }
    }

    /// The pose, and the matrix her right hand's place is taken in (its parent's: `EnTr_OverrideLimbDraw`
    /// runs before the limb's own).
    fn hand_base(&self) -> Mat4 {
        let mut base = Mat4::IDENTITY;
        let bones = self.skeleton.pose_override(&self.skel.joint_table, |limb, pos, rot| {
            if limb == LIMB_RIGHT_HAND {
                (*pos, *rot) = (Vec3::ZERO, [0; 3]);
            }
            Mat4::IDENTITY
        });
        if let Some(b) = bones.get(LIMB_RIGHT_HAND - 1) {
            base = *b;
        }
        base
    }
}

impl ActorImpl for EnTr {
    actor_base!();

    /// `EnTr_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        match self.action {
            Action::ChooseAction1 => self.choose_action1(play),
            Action::TurnLookOverShoulder => {
                if self.cue(play).is_some_and(|c| c.action == 2) {
                    self.change(play, LOOK[self.sister()], ANIMMODE_ONCE, -4.0);
                    self.animation = Some(LOOKING[self.sister()]);
                    self.action = Action::TakeOff;
                }
            }
            Action::TakeOff => {
                if self.cue(play).is_some_and(|c| c.action == 3) {
                    self.change(play, FLY, ANIMMODE_LOOP, -10.0);
                    self.animation = None;
                    self.action = Action::ChooseAction2;
                }
            }
            Action::ChooseAction2 => self.choose_action2(play),
            Action::CrySpellcast => self.cry_spellcast(play),
            Action::FlyKidnapCutscene => self.fly_kidnap_cutscene(play),
            Action::ShrinkVanish => self.shrink_vanish(play),
            Action::WaitToReappear => self.wait_to_reappear(play),
            Action::Reappear => self.reappear(play),
        }
        if self.skel.update() {
            match self.animation.take() {
                Some(a) if LOOKING.contains(&a) => {
                    let laugh = if !self.is_koume() { NA_SE_EN_TWINROBA_LAUGH2 } else { NA_SE_EN_TWINROBA_LAUGH };
                    audio_play_actor_sfx2(play, laugh);
                    self.change(play, a, ANIMMODE_LOOP, 0.0);
                }
                Some(a) => {
                    // gKotakeKoumeFlyAnim, the only other one it's set to.
                    self.action = Action::ChooseAction2;
                    self.change(play, a, ANIMMODE_LOOP, -5.0);
                }
                None => self.skel.cur_frame = 0.0,
            }
        }
        self.actor.set_focus(0.0);
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.eye_index = if self.blink_timer >= 3 { 0 } else { self.blink_timer };
    }

    /// `EnTr_Destroy`: nothing.
    fn destroy(&mut self, _play: &mut PlayState) {}

    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// `EnTr_Draw`'s writes: the shadow with her cue only; the ball held in her right hand (the C's place in
    /// it, 10 toward the camera), as `EnTr_OverrideLimbDraw`.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.cue(play).is_none() {
            self.actor.shape_shadow_draw = ShadowDraw::None;
            return;
        }
        self.actor.shape_shadow_draw = ShadowDraw::Circle;
        if let Some(child) = self.actor.child {
            let m = actor_draw_matrix(&RenderState::of(&self.actor)) * self.hand_base();
            let mut dest = m.transform_point3(Vec3::new(2300.0, 0.0, -600.0));
            let yaw = play.cam_dir_yaw();
            dest.x -= 10.0 * sin_s(yaw);
            dest.z -= 10.0 * cos_s(yaw);
            if let Some(a) = play.actors.actor_mut(child) {
                a.world_pos = dest;
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.eye_index as u32];
        rs
    }

    /// `EnTr_Draw`: with a cue, `Gfx_SetupDL_37Opa`, the eyes on segment 8, the skeleton.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), [eye]) = (&rs.joints, rs.switches.as_slice()) else { return };
        if self.cue(play).is_none() {
            return;
        }
        let bones = self.skeleton.pose(joints);
        let eye = (*eye as usize).min(2);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(self.sister(), eye))), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }
}
