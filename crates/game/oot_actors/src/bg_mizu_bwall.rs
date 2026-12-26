//! `Bg_Mizu_Bwall` (`ovl_Bg_Mizu_Bwall/z_bg_mizu_bwall.c`): the Water Temple's floor and walls to bomb:
//! DynaPoly actors of `object_mizu_objects`.
//!
//! A blast on their triangles (Link within 600) breaks one: fifteen pieces (`En_A_Obj` 0xB) with
//! dust, `NA_SE_EV_WALL_BROKEN`, the chime, and their switch flag set.
//!
//! The whole overlay is ported. @bug (game): the walls 2, 3 and 4 take the floor's triangles, lying at
//! their foot, not their own.
//!
//! The original's: the Water Temple's rooms 3 (0x1600), 14 (0x1104, 0x1203) and 17 (0x0001).
//!
//! Params: `type` bits 0 to 3; `switchFlag` bits 8 to 13.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::collision_check::*;
use oot_game::pack::{MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::{dyna_base, target_element};
use crate::bg_mizu::{self, NA_SE_EV_WALL_BROKEN, OBJECT};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::en_a_obj::ACTOR_EN_A_OBJ;

/// `ACTOR_BG_MIZU_BWALL` (`actor_table.h`: 0x01BA).
pub const ACTOR_BG_MIZU_BWALL: i16 = 0x01BA;

/// `Bg_Mizu_Bwall_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_MIZU_BWALL, name: "Bg_Mizu_Bwall", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `BgMizuBwallType`.
pub const MIZUBWALL_FLOOR: usize = 0;
pub const MIZUBWALL_RUTO_ROOM: usize = 1;
pub const MIZUBWALL_UNUSED: usize = 2;
pub const MIZUBWALL_STINGER_ROOM_1: usize = 3;
pub const MIZUBWALL_STINGER_ROOM_2: usize = 4;

pub const TYPE: Field = Field::params(
    "type",
    0,
    4,
    Kind::Named(&[(0, "a floor"), (1, "Ruto's room's wall"), (2, "a wall, not placed"), (3, "the Stinger room's wall (1)"), (4, "the Stinger room's wall (2)")]),
    "which one",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set once it's broken; set at init, it's gone");

/// Bg_Mizu_Bwall's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set once broken; set at init, gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

const fn element(vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    // DMG_EXPLOSIVE.
    ColliderTrisElementInit { info: target_element(0x0000_0008, ACELEM_ON), vtx }
}

/// `sTrisElementsInitFloor`, `sTrisElementsInitRutoWall` (`sTrisElementsInitWall`'s are never
/// read past the collider's set-up).
pub const TRIS_ELEMENTS_FLOOR: [ColliderTrisElementInit; 2] = [
    element([Vec3::new(-40.0, 0.0, -40.0), Vec3::new(-40.0, 0.0, 40.0), Vec3::new(40.0, 0.0, 40.0)]),
    element([Vec3::new(-40.0, 0.0, -40.0), Vec3::new(40.0, 0.0, 40.0), Vec3::new(40.0, 0.0, -40.0)]),
];
pub const TRIS_ELEMENTS_RUTO_WALL: [ColliderTrisElementInit; 1] = [element([Vec3::new(0.0, 116.0, 0.0), Vec3::new(0.0, 0.0, 70.0), Vec3::new(0.0, 0.0, -70.0)])];
/// `sTrisInitFloor.base` (all the types').
pub const TRIS_BASE: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_TRIS };

/// `sDLists`, `sColHeaders`, by type.
const DLS: [&str; 5] =
    ["gObjectMizuObjectsBwallDL_001A30", "gObjectMizuObjectsBwallDL_002390", "gObjectMizuObjectsBwallDL_001CD0", "gObjectMizuObjectsBwallDL_002090", "gObjectMizuObjectsBwallDL_001770"];
const COLLISIONS: [&str; 5] =
    ["gObjectMizuObjectsBwallCol_001C58", "gObjectMizuObjectsBwallCol_0025A4", "gObjectMizuObjectsBwallCol_001DE8", "gObjectMizuObjectsBwallCol_001DE8", "gObjectMizuObjectsBwallCol_001DE8"];
pub const DEBRIS: usize = 15;

fn bake_name(ty: usize) -> String {
    format!("Bg_Mizu_Bwall/{}", DLS[ty])
}

/// The five models.
pub fn bakes() -> Vec<MeshBake> {
    (0..5).map(|i| bg_mizu::wall_bake(&bake_name(i), DLS[i])).collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Break,
    DoNothing,
}

pub struct BgMizuBwall {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub collider: ColliderTris,
    /// `scrollAlpha1` to `4`.
    pub scroll_alphas: [i32; 4],
    pub break_timer: i32,
    /// `dList != NULL`.
    pub drawn: bool,
}

impl BgMizuBwall {
    /// `PARAMS_GET_U(params, 0, 4)`: past 4 the C reads past its tables; 4 here.
    pub fn ty(&self) -> usize {
        (TYPE.get(self.actor.params) as usize).min(MIZUBWALL_STINGER_ROOM_2)
    }
    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgMizuBwall_RotateVec3f` about the actor.
    fn place(&self, v: Vec3) -> Vec3 {
        let yaw = self.actor.shape_rot.y;
        let (sin, cos) = (sin_s(yaw), cos_s(yaw));
        self.actor.world_pos + Vec3::new((v.z * sin) + (v.x * cos), v.y, (v.z * cos) - (v.x * sin))
    }

    /// `BgMizuBwall_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1500.0;
        actor.culling_volume_downward = 1100.0;
        actor.culling_volume_distance = 1000.0;
        actor.scale = Vec3::splat(0.1);
        let ruto = TYPE.get(actor.params) as usize == MIZUBWALL_RUTO_ROOM;
        let elements: &[ColliderTrisElementInit] = if ruto { &TRIS_ELEMENTS_RUTO_WALL } else { &TRIS_ELEMENTS_FLOOR };
        let mut this = BgMizuBwall { actor, bg: 0, action: Action::Idle, collider: ColliderTris::new(&TRIS_BASE, elements), scroll_alphas: [0; 4], break_timer: 0, drawn: true };
        let ty = this.ty();
        this.bg = set_bg_actor(play, &this.actor, OBJECT, COLLISIONS[ty], DYNA_TRANSFORM_POS);
        if play.flags.get_switch(this.switch_flag()) {
            this.remove(play);
            this.action = Action::DoNothing;
        } else {
            // The unused wall's triangles aren't moved 2 on, the others' are.
            let on = Vec3::Z * if ty == MIZUBWALL_UNUSED { 0.0 } else { 2.0 };
            for (i, e) in elements.iter().enumerate() {
                let v = e.vtx.map(|v| this.place(v + on));
                this.collider.set_vertices(i, v[0], v[1], v[2]);
            }
        }
        Box::new(this)
    }

    /// `DynaPoly_DisableCollision`, `dList = NULL`.
    fn remove(&mut self, play: &mut PlayState) {
        play.col.dyna.set_collision_disabled(self.bg, true);
        self.drawn = false;
    }

    /// `BgMizuBwall_SpawnDebris`.
    fn spawn_debris(&self, play: &mut PlayState) {
        let ty = self.ty();
        let offsets: [Vec3; DEBRIS] = std::array::from_fn(|_| {
            let (x, y, z) = (play.rand.zero_one(), play.rand.zero_one(), play.rand.zero_one());
            match ty {
                MIZUBWALL_FLOOR => Vec3::new(x * 80.0 - 40.0, 0.0, z * 80.0 - 40.0),
                MIZUBWALL_RUTO_ROOM => Vec3::new(0.0, y * 100.0, z * 80.0 - 40.0),
                _ => Vec3::new(x * 120.0 - 60.0, y * 120.0, 0.0),
            }
        });
        for o in offsets {
            let pos = self.place(o);
            let rand1 = (play.rand.zero_one() * 120.0) as i16 + 20;
            let rand2 = (play.rand.zero_one() * 240.0) as i16 + 20;
            func_80033480(play, pos, 50.0, 2, rand1, rand2, 0);
            let _ = play.actor_spawn(ACTOR_EN_A_OBJ, pos, [0, 0, 0], 0xB);
        }
    }

    /// `BgMizuBwall_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        self.scroll_alphas = bg_mizu::scroll_alphas(play);
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            play.flags.set_switch(self.switch_flag());
            self.break_timer = 1;
            self.remove(play);
            self.spawn_debris(play);
            audio_play_actor_sfx2(play, NA_SE_EV_WALL_BROKEN);
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.action = Action::Break;
        } else if self.actor.xz_dist_to_player < 600.0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }
}

impl ActorImpl for BgMizuBwall {
    actor_base!();
    dyna_base!();

    /// `BgMizuBwall_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            // BgMizuBwall_Break.
            Action::Break => {
                if self.break_timer > 0 {
                    self.break_timer -= 1;
                } else {
                    self.action = Action::DoNothing;
                }
            }
            Action::DoNothing => {}
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Tris(&mut self.collider))
    }

    /// `BgMizuBwall_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            let sv = bg_mizu::wall_segments(play.gameplay_frames, self.scroll_alphas);
            let mesh = MeshKey::named(keys::bake(&bake_name(self.ty())));
            out.opa.push(DrawCmd { mesh, transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }
}
