//! `Efc_Erupc` (`ovl_Efc_Erupc/z_efc_erupc.c`): Death Mountain's eruption, in the cutscenes that
//! show it. Everything it does is by the script's cues:
//!
//! - cue 1 at 2: the column of fire out of the mountain (`object_efc_erupc_DL_002570` at 0.8),
//!   its texture running with `unk_150`, `NA_SE_IT_EARTHQUAKE` on its 30th frame, and the sparks'
//!   lift (`unk_154`) up by 10 a frame to 200 for its first 65, then down to -100;
//! - cue 2 at 2 or 3: the ring of smoke and flame about it (`object_efc_erupc_DL_001720` at 3.4),
//!   its texture running with `unk_14C` and `unk_14E`; 2's first frame plays
//!   `SEQ_CS_EFFECTS_LAVA_ERUPT` and sets `EVENTCHKINF_2F`.
//!
//! All the while, cues or none, five sparks a frame (`EfcErupc_SpawnEffect`, a hundred at most:
//! `object_efc_erupc_DL_0027D8`, a billboard of 0.08, one of four colours in turn, gone in 13
//! frames) from 300 above it.
//!
//! The whole overlay is ported.
//!
//! Params: `unused` (all sixteen bits: read by nothing).
//! Flags: sets EVENTCHKINF_2F (Death Mountain's fire: the ring about the summit fiery until then).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind};
use oot_game::event_chk_inf;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, Rand, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;
use crate::bg_spot16_doughnut::EVENTCHKINF_2F;
use crate::en_xc::EnXc;

/// `ACTOR_EFC_ERUPC` (`actor_table.h`: 0x0176).
pub const ACTOR_EFC_ERUPC: i16 = 0x0176;
/// `OBJECT_EFC_ERUPC` (`object_table.h`: 0x014D).
pub const OBJECT: &str = "object_efc_erupc";
/// `EFC_ERUPC_EFFECT_COUNT`.
pub const EFC_ERUPC_EFFECT_COUNT: usize = 100;
/// `NA_SE_IT_EARTHQUAKE` (`itembank_table.h`: 0x1845).
pub const NA_SE_IT_EARTHQUAKE: u16 = 0x1845;
/// `SEQ_CS_EFFECTS_LAVA_ERUPT` (`sequence.h`: 6).
pub const SEQ_CS_EFFECTS_LAVA_ERUPT: u8 = 6;

const BAKE_COLUMN: &str = "Efc_Erupc/column";
const BAKE_RING: &str = "Efc_Erupc/ring";
const BAKE_SPARK: &str = "Efc_Erupc/spark";
/// The bakes' own colours' segments.
const SEG_COLOR: u8 = 0x0C;
const SEG_PRIM: u8 = 0x0B;

/// `Efc_Erupc_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EFC_ERUPC,
    name: "Efc_Erupc",
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNUSED: Field = Field::params("unused", 0, 16, Kind::Unused, "read by nothing");

/// Efc_Erupc's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[FlagUse::new(event_chk_inf!(EVENTCHKINF_2F)).sets().note("cue 2 at 2")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The draw's segments 8 (the ring's), and 9 and 0xA (the column's two halves: the same).
fn ring_scroll(unk_14c: i16, unk_14e: i16) -> Vec<(u32, u32)> {
    let (c, e) = (unk_14c as i32, unk_14e as i32);
    gfx_two_tex_scroll(0, c as u32, (e * -4) as u32, 32, 64, 1, (c * 4) as u32, (e * -20) as u32, 64, 64)
}
fn column_scroll(unk_150: i16) -> Vec<(u32, u32)> {
    let n = unk_150 as i32;
    gfx_two_tex_scroll(0, 0, (n * -4) as u32, 16, 128, 1, 0, (n * 12) as u32, 32, 32)
}

pub fn bakes() -> Vec<MeshBake> {
    let bake = |name: &str, dls: &[&str], segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments,
        prelude,
        body: BakeBody::DLists(dls.iter().map(|d| (OBJECT.to_string(), d.to_string())).collect()),
    };
    let end = (0xDF00_0000u32, 0u32);
    vec![
        bake(BAKE_COLUMN, &["object_efc_erupc_DL_002570"], vec![(0x09, BakeSegment::Dynamic(column_scroll(0))), (0x0A, BakeSegment::Dynamic(column_scroll(0)))], vec![]),
        // gDPSetPrimColor(0x80, 0x80, 255, 255, 200, 255), gDPSetEnvColor(100, 0, 0, 255).
        bake(
            BAKE_RING,
            &["object_efc_erupc_DL_001720"],
            vec![(0x08, BakeSegment::Dynamic(ring_scroll(0, 0))), (SEG_COLOR, BakeSegment::Commands(vec![(0xFA00_8080, 0xFFFF_C8FF), (0xFB00_0000, 0x6400_00FF), end]))],
            vec![SEG_COLOR],
        ),
        // gDPSetPrimColor(0, 0, the spark's, its alpha), gDPSetEnvColor(150, 0, 0, 0).
        bake(
            BAKE_SPARK,
            &["object_efc_erupc_DL_002760", "object_efc_erupc_DL_0027D8"],
            vec![(SEG_PRIM, BakeSegment::DynamicColor { env: false, prim: true }), (SEG_COLOR, BakeSegment::Commands(vec![(0xFB00_0000, 0x9600_0000), end]))],
            vec![SEG_PRIM, SEG_COLOR],
        ),
    ]
}

/// `EfcErupcEffect`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EfcErupcEffect {
    pub pos: Vec3,
    pub vel: Vec3,
    pub accel: Vec3,
    pub is_active: bool,
    pub anim_timer: u8,
    pub color: [u8; 3],
    pub alpha: i16,
    pub scale: f32,
}

