//! `En_Ru2` (`ovl_En_Ru2/z_en_ru2.c`): Ruto as an adult, by params.
//!
//! - **0 (any but 2 to 4), the Chamber of Sages' Water Medallion** (`EnRu2_InitChamberOfSages`): 100
//!   of her own heights below the floor until `chamberCutsceneNum` is `CHAMBER_CS_WATER` outside a
//!   cutscene layer: `gWaterMedallionCs` starts (`cutsceneTrigger` 2), the medallion given
//!   (`Item_Give`) and Link turned to her. Channel 3's cue 2: the Sages' warp under her
//!   (`Door_Warp1` `WARP_SAGES`) and she rises through it (a 120th of the way a frame); cue 3: her
//!   arms raised; channel 6's cue 2: the medallion over Link (`Demo_Effect` 0xA), given again.
//! - **2, the sages' magic** (the Water Trial, sealing Ganon): hidden but for channel 3's cue 4,
//!   fading in over 10 frames (`NA_SE_SY_WHITE_OUT_T`), out again when the cue is over, her ball of
//!   light left (`Demo_6K` 8). The debug build starts her over as the script ends (`func_80AF26D0`).
//! - **3, the credits**: channel 3's cues 7 (placed and faded in) and 8 (looking down at Nabooru).
//! - **4, the Water Temple** (`EnRu2_InitWaterTempleEncounter`): gone once `switchFlag` is set. Link
//!   no further than 202 to her -x: the one-point cutscene 3130; 40 frames on the fanfare
//!   (`NA_BGM_APPEAR`), 51 on her words (0x403E); its third box puts Link at (820, 0, 180) and moves
//!   the camera on; read, 100 frames of the same timer on, she swims 300 up over 150 frames, the
//!   flag set, and is gone 40 later.
//!
//! The whole overlay is ported. The draws are bakes, one per eye texture and pass (ADR 0012).
//!
//! Params: `type` (0x00FF: 2 the sages' magic, 3 the credits, 4 the Water Temple's meeting, any other
//! the Chamber of Sages), `switchFlag` (0xFF00: type 4's). `shape.rot.x`: a rotation (Ganon's
//! Castle's sage, type 2, is placed tilted).
//! Flags: type 4 reads `switchFlag` at init (set: gone) and sets it as she swims away. The Chamber of
//! Sages' type reads `gSaveContext.chamberCutsceneNum` (CHAMBER_CS_WATER outside a cutscene layer:
//! the Water Medallion's cutscene).

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::message::{TEXT_STATE_CLOSING, TEXT_STATE_DONE_FADING};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::demo_sa::NA_SE_SY_WHITE_OUT_T;
use crate::en_du::NA_BGM_APPEAR;

/// `ACTOR_EN_RU2` (`actor_table.h`: 0x00D2).
pub const ACTOR_EN_RU2: i16 = 0x00D2;
pub const OBJECT: &str = "object_ru2";

/// `En_Ru2_Profile`: `ACTORCAT_NPC`, `ACTOR_FLAG_UPDATE_CULLING_DISABLED`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_RU2, name: "En_Ru2", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `ENRU2_GET_TYPE`.
pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[
        (0, "the Chamber of Sages: the Water Medallion (EnRu2_InitChamberOfSages)"),
        (1, "the Chamber of Sages, as 0 (the switch's default)"),
        (2, "the sages' magic: the Water Trial, sealing Ganon (EnRu2_InitWaterTrial)"),
        (3, "the credits (EnRu2_InitCredits)"),
        (4, "the Water Temple's meeting (EnRu2_InitWaterTempleEncounter)"),
    ]),
    "which scene she is in (any but 2 to 4: the Chamber of Sages)",
);
/// `ENRU2_GET_SWITCH_FLAG`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "the Water Temple's: set once they've met; set at init, she's gone");
/// `shape.rot.x`: Ganon's Castle's sage (type 2) is placed tilted, drawn so.
pub const TILT: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "her tilt, drawn as placed");

/// En_Ru2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, TILT],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("type 4: they've met; set at init, she's gone"),
        FlagUse::new(Flag::Other("gSaveContext.chamberCutsceneNum"))
            .reads()
            .note("types 0 and 1: CHAMBER_CS_WATER (not in a cutscene layer) plays the Water Medallion's cutscene"),
    ],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(0x403E).cond("type 4").note("her words in the Water Temple; the third box moves Link and the camera")],
};

