//! `En_Nb` (`ovl_En_Nb/z_en_nb.c`): Nabooru, by params.
//!
//! - **0 (any but 2 to 6), the Chamber of Sages' Spirit Medallion** (`EnNb_SetChamberAnim`): 100 of
//!   her own heights below the floor until `chamberCutsceneNum` is `CHAMBER_CS_SPIRIT` outside a
//!   cutscene layer: `gSpiritMedallionCs` starts (`cutsceneTrigger` 2), the medallion given and Link
//!   turned to her. Channel 1's cue 2: the Sages' warp under her and she rises through it; cue 3: her
//!   arms raised; channel 6's cue 2: the medallion over Link (`Demo_Effect` 0xC), given again.
//! - **2, the sages' magic** (the Spirit Trial, sealing Ganon): hidden but for channel 1's cue 4, fading
//!   in over 10 frames and out again when it's over, her ball of light left (`Demo_6K` 7). The debug
//!   build starts her over as the script ends (`func_80AB1210`).
//! - **3, kidnapped** (the Desert Colossus' `gDesertColossusNabooruCapturedCs`): `EVENTCHKINF_95` set;
//!   in the witches' vortex by channel 1's cues: 1 hidden at its place, 7 pushing at the ground, 8
//!   sucked down along the cue, 9 gone.
//! - **4, the Iron Knuckle she was** (the Spirit Temple boss room's
//!   `gSpiritBossNabooruKnuckleDefeatCs`): channel 1's cues 1 hidden, 10 out of the armour (standing
//!   wide-eyed), 11 falling to her knees, 12 looking right, 13 left, 14 running until the witches'
//!   magic hits her, and `Demo_6K` 0xB is where she was; 9 hidden, gone 61 frames on.
//! - **5, the credits**: channel 1's cues 15 (placed and faded in) and 16 (looking up right).
//! - **6, the Spirit Temple's crawlspace**: there for a child until she's kidnapped
//!   (`EVENTCHKINF_95`), `path` her way out of it. Kneeling at the hole until Link's within 80, she gets
//!   up ("notice") and talks: 0x601D the first time (choices to 0x601E, 0x601F or 0x6020, then 0x6021 or
//!   0x6022, then 0x6025 yes or 0x6027 no, which sets `INFTABLE_16C`: 0x6024 from then on). Yes: she
//!   walks her path in 25 frames, clear of the hole (`EVENTCHKINF_94`), and says 0x6026; back in later
//!   she's there already.
//!
//! Her head and torso follow Link in the crawlspace (`Npc_TrackPoint`, preset 0xC). The whole overlay is
//! ported. The draws are bakes, one per eye texture, pass and head (ADR 0012).
//!
//! Params: `type` (0x00FF: as above), `path` (0xFF00: type 6's).
//! Flags: type 6 reads `EVENTCHKINF_95` (kidnapped: gone; set by type 3), reads and sets
//! `EVENTCHKINF_94` (she's let him by) and `INFTABLE_16C` (he's refused). The Chamber of Sages' type reads
//! `gSaveContext.chamberCutsceneNum`.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use eng_math::smooth_step_to_s;
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_FANTOM_HIT_THUNDER, NA_SE_PL_WALK_GROUND, SfxPos};
use oot_game::collision_check::*;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_CLOSING};
use oot_game::npc::{NpcTrack, offer_talk_default, process_talk_request, track_point};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIM_FLAG_UPDATE_XZ, ANIMMODE_LOOP, ANIMMODE_ONCE, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::bg_mori::{actor_base, player_pos};
use crate::demo_6k::ACTOR_DEMO_6K;
use crate::demo_effect::{ACTOR_DEMO_EFFECT, DEMO_EFFECT_MEDAL_SPIRIT, cue_on};
use crate::demo_sa::NA_SE_SY_WHITE_OUT_T;

/// `ACTOR_EN_NB` (`actor_table.h`: 0x00C3).
pub const ACTOR_EN_NB: i16 = 0x00C3;
pub const OBJECT: &str = "object_nb";
const SKEL: &str = "gNabooruSkel";

/// `En_Nb_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_NB, name: "En_Nb", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `EVENTCHKINF_94`: Nabooru's let Link by; `EVENTCHKINF_95`: she's kidnapped.
pub const EVENTCHKINF_94: u16 = 0x94;
pub const EVENTCHKINF_95: u16 = 0x95;
/// `INFTABLE_16C`: he's turned her down.
pub const INFTABLE_16C: u16 = 0x16C;

/// `EnNb_GetType` (`EnNbType`).
pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[
        (0, "the Chamber of Sages: the Spirit Medallion (EnNb_SetChamberAnim)"),
        (1, "the Chamber of Sages, as 0 (the switch's default)"),
        (2, "NB_TYPE_DEMO02: the sages' magic (the Spirit Trial, sealing Ganon)"),
        (3, "NB_TYPE_KIDNAPPED: in the witches' vortex at the Desert Colossus"),
        (4, "NB_TYPE_KNUCKLE: out of the Iron Knuckle's armour"),
        (5, "NB_TYPE_CREDITS: the credits"),
        (6, "NB_TYPE_CRAWLSPACE: at the Spirit Temple's crawlspace"),
    ]),
    "which scene she is in",
);
/// `EnNb_GetPath`.
pub const PATH: Field = Field::params("path", 8, 8, Kind::PathIndex, "type 6's: her way out of the crawlspace, its first two points").when("type", &[6]);

/// The placement's pitch, which `Actor_Init` keeps in `shape.rot` (the Spirit Trial's is tilted).
pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "her pitch (the Spirit Trial's placement: 0x2000)");

