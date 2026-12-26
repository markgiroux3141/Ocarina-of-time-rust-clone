//! `En_Tubo_Trap` (`ovl_En_Tubo_Trap/z_en_tubo_trap.c`): the flying pot: it looks like the dungeons'
//! pot (`gPotDL`) till Link comes near, then it's up off the floor and at him.
//!
//! The original places it in the Ice Cavern (room 3, one: 0x00EC, a heart), the Spirit Temple (14:
//! rooms 0, 3, 5, 15 and 25), the Shadow Temple (3: rooms 0 and 20), the Bottom of the Well (3: room
//! 6), and in a test scene (`SCENE_SASATEST`).
//!
//! - **Waiting** (`EnTuboTrap_WaitForProximity`): Link within 200 and not below it, it becomes an
//!   enemy that can be locked on to.
//! - **Rising** (`EnTuboTrap_Levitate`), spinning, 3 a frame at the most, to 40 (an adult) or 30 (a
//!   child) above his feet, or above its own place if that's higher.
//! - **Flying** (`EnTuboTrap_Fly`) at 10 at where he was, falling once it's 240 from its place.
//! - **Broken** (`EnTuboTrap_HandleImpact`) on his shield, by any blow, on him (4 damage), on a wall
//!   or the floor, or deeper than 15 in water: 15 pieces (`EffectSsKakera`), dust or a splash, and
//!   its drop. (Only while it flies: before that blows do nothing.)
//!
//! The whole overlay is ported (its `BREG(2)` prints aside).
//!
//! Params: `dropType` bits 6 to 15 (the collectible dropped as it breaks, `ITEM00_*`; 0x1A and up
//! none); `collectibleFlag` bits 0 to 5, the drop's.
//! Flags: none itself; the `En_Item00` it drops reads and sets collectible flag bits 0 to 5.

use eng_collision::math3d::Cylinder16;
use eng_math::{approach_f, cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BOMB_DROP_WATER, NA_SE_EV_EXPLOSION, NA_SE_IT_SHIELD_REFLECT_SW, NA_SE_PL_BODY_HIT};
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::obj_roomtimer::actor_change_category;
use crate::obj_tsubo::NA_SE_EV_POT_BROKEN;

/// `ACTOR_EN_TUBO_TRAP` (`actor_table.h`: 0x011D).
pub const ACTOR_EN_TUBO_TRAP: i16 = 0x011D;
/// `OBJECT_GAMEPLAY_DANGEON_KEEP` (`object_table.h`: 0x0003).
const OBJECT_GAMEPLAY_DANGEON_KEEP: i16 = 0x0003;
pub const OBJECT: &str = "gameplay_dangeon_keep";
/// The pot, and a piece of it.
pub const POT_DL: &str = "gPotDL";
pub const POT_FRAGMENT_DL: &str = "gPotFragmentDL";

/// `En_Tubo_Trap_Profile`: `ACTORCAT_PROP`, always updating.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_TUBO_TRAP, name: "En_Tubo_Trap", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `PARAMS_GET_U(params, 6, 10)`: the drop.
pub const DROP_TYPE: Field = Field::params("dropType", 6, 10, Kind::Drop, "the collectible it drops as it breaks (0x1A and up: none)");
/// `PARAMS_GET_U(params, 0, 6)`: the drop's collectible flag.
pub const COLLECTIBLE_FLAG: Field = Field::params("collectibleFlag", 0, 6, Kind::CollectibleFlag, "the drop's collectible flag");

