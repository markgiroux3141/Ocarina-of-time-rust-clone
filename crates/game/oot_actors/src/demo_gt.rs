//! `Demo_Gt` (`ovl_Demo_Gt/z_demo_gt.c`, its six parts): Ganon's Tower as it falls, in
//! `gGanonCastleCollapseCs` (`ganon_demo`'s layer 4), a piece an actor, all of `object_gt`:
//!
//! | Params | What | Cue channel |
//! |---|---|---|
//! | 0 | the tower's outside, with its flames and smoke | 1 |
//! | 1 | what's left standing inside, a DynaPoly actor | 2 |
//! | 2 | what's left around it, a DynaPoly actor | 3 |
//! | 5, 6, 7 | a pillar each, falling over | 4, 5, 6 |
//! | 23, 24 | the two walkways | 7, 9 |
//!
//! Each shakes half a unit up and down, and goes where its channel's cue 2 says; cue 3 makes a pillar
//! topple. Dust, explosions, rubble (`gGanonRubbleDL`, `object_geff`) and rings of cloud
//! (`Bg_Spot16_Doughnut`) come at fixed frames of the script.
//!
//! Outside a cutscene's layer they're all gone at once: `ganon_demo`'s other layers place them too.
//!
//! The whole overlay is ported, without the debug ROM's register checks (`kREG(1)` and on, all 0; the
//! positions and angles the draws and the shake read from registers are 0 too, so the eight shakes are
//! one). The controller's rumble isn't (BACKLOG #115).
//!
//! Params: `piece` (whole: 0, 1, 2, 5, 6, 7, 23 or 24; any other is gone at once).
//! Flags: none; it reads the cutscene's cues and frame.

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::audio::sfx::{NA_SE_EV_EARTHQUAKE, NA_SE_IT_BOMB_EXPLOSION, SFX_FLAG, SfxPos};
use oot_game::effect::SsSpawn;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::env::lerp_weight_accel_decel;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::{gfx_two_tex_scroll, gfx_two_tex_scroll_env_color};
use oot_game::sys_matrix::{MtxF, binang_to_rad};

use crate::bg_mori::actor_base;
use crate::bg_spot02_objects::NA_SE_EV_GRAVE_EXPLOSION;
use crate::bg_spot16_doughnut::ACTOR_BG_SPOT16_DOUGHNUT;
use crate::demo_effect::cue_on;

/// `ACTOR_DEMO_GT` (`actor_table.h`: 0x0174).
pub const ACTOR_DEMO_GT: i16 = 0x0174;
pub const OBJECT: &str = "object_gt";
/// `OBJECT_GEFF` (`object_table.h`: 0x0186): the rubble's.
const OBJECT_GEFF: i16 = 0x0186;
/// `NA_SE_EV_TOWER_PARTS_BROKEN` (`environmentbank_table.h`: 0x28DE).
pub const NA_SE_EV_TOWER_PARTS_BROKEN: u16 = 0x28DE;
/// `SEQ_CS_EFFECTS_TOWER_COLLAPSE` (`sequence.h`).
pub const SEQ_CS_EFFECTS_TOWER_COLLAPSE: u8 = 0xD;

/// `Demo_Gt_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_DEMO_GT, name: "Demo_Gt", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `DemoGt_Init`'s switch.
pub const PIECE: Field = Field::whole(
    "piece",
    Kind::Named(&[
        (0, "the tower's outside, burning"),
        (1, "what's left inside, with collision"),
        (2, "what's left around it, with collision"),
        (5, "a pillar (cue channel 4)"),
        (6, "a pillar (cue channel 5)"),
        (7, "a pillar (cue channel 6)"),
        (23, "a walkway (cue channel 7)"),
        (24, "a walkway (cue channel 9)"),
    ]),
    "which piece of the falling tower",
);

/// Demo_Gt's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PIECE], flags: &[], todo: false, objects: &[ObjectNeed::new("object_geff").when("piece", &[1, 2]).note("the rubble")], texts: &[] };

const BAKE_TOWER: &str = "Demo_Gt/tower";
const BAKE_FLAMES: &str = "Demo_Gt/flames";
const BAKE_INNER: &str = "Demo_Gt/inner";

