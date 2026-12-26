//! `Demo_Kekkai` (`ovl_Demo_Kekkai/z_demo_kekkai.c`): the barriers of Ganon's Castle
//! (`object_demo_kekkai`), gone for good once their event flag is set.
//!
//! - **0, the tower's** (`DemoKekkai_TowerBarrier`): a wall of light round the way up that throws Link
//!   back (two cylinders, the wide one 610 across). In the cutscene after the sixth trial (channel 0's
//!   cue 2) it spins faster and faster (`SEQ_CS_EFFECTS_DISPEL_BARRIER`), widens and goes 100 frames
//!   later, setting `EVENTCHKINF_C3`. Already gone, it leaves the room's light at setting 1.
//! - **1 to 6, the trials'** (`DemoKekkai_TrialBarrierIdle`): an orb in a column of light that throws
//!   Link back; a light arrow (0x2000) into the orb starts the sage's cutscene (`sSageCutscenes`), and
//!   it swells to twice its size over 40 frames, bursts on the 50th (85 sparkles) and is gone
//!   (`DemoKekkai_TrialBarrierDispel`; `SEQ_CS_EFFECTS_TRIAL_WARP` on the script's frame 280). The flag
//!   is the next cutscene's (`sEntranceCutsceneTable`: each trial's exit into the main room).
//!
//! The whole overlay is ported. The draw writes the column's vertices' alphas each frame
//! (`gTrialBarrierEnergyVtx`, by `alphaIndex`): rebuilt here from the vertices' source addresses, as
//! the songs' wipes are (ADR 0053).
//!
//! The original's, Inside Ganon's Castle: 0 in room 1; water in 4, forest in 7, light in 11, shadow in
//! 13, fire in 15, spirit in 19.
//!
//! Params: `params` whole (0 to 6; any other is gone at init).
//! Flags: `EVENTCHKINF_C3` (0: read, set), `_BC`, `_BF`, `_BE`, `_BD`, `_AD`, `_BB` (1 to 6: read).

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_TOWER_BARRIER, NA_SE_EV_TOWER_ENERGY, NA_SE_IT_DM_RING_EXPLOSION, NA_SE_SY_CORRECT_CHIME, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::cutscene::CS_STATE_IDLE;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_gnd_darkmeiro::OBJECT;
use crate::bg_mori::actor_base;
use crate::oceff_wipe::FrustumVertices;

/// `ACTOR_DEMO_KEKKAI` (`actor_table.h`: 0x01A7).
pub const ACTOR_DEMO_KEKKAI: i16 = 0x01A7;

/// `Demo_Kekkai_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_DEMO_KEKKAI,
    name: "Demo_Kekkai",
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `KEKKAI_*` (`z_demo_kekkai.h`).
pub const KEKKAI_TOWER: i16 = 0;
pub const KEKKAI_WATER: i16 = 1;
pub const KEKKAI_LIGHT: i16 = 2;
pub const KEKKAI_FIRE: i16 = 3;
pub const KEKKAI_SHADOW: i16 = 4;
pub const KEKKAI_SPIRIT: i16 = 5;
pub const KEKKAI_FOREST: i16 = 6;

pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[(0, "KEKKAI_TOWER"), (1, "KEKKAI_WATER"), (2, "KEKKAI_LIGHT"), (3, "KEKKAI_FIRE"), (4, "KEKKAI_SHADOW"), (5, "KEKKAI_SPIRIT"), (6, "KEKKAI_FOREST")]),
    "whose barrier: the tower's or a trial's",
);

/// `eventFlags`: `EVENTCHKINF_C3`, `_BC`, `_BF`, `_BE`, `_BD`, `_AD`, `_BB`.
pub const EVENT_FLAGS: [u16; 7] = [0xC3, 0xBC, 0xBF, 0xBE, 0xBD, 0xAD, 0xBB];

/// Demo_Kekkai's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_C3", 0xC3)).reads().sets().indirect("eventFlags[params]").note("0: the tower's barrier gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_BC", 0xBC)).reads().indirect("eventFlags[params]").note("1: the water trial's gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_BF", 0xBF)).reads().indirect("eventFlags[params]").note("2: the light trial's gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_BE", 0xBE)).reads().indirect("eventFlags[params]").note("3: the fire trial's gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_BD", 0xBD)).reads().indirect("eventFlags[params]").note("4: the shadow trial's gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_AD", 0xAD)).reads().indirect("eventFlags[params]").note("5: the spirit trial's gone"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_BB", 0xBB)).reads().indirect("eventFlags[params]").note("6: the forest trial's gone"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `SEQ_CS_EFFECTS_*` (`sequence.h`).
const SEQ_CS_EFFECTS_TRIAL_WARP: u8 = 0xA;
const SEQ_CS_EFFECTS_DISPEL_BARRIER: u8 = 0xC;

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_7, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_2000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 680, height: 220, y_shift: 120, pos: [0, 0, 0] },
};

