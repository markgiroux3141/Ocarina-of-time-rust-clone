//! `Bg_Jya_Cobra` (`ovl_Bg_Jya_Cobra/z_bg_jya_cobra.c`): the cobra statue with a mirror that Link pushes
//! round: `object_jya_obj`'s `gCobraCol`, `gCobra1DL`, `gCobra2DL` (translucent), its beam `gCobra3DL`,
//! and its shadow.
//!
//! Pushed (not pulled) 15 frames it turns an eighth of the way round, the way he stands to it, and
//! carries him along. Its beam is as bright as its mirror is turned to the light (`unk_18C`), as long as
//! what it reaches (`unk_190`), and moves its `Mir_Ray`: its own child (6) for kind 0, the great
//! mirror's (`Bg_Jya_Bigmirror`, its parent) for 1 and 2. Kind 2 shines when kind 1 is turned right
//! and the rock between them is gone.
//!
//! The shadow is a 64x64 texture the code writes: the statue's outline seen from the side, every
//! frame, for 0 and 2 (`BgJyaCobra_UpdateShadowFromSide`), a blot from above for 1.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 15, 0x0F00; `Bg_Jya_Bigmirror` spawns 0xFF01 and 0xFF02 in
//! the top rooms.
//!
//! Params: `kind` bits 0 and 1; `switchFlag` bits 8 to 13 (kind 0's).
//! Flags: reads switch flag `switchFlag` (kind 0: set at init, it's turned to face 0).

use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SourceImage};
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f, step_to_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::gbi::{G_IM_FMT_I, G_IM_SIZ_8B, G_TX_CLAMP, G_TX_NOLOD, G_TX_NOMASK, G_TX_NOMIRROR, setup_dl};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::{MtxF, binang_to_rad};

use crate::bg_hidan::{dyna_base, release_player};
use crate::bg_jya_bigmirror::{BOMBIWA_DESTROYED, BgJyaBigmirror, COBRA1_SOLVED};
use crate::bg_jya_bombchuiwa::{prim_bake, prim_cmd};
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};
use crate::jya_objects::*;
use crate::mir_ray::{self, ACTOR_MIR_RAY, MirRay};
use crate::obj_oshihiki::NA_SE_EV_ROCK_SLIDE;

/// `ACTOR_BG_JYA_COBRA` (`actor_table.h`: 0x00FC).
pub const ACTOR_BG_JYA_COBRA: i16 = 0x00FC;

/// `Bg_Jya_Cobra_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_COBRA, name: "Bg_Jya_Cobra", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const KIND: Field = Field::params(
    "kind",
    0,
    2,
    Kind::Named(&[(0, "on its own, with a beam of its own"), (1, "the first of the great mirror's (Bg_Jya_Bigmirror spawns it)"), (2, "the second (Bg_Jya_Bigmirror spawns it)")]),
    "which; 3 reads past the tables",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set at init: turned to face 0, where its beam lights the sun switch").when("kind", &[0]);

/// Bg_Jya_Cobra's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[KIND, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("kind 0, at init: turned to face 0 (the sun switch sets it)")],
    todo: false,
    objects: &[ObjectNeed::new(mir_ray::OBJECT)],
    texts: &[],
};

/// `PLAYER_STATE2_4`.
const PLAYER_STATE2_4: u32 = 1 << 4;

/// `D_80897310`: whether the way it faces dims it; `D_80897314`: the way that does (its light's).
const DIMS: [bool; 4] = [true, false, true, false];
const DIM_WAYS: [i16; 4] = [-0x4000, 0, 0x4000, 0];
// D_80897308, the beams' pitch, is all zeros.

