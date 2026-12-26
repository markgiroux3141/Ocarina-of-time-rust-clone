//! `Demo_6K` (`ovl_Demo_6K/z_demo_6k.c`): the cutscenes' balls of light, by params (0 to 19).
//!
//! **Types 14 to 19, the sages' lights** (`func_80967410`; Temple of Time room 0's 0x10, Death
//! Mountain Trail's layer 8 and Lon Lon Ranch's layer 10 place them): each follows the cue on
//! channel `params - 14` (`func_809691BC`: from the cue's start to its end by the script's frame,
//! `Environment_LerpWeight`), at scale 0.2, its `timer2` counting up. While the cue's id is 3 it's
//! drawn and throws a sparkle every frame (`func_80967244`: `EffectSsKiraKira_SpawnFocused` 20
//! out at a random angle, its colour `sEnvColors[params - 14]`, scale 6000 in the Temple of Time,
//! else 6000 before script frame 419 and 18000 after, 20 frames); otherwise, and with no cue or
//! no script, hidden (`flags` bit 0). Drawn (`func_8096865C`, `params > 8`: `gEffFlash1DL`) as
//! two flashes facing the camera turning opposite ways by `timer2 * 6`°, prim (0x80, 0x80) white,
//! env its colour. Not culled when drawn (`ACTOR_FLAG_DRAW_CULLING_DISABLED`).
//!
//! **Types 3 to 8, the sages' balls** (`func_8096712C`; Inside Ganon's Castle's trials): growing to
//! 0.1, its size beating every other frame, until channel 6's cue 2; then 10 frames on, shrinking away
//! over 12 (`func_809670AC`). Drawn with `gEffFlash2DL`, their colour `sEnvColors[params - 3]`.
//!
//! **Types 9 and 10, Koume's and Kotake's magic** (`func_809674E0`; `En_Tr`'s, which keeps it in her
//! hand): red and blue, growing to 0.05; from frame 40 it flies to the Iron Knuckle at (-1611, 19,
//! 1613) in 8 frames and is gone. **Type 11, its trace** (`func_8096784C`; Nabooru's, `En_Nb`): orange,
//! beating 4 frames, then rising 20 in sparkles as it shrinks. Both light what's around them.
//!
//! **Type 0, the rainbow bridge's lights** (`func_80967AD0`, outside Ganon's Castle): on channel 1's
//! cue (`gRainbowBridgeCs`), it moves along the cue; from its id 2 on, one more of its 16 lights a
//! frame rains from 100 to 200 above, 3 to 9 a frame, each of a sage's colour, starting over when
//! it's down (`func_80967A04`). Drawn from the cue's id 2 (`func_809688C4`) in a row 160 wide across
//! the view, flickering (`D_8096931C`); the last is drawn twice, as the C does.
//!
//! **Type 1, the sages' power gathering** (`func_80966E04`, the Chamber of the Sages' layer 6): six
//! spirals of light (`object_demo_6k`) turned 60° apart, scrolling once channel 6's cue 2 is on
//! (`func_80966E98`); 40 frames later **type 2, the seal** (`func_80966F84`), 10 above: a light which
//! grows over 10 frames as the screen darkens, then the vortex round it fades in with `Eff_Dust` 1.
//!
//! **Types 12 and 13, Ganondorf's magic** (`En_Viewer`'s, his attack on Link by the drawbridge): 12,
//! the dark gathering at his hand (`object_gnd_magic`, facing the camera, violet to red to yellow,
//! shrinking for 60 frames), and the ball it spawns (`func_80967DBC`): glowing from its frame 45,
//! growing from 95, gone at 105 in 150 sparkles about Link (`func_80967BF8`).
//!
//! The shared code: `Demo6K_Init`, `Demo6K_Destroy` and the point light every type inserts (white,
//! radius 100, at its placement; only 9 to 11 and 13 move or colour it), `Demo6K_WaitForObject`
//! (type 13 skips it), `func_809691BC`, `func_80967244`, `func_8096865C`. The whole overlay is
//! ported.
//!
//! Params: `params` whole, the type (0 to 19; 14 to 19 with their cue channel `params - 14`
//! and colour `sEnvColors[params - 14]`: red, green, yellow-green, purple, orange, blue). Any
//! other value is `Demo6K_Init`'s `ASSERT`.
//! Flags: none.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::audio::sfx::{NA_SE_EN_FANTOM_FIRE, NA_SE_EN_FANTOM_HIT_THUNDER, NA_SE_EV_LIGHT_GATHER, SFX_FLAG};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::cutscene::CS_STATE_IDLE;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::demo_effect::{BAKE_FLASH, BAKE_FLASH_2};
use crate::oceff_wipe::FrustumVertices;

