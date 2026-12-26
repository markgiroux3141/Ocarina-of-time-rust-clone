//! `Demo_Ec` (`ovl_Demo_Ec/z_demo_ec.c`): the people of Hyrule at the credits' feast in Lon Lon Ranch
//! (`spot20`'s layers 7 to 11), dancing, eating and sitting by the fire: 35 of them by `params`, each its
//! character's own object with an animation of `object_ec` (the last two but one: `object_gm`'s for
//! Medigoron, `object_ma2`'s for Malon, singing).
//!
//! Each waits for its two objects (`DemoEc_InitCommon`), then plays its animation looped, its root's
//! motion moving it (`AnimTaskQueue_AddActorMovement`), blinking if its face can. Two answer the
//! cutscene's cues: King Zora (channel 6) and Mido (channel 7) stand where the cue says and at cue 2
//! play their one: he gets up and dances, he hangs his head and sits.
//!
//! The 35 of the overlay's `Init`, `Update` and `Draw` functions are the same but for what's in
//! [`PEOPLE`], so they're a table here. The whole overlay is ported.
//!
//! `@bug (game)`: `DemoEc_DrawSkeletonCustomColor` gives segment 9 the first colour where it means the
//! second, so the Kokiri and the townspeople wear one colour (the second is never read).
//!
//! `@bug (game)`: `DemoEc_DrawWoman` puts her eyes on segments 8 and 9, but her head reads 0x0A, which
//! holds whatever was drawn before. No scene places her; here her eyes are on 0x0A too.
//!
//! Params: `person` (whole, 0 to 34; anything else is gone at once).
//! Flags: none; it reads the cutscene's cues, and `HIGH_SCORE(HS_FISHING)` for the pond's owner's hat.

use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::Mat4;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_1, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::message::HS_FISHING;
use oot_game::pack::{BakeBody, BakeSegment, ForeignAnim, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIM_FLAG_UPDATE_XZ, ANIM_FLAG_UPDATE_Y, ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::bg_mori::actor_base;
use crate::demo_effect::cue_on;

/// `ACTOR_DEMO_EC` (`actor_table.h`: 0x0182).
pub const ACTOR_DEMO_EC: i16 = 0x0182;
pub const OBJECT: &str = "object_ec";
/// `HS_FISH_STOLE_HAT` (`save.h`): the pond's owner has lost his hat.
pub const HS_FISH_STOLE_HAT: i32 = 0x1000;

/// `Demo_Ec_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DEMO_EC, name: "Demo_Ec", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `sInitFuncs`' index.
pub const PERSON: Field = Field::whole(
    "person",
    Kind::Named(&[
        (0, "Ingo"),
        (1, "Talon"),
        (2, "the windmill man"),
        (3, "a Kokiri boy"),
        (4, "a Kokiri girl"),
        (5, "the old man"),
        (6, "the bearded man"),
        (7, "the woman"),
        (8, "the old woman"),
        (9, "the boss carpenter"),
        (10, "a carpenter (Ichiro)"),
        (11, "a carpenter (Sabooro)"),
        (12, "a carpenter (Jiro)"),
        (13, "a carpenter (Shiro)"),
        (14, "a Kokiri boy, dancing"),
        (15, "a Kokiri girl, dancing"),
        (16, "a Gerudo with a bob"),
        (17, "a Gerudo with a fringe"),
        (18, "a Gerudo with spiky hair"),
        (19, "a Zora, dancing"),
        (20, "King Zora (cue channel 6)"),
        (21, "Mido (cue channel 7)"),
        (22, "a Cucco, jumping"),
        (23, "a Cucco, jumping another way"),
        (24, "a Cucco, walking"),
        (25, "the Cucco lady"),
        (26, "the potion shop's owner"),
        (27, "the Happy Mask Salesman"),
        (28, "the fishing pond's owner"),
        (29, "the Bombchu shop's owner"),
        (30, "a Goron"),
        (31, "a Goron, another dance"),
        (32, "Biggoron"),
        (33, "Medigoron"),
        (34, "Malon, singing"),
    ]),
    "who it is",
);

/// Demo_Ec's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PERSON],
    flags: &[],
    todo: false,
    objects: &[
        ObjectNeed::new("object_in").when("person", &[0]),
        ObjectNeed::new("object_ta").when("person", &[1]),
        ObjectNeed::new("object_fu").when("person", &[2]),
        ObjectNeed::new("object_km1").when("person", &[3, 14]),
        ObjectNeed::new("object_kw1").when("person", &[4, 15]),
        ObjectNeed::new("object_bji").when("person", &[5]),
        ObjectNeed::new("object_ahg").when("person", &[6]),
        ObjectNeed::new("object_bob").when("person", &[7]),
        ObjectNeed::new("object_bba").when("person", &[8]),
        ObjectNeed::new("object_toryo").when("person", &[9]),
        ObjectNeed::new("object_daiku").when("person", &[10, 11, 12, 13]),
        ObjectNeed::new("object_ge1").when("person", &[16, 17, 18]),
        ObjectNeed::new("object_zo").when("person", &[19]),
        ObjectNeed::new("object_kz").when("person", &[20]),
        ObjectNeed::new("object_md").when("person", &[21]),
        ObjectNeed::new("object_niw").when("person", &[22, 23, 24]),
        ObjectNeed::new("object_ane").when("person", &[25]),
        ObjectNeed::new("object_ds2").when("person", &[26]),
        ObjectNeed::new("object_os").when("person", &[27]),
        ObjectNeed::new("object_fish").when("person", &[28]),
        ObjectNeed::new("object_rs").when("person", &[29]),
        ObjectNeed::new("object_oF1d_map").when("person", &[30, 31, 32, 33]),
        ObjectNeed::new("object_gm").when("person", &[33]).note("his animation"),
        ObjectNeed::new("object_ma2").when("person", &[34]),
    ],
    texts: &[],
};

