//! `Demo_Sa` (`ovl_Demo_Sa/z_demo_sa.c`): Saria in cutscenes, by params.
//!
//! - **0 and 1, the Chamber of Sages' Forest Medallion** (`DemoSa_InitChamberOfSages`): 100 of her
//!   own heights below the floor until `chamberCutsceneNum` is `CHAMBER_CS_FOREST` outside a cutscene
//!   layer: `gForestMedallionCs` starts (`cutsceneTrigger` 2), the medallion given (`Item_Give`) and
//!   Link turned to her. Channel 4's cue 2: the Sages' warp under her (`Door_Warp1` `WARP_SAGES`) and
//!   she rises through it (a 120th of the way a frame); cue 3: her arms raised, then held; channel
//!   6's cue 2: the medallion over Link (`Demo_Effect` 0xB), given again.
//! - **2, the sages' magic** (the trials, sealing Ganon): hidden but for channel 4's cue 4, fading in
//!   over 10 frames (`NA_SE_SY_WHITE_OUT_T`), her eyes lowered at `gSariaSealGanonAnim`'s frame 32,
//!   out again when the cue is over, her ball of light left (`Demo_6K` 4: a placeholder until Phase
//!   19). The debug build starts her over as the script ends (`func_8098E554`).
//! - **3, unused**: standing.
//! - **4, the credits**: channel 4's cues 7 (placed and faded in, sitting), 8 (down at Darunia) and 9
//!   (up again, then ahead).
//! - **5, the Lost Woods' bridge** (`DemoSa_InitBridge`, `gLostWoodsFairyOcarinaCs`): her cue on
//!   channel 1: hidden (4), standing sad with her eyes on Link, faded in or at once (12), clutching
//!   the ocarina, eyes shut (13), holding it out to Link (14). Her fairy (`En_Elf` `FAIRY_KOKIRI`) is
//!   spawned as her child.
//!
//! The whole overlay is ported. The draws are bakes, one per face, pass and hand she shows (ADR
//! 0012).
//!
//! Params: `params` whole (2: the sages' magic, the trials and sealing Ganon; 3: unused; 4: the
//! credits; 5: the Lost Woods' bridge; any other, 0 placed: the Chamber of Sages' Forest
//! Medallion). `shape.rot.x`: a rotation (Ganon's Castle's sage, type 2, is placed tilted 0x2000).
//! Flags: none; the Chamber of Sages' types read `gSaveContext.chamberCutsceneNum`
//! (CHAMBER_CS_FOREST outside a cutscene layer: the Forest Medallion's cutscene).

use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::gbi::Dl;
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

/// `ACTOR_DEMO_SA` (`actor_table.h`: 0x00C9).
pub const ACTOR_DEMO_SA: i16 = 0x00C9;
pub const OBJECT: &str = "object_sa";
/// `NA_SE_SY_WHITE_OUT_T` (`systembank_table.h`: 0x4834).
pub const NA_SE_SY_WHITE_OUT_T: u16 = 0x4834;
/// `ACTOR_EN_ELF` (0x0018), `FAIRY_KOKIRI` (`z_en_elf.h`: 3).
const ACTOR_EN_ELF: i16 = 0x0018;
const FAIRY_KOKIRI: i16 = 3;

/// `Demo_Sa_Profile`: `ACTORCAT_NPC`, `ACTOR_FLAG_UPDATE_CULLING_DISABLED`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DEMO_SA, name: "Demo_Sa", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params` (`DemoSa_Init`'s switch; `func_8098E554`'s `params == 2`): which use.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (0, "the Chamber of Sages: the Forest Medallion (DemoSa_InitChamberOfSages)"),
        (1, "the Chamber of Sages, as 0 (the switch's default)"),
        (2, "the sages' magic: the trials, sealing Ganon (DemoSa_InitTrialOrSealingGanon)"),
        (3, "unused (DemoSa_InitUnused)"),
        (4, "the credits (DemoSa_InitCredits)"),
        (5, "the Lost Woods' bridge (DemoSa_InitBridge)"),
    ]),
    "which cutscene she is in (any but 2 to 5: the Chamber of Sages)",
);
/// `shape.rot.x`: Ganon's Castle's sage (type 2) is placed tilted (0x2000), drawn so.
pub const TILT: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "her tilt, drawn as placed");

