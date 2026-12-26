//! `Boss_Tw` (`ovl_Boss_Tw/z_boss_tw.c`): Twinrova, the Spirit Temple's boss: the witches Kotake (ice)
//! and Koume (fire) on their brooms, then the one they merge into. Every actor of the fight is of the
//! one kind, its `params` say which: the scene places Twinrova, who hides while the sisters she spawns
//! fight, and shoots the blasts; a beam or a blast that lands spawns the fire or the ice on the ground,
//! and her death the two balls the sisters come back from.
//!
//! The parts: the sisters' fight in `boss_tw_sisters`, the merged one's in `boss_tw_twinrova`, the
//! intro, the merge and the death in `boss_tw_cs`, the blasts, the ground's fire and ice and the balls
//! in `boss_tw_blasts`, the particles (150, shared) in `boss_tw_effects`, every draw in `boss_tw_draw`;
//! here what they share: the kinds, the colliders, the statics, the init and the updates' ends.
//!
//! - **The intro** (`TwinrovaIntroCS`): with Link within 150 of the room's middle, up on the platform;
//!   about 1050 frames, once (a second try begins with the sisters in the air).
//! - **The sisters**: they fly between the four pillars and at random (`FlyTo`, `TurnToPlayer`); from a
//!   pillar one shoots her beam (`ShootBeam`), charged for 70 frames, which follows Link's place then.
//!   It burns or freezes him, or sets the ground on fire or ice for a while. The mirror shield turns it
//!   where he points it: onto the other sister (`HitByBeam`), or her own is a ring and nothing more.
//!   Another shield splits it (`sBeamDivertTimer`, 10 frames). They have no health: four hits between
//!   the two and they merge (`Wait`, Twinrova's).
//! - **Twinrova**: from pillar to pillar (`Fly`, `ArriveAtTarget`, `ChargeBlast`), a blast of fire or
//!   ice from each (`ShootBlast`): three of a kind and then three of the other, at random under 10
//!   health. The mirror shield takes them in: three of a kind and it lets them go for 50 frames where
//!   Link points it, one of the other kind and what it held is lost. That stuns her (`Stun`, 150
//!   frames), and the sword (or 2 for anything else but the hookshot, which pulls Link to her) hurts
//!   her: 24 health, whose last 2 only a sword takes.
//! - **Both** spin away from Link's shots (`Spin`, `unk_A73`).
//! - **The death** (`TwinrovaDeathCS`): the sisters quarrel as they go up to heaven (1190 frames), the
//!   blue warp and the heart container, the room's clear flag.
//!
//! The draws place what the updates read (the focus, the crown, the scepters, where a beam leaves
//! from), let the ice on the ground freeze Link, and count the shield's charge down with its sounds:
//! `draw_update` here.
//!
//! **@bug (game)**s, kept:
//! - the charged shield's direction is made radians by 32678 for 32768 (`BlastFire`, `BlastIce`);
//! - the shooting's end is the fire's animation's last frame, the ice's too (`TwinrovaSetupShootBlast`);
//! - the merged Twinrova struck while she isn't stunned: the hit is read and nothing done
//!   (`TwinrovaUpdate`);
//! - a blast's `twMagic->blastType` is read whether it spawned or not (here 0 then).
//!
//! Left out: the death's counters `D_8094C874` to `D_8094C87E` and
//! `unk_4DC` (set, never read).
//!
//! Placed once: the Spirit Temple's boss room (`SCENE_SPIRIT_TEMPLE_BOSS`), room 3, params 0xFFFF.
//!
//! **Params**: -1 (anything under 100 but 0 and 1): Twinrova, what's placed (2, `TW_TWINROVA`, once
//! she's there). She spawns 0 (`TW_KOTAKE`) and 1 (`TW_KOUME`), the sisters, 100 (`TW_FIRE_BLAST`) and
//! 102 (`TW_ICE_BLAST`), her blasts, and 104 (`TW_DEATHBALL_KOTAKE`) and 105 (`TW_DEATHBALL_KOUME`);
//! a beam or a blast 101 (`TW_FIRE_BLAST_GROUND`) or 103 (`TW_ICE_BLAST_GROUND`). None of those is to be
//! placed.
//! **Flags**: reads the room's clear flag (set: beaten, the warp and the heart container at once) and
//! sets it at the death; reads and sets `EVENTCHKINF_BEGAN_TWINROVA_BATTLE` (0x75: a second try has no
//! intro).

use std::collections::HashMap;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_math::approach_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx_at};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::SfxPos;
use oot_game::audio::{NA_BGM_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};
use oot_game::sys_matrix::{MtxF, rad_to_binang};

use crate::bg_mori::actor_base;
use crate::boss_fd::SubCam;
use crate::boss_goma::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::boss_tw_draw::Drawn;
use crate::boss_tw_effects::{BOSS_TW_EFFECT_COUNT, BossTwEffect};
use crate::door_warp1::WARP_DUNGEON_ADULT;
use crate::player::{BODYPART_MAX, BODYPART_R_HAND, Player, STATE1_22};

/// `ACTOR_BOSS_TW` (`actor_table.h`).
pub const ACTOR_BOSS_TW: i16 = 0x00DC;
pub const OBJECT: &str = "object_tw";

/// `TwinrovaType`.
pub const TW_KOTAKE: i16 = 0x00;
pub const TW_KOUME: i16 = 0x01;
pub const TW_TWINROVA: i16 = 0x02;
pub const TW_FIRE_BLAST: i16 = 0x64;
pub const TW_FIRE_BLAST_GROUND: i16 = 0x65;
pub const TW_ICE_BLAST: i16 = 0x66;
pub const TW_ICE_BLAST_GROUND: i16 = 0x67;
pub const TW_DEATHBALL_KOTAKE: i16 = 0x68;
pub const TW_DEATHBALL_KOUME: i16 = 0x69;

/// `TwWork`: `work[]`'s indices.
pub const CS_TIMER_1: usize = 0;
pub const CS_TIMER_2: usize = 1;
pub const TW_PLLR_IDX: usize = 2;
pub const TAIL_IDX: usize = 3;
pub const BLINK_IDX: usize = 4;
pub const INVINC_TIMER: usize = 5;
pub const FOG_TIMER: usize = 6;
pub const CAN_SHOOT: usize = 7;
pub const UNK_S8: usize = 8;
pub const TW_BLINK_IDX: usize = 9;
pub const YAW_TGT: usize = 10;
pub const PLAYED_CHRG_SFX: usize = 11;
pub const BURN_TMR: usize = 12;
pub const WORK_MAX: usize = 13;

