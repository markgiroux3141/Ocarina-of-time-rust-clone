//! `Bg_Zg` (`ovl_Bg_Zg/z_bg_zg.c`): the bars across the ways out of Ganon's collapsing tower, a
//! DynaPoly actor of `object_zg` (`gTowerCollapseBarsCol`, drawn with `gTowerCollapseBarsDL`). Zelda
//! (`En_Zl3`) sets its switch: it rises 24 a frame, and is gone 240 up. Gone from the start with the
//! switch set.
//!
//! The whole overlay is ported (its check for a pirate's cartridge, `IO_READ(0x2E8)`, passes).
//!
//! Params: `flag` (0xFF00: the switch), `size` (0x00FF, `func_808C0CC8`: 8 and 9 larger, 1.3 across
//! and 1.2 up; the others alike, a number each in the data).
//! Flags: reads switch `flag` (`En_Zl3` sets it, and unsets all of them starting over).

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_METALDOOR_OPEN, SfxPos};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_mori::actor_base;

/// `ACTOR_BG_ZG` (`actor_table.h`: 0x0177).
pub const ACTOR_BG_ZG: i16 = 0x0177;
pub const OBJECT: &str = "object_zg";

/// `Bg_Zg_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_ZG, name: "Bg_Zg", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `func_808C0C98`'s.
pub const FLAG: Field = Field::params("flag", 8, 8, Kind::SwitchFlag, "raised when it's set");
/// `func_808C0CC8`.
pub const SIZE: Field = Field::params("size", 0, 8, Kind::Range(0, 9), "8 and 9: 1.3 across and 1.2 up; the others the same");

/// Bg_Zg's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[FLAG, SIZE],
    flags: &[FlagUse::new(Flag::Switch("flag")).reads().note("raises it (En_Zl3's); set already: not there")],
    todo: false,
    objects: &[],
    texts: &[],
};

pub struct BgZg {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// 0 `func_808C0CD4` (shut), 1 `func_808C0D08` (rising).
    pub action: i32,
}

fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

impl BgZg {
    /// `BgZg_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::ONE;
        let bg = match crate::obj_kibako2::load_collision(play, OBJECT, "gTowerCollapseBarsCol") {
            Some(h) => play.col.dyna.set_bg_actor(h, source(&actor), 0),
            None => BG_ACTOR_MAX,
        };
        if matches!(SIZE.get(actor.params), 8 | 9) {
            actor.scale.x *= 1.3;
            actor.scale.z *= 1.3;
            actor.scale.y *= 1.2;
            play.col.dyna.set_source(bg, source(&actor));
        }
        let mut this = BgZg { actor, bg, action: 0 };
        if this.is_open(play) {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `func_808C0C98`.
    fn is_open(&self, play: &PlayState) -> bool {
        play.flags.get_switch(FLAG.value(self.actor.params))
    }
}

impl ActorImpl for BgZg {
    actor_base!();

    /// `BgZg_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action == 0 {
            // func_808C0CD4.
            if self.is_open(play) {
                self.action = 1;
                // func_808C0C50.
                let pos = play.cur_actor.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
                play.audio.play_sfx_at_pos(pos, NA_SE_EV_METALDOOR_OPEN);
            }
        } else {
            // func_808C0D08 (kREG(16), kREG(17) stay 0).
            self.actor.world_pos.y += 20.0 * 1.2;
            if 200.0 * 1.2 + self.actor.home_pos.y <= self.actor.world_pos.y {
                self.actor.kill();
            }
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `BgZg_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }

    /// `func_808C0EEC`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gTowerCollapseBarsDL")), actor_draw_matrix(rs)));
    }
}
