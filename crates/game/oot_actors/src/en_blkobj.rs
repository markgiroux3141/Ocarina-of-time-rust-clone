//! `En_Blkobj` (`ovl_En_Blkobj/z_en_blkobj.c`): the room of illusions round Dark Link, a DynaPoly actor
//! of `object_blkobj` (`gIllusionRoomCol`): the lake with no shore (`gIllusionRoomIllusionDL`) till he's
//! beaten, then the room's own walls (`gIllusionRoomNormalDL`).
//!
//! Link within 120 of its middle, Dark Link (`En_Torch2`) comes out there once the middle is out of
//! sight. He's gone, the room's clear flag is set, and after 100 frames the illusion fades. Till
//! he comes, Link's reflection is on the water (`PLAYER_STATE2_26`).
//!
//! The whole overlay is ported.
//!
//! The original's: the Water Temple's room 13: 0xFFFF at (-3120, 1040, -2680).
//!
//! Params: none read.
//! Flags: reads and sets the room's clear flag.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_INSIDE_CULLING_VOLUME, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::{actor_base, set_bg_actor};
use crate::player::STATE2_26;

/// `ACTOR_EN_BLKOBJ`, `ACTOR_EN_TORCH2` (`actor_table.h`: 0x0136, 0x0033).
pub const ACTOR_EN_BLKOBJ: i16 = 0x0136;
pub const ACTOR_EN_TORCH2: i16 = 0x0033;
const OBJECT: &str = "object_blkobj";

/// `En_Blkobj_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_BLKOBJ,
    name: "En_Blkobj",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// En_Blkobj's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[FlagUse::new(Flag::Clear).reads().sets().note("set once Dark Link is beaten; set at init, the room is itself")],
    todo: false,
    objects: &[ObjectNeed::new("object_torch2").note("Dark Link, whom it spawns")],
    texts: &[],
};

const SEG_SETUP: u8 = 0x08;
const SEG_ENV: u8 = 0x0B;
const SEG_SCROLL: u8 = 0x0D;
/// `sSetupOpaDL`, `sSetupXluDL`: `gsDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_OPA_SURF2 /
/// G_RM_AA_ZB_XLU_SURF2)`.
const SETUPS: [(&str, u32); 2] = [("opa", 0xC811_2078), ("xlu", 0xC810_49D8)];
const DLS: [&str; 2] = ["gIllusionRoomNormalDL", "gIllusionRoomIllusionDL"];

fn bake_name(dl: usize, xlu: bool) -> String {
    format!("En_Blkobj/{}/{}", DLS[dl], SETUPS[xlu as usize].0)
}

/// The draw's scroll at `gameplayFrames`.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    let f = frames % 128;
    gfx_two_tex_scroll(0, f, 0, 32, 32, 1, f, 0, 32, 32)
}

/// Each of the two rooms, whole and fading (the env colour (0, 0, 0, alpha) the draw's).
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for (i, dl) in DLS.iter().enumerate() {
        for (xlu, (_, mode)) in SETUPS.iter().enumerate() {
            v.push(MeshBake {
                name: bake_name(i, xlu == 1),
                object: OBJECT.into(),
                segments: vec![
                    (SEG_SETUP, BakeSegment::Commands(vec![(0xE200_001C, *mode), (0xDF00_0000, 0)])),
                    (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_SCROLL, BakeSegment::Dynamic(scroll(0))),
                ],
                prelude: vec![SEG_ENV],
                body: BakeBody::DLists(vec![(OBJECT.into(), dl.to_string())]),
            });
        }
    }
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    SpawnDarkLink,
    DarkLinkFight,
    DoNothing,
}

pub struct EnBlkobj {
    /// `dyna.actor`, `dyna.bgId` (none once the room is itself).
    pub actor: Actor,
    pub bg: Option<u16>,
    pub action: Action,
    /// The room's own; the illusion's is what's left of 255.
    pub alpha: i16,
    pub timer: i16,
}

impl EnBlkobj {
    /// `EnBlkobj_SetupAction`.
    fn setup_action(&mut self, action: Action) {
        self.action = action;
        self.timer = 0;
    }

    /// `EnBlkobj_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 800.0;
        actor.culling_volume_scale = 200.0;
        actor.culling_volume_downward = 300.0;
        let mut this = EnBlkobj { actor, bg: None, action: Action::Wait, alpha: 0, timer: 0 };
        if play.flags.get_clear(this.actor.room) {
            this.alpha = 255;
            this.setup_action(Action::DoNothing);
        } else {
            this.bg = Some(set_bg_actor(play, &this.actor, OBJECT, "gIllusionRoomCol", 0));
        }
        Box::new(this)
    }

    /// `EnBlkobj_DarkLinkFight`.
    fn dark_link_fight(&mut self, play: &mut PlayState) {
        if self.timer == 0 {
            if play.actors.find(ACTOR_EN_TORCH2, ACTORCAT_BOSS).is_none() {
                play.flags.set_clear(self.actor.room);
                self.timer += 1;
            }
            return;
        }
        let before = self.timer;
        self.timer += 1;
        if before > 100 {
            self.alpha += ((self.timer - 100) >> 2).min(5);
            if self.alpha > 255 {
                self.alpha = 255;
                self.setup_action(Action::DoNothing);
                self.delete_bg(play);
            }
        }
    }

    fn delete_bg(&mut self, play: &mut PlayState) {
        if let Some(bg) = self.bg.take() {
            play.col.dyna.delete_bg_actor(bg);
        }
    }
}

impl ActorImpl for EnBlkobj {
    actor_base!();

    /// `EnBlkobj_Destroy`. (The C deletes the bg actor again after the fight: a no-op here.)
    fn destroy(&mut self, play: &mut PlayState) {
        self.delete_bg(play);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        self.bg.filter(|&b| b != eng_collision::dyna::BG_ACTOR_MAX)
    }

    /// `EnBlkobj_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            // EnBlkobj_Wait.
            Action::Wait => {
                if self.actor.xz_dist_to_player < 120.0 {
                    self.setup_action(Action::SpawnDarkLink);
                }
                if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
                    p.change_state_flags2(STATE2_26, 0);
                }
            }
            // EnBlkobj_SpawnDarkLink.
            Action::SpawnDarkLink => {
                if self.actor.flags & ACTOR_FLAG_INSIDE_CULLING_VOLUME == 0 {
                    if let Err(e) = play.actor_spawn(ACTOR_EN_TORCH2, self.actor.world_pos, [0, self.actor.yaw_towards_player, 0], 0) {
                        log::error!("En_Blkobj: En_Torch2: {e:?}");
                    }
                    self.setup_action(Action::DarkLinkFight);
                }
            }
            Action::DarkLinkFight => self.dark_link_fight(play),
            Action::DoNothing => {}
        }
    }

    /// `EnBlkobj_Draw`, `EnBlkobj_DrawAlpha`: both in the XLU buffer, one at 255 with the opaque
    /// render mode.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        for (dl, alpha) in [(0, self.alpha), (1, 255 - self.alpha)] {
            if alpha != 0 {
                let mut sv = SegmentValues::default();
                sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
                sv.env[SEG_ENV as usize] = Some([0, 0, 0, alpha as u8]);
                out.xlu.push(DrawCmd {
                    mesh: MeshKey::named(keys::bake(&bake_name(dl, alpha != 255))),
                    transform: actor_draw_matrix(rs),
                    bones: Vec::new(),
                    params: DrawParams { segments: Some(sv), ..Default::default() },
                });
            }
        }
    }
}