/// `Gfx_TwoTexScrollEnvColor(0, 0, unk_198[0], 0x20, 0x40, 1, 0, unk_198[1], 0x20, 0x40, r, g, b, 0x80)`.
fn wall_scroll(unk_198: [i32; 2], c: [i32; 3]) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll_env_color(0, 0, unk_198[0] as u32, 0x20, 0x40, 1, 0, unk_198[1] as u32, 0x20, 0x40, c[0] as u32, c[1] as u32, c[2] as u32, 0x80)
}

/// `Gfx_TwoTexScroll(0, 0, frames * 0x14, 0x10, 0x200, 1, 0, frames * 0x1E, 0x10, 0x200)`.
fn flame_scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, frames.wrapping_mul(0x14), 0x10, 0x200, 1, 0, frames.wrapping_mul(0x1E), 0x10, 0x200)
}

pub fn bakes() -> Vec<MeshBake> {
    let wall = || BakeSegment::Dynamic(wall_scroll([0, 0], [100, 100, 100]));
    let bake = |name: &str, segments, prelude, dl: &str| MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude, body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]) };
    vec![
        bake(BAKE_TOWER, vec![(0x08, wall()), (0x0A, wall())], vec![], "gTowerCollapseCsExteriorStructureDL"),
        // Its env colour, (128, 128, 128, 128), on a segment the list doesn't use.
        bake(BAKE_FLAMES, vec![(0x09, BakeSegment::Dynamic(flame_scroll(0))), (0x0B, BakeSegment::Commands(vec![(0xFB00_0000, 0x8080_8080), (0xDF00_0000, 0)]))], vec![0x0B], "gTowerCollapseCsFlameSmokeDL"),
        bake(BAKE_INNER, vec![(0x08, wall())], vec![], "gTowerCollapseCsCollapsedStructureInnerDL"),
    ]
}

pub struct DemoGt {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `updateMode`: `sUpdateFuncs`' index.
    pub update_mode: i32,
    /// `drawConfig`: `sDrawFuncs`' index.
    pub draw_config: i32,
    /// `unk_16C`: the shake's angles (only `y` moves anything).
    pub unk_16c: [i16; 3],
    /// `unk_172`, `unk_174`: how far it's fallen over, and by how much this frame.
    pub unk_172: i16,
    pub unk_174: i16,
    /// `unk_178`, `unk_188`, `unk_198`: the walls' two env colours and their scrolls.
    pub unk_178: [i32; 3],
    pub unk_188: [i32; 3],
    pub unk_198: [i32; 2],
    /// The functions' `static Actor* cloudRing`s: `func_8097F96C`'s for piece 1; `func_80980184`'s and
    /// `func_80980218`'s for piece 2. There is one of each piece, so they're its own.
    cloud_rings: [Option<ActorHandle>; 2],
}

fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

/// `DemoGt_SpawnDust`: `func_8002843C` in brown and red.
fn spawn_dust(ss: &mut SsSpawn<'_>, pos: Vec3, velocity: Vec3, accel: Vec3, scale: f32, scale_step: i16, life: i16) {
    let s = (ss.rand.zero_one() * (scale * 0.2) + scale) as i16;
    ss.func_8002843c(pos, velocity, accel, [100, 80, 100, 0], [255, 110, 96, 0], s, scale_step, life);
}

/// `func_8097D7D8`: a puff every `arg4` frames, on the `arg5`th.
fn func_8097d7d8(play: &mut PlayState, pos: Vec3, vel_offset: Vec3, scale: f32, arg4: i32, arg5: i32, life: i16) {
    if (play.gameplay_frames as i32 % arg4).abs() == arg5 {
        let velocity = Vec3::new(0.0, 6.0 * scale, 0.0) + vel_offset;
        play.with_ss(|ss| spawn_dust(ss, pos, velocity, Vec3::ZERO, 300.0 * scale, (15.0 * scale) as i16, life));
    }
}

/// `DemoGt_SpawnExplosionWithSound` (`DemoGt_PlayExplosion1Sfx`).
fn spawn_explosion_with_sound(play: &mut PlayState, pos: Vec3, scale: f32) {
    play.with_ss(|ss| ss.bomb2_spawn_layered(pos, Vec3::ZERO, Vec3::ZERO, (100.0 * scale) as i16, (15.0 * scale) as i16));
    play.sfx_source_play_sfx_at_fixed_world_pos(pos, 60, NA_SE_IT_BOMB_EXPLOSION);
}

