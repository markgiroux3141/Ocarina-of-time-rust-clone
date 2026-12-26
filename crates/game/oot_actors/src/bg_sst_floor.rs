//! `Bg_Sst_Floor` (`ovl_Bg_Sst_Floor/z_bg_sst_floor.c`): Bongo Bongo's drum, the floor of the Shadow
//! Temple's boss room: a skin 600 in radius that sinks and springs back when it's struck.
//!
//! A strike (`params` 1, `BONGOFLOOR_HIT`) comes from Bongo Bongo's hands and head (`boss_sst`), or
//! from Link landing on it from over 1000 up, which it sounds itself
//! (`NA_SE_EN_SHADEST_TAIKO_HIGH`). It throws Link up if he stands on it (not hanging from or
//! climbing up its edge), and every item lying at height 0: 9 a frame from 250 in from the rim to
//! the middle, less nearer the rim (`PLAYER_STATE1_13`, `_14`: his hanging and climbing up). Then
//! the skin swings for 28 frames on a 4-frame sine (`drumPhase`) whose height starts at 80 and
//! loses 5 a frame (`drumAmp`).
//!
//! The drawn skin is `gBongoDrumDL`, a cone 400 (model units) deep, scaled in height by the swing:
//! flat at rest. The collision's nine middle vertices are written to the same height each frame
//! (`gBongoDrumCol`, in the object's memory; here in a header of the actor's own, the only one made
//! from it), and the dynapoly lookup rebuilt.
//!
//! It also sets the room's camera: `CAM_SET_BOSS_BONGO` while Link is above it and under 1000 up,
//! else `CAM_SET_DUNGEON0`.
//!
//! Both are in the drum's own units, a tenth of the world's: a swing of 80 moves the skin 8. (The
//! collision's height is written as `home.pos.y` plus the swing in those units: right only for a drum
//! at height 0, as the room's is.)
//!
//! Placed nowhere: Bongo Bongo's head spawns it at the middle of its room (`SCENE_SHADOW_TEMPLE_BOSS`),
//! (-50, 0, 0), params 0.
//!
//! **Params**: `BONGOFLOOR_REST` (0), `BONGOFLOOR_HIT` (1) to be struck in its first frame; other
//! actors write it.
//! **Flags**: none.

use std::f32::consts::PI;
use std::sync::Arc;

use eng_collision::collision::CollisionHeader;
use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource, DYNA_INTERACT_PLAYER_ABOVE, DYNA_INTERACT_PLAYER_ON_TOP, DYNA_TRANSFORM_POS};
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{f2s, step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ACTORCAT_MISC, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_DUNGEON0};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_mori::actor_base;
use crate::boss_sst::{NA_SE_EN_SHADEST_TAIKO_HIGH, OBJECT};
use crate::en_item00::ACTOR_EN_ITEM00;
use crate::player::{Player, STATE1_13, STATE1_14};

/// `ACTOR_BG_SST_FLOOR` (`actor_table.h`).
pub const ACTOR_BG_SST_FLOOR: i16 = 0x0166;
/// `BgSstFloorParams`.
pub const BONGOFLOOR_REST: i16 = 0;
pub const BONGOFLOOR_HIT: i16 = 1;

/// `CAM_SET_BOSS_BONGO` (`camera.h`).
pub const CAM_SET_BOSS_BONGO: i16 = 0x0C;

const COLLISION: &str = "gBongoDrumCol";
/// The vertices of `gBongoDrumCol` the update writes the y of: its middle and the ring round it.
pub const DRUM_COL_VERTICES: [usize; 9] = [0, 1, 2, 3, 4, 7, 9, 11, 13];

const BAKE: &str = "Bg_Sst_Floor/drum";