/// `ACTOR_DEMO_6K` (`actor_table.h`: 0x00F5).
pub const ACTOR_DEMO_6K: i16 = 0x00F5;
/// `OBJECT_GAMEPLAY_KEEP` (`object_table.h`: 0x0001), the profile's.
pub const OBJECT: &str = "gameplay_keep";
/// `SCENE_TEMPLE_OF_TIME` (`scene_table.h`: 0x43).
const SCENE_TEMPLE_OF_TIME: u16 = 0x43;
/// `SCENE_INSIDE_GANONS_CASTLE` (`scene_table.h`: 0x0D).
const SCENE_INSIDE_GANONS_CASTLE: u16 = 0x0D;
/// `environmentbank_table.h`.
const NA_SE_EV_NABALL_VANISH: u16 = 0x28A5;
pub const NA_SE_EV_GOD_LIGHTBALL_2: u16 = 0x289A;
pub const NA_SE_EV_CONSENTRATION: u16 = 0x289C;
pub const NA_SE_EV_RAINBOW_SHOWER: u16 = 0x28BC;
/// `enemybank_table.h`.
pub const NA_SE_EN_GANON_ATTACK_DEMO: u16 = 0x38B4;
pub const NA_SE_EN_GANON_FIRE_DEMO: u16 = 0x38B5;
/// `SEQ_CS_EFFECTS_SAGE_SEAL` (`sequence.h`).
const SEQ_CS_EFFECTS_SAGE_SEAL: u8 = 2;
/// `OBJECT_DEMO_6K`, `OBJECT_GND_MAGIC` (`object_table.h`).
const OBJECT_DEMO_6K: &str = "object_demo_6k";
const OBJECT_GND_MAGIC: &str = "object_gnd_magic";

