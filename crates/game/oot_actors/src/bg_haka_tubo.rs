//! `Bg_Haka_Tubo` (`ovl_Bg_Haka_Tubo/z_bg_haka_tubo.c`): the Shadow Temple's great pots, a ring of
//! blue flame at their rim: `object_haka_objects_Col_0108B8`, `DL_00FE40`, `gEffFireCircleDL`.
//!
//! The flame burns Link (4) and throws him back. An explosion inside, within 50 of its middle and
//! under 50 up, breaks it (`EffectSsBomb2`, pieces); five frames later it drops what it had:
//!
//! - **In room 12**, where three go round on a turning platform (145 from its middle, 384 binary
//!   degrees a frame): by lot, a Fire Keese, bombs, magic (large or small) or arrows; the third broken
//!   drops nine rupees instead, and the chime.
//! - **Elsewhere**: the small key of its collectible flag, a recovery heart once that's taken.
//!
//! The whole overlay is ported.
//!
//! The original's: the Shadow Temple: room 12, 0xFF (three); room 14, 1.
//!
//! Params: `collectFlag`, the whole params to read the flag, bits 0 to 5 for the key's.
//! Flags: outside room 12, reads collectible flag `collectFlag`, which the small key sets.

use eng_collision::dyna::{DPM_ROTATE, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::{NA_SE_SY_CORRECT_CHIME, NA_SE_SY_ERROR};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_hidan::{dyna_base, flame_element, target_element};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::bg_mori_hineri::NA_SE_SY_TRE_BOX_APPEAR;
use crate::en_firefly::ACTOR_EN_FIREFLY;
use crate::en_item00::*;
use crate::haka_objects::*;
use crate::obj_lift::NA_SE_EV_BOX_BREAK;

/// `ACTOR_BG_HAKA_TUBO` (`actor_table.h`: 0x00BB).
pub const ACTOR_BG_HAKA_TUBO: i16 = 0x00BB;

/// `Bg_Haka_Tubo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HAKA_TUBO, name: "Bg_Haka_Tubo", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const COLLECT_FLAG: Field = Field::whole("collectFlag", Kind::CollectibleFlag, "its small key's flag (0xFF in room 12, where it isn't read)");

/// Bg_Haka_Tubo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[COLLECT_FLAG],
    flags: &[FlagUse::new(Flag::Collectible("collectFlag")).reads().note("outside room 12: its small key is taken, a heart instead (the key, an En_Item00, sets it)")],
    todo: false,
    objects: &[ObjectNeed::new("object_firefly")],
    texts: &[],
};

/// `sPotColliderInit`: what an explosion inside it hits.
const POT_COLLIDER_INIT: ColliderCylinderInit =
    ColliderCylinderInit { base: TARGET_BASE, info: target_element(0x0000_0008, ACELEM_ON), dim: Cylinder16 { radius: 25, height: 60, y_shift: 30, pos: [0, 0, 0] } };

/// `sFlamesColliderInit`.
const FLAMES_COLLIDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: flame_element(0x0000_0008, OCELEM_ON),
    dim: Cylinder16 { radius: 60, height: 45, y_shift: 235, pos: [0, 0, 0] },
};

const COL_POT: u8 = 0;
const COL_FLAMES: u8 = 1;

/// Room 12, the three turning pots', and the middle they go round.
pub const POTS_ROOM: i8 = 12;
const POTS_MIDDLE: (f32, f32) = (-5559.0, -1587.0);

