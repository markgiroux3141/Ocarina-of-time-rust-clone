//! `En_Box` (`ovl_En_Box/z_en_box.c`): the treasure chests.
//!
//! A chest is a DynaPoly actor (`gTreasureChestCol`, no ceiling) with a skeleton whose
//! front (limb 1) and side-and-lid (limb 3) lists `EnBox_PostLimbDraw` adds.
//!
//! Waiting (`EnBox_WaitOpen`), it offers its item to a Link standing in front of it and facing
//! it (`Actor_OfferGetItemNearby` with the get-item id negated: a chest's). Player's get-item interrupt
//! opens it on A (`Player_ActionHandler_2`): it sets `unk_1F4` to 1 for a new major item (the long
//! opening, with the light `Demo_Tre_Lgt`; not of a small chest) or -1 for the kick, and the chest
//! plays the opening for Link's age and sets its treasure flag. An opened chest (its flag set)
//! starts open.
//!
//! A chest can come only when its condition holds: it rises out of the ground, or falls from where
//! it's placed. One can be seen only through the Lens of Truth till it's opened (`kit_world::lens`).
//! An ice trap (`GI_ICE_TRAP`) breathes its cold smoke as the lid opens, then freezes Link. The light is
//! `Demo_Tre_Lgt` (`crate::demo_tre_lgt`), the sparkles `Demo_Kankyo`.
//!
//! In the original what makes it come and how it looks is one number of twelve, and which chest it is
//! one of the 32 its scene can tell apart. Here they're settings, and it remembers by its own name. Not
//! here yet: the ones that come as the room is cleared, or at a song.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use kit_project::{Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_CHEST, ActorImpl, cur_sfx_pos};
use kit_world::audio::sfx::*;
use kit_world::camera::CAM_ID_MAIN;
use kit_world::get_item::offer_get_item;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::skelanime_std::{ANIMMODE_ONCE, Anim, SkelAnimeStd};
use kit_world::things::{Thing, ThingKind};

use crate::helpers::{set_bg_actor, source};

/// `ACTOR_EN_BOX` (`actor_table.h`: 0x000A).
pub const ACTOR_EN_BOX: i16 = 0x000A;
/// `ACTOR_DEMO_KANKYO` (0x008C) with `DEMOKANKYO_SPARKLES`, `ACTOR_DEMO_TRE_LGT` (0x00AA).
const ACTOR_DEMO_KANKYO: i16 = 0x008C;
const DEMOKANKYO_SPARKLES: i16 = 0x11;
const ACTOR_DEMO_TRE_LGT: i16 = 0x00AA;

pub const OBJECT: &str = "object_box";
const COLLISION: &str = "gTreasureChestCol";
const SKELETON: &str = "gTreasureChestSkel";

const SMALL: usize = 0;
const BIG: usize = 1;
const BOSS: usize = 2;

const SETTINGS: &[Setting] = &[
    Setting::new("holds", Kind::Item, "what Link finds in it").needed(),
    Setting::new("appears_when", Kind::When, "it isn't there until this holds"),
    Setting::new("appears", Kind::Choice(&["rising", "falling"]), "how it comes, with \"appears_when\": rising out of the ground with a light, or falling from where it's placed"),
    Setting::new("lens", Kind::YesNo(false), "only the Lens of Truth shows it until it's opened"),
    Setting::new("secret", Kind::YesNo(false), "the Stone of Agony feels it while it isn't there yet"),
    REMEMBERED,
];
const FALLING: usize = 1;

const FACTS: &[Fact] = &[Fact::new("opened", "Link has opened it")];

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: SETTINGS, facts: FACTS, acts: &[] },
        id: ACTOR_EN_BOX,
        category: ACTORCAT_CHEST,
        flags: 0,
        object: OBJECT,
        needs: &[],
        look,
        init: EnBox::init,
    }
}

pub static KINDS: [ThingKind; 3] =
    [kind("chests/small", "a small chest", SMALL), kind("chests/big", "a big chest", BIG), kind("chests/boss", "the ornate chest a boss's key is in", BOSS)];

/// `movementFlags` (`z_en_box.c`).
const ENBOX_MOVE_IMMOBILE: u8 = 1 << 0;
const ENBOX_MOVE_UNUSED: u8 = 1 << 1;
const ENBOX_MOVE_FALL_ANGLE_SIDE: u8 = 1 << 2;
const ENBOX_MOVE_STICK_TO_GROUND: u8 = 1 << 4;