/// How the draw sets the segments.
#[derive(Clone, Copy)]
enum Face {
    /// `DemoEc_DrawSkeleton(eyeTexture, arg3)`: the eyes on segments 8 and 9, `arg3` on 9 instead.
    Eyes(&'static [&'static str], Option<&'static str>),
    /// `DemoEc_DrawSkeletonCustomColor(arg2, NULL, color1, color2)`: the eyes on 0x0A, `color1` on 8 and
    /// 9 (see the module's `@bug`).
    Colored(&'static [&'static str], [u8; 4]),
}
use Face::{Colored, Eyes};

/// A list after a limb's (1-based), by the `PostLimbDraw`.
type Extra = Option<(usize, &'static str)>;

struct Person {
    /// `sDrawObjects`, `sAnimationObjects`.
    object: &'static str,
    anim_object: &'static str,
    skel: &'static str,
    anim: &'static str,
    /// `func_8096D5D4` (the root's motion from its first frame's place) or `func_8096D64C` (from 0).
    from_first_frame: bool,
    /// The update calls `DemoEc_UpdateEyes`.
    blinks: bool,
    face: Face,
    /// `gDPSetEnvColor` before the skeleton: (0, 0, 0, 255), or the carpenters' own (limb 1's override).
    env: [u8; 4],
    extra: Extra,
}

const BLACK: [u8; 4] = [0, 0, 0, 255];

const fn person(object: &'static str, skel: &'static str, anim: &'static str, from_first_frame: bool, blinks: bool, face: Face) -> Person {
    Person { object, anim_object: OBJECT, skel, anim, from_first_frame, blinks, face, env: BLACK, extra: None }
}
const fn carpenter(env: [u8; 4], head: &'static str) -> Person {
    let p = person("object_daiku", "object_daiku_Skel_007958", "gDemoEcCarpenterAnim", true, false, Eyes(&[], None));
    Person { env, extra: Some((15, head)), ..p }
}
const fn gerudo(hair: &'static str) -> Person {
    let p = person("object_ge1", "gGerudoWhiteSkel", "gDemoEcGerudoAnim", true, true, Eyes(&["gGerudoWhiteEyeOpenTex", "gGerudoWhiteEyeHalfTex", "gGerudoWhiteEyeClosedTex"], None));
    Person { extra: Some((15, hair)), ..p }
}
const fn kokiri_boy(anim: &'static str) -> Person {
    person("object_km1", "gKm1Skel", anim, true, false, Colored(&[], [0, 130, 70, 255]))
}
const fn kokiri_girl(anim: &'static str) -> Person {
    person("object_kw1", "gKw1Skel", anim, true, true, Colored(&["gKw1EyeOpenTex", "gKw1EyeHalfTex", "gKw1EyeClosedTex"], [70, 190, 60, 255]))
}
const fn cucco(anim: &'static str) -> Person {
    person("object_niw", "gCuccoSkel", anim, false, false, Eyes(&[], None))
}
const fn goron(anim_object: &'static str, anim: &'static str) -> Person {
    let p = person("object_oF1d_map", "gGoronSkel", anim, false, true, Eyes(&["gGoronCsEyeOpenTex", "gGoronCsEyeHalfTex", "gGoronCsEyeClosedTex"], Some("gGoronCsMouthNeutralTex")));
    Person { anim_object, ..p }
}

/// `sInitFuncs`, `sUpdateFuncs` and `sDrawFuncs`, by `params`.
#[rustfmt::skip]
static PEOPLE: [Person; 35] = [
    person("object_in", "gIngoSkel", "gDemoEcIngoAnim", false, false, Eyes(&["gIngoEyeClosed2Tex"], Some("gIngoRedTex"))),
    person("object_ta", "gTalonSkel", "gDemoEcTalonAnim", false, false, Eyes(&["gTalonEyeClosed2Tex"], Some("gTalonRedTex"))),
    person("object_fu", "gWindmillManSkel", "gDemoEcWindmillManAnim", true, false, Eyes(&["gWindmillManEyeClosedTex"], Some("gWindmillManMouthAngryTex"))),
    kokiri_boy("gDemoEcKokiriAnim"),
    kokiri_girl("gDemoEcKokiriAnim"),
    person("object_bji", "gHylianOldManSkel", "gDemoEcOldManAnim", true, true, Colored(&["gHylianOldManEyeOpenTex", "gHylianOldManEyeHalfTex", "gHylianOldManEyeClosedTex"], [0, 50, 100, 255])),
    person("object_ahg", "gHylianMan1Skel", "gDemoEcOldManAnim", true, true, Colored(&["gHylianMan1BeardedEyeOpenTex", "gHylianMan1BeardedEyeHalfTex", "gHylianMan1BeardedEyeClosedTex"], [255, 255, 255, 255])),
    person("object_bob", "gHylianWoman2Skel", "gDemoEcOldManAnim", true, true, Eyes(&["gHylianWoman2EyeOpenTex", "gHylianWoman2EyeHalfTex", "gHylianWoman2EyeClosedTex"], None)),
    person("object_bba", "gHylianOldWomanSkel", "gDemoEcOldManAnim", true, false, Eyes(&["gHylianOldWomanEyeTex"], None)),
    person("object_toryo", "object_toryo_Skel_007150", "gDemoEcCarpenterAnim", true, false, Eyes(&[], None)),
    carpenter([170, 10, 70, 255], "object_daiku_DL_005BD0"),
    carpenter([170, 200, 255, 255], "object_daiku_DL_005AC0"),
    carpenter([0, 230, 70, 255], "object_daiku_DL_005990"),
    carpenter([200, 0, 150, 255], "object_daiku_DL_005880"),
    kokiri_boy("gDemoEcDancingKokiriAnim"),
    kokiri_girl("gDemoEcDancingKokiriAnim"),
    gerudo("gGerudoWhiteHairstyleBobDL"),
    gerudo("gGerudoWhiteHairstyleStraightFringeDL"),
    gerudo("gGerudoWhiteHairstyleSpikyDL"),
    person("object_zo", "gZoraSkel", "gDemoEcDancingZoraAnim", true, true, Eyes(&["gZoraEyeOpenTex", "gZoraEyeHalfTex", "gZoraEyeClosedTex"], None)),
    // King Zora and Mido blink by their own rules (`Mode`).
    person("object_kz", "gKzSkel", "gDemoEcKingZoraAnim", true, false, Eyes(&["gKzEyeOpenTex", "gKzEyeHalfTex", "gKzEyeClosedTex", "gKzEyeOpen2Tex"], None)),
    person("object_md", "gMidoSkel", "gDemoEcMidoAnim", true, false, Eyes(&["gMidoEyeOpenTex", "gMidoEyeHalfTex", "gMidoEyeClosedTex", "gMidoEyeAngryTex"], None)),
    cucco("gDemoEcJumpingCuccoAnim"),
    cucco("gDemoEcJumpingCucco2Anim"),
    cucco("gDemoEcWalkingCuccoAnim"),
    person("object_ane", "gCuccoLadySkel", "gDemoEcCuccoLadyAnim", true, true, Eyes(&["gCuccoLadyEyeOpenTex", "gCuccoLadyEyeHalfTex", "gCuccoLadyEyeClosedTex"], None)),
    person("object_ds2", "object_ds2_Skel_004258", "gDemoEcPotionShopOwnerAnim", true, true, Eyes(&["gPotionShopkeeperEyeOpenTex", "gPotionShopkeeperEyeHalfTex", "gPotionShopkeeperEyeClosedTex"], None)),
    person("object_os", "gHappyMaskSalesmanSkel", "gDemoEcPotionShopOwnerAnim", true, false, Eyes(&["gHappyMaskSalesmanEyeClosedTex"], None)),
    // `DemoEc_FishingOwnerPostLimbDraw`: the hat only while he has it.
    Person { extra: Some((8, FISHING_HAT)), ..person("object_fish", "gFishingOwnerSkel", "gDemoEcPotionShopOwnerAnim", true, true, Eyes(&["gFishingOwnerEyeOpenTex", "gFishingOwnerEyeHalfTex", "gFishingOwnerEyeClosedTex"], None)) },
    person("object_rs", "gBombchuShopkeeperSkel", "gDemoEcPotionShopOwnerAnim", true, true, Eyes(&["gBombchuShopkeeperEyeOpenTex", "gBombchuShopkeeperEyeHalfTex", "gBombchuShopkeeperEyeClosedTex"], None)),
    goron(OBJECT, "gDemoEcGoronAnim"),
    goron(OBJECT, "gDemoEcGoron2Anim"),
    goron(OBJECT, "gDemoEcGoronAnim"),
    goron("object_gm", "object_gm_Anim_0002B8"),
    Person { anim_object: "object_ma2", ..person("object_ma2", "gMalonAdultSkel", "gMalonAdultSingAnim", true, true, Eyes(&["gMalonAdultEyeOpenTex", "gMalonAdultEyeHalfTex", "gMalonAdultEyeClosedTex"], Some("gMalonAdultMouthHappyTex"))) },
];
const FISHING_HAT: &str = "gFishingOwnerHatDL";

pub const KING_ZORA: i32 = 20;
pub const MIDO: i32 = 21;
/// King Zora's and Mido's animations after cue 2: the one played once, then the loop.
const KING_ZORA_ANIMS: [&str; 2] = ["gDemoEcAnim_006930", "gDemoEcAnim_006220"];
const MIDO_ANIMS: [&str; 2] = ["gDemoEcAnim_008D1C", "gDemoEcAnim_009234"];

/// The animations beyond a person's first.
fn more_anims(person: usize) -> &'static [&'static str] {
    match person as i32 {
        KING_ZORA => &KING_ZORA_ANIMS,
        MIDO => &MIDO_ANIMS,
        _ => &[],
    }
}