const BAKE: &str = "Bg_Haka_Tubo/flames";
const SEG_SCROLL: u8 = 0x08;
const SEG_COLORS: u8 = 0x0C;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, fireScroll & 127, 0, 32, 64, 1, 0, (fireScroll * -15) & 0xFF, 32, 64)`.
fn scroll(fire_scroll: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, fire_scroll & 127, 0, 32, 64, 1, 0, (fire_scroll as i32).wrapping_mul(-15) as u32 & 0xFF, 32, 64)
}

/// The flames: `gEffFireCircleDL` (`Gfx_SetupDL_25Xlu`), prim (128, 128, 0, 170, 255, 255), env (0, 0,
/// 255, 255).
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_COLORS, BakeSegment::Commands(vec![(0xFA00_8080, 0x00AA_FFFF), (0xFB00_0000, 0x0000_FFFF), (0xDF00_0000, 0)])), (SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
        prelude: vec![SEG_COLORS],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFireCircleDL".into())]),
    }]
}

/// The overlay's static.
#[derive(Default)]
struct Statics {
    /// `sPotsDestroyed`.
    pots_destroyed: i32,
}

pub struct BgHakaTubo {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `dropTimer`: frames left of `BgHakaTubo_DropCollectible`; 0 while it's `BgHakaTubo_Idle`.
    pub drop_timer: i16,
    pub fire_scroll: u16,
    pub pot_collider: ColliderCylinder,
    pub flames_collider: ColliderCylinder,
}

impl BgHakaTubo {
    /// `BgHakaTubo_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "object_haka_objects_Col_0108B8", DYNA_TRANSFORM_POS | DPM_ROTATE);
        let fire_scroll = (play.rand.zero_one() * 15.0) as u16;
        play.overlay_static::<Statics>(ACTOR_BG_HAKA_TUBO).pots_destroyed = 0;
        Box::new(BgHakaTubo { actor, bg, drop_timer: 0, fire_scroll, pot_collider: ColliderCylinder::new(&POT_COLLIDER_INIT), flames_collider: ColliderCylinder::new(&FLAMES_COLLIDER_INIT) })
    }

    fn broken(&self) -> bool {
        self.drop_timer != 0
    }

    /// `BgHakaTubo_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        if self.actor.room == POTS_ROOM {
            let a = &mut self.actor;
            a.shape_rot.y = a.shape_rot.y.wrapping_add(0x180);
            let yaw = a.shape_rot.y.wrapping_sub(0x4000);
            a.world_pos.x = sin_s(yaw) * 145.0 + POTS_MIDDLE.0;
            a.world_pos.z = cos_s(yaw) * 145.0 + POTS_MIDDLE.1;
        }
        if self.flames_collider.base.at_flags & AT_HIT != 0 {
            self.flames_collider.base.at_flags &= !AT_HIT;
            actor_set_player_knockback_large_no_damage(play, 5.0, self.actor.yaw_towards_player, 5.0);
        }
        if self.pot_collider.base.ac_flags & AC_HIT != 0 {
            self.pot_collider.base.ac_flags &= !AC_HIT;
            let at = self.actor.world_pos;
            let inside = self.pot_collider.base.ac.and_then(|h| play.actors.actor(h)).is_some_and(|a| {
                let d = a.world_pos - at;
                (d.x * d.x + d.z * d.z).sqrt() < 50.0 && d.y < 50.0
            });
            if inside {
                let pos = at + Vec3::Y * 80.0;
                play.with_ss(|s| s.bomb2_spawn_layered(pos, Vec3::ZERO, Vec3::ZERO, 100, 45));
                play.sfx_source_play_sfx_at_fixed_world_pos(at, 50, NA_SE_EV_BOX_BREAK);
                play.with_ss(|s| s.hahen_spawn_burst(pos, 20.0, 0, 350, 100, 50, OBJECT_HAKA_OBJECTS, 40, Some(("gameplay_keep", "gEffFragments2DL"))));
                self.drop_timer = 5;
                self.actor.scale = Vec3::ZERO;
            }
        } else {
            self.flames_collider.update(&self.actor);
            self.pot_collider.update(&self.actor);
            play.collision_check_set_ac(&self.actor, COL_POT, &mut self.pot_collider);
            play.collision_check_set_at(&self.actor, COL_FLAMES, &mut self.flames_collider);
            play.collision_check_set_oc(&self.actor, COL_FLAMES, &mut self.flames_collider);
        }
    }

    /// An `En_Item00` thrown up out of the pot.
    fn drop_item(play: &mut PlayState, pos: Vec3, params: i16, yaw: i16) {
        if let Some(a) = item_drop_collectible(play, pos, params).and_then(|h| play.actors.actor_mut(h)) {
            a.velocity.y = 15.0;
            a.world_rot.y = yaw;
        }
    }

    /// What room 12's drop by lot (`None`: a Fire Keese).
    pub fn random_reward(rnd: f32) -> Option<i16> {
        match rnd {
            r if r < 0.2 => None,
            r if r < 0.4 => Some(ITEM00_BOMBS_A),
            r if r < 0.6 => Some(ITEM00_MAGIC_LARGE),
            r if r < 0.8 => Some(ITEM00_MAGIC_SMALL),
            _ => Some(ITEM00_ARROWS_SMALL),
        }
    }

    /// `BgHakaTubo_DropCollectible`.
    fn drop_collectible(&mut self, play: &mut PlayState) {
        self.drop_timer -= 1;
        if self.drop_timer != 0 {
            return;
        }
        let at = self.actor.world_pos;
        let pos = at + Vec3::Y * 200.0;
        let yaw = self.actor.shape_rot.y;
        let (params, sfx) = if self.actor.room == POTS_ROOM {
            let rnd = play.rand.zero_one();
            let s = play.overlay_static::<Statics>(ACTOR_BG_HAKA_TUBO);
            s.pots_destroyed += 1;
            if s.pots_destroyed == 3 {
                for i in 0..9i16 {
                    let rupee = (i % (ITEM00_RUPEE_RED - ITEM00_RUPEE_GREEN + 1)) + ITEM00_RUPEE_GREEN;
                    Self::drop_item(play, pos, rupee, yaw.wrapping_add(i.wrapping_mul(0x1C71)));
                }
                (None, NA_SE_SY_CORRECT_CHIME)
            } else if let Some(p) = Self::random_reward(rnd) {
                (Some(p), NA_SE_SY_TRE_BOX_APPEAR)
            } else {
                let _ = play.actor_spawn(ACTOR_EN_FIREFLY, at + Vec3::Y * 80.0, [0, yaw, 0], 2);
                (None, NA_SE_SY_ERROR)
            }
        } else if play.flags.get_collectible(COLLECT_FLAG.value(self.actor.params)) {
            (Some(ITEM00_RECOVERY_HEART), NA_SE_SY_TRE_BOX_APPEAR)
        } else {
            (Some((((COLLECT_FLAG.value(self.actor.params) & 0x3F) << 8) as i16) | ITEM00_SMALL_KEY), NA_SE_SY_CORRECT_CHIME)
        };
        play.audio.play_sfx_centered(sfx);
        if let Some(p) = params {
            Self::drop_item(play, pos, p, yaw);
        }
        self.actor.kill();
    }
}

impl ActorImpl for BgHakaTubo {
    actor_base!();
    dyna_base!();

    /// `BgHakaTubo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.broken() { self.drop_collectible(play) } else { self.idle(play) }
        self.fire_scroll = self.fire_scroll.wrapping_add(1);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.fire_scroll as u32];
        rs
    }

    /// `BgHakaTubo_Draw`, `BgHakaTubo_DrawFlameCircle`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.broken() {
            return;
        }
        draw_opa(out, OBJECT, "object_haka_objects_DL_00FE40", rs);
        let m = Mat4::from_translation(rs.pos + Vec3::Y * 235.0) * Mat4::from_rotation_y(binang_to_rad(rs.rot[1])) * Mat4::from_scale(Vec3::new(0.07, 0.04, 0.07));
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(rs.switches.first().copied().unwrap_or(0)));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_POT => Some(ColliderMut::Cylinder(&mut self.pot_collider)),
            COL_FLAMES => Some(ColliderMut::Cylinder(&mut self.flames_collider)),
            _ => None,
        }
    }
}
