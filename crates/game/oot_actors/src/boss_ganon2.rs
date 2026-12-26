//! `Boss_Ganon2` (`ovl_Boss_Ganon2/z_boss_ganon2.c`): Ganon, the last boss, in the ruins of his castle.
//!
//! The parts: his three cutscenes in `boss_ganon2_cs`, the thrown sword and the rubble's pieces in
//! `boss_ganon2_effects`, every draw in `boss_ganon2_draw`; here the statics, the init, the fight and the
//! update's end.
//!
//! - **The intro** (`func_808FD5F4`): Link and Zelda come out of the ruins; within 500 of the middle
//!   something moves in the pile, Ganondorf bursts out of it (the pile is `Demo_Gj`'s) and turns into
//!   Ganon (`unk_337` 0, 2, 1: which skeleton), who strikes the Master Sword out of Link's hand and out
//!   of the ring of fire. A line of Navi's, a roar, and the fight's on.
//! - **The fight**: he stands on guard (`func_808FFEBC`), walks to Link (`func_80900344`: faster the
//!   further, and faster again in the second half), and within 150 strikes, left then right
//!   (`func_80900650`, `unk_312` which sword is live); a broken wall in his way he strikes down too.
//!   From the front his swords ward everything off (`func_808FFFE0`) but the light arrow, which stuns
//!   him 80 frames (`func_80900104`). Behind him is his tail (`unk_424`'s sphere 15), all that hurts
//!   him: 4 for the Master Sword's jump, 2 for its other blows, 1 for anything else, of his 30 health.
//! - **First down** at 20 (`func_80900890`): Zelda calls Link to the sword, the ring of fire falls, he
//!   gets up after 300 frames with 25; the sword picked up (`unk_334`), the second half begins, and he
//!   can be hit on the head as he's down.
//! - **Down for good** (`func_8090120C`): at no health, and by the Master Sword only (anything else
//!   leaves him 1). Zelda holds him in her light, Link has the sword's own; within 70 of his face, a swing
//!   of the Master Sword is the final blow. He dies, Zelda calls the sages, and the game goes on to the
//!   Chamber of the Sages (`ENTR_CHAMBER_OF_THE_SAGES_0`, its third cutscene).
//!
//! The ring of fire (`func_80902348`): 784 from the middle, burning and thrown back in while `unk_324`
//! shows it. Lightning (`unk_336`) lights the arena every 8 to 69 frames.
//!
//! The draw places what the updates read (the neck, the tail, the feet, the swords, every collider's
//! sphere) and moves the lightning and the swords' trail on: `draw_update` here.
//!
//! **@bug (game)**, kept: with no fairy by Link the intro never goes past its look at her (`unk_39C` 28).
//!
//! Zelda (`En_Zl3` 1, `sZelda`) is moved and told what to do by `boss_ganon2_cs`'s `zelda_*`; she reads
//! `unk_324`. `Demo_Gj` reads `unk_314`.
//!
//! Placed once: the last fight's arena (`ganon_demo`), params 0xFFFF.
//!
//! **Params**: none read. **Flags**: none (the scene plays the tower's fall first, till
//! EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL is set).

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Sphere16;
use eng_math::{approach_f, approach_s, approach_zero_f, atan2_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, actor_set_player_knockback_large, actor_spawn_floor_dust_ring, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed, TextLine};
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::env::LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
use oot_game::pack::{ForeignAnim, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::bg_mori::{actor_base, player_pos};
use crate::arms_hook::NA_SE_IT_HOOKSHOT_REFLECT;
use crate::bg_spot02_objects::{NA_SE_EV_GRAVE_EXPLOSION, NA_SE_EV_LIGHTNING};
use crate::boss_fd::SubCam;
use crate::boss_ganon2_draw::{BAKE_TRAIL, Drawn, TRAIL_VERTICES};
use crate::boss_ganon2_effects::{BOSS_GANON2_EFFECT_COUNT, BossGanon2Effect};
use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::boss_tw::{binang_to_rad_alt, burn_player, turned};
use crate::demo_gj::{ACTOR_DEMO_GJ, DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1, DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2, DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL, DemoGj, RUBBLE_OBJECT};

/// `ACTOR_BOSS_GANON2` (`actor_table.h`).
pub const ACTOR_BOSS_GANON2: i16 = 0x017A;
pub const OBJECT: &str = "object_ganon2";
/// `OBJECT_GANON`: Ganondorf's; `OBJECT_GANON_ANIME3`: his animations here and two of Ganon's.
pub(crate) const OBJECT_DORF: &str = "object_ganon";
const ANIME3: &str = "object_ganon_anime3";
pub(crate) const SKEL: &str = "gGanonSkel";
pub(crate) const SKEL_DORF: &str = "gGanondorfSkel";

/// `NAVI_ENEMY_GANON` (`actor.h`).
const NAVI_ENEMY_GANON: u8 = 0x3E;

/// The Master Sword's blows.
const DMG_MASTER: u32 = DMG_JUMP_MASTER | DMG_SPIN_MASTER | DMG_SLASH_MASTER;

/// Ganondorf's animations (`object_ganon_anime3`, on `gGanondorfSkel`).
const ANIMS_DORF: [&str; 7] = [
    "gGanondorfBurstOutAnim",
    "gGanondorfFloatingHeavyBreathingAnim",
    "gGanondorfShowTriforceStartAnim",
    "gGanondorfShowTriforceLoopAnim",
    "gGanondorfTransformStartAnim",
    "gGanondorfTransformLoopAnim",
    "gGanondorfTransformEndAnim",
];
/// Ganon's there, on `gGanonSkel`.
const ANIMS_3: [&str; 2] = ["gGanonUncurlAndFlailAnim", "gGanonRoarAnim"];
/// Ganon's own.
const ANIMS: [&str; 15] = [
    "gGanonGuardIdleAnim",
    "gGanonGuardWalkAnim",
    "gGanonWalkAnim",
    "gGanonLeftSwordSwingAnim",
    "gGanonRightSwordSwingAnim",
    "gGanonDamageAnim",
    "gGanonStunStartAnim",
    "gGanonStunLoopAnim",
    "gGanonStunEndAnim",
    "gGanonDownedStartAnim",
    "gGanonDownedLoopAnim",
    "gGanonGetUpAnim",
    "gGanonFinalBlowAnim",
    "gGanonDeadStartAnim",
    "gGanonDeadLoopAnim",
];

/// The animations in an object of their own (no skeleton there), and whose they are.
pub fn foreign_anims() -> Vec<ForeignAnim> {
    let of = |names: &'static [&'static str], file: &'static str, skel: &'static str| {
        names.iter().map(move |&anim| ForeignAnim { anim_file: ANIME3.into(), anim: anim.into(), skel_file: file.into(), skel: skel.into() })
    };
    of(&ANIMS_DORF, OBJECT_DORF, SKEL_DORF).chain(of(&ANIMS_3, OBJECT, SKEL)).collect()
}

