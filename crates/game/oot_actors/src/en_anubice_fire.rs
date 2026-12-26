//! En_Anubice_Fire (`ovl_En_Anubice_Fire`): the fireball an Anubis throws.
//!
//! It flies 15 a frame the way it's spawned, growing to 2, spinning, sparkling, with five more trailing
//! it, and dies away after 30 frames. It hits for 4, with fire. Off a shield it bursts; off the **Mirror
//! Shield** it goes back (its height halved) as Link's own hit for another 30 frames. Within 30 of a wall
//! it bursts too: 20 sparkles every other frame, six times, a trailing ball gone each time.
//!
//! **@bug (game)**: Link's own ball then hits as a Deku Stick (`DMG_DEKU_STICK`), which only knocks an
//! Anubis back; the trail's turns are binary angles taken as radians (`Matrix_RotateZ` of `rot.z + i *
//! 1000.0f`).
//!
//! Params: `params` whole, 1 once it's Link's (0 as spawned).
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::approach_f;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_IT_SHIELD_REFLECT_SW, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::PlayExt;
use crate::bg_mori::actor_base;
use crate::en_anubice::{OBJECT, binang_to_rad};

/// `ACTOR_EN_ANUBICE_FIRE` (`actor_table.h`: 0x00E1).
pub const ACTOR_EN_ANUBICE_FIRE: i16 = 0x00E1;

/// `enemybank_table.h`.
pub const NA_SE_EN_ANUBIS_FIRE: u16 = 0x399C;
pub const NA_SE_EN_ANUBIS_FIREBOMB: u16 = 0x399D;
/// `DMG_DEKU_STICK`.
const DMG_DEKU_STICK: u32 = 1 << 1;
/// `PLAYER_SHIELD_MIRROR`.
const PLAYER_SHIELD_MIRROR: u8 = 3;

/// `En_Anubice_Fire_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_ANUBICE_FIRE, name: "En_Anubice_Fire", category: ACTORCAT_ENEMY, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const REFLECTED: Field = Field::whole("params", Kind::Named(&[(0, "the Anubis's"), (1, "Link's, off the Mirror Shield")]), "whose it is");

/// En_Anubice_Fire's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[REFLECTED], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_FIRE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 0, height: 0, y_shift: 0, pos: [0, 0, 0] },
};

const PRIM_COLOR: [u8; 4] = [255, 255, 0, 255];
const ENV_COLOR: [u8; 4] = [255, 0, 0, 255];