/// `EnRu2Action`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    SetupWaterMedallionCs,
    AwaitBlueWarp,
    RiseThroughBlueWarp,
    SageOfWaterDialog,
    RaiseArms,
    AwaitSpawnWaterMedallion,
    FinishWaterMedallionCs,
    WaterTrialInvisible,
    WaterTrialFade,
    AwaitSpawnLightBall,
    CreditsInvisible,
    CreditsFadeIn,
    CreditsVisible,
    CreditsTurnHeadDownLeft,
    WaterTempleEncounterRangeCheck,
    /// Unused: nothing sets it.
    WaterTempleEncounterUnconditional,
    WaterTempleEncounterBeginning,
    WaterTempleEncounterDialog,
    WaterTempleEncounterEnd,
    WaterTempleSwimmingUp,
}

/// `EnRu2DrawConfig`.
pub const ENRU2_DRAW_NOTHING: u32 = 0;
pub const ENRU2_DRAW_OPA: u32 = 1;
pub const ENRU2_DRAW_XLU: u32 = 2;

/// `sEyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gAdultRutoEyeOpenTex", "gAdultRutoEyeHalfTex", "gAdultRutoEyeClosedTex"];

const ANIM_CROSSING_ARMS: &str = "gAdultRutoCrossingArmsAnim";
const ANIM_IDLE: &str = "gAdultRutoIdleAnim";
const ANIM_RAISING_ARMS_UP: &str = "gAdultRutoRaisingArmsUpAnim";
const ANIM_HEAD_TURN_DOWN_LEFT: &str = "gAdultRutoHeadTurnDownLeftAnim";
const ANIM_IDLE_HANDS_ON_HIPS: &str = "gAdultRutoIdleHandsOnHipsAnim";
const ANIM_LOOKING_DOWN_LEFT: &str = "gAdultRutoLookingDownLeftAnim";
const ANIM_SWIMMING_UP: &str = "gAdultRutoSwimmingUpAnim";

/// `kREG(5) + 10`, `kREG(17) + 10` (the debug registers start zeroed): the fades' frames.
const FADE: f32 = 10.0;
/// `kREG(2) + 0x96`, `kREG(3) + 0x28`: the swim's frames, and those after it.
const SWIM_FRAMES: u16 = 0x96;
const SWIM_END_FRAMES: u16 = 0x28;

/// `sCylinderInit` (`ColliderCylinderInitType1`).
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x80, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 30, height: 100, y_shift: 0, pos: [0, 0, 0] },
};
const COL_BODY: u8 = 0;

/// The overlay's static `D_80AF4118`: a cutscene was running (`func_80AF26D0`).
#[derive(Debug, Default)]
struct Statics {
    cs_was_running: bool,
}

/// The segments `EnRu2_DrawOpa` / `_DrawXlu` bind: the eyes (8 and 9), the setup list on 0xC
/// (`ACTOR_SETUP_OPA_DL`, empty, or `gActorSetupXluDL`), the env alpha (0xE, run before the
/// skeleton).
const SEG_EYES: u8 = 0x08;
const SEG_EYES_2: u8 = 0x09;
const SEG_SETUP: u8 = 0x0C;
const SEG_ALPHA: u8 = 0x0E;

pub fn bake_name(eye: i16, xlu: bool) -> String {
    format!("En_Ru2/{}_eye{eye}", if xlu { "xlu" } else { "opa" })
}