/// `object_ec`'s animations, for the skeletons they're played on (those that share one have as many
/// limbs).
pub fn foreign_anims() -> Vec<ForeignAnim> {
    let mut v: Vec<ForeignAnim> = Vec::new();
    for (i, p) in PEOPLE.iter().enumerate().filter(|(_, p)| p.anim_object == OBJECT) {
        for anim in std::iter::once(&p.anim).chain(more_anims(i)) {
            if v.iter().all(|f| f.anim != *anim) {
                v.push(ForeignAnim { anim_file: OBJECT.into(), anim: (*anim).into(), skel_file: p.object.into(), skel: p.skel.into() });
            }
        }
    }
    v
}

pub fn bake_name(person: usize, eye: usize) -> String {
    format!("Demo_Ec/{person}_eye{eye}")
}
pub fn extra_bake_name(person: usize) -> String {
    format!("Demo_Ec/{person}_extra")
}

/// The first with the same meshes (the dancers' and the others', the Cuccos', the Gorons').
fn mesh_of(person: usize) -> usize {
    let p = &PEOPLE[person];
    PEOPLE.iter().position(|q| q.skel == p.skel && q.extra == p.extra).unwrap_or(person)
}

/// Each person with each eye, and the lists after their limbs.
pub fn bakes() -> Vec<MeshBake> {
    const SEG_ENV: u8 = 0x0E;
    let env = |c: [u8; 4]| BakeSegment::Commands(vec![(0xFB00_0000, u32::from_be_bytes(c))]);
    let mut v = Vec::new();
    for (i, p) in PEOPLE.iter().enumerate().filter(|(i, _)| mesh_of(*i) == *i) {
        let tex = |t: &str| BakeSegment::Texture { file: p.object.into(), symbol: t.into() };
        let mut bake = |name: String, face: Vec<(u8, BakeSegment)>, body| {
            let mut segments = face;
            segments.push((0x0C, BakeSegment::Commands(vec![])));
            segments.push((SEG_ENV, env(p.env)));
            v.push(MeshBake { name, object: p.object.into(), segments, prelude: vec![SEG_ENV], body });
        };
        for eye in 0..eyes(i).len().max(1) {
            let face = match p.face {
                Eyes(eyes, arg3) => eyes.get(eye).map(|e| vec![(0x08, tex(e)), (0x09, tex(arg3.unwrap_or(e))), (0x0A, tex(e))]).unwrap_or_default(),
                Colored(eyes, color) => {
                    let mut s = vec![(0x08, env(color)), (0x09, env(color))];
                    s.extend(eyes.get(eye).map(|e| (0x0A, tex(e))));
                    s
                }
            };
            bake(bake_name(i, eye), face, BakeBody::Skeleton { file: p.object.into(), symbol: p.skel.into(), limbs: Vec::new() });
        }
        if let Some((_, dl)) = p.extra {
            bake(extra_bake_name(i), Vec::new(), BakeBody::DLists(vec![(p.object.into(), dl.into())]));
        }
    }
    v
}

