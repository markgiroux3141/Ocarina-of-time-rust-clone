//! `En_Nutsball` (`ovl_En_Nutsball/z_en_nutsball.c`): the Deku Scrubs' nut, fired straight
//! ahead at 10. `params` is the scrub's kind (`EnNutsballType`), which picks the object it waits
//! for and the nut's display list: 0 `En_Dekunuts`, 1 `En_Hintnuts`, 2 `En_Shopnuts`, 3 `En_Dns`,
//! 4 `En_Dnk`.
//!
//! - **Waiting** (`EnNutsball_WaitForObject`) for its object to load; then it shows and flies.
//! - **Flying** (`EnNutsball_Projectile`): straight for 30 frames, then falling (gravity -1),
//!   spinning on its face (`home.rot.z`, by 0x2AA8 a frame). Hitting a wall or the floor, or its
//!   collider touching anything (AT, AC or OC), it breaks: a burst of fragments
//!   (`EffectSsHahen_SpawnBurst`) and `NA_SE_EN_OCTAROCK_ROCK`. After 330 frames in the air it's
//!   gone.
//! - **Deflected**: with Link's Deku Shield (or the adult's Hylian Shield) up, a nut whose
//!   attack bounced off it (`AT_HIT`, `AT_TYPE_ENEMY` and `AT_BOUNCED`: the shield is `AC_HARD`)
//!   turns around, flying back the way the shield faces (`shieldMf`'s yaw + 0x8000) as Link's
//!   attack (`AT_TYPE_PLAYER`, `DMG_DEKU_STICK`), for another 30 frames before falling.
//!
//! The whole overlay is ported. The circle shadow (13) is the shape's (`ActorShape_Init`'s, drawn
//! by `Actor_Draw` once its draw is set).
//!
//! Params: `type` the whole params (`NUTSBALL_GET_TYPE`, `EnNutsballType`: 0 `En_Dekunuts`'s, 1
//! `En_Hintnuts`'s, 2 `En_Shopnuts`'s, 3 `En_Dns`'s (spawned by none), 4 `En_Dnt_Nomal`'s
//! (`object_dnk`)), set by the scrub that spawns it; it indexes `sObjectIds` and `sDLists`.
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::{Mat4, Vec3};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, PLAYER_STATE1_28, PLAYER_STATE1_29, PLAYER_STATE1_DEAD, PLAYER_STATE1_TALKING};
use kit_world::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use kit_world::audio::sfx::NA_SE_EN_OCTAROCK_ROCK;
use kit_world::collision_check::*;
use kit_world::effect::hahen::HAHEN_OBJECT_DEFAULT;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

/// `ACTOR_EN_NUTSBALL` (`actor_table.h`).
pub const ACTOR_EN_NUTSBALL: i16 = 0x0193;

/// `En_Nutsball_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_NUTSBALL, name: "En_Nutsball", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// `NUTSBALL_GET_TYPE(thisx)`: `(thisx)->params`, the scrub that fired it.
pub const TYPE: Field = Field::whole(
    "type",
    Kind::Named(&[
        (0, "EN_NUTSBALL_TYPE_DEKUNUTS"),
        (1, "EN_NUTSBALL_TYPE_HINTNUTS"),
        (2, "EN_NUTSBALL_TYPE_SHOPNUTS"),
        (3, "EN_NUTSBALL_TYPE_DNS"),
        (4, "EN_NUTSBALL_TYPE_DNK"),
    ]),
    "the scrub that fired it: its object and its nut",
);

/// En_Nutsball's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    // `sObjectIds[type]`: the scrub's own object, for the nut's list; without it the nut is
    // killed at once
    objects: &[
        ObjectNeed::new("object_dekunuts").when("type", &[0]).note("a Deku Scrub's nut"),
        ObjectNeed::new("object_hintnuts").when("type", &[1]).note("a hint scrub's nut"),
        ObjectNeed::new("object_shopnuts").when("type", &[2]).note("a business scrub's nut"),
        ObjectNeed::new("object_dns").when("type", &[3]).note("object_dns's nut (no scrub fires it)"),
        ObjectNeed::new("object_dnk").when("type", &[4]).note("the Lost Woods target game scrub's (En_Dnt_Nomal)"),
    ],
    texts: &[],
};

