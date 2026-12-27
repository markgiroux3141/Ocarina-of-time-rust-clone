//! `En_Sa` (`ovl_En_Sa/z_en_sa.c`): Saria.
//!
//! In the original the place, the save and the cutscene say which of four she is (`EnSa_GetType`).
//! Here:
//!
//! - **She stands** (`EnSa_Idle`, `SARIA_TYPE_STANDING`), turning to Link as **`turns`** says: round to
//!   him all the time (Kokiri Forest), or as people do who've nothing else to do (her house). Her arms
//!   and her mouth go with her conversation's boxes (`EnSa_Animate`'s groups), and she keeps her hands
//!   behind her back while **`hands_behind_back`** holds.
//! - **`plays`**: she plays the ocarina, held in her hand, and stops to talk (`EnSa_TalkInForestMeadow`,
//!   `SARIA_TYPE_MEADOW_PLAYING`): with those in front of her only, turning her head. She stays at the
//!   height she's placed at.
//! - **`talks`** is her conversation (`kit_world::conversation`).
//! - **`seen_within`**: she fades out beyond that far from Link (`Actor_UpdateAlphaByDistance`).
//!
//! Her fairy (`En_Elf`, `FAIRY_KOKIRI`) is her child. Drawn as `EnSa_Draw` does: her skeleton
//! (`gSariaSkel`) opaque at full alpha (`func_80034BA0`) and translucent while fading (`func_80034CC4`),
//! her eyes (segments 8 and 9) and mouth (0xA) swapped in per draw by their textures' segments
//! (`DrawParams::texture_images`), her head and torso turned (`EnSa_OverrideLimbDraw`), her right hand
//! holding the ocarina (`gSariaRightHandAndOcarinaDL`), the focus 400 along her head
//! (`EnSa_PostLimbDraw`); from four bakes (pass and hand, docs/adr/0012-actor-bakes.md). The circle
//! shadow (12, at her alpha) is the shape's.
//!
//! Her two cutscenes, the greeting in Kokiri Forest and the song in the Sacred Forest Meadow, aren't
//! here yet.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SegmentValues, SourceImage};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use kit_project::{Act, Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_UPDATE_DURING_OCARINA, Actor, UPDBGCHECKINFO_FLAG_2};
use kit_world::actor_ctx::{ACTORCAT_NPC, ActorImpl};
use kit_world::collision_check::*;
use kit_world::conversation::{TALKED, Talking};
use kit_world::npc::{NpcTrack, actor_update_alpha_by_distance, track_point};
use kit_world::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::skelanime_std::*;
use kit_world::things::{Thing, ThingKind};

use crate::en_elf::{ACTOR_EN_ELF, FAIRY_KOKIRI};

/// `ACTOR_EN_SA` (`actor_table.h`: 0x0146).
pub const ACTOR_EN_SA: i16 = 0x0146;
/// `OBJECT_SA` (`object_table.h`).
pub const OBJECT: &str = "object_sa";

/// Her arms' gestures, by `EnSaAnimGroup`, and her mouth's.
const ARMS: [(&str, u8); 7] = [
    ("hand_out", ENSA_ANIMGROUP_EXTEND_RIGHT_HAND),
    ("hands_to_face", ENSA_ANIMGROUP_HANDS_TO_FACE),
    ("hands_from_behind", ENSA_ANIMGROUP_HANDS_OUT_FROM_BEHIND_BACK),
    ("startled", ENSA_ANIMGROUP_HANDS_OUT_FROM_BEHIND_BACK),
    ("hands_on_hips", ENSA_ANIMGROUP_HANDS_ON_HIPS),
    ("hands_off_hips", ENSA_ANIMGROUP_HANDS_OFF_HIPS),
    ("hand_to_chest", ENSA_ANIMGROUP_HAND_TO_CHEST),
];
const MOUTHS: [(&str, i16); 4] = [("smile", SARIA_MOUTH_SMILING_OPEN), ("frown", SARIA_MOUTH_FROWNING), ("gasp", SARIA_MOUTH_SURPRISED), ("close_mouth", SARIA_MOUTH_CLOSED2)];

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "people/saria",
        about: "Saria",
        settings: &[
            Setting::new("talks", Kind::Talk, "what she says"),
            Setting::new("turns", Kind::Choice(&["always", "now_and_then"]), "always: she turns to Link wherever he goes; now_and_then: she looks at him, and round to him, as she likes"),
            Setting::new("plays", Kind::YesNo(false), "she plays the ocarina, and stops to talk to a Link in front of her; she stays at the height she's placed at, as on a stump"),
            Setting::new("hands_behind_back", Kind::When, "she stands with her hands behind her back while this holds"),
            Setting::new("seen_within", Kind::Number(0.0, 5000.0, Some(0.0)), "she fades away when Link is further than this; 0: she never does"),
            Setting::new("fairy", Kind::YesNo(true), "her fairy is with her"),
            REMEMBERED,
        ],
        facts: &[Fact::new(TALKED, "Link has heard her out")],
        acts: &[
            Act::gesture("hand_out", "her right hand held out to Link"),
            Act::gesture("hands_to_face", "her hands to her face, and down"),
            Act::gesture("hands_from_behind", "her hands out from behind her back, if that's where they are"),
            Act::gesture("startled", "the same, with her mouth open in surprise"),
            Act::gesture("hands_on_hips", "her hands on her hips"),
            Act::gesture("hands_off_hips", "from that to her sides"),
            Act::gesture("hand_to_chest", "her hand to her chest"),
            Act::gesture("smile", "her mouth open in a smile"),
            Act::gesture("frown", "her mouth in a frown"),
            Act::gesture("gasp", "her mouth open in surprise"),
            Act::gesture("close_mouth", "her mouth as it is"),
        ],
    },
    id: ACTOR_EN_SA,
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_UPDATE_DURING_OCARINA,
    object: OBJECT,
    needs: &[],
    look: 0,
    init: EnSa::init,
}];