fn eyes(person: usize) -> &'static [&'static str] {
    match PEOPLE[person].face {
        Eyes(e, _) | Colored(e, _) => e,
    }
}

/// `updateMode`, for what differs in the updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `EC_UPDATE_COMMON` (`DemoEc_InitCommon`): waiting for its objects.
    Wait,
    /// Everyone's.
    Dance,
    /// `EC_UPDATE_KING_ZORA`, `EC_UPDATE_MIDO`: where their cue says, till cue 2.
    Cue,
    /// `EC_UPDATE_17`, `EC_UPDATE_20`: their one-off.
    Once,
    /// `EC_UPDATE_18`: King Zora's loop after it (Mido's stays `EC_UPDATE_20`).
    Loop,
}

struct Loaded {
    skeleton: Arc<Skeleton>,
    anims: Vec<Anim>,
}

pub struct DemoEc {
    pub actor: Actor,
    pub mode: Mode,
    /// `skelAnime` (after `DemoEc_InitNpc`).
    pub skel: SkelAnimeStd,
    /// `eyeTexIndex`, `blinkTimer`.
    pub eye_tex_index: i16,
    pub blink_timer: i16,
    /// `cueId`.
    pub cue_id: i32,
    movement_queued: bool,
    loaded: Option<Loaded>,
}