/// En_Nb's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, PATH, ROT_X],
    flags: &[
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_94", EVENTCHKINF_94)).reads().sets().note("type 6: she's let Link by, and stands at the end of her path"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_95", EVENTCHKINF_95)).reads().sets().note("kidnapped: type 3 sets it; type 6 is gone"),
        FlagUse::new(Flag::InfTable("INFTABLE_16C", INFTABLE_16C)).reads().sets().note("type 6: he's said no once: she starts with 0x6024"),
        FlagUse::new(Flag::Other("gSaveContext.chamberCutsceneNum"))
            .reads()
            .note("types 0 and 1: CHAMBER_CS_SPIRIT (not in a cutscene layer) plays the Spirit Medallion's cutscene"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x601D).cond("type 6").note("the first time: three choices, to 0x601E, 0x601F or 0x6020"),
        TextLine::new(0x601E).cond("0x601D's first choice"),
        TextLine::new(0x601F).cond("0x601D's second choice"),
        TextLine::new(0x6020).cond("type 6, 0x601D's third choice").note("two choices, to 0x6021 or 0x6022"),
        TextLine::new(0x6021).cond("0x6020's first choice"),
        TextLine::new(0x6022).cond("0x6020's second choice"),
        TextLine::new(0x6024).cond("type 6, INFTABLE_16C").note("he's refused before: two choices, to 0x6025 (she moves) or 0x6027 (INFTABLE_16C set)"),
        TextLine::new(0x6025).cond("0x6024's first choice").note("she lets him by (EVENTCHKINF_94), then 0x6026"),
        TextLine::new(0x6027).cond("0x6024's second choice").note("INFTABLE_16C"),
        TextLine::new(0x6026).cond("type 6, EVENTCHKINF_94").note("out of the crawlspace (a mask's own text before it)"),
    ],
};

/// `EnNbAction` (the C's order), each named for its function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// `EnNb_SetupChamberCs`.
    ChamberInit,
    /// `EnNb_SetupChamberWarp`.
    ChamberUnderground,
    /// `EnNb_ComeUp`.
    ChamberAppear,
    /// `func_80AB193C`.
    ChamberIdle,
    /// `EnNb_RaiseArm`.
    ChamberRaiseArm,
    /// `func_80AB19BC`.
    ChamberRaiseArmTransition,
    /// `func_80AB19FC`.
    GiveMedallion,
    /// `NB_ACTION_7`: `EnNb_Hide`.
    Hidden,
    /// `NB_SEAL_HIDE`: `EnNb_Fade`.
    Fade,
    /// `NB_ACTION_9`: `EnNb_CreateLightOrb`.
    CreateLightOrb,
    /// `func_80AB23A8`.
    Kidnapped,
    /// `EnNb_MovingInPortal`.
    KidnappedLookAround,
    /// `EnNb_SuckedInByPortal`.
    PortalFallthrough,
    /// `EnNb_CheckConfrontationCsModeWrapper`.
    InConfrontation,
    /// `NB_ACTION_14`: `func_80AB2C18`.
    Standing,
    Kneel,
    LookRight,
    LookLeft,
    Run,
    ConfrontationDestroyed,
    /// `EnNb_CheckCreditsCsMode`.
    CreditsInit,
    CreditsFadeIn,
    /// `func_80AB3428`.
    CreditsSit,
    /// `EnNb_LookUp`.
    CreditsHeadTurn,
    /// `EnNb_WaitForNotice`.
    CrouchCrawlspace,
    /// `EnNb_StandUpAfterNotice`.
    NoticePlayer,
    /// `EnNb_BlockCrawlspace`.
    IdleCrawlspace,
    /// `EnNb_InitCrawlspaceDialogue`.
    InDialog,
    /// `EnNb_FollowPath`.
    InPath,
    /// `func_80AB3DB0`.
    IdleAfterTalk,
    /// `NB_ACTION_30`: `func_80AB3E10`.
    InDialogAfter,
}

/// `EnNbDrawMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawMode {
    Nothing,
    Default,
    /// `EnNb_DrawTransparency`.
    Hide,
    /// `func_80AB2E70`: wide-eyed.
    Kneel,
    /// `func_80AB2FE4`: her mouth open.
    LookDirection,
}

/// `sEyeTextures`, and `gNabooruEyeWideTex`.
const EYE_TEXTURES: [&str; 4] = ["gNabooruEyeOpenTex", "gNabooruEyeHalfTex", "gNabooruEyeClosedTex", "gNabooruEyeWideTex"];
const EYE_WIDE: i16 = 3;
/// `NABOORU_LIMB_TORSO`, `NABOORU_LIMB_HEAD`.
const LIMB_TORSO: usize = 8;
const LIMB_HEAD: usize = 15;

/// `kREG(5) + 10`, `kREG(17) + 10` (the debug registers start zeroed): the fades' frames.
const FADE: f32 = 10.0;
/// `kREG(17) + 25`: the frames her walk takes.
const WALK_FRAMES: u16 = 25;
/// `kREG(21) + 22`: a ball of light's height.
const BALL_Y: f32 = 22.0;

/// `voicebank_table.h`, `environmentbank_table.h`.
const NA_SE_VO_NB_AGONY: u16 = 0x685A;
const NA_SE_VO_NB_CRY_0: u16 = 0x685B;
const NA_SE_VO_NB_NOTICE: u16 = 0x685C;
const NA_SE_EV_HUMAN_BOUND: u16 = 0x2896;
/// `SURFACE_SFX_OFFSET_STONE`.
const SURFACE_SFX_OFFSET_STONE: u16 = 2;

/// `sCylinderInit` (`ColliderCylinderInitType1`).
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 80, y_shift: 0, pos: [0, 0, 0] },
};

/// The overlay's static `D_80AB4318`: a cutscene was running (`func_80AB1210`).
#[derive(Debug, Default)]
struct Statics {
    cs_was_running: bool,
}

/// The eyes (8 and 9), the setup list on 0xC (`ACTOR_SETUP_OPA_DL`, empty, or `gActorSetupXluDL`), the
/// env alpha (0xE, run before the skeleton).
const SEG_EYES: u8 = 0x08;
const SEG_EYES_2: u8 = 0x09;
const SEG_SETUP: u8 = 0x0C;
const SEG_ALPHA: u8 = 0x0E;