/// `TwFwork`: `workf[]`'s indices.
pub const OUTR_CRWN_TX_X1: usize = 0;
pub const OUTR_CRWN_TX_X2: usize = 1;
pub const INNR_CRWN_TX_X1: usize = 2;
pub const INNR_CRWN_TX_X2: usize = 3;
pub const OUTR_CRWN_TX_Y1: usize = 4;
pub const OUTR_CRWN_TX_Y2: usize = 5;
pub const INNR_CRWN_TX_Y1: usize = 6;
pub const INNR_CRWN_TX_Y2: usize = 7;
pub const ANIM_SW_TGT: usize = 8;
/// Kotake's halo's alpha on the ground's ice; Koume's flame's on the fire (`KM_GD_FLM_A`); Twinrova's
/// angle in the merge.
pub const UNK_F9: usize = 9;
pub const KM_GD_FLM_A: usize = 9;
/// A blast's alpha (`TAIL_ALPHA`); Koume's smoke's (`KM_GD_SMOKE_A`); the merge's turn a frame.
pub const UNK_F10: usize = 10;
pub const TAIL_ALPHA: usize = 10;
pub const KM_GD_SMOKE_A: usize = 10;
/// Kotake's ice's alpha; Koume's scorch's (`KM_GRND_CRTR_A`); the merge's radius.
pub const UNK_F11: usize = 11;
pub const KM_GRND_CRTR_A: usize = 11;
/// Kotake's ice's scale; Koume's flame's (`KM_GD_FLM_SCL`); Twinrova's jets'.
pub const UNK_F12: usize = 12;
pub const KM_GD_FLM_SCL: usize = 12;
/// Koume's scorch's scale (`KM_GD_CRTR_SCL`); the death's turn since the last whoosh.
pub const UNK_F13: usize = 13;
pub const KM_GD_CRTR_SCL: usize = 13;
/// The ice's shine: its alpha's factor, its angle, its scroll.
pub const UNK_F14: usize = 14;
pub const UNK_F15: usize = 15;
pub const UNK_F16: usize = 16;
/// The halos' scale, heaven's light's alpha, its circle's scale.
pub const UNK_F17: usize = 17;
pub const UNK_F18: usize = 18;
pub const UNK_F19: usize = 19;
pub const FWORK_MAX: usize = 20;

/// `NAVI_ENEMY_TWINROVA_*` (`actor.h`).
pub const NAVI_ENEMY_TWINROVA_KOUME: u8 = 0x32;
pub const NAVI_ENEMY_TWINROVA_KOTAKE: u8 = 0x33;
pub const NAVI_ENEMY_TWINROVA: u8 = 0x5B;
/// `EVENTCHKINF_BEGAN_TWINROVA_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_TWINROVA_BATTLE: u16 = 0x75;
/// `ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER` while she's stunned.
pub(crate) use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;

/// `NA_SE_EN_TWINROBA_*` (`enemybank_table.h`).
pub const NA_SE_EN_TWINROBA_APPEAR_MS: u16 = 0x390C;
pub const NA_SE_EN_TWINROBA_TRANSFORM: u16 = 0x390D;
pub const NA_SE_EN_TWINROBA_MS_FIRE: u16 = 0x390E;
pub const NA_SE_EN_TWINROBA_FIRE_EXP: u16 = 0x390F;
pub const NA_SE_EN_TWINROBA_POWERUP: u16 = 0x3910;
pub const NA_SE_EN_TWINROBA_SHOOT_FREEZE: u16 = 0x3911;
pub const NA_SE_EN_TWINROBA_MS_FREEZE: u16 = 0x3912;
pub const NA_SE_EN_TWINROBA_MASIC_SET: u16 = 0x3913;
pub const NA_SE_EN_TWINROBA_CUTBODY: u16 = 0x3914;
pub const NA_SE_EN_TWINROBA_DAMAGE_VOICE: u16 = 0x3916;
pub const NA_SE_EN_TWINROBA_REFL_FIRE: u16 = 0x3917;
pub const NA_SE_EN_TWINROBA_REFL_FREEZE: u16 = 0x3918;
pub const NA_SE_EN_TWINROBA_YOUNG_DAMAGE: u16 = 0x391A;
pub const NA_SE_EN_TWINROBA_YOUNG_DEAD: u16 = 0x391B;
pub const NA_SE_EN_TWINROBA_FB_FLY: u16 = 0x391E;
pub const NA_SE_EN_TWINROBA_FLY: u16 = 0x391F;
pub const NA_SE_EN_TWINROBA_UNARI: u16 = 0x3920;
pub const NA_SE_EN_TWINROBA_ROLL: u16 = 0x3921;
pub const NA_SE_EN_TWINROBA_SHOOT_FIRE: u16 = 0x3922;
pub const NA_SE_EN_TWINROBA_THROW_MASIC: u16 = 0x3923;
pub const NA_SE_EN_TWINROBA_LAUGH: u16 = 0x39B0;
pub const NA_SE_EN_TWINROBA_LAUGH2: u16 = 0x39B1;
pub const NA_SE_EN_TWINROBA_SHOOT_VOICE: u16 = 0x39B3;
pub const NA_SE_EN_TWINROBA_SENSE: u16 = 0x39B4;
pub const NA_SE_EN_TWINROBA_DIE: u16 = 0x39B5;
pub const NA_SE_EN_TWINROBA_YOUNG_DAMAGE2: u16 = 0x39B7;
pub const NA_SE_EN_TWINROBA_YOUNG_SHOOTVC: u16 = 0x39B8;
pub const NA_SE_EN_TWINROBA_YOUNG_LAUGH: u16 = 0x39B9;
pub const NA_SE_EN_TWINROBA_YOUNG_WINK: u16 = 0x39BB;
pub const NA_SE_EN_TWINROBA_FIGHT: u16 = 0x39E7;
/// The rest of `sfx.h`'s this overlay plays.
pub const NA_SE_IT_SHIELD_REFLECT_MG2: u16 = 0x1838;
pub const NA_SE_IT_SHIELD_CHARGE_LV1: u16 = 0x1832;
pub const NA_SE_IT_SHIELD_CHARGE_LV2: u16 = 0x1833;
pub const NA_SE_IT_SHIELD_CHARGE_LV3: u16 = 0x1834;
pub const NA_SE_PL_FREEZE: u16 = 0x086E;
pub const NA_SE_EV_ICE_FREEZE: u16 = 0x28B2;
pub const NA_SE_EV_GOTO_HEAVEN: u16 = 0x2886;
pub const NA_SE_VO_LI_SURPRISE: u16 = 0x6816;