impl DemoEc {
    /// `DemoEc_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        if !(0..=34).contains(&PERSON.get(actor.params)) {
            // schema: printed whole.
            log::error!("Demo_Ec_Actor_ct:arg_data is strange! ({})", actor.params);
            actor.kill();
        }
        Box::new(DemoEc { actor, mode: Mode::Wait, skel: SkelAnimeStd::init_flex(1, None), eye_tex_index: 0, blink_timer: 0, cue_id: 0, movement_queued: false, loaded: None })
    }

    fn who(&self) -> usize {
        PERSON.get(self.actor.params) as usize
    }

    /// `DemoEc_ChangeAnimation` (never `reverse`): `anims`' `i`.
    fn change_animation(&mut self, i: usize, mode: u8, morph_frames: f32) {
        let Some(l) = &self.loaded else { return };
        let anim = l.anims[i].clone();
        let last = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, last, mode, morph_frames);
    }

    /// `func_8096D594`, `func_8096D64C`: the root's motion queued.
    fn func_8096d594(&mut self) {
        self.skel.movement_flags |= ANIM_FLAG_UPDATE_XZ | ANIM_FLAG_UPDATE_Y;
        self.movement_queued = true;
    }

    /// `DemoEc_InitCommon`, then `DemoEc_InitNpc` and the person's own init.
    fn init_common(&mut self, play: &mut PlayState) {
        let p = &PEOPLE[self.who()];
        let Some(assets) = play.assets.clone() else { return };
        let slot = |name: &str| assets.scenes.object_id(name).and_then(|id| play.object_ctx.get_index(id));
        let (Some(primary), Some(secondary)) = (slot(p.object), slot(p.anim_object)) else {
            log::error!("Demo_Ec_main_bank: Bank unreadable ({}, {})", p.object, p.anim_object);
            self.actor.kill();
            return;
        };
        if !(play.object_ctx.is_loaded(primary) && play.object_ctx.is_loaded(secondary)) {
            return;
        }
        let loaded = (|| -> anyhow::Result<_> {
            let anims = std::iter::once(&p.anim).chain(more_anims(self.who())).map(|a| assets.animation(p.anim_object, a)).collect::<anyhow::Result<Vec<_>>>()?;
            Ok(Loaded { skeleton: assets.skeleton(p.object, p.skel)?, anims })
        })();
        match loaded {
            Ok(l) => self.loaded = Some(l),
            Err(e) => {
                log::error!("Demo_Ec: {e:#}");
                self.actor.kill();
                return;
            }
        }
        self.skel = SkelAnimeStd::init_flex(self.loaded.as_ref().map_or(1, |l| l.skeleton.limbs.len()), None);
        self.change_animation(0, ANIMMODE_LOOP, 0.0);
        // DemoEc_InitGorons.
        self.actor.scale *= match self.who() {
            32 => 15.0,
            33 => 5.0,
            _ => 1.0,
        };
        if p.from_first_frame {
            // func_8096D5D4.
            self.skel.base_transl = self.skel.joint_table[0];
            self.skel.prev_transl = self.skel.joint_table[0];
        }
        self.func_8096d594();
        self.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
        self.mode = Mode::Dance;
        if matches!(self.who() as i32, KING_ZORA | MIDO) {
            self.mode = Mode::Cue;
            self.eye_tex_index = 3;
        }
    }

    /// `DemoEc_UpdateEyes`.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.eye_tex_index = if self.blink_timer >= 3 { 0 } else { self.blink_timer };
    }

    /// `DemoEc_SetStartPosRotFromCue`, then `func_8096F2B0`, `func_8096F578` (after the floor's check in
    /// between): the cue's place, and at cue 2 the one-off.
    fn follow_cue(&mut self, play: &PlayState, cue_channel: usize) {
        let Some(cue) = cue_on(play, cue_channel) else { return };
        self.actor.world_pos = cue.start_pos.as_vec3();
        self.actor.world_rot.y = cue.rot[1];
        self.actor.shape_rot.y = cue.rot[1];
        self.update_bg_flags(play);
        let next = cue.action as i32;
        if next != self.cue_id {
            if next == 2 {
                // func_8096F224, func_8096F4FC.
                self.change_animation(1, ANIMMODE_ONCE, -8.0);
                self.mode = Mode::Once;
            }
            self.cue_id = next;
        }
    }

    /// `DemoEc_UpdateBgFlags`.
    fn update_bg_flags(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 30.0, 25.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2);
    }
}

