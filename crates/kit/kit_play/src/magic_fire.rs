//! `Magic_Fire` (`ovl_Magic_Fire/z_magic_fire.c`): Din's Fire. A dome of flame that Player's casting
//! spawns at himself (`Player_SpawnMagicSpell`), and that stays with him.
//!
//! - **Before** (`MagicFire_UpdateBeforeCast`): 20 frames until his hand strikes the ground, then
//!   `NA_SE_PL_MAGIC_FIRE`.
//! - **The dome** (`MagicFire_Update`): it swells towards a scale of 0.4 over 30 frames (it comes to 0.364,
//!   its attack's radius 118), holds 25 more, then bursts outwards, fading. An attack all the while
//!   (`DMG_MAGIC_FIRE`): its damage is the timer's own, 54 falling to 25 as it swells, then 24 to 0,
//!   and stays 0 as it bursts. (What an enemy takes is its damage table's; this is what the fire
//!   does by itself.)
//! - **The screen** is tinted red: up over 20 frames, 45 held, down over 5.
//! - Gone, its destroy is `Magic_Reset`. A correct song ends it (`crate::arrow_elements`).
//!
//! The draw writes the alphas of the dome's vertices (`sSphereVtx[sVertexIndices[i]].n.a`: the
//! first 36 the whole of the fade, the rest 76 / 255 of it; the others stay as they are), so the
//! bake keeps each vertex's source address (`crate::oceff_wipe::FrustumVertices`).
//!
//! The whole overlay is ported.
//!
//! Params: none (Player's casting spawns it, with 0).
//! Flags: none.

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{smooth_step_to_f, step_to_f};
use glam::{Mat4, Vec3};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, player_play_sfx};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::NA_SE_PL_MAGIC_FIRE;
use kit_world::collision_check::*;
use kit_world::gbi::*;
use kit_world::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;

use crate::arrow_elements::{FLAGS, song_effect_out};
use crate::oceff_wipe::{FrustumVertices, SEG_COLOR, SEG_SCROLL};

/// `ACTOR_MAGIC_FIRE` (`actor_table.h`: 0x009F).
pub const ACTOR_MAGIC_FIRE: i16 = 0x009F;

/// `Magic_Fire_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_MAGIC_FIRE, name: "Magic_Fire", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// Magic_Fire's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_PLAYER, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0002_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x01 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 9, height: 9, y_shift: 0, pos: [0, 0, 0] },
};

/// `sVertexIndices`: the first 36 take the whole alpha, the rest 76 / 255 of it.
const VERTEX_INDICES: [u8; 60] = [
    3, 4, 5, 6, 7, 8, 9, 10, 16, 17, 18, 19, 25, 26, 27, 32, 35, 36, 37, 38, //
    39, 45, 46, 47, 52, 53, 54, 59, 60, 61, 67, 68, 69, 70, 71, 72, 0, 1, 11, 12, //
    14, 20, 21, 23, 28, 30, 33, 34, 40, 41, 43, 48, 50, 55, 57, 62, 64, 65, 73, 74,
];

const FILE: &str = "ovl_Magic_Fire";
const BAKE: &str = "Magic_Fire/dome";
/// `sTex`, and the draw's own load of it.
const SEG_TEX: u8 = 0x09;
const SEG_SETUP: u8 = 0x0B;

/// `MagicFire_Draw` after its tint: `Gfx_SetupDL_25Xlu` (the bake's start), the colours, the texture
/// on both tiles, `sMaterialDL`, the scroll, `sModelDL`.
pub fn bakes() -> Vec<MeshBake> {
    let mut d = Dl::default();
    d.pipe_sync();
    d.texture_on(true);
    // gDPSetTextureLUT(G_TT_NONE).
    d.othermode_h(14, 2, 0);
    d.load_texture_block((SEG_TEX as u32) << 24, G_IM_FMT_I, G_IM_SIZ_8B, 64, 64, 0, G_TX_NOMIRROR | G_TX_WRAP, G_TX_NOMIRROR | G_TX_WRAP, 6, 6, 15, G_TX_NOLOD);
    d.set_tile_full(G_IM_FMT_I, G_IM_SIZ_8B, 8, 0, 1, 0, G_TX_NOMIRROR | G_TX_WRAP, 6, 14, G_TX_NOMIRROR | G_TX_WRAP, 6, 14);
    d.set_tile_size(1, 0, 0, 63 << 2, 63 << 2);
    d.end();
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![
            // gDPSetPrimColor(0, 128, 255, 200, 0, alpha), gDPSetEnvColor(255, 0, 0, alpha).
            (SEG_COLOR, BakeSegment::dynamic_color_lod(128, true)),
            (SEG_TEX, BakeSegment::Texture { file: FILE.into(), symbol: "sTex".into() }),
            (SEG_SETUP, BakeSegment::Commands(d.0)),
            (SEG_SCROLL, BakeSegment::Dynamic(scroll(0))),
        ],
        prelude: vec![SEG_COLOR, SEG_SETUP],
        body: BakeBody::DLists(vec![(FILE.into(), "sMaterialDL".into()), (SEGMENT_CALL.into(), format!("{SEG_SCROLL:x}")), (FILE.into(), "sModelDL".into())]),
    }]
}