/// `GI_ICE_TRAP`.
const GI_ICE_TRAP: i16 = 0x7C;

/// `sAnimations`: the long opening (adult, child), then the short one (both). Indexed by
/// `linkAge` (`LINK_AGE_ADULT` 0, `LINK_AGE_CHILD` 1).
const ANIMATIONS: [&str; 4] = ["gTreasureChestAnim_00024C", "gTreasureChestAnim_000128", "gTreasureChestAnim_00043C", "gTreasureChestAnim_00043C"];

/// The segment the bakes take the env colour from.
const SEG_ENV: u8 = 0x0B;

/// The chest's bakes: opaque (`EnBox_EmptyDList` on segment 8, env (0, 0, 0, 255)), the boss
/// key chest's opaque one, and the translucent ones (`EnBox_XluRenderModeDList` for a fading one,
/// `EnBox_OpaRenderModeDList` for one only the Lens shows) with the env alpha a dynamic colour.
const BAKE_OPA: &str = "En_Box/opa";
const BAKE_OPA_BOSS_KEY: &str = "En_Box/opa_boss_key";
const BAKE_XLU: &str = "En_Box/xlu";
const BAKE_XLU_46: &str = "En_Box/xlu_46";

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnBox_FallOnSwitchFlag`.
    FallOnSwitchFlag,
    /// `EnBox_Fall`.
    Fall,
    /// `EnBox_AppearOnSwitchFlag`.
    AppearOnSwitchFlag,
    /// `EnBox_AppearInit`.
    AppearInit,
    /// `EnBox_AppearAnimation`.
    AppearAnimation,
    /// `EnBox_WaitOpen`.
    WaitOpen,
    /// `EnBox_Open`.
    Open,
}

pub struct EnBox {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub skel: Option<SkelAnimeStd>,
    skeleton: Option<Arc<Skeleton>>,
    /// `appearTimer`: the appearing and falling delays.
    pub appear_timer: i32,
    /// `unk_1B0`: the lid's opening, 0 to 1 (read by nothing ported).
    pub unk_1b0: f32,
    pub action: Action,
    /// `unk_1F4`: set by Player to open (1 long, -1 short), then counts the frames open.
    pub unk_1f4: i16,
    pub movement_flags: u8,
    pub alpha: u8,
    pub ice_smoke_timer: u8,
    /// `subCamId`: the falling chest's one-point cutscene (4500).
    pub sub_cam_id: i16,
    thing: Arc<Thing>,
    /// `getItemId`.
    get_item_id: i16,
}

impl EnBox {
    fn is_opened(&self, play: &PlayState) -> bool {
        play.thing_fact(&self.thing, "opened")
    }

    /// It's to be there, if it wasn't.
    fn may_appear(&self, play: &PlayState) -> bool {
        play.holds(self.thing.settings.when("appears_when"))
    }

    fn lens_only(&self) -> bool {
        self.thing.settings.yes("lens")
    }

    /// The chest as the one-point cutscenes read it (it's out of the arena in its update).
    fn cam_actor(&self, play: &PlayState) -> Option<kit_world::camera::CamActor> {
        play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor))
    }

    pub fn is_small(&self) -> bool {
        self.thing.kind.look == SMALL
    }

    fn animation(play: &PlayState, name: &str) -> Option<Anim> {
        play.assets.as_ref()?.animation(OBJECT, name).map_err(|e| log::error!("En_Box: {e:#}")).ok()
    }

    /// `EnBox_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let adult = play.save.adult;
        let mut anim_frame_start = 0.0;
        let anim = Self::animation(play, ANIMATIONS[if adult { 0 } else { 1 }]);
        let end_frame = anim.as_ref().map(|a| a.last_frame()).unwrap_or(0.0);
        // The original's model has its front at its back: one turned to the north opens to the south.
        // Here it faces the way its front does.
        for r in [&mut actor.home_rot, &mut actor.world_rot, &mut actor.shape_rot, &mut actor.focus_rot] {
            r.y = r.y.wrapping_add(i16::MIN);
        }
        // sInitChain: targetMode 0.
        actor.target_mode = 0;
        // DynaPolyActor_Init(0), gTreasureChestCol, DynaPoly_SetBgActor,
        // DynaPoly_DisableCeilingCollision.
        let bg = set_bg_actor(play, &actor, OBJECT, COLLISION, 0);
        play.col.dyna.disable_ceiling_collision(bg);
        let mut b = EnBox {
            actor,
            bg,
            skel: None,
            skeleton: None,
            appear_timer: 0,
            unk_1b0: 0.0,
            action: Action::WaitOpen,
            unk_1f4: 0,
            movement_flags: 0,
            alpha: 0,
            ice_smoke_timer: 0,
            sub_cam_id: 0,
            get_item_id: play.assets.as_ref().and_then(|a| thing.given("holds", &a.items)).unwrap_or(0),
            thing,
        };
        b.actor.gravity = -5.5;
        b.actor.min_velocity_y = -50.0;
        let hidden = b.thing.settings.when("appears_when").is_some() && !b.may_appear(play);
        let falls = b.thing.settings.choice("appears") == FALLING;
        if b.is_opened(play) {
            b.alpha = 255;
            b.ice_smoke_timer = 100;
            b.action = Action::Open;
            b.movement_flags |= ENBOX_MOVE_STICK_TO_GROUND;
            anim_frame_start = end_frame;
        } else if hidden && falls {
            play.col.dyna.set_collision_disabled(bg, true);
            if play.rand.zero_one() < 0.5 {
                b.movement_flags |= ENBOX_MOVE_FALL_ANGLE_SIDE;
            }
            b.appear_timer = -12;
            b.action = Action::FallOnSwitchFlag;
            b.alpha = 0;
            b.movement_flags |= ENBOX_MOVE_IMMOBILE;
            b.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        } else if hidden {
            b.action = Action::AppearOnSwitchFlag;
            play.col.dyna.set_collision_disabled(bg, true);
            b.hide();
        } else {
            if b.lens_only() {
                b.actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
            }
            b.action = Action::WaitOpen;
            b.movement_flags |= ENBOX_MOVE_IMMOBILE | ENBOX_MOVE_STICK_TO_GROUND;
        }
        b.actor.world_rot.y = b.actor.world_rot.y.wrapping_add(i16::MIN);
        b.actor.home_rot.z = 0;
        b.actor.world_rot.z = 0;
        b.actor.shape_rot.z = 0;
        // SkelAnime_Init(&gTreasureChestSkel, anim), then Animation_Change(anim, 1.5,
        // animFrameStart, endFrame, ANIMMODE_ONCE, 0).
        match play.assets.as_ref().map(|a| a.skeleton(OBJECT, SKELETON)) {
            Some(Ok(s)) => {
                let mut sk = SkelAnimeStd::init_flex(s.limbs.len(), None);
                if let Some(a) = anim {
                    sk.change(a, 1.5, anim_frame_start, end_frame, ANIMMODE_ONCE, 0.0);
                }
                b.skel = Some(sk);
                b.skeleton = Some(s);
            }
            Some(Err(e)) => log::error!("En_Box: {e:#}"),
            None => {}
        }
        if b.is_small() {
            b.actor.scale = Vec3::splat(0.005);
            b.actor.set_focus(20.0);
        } else {
            b.actor.scale = Vec3::splat(0.01);
            b.actor.set_focus(40.0);
        }
        play.col.dyna.set_source(bg, source(&b.actor));
        Box::new(b)
    }

    /// The hidden start of the appearing types: immobile, 50 below home, invisible, updating
    /// out of view.
    fn hide(&mut self) {
        self.movement_flags |= ENBOX_MOVE_IMMOBILE;
        self.actor.world_pos.y = self.actor.home_pos.y - 50.0;
        self.alpha = 0;
        self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
    }

    /// `EnBox_ClipToGround`: onto the floor just under it (its own collision aside).
    fn clip_to_ground(&mut self, play: &PlayState) {
        let mut check = self.actor.world_pos;
        check.y += 1.0;
        let (y, _) = play.col.entity_raycast_down_actor(check, self.bg);
        if y != eng_collision::bgcheck::BGCHECK_Y_MIN {
            self.actor.world_pos.y = y;
        }
    }

    /// `EnBox_SpawnDust`: 20 dust clouds at random places within 25 around it, drifting out
    /// and up (`EnBox_RandomDustKinematic`, then `func_8002873C(.., 100, 30, 15)`).
    fn spawn_dust(&mut self, play: &mut PlayState) {
        let base = self.actor.world_pos;
        play.with_ss(|ss| {
            for _ in 0..20 {
                // EnBox_RandomDustKinematic.
                let random_radius = ss.rand.zero_one() * 25.0;
                let random_angle = (ss.rand.zero_one() * 65536.0) as i32 as i16;
                let pos = Vec3::new(base.x + eng_math::sin_s(random_angle) * random_radius, base.y, base.z + eng_math::cos_s(random_angle) * random_radius);
                let velocity = Vec3::new(eng_math::sin_s(random_angle), 1.0, eng_math::cos_s(random_angle));
                ss.func_8002873c(pos, velocity, Vec3::ZERO, 100, 30, 15);
            }
        });
    }

    /// `EnBox_Fall`.
    fn fall(&mut self, play: &mut PlayState) {
        self.alpha = 255;
        self.movement_flags &= !ENBOX_MOVE_IMMOBILE;
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.movement_flags |= ENBOX_MOVE_UNUSED;
            self.movement_flags ^= ENBOX_MOVE_FALL_ANGLE_SIDE;
            let k = if self.is_small() { 0.65 } else { 0.55 };
            self.actor.velocity.y = -self.actor.velocity.y * k;
            if self.actor.velocity.y < 5.5 {
                self.actor.shape_rot.z = 0;
                self.actor.world_pos.y = self.actor.floor_height;
                self.action = Action::WaitOpen;
                play.onepoint_end_cutscene(self.sub_cam_id);
            }
            let pos = cur_sfx_pos(play);
            play.audio.play_sfx_general(NA_SE_EV_COFFIN_CAP_BOUND, pos, 4, SfxF32::One, SfxF32::One, SfxS8::Zero);
            self.spawn_dust(play);
        }
        let y_diff = self.actor.world_pos.y - self.actor.floor_height;
        self.actor.shape_rot.z = if self.movement_flags & ENBOX_MOVE_FALL_ANGLE_SIDE != 0 { (y_diff * 50.0) as i32 as i16 } else { (-y_diff * 50.0) as i32 as i16 };
    }

    /// `Actor_SetClosestSecretDistance`: a chest not there yet can be a secret the Stone of Agony feels.
    fn nearest_chest_check(&self, play: &mut PlayState) {
        if self.thing.settings.yes("secret") {
            play.actor_set_closest_secret_distance(&self.actor);
        }
    }

    /// `EnBox_FallOnSwitchFlag`.
    fn fall_on_switch_flag(&mut self, play: &mut PlayState) {
        self.nearest_chest_check(play);
        if self.appear_timer >= 0 {
            self.action = Action::Fall;
            let me = self.cam_actor(play);
            self.sub_cam_id = play.onepoint_cutscene_init(4500, 9999, me, CAM_ID_MAIN);
            play.col.dyna.set_collision_disabled(self.bg, false);
        } else if self.appear_timer >= -11 {
            self.appear_timer += 1;
        } else if self.may_appear(play) {
            self.appear_timer += 1;
        }
    }

    /// `EnBox_AppearOnSwitchFlag`.
    fn appear_on_switch_flag(&mut self, play: &mut PlayState) {
        self.nearest_chest_check(play);
        if self.may_appear(play) {
            if let Some(me) = self.cam_actor(play) {
                play.onepoint_attention(me);
            }
            self.action = Action::AppearInit;
            self.appear_timer = -30;
        }
    }

    /// `EnBox_AppearInit`: the chest appears once the attention camera attends a chest
    /// (`func_8005B198`), or at once when its delay is set.
    fn appear_init(&mut self, play: &mut PlayState) {
        if play.func_8005b198() == self.actor.category as i32 || self.appear_timer != 0 {
            self.action = Action::AppearAnimation;
            self.appear_timer = 0;
            let h = self.actor.home_pos;
            if let Err(e) = play.actor_spawn(ACTOR_DEMO_KANKYO, h, [0; 3], DEMOKANKYO_SPARKLES) {
                log::debug!("En_Box: Demo_Kankyo: {e:?}");
            }
            let pos = cur_sfx_pos(play);
            play.audio.play_sfx_general(NA_SE_EV_TRE_BOX_APPEAR, pos, 4, SfxF32::One, SfxF32::One, SfxS8::Zero);
        }
    }

    /// `EnBox_AppearAnimation`: rise 50 over 40 frames, fade in over 20.
    fn appear_animation(&mut self, play: &mut PlayState) {
        play.col.dyna.set_collision_disabled(self.bg, false);
        if self.appear_timer < 0 {
            self.appear_timer += 1;
        } else if self.appear_timer < 40 {
            self.appear_timer += 1;
            self.actor.world_pos.y += 1.25;
        } else if self.appear_timer < 60 {
            self.alpha = self.alpha.wrapping_add(12);
            self.appear_timer += 1;
            self.actor.world_pos.y = self.actor.home_pos.y;
        } else {
            self.action = Action::WaitOpen;
        }
    }

    /// `EnBox_WaitOpen`: when Player opens it (`unk_1F4`), the opening for Link's age (the short
    /// one after a kick), the light for a big chest's long opening, and the treasure flag.
    /// Otherwise it offers its item to a Link in front of it (within 20 across, 0 to 50 in
    /// front, 10 up or down) and facing it (0x3000).
    fn wait_open(&mut self, play: &mut PlayState) {
        self.alpha = 255;
        self.movement_flags |= ENBOX_MOVE_IMMOBILE;
        if self.unk_1f4 != 0 {
            let age = if play.save.adult { 0 } else { 1 };
            let name = ANIMATIONS[if self.unk_1f4 < 0 { 2 } else { 0 } + age];
            if let (Some(a), Some(sk)) = (Self::animation(play, name), self.skel.as_mut()) {
                let last = a.last_frame();
                sk.change(a, 1.5, 0.0, last, ANIMMODE_ONCE, 0.0);
            }
            self.action = Action::Open;
            if self.unk_1f4 > 0 && !self.is_small() {
                let (p, r) = (self.actor.world_pos, self.actor.shape_rot);
                let mut me = self.actor.clone();
                if let Err(e) = play.actor_spawn_as_child(&mut me, ACTOR_DEMO_TRE_LGT, p, [r.x, r.y, r.z], -1) {
                    log::debug!("En_Box: Demo_Tre_Lgt: {e:?}");
                }
                self.actor.child = me.child;
                play.audio.play_fanfare(kit_world::audio::NA_BGM_OPEN_TRE_BOX | 0x900);
            }
            play.set_thing_fact(&self.thing, "opened", true);
        } else {
            let Some(ph) = play.player else { return };
            let Some(pa) = play.actors.actor(ph) else { return };
            let (ppos, pyaw) = (pa.world_pos, pa.shape_rot.y);
            let local = self.actor.world_to_actor_coords(ppos);
            if local.z > -50.0 && local.z < 0.0 && local.y.abs() < 10.0 && local.x.abs() < 20.0 && self.actor.player_is_facing(pyaw, 0x3000) {
                let actor = self.actor.clone();
                offer_get_item(play, &actor, -self.get_item_id);
            }
            if self.is_opened(play) {
                self.action = Action::Open;
            }
        }
    }

    /// `EnBox_Open`: the opening plays out (the unlock on frame 30, the lid on 90), then
    /// `unk_1F4` counts the frames open up to ±120.
    fn open(&mut self, play: &mut PlayState) {
        self.actor.flags &= !ACTOR_FLAG_REACT_TO_LENS;
        let Some(sk) = self.skel.as_mut() else { return };
        if sk.update() {
            if self.unk_1f4 > 0 {
                if self.unk_1f4 < 120 {
                    self.unk_1f4 += 1;
                } else {
                    eng_math::step_to_f(&mut self.unk_1b0, 0.0, 0.05);
                }
            } else if self.unk_1f4 > -120 {
                self.unk_1f4 -= 1;
            } else {
                eng_math::step_to_f(&mut self.unk_1b0, 0.0, 0.05);
            }
        } else {
            let sfx_id = if sk.on_frame(30.0) {
                NA_SE_EV_TBOX_UNLOCK
            } else if sk.on_frame(90.0) {
                NA_SE_EV_TBOX_OPEN
            } else {
                0
            };
            if sfx_id != 0 {
                let pos = cur_sfx_pos(play);
                play.audio.play_sfx_general(sfx_id, pos, 4, SfxF32::One, SfxF32::One, SfxS8::Zero);
            }
            if sk.joint_table.get(3).is_some_and(|j| j[2] > 0) {
                let z = sk.joint_table[3][2] as i32;
                self.unk_1b0 = ((0x7D00 - z) as f32 * 0.00006).clamp(0.0, 1.0);
            }
        }
    }

    /// `EnBox_SpawnIceSmoke`: an ice trap's cold smoke, now and then across the
    /// chest, blown out of it.
    fn spawn_ice_smoke(&mut self, play: &mut PlayState) {
        self.ice_smoke_timer += 1;
        self.actor.play_sfx_flagged(NA_SE_EN_MIMICK_BREATH - SFX_FLAG);
        if play.rand.zero_one() < 0.3 {
            let (across, out) = if self.is_small() { (10.0, 0.8) } else { (20.0, 1.6) };
            let yaw = self.actor.world_rot.y;
            let side = yaw.wrapping_add(0x4000);
            let mut pos = self.actor.world_pos;
            let f0 = 2.0 * play.rand.zero_one() - 1.0;
            pos.x += f0 * across * sin_s(side);
            pos.z += f0 * across * cos_s(side);
            let f0 = 2.0 * play.rand.zero_one() - 1.0;
            let vel = Vec3::new(f0 * out * sin_s(yaw), 1.8, f0 * out * cos_s(yaw));
            play.with_ss(|s| s.ice_smoke_spawn(pos, vel, Vec3::ZERO, 150));
        }
    }
}

