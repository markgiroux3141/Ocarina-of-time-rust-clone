//! Walls and floors to bomb: `Bg_Breakwall` (`ovl_Bg_Breakwall/z_bg_breakwall.c`), its flag a fact.
//!
//! One blocks the way until an explosion (or a hammer's swing: its quad takes `0x48`) hits it: then its
//! collision goes, sixteen pieces fly (`En_A_Obj`'s boulder fragments) over puffs of dust, and it's
//! gone, for good or until Link leaves the place. The quad is placed and registered in its draw
//! (`BgBreakwall_Draw`: `draw_update`, once an update) through its model matrix.
//!
//! The floor is King Dodongo's. The cover of lava of his that came with it, and the cutscene the cavern's
//! entrance started, aren't here.

use std::sync::Arc;

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_project::{Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorImpl, audio_play_actor_sfx2, func_80033480};
use kit_world::audio::sfx::{NA_SE_EV_WALL_BROKEN, NA_SE_SY_TRE_BOX_APPEAR};
use kit_world::collision_check::*;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::sys_matrix::MtxF;
use kit_world::things::{Thing, ThingKind};

use crate::en_a_obj::ACTOR_EN_A_OBJ;
use crate::helpers::{set_bg_actor, source};

/// `ACTOR_BG_BREAKWALL` (`actor_table.h`: 0x0059).
pub const ACTOR_BG_BREAKWALL: i16 = 0x0059;
const BWALL_OBJECT: &str = "object_bwall";
const KINGDODONGO_OBJECT: &str = "object_kingdodongo";

/// `NA_SE_EV_EXPLOSION` (`environmentbank_table.h`: 0x2802).
pub const NA_SE_EV_EXPLOSION: u16 = 0x2802;
const BROKEN: &str = "broken";
const FACTS: &[Fact] = &[Fact::new(BROKEN, "it's been broken")];
const SETTINGS: &[Setting] = &[Setting::new("chime", Kind::YesNo(false), "the chime of a secret found as it breaks"), REMEMBERED];

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: SETTINGS, facts: FACTS, acts: &[] },
        id: ACTOR_BG_BREAKWALL,
        category: ACTORCAT_BG,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: LOOKS[look].object,
        needs: &[],
        look,
        init: BgBreakwall::init,
    }
}

pub static KINDS: [ThingKind; 2] = [
    kind("walls/bombable", "a cracked wall, 160 by 160, that a bomb or the hammer breaks", WALL),
    kind("walls/bombable_floor", "a cracked floor that a bomb or the hammer breaks", FLOOR),
];

const WALL: usize = 0;
const FLOOR: usize = 1;

/// `BombableWallInfo`: the object, `colHeader` and `dList`.
struct Look {
    object: &'static str,
    collision: &'static str,
    dl: &'static str,
}

/// `sBombableWallInfo`.
const LOOKS: [Look; 2] = [
    Look { object: BWALL_OBJECT, collision: "object_bwall_Col_000118", dl: "object_bwall_DL_000040" },
    Look { object: KINGDODONGO_OBJECT, collision: "object_kingdodongo_Col_0264A8", dl: "object_kingdodongo_DL_025BD0" },
];

/// `sQuadInit`: no material, hit (AC) by Player's and others' `0x48` (explosives, the hammer's
/// swing), no pushing.
pub const QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER | AC_TYPE_OTHER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0048, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0048, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// `sColQuadList`: the quads in model space, by look: the wall's face (1600 by 1600, 100 in
/// front) and the floor's square (20 by 20).
pub const COL_QUAD_LIST: [[Vec3; 4]; 2] = [
    [Vec3::new(800.0, 1600.0, 100.0), Vec3::new(-800.0, 1600.0, 100.0), Vec3::new(800.0, 0.0, 100.0), Vec3::new(-800.0, 0.0, 100.0)],
    [Vec3::new(10.0, 0.0, 10.0), Vec3::new(-10.0, 0.0, 10.0), Vec3::new(10.0, 0.0, -10.0), Vec3::new(-10.0, 0.0, -10.0)],
];

pub struct BgBreakwall {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    thing: Arc<Thing>,
    pub collider: ColliderQuad,
    /// `BgBreakwall_WaitForObject` is over, which is where its collision and its draw start.
    pub ready: bool,
}