/// The rubble's `arg5`: one of three by chance.
fn rubble_kind(ss: &mut SsSpawn<'_>, kinds: [i16; 3]) -> i16 {
    let r = ss.rand.zero_one();
    if r < 0.1 {
        kinds[0]
    } else if r < 0.7 {
        kinds[1]
    } else {
        kinds[2]
    }
}

/// The rubble's `EffectSsKakera_Spawn`: `gGanonRubbleDL`.
#[allow(clippy::too_many_arguments)]
fn rubble(ss: &mut SsSpawn<'_>, pos: Vec3, velocity: Vec3, at: Vec3, gravity: i16, arg5: i16, arg6: i16, arg7: i16, scale_range: f32, life_range: f32) {
    let scale = (ss.rand.zero_one() * scale_range + 30.0) as i32 as i16;
    let life = (ss.rand.zero_one() * life_range) as i32 + 30;
    ss.kakera_spawn(pos, velocity, at, gravity, arg5, arg6, arg7, 0, scale, 2, 300, life, KAKERA_COLOR_NONE, OBJECT_GEFF, Some(("object_geff", "gGanonRubbleDL")));
}

/// `func_8097DAC8`: twelve pieces thrown out ahead (+x).
fn func_8097dac8(play: &mut PlayState, spawner_pos: Vec3) {
    play.with_ss(|ss| {
        let mut angle: i16 = 0;
        for _ in 0..12 {
            let pos = Vec3::new(eng_math::sin_s(angle) * 46.0, ss.rand.zero_one() * 75.0 + 2.0, eng_math::cos_s(angle) * 46.0);
            let velocity = Vec3::new(pos.x * 0.1 + 20.0, ss.rand.zero_one() * 16.0, pos.z * 0.1);
            let kind = rubble_kind(ss, [96, 64, 32]);
            rubble(ss, pos + spawner_pos, velocity, spawner_pos, -247, kind, 3, 0, 10.0, 0.0);
            angle = angle.wrapping_add(0x1555);
        }
    });
}

/// `func_8097DD28`: eight pieces dropping.
fn func_8097dd28(play: &mut PlayState, spawner_pos: Vec3) {
    play.with_ss(|ss| {
        let mut angle: i16 = 0;
        for _ in 0..8 {
            let pos = Vec3::new(eng_math::sin_s(angle) * 30.0, ss.rand.zero_one() * 75.0 + 2.0, eng_math::cos_s(angle) * 30.0);
            let velocity = Vec3::new(0.0, ss.rand.zero_one() * -4.0, pos.z * 0.1);
            let kind = rubble_kind(ss, [96, 64, 32]);
            rubble(ss, pos + spawner_pos, velocity, spawner_pos, -247, kind, 3, 0, 10.0, 0.0);
            angle = angle.wrapping_add(0x2000);
        }
    });
}

/// `func_8097DF70`: twelve pieces thrown up and around.
fn func_8097df70(play: &mut PlayState, spawner_pos: Vec3) {
    play.with_ss(|ss| {
        let mut angle: i16 = 0;
        for _ in 0..12 {
            let pos = Vec3::new(eng_math::sin_s(angle) * 16.0, ss.rand.zero_one() * 5.0 + 2.0, eng_math::cos_s(angle) * 16.0);
            let velocity = Vec3::new(pos.x * 0.6, ss.rand.zero_one() * 36.0 + 6.0, pos.z * 0.6);
            let kind = rubble_kind(ss, [97, 65, 33]);
            rubble(ss, pos + spawner_pos, velocity, spawner_pos, -200, kind, 10, 10, 30.0, 30.0);
            angle = angle.wrapping_add(0x1555);
        }
    });
}

/// `func_8097E1D4`: one piece off the ring of dust, thrown along `arg2`.
fn func_8097e1d4(ss: &mut SsSpawn<'_>, arg1: Vec3, arg2: i16) {
    let pos = Vec3::new(0.0, ss.rand.zero_one() * 75.0 - 28.0, 46.0);
    let velocity = Vec3::new(eng_math::sin_s(arg2) * 3.0, ss.rand.zero_one() * -4.0 + 10.0, eng_math::cos_s(arg2) * 3.0);
    let kind = rubble_kind(ss, [97, 65, 33]);
    rubble(ss, pos + arg1, velocity, arg1, -247, kind, 3, 0, 10.0, 0.0);
}