/// `sEnergyColors`: each trial's prim and env.
const ENERGY_COLORS: [[[u8; 3]; 2]; 6] = [
    [[170, 255, 255], [0, 50, 255]],
    [[255, 255, 170], [200, 255, 0]],
    [[255, 255, 170], [200, 0, 0]],
    [[255, 170, 255], [100, 0, 200]],
    [[255, 255, 170], [255, 120, 0]],
    [[255, 255, 170], [0, 200, 0]],
];

/// `sSageCutscenes`.
const SAGE_CUTSCENES: [&str; 7] = ["", "gWaterTrialSageCs", "gLightTrialSageCs", "gFireTrialSageCs", "gShadowTrialSageCs", "gSpiritTrialSageCs", "gForestTrialSageCs"];

/// `alphaIndex`: each vertex of the column's alpha (0, 126, 202).
const ALPHA_INDEX: [u8; 102] = [
    1, 1, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2, 1, 0, 0, 1, 2, 2, //
    1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 0, 0, 0, 1, 1, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, //
    1, 1, 0, 0, 0, 1, 1, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0, 1, 0, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 0, 0,
];

const BAKE_TOWER: &str = "Demo_Kekkai/tower";
const BAKE_ORB: &str = "Demo_Kekkai/orb";
const BAKE_FLOOR: &str = "Demo_Kekkai/floor";
const BAKE_ENERGY: &str = "Demo_Kekkai/energy";
/// The draw's segments: its scrolls (8 the column's and the tower's, 9 the orb's, 0xA the floor's) and
/// its colours.
const SEG_ENERGY: u8 = 0x08;
const SEG_ORB: u8 = 0x09;
const SEG_FLOOR: u8 = 0x0A;
const SEG_COLOR: u8 = 0x0E;

/// `Gfx_TwoTexScroll(.., x, y, 32, h1, 1, x, y, 32, h2)`.
fn both(x: i32, y: i32, h1: i32, h2: i32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, x as u32, y as u32, 0x20, h1, 1, x as u32, y as u32, 0x20, h2)
}
/// `frames`: `gameplayFrames & 0xFFFF`.
fn orb_scroll(frames: i32) -> Vec<(u32, u32)> {
    both(frames * 5, frames * -10, 0x20, 0x20)
}
fn floor_scroll(frames: i32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, frames as u32, frames as u32, 0x20, 0x20)
}
fn energy_scroll(frames: i32) -> Vec<(u32, u32)> {
    both(frames * 5, frames * -10, 0x20, 0x40)
}
fn tower_scroll(scroll: i32) -> Vec<(u32, u32)> {
    both(scroll * 2, scroll * -4, 0x40, 0x40)
}

pub fn bakes() -> Vec<MeshBake> {
    let bake = |name: &str, dl: &str, color: Option<BakeSegment>, seg: u8, scroll: Vec<(u32, u32)>| {
        let mut segments = vec![(seg, BakeSegment::Dynamic(scroll))];
        let prelude = if color.is_some() { vec![SEG_COLOR] } else { Vec::new() };
        segments.extend(color.map(|c| (SEG_COLOR, c)));
        MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude, body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]) }
    };
    vec![
        // (Its gDPSetPrimColor(.., 255, 170, 255, 255) is lost: the list sets its own.)
        bake(BAKE_TOWER, "gTowerBarrierDL", None, SEG_ENERGY, tower_scroll(0)),
        bake(BAKE_ORB, "gTrialBarrierOrbDL", None, SEG_ORB, orb_scroll(0)),
        // gDPSetPrimColor(.., 0x80, 50, 0, 100, 255).
        bake(BAKE_FLOOR, "gTrialBarrierFloorDL", Some(BakeSegment::Commands(vec![(0xFA00_0080, 0x3200_64FF), (0xDF00_0000, 0)])), SEG_FLOOR, floor_scroll(0)),
        bake(BAKE_ENERGY, "gTrialBarrierEnergyDL", Some(BakeSegment::dynamic_color_lod(0x80, true)), SEG_ENERGY, energy_scroll(0)),
    ]
}

/// `updateFunc`, `actor.update`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    /// `DemoKekkai_Update` with `DemoKekkai_TowerBarrier`.
    TowerBarrier,
    TrialBarrierIdle,
    TrialBarrierDispel,
}

