//! Torches: `Obj_Syokudai` (`ovl_Obj_Syokudai/z_obj_syokudai.c`), with their flame, its point light and
//! the crackle (`NA_SE_EV_TORCH`).
//!
//! Fire (Din's Fire, a fire arrow: `DMG_FIRE` on the flame's collider) or a burning Deku Stick lights
//! one, and a lit one lights a stick held to its flame (Player's `unk_860` 210, or back up to 200 while
//! it burns) and an arrow shot through it. Under water deeper than 52 it goes out.
//!
//! The original's types come down to settings:
//! - **golden**, lit by their switch flag: `"by_fire": false, "lit_when": ..`. Lit so, the camera looks
//!   at it; when that stops it burns out over 20 frames.
//! - **timed**, lit for a while, and for good once a number of them burn at once: `lasts`, and the
//!   `lit_when` of each names them all (`"left.lit and right.lit"`), so that together they stay lit.
//!   The original counted the lit ones (`sLitTorchCount`) and set a switch flag.
//! - **wooden**, always lit: `"lit": true`.
//!
//! Its fact `lit` is what gates and chests ask after.

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use kit_project::{Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::sfx::{NA_SE_EV_FLAME_IGNITION, NA_SE_EV_TORCH, SFX_FLAG};
use kit_world::collision_check::*;
use kit_world::lights::{LightInfo, LightNode};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::things::{Thing, ThingKind};

use crate::player::Player;

/// `ACTOR_OBJ_SYOKUDAI` (`actor_table.h`).
pub const ACTOR_OBJ_SYOKUDAI: i16 = 0x005E;
const OBJECT: &str = "object_syokudai";

/// `ACTOR_EN_ARROW` (`actor_table.h`).
const ACTOR_EN_ARROW: i16 = 0x0016;
/// `ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER` (`actor.h`).
const ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER: u32 = 1 << 10;

const LIT: &str = "lit";
const FACTS: &[Fact] = &[Fact::new(LIT, "it's burning")];
const SETTINGS: &[Setting] = &[
    Setting::new("lit", Kind::YesNo(false), "it always burns"),
    Setting::new("by_fire", Kind::YesNo(true), "fire lights it: a burning Deku Stick, a fire arrow, Din's Fire"),
    Setting::new("lasts", Kind::Number(1.0, 600.0, None), "seconds until it goes out by itself, lit by fire"),
    Setting::new("lit_when", Kind::When, "it burns while this holds, however it was lit. Torches that name each other stay lit once they all burn"),
    Setting::new("camera", Kind::YesNo(true), "the camera looks at it as it's lit"),
    REMEMBERED,
];

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: SETTINGS, facts: FACTS, acts: &[] },
        id: ACTOR_OBJ_SYOKUDAI,
        category: ACTORCAT_PROP,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER,
        object: OBJECT,
        needs: &["gameplay_dangeon_keep"],
        look,
        init: ObjSyokudai::init,
    }
}

pub static KINDS: [ThingKind; 3] = [
    kind("torches/golden", "a torch on a golden stand", TORCH_GOLDEN),
    kind("torches/timed", "a torch on a low stand, as the ones that burn for a while", TORCH_TIMED),
    kind("torches/wooden", "a wooden torch", TORCH_WOODEN),
];

/// The types, `ThingKind::look`.
pub const TORCH_GOLDEN: usize = 0;
pub const TORCH_TIMED: usize = 1;
pub const TORCH_WOODEN: usize = 2;

/// `sCylInitStand`: the stand, metal (wood for the timed and wooden ones), 12 by 45; hit by
/// Player's attacks (`0xEE01FFFF`), hard, hookable; pushes everything.
pub const CYL_INIT_STAND: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_METAL,
        at_flags: AT_NONE,
        ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_2,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0010_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xEE01_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 12, height: 45, y_shift: 0, pos: [0, 0, 0] },
};

/// `sCylInitFlame`: the flame, 15 by 45 from 45 up; hit by arrows, fire and the Deku Stick
/// (`0x00020820`: `DMG_ARROW_NORMAL`, `DMG_ARROW_FIRE`, `DMG_MAGIC_FIRE`).
pub const CYL_INIT_FLAME: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0002_0820, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 15, height: 45, y_shift: 45, pos: [0, 0, 0] },
};

/// How many updates its flame grows once it's lit by fire, if it lasts for a while.
const GROWS: i16 = 10;

/// `sColMaterialsStand` (`ObjSyokudai_Init`'s static): the stand's material by type.
const COL_MATERIALS_STAND: [u8; 3] = [COL_MATERIAL_METAL, COL_MATERIAL_WOOD, COL_MATERIAL_WOOD];