/// `SariaEyes`.
pub const SARIA_EYE_OPEN: i16 = 0;
pub const SARIA_EYE_HALF: i16 = 1;
pub const SARIA_EYE_CLOSED: i16 = 2;
pub const SARIA_EYE_SURPRISED: i16 = 3;
pub const SARIA_EYE_SAD: i16 = 4;
/// `SariaMouth`.
pub const SARIA_MOUTH_CLOSED2: i16 = 0;
pub const SARIA_MOUTH_SMILING_OPEN: i16 = 1;
pub const SARIA_MOUTH_FROWNING: i16 = 2;
pub const SARIA_MOUTH_SURPRISED: i16 = 3;
pub const SARIA_MOUTH_CLOSED: i16 = 4;

/// `NpcTalkState` (`actor.h`).
const NPC_TALK_STATE_IDLE: i16 = 0;
/// `NpcTrackingMode` (`actor.h`).
const NPC_TRACKING_PLAYER_AUTO_TURN: i16 = 0;
const NPC_TRACKING_NONE: i16 = 1;
const NPC_TRACKING_HEAD: i16 = 3;
const NPC_TRACKING_FULL_BODY: i16 = 4;

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 46, y_shift: 0, pos: [0; 3] },
};

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 0, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

// The animations the code compares `skelAnime.animation` with.
const ANIM_WAIT_ARMS_TO_SIDE: &str = "gSariaWaitArmsToSideAnim";
const ANIM_PLAYING_OCARINA: &str = "gSariaPlayingOcarinaAnim";
const ANIM_STOP_PLAYING_OCARINA: &str = "gSariaStopPlayingOcarinaAnim";
const ANIM_OCARINA_TO_MOUTH: &str = "gSariaOcarinaToMouthAnim";
const ANIM_HANDS_BEHIND_BACK_WAIT: &str = "gSariaHandsBehindBackWaitAnim";

/// `EnSaAnimation1`.
pub const ENSA_ANIM1_WAIT_ARMS_TO_SIDE: usize = 0;
pub const ENSA_ANIM1_LOOK_UP_ARMS_EXTENDED: usize = 1;
pub const ENSA_ANIM1_WAVE: usize = 2;
pub const ENSA_ANIM1_RUN: usize = 3;
pub const ENSA_ANIM1_MOVE_ARMS_TO_SIDE: usize = 4;
pub const ENSA_ANIM1_LOOK_OVER_SHOULDER: usize = 5;
pub const ENSA_ANIM1_PLAYING_OCARINA: usize = 6;
pub const ENSA_ANIM1_STOP_PLAYING_OCARINA: usize = 7;
pub const ENSA_ANIM1_OCARINA_TO_MOUTH: usize = 8;
pub const ENSA_ANIM1_LINK_LEARNED_SARIAS_SONG: usize = 9;
pub const ENSA_ANIM1_RETURN_TO_OCARINA: usize = 10;
pub const ENSA_ANIM1_START_PLAYING_OCARINA: usize = 11;