pub struct DemoKekkai {
    pub actor: Actor,
    pub update: Update,
    pub collider1: ColliderCylinder,
    pub collider2: ColliderCylinder,
    pub energy_alpha: f32,
    pub orb_scale: f32,
    pub barrier_scroll: f32,
    pub barrier_scroll_rate: f32,
    pub timer: i16,
    /// `sfxFlag & 1`: the barrier's end has begun.
    pub dispelled: bool,
    vertices: Option<Arc<FrustumVertices>>,
}

impl DemoKekkai {
    /// `DemoKekkai_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        let params = TYPE.get(actor.params);
        let mut c1 = ColliderCylinder::new(&CYLINDER_INIT);
        let mut c2 = ColliderCylinder::new(&CYLINDER_INIT);
        c1.update(&actor);
        c2.update(&actor);
        let tower = params == KEKKAI_TOWER;
        if tower {
            (c2.dim.radius, c2.dim.height, c2.dim.y_shift) = ((0.1f32 * 6100.0) as i16, (0.1f32 * 5000.0) as i16, 300);
        } else {
            (c1.dim.radius, c1.dim.height, c1.dim.y_shift) = ((0.1f32 * 120.0) as i16, (0.1f32 * 2000.0) as i16, 0);
            (c2.dim.radius, c2.dim.height, c2.dim.y_shift) = ((0.1f32 * 320.0) as i16, (0.1f32 * 510.0) as i16, 95);
        }
        // DemoKekkai_CheckEventFlag.
        if EVENT_FLAGS.get(params as usize).is_none_or(|&f| play.save.get_event_chk_inf(f)) { // schema: eventFlags[params]
            if tower {
                play.env_ctx.light_setting_override = 1;
            }
            actor.kill();
        }
        Box::new(DemoKekkai {
            actor,
            update: if tower { Update::TowerBarrier } else { Update::TrialBarrierIdle },
            collider1: c1,
            collider2: c2,
            energy_alpha: 1.0,
            orb_scale: 1.0,
            barrier_scroll: 0.0,
            barrier_scroll_rate: 1.0,
            timer: 0,
            dispelled: false,
            vertices: if tower { None } else { FrustumVertices::load(play, BAKE_ENERGY) },
        })
    }

    /// `DemoKekkai_SpawnParticles`.
    fn spawn_particles(&self, play: &mut PlayState) {
        for _ in 0..85 {
            let roll = play.rand.zero_float(65535.0) as i32 as i16;
            let yaw = play.rand.zero_float(65535.0) as i32 as i16;
            let x = sin_s(yaw) * cos_s(roll) * play.rand.zero_float(8.0);
            let z = cos_s(yaw) * cos_s(roll) * play.rand.zero_float(8.0);
            let y = sin_s(roll) * play.rand.zero_float(3.0);
            let vel = Vec3::new(x, y, z);
            let pos = self.actor.world_pos + Vec3::new(x * 7.0, y * 20.0 + 120.0, z * 7.0);
            let life = play.rand.zero_float(40.0) as i32 + 45;
            play.with_ss(|s| s.kirakira_spawn_focused(pos, vel, Vec3::ZERO, [255, 255, 170, 0], [200, 0, 0, 0], 3000, life));
        }
    }

    /// `DemoKekkai_TowerBarrier`: false once it's gone.
    fn tower_barrier(&mut self, play: &mut PlayState) {
        if play.cs_ctx.state != CS_STATE_IDLE && play.cs_ctx.npc_actions[0].is_some_and(|c| c.action == 2) {
            if !self.dispelled {
                play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_DISPEL_BARRIER);
                self.dispelled = true;
            }
            if self.barrier_scroll_rate < 7.0 {
                self.barrier_scroll_rate += 0.2;
            } else {
                self.timer += 1;
                if self.timer > 100 {
                    play.save.set_event_chk_inf(EVENT_FLAGS[0]); // schema: eventFlags[KEKKAI_TOWER]
                    self.actor.kill();
                    return;
                } else if self.timer > 40 {
                    self.actor.scale.x += 0.003;
                    self.actor.scale.z = self.actor.scale.x;
                }
            }
        }
        if !self.dispelled {
            self.actor.play_sfx_flagged(NA_SE_EV_TOWER_BARRIER - SFX_FLAG);
        }
    }

    /// `DemoKekkai_Update`.
    fn update_tower(&mut self, play: &mut PlayState) {
        if self.energy_alpha > 0.99 {
            if (self.collider1.base.at_flags | self.collider2.base.at_flags) & AT_HIT != 0 {
                actor_set_player_knockback_large_no_damage(play, 6.0, self.actor.yaw_towards_player, 6.0);
            }
            play.collision_check_set_at(&self.actor, 0, &mut self.collider1);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider1);
            play.collision_check_set_at(&self.actor, 1, &mut self.collider2);
            play.collision_check_set_oc(&self.actor, 1, &mut self.collider2);
        }
        self.tower_barrier(play);
        self.barrier_scroll += self.barrier_scroll_rate;
        if self.barrier_scroll > 65536.0 {
            self.barrier_scroll -= 65536.0;
        }
    }

    /// `DemoKekkai_TrialBarrierDispel`.
    fn trial_barrier_dispel(&mut self, play: &mut PlayState) {
        // csFrames: 280 for every trial.
        if play.cs_ctx.frames == 280 {
            play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_TRIAL_WARP);
        }
        self.energy_alpha = if self.energy_alpha >= 0.05 { self.energy_alpha - 0.05 } else { 0.0 };
        if self.timer < 40 {
            self.orb_scale = ((80 - self.timer) as f32 * self.timer as f32 * 0.000625) + 1.0;
        } else if self.timer < 50 {
            self.orb_scale = 2.0;
        } else if self.timer == 50 {
            audio_play_actor_sfx2(play, NA_SE_IT_DM_RING_EXPLOSION);
            self.spawn_particles(play);
        } else {
            self.orb_scale = 0.0;
        }
        if self.orb_scale != 0.0 {
            self.actor.play_sfx_flagged(NA_SE_EV_TOWER_ENERGY - SFX_FLAG);
        }
        self.timer = self.timer.wrapping_add(1);
    }

    /// `DemoKekkai_TrialBarrierIdle`.
    fn trial_barrier_idle(&mut self, play: &mut PlayState) {
        if self.collider1.base.at_flags & AT_HIT != 0 {
            actor_set_player_knockback_large_no_damage(play, 5.0, self.actor.yaw_towards_player, 5.0);
        }
        play.collision_check_set_at(&self.actor, 0, &mut self.collider1);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider1);
        if self.collider2.base.ac_flags & AC_HIT != 0 {
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.update = Update::TrialBarrierDispel;
            self.timer = 0;
            play.cs_ctx.segment = play.cutscene_script(SAGE_CUTSCENES[TYPE.get(self.actor.params) as usize]);
            play.save.cutscene_trigger = 1;
        }
        play.collision_check_set_ac(&self.actor, 1, &mut self.collider2);
        self.actor.play_sfx_flagged(NA_SE_EV_TOWER_ENERGY - SFX_FLAG);
    }
}