/// The skeletons and their animations (`object_tw.xml`).
pub(crate) const SISTER_SKELS: [&str; 2] = ["gTwinrovaKotakeSkel", "gTwinrovaKoumeSkel"];
pub(crate) const TWINROVA_SKEL: &str = "gTwinrovaSkel";
pub(crate) const FLY: &str = "gTwinrovaKotakeKoumeFlyAnim";
pub(crate) const T_POSE: &str = "gTwinrovaTPoseAnim";
const SISTER_ANIMS: [&str; 16] = [
    FLY,
    "gTwinrovaKotakeKoumeChargeUpAttackStartAnim",
    "gTwinrovaKotakeKoumeChargeUpAttackLoopAnim",
    "gTwinrovaKotakeKoumeAttackStartAnim",
    "gTwinrovaKotakeKoumeAttackLoopAnim",
    "gTwinrovaKotakeKoumeAttackEndAnim",
    "gTwinrovaKotakeKoumeDamageStartAnim",
    "gTwinrovaKotakeKoumeDamageEndAnim",
    "gTwinrovaKotakeKoumeLaughAnim",
    "gTwinrovaKotakeKoumeSpinAnim",
    "gTwinrovaKotakeKoumeIdleLoopAnim",
    "gTwinrovaKotakeKoumeIdleEndAnim",
    "gTwinrovaKotakeKoumeShakeHandAnim",
    "gTwinrovaKotakeKoumeFloatLookForwardAnim",
    "gTwinrovaKotakeKoumeFloatLookUpAnim",
    "gTwinrovaKotakeKoumeBickerAnim",
];
const TWINROVA_ANIMS: [&str; 13] = [
    T_POSE,
    "gTwinrovaIntroAnim",
    "gTwinrovaHoverAnim",
    "gTwinrovaDamageAnim",
    "gTwinrovaDeathAnim",
    "gTwinrovaWindUpAnim",
    "gTwinrovaIceAttackAnim",
    "gTwinrovaFireAttackAnim",
    "gTwinrovaChargedAttackHitAnim",
    "gTwinrovaStunStartAnim",
    "gTwinrovaStunLoopAnim",
    "gTwinrovaStunEndAnim",
    "gTwinrovaLaughAnim",
];

/// `Boss_Tw_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_TW,
    name: "Boss_Tw",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`: which of the fight's actors.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-1, "Twinrova (as placed)"),
        (TW_KOTAKE as i32, "TW_KOTAKE"),
        (TW_KOUME as i32, "TW_KOUME"),
        (TW_TWINROVA as i32, "TW_TWINROVA"),
        (TW_FIRE_BLAST as i32, "TW_FIRE_BLAST"),
        (TW_FIRE_BLAST_GROUND as i32, "TW_FIRE_BLAST_GROUND"),
        (TW_ICE_BLAST as i32, "TW_ICE_BLAST"),
        (TW_ICE_BLAST_GROUND as i32, "TW_ICE_BLAST_GROUND"),
        (TW_DEATHBALL_KOTAKE as i32, "TW_DEATHBALL_KOTAKE"),
        (TW_DEATHBALL_KOUME as i32, "TW_DEATHBALL_KOUME"),
    ]),
    "Twinrova (what's placed), or what she and the others spawn",
);

/// Boss_Tw's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[
        FlagUse::new(Flag::Clear).reads().sets().note("beaten: the warp and the heart container at once").indirect("set at the death's end, in boss_tw_cs"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_TWINROVA_BATTLE)).reads().sets().note("the fight begun: a second try has no intro").indirect("set as the intro ends, in boss_tw_cs"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        // Said in boss_tw_cs, in the fight's order.
        TextLine::new(0x6048).cond("the intro's start"),
        TextLine::new(0x6049).cond("the intro, Koume's shot"),
        TextLine::new(0x604A).cond("the intro, Kotake's shot"),
        TextLine::new(0x6059).cond("four hits: the merge's start"),
        TextLine::new(0x605A).cond("the merge, 60 frames on"),
        TextLine::new(0x604B).cond("the death, frame 80 of the sisters' farewell"),
        TextLine::new(0x604C).cond("the death, frame 170 of the sisters' farewell"),
        TextLine::new(0x604D).cond("the death, frame 290 of the sisters' farewell"),
        TextLine::new(0x604E).cond("the death, frame 430 of the sisters' farewell"),
        TextLine::new(0x604F).cond("the death, frame 480 of the sisters' farewell"),
        TextLine::new(0x6050).cond("the death, frame 530 of the sisters' farewell"),
        TextLine::new(0x6051).cond("the death, frame 580 of the sisters' farewell"),
        TextLine::new(0x6052).cond("the death, frame 620 of the sisters' farewell"),
        TextLine::new(0x6053).cond("the death, frame 660 of the sisters' farewell"),
        TextLine::new(0x6054).cond("the death, frame 700 of the sisters' farewell"),
        TextLine::new(0x6055).cond("the death, frame 740 of the sisters' farewell"),
        TextLine::new(0x6056).cond("the death, frame 780 of the sisters' farewell"),
        TextLine::new(0x6057).cond("the death, frame 820 of the sisters' farewell"),
        TextLine::new(0x6058).cond("the death, frame 930 of the sisters' farewell"),
        TextLine::new(0x0632).cond("C-Up while it's targeted").note("Navi: Koume: low temperature"),
        TextLine::new(0x0633).cond("C-Up while it's targeted").note("Navi: Kotake: high temperature"),
        TextLine::new(0x065B).cond("C-Up while it's targeted").note("Navi: Twinrova: turn their magic back"),
    ],
};

/// `sCylinderInitBlasts`.
pub const CYLINDER_INIT_BLASTS: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ALL,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x30 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0010_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 35, y_shift: -17, pos: [0, 0, 0] },
};

/// `sCylinderInitKoumeKotake`.
pub const CYLINDER_INIT_KOUME_KOTAKE: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_HIT3,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x20 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCD_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 45, height: 120, y_shift: -30, pos: [0, 0, 0] },
};

/// `sCylinderInitTwinrova`: the sisters' with every `oc1`, and hookable.
pub const CYLINDER_INIT_TWINROVA: ColliderCylinderInit = {
    let mut c = CYLINDER_INIT_KOUME_KOTAKE;
    c.base.oc_flags1 = OC1_ON | OC1_TYPE_ALL;
    c.info.ac_elem_flags = ACELEM_ON | ACELEM_HOOKABLE;
    c
};

/// `sTwinrovaPillarPos`.
pub const TWINROVA_PILLAR_POS: [Vec3; 4] = [Vec3::new(580.0, 380.0, 0.0), Vec3::new(0.0, 380.0, 580.0), Vec3::new(-580.0, 380.0, 0.0), Vec3::new(0.0, 380.0, -580.0)];

/// `D_8094A900`, `D_8094A90C`: the eyes' texture by the blink's (or the wink's) frame.
const BLINK_TEX: [i16; 5] = [0, 1, 2, 2, 1];
const WINK_TEX: [i16; 9] = [0, 1, 2, 2, 2, 2, 2, 2, 1];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    // The sisters'.
    TurnToPlayer,
    FlyTo,
    ShootBeam,
    FinishBeamShoot,
    HitByBeam,
    Laugh,
    Spin,
    MergeCS,
    DeathCS,
    CSWait,
    /// Nothing, unseen: the sisters once merged, Twinrova before.
    Wait,
    // Twinrova's.
    TwinrovaMergeCS,
    TwinrovaIntroCS,
    TwinrovaDeathCS,
    TwinrovaArriveAtTarget,
    TwinrovaChargeBlast,
    TwinrovaShootBlast,
    TwinrovaDoneBlastShoot,
    TwinrovaStun,
    TwinrovaGetUp,
    TwinrovaFly,
    TwinrovaSpin,
    TwinrovaLaugh,
    // The blasts' and the balls'.
    BlastFire,
    BlastIce,
    DeathBall,
}

/// One of the three the statics point at (`sKotakePtr`, `sKoumePtr`, `sTwinrovaPtr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Kotake,
    Koume,
    Twinrova,
}