/// Demo_Sa's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, TILT],
    flags: &[FlagUse::new(Flag::Other("gSaveContext.chamberCutsceneNum"))
        .reads()
        .note("types 0 and 1: CHAMBER_CS_FOREST (not in a cutscene layer) plays the Forest Medallion's cutscene")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `SariaEyes`.
pub const SARIA_EYE_OPEN: i16 = 0;
pub const SARIA_EYE_HALF: i16 = 1;
pub const SARIA_EYE_CLOSED: i16 = 2;
pub const SARIA_EYE_SURPRISED: i16 = 3;
pub const SARIA_EYE_SAD: i16 = 4;
/// `SariaMouth`.
pub const SARIA_MOUTH_CLOSED2: i16 = 0;
pub const SARIA_MOUTH_SURPRISED: i16 = 1;
pub const SARIA_MOUTH_CLOSED: i16 = 2;
pub const SARIA_MOUTH_SMILING_OPEN: i16 = 3;
pub const SARIA_MOUTH_FROWNING: i16 = 4;

/// `sEyeTextures`, `sMouthTextures`.
const EYE_TEXTURES: [&str; 5] = ["gSariaEyeOpenTex", "gSariaEyeHalfTex", "gSariaEyeClosedTex", "gSariaEyeSuprisedTex", "gSariaEyeSadTex"];
const MOUTH_TEXTURES: [&str; 5] = ["gSariaMouthClosed2Tex", "gSariaMouthSuprisedTex", "gSariaMouthClosedTex", "gSariaMouthSmilingOpenTex", "gSariaMouthFrowningTex"];

/// `DemoSaAction`.
pub const DEMOSA_ACTION_SETUP_FOREST_MEDALLION_CS: i32 = 0;
pub const DEMOSA_ACTION_AWAIT_BLUE_WARP: i32 = 1;
pub const DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP: i32 = 2;
pub const DEMOSA_ACTION_CHAMBER_OF_SAGES_DIALOG: i32 = 3;
pub const DEMOSA_ACTION_RAISE_ARMS_FOR_MEDALLION: i32 = 4;
pub const DEMOSA_ACTION_AWAIT_FOREST_MEDALLION: i32 = 5;
pub const DEMOSA_ACTION_END_MEDALLION_CS: i32 = 6;
pub const DEMOSA_ACTION_SAGE_INVISIBLE: i32 = 7;
pub const DEMOSA_ACTION_SAGE_FADE: i32 = 8;
pub const DEMOSA_ACTION_AWAIT_LIGHT_BALL: i32 = 9;
pub const DEMOSA_ACTION_UNUSED: i32 = 10;
pub const DEMOSA_ACTION_CREDITS_INVISIBLE: i32 = 11;
pub const DEMOSA_ACTION_CREDITS_FADE_IN: i32 = 12;
pub const DEMOSA_ACTION_CREDITS_FACING_FORWARD: i32 = 13;
pub const DEMOSA_ACTION_CREDITS_LOOK_DOWN_AT_DARUNIA: i32 = 14;
pub const DEMOSA_ACTION_CREDITS_LOOK_BACK_UP: i32 = 15;
pub const DEMOSA_ACTION_BRIDGE_INVISIBLE: i32 = 16;
pub const DEMOSA_ACTION_BRIDGE_FADE_IN: i32 = 17;
pub const DEMOSA_ACTION_BRIDGE_LOOKING_SAD: i32 = 18;
pub const DEMOSA_ACTION_BRIDGE_CLUTCH_OCARINA: i32 = 19;
pub const DEMOSA_ACTION_BRIDGE_GIVE_OCARINA: i32 = 20;

/// `DemoSaDrawConfig`.
pub const DEMOSA_DRAW_NOTHING: i32 = 0;
pub const DEMOSA_DRAW_OPA: i32 = 1;
pub const DEMOSA_DRAW_XLU: i32 = 2;

/// The bridge's animations.
const ANIM_WAIT_ON_BRIDGE: &str = "gSariaWaitOnBridgeAnim";
const ANIM_HOLD_OCARINA: &str = "gSariaHoldOcarinaAnim";
const ANIM_GIVE_LINK_OCARINA: &str = "gSariaGiveLinkOcarinaAnim";
const ANIM_HOLD_OUT_OCARINA: &str = "gSariaHoldOutOcarinaAnim";

/// The Chamber's and the unused one's, the sages' magic's, the credits'.
const ANIM_WAIT_ARMS_TO_SIDE: &str = "gSariaWaitArmsToSideAnim";
const ANIM_GIVE_FOREST_MEDALLION: &str = "gSariaGiveForestMedallionAnim";
const ANIM_GIVE_FOREST_MEDALLION_STAND: &str = "gSariaGiveForestMedallionStandAnim";
const ANIM_SEAL_GANON: &str = "gSariaSealGanonAnim";
const ANIM_SITTING_1: &str = "gSariaSitting1Anim";
const ANIM_SITTING_2: &str = "gSariaSitting2Anim";
const ANIM_SITTING_3: &str = "gSariaSitting3Anim";

/// `kREG(5)`, `kREG(17)`, `kREG(23)`: 0 (the debug registers start zeroed).
const KREG_5: f32 = 0.0;
const KREG_17: f32 = 0.0;
const KREG_23: f32 = 0.0;

/// The overlay's static `D_80990108`: a cutscene was running (`func_8098E554`).
#[derive(Debug, Default)]
struct Statics {
    cs_was_running: bool,
}

pub struct DemoSa {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Option<Arc<eng_anim::skeleton::Skeleton>>,
    pub eye_index: i16,
    pub blink_timer: i16,
    pub mouth_index: i16,
    pub action: i32,
    pub draw_config: i32,
    pub fade_timer: f32,
    pub alpha: i32,
    pub is_light_ball: bool,
    pub cue_id: i32,
    pub is_holding_ocarina: bool,
}

/// The faces, passes and hands she shows, each a bake: (eye, mouth, translucent, holding the
/// ocarina). The bridge's three; then the blinks (`DemoSa_Blink`: open, half, closed) with each of the
/// others' mouths, both passes.
const BAKED: [(i16, i16, bool, bool); 15] = {
    const C: i16 = SARIA_MOUTH_CLOSED;
    const C2: i16 = SARIA_MOUTH_CLOSED2;
    [
        (SARIA_EYE_SAD, C, false, false),
        (SARIA_EYE_SAD, C, true, false),
        (SARIA_EYE_CLOSED, C, false, true),
        (SARIA_EYE_OPEN, C2, false, false),
        (SARIA_EYE_HALF, C2, false, false),
        (SARIA_EYE_CLOSED, C2, false, false),
        (SARIA_EYE_OPEN, C2, true, false),
        (SARIA_EYE_HALF, C2, true, false),
        (SARIA_EYE_CLOSED, C2, true, false),
        (SARIA_EYE_OPEN, C, false, false),
        (SARIA_EYE_HALF, C, false, false),
        (SARIA_EYE_CLOSED, C, false, false),
        (SARIA_EYE_OPEN, C, true, false),
        (SARIA_EYE_HALF, C, true, false),
        (SARIA_EYE_CLOSED, C, true, false),
    ]
};

/// The segments `DemoSa_DrawOpa` / `_DrawXlu` bind: the eyes (8 and 9), the mouth (0xA), the
/// setup list on 0xC (`ACTOR_SETUP_OPA_DL`, empty, or `gActorSetupXluDL`), the env alpha (0xE,
/// run before the skeleton).
const SEG_EYES: u8 = 0x08;
const SEG_EYES_2: u8 = 0x09;
const SEG_MOUTH: u8 = 0x0A;
const SEG_SETUP: u8 = 0x0C;
const SEG_ALPHA: u8 = 0x0E;

pub fn bake_name(eye: i16, mouth: i16, xlu: bool, ocarina: bool) -> String {
    format!("Demo_Sa/{}_eye{eye}_mouth{mouth}{}", if xlu { "xlu" } else { "opa" }, if ocarina { "_ocarina" } else { "" })
}

/// `gActorSetupXluDL` (`z_actor.c`): `gsDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 |
/// Z_UPD)`, `gsDPSetAlphaCompare(G_AC_THRESHOLD)`.
pub(crate) fn actor_setup_xlu_dl() -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.0.push((0xE200_001C, 0xC810_49F8));
    d.othermode_l(0, 2, 1);
    d.end();
    d.0
}