/// A bake's name: her pass or head, and her eyes.
pub fn bake_name(mode: DrawMode, eye: i16) -> String {
    match mode {
        DrawMode::Hide => format!("En_Nb/xlu_eye{eye}"),
        DrawMode::Kneel => format!("En_Nb/opa_eye{EYE_WIDE}"),
        DrawMode::LookDirection => format!("En_Nb/mouth_eye{eye}"),
        _ => format!("En_Nb/opa_eye{eye}"),
    }
}

/// Its bakes: each eye texture in both passes and with her mouth open, and her wide eyes.
pub fn bakes() -> Vec<MeshBake> {
    [DrawMode::Default, DrawMode::Hide, DrawMode::LookDirection]
        .into_iter()
        .flat_map(|mode| (0..3).map(move |eye| (mode, eye)))
        .chain([(DrawMode::Kneel, EYE_WIDE)])
        .map(|(mode, eye)| {
            let tex = BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye as usize].into() };
            // func_80AB2FC0.
            let limbs = if mode == DrawMode::LookDirection { vec![LimbOverride { limb: (LIMB_HEAD - 1) as u8, file: OBJECT.into(), symbol: "gNabooruHeadMouthOpenDL".into() }] } else { Vec::new() };
            MeshBake {
                name: bake_name(mode, eye),
                object: OBJECT.into(),
                segments: vec![
                    (SEG_EYES, tex.clone()),
                    (SEG_EYES_2, tex),
                    (SEG_SETUP, BakeSegment::Commands(if mode == DrawMode::Hide { crate::demo_sa::actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                ],
                prelude: vec![SEG_ALPHA],
                body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs },
            }
        })
        .collect()
}

pub struct EnNb {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub eye_idx: i16,
    pub blink_timer: i16,
    pub action: Action,
    pub draw_mode: DrawMode,
    pub alpha_timer: f32,
    pub alpha: i32,
    /// `flag`: her ball of light's left.
    pub flag: bool,
    pub cue_id: i32,
    pub timer: f32,
    pub collider: ColliderCylinder,
    pub head_turn_flag: bool,
    pub initial_pos: Vec3,
    pub final_pos: Vec3,
    pub path_yaw: i16,
    pub movement_timer: u16,
    pub interact_info: NpcTrack,
    /// `AnimTaskQueue_AddActorMovement`, till the queue's run.
    movement_queued: bool,
}

/// Her cue, on channel 1 (`EnNb_GetCue`).
fn cue(play: &PlayState) -> Option<CsCmdActorCue> {
    cue_on(play, 1)
}

/// `Sfx_PlaySfxAtPos(&this->actor.projectedPos, id)`.
fn play_sfx(play: &mut PlayState, id: u16) {
    let pos = play.cur_actor.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
    play.audio.play_sfx_at_pos(pos, id);
}