/// The overlay's statics.
#[derive(Debug)]
pub struct Statics {
    /// `sTwInitialized`.
    pub tw_initialized: bool,
    pub kotake: Option<ActorHandle>,
    pub koume: Option<ActorHandle>,
    /// `sTwinrovaPtr`, known here from her first update.
    pub twinrova: Option<ActorHandle>,
    /// `sEnvType`: the room's light: 0 the usual, 1 and 2 ice and fire shot, 3 and 4 on the ground, -1 a
    /// cutscene's own.
    pub env_type: i8,
    /// `sGroundBlastType`: the last to land, 1 fire, 2 ice.
    pub ground_blast_type: u8,
    pub shield_fire_charge: u8,
    pub shield_ice_charge: u8,
    /// `D_8094C854`, `D_8094C858`: the charge's alpha on the shield, and the flash's of a blast taken in
    /// or let go.
    pub shield_charge_alpha: f32,
    pub shield_flash_alpha: f32,
    /// `D_8094C86F`, `D_8094C872`: the frames the flash has to grow, and its scroll (out: let go).
    pub shield_flash_timer: u8,
    pub shield_flash_scroll: i16,
    pub twinrova_blast_type: u8,
    pub fixed_blast_type: u8,
    /// `sFixedBlatSeq`.
    pub fixed_blast_seq: u8,
    /// `sFreezeState`: 1 Link's to be frozen, 2 he is.
    pub freeze_state: u8,
    pub shield_hit_pos: Vec3,
    pub shield_hit_yaw: i16,
    pub beam_divert_timer: u8,
    /// `D_8094C870`: the shield's letting its charge go this frame.
    pub shield_blasting: u8,
    /// `sEffects` (`play->specialEffects`).
    pub effects: Vec<BossTwEffect>,
}

impl Default for Statics {
    fn default() -> Statics {
        Statics {
            tw_initialized: false,
            kotake: None,
            koume: None,
            twinrova: None,
            env_type: 0,
            ground_blast_type: 0,
            shield_fire_charge: 0,
            shield_ice_charge: 0,
            shield_charge_alpha: 0.0,
            shield_flash_alpha: 0.0,
            shield_flash_timer: 0,
            shield_flash_scroll: 0,
            twinrova_blast_type: 0,
            fixed_blast_type: 0,
            fixed_blast_seq: 0,
            freeze_state: 0,
            shield_hit_pos: Vec3::ZERO,
            shield_hit_yaw: 0,
            beam_divert_timer: 0,
            shield_blasting: 0,
            effects: vec![BossTwEffect::NONE; BOSS_TW_EFFECT_COUNT],
        }
    }
}

/// The statics, as they come with the overlay's first instance.
pub fn st(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BOSS_TW)
}

/// What the overlay reads of Player.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Link {
    pub pos: Vec3,
    pub yaw: i16,
    /// `bodyPartsPos[PLAYER_BODYPART_R_HAND]`.
    pub r_hand: Vec3,
    pub shield_mf: MtxF,
    pub shielding: bool,
    /// `Player_HasMirrorShieldEquipped`.
    pub mirror_shield: bool,
    pub grounded: bool,
    pub burning: bool,
    pub unk_a73: u8,
}

/// `PLAYER_SHIELD_MIRROR` (`player.h`).
const PLAYER_SHIELD_MIRROR: u8 = 3;

/// Player as he is now.
pub(crate) fn link(play: &PlayState) -> Link {
    let Some(p) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) else {
        return Link { pos: Vec3::ZERO, yaw: 0, r_hand: Vec3::ZERO, shield_mf: MtxF::IDENTITY, shielding: false, mirror_shield: false, grounded: false, burning: false, unk_a73: 0 };
    };
    Link {
        pos: p.actor.world_pos,
        yaw: p.actor.shape_rot.y,
        r_hand: p.body_parts_pos[BODYPART_R_HAND],
        shield_mf: MtxF::from_mat4(p.shield_mf),
        shielding: p.state1 & STATE1_22 != 0,
        mirror_shield: p.current_shield == PLAYER_SHIELD_MIRROR,
        grounded: p.grounded(),
        burning: p.body_is_burning,
        unk_a73: p.unk_A73,
    }
}

impl Link {
    /// `Matrix_MtxFToYXZRotS(&player->shieldMf, &rot, 0)`, turned about: where the shield points, its
    /// pitch and yaw.
    pub fn shield_dir(&self) -> [i16; 2] {
        let r = self.shield_mf.to_yxz_rot_s(false);
        [r[0].wrapping_neg(), r[1].wrapping_add(-0x8000)]
    }

    /// `(s16)(player->actor.shape.rot.y - yaw + 0x8000)` within `limit`: he faces against `yaw`.
    pub fn faces(&self, yaw: i16, limit: i16) -> bool {
        let d = self.yaw.wrapping_sub(yaw).wrapping_add(-0x8000);
        d < limit && d > -limit
    }
}