/// `Bg_Sst_Floor_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_SST_FLOOR,
    name: "Bg_Sst_Floor",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->dyna.actor.params`.
pub const STRUCK: Field = Field::whole("params", Kind::Named(&[(BONGOFLOOR_REST as i32, "BONGOFLOOR_REST"), (BONGOFLOOR_HIT as i32, "BONGOFLOOR_HIT")]), "1: struck, once (Bongo Bongo writes it)");

/// Bg_Sst_Floor's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[STRUCK], flags: &[], todo: false, objects: &[], texts: &[] };

/// `BgSstFloor_Draw`'s mesh: `gBongoDrumDL` after `Gfx_SetupDL_25Opa`.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::DLists(vec![(OBJECT.into(), "gBongoDrumDL".into())]) }]
}

pub struct BgSstFloor {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// `gBongoDrumCol` as the update last wrote it.
    pub col: Option<Arc<CollisionHeader>>,
    pub drum_phase: i16,
    pub drum_amp: i16,
    pub drum_height: i16,
}

/// How hard a strike throws what's `xz_dist` from the middle: 9 at 250 in from the rim and over.
fn thrown(dist_from_rim: f32) -> f32 {
    9.0 * dist_from_rim.min(350.0) * (1.0 / 350.0)
}

impl BgSstFloor {
    /// `BgSstFloor_Init`: scale 0.1 (`sInitChain`), its collision (`DYNA_TRANSFORM_POS`).
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.1);
        let col = play.assets.as_ref().and_then(|a| a.pack.collision(&keys::collision(OBJECT, COLLISION)).map(Arc::new).map_err(|e| log::error!("Bg_Sst_Floor: {e:#}")).ok());
        let r = actor.shape_rot;
        let source = BgActorSource { pos: actor.world_pos, shape_rot: [r.x, r.y, r.z], scale: actor.scale, shape_y_offset: actor.shape_y_offset };
        let bg = col.clone().map_or(BG_ACTOR_MAX, |c| play.col.dyna.set_bg_actor(c, source, DYNA_TRANSFORM_POS));
        Box::new(BgSstFloor { actor, bg, col, drum_phase: 0, drum_amp: 0, drum_height: 0 })
    }

    /// The strike: the swing begun, Link and the items thrown.
    fn strike(&mut self, play: &mut PlayState) {
        self.drum_amp = 80;
        self.actor.params = BONGOFLOOR_REST;
        self.drum_phase = 28;
        let on_top = play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ON_TOP);
        if on_top
            && let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h))
            && p.state1 & (STATE1_13 | STATE1_14) == 0
        {
            let dist_from_rim = 600.0 - self.actor.xz_dist_to_player;
            if dist_from_rim > 0.0 {
                p.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
                p.actor.velocity.y = thrown(dist_from_rim);
            }
        }
        for h in play.actors.category(ACTORCAT_MISC).to_vec() {
            let Some(item) = play.actors.actor_mut(h) else { continue };
            if item.id != ACTOR_EN_ITEM00 || item.world_pos.y != 0.0 {
                continue;
            }
            let d = item.world_pos - self.actor.world_pos;
            let xz_dist = (d.x * d.x + d.z * d.z).sqrt();
            if xz_dist < 600.0 {
                item.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH);
                item.velocity.y = thrown(600.0 - xz_dist);
            }
        }
    }

    /// The collision's middle at the drum's height, and `DynaPoly_InvalidateLookup`.
    fn move_vertices(&mut self, play: &mut PlayState) {
        let y = f2s(self.actor.home_pos.y + self.drum_height as f32);
        if let Some(old) = &self.col
            && DRUM_COL_VERTICES.iter().any(|&i| old.vertices.get(i).is_some_and(|v| v[1] != y))
        {
            let mut new = (**old).clone();
            for &i in &DRUM_COL_VERTICES {
                if let Some(v) = new.vertices.get_mut(i) {
                    v[1] = y;
                }
            }
            let new = Arc::new(new);
            play.col.dyna.replace_shared_header(old, new.clone());
            self.col = Some(new);
        }
        play.col.dyna.invalidate_lookup();
    }
}

impl ActorImpl for BgSstFloor {
    actor_base!();

    /// `BgSstFloor_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let above = play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ABOVE);
        play.camera_change_setting(CAM_ID_MAIN, if above && self.actor.y_dist_to_player < 1000.0 { CAM_SET_BOSS_BONGO } else { CAM_SET_DUNGEON0 });
        let fall_distance = play.player.and_then(|h| play.actors.downcast::<Player>(h)).map_or(0, |p| p.fall_distance);
        if play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ON_TOP) && fall_distance > 1000 {
            self.actor.params = BONGOFLOOR_HIT;
            audio_play_actor_sfx2(play, NA_SE_EN_SHADEST_TAIKO_HIGH);
        }
        if STRUCK.get(self.actor.params) == BONGOFLOOR_HIT {
            self.strike(play);
        }
        self.drum_height = f2s((self.drum_phase as f32 * (PI / 2.0)).sin() * -(self.drum_amp as f32));
        step_to_s(&mut self.drum_amp, 0, 5);
        self.move_vertices(play);
        if self.drum_phase != 0 {
            self.drum_phase -= 1;
        }
    }

    /// `BgSstFloor_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.values = vec![self.drum_height as f32];
        r
    }

    /// `BgSstFloor_Draw`: the skin, its depth by the swing.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let &[height] = &rs.values[..] else { return };
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKE)),
            transform: actor_draw_matrix(rs) * Mat4::from_scale(Vec3::new(1.0, height * -0.0025, 1.0)),
            bones: Vec::new(),
            params: Default::default(),
        });
    }
}
