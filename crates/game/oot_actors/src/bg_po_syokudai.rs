//! `Bg_Po_Syokudai` (`ovl_Bg_Po_Syokudai/z_bg_po_syokudai.c`): the Poe sisters' torches in the Forest
//! Temple (`object_syokudai`'s golden stand): the lobby's four, one in each sister's colour, and one
//! where each of Joelle, Beth and Amy is fought.
//!
//! Its flame burns while its sister's switch flag is set (she's beaten), `gEffFire1DL` in her colours
//! with a flickering light of 200, humming (`NA_SE_EV_TORCH`). All else is done at init
//! (`BgPoSyokudai_Init`):
//! - Meg's (`flameColor` 0) with the other three's flags set (0x1D to 0x1F) and hers not: Meg herself
//!   at (119, 225, -1566), where the lift was, and the lobby dimmed (light setting 4);
//! - else, with neither Meg's flag (0x1C) nor 0x1B (the flames stolen) set: her sister, for the
//!   intro (`En_Po_Sisters`, params bit 12);
//! - else, her flag not set: the light setting 4, if there's no other.
//!
//! Its going (the room's) takes the light setting back.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple: room 2's 0x001C (-22, 285, -1704), 0x011D (-22, 285, -1416),
//! 0x021E (263, 285, -1704) and 0x031F (263, 285, -1416); room 12's 0x011D, room 13's 0x021E and
//! room 16's 0x031F.
//!
//! The intro's test doesn't look at the room: a torch in rooms 12, 13 and 16 would spawn its sister
//! for it too with neither 0x1B nor 0x1C set. Link always crosses the lobby first.
//!
//! Params: `switchFlag` bits 0 to 5 (set: lit), `flameColor` bits 8 to 15 (0 Meg's purple, 1 Joelle's
//! red, 2 Beth's blue, 3 Amy's green). Init keeps only the switch flag in `params`.
//! Flags: reads switch flag `switchFlag`, and at init 0x1B to 0x1F.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::{NA_SE_EV_TORCH, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::env::LIGHT_SETTING_OVERRIDE_NONE;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;
use crate::en_po_field::{to_s16, to_u8};
use crate::en_po_sisters::{ACTOR_EN_PO_SISTERS, D_80ADD6F0, DARK_LIGHT_SETTING, flame_cmd};
use crate::obj_syokudai::TORCH_BAKES;

/// `ACTOR_BG_PO_SYOKUDAI` (`actor_table.h`: 0x0105).
pub const ACTOR_BG_PO_SYOKUDAI: i16 = 0x0105;
/// `OBJECT_SYOKUDAI` (`object_table.h`: 0x00A4).
pub const OBJECT: &str = "object_syokudai";

/// `PoeFlameColor`.
pub const POE_FLAME_PURPLE: u8 = 0;

/// Where Meg waits (`BgPoSyokudai_Init`).
pub const MEG_POS: Vec3 = Vec3::new(119.0, 225.0, -1566.0);

/// `PARAMS_GET_U(params, 0, 6)` (`params &= 0x3F`).
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: lit (its sister beaten)");
/// `PARAMS_GET_U(params, 8, 8)`.
pub const FLAME_COLOR: Field = Field::params("flameColor", 8, 8, Kind::Named(&[(0, "Meg's (purple)"), (1, "Joelle's (red)"), (2, "Beth's (blue)"), (3, "Amy's (green)")]), "whose torch");

/// Bg_Po_Syokudai's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, FLAME_COLOR],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("lit; handed to the sister it spawns, who sets it"),
        FlagUse::new(Flag::Switch("0x1B")).reads().note("the flames stolen: no intro"),
        FlagUse::new(Flag::Switch("0x1C")).reads().note("Meg beaten: no intro"),
        FlagUse::new(Flag::Switch("0x1D")).reads().note("with 0x1E and 0x1F: Meg waits in the lobby"),
        FlagUse::new(Flag::Switch("0x1E")).reads().note("with 0x1D and 0x1F: Meg waits in the lobby"),
        FlagUse::new(Flag::Switch("0x1F")).reads().note("with 0x1D and 0x1E: Meg waits in the lobby"),
    ],
    todo: false,
    objects: &[ObjectNeed::new(crate::en_po_sisters::OBJECT).note("the sister it spawns")],
    texts: &[],
};

/// `Bg_Po_Syokudai_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_PO_SYOKUDAI, name: "Bg_Po_Syokudai", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 12, height: 60, y_shift: 0, pos: [0, 0, 0] },
};

