//! Signposts, a tuft of grass and a tree's stump: `En_A_Obj` (`code/z_en_a_keep.c`).
//!
//! - **Signposts** are read from the front (within 0x2800 of their facing; an arrow from behind too),
//!   within 50 of their cylinder (`Actor_OfferTalkNearColChkInfoCylinder`), and solid to bump into
//!   (25 by 60).
//! - **A stump** and a tuft stand on a small block's collision.
//! - **A piece** of a broken wall bounces off the floor until it's slow, then goes.

use std::sync::Arc;

use eng_collision::collision::CollisionHeader;
use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::smooth_step_to_f;
use glam::Vec3;
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorImpl};
use kit_world::collision_check::*;
use kit_world::pack::keys;
use kit_project::{Board, Kind, Prefab, Setting};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::things::{Thing, ThingKind};

/// `ACTOR_EN_A_OBJ` (`actor_table.h`: 0x0039).
pub const ACTOR_EN_A_OBJ: i16 = 0x0039;
const KEEP: &str = "gameplay_keep";

const SAYS: Setting = Setting::new("says", Kind::Text(Board::Sign), "what's written on it").needed();

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: &[], acts: &[] },
        id: ACTOR_EN_A_OBJ,
        category: ACTORCAT_PROP,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: KEEP,
        needs: &[],
        look,
        init: EnAObj::init,
    }
}

pub static KINDS: [ThingKind; 4] = [
    kind("signs/post", "a board on a post, which can't be cut", &[SAYS], POST),
    kind("signs/arrow", "a signpost that points the way, read from either side", &[SAYS], ARROW),
    kind("plants/tuft", "a tuft of grass that only stands there", &[], TUFT),
    kind("plants/stump", "a tree's stump", &[], STUMP),
];

const POST: usize = 0;
const ARROW: usize = 1;
const TUFT: usize = 2;
const STUMP: usize = 3;
const PIECE: usize = 4;

/// The boulder fragment after `gDPSetPrimColor(0, 1, 60, 60, 60, 50)`.
const FRAGMENT_BAKE: &str = "En_A_Obj/boulder_fragment";

/// `sCylinderInit`: the signposts' OC cylinder, 25 by 60.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_ALL, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 60, y_shift: 0, pos: [0, 0, 0] },
};

/// `sColHeaders[0]`.
const COL_HEADER: &str = "gLargerCubeCol";