impl EnNb {
    /// `EnNb_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Nb: {e:#}")).ok());
        let limbs = skeleton.as_ref().map_or(0, |s| s.limbs.len());
        let mut this = Box::new(EnNb {
            actor,
            skel: SkelAnimeStd::init_flex(limbs, None),
            skeleton,
            eye_idx: 0,
            blink_timer: 0,
            action: Action::ChamberInit,
            draw_mode: DrawMode::Nothing,
            alpha_timer: 0.0,
            alpha: 0,
            flag: false,
            cue_id: 0,
            timer: 0.0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            head_turn_flag: false,
            initial_pos: Vec3::ZERO,
            final_pos: Vec3::ZERO,
            path_yaw: 0,
            movement_timer: 0,
            interact_info: NpcTrack::default(),
            movement_queued: false,
        });
        match TYPE.get(this.actor.params) {
            2 => {
                // EnNb_SetupLightArrowOrSealingCs.
                this.change(play, "gNabooruPuttingHandsTogetherCastingMagicAnim", ANIMMODE_ONCE, 0.0);
                this.action = Action::Hidden;
                this.actor.shape_shadow_alpha = 0;
            }
            3 => {
                // EnNb_InitKidnap.
                this.change(play, "gNabooruTrappedInVortexPushingGroundAnim", ANIMMODE_LOOP, 0.0);
                this.action = Action::Kidnapped;
                this.actor.shape_shadow_alpha = 0;
                play.save.set_event_chk_inf(EVENTCHKINF_95);
            }
            4 => {
                // EnNb_SetupConfrontation.
                this.change(play, "gNabooruCollapseFromStandingToKneelingTransitionAnim", ANIMMODE_LOOP, 0.0);
                this.action = Action::InConfrontation;
                this.actor.shape_shadow_alpha = 0;
            }
            5 => {
                // EnNb_SetupCreditsSpawn.
                this.change(play, "gNabooruSittingCrossLeggedAnim", ANIMMODE_LOOP, 0.0);
                this.action = Action::CreditsInit;
                this.draw_mode = DrawMode::Nothing;
                this.actor.shape_shadow_alpha = 0;
            }
            6 => this.crawlspace_spawn_check(play),
            _ => {
                // EnNb_SetChamberAnim.
                this.change(play, "gNabooruStandingHandsOnHipsChamberOfSagesAnim", ANIMMODE_LOOP, 0.0);
                this.actor.shape_y_offset = -10000.0;
            }
        }
        this
    }

    /// `EnNb_SetCurrentAnim` forwards (its reversed direction is never asked for), and the overlay's
    /// `Animation_Change`s, all from the start at speed 1.
    fn change(&mut self, play: &PlayState, name: &str, mode: u8, morph_frames: f32) {
        match play.assets.as_ref().map(|a| a.animation(OBJECT, name)) {
            Some(Ok(a)) => {
                let last = a.last_frame();
                self.skel.change(a, 1.0, 0.0, last, mode, morph_frames);
            }
            Some(Err(e)) => log::error!("En_Nb: {e:#}"),
            None => {}
        }
    }

    /// `EnNb_UpdatePath`.
    fn update_path(&mut self, play: &PlayState) {
        let Some(path) = play.setup_path_list().get(PATH.get(self.actor.params) as usize) else {
            log::debug!("En_Nb_Get_path_info No rail data!!!!!!!!!!!!!!!!!!!!");
            return;
        };
        let p = |i: usize| path.points.get(i).map_or(Vec3::ZERO, |p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32));
        self.initial_pos = p(0);
        self.final_pos = p(1);
        let d = self.final_pos - self.initial_pos;
        self.path_yaw = rad_to_binang_trunc(d.x.atan2(d.z));
    }

    /// `EnNb_UpdateCollider`.
    fn update_collider(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `func_80AB0FBC` (`NPC_TRACKING_HEAD_AND_TORSO`, 2) and `func_80AB1040` (`NPC_TRACKING_FULL_BODY`,
    /// 4): she looks at Link.
    fn track_player(&mut self, play: &mut PlayState, mode: i16) {
        self.interact_info.target = player_pos(play);
        // kREG(16) + 9.
        self.interact_info.eye_height = 9.0;
        track_point(play, &mut self.actor, &mut self.interact_info, 0xC, mode);
    }

    /// `func_80AB10C4`: she looks ahead again.
    fn look_ahead(&mut self) {
        let t = &mut self.interact_info;
        for i in 0..2 {
            smooth_step_to_s(&mut t.head[i], 0, 20, 6200, 100);
            smooth_step_to_s(&mut t.torso[i], 0, 20, 6200, 100);
        }
    }

    /// `EnNb_UpdateEyes`: a blink every 60 to 119 frames.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.eye_idx = if self.blink_timer >= 3 { 0 } else { self.blink_timer };
    }

    /// `func_80AB11EC`.
    fn func_80ab11ec(&mut self) {
        self.action = Action::Hidden;
        self.draw_mode = DrawMode::Nothing;
        self.alpha = 0;
        self.flag = false;
        self.actor.shape_shadow_alpha = 0;
        self.alpha_timer = 0.0;
    }

    /// `func_80AB1210` (`DEBUG_FEATURES`): the script over, the sage starts again.
    fn func_80ab1210(&mut self, play: &mut PlayState) {
        let running = play.cs_ctx.state != CS_STATE_IDLE;
        let was = std::mem::replace(&mut play.overlay_static::<Statics>(ACTOR_EN_NB).cs_was_running, running);
        // schema: the C tests params whole (== 2), its path 0 too
        if was && !running && self.actor.params == 2 {
            self.func_80ab11ec();
        }
    }

    /// `func_80AB1284`: the floor.
    fn check_floor(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_2);
    }

    /// The floor, her animation and her eyes, as most do: whether the animation's over.
    fn stand(&mut self, play: &mut PlayState) -> bool {
        self.check_floor(play);
        let finished = self.skel.update();
        self.update_eyes(play);
        finished
    }

    /// `EnNb_SetStartPosRotFromCue1`, `_Cue2`.
    fn set_start_pos_rot_from_cue(&mut self, play: &PlayState) {
        if let Some(cue) = cue(play) {
            self.actor.world_pos = cue.start_pos.as_vec3();
            self.actor.shape_rot.y = cue.rot[1];
            self.actor.world_rot.y = cue.rot[1];
        }
    }

    /// `Actor_SpawnAsChild(.., id, pos, 0, 0, 0, params)`.
    fn spawn_child(&mut self, play: &mut PlayState, id: i16, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, id, pos, [0; 3], params) {
            log::debug!("En_Nb's child {id:#x} ({params}): {e:?}");
        }
    }

    // The Chamber of Sages (z_en_nb_inKenjyanoma.c).

    /// `EnNb_SetupChamberCsImpl`.
    fn setup_chamber_cs(&mut self, play: &mut PlayState) {
        if play.save.chamber_cutscene_num != oot_game::save::CHAMBER_CS_SPIRIT || play.is_cutscene_layer() {
            return;
        }
        self.action = Action::ChamberUnderground;
        play.cs_ctx.segment = play.cutscene_script("gSpiritMedallionCs");
        play.save.cutscene_trigger = 2;
        oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_SPIRIT);
        let yaw = self.actor.world_rot.y.wrapping_add(i16::MIN);
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.shape_rot.y = yaw;
            p.world_rot.y = yaw;
        }
    }

    /// `EnNb_SetupChamberWarpImpl` (`EnNb_SpawnBlueWarp`).
    fn setup_chamber_warp(&mut self, play: &mut PlayState) {
        if cue(play).is_some_and(|c| c.action == 2) {
            self.action = Action::ChamberAppear;
            self.draw_mode = DrawMode::Default;
            let pos = self.actor.world_pos;
            self.spawn_child(play, crate::boss_goma::ACTOR_DOOR_WARP1, pos, crate::door_warp1::WARP_SAGES);
        }
    }

    /// `EnNb_SetupMedallion` (`EnNb_GiveMedallion`): channel 6's cue 2.
    fn setup_medallion(&mut self, play: &mut PlayState) {
        if cue_on(play, 6).is_some_and(|c| c.action == 2) {
            self.action = Action::GiveMedallion;
            let pos = player_pos(play) + Vec3::new(0.0, 50.0, 0.0);
            self.spawn_child(play, ACTOR_DEMO_EFFECT, pos, DEMO_EFFECT_MEDAL_SPIRIT as i16);
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_SPIRIT);
        }
    }

    // The sages' magic (z_en_nb_inKenjyanomaDemo02.c).

    /// `EnNb_SetupHide`: cue 4.
    fn setup_hide(&mut self, play: &mut PlayState) {
        if cue(play).is_some_and(|c| c.action == 4) {
            self.action = Action::Fade;
            self.draw_mode = DrawMode::Hide;
            self.alpha = 0;
            self.actor.shape_shadow_alpha = 0;
            self.alpha_timer = 0.0;
            // EnNb_PlaySealingSfx.
            play.audio.play_sfx_centered2(NA_SE_SY_WHITE_OUT_T);
        }
    }

    /// `EnNb_CheckToFade`: in while the cue lasts, out after.
    fn check_to_fade(&mut self, play: &PlayState) {
        if cue(play).is_some_and(|c| c.action == 4) {
            self.alpha_timer += 1.0;
            if self.alpha_timer >= FADE {
                self.action = Action::CreateLightOrb;
                self.draw_mode = DrawMode::Default;
                self.alpha_timer = FADE;
                self.alpha = 255;
                self.actor.shape_shadow_alpha = 255;
                return;
            }
        } else {
            self.alpha_timer -= 1.0;
            if self.alpha_timer <= 0.0 {
                self.action = Action::Hidden;
                self.draw_mode = DrawMode::Nothing;
                self.alpha_timer = 0.0;
                self.alpha = 0;
                self.actor.shape_shadow_alpha = 0;
                return;
            }
        }
        self.alpha = ((self.alpha_timer / FADE) * 255.0) as i32;
        self.actor.shape_shadow_alpha = self.alpha as u8;
    }

    /// `EnNb_SetupLightOrb`: another cue: out, her ball of light left once (`EnNb_InitializeDemo6K`).
    fn setup_light_orb(&mut self, play: &mut PlayState) {
        if cue(play).is_some_and(|c| c.action != 4) {
            self.action = Action::Fade;
            self.draw_mode = DrawMode::Hide;
            self.alpha_timer = FADE;
            self.alpha = 255;
            if !self.flag {
                let pos = self.actor.world_pos + Vec3::new(0.0, BALL_Y, 0.0);
                self.spawn_child(play, ACTOR_DEMO_6K, pos, 7);
                self.flag = true;
            }
            self.actor.shape_shadow_alpha = 255;
        }
    }

    // Kidnapped (z_en_nb_inKidnap.c).

    /// `EnNb_PlayCrySFX`, `EnNb_PlayAgonySFX`.
    fn play_sfx_on_cs_frame(play: &mut PlayState, frame: u16, id: u16) {
        if play.cs_ctx.frames == frame {
            play_sfx(play, id);
        }
    }

    /// `EnNb_SetPosInPortal`: along her cue.
    fn set_pos_in_portal(&mut self, play: &PlayState) {
        if let Some(cue) = cue(play) {
            let t = oot_game::env::lerp_weight_accel_decel(cue.end_frame, cue.start_frame, play.cs_ctx.frames, 4, 4);
            let (a, b) = (cue.start_pos.as_vec3(), cue.end_pos.as_vec3());
            self.actor.world_pos = (b - a) * t + a;
        }
    }

    /// `EnNb_CheckKidnapCsMode`: a new cue.
    fn check_kidnap_cs_mode(&mut self, play: &PlayState) {
        let Some(next) = cue(play).map(|c| c.action as i32) else { return };
        if next == self.cue_id {
            return;
        }
        match next {
            1 => {
                // EnNb_SetupCaptureCutsceneState.
                self.set_start_pos_rot_from_cue(play);
                self.action = Action::Kidnapped;
                self.draw_mode = DrawMode::Nothing;
                self.actor.shape_shadow_alpha = 0;
            }
            7 => {
                // EnNb_SetupLookAroundInKidnap.
                self.change(play, "gNabooruTrappedInVortexPushingGroundAnim", ANIMMODE_LOOP, -8.0);
                self.action = Action::KidnappedLookAround;
                self.draw_mode = DrawMode::Default;
            }
            8 => {
                // EnNb_SetupKidnap.
                self.change(play, "gNabooruTrappedInVortexRaisingArmAnim", ANIMMODE_ONCE, -8.0);
                self.action = Action::PortalFallthrough;
                self.draw_mode = DrawMode::Default;
            }
            9 => self.actor.kill(),
            _ => log::debug!("En_Nb_Kidnap_Check_DemoMode: There is no such action!!!!!!!!"),
        }
        self.cue_id = next;
    }

    // Out of the armour (z_en_nb_inConfrontion.c).

    /// `func_80AB2688`: her animation's own motion, along the ground.
    fn queue_movement(&mut self) {
        self.skel.movement_flags |= ANIM_FLAG_UPDATE_XZ;
        self.movement_queued = true;
    }

    /// A cue's pose: its animation, drawn so.
    fn pose_as(&mut self, play: &PlayState, name: &str, morph: f32, action: Action, draw_mode: DrawMode) {
        self.change(play, name, ANIMMODE_ONCE, morph);
        self.action = action;
        self.draw_mode = draw_mode;
        self.actor.shape_shadow_alpha = 255;
    }

    /// `EnNb_CheckConfrontationCsMode`: a new cue.
    fn check_confrontation_cs_mode(&mut self, play: &PlayState) {
        let Some(next) = cue(play).map(|c| c.action as i32) else { return };
        if next == self.cue_id {
            return;
        }
        match next {
            1 => {
                // func_80AB26C8.
                self.action = Action::InConfrontation;
                self.draw_mode = DrawMode::Nothing;
                self.actor.shape_shadow_alpha = 0;
            }
            10 => {
                // func_80AB26DC.
                self.set_start_pos_rot_from_cue(play);
                self.pose_as(play, "gNabooruCollapseFromStandingToKneelingTransitionAnim", 0.0, Action::Standing, DrawMode::Kneel);
            }
            11 => self.pose_as(play, "gNabooruCollapseFromStandingToKneelingTransitionAnim", 0.0, Action::Kneel, DrawMode::Kneel),
            12 => self.pose_as(play, "gNabooruOnAllFoursToOnOneKneeLookingRightTransitionAnim", -8.0, Action::LookRight, DrawMode::Default),
            13 => self.pose_as(play, "gNabooruOnOneKneeTurningHeadRightToLeftTransitionAnim", -8.0, Action::LookLeft, DrawMode::LookDirection),
            14 => self.pose_as(play, "gNabooruKneeingToRunningToHitAnim", -8.0, Action::Run, DrawMode::LookDirection),
            9 => {
                // EnNb_SetupConfrontationDestroy.
                self.action = Action::ConfrontationDestroyed;
                self.draw_mode = DrawMode::Nothing;
                self.actor.shape_shadow_alpha = 0;
            }
            _ => log::debug!("En_Nb_Confrontion_Check_DemoMode: There is no such action!!!!!!!!"),
        }
        self.cue_id = next;
    }

    /// `EnNb_PlayKneelingOnGroundSFX`, `_LookRightSFX`, `_LookLeftSFX`: a sound on these frames.
    fn play_sfx_on_frames(&self, play: &mut PlayState, frames: &[f32], id: u16) {
        if frames.iter().any(|&f| self.skel.on_frame(f)) {
            play_sfx(play, id);
        }
    }

    /// What the confrontation's actions end with.
    fn confrontation_move(&mut self, play: &PlayState) {
        self.queue_movement();
        self.check_floor(play);
    }

    // The credits (z_en_nb_inEnding.c).

    /// `EnNb_SetAlphaInCredits`.
    fn set_alpha_in_credits(&mut self) {
        self.alpha_timer += 1.0;
        self.alpha = if FADE <= self.alpha_timer { 255 } else { ((self.alpha_timer / FADE) * 255.0) as i32 };
        self.actor.shape_shadow_alpha = self.alpha as u8;
    }

    /// `EnNb_CheckCreditsCsModeImpl`: a new cue.
    fn check_credits_cs_mode(&mut self, play: &PlayState) {
        let Some(next) = cue(play).map(|c| c.action as i32) else { return };
        if next == self.cue_id {
            return;
        }
        match next {
            15 => {
                // EnNb_SetupCreditsFadeIn.
                self.set_start_pos_rot_from_cue(play);
                self.action = Action::CreditsFadeIn;
                self.draw_mode = DrawMode::Hide;
            }
            16 => {
                // EnNb_SetupCreditsHeadTurn.
                self.change(play, "gNabooruSittingCrossLeggedTurningToLookUpRightTransitionAnim", ANIMMODE_ONCE, -8.0);
                self.action = Action::CreditsHeadTurn;
            }
            _ => log::debug!("En_Nb_inEnding_Check_DemoMode: There is no such action!!!!!!!!"),
        }
        self.cue_id = next;
    }

    // The crawlspace (z_en_nb_inLastTemple.c).

    /// She can be talked to.
    fn set_attention(&mut self, on: bool) {
        let flags = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
        if on {
            self.actor.flags |= flags;
        } else {
            self.actor.flags &= !flags;
        }
    }

    /// `EnNb_CrawlspaceSpawnCheck`.
    fn crawlspace_spawn_check(&mut self, play: &PlayState) {
        if play.save.get_event_chk_inf(EVENTCHKINF_95) || play.save.adult {
            self.actor.kill();
            return;
        }
        self.update_path(play);
        self.draw_mode = DrawMode::Default;
        if !play.save.get_event_chk_inf(EVENTCHKINF_94) {
            self.change(play, "gNabooruKneeingAtCrawlspaceAnim", ANIMMODE_LOOP, 0.0);
            self.action = Action::CrouchCrawlspace;
        } else {
            self.change(play, "gNabooruStandingHandsOnHipsAnim", ANIMMODE_LOOP, 0.0);
            self.head_turn_flag = true;
            self.set_attention(true);
            self.actor.world_pos = self.final_pos;
            self.action = Action::IdleAfterTalk;
        }
    }

    /// `func_80AB359C`: along her path.
    fn walk(&mut self) {
        self.movement_timer = self.movement_timer.wrapping_add(1);
        if WALK_FRAMES >= self.movement_timer {
            let t = oot_game::env::lerp_weight_accel_decel(WALK_FRAMES, 0, self.movement_timer, 3, 3);
            self.actor.world_pos = self.initial_pos + t * (self.final_pos - self.initial_pos);
        }
    }

    /// `func_80AB36DC`: her turn as she walks: along it, then back as placed over the last 4 frames.
    fn walk_turn(&mut self) {
        let move_time = self.movement_timer;
        let (target, inv_scale) = if WALK_FRAMES - 4 > move_time { (self.path_yaw, 4 - move_time as i16) } else { (self.actor.home_rot.y, WALK_FRAMES.wrapping_sub(move_time) as i16) };
        if inv_scale > 0 {
            smooth_step_to_s(&mut self.actor.shape_rot.y, target, inv_scale, 6200, 100);
        }
    }

    /// `EnNb_CheckNoticed` (`EnNb_GetNoticedStatus`): Link within 80.
    fn check_noticed(&mut self, play: &mut PlayState) {
        let d = player_pos(play) - self.actor.world_pos;
        if d.x * d.x + d.z * d.z < 80.0 * 80.0 {
            self.change(play, "gNabooruStandingToWalkingTransitionAnim", ANIMMODE_ONCE, -8.0);
            self.action = Action::NoticePlayer;
            // EnNb_SetNoticeSFX.
            play_sfx(play, NA_SE_VO_NB_NOTICE);
        }
    }

    /// `func_80AB3838`.
    fn offer_talk(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::InDialog;
        } else {
            self.set_attention(true);
            self.actor.text_id = if play.save.get_inf_table(INFTABLE_16C) { 0x6024 } else { 0x601D };
            offer_talk_default(play, &self.actor);
        }
    }

    /// `EnNb_SetTextIdAsChild`.
    fn set_text_id_as_child(&mut self, play: &mut PlayState) {
        let text_id = self.actor.text_id;
        let state = play.message_state();
        if state == TEXT_STATE_CLOSING {
            if text_id == 0x6025 {
                // EnNb_SetupPathMovement.
                self.change(play, "gNabooruStandingToWalkingTransitionAnim", ANIMMODE_ONCE, -8.0);
                play.save.set_event_chk_inf(EVENTCHKINF_94);
                self.action = Action::InPath;
            } else {
                if text_id == 0x6027 {
                    play.save.set_inf_table(INFTABLE_16C);
                }
                self.action = Action::IdleCrawlspace;
            }
            self.set_attention(false);
        } else if state == TEXT_STATE_CHOICE && play.message_should_advance() {
            let choice = play.msg_ctx.choice_index;
            self.actor.text_id = match (text_id, choice) {
                (0x601D, 0) => 0x601E,
                (0x601D, 1) => 0x601F,
                (0x601D, _) => 0x6020,
                (0x6020, 0) => 0x6021,
                (0x6020, _) => 0x6022,
                (_, 0) => 0x6025,
                (_, _) => 0x6027,
            };
            play.continue_textbox(self.actor.text_id);
        }
    }

    /// `func_80AB3A7C`: walking, until she's there.
    fn walk_anim(&mut self, play: &PlayState, anim_finished: bool) {
        if WALK_FRAMES > self.movement_timer {
            if anim_finished {
                self.change(play, "gNabooruWalkingAnim", ANIMMODE_LOOP, 0.0);
            }
        } else {
            self.change(play, "gNabooruStandingHandsOnHipsAnim", ANIMMODE_LOOP, -8.0);
            self.action = Action::IdleAfterTalk;
        }
    }

    /// `func_80AB3B04`.
    fn offer_talk_after(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::InDialogAfter;
        } else {
            self.set_attention(true);
            self.actor.text_id = oot_game::face_reaction::mask_reaction_get_text_id(play, oot_game::face_reaction::MASK_REACTION_SET_NABOORU);
            if self.actor.text_id == 0 {
                self.actor.text_id = 0x6026;
            }
            offer_talk_default(play, &self.actor);
        }
    }

    /// `SkelAnime_DrawFlexOpa`'s limbs (`EnNb_OverrideLimbDraw` in `EnNb_DrawDefault` alone), and her
    /// head's matrix (`EnNb_PostLimbDraw`).
    fn pose(&self, skeleton: &Skeleton, joints: &[[i16; 3]]) -> (Vec<Mat4>, Mat4) {
        let turned = self.head_turn_flag && self.draw_mode == DrawMode::Default;
        let t = &self.interact_info;
        let mut head = Mat4::IDENTITY;
        let bones = draw_opa_pose(
            skeleton,
            joints,
            |limb, _, rot| {
                if turned && limb == LIMB_TORSO {
                    rot[0] = rot[0].wrapping_add(t.torso[1]);
                    rot[1] = rot[1].wrapping_sub(t.torso[0]);
                } else if turned && limb == LIMB_HEAD {
                    rot[0] = rot[0].wrapping_add(t.head[1]);
                    rot[2] = rot[2].wrapping_add(t.head[0]);
                }
                LimbDraw::Default(Mat4::IDENTITY)
            },
            |limb, m| {
                if limb == LIMB_HEAD {
                    head = m;
                }
            },
        );
        (bones, head)
    }
}