/// `sAnimationInfo1` (`AnimationFrameCountInfo`): animation, (frame count: unused by
/// `EnSa_ChangeAnim`), mode, morph frames.
const ANIMATION_INFO1: [(&str, f32, u8, f32); 12] = [
    (ANIM_WAIT_ARMS_TO_SIDE, 1.0, ANIMMODE_LOOP, 0.0),
    ("gSariaLookUpArmExtendedAnim", 1.0, ANIMMODE_ONCE, -10.0),
    ("gSariaWaveAnim", 1.0, ANIMMODE_LOOP, -10.0),
    ("gSariaRunAnim", 1.0, ANIMMODE_LOOP, -10.0),
    (ANIM_WAIT_ARMS_TO_SIDE, 1.0, ANIMMODE_LOOP, -10.0),
    ("gSariaLookOverShoulderAnim", 1.0, ANIMMODE_LOOP, -10.0),
    (ANIM_PLAYING_OCARINA, 1.0, ANIMMODE_LOOP, -10.0),
    (ANIM_STOP_PLAYING_OCARINA, 1.0, ANIMMODE_ONCE, -10.0),
    (ANIM_OCARINA_TO_MOUTH, 1.0, ANIMMODE_ONCE, -10.0),
    ("gSariaLinkLearnedSariasSongAnim", 1.0, ANIMMODE_ONCE, -10.0),
    ("gSariaReturnToOcarinaAnim", 1.0, ANIMMODE_ONCE, -10.0),
    (ANIM_PLAYING_OCARINA, 1.0, ANIMMODE_LOOP, 0.0),
];

/// `EnSaAnimation2`.
pub const ENSA_ANIM2_TRANS_HANDS_SIDE_CHEST_SIDE: usize = 0;
pub const ENSA_ANIM2_TRANS_HANDS_SIDE_TO_BACK: usize = 1;
pub const ENSA_ANIM2_RIGHT_ARM_EXTENDED_WAIT: usize = 2;
pub const ENSA_ANIM2_HANDS_OUT: usize = 3;
pub const ENSA_ANIM2_STAND_HANDS_ON_HIPS: usize = 4;
pub const ENSA_ANIM2_EXTEND_RIGHT_ARM: usize = 5;
pub const ENSA_ANIM2_TRANS_HANDS_SIDE_TO_HIPS: usize = 6;
pub const ENSA_ANIM2_BEHIND_BACK_WAIT: usize = 7;
pub const ENSA_ANIM2_HANDS_ON_FACE: usize = 8;
pub const ENSA_ANIM2_WAIT_ARMS_TO_SIDE: usize = 9;

