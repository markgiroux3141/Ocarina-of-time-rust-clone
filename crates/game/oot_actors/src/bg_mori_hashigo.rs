//! `Bg_Mori_Hashigo` (`ovl_Bg_Mori_Hashigo/z_bg_mori_hashigo.c`): the Forest Temple's ladder held up by a
//! clasp, of `object_mori_objects` (`gMoriHashigoClaspDL`; `gMoriHashigoCol`, `gMoriHashigoLadderDL`;
//! textures `object_mori_tex`'s).
//!
//! The clasp (params -1) can be locked on to and spawns the ladder (params 0) as its child, 210 below
//! it and 6 out. Shot (`0x0001F820`: arrows, the hookshot's tip and the like), it counts 10 frames,
//! and the ladder, seeing the count, jumps 2 up and falls (gravity -1, at most 10), bounces three
//! times (4, 2.7, 1.7) and lies where it landed.
//!
//! The whole overlay is ported.
//!
//! The original's: nowhere: no room of the ROM places it (nor of Master Quest's). For the editor.
//!
//! Params: `type` the whole params (-1 the clasp, 0 the ladder; the ladder needs its clasp).
//! Flags: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_collision::math3d::Sphere16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::collision_check::*;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_HASHIGO` (`actor_table.h`: 0x00E2).
pub const ACTOR_BG_MORI_HASHIGO: i16 = 0x00E2;
/// `HasigoType`.
pub const HASHIGO_CLASP: i16 = -1;
pub const HASHIGO_LADDER: i16 = 0;
const BAKE_CLASP: &str = "Bg_Mori_Hashigo/clasp";
const BAKE_LADDER: &str = "Bg_Mori_Hashigo/ladder";
/// `BgMoriHashigo_LadderFall`'s `bounceSpeed`.
pub const BOUNCE_SPEED: [f32; 3] = [4.0, 2.7, 1.7];

/// `Bg_Mori_Hashigo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_MORI_HASHIGO, name: "Bg_Mori_Hashigo", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `this->dyna.actor.params` whole.
pub const TYPE: Field = Field::whole("type", Kind::Named(&[(-1, "HASHIGO_CLASP"), (0, "HASHIGO_LADDER")]), "the clasp (it spawns its ladder), or the ladder").signed();

/// Bg_Mori_Hashigo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema =
    ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")], texts: &[] };

/// `sJntSphElementsInit`, `sJntSphInit`.
fn jnt_sph_elements() -> [ColliderJntSphElementInit; 1] {
    [ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK4,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0001_F820, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_NONE,
        },
        limb: 0,
        model_sphere: Sphere16 { center: [0, 0, 0], radius: 25 },
        scale: 100,
    }]
}
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_JNTSPH };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    Clasp,
    LadderWait,
    LadderFall,
    /// `NULL` (`BgMoriHashigo_SetupLadderRest`; or params that are neither).
    None,
}

pub struct BgMoriHashigo {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub collider: ColliderJntSph,
    pub hit_timer: i16,
    pub bounce_counter: usize,
    pub mori_tex_object_slot: Option<usize>,
    pub drawn: bool,
}

/// The clasp and the ladder.
pub fn bakes() -> Vec<MeshBake> {
    vec![bg_mori::bake(BAKE_CLASP, OBJECT, &["gMoriHashigoClaspDL"], vec![]), bg_mori::bake(BAKE_LADDER, OBJECT, &["gMoriHashigoLadderDL"], vec![])]
}

impl BgMoriHashigo {
    /// `BgMoriHashigo_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this =
            BgMoriHashigo { actor, bg: BG_ACTOR_MAX, action: Action::WaitForMoriTex, collider: ColliderJntSph::default(), hit_timer: 0, bounce_counter: 0, mori_tex_object_slot: bg_mori::mori_tex_slot(play), drawn: false };
        // sInitChainClasp, sInitChainLadder.
        let a = &mut this.actor;
        a.culling_volume_distance = 1000.0;
        a.culling_volume_scale = 400.0;
        a.culling_volume_downward = 1000.0;
        a.scale = Vec3::ONE;
        match TYPE.get(this.actor.params) {
            HASHIGO_CLASP => {
                if !this.init_clasp(play) {
                    this.actor.kill();
                    return Box::new(this);
                }
            }
            HASHIGO_LADDER => this.bg = bg_mori::set_bg_actor(play, &this.actor, OBJECT, "gMoriHashigoCol", 0),
            _ => {}
        }
        if this.mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Hashigo: Error : Bank danger!");
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `BgMoriHashigo_InitClasp`, `BgMoriHashigo_InitCollider`: false if its ladder didn't spawn.
    fn init_clasp(&mut self, play: &mut PlayState) -> bool {
        self.actor.target_mode = 3;
        self.actor.target_arrow_offset = 40.0;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.set_focus(55.0);
        self.collider = ColliderJntSph::new(&JNT_SPH_INIT, &jnt_sph_elements());
        let p = self.actor.world_pos;
        self.collider.elements[0].dim.world_sphere = Sphere16 { center: [p.x as i16, (p.y as i16).wrapping_add(21), p.z as i16], radius: 19 };
        self.spawn_ladder(play)
    }