impl BgBreakwall {
    fn look(&self) -> &'static Look {
        &LOOKS[self.thing.kind.look]
    }

    /// `BgBreakwall_Init`: scale 0.1 and the culling volume (`sInitChain`), its quad; gone if it was
    /// broken.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: ICHAIN_VEC3F_DIV1000(scale, 100), cullingVolumeDistance 4000,
        // cullingVolumeScale 400, cullingVolumeDownward 400.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 400.0;
        actor.culling_volume_downward = 400.0;
        if thing.kind.look == FLOOR {
            actor.world_rot.x = 0x4000;
        }
        let mut this = BgBreakwall { actor, bg: BG_ACTOR_MAX, thing, collider: ColliderQuad::default(), ready: false };
        if play.thing_fact(&this.thing, BROKEN) {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.shape_init(0.0, kit_world::shadow::ShadowDraw::None, 0.0);
        // Collider_InitQuad, Collider_SetQuad.
        this.collider = ColliderQuad::new(&QUAD_INIT);
        Box::new(this)
    }

    /// `BgBreakwall_SpawnFragments`: `count` rings of sixteen `En_A_Obj` fragments each ring turned a further 0x4000: `actorPosList`'s four rows of four points
    /// through the wall's matrix (its position and `world.rot`, then `pos`), scattered 10 each
    /// way, turned by `actorRotList` and `|world.rot.y|`; on rows 0 and 2 a puff of dust at the
    /// point (`velocity × 200` across, 2 puffs, 650 big growing 150). Each fragment's speed and
    /// `velocity.y` `Rand + accel × 0.6`, its yaw scattered ±1500, its spin (rot x and z) 2000 to
    /// 5500, its parent the wall, its scale `actorScaleList`'s (0.004 by `scaleX`/`scaleY`) ±0.0005.
    /// Returns the last spawned (`NULL` if that spawn failed).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_fragments(&self, play: &mut PlayState, pos: Vec3, velocity: f32, scale_y: f32, scale_x: f32, count: i32, accel: f32) -> Option<kit_world::actor_ctx::ActorHandle> {
        let mut actor = None;
        let mut angle2: i16 = 0;
        let actor_rot_list: [[i16; 3]; 4] = [[0, 0, 0], [0, 0, 0x4000], [0, 0, -0x4000], [0, 0, 0]];
        let mut actor_scale_list = [Vec3::splat(0.004); 4];
        let actor_pos_list: [[Vec3; 4]; 4] = [
            [Vec3::new(40.0, 15.0, 0.0), Vec3::new(30.0, 57.0, 0.0), Vec3::new(50.0, 57.0, 0.0), Vec3::new(40.0, 70.0, 0.0)],
            [Vec3::new(55.0, -15.0, 0.0), Vec3::new(30.0, -32.0, 0.0), Vec3::new(50.0, -32.0, 0.0), Vec3::new(20.0, -10.0, 0.0)],
            [Vec3::new(-40.0, 14.0, 0.0), Vec3::new(-50.0, 57.0, 0.0), Vec3::new(-30.0, 57.0, 0.0), Vec3::new(-40.0, 70.0, 0.0)],
            [Vec3::new(-55.0, -15.0, 0.0), Vec3::new(-55.0, -32.0, 0.0), Vec3::new(-30.0, -32.0, 0.0), Vec3::new(-20.0, -10.0, 0.0)],
        ];
        for k in (0..4).rev() {
            let s = &mut actor_scale_list[k];
            if k == 0 || k == 3 {
                s.x *= scale_x;
                s.y *= scale_y;
                s.z *= scale_y;
            } else {
                s.x *= scale_y;
                s.y *= scale_x;
                s.z *= scale_x;
            }
        }
        let a = &self.actor;
        let mut i = 0;
        while i < count {
            // ABS(world.rot.y) + angle2, as an s16.
            let angle1 = (a.world_rot.y as i32).abs().wrapping_add(angle2 as i32) as i16;
            let mut m = MtxF::set_translate(a.world_pos.x, a.world_pos.y, a.world_pos.z);
            m.rotate_zyx(a.world_rot.x, a.world_rot.y, a.world_rot.z);
            m.translate(pos.x, pos.y, pos.z);
            for j in (0..4).rev() {
                for k in (0..4).rev() {
                    let actor_pos = m.mult_vec3f(actor_pos_list[j][k]);
                    // The spawn's arguments' Rand_CenteredFloat calls, left to right (IDO).
                    let x = play.rand.centered_float(20.0) + actor_pos.x;
                    let y = play.rand.centered_float(20.0) + actor_pos.y;
                    let z = play.rand.centered_float(20.0) + actor_pos.z;
                    let rot = [actor_rot_list[k][0], actor_rot_list[k][1].wrapping_add(angle1), actor_rot_list[k][2]];
                    actor = play.actor_spawn(ACTOR_EN_A_OBJ, Vec3::new(x, y, z), rot, 0).ok();
                    if j & 1 == 0 {
                        func_80033480(play, actor_pos, velocity * 200.0, 1, 650, 150, 1);
                    }
                    if let Some(h) = actor {
                        let speed = play.rand.zero_one() + accel * 0.6;
                        let velocity_y = play.rand.zero_one() + accel * 0.6;
                        let d_yaw = ((play.rand.zero_one() - 0.5) * 3000.0) as i16;
                        let rot_x = ((play.rand.zero_one() * 3500.0) as i16).wrapping_add(2000);
                        let rot_z = ((play.rand.zero_one() * 3500.0) as i16).wrapping_add(2000);
                        let sx = actor_scale_list[k].x + play.rand.centered_float(0.001);
                        let sy = actor_scale_list[k].y + play.rand.centered_float(0.001);
                        let sz = actor_scale_list[k].z + play.rand.centered_float(0.001);
                        let parent = play.cur_actor;
                        if let Some(f) = play.actors.actor_mut(h) {
                            f.speed_xz = speed;
                            f.velocity.y = velocity_y;
                            f.world_rot.y = f.world_rot.y.wrapping_add(d_yaw);
                            f.world_rot.x = rot_x;
                            f.world_rot.z = rot_z;
                            f.parent = parent;
                            f.scale = Vec3::new(sx, sy, sz);
                        }
                    }
                }
            }
            angle2 = angle2.wrapping_add(0x4000);
            i += 1;
        }
        actor
    }

    /// `BgBreakwall_WaitForObject`: culled from now on, drawn, its collision.
    fn start(&mut self, play: &mut PlayState) {
        self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        self.ready = true;
        let look = self.look();
        self.bg = set_bg_actor(play, &self.actor, look.object, look.collision, 0);
    }

    /// `BgBreakwall_Wait`: hit (`AC_HIT`): the collision gone, one ring of fragments from 55 up
    /// its middle (a floor: 25 in front and 10 down), the sound (the floor's explosion, else the wall
    /// broken) and the chime; gone.
    fn wait(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        let floor = self.thing.kind.look == FLOOR;
        play.col.dyna.delete_bg_actor(self.bg);
        let effect_pos = if floor { Vec3::new(0.0, -10.0, 25.0) } else { Vec3::new(0.0, 55.0, 0.0) };
        self.spawn_fragments(play, effect_pos, 0.0, 6.4, 5.0, 1, 2.0);
        play.set_thing_fact(&self.thing, BROKEN, true);
        audio_play_actor_sfx2(play, if floor { NA_SE_EV_EXPLOSION } else { NA_SE_EV_WALL_BROKEN });
        if self.thing.settings.yes("chime") {
            play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
        }
        self.actor.kill();
    }

    /// The draw's model matrix (`Actor_Draw`: `Matrix_SetTranslateRotateYXZ` at the position,
    /// `shape.yOffset × scale.y` up, by `shape.rot`; `Matrix_Scale`).
    fn model_matrix(&self) -> MtxF {
        let a = &self.actor;
        let r = a.shape_rot;
        let mut m = MtxF::set_translate_rotate_yxz(a.world_pos.x, a.world_pos.y + a.shape_y_offset * a.scale.y, a.world_pos.z, [r.x, r.y, r.z]);
        m.scale(a.scale.x, a.scale.y, a.scale.z);
        m
    }

    /// `BgBreakwall_Draw`'s quad: `sColQuadList`'s through the model matrix
    /// (`Collider_SetQuadVertices`), registered for hits (`CollisionCheck_SetAC`).
    pub fn quad(&self) -> [Vec3; 4] {
        let m = self.model_matrix();
        COL_QUAD_LIST[self.thing.kind.look].map(|v| m.mult_vec3f(v))
    }
}

impl ActorImpl for BgBreakwall {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `BgBreakwall_Update`: the action; the position for `DynaPoly_UpdateContext`.
    fn update(&mut self, play: &mut PlayState) {
        if self.ready {
            self.wait(play);
        } else {
            self.start(play);
        }
        if self.bg != BG_ACTOR_MAX && !self.actor.killed {
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `BgBreakwall_Destroy`: `DynaPoly_DeleteBgActor` (again, after a break: no effect).
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgBreakwall_Draw`'s effect on the game: the quad placed and registered for hits.
    fn draw_update(&mut self, play: &mut PlayState) {
        if !self.ready || self.actor.killed {
            return;
        }
        let [a, b, c, d] = self.quad();
        self.collider.set_vertices(a, b, c, d);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// `BgBreakwall_Draw`: its list opaque (`Gfx_SetupDL_25Opa`).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.ready {
            let look = self.look();
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(look.object, look.dl)), actor_draw_matrix(rs)));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Quad(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