/// `f` with Player.
pub(crate) fn with_player<R>(play: &mut PlayState, f: impl FnOnce(&mut Player) -> R) -> Option<R> {
    play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)).map(f)
}

/// Player's clothes on fire: every `bodyFlameTimers[i] = Rand_S16Offset(0, 200)`, `bodyIsBurning`.
pub(crate) fn burn_player(play: &mut PlayState) {
    let mut timers = [0u8; BODYPART_MAX];
    for t in &mut timers {
        *t = play.rand.s16_offset(0, 200) as u8;
    }
    with_player(play, |p| {
        p.body_flame_timers = timers;
        p.body_is_burning = true;
    });
}

/// `Player_PlaySfx(player, player->ageProperties->unk_92 + id)`.
pub(crate) fn player_voice(play: &mut PlayState, id: u16) {
    if let Some((h, voice)) = play.player.zip(with_player(play, |p| p.age.climb.unk_92)) {
        oot_game::actor_ctx::player_play_sfx(play, h, id.wrapping_add(voice));
    }
}

/// Where one of the three is, in the arena.
pub(crate) fn handle(play: &mut PlayState, who: Who) -> Option<ActorHandle> {
    let s = st(play);
    match who {
        Who::Kotake => s.kotake,
        Who::Koume => s.koume,
        Who::Twinrova => s.twinrova,
    }
}

/// `f` with one of the three, who isn't the one updating.
pub(crate) fn with_tw<R>(play: &mut PlayState, who: Who, f: impl FnOnce(&mut BossTw) -> R) -> Option<R> {
    let h = handle(play, who)?;
    play.actors.downcast_mut::<BossTw>(h).map(f)
}

/// `Actor_PlaySfx(&ptr->actor, id)` of one of the three.
pub(crate) fn sfx_of(play: &mut PlayState, who: Who, id: u16) {
    if let Some(h) = handle(play, who) {
        audio_play_actor_sfx_at(play, h, id);
    }
}

/// `Player_SetCsActionWithHaltedActors(play, &this->actor, mode)`.
pub(crate) fn player_cs(play: &mut PlayState, mode: u8) {
    let me = play.cur_actor;
    play.player_set_cs_action_with_halted_actors(me, mode);
}

/// Three `Rand_CenteredFloat(f)`s: x, y, z.
pub(crate) fn centered(play: &mut PlayState, f: f32) -> Vec3 {
    let x = play.rand.centered_float(f);
    let y = play.rand.centered_float(f);
    Vec3::new(x, y, play.rand.centered_float(f))
}

/// `Math_ApproachF` of each axis.
pub(crate) fn approach_vec(v: &mut Vec3, target: Vec3, fraction: f32, step: f32) {
    approach_f(&mut v.x, target.x, fraction, step);
    approach_f(&mut v.y, target.y, fraction, step);
    approach_f(&mut v.z, target.z, fraction, step);
}

/// `Matrix_RotateY(yaw, MTXMODE_NEW)`, `Matrix_MultVec3f(&v)`.
pub(crate) fn turned(yaw: f32, v: Vec3) -> Vec3 {
    let mut m = MtxF::IDENTITY;
    m.rotate_y(yaw);
    m.mult_vec3f(v)
}

/// `BINANG_TO_RAD_ALT` (`z_lib.h`).
pub(crate) fn binang_to_rad_alt(a: i16) -> f32 {
    (a as f32 / 0x8000 as f32) * std::f32::consts::PI
}

/// The way from `from` to `to`: `RAD_TO_BINANG(Math_FAtan2F(yDiff, xzDist))`, `RAD_TO_BINANG(
/// Math_FAtan2F(xDiff, zDiff))` and `xzDist`.
pub(crate) fn way(from: Vec3, to: Vec3) -> (i16, i16, f32) {
    let d = to - from;
    let xz = (d.x * d.x + d.z * d.z).sqrt();
    (rad_to_binang(f_atan2f(d.y, xz)), rad_to_binang(f_atan2f(d.x, d.z)), xz)
}

/// `BossTw_GetFloorY`: the floor something at `pos` has reached (the platform, the four pillars, the
/// ground 0), 35 a side of one of them or the room's wall, -100 none.
pub fn get_floor_y(pos: Vec3) -> f32 {
    let (ax, az) = (pos.x.abs(), pos.z.abs());
    if ax < 350.0 && az < 350.0 && pos.y < 240.0 {
        return if pos.y > 200.0 { 240.0 } else { 35.0 };
    }
    let pillar = |v: f32| (v - 600.0).abs() < 110.0 || (v + 600.0).abs() < 110.0;
    if ((ax < 110.0 && pillar(pos.z)) || (az < 110.0 && pillar(pos.x))) && pos.y < 230.0 {
        return if pos.y > 190.0 { 230.0 } else { 35.0 };
    }
    if pos.y < -20.0 {
        return 0.0;
    }
    if ax > 1140.0 || az > 1140.0 {
        return 35.0;
    }
    let r = turned(std::f32::consts::PI / 4.0, pos);
    if r.x.abs() > 920.0 || r.z.abs() > 920.0 { 35.0 } else { -100.0 }
}