/// `effectColors`.
pub const EFFECT_COLORS: [[u8; 3]; 4] = [[255, 128, 0], [255, 0, 0], [0, 0, 0], [100, 0, 0]];

pub struct EfcErupc {
    pub actor: Actor,
    /// `unk_14C`, `unk_14E`: frames of cue 2, and of it at 2.
    pub unk_14c: i16,
    pub unk_14e: i16,
    /// `unk_150`: frames of cue 1 at 2.
    pub unk_150: i16,
    /// `unk_152`: sparks a frame.
    pub unk_152: i16,
    /// `unk_154`: their lift.
    pub unk_154: i16,
    pub effects: [EfcErupcEffect; EFC_ERUPC_EFFECT_COUNT],
}

impl EfcErupc {
    /// `EfcErupc_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::ONE;
        Box::new(EfcErupc { actor, unk_14c: 0, unk_14e: 0, unk_150: 0, unk_152: 5, unk_154: -100, effects: [EfcErupcEffect::default(); EFC_ERUPC_EFFECT_COUNT] })
    }

    /// `EfcErupc_UpdateAction`.
    fn update_action(&mut self, play: &mut PlayState) {
        if let Some(cue) = EnXc::get_cue(play, 1) {
            if cue.action == 2 {
                if self.unk_150 == 30 {
                    play.audio.play_sfx_centered2(NA_SE_IT_EARTHQUAKE);
                }
                if self.unk_150 <= 64 {
                    if self.unk_154 < 200 {
                        self.unk_154 += 10;
                    }
                } else if self.unk_154 > -100 {
                    self.unk_154 -= 10;
                }
                self.unk_150 = self.unk_150.wrapping_add(1);
            } else if self.unk_154 > -100 {
                self.unk_154 -= 10;
            }
        }
        if let Some(cue) = EnXc::get_cue(play, 2) {
            match cue.action {
                2 => {
                    if self.unk_14e == 0 {
                        play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_LAVA_ERUPT);
                        play.save.set_event_chk_inf(EVENTCHKINF_2F);
                    }
                    self.unk_14e = self.unk_14e.wrapping_add(1);
                }
                3 => self.unk_14e = 30,
                _ => {}
            }
            self.unk_14c = self.unk_14c.wrapping_add(1);
        }
        let home = self.actor.world_pos;
        for _ in 0..self.unk_152 {
            let r = &mut play.rand;
            let x = r.centered_float(100.0) + home.x;
            let z = r.centered_float(100.0) + home.z;
            let vel = Vec3::new(r.centered_float(100.0), r.zero_float(100.0), r.centered_float(100.0));
            let accel = Vec3::new(0.0, self.unk_154 as f32 * 0.1, 0.0);
            Self::spawn_effect(&mut self.effects, r, Vec3::new(x, home.y + 300.0, z), vel, accel, 80.0);
        }
    }

    /// `EfcErupc_SpawnEffect`: in the first free place, if there's one.
    fn spawn_effect(effects: &mut [EfcErupcEffect], rand: &mut Rand, pos: Vec3, vel: Vec3, accel: Vec3, scale_factor: f32) {
        if let Some(e) = effects.iter_mut().find(|e| !e.is_active) {
            // Its colour isn't set: its place's last one, till its first update.
            *e = EfcErupcEffect { pos, vel, accel, is_active: true, anim_timer: rand.zero_float(10.0) as i16 as u8, color: e.color, alpha: 255, scale: scale_factor / 1000.0 };
        }
    }

    /// `EfcErupc_UpdateEffects`.
    fn update_effects(&mut self) {
        for e in self.effects.iter_mut().filter(|e| e.is_active) {
            e.pos += e.vel;
            e.vel += e.accel;
            e.anim_timer = e.anim_timer.wrapping_add(1);
            e.color = EFFECT_COLORS[(e.anim_timer % 4) as usize];
            e.alpha -= 20;
            if e.alpha <= 0 {
                e.alpha = 0;
                e.is_active = false;
            }
        }
    }
}

impl ActorImpl for EfcErupc {
    actor_base!();

    /// `EfcErupc_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.update_action(play);
        self.update_effects();
    }

    /// `EfcErupc_Draw`, `EfcErupc_DrawEffects`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let mut push = |bake: &str, transform: Mat4, sv: SegmentValues| {
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        };
        let m = actor_draw_matrix(rs);
        if EnXc::get_cue(play, 1).is_some_and(|c| c.action == 2) {
            let mut sv = SegmentValues::default();
            for seg in [0x09, 0x0A] {
                sv.read(seg, &column_scroll(self.unk_150));
            }
            push(BAKE_COLUMN, m * Mat4::from_scale(Vec3::splat(0.8)), sv);
        }
        if EnXc::get_cue(play, 2).is_some_and(|c| matches!(c.action, 2 | 3)) {
            let mut sv = SegmentValues::default();
            sv.read(0x08, &ring_scroll(self.unk_14c, self.unk_14e));
            push(BAKE_RING, m * Mat4::from_scale(Vec3::splat(3.4)), sv);
        }
        for e in self.effects.iter().filter(|e| e.is_active) {
            let [r, g, b] = e.color;
            let mut sv = SegmentValues::default();
            sv.prim[SEG_PRIM as usize] = Some([r, g, b, e.alpha as u8]);
            push(BAKE_SPARK, Mat4::from_translation(e.pos) * view.billboard * Mat4::from_scale(Vec3::new(e.scale, e.scale, 1.0)), sv);
        }
    }
}