pub struct BgPoSyokudai {
    pub actor: Actor,
    pub flame_color: u8,
    pub flame_texture_scroll: i16,
    pub light_node: Option<LightNode>,
    /// `lightInfo`: what the node holds.
    pub light_info: LightInfo,
    pub collider: ColliderCylinder,
}

impl BgPoSyokudai {
    /// `BgPoSyokudai_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        let flame_color = FLAME_COLOR.get(actor.params) as u8;
        // schema: only the switch flag stays in the params.
        actor.params &= 0x3F;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        let p = actor.world_pos;
        let pos = [to_s16(p.x), to_s16(p.y), to_s16(p.z)];
        let light_info = LightInfo::point_glow(pos[0], pos[1].wrapping_add(65), pos[2], [0; 3], 0);
        let light_node = play.light_ctx.insert_light(light_info);
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        collider.dim.pos = pos;
        let mut this = BgPoSyokudai { actor, flame_color, flame_texture_scroll: 0, light_node, light_info, collider };
        let lit = play.flags.get_switch(this.switch_flag());
        // POE_TORCH_FLAG (0x1C) and each colour.
        if flame_color == POE_FLAME_PURPLE && play.flags.get_switch(0x1F) && play.flags.get_switch(0x1E) && play.flags.get_switch(0x1D) && !lit {
            // schema: Meg, with the switch flag.
            let _ = play.actor_spawn(ACTOR_EN_PO_SISTERS, MEG_POS, [0; 3], this.actor.params);
            play.env_ctx.light_setting_override = DARK_LIGHT_SETTING;
        } else if !play.flags.get_switch(0x1C) && !play.flags.get_switch(0x1B) {
            // schema: her sister in the intro, with the switch flag.
            let params = ((flame_color as i16) << 8) + this.actor.params + 0x1000;
            let _ = play.actor_spawn(ACTOR_EN_PO_SISTERS, p + Vec3::Y * 52.0, [0; 3], params);
        } else if !lit && play.env_ctx.light_setting_override == LIGHT_SETTING_OVERRIDE_NONE {
            play.env_ctx.light_setting_override = DARK_LIGHT_SETTING;
        }
        this.flame_texture_scroll = to_s16(play.rand.zero_one() * 20.0);
        Box::new(this)
    }

    /// `actor.params` (after init's `&= 0x3F`): the switch flag.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// The flame's colours' index (`sPrimColors[this->flameColor]`).
    fn color(&self) -> usize {
        self.flame_color as usize & 3
    }
}

impl ActorImpl for BgPoSyokudai {
    actor_base!();

    /// `BgPoSyokudai_Update`.
    fn update(&mut self, play: &mut PlayState) {
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if play.flags.get_switch(self.switch_flag()) {
            self.actor.play_sfx_flagged(NA_SE_EV_TORCH - SFX_FLAG);
        }
        self.flame_texture_scroll = self.flame_texture_scroll.wrapping_add(1);
    }

    /// The draw's change: lit, its light flickers (`Lights_PointSetColorAndRadius`).
    fn draw_update(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag()) {
            let brightness = (0.3 * play.rand.zero_one()) + 0.7;
            let c = D_80ADD6F0[self.color()];
            self.light_info.color = [0, 1, 2].map(|i| to_u8(c[i] as f32 * brightness));
            self.light_info.radius = 200;
            play.light_ctx.set_info(self.light_node, self.light_info);
        }
    }

    /// `BgPoSyokudai_Draw` (`gGoldenTorchDL`: `Obj_Syokudai`'s bake).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let model = actor_draw_matrix(rs);
        out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(TORCH_BAKES[0])), model));
        if play.flags.get_switch(self.switch_flag()) {
            // Gfx_TwoTexScroll(G_TX_RENDERTILE, 0, 0, 32, 64, 1, 0, (flameTextureScroll * -20) & 0x1FF, 32, 128).
            let scroll = gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, (self.flame_texture_scroll as i32 * -20) as u32 & 0x1FF, 32, 128);
            let yaw = play.cam_dir_yaw().wrapping_sub(rs.rot[1]).wrapping_add(i16::MIN);
            let m = model * Mat4::from_translation(Vec3::Y * 52.0) * Mat4::from_rotation_y(binang_to_rad(yaw)) * Mat4::from_scale(Vec3::splat(0.0027));
            out.xlu.push(flame_cmd(self.color(), 255, &scroll, m));
        }
    }

    /// `BgPoSyokudai_Destroy`: its light out, the light setting back.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
        play.env_ctx.light_setting_override = LIGHT_SETTING_OVERRIDE_NONE;
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