/// `Demo_6K_Profile`: `ACTORCAT_PROP`, `ACTOR_FLAG_UPDATE_CULLING_DISABLED`, no draw (the init's
/// `drawFunc` is set by `Demo6K_WaitForObject`).
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DEMO_6K, name: "Demo_6K", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params` (`Demo6K_Init`'s switch, `sObjectIds[params]`): which light.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (0, "the rainbow bridge's lights (outside Ganon's Castle)"),
        (1, "the sages' light gathering (the Chamber of the Sages after Ganon)"),
        (2, "the seal's flash (type 1's)"),
        (3, "a sage's ball: red (Inside Ganon's Castle)"),
        (4, "a sage's ball: green"),
        (5, "a sage's ball: yellow-green (Rauru's)"),
        (6, "a sage's ball: purple"),
        (7, "a sage's ball: orange"),
        (8, "a sage's ball: blue"),
        (9, "Koume's magic: red (En_Tr's)"),
        (10, "Kotake's magic: blue (En_Tr's)"),
        (11, "the witches' magic leaving Nabooru: orange"),
        (12, "Ganondorf's magic (En_Viewer's)"),
        (13, "Ganondorf's magic ball (type 12's)"),
        (14, "a sage's light on cue channel 0: red"),
        (15, "a sage's light on cue channel 1: green"),
        (16, "a sage's light on cue channel 2: yellow-green (the Temple of Time's)"),
        (17, "a sage's light on cue channel 3: purple"),
        (18, "a sage's light on cue channel 4: orange"),
        (19, "a sage's light on cue channel 5: blue"),
    ]),
    "which light",
);

/// Demo_6K's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    // sObjectIds: Demo6K_Init's Object_GetSlot for these types (the rest are gameplay_keep's).
    objects: &[
        ObjectNeed::new("object_demo_6k").when("params", &[1, 2]).note("the seal's model"),
        ObjectNeed::new("object_gnd_magic").when("params", &[12]).note("Ganon's magic's model"),
    ],
    texts: &[],
};

/// `sEnvColors`.
pub const ENV_COLORS: [[u8; 3]; 6] = [[255, 50, 0], [0, 200, 0], [200, 255, 0], [200, 50, 255], [255, 150, 0], [0, 150, 255]];

/// `Demo_Effect`'s flash bake's colour segment (`gEffFlash1DL` with its prim and env dynamic).
const SEG_COLOR: u8 = 0x0A;

/// `D_8096930C`: the seal's light's beat.
const D_8096930C: [f32; 4] = [1.0, 1.04, 1.0, 0.96];
/// `D_8096931C`: the bridge's lights' flicker.
const D_8096931C: [f32; 4] = [1.1, 1.0, 0.9, 0.8];
/// `func_80967FFC`'s colours: each spiral's prim and env.
const SPIRAL_COLORS: [[[u8; 3]; 2]; 6] = [
    [[255, 170, 255], [255, 0, 100]],
    [[255, 255, 170], [0, 255, 0]],
    [[255, 255, 170], [255, 255, 0]],
    [[255, 170, 255], [50, 0, 255]],
    [[255, 255, 170], [255, 100, 0]],
    [[170, 255, 255], [0, 100, 255]],
];
/// `skipIndices`: the vortex's vertices whose alpha stays (its edges, 0).
const SKIP_INDICES: [usize; 15] = [6, 7, 11, 16, 20, 24, 28, 33, 35, 41, 45, 50, 57, 58, 62];
/// `D_809693CC`: the magic ball's beat, in hundredths.
const D_809693CC: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 7, 6, 5, 4, 3, 2, 1];

/// The bakes: type 1's spiral, type 2's vortex and light, type 12's dark, type 13's ball.
pub const BAKE_SPIRAL: &str = "Demo_6K/spiral";
pub const BAKE_VORTEX: &str = "Demo_6K/vortex";
pub const BAKE_SEAL_LIGHT: &str = "Demo_6K/seal_light";
pub const BAKE_GND_MAGIC: &str = "Demo_6K/gnd_magic";
pub const BAKE_GND_BALL: &str = "Demo_6K/gnd_ball";
/// Segment 8: the draws' scrolls, and the ball's list.
const SEG_SCROLL: u8 = 0x08;

/// `func_80967FFC`'s: `0x7FFF - ((timer1 * 8) & 0x7FFF)`.
fn spiral_scroll(timer1: u32) -> Vec<(u32, u32)> {
    let y = 0x7FFF - ((timer1 * 8) & 0x7FFF);
    gfx_two_tex_scroll(0, 0, y, 16, 512, 1, 0, y, 16, 32)
}
/// `func_80968298`'s.
fn vortex_scroll(timer1: u32) -> Vec<(u32, u32)> {
    let x = 0xFFFu32.wrapping_sub(timer1 * 6) & 0xFFF;
    let y = (timer1 * 12) & 0xFFF;
    gfx_two_tex_scroll(0, x, y, 128, 64, 1, x, y, 64, 32)
}
/// `func_80968B70`'s.
fn gnd_magic_scroll(timer2: u32) -> Vec<(u32, u32)> {
    let x = 0xFF - ((timer2 * 2) & 0xFF);
    gfx_two_tex_scroll(0, x, 0, 32, 32, 1, x, (timer2 * 15) & 0x3FF, 16, 64)
}

/// Types 1, 2, 12 and 13's meshes (0 and 3 to 11's flashes are `Demo_Effect`'s).
pub fn bakes() -> Vec<MeshBake> {
    const END: (u32, u32) = (0xDF00_0000, 0);
    let bake = |name: &str, object: &str, dl: &str, segments: Vec<(u8, BakeSegment)>| MeshBake {
        name: name.into(),
        object: object.into(),
        segments,
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(object.into(), dl.into())]),
    };
    // gDPSetPrimColor(.., 0, lod, prim), gDPSetEnvColor(env).
    let colors = |lod: u32, prim: u32, env: u32| (SEG_COLOR, BakeSegment::Commands(vec![(0xFA00_0000 | lod, prim), (0xFB00_0000, env), END]));
    let dynamic = (SEG_COLOR, BakeSegment::dynamic_color_lod(0x80, true));
    vec![
        bake(BAKE_SPIRAL, OBJECT_DEMO_6K, "object_demo_6k_DL_0022B0", vec![(SEG_SCROLL, BakeSegment::Dynamic(spiral_scroll(0))), dynamic.clone()]),
        bake(BAKE_VORTEX, OBJECT_DEMO_6K, "object_demo_6k_DL_0039D0", vec![(SEG_SCROLL, BakeSegment::Dynamic(vortex_scroll(0))), colors(0x80, 0xD2D2_D2FF, 0x6464_64FF)]),
        bake(BAKE_SEAL_LIGHT, OBJECT_DEMO_6K, "object_demo_6k_DL_001040", vec![colors(0, 0xFFFF_FFFF, 0x3232_32FF)]),
        bake(BAKE_GND_MAGIC, OBJECT_GND_MAGIC, "object_gnd_magic_DL_001190", vec![(SEG_SCROLL, BakeSegment::Dynamic(gnd_magic_scroll(0))), dynamic]),
        // gGlowCircleSmallDL multiplies segment 1's matrix in, the billboard: the draw's bone.
        // Segment 8: gDPPipeSync, gDPSetPrimColor(.., 0, 0x80, 255, 255, 255, unk_293),
        // gDPSetRenderMode(G_RM_PASS, G_RM_ZB_CLD_SURF2).
        bake(
            BAKE_GND_BALL,
            OBJECT,
            "gGlowCircleSmallDL",
            vec![
                (0x01, BakeSegment::Bytes(crate::en_item00::identity_mtx())),
                (SEG_SCROLL, BakeSegment::Dynamic(vec![(0xE700_0000, 0), (0xFA00_0080, 0xFFFF_FFFF), (0xE200_001C, 0x0C18_4B50), END])),
                (SEG_COLOR, BakeSegment::Commands(vec![(0xFB00_0000, 0xFFC8_00FF), END])),
            ],
        ),
    ]
}

/// One of type 0's 16 lights.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BridgeLight {
    /// `unk_174`, `unk_1B4`: across the view, and up.
    pub x: f32,
    pub y: f32,
    /// `unk_1F4`: how it falls.
    pub speed: f32,
    /// `unk_234`: its size.
    pub scale: f32,
    /// `unk_274`: its colour.
    pub color: usize,
}

/// `Demo6KActionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demo6KAction {
    /// `Demo6K_WaitForObject`.
    WaitForObject,
    /// `func_80967410`.
    SageLight,
    /// `func_8096712C`, then `func_809670AC`.
    SageBall,
    SageBallEnd,
    /// `func_809674E0`.
    WitchMagic,
    /// `func_8096784C`.
    MagicVanish,
    /// `func_80967AD0`.
    BridgeLights,
    /// `func_80966E04`, then `func_80966E98`.
    Gathering,
    GatheringEnd,
    /// `func_80966F84`.
    Seal,
    /// `func_80967F10`.
    GndMagic,
    /// `func_80967DBC`.
    GndBall,
}

