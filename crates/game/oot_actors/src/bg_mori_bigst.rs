//! `Bg_Mori_Bigst` (`ovl_Bg_Mori_Bigst/z_bg_mori_bigst.c`): the Forest Temple's falling ceiling over
//! the Stalfos fight for the bow, a DynaPoly actor of `object_mori_objects` (`gMoriBigstCol`,
//! `gMoriBigstDL`, its textures `object_mori_tex`'s).
//!
//! It hangs 270 above its home until its switch flag is set (then it lies at home: the floor of the
//! room's upper storey). Once `object_mori_tex` is in, with the room cleared (its two placed
//! `En_Test`s beaten) and Link above 700 (`BgMoriBigst_WaitForMoriTex`; otherwise nothing more
//! happens until the room is loaded again): the fight. The clear flag comes off while the Stalfos of
//! type 1 is spawned at (209, 827, -3320), so its init doesn't kill it, and goes back on. The
//! Stalfos count is in `home.rot.z`, which each takes one off as it dies (`En_Test`'s parent). At 0,
//! with Link at the home's height less 5 or above: the ceiling falls (`BgMoriBigst_Fall`, gravity
//! -0.5, at most 12 a frame) with one-point 3220 (72 frames), lands with `NA_SE_EV_STONE_BOUND`, a
//! quake, the camera's return (1020) and Link crouching (`PLAYER_CSACTION_60`); 18 frames later the
//! pair of type 5 drops on it, at (70, 827, -3383) and (170, 827, -3260). Both beaten and Link out
//! of his cutscene: the switch flag, and the chest's chime is `En_Box`'s. Link standing over it
//! turns the room to light setting 6.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple's room 6: 0x1500 at (209, 827, -3320) (switch 0x15, the doors'
//! and the bow chest's).
//!
//! Params: `switchFlag` bits 8 to 13 (set: the fight done, the ceiling down).
//! Flags: reads and sets switch flag `switchFlag`; reads the room's clear flag, and takes it off and
//! puts it back round each spawn.