/// Its bakes: each eye texture in both passes.
pub fn bakes() -> Vec<MeshBake> {
    [false, true]
        .iter()
        .flat_map(|&xlu| (0..EYE_TEXTURES.len() as i16).map(move |eye| (eye, xlu)))
        .map(|(eye, xlu)| {
            let tex = BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye as usize].into() };
            MeshBake {
                name: bake_name(eye, xlu),
                object: OBJECT.into(),
                segments: vec![
                    (SEG_EYES, tex.clone()),
                    (SEG_EYES_2, tex),
                    (SEG_SETUP, BakeSegment::Commands(if xlu { crate::demo_sa::actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                ],
                prelude: vec![SEG_ALPHA],
                body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gAdultRutoSkel".into(), limbs: Vec::new() },
            }
        })
        .collect()
}

pub struct EnRu2 {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Option<Arc<eng_anim::skeleton::Skeleton>>,
    pub eye_index: i16,
    pub blink_timer: i16,
    pub action: Action,
    pub draw_config: u32,
    pub fade_timer: f32,
    pub alpha: i32,
    pub is_light_ball: bool,
    pub cue_id: i32,
    pub swimming_up_frame: u16,
    /// Counts the boxes of her words read through.
    pub textbox_count: u8,
    pub last_dialog_state: u8,
    pub encounter_timer: f32,
    pub collider: ColliderCylinder,
}

impl EnRu2 {
    /// `EnRu2_Init`: `ActorShape_Init(0, ActorShadow_DrawCircle, 30)`, `gAdultRutoSkel`, then the
    /// type's init.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnRu2 {
            actor,
            skel: SkelAnimeStd::init_flex(0, None),
            skeleton: None,
            eye_index: 0,
            blink_timer: 0,
            action: Action::SetupWaterMedallionCs,
            draw_config: ENRU2_DRAW_NOTHING,
            fade_timer: 0.0,
            alpha: 0,
            is_light_ball: false,
            cue_id: 0,
            swimming_up_frame: 0,
            textbox_count: 0,
            last_dialog_state: TEXT_STATE_DONE_FADING,
            encounter_timer: 0.0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
        };
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
        match play.assets.as_ref().map(|a| a.skeleton(OBJECT, "gAdultRutoSkel")) {
            Some(Ok(s)) => {
                this.skel = SkelAnimeStd::init_flex(s.limbs.len(), None);
                this.skeleton = Some(s);
            }
            Some(Err(e)) => log::error!("En_Ru2: {e:#}"),
            None => {}
        }
        match TYPE.get(this.actor.params) {
            2 => this.init_water_trial(play),
            3 => this.init_credits(play),
            4 => this.init_water_temple_encounter(play),
            _ => this.init_chamber_of_sages(play),
        }
        Box::new(this)
    }

    /// `EnRu2_GetSwitchFlag`.
    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.get(self.actor.params) as i32
    }

    /// `EnRu2_UpdateCollider`.
    fn update_collider(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.collider);
    }

    /// `EnRu2_UpdateEyes`: a blink every 60 to 119 frames.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.eye_index = self.blink_timer;
        if self.eye_index >= 3 {
            self.eye_index = 0;
        }
    }

    /// `func_80AF26AC`.
    fn func_80af26ac(&mut self) {
        self.action = Action::WaterTrialInvisible;
        self.draw_config = ENRU2_DRAW_NOTHING;
        self.alpha = 0;
        self.is_light_ball = false;
        self.actor.shape_shadow_alpha = 0;
        self.fade_timer = 0.0;
    }

    /// `func_80AF26D0` (`DEBUG_FEATURES`): the script over, the sage starts again.
    fn func_80af26d0(&mut self, play: &mut PlayState) {
        let running = play.cs_ctx.state != CS_STATE_IDLE;
        let was = std::mem::replace(&mut play.overlay_static::<Statics>(ACTOR_EN_RU2).cs_was_running, running);
        // schema: the C tests params whole (== 2), its switchFlag 0 too
        if was && !running && self.actor.params == 2 {
            self.func_80af26ac();
        }
    }

    /// `EnRu2_UpdateBgCheckInfo`.
    fn update_bg_check_info(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_2);
    }

    /// `EnRu2_GetCue`.
    fn get_cue(play: &PlayState, channel: usize) -> Option<CsCmdActorCue> {
        if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions.get(channel).copied().flatten() } else { None }
    }

    /// `EnRu2_CheckCueMatchingId`.
    fn check_cue_matching_id(play: &PlayState, cue_id: u16, channel: usize) -> bool {
        Self::get_cue(play, channel).is_some_and(|c| c.action == cue_id)
    }

    /// `EnRu2_CheckCueNotMatchingId`.
    fn check_cue_not_matching_id(play: &PlayState, cue_id: u16, channel: usize) -> bool {
        Self::get_cue(play, channel).is_some_and(|c| c.action != cue_id)
    }

    /// `EnRu2_InitPositionFromCue`.
    fn init_position_from_cue(&mut self, play: &PlayState, channel: usize) {
        if let Some(cue) = Self::get_cue(play, channel) {
            self.actor.world_pos = cue.start_pos.as_vec3();
            self.actor.shape_rot.y = cue.rot[1];
            self.actor.world_rot.y = cue.rot[1];
        }
    }

    /// `EnRu2_AnimationChange`: from the start at speed 1 (its reversed direction is never asked for).
    fn animation_change(&mut self, play: &PlayState, name: &str, mode: u8, morph_frames: f32) {
        match play.assets.as_ref().map(|a| a.animation(OBJECT, name)) {
            Some(Ok(a)) => {
                let a: Anim = a;
                let last = a.last_frame();
                self.skel.change(a, 1.0, 0.0, last, mode, morph_frames);
            }
            Some(Err(e)) => log::error!("En_Ru2: {e:#}"),
            None => {}
        }
    }

    /// A child of hers: `Actor_SpawnAsChild(.., id, pos, 0, 0, 0, params)`.
    fn spawn_child(&mut self, play: &mut PlayState, id: i16, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, id, pos, [0; 3], params) {
            log::debug!("En_Ru2's child {id:#x} ({params}): {e:?}");
        }
    }

    /// `EnRu2_InitChamberOfSages`: far under the floor (`shape.yOffset` -10000).
    fn init_chamber_of_sages(&mut self, play: &PlayState) {
        self.animation_change(play, ANIM_IDLE, ANIMMODE_LOOP, 0.0);
        self.actor.shape_y_offset = -10000.0;
    }

    /// `EnRu2_CheckWaterMedallionCutscene`.
    fn check_water_medallion_cutscene(&mut self, play: &mut PlayState) {
        if play.save.chamber_cutscene_num != oot_game::save::CHAMBER_CS_WATER || play.is_cutscene_layer() {
            return;
        }
        self.action = Action::AwaitBlueWarp;
        play.cs_ctx.segment = play.cutscene_script("gWaterMedallionCs");
        play.save.cutscene_trigger = 2;
        oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_WATER);
        let yaw = self.actor.world_rot.y.wrapping_add(i16::MIN);
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.shape_rot.y = yaw;
            p.world_rot.y = yaw;
        }
    }

    /// `EnRu2_CheckIfBlueWarpShouldSpawn` (`EnRu2_SpawnBlueWarp`): channel 3's cue 2.
    fn check_if_blue_warp_should_spawn(&mut self, play: &mut PlayState) {
        if Self::check_cue_matching_id(play, 2, 3) {
            self.action = Action::RiseThroughBlueWarp;
            self.draw_config = ENRU2_DRAW_OPA;
            let pos = self.actor.world_pos;
            self.spawn_child(play, crate::boss_goma::ACTOR_DOOR_WARP1, pos, crate::door_warp1::WARP_SAGES);
        }
    }

    /// `EnRu2_EndRise`.
    fn end_rise(&mut self) {
        if self.actor.shape_y_offset >= 0.0 {
            self.action = Action::SageOfWaterDialog;
            self.actor.shape_y_offset = 0.0;
        }
    }

    /// `EnRu2_CheckStartRaisingArms`: channel 3's cue 3.
    fn check_start_raising_arms(&mut self, play: &PlayState) {
        if Self::check_cue_matching_id(play, 3, 3) {
            self.animation_change(play, ANIM_RAISING_ARMS_UP, ANIMMODE_ONCE, 0.0);
            self.action = Action::RaiseArms;
        }
    }

    /// `EnRu2_CheckIfWaterMedallionShouldSpawn`: channel 6's cue 2, the medallion 50 above Link
    /// (`EnRu2_SpawnWaterMedallion`).
    fn check_if_water_medallion_should_spawn(&mut self, play: &mut PlayState) {
        if Self::check_cue_matching_id(play, 2, 6) {
            self.action = Action::FinishWaterMedallionCs;
            let pos = crate::bg_mori::player_pos(play);
            self.spawn_child(play, crate::demo_effect::ACTOR_DEMO_EFFECT, pos + Vec3::new(0.0, 50.0, 0.0), crate::demo_effect::DEMO_EFFECT_MEDAL_WATER as i16);
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_WATER);
        }
    }

    /// `EnRu2_InitWaterTrial`.
    fn init_water_trial(&mut self, play: &PlayState) {
        self.animation_change(play, ANIM_CROSSING_ARMS, ANIMMODE_ONCE, 0.0);
        self.action = Action::WaterTrialInvisible;
        self.actor.shape_shadow_alpha = 0;
    }

    /// `EnRu2_CheckFadeIn`: channel 3's cue 4.
    fn check_fade_in(&mut self, play: &mut PlayState) {
        if Self::check_cue_matching_id(play, 4, 3) {
            self.action = Action::WaterTrialFade;
            self.draw_config = ENRU2_DRAW_XLU;
            self.alpha = 0;
            self.actor.shape_shadow_alpha = 0;
            self.fade_timer = 0.0;
            // EnRu2_PlayWhiteOutSound.
            play.audio.play_sfx_centered2(NA_SE_SY_WHITE_OUT_T);
        }
    }

    /// `EnRu2_Fade`: in while the cue lasts, out after.
    fn fade(&mut self, play: &PlayState) {
        if Self::check_cue_matching_id(play, 4, 3) {
            self.fade_timer += 1.0;
            if self.fade_timer >= FADE {
                self.action = Action::AwaitSpawnLightBall;
                self.draw_config = ENRU2_DRAW_OPA;
                self.fade_timer = FADE;
                self.alpha = 255;
                self.actor.shape_shadow_alpha = 255;
                return;
            }
        } else {
            self.fade_timer -= 1.0;
            if self.fade_timer <= 0.0 {
                self.action = Action::WaterTrialInvisible;
                self.draw_config = ENRU2_DRAW_NOTHING;
                self.fade_timer = 0.0;
                self.alpha = 0;
                self.actor.shape_shadow_alpha = 0;
                return;
            }
        }
        self.alpha = ((self.fade_timer / FADE) * 255.0) as i32;
        self.actor.shape_shadow_alpha = self.alpha as u8;
    }

    /// `EnRu2_CheckFadeOut`: another cue: out, her ball of light left once (`EnRu2_SpawnLightBall`).
    fn check_fade_out(&mut self, play: &mut PlayState) {
        if Self::check_cue_not_matching_id(play, 4, 3) {
            self.action = Action::WaterTrialFade;
            self.draw_config = ENRU2_DRAW_XLU;
            self.fade_timer = FADE;
            self.alpha = 255;
            if !self.is_light_ball {
                // kREG(19) + 24.
                let pos = self.actor.world_pos + Vec3::new(0.0, 24.0, 0.0);
                self.spawn_child(play, crate::demo_6k::ACTOR_DEMO_6K, pos, 8);
                self.is_light_ball = true;
            }
            self.actor.shape_shadow_alpha = 255;
        }
    }

    /// `EnRu2_InitCredits`.
    fn init_credits(&mut self, play: &PlayState) {
        self.animation_change(play, ANIM_IDLE_HANDS_ON_HIPS, ANIMMODE_LOOP, 0.0);
        self.action = Action::CreditsInvisible;
        self.draw_config = ENRU2_DRAW_NOTHING;
        self.actor.shape_shadow_alpha = 0;
    }

    /// `EnRu2_FadeInCredits`.
    fn fade_in_credits(&mut self) {
        self.fade_timer += 1.0;
        self.alpha = if FADE <= self.fade_timer { 255 } else { ((self.fade_timer / FADE) * 255.0) as i32 };
        self.actor.shape_shadow_alpha = self.alpha as u8;
    }

    /// `EnRu2_CheckVisibleInCredits`.
    fn check_visible_in_credits(&mut self) {
        if self.fade_timer >= FADE {
            self.action = Action::CreditsVisible;
            self.draw_config = ENRU2_DRAW_OPA;
        }
    }

    /// `EnRu2_NextCreditsAction`: a new cue on channel 3: 7 placed and faded in
    /// (`EnRu2_InitCreditsPosition`), 8 looking down at Nabooru
    /// (`EnRu2_SetupTurnHeadDownLeftAnimation`).
    fn next_credits_action(&mut self, play: &PlayState) {
        let Some(cue) = Self::get_cue(play, 3) else { return };
        let next = cue.action as i32;
        if next != self.cue_id {
            match next {
                7 => {
                    self.init_position_from_cue(play, 3);
                    self.action = Action::CreditsFadeIn;
                    self.draw_config = ENRU2_DRAW_XLU;
                }
                8 => {
                    self.animation_change(play, ANIM_HEAD_TURN_DOWN_LEFT, ANIMMODE_ONCE, 0.0);
                    self.action = Action::CreditsTurnHeadDownLeft;
                }
                _ => log::debug!("En_Ru2_inEnding_Check_DemoMode: There is no such action!!!!!!!!"),
            }
            self.cue_id = next;
        }
    }

    /// `EnRu2_InitWaterTempleEncounter`.
    fn init_water_temple_encounter(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag()) {
            self.actor.kill();
        } else {
            self.animation_change(play, ANIM_IDLE, ANIMMODE_LOOP, 0.0);
            self.action = Action::WaterTempleEncounterRangeCheck;
            self.draw_config = ENRU2_DRAW_OPA;
        }
    }

    /// `EnRu2_SwimUpProgress`.
    fn swim_up_progress(&mut self) {
        self.swimming_up_frame = self.swimming_up_frame.wrapping_add(1);
        let t = oot_game::env::lerp_weight_accel_decel(SWIM_FRAMES, 0, self.swimming_up_frame, 8, 0);
        self.actor.world_pos.y = self.actor.home_pos.y + 300.0 * t;
    }

    /// `EnRu2_CheckRangeToStartEncounter` (`EnRu2_IsPlayerInRangeForEncounter`).
    fn check_range_to_start_encounter(&mut self, play: &mut PlayState) {
        let player_x = crate::bg_mori::player_pos(play).x;
        if player_x - self.actor.world_pos.x >= -202.0 && !play.play_in_cs_mode() {
            self.start_encounter(play);
        }
    }

    /// `EnRu2_StartEncounter`.
    fn start_encounter(&mut self, play: &mut PlayState) {
        self.action = Action::WaterTempleEncounterBeginning;
        let me = crate::en_kakasi::cam_actor(play, &self.actor);
        play.onepoint_cutscene_init(3130, -99, me, CAM_ID_MAIN);
    }

    /// `EnRu2_EncounterBeginningHandler`.
    fn encounter_beginning_handler(&mut self, play: &mut PlayState) {
        self.encounter_timer += 1.0;
        // kREG(6) + 40, kREG(4) + 50.
        if self.encounter_timer == 40.0 {
            play.audio.play_fanfare(NA_BGM_APPEAR);
        } else if self.encounter_timer > 50.0 {
            self.actor.text_id = 0x403E;
            play.start_textbox(self.actor.text_id, None);
            self.action = Action::WaterTempleEncounterDialog;
        }
    }

    /// `EnRu2_DialogCameraHandler`: a box faded: counted; the third (of each six) puts Link before
    /// her and moves the camera on. The text over: the camera on again.
    fn dialog_camera_handler(&mut self, play: &mut PlayState) {
        let dialog_state = play.message_state();
        if dialog_state == TEXT_STATE_DONE_FADING && self.last_dialog_state != TEXT_STATE_DONE_FADING {
            self.textbox_count = self.textbox_count.wrapping_add(1);
            if self.textbox_count % 6 == 3 {
                let cam = play.active_cam_id;
                play.camera_set_finished_flag(cam);
                if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                    p.world_pos = Vec3::new(820.0, 0.0, 180.0);
                }
            }
        }
        self.last_dialog_state = dialog_state;
        if dialog_state == TEXT_STATE_CLOSING {
            self.action = Action::WaterTempleEncounterEnd;
            let cam = play.active_cam_id;
            play.camera_set_finished_flag(cam);
        }
    }

    /// `EnRu2_StartSwimmingUp`: past 100 of the meeting's own timer (`kREG(5) + 100`).
    fn start_swimming_up(&mut self, play: &mut PlayState) {
        self.encounter_timer += 1.0;
        if self.encounter_timer > 100.0 {
            self.animation_change(play, ANIM_SWIMMING_UP, ANIMMODE_LOOP, -12.0);
            self.action = Action::WaterTempleSwimmingUp;
            // EnRu2_SetEncounterSwitchFlag.
            play.flags.set_switch(self.switch_flag());
        }
    }

    /// `EnRu2_EndSwimmingUp`.
    fn end_swimming_up(&mut self) {
        if self.swimming_up_frame > SWIM_END_FRAMES + SWIM_FRAMES {
            self.actor.kill();
        }
    }

    /// The calls most of the actions start with: the floor, the animation (whether it's over), the
    /// eyes.
    fn stand(&mut self, play: &mut PlayState) -> bool {
        self.update_bg_check_info(play);
        let done = self.skel.update();
        self.update_eyes(play);
        done
    }
}

