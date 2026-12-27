//! Small pieces several modules share, which the port keeps in the actors that first needed them.

use std::sync::Arc;

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use kit_project::{Kind, Setting};
use kit_world::actor::Actor;
use kit_world::camera::f_atan2f;
use kit_world::collision_check::{
    AC_NONE, ACELEM_NONE, AT_NONE, ATELEM_NONE, COL_MATERIAL_NONE, COLSHAPE_CYLINDER, ColliderCylinderInit, ColliderElementDamageInfoACInit, ColliderElementDamageInfoAT, ColliderElementInit, ColliderInit,
    ELEM_MATERIAL_UNK0, OC1_ON, OC1_TYPE_ALL, OC2_TYPE_2, OCELEM_ON,
};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::things::Thing;

/// `ACTOR_ITEM_B_HEART` (`actor_table.h`): the heart container.
pub const ACTOR_ITEM_B_HEART: i16 = 0x005F;
/// `ACTOR_DOOR_WARP1` (`actor_table.h`): the light a beaten boss leaves.
pub const ACTOR_DOOR_WARP1: i16 = 0x005D;
/// The flash of `gEffFlash1DL`, as the pack has it.
pub const BAKE_FLASH: &str = "Demo_Effect/flash";
/// A torch's flame (`gEffFire1DL`), and the segments its scroll and colours are read through.
pub const FIRE_BAKE: &str = "En_Light/fire";
pub const SEG_FIRE_SCROLL: u8 = 0x08;
pub const SEG_FIRE_COLORS: u8 = 0x0C;

pub const NOTICED_FROM: Setting =
    Setting::new("noticed_from", Kind::Number(70.0, 1000.0, Some(350.0)), "how far off Navi notices it: 70, 100, 170, 280, 350, 700 or 1000, whichever is nearest");

/// `NOTICED_FROM`'s `targetMode` (`ATTENTION_RANGE_*`).
pub fn noticed_from(thing: &Thing) -> u8 {
    const RANGES: [(u8, f32); 7] = [(0, 70.0), (6, 100.0), (1, 170.0), (2, 280.0), (3, 350.0), (4, 700.0), (5, 1000.0)];
    let from = thing.settings.number(NOTICED_FROM.name).unwrap_or(350.0);
    RANGES.iter().min_by(|a, b| (a.1 - from).abs().total_cmp(&(b.1 - from).abs())).map_or(3, |r| r.0)
}

/// Turned otherwise than by its facing.
pub const LEANS: Setting = Setting::new("leans", Kind::Number(-180.0, 180.0, Some(0.0)), "how far its top leans forward, in degrees");
pub const ROLLS: Setting = Setting::new("rolls", Kind::Number(-180.0, 180.0, Some(0.0)), "how far it's rolled over, against the clock seen from its front, in degrees");

/// `LEANS` and `ROLLS`, as if it had been placed so.
pub fn tilt(actor: &mut Actor, thing: &Thing) {
    let angle = |s: Setting| (thing.settings.number(s.name).unwrap_or(0.0) * (65536.0 / 360.0)).round() as i32 as i16;
    let (x, z) = (angle(LEANS), angle(ROLLS));
    for r in [&mut actor.home_rot, &mut actor.world_rot, &mut actor.shape_rot, &mut actor.focus_rot] {
        r.x = x;
        r.z = z;
    }
}

/// `GET_PLAYER(play)->actor.world.pos`.
pub fn player_pos(play: &PlayState) -> Vec3 {
    play.player.and_then(|h| play.actors.actor(h)).map_or(Vec3::ZERO, |a| a.world_pos)
}

/// The fire's scroll: `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 32, 64, 1, 0, (timer * -20) & 511, 32, 128)`.
pub fn fire_scroll(timer: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, timer.wrapping_mul(20).wrapping_neg() & 511, 32, 128)
}

/// A bake's vertices: their colours and where they were loaded from, in the mesh's order
/// (what `DrawParams::vertex_colors` follows).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BakeVertices {
    pub colors: Vec<[u8; 4]>,
    pub sources: Vec<u32>,
}

impl BakeVertices {
    /// From the pack's bake `name`.
    pub fn load(play: &PlayState, name: &str) -> Option<Arc<BakeVertices>> {
        let d = play.assets.as_ref()?.pack.bake(name).map_err(|e| log::error!("Demo_Effect: bake {name}: {e:#}")).ok()?;
        let mut v = BakeVertices::default();
        for b in &d.batches {
            v.colors.extend(b.vertices.iter().map(|x| x.color));
            v.sources.extend(b.sources.iter().copied());
        }
        Some(Arc::new(v))
    }