/// `func_8097E454`: `arg6` puffs in a ring `arg4` across, `arg7` frames to go round.
#[allow(clippy::too_many_arguments)]
fn func_8097e454(play: &mut PlayState, spawner_pos: Vec3, velocity: Vec3, accel: Vec3, arg4: f32, scale: f32, arg6: i32, arg7: i32, life: i16) {
    if arg7 > 0 && arg6 > 0 {
        let frames = (play.gameplay_frames as i32).abs() % arg7;
        let mut phi_s0 = (0x10000 * frames / arg6) as i16;
        let increment = (0x10000 / arg6) as i16;
        play.with_ss(|ss| {
            let mut i = frames;
            while i < arg6 {
                let pos = spawner_pos + Vec3::new(eng_math::sin_s(phi_s0) * arg4, 0.0, eng_math::cos_s(phi_s0) * arg4);
                spawn_dust(ss, pos, velocity, accel, 300.0 * scale, (15.0 * scale) as i16, life);
                if ss.rand.zero_one() <= 0.05 {
                    func_8097e1d4(ss, pos, phi_s0);
                }
                phi_s0 = phi_s0.wrapping_add(increment);
                i += arg7;
            }
        });
    }
}

/// `DemoGt_PlayEarthquakeSfx` (and `DemoGt_Rumble`: BACKLOG #115).
fn play_earthquake_sfx(play: &mut PlayState) {
    play.audio.play_sfx_centered(NA_SE_EV_EARTHQUAKE - SFX_FLAG);
}

/// `func_8097E704`.
fn func_8097e704(play: &PlayState, cue_id: u16, cue_channel: usize) -> bool {
    cue_on(play, cue_channel).is_some_and(|c| c.action == cue_id)
}