/// `EnNutsballType`.
pub const EN_NUTSBALL_TYPE_DEKUNUTS: i16 = 0;
pub const EN_NUTSBALL_TYPE_HINTNUTS: i16 = 1;
pub const EN_NUTSBALL_TYPE_SHOPNUTS: i16 = 2;
pub const EN_NUTSBALL_TYPE_DNS: i16 = 3;
pub const EN_NUTSBALL_TYPE_DNK: i16 = 4;

/// `sObjectIds`: `OBJECT_DEKUNUTS`, `OBJECT_HINTNUTS`, `OBJECT_SHOPNUTS`, `OBJECT_DNS`,
/// `OBJECT_DNK` (`object_table.h`).
pub const OBJECT_IDS: [i16; 5] = [0x004A, 0x0164, 0x0168, 0x0171, 0x0172];
const OBJECT_FILES: [&str; 5] = ["object_dekunuts", "object_hintnuts", "object_shopnuts", "object_dns", "object_dnk"];
/// `sDLists`.
const DLISTS: [&str; 5] = ["gDekuNutsDekuNutDL", "gHintNutsNutDL", "gBusinessScrubDekuNutDL", "gDntJijiNutDL", "gDntStageNutDL"];

/// `PLAYER_SHIELD_DEKU`, `PLAYER_SHIELD_HYLIAN` (`player.h`).
const PLAYER_SHIELD_DEKU: u8 = 1;
const PLAYER_SHIELD_HYLIAN: u8 = 2;
/// `DMG_DEKU_STICK` (`collision_check.h`).
const DMG_DEKU_STICK: u32 = 1 << 1;

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_2,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_WOOD,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 13, height: 13, y_shift: 0, pos: [0; 3] },
};