impl ActorImpl for DemoEc {
    actor_base!();

    /// `DemoEc_Update` (`sUpdateFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        if self.mode == Mode::Wait {
            self.init_common(play);
            return;
        }
        // DemoEc_UpdateSkelAnime.
        let done = self.skel.update();
        self.func_8096d594();
        let mido = self.who() as i32 == MIDO;
        match self.mode {
            Mode::Cue => {
                let channel = if mido { 7 } else { 6 };
                if cue_on(play, channel).is_some() {
                    self.follow_cue(play, channel);
                } else {
                    self.update_bg_flags(play);
                }
                return;
            }
            Mode::Once if !mido && self.skel.cur_frame <= 32.0 => self.eye_tex_index = 3, // func_8096F1D4
            Mode::Once | Mode::Loop => self.update_eyes(play),
            _ if PEOPLE[self.who()].blinks => self.update_eyes(play),
            _ => {}
        }
        self.update_bg_flags(play);
        if self.mode == Mode::Once && done {
            // func_8096F26C; func_8096F544 (Mido stays in it: his loop never ends).
            self.change_animation(2, ANIMMODE_LOOP, 0.0);
            if !mido {
                self.mode = Mode::Loop;
            }
        }
    }

    /// `AnimTask_ActorMovement`: its root's motion, at its scale.
    fn animation_update(&mut self) {
        if std::mem::take(&mut self.movement_queued) {
            let diff = self.skel.update_translation(self.actor.shape_rot.y);
            self.actor.world_pos += diff * self.actor.scale;
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if self.loaded.is_some() && self.mode != Mode::Wait {
            rs.joints = Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        }
        rs.switches = vec![self.eye_tex_index as u32];
        rs
    }

    /// `DemoEc_Draw` (`sDrawFuncs`).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(l)) = (&rs.joints, &self.loaded) else { return };
        let (who, mesh) = (self.who(), mesh_of(self.who()));
        let m = actor_draw_matrix(rs);
        let bones: Vec<Mat4> = draw_opa_pose(&l.skeleton, &joints.rot, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |_, _| {});
        let eye = (rs.switches.first().copied().unwrap_or(0) as usize).min(eyes(who).len().max(1) - 1);
        let extra = PEOPLE[who].extra.filter(|&(_, dl)| dl != FISHING_HAT || play.save.high_scores[HS_FISHING as usize] & HS_FISH_STOLE_HAT == 0).and_then(|(limb, _)| bones.get(limb - 1).copied());
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(mesh, eye))), transform: m, bones, params: Default::default() });
        if let Some(b) = extra {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&extra_bake_name(mesh))), m * b));
        }
    }
}