/// `BossTw`.
pub struct BossTw {
    pub actor: Actor,
    pub action: Action,
    pub work: [i16; WORK_MAX],
    pub timers: [i16; 5],
    pub workf: [f32; FWORK_MAX],
    /// `fogR`, `fogG`, `fogB`, `fogNear`, `fogFar`.
    pub fog: [f32; 5],
    pub blast_tail_pos: [Vec3; 50],
    pub cs_state1: i16,
    pub crown_pos: Vec3,
    pub scepter_flame_pos: [Vec3; 5],
    pub beam_origin: Vec3,
    pub left_scepter_pos: Vec3,
    pub right_scepter_pos: Vec3,
    pub target_pos: Vec3,
    pub ground_blast_pos2: Vec3,
    pub rotate_speed: f32,
    pub eye_tex_idx: i16,
    pub left_eye_tex_idx: i16,
    pub scepter_alpha: f32,
    pub flame_alpha: f32,
    pub spawn_portal_alpha: f32,
    pub spawn_portal_scale: f32,
    pub update_rate1: f32,
    pub flame_rotation: f32,
    pub portal_rotation: f32,
    pub update_rate2: f32,
    pub twinrova_stun: bool,
    pub beam_scale: f32,
    pub beam_shoot_state: i16,
    pub ground_blast_pos: Vec3,
    pub beam_reflection_origin: Vec3,
    pub beam_pitch: f32,
    pub beam_yaw: f32,
    pub beam_roll: f32,
    /// `magicDir`: the shield's pitch and yaw, followed.
    pub magic_dir: [i16; 2],
    pub beam_dist: f32,
    /// `unk_530`: where the turned beam ends.
    pub beam_reflection_end: Vec3,
    pub beam_reflection_pitch: f32,
    pub beam_reflection_yaw: f32,
    pub beam_reflection_dist: f32,
    /// `unk_54C`, `unk_558`: the beam's end and the turned one's on the screen, where they sound from.
    pub sfx_vecs: [Vec3; 2],
    pub visible: bool,
    pub blast_active: bool,
    pub blast_type: i16,
    /// The sisters' and Twinrova's; none for the others.
    pub skeleton: Option<Arc<Skeleton>>,
    pub skel: SkelAnimeStd,
    pub(crate) anims: HashMap<&'static str, Anim>,
    pub collider: ColliderCylinder,
    /// `unk_5F8`: a sister's hair is aflame (not the plain head); Twinrova's fires are out (stunned).
    pub unk_5f8: bool,
    /// `unk_5F9`: the merge's second shot (Link's face).
    pub unk_5f9: bool,
    pub cs_state2: i16,
    pub cs_sfx_timer: i16,
    /// `subCam*`: `vel_factor` is `subCamUpdateRate`.
    pub cam: SubCam,
    /// `subCamEye2`, `subCamAt2`: the merge's second shot.
    pub sub_cam_eye2: Vec3,
    pub sub_cam_at2: Vec3,
    pub sub_cam_dist_step: f32,
    pub sub_cam_dist: f32,
    pub sub_cam_yaw: f32,
    pub sub_cam_yaw_step: f32,
    /// What the draws read of the rest of the game.
    pub(crate) drawn: Drawn,
}

/// The third of `sfx_pos`'s: `D_8094A7D0` (0, 0, 1000), the intro's laughs'.
pub(crate) const SFX_VEC_FAR: u8 = 2;

