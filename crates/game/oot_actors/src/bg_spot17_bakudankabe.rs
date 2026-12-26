//! `Bg_Spot17_Bakudankabe` (`ovl_Bg_Spot17_Bakudankabe/z_bg_spot17_bakudankabe.c`): Death Mountain
//! Crater's bombable wall, in front of a Great Fairy's fountain (spot17 room 1: 0x0001 at (1310,
//! 1476, 1566)). A DynaPoly actor of `object_spot17_obj` (`gCraterBombableWallCol`, its transform
//! off: it's registered at `Actor_Init`'s scale, then scaled 0.1), drawn `gCraterBombableWallDL` in
//! the crater's swaying light (`Scene_DrawConfigDeathMountainCrater`'s env colour) with its cracks
//! over it (`gCraterBombableWallCracksDL`, XLU).
//!
//! A blast that reaches it (`func_80033684`) with Link within 650 across breaks it
//! (`func_808B6BC0`): 20 pieces of rock (`EffectSsKakera`) up its face, 140 across and 20 deep, from
//! 30 up and each 6.5 higher; dust at three heights 40 apart (`func_80033480`). Its switch flag
//! set, `NA_SE_EV_WALL_BROKEN` and the chime, and it's gone; with the flag set at init, gone at
//! once.
//!
//! The whole overlay is ported.
//!
//! Params: `switchFlag` bits 0 to 5 (`PARAMS_GET_U(params, 0, 6)`: set when it's blown up; set at
//! init, it's gone); bits 6 and 7 unused (the cutscenes' layers' 0x00FF sets them).
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{coss, cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, func_80033480, func_80033684};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_WALL_BROKEN, NA_SE_SY_CORRECT_CHIME};
use oot_game::effect::kakera::{KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_FIELD_KEEP};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, set_bg_actor, source};

/// `ACTOR_BG_SPOT17_BAKUDANKABE` (`actor_table.h`: 0x01A9).
pub const ACTOR_BG_SPOT17_BAKUDANKABE: i16 = 0x01A9;
/// `OBJECT_SPOT17_OBJ` (`object_table.h`: 0x00B1).
pub const OBJECT: &str = "object_spot17_obj";
const BAKE: &str = "Bg_Spot17_Bakudankabe/gCraterBombableWallDL";
/// The segment the bake takes `gDPSetEnvColor` from (the draw's own command, before the list).
const SEG_ENV: u8 = 0x0B;

/// `Bg_Spot17_Bakudankabe_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_SPOT17_BAKUDANKABE, name: "Bg_Spot17_Bakudankabe", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `PARAMS_GET_U(params, 0, 6)`: the switch flag.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set when it's blown up; set at init, it's gone");
/// Bits 6 and 7: the cutscenes' layers (4 and 5) place it as 0x00FF.
pub const SWITCH_FLAG_HIGH: Field = Field::params("switchFlag bits 6 and 7", 6, 2, Kind::Unused, "set with a switch flag of 0x3F (0xFF) in the data; read by nothing");

/// Bg_Spot17_Bakudankabe's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, SWITCH_FLAG_HIGH],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it's blown up; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The wall, its env colour the draw's.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_ENV],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gCraterBombableWallDL".into())]),
    }]
}

pub struct BgSpot17Bakudankabe {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
}

impl BgSpot17Bakudankabe {
    /// `PARAMS_GET_U(params, 0, 6)`.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgSpot17Bakudankabe_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = BgSpot17Bakudankabe { actor, bg: BG_ACTOR_MAX };
        if play.flags.get_switch(this.switch_flag()) {
            this.actor.kill();
            return Box::new(this);
        }
        this.bg = set_bg_actor(play, &this.actor, OBJECT, "gCraterBombableWallCol", 0);
        // sInitChain.
        this.actor.scale = Vec3::splat(0.1);
        this.actor.culling_volume_distance = 3000.0;
        this.actor.culling_volume_scale = 500.0;
        this.actor.culling_volume_downward = 1000.0;
        play.col.dyna.set_source(this.bg, source(&this.actor));
        Box::new(this)
    }

    /// `func_808B6BC0`: the pieces of rock, then the dust.
    fn burst(&self, play: &mut PlayState) {
        let (sin_y, cos_y) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let mut pos = self.actor.world_pos;
        play.with_ss(|ss| {
            for i in 0..20 {
                let temp1 = (ss.rand.zero_one() - 0.5) * 140.0;
                let temp2 = (ss.rand.zero_one() - 0.5) * 20.0;
                let at = Vec3::new(pos.x + temp2 * sin_y + (temp1 * cos_y), pos.y + 30.0 + (i as f32 * 6.5), pos.z + temp2 * cos_y - (temp1 * sin_y));
                let vel = Vec3::new(0.0, (ss.rand.zero_one() - 0.2) * 12.0, 0.0);
                let scale = (ss.rand.zero_one() * 55.0 + 8.0) as i16;
                let gravity = match scale {
                    ..20 => -300,
                    20..35 => -360,
                    _ => -420,
                };
                let rotation_speed = if ss.rand.zero_one() < 0.4 { 65 } else { 33 };
                ss.kakera_spawn(at, vel, at, gravity, rotation_speed, 0x1E, 4, 0, scale, 1, 3, 80, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_FIELD_KEEP, Some(("gameplay_field_keep", "gFieldKakeraDL")));
            }
        });
        for scale in [110, 120, 110] {
            func_80033480(play, pos, 60.0, 4, scale, 160, 1);
            pos.y += 40.0;
        }
    }
}

impl ActorImpl for BgSpot17Bakudankabe {
    actor_base!();
    dyna_base!();

    /// `BgSpot17Bakudankabe_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.actor.xz_dist_to_player < 650.0 && func_80033684(play, play.cur_actor, &self.actor).is_some() {
            self.burst(play);
            play.flags.set_switch(self.switch_flag());
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EV_WALL_BROKEN);
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.actor.kill();
        }
    }

    /// `BgSpot17Bakudankabe_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        // s8 r = coss(gameplayFrames * 1500) >> 8; r = (r >> 1) + 0xC0 (green the same).
        let sway = (coss(play.gameplay_frames.wrapping_mul(1500) as u16) >> 8) as i8;
        let sway = ((sway >> 1) as i32 + 0xC0) as u8;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([sway, sway, 255, 128]);
        let transform = actor_draw_matrix(rs);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gCraterBombableWallCracksDL")), transform));
    }
}
