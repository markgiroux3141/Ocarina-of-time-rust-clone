//! `En_Ko` (`ovl_En_Ko/z_en_ko.c`): the Kokiri children, and Fado.
//!
//! In the original which child it is says where it's to be found at each point of the story, how it
//! stands there and what it says. Here it's wherever and whenever it's placed (`when`), and:
//!
//! - **`talks`** is its conversation (`kit_world::conversation`).
//! - **`pose`** is what it does (`sOsAnimeLookup`'s animations). Four of them are something it's busy
//!   with and leaves off when it's talked to: lifting a rock (`func_80A97D68`: it wipes its
//!   forehead), cutting grass (`func_80A97F70`) and punching (`func_80A98034`: it stands with its arms
//!   out), and backflips (`func_80A98174`: it stops once it has landed).
//! - **`turns`** is how it looks at Link in the others (`Npc_TrackPoint`): with its head, when he's
//!   in front of it, where he has to be to talk to it (`func_80A97EB0`); the same but from near only,
//!   and turning round to him once he talks to it, from any side (`func_80A97E18`); or round to him
//!   all the time (`func_80A97F20`). `looks_from` is where its head is meanwhile (`D_80A9A62C`).
//! - **`falls`**: it comes down to the floor (`D_80A9A730`), or stays at the height it's placed at.
//! - **`up_high`**: it's up on something, so Link can target it from further away and nothing on the
//!   ground bumps into it (child 5's target mode and OC flag).
//! - **`seen_within`**: it fades out beyond that far from Link (`func_80A98DB4`), and then can't be
//!   targeted: in the original 180 (240 for child 5) in Kokiri Forest and the Lost Woods.
//! - **`guards`**: it stays between Link and the way behind it, 80 from its spot (child 3 before the
//!   Kokiri Emerald, `func_80A995CC`).
//! - **`fairy`**: its fairy (`En_Elf`, `FAIRY_KOKIRI`).
//!
//! Drawn as `EnKo_Draw` does: the skeleton with the tunic and boots colours on segments 8 and 9,
//! the eyes on 0x0A, opaque at full alpha (`func_80034BA0`) and translucent while fading
//! (`func_80034CC4`), from meshes baked per head, eye and pass (docs/adr/0012-actor-bakes.md).
//!
//! Fado's trade in the Lost Woods and her laugh (`func_80A99438` to `func_80A99560`) aren't here
//! yet.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, sin_s};
use glam::{Mat4, Vec3};
use kit_project::{Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_2};
use kit_world::actor_ctx::{ACTORCAT_NPC, ActorImpl};
use kit_world::collision_check::*;
use kit_world::conversation::{TALKED, Talking};
use kit_world::npc::{NpcTrack, actor_update_fidget_tables, track_point};
use kit_world::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::skelanime_std::*;
use kit_world::things::{Thing, ThingKind};

use crate::en_elf::FAIRY_KOKIRI;

pub const ACTOR_EN_KO: i16 = 0x0163;
/// `ACTOR_EN_ELF`: the child's fairy (params 3).
const ACTOR_EN_ELF: i16 = 0x0018;



// `KokiriGender`: the index into `sHead` / `sSkeleton`.
const KO_BOY: usize = 0;
const KO_GIRL: usize = 1;
const KO_FADO: usize = 2;

// `OBJECT_*` (`object_table.h`).
const OBJECT_OS_ANIME: i16 = 0x00C5;
const OBJECT_KM1: i16 = 0x00FC;
const OBJECT_KW1: i16 = 0x00FD;
const OBJECT_FA: i16 = 0x013D;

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

/// `sHead`: the head's eye textures (`NULL` for the boys).
const HEAD_EYES: [Option<[&str; 3]>; 3] = [None, Some(["gKw1EyeOpenTex", "gKw1EyeHalfTex", "gKw1EyeClosedTex"]), Some(["gFaEyeOpenTex", "gFaEyeHalfTex", "gFaEyeClosedTex"])];
/// `sSkeleton`: the object and the skeleton, for a boy and a girl.
const SKELETONS: [(&str, &str); 2] = [("object_km1", "gKm1Skel"), ("object_kw1", "gKw1Skel")];