impl BossTw {
    /// `BossTw_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let params = TYPE.get(actor.params);
        let blast = params >= TW_FIRE_BLAST;
        let (skel_name, names): (&str, &[&'static str]) = match params {
            TW_KOTAKE | TW_KOUME => (SISTER_SKELS[params as usize], &SISTER_ANIMS),
            _ => (TWINROVA_SKEL, &TWINROVA_ANIMS),
        };
        let (mut skeleton, mut anims) = (None, HashMap::new());
        if !blast {
            let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|assets| {
                let anims = names.iter().map(|&n| Ok((n, assets.animation(OBJECT, n)?))).collect::<anyhow::Result<HashMap<_, _>>>()?;
                Ok((assets.skeleton(OBJECT, skel_name)?, anims))
            });
            match loaded {
                Ok((s, a)) => (skeleton, anims) = (Some(s), a),
                Err(e) => {
                    log::error!("Boss_Tw: {e:#}");
                    actor.kill();
                    return oot_game::spawn::Placeholder::init(actor, play);
                }
            }
        }
        // sInitChain.
        actor.target_mode = 5;
        actor.gravity = 0.0;
        actor.target_arrow_offset = 0.0;
        actor.shape_init(0.0, ShadowDraw::None, 0.0);
        let collider = ColliderCylinder::new(match params {
            _ if blast => &CYLINDER_INIT_BLASTS,
            TW_KOTAKE | TW_KOUME => &CYLINDER_INIT_KOUME_KOTAKE,
            _ => &CYLINDER_INIT_TWINROVA,
        });
        let first = anims.get(names[0]).cloned();
        let mut this = BossTw {
            actor,
            action: Action::Wait,
            work: [0; WORK_MAX],
            timers: [0; 5],
            workf: [0.0; FWORK_MAX],
            fog: [0.0; 5],
            blast_tail_pos: [Vec3::ZERO; 50],
            cs_state1: 0,
            crown_pos: Vec3::ZERO,
            scepter_flame_pos: [Vec3::ZERO; 5],
            beam_origin: Vec3::ZERO,
            left_scepter_pos: Vec3::ZERO,
            right_scepter_pos: Vec3::ZERO,
            target_pos: Vec3::ZERO,
            ground_blast_pos2: Vec3::ZERO,
            rotate_speed: 0.0,
            eye_tex_idx: 0,
            left_eye_tex_idx: 0,
            scepter_alpha: 0.0,
            flame_alpha: 0.0,
            spawn_portal_alpha: 0.0,
            spawn_portal_scale: 0.0,
            update_rate1: 0.0,
            flame_rotation: 0.0,
            portal_rotation: 0.0,
            update_rate2: 0.0,
            twinrova_stun: false,
            beam_scale: 0.0,
            beam_shoot_state: 0,
            ground_blast_pos: Vec3::ZERO,
            beam_reflection_origin: Vec3::ZERO,
            beam_pitch: 0.0,
            beam_yaw: 0.0,
            beam_roll: 0.0,
            magic_dir: [0; 2],
            beam_dist: 0.0,
            beam_reflection_end: Vec3::ZERO,
            beam_reflection_pitch: 0.0,
            beam_reflection_yaw: 0.0,
            beam_reflection_dist: 0.0,
            sfx_vecs: [Vec3::ZERO; 2],
            visible: false,
            blast_active: false,
            blast_type: 0,
            skel: SkelAnimeStd::init_flex(skeleton.as_ref().map_or(0, |s| s.limbs.len()), first),
            skeleton,
            anims,
            collider,
            unk_5f8: false,
            unk_5f9: false,
            cs_state2: 0,
            cs_sfx_timer: 0,
            cam: SubCam::default(),
            sub_cam_eye2: Vec3::ZERO,
            sub_cam_at2: Vec3::ZERO,
            sub_cam_dist_step: 0.0,
            sub_cam_dist: 0.0,
            sub_cam_yaw: 0.0,
            sub_cam_yaw_step: 0.0,
            drawn: Drawn::default(),
        };
        if blast {
            this.init_blast(params);
        } else {
            this.init_witch(play, params);
        }
        Box::new(this)
    }

    /// `BossTw_Init`'s blasts and balls. (A ball's yaw is a quarter turn off `sTwinrovaPtr`'s, who's
    /// updating as it's spawned: she sets it, `spawn_death_balls`.)
    fn init_blast(&mut self, params: i16) {
        self.actor.scale = Vec3::splat(0.01);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = match params {
            TW_FIRE_BLAST | TW_FIRE_BLAST_GROUND => {
                self.collider.info.at_dmg_info.hit_special_effect = HIT_SPECIAL_EFFECT_FIRE;
                Action::BlastFire
            }
            TW_ICE_BLAST | TW_ICE_BLAST_GROUND => Action::BlastIce,
            _ => {
                self.workf[TAIL_ALPHA] = 128.0;
                Action::DeathBall
            }
        };
        self.timers[1] = 150;
    }

    /// `BossTw_Init`'s sisters and Twinrova.
    fn init_witch(&mut self, play: &mut PlayState, params: i16) {
        self.actor.scale = Vec3::splat(2.5 * 0.01);
        self.actor.col_chk_info.mass = MASS_IMMOVABLE;
        self.actor.col_chk_info.health = 0;
        if !st(play).tw_initialized {
            play.env_ctx.light_setting_override = 1;
            play.env_ctx.prev_light_setting = 1;
            play.env_ctx.light_setting = 1;
            play.env_ctx.light_blend = 0.0;
            let fixed_blast_type = play.rand.zero_float(1.99) as u8;
            *st(play) = Statics { tw_initialized: true, fixed_blast_type, ..Default::default() };
        }
        let begun = play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_TWINROVA_BATTLE);
        if params == TW_KOTAKE || params == TW_KOUME {
            let kotake = params == TW_KOTAKE;
            self.actor.navi_enemy_id = if kotake { NAVI_ENEMY_TWINROVA_KOTAKE } else { NAVI_ENEMY_TWINROVA_KOUME };
            if begun {
                self.setup_fly_to(play);
                self.actor.world_pos = Vec3::new(if kotake { -600.0 } else { 600.0 }, 400.0, 0.0);
                if kotake {
                    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS));
                }
            } else {
                self.setup_cs_wait();
            }
            self.morph_to_loop(FLY, -3.0);
            self.visible = true;
        } else {
            self.actor.navi_enemy_id = NAVI_ENEMY_TWINROVA;
            self.actor.col_chk_info.health = 24;
            self.morph_to_loop(T_POSE, -3.0);
            if begun {
                self.setup_wait();
            } else {
                self.twinrova_setup_intro_cs();
                self.actor.world_pos = Vec3::new(0.0, 1000.0, 0.0);
            }
            self.actor.params = TW_TWINROVA;
            if play.flags.get_clear(play.room_ctx.cur.num) {
                self.actor.kill();
                self.spawn_rewards(play);
            } else {
                self.spawn_sisters(play);
            }
        }
        self.fog = self.scene_fog(play);
    }

    /// The sisters, each the other's `parent`, Koume Twinrova's `child`.
    fn spawn_sisters(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        let spawn = |play: &mut PlayState, params| play.actor_spawn(ACTOR_BOSS_TW, pos, [0; 3], params).map_err(|e| log::warn!("Boss_Tw: sister {params} not spawned: {e:?}")).ok();
        let (kotake, koume) = (spawn(play, TW_KOTAKE), spawn(play, TW_KOUME));
        (st(play).kotake, st(play).koume) = (kotake, koume);
        self.actor.child = koume;
        for (h, other) in [(kotake, koume), (koume, kotake)] {
            if let Some(a) = h.and_then(|h| play.actors.actor_mut(h)) {
                a.parent = other;
                a.room = self.actor.room;
            }
        }
    }

    /// `Actor_SpawnAsChild(ACTOR_DOOR_WARP1)`, `Actor_Spawn(ACTOR_ITEM_B_HEART)`: on the pillars.
    pub(crate) fn spawn_rewards(&mut self, play: &mut PlayState) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DOOR_WARP1, Vec3::new(600.0, 230.0, 0.0), [0; 3], WARP_DUNGEON_ADULT) {
            log::warn!("Boss_Tw: the warp not spawned: {e:?}");
        }
        if let Err(e) = play.actor_spawn(ACTOR_ITEM_B_HEART, Vec3::new(-600.0, 230.0, 0.0), [0; 3], 0) {
            log::warn!("Boss_Tw: the heart container not spawned: {e:?}");
        }
    }

    /// `play->lightCtx.fogColor`, `.fogNear`, and 1000.
    pub(crate) fn scene_fog(&self, play: &PlayState) -> [f32; 5] {
        let l = play.scene.as_ref().map(|s| s.lights);
        let (c, near) = l.map_or(([0; 3], 0), |l| (l.fog_color, l.fog_near));
        [c[0] as f32, c[1] as f32, c[2] as f32, near as f32, 1000.0]
    }

    /// The fog's colour and range `step` nearer to `target`.
    pub(crate) fn approach_fog(&mut self, target: [f32; 5], step: f32) {
        for (v, t) in self.fog.iter_mut().zip(target) {
            approach_f(v, t, 1.0, step);
        }
    }

    /// `this->actor.params`.
    pub(crate) fn kind(&self) -> i16 {
        TYPE.get(self.actor.params)
    }

    /// Which of the statics' three this is.
    pub fn who(&self) -> Option<Who> {
        match self.kind() {
            TW_KOTAKE => Some(Who::Kotake),
            TW_KOUME => Some(Who::Koume),
            TW_TWINROVA => Some(Who::Twinrova),
            _ => None,
        }
    }

    /// `f` with one of the three, this one (updating) or in the arena.
    pub(crate) fn with<R>(&mut self, play: &mut PlayState, who: Who, f: impl FnOnce(&mut BossTw) -> R) -> Option<R> {
        if self.who() == Some(who) { Some(f(self)) } else { with_tw(play, who, f) }
    }

    /// `Animation_GetLastFrame`.
    pub(crate) fn last_frame(&self, name: &str) -> f32 {
        self.anims.get(name).map_or(0.0, |a| a.last_frame())
    }

    /// `Animation_MorphToLoop`.
    pub(crate) fn morph_to_loop(&mut self, name: &str, morph: f32) {
        if let Some(a) = self.anims.get(name) {
            self.skel.change(a.clone(), 1.0, 0.0, 0.0, ANIMMODE_LOOP, morph);
        }
    }

    /// `Animation_MorphToPlayOnce`.
    pub(crate) fn morph_to_play_once(&mut self, name: &str, morph: f32) {
        if let Some(a) = self.anims.get(name).cloned() {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_ONCE, morph);
        }
    }

    /// `Animation_MorphToPlayOnce`, its last frame the one to change at (`workf[ANIM_SW_TGT]`).
    pub(crate) fn play_once_to_end(&mut self, name: &str, morph: f32) {
        self.morph_to_play_once(name, morph);
        self.workf[ANIM_SW_TGT] = self.last_frame(name);
    }

    /// `Animation_OnFrame(&this->skelAnime, this->workf[ANIM_SW_TGT])`.
    pub(crate) fn anim_done(&self) -> bool {
        self.skel.on_frame(self.workf[ANIM_SW_TGT])
    }

    /// `actionFunc(this, play)`.
    pub(crate) fn act(&mut self, play: &mut PlayState) {
        match self.action {
            Action::TurnToPlayer => self.turn_to_player(play),
            Action::FlyTo => self.fly_to(play),
            Action::ShootBeam => self.shoot_beam(play),
            Action::FinishBeamShoot => self.finish_beam_shoot(play),
            Action::HitByBeam => self.hit_by_beam(play),
            Action::Laugh => self.laugh(play),
            Action::Spin => self.spin(play),
            Action::MergeCS => self.merge_cs(),
            Action::DeathCS => self.death_cs(play),
            Action::CSWait => {}
            Action::Wait => self.wait(play),
            Action::TwinrovaMergeCS => self.twinrova_merge_cs(play),
            Action::TwinrovaIntroCS => self.twinrova_intro_cs(play),
            Action::TwinrovaDeathCS => self.twinrova_death_cs(play),
            Action::TwinrovaArriveAtTarget => self.twinrova_arrive_at_target(play),
            Action::TwinrovaChargeBlast => self.twinrova_charge_blast(play),
            Action::TwinrovaShootBlast => self.twinrova_shoot_blast(play),
            Action::TwinrovaDoneBlastShoot => self.twinrova_done_blast_shoot(play),
            Action::TwinrovaStun => self.twinrova_do_stun(play),
            Action::TwinrovaGetUp => self.twinrova_get_up(play),
            Action::TwinrovaFly => self.twinrova_fly(play),
            Action::TwinrovaSpin => self.twinrova_spin(play),
            Action::TwinrovaLaugh => self.twinrova_laugh(play),
            Action::BlastFire => self.blast_fire(play),
            Action::BlastIce => self.blast_ice(play),
            Action::DeathBall => self.death_ball(play),
        }
    }

    /// The updates' timers (`BossTw_Update`, `BossTw_TwinrovaUpdate`), and the action.
    pub(crate) fn count_and_act(&mut self, play: &mut PlayState) {
        self.count_timers();
        for t in [INVINC_TIMER, FOG_TIMER] {
            if self.work[t] != 0 {
                self.work[t] -= 1;
            }
        }
        if self.kind() != TW_TWINROVA && matches!(self.action, Action::FlyTo | Action::Spin | Action::TurnToPlayer) {
            let l = link(play);
            if l.faces(self.actor.yaw_towards_player, 0x1000) && l.unk_a73 != 0 {
                self.setup_spin();
            }
        }
        self.act(play);
    }

    /// `timers[i]`, each down to 0.
    pub(crate) fn count_timers(&mut self) {
        for t in &mut self.timers {
            if *t != 0 {
                *t -= 1;
            }
        }
    }

    /// The blink: the eyes' texture, and its next frame.
    pub(crate) fn blink(&mut self) {
        self.eye_tex_idx = BLINK_TEX[self.work[BLINK_IDX] as usize];
        if self.work[BLINK_IDX] != 0 {
            self.work[BLINK_IDX] -= 1;
        }
    }

    /// The merge's wink: the left eye's.
    pub(crate) fn wink(&mut self) {
        self.left_eye_tex_idx = WINK_TEX[self.work[TW_BLINK_IDX] as usize];
        if self.work[TW_BLINK_IDX] != 0 {
            self.work[TW_BLINK_IDX] -= 1;
        }
    }

    /// `this->blastTailPos[this->work[TAIL_IDX]] = this->actor.world.pos`, the next of `count`.
    pub(crate) fn step_tail(&mut self, count: i16) {
        self.work[TAIL_IDX] += 1;
        if self.work[TAIL_IDX] >= count {
            self.work[TAIL_IDX] = 0;
        }
        self.blast_tail_pos[self.work[TAIL_IDX] as usize] = self.actor.world_pos;
    }

    /// `SkinMatrix_Vec3fMtxFMultXYZW(&play->viewProjectionMtxF, &pos, &sfx_vecs[i], &projectedW)`.
    pub(crate) fn project_sfx(&mut self, play: &PlayState, i: usize, pos: Vec3) {
        let v = play.view_proj * pos.extend(1.0);
        self.sfx_vecs[i] = v.truncate();
        self.actor.projected_w = v.w;
    }

    /// `SFX_PLAY_AT_POS` at one of `sfx_pos`'s.
    pub(crate) fn sfx_at_vec(&self, play: &mut PlayState, i: u8, id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, i), id);
        }
    }
}