    /// `BgMoriHashigo_SpawnLadder`.
    fn spawn_ladder(&mut self, play: &mut PlayState) -> bool {
        let (sn, cs) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let pos = Vec3::new(6.0 * sn, -210.0, 6.0 * cs) + self.actor.world_pos;
        let r = self.actor.world_rot;
        match play.actor_spawn_as_child(&mut self.actor, ACTOR_BG_MORI_HASHIGO, pos, [r.x, r.y, r.z], HASHIGO_LADDER) {
            Ok(_) => true,
            Err(e) => {
                log::error!("Bg_Mori_Hashigo: Error : Ladder failed to spawn: {e:?}");
                false
            }
        }
    }

    /// `BgMoriHashigo_Clasp`.
    fn clasp(&mut self, play: &mut PlayState) {
        if self.hit_timer <= 0 {
            if self.collider.base.ac_flags & AC_HIT != 0 {
                self.collider.base.ac_flags &= !AC_HIT;
                self.hit_timer = 10;
            } else {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
        }
    }

    /// `BgMoriHashigo_LadderWait`, `BgMoriHashigo_SetupLadderFall`. (A ladder with no clasp for a
    /// parent, which the C would read through NULL, waits.)
    fn ladder_wait(&mut self, play: &PlayState) {
        if self.actor.parent.and_then(|h| play.actors.downcast::<BgMoriHashigo>(h)).is_some_and(|clasp| clasp.hit_timer > 0) {
            self.bounce_counter = 0;
            self.action = Action::LadderFall;
            self.actor.gravity = -1.0;
            self.actor.min_velocity_y = -10.0;
            self.actor.velocity.y = 2.0;
        }
    }

    /// `BgMoriHashigo_LadderFall`.
    fn ladder_fall(&mut self, play: &PlayState) {
        self.actor.move_forward();
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && self.actor.velocity.y < 0.0 {
            let Some(&speed) = BOUNCE_SPEED.get(self.bounce_counter) else {
                // BgMoriHashigo_SetupLadderRest.
                self.actor.gravity = 0.0;
                self.actor.velocity.y = 0.0;
                self.action = Action::None;
                self.actor.world_pos.y = self.actor.floor_height;
                return;
            };
            self.update_bg_check_info(play);
            self.actor.velocity.y = speed;
            self.bounce_counter += 1;
        } else {
            self.update_bg_check_info(play);
        }
    }

    fn update_bg_check_info(&mut self, play: &PlayState) {
        let own_bg = (self.bg != BG_ACTOR_MAX).then_some(self.bg);
        self.actor.update_bg_check_info_of(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4, own_bg);
    }
}

impl ActorImpl for BgMoriHashigo {
    actor_base!();

    /// `BgMoriHashigo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.hit_timer > 0 {
            self.hit_timer -= 1;
        }
        match self.action {
            Action::WaitForMoriTex => {
                if self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                    match TYPE.get(self.actor.params) {
                        HASHIGO_CLASP => self.action = Action::Clasp,
                        HASHIGO_LADDER => self.action = Action::LadderWait,
                        _ => {}
                    }
                    self.drawn = true;
                }
            }
            Action::Clasp => self.clasp(play),
            Action::LadderWait => self.ladder_wait(play),
            Action::LadderFall => self.ladder_fall(play),
            Action::None => {}
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
        }
    }

    /// `BgMoriHashigo_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }

    /// `BgMoriHashigo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            match TYPE.get(self.actor.params) {
                HASHIGO_CLASP => bg_mori::draw_opa(out, BAKE_CLASP, rs),
                HASHIGO_LADDER => bg_mori::draw_opa(out, BAKE_LADDER, rs),
                _ => {}
            }
        }
    }
}