/// `D_8089731C`, `D_80897398`: the brushes.
const BRUSH_11: [[u8; 11]; 11] = [
    [0x00, 0x00, 0x20, 0x80, 0x80, 0x80, 0x80, 0x80, 0x20, 0x00, 0x00],
    [0x00, 0x20, 0x80, 0xA0, 0xA3, 0xA3, 0xA3, 0xA0, 0x80, 0x20, 0x00],
    [0x20, 0x80, 0xA0, 0xA5, 0xA6, 0xA6, 0xA6, 0xA5, 0xA0, 0x80, 0x20],
    [0x80, 0xA0, 0xA5, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA5, 0xA0, 0x80],
    [0x80, 0xA3, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA3, 0x80],
    [0x80, 0xA3, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA3, 0x80],
    [0x80, 0xA3, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA3, 0x80],
    [0x80, 0xA0, 0xA5, 0xA6, 0xA6, 0xA6, 0xA6, 0xA6, 0xA5, 0xA0, 0x80],
    [0x20, 0x80, 0xA0, 0xA5, 0xA6, 0xA6, 0xA6, 0xA5, 0xA0, 0x80, 0x20],
    [0x00, 0x20, 0x80, 0xA0, 0xA3, 0xA3, 0xA3, 0xA0, 0x80, 0x20, 0x00],
    [0x00, 0x00, 0x20, 0x80, 0x80, 0x80, 0x80, 0x80, 0x20, 0x00, 0x00],
];
const BRUSH_3: [[u8; 3]; 3] = [[0x20, 0x80, 0x20], [0x80, 0xA0, 0x80], [0x20, 0x80, 0x20]];
/// `D_808973A4`: the statue's outline; `D_808974DC`: the bar it stands on.
#[allow(clippy::excessive_precision)]
const OUTLINE: [[f32; 3]; 26] = [
    [-6.0, 100.0, 7.6],
    [-12.6, 69.200005, -10.0],
    [-9.0, 43.0, -1.0],
    [-3.0, 15.0, 8.6],
    [-8.6, 15.0, 13.5],
    [-6.6, 26.0, 11.6],
    [-12.5, 43.0, 8.0],
    [-17.2, 70.0, 0.6],
    [-8.0, 100.0, 7.6],
    [6.0, 100.0, 7.6],
    [12.6, 69.200005, -10.0],
    [9.0, 43.0, -1.0],
    [3.0, 15.0, 8.6],
    [8.6, 15.0, 13.5],
    [6.6, 26.0, 11.6],
    [12.5, 43.0, 8.0],
    [17.2, 70.0, 0.6],
    [8.0, 100.0, 7.6],
    [0.0, 70.0, -11.3],
    [0.0, 44.600002, -2.0],
    [0.0, 15.0, 10.6],
    [0.0, 15.0, 0.3],
    [0.0, 26.0, 11.6],
    [0.0, 88.4, -1.4],
    [0.0, 95.700005, 14.900001],
    [0.0, 101.4, 5.0],
];
#[allow(clippy::excessive_precision)]
const BAR: [[f32; 3]; 5] = [[12.0, 21.300001, -2.5], [30.0, 21.300001, -2.5], [-15.0, 21.300001, -2.5], [-30.0, 21.300001, -2.5], [12.0, 21.300001, -2.5]];
/// `D_80897518`: the bar's rows, from above.
const BAR_ROWS: [u8; 4] = [0x80, 0xA0, 0xA0, 0x80];
/// `D_80897548`: the shadow's sizes.
const SHADOW_SCALES: [[f32; 3]; 4] = [[0.1, 0.1, 0.1], [0.072, 0.072, 0.072], [0.1, 0.1, 0.132], [0.0; 3]];

/// `COBRA_SHADOW_TEX_WIDTH`, `_HEIGHT`.
pub const SHADOW_SIZE: usize = 0x40;
pub type ShadowTex = [u8; SHADOW_SIZE * SHADOW_SIZE];

const BAKE_BEAM: &str = "Bg_Jya_Cobra/beam";
const BAKE_SHADOW: &str = "Bg_Jya_Cobra/shadow";
/// The shadow's texture's segment (the draw's `gDPLoadTextureBlock` of its own buffer).
const SEG_TEX: u8 = 0x08;
const SEG_SETUP: u8 = 0x0D;

