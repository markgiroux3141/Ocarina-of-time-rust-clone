//! `Magic_Wind` (`ovl_Magic_Wind/z_magic_wind.c`): Farore's Wind's whirl, two cylinders of green
//! wind round Player (a curve skeleton, `kit_world::skel_curve`), which Player's casting spawns
//! (`Player_SpawnMagicSpell`, params 0): 30 frames until he raises his hand, then it grows over its
//! animation, `NA_SE_PL_MAGIC_WIND_NORMAL` with it, stands 50 frames and fades over 30 (the
//! vertices' alphas, `sAlphaUpdVals`'). Params 1 is the whirl run backwards, shrinking away with
//! `NA_SE_PL_MAGIC_WIND_WARP`: nothing in the game spawns it.
//!
//! What the spell does (the point set, the question, the warp) is Player's
//! (`Player_Action_808507F4`, `Player_Action_8085063C`), and the ball of light the scene's
//! (`kit_world::farores_wind`). Gone, its destroy is `Magic_Reset`; a correct song ends it
//! (`crate::arrow_elements`).
//!
//! The whole overlay is ported. (`sCylinderVtx`'s alphas are the overlay's data, so they'd last from
//! one whirl to the next: only params 1's would show it, and its are the file's here.)
//!
//! Params: `params` whole: 0 the whirl growing, 1 shrinking.
//! Flags: none.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use kit_world::actor::Actor;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, player_play_sfx};
use kit_world::actor_schema::{ActorSchema, Field, Kind};
use kit_world::audio::sfx::{NA_SE_PL_MAGIC_WIND_NORMAL, NA_SE_PL_MAGIC_WIND_WARP};
use kit_world::pack::{BakeBody, BakeSegment, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::skel_curve::SkelCurve;
use kit_world::sys_matrix::MtxF;

use crate::arrow_elements::{FLAGS, song_effect_out};
use crate::oceff_wipe::FrustumVertices;

/// `ACTOR_MAGIC_WIND` (`actor_table.h`: 0x009E).
pub const ACTOR_MAGIC_WIND: i16 = 0x009E;

/// `Magic_Wind_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_MAGIC_WIND, name: "Magic_Wind", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// `this->actor.params`.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "the whirl growing round Link"), (1, "the whirl shrinking away")]), "growing (0) or shrinking (1)");

/// Magic_Wind's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sAlphaUpdVals`: `sCylinderVtx`'s vertices whose alpha fades.
const ALPHA_UPD_VALS: [u8; 18] = [0x00, 0x03, 0x04, 0x07, 0x09, 0x0A, 0x0D, 0x0F, 0x11, 0x12, 0x15, 0x16, 0x19, 0x1B, 0x1C, 0x1F, 0x21, 0x23];

const FILE: &str = "ovl_Magic_Wind";
/// The limbs' lists (limb 1 `sInnerCylinderDL`, limb 2 `sOuterCylinderDL`), each with its scroll's
/// segment and where its vertices start in `sCylinderVtx`.
const LIMBS: [(&str, &str, u8, usize); 2] = [("Magic_Wind/inner", "sInnerCylinderDL", 8, 0), ("Magic_Wind/outer", "sOuterCylinderDL", 9, 18)];

/// `MagicWind_OverrideLimbDraw`'s scroll for limb `limb` (1 or 2) at `play->state.frames`.
fn scroll(limb: usize, f: u32) -> Vec<(u32, u32)> {
    let [x1, y1, x2, y2] = if limb == 1 { [9, 0xF, 0xF, 0x1E] } else { [3, 5, 6, 0xA] };
    let m = |k: u32| f.wrapping_mul(k) & 0xFF;
    gfx_two_tex_scroll(0, m(x1), 0xFF - m(y1), 0x40, 0x40, 1, m(x2), 0xFF - m(y2), 0x40, 0x40)
}

pub fn bakes() -> Vec<MeshBake> {
    LIMBS
        .iter()
        .enumerate()
        .map(|(i, &(name, dl, seg, _))| MeshBake {
            name: name.into(),
            object: "gameplay_keep".into(),
            segments: vec![(seg, BakeSegment::Dynamic(scroll(i + 1, 0)))],
            prelude: vec![],
            body: BakeBody::DLists(vec![(FILE.into(), dl.into())]),
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `MagicWind_WaitForTimer`.
    WaitForTimer,
    /// `MagicWind_Grow`.
    Grow,
    /// `MagicWind_WaitAtFullSize`.
    WaitAtFullSize,
    /// `MagicWind_FadeOut`.
    FadeOut,
    /// `MagicWind_Shrink`.
    Shrink,
}

pub struct MagicWind {
    pub actor: Actor,
    pub skel_curve: SkelCurve,
    pub timer: i16,
    pub action: Action,
    /// `MagicWind_UpdateAlpha`'s last (`None`: the file's own alphas).
    pub alpha: Option<u8>,
    vertices: [Option<Arc<FrustumVertices>>; 2],
}

impl MagicWind {
    /// `MagicWind_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let vertices = LIMBS.map(|(name, _, _, first)| {
            FrustumVertices::load(play, name).map(|v| {
                // The array's start, not the limb's first vertex.
                let mut v = (*v).clone();
                v.base -= first as u32 * 16;
                Arc::new(v)
            })
        });
        let mut this = MagicWind { actor, skel_curve: SkelCurve::default(), timer: 0, action: Action::WaitForTimer, alpha: None, vertices };
        let curves = play.assets.as_ref().and_then(|a| {
            let skel = a.pack.curve_skeleton(FILE, "sSkel").map_err(|e| log::error!("Magic_Wind: {e:#}")).ok()?;
            let anim = a.pack.curve_animation(FILE, "sAnim").map_err(|e| log::error!("Magic_Wind: {e:#}")).ok()?;
            Some((Arc::new(skel), Arc::new(anim)))
        });
        this.actor.room = -1;
        let backwards = TYPE.get(this.actor.params) == 1;
        if let Some((skel, anim)) = curves {
            this.skel_curve.init(skel);
            if backwards {
                this.skel_curve.set_anim(anim, 60.0, 0.0, 60.0, -1.0);
            } else {
                this.skel_curve.set_anim(anim, 0.0, 60.0, 0.0, 1.0);
            }
        }
        if backwards {
            this.action = Action::Shrink;
            log::debug!("Magic_Wind: Start displaying");
            if let Some(p) = play.player {
                player_play_sfx(play, p, NA_SE_PL_MAGIC_WIND_WARP);
            }
        } else {
            this.timer = 29;
        }
        Box::new(this)
    }

    /// `MagicWind_UpdateAlpha`.
    fn update_alpha(&mut self, alpha: f32) {
        self.alpha = Some((alpha * 255.0) as i32 as u8);
    }
}