use eng_collision::dyna::DYNA_INTERACT_PLAYER_ABOVE;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_3;

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_BIGST` (`actor_table.h`: 0x0086).
pub const ACTOR_BG_MORI_BIGST: i16 = 0x0086;
/// `ACTOR_EN_TEST` (`actor_table.h`: 0x0002).
pub const ACTOR_EN_TEST: i16 = 0x0002;
pub const COLLISION: &str = "gMoriBigstCol";
pub const DL: &str = "gMoriBigstDL";
const BAKE: &str = "Bg_Mori_Bigst/ceiling";

/// `NA_SE_EV_STONE_BOUND` (`environmentbank_table.h`: 0x281D).
pub const NA_SE_EV_STONE_BOUND: u16 = 0x281D;
/// `PLAYER_CSACTION_60` (`player.h`): Link crouches from the shock (`gPlayerAnim_link_shagamu_demo`).
const PLAYER_CSACTION_60: u8 = 60;
/// The fall's camera, and the return to Link (`OnePointCutscene_Init(play, 3220, 72, ..)`, `1020, 8`).
pub const ONEPOINT_FALL: i16 = 3220;
pub const ONEPOINT_RETURN: i16 = 1020;
/// How far up it hangs (`home.pos.y + 270.0f`).
pub const HANG_HEIGHT: f32 = 270.0;
/// `Actor_SpawnAsChild(.., ACTOR_EN_TEST, ..)`'s: type 1, then two of type 5.
pub const STALFOS: Vec3 = Vec3::new(209.0, 827.0, -3320.0);
pub const STALFOS_PAIR: [Vec3; 2] = [Vec3::new(70.0, 827.0, -3383.0), Vec3::new(170.0, 827.0, -3260.0)];

/// `Bg_Mori_Bigst_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_BIGST,
    name: "Bg_Mori_Bigst",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 8, 6)`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set: the fight done, the ceiling down; the pair of Stalfos sets it");

/// Bg_Mori_Bigst's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set once the last two Stalfos are beaten"),
        FlagUse::new(Flag::Clear).reads().sets().clears().note("the fight starts in a cleared room; off and on again round each Stalfos spawned"),
    ],
    todo: false,
    objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)")],
    texts: &[],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    StalfosFight,
    Fall,
    Landing,
    StalfosPairFight,
    /// `NULL` (`BgMoriBigst_SetupNoop`, `BgMoriBigst_SetupDone`).
    None,
}

pub struct BgMoriBigst {
    /// `dyna.actor`, `dyna.bgId`. `actor.home_rot.z` counts the Stalfos left.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub wait_timer: i16,
    pub mori_tex_object_slot: Option<usize>,
    /// `actor.draw` set.
    pub drawn: bool,
}

/// `BgMoriBigst`'s mesh.
pub fn bakes() -> Vec<MeshBake> {
    vec![bg_mori::bake(BAKE, OBJECT, &[DL], vec![])]
}

impl BgMoriBigst {
    /// `BgMoriBigst_Init`: the collision, `sInitChain`, at home or 270 above by its switch flag.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // BgMoriBigst_InitDynapoly(this, play, &gMoriBigstCol, 0): before the scale and the place are
        // set, which DynaPoly reads again each frame.
        actor.culling_volume_distance = 3000.0;
        actor.culling_volume_scale = 3000.0;
        actor.culling_volume_downward = 3000.0;
        actor.gravity = -0.5;
        actor.min_velocity_y = -12.0;
        actor.scale = Vec3::ONE;
        let bg = bg_mori::set_bg_actor(play, &actor, OBJECT, COLLISION, 0);
        let mut this = BgMoriBigst { actor, bg, action: Action::WaitForMoriTex, wait_timer: 0, mori_tex_object_slot: bg_mori::mori_tex_slot(play), drawn: false };
        if this.mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Bigst: [Big Stalfos Key-shaped Ceiling] Bank danger!");
            this.actor.kill();
            return Box::new(this);
        }
        let up = if play.flags.get_switch(this.switch_flag()) { 0.0 } else { HANG_HEIGHT };
        this.actor.world_pos.y = this.actor.home_pos.y + up;
        this.actor.set_focus(50.0);
        play.col.dyna.set_source(this.bg, bg_mori::source(&this.actor));
        Box::new(this)
    }

    /// `PARAMS_GET_U(this->dyna.actor.params, 8, 6)`.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgMoriBigst_WaitForMoriTex`.
    fn wait_for_mori_tex(&mut self, play: &mut PlayState) {
        if !self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            return;
        }
        self.drawn = true;
        if play.flags.get_clear(self.actor.room) && bg_mori::player_pos(play).y > 700.0 {
            if play.flags.get_switch(self.switch_flag()) {
                self.action = Action::None;
            } else {
                self.setup_stalfos_fight(play);
            }
        } else {
            self.action = Action::None;
        }
    }

    /// A Stalfos of type `params` at `pos`, counted in `home.rot.z`.
    fn spawn_stalfos(&mut self, play: &mut PlayState, pos: Vec3, params: i16) {
        match play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_TEST, pos, [0; 3], params) {
            Ok(_) => {
                self.actor.child = None;
                self.actor.home_rot.z = self.actor.home_rot.z.wrapping_add(1);
            }
            Err(e) => log::warn!("Bg_Mori_Bigst: Warning : Stalfos failed to spawn: {e:?}"),
        }
    }

    /// `BgMoriBigst_SetupStalfosFight`.
    fn setup_stalfos_fight(&mut self, play: &mut PlayState) {
        self.action = Action::StalfosFight;
        play.flags.unset_clear(self.actor.room);
        self.spawn_stalfos(play, STALFOS, 1);
        play.flags.set_clear(self.actor.room);
    }

    /// `BgMoriBigst_StalfosFight`.
    fn stalfos_fight(&mut self, play: &mut PlayState) {
        if self.actor.home_rot.z == 0 && self.actor.home_pos.y - 5.0 <= bg_mori::player_pos(play).y {
            self.action = Action::Fall;
            self.onepoint(play, ONEPOINT_FALL, 72);
        }
    }

    fn onepoint(&self, play: &mut PlayState, cs_id: i16, timer: i16) {
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(cs_id, timer, me, CAM_ID_MAIN);
    }

    /// `BgMoriBigst_Fall`.
    fn fall(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        if self.actor.world_pos.y <= self.actor.home_pos.y {
            self.actor.world_pos.y = self.actor.home_pos.y;
            self.setup_landing(play);
            audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
            self.onepoint(play, ONEPOINT_RETURN, 8);
            play.player_set_cs_action(None, PLAYER_CSACTION_60);
        }
    }

    /// `BgMoriBigst_SetupLanding`: 18 frames, a quake on the active camera.
    fn setup_landing(&mut self, play: &mut PlayState) {
        self.action = Action::Landing;
        self.wait_timer = 18;
        let quake_index = play.quake_request(play.active_cam_id, QUAKE_TYPE_3);
        play.quake_set_speed(quake_index, 25000);
        play.quake_set_perturbations(quake_index, 5, 0, 0, 0);
        play.quake_set_duration(quake_index, 16);
    }

    /// `BgMoriBigst_Landing`, `BgMoriBigst_SetupStalfosPairFight`.
    fn landing(&mut self, play: &mut PlayState) {
        if self.wait_timer <= 0 {
            self.action = Action::StalfosPairFight;
            play.flags.unset_clear(self.actor.room);
            for pos in STALFOS_PAIR {
                self.spawn_stalfos(play, pos, 5);
            }
            play.flags.set_clear(self.actor.room);
        }
    }

    /// `BgMoriBigst_StalfosPairFight`.
    fn stalfos_pair_fight(&mut self, play: &mut PlayState) {
        if self.actor.home_rot.z == 0 && !play.player_in_cs_mode() {
            play.flags.set_switch(self.switch_flag());
            self.action = Action::None;
        }
    }
}

impl ActorImpl for BgMoriBigst {
    actor_base!();

    /// `BgMoriBigst_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.set_focus(50.0);
        if self.wait_timer > 0 {
            self.wait_timer -= 1;
        }
        if play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ABOVE) {
            play.env_ctx.change_light_setting(6);
        }
        match self.action {
            Action::WaitForMoriTex => self.wait_for_mori_tex(play),
            Action::StalfosFight => self.stalfos_fight(play),
            Action::Fall => self.fall(play),
            Action::Landing => self.landing(play),
            Action::StalfosPairFight => self.stalfos_pair_fight(play),
            Action::None => {}
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriBigst_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriBigst_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.drawn {
            bg_mori::draw_opa(out, BAKE, rs);
        }
    }
}