/// `Boss_Ganon2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_GANON2,
    name: "Boss_Ganon2",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// Not read.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "0xFFFF in the data; read by nothing");

/// Boss_Ganon2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[],
    todo: false,
    objects: &[
        ObjectNeed::new(OBJECT_DORF).note("Ganondorf, till he turns into Ganon"),
        ObjectNeed::new(ANIME3).note("the intro's animations"),
        ObjectNeed::new(RUBBLE_OBJECT).note("the pieces thrown up as he bursts out"),
    ],
    texts: &[
        // Said in boss_ganon2_cs, in order.
        TextLine::new(0x70D3).cond("the intro, the arena from above"),
        TextLine::new(0x70D4).cond("the intro, Zelda to Link"),
        TextLine::new(0x70D6).cond("the intro, Navi"),
        TextLine::new(0x70D7).cond("Zelda, as he's first down"),
        TextLine::new(0x70D8).cond("Zelda, holding him in her light"),
        TextLine::new(0x70D9).cond("Zelda, as he dies"),
        TextLine::new(0x063E).cond("C-Up while it's targeted").note("Navi: Ganon: really no idea"),
    ],
};

const fn sphere(elem_material: u8, damage: u8, ac_flags: u32, limb: u8, radius: i16) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: ac_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_ON,
        },
        limb,
        model_sphere: Sphere16 { center: [0; 3], radius },
        scale: 100,
    }
}

/// `sJntSphElementsInit1`: 0 his head, 15 his tail, those between the rest of him.
const JNT_SPH_ELEMENTS_INIT_1: [ColliderJntSphElementInit; 16] = {
    let mut v = [sphere(ELEM_MATERIAL_UNK0, 0x10, 0xFFCF_FFFF, 0, 30); 16];
    let mut i = 1;
    while i < 16 {
        v[i] = sphere(ELEM_MATERIAL_UNK0, if i == 15 { 0 } else { 0x10 }, 0xFFCF_FFFF, i as u8, if i < 3 || i == 15 { 30 } else { 20 });
        i += 1;
    }
    v
};

/// `sJntSphInit1`, `sJntSphInit2`.
const fn jnt_sph(oc_flags2: u8) -> ColliderInit {
    ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2, shape: COLSHAPE_JNTSPH }
}

/// `sJntSphElementsInit2`: the left sword and the right.
const JNT_SPH_ELEMENTS_INIT_2: [ColliderJntSphElementInit; 2] = [sphere(ELEM_MATERIAL_UNK2, 0x40, 0xFFDF_FFFF, 15, 45), sphere(ELEM_MATERIAL_UNK2, 0x40, 0xFFDF_FFFF, 16, 45)];

