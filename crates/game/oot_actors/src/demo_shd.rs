//! `Demo_Shd` (`ovl_Demo_Shd/z_demo_shd.c`): the shadow that flies over Kakariko, Bongo Bongo's, in
//! the Nocturne of Shadow's cutscene.
//!
//! The original places one, in Kakariko Village's (`spot01`) layer 4, the Nocturne's cutscene, at
//! the scene's origin (its x and y are made 0 there whatever its placement; its z is kept).
//!
//! It draws nothing of itself but follows two cues of the script (`func_80991298`): while channel
//! 0's (then 1's) cue is a 2 the matching trail of shadow is drawn (`D_80993390`, the way out of the
//! well; `D_809934B8`, over the village), its texture scrolling 5 a frame along it from the cue's
//! start x. Any other cue on the channel ends it; no cue at all leaves it as it is. At the script's
//! frames 800 and 1069, with a cue on either channel, the sound of its coming out and of its hovering
//! (`Audio_PlayCutsceneEffectsSequence`).
//!
//! The whole overlay is ported. The draws are two bakes of the overlay's own lists: the material
//! (`D_809932D0`), the scroll, the trail. (With neither trail the C still sends the material, which
//! shows nothing.)
//!
//! Its colour is (`NOISE` - env) * prim + env, prim (0, 50, 100) and env (50, 20, 0): brown,
//! shimmering towards blue pixel by pixel. The renderer has no combiner noise (it reads as 0,
//! docs/SPIKE-01-findings.md), so here it's a flat dark brown.
//!
//! Params: `params` isn't read.
//! Flags: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::pack::{MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::oceff_wipe::{SEG_SCROLL, wipe_bake};

/// `ACTOR_DEMO_SHD` (`actor_table.h`: 0x0119).
pub const ACTOR_DEMO_SHD: i16 = 0x0119;

/// `Demo_Shd_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_DEMO_SHD,
    name: "Demo_Shd",
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// The params, which it doesn't read.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// Demo_Shd's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[UNUSED], flags: &[], todo: false, objects: &[], texts: &[] };

/// `SEQ_CS_EFFECTS_*` (`sequence.h`).
const SEQ_CS_EFFECTS_BONGO_HOVER: u8 = 0x8;
const SEQ_CS_EFFECTS_BONGO_EMERGES: u8 = 0x9;

/// Channel 0's trail (`unk_14C & 1`).
pub const BAKE_1: &str = "Demo_Shd/1";
/// Channel 1's trail (`unk_14C & 2`).
pub const BAKE_2: &str = "Demo_Shd/2";
const OVERLAY: &str = "ovl_Demo_Shd";

/// The meshes `DemoShd_Draw` draws.
pub fn bakes() -> Vec<MeshBake> {
    vec![
        wipe_bake(BAKE_1, OVERLAY, Vec::new(), &["D_809932D0"], &["D_80993390"], scroll(0)),
        wipe_bake(BAKE_2, OVERLAY, Vec::new(), &["D_809932D0"], &["D_809934B8"], scroll(0)),
    ]
}

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0x3FF - ((unk_14E * 5) & 0x3FF), 16, 256, 1, 0,
/// 255 - ((unk_14E * 5) & 255), 32, 32)`.
fn scroll(unk_14e: u32) -> Vec<(u32, u32)> {
    let t = unk_14e.wrapping_mul(5);
    gfx_two_tex_scroll(0, 0, 0x3FF - (t & 0x3FF), 16, 256, 1, 0, 255 - (t & 255), 32, 32)
}

pub struct DemoShd {
    pub actor: Actor,
    /// `unk_14C`: the trails drawn (1 channel 0's, 2 channel 1's).
    pub unk_14c: u8,
    /// `unk_14E`: how far along the trail's texture is.
    pub unk_14e: u16,
}

impl DemoShd {
    /// `DemoShd_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = DemoShd { actor, unk_14c: 0, unk_14e: 0 };
        this.actor.scale = Vec3::splat(0.4);
        this.actor.world_pos.y = 0.0;
        this.actor.world_pos.x = 0.0;
        Box::new(this)
    }

    /// `func_80991298`'s answer to a channel's cue: `bit` set while it's a 2, the scroll from its
    /// start x as it begins.
    fn cue(&mut self, cue: Option<CsCmdActorCue>, bit: u8) {
        let Some(cue) = cue else { return };
        if cue.action == 2 {
            if self.unk_14c & bit == 0 {
                self.unk_14e = cue.start_pos.x as u16;
            }
            self.unk_14c |= bit;
        } else {
            self.unk_14c &= !bit;
        }
    }

    /// `func_80991298`.
    fn func_80991298(&mut self, play: &mut PlayState) {
        let channel = |i: usize| if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions.get(i).copied().flatten() } else { None };
        let (cue0, cue1) = (channel(0), channel(1));
        if cue0.is_some() || cue1.is_some() {
            if play.cs_ctx.frames == 800 {
                play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_BONGO_EMERGES);
            }
            if play.cs_ctx.frames == 1069 {
                play.audio.play_cutscene_effects_sequence(SEQ_CS_EFFECTS_BONGO_HOVER);
            }
        }
        self.cue(cue0, 1);
        self.cue(cue1, 2);
        self.unk_14e = self.unk_14e.wrapping_add(1);
    }
}

impl ActorImpl for DemoShd {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `DemoShd_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.func_80991298(play);
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.unk_14c as u32, self.unk_14e as u32];
        rs
    }
    /// `DemoShd_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [unk_14c, unk_14e] = rs.switches[..] else { return };
        let bake = if unk_14c & 1 != 0 {
            BAKE_1
        } else if unk_14c & 2 != 0 {
            BAKE_2
        } else {
            return;
        };
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(unk_14e));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
