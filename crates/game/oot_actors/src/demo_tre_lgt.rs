//! `Demo_Tre_Lgt` (`ovl_Demo_Tre_Lgt/z_demo_tre_lgt.c`): the light that rises out of a big
//! chest as it opens on a major item. `En_Box` spawns it as its child; on the chest's frame 10
//! it starts its curve animation from the chest's frame, fades its two parts' alphas
//! (`unk_170`, `unk_174`), flashes (`NA_SE_EV_TRE_BOX_FLASH`) past its frame 30, and goes at
//! the animation's end.
//!
//! Drawn while it plays, a curve skeleton (`gTreasureChestCurveSkel`, `oot_game::skel_curve`)
//! whose five parts are translucent, their texture scrolling: limb 1 at `unk_170`'s alpha, the
//! others at `unk_174`'s. The whole overlay is ported.
//!
//! Params: none (`En_Box` spawns it with 0xFFFF, read by nothing).
//! Flags: none.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, cur_sfx_pos};
use oot_game::audio::sfx::{NA_SE_EV_TRE_BOX_FLASH, SfxF32, SfxS8};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skel_curve::{CurveAnimation, SkelCurve};
use oot_game::sys_matrix::MtxF;

use crate::en_box::EnBox;

/// `ACTOR_DEMO_TRE_LGT` (`actor_table.h`: 0x00AA).
pub const ACTOR_DEMO_TRE_LGT: i16 = 0x00AA;

/// `Demo_Tre_Lgt_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DEMO_TRE_LGT, name: "Demo_Tre_Lgt", category: ACTORCAT_ITEMACTION, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "object_box", schema: &oot_game::actor_schema::ActorSchema::NONE };

/// `DemoTreLgtInfo` (`sDemoTreLgtInfo`, by `linkAge`): `startFrame`, `endFrame`, `unk_08`,
/// `unk_0C`.
const INFO: [[f32; 4]; 2] = [[1.0, 136.0, 190.0, 40.0], [1.0, 136.0, 220.0, 50.0]];

/// `DemoTreLgtAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `DEMO_TRE_LGT_ACTION_WAIT`: `func_8099375C`.
    Wait,
    /// `DEMO_TRE_LGT_ACTION_ANIMATE`: `func_80993848`.
    Animate,
}

/// `sAnimations`, by `linkAge`.
const ANIMATIONS: [&str; 2] = ["gTreasureChestCurveAnim_4B60", "gTreasureChestCurveAnim_4F70"];

/// `gTreasureChestCurveSkel`'s limbs with a list, each its translucent one (the XMLs name none of
/// them: 0x59D0, 0x5C48, 0x5B80, 0x5D10 and 0x5AB8 in the object), and its bake.
const LIMBS: [(usize, &str, &str); 5] = [
    (1, "object_box_Vtx_005990+0x40", "Demo_Tre_Lgt/limb1"),
    (4, "object_box_Vtx_005990+0x2B8", "Demo_Tre_Lgt/limb4"),
    (7, "object_box_Vtx_005990+0x1F0", "Demo_Tre_Lgt/limb7"),
    (10, "object_box_Vtx_005990+0x380", "Demo_Tre_Lgt/limb10"),
    (13, "object_box_Vtx_005990+0x128", "Demo_Tre_Lgt/limb13"),
];

/// The bakes' own segment for the draw's colours.
const SEG_COLOR: u8 = 0x0A;

/// `DemoTreLgt_OverrideLimbDraw`'s scroll on segment 8.
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, frames.wrapping_mul(2) % 256, 0, 64, 32, 1, frames.wrapping_mul(2).wrapping_neg() % 256, 0, 64, 32)
}

/// `DemoTreLgt_Draw`'s: the limbs' lists, prim (0, 0x80, 255, 255, 180, alpha) and env
/// (200, 255, 0, 0) before them.
pub fn bakes() -> Vec<MeshBake> {
    let colors = BakeSegment::Dynamic(vec![(0xFA00_0080, 0xFFFF_B4FF), (0xFB00_0000, 0xC8FF_0000), (0xDF00_0000, 0)]);
    LIMBS
        .iter()
        .map(|&(_, dl, name)| MeshBake {
            name: name.into(),
            object: PROFILE.object.into(),
            segments: vec![(SEG_COLOR, colors.clone()), (8, BakeSegment::Dynamic(scroll(0)))],
            prelude: vec![SEG_COLOR],
            body: BakeBody::DLists(vec![(PROFILE.object.into(), dl.into())]),
        })
        .collect()
}

pub struct DemoTreLgt {
    pub actor: Actor,
    pub skel_curve: SkelCurve,
    pub action: Action,
    /// `unk_170`, `unk_174`: the two parts' alphas.
    pub unk_170: u32,
    pub unk_174: u32,
    pub status: u8,
}