pub struct Demo6K {
    pub actor: Actor,
    /// `initActionFunc`.
    pub init_action: Demo6KAction,
    pub action: Demo6KAction,
    pub light_info: LightInfo,
    pub light_node: Option<LightNode>,
    /// `flags`: bit 0 hides the draw.
    pub flags: u16,
    pub timer1: u16,
    pub timer2: u16,
    pub required_object_slot: usize,
    pub unk_293: u8,
    /// Type 2's: the light's size (`unk_164` times `unk_168`), the vortex's alpha, the dark's.
    pub unk_164: f32,
    pub unk_168: f32,
    pub unk_16c: f32,
    /// The seal's dark (type 2), or how many of the bridge's lights fall (type 0).
    pub unk_170: f32,
    pub lights: [BridgeLight; 16],
    /// `object_demo_6kVtx_0035E0`, whose alphas the draw writes.
    vertices: Option<Arc<FrustumVertices>>,
    /// `this->actor.draw` set (`drawFunc`, by `Demo6K_WaitForObject`).
    pub drawn: bool,
}

/// `DEG_TO_RAD`.
fn deg_to_rad(d: f32) -> f32 {
    (d as f64 * (std::f64::consts::PI / 180.0)) as f32
}

impl Demo6K {
    /// `Demo6K_Init`: the action and draw for `params`, the point light.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut actor = actor;
        let params = TYPE.get(actor.params);
        log::debug!("no = {params}");
        // sObjectIds: slot 0 for gameplay_keep's.
        let object = match params {
            1 | 2 => Some(OBJECT_DEMO_6K),
            12 => Some(OBJECT_GND_MAGIC),
            _ => None,
        };
        let slot = match object {
            None => Some(0),
            Some(o) => play.assets.as_ref().and_then(|a| a.scenes.object_id(o)).and_then(|id| play.object_ctx.get_index(id)),
        };
        let (Some(required_object_slot), 0..=19) = (slot, params) else {
            log::error!("Demo_6K: type {params}: Demo6K_Init's ASSERT (no such type, or its object isn't loaded)");
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        log::debug!("bank_ID = {required_object_slot}");
        let (init_action, color, scale) = match params {
            3..=8 => (Demo6KAction::SageBall, params - 3, 0.0),
            9 => (Demo6KAction::WitchMagic, 0, 0.0),
            10 => (Demo6KAction::WitchMagic, 5, 0.0),
            11 => {
                actor.velocity = Vec3::ZERO;
                audio_play_actor_sfx2(play, NA_SE_EV_NABALL_VANISH);
                (Demo6KAction::MagicVanish, 4, 0.0)
            }
            0 => (Demo6KAction::BridgeLights, 0, 1.0),
            1 => (Demo6KAction::Gathering, 0, 0.228),
            2 => (Demo6KAction::Seal, 0, 0.1),
            12 => {
                actor.category = ACTORCAT_ITEMACTION;
                (Demo6KAction::GndMagic, 0, 0.0)
            }
            13 => (Demo6KAction::GndBall, 0, 0.14),
            // case 14 .. 19.
            _ => {
                actor.flags |= ACTOR_FLAG_DRAW_CULLING_DISABLED;
                (Demo6KAction::SageLight, params - 14, 0.2)
            }
        };
        actor.scale = Vec3::splat(scale);
        let p = actor.world_pos;
        let light_info = LightInfo::point_no_glow(p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16, [255, 255, 255], 100);
        let light_node = play.light_ctx.insert_light(light_info);
        let mut this = Demo6K {
            actor,
            init_action,
            // Type 13 is set going at once.
            action: if params == 13 { init_action } else { Demo6KAction::WaitForObject },
            light_info,
            light_node,
            flags: (init_action == Demo6KAction::SageLight) as u16,
            timer1: 0,
            timer2: 0,
            required_object_slot,
            unk_293: color as u8,
            unk_164: 1.0,
            unk_168: 1.0,
            unk_16c: 0.0,
            unk_170: 0.0,
            lights: Default::default(),
            vertices: if params == 2 { FrustumVertices::load(play, BAKE_VORTEX) } else { None },
            drawn: params == 13,
        };
        if params == 0 {
            for i in 0..16 {
                this.func_80967a04(play, i);
                this.lights[i].y = 0.0;
            }
        }
        Box::new(this)
    }

    /// `Demo6K_WaitForObject`: the object in, the draw and the action.
    fn wait_for_object(&mut self, play: &PlayState) {
        if play.object_ctx.is_loaded(self.required_object_slot) {
            self.actor.obj_bank_index = Some(self.required_object_slot);
            self.drawn = true;
            self.action = self.init_action;
        }
    }

    /// `func_809691BC`: along the cue on `channel` by the script's frame.
    fn func_809691bc(&mut self, play: &PlayState, channel: usize) {
        let Some(cue) = play.cs_ctx.npc_actions[channel] else { return };
        let start = Vec3::new(cue.start_pos.x as f32, cue.start_pos.y as f32, cue.start_pos.z as f32);
        let end = Vec3::new(cue.end_pos.x as f32, cue.end_pos.y as f32, cue.end_pos.z as f32);
        let t = oot_game::env::lerp_weight(cue.end_frame, cue.start_frame, play.cs_ctx.frames);
        self.actor.world_pos = Vec3::new(start.x + (end.x - start.x) * t, start.y + (end.y - start.y) * t, start.z + (end.z - start.z) * t);
    }

