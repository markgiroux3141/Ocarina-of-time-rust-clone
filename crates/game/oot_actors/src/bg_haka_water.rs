//! `Bg_Haka_Water` (`ovl_Bg_Haka_Water/z_bg_haka_water.c`): the Bottom of the Well's water
//! (`gBotwWaterRingDL`) and the fall that feeds it (`gBotwWaterFallDL`), of `object_hakach_objects`.
//!
//! Its switch flag set (Zelda's Lullaby at the triforce, `En_Okarina_Tag`), it goes down 200, half a
//! unit a frame, the scene's first nine water boxes with it (8 under it), the water and the fall
//! fading as it goes; down, it isn't drawn. The flag cleared, it comes back.
//!
//! The whole overlay is ported.
//!
//! The original's: the Bottom of the Well's room 0, params 3.
//!
//! Params: `switchFlag`, the whole params.
//! Flags: reads switch flag `switchFlag`.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::step_to_f;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mizu::NA_SE_EV_WATER_LEVEL_DOWN;
use crate::bg_mori::actor_base;
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_WATER` (`actor_table.h`: 0x00D7).
pub const ACTOR_BG_HAKA_WATER: i16 = 0x00D7;

/// `Bg_Haka_Water_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_HAKA_WATER,
    name: "Bg_Haka_Water",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT_WELL,
    schema: &SCHEMA,
};

pub const SWITCH_FLAG: Field = Field::whole("switchFlag", Kind::SwitchFlag, "the water's down while it's set");

/// Bg_Haka_Water's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("the water goes down while it's set, up while it isn't")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The bakes: the ring, the fall, each with its own alpha.
const BAKES: [(&str, &str); 2] = [("Bg_Haka_Water/ring", "gBotwWaterRingDL"), ("Bg_Haka_Water/fall", "gBotwWaterFallDL")];
const SEG_SCROLL: u8 = 0x08;
const SEG_COLOR: u8 = 0x0C;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, f % 128, f % 128, 32, 32, 1, 0, -f % 128, 32, 32)`.
fn scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, f % 128, f % 128, 32, 32, 1, 0, f.wrapping_neg() % 128, 32, 32)
}

/// Both lists after `Gfx_SetupDL_25Xlu`, `gDPSetPrimColor(0, 0, 255, 255, 255, alpha)` and the scroll.
pub fn bakes() -> Vec<MeshBake> {
    BAKES
        .iter()
        .map(|(name, dl)| MeshBake {
            name: (*name).into(),
            object: OBJECT_WELL.into(),
            segments: vec![(SEG_COLOR, BakeSegment::Dynamic(vec![(0xFA00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)])), (SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
            prelude: vec![SEG_COLOR],
            body: BakeBody::DLists(vec![(OBJECT_WELL.into(), (*dl).into())]),
        })
        .collect()
}

pub struct BgHakaWater {
    pub actor: Actor,
    /// `actionFunc`: `BgHakaWater_ChangeWaterLevel`, or `BgHakaWater_Wait`.
    pub changing: bool,
    pub is_lowered: bool,
    /// `actor.draw`.
    pub drawn: bool,
}

/// The draw's two alphas (the ring's, the fall's), the water `height` over its lowest.
pub fn alphas(height: f32) -> [u8; 2] {
    [(0.765 * height) as i32 as u8, (5.1 * (height - 170.0).max(0.0)) as i32 as u8]
}

impl BgHakaWater {
    /// `BgHakaWater_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let is_lowered = play.flags.get_switch(SWITCH_FLAG.value(actor.params));
        if is_lowered {
            actor.home_pos.y -= 200.0;
            actor.world_pos.y = actor.home_pos.y;
        }
        let this = BgHakaWater { actor, changing: false, is_lowered, drawn: true };
        this.lower_water(play);
        Box::new(this)
    }

    /// `BgHakaWater_LowerWater`.
    fn lower_water(&self, play: &mut PlayState) {
        let y = (self.actor.world_pos.y as i32 as i16).wrapping_sub(8);
        for i in 0..9 {
            if !play.col.set_water_box_surface(i, y) {
                log::error!("Bg_Haka_Water: the scene has no waterBoxes[{i}]");
            }
        }
    }

    /// Down or up with the flag: whether it turned.
    fn follow_flag(&mut self, play: &PlayState) -> bool {
        let set = play.flags.get_switch(SWITCH_FLAG.value(self.actor.params));
        let turned = set != self.is_lowered;
        if turned {
            self.is_lowered = set;
            self.actor.home_pos.y += if set { -200.0 } else { 200.0 };
        }
        turned
    }
}

impl ActorImpl for BgHakaWater {
    actor_base!();

    /// `BgHakaWater_Update`: `BgHakaWater_Wait` or `BgHakaWater_ChangeWaterLevel`.
    fn update(&mut self, play: &mut PlayState) {
        let turned = self.follow_flag(play);
        if !self.changing {
            if turned {
                self.drawn |= !self.is_lowered;
                self.changing = true;
            }
            return;
        }
        self.actor.play_sfx_flagged_centered2(NA_SE_EV_WATER_LEVEL_DOWN - SFX_FLAG);
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 0.5) {
            self.changing = false;
            if self.is_lowered {
                self.drawn = false;
            }
        }
        self.lower_water(play);
    }

    /// `BgHakaWater_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn {
            return;
        }
        let lowest = if self.is_lowered { self.actor.home_pos.y } else { self.actor.home_pos.y - 200.0 };
        let fall = Mat4::from_translation(Vec3::new(0.0, 92.0, -1680.0)) * Mat4::from_scale(Vec3::splat(0.1));
        for (((name, _), alpha), m) in BAKES.iter().zip(alphas(rs.pos.y - lowest)).zip([actor_draw_matrix(rs), fall]) {
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
            sv.prim[SEG_COLOR as usize] = Some([255, 255, 255, alpha]);
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(name)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }
}