const BOY: ([u8; 3], [u8; 3]) = ([0, 130, 70], [110, 170, 20]);
const GIRL: ([u8; 3], [u8; 3]) = ([70, 190, 60], [100, 30, 0]);

/// `pose`'s names, and which of `sAnimationInfo` each is.
pub const POSES: [(&str, u8); 26] = [
    ("idle", 5),
    ("blocking_the_way", 0),
    ("fists_together", 2),
    ("kneeling", 3),
    ("arms_held_out", 4),
    ("lifting_rock", 8),
    ("reclining", 9),
    ("reclining_sitting_up", 10),
    ("punching", 11),
    ("hand_on_chest", 12),
    ("hands_on_hips", 13),
    ("sitting", 14),
    ("sitting_arms_and_legs_crossed", 15),
    ("apprehensive", 16),
    ("leaning_on_arms", 17),
    ("reclining_leaning_back", 18),
    ("cutting_grass", 19),
    ("backflips", 20),
    ("leaning_forward", 21),
    ("right_arm_up", 22),
    ("arms_behind_back", 23),
    ("standing", 24),
    ("sitting_legs_crossed", 25),
    ("sitting_arms_up", 26),
    ("sitting_head_on_hand", 27),
    ("sitting_digging", 28),
];
const POSE_NAMES: &[&str] = &{
    let mut n = [""; POSES.len()];
    let mut i = 0;
    while i < n.len() {
        n[i] = POSES[i].0;
        i += 1;
    }
    n
};

/// `turns`.
pub const TURNS: &[&str] = &["head", "when_talking", "always"];

const BOYS: &[Setting] = &settings(BOY.0, BOY.1);
const GIRLS: &[Setting] = &settings(GIRL.0, GIRL.1);
const FACTS: &[Fact] = &[Fact::new(TALKED, "Link has heard them out")];

const fn child(name: &'static str, about: &'static str, needs: &'static [&'static str], look: usize) -> ThingKind {
    let settings: &'static [Setting] = match look {
        KO_BOY => BOYS,
        _ => GIRLS,
    };
    ThingKind {
        prefab: Prefab { name, about, settings, facts: FACTS, acts: &[] },
        id: ACTOR_EN_KO,
        category: ACTORCAT_NPC,
        flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        // They come at once, and stand up once they're loaded.
        object: "gameplay_keep",
        needs,
        look,
        init: EnKo::init,
    }
}

const fn settings(tunic: [u8; 3], boots: [u8; 3]) -> [Setting; 12] {
    [
        Setting::new("talks", Kind::Talk, "what they say"),
        Setting::new("pose", Kind::Choice(POSE_NAMES), "what they do; lifting_rock, cutting_grass, punching and backflips they leave off to talk"),
        Setting::new("turns", Kind::Choice(TURNS), "head: they look at a Link in front of them, who can talk to them from there; when_talking: he can from any side, and they turn round to him; always: they turn to him wherever he goes. The poses they leave off to talk have ways of their own"),
        Setting::new("looks_from", Kind::Number(-100.0, 100.0, Some(0.0)), "how much higher than standing their head is as they look at Link; lower for one who sits, as -30"),
        Setting::new("tunic", Kind::Color(tunic), "their tunic's colour"),
        Setting::new("boots", Kind::Color(boots), "their boots' colour"),
        Setting::new("fairy", Kind::YesNo(true), "their fairy is with them"),
        Setting::new("falls", Kind::YesNo(true), "they come down to the floor; no: they stay at the height they're placed at, as on a chair"),
        Setting::new("up_high", Kind::YesNo(false), "they're up on something: Link can target them from further away"),
        Setting::new("seen_within", Kind::Number(0.0, 5000.0, Some(0.0)), "they fade away when Link is further than this; 0: they never do"),
        Setting::new("guards", Kind::YesNo(false), "they keep between Link and what's behind them, 80 from their spot"),
        REMEMBERED,
    ]
}