    /// `func_80967244`: a sparkle thrown 20 out at a random angle, in the light's colour.
    fn func_80967244(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        // (s16)Rand_ZeroFloat(0xFFFF): through an s32, wrapping.
        let rand1 = play.rand.zero_float(65535.0) as i32 as i16;
        let rand2 = play.rand.zero_float(65535.0) as i32 as i16;
        let velocity = Vec3::new(
            eng_math::sin_s(rand2) * eng_math::cos_s(rand1) * 20.0,
            eng_math::sin_s(rand1) * 20.0,
            eng_math::cos_s(rand2) * eng_math::cos_s(rand1) * 20.0,
        );
        let accel = Vec3::ZERO;
        let c = ENV_COLORS[self.unk_293 as usize];
        let env = [c[0], c[1], c[2], 0];
        let scale = if play.scene_id == SCENE_TEMPLE_OF_TIME || play.cs_ctx.frames < 419 { 6000 } else { 18000 };
        play.ss().0.kirakira_spawn_focused(pos, velocity, accel, [255, 255, 255, 0], env, scale, 20);
    }

    /// `Lights_PointNoGlowSetInfo` in its colour, as wide as it's big.
    fn light(&mut self, play: &mut PlayState) {
        let p = self.actor.world_pos;
        self.light_info = LightInfo::point_no_glow(p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16, ENV_COLORS[self.unk_293 as usize], (self.actor.scale.x * 4000.0) as i32 as i16);
        play.light_ctx.set_info(self.light_node, self.light_info);
    }

    /// `func_8096712C`.
    fn func_8096712c(&mut self, play: &PlayState) {
        let mut scale = self.actor.scale.x;
        if scale < 0.1 {
            scale += 0.0017;
        } else {
            scale = if play.state_frames & 1 != 0 { 0.1 * 1.04 } else { 0.1 };
        }
        if crate::demo_effect::cue_on(play, 6).is_some_and(|c| c.action == 2) {
            self.action = Demo6KAction::SageBallEnd;
            self.timer1 = 0;
            scale = 0.1;
        }
        self.actor.scale = Vec3::splat(scale);
        self.timer2 = self.timer2.wrapping_add(1);
        // D_8096932C: 275 for each.
        if play.scene_id == SCENE_INSIDE_GANONS_CASTLE && play.cs_ctx.frames < 275 {
            self.actor.play_sfx_flagged(NA_SE_EV_LIGHT_GATHER - SFX_FLAG);
        }
    }

    /// `func_809670AC`.
    fn func_809670ac(&mut self) {
        self.timer2 = self.timer2.wrapping_add(1);
        if self.timer1 < 10 {
            self.timer1 += 1;
        } else if self.actor.scale.x > 0.0 {
            self.actor.scale = Vec3::splat(self.actor.scale.x - 1.0 / 120.0);
        } else {
            self.actor.kill();
        }
    }

    /// `func_809674E0`.
    fn func_809674e0(&mut self, play: &mut PlayState) {
        let mut scale = self.actor.scale.x;
        if scale < 0.05 {
            scale += 0.005;
        } else {
            scale = if play.state_frames & 1 != 0 { 0.05 * 1.04 } else { 0.05 };
        }
        self.actor.scale = Vec3::splat(scale);
        self.timer2 = self.timer2.wrapping_add(1);
        if self.timer2 > 47 {
            self.actor.kill();
        } else if self.timer2 > 39 {
            let part = 1.0 / (9.0 - (self.timer2 - 39) as f32);
            let to = Vec3::new(-1611.0, 19.0, 1613.0);
            self.actor.world_pos += (to - self.actor.world_pos) * part;
            audio_play_actor_sfx2(play, NA_SE_EN_FANTOM_FIRE - SFX_FLAG);
        }
        self.light(play);
    }

    /// `func_8096784C`.
    fn func_8096784c(&mut self, play: &mut PlayState) {
        self.timer2 = self.timer2.wrapping_add(1);
        let mut scale = self.actor.scale.x;
        if self.timer2 > 24 {
            self.actor.kill();
        } else if self.timer2 > 4 {
            self.actor.velocity.x += play.rand.centered_float(0.2);
            self.actor.velocity.y += 0.12;
            self.actor.velocity.z += play.rand.centered_float(0.2);
            self.actor.world_pos += self.actor.velocity;
            scale -= 0.0015;
            self.actor.scale.x = scale;
            self.func_809676a4(play);
        } else {
            scale = if play.state_frames & 1 != 0 { 0.033 } else { 0.03 };
        }
        self.actor.scale = Vec3::splat(scale);
        self.light(play);
    }

    /// `func_809676A4`: eight orange sparkles falling from in it.
    fn func_809676a4(&mut self, play: &mut PlayState) {
        let across = self.actor.scale.x * 500.0;
        for _ in 0..8 {
            let r = &mut play.rand;
            let pos = Vec3::new(self.actor.world_pos.x + r.centered_float(across), self.actor.world_pos.y + r.centered_float(across), self.actor.world_pos.z + r.centered_float(across));
            let velocity = Vec3::new(r.centered_float(2.0), (r.zero_float(-10.0) - 5.0) * 0.1, r.centered_float(2.0));
            play.ss().0.kirakira_spawn_focused(pos, velocity, Vec3::ZERO, [255, 255, 255, 0], [255, 150, 0, 0], 500, 20);
        }
    }

