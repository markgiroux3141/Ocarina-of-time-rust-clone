//! `En_Ganon_Organ` (`ovl_En_Ganon_Organ/z_en_ganon_organ.c`): the organ Ganondorf plays before his
//! fight, with the carpet, the columns and the statues of that end of his room, at the world's origin
//! wherever it's placed.
//!
//! `Boss_Ganon` spawns it as his intro begins (params 1), and has it fade away as he takes off
//! (`organAlpha`, 254 down): it's gone at 0.
//!
//! The whole overlay is ported.
//!
//! Placed nowhere.
//!
//! **Params**: 1 his, which goes with his `organAlpha`; any other stays. **Flags**: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Mat4;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::gbi::{G_RM_AA_ZB_XLU_SURF2, G_RM_FOG_SHADE_A};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::actor_base;
use crate::boss_ganon::{BossGanon, OBJECT};

/// `ACTOR_EN_GANON_ORGAN` (`actor_table.h`).
pub const ACTOR_EN_GANON_ORGAN: i16 = 0x015E;
const OVERLAY: &str = "ovl_En_Ganon_Organ";

/// `En_Ganon_Organ_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GANON_ORGAN,
    name: "En_Ganon_Organ",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// His, spawned by him.
pub const PARAMS_BOSS: i16 = 1;

/// `actor.params`.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "stays"), (PARAMS_BOSS as i32, "Boss_Ganon's: fades with his organAlpha (he must be its parent)")]), "whose it is");

/// En_Ganon_Organ's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

const BAKE_ORGAN: &str = "En_Ganon_Organ/organ";
const BAKE_ORGAN_FADING: &str = "En_Ganon_Organ/organ_fading";

/// `sRoomOrganAndFloorDL`, `sRoomStatuesDL`: solid (`EnGanonOrgan_EmptyDList` on both segments), and
/// fading (`func_80A280BC` on 8, `func_80A28148` on 9).
pub fn bakes() -> Vec<MeshBake> {
    let end = (0xDF00_0000, 0);
    let fading = || BakeSegment::Dynamic(vec![(0xE700_0000, 0), (0xFB00_0000, 0xFFFF_FFFF), (0xE200_001C, G_RM_FOG_SHADE_A | G_RM_AA_ZB_XLU_SURF2), end]);
    let empty = || BakeSegment::Commands(vec![end]);
    [(BAKE_ORGAN, empty(), empty()), (BAKE_ORGAN_FADING, fading(), fading())]
        .into_iter()
        .map(|(name, seg8, seg9)| MeshBake {
            name: name.into(),
            object: OBJECT.into(),
            segments: vec![(8, seg8), (9, seg9)],
            prelude: vec![],
            body: BakeBody::DLists(["sRoomOrganAndFloorDL", "sRoomStatuesDL"].map(|s| (OVERLAY.to_string(), s.to_string())).to_vec()),
        })
        .collect()
}

pub struct EnGanonOrgan {
    pub actor: Actor,
    /// `dorf->organAlpha` as the draw finds it; 255 for any but his.
    pub alpha: i16,
}

impl EnGanonOrgan {
    /// `EnGanonOrgan_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        Box::new(EnGanonOrgan { actor, alpha: 255 })
    }

    /// `((BossGanon*)thisx->parent)->organAlpha`, his only.
    fn organ_alpha(&self, play: &PlayState) -> Option<i16> {
        let parent = self.actor.parent.filter(|_| TYPE.get(self.actor.params) == PARAMS_BOSS)?;
        play.actors.downcast::<BossGanon>(parent).map(|d| d.organ_alpha)
    }
}

impl ActorImpl for EnGanonOrgan {
    actor_base!();

    /// `EnGanonOrgan_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.organ_alpha(play) == Some(0) {
            self.actor.kill();
        }
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        self.alpha = self.organ_alpha(play).unwrap_or(255);
    }

    fn render_state(&self) -> RenderState {
        RenderState { switches: vec![self.alpha as i32 as u32], ..RenderState::of(&self.actor) }
    }

    /// `EnGanonOrgan_Draw`: at the origin.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let alpha = rs.switches.first().map_or(255, |&a| a as i32);
        let mesh = |bake: &str| MeshKey::named(keys::bake(bake));
        if alpha == 255 {
            out.opa.push(DrawCmd::new(mesh(BAKE_ORGAN), Mat4::IDENTITY));
            return;
        }
        let mut sv = SegmentValues::default();
        sv.env[8] = Some([25, 20, 0, alpha as u8]);
        sv.env[9] = Some([0, 0, 0, alpha as u8]);
        out.opa.push(DrawCmd { mesh: mesh(BAKE_ORGAN_FADING), transform: Mat4::IDENTITY, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