    /// The colours with those of the vertices loaded from the array at `base` (in segment 6)
    /// replaced by `ram`'s colour words.
    pub fn with_ram(&self, base: u32, ram: &[u8]) -> Vec<[u8; 4]> {
        let base = 0x0600_0000 | base;
        self.colors
            .iter()
            .zip(self.sources.iter().copied().map(Some).chain(std::iter::repeat(None)))
            .map(|(&c, s)| match s.and_then(|s| s.checked_sub(base)).map(|o| o as usize / 16) {
                Some(i) if (i + 1) * 4 <= ram.len() => [ram[i * 4], ram[i * 4 + 1], ram[i * 4 + 2], ram[i * 4 + 3]],
                _ => c,
            })
            .collect()
    }

    /// The colour words of the array at `base`, `count` vertices, as this bake loads them (a
    /// vertex it doesn't load: zeros).
    pub fn ram_of(&self, base: u32, count: usize) -> Vec<u8> {
        let base = 0x0600_0000 | base;
        let mut ram = vec![0u8; count * 4];
        for (&c, &s) in self.colors.iter().zip(&self.sources) {
            if let Some(i) = s.checked_sub(base).map(|o| o as usize / 16)
                && i < count
            {
                ram[i * 4..i * 4 + 4].copy_from_slice(&c);
            }
        }
        ram
    }
}

/// `Math_FAcosF` (`math64.c`): `M_PI / 2 - Math_FAsinF(x)`, `Math_FAsinF(x)` being
/// `Math_FAtan2F(x, sqrtf(1 - x²))`.
pub fn f_acosf(x: f32) -> f32 {
    std::f32::consts::FRAC_PI_2 - f_atan2f(x, (1.0 - x * x).sqrt())
}

/// `Actor_IsFacingAndNearPlayer` (`z_actor.c`).
pub fn actor_is_facing_and_near_player(actor: &Actor, range: f32, max_angle: i16) -> bool {
    let yaw_diff = actor.yaw_towards_player.wrapping_sub(actor.shape_rot.y);
    if (yaw_diff as i32).abs() < max_angle as i32 {
        let d = (actor.xz_dist_to_player * actor.xz_dist_to_player + actor.y_dist_to_player * actor.y_dist_to_player).sqrt();
        if d < range {
            return true;
        }
    }
    false
}

/// `ActorImpl`'s accessors for a struct with `actor`, its module's `PROFILE` its name.
macro_rules! actor_base {
    () => {
        fn name(&self) -> &'static str {
            PROFILE.name
        }
        fn base(&self) -> &Actor {
            &self.actor
        }
        fn base_mut(&mut self) -> &mut Actor {
            &mut self.actor
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}
pub(crate) use actor_base;

/// `DynaPolyActor`'s: gone from the collision with the actor, and found by its bg id.
macro_rules! dyna_base {
    () => {
        /// `DynaPoly_DeleteBgActor` (the colliders: nothing to free).
        fn destroy(&mut self, play: &mut PlayState) {
            play.col.dyna.delete_bg_actor(self.bg);
        }
        fn dyna_bg_id(&self) -> Option<u16> {
            (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
        }
    };
}
pub(crate) use dyna_base;

/// The actor as DynaPoly reads it.
pub fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

/// `DynaPoly_SetBgActor` of `object`'s `collision`, with `DynaPolyActor_Init`'s `transform_flags`.
pub fn set_bg_actor(play: &mut PlayState, actor: &Actor, object: &str, collision: &str, transform_flags: u32) -> u16 {
    let header = play.assets.as_ref().map(|a| a.pack.collision(&keys::collision(object, collision)));
    match header {
        Some(Ok(h)) => play.col.dyna.set_bg_actor(Arc::new(h), source(actor), transform_flags),
        Some(Err(e)) => {
            log::error!("{object} {collision}: {e:#}");
            BG_ACTOR_MAX
        }
        None => BG_ACTOR_MAX,
    }
}

/// `Gfx_DrawDListOpa`: `file`'s display list `symbol` (baked with `Gfx_SetupDL_25Opa` in the pack) at
/// `Actor_Draw`'s model matrix.
pub fn gfx_draw_dlist_opa(out: &mut DrawOut, file: &str, symbol: &str, rs: &RenderState) {
    out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(file, symbol)), actor_draw_matrix(rs)));
}

/// Something Link bumps into and no more: its radius and height.
pub(crate) const fn bump(radius: i16, height: i16) -> ColliderCylinderInit {
    ColliderCylinderInit {
        base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_NONE,
            oc_elem_flags: OCELEM_ON,
        },
        dim: Cylinder16 { radius, height, y_shift: 0, pos: [0; 3] },
    }
}

/// The songs somebody can be played, in the order of `OCARINA_ACTION_CHECK_*`; first none.
pub const SONGS: &[&str] = &[
    "nothing",
    "minuet_of_forest",
    "bolero_of_fire",
    "serenade_of_water",
    "requiem_of_spirit",
    "nocturne_of_shadow",
    "prelude_of_light",
    "sarias_song",
    "eponas_song",
    "zeldas_lullaby",
    "suns_song",
    "song_of_time",
    "song_of_storms",
];