/// En_Tubo_Trap's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[COLLECTIBLE_FLAG, DROP_TYPE],
    flags: &[FlagUse::new(Flag::Collectible("collectibleFlag")).reads().sets().indirect("by the En_Item00 it drops")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `ITEM00_MAX` (`z_en_item00.h`: 0x1A).
const ITEM00_MAX: i16 = 0x1A;
/// `NA_SE_EV_POT_MOVE_START` (`environmentbank_table.h`: 0x28C4).
pub const NA_SE_EV_POT_MOVE_START: u16 = 0x28C4;
/// `NA_SE_EN_TUBOOCK_FLY` (`enemybank_table.h`: 0x3837).
pub const NA_SE_EN_TUBOOCK_FLY: u16 = 0x3837;

/// `sCylinderInit`: hurts Link for 4, broken by anything of his; 9 by 23.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 9, height: 23, y_shift: 0, pos: [0, 0, 0] },
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnTuboTrap_WaitForProximity`.
    WaitForProximity,
    /// `EnTuboTrap_Levitate`.
    Levitate,
    /// `EnTuboTrap_Fly`.
    Fly,
}

pub struct EnTuboTrap {
    pub actor: Actor,
    pub action: Action,
    /// How high it rises.
    pub target_y: f32,
    /// Where it rose from.
    pub origin_pos: Vec3,
    pub collider: ColliderCylinder,
}

impl EnTuboTrap {
    /// `EnTuboTrap_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 2.0);
        actor.scale = Vec3::splat(0.1);
        Box::new(EnTuboTrap { actor, action: Action::WaitForProximity, target_y: 0.0, origin_pos: Vec3::ZERO, collider: ColliderCylinder::new(&CYLINDER_INIT) })
    }

    /// `EnTuboTrap_DropCollectible`.
    fn drop_collectible(&self, play: &mut PlayState) {
        let drop_type = DROP_TYPE.get(self.actor.params);
        if (0..ITEM00_MAX).contains(&drop_type) {
            crate::en_item00::item_drop_collectible(play, self.actor.world_pos, drop_type | (COLLECTIBLE_FLAG.get(self.actor.params) << 8));
        }
    }

    /// The 15 pieces both kinds of breaking throw out, `spread` of their place as their speed, up to
    /// `rise` and 2 up; `size` takes a random number to `EffectSsKakera_Spawn`'s `arg5`.
    #[allow(clippy::too_many_arguments)]
    fn spawn_fragments(&self, play: &mut PlayState, spread: f32, rise: f32, gravity: i16, size: impl Fn(f32) -> i16, arg67: i16, life: i32) {
        let actor_pos = self.actor.world_pos;
        play.with_ss(|ss| {
            let mut var: i16 = 0;
            for _ in 0..15 {
                let (sin, cos) = (sin_s(var), cos_s(var));
                let mut pos = Vec3::new(sin * 8.0, (ss.rand.zero_one() * 5.0) + 2.0, cos * 8.0);
                let velocity = Vec3::new(pos.x * spread, (ss.rand.zero_one() * rise) + 2.0, pos.z * spread);
                pos += actor_pos;
                let arg5 = size(ss.rand.zero_one());
                let scale = ((ss.rand.zero_one() * 65.0) + 15.0) as i16;
                ss.kakera_spawn(pos, velocity, actor_pos, gravity, arg5, arg67, arg67, 0, scale, 0, 32, life, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_DANGEON_KEEP, Some((OBJECT, POT_FRAGMENT_DL)));
                var = var.wrapping_add(20000);
            }
        });
    }

    /// `EnTuboTrap_SpawnEffectsOnLand`: the pieces, and dust.
    fn spawn_effects_on_land(&self, play: &mut PlayState) {
        let size = |rand: f32| {
            if rand < 0.2 {
                96
            } else if rand < 0.6 {
                64
            } else {
                32
            }
        };
        self.spawn_fragments(play, 0.23, 5.0, -240, size, 10, 60);
        func_80033480(play, self.actor.world_pos, 30.0, 4, 20, 50, 0);
    }

    /// `EnTuboTrap_SpawnEffectsInWater`: a splash on the surface, and the pieces, slower.
    fn spawn_effects_in_water(&self, play: &mut PlayState) {
        let mut pos = self.actor.world_pos;
        pos.y += self.actor.y_dist_to_water;
        play.with_ss(|s| s.g_splash_spawn(pos, None, None, 0, 400));
        self.spawn_fragments(play, 0.20, 4.0, -180, |rand| if rand < 0.2 { 64 } else { 32 }, 30, 70);
    }

    /// Broken on land: the pieces, and `sfx` where it is.
    fn break_on_land(&mut self, play: &mut PlayState, sfx: &[u16]) {
        self.spawn_effects_on_land(play);
        for &id in sfx {
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, id);
        }
    }

    /// `EnTuboTrap_HandleImpact`.
    fn handle_impact(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_WATER != 0 && self.actor.y_dist_to_water > 15.0 {
            self.spawn_effects_in_water(play);
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EV_BOMB_DROP_WATER);
        } else if self.collider.base.at_flags & AT_BOUNCED != 0 {
            self.collider.base.at_flags &= !AT_BOUNCED;
            self.break_on_land(play, &[NA_SE_IT_SHIELD_REFLECT_SW, NA_SE_EV_POT_BROKEN]);
        } else if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            self.break_on_land(play, &[NA_SE_EV_EXPLOSION, NA_SE_EV_POT_BROKEN]);
        } else {
            let mut hit_player = false;
            if self.collider.base.at_flags & AT_HIT != 0 {
                self.collider.base.at_flags &= !AT_HIT;
                hit_player = self.collider.base.at.is_some() && self.collider.base.at == play.player;
            }
            if hit_player {
                self.break_on_land(play, &[NA_SE_EV_POT_BROKEN]);
                if let Some(at) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos) {
                    play.sfx_source_play_sfx_at_fixed_world_pos(at, 40, NA_SE_PL_BODY_HIT);
                }
            } else if self.actor.bg_check_flags & (BGCHECKFLAG_WALL | BGCHECKFLAG_GROUND) != 0 {
                self.break_on_land(play, &[NA_SE_EV_POT_BROKEN]);
            } else {
                return;
            }
        }
        self.drop_collectible(play);
        self.actor.kill();
    }

    /// `EnTuboTrap_WaitForProximity`.
    fn wait_for_proximity(&mut self, play: &mut PlayState) {
        let Some(player_y) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos.y) else { return };
        if self.actor.xz_dist_to_player < 200.0 && self.actor.world_pos.y <= player_y {
            actor_change_category(play, &mut self.actor, ACTORCAT_ENEMY);
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            // linkAge: 0 an adult, 1 a child.
            let link_age = if play.save.adult { 0.0 } else { 1.0 };
            let target_height = 40.0 + -10.0 * link_age;
            self.target_y = player_y + target_height;
            if self.target_y < self.actor.world_pos.y {
                self.target_y = self.actor.world_pos.y + target_height;
            }
            self.origin_pos = self.actor.world_pos;
            audio_play_actor_sfx2(play, NA_SE_EV_POT_MOVE_START);
            self.action = Action::Levitate;
        }
    }

    /// `EnTuboTrap_Levitate`.
    fn levitate(&mut self) {
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(5000);
        approach_f(&mut self.actor.world_pos.y, self.target_y, 0.8, 3.0);
        if (self.actor.world_pos.y - self.target_y).abs() < 10.0 {
            self.actor.speed_xz = 10.0;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.action = Action::Fly;
        }
    }

    /// `EnTuboTrap_Fly`.
    fn fly(&mut self, play: &mut PlayState) {
        let d = self.origin_pos - self.actor.world_pos;
        audio_play_actor_sfx2(play, NA_SE_EN_TUBOOCK_FLY - oot_game::audio::sfx::SFX_FLAG);
        if 240.0 < d.length() {
            approach_f(&mut self.actor.gravity, -3.0, 0.2, 0.5);
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(5000);
        self.handle_impact(play);
    }
}

impl ActorImpl for EnTuboTrap {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnTuboTrap_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForProximity => self.wait_for_proximity(play),
            Action::Levitate => self.levitate(),
            Action::Fly => self.fly(play),
        }
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
        self.actor.update_bg_check_info(&play.col, 10.0, 10.0, 20.0, flags);
        self.actor.set_focus(0.0);
        self.collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }

    /// `EnTuboTrap_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, POT_DL, rs);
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