/// `D_80906D6C`: a sound's place on the screen, behind the camera.
const D_80906D6C: Vec3 = Vec3::new(0.0, 0.0, 500.0);
/// `D_8090717C`: where the swords' spheres are when neither strikes.
pub(crate) const D_8090717C: Vec3 = Vec3::new(0.0, -2000.0, 0.0);
/// `D_80907074`: a blink's eyes, by `unk_318`.
const D_80907074: [u8; 6] = [0, 1, 2, 2, 1, 0];
/// The ring of fire's middle (x and z), and its radius (PAL 1.0 on; 800 before).
const RING_MIDDLE: f32 = -200.0;
const RING_RADIUS: f32 = 784.0;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808FD5F4`: the intro.
    Intro,
    /// `func_808FFEBC`: on guard.
    Guard,
    /// `func_808FFFE0`: he's warded a blow off.
    Blocked,
    /// `func_80900104`: under the light arrow.
    Stunned,
    /// `func_8090026C`: hurt.
    Damaged,
    /// `func_80900344`: to Link.
    Walk,
    /// `func_80900650`: a sword's blow.
    Swing,
    /// `func_80900890`: down, the first time or on his head in the second half.
    Downed,
    /// `func_8090120C`: down for good, to the end.
    Finished,
}

/// `BossGanon2`.
pub struct BossGanon2 {
    pub actor: Actor,
    pub action: Action,
    /// The animation's last frame (1000: none), and the frame a sword strikes at.
    pub unk_194: f32,
    pub unk_198: f32,
    /// Frames.
    pub unk_19c: i16,
    pub unk_1a2: [i16; 5],
    /// The action's step.
    pub unk_1ac: i16,
    /// The tail's brightness; the triforce's alpha.
    pub unk_1b0: f32,
    pub unk_1b4: f32,
    /// The neck (Ganondorf's right hand), the tail, the feet, the shoulders.
    pub unk_1b8: Vec3,
    pub unk_1c4: Vec3,
    pub unk_1d0: Vec3,
    pub unk_1dc: Vec3,
    pub unk_1e8: Vec3,
    pub unk_1f4: Vec3,
    /// The live sword: its point, its foot, and where it strikes.
    pub unk_200: Vec3,
    pub unk_20c: Vec3,
    pub unk_218: Vec3,
    /// The swords' size, the horns'.
    pub unk_224: f32,
    pub unk_228: f32,
    /// The parts of his body: the light on them, the shadow's spots.
    pub unk_234: [Vec3; 16],
    /// The light orbs' size.
    pub unk_30c: f32,
    /// Which eyes; the sword to strike next (0 left, 1 right); the live one (1 left, 2 right).
    pub unk_310: u8,
    pub unk_311: u8,
    pub unk_312: u8,
    /// `look_on`: Link's before him.
    pub unk_313: bool,
    /// What `Demo_Gj` waits for: 1 he bursts out, 2 he floats, 3 he's Ganon, 4 the end.
    pub unk_314: u8,
    /// `no_hit_time`.
    pub unk_316: i16,
    pub unk_318: i16,
    /// The neck's turn.
    pub unk_31a: i16,
    pub unk_31c: i16,
    /// How fast he turns.
    pub unk_320: f32,
    /// The ring of fire's alpha.
    pub unk_324: f32,
    /// The lightning: its alpha, its size, how long it's whole, the wait for the next.
    pub unk_328: i16,
    pub unk_32c: f32,
    pub unk_330: i16,
    pub unk_332: i16,
    /// The second half (Link has his sword back).
    pub unk_334: u8,
    /// On the ground: `Actor_UpdateBgCheckInfo`.
    pub unk_335: u8,
    /// The lightning: 0 none, 1 now and then, 2 often.
    pub unk_336: u8,
    /// 0 Ganondorf, 2 Ganon in the intro, 1 in the fight.
    pub unk_337: u8,
    pub unk_338: u8,
    /// The light's mode.
    pub unk_339: i8,
    pub unk_33c: f32,
    /// The lightning's seed.
    pub unk_340: i16,
    /// Red; the tail thrashing, and how far.
    pub unk_342: i16,
    pub unk_344: i16,
    pub unk_346: i16,
    /// The tail's five joints, and what moves them.
    pub unk_348: [i16; 5],
    pub unk_352: [i16; 5],
    pub unk_35c: f32,
    pub unk_360: Vec3,
    pub unk_36c: f32,
    pub unk_370: Vec3,
    /// Zelda's magic: its alpha, its length.
    pub unk_37c: f32,
    pub unk_380: f32,
    /// The light over Zelda: its size, its roll; the Master Sword's light.
    pub unk_384: f32,
    pub unk_388: f32,
    pub unk_38c: f32,
    /// The wait for the next growl; a sword's blow on the ground.
    pub unk_390: i16,
    pub unk_392: i16,
    /// His roll as he falls curled up.
    pub unk_394: f32,
    /// The cutscene's frames and its shot.
    pub unk_398: i32,
    pub unk_39c: i16,
    pub cam: SubCam,
    pub sub_cam_up: Vec3,
    /// The camera's speed, its shake and how much.
    pub unk_410: Vec3,
    pub unk_41c: f32,
    pub unk_420: f32,
    /// His body, his swords.
    pub unk_424: ColliderJntSph,
    pub unk_444: ColliderJntSph,
    // The overlay's statics; there's only the one of him.
    /// `sZelda`, `D_8090EB30` (the fairy).
    pub zelda: Option<ActorHandle>,
    pub(crate) fairy: Option<ActorHandle>,
    /// `sEffects` (`play->specialEffects`).
    pub effects: Vec<BossGanon2Effect>,
    /// `D_80906D78`: the rubble's pieces are to fly.
    pub(crate) burst: bool,
    /// `D_8090EB20`: where the thunder's heard.
    thunder_pos: Vec3,
    /// The swords' trail: `D_80907080` its alpha, `D_80910638` its frames, `D_809105D8` and
    /// `D_80910608` its last four places, `gGanonSwordTrailVtx` as the draw writes it.
    pub(crate) trail_alpha: i16,
    pub(crate) trail_frames: i8,
    pub(crate) trail_points: [[Vec3; 4]; 2],
    pub(crate) trail_vertices: Option<[Vec3; TRAIL_VERTICES]>,
    /// The vertices as the file has them; the alpha it's drawn with.
    pub(crate) trail_file: Option<Arc<[Vec3]>>,
    pub(crate) drawn_trail_alpha: i16,
    pub(crate) skeletons: [Option<Arc<Skeleton>>; 2],
    pub skel: SkelAnimeStd,
    anims: HashMap<&'static str, Anim>,
    /// What the draws read of the rest of the game.
    pub(crate) drawn: Drawn,
}

/// `Math_SinS(t)` of an angle the C sums as an int.
fn sin_i(t: i32) -> f32 {
    sin_s(t as i16)
}

/// `ABS((s16)(yawTowardsPlayer - shape.rot.y)) < 0x2800`.
fn facing_player(a: &Actor) -> bool {
    (a.yaw_towards_player.wrapping_sub(a.shape_rot.y) as i32).abs() < 0x2800
}

impl BossGanon2 {
    /// `BossGanon2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|assets| {
            let mut anims = HashMap::new();
            for (file, names) in [(ANIME3, &ANIMS_DORF[..]), (ANIME3, &ANIMS_3[..]), (OBJECT, &ANIMS[..])] {
                for &n in names {
                    anims.insert(n, assets.animation(file, n)?);
                }
            }
            Ok(([Some(assets.skeleton(OBJECT_DORF, SKEL_DORF)?), Some(assets.skeleton(OBJECT, SKEL)?)], anims))
        });
        let (skeletons, anims) = match loaded {
            Ok(l) => l,
            Err(e) => {
                log::error!("Boss_Ganon2: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        let trail_file = crate::en_ganon_mant::file_vertices(play, BAKE_TRAIL, TRAIL_VERTICES);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.col_chk_info.health = 30;
        actor.navi_enemy_id = NAVI_ENEMY_GANON;
        actor.gravity = 0.0;
        // func_808FD5C4.
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.world_pos.y = -3000.0;
        Box::new(BossGanon2 {
            actor,
            action: Action::Intro,
            unk_194: 0.0,
            unk_198: 0.0,
            unk_19c: 0,
            unk_1a2: [0; 5],
            unk_1ac: 0,
            unk_1b0: 0.0,
            unk_1b4: 0.0,
            unk_1b8: Vec3::ZERO,
            unk_1c4: Vec3::ZERO,
            unk_1d0: Vec3::ZERO,
            unk_1dc: Vec3::ZERO,
            unk_1e8: Vec3::ZERO,
            unk_1f4: Vec3::ZERO,
            unk_200: Vec3::ZERO,
            unk_20c: Vec3::ZERO,
            unk_218: Vec3::ZERO,
            unk_224: 0.0,
            unk_228: 0.0,
            unk_234: [Vec3::ZERO; 16],
            unk_30c: 0.0,
            unk_310: 0,
            unk_311: 0,
            unk_312: 0,
            unk_313: false,
            unk_314: 0,
            unk_316: 0,
            unk_318: 0,
            unk_31a: 0,
            unk_31c: 0,
            unk_320: 0.0,
            unk_324: 0.0,
            unk_328: 0,
            unk_32c: 0.0,
            unk_330: 0,
            unk_332: 0,
            unk_334: 0,
            unk_335: 0,
            unk_336: 0,
            unk_337: 0,
            unk_338: 0,
            unk_339: 0,
            unk_33c: 0.0,
            unk_340: 0,
            unk_342: 0,
            unk_344: 0,
            unk_346: 0,
            unk_348: [0; 5],
            unk_352: [0; 5],
            unk_35c: 0.0,
            unk_360: Vec3::ZERO,
            unk_36c: 0.0,
            unk_370: Vec3::ZERO,
            unk_37c: 0.0,
            unk_380: 0.0,
            unk_384: 0.0,
            unk_388: 0.0,
            unk_38c: 0.0,
            unk_390: 0,
            unk_392: 0,
            unk_394: 0.0,
            unk_398: 0,
            unk_39c: 0,
            cam: SubCam::default(),
            sub_cam_up: Vec3::ZERO,
            unk_410: Vec3::ZERO,
            unk_41c: 0.0,
            unk_420: 0.0,
            unk_424: ColliderJntSph::new(&jnt_sph(OC2_FIRST_ONLY | OC2_TYPE_1), &JNT_SPH_ELEMENTS_INIT_1),
            unk_444: ColliderJntSph::new(&jnt_sph(OC2_TYPE_1), &JNT_SPH_ELEMENTS_INIT_2),
            zelda: None,
            fairy: None,
            effects: vec![BossGanon2Effect::NONE; BOSS_GANON2_EFFECT_COUNT],
            burst: false,
            thunder_pos: Vec3::ZERO,
            trail_alpha: 0,
            trail_frames: 0,
            trail_points: [[Vec3::ZERO; 4]; 2],
            trail_vertices: trail_file.as_deref().and_then(|v| v.try_into().ok()),
            trail_file,
            drawn_trail_alpha: 0,
            skel: SkelAnimeStd::init_flex(skeletons[0].as_ref().map_or(0, |s| s.limbs.len()), None),
            skeletons,
            anims,
            drawn: Drawn::default(),
        })
    }

    /// `this->skelAnime.skeleton`: Ganondorf's, or Ganon's.
    pub(crate) fn skeleton(&self) -> Option<&Arc<Skeleton>> {
        self.skeletons[(self.unk_337 != 0) as usize].as_ref()
    }

    /// `SkelAnime_Free`, `SkelAnime_InitFlex(.., &gGanonSkel, NULL, ..)`: he's Ganon from here. (The C
    /// goes on with Ganondorf's animation on the new skeleton, out of its data; nobody sees him till he
    /// has one of his own.)
    pub(crate) fn turn_into_ganon(&mut self) {
        self.unk_337 = 2;
        self.skel = SkelAnimeStd::init_flex(self.skeleton().map_or(0, |s| s.limbs.len()), None);
    }

    /// `Animation_GetLastFrame`.
    fn last_frame(&self, name: &str) -> f32 {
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

    /// `Animation_MorphToPlayOnce`, its last frame in `unk_194`.
    pub(crate) fn play_once_to_end(&mut self, name: &str, morph: f32) {
        self.morph_to_play_once(name, morph);
        self.unk_194 = self.last_frame(name);
    }

    /// `Animation_MorphToLoop`, its last frame in `unk_194`.
    fn loop_to_end(&mut self, name: &str, morph: f32) {
        self.morph_to_loop(name, morph);
        self.unk_194 = self.last_frame(name);
    }

    /// `Animation_OnFrame(&this->skelAnime, this->unk_194)`.
    pub(crate) fn anim_done(&self) -> bool {
        self.skel.on_frame(self.unk_194)
    }

    /// `Actor_PlaySfx(&this->actor, id)`.
    pub(crate) fn sfx(&self, play: &mut PlayState, id: u16) {
        audio_play_actor_sfx2(play, id);
    }

    /// `Sfx_PlaySfxAtPos` at `D_80906D6C` (0) or `D_8090EB20` (1).
    pub(crate) fn sfx_at(&self, play: &mut PlayState, i: u8, id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, i), id);
        }
    }

    /// `func_808FD4D4`: a foot (1 the right, 2 the left, 0 both) on the ground: dust, the sound, the
    /// camera shaking.
    pub(crate) fn func_808fd4d4(&self, play: &mut PlayState, arg2: i16, arg3: i16) {
        if arg2 == 0 || arg2 == 1 {
            actor_spawn_floor_dust_ring(play, &self.actor, self.unk_1d0, 25.0, arg3 as i32, 8.0, 500, 10, true);
        }
        if arg2 == 0 || arg2 == 2 {
            actor_spawn_floor_dust_ring(play, &self.actor, self.unk_1dc, 25.0, arg3 as i32, 8.0, 500, 10, true);
        }
        self.sfx(play, NA_SE_EN_MGANON_WALK);
        play.actor_request_quake_and_rumble(self.actor.xyz_dist_to_player_sq, 2, 10);
    }

    // --- The fight's helpers.

    /// The arena's walls to break (`Demo_Gj` 0x10, 0x11, 0x16), in the list's order.
    fn walls(play: &PlayState) -> Vec<(ActorHandle, Vec3)> {
        let list = play.actors.category(ACTORCAT_PROP).iter();
        list.filter_map(|&h| {
            let a = play.actors.actor(h).filter(|a| a.id == ACTOR_DEMO_GJ)?;
            let ty = play.actors.downcast::<DemoGj>(h)?.ty();
            matches!(ty, DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1 | DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2 | DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL).then_some((h, a.world_pos))
        })
        .collect()
    }

    /// `func_808FF898`: the live sword breaks a wall within 100 of it, or strikes the ground.
    fn func_808ff898(&mut self, play: &mut PlayState) {
        if self.unk_312 == 0 || self.cam.id != SUB_CAM_ID_DONE {
            return;
        }
        for (h, pos) in Self::walls(play) {
            if sq(self.unk_218.x - pos.x) + sq(self.unk_218.z - pos.z) < sq(100.0) {
                let way = turned(binang_to_rad_alt(self.actor.shape_rot.y) + 0.5, Vec3::Z);
                if let Some(gj) = play.actors.downcast_mut::<DemoGj>(h) {
                    gj.unk_26c = way;
                    gj.kill_flag = true;
                }
                play.rumble.set_override(0.0, 150, 20, 50);
                self.unk_392 = 6;
                return;
            }
        }
        if self.unk_392 == 4 {
            play.audio.play_sfx_centered(NA_SE_EV_GRAVE_EXPLOSION);
        }
        if self.unk_392 == 3 {
            play.audio.play_sfx_centered(NA_SE_EN_MGANON_SWDIMP);
        }
    }

    /// `func_808FFA24`: a wall within 200 of him.
    fn func_808ffa24(&self, play: &PlayState) -> bool {
        let p = self.actor.world_pos;
        Self::walls(play).iter().any(|(_, pos)| sq(p.x - pos.x) + sq(p.z - pos.z) < sq(200.0))
    }

    /// `func_808FFAC8`: his head to Link, or side to side.
    fn func_808ffac8(&mut self, arg2: bool) {
        let target = if self.unk_313 || arg2 {
            self.actor.shape_rot.y.wrapping_sub(self.actor.yaw_towards_player).clamp(-0x3000, 0x3000)
        } else if self.unk_19c & 0x20 != 0 {
            0x3000
        } else {
            -0x3000
        };
        approach_s(&mut self.unk_31a, target, 5, 0x7D0);
        let down = atan2_s(self.actor.xz_dist_to_player, 150.0).wrapping_sub(0xBB8).clamp(-0x1B58, 0x1B58);
        approach_s(&mut self.unk_31c, down, 5, 0x7D0);
    }

    /// `func_808FFBBC`: he turns to Link, faster and faster.
    fn func_808ffbbc(&mut self, arg2: bool) {
        if arg2 || self.unk_313 {
            approach_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player, 5, self.unk_320 as i32 as i16);
            let (most, step) = if self.unk_334 != 0 { (5000.0, 200.0) } else { (3000.0, 30.0) };
            approach_f(&mut self.unk_320, most, 1.0, step);
        } else {
            self.unk_320 = 0.0;
        }
    }

    /// `func_808FFC84`: Link before him or not, and what's targeted: his face, or his tail.
    fn func_808ffc84(&mut self) {
        self.unk_313 = facing_player(&self.actor);
        self.actor.focus_pos = if self.unk_313 { self.unk_1b8 } else { self.unk_1c4 };
    }

    /// `func_808FFCFC`: Link near and before him, or a wall in his way: he strikes.
    fn func_808ffcfc(&mut self, play: &mut PlayState) {
        let near = self.actor.xz_dist_to_player < 150.0 && facing_player(&self.actor);
        if near || (self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 && self.func_808ffa24(play)) {
            self.unk_311 = 0;
            self.func_80900580();
            play.audio.stop_sfx_by_id(NA_SE_EN_MGANON_UNARI);
        }
    }

    // --- On guard.

    /// `func_808FFDB0`.
    pub fn func_808ffdb0(&mut self, play: &mut PlayState) {
        self.morph_to_loop("gGanonGuardIdleAnim", -10.0);
        self.action = Action::Guard;
        self.unk_1a2[0] = if self.unk_334 != 0 { play.rand.zero_float(30.0) as i32 as i16 } else { 40 };
        self.unk_336 = 1;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.unk_228 = 1.0;
        self.unk_224 = 1.0;
    }

    /// A growl every 30 to 79 frames.
    fn growl(&mut self, play: &mut PlayState) {
        if self.unk_390 == 0 {
            self.unk_390 = play.rand.zero_float(50.0) as i32 as i16 + 30;
            self.sfx(play, NA_SE_EN_MGANON_UNARI);
        }
    }

    /// `func_808FFEBC`.
    fn func_808ffebc(&mut self, play: &mut PlayState) {
        self.growl(play);
        self.skel.update();
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 1.0);
        if self.unk_1a2[0] == 0 {
            self.func_809002cc(play);
        } else if self.unk_1a2[1] == 0 {
            self.func_808ffcfc(play);
        }
        self.func_808ffac8(false);
        self.func_808ffbbc(false);
    }

    /// `func_808FFF90`.
    fn func_808fff90(&mut self) {
        self.morph_to_loop("gGanonGuardIdleAnim", -10.0);
        self.action = Action::Blocked;
        self.unk_1a2[0] = 40;
    }

    /// `func_808FFFE0`: he shakes his head.
    fn func_808fffe0(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 1.0);
        if self.unk_1a2[0] == 0 {
            self.func_809002cc(play);
        }
        let t = self.unk_1a2[0];
        let target = if (10..30).contains(&t) { (sin_i(t as i32 * 0x3000) * 0x2000 as f32) as i32 as i16 } else { 0 };
        approach_s(&mut self.unk_31a, target, 2, 0x4000);
    }

    // --- Under the light arrow, hurt.

    /// `func_809000A0`.
    pub fn func_809000a0(&mut self) {
        // Loops, this and the end's, each left on its last frame.
        self.loop_to_end("gGanonStunStartAnim", -2.0);
        self.unk_1ac = 0;
        self.action = Action::Stunned;
    }

    /// `func_80900104`.
    fn func_80900104(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 1.0);
        match self.unk_1ac {
            0 => {
                if self.anim_done() {
                    self.unk_1ac = 1;
                    self.morph_to_loop("gGanonStunLoopAnim", 0.0);
                    self.unk_1a2[0] = 80;
                }
            }
            1 => {
                if self.unk_1a2[0] == 0 {
                    self.unk_1ac = 2;
                    self.loop_to_end("gGanonStunEndAnim", -5.0);
                }
            }
            2 => {
                if self.anim_done() {
                    self.func_809002cc(play);
                }
            }
            _ => {}
        }
    }

    /// `func_80900210`.
    fn func_80900210(&mut self) {
        self.play_once_to_end("gGanonDamageAnim", -3.0);
        self.action = Action::Damaged;
    }

    /// `func_8090026C`.
    fn func_8090026c(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 2.0);
        if self.anim_done() {
            self.func_809002cc(play);
        }
    }

    // --- To Link.

    /// `func_809002CC`.
    pub fn func_809002cc(&mut self, play: &mut PlayState) {
        self.morph_to_loop("gGanonGuardWalkAnim", -10.0);
        self.action = Action::Walk;
        self.unk_338 = 0;
        self.unk_1a2[0] = 100;
        self.unk_390 = play.rand.zero_float(50.0) as i32 as i16 + 50;
    }

    /// `func_80900344`: on guard within 200, else at a walk, faster the further.
    fn func_80900344(&mut self, play: &mut PlayState) {
        self.growl(play);
        approach_f(&mut self.unk_324, 255.0, 1.0, 10.0);
        let speed = if self.unk_338 != 0 {
            if self.skel.on_frame(13.0) {
                self.func_808fd4d4(play, 1, 3);
            } else if self.skel.on_frame(28.0) {
                self.func_808fd4d4(play, 2, 3);
            }
            let dist = self.actor.xz_dist_to_player;
            if dist < 200.0 {
                self.unk_338 = 0;
                self.morph_to_loop("gGanonGuardWalkAnim", -10.0);
            } else {
                self.skel.play_speed = (((dist - 300.0) * 0.005) + 1.0).min(2.0);
                if self.unk_334 != 0 {
                    self.skel.play_speed *= 1.5;
                }
            }
            self.skel.play_speed * 3.0
        } else {
            if self.actor.xz_dist_to_player >= 200.0 {
                self.unk_338 = 1;
                self.morph_to_loop("gGanonWalkAnim", -10.0);
            }
            2.0
        };
        self.skel.update();
        approach_f(&mut self.actor.speed_xz, speed, 0.5, 1.0);
        if self.unk_1a2[0] == 0 {
            self.func_808ffdb0(play);
        } else {
            self.func_808ffcfc(play);
        }
        self.func_808ffac8(true);
        self.func_808ffbbc(true);
    }

    // --- His swords.

    /// `func_80900580`.
    pub fn func_80900580(&mut self) {
        self.play_once_to_end(if self.unk_311 == 0 { "gGanonLeftSwordSwingAnim" } else { "gGanonRightSwordSwingAnim" }, -5.0);
        self.unk_198 = (self.unk_194 - 15.0) - 5.0;
        self.action = Action::Swing;
    }

    /// `func_80900650`: the left, then, Link still there, the right.
    fn func_80900650(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(self.unk_198) {
            self.sfx(play, NA_SE_EN_MGANON_SWORD);
            self.sfx(play, NA_SE_EN_MGANON_ROAR);
        }
        let (frame, strike) = (self.skel.cur_frame, self.unk_198);
        if self.unk_311 == 0 {
            if (strike - 4.0) < frame && frame < (strike + 6.0) {
                self.unk_312 = 1;
            }
        } else if ((strike - 4.0) + 4.0) < frame && frame < (strike + 6.0) {
            self.unk_312 = 2;
        }
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 1.0);
        if self.anim_done() {
            self.unk_311 = 1 - self.unk_311;
            if self.unk_311 == 1 && self.actor.xz_dist_to_player < 250.0 && self.unk_313 {
                self.func_80900580();
            } else {
                self.func_808ffdb0(play);
            }
        }
        self.func_808ffac8(false);
        if self.unk_334 == 0 && self.unk_311 == 0 {
            self.unk_320 = 0.0;
        } else {
            self.func_808ffbbc(false);
        }
    }

    // --- What strikes him, and Link.

    /// How far Link is from the ring of fire's middle.
    fn off_middle(play: &PlayState) -> (f32, f32) {
        let p = player_pos(play);
        (RING_MIDDLE - p.x, RING_MIDDLE - p.z)
    }

    /// `sqrtf(SQ(dx) + SQ(dz)) <= 784.0f`: Link's within the ring of fire.
    pub(crate) fn in_ring(play: &PlayState) -> bool {
        let (dx, dz) = Self::off_middle(play);
        (sq(dx) + sq(dz)).sqrt() <= RING_RADIUS
    }

    /// `func_80902348`: a sword on Link; the ring of fire.
    fn func_80902348(&mut self, play: &mut PlayState) {
        if self.unk_316 == 0 {
            for e in &mut self.unk_444.elements {
                if e.info.ac_elem_flags & ACELEM_HIT != 0 {
                    e.info.ac_elem_flags &= !ACELEM_HIT;
                } else if e.info.at_elem_flags & ATELEM_HIT != 0 {
                    e.info.at_elem_flags &= !ATELEM_HIT;
                    let aside = if self.unk_312 == 1 { 0x1800 } else { 0 };
                    actor_set_player_knockback_large(play, 15.0, self.actor.yaw_towards_player.wrapping_add(aside), 2.0, 0);
                    self.zelda_set_3c8(play, 8);
                    self.unk_316 = 10;
                    break;
                }
            }
        }
        if self.unk_324 > 0.0 && !Self::in_ring(play) {
            let (dx, dz) = Self::off_middle(play);
            burn_player(play);
            actor_set_player_knockback_large(play, 10.0, atan2_s(dz, dx), 0.0, 0x10);
            self.zelda_set_3c8(play, 8);
        }
    }

    /// What struck `unk_424`'s element `i`, once.
    fn take_ac_hit(&mut self, i: usize) -> Option<u32> {
        let e = &mut self.unk_424.elements[i].info;
        if e.ac_elem_flags & ACELEM_HIT == 0 {
            return None;
        }
        e.ac_elem_flags &= !ACELEM_HIT;
        Some(e.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags))
    }

    /// He's hurt: the time he can't be again, the red, the cry.
    fn hurt(&mut self, play: &mut PlayState) {
        self.unk_316 = 60;
        self.unk_342 = 5;
        self.sfx(play, NA_SE_EN_MGANON_DAMAGE);
        play.audio.stop_sfx_by_id(NA_SE_EN_MGANON_UNARI);
    }

    /// `BossGanon2_CollisionCheck`: his head when Link's before him, his tail when he's behind.
    fn collision_check(&mut self, play: &mut PlayState) {
        if self.unk_316 != 0 || (self.unk_334 == 0 && self.action == Action::Downed) {
            for e in &mut self.unk_424.elements {
                e.info.ac_elem_flags &= !ACELEM_HIT;
            }
        }
        if self.unk_313 {
            if self.action == Action::Blocked {
                return;
            }
            let Some(dmg_flags) = self.take_ac_hit(0) else { return };
            if dmg_flags & DMG_ARROW_LIGHT != 0 && self.action != Action::Downed {
                self.func_809000a0();
                self.sfx(play, NA_SE_EN_FANTOM_HIT_THUNDER);
                self.sfx(play, NA_SE_EN_MGANON_DAMAGE);
                play.audio.stop_sfx_by_id(NA_SE_EN_MGANON_UNARI);
            } else if self.action == Action::Downed && dmg_flags & DMG_MASTER != 0 {
                self.hurt(play);
                self.actor.col_chk_info.health = self.actor.col_chk_info.health.wrapping_sub(2);
                let health = self.actor.col_chk_info.health as i8;
                if health <= 20 && self.unk_334 == 0 {
                    self.func_80900818(play);
                } else if health <= 0 {
                    self.func_80901020(play);
                } else {
                    self.func_80900210();
                }
            } else if self.action != Action::Downed {
                self.func_808fff90();
                self.sfx(play, NA_SE_IT_HOOKSHOT_REFLECT);
            }
        } else if let Some(dmg_flags) = self.take_ac_hit(15) {
            self.unk_344 = 0x32;
            self.hurt(play);
            let damage = if dmg_flags & DMG_MASTER == 0 {
                1
            } else if dmg_flags & DMG_JUMP_MASTER != 0 {
                4
            } else {
                2
            };
            self.actor.col_chk_info.health = self.actor.col_chk_info.health.wrapping_sub(damage);
            let health = self.actor.col_chk_info.health as i8;
            if health <= 20 && self.unk_334 == 0 {
                self.func_80900818(play);
            } else if health <= 0 && damage >= 2 {
                self.func_80901020(play);
            } else {
                if health <= 0 {
                    self.actor.col_chk_info.health = 1;
                }
                self.func_80900210();
            }
        }
    }

    // --- The update.

    /// `actionFunc(this, play)`.
    fn act(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Intro => self.func_808fd5f4(play),
            Action::Guard => self.func_808ffebc(play),
            Action::Blocked => self.func_808fffe0(play),
            Action::Stunned => self.func_80900104(play),
            Action::Damaged => self.func_8090026c(play),
            Action::Walk => self.func_80900344(play),
            Action::Swing => self.func_80900650(play),
            Action::Downed => self.func_80900890(play),
            Action::Finished => self.func_8090120c(play),
        }
    }

    /// The tail: it sways, stiffer as he stands, and thrashes, hurt.
    fn sway_tail(&mut self) {
        let (a, b) = (&mut self.unk_360, &mut self.unk_370);
        if self.unk_344 != 0 {
            self.unk_344 -= 1;
            approach_f(&mut a.x, 5000.0, 0.5, 3000.0);
            approach_f(&mut b.x, 5500.0, 0.5, 3000.0);
            approach_f(&mut a.z, 8000.0, 0.1, 4000.0);
            approach_f(&mut b.z, 8000.0, 0.1, 4000.0);
            approach_s(&mut self.unk_346, 0xFA0, 0xA, 0x7D0);
        } else {
            a.y = 14000.0;
            approach_f(&mut a.x, 2000.0, 0.1, 100.0);
            b.y = 12000.0;
            approach_f(&mut b.x, 1500.0, 0.1, 100.0);
            let (far, step, up) = if matches!(self.action, Action::Guard | Action::Blocked | Action::Stunned) { (1000.0, 100.0, -0xFA0) } else { (5000.0, 200.0, 0) };
            approach_f(&mut a.z, far, 0.1, step);
            approach_f(&mut b.z, far, 0.1, step);
            approach_s(&mut self.unk_346, up, 0xA, 0x64);
        }
        if self.unk_39c != 75 {
            self.unk_35c += self.unk_360.x;
            self.unk_36c += self.unk_370.x;
        }
        if self.unk_337 == 2 {
            self.unk_370.z = 0.0;
            self.unk_360.z = 0.0;
        }
        for i in 0..5 {
            let f = [0.2, 0.5, 1.0, 1.0, 1.0][i];
            let wave = |t: f32, v: Vec3| (sin_i((t as i32 as i16) as i32 + i as i32 * (v.y as i32 as i16) as i32) * f * v.z) as i32 as i16;
            self.unk_348[i] = wave(self.unk_35c, self.unk_360);
            self.unk_352[i] = wave(self.unk_36c, self.unk_370);
        }
    }

    /// The lightning: every 8 to 37 frames, or 10 to 69.
    fn update_lightning(&mut self, play: &mut PlayState) {
        if self.unk_332 == 0 && self.unk_336 != 0 {
            self.unk_332 = if self.unk_336 == 2 { play.rand.zero_float(30.0) as i32 as i16 + 8 } else { play.rand.zero_float(60.0) as i32 as i16 + 0xA };
            self.unk_339 = 0;
            play.env_ctx.prev_light_setting = 0;
            play.env_ctx.light_setting = play.rand.zero_float(1.9) as i32 as usize + 1;
            play.env_ctx.light_blend = 1.0;
            self.thunder_pos = Vec3::ZERO;
            if play.rand.zero_one() < 0.5 {
                self.thunder_pos.z = play.rand.zero_float(1000.0);
            }
            self.sfx_at(play, 1, NA_SE_EV_LIGHTNING);
            self.unk_328 = 0xFF;
            self.unk_330 = 5;
            self.unk_32c = 0.0;
            self.unk_340 = play.rand.zero_float(10000.0) as i32 as i16;
        } else if self.unk_332 != 0 {
            self.unk_332 -= 1;
        }
    }

    /// The arena's light, by `unk_339`, and the sky's.
    fn update_light(&mut self, play: &mut PlayState) {
        let frames = play.gameplay_frames as i32;
        let e = &mut play.env_ctx;
        if e.light_blend > 0.0 && self.unk_336 != 0 {
            e.custom_skybox_filter = true;
            e.skybox_filter_color = [255, 255, 255, (e.light_blend * 200.0) as i32 as u8];
        } else {
            e.custom_skybox_filter = false;
        }
        e.light_setting_override = 0;
        e.light_blend_override = LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
        let mut flicker = |blend: &mut f32, speed: i32| {
            approach_f(&mut self.unk_33c, 0.69, 1.0, 0.05);
            *blend = (sin_i(frames.wrapping_mul(speed)) * 0.15) + (0.15 + self.unk_33c);
        };
        // The settings between which, then the blend.
        let settings = match self.unk_339 {
            3 => Some((3, 4)),
            4 => Some((5, 6)),
            5 => Some((6, 7)),
            55 => Some((2, 0)),
            6 => Some((2, 8)),
            7 => Some((0, 8)),
            20 => Some((0, 9)),
            21 => Some((10, 9)),
            22 => Some((10, 11)),
            23 => Some((9, 11)),
            24 => Some((0, 12)),
            _ => None,
        };
        if let Some((prev, next)) = settings {
            e.prev_light_setting = prev;
            e.light_setting = next;
        }
        match self.unk_339 {
            0 => approach_zero_f(&mut e.light_blend, 1.0, 0.1),
            3 | 4 => approach_f(&mut e.light_blend, 1.0, 1.0, 0.0125),
            5 => flicker(&mut e.light_blend, 0x5000),
            55 => approach_zero_f(&mut e.light_blend, 1.0, 0.05),
            6 => flicker(&mut e.light_blend, 0x7000),
            7 => approach_zero_f(&mut e.light_blend, 1.0, 0.02),
            _ => {}
        }
        if self.unk_339 >= 0 {
            self.unk_339 = 0;
        }
    }

    /// `D_80906D78`: a hundred pieces of the rubble up and out of the pile.
    fn burst_out(&mut self, play: &mut PlayState) {
        if !std::mem::take(&mut self.burst) {
            return;
        }
        for _ in 0..100 {
            let angle = play.rand.zero_float(2.0 * PI);
            let out = play.rand.zero_float(40.0) + 10.0;
            let (x, z) = (angle.cos() * out, angle.sin() * out);
            let vel = Vec3::new(x, play.rand.zero_float(15.0) + 15.0, z);
            let mut pos = self.actor.world_pos;
            pos.y = 1200.0;
            pos.x += vel.x * 10.0 * 0.1;
            pos.z += vel.z * 10.0 * 0.1;
            let scale = play.rand.zero_float(0.3) + 0.2;
            self.func_808fd27c(play, pos, vel, scale);
        }
    }
}