fn scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, f.wrapping_mul(2) % 512, 511 - (f.wrapping_mul(5) % 512), 64, 64, 1, f.wrapping_mul(2) % 256, 255 - (f.wrapping_mul(20) % 256), 32, 32)
}

/// `MagicFireAction` (`action`).
pub const DF_ACTION_INITIALIZE: i16 = 0;
pub const DF_ACTION_EXPAND_SLOWLY: i16 = 1;
pub const DF_ACTION_STOP_EXPANDING: i16 = 2;
pub const DF_ACTION_EXPAND_QUICKLY: i16 = 3;
/// `MagicFireScreenTint` (`screenTintBehaviour`).
pub const DF_SCREEN_TINT_NONE: i16 = 0;
pub const DF_SCREEN_TINT_FADE_IN: i16 = 1;
pub const DF_SCREEN_TINT_MAINTAIN: i16 = 2;
pub const DF_SCREEN_TINT_FADE_OUT: i16 = 3;
pub const DF_SCREEN_TINT_FINISHED: i16 = 4;

pub struct MagicFire {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub alpha_multiplier: f32,
    pub screen_tint_intensity: f32,
    pub scaling_speed: f32,
    pub action: i16,
    pub screen_tint_behaviour: i16,
    pub action_timer: i16,
    pub screen_tint_behaviour_timer: i16,
    /// `actor.update`: `MagicFire_UpdateBeforeCast` first.
    pub before_cast: bool,
    vertices: Option<Arc<FrustumVertices>>,
}

impl MagicFire {
    /// `MagicFire_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = MagicFire {
            actor,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            alpha_multiplier: -3.0,
            screen_tint_intensity: 0.0,
            scaling_speed: 0.0,
            action: DF_ACTION_INITIALIZE,
            screen_tint_behaviour: DF_SCREEN_TINT_NONE,
            action_timer: 20,
            screen_tint_behaviour_timer: 0,
            before_cast: true,
            vertices: FrustumVertices::load(play, BAKE),
        };
        this.actor.scale = Vec3::ZERO;
        this.collider.update(&this.actor);
        this.actor.room = -1;
        Box::new(this)
    }

    /// The dome's stages.
    fn update_action(&mut self) {
        match self.action {
            DF_ACTION_INITIALIZE => {
                self.action_timer = 30;
                self.actor.scale = Vec3::ZERO;
                self.actor.world_rot = Rot { x: 0, y: 0, z: 0 };
                self.actor.shape_rot = Rot { x: 0, y: 0, z: 0 };
                self.alpha_multiplier = 0.0;
                self.scaling_speed = 0.08;
                self.action += 1;
            }
            // The dome swells out of Player.
            DF_ACTION_EXPAND_SLOWLY => {
                step_to_f(&mut self.alpha_multiplier, 1.0, 1.0 / 30.0);
                if self.action_timer > 0 {
                    smooth_step_to_f(&mut self.actor.scale.x, 0.4, self.scaling_speed, 0.1, 0.001);
                    self.actor.scale.z = self.actor.scale.x;
                    self.actor.scale.y = self.actor.scale.z;
                } else {
                    self.action_timer = 25;
                    self.action += 1;
                }
            }
            // And holds.
            DF_ACTION_STOP_EXPANDING => {
                if self.action_timer <= 0 {
                    self.action_timer = 15;
                    self.action += 1;
                    self.scaling_speed = 0.05;
                }
            }
            // And bursts, fading.
            DF_ACTION_EXPAND_QUICKLY => {
                self.alpha_multiplier -= 8.0 / 119.00001;
                self.actor.scale += Vec3::splat(self.scaling_speed);
                if self.alpha_multiplier <= 0.0 {
                    self.action = DF_ACTION_INITIALIZE;
                    self.actor.kill();
                }
            }
            _ => {}
        }
    }

    /// The screen's tint.
    fn update_screen_tint(&mut self) {
        let timer = self.screen_tint_behaviour_timer;
        match self.screen_tint_behaviour {
            DF_SCREEN_TINT_NONE if timer <= 0 => {
                self.screen_tint_behaviour_timer = 20;
                self.screen_tint_behaviour = DF_SCREEN_TINT_FADE_IN;
            }
            DF_SCREEN_TINT_FADE_IN => {
                self.screen_tint_intensity = 1.0 - (timer as f32 / 20.0);
                if timer <= 0 {
                    self.screen_tint_behaviour_timer = 45;
                    self.screen_tint_behaviour = DF_SCREEN_TINT_MAINTAIN;
                }
            }
            DF_SCREEN_TINT_MAINTAIN if timer <= 0 => {
                self.screen_tint_behaviour_timer = 5;
                self.screen_tint_behaviour = DF_SCREEN_TINT_FADE_OUT;
            }
            DF_SCREEN_TINT_FADE_OUT => {
                self.screen_tint_intensity = timer as f32 / 5.0;
                if timer <= 0 {
                    self.screen_tint_behaviour = DF_SCREEN_TINT_FINISHED;
                }
            }
            _ => {}
        }
    }
}