pub static KINDS: [ThingKind; 3] = [
    child("people/kokiri_boy", "a boy of the Kokiri", &["object_os_anime", "object_km1"], KO_BOY),
    child("people/kokiri_girl", "a girl of the Kokiri", &["object_os_anime", "object_kw1"], KO_GIRL),
    child("people/fado", "Fado, the Kokiri girl with the buns", &["object_os_anime", "object_kw1", "object_fa"], KO_FADO),
];

/// `sAnimationInfo`: animation (`object_os_anime`), speed, start, end, mode, morph frames.
const ANIMATION_INFO: [(&str, f32, f32, f32, u8, f32); 34] = [
    ("gKokiriBlockingAnim", 1.0, 2.0, 14.0, ANIMMODE_LOOP_PARTIAL, 0.0),
    ("gKokiriBlockingAnim", 0.0, 1.0, 1.0, ANIMMODE_LOOP_PARTIAL, 0.0),
    ("gKokiriStandUpAnim", 0.0, 0.0, 0.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriStandUpAnim", 0.0, 1.0, 1.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriStandUpAnim", 0.0, 2.0, 2.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriIdleAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriIdleAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -10.0),
    ("gKokiriLaughingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -10.0),
    ("gKokiriLiftingRockAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningStandingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningSittingUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriPunchingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingHandOnChestAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingHandsOnHipsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingCrossedArmsLegsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingApprehensiveAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriLeaningOnArmsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningLeaningBackAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriCuttingGrassAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriBackflipAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriLeaningForwardAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingRightArmUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingArmsBehindBackAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingCrossedLegsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingArmsUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingHeadOnHandAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingDiggingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriBlockingAnim", 0.0, 1.0, 1.0, ANIMMODE_LOOP_PARTIAL, -8.0),
    ("gKokiriCuttingGrassAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriPunchingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriWipingForeheadAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriLiftingRockAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
];

// `EnKoAnimation` indices used by name.
const ENKO_ANIM_BLOCKING_STATIC: usize = 29;
const ENKO_ANIM_CUTTING_GRASS: usize = 30;
const ENKO_ANIM_PUNCHING: usize = 31;
const ENKO_ANIM_WIPING_FOREHEAD: usize = 32;
const ENKO_ANIM_LIFTING_ROCK: usize = 33;

/// The segments `EnKo_Draw` binds: 8 the tunic's env colour, 9 the boots', 0x0E the
/// `gDPSetEnvColor(0, 0, 0, alpha)` of `func_80034BA0` / `func_80034CC4`.
const SEG_TUNIC: u8 = 0x08;
const SEG_BOOTS: u8 = 0x09;
const SEG_ALPHA: u8 = 0x0E;
/// The eyes (`gSPSegment(0x0A, eyeTexture)`) and the render mode (`gSPSegment(0x0C, ...)`).
const SEG_EYES: u8 = 0x0A;
const SEG_RENDER_MODE: u8 = 0x0C;

/// `func_80034B54`: `gDPSetRenderMode(G_RM_FOG_SHADE_A, AA_EN | Z_CMP | Z_UPD | IM_RD |
/// CLR_ON_CVG | CVG_DST_WRAP | ZMODE_XLU | FORCE_BL | GBL_c2(G_BL_CLR_IN, G_BL_A_IN,
/// G_BL_CLR_MEM, G_BL_1MA))`: `G_SETOTHERMODE_L`, shift 3, length 29.
const XLU_RENDER_MODE: (u32, u32) = (0xE200_001C, 0xC810_49F8);

/// The bake of a head (`KO_*`), an eye (0..2) and a pass.
fn bake_name(head: usize, eye: usize, xlu: bool) -> String {
    let pass = if xlu { "xlu" } else { "opa" };
    match head {
        KO_BOY => format!("En_Ko/km1_{pass}"),
        KO_GIRL => format!("En_Ko/kw1_{pass}_eye{eye}"),
        _ => format!("En_Ko/fa_{pass}_eye{eye}"),
    }
}

/// The meshes `EnKo_Draw` draws: each head with each eye (the boys have none), opaque and
/// translucent.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for head in [KO_BOY, KO_GIRL, KO_FADO] {
        let eyes = if head == KO_BOY { 1 } else { 3 };
        for eye in 0..eyes {
            for xlu in [false, true] {
                // The legs' (and body's) skeleton: a boy's for the boys, a girl's for the girls and Fado.
                let (object, skel) = if head == KO_BOY { ("object_km1", "gKm1Skel") } else { ("object_kw1", "gKw1Skel") };
                let mut segments = vec![
                    (SEG_TUNIC, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_BOOTS, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_RENDER_MODE, BakeSegment::Commands(if xlu { vec![XLU_RENDER_MODE] } else { Vec::new() })),
                ];
                if let Some(e) = HEAD_EYES[head] {
                    let file = if head == KO_FADO { "object_fa" } else { "object_kw1" };
                    segments.push((SEG_EYES, BakeSegment::Texture { file: file.into(), symbol: e[eye].into() }));
                }
                // EnKo_OverrideLimbDraw, limb 15: the head's list (a boy's and a girl's are their
                // skeleton's own; Fado's is from object_fa, drawn with it on segment 6).
                let limbs = if head == KO_FADO { vec![LimbOverride { limb: 14, file: "object_fa".into(), symbol: "gFaDL".into() }] } else { Vec::new() };
                v.push(MeshBake {
                    name: bake_name(head, eye, xlu),
                    object: object.into(),
                    segments,
                    prelude: vec![SEG_ALPHA],
                    body: BakeBody::Skeleton { file: object.into(), symbol: skel.into(), limbs },
                });
            }
        }
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A99048`: waiting for the objects.
    WaitObjects,
    /// `func_80A99384`: standing.
    Idle,
    /// `func_80A995CC`: guarding the way.
    Guard,
}

pub struct EnKo {
    pub actor: Actor,
    pub skel: Option<SkelAnimeStd>,
    pub skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    thing: Arc<Thing>,
    pub talking: Talking,
    pub collider: ColliderCylinder,
    /// `interactInfo`.
    pub interact_info: NpcTrack,
    pub blink_timer: i16,
    pub eye_texture_index: i16,
    pub appear_dist: f32,
    pub look_dist: f32,
    pub model_alpha: f32,
    pub fidget_table_y: [i16; 16],
    pub fidget_table_z: [i16; 16],
    pose: usize,
    turns: usize,
    animations: Vec<AnimationInfo>,
}

impl EnKo {
    /// `EnKo_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        Box::new(EnKo {
            actor,
            skel: None,
            skeleton: None,
            action: Action::WaitObjects,
            talking: Talking::new(&thing, "talks"),
            pose: POSES[thing.settings.choice("pose")].1 as usize,
            turns: thing.settings.choice("turns"),
            thing,
            collider: ColliderCylinder::default(),
            interact_info: NpcTrack::default(),
            blink_timer: 0,
            eye_texture_index: 0,
            appear_dist: 0.0,
            look_dist: 0.0,
            model_alpha: 0.0,
            fidget_table_y: [0; 16],
            fidget_table_z: [0; 16],
            animations: Vec::new(),
        })
    }

    fn head(&self) -> usize {
        self.thing.kind.look
    }

    fn talks(&self) -> bool {
        self.interact_info.talk_state != 0
    }

    /// `Animation_ChangeByInfo(&skelAnime, sAnimationInfo, i)`.
    fn change_anim(&mut self, i: usize) {
        if let (Some(s), Some(info)) = (&mut self.skel, self.animations.get(i)) {
            s.change_by_info(info);
        }
    }

    fn anim_is(&self, name: &str) -> bool {
        self.skel.as_ref().is_some_and(|s| s.is(name))
    }

    /// `func_80A99048`: the skeleton, the collider, the animation, the
    /// fairy, and the first action.
    fn wait_objects(&mut self, play: &mut PlayState) {
        // `EnKo_IsOsAnimeLoaded`, `EnKo_AreObjectsLoaded`.
        let of: &[i16] = [&[OBJECT_KM1][..], &[OBJECT_KW1], &[OBJECT_KW1, OBJECT_FA]][self.head()];
        let banks = of.iter().chain([&OBJECT_OS_ANIME]).map(|&o| play.object_ctx.get_index(o));
        if !banks.into_iter().all(|b| b.is_some_and(|b| play.object_ctx.is_loaded(b))) {
            return;
        }
        let Some(assets) = play.assets.clone() else { return };
        self.actor.obj_bank_index = play.object_ctx.get_index(of[0]);
        self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        let (file, sym) = SKELETONS[(self.head() != KO_BOY) as usize];
        let skeleton = match assets.skeleton(file, sym) {
            Ok(s) => s,
            Err(e) => {
                log::error!("En_Ko: {e:#}");
                self.actor.kill();
                return;
            }
        };
        // SkelAnime_InitFlex(..., 16): the skeleton's 15 limbs and the root.
        self.skel = Some(SkelAnimeStd::init_flex(skeleton.limbs.len(), None));
        self.skeleton = Some(skeleton);
        self.animations = ANIMATION_INFO
            .iter()
            .filter_map(|&(name, play_speed, start_frame, frame_count, mode, morph_frames)| {
                let animation = assets.animation("object_os_anime", name).map_err(|e| log::error!("En_Ko: {e:#}")).ok()?;
                Some(AnimationInfo { animation, play_speed, start_frame, frame_count, mode, morph_frames })
            })
            .collect();
        if self.animations.len() != ANIMATION_INFO.len() {
            self.actor.kill();
            return;
        }
        self.actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, 18.0);
        self.collider = ColliderCylinder::new(&CYLINDER_INIT);
        self.actor.col_chk_info.set_info2(None, &COL_CHK_INFO_INIT);
        let up_high = self.thing.settings.yes("up_high");
        if up_high {
            self.collider.base.oc_flags1 |= 0x40;
        }
        self.change_anim(self.pose);
        self.actor.scale = Vec3::splat(0.01);
        // func_80A98CD8.
        self.actor.target_mode = if up_high { 1 } else { 6 };
        self.look_dist = 30.0 + self.collider.dim.radius as f32;
        self.appear_dist = self.thing.settings.number("seen_within").unwrap_or_default();
        self.model_alpha = 0.0;
        let pos = self.actor.world_pos;
        if self.thing.settings.yes("fairy")
            && let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ELF, pos, [0; 3], FAIRY_KOKIRI)
        {
            log::debug!("En_Ko's fairy: {e:?}");
        }
        self.action = Action::Idle;
        if self.thing.settings.yes("guards") {
            self.collider.dim.height += 200;
            self.action = Action::Guard;
        }
    }

    /// `func_80A995CC`: between Link and the way they guard, 80 from home.
    fn guard(&mut self, play: &PlayState) {
        let Some(pp) = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return };
        let home_yaw = kit_world::target::yaw_to(self.actor.home_pos, pp);
        self.actor.world_pos.x = self.actor.home_pos.x + 80.0 * sin_s(home_yaw);
        self.actor.world_pos.z = self.actor.home_pos.z + 80.0 * cos_s(home_yaw);
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        let talks = self.talks();
        let Some(skel) = &mut self.skel else { return };
        if !talks || !self.actor.is_targeted {
            let t = (self.actor.yaw_towards_player as f32 - home_yaw as f32).abs() * 0.001 * 3.0;
            skel.play_speed = if t < 1.0 { 1.0 } else { t.min(3.0) };
        } else {
            skel.play_speed = 1.0;
        }
    }

    /// `EnKo_IsWithinTalkAngle`.
    fn is_within_talk_angle(&self) -> bool {
        let d = (self.actor.yaw_towards_player as f32 - self.actor.shape_rot.y as f32) as i32 as i16;
        (d as i32).abs() < 0x3FFC
    }

    fn track(&mut self, play: &mut PlayState, preset: usize, forced: i16) {
        let mut t = self.interact_info;
        track_point(play, &mut self.actor, &mut t, preset, forced);
        self.interact_info = t;
    }

    fn sway(&mut self, play: &PlayState) {
        actor_update_fidget_tables(play, &mut self.fidget_table_y, &mut self.fidget_table_z, 16);
    }

    /// `func_80A97D68`.
    fn func_80a97d68(&mut self, play: &mut PlayState) -> bool {
        let forced = if self.talks() {
            if !self.anim_is("gKokiriWipingForeheadAnim") {
                self.change_anim(ENKO_ANIM_WIPING_FOREHEAD);
            }
            2
        } else {
            if !self.anim_is("gKokiriLiftingRockAnim") {
                self.change_anim(ENKO_ANIM_LIFTING_ROCK);
            }
            1
        };
        self.track(play, 2, forced);
        self.is_within_talk_angle()
    }

    /// `func_80A97E18`.
    fn func_80a97e18(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        let mut forced = if self.is_within_talk_angle() { 2 } else { 1 };
        if self.talks() {
            forced = 4;
        } else if self.look_dist < self.actor.xz_dist_to_player {
            forced = 1;
        }
        self.track(play, 2, forced);
        true
    }

    /// `func_80A97EB0`.
    fn func_80a97eb0(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        let r = self.is_within_talk_angle();
        self.track(play, 2, if r { 2 } else { 1 });
        r
    }

    /// `func_80A97F20` (and its copy `func_80A98124`).
    fn func_80a97f20(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        self.track(play, 2, 4);
        true
    }

    /// `func_80A97F70`.
    fn func_80a97f70(&mut self, play: &mut PlayState) -> bool {
        let forced = if self.talks() {
            if !self.anim_is("gKokiriBlockingAnim") {
                self.change_anim(ENKO_ANIM_BLOCKING_STATIC);
            }
            self.sway(play);
            2
        } else {
            if !self.anim_is("gKokiriCuttingGrassAnim") {
                self.change_anim(ENKO_ANIM_CUTTING_GRASS);
            }
            1
        };
        self.track(play, 5, forced);
        self.is_within_talk_angle()
    }

    /// `func_80A98034`.
    fn func_80a98034(&mut self, play: &mut PlayState) -> bool {
        let (forced, r) = if self.talks() {
            if !self.anim_is("gKokiriBlockingAnim") {
                self.change_anim(ENKO_ANIM_BLOCKING_STATIC);
            }
            self.sway(play);
            let r = self.is_within_talk_angle();
            (if r { 2 } else { 1 }, r)
        } else {
            if !self.anim_is("gKokiriPunchingAnim") {
                self.change_anim(ENKO_ANIM_PUNCHING);
            }
            (1, self.is_within_talk_angle())
        };
        self.track(play, 5, forced);
        r
    }

    /// `func_80A98174`.
    fn func_80a98174(&mut self, play: &mut PlayState) -> bool {
        let talks = self.talks();
        if let Some(s) = &mut self.skel {
            if talks {
                if s.on_frame(18.0) {
                    s.play_speed = 0.0;
                }
            } else if s.play_speed != 1.0 {
                s.play_speed = 1.0;
            }
        }
        let stopped = self.skel.as_ref().is_some_and(|s| s.play_speed == 0.0);
        if stopped {
            self.sway(play);
        }
        self.track(play, 2, if stopped { 2 } else { 1 });
        self.is_within_talk_angle()
    }

    /// `func_80A98ECC`: this frame's tracking.
    fn func_80a98ecc(&mut self, play: &mut PlayState) -> bool {
        match (POSES[self.thing.settings.choice("pose")].0, self.turns) {
            ("lifting_rock", _) => self.func_80a97d68(play),
            ("cutting_grass", _) => self.func_80a97f70(play),
            ("punching", _) => self.func_80a98034(play),
            ("backflips", _) => self.func_80a98174(play),
            (_, 1) => self.func_80a97e18(play),
            (_, 2) => self.func_80a97f20(play),
            _ => self.func_80a97eb0(play),
        }
    }

    /// `func_80A9877C`: track Link (in a cutscene, the view's eye), and talk.
    fn func_80a9877c(&mut self, play: &mut PlayState) {
        if play.cs_ctx.state != kit_world::cutscene::CS_STATE_IDLE {
            // The view's eye, 40 up (child 0 of the original's doesn't look; the debug camera isn't
            // ported).
            self.interact_info.target = play.view.eye;
            self.interact_info.eye_height = 40.0;
            self.track(play, 2, 2);
        } else {
            self.interact_info.target = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos).unwrap_or(self.actor.world_pos);
            self.interact_info.eye_height = self.thing.settings.number("looks_from").unwrap_or_default();
            if !self.func_80a98ecc(play) && !self.talks() {
                return;
            }
        }
        let thing = self.thing.clone();
        self.talking.update(play, &mut self.actor, &thing, self.look_dist);
        self.interact_info.talk_state = self.talking.state as i16;
    }

    /// `func_80A98DB4`: fading in and out by Link's distance (in Kokiri Forest and the Lost Woods),
    /// or in a cutscene by a quarter of the distance to the view's eye (the debug camera isn't
    /// ported).
    fn func_80a98db4(&mut self, play: &PlayState) {
        if self.appear_dist == 0.0 {
            self.model_alpha = 255.0;
            return;
        }
        let dist = if play.cs_ctx.state != kit_world::cutscene::CS_STATE_IDLE {
            // Math_Vec3f_DistXYZ(&this->actor.world.pos, &play->view.eye) * 0.25f.
            self.actor.world_pos.distance(play.view.eye) * 0.25
        } else {
            self.actor.xz_dist_to_player
        };
        let target = if self.appear_dist < dist { 0.0 } else { 255.0 };
        eng_math::smooth_step_to_f(&mut self.model_alpha, target, 0.3, 40.0, 1.0);
        if self.model_alpha < 10.0 {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        }
    }

    /// `EnKo_Blink`.
    fn blink(&mut self, play: &mut PlayState) {
        // DECR(blinkTimer) == 0.
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
            if self.blink_timer != 0 {
                return;
            }
        }
        self.eye_texture_index = self.eye_texture_index.wrapping_add(1);
        if HEAD_EYES[self.head()].is_some() && self.eye_texture_index >= 3 {
            self.blink_timer = play.rand.s16_offset(30, 30);
            self.eye_texture_index = 0;
        }
    }

    /// The limb matrices `EnKo_Draw` draws with: the pose, and `EnKo_OverrideLimbDraw`'s head
    /// and torso turns (limbs 15 and 8) and its sway of limbs 8, 9 and 12.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 2], torso: [i16; 2], sway: &[(usize, i16, i16)]) -> Vec<Mat4> {
        let r = binang_to_rad;
        skeleton.pose_override(joints, |limb, _pos, rot| {
            let mut pre = Mat4::IDENTITY;
            if limb == 8 {
                pre = Mat4::from_rotation_x(r(torso[1].wrapping_neg())) * Mat4::from_rotation_z(r(torso[0]));
            }
            if limb == 15 {
                pre = Mat4::from_translation(Vec3::new(1200.0, 0.0, 0.0))
                    * Mat4::from_rotation_x(r(head[1]))
                    * Mat4::from_rotation_z(r(head[0]))
                    * Mat4::from_translation(Vec3::new(-1200.0, 0.0, 0.0));
            }
            if let Some(&(_, a, b)) = sway.iter().find(|s| s.0 == limb) {
                rot[1] = (rot[1] as f32 + sin_s(a) * 200.0) as i32 as i16;
                rot[2] = (rot[2] as f32 + cos_s(b) * 200.0) as i32 as i16;
            }
            pre
        })
    }

    fn sway_of(a: &[i16; 16], b: &[i16; 16]) -> [(usize, i16, i16); 3] {
        [(8, a[8], b[8]), (9, a[9], b[9]), (12, a[12], b[12])]
    }
}