impl ActorImpl for EnNb {
    actor_base!();

    /// `EnNb_Update`: the action (`sActionFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::ChamberInit => self.setup_chamber_cs(play),
            Action::ChamberUnderground => self.setup_chamber_warp(play),
            Action::ChamberAppear => {
                // EnNb_ComeUpImpl.
                self.actor.shape_y_offset += 250.0 / 3.0;
                self.skel.update();
                self.update_eyes(play);
                // EnNb_SetupDefaultChamberIdle.
                if self.actor.shape_y_offset >= 0.0 {
                    self.action = Action::ChamberIdle;
                    self.actor.shape_y_offset = 0.0;
                }
            }
            Action::ChamberIdle => {
                self.stand(play);
                // EnNb_SetupArmRaise.
                if cue(play).is_some_and(|c| c.action == 3) {
                    self.change(play, "gNabooruRaisingArmsGivingMedallionAnim", ANIMMODE_ONCE, 0.0);
                    self.action = Action::ChamberRaiseArm;
                }
            }
            Action::ChamberRaiseArm => {
                // EnNb_SetupRaisedArmTransition.
                if self.stand(play) {
                    self.change(play, "gNabooruArmsRaisedGivingMedallionAnim", ANIMMODE_LOOP, 0.0);
                    self.action = Action::ChamberRaiseArmTransition;
                }
            }
            Action::ChamberRaiseArmTransition => {
                self.stand(play);
                self.setup_medallion(play);
            }
            Action::GiveMedallion => {
                self.stand(play);
            }
            Action::Hidden => {
                self.setup_hide(play);
                self.func_80ab1210(play);
            }
            Action::Fade => {
                self.stand(play);
                self.check_to_fade(play);
                self.func_80ab1210(play);
            }
            Action::CreateLightOrb => {
                self.stand(play);
                self.setup_light_orb(play);
                self.func_80ab1210(play);
            }
            Action::Kidnapped => {
                Self::play_sfx_on_cs_frame(play, 3, NA_SE_VO_NB_CRY_0);
                self.check_kidnap_cs_mode(play);
            }
            Action::KidnappedLookAround => {
                Self::play_sfx_on_cs_frame(play, 3, NA_SE_VO_NB_CRY_0);
                Self::play_sfx_on_cs_frame(play, 420, NA_SE_VO_NB_AGONY);
                self.update_eyes(play);
                self.skel.update();
                self.check_kidnap_cs_mode(play);
            }
            Action::PortalFallthrough => {
                self.update_eyes(play);
                // EnNb_SetRaisedArmCaptureAnim.
                if self.skel.update() {
                    self.change(play, "gNabooruSuckedByVortexAnim", ANIMMODE_LOOP, 0.0);
                }
                self.set_pos_in_portal(play);
                self.check_kidnap_cs_mode(play);
            }
            Action::InConfrontation => self.check_confrontation_cs_mode(play),
            Action::Standing => {
                self.update_eyes(play);
                self.confrontation_move(play);
                self.check_confrontation_cs_mode(play);
            }
            Action::Kneel => {
                self.update_eyes(play);
                // EnNb_CheckIfKneeling.
                if self.skel.update() {
                    self.change(play, "gNabooruOnAllFoursAnim", ANIMMODE_LOOP, 0.0);
                    self.draw_mode = DrawMode::Kneel;
                }
                if self.skel.mode == ANIMMODE_ONCE {
                    self.play_sfx_on_frames(play, &[18.0, 25.0], NA_SE_EV_HUMAN_BOUND);
                }
                self.confrontation_move(play);
                self.check_confrontation_cs_mode(play);
            }
            Action::LookRight => {
                self.update_eyes(play);
                // EnNb_CheckIfLookingRight.
                if self.skel.update() {
                    self.change(play, "gNabooruOnOneKneeLookingRightAnim", ANIMMODE_LOOP, 0.0);
                    self.draw_mode = DrawMode::LookDirection;
                }
                if self.skel.mode == ANIMMODE_ONCE {
                    self.play_sfx_on_frames(play, &[9.0], NA_SE_PL_WALK_GROUND + SURFACE_SFX_OFFSET_STONE);
                }
                self.confrontation_move(play);
                self.check_confrontation_cs_mode(play);
            }
            Action::LookLeft => {
                self.update_eyes(play);
                // EnNb_CheckIfLookLeft.
                if self.skel.update() {
                    self.change(play, "gNabooruOnOneKneeLookingLeftAnim", ANIMMODE_LOOP, 0.0);
                }
                self.confrontation_move(play);
                self.check_confrontation_cs_mode(play);
            }
            Action::Run => {
                // EnNb_PlayKnuckleDefeatSFX.
                Self::play_sfx_on_cs_frame(play, 548, NA_SE_VO_NB_CRY_0);
                Self::play_sfx_on_cs_frame(play, 548, NA_SE_EN_FANTOM_HIT_THUNDER);
                self.update_eyes(play);
                let finished = self.skel.update();
                self.play_sfx_on_frames(play, &[9.0, 13.0], NA_SE_PL_WALK_GROUND + SURFACE_SFX_OFFSET_STONE);
                self.confrontation_move(play);
                // EnNb_SetupDemo6KInConfrontation.
                if !self.flag && finished {
                    let _ = play.actor_spawn(ACTOR_DEMO_6K, self.actor.world_pos + Vec3::new(0.0, BALL_Y, 0.0), [0; 3], 0xB);
                    self.flag = true;
                }
                self.check_confrontation_cs_mode(play);
            }
            Action::ConfrontationDestroyed => {
                self.timer += 1.0;
                if self.timer > 60.0 {
                    self.actor.kill();
                }
            }
            Action::CreditsInit => self.check_credits_cs_mode(play),
            Action::CreditsFadeIn => {
                self.stand(play);
                self.set_alpha_in_credits();
                // EnNb_SetupCreditsSit.
                if self.alpha_timer >= FADE {
                    self.action = Action::CreditsSit;
                    self.draw_mode = DrawMode::Default;
                }
            }
            Action::CreditsSit => {
                self.stand(play);
                self.check_credits_cs_mode(play);
            }
            Action::CreditsHeadTurn => {
                // EnNb_CheckIfLookingUp.
                if self.stand(play) {
                    self.change(play, "gNabooruSittingCrossLeggedLookingUpRightAnim", ANIMMODE_LOOP, 0.0);
                }
            }
            Action::CrouchCrawlspace => {
                self.check_floor(play);
                self.update_collider(play);
                self.skel.update();
                self.update_eyes(play);
                self.check_noticed(play);
            }
            Action::NoticePlayer => {
                self.check_floor(play);
                self.update_collider(play);
                let finished = self.skel.update();
                self.update_eyes(play);
                // EnNb_SetupIdleCrawlspace.
                if finished {
                    self.change(play, "gNabooruStandingHandsOnHipsAnim", ANIMMODE_LOOP, -8.0);
                    self.head_turn_flag = true;
                    self.set_attention(true);
                    self.action = Action::IdleCrawlspace;
                }
            }
            Action::IdleCrawlspace | Action::InDialog | Action::IdleAfterTalk | Action::InDialogAfter => {
                self.check_floor(play);
                self.update_collider(play);
                self.track_player(play, if self.action == Action::InDialogAfter { 4 } else { 2 });
                self.skel.update();
                self.update_eyes(play);
                match self.action {
                    Action::IdleCrawlspace => self.offer_talk(play),
                    Action::InDialog => self.set_text_id_as_child(play),
                    Action::IdleAfterTalk => self.offer_talk_after(play),
                    _ => {
                        // func_80AB3B7C.
                        if play.message_state() == TEXT_STATE_CLOSING {
                            self.action = Action::IdleAfterTalk;
                            self.set_attention(false);
                        }
                    }
                }
            }
            Action::InPath => {
                self.walk();
                self.check_floor(play);
                self.update_collider(play);
                self.walk_turn();
                self.look_ahead();
                let finished = self.skel.update();
                self.update_eyes(play);
                self.walk_anim(play, finished);
            }
        }
    }

    /// `AnimTask_ActorMovement` for her queued move.
    fn animation_update(&mut self) {
        if !std::mem::take(&mut self.movement_queued) {
            return;
        }
        let diff = self.skel.update_translation(self.actor.shape_rot.y);
        self.actor.world_pos += diff * self.actor.scale;
    }

    /// `EnNb_PostLimbDraw`: her focus, 10 along her head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.draw_mode != DrawMode::Default {
            return;
        }
        let Some(skeleton) = self.skeleton.clone() else { return };
        let (_, head) = self.pose(&skeleton, &self.skel.joint_table);
        self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * head).transform_point3(Vec3::new(0.0, 10.0, 0.0));
        self.actor.focus_rot = self.actor.world_rot;
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.alpha as f32];
        rs
    }

    /// `EnNb_Draw` (`sDrawFuncs`).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton), [alpha]) = (&rs.joints, &self.skeleton, rs.values.as_slice()) else { return };
        if self.draw_mode == DrawMode::Nothing {
            return;
        }
        let xlu = self.draw_mode == DrawMode::Hide;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, if xlu { alpha.clamp(0.0, 255.0) as u8 } else { 255 }]);
        let cmd = DrawCmd {
            mesh: MeshKey::named(keys::bake(&bake_name(self.draw_mode, self.eye_idx))),
            transform: actor_draw_matrix(rs),
            bones: self.pose(skeleton, &joints.rot).0,
            params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() },
        };
        if xlu { out.xlu.push(cmd) } else { out.opa.push(cmd) }
    }
}