impl ActorImpl for MagicWind {
    crate::helpers::actor_base!();

    /// `MagicWind_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if song_effect_out(play) {
            self.actor.kill();
            return;
        }
        let rate = play.r_update_rate as i32;
        match self.action {
            Action::WaitForTimer => {
                if self.timer > 0 {
                    self.timer -= 1;
                    return;
                }
                log::debug!("Magic_Wind: Start displaying");
                if let Some(p) = play.player {
                    player_play_sfx(play, p, NA_SE_PL_MAGIC_WIND_NORMAL);
                }
                self.update_alpha(1.0);
                self.action = Action::Grow;
                self.skel_curve.update(rate);
            }
            Action::Grow => {
                if self.skel_curve.update(rate) {
                    self.action = Action::WaitAtFullSize;
                    self.timer = 50;
                }
            }
            Action::WaitAtFullSize => {
                if self.timer > 0 {
                    self.timer -= 1;
                } else {
                    self.action = Action::FadeOut;
                    self.timer = 30;
                }
            }
            Action::FadeOut => {
                if self.timer > 0 {
                    self.update_alpha(self.timer as f32 * (1.0 / 30.0));
                    self.timer -= 1;
                } else {
                    self.actor.kill();
                }
            }
            Action::Shrink => {
                if self.skel_curve.update(rate) {
                    self.actor.kill();
                }
            }
        }
    }
    /// `MagicWind_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        self.skel_curve.destroy();
        play.magic_reset();
    }
    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// `MagicWind_Draw`: `SETUPDL_25`, the curve skeleton at level of detail 1.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.action == Action::WaitForTimer {
            return;
        }
        let mut sc = self.skel_curve.clone();
        for d in sc.draw(MtxF::from_mat4(actor_draw_matrix(rs)), 1, &mut |_, _| true, &mut |_, _| {}) {
            let Some(&(bake, _, seg, _)) = d.limb.checked_sub(1).and_then(|i| LIMBS.get(i)).filter(|_| d.list == 1) else {
                log::warn!("Magic_Wind: limb {} list {} has no bake", d.limb, d.list);
                continue;
            };
            let mut sv = SegmentValues::default();
            sv.read(seg, &scroll(d.limb, play.state_frames));
            let vertex_colors = self.vertices[d.limb - 1].as_ref().zip(self.alpha).map(|(v, a)| v.with_alphas(|i| ALPHA_UPD_VALS.contains(&(i as u8)).then_some(a)));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: d.mtx.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), vertex_colors, ..Default::default() } });
        }
    }
}