/// Indices into the render state's extras.
mod rs {
    /// `angles`: head x, y; torso x, y; then the sway (limbs 8, 9, 12: `fidgetTableY`, `fidgetTableZ`).
    pub const HEAD: usize = 0;
    pub const TORSO: usize = 2;
    pub const SWAY: usize = 4;
    /// `values`: `modelAlpha`.
    pub const ALPHA: usize = 0;
    /// `switches`: the eye texture.
    pub const EYE: usize = 0;
}

impl ActorImpl for EnKo {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnKo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action != Action::WaitObjects {
            if self.model_alpha as i32 != 0 {
                if let Some(s) = &mut self.skel {
                    s.update();
                }
                self.func_80a98db4(play);
                self.blink(play);
            } else {
                self.func_80a98db4(play);
            }
        }
        if !self.talks() {
            self.actor.move_forward();
        }
        if self.thing.settings.yes("falls") {
            self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
            self.actor.gravity = -1.0;
        } else {
            self.actor.gravity = 0.0;
        }
        match self.action {
            Action::WaitObjects => self.wait_objects(play),
            Action::Idle => {}
            Action::Guard => self.guard(play),
        }
        self.func_80a9877c(play);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }
    /// `EnKo_Draw`'s `shape.shadowAlpha = modelAlpha` (before `Actor_Draw`'s shadow reads it), and
    /// `EnKo_PostLimbDraw`, limb 15: the focus at the head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        self.actor.shape_shadow_alpha = self.model_alpha as i32 as u8;
        let (Some(skel), Some(skeleton)) = (&self.skel, &self.skeleton) else { return };
        let t = &self.interact_info;
        let bones = Self::pose(skeleton, &skel.joint_table, [t.head[0], t.head[1]], [t.torso[0], t.torso[1]], &Self::sway_of(&self.fidget_table_y, &self.fidget_table_z));
        let rs = RenderState::of(&self.actor);
        let m = kit_world::play::actor_draw_matrix(&rs);
        if let Some(head) = bones.get(14) {
            self.actor.focus_pos = (m * *head).transform_point3(Vec3::ZERO);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Some(s) = &self.skel {
            rs.joints = Some(eng_anim::anim::JointTable { rot: s.joint_table.clone(), face: 0 });
        }
        let t = &self.interact_info;
        let sway = Self::sway_of(&self.fidget_table_y, &self.fidget_table_z);
        rs.angles = vec![t.head[0], t.head[1], t.torso[0], t.torso[1], sway[0].1, sway[0].2, sway[1].1, sway[1].2, sway[2].1, sway[2].2];
        rs.values = vec![self.model_alpha];
        rs.switches = vec![self.eye_texture_index.clamp(0, 2) as u32];
        rs
    }
    /// `EnKo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        if rs.angles.len() < 10 || rs.values.is_empty() || rs.switches.is_empty() {
            return;
        }
        let alpha = rs.values[rs::ALPHA] as i32 as i16;
        if alpha == 0 {
            return;
        }
        let a = &rs.angles;
        let sway = [(8, a[rs::SWAY], a[rs::SWAY + 1]), (9, a[rs::SWAY + 2], a[rs::SWAY + 3]), (12, a[rs::SWAY + 4], a[rs::SWAY + 5])];
        let bones = Self::pose(skeleton, &joints.rot, [a[rs::HEAD], a[rs::HEAD + 1]], [a[rs::TORSO], a[rs::TORSO + 1]], &sway);
        let [tunic, boots] = ["tunic", "boots"].map(|c| self.thing.settings.color(c));
        let xlu = alpha != 255;
        let a8 = if xlu { alpha as u8 } else { 255 };
        let mut sv = SegmentValues::default();
        sv.env[SEG_TUNIC as usize] = Some([tunic[0], tunic[1], tunic[2], a8]);
        sv.env[SEG_BOOTS as usize] = Some([boots[0], boots[1], boots[2], a8]);
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, alpha.clamp(0, 255) as u8]);
        let key = MeshKey::named(keys::bake(&bake_name(self.head(), rs.switches[rs::EYE] as usize, xlu)));
        let cmd = DrawCmd { mesh: key, transform: kit_world::play::actor_draw_matrix(rs), bones, params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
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