/// A scrub at `from`, turned `rot`, spits a nut that costs Link `hurts` sixteenths of a heart. `kind`: an
/// `EnNutsballType`. Whether it did.
pub fn spit(play: &mut PlayState, from: Vec3, rot: Rot, kind: i16, hurts: u8) -> bool {
    let pos = Vec3::new(from.x + (sin_s(rot.y) * 23.0), from.y + 12.0, from.z + (cos_s(rot.y) * 23.0));
    let Ok(h) = play.actor_spawn(ACTOR_EN_NUTSBALL, pos, [rot.x, rot.y, rot.z], kind) else { return false };
    if let Some(n) = play.actors.get_mut(h).and_then(|n| n.as_any_mut().downcast_mut::<EnNutsball>()) {
        n.collider.info.at_dmg_info.damage = hurts;
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForObject,
    Projectile,
}

pub struct EnNutsball {
    pub actor: Actor,
    pub action: Action,
    /// `requiredObjectSlot`.
    pub required_object_slot: Option<usize>,
    pub timer: i16,
    pub collider: ColliderCylinder,
    /// Drawn (`actor.draw` set once the object is in).
    pub visible: bool,
}

impl EnNutsball {
    fn kind(&self) -> usize {
        (TYPE.get(self.actor.params) as usize).min(4)
    }

    /// `EnNutsball_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(400.0, kit_world::shadow::ShadowDraw::Circle, 13.0);
        let collider = ColliderCylinder::new(&CYLINDER_INIT);
        let kind = (TYPE.get(actor.params) as usize).min(4);
        let required_object_slot = play.object_ctx.get_index(OBJECT_IDS[kind]);
        if required_object_slot.is_none() {
            actor.kill();
        }
        Box::new(EnNutsball { actor, action: Action::WaitForObject, required_object_slot, timer: 0, collider, visible: false })
    }

    /// `EnNutsball_WaitForObject`.
    fn wait_for_object(&mut self, play: &mut PlayState) {
        if let Some(slot) = self.required_object_slot
            && play.object_ctx.is_loaded(slot)
        {
            self.actor.obj_bank_index = Some(slot);
            self.visible = true;
            self.actor.shape_rot.y = 0;
            self.timer = 30;
            self.action = Action::Projectile;
            self.actor.speed_xz = 10.0;
        }
    }

    /// `EnNutsball_Projectile`.
    fn projectile(&mut self, play: &mut PlayState) {
        let player = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).map(|p| (p.current_shield(), p.adult(), p.shield_mf()));
        self.timer = self.timer.wrapping_sub(1);
        if self.timer == 0 {
            self.actor.gravity = -1.0;
        }
        self.actor.home_rot.z = self.actor.home_rot.z.wrapping_add(0x2AA8);
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0
            || self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0
            || self.collider.base.at_flags & AT_HIT != 0
            || self.collider.base.ac_flags & AC_HIT != 0
            || self.collider.base.oc_flags1 & OC1_HIT != 0
        {
            // Link's shield reflects it: the Deku Shield, or the Hylian Shield as an adult.
            if let Some((shield, adult, shield_mf)) = player
                && (shield == PLAYER_SHIELD_DEKU || (shield == PLAYER_SHIELD_HYLIAN && adult))
                && self.collider.base.at_flags & AT_HIT != 0
                && self.collider.base.at_flags & AT_TYPE_ENEMY != 0
                && self.collider.base.at_flags & AT_BOUNCED != 0
            {
                self.collider.base.at_flags &= !AT_TYPE_ENEMY & !AT_BOUNCED & !AT_HIT;
                self.collider.base.at_flags |= AT_TYPE_PLAYER;
                self.collider.info.at_dmg_info.dmg_flags = DMG_DEKU_STICK;
                let shield_rot = shield_mf.to_yxz_rot_s(false);
                self.actor.world_rot.y = shield_rot[1].wrapping_add(-0x8000i16);
                self.timer = 30;
                return;
            }
            let impact_pos = Vec3::new(self.actor.world_pos.x, self.actor.world_pos.y + 4.0, self.actor.world_pos.z);
            play.with_ss(|s| s.hahen_spawn_burst(impact_pos, 6.0, 0, 7, 3, 15, HAHEN_OBJECT_DEFAULT, 10, None));
            let pos = self.actor.world_pos;
            play.sfx_source_play_sfx_at_fixed_world_pos(pos, 20, NA_SE_EN_OCTAROCK_ROCK);
            self.actor.kill();
        } else if self.timer == -300 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnNutsball {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnNutsball_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let state1 = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).map(|p| p.state_flags1()).unwrap_or(0);
        if state1 & (PLAYER_STATE1_TALKING | PLAYER_STATE1_DEAD | PLAYER_STATE1_28 | PLAYER_STATE1_29) == 0 || self.action == Action::WaitForObject {
            match self.action {
                Action::WaitForObject => self.wait_for_object(play),
                Action::Projectile => self.projectile(play),
            }
            self.actor.move_forward();
            let (r, h) = (CYLINDER_INIT.dim.radius as f32, CYLINDER_INIT.dim.height as f32);
            self.actor.update_bg_check_info(&play.col, 10.0, r, h, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            self.collider.update(&self.actor);
            self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.angles = vec![self.actor.home_rot.z];
        // The shape's shadow: none while draw is NULL (Actor_Draw isn't called).
        if !self.visible {
            rs.shadow = None;
        }
        rs
    }
    /// `EnNutsball_Draw`: the nut facing the camera (`billboardMtxF`), turned by `home.rot.z`
    /// (`* 9.58738e-05`: binary angle to radians).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.visible {
            return;
        }
        let rot_z = rs.angles.first().copied().unwrap_or(0) as f32 * 9.58738e-05;
        let m = actor_draw_matrix(rs) * play.billboard_mtx() * Mat4::from_rotation_z(rot_z);
        let k = self.kind();
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT_FILES[k], DLISTS[k])), m));
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