/// `gAnubiceFireAttackDL` with `D_809B3270[0]` (the only one of its textures drawn) and its colours.
pub const BAKE: &str = "En_Anubice_Fire/ball";
const SEG_TEX: u8 = 0x08;
const SEG_COLOR: u8 = 0x0E;

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![
            (SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: "gDust4Tex".into() }),
            // gDPSetPrimColor(0, 0, 255, 255, 0, 255), gDPSetEnvColor(255, 0, 0, 0), gSPEndDisplayList.
            (SEG_COLOR, BakeSegment::Commands(vec![(0xFA00_0000, 0xFFFF_00FF), (0xFB00_0000, 0xFF00_0000), (0xDF00_0000, 0)])),
        ],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gAnubiceFireAttackDL".into())]),
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_809B26EC`: its velocity from its turn.
    Start,
    /// `func_809B27D8`.
    Fly,
    /// `func_809B2B48`.
    Burst,
}

pub struct EnAnubiceFire {
    pub actor: Actor,
    pub action: Action,
    pub collider: ColliderCylinder,
    /// `scale`, stepping to `unk_154`.
    pub scale: f32,
    pub target_scale: f32,
    /// `unk_15A`: the frames it lasts.
    pub timer: i16,
    /// `unk_15C`: to the next burst.
    pub burst_timer: i16,
    /// `unk_15E`: the bursts, and the first ball drawn.
    pub bursts: i16,
    /// `unk_160`: where it was.
    pub trail: [Vec3; 6],
}

impl EnAnubiceFire {
    /// `EnAnubiceFire_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        let trail = [actor.world_pos; 6];
        Box::new(EnAnubiceFire { actor, action: Action::Start, collider: ColliderCylinder::new(&CYLINDER_INIT), scale: 0.0, target_scale: 2.0, timer: 30, burst_timer: 0, bursts: 0, trail })
    }

    /// `func_809B26EC`.
    fn start(&mut self) {
        let r = self.actor.world_rot;
        let m = Mat4::from_rotation_y(binang_to_rad(r.y as f32)) * Mat4::from_rotation_x(binang_to_rad(r.x as f32));
        self.actor.velocity = m.transform_vector3(Vec3::new(0.0, 0.0, 15.0));
        self.action = Action::Fly;
        self.actor.world_rot = Rot { x: 0, y: 0, z: 0 };
    }

    /// It stops and bursts.
    fn burst_from(&mut self, play: &mut PlayState) {
        self.actor.velocity = Vec3::ZERO;
        audio_play_actor_sfx2(play, NA_SE_EN_ANUBIS_FIREBOMB);
        self.action = Action::Burst;
    }

    /// `func_809B27D8`.
    fn fly(&mut self, play: &mut PlayState) {
        self.actor.world_rot.z = self.actor.world_rot.z.wrapping_add(5000);
        if self.timer == 0 {
            self.target_scale = 0.0;
        }
        approach_f(&mut self.scale, self.target_scale, 0.2, 0.4);
        if self.timer == 0 && self.scale < 0.1 {
            self.actor.kill();
        } else if REFLECTED.get(self.actor.params) == 0 && self.collider.base.at_flags & AT_BOUNCED != 0 {
            // Player_HasMirrorShieldEquipped.
            if play.player().current_shield == PLAYER_SHIELD_MIRROR {
                audio_play_actor_sfx2(play, NA_SE_IT_SHIELD_REFLECT_SW);
                self.collider.base.at_flags &= !(AT_HIT | AT_BOUNCED | AT_TYPE_ENEMY);
                self.collider.base.at_flags |= AT_TYPE_PLAYER;
                self.collider.info.at_dmg_info.dmg_flags = DMG_DEKU_STICK;
                self.timer = 30;
                self.actor.params = 1; // schema: Link's now.
                self.actor.velocity *= Vec3::new(-1.0, -0.5, -1.0);
            } else {
                self.timer = 0;
                let at = self.actor.world_pos;
                play.with_ss(|ss| ss.bomb2_spawn_layered(at, Vec3::ZERO, Vec3::ZERO, 10, 5));
                self.burst_from(play);
            }
        } else if self.scale >= 0.4 {
            let at = self.actor.world_pos;
            for _ in 0..10 {
                let x = at.x + (play.rand.zero_one() - 0.5) * (self.scale * 20.0);
                let y = at.y + (play.rand.zero_one() - 0.5) * (self.scale * 20.0);
                play.with_ss(|ss| ss.kirakira_spawn_dispersed(Vec3::new(x, y, at.z), Vec3::ZERO, Vec3::ZERO, PRIM_COLOR, ENV_COLOR, 1000, 10));
            }
            audio_play_actor_sfx2(play, NA_SE_EN_ANUBIS_FIRE - SFX_FLAG);
        }
    }

    /// `func_809B2B48`.
    fn burst(&mut self, play: &mut PlayState) {
        if self.burst_timer != 0 {
            return;
        }
        let at = self.actor.world_pos;
        for _ in 0..20 {
            let x = play.rand.centered_float(8.0);
            let y = play.rand.centered_float(2.0);
            let z = play.rand.centered_float(8.0);
            play.with_ss(|ss| ss.kirakira_spawn_dispersed(at, Vec3::ZERO, Vec3::new(x, y, z), PRIM_COLOR, ENV_COLOR, 2000, 10));
        }
        self.burst_timer = 2;
        self.bursts += 1;
        if self.bursts >= 6 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnAnubiceFire {
    actor_base!();

    /// `EnAnubiceFire_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.scale = Vec3::splat(self.scale);
        match self.action {
            Action::Start => self.start(),
            Action::Fly => self.fly(play),
            Action::Burst => self.burst(play),
        }
        self.actor.update_pos();
        self.trail[0] = self.actor.world_pos;
        for i in (0..5).rev() {
            self.trail[i + 1] = self.trail[i];
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.burst_timer != 0 {
            self.burst_timer -= 1;
        }
        self.actor.update_bg_check_info(&play.col, 5.0, 5.0, 10.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        if self.scale >= 0.6 && self.action != Action::Burst {
            self.collider.dim.radius = (self.scale * 15.0 + 5.0) as i16;
            self.collider.dim.height = (self.scale * 15.0 + 5.0) as i16;
            self.collider.dim.y_shift = (self.scale * -0.75 + -15.0) as i16;
            if self.timer != 0 {
                self.collider.update(&self.actor);
                play.collision_check_set_at(&self.actor, 0, &mut self.collider);
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
            if play.col.sph_vs_first_poly(self.actor.world_pos, 30.0) {
                self.burst_from(play);
            }
        }
    }

    /// `EnAnubiceFire_Draw`: the balls from `bursts` on, each 0.2 smaller than the one before.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        for i in self.bursts.max(0) as usize..6 {
            let scale = (self.actor.scale.x - i as f32 * 0.2).max(0.0);
            if scale >= 0.1 {
                let m = Mat4::from_translation(self.trail[i]) * Mat4::from_scale(Vec3::splat(scale));
                let spin = self.actor.world_rot.z as f32 + i as f32 * 1000.0;
                out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(BAKE)), oot_game::draw::replace_rotation(m, view.billboard) * Mat4::from_rotation_z(spin)));
            }
            if self.scale < 0.1 {
                break;
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