/// `SQ`.
pub(crate) fn sq(f: f32) -> f32 {
    f * f
}

impl ActorImpl for BossGanon2 {
    actor_base!();

    /// `BossGanon2_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.unk_337 == 1 {
            approach_zero_f(&mut self.unk_30c, 1.0, 0.5);
        }
        self.func_808ffc84();
        self.unk_312 = 0;
        self.unk_19c = self.unk_19c.wrapping_add(1);
        self.actor.scale = Vec3::splat(0.01);
        self.act(play);
        for t in self.unk_1a2.iter_mut().chain([&mut self.unk_316, &mut self.unk_342, &mut self.unk_390, &mut self.unk_392]) {
            if *t != 0 {
                *t -= 1;
            }
        }
        self.actor.move_forward();
        self.actor.shape_rot = self.actor.world_rot;
        if self.unk_335 != 0 {
            self.actor.update_bg_check_info(&play.col, 60.0, 60.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                if self.actor.velocity.y < -5.0 {
                    play.actor_request_quake_and_rumble(self.actor.xyz_dist_to_player_sq, 5, 20);
                    play.audio.play_sfx_centered(NA_SE_IT_BOMB_EXPLOSION);
                }
                self.actor.velocity.y = 0.0;
            }
        }
        if self.unk_19c & 0x1F == 0 && play.rand.zero_one() < 0.3 {
            self.unk_318 = 4;
        }
        self.unk_310 = D_80907074[self.unk_318 as usize];
        if self.unk_318 != 0 {
            self.unk_318 -= 1;
        }
        self.unk_1b0 = (sin_i(self.unk_19c as i32 * 0x2AAA) * 64.0) + 191.0;
        self.sway_tail();
        self.func_808ff898(play);
        self.func_80902348(play);
        play.collision_check_set_oc(&self.actor, 0, &mut self.unk_424);
        if self.action != Action::Finished {
            self.collision_check(play);
            play.collision_check_set_ac(&self.actor, 0, &mut self.unk_424);
            play.collision_check_set_oc(&self.actor, 1, &mut self.unk_444);
            play.collision_check_set_ac(&self.actor, 1, &mut self.unk_444);
            if self.cam.id == SUB_CAM_ID_DONE {
                play.collision_check_set_at(&self.actor, 1, &mut self.unk_444);
            }
        }
        self.update_lightning(play);
        self.update_light(play);
        self.burst_out(play);
        self.unk_388 += 0.15;
        self.update_effects(play);
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        self.update_drawn(play);
    }

    fn render_state(&self) -> RenderState {
        self.state_to_draw()
    }

    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        self.draw_state(rs, view, out);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        Some(ColliderMut::JntSph(if id == 0 { &mut self.unk_424 } else { &mut self.unk_444 }))
    }

    fn sfx_pos(&self, i: u8) -> Vec3 {
        if i == 0 { D_80906D6C } else { self.thunder_pos }
    }
}

/// The fight's meshes (`boss_ganon2_draw`).
pub fn bakes() -> Vec<MeshBake> {
    crate::boss_ganon2_draw::bakes()
}