impl ActorImpl for DemoKekkai {
    actor_base!();

    fn update(&mut self, play: &mut PlayState) {
        match self.update {
            Update::TowerBarrier => self.update_tower(play),
            Update::TrialBarrierIdle => self.trial_barrier_idle(play),
            Update::TrialBarrierDispel => self.trial_barrier_dispel(play),
        }
    }

    /// `DemoKekkai_DrawTowerBarrier`, `DemoKekkai_DrawTrialBarrier`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let m = actor_draw_matrix(rs);
        let mut push = |bake: &str, m: Mat4, seg: u8, scroll: &[(u32, u32)], color: Option<[[u8; 3]; 2]>, vertex_colors: Option<Vec<[u8; 4]>>| {
            let mut sv = SegmentValues::default();
            sv.read(seg, scroll);
            if let Some([p, e]) = color {
                sv.prim[SEG_COLOR as usize] = Some([p[0], p[1], p[2], 255]);
                sv.env[SEG_COLOR as usize] = Some([e[0], e[1], e[2], 128]);
            }
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), vertex_colors, ..Default::default() } });
        };
        if self.update == Update::TowerBarrier {
            push(BAKE_TOWER, m, SEG_ENERGY, &tower_scroll(self.barrier_scroll as i32 & 0xFFFF), None, None);
            return;
        }
        if self.orb_scale == 0.0 {
            return;
        }
        let frames = (play.gameplay_frames & 0xFFFF) as i32;
        let up = Vec3::new(0.0, 1200.0, 0.0);
        push(BAKE_ORB, m * Mat4::from_translation(up) * Mat4::from_scale(Vec3::splat(self.orb_scale)) * Mat4::from_translation(-up), SEG_ORB, &orb_scroll(frames), None, None);
        push(BAKE_FLOOR, m, SEG_FLOOR, &floor_scroll(frames), None, None);
        let alphas = [0, (self.energy_alpha * 126.0) as i32 as u8, (self.energy_alpha * 202.0) as i32 as u8];
        let colors = self.vertices.as_ref().map(|v| v.with_alphas(|i| ALPHA_INDEX.get(i).map(|&a| alphas[a as usize])));
        push(BAKE_ENERGY, m, SEG_ENERGY, &energy_scroll(frames), ENERGY_COLORS.get(TYPE.get(self.actor.params) as usize - 1).copied(), colors);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.collider1)),
            1 => Some(ColliderMut::Cylinder(&mut self.collider2)),
            _ => None,
        }
    }
}