    /// `func_80966E04`: the gathering's sounds, until channel 6's cue 2.
    fn func_80966e04(&mut self, play: &PlayState) {
        // One sound a frame is kept (`Actor_PlaySfx_FlaggedCentered2`): the later.
        if play.cs_ctx.frames > 214 {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_LIGHT_GATHER - SFX_FLAG);
        }
        if play.cs_ctx.frames > 264 {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_GOD_LIGHTBALL_2 - SFX_FLAG);
        }
        if crate::demo_effect::cue_on(play, 6).is_some_and(|c| c.action == 2) {
            self.action = Demo6KAction::GatheringEnd;
        }
    }

    /// `func_80966E98`: the spirals turning; type 2 at 40 frames, gone at 65.
    fn func_80966e98(&mut self, play: &mut PlayState) {
        if play.cs_ctx.frames < 353 {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_LIGHT_GATHER - SFX_FLAG);
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_GOD_LIGHTBALL_2 - SFX_FLAG);
        }
        if play.cs_ctx.frames == 342 {
            play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_SAGE_SEAL);
        }
        if self.timer1 == 39 {
            play.audio.play_sfx_centered2(NA_SE_EV_CONSENTRATION);
            self.spawn(play, self.actor.world_pos + Vec3::new(0.0, 10.0, 0.0), 2);
        }
        if self.timer1 == 64 {
            self.actor.kill();
        }
        self.timer1 = self.timer1.wrapping_add(1);
    }

    /// `Actor_Spawn(.., ACTOR_DEMO_6K, pos, 0, 0, 0, params)`.
    fn spawn(&self, play: &mut PlayState, pos: Vec3, params: i16) {
        if let Err(e) = play.actor_spawn(ACTOR_DEMO_6K, pos, [0; 3], params) {
            log::debug!("Demo_6K {params}: {e:?}");
        }
    }

    /// `func_80966F84`: the seal: the light growing in the dark, then the vortex.
    fn func_80966f84(&mut self, play: &mut PlayState) {
        if self.timer1 < 5 {
            self.unk_168 = D_8096930C[(self.timer1 & 3) as usize];
        } else if self.timer1 < 15 {
            self.actor.scale = Vec3::splat(self.actor.scale.x + 0.012);
            eng_math::step_to_f(&mut self.unk_170, 0.6, 0.05);
            self.unk_168 = 1.0;
        } else {
            if self.timer1 == 15 {
                let pos = self.actor.world_pos;
                if let Err(e) = play.actor_spawn_as_child(&mut self.actor, crate::eff_dust::ACTOR_EFF_DUST, pos, [0; 3], crate::eff_dust::EFF_DUST_TYPE_1) {
                    log::debug!("Demo_6K's Eff_Dust: {e:?}");
                }
            }
            eng_math::step_to_f(&mut self.unk_16c, 1.0, 0.02);
            self.unk_168 = D_8096930C[(self.timer1 & 1) as usize];
        }
        self.timer1 = self.timer1.wrapping_add(1);
    }

    /// `func_80967A04`: the bridge's light `i` starts over, up high.
    fn func_80967a04(&mut self, play: &mut PlayState, i: usize) {
        let r = &mut play.rand;
        let y = r.zero_float(100.0) + 100.0;
        let speed = -3.0 - r.zero_float(6.0);
        let color = r.zero_float(6.0) as i32 as usize;
        let scale = r.zero_float(0.02) + 0.01;
        self.lights[i] = BridgeLight { x: (i as f32 * 10.0) - 80.0, y, speed, scale, color: color.min(5) };
    }

    /// `func_80967AD0`: the bridge's lights: along channel 1's cue, one more falling a frame on its
    /// id 2.
    fn func_80967ad0(&mut self, play: &mut PlayState) {
        if let Some(cue) = crate::demo_effect::cue_on(play, 1) {
            if cue.action == 2 {
                self.unk_170 += 1.0;
                self.actor.play_sfx_flagged_centered2(NA_SE_EV_RAINBOW_SHOWER - SFX_FLAG);
            }
            self.func_809691bc(play, 1);
        }
        for i in 0..(self.unk_170 as i32).clamp(0, 16) as usize {
            self.lights[i].y += self.lights[i].speed;
            if self.lights[i].y < 0.0 {
                self.func_80967a04(play, i);
            }
        }
        self.timer1 = self.timer1.wrapping_add(1);
    }

    /// `func_80967BF8`: 150 sparkles about Link.
    fn func_80967bf8(play: &mut PlayState) {
        let at = crate::bg_mori::player_pos(play);
        for _ in 0..150 {
            let r = &mut play.rand;
            let pos = Vec3::new(r.centered_float(15.0) + at.x, r.centered_float(15.0) + at.y + 30.0, r.centered_float(15.0) + at.z);
            let velocity = Vec3::new(r.centered_float(8.0) + 1.0, r.centered_float(4.0), r.centered_float(8.0) + 2.0);
            let life = r.zero_float(60.0) as i32 + 60;
            play.ss().0.kirakira_spawn_focused(pos, velocity, Vec3::ZERO, [255, 255, 255, 0], [255, 200, 0, 0], 1000, life);
        }
    }

    /// `func_80967DBC`: Ganondorf's ball.
    fn func_80967dbc(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_GANON_ATTACK_DEMO - SFX_FLAG);
        self.timer2 = self.timer2.wrapping_add(1);
        if self.timer2 > 44 {
            self.unk_293 = if self.unk_293 < 236 { self.unk_293 + 20 } else { 255 };
            if self.timer2 > 104 {
                Self::func_80967bf8(play);
                self.actor.kill();
                if let Some(h) = play.player {
                    play.audio.play_sfx_at_pos(oot_game::audio::sfx::SfxPos::Actor(h), NA_SE_EN_FANTOM_HIT_THUNDER);
                }
            } else if self.timer2 > 94 {
                self.actor.scale = Vec3::splat(self.actor.scale.x + 0.03);
                if self.timer2 == 95 {
                    audio_play_actor_sfx2(play, NA_SE_EN_GANON_FIRE_DEMO);
                }
            }
            let p = self.actor.world_pos;
            self.light_info = LightInfo::point_no_glow(p.x as i32 as i16, p.y as i32 as i16, p.z as i32 as i16, [255, 200, 0], self.unk_293 as i16);
            play.light_ctx.set_info(self.light_node, self.light_info);
        }
    }

    /// `func_80967F10`: the dark at Ganondorf's hand, its ball spawned on its first frame.
    fn func_80967f10(&mut self, play: &mut PlayState) {
        if self.timer2 == 0 {
            self.spawn(play, self.actor.world_pos, 13);
        }
        self.timer2 = self.timer2.wrapping_add(1);
        if self.timer2 > 60 {
            self.actor.kill();
        }
        self.actor.scale = Vec3::splat(0.05 - (self.timer2 as f32 * 0.00075));
    }

    /// `func_80967FFC`: the six spirals.
    fn draw_gathering(rs: &RenderState, out: &mut DrawOut) {
        use std::f32::consts::PI;
        let mut m = actor_draw_matrix(rs) * Mat4::from_rotation_x(-PI / 2.0) * Mat4::from_rotation_z(-PI / 2.0);
        for [p, e] in SPIRAL_COLORS {
            m *= Mat4::from_rotation_z(PI / 3.0);
            out.xlu.push(cmd(BAKE_SPIRAL, m, Some(([p[0], p[1], p[2], 255], [e[0], e[1], e[2], 255])), Some(&spiral_scroll(rs.switches[TIMER1])), None));
        }
    }

    /// `func_80968298`: the dark over the screen, the vortex, the light.
    fn draw_seal(&self, rs: &RenderState, out: &mut DrawOut) {
        let &[unk_168, unk_16c, unk_170] = rs.values.as_slice() else { return };
        out.xlu.push(oot_game::env_draw::fill_cmd([0, 0, 0, (unk_170 * 255.0) as i32 as u8]));
        let alpha = (unk_16c * 255.0) as i32 as u8;
        let colors = self.vertices.as_ref().map(|v| v.with_alphas(|i| (i < 63 && !SKIP_INDICES.contains(&i)).then_some(alpha)));
        let m = actor_draw_matrix(rs) * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        out.xlu.push(cmd(BAKE_VORTEX, m, None, Some(&vortex_scroll(rs.switches[TIMER1])), colors));
        out.xlu.push(cmd(BAKE_SEAL_LIGHT, m * Mat4::from_scale(Vec3::splat(self.unk_164 * unk_168)), None, None, None));
    }

    /// `func_809688C4`: the bridge's 16 lights across the view, the last twice.
    fn draw_bridge_lights(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if crate::demo_effect::cue_on(play, 1).is_none_or(|c| c.action == 1) {
            return;
        }
        let yaw = play.cam_dir_yaw().wrapping_add(i16::MIN);
        let m = actor_draw_matrix(rs) * Mat4::from_rotation_y(oot_game::sys_matrix::binang_to_rad(yaw));
        for (i, l) in self.lights.iter().chain(self.lights.last()).enumerate() {
            let i = i.min(15);
            let scale = l.scale * D_8096931C[(play.state_frames as usize + i) & 3];
            let c = ENV_COLORS[l.color];
            let b = oot_game::draw::replace_rotation(m * Mat4::from_translation(Vec3::new(l.x, l.y, 0.0)) * Mat4::from_scale(Vec3::splat(scale)), view.billboard);
            out.xlu.push(cmd(BAKE_FLASH, b, Some(([255; 4], [c[0], c[1], c[2], 255])), None, None));
        }
    }

    /// `func_80968B70`: the dark at Ganondorf's hand, facing the camera.
    fn draw_gnd_magic(rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let timer2 = rs.switches[TIMER2];
        let t = timer2 as f32;
        let m = actor_draw_matrix(rs) * view.billboard * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        let (p, e) = gnd_magic_colors(t);
        out.xlu.push(cmd(BAKE_GND_MAGIC, m, Some((p, [e[0], e[1], e[2], 128])), Some(&gnd_magic_scroll(timer2)), None));
    }

    /// `func_80968FB0`: the ball: its scale applied twice, as the C does, and beating.
    fn draw_gnd_ball(rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let beat = D_809693CC[(play.gameplay_frames as usize * 4) & 0xF] as f32 * 0.01 + 1.0;
        let m = actor_draw_matrix(rs) * Mat4::from_scale(rs.scale * beat) * view.billboard;
        let mut sv = SegmentValues::default();
        sv.prim[SEG_SCROLL as usize] = Some([255, 255, 255, rs.switches[COLOR] as u8]);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_GND_BALL)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    /// `func_80967410`: types 14 to 19: the cue's place, shown with sparkles on its id 3.
    fn func_80967410(&mut self, play: &mut PlayState) {
        let channel = (TYPE.get(self.actor.params) - 14) as usize;
        self.timer2 = self.timer2.wrapping_add(1);
        self.actor.scale = Vec3::splat(0.2);
        let cue = if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions[channel] } else { None };
        match cue {
            Some(cue) => {
                self.func_809691bc(play, channel);
                if cue.action == 3 {
                    self.flags &= !1;
                    self.func_80967244(play);
                } else {
                    self.flags |= 1;
                }
            }
            None => self.flags |= 1,
        }
    }
}