impl ActorImpl for EnRu2 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnRu2_Update`: the action (`sActionFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SetupWaterMedallionCs => self.check_water_medallion_cutscene(play),
            Action::AwaitBlueWarp => self.check_if_blue_warp_should_spawn(play),
            Action::RiseThroughBlueWarp => {
                // EnRu2_Rise.
                self.actor.shape_y_offset += 250.0 / 3.0;
                self.skel.update();
                self.update_eyes(play);
                self.end_rise();
            }
            Action::SageOfWaterDialog => {
                self.stand(play);
                self.check_start_raising_arms(play);
            }
            Action::RaiseArms => {
                // EnRu2_HoldArmsUp.
                if self.stand(play) {
                    self.action = Action::AwaitSpawnWaterMedallion;
                }
            }
            Action::AwaitSpawnWaterMedallion => {
                self.stand(play);
                self.check_if_water_medallion_should_spawn(play);
            }
            Action::FinishWaterMedallionCs => {
                self.stand(play);
            }
            Action::WaterTrialInvisible => {
                self.check_fade_in(play);
                self.func_80af26d0(play);
            }
            Action::WaterTrialFade => {
                self.stand(play);
                self.fade(play);
                self.func_80af26d0(play);
            }
            Action::AwaitSpawnLightBall => {
                self.stand(play);
                self.check_fade_out(play);
                self.func_80af26d0(play);
            }
            Action::CreditsInvisible => self.next_credits_action(play),
            Action::CreditsFadeIn => {
                self.stand(play);
                self.fade_in_credits();
                self.check_visible_in_credits();
            }
            Action::CreditsVisible => {
                self.stand(play);
                self.next_credits_action(play);
            }
            Action::CreditsTurnHeadDownLeft => {
                // EnRu2_HoldLookingDownLeftPose.
                if self.stand(play) {
                    self.animation_change(play, ANIM_LOOKING_DOWN_LEFT, ANIMMODE_LOOP, 0.0);
                }
            }
            Action::WaterTempleEncounterRangeCheck => {
                self.check_range_to_start_encounter(play);
                self.actor.set_focus(50.0);
                self.update_collider(play);
            }
            Action::WaterTempleEncounterUnconditional => {
                self.update_bg_check_info(play);
                self.update_collider(play);
                self.skel.update();
                self.update_eyes(play);
                self.actor.set_focus(50.0);
                self.start_encounter(play);
            }
            Action::WaterTempleEncounterBeginning => {
                self.stand(play);
                self.actor.set_focus(50.0);
                self.encounter_beginning_handler(play);
            }
            Action::WaterTempleEncounterDialog => {
                self.stand(play);
                self.actor.set_focus(50.0);
                self.dialog_camera_handler(play);
            }
            Action::WaterTempleEncounterEnd => {
                self.stand(play);
                self.actor.set_focus(50.0);
                self.start_swimming_up(play);
            }
            Action::WaterTempleSwimmingUp => {
                self.swim_up_progress();
                self.stand(play);
                self.actor.set_focus(50.0);
                self.end_swimming_up();
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == COL_BODY).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.draw_config, self.eye_index as u32];
        rs.values = vec![self.alpha as f32];
        rs
    }

    /// `EnRu2_Draw`: by `drawConfig`, nothing, `EnRu2_DrawOpa` (its env alpha 255) or `EnRu2_DrawXlu`
    /// (its alpha), the eyes' texture on both segments.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        let ([draw_config, eye], [alpha]) = (&rs.switches[..], &rs.values[..]) else { return };
        if *draw_config == ENRU2_DRAW_NOTHING {
            return;
        }
        let xlu = *draw_config == ENRU2_DRAW_XLU;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, if xlu { alpha.clamp(0.0, 255.0) as u8 } else { 255 }]);
        let cmd = DrawCmd {
            mesh: MeshKey::named(keys::bake(&bake_name(*eye as i16, xlu))),
            transform: oot_game::play::actor_draw_matrix(rs),
            bones: skeleton.pose(joints),
            params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() },
        };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
