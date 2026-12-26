//! `Bg_Gnd_Soulmeiro` (`ovl_Bg_Gnd_Soulmeiro/z_bg_gnd_soulmeiro.c`): the spirit trial's skylight
//! (Inside Ganon's Castle's room 18), of `object_demo_kekkai`:
//!
//! - **0, the web over it**: a cylinder only fire takes (0x00020800: Din's Fire, a fire arrow); hit,
//!   it burns 40 frames (`func_8087AF38`: six flames every 6), gone and its switch set on the 20th,
//!   and leaves the light's beam (`Mir_Ray` 9, `MIRRAY_GANONSCASTLE_SPIRITTRIAL_DOWNLIGHT`), which is
//!   there from the start with the switch set.
//! - **1, the light at the opening** and **2, the light on the floor**: drawn while the switch is set.
//!
//! The whole overlay is ported.
//!
//! The original's: 0x0A00, 0x0A01 and 0x0A02 at (-1175, .., 1196).
//!
//! Params: `type` bits 0 to 7 (another does nothing); `switchFlag` bits 8 to 13.
//! Flags: the switch flag (0 reads and sets it, 1 and 2 read it).

use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_gnd_darkmeiro::OBJECT;
use crate::bg_mori::actor_base;
use crate::mir_ray::ACTOR_MIR_RAY;

/// `ACTOR_BG_GND_SOULMEIRO` (`actor_table.h`: 0x01B5).
pub const ACTOR_BG_GND_SOULMEIRO: i16 = 0x01B5;

/// `Bg_Gnd_Soulmeiro_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_GND_SOULMEIRO, name: "Bg_Gnd_Soulmeiro", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const TYPE: Field = Field::params("type", 0, 8, Kind::Named(&[(0, "the web"), (1, "the light at the opening"), (2, "the light on the floor")]), "which part of the skylight");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set as the web burns; the lights are drawn while it's set");

/// Bg_Gnd_Soulmeiro's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("0: set as the web burns, gone for good; 1 and 2: drawn while set")],
    todo: false,
    objects: &[ObjectNeed::new("object_mir_ray").when("type", &[0]).note("the beam (Mir_Ray 9) the burnt web leaves")],
    texts: &[],
};

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0002_0800, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 50, height: 20, y_shift: 20, pos: [0, 0, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    /// `func_8087B284`: the web, waiting for fire.
    Web,
    /// `func_8087AF38`: burning.
    Burn,
    /// `func_8087B350`: a light.
    Light,
}

pub struct BgGndSoulmeiro {
    pub actor: Actor,
    pub action: Action,
    /// `actor.draw != NULL`.
    pub drawn: bool,
    pub collider: ColliderCylinder,
    /// `unk_198`: the frames it burns.
    pub timer: i16,
}

impl BgGndSoulmeiro {
    fn switch(&self) -> i32 {
        SWITCH_FLAG.get(self.actor.params) as i32
    }

    fn spawn_ray(&self, play: &mut PlayState) {
        if let Err(e) = play.actor_spawn(ACTOR_MIR_RAY, self.actor.world_pos, [0; 3], 9) {
            log::debug!("Bg_Gnd_Soulmeiro: Mir_Ray: {e:?}");
        }
    }

    /// `BgGndSoulmeiro_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        let mut this = BgGndSoulmeiro { actor, action: Action::None, drawn: true, collider: ColliderCylinder::new(&CYLINDER_INIT), timer: 0 };
        let set = play.flags.get_switch(this.switch());
        match TYPE.get(this.actor.params) {
            0 => {
                this.action = Action::Web;
                if set {
                    this.spawn_ray(play);
                    this.drawn = false;
                    this.actor.kill();
                }
            }
            1 | 2 => {
                this.drawn = set;
                this.action = Action::Light;
            }
            _ => {}
        }
        Box::new(this)
    }

    /// `func_8087AF38`.
    fn burn(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 20 {
            play.flags.set_switch(self.switch());
            self.drawn = false;
        }
        if self.timer == 0 {
            play.flags.set_switch(self.switch());
            self.actor.kill();
            self.spawn_ray(play);
        } else if self.timer % 6 == 0 {
            // Six flames round it, 0x2AAA apart; one too near its home goes the other way.
            let mut base = (play.rand.zero_one() * 10922.0) as i16;
            let (home, at) = (self.actor.home_pos, self.actor.world_pos);
            let from_home = |angle: i16| {
                let dir = Vec3::new(sin_s(angle), 0.0, cos_s(angle));
                let d = at + dir * 120.0 - home;
                (dir, (d.x * d.x + d.z * d.z).sqrt() * (1.0 / 120.0))
            };
            for _ in 0..6 {
                let angle = (play.rand.centered_float(0x2800 as f32) + base as f32) as i32 as i16;
                let (mut dir, mut dist) = from_home(angle);
                if dist < 0.7 {
                    (dir, dist) = from_home(angle.wrapping_add(i16::MIN));
                }
                let velocity = dir * 4.0 * dist;
                play.with_ss(|s| s.dead_db_spawn(home, velocity, Vec3::ZERO, 60, 6, [255, 255, 150, 170], [255, 0, 0], 1, 14, 1));
                base = base.wrapping_add(0x2AAA);
            }
        }
    }

    /// `func_8087B284`.
    fn web(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch()) {
            return;
        }
        self.drawn = true;
        if self.collider.base.ac_flags & AC_HIT != 0 {
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.timer = 40;
            self.action = Action::Burn;
        } else {
            self.collider.update(&self.actor);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }
}

impl ActorImpl for BgGndSoulmeiro {
    actor_base!();

    /// `BgGndSoulmeiro_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::None => {}
            Action::Web => self.web(play),
            Action::Burn => self.burn(play),
            Action::Light => self.drawn = play.flags.get_switch(self.switch()),
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// `BgGndSoulmeiro_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        match TYPE.get(self.actor.params) {
            0 => crate::haka_objects::draw_xlu(out, OBJECT, "gSpiritTrialWebDL", rs),
            1 => crate::haka_objects::draw_xlu(out, OBJECT, "gSpiritTrialLightSourceDL", rs),
            2 => crate::gfx_draw_dlist_opa(out, OBJECT, "gSpiritTrialLightFloorDL", rs),
            _ => {}
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