/// `func_80968B70`'s prim and env at `timer2`: violet out of nothing (to 40), red (to 50), yellow.
pub fn gnd_magic_colors(t: f32) -> ([u8; 4], [u8; 3]) {
    let u = |x: f32| x as i32 as u8;
    if t < 40.0 {
        let p = u(100.0 - t * 2.5);
        let e = 100 - p;
        ([p, 0, p, u(t * 6.375)], [e, 0, e * 2])
    } else if t < 50.0 {
        let p = u(t * 5.0 - 200.0);
        ([p, 0, 0, 255], [100 - p, p * 2, 200 - p * 4])
    } else {
        let p = u(t * 5.0 - 250.0);
        ([p * 2 + 50, p * 3, p, 255], [p * 2 + 50, 100u8.wrapping_sub(p), 0])
    }
}

/// A draw of `bake` with its colours (prim, env), segment 8's scroll and its vertices' colours.
fn cmd(bake: &str, m: Mat4, colors: Option<([u8; 4], [u8; 4])>, scroll: Option<&[(u32, u32)]>, vertex_colors: Option<Vec<[u8; 4]>>) -> DrawCmd {
    let mut sv = SegmentValues::default();
    if let Some((p, e)) = colors {
        sv.prim[SEG_COLOR as usize] = Some(p);
        sv.env[SEG_COLOR as usize] = Some(e);
    }
    if let Some(s) = scroll {
        sv.read(SEG_SCROLL, s);
    }
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), vertex_colors, ..Default::default() } }
}