impl ActorImpl for BossTw {
    actor_base!();

    /// `BossTw_Update`, `BossTw_TwinrovaUpdate`, `BossTw_BlastUpdate`.
    fn update(&mut self, play: &mut PlayState) {
        match self.kind() {
            TW_KOTAKE | TW_KOUME => self.update_sister(play),
            p if p >= TW_FIRE_BLAST => self.update_blast(play),
            _ => {
                st(play).twinrova = play.cur_actor;
                self.update_twinrova(play);
            }
        }
    }

    /// `BossTw_Destroy`; then, the last instance gone, the overlay's unload (`Actor_FreeOverlay`).
    fn destroy(&mut self, play: &mut PlayState) {
        if let Some(h) = play.cur_actor {
            for i in 0..=SFX_VEC_FAR {
                play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, i));
            }
        }
        if self.kind() == TW_TWINROVA {
            st(play).tw_initialized = false;
        }
        if !play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_TW)) {
            play.overlay_statics.remove(&ACTOR_BOSS_TW);
        }
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        self.update_drawn(play);
    }

    fn has_draw(&self) -> bool {
        true
    }

    /// `unk_54C`, `unk_558`, `D_8094A7D0`.
    fn sfx_pos(&self, i: u8) -> Vec3 {
        self.sfx_vecs.get(i as usize).copied().unwrap_or(Vec3::new(0.0, 0.0, 1000.0))
    }

    fn render_state(&self) -> RenderState {
        self.state_to_draw()
    }

    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        self.draw_state(rs, view, out);
    }

    fn collider_mut(&mut self, _id: u8) -> Option<ColliderMut<'_>> {
        Some(ColliderMut::Cylinder(&mut self.collider))
    }
}

/// The fight's meshes (`boss_tw_draw`).
pub fn bakes() -> Vec<MeshBake> {
    crate::boss_tw_draw::bakes()
}