impl DemoGt {
    /// `DemoGt_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let (mode, draw, col) = match PIECE.get(actor.params) {
            0 => (0, 1, None),
            1 => (1, 2, Some("gTowerCollapseCsCollapsedStructureInnerCol")),
            2 => (2, 3, Some("gTowerCollapseCsCollapsedStructureOuterCol")),
            5 => (3, 4, None),
            6 => (4, 5, None),
            7 => (5, 6, None),
            23 => (6, 7, None),
            24 => (7, 8, None),
            _ => (-1, 0, None),
        };
        // Actor_Init's 0.01, ten times; sInitChain's 0.1 for the two with collision.
        actor.scale = Vec3::splat(0.1);
        let mut this = DemoGt {
            actor,
            bg: BG_ACTOR_MAX,
            update_mode: mode,
            draw_config: draw,
            unk_16c: [0; 3],
            unk_172: 0,
            unk_174: 0,
            unk_178: [0; 3],
            unk_188: [0; 3],
            unk_198: [0; 2],
            cloud_rings: [None; 2],
        };
        // func_8097EE44 (DemoGt_IsCutsceneLayer).
        if mode < 0 || !play.is_cutscene_layer() {
            this.actor.kill();
        } else if let Some(col) = col {
            if let Some(h) = crate::obj_kibako2::load_collision(play, OBJECT, col) {
                this.bg = play.col.dyna.set_bg_actor(h, source(&this.actor), 0);
            }
        }
        Box::new(this)
    }

    /// `func_8097E744`: where the channel's cue says, between its ends.
    fn func_8097e744(&mut self, play: &PlayState, cue_channel: usize) {
        if let Some(cue) = cue_on(play, cue_channel) {
            let lerp = lerp_weight_accel_decel(cue.end_frame, cue.start_frame, play.cs_ctx.frames, 8, 0);
            let (start, end) = (cue.start_pos.as_vec3(), cue.end_pos.as_vec3());
            self.actor.world_pos = (end - start) * lerp + start;
        }
    }

    /// `func_8097E824`: the shake, half a unit (every channel's registers are 0, so it's the same for all).
    fn func_8097e824(&mut self) {
        for a in &mut self.unk_16c {
            *a = a.wrapping_add(i16::MIN);
        }
        self.actor.world_pos.y += eng_math::cos_s(self.unk_16c[1]) * 0.5;
    }

    /// `func_8097ED64`.
    fn func_8097ed64(&mut self, play: &PlayState, cue_channel: usize) {
        self.func_8097e744(play, cue_channel);
        self.func_8097e824();
    }

    /// `func_8097F1D8`, `func_80981D20`, `func_809820E0`, `DemoGt_Update16` to `18`: falling over, faster
    /// as it goes, to `max`.
    fn tilt(&mut self, rate: f32, min: f32, max: i16) {
        let temp = self.unk_172 as f32;
        self.unk_174 = (temp * rate + min) as i16;
        self.unk_172 = self.unk_172.wrapping_add(self.unk_174);
        if self.unk_172 > max {
            self.unk_172 = max;
        }
    }

    /// `func_8097F280`: the tower's two colours: lit by the fire, grey from frame 170.
    fn func_8097f280(&mut self, play: &PlayState) {
        let frame = play.cs_ctx.frames;
        if frame < 160 {
            self.unk_178 = [100, 255, 200];
            self.unk_188 = [255, 120, 100];
            self.unk_198[0] += 1;
            self.unk_198[1] -= 1;
        } else if frame < 170 {
            let t = lerp_weight_accel_decel(170, 160, frame, 0, 0);
            self.unk_178 = [(t * -63.0 + 163.0) as i32, (t * -155.0 + 255.0) as i32, (t * -100.0 + 200.0) as i32];
            self.unk_188 = [(t * -155.0 + 255.0) as i32, (t * -20.0 + 120.0) as i32, 100];
        } else {
            self.unk_178 = [100; 3];
            self.unk_188 = [100; 3];
        }
    }

    /// `func_8097FDDC`: the inside's colour, grey from frame 620.
    fn func_8097fddc(&mut self, play: &PlayState) {
        let frame = play.cs_ctx.frames;
        if frame < 610 {
            self.unk_178 = [163, 193, 193];
            self.unk_198[0] += 1;
            self.unk_198[1] -= 1;
        } else if frame < 620 {
            let t = lerp_weight_accel_decel(620, 610, frame, 0, 0);
            self.unk_178 = [(t * -13.0 + 163.0) as i32, (t * -43.0 + 193.0) as i32, (t * -43.0 + 193.0) as i32];
        } else {
            self.unk_178 = [150; 3];
        }
    }

    /// `func_8097F19C`: the outside's dust (`func_8097EF40`) and explosions (`func_8097F0AC`).
    fn func_8097f19c(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        match play.cs_ctx.frames {
            220 => {
                let (velocity, accel) = (Vec3::new(0.0, -16.0, 0.0), Vec3::new(0.0, 1.2, 0.0));
                play.with_ss(|ss| {
                    spawn_dust(ss, pos + Vec3::new(256.0, 679.0, 82.0), velocity, accel, 1700.0, 15, 30);
                    spawn_dust(ss, pos + Vec3::new(256.0, 679.0, -60.0), velocity, accel, 1700.0, 15, 30);
                });
            }
            140 => spawn_explosion_with_sound(play, pos + Vec3::new(260.0, 340.0, 45.0), 2.0),
            176 => spawn_explosion_with_sound(play, pos + Vec3::new(260.0, 840.0, 45.0), 2.0),
            _ => {}
        }
    }

    /// `DemoGt_SpawnCloudRing` the first time, then the ring put at `pos`.
    fn cloud_ring(&mut self, play: &mut PlayState, i: usize, pos: Vec3, params: i16) {
        match self.cloud_rings[i] {
            None => self.cloud_rings[i] = play.actor_spawn(ACTOR_BG_SPOT16_DOUGHNUT, pos, [0; 3], params).ok(),
            Some(h) => {
                if let Some(a) = play.actors.actor_mut(h) {
                    a.world_pos = pos;
                }
            }
        }
    }

    /// `func_8097FD70`: the inside's.
    fn func_8097fd70(&mut self, play: &mut PlayState) {
        let frame = play.cs_ctx.frames;
        let pos = self.actor.world_pos;
        // func_8097F96C.
        if frame > 1059 && frame < 1062 {
            self.cloud_ring(play, 0, pos + Vec3::new(0.0, 612.0, 0.0), 2);
        }
        // func_8097FA1C.
        if frame > 502 && frame < 581 {
            func_8097d7d8(play, pos + Vec3::new(300.0, 360.0, -377.0), Vec3::new(-12.0, -17.0, 5.0), 6.0, 6, 1, 35);
        }
        // func_8097FAFC: its `velocity` and `accel` are static, and only its last two frames change them.
        if frame > 582 && frame < 683 {
            let velocity = Vec3::new(0.0, if frame == 682 { 1.0 - 200.0 } else { 1.0 }, 0.0);
            let accel = Vec3::new(0.0, if frame >= 681 { -200.0 } else { 0.0 }, 0.0);
            func_8097e454(play, pos + Vec3::new(0.0, 680.0, 0.0), velocity, accel, 280.0, 8.0, 11, 1, 3);
        }
        // func_8097FC1C.
        if frame > 682 {
            func_8097d7d8(play, pos + Vec3::new(260.0, 360.0, 260.0), Vec3::new(5.0, -16.0, -16.0), 6.0, 6, 0, 35);
        }
        // func_8097FCE4.
        if frame == 503 {
            spawn_explosion_with_sound(play, pos + Vec3::new(300.0, 560.0, -377.0), 2.0);
        }
    }

    /// `func_80980C90`: what's around it's.
    fn func_80980c90(&mut self, play: &mut PlayState) {
        let frame = play.cs_ctx.frames;
        let (pos, home) = (self.actor.world_pos, self.actor.home_pos);
        // func_80980184, func_80980218.
        if frame > 1027 && frame < 1031 {
            self.cloud_ring(play, 0, pos + Vec3::new(0.0, 247.0, 0.0), 3);
        }
        if frame > 997 && frame < 1001 {
            self.cloud_ring(play, 1, home + Vec3::new(0.0, 38.0, 0.0), 4);
        }
        let mut puff = |on: bool, at: Vec3, off: Vec3, scale: f32, arg4: i32, arg5: i32, life: i16| {
            if on {
                func_8097d7d8(play, at, off, scale, arg4, arg5, life);
            }
        };
        // func_809802AC, func_8098036C, func_80980430, func_80980504.
        puff(frame > 109 && frame < 140, pos + Vec3::new(-100.0, 1260.0, -323.0), Vec3::new(0.0, 0.0, -10.0), 4.0, 3, 0, 20);
        puff(frame > 284 && frame < 421, pos + Vec3::new(760.0, -40.0, -240.0), Vec3::new(5.0, -3.0, 0.0), 6.0, 6, 1, 35);
        puff(frame > 709, pos + Vec3::new(760.0, -40.0, -240.0), Vec3::new(5.0, -3.0, 0.0), 6.0, 6, 1, 35);
        puff(frame > 704, pos + Vec3::new(830.0, 60.0, 390.0), Vec3::new(5.0, -16.0, -16.0), 6.0, 6, 2, 35);
        // func_809805D8, func_809806B8, func_8098078C.
        puff(frame > 739 && frame < 781, home + Vec3::new(550.0, -110.0, 50.0), Vec3::new(15.0, -26.0, 0.0), 6.0, 6, 4, 35);
        puff(frame > 964, pos + Vec3::new(460.0, 60.0, 760.0), Vec3::new(5.0, -16.0, -16.0), 6.0, 6, 3, 35);
        puff(frame > 939, pos + Vec3::new(360.0, 70.0, -640.0), Vec3::new(5.0, -16.0, -16.0), 6.0, 6, 0, 35);
        // func_8098085C.
        match frame {
            58 => spawn_explosion_with_sound(play, pos + Vec3::new(900.0, -50.0, 93.0), 2.0),
            80 => spawn_explosion_with_sound(play, pos + Vec3::new(810.0, 200.0, -37.0), 0.9),
            90 => spawn_explosion_with_sound(play, pos + Vec3::new(-220.0, 1350.0, -287.0), 2.0),
            _ => {}
        }
        // func_809809C0 (DemoGt_SpawnExplosionNoSound).
        let door = pos + Vec3::new(790.0, 60.0, 23.0);
        if frame > 469 && frame < 481 && play.gameplay_frames.is_multiple_of(12) {
            play.with_ss(|ss| ss.bomb2_spawn_layered(door, Vec3::new(20.0, 6.0, 0.0), Vec3::ZERO, 200, 50));
        }
        // func_80980AD4, func_80980B68, func_80980BFC (DemoGt_PlayExplosion2Sfx).
        let (at, throw): (Vec3, fn(&mut PlayState, Vec3)) = match frame {
            477 => (door, func_8097dac8),
            317 => (pos + Vec3::new(980.0, 410.0, -177.0), func_8097dd28),
            740 => (door, func_8097df70),
            _ => return,
        };
        throw(play, at);
        play.sfx_source_play_sfx_at_fixed_world_pos(at, 60, NA_SE_EV_GRAVE_EXPLOSION);
    }

    /// `func_80980F58`, `func_80981424`, `func_809818FC`, `func_80981CEC`, `func_809820AC`: breaking off.
    fn breaking_sfx(&self, play: &mut PlayState, frame: u16) {
        if play.cs_ctx.frames == frame {
            let pos = play.cur_actor.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
            play.audio.play_sfx_at_pos(pos, NA_SE_EV_TOWER_PARTS_BROKEN - SFX_FLAG);
        }
    }

    /// A pillar's three modes: shaking on the spot till cue 2 (`moving`) or 3 (`falling`), following its
    /// cue, or toppling.
    fn pillar(&mut self, play: &mut PlayState, cue_channel: usize, sfx_frame: u16, moving: i32, falling: i32) {
        if self.update_mode == moving {
            self.func_8097ed64(play, cue_channel);
        } else {
            self.func_8097e824();
        }
        self.breaking_sfx(play, sfx_frame);
        if self.update_mode != moving {
            if func_8097e704(play, 2, cue_channel) {
                self.update_mode = moving;
            } else if func_8097e704(play, 3, cue_channel) {
                self.update_mode = falling;
            }
        }
    }

    /// The draws' axis: `drawConfig`'s angle, a quarter turn on (`(Math_CosS(a), 0, Math_SinS(a))`), or
    /// `None` for the two that stay upright.
    pub fn tilt_axis(&self) -> Option<Vec3> {
        let base: i32 = match self.draw_config {
            1 | 4 => 0,
            5 => -0x4000,
            6 => 0x4000,
            7 => 0x7FEC,
            8 => 0xBE80,
            _ => return None,
        };
        let a = (base + 0x4000) as i16;
        Some(Vec3::new(eng_math::cos_s(a), 0.0, eng_math::sin_s(a)))
    }

    /// The draws' matrix: the actor's, then the tilt (their offset is a register's times, so 0).
    fn draw_matrix(&self, rs: &RenderState) -> Mat4 {
        let unk_172 = rs.angles.first().copied().unwrap_or(self.unk_172);
        let m = actor_draw_matrix(rs);
        match self.tilt_axis() {
            Some(axis) => m * MtxF::rotate_axis(binang_to_rad(unk_172).abs(), axis).to_mat4(),
            None => m,
        }
    }
}

