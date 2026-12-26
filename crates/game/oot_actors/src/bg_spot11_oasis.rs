//! `Bg_Spot11_Oasis` (`ovl_Bg_Spot11_Oasis/z_bg_spot11_oasis.c`): the Desert Colossus's dry pool, which
//! the Song of Storms fills: `object_spot11_obj`'s `gDesertColossusOasisDL`, and the scene's water box 0.
//!
//! It waits 100 down and unseen until the storm's rain (`CutsceneFlags` 5, `Oceff_Storm`'s) falls with
//! Link inside its outline (`sOasisPolygon`): then a one-point (4150) and it rises 0.7 a frame to its
//! full height, where a fairies' spawner appears (`En_Elf` 4) with the chime.
//!
//! The whole overlay is ported.
//!
//! The original's: the Desert Colossus, at (814, 0, 2207). Its outline is elsewhere, by (1180, 1960).
//!
//! Params: `params` isn't read.
//! Flags: reads the cutscene's flag 5 (`CutsceneFlags_Get`).

use eng_collision::math3d::tri_chk_point_para_y;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Flag, FlagUse};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::{actor_base, player_pos};
use crate::bg_spot11_bakudankabe::OBJECT;
use crate::en_elf::{ACTOR_EN_ELF, FAIRY_SPAWNER};
use crate::jya_objects::me;

/// `ACTOR_BG_SPOT11_OASIS` (`actor_table.h`: 0x01C2).
pub const ACTOR_BG_SPOT11_OASIS: i16 = 0x01C2;

/// `Bg_Spot11_Oasis_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_SPOT11_OASIS, name: "Bg_Spot11_Oasis", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// Bg_Spot11_Oasis's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[],
    flags: &[FlagUse::new(Flag::Other("CutsceneFlags_Get(play, 5)")).reads().note("the Song of Storms' rain: with Link in the pool, it fills")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sOasisPolygon`: x and z.
pub const OASIS_POLYGON: [[f32; 2]; 5] = [[1260.0, 2040.0], [1259.0, 1947.0], [1135.0, 1860.0], [1087.0, 1912.0], [1173.0, 2044.0]];
/// `sBubbleSpawnOffsets`.
const BUBBLE_SPAWN_OFFSETS: [Vec3; 5] =
    [Vec3::new(0.0, -100.0, 0.0), Vec3::new(100.0, -80.0, -50.0), Vec3::new(-50.0, -80.0, -100.0), Vec3::new(-75.0, -90.0, 90.0), Vec3::new(30.0, -100.0, 40.0)];

const BAKE: &str = "Bg_Spot11_Oasis/water";
const SEG_SCROLL: u8 = 0x08;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 127 - f % 128, f % 128, 32, 32, 1, f % 128, f % 128, 32, 32)`.
fn scroll(f: u32) -> Vec<(u32, u32)> {
    let f = f % 128;
    gfx_two_tex_scroll(0, 127 - f, f, 32, 32, 1, f, f, 32, 32)
}

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(scroll(0)))],
        prelude: vec![],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gDesertColossusOasisDL".into())]),
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Rise,
    Full,
}

pub struct BgSpot11Oasis {
    pub actor: Actor,
    pub action: Action,
    /// `unk_150`: drawn once, so its place on the screen is known.
    pub unk_150: bool,
    pub bubble_spawn_idx: usize,
}

/// `BgSpot11Oasis_IsPlayerInsideOasis`, of a place.
pub fn is_inside_oasis(p: Vec3) -> bool {
    let v = |i: usize| Vec3::new(OASIS_POLYGON[i][0], 0.0, OASIS_POLYGON[i][1]);
    // Math3D_TriChkPointParaYSlopedY: Math3D_TriChkPointParaYImpl with ny 0.6.
    (1..OASIS_POLYGON.len() - 1).any(|i| tri_chk_point_para_y(v(0), v(i), v(i + 1), 0.6, p.z, p.x))
}

/// `BgSpot11Oasis_SetWaterLevel`.
fn set_water_level(play: &mut PlayState, y: i16) {
    if !play.col.set_water_box_surface(0, y) {
        log::error!("Bg_Spot11_Oasis: the scene has no water box");
    }
}

impl BgSpot11Oasis {
    /// `BgSpot11Oasis_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 3000.0;
        actor.culling_volume_scale = 1200.0;
        actor.culling_volume_downward = 1000.0;
        actor.world_pos.y = -100.0;
        set_water_level(play, -100);
        Box::new(BgSpot11Oasis { actor, action: Action::Wait, unk_150: false, bubble_spawn_idx: 0 })
    }
}

impl ActorImpl for BgSpot11Oasis {
    actor_base!();

    /// `BgSpot11Oasis_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => {
                if play.flags_get_env(5) && is_inside_oasis(player_pos(play)) {
                    let me = me(play, &self.actor);
                    play.onepoint_cutscene_init(4150, -99, me, CAM_ID_MAIN);
                    self.action = Action::Rise;
                }
            }
            Action::Rise => {
                if step_to_f(&mut self.actor.world_pos.y, 0.0, 0.7) {
                    self.action = Action::Full;
                    let at = self.actor.world_pos + Vec3::Y * 40.0;
                    if let Err(e) = play.actor_spawn(ACTOR_EN_ELF, at, [0, 0, 0], FAIRY_SPAWNER) {
                        log::warn!("Bg_Spot11_Oasis: En_Elf failed to spawn: {e:?}");
                    }
                    play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
                }
                set_water_level(play, self.actor.world_pos.y as i16);
            }
            Action::Full => {}
        }
        if self.action == Action::Wait {
            return;
        }
        let z = self.actor.projected_pos.z;
        if self.unk_150 && z < 400.0 && z > -40.0 {
            if play.gameplay_frames & 4 != 0 {
                let at = self.actor.world_pos + BUBBLE_SPAWN_OFFSETS[self.bubble_spawn_idx];
                let scale = (play.rand.zero_one() * 0.12) + 0.02;
                play.with_ss(|ss| ss.bubble_spawn(at, 0.0, 15.0, 50.0, scale));
                if play.rand.zero_one() < 0.3 {
                    self.bubble_spawn_idx = (play.rand.zero_one() * 4.9) as usize;
                }
            }
        } else {
            self.unk_150 = true;
        }
    }

    fn has_draw(&self) -> bool {
        self.action != Action::Wait
    }

    /// `BgSpot11Oasis_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