/// Its bakes.
pub fn bakes() -> Vec<MeshBake> {
    BAKED
        .iter()
        .map(|&(eye, mouth, xlu, ocarina)| {
            let tex = |s: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: s.into() };
            MeshBake {
                name: bake_name(eye, mouth, xlu, ocarina),
                object: OBJECT.into(),
                segments: vec![
                    (SEG_EYES, tex(EYE_TEXTURES[eye as usize])),
                    (SEG_EYES_2, tex(EYE_TEXTURES[eye as usize])),
                    (SEG_MOUTH, tex(MOUTH_TEXTURES[mouth as usize])),
                    (SEG_SETUP, BakeSegment::Commands(if xlu { actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                ],
                prelude: vec![SEG_ALPHA],
                body: BakeBody::Skeleton {
                    file: OBJECT.into(),
                    symbol: "gSariaSkel".into(),
                    // DemoSa_OverrideLimbDraw: limb 15 (the right hand) and the ocarina.
                    limbs: if ocarina { vec![LimbOverride { limb: 14, file: OBJECT.into(), symbol: "gSariaRightHandAndOcarinaDL".into() }] } else { Vec::new() },
                },
            }
        })
        .collect()
}

/// The render state's switches and values.
mod rs {
    pub const DRAW_CONFIG: usize = 0;
    pub const EYE: usize = 1;
    pub const MOUTH: usize = 2;
    pub const OCARINA: usize = 3;
    pub const ALPHA: usize = 0;
}

impl DemoSa {
    fn anim(&self, play: &PlayState, name: &str) -> Option<Anim> {
        let a = play.assets.as_ref()?.animation(OBJECT, name);
        a.map_err(|e| log::error!("Demo_Sa: {e:#}")).ok()
    }

    /// `DemoSa_Init`: `ActorShape_Init(0, ActorShadow_DrawCircle, 30)`, then the use's init.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = DemoSa {
            actor,
            skel: SkelAnimeStd::init_flex(0, None),
            skeleton: None,
            eye_index: 0,
            blink_timer: 0,
            mouth_index: 0,
            action: 0,
            draw_config: DEMOSA_DRAW_NOTHING,
            fade_timer: 0.0,
            alpha: 0,
            is_light_ball: false,
            cue_id: 0,
            is_holding_ocarina: false,
        };
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
        match TYPE.get(this.actor.params) {
            2 => this.init_trial_or_sealing_ganon(play),
            3 => this.init_unused(play),
            4 => this.init_credits(play),
            5 => this.init_bridge(play),
            _ => this.init_chamber_of_sages(play),
        }
        Box::new(this)
    }

    /// `SkelAnime_InitFlex(play, &this->skelAnime, &gSariaSkel, anim, NULL, NULL, 0)`.
    fn init_skel(&mut self, play: &PlayState, anim: Option<&str>) {
        match play.assets.as_ref().map(|a| a.skeleton(OBJECT, "gSariaSkel")) {
            Some(Ok(s)) => {
                let anim = anim.and_then(|a| self.anim(play, a));
                self.skel = SkelAnimeStd::init_flex(s.limbs.len(), anim);
                self.skeleton = Some(s);
            }
            Some(Err(e)) => log::error!("Demo_Sa: {e:#}"),
            None => {}
        }
    }

    /// `DemoSa_InitChamberOfSages`: far under the floor (`shape.yOffset` -10000).
    fn init_chamber_of_sages(&mut self, play: &mut PlayState) {
        self.init_skel(play, Some(ANIM_WAIT_ARMS_TO_SIDE));
        self.actor.shape_y_offset = -10000.0;
        self.set_eyes(SARIA_EYE_HALF);
        self.set_mouth(SARIA_MOUTH_CLOSED2);
    }

    /// A child of hers: `Actor_SpawnAsChild(.., id, pos, 0, 0, 0, params)`.
    fn spawn_child(&mut self, play: &mut PlayState, id: i16, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, id, pos, [0; 3], params) {
            log::debug!("Demo_Sa's child {id:#x} ({params}): {e:?}");
        }
    }

    /// `DemoSa_CsForestMedallion_CheckCutscene`.
    fn cs_forest_medallion_check_cutscene(&mut self, play: &mut PlayState) {
        if play.save.chamber_cutscene_num != oot_game::save::CHAMBER_CS_FOREST || play.is_cutscene_layer() {
            return;
        }
        self.action = DEMOSA_ACTION_AWAIT_BLUE_WARP;
        play.cs_ctx.segment = play.cutscene_script("gForestMedallionCs");
        play.save.cutscene_trigger = 2;
        oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_FOREST);
        let yaw = self.actor.world_rot.y.wrapping_add(i16::MIN);
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.world_rot.y = yaw;
            p.shape_rot.y = yaw;
        }
    }

    /// `DemoSa_CsForestMedallion_CheckBlueWarp`: channel 4's cue 2, the Sages' warp under her.
    fn cs_forest_medallion_check_blue_warp(&mut self, play: &mut PlayState) {
        if Self::check_for_cue(play, 2, 4) {
            self.action = DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP;
            self.draw_config = DEMOSA_DRAW_OPA;
            // DemoSa_CsForestMedallion_SpawnDoorWarp.
            let pos = self.actor.world_pos;
            self.spawn_child(play, crate::boss_goma::ACTOR_DOOR_WARP1, pos, crate::door_warp1::WARP_SAGES);
        }
    }

    /// `DemoSa_CsForestMedallion_EndRise`.
    fn cs_forest_medallion_end_rise(&mut self) {
        if self.actor.shape_y_offset >= 0.0 {
            self.action = DEMOSA_ACTION_CHAMBER_OF_SAGES_DIALOG;
            self.actor.shape_y_offset = 0.0;
        }
    }

    /// `DemoSa_CsForestMedallion_CheckStartRaisingArms`: channel 4's cue 3.
    fn cs_forest_medallion_check_start_raising_arms(&mut self, play: &PlayState) {
        if Self::check_for_cue(play, 3, 4) {
            self.animation_change(play, ANIM_GIVE_FOREST_MEDALLION, ANIMMODE_ONCE, -4.0, false);
            self.action = DEMOSA_ACTION_RAISE_ARMS_FOR_MEDALLION;
        }
    }

    /// `DemoSa_CsForestMedallion_HoldArmsUp`.
    fn cs_forest_medallion_hold_arms_up(&mut self, play: &PlayState, done_raising: bool) {
        if done_raising {
            self.animation_change(play, ANIM_GIVE_FOREST_MEDALLION_STAND, ANIMMODE_LOOP, 0.0, false);
            self.action = DEMOSA_ACTION_AWAIT_FOREST_MEDALLION;
        }
    }

    /// `DemoSa_CsForestMedallion_CheckMedallionShouldSpawn`: channel 6's cue 2, the medallion 80
    /// above Link (`DemoSa_CsForestMedallion_SpawnMedallion`).
    fn cs_forest_medallion_check_medallion_should_spawn(&mut self, play: &mut PlayState) {
        if Self::check_for_cue(play, 2, 6) {
            self.action = DEMOSA_ACTION_END_MEDALLION_CS;
            let pos = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos).unwrap_or_default();
            self.spawn_child(play, crate::demo_effect::ACTOR_DEMO_EFFECT, pos + Vec3::new(0.0, 80.0, 0.0), 0xB);
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_MEDALLION_FOREST);
        }
    }

    /// `DemoSa_InitTrialOrSealingGanon`.
    fn init_trial_or_sealing_ganon(&mut self, play: &mut PlayState) {
        self.init_skel(play, None);
        self.animation_change(play, ANIM_SEAL_GANON, ANIMMODE_ONCE, 0.0, false);
        self.action = DEMOSA_ACTION_SAGE_INVISIBLE;
        self.actor.shape_shadow_alpha = 0;
        self.set_eyes(SARIA_EYE_CLOSED);
        self.set_mouth(SARIA_MOUTH_CLOSED);
    }

    /// `func_8098E530`.
    fn func_8098e530(&mut self) {
        self.action = DEMOSA_ACTION_SAGE_INVISIBLE;
        self.draw_config = DEMOSA_DRAW_NOTHING;
        self.alpha = 0;
        self.is_light_ball = false;
        self.actor.shape_shadow_alpha = 0;
        self.fade_timer = 0.0;
    }

    /// `func_8098E554` (`DEBUG_FEATURES`): the script over, the sage starts again.
    fn func_8098e554(&mut self, play: &mut PlayState) {
        let running = play.cs_ctx.state != CS_STATE_IDLE;
        let was = std::mem::replace(&mut play.overlay_static::<Statics>(ACTOR_DEMO_SA).cs_was_running, running);
        if was && !running && TYPE.get(self.actor.params) == 2 {
            self.func_8098e530();
        }
    }

    /// `DemoSa_SageMagic_LowerEyes`.
    fn sage_magic_lower_eyes(&mut self) {
        if self.skel.mode == ANIMMODE_ONCE && self.skel.cur_frame >= 32.0 {
            self.set_eyes(SARIA_EYE_HALF);
            self.set_mouth(SARIA_MOUTH_CLOSED2);
        }
    }

    /// `DemoSa_SageMagic_CheckFadeIn`: channel 4's cue 4.
    fn sage_magic_check_fade_in(&mut self, play: &mut PlayState) {
        if Self::check_for_cue(play, 4, 4) {
            self.action = DEMOSA_ACTION_SAGE_FADE;
            self.draw_config = DEMOSA_DRAW_XLU;
            self.alpha = 0;
            self.actor.shape_shadow_alpha = 0;
            self.fade_timer = 0.0;
            // DemoSa_Sfx_WhiteOut.
            play.audio.play_sfx_centered2(NA_SE_SY_WHITE_OUT_T);
        }
    }

    /// `DemoSa_SageMagic_Fade`: in while the cue lasts, out after.
    fn sage_magic_fade(&mut self, play: &PlayState) {
        let duration = KREG_5 + 10.0;
        if Self::check_for_cue(play, 4, 4) {
            self.fade_timer += 1.0;
            if duration <= self.fade_timer {
                self.action = DEMOSA_ACTION_AWAIT_LIGHT_BALL;
                self.draw_config = DEMOSA_DRAW_OPA;
                self.fade_timer = duration;
                self.alpha = 255;
                self.actor.shape_shadow_alpha = 255;
                return;
            }
        } else {
            self.fade_timer -= 1.0;
            if self.fade_timer <= 0.0 {
                self.action = DEMOSA_ACTION_SAGE_INVISIBLE;
                self.draw_config = DEMOSA_DRAW_NOTHING;
                self.fade_timer = 0.0;
                self.alpha = 0;
                self.actor.shape_shadow_alpha = 0;
                return;
            }
        }
        self.alpha = ((self.fade_timer / duration) * 255.0) as i32;
        self.actor.shape_shadow_alpha = self.alpha as u8;
    }

    /// `DemoSa_SageMagic_CheckFadeOut`: another cue: out, her ball of light left once
    /// (`DemoSa_SageMagic_SpawnLightBall`).
    fn sage_magic_check_fade_out(&mut self, play: &mut PlayState) {
        if Self::check_for_no_cue(play, 4, 4) {
            self.action = DEMOSA_ACTION_SAGE_FADE;
            self.draw_config = DEMOSA_DRAW_XLU;
            self.fade_timer = KREG_5 + 10.0;
            self.alpha = 255;
            if !self.is_light_ball {
                let pos = self.actor.world_pos + Vec3::new(0.0, KREG_23 + 25.0, 0.0);
                self.spawn_child(play, crate::demo_6k::ACTOR_DEMO_6K, pos, 4);
                self.is_light_ball = true;
            }
            self.actor.shape_shadow_alpha = 255;
        }
    }

    /// `DemoSa_InitUnused`.
    fn init_unused(&mut self, play: &mut PlayState) {
        self.init_skel(play, Some(ANIM_WAIT_ARMS_TO_SIDE));
        self.action = DEMOSA_ACTION_UNUSED;
        self.draw_config = DEMOSA_DRAW_OPA;
    }

    /// `DemoSa_InitCredits`.
    fn init_credits(&mut self, play: &mut PlayState) {
        self.init_skel(play, Some(ANIM_SITTING_3));
        self.action = DEMOSA_ACTION_CREDITS_INVISIBLE;
        self.draw_config = DEMOSA_DRAW_NOTHING;
        self.actor.shape_shadow_alpha = 0;
    }

    /// `DemoSa_Credits_NextAction`: a new cue on channel 4: 7 placed and faded in
    /// (`DemoSa_Credits_InitPosition`), 8 looking down (`_LookDown`), 9 up (`_LookUp`).
    fn credits_next_action(&mut self, play: &PlayState) {
        let Some(cue) = Self::get_cue(play, 4) else { return };
        let next = cue.action as i32;
        if next != self.cue_id {
            match next {
                7 => {
                    self.set_start_pos_rot_from_cue(play, 4);
                    self.action = DEMOSA_ACTION_CREDITS_FADE_IN;
                    self.draw_config = DEMOSA_DRAW_XLU;
                }
                8 => {
                    self.animation_change(play, ANIM_SITTING_1, ANIMMODE_ONCE, -8.0, false);
                    self.action = DEMOSA_ACTION_CREDITS_LOOK_DOWN_AT_DARUNIA;
                }
                9 => {
                    self.animation_change(play, ANIM_SITTING_2, ANIMMODE_ONCE, 0.0, false);
                    self.action = DEMOSA_ACTION_CREDITS_LOOK_BACK_UP;
                }
                _ => log::debug!("Demo_Sa_inEnding_Check_DemoMode: There is no such action!!!!!!!!"),
            }
            self.cue_id = next;
        }
    }

    /// `DemoSa_InitBridge`: `gSariaWaitOnBridgeAnim`, her fairy, hidden, sad.
    fn init_bridge(&mut self, play: &mut PlayState) {
        self.init_skel(play, Some(ANIM_WAIT_ON_BRIDGE));
        let pos = self.actor.world_pos;
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ELF, pos, [0; 3], FAIRY_KOKIRI) {
            log::debug!("Demo_Sa's fairy: {e:?}");
        }
        self.action = DEMOSA_ACTION_BRIDGE_INVISIBLE;
        self.draw_config = DEMOSA_DRAW_NOTHING;
        self.actor.shape_shadow_alpha = 0;
        self.set_eyes(SARIA_EYE_SAD);
        self.set_mouth(SARIA_MOUTH_CLOSED);
    }

    /// `DemoSa_Blink`: not called on the bridge.
    pub fn blink(&mut self, play: &mut PlayState) {
        // DECR(*blinkTimer) == 0: 0 when it was 0, else the decremented value.
        let decr = if self.blink_timer == 0 {
            0
        } else {
            self.blink_timer -= 1;
            self.blink_timer
        };
        if decr == 0 {
            // Rand_S16Offset(0x3C, 0x3C).
            self.blink_timer = (play.rand.zero_one() * 60.0) as i16 + 0x3C;
        }
        self.eye_index = self.blink_timer;
        if self.eye_index >= SARIA_EYE_SURPRISED {
            self.eye_index = SARIA_EYE_OPEN;
        }
    }

    fn set_eyes(&mut self, eye: i16) {
        self.eye_index = eye;
    }

    fn set_mouth(&mut self, mouth: i16) {
        self.mouth_index = mouth;
    }

    /// `DemoSa_UpdateBgCheckInfo`.
    fn update_bg_check_info(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    /// `DemoSa_UpdateSkelAnime`.
    fn update_skel_anime(&mut self) -> bool {
        self.skel.update()
    }

    /// `DemoSa_GetCue`.
    fn get_cue(play: &PlayState, channel: usize) -> Option<CsCmdActorCue> {
        if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions.get(channel).copied().flatten() } else { None }
    }

    /// `DemoSa_CheckForCue`.
    pub fn check_for_cue(play: &PlayState, cue_id: u16, channel: usize) -> bool {
        Self::get_cue(play, channel).is_some_and(|c| c.action == cue_id)
    }

    /// `DemoSa_CheckForNoCue`.
    pub fn check_for_no_cue(play: &PlayState, cue_id: u16, channel: usize) -> bool {
        Self::get_cue(play, channel).is_some_and(|c| c.action != cue_id)
    }

    /// `DemoSa_SetStartPosRotFromCue`.
    fn set_start_pos_rot_from_cue(&mut self, play: &PlayState, channel: usize) {
        if let Some(cue) = Self::get_cue(play, channel) {
            self.actor.world_pos = Vec3::new(cue.start_pos.x as f32, cue.start_pos.y as f32, cue.start_pos.z as f32);
            self.actor.world_rot.y = cue.rot[1];
            self.actor.shape_rot.y = cue.rot[1];
        }
    }

    /// `DemoSa_AnimationChange`: from the start (or, reversed, from the end) at speed 1.
    fn animation_change(&mut self, play: &PlayState, name: &str, mode: u8, morph_frames: f32, play_reversed: bool) {
        let Some(a) = self.anim(play, name) else { return };
        let frame_count = a.last_frame();
        let (start, end, speed) = if !play_reversed { (0.0, frame_count, 1.0) } else { (frame_count, 0.0, -1.0) };
        self.skel.change(a, speed, start, end, mode, morph_frames);
    }

    /// `DemoSa_CsBridge_Fade`, `DemoSa_Credits_FadeIn` (the same): in over `kREG(17) + 10` frames.
    fn cs_bridge_fade(&mut self) {
        self.fade_timer += 1.0;
        let fade_duration = KREG_17 + 10.0;
        let a = if fade_duration <= self.fade_timer { 255 } else { ((self.fade_timer / fade_duration) * 255.0) as i32 };
        self.alpha = a;
        self.actor.shape_shadow_alpha = a as u8;
    }

    /// `DemoSa_CsBridge_StillHidden`.
    fn cs_bridge_still_hidden(&mut self) {
        self.action = DEMOSA_ACTION_BRIDGE_INVISIBLE;
        self.draw_config = DEMOSA_DRAW_NOTHING;
        self.actor.shape_shadow_alpha = 0;
    }

    /// `DemoSa_CsBridge_LookAtLink`: from hidden (the last cue 4), placed by the cue and faded in;
    /// else at once, `gSariaWaitOnBridgeAnim` looping.
    fn cs_bridge_look_at_link(&mut self, play: &PlayState) {
        if self.cue_id == 4 {
            self.set_start_pos_rot_from_cue(play, 1);
            self.action = DEMOSA_ACTION_BRIDGE_FADE_IN;
            self.draw_config = DEMOSA_DRAW_XLU;
            self.is_holding_ocarina = false;
            self.actor.shape_shadow_alpha = 0;
        } else {
            self.animation_change(play, ANIM_WAIT_ON_BRIDGE, ANIMMODE_LOOP, 0.0, false);
            self.action = DEMOSA_ACTION_BRIDGE_LOOKING_SAD;
            self.draw_config = DEMOSA_DRAW_OPA;
            self.is_holding_ocarina = false;
            self.actor.shape_shadow_alpha = 255;
        }
        self.set_eyes(SARIA_EYE_SAD);
    }

    /// `DemoSa_CsBridge_CheckFadeFinished`.
    fn cs_bridge_check_fade_finished(&mut self) {
        if self.fade_timer >= KREG_17 + 10.0 {
            self.action = DEMOSA_ACTION_BRIDGE_LOOKING_SAD;
            self.draw_config = DEMOSA_DRAW_OPA;
            self.is_holding_ocarina = false;
            self.actor.shape_shadow_alpha = 255;
        }
    }

    /// `DemoSa_CsBridge_ClutchOcarina`.
    fn cs_bridge_clutch_ocarina(&mut self, play: &PlayState) {
        self.animation_change(play, ANIM_HOLD_OCARINA, ANIMMODE_LOOP, 0.0, false);
        self.action = DEMOSA_ACTION_BRIDGE_CLUTCH_OCARINA;
        self.draw_config = DEMOSA_DRAW_OPA;
        self.is_holding_ocarina = true;
        self.actor.shape_shadow_alpha = 255;
        self.set_eyes(SARIA_EYE_CLOSED);
    }

    /// `DemoSa_CsBridge_GiveOcarina`.
    fn cs_bridge_give_ocarina(&mut self, play: &PlayState) {
        self.animation_change(play, ANIM_GIVE_LINK_OCARINA, ANIMMODE_ONCE, -8.0, false);
        self.action = DEMOSA_ACTION_BRIDGE_GIVE_OCARINA;
        self.draw_config = DEMOSA_DRAW_OPA;
        self.is_holding_ocarina = true;
        self.actor.shape_shadow_alpha = 255;
    }

    /// `DemoSa_CsBridge_HoldOutOcarina`.
    fn cs_bridge_hold_out_ocarina(&mut self, play: &PlayState, anim_finished: bool) {
        if anim_finished {
            self.animation_change(play, ANIM_HOLD_OUT_OCARINA, ANIMMODE_LOOP, 0.0, false);
        }
    }

    /// `DemoSa_CsBridge_CheckNextAction`: a new cue on channel 1.
    fn cs_bridge_check_next_action(&mut self, play: &PlayState) {
        let Some(cue) = Self::get_cue(play, 1) else { return };
        let next = cue.action as i32;
        if next != self.cue_id {
            match next {
                4 => self.cs_bridge_still_hidden(),
                12 => self.cs_bridge_look_at_link(play),
                13 => self.cs_bridge_clutch_ocarina(play),
                14 => self.cs_bridge_give_ocarina(play),
                _ => log::debug!("Demo_Sa_inPresent_Check_DemoMode: There is no such action!!!!!!!!"),
            }
            self.cue_id = next;
        }
    }
}