impl ActorImpl for DemoGt {
    actor_base!();

    /// `DemoGt_Update` (`sUpdateFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        match self.update_mode {
            // DemoGt_Update0, DemoGt_Update8.
            0 | 8 => {
                self.func_8097f280(play);
                if self.update_mode == 8 {
                    self.tilt(0.048, 10.0, 0x250);
                    self.func_8097ed64(play, 1);
                } else {
                    self.func_8097e824();
                }
                self.func_8097f19c(play);
                // func_8097F3EC.
                if self.update_mode == 0 && func_8097e704(play, 2, 1) {
                    self.update_mode = 8;
                }
                play_earthquake_sfx(play);
                // func_8097EF00.
                if play.cs_ctx.frames == 527 {
                    play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_TOWER_COLLAPSE);
                }
            }
            // DemoGt_Update1 and DemoGt_Update9 (func_8097FED8).
            1 | 9 => {
                self.func_8097fddc(play);
                if self.update_mode == 9 {
                    self.func_8097ed64(play, 2);
                } else {
                    self.func_8097e824();
                }
                self.func_8097fd70(play);
                if func_8097e704(play, 2, 2) {
                    self.update_mode = 9;
                }
            }
            // DemoGt_Update2 and DemoGt_Update10 (func_80980D74).
            2 | 10 => {
                if self.update_mode == 10 {
                    self.func_8097ed64(play, 3);
                } else {
                    self.func_8097e824();
                }
                self.func_80980c90(play);
                if func_8097e704(play, 2, 3) {
                    self.update_mode = 10;
                }
            }
            // DemoGt_Update3 to 5, DemoGt_Update11 to 13.
            3 | 11 => self.pillar(play, 4, 244, 11, 16),
            4 | 12 => self.pillar(play, 5, 789, 12, 17),
            5 | 13 => self.pillar(play, 6, 845, 13, 18),
            // DemoGt_Update6 and DemoGt_Update7 (func_80981DC8, func_80982188).
            6 | 7 => {
                let (channel, sfx_frame) = if self.update_mode == 6 { (7, 183) } else { (9, 154) };
                self.func_8097e824();
                self.breaking_sfx(play, sfx_frame);
                if func_8097e704(play, 2, channel) {
                    self.update_mode += 8;
                }
            }
            // DemoGt_Update14 and DemoGt_Update15.
            14 | 15 => {
                let (channel, sfx_frame) = if self.update_mode == 14 { (7, 183) } else { (9, 154) };
                self.tilt(0.048, 100.0, 0x4000);
                self.func_8097ed64(play, channel);
                self.breaking_sfx(play, sfx_frame);
            }
            // DemoGt_Update16 to 18.
            16 => self.tilt(0.048, 98.0, 0x4000),
            17 => self.tilt(0.048, 50.0, 0x4000),
            18 => self.tilt(0.005, 50.0, 0x4000),
            _ => {}
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// The draws' dust: `func_80980F8C` (`DemoGt_Draw4`), `func_80981458` (`DemoGt_Draw5`), from the
    /// pillar's side as it falls.
    fn draw_update(&mut self, play: &mut PlayState) {
        let frame = play.cs_ctx.frames;
        let (at, vel_offset, scale, arg5) = match self.draw_config {
            4 if frame > 259 && frame < 289 => (Vec3::new(640.0, 2100.0, -170.0), Vec3::new(0.0, -17.0, 0.0), 3.0, 0),
            5 if frame > 855 && frame < 891 => (Vec3::new(0.0, 1170.0, -1100.0), Vec3::new(0.0, -30.0, 0.0), 7.1, 1),
            _ => return,
        };
        let dust_pos = self.draw_matrix(&RenderState::of(&self.actor)).transform_point3(at);
        func_8097d7d8(play, dust_pos, vel_offset, scale, 5, arg5, 30);
    }

    /// `DemoGt_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    fn render_state(&self) -> RenderState {
        RenderState { angles: vec![self.unk_172], ..RenderState::of(&self.actor) }
    }

    /// `DemoGt_Draw` (`sDrawFuncs`).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let m = self.draw_matrix(rs);
        let baked = |name: &str, sv: SegmentValues| DrawCmd { mesh: MeshKey::named(keys::bake(name)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } };
        let plain = |dl: &str| DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), m);
        match self.draw_config {
            1 => {
                let mut sv = SegmentValues::default();
                sv.read(0x08, &wall_scroll(self.unk_198, self.unk_178));
                sv.read(0x0A, &wall_scroll(self.unk_198, self.unk_188));
                out.opa.push(baked(BAKE_TOWER, sv));
                let mut sv = SegmentValues::default();
                sv.read(0x09, &flame_scroll(play.gameplay_frames));
                out.xlu.push(baked(BAKE_FLAMES, sv));
            }
            2 => {
                let mut sv = SegmentValues::default();
                sv.read(0x08, &wall_scroll(self.unk_198, self.unk_178));
                out.opa.push(baked(BAKE_INNER, sv));
            }
            3 => out.opa.push(plain("gTowerCollapseCsCollapsedStructureOuterDL")),
            // DemoGt_Draw4: gone once it's down.
            4 if play.cs_ctx.frames >= 301 => {}
            4..=6 => out.opa.push(plain("gTowerCollapseCsStandalonePillarDL")),
            7 => out.opa.push(plain("gTowerCollapseCsWalkwayDL")),
            8 => out.opa.push(plain("gTowerCollapseCsAlternativeWalkwayDL")),
            _ => {}
        }
    }
}