/// The render state's switches.
const COLOR: usize = 2;
const TIMER2: usize = 3;
const TIMER1: usize = 4;

impl ActorImpl for Demo6K {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `Demo6K_Update`: the action.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Demo6KAction::WaitForObject => self.wait_for_object(play),
            Demo6KAction::SageLight => self.func_80967410(play),
            Demo6KAction::SageBall => self.func_8096712c(play),
            Demo6KAction::SageBallEnd => self.func_809670ac(),
            Demo6KAction::WitchMagic => self.func_809674e0(play),
            Demo6KAction::MagicVanish => self.func_8096784c(play),
            Demo6KAction::BridgeLights => self.func_80967ad0(play),
            Demo6KAction::Gathering => self.func_80966e04(play),
            Demo6KAction::GatheringEnd => self.func_80966e98(play),
            Demo6KAction::Seal => self.func_80966f84(play),
            Demo6KAction::GndMagic => self.func_80967f10(play),
            Demo6KAction::GndBall => self.func_80967dbc(play),
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.drawn as u32, self.flags as u32, self.unk_293 as u32, self.timer2 as u32, self.timer1 as u32];
        rs.values = vec![self.unk_168, self.unk_16c, self.unk_170];
        rs
    }

    /// `func_8096865C` (`params > 8`: `gEffFlash1DL`, else `gEffFlash2DL`): unless hidden, two flashes facing the
    /// camera, turned `timer2 * 6`° each way.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if rs.switches.len() < 5 || rs.switches[0] == 0 || rs.switches[1] & 1 != 0 {
            return;
        }
        match TYPE.get(self.actor.params) {
            0 => return self.draw_bridge_lights(rs, play, view, out),
            1 => return Self::draw_gathering(rs, out),
            2 => return self.draw_seal(rs, out),
            12 => return Self::draw_gnd_magic(rs, view, out),
            13 => return Self::draw_gnd_ball(rs, play, view, out),
            _ => {}
        }
        let c = ENV_COLORS[(rs.switches[2] as usize).min(ENV_COLORS.len() - 1)];
        let bake = if TYPE.get(self.actor.params) > 8 { BAKE_FLASH } else { BAKE_FLASH_2 };
        let timer2 = rs.switches[3] as u16;
        let m = actor_draw_matrix(rs) * view.billboard;
        let rot = deg_to_rad((timer2 as i32 * 6) as f32);
        let neg = deg_to_rad(-((timer2 as i32 * 6) as f32));
        for b in [m * Mat4::from_rotation_z(rot), m * Mat4::from_rotation_z(neg)] {
            let mut sv = SegmentValues::default();
            sv.prim[SEG_COLOR as usize] = Some([255, 255, 255, 255]);
            sv.env[SEG_COLOR as usize] = Some([c[0], c[1], c[2], 255]);
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: b, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

    /// `Demo6K_Destroy`: the light out.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
