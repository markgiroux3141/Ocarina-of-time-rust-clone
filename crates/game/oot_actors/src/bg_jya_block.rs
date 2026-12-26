//! `Bg_Jya_Block` (`ovl_Bg_Jya_Block/z_bg_jya_block.c`): the stone cube a child finds where an adult
//! pushed the block down: `gameplay_dangeon_keep`'s `gPushBlockCol`, `gPushBlockDL` with the grey
//! texture, a third of its size.
//!
//! It's only there for a child with its switch flag set, and it doesn't move: it takes Link's push off
//! every frame.
//!
//! The whole overlay is ported (the mesh is `Obj_Oshihiki`'s bake).
//!
//! The original's: the Spirit Temple's rooms 0 (0x0010) and 6 (0x0009, 0x000C, and others).
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::{dyna_base, release_player};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::obj_oshihiki::{self, Texture};

/// `ACTOR_BG_JYA_BLOCK` (`actor_table.h`: 0x01D5).
pub const ACTOR_BG_JYA_BLOCK: i16 = 0x01D5;

/// `Bg_Jya_Block_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_JYA_BLOCK, name: "Bg_Jya_Block", category: ACTORCAT_PROP, flags: 0, object: obj_oshihiki::OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set, for a child: it's there");

/// Bg_Jya_Block's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("at init: it's there for a child only with this set")],
    todo: false,
    objects: &[],
    texts: &[],
};

pub struct BgJyaBlock {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl BgJyaBlock {
    /// `BgJyaBlock_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let bg = set_bg_actor(play, &actor, obj_oshihiki::OBJECT, "gPushBlockCol", 0);
        // sInitChain.
        actor.scale = Vec3::splat(0.333);
        actor.culling_volume_distance = 1800.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1500.0;
        if play.save.adult || !play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.kill();
        }
        Box::new(BgJyaBlock { actor, bg })
    }
}

impl ActorImpl for BgJyaBlock {
    actor_base!();
    dyna_base!();

    /// `BgJyaBlock_Update`.
    fn update(&mut self, play: &mut PlayState) {
        release_player(play);
        play.col.dyna.set_unk_150(self.bg, 0.0);
    }

    /// `BgJyaBlock_Draw`: `gDPSetEnvColor(232, 210, 176, 255)`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.env[obj_oshihiki::SEG_ENV as usize] = Some([232, 210, 176, 255]);
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(&obj_oshihiki::bake_name(Texture::Gray))),
            transform: actor_draw_matrix(rs),
            bones: Vec::new(),
            params: DrawParams { segments: Some(sv), ..Default::default() },
        });
    }
}