impl ActorImpl for MagicFire {
    crate::helpers::actor_base!();

    /// `MagicFire_UpdateBeforeCast`, then `MagicFire_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let player_pos = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos);
        if self.before_cast {
            if song_effect_out(play) {
                self.actor.kill();
                return;
            }
            if self.action_timer > 0 {
                self.action_timer -= 1;
            } else {
                self.before_cast = false;
                if let Some(p) = play.player {
                    player_play_sfx(play, p, NA_SE_PL_MAGIC_FIRE);
                }
            }
            if let Some(p) = player_pos {
                self.actor.world_pos = p;
            }
            return;
        }
        if let Some(p) = player_pos {
            self.actor.world_pos = p;
        }
        if song_effect_out(play) {
            self.actor.kill();
            return;
        }
        if self.action == DF_ACTION_EXPAND_SLOWLY {
            self.collider.info.at_dmg_info.damage = (self.action_timer + 25) as u8;
        } else if self.action == DF_ACTION_STOP_EXPANDING {
            self.collider.info.at_dmg_info.damage = self.action_timer as u8;
        }
        self.collider.update(&self.actor);
        self.collider.dim.radius = (self.actor.scale.x * 325.0) as i32 as i16;
        self.collider.dim.height = (self.actor.scale.y * 450.0) as i32 as i16;
        self.collider.dim.y_shift = (self.actor.scale.y * -225.0) as i32 as i16;
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        self.update_action();
        self.update_screen_tint();
        if self.action_timer > 0 {
            self.action_timer -= 1;
        }
        if self.screen_tint_behaviour_timer > 0 {
            self.screen_tint_behaviour_timer -= 1;
        }
    }
    /// `MagicFire_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.magic_reset();
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = vec![self.alpha_multiplier, self.screen_tint_intensity];
        rs.switches = vec![(self.action > 0) as u32];
        rs
    }
    /// `MagicFire_Draw`: once the dome has started, the screen's tint, then the dome.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (&[alpha, tint], &[1]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        // (u8)(s32)(60 * screenTintIntensity).
        out.xlu.push(kit_world::env_draw::fill_cmd([60.0, 20.0, 0.0, 120.0].map(|c| (c * tint) as i32 as u8)));
        let a = (alpha * 255.0) as i32 as u8;
        let low = (alpha * 76.0) as i32 as u8;
        let vertex_colors = self.vertices.as_ref().map(|v| v.with_alphas(|i| VERTEX_INDICES.iter().position(|&k| k as usize == i).map(|k| if k < 36 { a } else { low })));
        let mut sv = SegmentValues::default();
        sv.prim[SEG_COLOR as usize] = Some([255, 200, 0, a]);
        sv.env[SEG_COLOR as usize] = Some([255, 0, 0, a]);
        sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKE)),
            transform: actor_draw_matrix(rs) * Mat4::from_scale(Vec3::splat(0.15)),
            bones: Vec::new(),
            params: DrawParams { segments: Some(sv), vertex_colors, ..Default::default() },
        });
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