/// `sDLists`, by look.
const DLISTS: [&str; 4] = ["gSignRectangularDL", "gSignDirectionalDL", "gGrassBladesDL", "gTreeStumpDL"];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnAObj_WaitTalk`.
    WaitTalk,
    /// `EnAObj_WaitFinishedTalking`.
    WaitFinishedTalking,
    /// `EnAObj_BoulderFragment`.
    BoulderFragment,
}

pub struct EnAObj {
    /// `dyna.actor`.
    pub actor: Actor,
    /// `dyna.bgId`.
    pub bg: u16,
    pub action: Action,
    pub focus_y_offset: f32,
    look: usize,
    pub collider: ColliderCylinder,
}

fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: 0.0 }
}

fn load_collision(play: &PlayState, symbol: &str) -> anyhow::Result<Arc<CollisionHeader>> {
    let assets = play.assets.as_ref().ok_or_else(|| anyhow::anyhow!("no asset pack"))?;
    Ok(Arc::new(assets.pack.collision(&keys::collision(KEEP, symbol))?))
}

impl EnAObj {
    fn is_signpost(&self) -> bool {
        self.look <= ARROW
    }

    /// `EnAObj_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let look = thing.kind.look;
        actor.scale = Vec3::splat(0.01);
        // ActorShape_Init(0, ActorShadow_DrawCircle, 6, or 12 for the signposts).
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, if look <= ARROW { 12.0 } else { 6.0 });
        actor.focus_pos = actor.world_pos;
        actor.culling_volume_downward = 1200.0;
        actor.culling_volume_scale = 200.0;
        let mut this = EnAObj { actor, bg: BG_ACTOR_MAX, action: Action::WaitTalk, focus_y_offset: 0.0, look, collider: ColliderCylinder::new(&CYLINDER_INIT) };
        if look <= ARROW {
            this.actor.text_id = thing.text(SAYS.name).unwrap_or(0);
            this.actor.target_arrow_offset = 500.0;
            this.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
            this.focus_y_offset = 45.0;
            this.collider.update(&this.actor);
            this.actor.col_chk_info.mass = MASS_IMMOVABLE;
            // ATTENTION_RANGE_0.
            this.actor.target_mode = 0;
        } else {
            match load_collision(play, COL_HEADER) {
                Ok(h) => this.bg = play.col.dyna.set_bg_actor(h, source(&this.actor), DYNA_TRANSFORM_POS),
                Err(e) => log::error!("En_A_Obj: {e:#}"),
            }
        }
        Box::new(this)
    }

    /// `EnAObj_Init` for a boulder's fragment.
    pub fn piece(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.01);
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, 12.0);
        actor.focus_pos = actor.world_pos;
        actor.culling_volume_downward = 1200.0;
        actor.culling_volume_scale = 200.0;
        actor.gravity = -1.5;
        Box::new(EnAObj { actor, bg: BG_ACTOR_MAX, action: Action::BoulderFragment, focus_y_offset: 0.0, look: PIECE, collider: ColliderCylinder::new(&CYLINDER_INIT) })
    }

    /// `EnAObj_BoulderFragment`: speeding up to 1, tumbling by half its x and z turn; off a wall
    /// it reflects; on the ground it bounces back (×0.6) while falling faster than 8, else goes.
    fn boulder_fragment(&mut self) {
        let a = &mut self.actor;
        smooth_step_to_f(&mut a.speed_xz, 1.0, 1.0, 0.5, 0.0);
        a.shape_rot.x = a.shape_rot.x.wrapping_add(a.world_rot.x >> 1);
        a.shape_rot.z = a.shape_rot.z.wrapping_add(a.world_rot.z >> 1);
        if a.speed_xz != 0.0 && a.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            a.world_rot.y = a.wall_yaw.wrapping_sub(a.world_rot.y).wrapping_add(a.wall_yaw).wrapping_sub(i16::MIN);
            a.bg_check_flags &= !BGCHECKFLAG_WALL;
        }
        if a.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            if a.velocity.y < -8.0 {
                a.velocity.y *= -0.6;
                a.speed_xz *= 0.6;
                a.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH);
            } else {
                a.kill();
            }
        }
    }

    /// `EnAObj_WaitFinishedTalking`.
    fn wait_finished_talking(&mut self, play: &PlayState) {
        if kit_world::npc::textbox_is_closing(play) {
            self.action = Action::WaitTalk;
        }
    }

    /// `EnAObj_WaitTalk`: with a text, read from within 0x2800 of its facing (an arrow sign from
    /// behind too, past 0x5800).
    fn wait_talk(&mut self, play: &mut PlayState) {
        if self.actor.text_id != 0 {
            let rel = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
            if (rel as i32).abs() < 0x2800 || (self.look == ARROW && (rel as i32).abs() > 0x5800) {
                if kit_world::npc::process_talk_request(&mut self.actor) {
                    self.action = Action::WaitFinishedTalking;
                } else {
                    let a = self.actor.clone();
                    kit_world::npc::offer_talk_default(play, &a);
                }
            }
        }
    }

}

impl ActorImpl for EnAObj {
    fn name(&self) -> &'static str {
        "En_A_Obj"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnAObj_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitTalk => self.wait_talk(play),
            Action::WaitFinishedTalking => self.wait_finished_talking(play),
            Action::BoulderFragment => self.boulder_fragment(),
        }
        self.actor.move_forward();
        if self.actor.gravity != 0.0 {
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info_of(&play.col, 5.0, if self.look == PIECE { 20.0 } else { 40.0 }, 0.0, flags, (self.bg != BG_ACTOR_MAX).then_some(self.bg));
        }
        self.actor.focus_pos = self.actor.world_pos;
        self.actor.focus_pos.y += self.focus_y_offset;
        if self.is_signpost() {
            self.collider.update(&self.actor);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `EnAObj_Draw`: its list after `Gfx_SetupDL_25Opa`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mesh = DLISTS.get(self.look).map_or_else(|| keys::bake(FRAGMENT_BAKE), |dl| keys::mesh(KEEP, dl));
        out.opa.push(DrawCmd::new(MeshKey::named(mesh), actor_draw_matrix(rs)));
    }

    /// `EnAObj_Destroy`: its bg actor out.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0 && self.is_signpost()).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