impl ActorImpl for DemoSa {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DemoSa_Update`: the action (`sActionFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            // DemoSa_Action_SetupForestMedallionCs.
            DEMOSA_ACTION_SETUP_FOREST_MEDALLION_CS => self.cs_forest_medallion_check_cutscene(play),
            // DemoSa_Action_AwaitBlueWarp.
            DEMOSA_ACTION_AWAIT_BLUE_WARP => self.cs_forest_medallion_check_blue_warp(play),
            // DemoSa_Action_RiseThroughBlueWarp (DemoSa_CsForestMedallion_Rise).
            DEMOSA_ACTION_RISE_THROUGH_BLUE_WARP => {
                self.actor.shape_y_offset += 250.0 / 3.0;
                self.update_skel_anime();
                self.cs_forest_medallion_end_rise();
            }
            // DemoSa_Action_ChamberOfSagesDialog.
            DEMOSA_ACTION_CHAMBER_OF_SAGES_DIALOG => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.cs_forest_medallion_check_start_raising_arms(play);
            }
            // DemoSa_Action_RaiseArmsForMedallion.
            DEMOSA_ACTION_RAISE_ARMS_FOR_MEDALLION => {
                self.update_bg_check_info(play);
                let done = self.update_skel_anime();
                self.cs_forest_medallion_hold_arms_up(play, done);
            }
            // DemoSa_Action_AwaitMedallion.
            DEMOSA_ACTION_AWAIT_FOREST_MEDALLION => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.cs_forest_medallion_check_medallion_should_spawn(play);
            }
            // DemoSa_Action_EndMedallionCs.
            DEMOSA_ACTION_END_MEDALLION_CS => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
            }
            // DemoSa_Action_SageInvisible.
            DEMOSA_ACTION_SAGE_INVISIBLE => {
                self.sage_magic_check_fade_in(play);
                self.func_8098e554(play);
            }
            // DemoSa_Action_SageFade.
            DEMOSA_ACTION_SAGE_FADE => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.blink(play);
                self.sage_magic_fade(play);
                self.func_8098e554(play);
            }
            // DemoSa_Action_AwaitLightBall.
            DEMOSA_ACTION_AWAIT_LIGHT_BALL => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.sage_magic_lower_eyes();
                self.sage_magic_check_fade_out(play);
                self.func_8098e554(play);
            }
            // DemoSa_Action_Unused.
            DEMOSA_ACTION_UNUSED => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.blink(play);
            }
            // DemoSa_Action_CreditsInvisible.
            DEMOSA_ACTION_CREDITS_INVISIBLE => self.credits_next_action(play),
            // DemoSa_Action_CreditsFadeIn (DemoSa_Credits_FadeIn, _CheckVisibility).
            DEMOSA_ACTION_CREDITS_FADE_IN => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.blink(play);
                self.cs_bridge_fade();
                if self.fade_timer >= KREG_17 + 10.0 {
                    self.action = DEMOSA_ACTION_CREDITS_FACING_FORWARD;
                    self.draw_config = DEMOSA_DRAW_OPA;
                }
            }
            // DemoSa_Action_CreditsFacingForward, DemoSa_Action_CreditsLookDownAtDarunia.
            DEMOSA_ACTION_CREDITS_FACING_FORWARD | DEMOSA_ACTION_CREDITS_LOOK_DOWN_AT_DARUNIA => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.blink(play);
                self.credits_next_action(play);
            }
            // DemoSa_Action_CreditsLookBackUp (DemoSa_Credits_LookForward).
            DEMOSA_ACTION_CREDITS_LOOK_BACK_UP => {
                self.update_bg_check_info(play);
                let done = self.update_skel_anime();
                self.blink(play);
                if done {
                    self.animation_change(play, ANIM_SITTING_3, ANIMMODE_LOOP, 0.0, false);
                    self.action = DEMOSA_ACTION_CREDITS_FACING_FORWARD;
                }
            }
            // DemoSa_Action_BridgeInvisible.
            DEMOSA_ACTION_BRIDGE_INVISIBLE => self.cs_bridge_check_next_action(play),
            // DemoSa_Action_BridgeFadeIn.
            DEMOSA_ACTION_BRIDGE_FADE_IN => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.cs_bridge_fade();
                self.cs_bridge_check_fade_finished();
            }
            // DemoSa_Action_BridgeLookingSad, DemoSa_Action_BridgeClutchOcarina.
            DEMOSA_ACTION_BRIDGE_LOOKING_SAD | DEMOSA_ACTION_BRIDGE_CLUTCH_OCARINA => {
                self.update_bg_check_info(play);
                self.update_skel_anime();
                self.cs_bridge_check_next_action(play);
            }
            // DemoSa_Action_BridgeGiveOcarina.
            DEMOSA_ACTION_BRIDGE_GIVE_OCARINA => {
                self.update_bg_check_info(play);
                let done = self.update_skel_anime();
                self.cs_bridge_hold_out_ocarina(play, done);
                self.cs_bridge_check_next_action(play);
            }
            _ => log::error!("Demo_Sa: The main mode is wrong!!!!!!!!!!!!!!!!!!!!!!!!!"),
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.draw_config as u32, self.eye_index as u32, self.mouth_index as u32, self.is_holding_ocarina as u32];
        rs.values = vec![self.alpha as f32];
        rs
    }

    /// `DemoSa_Draw`: by `drawConfig`, nothing, `DemoSa_DrawOpa` (its env alpha 255) or
    /// `DemoSa_DrawXlu` (its alpha), the face's textures and the hand by `isHoldingOcarina`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        if rs.switches.len() < 4 || rs.values.is_empty() {
            return;
        }
        let draw_config = rs.switches[rs::DRAW_CONFIG] as i32;
        if draw_config == DEMOSA_DRAW_NOTHING {
            return;
        }
        let xlu = draw_config == DEMOSA_DRAW_XLU;
        let (eye, mouth, ocarina) = (rs.switches[rs::EYE] as i16, rs.switches[rs::MOUTH] as i16, rs.switches[rs::OCARINA] != 0);
        // The XLU draw has no limb override (SkelAnime_DrawFlex with NULLs).
        let ocarina = ocarina && !xlu;
        if !BAKED.contains(&(eye, mouth, xlu, ocarina)) {
            log::warn!("Demo_Sa: no bake for eye {eye}, mouth {mouth}, {}, ocarina {ocarina}", if xlu { "xlu" } else { "opa" });
            return;
        }
        let alpha = if xlu { rs.values[rs::ALPHA].clamp(0.0, 255.0) as u8 } else { 255 };
        let bones = skeleton.pose(joints);
        let mut sv = SegmentValues::default();
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, alpha]);
        let cmd = DrawCmd {
            mesh: MeshKey::named(keys::bake(&bake_name(eye, mouth, xlu, ocarina))),
            transform: oot_game::play::actor_draw_matrix(rs),
            bones,
            params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() },
        };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
    }

    /// `DemoSa_Destroy`: `SkelAnime_Free`.
    fn destroy(&mut self, _play: &mut PlayState) {}

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