impl DemoTreLgt {
    /// `DemoTreLgt_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut skel_curve = SkelCurve::default();
        if let Some(a) = &play.assets {
            match a.pack.curve_skeleton(PROFILE.object, "gTreasureChestCurveSkel") {
                Ok(skel) => {
                    skel_curve.init(Arc::new(skel));
                }
                Err(e) => log::error!("Demo_Tre_Lgt: {e:#}"),
            }
        }
        Box::new(DemoTreLgt { actor, skel_curve, action: Action::Wait, unk_170: 255, unk_174: 255, status: 0 })
    }

    /// `sAnimations[linkAge]`.
    fn animation(play: &PlayState) -> Arc<CurveAnimation> {
        let name = ANIMATIONS[if play.save.adult { 0 } else { 1 }];
        let anim = play.assets.as_ref().and_then(|a| a.pack.curve_animation(PROFILE.object, name).map_err(|e| log::error!("Demo_Tre_Lgt: {e:#}")).ok());
        // (Without the pack: no curves, the frames still count.)
        Arc::new(anim.unwrap_or(CurveAnimation { knot_counts: Vec::new(), interpolation_data: Vec::new(), constant_data: Vec::new(), unk_0c: 0, frame_count: 0 }))
    }

    fn info(play: &PlayState) -> [f32; 4] {
        INFO[if play.save.adult { 0 } else { 1 }]
    }

    /// `func_8099375C`: on the chest's frame 10 (its parent's), `func_809937B4`.
    fn func_8099375c(&mut self, play: &mut PlayState) {
        let chest = self.actor.parent.and_then(|h| play.actors.downcast::<EnBox>(h)).and_then(|c| c.skel.as_ref()).map(|s| (s.on_frame(10.0), s.cur_frame));
        if let Some((true, cur_frame)) = chest {
            self.func_809937b4(play, cur_frame);
        }
    }

    /// `func_809937B4`: the age's animation from the chest's frame to `endFrame + unk_08`, and
    /// its first step.
    fn func_809937b4(&mut self, play: &mut PlayState, current_frame: f32) {
        self.action = Action::Animate;
        let i = Self::info(play);
        self.skel_curve.set_anim(Self::animation(play), 1.0, i[1] + i[2], current_frame, 1.0);
        self.skel_curve.update(play.r_update_rate as i32);
    }

    /// `func_80993848`: the alphas by the frame, the flash once past frame 30, and the end.
    fn func_80993848(&mut self, play: &mut PlayState) {
        let current_frame = self.skel_curve.cur_frame;
        let i = Self::info(play);
        if current_frame < i[1] {
            self.unk_170 = 255;
        } else if current_frame <= i[1] + i[2] {
            self.unk_170 = ((((i[1] - current_frame) / i[2]) * 255.0) + 255.0) as u32;
        } else {
            self.unk_170 = 0;
        }
        if current_frame < i[3] {
            self.unk_174 = 255;
        } else if current_frame < i[3] + 10.0 {
            self.unk_174 = ((((i[3] - current_frame) / 10.0) * 255.0) + 255.0) as u32;
        } else {
            self.unk_174 = 0;
        }
        if current_frame > 30.0 && self.status & 1 == 0 {
            self.status |= 1;
            let pos = cur_sfx_pos(play);
            play.audio.play_sfx_general(NA_SE_EV_TRE_BOX_FLASH, pos, 4, SfxF32::One, SfxF32::One, SfxS8::Zero);
        }
        if self.skel_curve.update(play.r_update_rate as i32) {
            self.actor.kill();
        }
    }
}

impl ActorImpl for DemoTreLgt {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DemoTreLgt_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.func_8099375c(play),
            Action::Animate => self.func_80993848(play),
        }
    }

    /// `DemoTreLgt_Destroy`.
    fn destroy(&mut self, _play: &mut PlayState) {
        self.skel_curve.destroy();
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }

    /// `DemoTreLgt_Draw`: the curve skeleton at level of detail 1, `DemoTreLgt_OverrideLimbDraw`'s
    /// scroll and prim colour before each limb.
    /// @bug (game): the override returns nothing; what `v0` holds happens to be true, so the limbs draw.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.action != Action::Animate {
            return;
        }
        let mut sc = self.skel_curve.clone();
        for d in sc.draw(MtxF::from_mat4(actor_draw_matrix(rs)), 1, &mut |_, _| true, &mut |_, _| {}) {
            let Some(&(_, _, bake)) = LIMBS.iter().find(|l| l.0 == d.limb && d.list == 1) else {
                log::warn!("Demo_Tre_Lgt: limb {} list {} has no bake", d.limb, d.list);
                continue;
            };
            let alpha = if d.limb == 1 { self.unk_170 } else { self.unk_174 };
            let mut sv = SegmentValues::default();
            sv.read(8, &scroll(play.state_frames));
            sv.prim[SEG_COLOR as usize] = Some([255, 255, 180, alpha as u8]);
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: d.mtx.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