/// The beam, its prim alpha the draw's; the shadow: `Gfx_SetupDL_44Xlu`, prim (0, 0, 0, 120), the
/// texture, `sShadowDL`.
pub fn bakes() -> Vec<MeshBake> {
    let mut d = setup_dl::setup_dl_44();
    if d.0.last().is_some_and(|c| c.0 >> 24 == 0xDF) {
        d.0.pop();
    }
    d.prim_color([0, 0, 0, 120]);
    let size = SHADOW_SIZE as u32;
    let (cms, cmt) = (G_TX_NOMIRROR | G_TX_CLAMP, G_TX_NOMIRROR | G_TX_CLAMP);
    d.load_texture_block((SEG_TEX as u32) << 24, G_IM_FMT_I, G_IM_SIZ_8B, size, size, 0, cms, cmt, G_TX_NOMASK, G_TX_NOMASK, G_TX_NOLOD, G_TX_NOLOD);
    d.end();
    vec![
        prim_bake(BAKE_BEAM, OBJECT, "gCobra3DL"),
        MeshBake {
            name: BAKE_SHADOW.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_TEX, BakeSegment::Bytes(vec![0; SHADOW_SIZE * SHADOW_SIZE])), (SEG_SETUP, BakeSegment::Commands(d.0))],
            prelude: vec![SEG_SETUP],
            body: BakeBody::DLists(vec![("ovl_Bg_Jya_Cobra".into(), "sShadowDL".into())]),
        },
    ]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80896950`.
    Wait,
    /// `func_80896ABC`.
    Turn,
}

pub struct BgJyaCobra {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// The frames it's been pushed.
    pub unk_168: i16,
    /// The way it's turning (1 or -1).
    pub unk_16a: i16,
    /// The eighths it's been turned.
    pub unk_16c: i16,
    /// Its turn's speed, and how far this turn's gone.
    pub unk_16e: i16,
    pub unk_170: i16,
    /// Link hasn't let go this turn.
    pub unk_172: bool,
    /// Where Link stood to it as the turn began.
    pub unk_174: Vec3,
    /// The beam's start, brightness and length.
    pub unk_180: Vec3,
    pub unk_18c: f32,
    pub unk_190: f32,
    pub shadow_tex: Box<ShadowTex>,
    shadow_image: Option<DrawImage>,
}

/// `BgJyaCobra_UpdateShadowFromSide`.
pub fn shadow_from_side(kind: i16, shape_rot_y: i16) -> Box<ShadowTex> {
    let mut tex = Box::new([0u8; SHADOW_SIZE * SHADOW_SIZE]);
    let mut m = MtxF::set_translate(0.0, 0.0, 0.0);
    m.rotate_x(std::f32::consts::PI / 4.0);
    let rot_y = if kind == 0 { shape_rot_y.wrapping_add(0x4000) } else { shape_rot_y.wrapping_sub(0x4000) };
    m.rotate_y(binang_to_rad(rot_y));
    m.scale(0.9, 0.9, 0.9);
    let mut stroke = |points: &[[f32; 3]], steps: i32, brush: &dyn Fn(usize, usize) -> u8, size: i32| {
        for w in points.windows(2) {
            let (a, b) = (Vec3::from(w[0]), Vec3::from(w[1]));
            let step = (b - a) * (1.0 / steps as f32);
            for j in 0..steps {
                let p = m.mult_vec3f(a + step * j as f32);
                let x = ((p.x + 50.0) * 0.64 + 0.5) as i32;
                let z = ((88.0 - p.z) * 0.64 + 0.5) as i32;
                for k in 0..size {
                    for l in 0..size {
                        let (tz, tx) = (z - size / 2 + k, x - size / 2 + l);
                        if (0..0x40).contains(&tz) && (0..0x40).contains(&tx) {
                            tex[(tz * 0x40 + tx) as usize] |= brush(k as usize, l as usize);
                        }
                    }
                }
            }
        }
    };
    stroke(&OUTLINE, 2, &|k, l| BRUSH_11[k][l], 11);
    stroke(&BAR, 5, &|k, l| BRUSH_3[k][l], 3);
    // A clear border: the texture's clamped.
    for i in 0..0x40 {
        tex[i] = 0;
        tex[0x3F * 0x40 + i] = 0;
        tex[i * 0x40] = 0;
        tex[i * 0x40 + 0x3F] = 0;
    }
    tex
}

/// `BgJyaCobra_UpdateShadowFromTop`.
pub fn shadow_from_top() -> Box<ShadowTex> {
    let mut tex = Box::new([0u8; SHADOW_SIZE * SHADOW_SIZE]);
    let sq = |i: usize| (i as f32 - 31.5) * (i as f32 - 31.5);
    for i in 0..0x40 {
        for j in 0..0x40 {
            let d = (sq(j) * 0.5) + sq(i);
            if d < 300.0 {
                tex[i * 0x40 + j] |= (640 - (d * 2.0) as i32).min(166) as u8;
            }
        }
    }
    for (row, &shade) in BAR_ROWS.iter().enumerate() {
        let i = 0x780 + row * 0x40;
        for t in &mut tex[i + 4..i + 0x3C] {
            *t = (*t).max(shade);
        }
        tex[i + 0x3C] = 0x20;
        tex[i + 0x3] = 0x20;
    }
    tex
}

/// An I8 texture as a draw's image.
fn i8_image(tex: &ShadowTex) -> DrawImage {
    DrawImage { width: SHADOW_SIZE as u32, height: SHADOW_SIZE as u32, rgba: tex.iter().flat_map(|&i| [i; 4]).collect::<Vec<u8>>().into() }
}

impl BgJyaCobra {
    fn kind(&self) -> i16 {
        KIND.get(self.actor.params)
    }

    /// `BgJyaCobra_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, OBJECT, "gCobraCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 800.0;
        actor.culling_volume_downward = 1000.0;
        let kind = KIND.get(actor.params);
        if kind == 0 {
            if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
                actor.world_rot.y = 0;
                actor.home_rot.y = 0;
                actor.shape_rot.y = 0;
            }
            // BgJyaCobra_SpawnRay.
            let at = actor.world_pos + Vec3::Y * 57.0;
            if let Err(e) = play.actor_spawn_as_child(&mut actor, ACTOR_MIR_RAY, at, [0, 0, 0], 6) {
                log::warn!("Bg_Jya_Cobra: Mir Ray failed to occur: {e:?}");
            }
        }
        if kind == 1 || kind == 2 {
            actor.room = -1;
        }
        let shadow_tex = if kind == 1 { shadow_from_top() } else { Box::new([0; SHADOW_SIZE * SHADOW_SIZE]) };
        let shadow_image = Some(i8_image(&shadow_tex));
        let mut this = BgJyaCobra {
            actor,
            bg,
            action: Action::Wait,
            unk_168: 0,
            unk_16a: 0,
            unk_16c: 0,
            unk_16e: 0,
            unk_170: 0,
            unk_172: false,
            unk_174: Vec3::ZERO,
            unk_180: Vec3::ZERO,
            unk_18c: 0.0,
            unk_190: 0.0,
            shadow_tex,
            shadow_image,
        };
        this.func_80896918();
        Box::new(this)
    }

    /// The great mirror's `puzzleFlags`, when it's its parent.
    fn puzzle_flags(&self, play: &PlayState) -> Option<u8> {
        self.actor.parent.and_then(|h| play.actors.get(h)).and_then(|a| a.as_any().downcast_ref::<BgJyaBigmirror>()).map(|m| m.puzzle_flags)
    }

    /// `func_80895A70`: its beam's `Mir_Ray` follows it.
    fn func_80895a70(&mut self, play: &mut PlayState) {
        let kind = self.kind();
        let ray = if kind == 0 {
            let Some(child) = self.actor.child else { return };
            if play.actors.actor(child).is_none_or(|a| a.killed) {
                self.actor.child = None;
                return;
            }
            Some(child)
        } else {
            self.actor.parent.and_then(|h| play.actors.get(h)).and_then(|a| a.as_any().downcast_ref::<BgJyaBigmirror>()).and_then(|m| m.light_beams.get(kind as usize).copied().flatten())
        };
        let Some(ray) = ray.and_then(|h| play.actors.get_mut(h)).and_then(|a| a.as_any_mut().downcast_mut::<MirRay>()) else { return };
        ray.un_lit = self.unk_18c <= 0.0;
        if !ray.un_lit {
            ray.source_pt = self.unk_180;
            let mut m = MtxF::set_translate(0.0, 0.0, 0.0);
            m.rotate_y(binang_to_rad(self.actor.shape_rot.y));
            ray.pool_pt = ray.source_pt + m.mult_vec3f(Vec3::new(0.0, 0.0, self.unk_190 * 2800.0));
        }
    }

    /// `func_80895BEC`: Link goes round with it.
    fn func_80895bec(&self, play: &mut PlayState) {
        // func_808958F0.
        let (s, c, v) = (sin_s(self.unk_170), cos_s(self.unk_170), self.unk_174);
        let at = Vec3::new((v.z * s) + (v.x * c), v.y, (v.z * c) - (v.x * s));
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.world_pos = self.actor.world_pos + at;
        }
    }

    /// `func_80895C74`: the beam's brightness and length.
    fn func_80895c74(&mut self, play: &PlayState) {
        let kind = self.kind();
        let flags = self.puzzle_flags(play);
        let rot = self.actor.shape_rot.y;
        if kind == 2 && flags.is_some_and(|f| f & BOMBIWA_DESTROYED == 0 || f & COBRA1_SOLVED == 0) {
            step_to_f(&mut self.unk_18c, 0.0, 0.05);
        } else {
            self.unk_18c = 1.0;
            if DIMS[kind as usize] {
                let off = rot.wrapping_sub(DIM_WAYS[kind as usize]).wrapping_abs();
                if off < 0x2000 && off != i16::MIN {
                    self.unk_18c = (self.unk_18c + (off - 0x2000) as f32 * (3.0 / 16384.0)).max(0.0);
                }
            }
        }
        self.unk_180 = self.actor.world_pos + Vec3::Y * 57.0;
        let faces = |way: i16| {
            let off = rot.wrapping_sub(way);
            off < 0x500 && off > -0x500
        };
        let far = match kind {
            0 => {
                self.unk_190 = 0.1;
                return;
            }
            1 => faces(i16::MIN) || (faces(0x4000) && flags.is_some_and(|f| f & BOMBIWA_DESTROYED != 0)),
            2 => faces(i16::MIN) || faces(-0x4000),
            _ => return,
        };
        step_to_f(&mut self.unk_190, if far { 0.34 } else { 0.1 }, 0.04);
    }

    /// The way its eighths make: `(unk_16C * 0x2000) + home.rot.y`.
    fn turned(&self) -> i16 {
        self.unk_16c.wrapping_mul(0x2000).wrapping_add(self.actor.home_rot.y)
    }

    /// `func_80896918`.
    fn func_80896918(&mut self) {
        self.action = Action::Wait;
        self.unk_168 = 0;
        self.actor.world_rot.y = self.turned();
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `func_80896950`.
    fn wait(&mut self, play: &mut PlayState) {
        let push = play.col.dyna.unk_150(self.bg);
        if push > 0.001 {
            self.unk_168 += 1;
            if self.unk_168 >= 15 {
                self.func_808969f8(play);
            }
        } else {
            self.unk_168 = 0;
        }
        if push.abs() > 0.001 {
            play.col.dyna.set_unk_150(self.bg, 0.0);
            release_player(play);
        }
    }

    /// `func_808969F8`: a turn begins.
    fn func_808969f8(&mut self, play: &mut PlayState) {
        self.action = Action::Turn;
        let side = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        let away = (self.actor.shape_rot.y.wrapping_sub(play.col.dyna.unk_158(self.bg)) as i32).abs() > 0x4000;
        self.unk_16a = if (side > 0) == away { 1 } else { -1 };
        self.unk_174 = player_pos(play) - self.actor.world_pos;
        self.unk_170 = 0;
        self.unk_16e = 0;
        self.unk_172 = true;
    }

    /// `func_80896ABC`: an eighth round, quick to start and slow to end.
    fn turn(&mut self, play: &mut PlayState) {
        let left = self.turned().wrapping_sub(self.actor.world_rot.y);
        if (left as i32).abs() < 7424 {
            step_to_s(&mut self.unk_16e, 106, 4);
        } else {
            step_to_s(&mut self.unk_16e, 21, 10);
        }
        if scaled_step_to_s(&mut self.unk_170, self.unk_16a * 0x2000, self.unk_16e) {
            self.unk_16c = (self.unk_16c + self.unk_16a) & 7;
            release_player(play);
            play.col.dyna.set_unk_150(self.bg, 0.0);
            self.func_80896918();
        } else {
            self.actor.world_rot.y = self.turned().wrapping_add(self.unk_170);
            self.actor.shape_rot.y = self.actor.world_rot.y;
        }
        let holding = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.state_flags2() & PLAYER_STATE2_4 != 0);
        if holding {
            if self.unk_172 {
                self.func_80895bec(play);
            }
        } else if play.col.dyna.unk_150(self.bg).abs() < 0.001 {
            self.unk_172 = false;
        }
        play.col.dyna.set_unk_150(self.bg, 0.0);
        self.actor.play_sfx_flagged(NA_SE_EV_ROCK_SLIDE - SFX_FLAG);
    }

    /// `BgJyaCobra_DrawShadow`: on the floor to the light's far side.
    fn draw_shadow(&self, rs: &RenderState, out: &mut DrawOut) {
        let kind = self.kind() as usize;
        let (dx, rot) = match kind {
            0 => (-50.0, [0, -0x4000, 0]),
            2 => (70.0, [0, 0x4000, 0]),
            _ => (0.0, rs.rot),
        };
        let mut m = MtxF::set_translate_rotate_yxz(rs.pos.x + dx, rs.pos.y, rs.pos.z, rot);
        let s = SHADOW_SCALES[kind];
        m.scale(s[0], s[1], s[2]);
        m.translate(0.0, 0.0, 40.0);
        let texture_images = self.shadow_image.iter().map(|image| SourceImage { source: (SEG_TEX as u32) << 24, image: image.clone() }).collect();
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_SHADOW)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { texture_images, ..Default::default() } });
    }
}