/// The stands' bakes, by type (`displayLists`: `gGoldenTorchDL`, `gTimedTorchDL`,
/// `gWoodenTorchDL`), with `gameplay_dangeon_keep` on segment 5: the golden torch's flame guard
/// reads a texture there (`0x0500D0A0`).
pub(crate) const TORCH_BAKES: [&str; 3] = ["Obj_Syokudai/golden", "Obj_Syokudai/timed", "Obj_Syokudai/wooden"];
/// The flame: `Gfx_SetupDL_25Xlu`, the colours, `gEffFire1DL` under segment 8's scroll.
const FLAME_BAKE: &str = "Obj_Syokudai/flame";
const SEG_SCROLL: u8 = 0x08;

/// The draw's scroll for `flameTexScroll`:
/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x40, 1, 0, (flameTexScroll * -20) & 0x1FF, 0x20, 0x80)`.
fn flame_scroll(flame_tex_scroll: u8) -> Vec<(u32, u32)> {
    let y2 = (flame_tex_scroll as i32 * -20) as u32 & 0x1FF;
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, y2, 0x20, 0x80)
}

/// What the torch reads of Player (`GET_PLAYER(play)`): `heldItemAction`, the melee weapon's tip
/// (`MELEE_WEAPON_INFO_TIP(&meleeWeaponInfo[0])`) and `unk_860`.
struct PlayerSnap {
    held_item_action: i32,
    tip: Vec3,
    unk_860: i16,
}

fn player(play: &PlayState) -> Option<PlayerSnap> {
    let p = play.player.and_then(|h| play.actors.downcast::<Player>(h))?;
    Some(PlayerSnap { held_item_action: p.held_item_ap, tip: p.melee_weapon_info[0].tip, unk_860: p.unk_860 })
}

/// Player's `unk_860` (the burning Deku Stick's timer) written.
fn set_player_unk_860(play: &mut PlayState, v: i16) {
    if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
        p.unk_860 = v;
    }
}

/// `arrow->actor.params = 0; arrow->collider.elem.atDmgInfo.dmgFlags = DMG_ARROW_FIRE`: a normal
/// arrow through a lit flame becomes a fire arrow. `En_Arrow`'s `collider` (a quad) is its
/// collider 0.
fn en_arrow_set_fire(play: &mut PlayState, h: ActorHandle) {
    let Some(a) = play.actors.get_mut(h) else { return };
    a.base_mut().params = 0;
    match a.collider_mut(0) {
        Some(ColliderMut::Quad(c)) => c.info.at_dmg_info.dmg_flags = DMG_ARROW_FIRE,
        _ => log::debug!("Obj_Syokudai: En_Arrow without its collider"),
    }
}

pub struct ObjSyokudai {
    pub actor: Actor,
    /// `standCollider`: collider id 0.
    pub stand_collider: ColliderCylinder,
    /// `flameCollider`: collider id 1.
    pub flame_collider: ColliderCylinder,
    /// `litTimer`: 0 unlit, -1 lit for good, else the frames left.
    pub lit_timer: i16,
    /// `flameTexScroll`: the flame's scroll.
    pub flame_tex_scroll: u8,
    /// `lightNode` and `lightInfo` (the context holds the info the node points at; this is the
    /// actor's copy it writes through the node).
    pub light_node: Option<LightNode>,
    pub light_info: LightInfo,
    thing: Arc<Thing>,
}

impl ObjSyokudai {
    /// `ObjSyokudai_Init`: the colliders (the stand's material by type), immovable, a glowing
    /// point light 70 up (radius -1 until the first update), lit from the start when it always is, its
    /// `lit_when` holds or it's remembered so; the flame's scroll from `Rand`, the focus 60 up.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: ICHAIN_VEC3F_DIV1000(scale, 1000); cullingVolumeDistance 4000,
        // cullingVolumeScale 800, cullingVolumeDownward 800.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 800.0;
        actor.culling_volume_downward = 800.0;
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::None, 0.0);
        let mut stand_collider = ColliderCylinder::new(&CYL_INIT_STAND);
        stand_collider.base.col_type = COL_MATERIALS_STAND[thing.kind.look];
        let flame_collider = ColliderCylinder::new(&CYL_INIT_FLAME);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        let p = actor.world_pos;
        let light_info = LightInfo::point_glow(p.x as i16, (p.y + 70.0) as i16, p.z as i16, [255, 255, 180], -1);
        let light_node = play.light_ctx.insert_light(light_info);
        let mut t = ObjSyokudai { actor, stand_collider, flame_collider, lit_timer: 0, flame_tex_scroll: 0, light_node, light_info, thing };
        // One that's kept burning, or burns only for a while, isn't lit by its own memory.
        let kept = t.lasts() != 0 || t.thing.settings.when("lit_when").is_some();
        if t.thing.settings.yes("lit") || t.is_kept_lit(play) || (!kept && play.thing_fact(&t.thing, LIT)) {
            t.lit_timer = -1;
        }
        play.set_thing_fact(&t.thing, LIT, t.lit_timer != 0);
        t.flame_tex_scroll = (play.rand.zero_one() * 20.0) as i32 as u8;
        t.actor.set_focus(60.0);
        Box::new(t)
    }

    /// How many updates it burns, lit by fire; 0, for good (`50 * torchCount + 110`).
    fn lasts(&self) -> i16 {
        self.thing.settings.number("lasts").map_or(0, |s| (s * 20.0).round() as i16)
    }

    fn is_kept_lit(&self, play: &PlayState) -> bool {
        play.holds(self.thing.settings.when("lit_when"))
    }

    /// `OnePointCutscene_Attention(play, &this->actor)`.
    fn attention(&self, play: &mut PlayState) {
        if !self.thing.settings.yes("camera") {
            return;
        }
        if let Some(me) = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor)) {
            play.onepoint_attention(me);
        }
    }
}

impl ActorImpl for ObjSyokudai {
    fn name(&self) -> &'static str {
        "Obj_Syokudai"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ObjSyokudai_Update`: under water deeper than 52, out; else lit (or burning out) by its
    /// `lit_when`, and lit by fire or a burning Deku Stick at its flame (or lighting the stick);
    /// the colliders; the timer down; while lit, the light (200, shrinking over the last 20 frames) at a brightness from `Rand`, and the
    /// crackle.
    fn update(&mut self, play: &mut PlayState) {
        let lasts = self.lasts();
        let by_fire = self.thing.settings.yes("by_fire");
        let mut light_radius: i32 = -1;
        let mut brightness: u8 = 0;
        let p = self.actor.world_pos;
        let water_surface = play.col.water_surface(p.x, p.z, play.col.water_room);
        if let Some(water_surface) = water_surface
            && (water_surface - p.y) > 52.0
        {
            self.lit_timer = 0;
        } else {
            // (No Player: as one holding nothing.)
            let pl = player(play).unwrap_or(PlayerSnap { held_item_action: 0, tip: Vec3::ZERO, unk_860: 0 });
            let mut interaction_type = 0;
            if self.thing.settings.yes("lit") {
                self.lit_timer = -1;
            }
            if self.is_kept_lit(play) {
                if self.lit_timer == 0 {
                    self.attention(play);
                }
                self.lit_timer = -1;
            } else if self.lit_timer < 0 && self.thing.settings.when("lit_when").is_some() && !self.thing.settings.yes("lit") {
                self.lit_timer = 20;
            }
            let mut dmg_flags = 0;
            if self.flame_collider.base.ac_flags & AC_HIT != 0 {
                dmg_flags = self.flame_collider.info.ac_hit_elem.map(|h| h.at_dmg_info.dmg_flags).unwrap_or(0);
                if dmg_flags & (DMG_FIRE | DMG_ARROW_NORMAL) != 0 {
                    interaction_type = 1;
                }
            } else if pl.held_item_action == play.data.items.ap("DEKU_STICK") {
                // Math_Vec3f_Diff(tip, &world.pos, &tipToFlame), 67 up: within 20 of the flame.
                let mut tip_to_flame = pl.tip - self.actor.world_pos;
                tip_to_flame.y -= 67.0;
                if tip_to_flame.x * tip_to_flame.x + tip_to_flame.y * tip_to_flame.y + tip_to_flame.z * tip_to_flame.z < 20.0 * 20.0 {
                    interaction_type = -1;
                }
            }
            if interaction_type != 0 {
                if self.lit_timer != 0 {
                    if interaction_type < 0 {
                        // The stick catches fire, or burns on.
                        if pl.unk_860 == 0 {
                            set_player_unk_860(play, 210);
                            // SFX_PLAY_AT_POS(&this->actor.projectedPos, NA_SE_EV_FLAME_IGNITION).
                            audio_play_actor_sfx2(play, NA_SE_EV_FLAME_IGNITION);
                        } else if pl.unk_860 < 200 {
                            set_player_unk_860(play, 200);
                        }
                    } else if dmg_flags & DMG_ARROW_NORMAL != 0 {
                        // arrow->actor.update != NULL && arrow->actor.id == ACTOR_EN_ARROW.
                        if let Some(h) = self.flame_collider.base.ac
                            && play.actors.actor(h).is_some_and(|a| !a.killed && a.id == ACTOR_EN_ARROW)
                        {
                            en_arrow_set_fire(play, h);
                        }
                    }
                    // Fed, it burns on, but for the time it took to grow.
                    if 0 <= self.lit_timer && self.lit_timer < lasts - GROWS && by_fire {
                        self.lit_timer = lasts - GROWS;
                    }
                } else if by_fire && ((interaction_type > 0 && dmg_flags & DMG_FIRE != 0) || (interaction_type < 0 && pl.unk_860 != 0)) {
                    if interaction_type < 0 && pl.unk_860 < 200 {
                        set_player_unk_860(play, 200);
                    }
                    play.set_thing_fact(&self.thing, LIT, true);
                    // Alone, or the last that was wanting, it's lit for good.
                    if lasts == 0 || self.is_kept_lit(play) {
                        self.lit_timer = -1;
                        self.attention(play);
                    } else {
                        self.lit_timer = lasts;
                    }
                    // SFX_PLAY_AT_POS(&this->actor.projectedPos, NA_SE_EV_FLAME_IGNITION).
                    audio_play_actor_sfx2(play, NA_SE_EV_FLAME_IGNITION);
                }
            }
        }
        self.stand_collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.stand_collider);
        play.collision_check_set_ac(&self.actor, 0, &mut self.stand_collider);
        self.flame_collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, 1, &mut self.flame_collider);
        if self.lit_timer > 0 {
            self.lit_timer -= 1;
        }
        play.set_thing_fact(&self.thing, LIT, self.lit_timer != 0);
        if self.lit_timer != 0 {
            light_radius = if self.lit_timer < 0 || self.lit_timer >= 20 { 200 } else { ((self.lit_timer as f32 * 200.0) / 20.0) as i32 };
            brightness = ((play.rand.zero_one() * 127.0) as u8).wrapping_add(128);
            self.actor.play_sfx_flagged(NA_SE_EV_TORCH - SFX_FLAG);
        }
        // Lights_PointSetColorAndRadius(&lightInfo, brightness, brightness, 0, lightRadius).
        self.light_info.color = [brightness, brightness, 0];
        self.light_info.radius = light_radius as i16;
        play.light_ctx.set_info(self.light_node, self.light_info);
        self.flame_tex_scroll = self.flame_tex_scroll.wrapping_add(1);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.thing.kind.look as u32, self.lit_timer as i32 as u32, self.flame_tex_scroll as u32];
        rs
    }

    /// `ObjSyokudai_Draw`: the stand by type; lit, the flame 52 up, turned to face the active
    /// camera (`Camera_GetCamDirYaw`), growing in over the 10 frames after it's lit by fire and shrinking over its last 20.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [ty, lit_timer, scroll] = rs.switches.as_slice() else { return };
        let (lit_timer, scroll) = (*lit_timer as i32, *scroll as u8);
        let model = actor_draw_matrix(rs);
        let Some(bake) = TORCH_BAKES.get(*ty as usize) else { return };
        out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(bake)), model));
        if lit_timer == 0 {
            return;
        }
        let timer_max = (self.lasts() - GROWS) as i32;
        let mut flame_scale = 1.0;
        if lit_timer > 0 && lit_timer > timer_max {
            flame_scale = (timer_max - lit_timer + GROWS as i32) as f32 / GROWS as f32;
        } else if lit_timer > 0 && lit_timer < 20 {
            flame_scale = lit_timer as f32 / 20.0;
        }
        flame_scale *= 0.0027;
        // Matrix_Translate(0, 52, 0), Matrix_RotateY((s16)(camDirYaw - shape.rot.y + 0x8000)),
        // Matrix_Scale(flameScale), each MTXMODE_APPLY.
        let angle = binang_to_rad(play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_add(i16::MIN));
        let t = model * Mat4::from_translation(Vec3::new(0.0, 52.0, 0.0)) * Mat4::from_rotation_y(angle) * Mat4::from_scale(Vec3::splat(flame_scale));
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &flame_scroll(scroll));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(FLAME_BAKE)), transform: t, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    /// `EnFirefly_ApproachLitTorch`: 52 to the flame, and 15 up in it.
    fn flame(&self) -> Option<f32> {
        (self.lit_timer != 0).then_some(52.0 + 15.0)
    }

    /// `ObjSyokudai_Destroy`: the light out of the context.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.stand_collider)),
            1 => Some(ColliderMut::Cylinder(&mut self.flame_collider)),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