impl ActorImpl for EnBox {
    fn name(&self) -> &'static str {
        "En_Box"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBox_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.movement_flags & ENBOX_MOVE_STICK_TO_GROUND != 0 {
            self.movement_flags &= !ENBOX_MOVE_STICK_TO_GROUND;
            self.clip_to_ground(play);
        }
        match self.action {
            Action::FallOnSwitchFlag => self.fall_on_switch_flag(play),
            Action::Fall => self.fall(play),
            Action::AppearOnSwitchFlag => self.appear_on_switch_flag(play),
            Action::AppearInit => self.appear_init(play),
            Action::AppearAnimation => self.appear_animation(play),
            Action::WaitOpen => self.wait_open(play),
            Action::Open => self.open(play),
        }
        if self.movement_flags & ENBOX_MOVE_IMMOBILE == 0 {
            self.actor.move_forward();
            // The floor under it, not its own lid.
            let own = self.dyna_bg_id();
            self.actor.update_bg_check_info_of(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4, own);
        }
        self.actor.set_focus(if self.is_small() { 20.0 } else { 40.0 });
        if self.get_item_id == GI_ICE_TRAP && self.action == Action::Open && self.skel.as_ref().is_some_and(|s| s.cur_frame > 45.0) && self.ice_smoke_timer < 100 {
            self.spawn_ice_smoke(play);
        }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `EnBox_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Some(s) = &self.skel {
            rs.joints = Some(eng_anim::anim::JointTable { rot: s.joint_table.clone(), face: 0 });
        }
        rs.values = vec![self.alpha as f32];
        rs.switches = vec![(self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0) as u32];
        rs
    }

    /// `EnBox_Draw`: opaque at full alpha (one for the Lens: once its flag is gone), else
    /// translucent with the alpha as the env's (one that only the Lens shows, in its own
    /// render mode).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        let alpha = rs.values.first().copied().unwrap_or(0.0) as i32 as u8;
        let flag7 = rs.switches.first().copied().unwrap_or(0) != 0;
        let lens_type = self.lens_only();
        let bones = skeleton.pose(joints);
        let m = actor_draw_matrix(rs);
        if (alpha == 255 && !lens_type) || (!flag7 && lens_type) {
            let name = if self.thing.kind.look == BOSS { BAKE_OPA_BOSS_KEY } else { BAKE_OPA };
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(name)), transform: m, bones, params: DrawParams::default() });
        } else if alpha != 0 {
            let mut sv = SegmentValues::default();
            sv.env[SEG_ENV as usize] = Some([0, 0, 0, alpha]);
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(if lens_type { BAKE_XLU_46 } else { BAKE_XLU })), transform: m, bones, params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

    /// `DynaPoly_GetActor` finds it by its bg id; `Actor_UpdateAll` clears its interact flags after
    /// its update.
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