impl ActorImpl for BgJyaCobra {
    actor_base!();
    dyna_base!();

    /// `BgJyaCobra_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Turn => self.turn(play),
        }
        self.func_80895c74(play);
        self.func_80895a70(play);
        let kind = self.kind();
        if kind == 0 || kind == 2 {
            let tex = shadow_from_side(kind, self.actor.shape_rot.y);
            if tex != self.shadow_tex {
                self.shadow_image = Some(i8_image(&tex));
                self.shadow_tex = tex;
            }
        }
    }

    /// `BgJyaCobra_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_xlu(out, "gCobra2DL", rs);
        draw_opa(out, "gCobra1DL", rs);
        if self.unk_18c > 0.0 {
            // func_80896D78.
            let mut m = MtxF::set_translate_rotate_yxz(self.unk_180.x, self.unk_180.y, self.unk_180.z, rs.rot);
            m.scale(0.1, 0.1, self.unk_190);
            out.xlu.push(prim_cmd(BAKE_BEAM, m.to_mat4(), [255, 255, 255, (self.unk_18c * 140.0) as i32 as u8]));
        }
        if self.kind() != 2 || self.puzzle_flags(play).is_some_and(|f| f & BOMBIWA_DESTROYED != 0 && f & COBRA1_SOLVED != 0) {
            self.draw_shadow(rs, out);
        }
    }
}