/// `sAnimationInfo2` (`AnimationInfo`): animation, speed, start, end, mode, morph frames.
const ANIMATION_INFO2: [(&str, f32, f32, f32, u8, f32); 10] = [
    ("gSariaTransitionHandsSideToChestToSideAnim", 1.0, 0.0, -1.0, ANIMMODE_ONCE, -1.0),
    ("gSariaTransitionHandsSideToBackAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -4.0),
    ("gSariaRightArmExtendedWaitAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -1.0),
    ("gSariaHandsOutAnim", 1.0, 0.0, -1.0, ANIMMODE_ONCE, -1.0),
    ("gSariaStandHandsOnHipsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -1.0),
    ("gSariaExtendRightArmAnim", 1.0, 0.0, -1.0, ANIMMODE_ONCE, -1.0),
    ("gSariaTransitionHandsSideToHipsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -1.0),
    (ANIM_HANDS_BEHIND_BACK_WAIT, 1.0, 0.0, -1.0, ANIMMODE_LOOP, -1.0),
    ("gSariaHandsOnFaceAnim", 1.0, 0.0, -1.0, ANIMMODE_ONCE, -1.0),
    (ANIM_WAIT_ARMS_TO_SIDE, 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
];

/// `EnSaAnimGroup`.
pub const ENSA_ANIMGROUP_NONE: u8 = 0;
pub const ENSA_ANIMGROUP_EXTEND_RIGHT_HAND: u8 = 1;
pub const ENSA_ANIMGROUP_HANDS_TO_FACE: u8 = 2;
pub const ENSA_ANIMGROUP_HANDS_BEHIND_BACK: u8 = 3;
pub const ENSA_ANIMGROUP_HANDS_OUT_FROM_BEHIND_BACK: u8 = 4;
pub const ENSA_ANIMGROUP_HANDS_ON_HIPS: u8 = 5;
pub const ENSA_ANIMGROUP_HANDS_OFF_HIPS: u8 = 6;
pub const ENSA_ANIMGROUP_HAND_TO_CHEST: u8 = 7;

/// The limbs `EnSa_OverrideLimbDraw` and `EnSa_PostLimbDraw` name (`object_sa.xml`, 1-based as
/// `limbIndex`): the right chest (the torso's turn), the right hand (the ocarina's), the head.
const SARIA_LIMB_RIGHT_CHEST: usize = 9;
const SARIA_LIMB_RIGHT_HAND: usize = 15;
const SARIA_LIMB_HEAD: usize = 16;

/// `EnSa_Draw`'s `eyeTextures` and `mouthTextures`.
const EYE_TEXTURES: [&str; 5] = ["gSariaEyeOpenTex", "gSariaEyeHalfTex", "gSariaEyeClosedTex", "gSariaEyeSuprisedTex", "gSariaEyeSadTex"];
const MOUTH_TEXTURES: [&str; 5] = ["gSariaMouthClosed2Tex", "gSariaMouthSmilingOpenTex", "gSariaMouthFrowningTex", "gSariaMouthSuprisedTex", "gSariaMouthClosedTex"];
/// The segments `EnSa_Draw` binds: the right eye (8), the left eye (9), the mouth (0xA); a draw
/// puts its textures in the bake's place by these addresses. The bake binds each to a different
/// texture so the draw can tell them apart.
const SEG_RIGHT_EYE: u32 = 0x0800_0000;
const SEG_LEFT_EYE: u32 = 0x0900_0000;
const SEG_MOUTH: u32 = 0x0A00_0000;
/// `gSPSegment(0x0C, ...)`: `func_80034B28`'s empty list (opaque) or `func_80034B54`'s render
/// mode (translucent).
const SEG_RENDER_MODE: u8 = 0x0C;
/// The `gDPSetEnvColor(0, 0, 0, alpha)` of `func_80034BA0` / `func_80034CC4`, as a dynamic
/// colour run before the skeleton.
const SEG_ALPHA: u8 = 0x0E;
/// `func_80034B54`'s `gDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 | Z_UPD)`.
const XLU_RENDER_MODE: (u32, u32) = (0xE200_001C, 0xC810_49F8);

/// The bake of a pass (`xlu`), with the meadow's hand holding the ocarina or not.
pub fn bake_name(xlu: bool, ocarina: bool) -> String {
    format!("En_Sa/{}{}", if xlu { "xlu" } else { "opa" }, if ocarina { "_ocarina" } else { "" })
}

/// The meshes `EnSa_Draw` draws: opaque and translucent, each with and without
/// `gSariaRightHandAndOcarinaDL` on limb 15 (`EnSa_OverrideLimbDraw` in the meadow).
pub fn bakes() -> Vec<MeshBake> {
    let tex = |s: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: s.into() };
    let mut v = Vec::new();
    for xlu in [false, true] {
        for ocarina in [false, true] {
            v.push(MeshBake {
                name: bake_name(xlu, ocarina),
                object: OBJECT.into(),
                segments: vec![
                    (0x08, tex(EYE_TEXTURES[SARIA_EYE_OPEN as usize])),
                    (0x09, tex(EYE_TEXTURES[SARIA_EYE_HALF as usize])),
                    (0x0A, tex(MOUTH_TEXTURES[SARIA_MOUTH_CLOSED2 as usize])),
                    (SEG_RENDER_MODE, BakeSegment::Commands(if xlu { vec![XLU_RENDER_MODE] } else { Vec::new() })),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                ],
                prelude: vec![SEG_ALPHA],
                body: BakeBody::Skeleton {
                    file: OBJECT.into(),
                    symbol: "gSariaSkel".into(),
                    limbs: if ocarina { vec![LimbOverride { limb: (SARIA_LIMB_RIGHT_HAND - 1) as u8, file: OBJECT.into(), symbol: "gSariaRightHandAndOcarinaDL".into() }] } else { Vec::new() },
                },
            });
        }
    }
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnSa_Idle`.
    Idle,
    /// `EnSa_TalkInForestMeadow`.
    TalkInForestMeadow,
}

pub struct EnSa {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub action: Action,
    pub collider: ColliderCylinder,
    /// `interactInfo`: the talk state and the head and torso tracking.
    pub interact_info: NpcTrack,
    thing: Arc<Thing>,
    /// `interactInfo`'s `talkState`, and where her conversation is.
    pub talking: Talking,
    plays: bool,
    seen_within: f32,
    /// `animPhase`: the animation group's step; `animGroup` the group (`EnSa_Animate`).
    pub anim_phase: u8,
    pub anim_group: u8,
    pub blink_timer: i16,
    pub right_eye_index: i16,
    pub left_eye_index: i16,
    pub mouth_index: i16,
    pub alpha: i16,
    animations1: Vec<Anim>,
    animations2: Vec<AnimationInfo>,
    /// The face textures as images, by `EYE_TEXTURES` then `MOUTH_TEXTURES`.
    face: Vec<DrawImage>,
}

/// `DECR`: 0 when it was 0, else the decremented value.
fn decr(x: &mut i16) -> i16 {
    if *x == 0 {
        0
    } else {
        *x -= 1;
        *x
    }
}

fn player_pos(play: &PlayState) -> Option<Vec3> {
    play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos)
}

impl EnSa {
    /// `EnSa_Init`.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let Some(assets) = play.assets.clone() else {
            let mut a = actor;
            a.kill();
            return kit_world::spawn::Placeholder::init(a, play);
        };
        let loaded = (|| -> anyhow::Result<_> {
            let skeleton = assets.skeleton(OBJECT, "gSariaSkel")?;
            let animations1 = ANIMATION_INFO1.iter().map(|&(name, ..)| assets.animation(OBJECT, name)).collect::<anyhow::Result<Vec<_>>>()?;
            let animations2 = ANIMATION_INFO2
                .iter()
                .map(|&(name, play_speed, start_frame, frame_count, mode, morph_frames)| assets.animation(OBJECT, name).map(|animation| AnimationInfo { animation, play_speed, start_frame, frame_count, mode, morph_frames }))
                .collect::<anyhow::Result<Vec<_>>>()?;
            let mut face = Vec::new();
            for s in EYE_TEXTURES.iter().chain(MOUTH_TEXTURES.iter()) {
                let t = assets.pack.texture(OBJECT, s)?;
                face.push(DrawImage { width: t.width, height: t.height, rgba: t.rgba.clone().into() });
            }
            Ok((skeleton, animations1, animations2, face))
        })();
        let (skeleton, animations1, animations2, face) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Sa: {e:#}");
                let mut a = actor;
                a.kill();
                return kit_world::spawn::Placeholder::init(a, play);
            }
        };
        let mut this = EnSa {
            actor,
            // SkelAnime_InitFlex(.., &gSariaSkel, NULL, jointTable, morphTable, 17).
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), None),
            skeleton,
            action: Action::Idle,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            interact_info: NpcTrack::default(),
            talking: Talking::new(&thing, "talks"),
            plays: thing.settings.yes("plays"),
            seen_within: thing.settings.number("seen_within").unwrap_or_default(),
            thing,
            anim_phase: 0,
            anim_group: ENSA_ANIMGROUP_NONE,
            blink_timer: 0,
            right_eye_index: SARIA_EYE_OPEN,
            left_eye_index: SARIA_EYE_OPEN,
            mouth_index: SARIA_MOUTH_CLOSED2,
            alpha: 0,
            animations1,
            animations2,
            face,
        };
        this.actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, 12.0);
        // Collider_SetCylinder (sCylinderInit, above), CollisionCheck_SetInfo2.
        this.actor.col_chk_info.set_info2(None, &COL_CHK_INFO_INIT);

        this.change_anim(if this.plays { ENSA_ANIM1_START_PLAYING_OCARINA } else { ENSA_ANIM1_WAIT_ARMS_TO_SIDE });
        if !this.plays {
            this.actor.gravity = -1.0;
        }

        this.actor.scale = Vec3::splat(0.01);
        // attentionRangeType = ATTENTION_RANGE_6.
        this.actor.target_mode = 6;
        this.interact_info.talk_state = NPC_TALK_STATE_IDLE;
        this.alpha = 255;
        let pos = this.actor.world_pos;
        if this.thing.settings.yes("fairy")
            && let Err(e) = play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_ELF, pos, [0; 3], FAIRY_KOKIRI)
        {
            log::debug!("En_Sa's fairy: {e:?}");
        }
        Box::new(this)
    }

    /// `EnSa_ChangeAnim`: `sAnimationInfo1[index]` from its first frame to its last at speed 1.
    fn change_anim(&mut self, index: usize) {
        let Some(&(_, _, mode, morph_frames)) = ANIMATION_INFO1.get(index) else {
            log::debug!("En_Sa: no sAnimationInfo1[{index}]");
            return;
        };
        let a = self.animations1[index].clone();
        let last = a.last_frame();
        self.skel.change(a, 1.0, 0.0, last, mode, morph_frames);
    }

    /// `Animation_ChangeByInfo(&skelAnime, sAnimationInfo2, index)`.
    fn change_anim2(&mut self, index: usize) {
        if let Some(info) = self.animations2.get(index) {
            self.skel.change_by_info(info);
        }
    }

    fn anim(&self, index: usize) -> Anim {
        self.animations1[index].clone()
    }

    /// `EnSa_ReverseAnimation`: the animation played backwards from its end; returns its old
    /// start.
    fn reverse_animation(&mut self) -> f32 {
        let s = &mut self.skel;
        let end_frame = s.end_frame;
        let start_frame = s.start_frame;
        s.start_frame = end_frame;
        s.cur_frame = end_frame;
        s.end_frame = start_frame;
        s.play_speed = -1.0;
        start_frame
    }

    /// An animation group's steps: at phase 0 `first` (backwards if `reversed`), falling through
    /// to phase 1, where at its end frame `then`.
    fn anim_group_step(&mut self, first: usize, reversed: bool, then: usize) {
        if self.anim_phase == 0 {
            self.change_anim2(first);
            if reversed {
                self.reverse_animation();
            }
            self.anim_phase += 1;
        }
        if self.anim_phase == 1 && self.skel.on_frame(self.skel.end_frame) {
            self.change_anim2(then);
            self.anim_phase += 1;
        }
    }

    /// `EnSa_ExtendRightHand`.
    fn extend_right_hand(&mut self) {
        self.anim_group_step(ENSA_ANIM2_HANDS_OUT, false, ENSA_ANIM2_RIGHT_ARM_EXTENDED_WAIT);
    }

    /// `EnSa_HandsToFace`.
    fn hands_to_face(&mut self) {
        self.anim_group_step(ENSA_ANIM2_HANDS_ON_FACE, false, ENSA_ANIM2_WAIT_ARMS_TO_SIDE);
    }

    /// `EnSa_HandsBehindBack`.
    fn hands_behind_back(&mut self) {
        self.anim_group_step(ENSA_ANIM2_TRANS_HANDS_SIDE_TO_BACK, false, ENSA_ANIM2_BEHIND_BACK_WAIT);
    }

    /// `EnSa_HandsOutFromBehindBack`.
    fn hands_out_from_behind_back(&mut self) {
        self.anim_group_step(ENSA_ANIM2_TRANS_HANDS_SIDE_TO_BACK, true, ENSA_ANIM2_WAIT_ARMS_TO_SIDE);
    }

    /// `EnSa_HandsOnHips`.
    fn hands_on_hips(&mut self) {
        self.anim_group_step(ENSA_ANIM2_TRANS_HANDS_SIDE_TO_HIPS, false, ENSA_ANIM2_STAND_HANDS_ON_HIPS);
    }

    /// `EnSa_HandsOffHips`.
    fn hands_off_hips(&mut self) {
        self.anim_group_step(ENSA_ANIM2_TRANS_HANDS_SIDE_TO_HIPS, true, ENSA_ANIM2_WAIT_ARMS_TO_SIDE);
    }

    /// `EnSa_HandToChest`.
    fn hand_to_chest(&mut self) {
        self.anim_group_step(ENSA_ANIM2_EXTEND_RIGHT_ARM, false, ENSA_ANIM2_TRANS_HANDS_SIDE_CHEST_SIDE);
    }

    /// `EnSa_SetAnimGroup`.
    fn set_anim_group(&mut self, anim_group: u8) {
        self.anim_group = anim_group;
        self.anim_phase = 0;
    }

    /// `EnSa_Animate`.
    fn animate(&mut self) {
        match self.anim_group {
            ENSA_ANIMGROUP_EXTEND_RIGHT_HAND => self.extend_right_hand(),
            ENSA_ANIMGROUP_HANDS_TO_FACE => self.hands_to_face(),
            ENSA_ANIMGROUP_HANDS_BEHIND_BACK => self.hands_behind_back(),
            ENSA_ANIMGROUP_HANDS_OUT_FROM_BEHIND_BACK => self.hands_out_from_behind_back(),
            ENSA_ANIMGROUP_HANDS_ON_HIPS => self.hands_on_hips(),
            ENSA_ANIMGROUP_HANDS_OFF_HIPS => self.hands_off_hips(),
            ENSA_ANIMGROUP_HAND_TO_CHEST => self.hand_to_chest(),
            _ => {}
        }
    }

    /// `EnSa_UpdateTalking`: `Npc_UpdateTalking` within her radius and 30 (playing, only
    /// while she faces Link within 0x1555, or already talking).
    fn update_talking(&mut self, play: &mut PlayState) {
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if !self.plays || (yaw_diff as i32).abs() < 0x1555 || self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
            let range = self.collider.dim.radius as f32 + 30.0;
            let thing = self.thing.clone();
            self.talking.update(play, &mut self.actor, &thing, range);
            self.interact_info.talk_state = self.talking.state as i16;
        }
    }

    /// `EnSa_UpdateTrackingMode`: her head on Link and her body too, but not while she plays the ocarina.
    fn update_tracking_mode(&mut self, play: &mut PlayState) {
        let still = self.skel.is(ANIM_PLAYING_OCARINA) || (self.action == Action::Idle && self.skel.is(ANIM_STOP_PLAYING_OCARINA));
        let tracking_mode = match () {
            _ if self.plays => if still { NPC_TRACKING_NONE } else { NPC_TRACKING_HEAD },
            _ if self.thing.settings.choice("turns") == 0 => NPC_TRACKING_FULL_BODY,
            _ => NPC_TRACKING_PLAYER_AUTO_TURN,
        };
        self.interact_info.target = player_pos(play).unwrap_or(self.actor.world_pos);
        self.interact_info.eye_height = 4.0;
        let mut t = self.interact_info;
        track_point(play, &mut self.actor, &mut t, 2, tracking_mode);
        self.interact_info = t;
    }

    /// `EnSa_EyesStayClosed`: her eyes held shut while she plays (or raises) the ocarina, not
    /// talking (the blink timer held at 0).
    fn eyes_stay_closed(&mut self) -> bool {
        if !self.skel.is(ANIM_PLAYING_OCARINA) && !self.skel.is(ANIM_OCARINA_TO_MOUTH) {
            return false;
        }
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
            return false;
        }
        self.blink_timer = 0;
        if self.right_eye_index != SARIA_EYE_CLOSED {
            return false;
        }
        true
    }

    /// `EnSa_Blink`: open, half, closed, then open for 30 to 60 frames.
    fn blink(&mut self, play: &mut PlayState) {
        if !self.eyes_stay_closed() {
            let blink_timer = decr(&mut self.blink_timer);
            if blink_timer == 0 {
                self.right_eye_index += 1;
                if self.right_eye_index < SARIA_EYE_SURPRISED {
                    self.left_eye_index = self.right_eye_index;
                } else {
                    self.blink_timer = play.rand.s16_offset(30, 30);
                    self.left_eye_index = SARIA_EYE_OPEN;
                    self.right_eye_index = self.left_eye_index;
                }
            }
        }
    }

    /// `EnSa_Idle`: her arms and mouth by her conversation's boxes, or her arms behind her back; the
    /// ocarina's stop played back to playing; a talk stops her playing.
    fn idle(&mut self, play: &PlayState) {
        if !self.plays {
            if self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
                for g in self.talking.gestures() {
                    if let Some(m) = MOUTHS.iter().find(|m| m.0 == g) {
                        self.mouth_index = m.1;
                    }
                    let behind = self.anim_group == ENSA_ANIMGROUP_HANDS_BEHIND_BACK;
                    if let Some(a) = ARMS.iter().find(|a| a.0 == g).filter(|a| a.1 != self.anim_group && (behind || a.1 != ENSA_ANIMGROUP_HANDS_OUT_FROM_BEHIND_BACK)) {
                        // `EnSa_SetAnimGroup` (the gestures are the conversation's, borrowed).
                        (self.anim_group, self.anim_phase) = (a.1, 0);
                        if g == "startled" {
                            self.mouth_index = SARIA_MOUTH_SURPRISED;
                        }
                    }
                }
            } else if play.holds(self.thing.settings.when("hands_behind_back")) {
                if self.anim_group != ENSA_ANIMGROUP_HANDS_BEHIND_BACK {
                    self.set_anim_group(ENSA_ANIMGROUP_HANDS_BEHIND_BACK);
                }
            } else {
                self.set_anim_group(ENSA_ANIMGROUP_NONE);
            }
            self.animate();
        }
        if self.skel.is(ANIM_STOP_PLAYING_OCARINA) {
            self.skel.play_speed = -1.0;
            if self.skel.cur_frame as i32 == 0 {
                self.change_anim(ENSA_ANIM1_PLAYING_OCARINA);
            }
        }
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE && self.plays {
            let a = self.anim(ENSA_ANIM1_STOP_PLAYING_OCARINA);
            self.skel.change(a, 1.0, 0.0, 10.0, ANIMMODE_ONCE, -10.0);
            self.action = Action::TalkInForestMeadow;
        }
    }

    /// `EnSa_TalkInForestMeadow`: the talk over, the ocarina's stop played back from frame 10.
    fn talk_in_forest_meadow(&mut self) {
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
            return;
        }
        let a = self.anim(ENSA_ANIM1_STOP_PLAYING_OCARINA);
        self.skel.change(a, 0.0, 10.0, 0.0, ANIMMODE_ONCE, -10.0);
        self.action = Action::Idle;
    }

    /// Her skeleton posed as `EnSa_OverrideLimbDraw` turns it: the head (limb 16) about 900 along
    /// it by the head's turn (x by its yaw, z by its pitch), the right chest (limb 9) by the
    /// torso's (y, then x).
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 3], torso: [i16; 3]) -> Vec<Mat4> {
        let r = binang_to_rad;
        skeleton.pose_override(joints, |limb, _pos, _rot| {
            if limb == SARIA_LIMB_HEAD {
                return Mat4::from_translation(Vec3::new(900.0, 0.0, 0.0)) * Mat4::from_rotation_x(r(head[1])) * Mat4::from_rotation_z(r(head[0])) * Mat4::from_translation(Vec3::new(-900.0, 0.0, 0.0));
            }
            if limb == SARIA_LIMB_RIGHT_CHEST {
                return Mat4::from_rotation_y(r(torso[1])) * Mat4::from_rotation_x(r(torso[0]));
            }
            Mat4::IDENTITY
        })
    }
}

/// Indices into the render state's extras.
mod rs {
    /// `angles`: the head's x, y, z, then the torso's.
    pub const HEAD: usize = 0;
    pub const TORSO: usize = 3;
    /// `values`: the alpha.
    pub const ALPHA: usize = 0;
    /// `switches`: the right eye, the left eye, the mouth.
    pub const RIGHT_EYE: usize = 0;
    pub const LEFT_EYE: usize = 1;
    pub const MOUTH: usize = 2;
}

impl ActorImpl for EnSa {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnSa_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.skel.update();
        if self.skel.is(ANIM_OCARINA_TO_MOUTH) && self.skel.cur_frame >= self.anim(ENSA_ANIM1_OCARINA_TO_MOUTH).last_frame() {
            self.change_anim(ENSA_ANIM1_PLAYING_OCARINA);
        }
        self.alpha = if self.seen_within > 0.0 { actor_update_alpha_by_distance(&mut self.actor, play, self.alpha, self.seen_within) } else { 255 };
        self.actor.shape_shadow_alpha = self.alpha as u8;
        self.actor.update_pos();
        if !self.plays {
            self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        }
        self.blink(play);
        match self.action {
            Action::Idle => self.idle(play),
            Action::TalkInForestMeadow => self.talk_in_forest_meadow(),
        }
        self.update_talking(play);
        self.update_tracking_mode(play);
    }

    /// `EnSa_PostLimbDraw`: the focus 400 along her head (limb 16).
    fn draw_update(&mut self, _play: &mut PlayState) {
        let t = &self.interact_info;
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, t.head, t.torso);
        if let Some(head) = bones.get(SARIA_LIMB_HEAD - 1) {
            let m = actor_draw_matrix(&RenderState::of(&self.actor));
            self.actor.focus_pos = (m * *head).transform_point3(Vec3::new(400.0, 0.0, 0.0));
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        let (h, t) = (self.interact_info.head, self.interact_info.torso);
        rs.angles = vec![h[0], h[1], h[2], t[0], t[1], t[2]];
        rs.values = vec![self.alpha as f32];
        rs.switches = vec![self.right_eye_index.max(0) as u32, self.left_eye_index.max(0) as u32, self.mouth_index.max(0) as u32];
        rs
    }

    /// `EnSa_Draw`: opaque at full alpha (`func_80034BA0`), translucent while fading
    /// (`func_80034CC4`), nothing at 0; the eyes on 8 and 9 and the mouth on 0xA; in the meadow her
    /// right hand holds the ocarina.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        if rs.angles.len() < 6 || rs.values.is_empty() || rs.switches.len() < 3 {
            return;
        }
        let alpha = rs.values[rs::ALPHA] as i32 as i16;
        if alpha == 0 {
            return;
        }

        let a = &rs.angles;
        let bones = Self::pose(&self.skeleton, &joints.rot, [a[rs::HEAD], a[rs::HEAD + 1], a[rs::HEAD + 2]], [a[rs::TORSO], a[rs::TORSO + 1], a[rs::TORSO + 2]]);
        let eye = |i: u32| self.face[(i as usize).min(EYE_TEXTURES.len() - 1)].clone();
        let mouth = self.face[EYE_TEXTURES.len() + (rs.switches[rs::MOUTH] as usize).min(MOUTH_TEXTURES.len() - 1)].clone();
        let texture_images = vec![
            SourceImage { source: SEG_RIGHT_EYE, image: eye(rs.switches[rs::RIGHT_EYE]) },
            SourceImage { source: SEG_LEFT_EYE, image: eye(rs.switches[rs::LEFT_EYE]) },
            SourceImage { source: SEG_MOUTH, image: mouth },
        ];
        let xlu = alpha != 255;
        let ocarina = self.plays;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, alpha.clamp(0, 255) as u8]);
        let cmd = DrawCmd {
            mesh: MeshKey::named(keys::bake(&bake_name(xlu, ocarina))),
            transform: actor_draw_matrix(rs),
            bones,
            params: DrawParams { segments: Some(sv), texture_images, ..Default::default() },
        };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
    }

    /// `EnSa_Destroy`: `Collider_DestroyCylinder`.
    fn destroy(&mut self, _play: &mut PlayState) {}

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
