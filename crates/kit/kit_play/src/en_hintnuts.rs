//! Deku Scrubs: `En_Hintnuts` (`ovl_En_Hintnuts/z_en_hintnuts.c`), which spit nuts like a Mad Scrub
//! (`en_dekunuts`) but are only beaten by their own nut bounced back; knocked out by it, one runs,
//! and caught it says something. Several can be a puzzle: knocked out in their `order`, the last one
//! runs to talk.
//!
//! - **Waiting**, **looking around**, **standing**, **spitting** and **burrowing** as a Mad Scrub
//!   does, but a round is one nut and Link within 120 always sends it down. A hit by anything but a
//!   nut (`EnHintnuts_ColliderCheck`) only sends it down.
//! - **Its own nut** back at it (or the hammer's shock wave): `EnHintnuts_HitByScrubProjectile1`
//!   makes a talking one (on its own, or the last of a puzzle with the rest done) friendly
//!   (`ACTORCAT_BG`), and `EnHintnuts_HitByScrubProjectile2` pops it out: a puzzle one still an
//!   enemy counts (`Puzzles`: the next in order: one more; else negative) and **freezes**
//!   (`EnHintnuts_BeginFreeze`, `EnHintnuts_Freeze`, blue, fainting); the rest **run**
//!   (`EnHintnuts_Run`: five loops away from Link, then home).
//! - **The puzzle**: all knocked out out of order is `NA_SE_SY_ERROR`, and the frozen ones sink 35
//!   and come back up to wait; in order, the last runs, and the others wait frozen.
//! - **Caught** (a friendly one running, within 130: `Actor_OfferTalkNearColChkInfoCylinder`, taken
//!   by itself when it touches Link or he locks on), it **talks** (`EnHintnuts_Talk`); then it leaves
//!   (`EnHintnuts_SetupLeave`: a recovery heart, running off at 3 for 100 frames or until behind the
//!   camera), beaten. The last of a puzzle takes the others with it: they sink and are gone.
//!
//! Its flower is a second actor of the same thing, its child, which stays when it's gone. The circle
//! shadow (35) is the shape's (`ActorShape_Init`'s, drawn by `Actor_Draw`).

use std::collections::BTreeMap;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, approach_s, scaled_step_to_s, smooth_step_to_s, step_to_f, vec3f_yaw};
use glam::{Mat4, Vec3};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_BG, ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::sfx::*;
use kit_world::collision_check::*;
use kit_world::message::TEXT_STATE_EVENT;
use kit_world::pack::keys;
use kit_project::{Board, Kind, Prefab, Setting};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::en_dekunuts::{change_category, spit_nose_scale};
use kit_world::things::{Thing, ThingKind};

use crate::{en_nutsball, enemy};

/// `ACTOR_EN_HINTNUTS` (`actor_table.h`).
pub const ACTOR_EN_HINTNUTS: i16 = 0x0192;
const OBJECT: &str = "object_hintnuts";

/// `PARAMS_GET_U(this->actor.params, 8, 8)`: `Actor_SetTextWithPrefix`'s `baseTextId`.
// schema: the Deku Tree's prefix, not a text

/// What a nut does to Link: half a heart.
const NUT_DAMAGE: u8 = 8;

/// `NAVI_ENEMY_DEKU_SCRUB` (`actor.h`).
const NAVI_ENEMY_DEKU_SCRUB: u8 = 0x0A;

/// `sCylinderInit`: hit by everything but the shield and the mirror's ray; 18 by 32.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT6, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 18, height: 32, y_shift: 0, pos: [0, 0, 0] },
};

/// `sColChkInfoInit`: 1 health, 18 by 32, heavy.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 1, cyl_radius: 18, cyl_height: 32, mass: MASS_HEAVY };

/// `sPuzzleCounter`, one for each room (`PlayState::overlay_static`): how many are knocked out,
/// negative once one was out of its turn.
#[derive(Debug, Default)]
pub struct Puzzles(BTreeMap<i8, i16>);

const SETTINGS: &[Setting] = &[
    Setting::new("says", Kind::Text(Board::Talk), "what it says when Link catches it; without words it only runs, and comes back"),
    Setting::new(
        "order",
        Kind::Number(0.0, 50.0, Some(0.0)),
        "for a puzzle: its turn among the scrubs of its room that have one, which have to be knocked out in that order (the last one runs and talks, and they're all beaten); 0: it's on its own",
    ),
    enemy::hurts(0.5),
    Setting::new(enemy::DROPS.name, Kind::Loot, "what it leaves behind, in place of a recovery heart"),
    enemy::STAYS_BEATEN,
];

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab { name: "enemies/deku_scrub", about: "a Deku Scrub: only its own nut, bounced back at it, beats it; then it runs, and tells Link something if he catches it", settings: SETTINGS, facts: enemy::FACTS, acts: &[] },
    id: ACTOR_EN_HINTNUTS,
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE,
    object: OBJECT,
    needs: &[],
    look: 0,
    init: EnHintnuts::init,
}];

/// The flower it lies in, which stays when it's gone.
static FLOWER: ThingKind = ThingKind {
    prefab: Prefab { name: "enemies/deku_scrub", about: "its leaves", settings: &[], facts: &[], acts: &[] },
    id: ACTOR_EN_HINTNUTS,
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE,
    object: OBJECT,
    needs: &[],
    look: 1,
    init: EnHintnuts::init,
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    LookAround,
    Stand,
    ThrowNut,
    Burrow,
    BeginRun,
    BeginFreeze,
    Run,
    Talk,
    Leave,
    Freeze,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::Wait => "EnHintnuts_Wait",
            Action::LookAround => "EnHintnuts_LookAround",
            Action::Stand => "EnHintnuts_Stand",
            Action::ThrowNut => "EnHintnuts_ThrowNut",
            Action::Burrow => "EnHintnuts_Burrow",
            Action::BeginRun => "EnHintnuts_BeginRun",
            Action::BeginFreeze => "EnHintnuts_BeginFreeze",
            Action::Run => "EnHintnuts_Run",
            Action::Talk => "EnHintnuts_Talk",
            Action::Leave => "EnHintnuts_Leave",
            Action::Freeze => "EnHintnuts_Freeze",
        }
    }
}

/// The animations of `object_hintnuts` it plays.
struct Anims {
    up: Anim,
    look_around: Anim,
    spit: Anim,
    stand: Anim,
    burrow: Anim,
    unburrow: Anim,
    run: Anim,
    talk: Anim,
    freeze: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Hintnuts: {e:#}")).ok();
        Some(Anims {
            up: get("gHintNutsUpAnim")?,
            look_around: get("gHintNutsLookAroundAnim")?,
            spit: get("gHintNutsSpitAnim")?,
            stand: get("gHintNutsStandAnim")?,
            burrow: get("gHintNutsBurrowAnim")?,
            unburrow: get("gHintNutsUnburrowAnim")?,
            run: get("gHintNutsRunAnim")?,
            talk: get("gHintNutsTalkAnim")?,
            freeze: get("gHintNutsFreezeAnim")?,
        })
    }
}

/// `Math_Vec3f_DistXZ`.
fn dist_xz(a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    (dx * dx + dz * dz).sqrt()
}

/// `sPuzzleCounter` of `room`'s puzzle.
fn puzzle_counter(play: &mut PlayState, room: i8) -> &mut i16 {
    play.overlay_static::<Puzzles>(ACTOR_EN_HINTNUTS).0.entry(room).or_default()
}

/// `thing`'s turn in its room's puzzle, from 1, and how many there are; 0 if it's on its own.
fn turn(play: &PlayState, thing: &Thing) -> (i16, i16) {
    let order = |t: &Thing| t.settings.number("order").unwrap_or(0.0) as i16;
    let mut all: Vec<(i16, &str)> = play.things.iter().map(|p| &p.thing).filter(|t| std::ptr::eq(t.kind, &KINDS[0]) && t.rooms == thing.rooms && order(t) > 0).map(|t| (order(t), t.name.as_str())).collect();
    all.sort();
    (all.iter().position(|t| t.1 == thing.name).map_or(0, |i| i as i16 + 1), all.len() as i16)
}

pub struct EnHintnuts {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    pub action: Action,
    /// `animFlagAndTimer`: "0x1000 bit denotes that projectile has been thrown".
    pub anim_flag_and_timer: i16,
    /// `unk_196`: the way it runs.
    pub unk_196: i16,
    /// `textIdCopy`.
    pub text_id_copy: u16,
    /// Its turn in its room's puzzle, from 1 (0: on its own), and how many there are.
    turn: i16,
    turns: i16,
    /// What its nut does.
    nut: u8,
    pub collider: ColliderCylinder,
}

impl EnHintnuts {
    /// `EnHintnuts_Init`: the flower untargetable; the scrub with its skeleton
    /// (`@bug (game)`: `gHintNutsSkel` is a flex skeleton, set up and drawn as a normal one; its
    /// limbs' lists load no matrices, so it draws the same), collider, text, `sPuzzleCounter` reset;
    /// one beaten for good is gone; waiting, its flower spawned as its child.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: gravity -1, NAVI_ENEMY_DEKU_SCRUB, lockOnArrowOffset 2600.
        actor.gravity = -1.0;
        actor.navi_enemy_id = NAVI_ENEMY_DEKU_SCRUB;
        actor.target_arrow_offset = 2600.0;
        let collider = ColliderCylinder::new(&CYLINDER_INIT);
        if std::ptr::eq(thing.kind, &FLOWER) {
            actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
            return Box::new(EnHintnuts {
                actor,
                thing,
                turn: 0,
                turns: 0,
                nut: 0,
                skel: SkelAnimeStd::init_flex(0, None),
                skeleton: None,
                anims: None,
                action: Action::Wait,
                anim_flag_and_timer: 0,
                unk_196: 0,
                text_id_copy: 0,
                collider,
            });
        }
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, 35.0);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, "gHintNutsSkel").map_err(|e| log::error!("En_Hintnuts: {e:#}")).ok());
        let anims = Anims::load(play);
        // SkelAnime_Init(&gHintNutsSkel, &gHintNutsStandAnim): 10 entries.
        let limbs = skeleton.as_ref().map(|s| s.limbs.len()).unwrap_or(9);
        let skel = SkelAnimeStd::init_flex(limbs, anims.as_ref().map(|a| a.stand.clone()));
        actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        let text_id_copy = thing.text("says").unwrap_or(0);
        actor.text_id = text_id_copy;
        let (turn, turns) = turn(play, &thing);
        let nut = enemy::shot(&thing, NUT_DAMAGE);
        *puzzle_counter(play, actor.room) = 0;
        let mut n = EnHintnuts { actor, thing, turn, turns, nut, skel, skeleton, anims, action: Action::Wait, anim_flag_and_timer: 0, unk_196: 0, text_id_copy, collider };
        if enemy::is_beaten(play, &n.thing) {
            n.actor.kill();
            return Box::new(n);
        }
        n.setup_wait(play);
        let flower = n.thing.member(&FLOWER, n.actor.room);
        let (pos, rot_y) = (n.actor.world_pos, n.actor.world_rot.y);
        if let Err(e) = play.spawn_thing_as_child(&mut n.actor, &flower, pos, [0, rot_y, 0]) {
            log::debug!("En_Hintnuts: its flower: {e:?}");
        }
        Box::new(n)
    }

    fn is_flower(&self) -> bool {
        std::ptr::eq(self.thing.kind, &FLOWER)
    }

    fn anim(&self, f: impl Fn(&Anims) -> &Anim) -> Option<Anim> {
        self.anims.as_ref().map(|a| f(a).clone())
    }

    fn change(&mut self, a: Option<Anim>, speed: f32, mode: u8, morph: f32, to_last: bool) {
        if let Some(a) = a {
            let end = if to_last { a.last_frame() } else { 0.0 };
            self.skel.change(a, speed, 0.0, end, mode, morph);
        }
    }

    /// `Animation_GetLastFrame(anim)`.
    fn last_frame(&self, f: impl Fn(&Anims) -> &Anim) -> f32 {
        self.anims.as_ref().map(|a| f(a).last_frame()).unwrap_or(0.0)
    }

    /// `EnHintnuts_HitByScrubProjectile1`: a talking one (any text; on its own, or the last
    /// of the puzzle) still an enemy becomes friendly, a `ACTORCAT_BG` actor.
    fn hit_by_scrub_projectile1(&mut self, play: &mut PlayState) {
        let counter = *puzzle_counter(play, self.actor.room);
        if self.actor.text_id != 0 && self.actor.category == ACTORCAT_ENEMY && (self.turn == 0 || counter == self.turns - 1) {
            self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
            self.actor.category = ACTORCAT_BG;
            if let Some(me) = play.cur_actor {
                play.actors.change_category(me, ACTORCAT_BG);
            }
        }
    }

    /// `EnHintnuts_SetupWait`: as `EnDekunuts_SetupWait`.
    fn setup_wait(&mut self, play: &mut PlayState) {
        self.change(self.anim(|a| &a.up), 0.0, ANIMMODE_ONCE, 0.0, true);
        self.anim_flag_and_timer = play.rand.s16_offset(100, 50);
        self.collider.dim.height = 5;
        self.actor.world_pos = self.actor.home_pos;
        self.collider.base.ac_flags &= !AC_ON;
        self.action = Action::Wait;
    }

    /// `EnHintnuts_SetupLookAround`.
    fn setup_look_around(&mut self) {
        self.change(self.anim(|a| &a.look_around), 1.0, ANIMMODE_LOOP, 0.0, true);
        self.anim_flag_and_timer = 2;
        self.action = Action::LookAround;
    }

    /// `EnHintnuts_SetupThrowScrubProjectile`.
    fn setup_throw_scrub_projectile(&mut self) {
        self.change(self.anim(|a| &a.spit), 1.0, ANIMMODE_ONCE, 0.0, true);
        self.action = Action::ThrowNut;
    }

    /// `EnHintnuts_SetupStand`.
    fn setup_stand(&mut self) {
        self.change(self.anim(|a| &a.stand), 1.0, ANIMMODE_LOOP, -3.0, false);
        self.anim_flag_and_timer = if self.action == Action::ThrowNut { 2 | 0x1000 } else { 1 };
        self.action = Action::Stand;
    }

    /// `EnHintnuts_SetupBurrow`.
    fn setup_burrow(&mut self, play: &mut PlayState) {
        self.change(self.anim(|a| &a.burrow), 1.0, ANIMMODE_ONCE, -5.0, true);
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_DOWN);
        self.action = Action::Burrow;
    }

    /// `EnHintnuts_HitByScrubProjectile2`: popping out, 37 high, the collider off; a puzzle one
    /// still an enemy counts (the next in order: one more; else the count goes negative, one
    /// lower each wrong one; one past them all starts over) and freezes; the rest run.
    fn hit_by_scrub_projectile2(&mut self, play: &mut PlayState) {
        self.change(self.anim(|a| &a.unburrow), 1.0, ANIMMODE_ONCE, -3.0, true);
        self.collider.dim.height = 37;
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_DAMAGE);
        self.collider.base.ac_flags &= !AC_ON;
        if self.turn > 0 && self.actor.category == ACTORCAT_ENEMY {
            let c = puzzle_counter(play, self.actor.room);
            if *c == -self.turns - 1 {
                *c = 0;
            }
            if self.turn == *c + 1 {
                *c += 1;
            } else {
                if *c > 0 {
                    *c = -*c;
                }
                *c -= 1;
            }
            self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            self.action = Action::BeginFreeze;
        } else {
            self.action = Action::BeginRun;
        }
    }

    /// `EnHintnuts_SetupRun`: five loops.
    fn setup_run(&mut self) {
        self.change(self.anim(|a| &a.run), 1.0, ANIMMODE_LOOP, 0.0, true);
        self.anim_flag_and_timer = 5;
        self.action = Action::Run;
    }

    /// `EnHintnuts_SetupTalk`.
    fn setup_talk(&mut self) {
        self.change(self.anim(|a| &a.talk), 1.0, ANIMMODE_LOOP, -5.0, false);
        self.action = Action::Talk;
        self.actor.speed_xz = 0.0;
    }

    /// `EnHintnuts_SetupLeave`: running off at 3 for 100 frames, no longer pushing; a recovery
    /// heart left (`ACTOR_EN_ITEM00` 3).
    fn setup_leave(&mut self, play: &mut PlayState) {
        self.change(self.anim(|a| &a.run), 1.0, ANIMMODE_LOOP, -5.0, false);
        self.actor.speed_xz = 3.0;
        self.anim_flag_and_timer = 100;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.collider.base.oc_flags1 &= !OC1_ON;
        self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_DAMAGE);
        let pos = self.actor.world_pos;
        // ITEM00_RECOVERY_HEART.
        if enemy::leave_instead(play, &self.thing, pos) {
            // As the project says.
        } else if let Err(e) = play.actor_spawn(crate::en_item00::ACTOR_EN_ITEM00, pos, [0, 0, 0], 0x3) {
            log::debug!("En_Hintnuts: the heart: {e:?}");
        }
        self.action = Action::Leave;
    }

    /// `EnHintnuts_SetupFreeze`: fainting, blue (held by its timer at 1), untargetable; the last
    /// wrong one plays `NA_SE_SY_ERROR` and starts the puzzle over.
    fn setup_freeze(&mut self, play: &mut PlayState) {
        self.change(self.anim(|a| &a.freeze), 1.0, ANIMMODE_LOOP, 0.0, true);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 255, COLORFILTER_BUFFLAG_OPA, 100);
        self.actor.color_filter_timer = 1;
        self.anim_flag_and_timer = 0;
        audio_play_actor_sfx2(play, NA_SE_EN_NUTS_FAINT);
        let c = puzzle_counter(play, self.actor.room);
        if *c == -self.turns {
            *c -= 1;
            play.audio.play_sfx_centered(NA_SE_SY_ERROR);
        }
        self.action = Action::Freeze;
    }

    /// `EnHintnuts_Wait`: as `EnDekunuts_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        let has_slow_playback_speed = self.skel.play_speed < 0.5;
        if has_slow_playback_speed && self.anim_flag_and_timer != 0 {
            self.anim_flag_and_timer -= 1;
        }
        if self.skel.on_frame(9.0) {
            self.collider.base.ac_flags |= AC_ON;
        } else if self.skel.on_frame(8.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_NUTS_UP);
        }
        self.collider.dim.height = (5.0 + ((self.skel.cur_frame.clamp(9.0, 12.0) - 9.0) * 9.0)) as i16;
        if !has_slow_playback_speed && self.actor.xz_dist_to_player < 120.0 {
            self.setup_burrow(play);
        } else if self.skel.update() {
            if self.actor.xz_dist_to_player < 120.0 {
                self.setup_burrow(play);
            } else if self.anim_flag_and_timer == 0 && self.actor.xz_dist_to_player > 320.0 {
                self.setup_look_around();
            } else {
                self.setup_stand();
            }
        }
        if has_slow_playback_speed && 160.0 < self.actor.xz_dist_to_player && self.actor.y_dist_to_player.abs() < 120.0 && (self.anim_flag_and_timer == 0 || self.actor.xz_dist_to_player < 480.0) {
            self.skel.play_speed = 1.0;
        }
    }

    /// `EnHintnuts_LookAround`.
    fn look_around(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(0.0) && self.anim_flag_and_timer != 0 {
            self.anim_flag_and_timer -= 1;
        }
        if self.actor.xz_dist_to_player < 120.0 || self.anim_flag_and_timer == 0 {
            self.setup_burrow(play);
        }
    }

    /// `EnHintnuts_Stand`: turning to Link (unless just after a spit); Link within 120 or after
    /// a spit's two loops, down; its loop done, a spit.
    fn stand(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(0.0) && self.anim_flag_and_timer != 0 {
            self.anim_flag_and_timer -= 1;
        }
        if self.anim_flag_and_timer & 0x1000 == 0 {
            approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 2, 0xE38);
        }
        if self.actor.xz_dist_to_player < 120.0 || self.anim_flag_and_timer == 0x1000 {
            self.setup_burrow(play);
        } else if self.anim_flag_and_timer == 0 {
            self.setup_throw_scrub_projectile();
        }
    }

    /// `EnHintnuts_ThrowNut`: turning to Link; Link within 120, down; the nut at frame 6
    /// (`ACTOR_EN_NUTSBALL` 1, `NA_SE_EN_NUTS_THROW` if it spawned).
    fn throw_nut(&mut self, play: &mut PlayState) {
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 2, 0xE38);
        if self.actor.xz_dist_to_player < 120.0 {
            self.setup_burrow(play);
        } else if self.skel.update() {
            self.setup_stand();
        } else if self.skel.on_frame(6.0) {
            let r = self.actor.shape_rot;
            if en_nutsball::spit(play, self.actor.world_pos, r, en_nutsball::EN_NUTSBALL_TYPE_HINTNUTS, self.nut) {
                audio_play_actor_sfx2(play, NA_SE_EN_NUTS_THROW);
            }
        }
    }

    /// `EnHintnuts_Burrow`: as `EnDekunuts_Burrow`.
    fn burrow(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_wait(play);
        } else {
            self.collider.dim.height = (5.0 + ((3.0 - self.skel.cur_frame.clamp(1.0, 3.0)) * 12.0)) as i16;
        }
        if self.skel.on_frame(4.0) {
            self.collider.base.ac_flags &= !AC_ON;
        }
        approach_f(&mut self.actor.world_pos.x, self.actor.home_pos.x, 0.5, 3.0);
        approach_f(&mut self.actor.world_pos.z, self.actor.home_pos.z, 0.5, 3.0);
    }

    /// `EnHintnuts_BeginRun`.
    fn begin_run(&mut self) {
        if self.skel.update() {
            self.unk_196 = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
            self.setup_run();
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 2, 0xE38);
    }

    /// `EnHintnuts_BeginFreeze`.
    fn begin_freeze(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_freeze(play);
        }
    }

    /// `EnHintnuts_CheckProximity`: a friendly one offers to talk within 130 (with its text),
    /// taken at once when it touches Link or he locks on.
    fn check_proximity(&mut self, play: &mut PlayState) {
        if self.actor.category != ACTORCAT_ENEMY {
            if self.collider.base.oc_flags1 & OC1_HIT != 0 || self.actor.is_targeted {
                self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            } else {
                self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            }
            if self.actor.xz_dist_to_player < 130.0 {
                self.actor.text_id = self.text_id_copy;
                let a = self.actor.clone();
                kit_world::npc::offer_talk_default(play, &a);
            }
        }
    }

    /// `EnHintnuts_Run`: up to 7.5, a step on frames 0 and 6; once turned its way, a new way
    /// (home out of water, along a wall, away from Link for its five loops, then home or 45°
    /// off Link's way); facing back the way it runs. A talk taken, it talks; home and level
    /// after its loops, an enemy again and down; else it offers to talk.
    fn run(&mut self, play: &mut PlayState) {
        self.skel.update();
        let temp_ret = self.skel.on_frame(0.0);
        if temp_ret && self.anim_flag_and_timer != 0 {
            self.anim_flag_and_timer -= 1;
        }
        if temp_ret || self.skel.on_frame(6.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_NUTS_WALK);
        }
        step_to_f(&mut self.actor.speed_xz, 7.5, 1.0);
        if smooth_step_to_s(&mut self.actor.world_rot.y, self.unk_196, 1, 0xE38, 0xB6) == 0 {
            if self.actor.bg_check_flags & BGCHECKFLAG_WATER != 0 {
                self.unk_196 = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
            } else if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
                self.unk_196 = self.actor.wall_yaw;
            } else if self.anim_flag_and_timer == 0 {
                let diff_rot_init = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
                let diff_rot = diff_rot_init.wrapping_sub(self.actor.yaw_towards_player);
                if (diff_rot as i32).abs() >= 0x2001 {
                    self.unk_196 = diff_rot_init;
                } else {
                    let phi_f0 = if 0.0 <= diff_rot as f32 { 1.0 } else { -1.0 };
                    self.unk_196 = ((phi_f0 * -8192.0) + self.actor.yaw_towards_player as f32) as i32 as i16;
                }
            } else {
                self.unk_196 = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
            }
        }
        self.actor.shape_rot.y = self.actor.world_rot.y.wrapping_add(i16::MIN);
        if kit_world::npc::process_talk_request(&mut self.actor) {
            self.setup_talk();
        } else if self.anim_flag_and_timer == 0 && dist_xz(self.actor.world_pos, self.actor.home_pos) < 20.0 && (self.actor.world_pos.y - self.actor.home_pos.y).abs() < 2.0 {
            self.actor.speed_xz = 0.0;
            if self.actor.category == ACTORCAT_BG {
                self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED);
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
                self.actor.category = ACTORCAT_ENEMY;
                if let Some(me) = play.cur_actor {
                    play.actors.change_category(me, ACTORCAT_ENEMY);
                }
            }
            self.setup_burrow(play);
        } else {
            self.check_proximity(play);
        }
    }

    /// `EnHintnuts_Talk`: turning to Link; the text's event, it leaves.
    fn talk(&mut self, play: &mut PlayState) {
        self.skel.update();
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 0x3, 0x400, 0x100);
        // (The original's all end with an event; other words with the box closing.)
        if play.message_state() == TEXT_STATE_EVENT || kit_world::npc::textbox_is_closing(play) {
            self.setup_leave(play);
        }
    }

    /// `EnHintnuts_Leave`: running off, a step on frames 0 and 6, turning along a wall, else
    /// away from the camera (up to 90° off its back towards Link's side), 0x800 a frame; its 100
    /// frames done or behind the camera: the text closed, the last of a puzzle has it solved, its
    /// flower a prop, gone.
    fn leave(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.anim_flag_and_timer != 0 {
            self.anim_flag_and_timer -= 1;
        }
        if self.skel.on_frame(0.0) || self.skel.on_frame(6.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_NUTS_WALK);
        }
        let temp_a1 = if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.actor.wall_yaw
        } else {
            let cam_yaw = play.cam_dir_yaw();
            let t = self.actor.yaw_towards_player.wrapping_sub(cam_yaw).wrapping_sub(i16::MIN);
            if (t as i32).abs() >= 0x4001 { cam_yaw.wrapping_add(i16::MIN) } else { cam_yaw.wrapping_sub(t >> 1).wrapping_add(i16::MIN) }
        };
        scaled_step_to_s(&mut self.actor.shape_rot.y, temp_a1, 0x800);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        if self.anim_flag_and_timer == 0 || self.actor.projected_pos.z < 0.0 {
            play.with_msg(|m, f| m.close_textbox(f.audio));
            if self.turn > 0 {
                *puzzle_counter(play, self.actor.room) = self.turns;
            }
            enemy::set_beaten(play, &self.thing);
            if let Some(c) = self.actor.child {
                change_category(play, c, ACTORCAT_PROP);
            }
            self.actor.kill();
        }
    }

    /// `EnHintnuts_Freeze`: blue, fainting each loop; with the puzzle solved its flower a prop
    /// and down to stay, with it started over down to come back; sinking 35 at 7, then
    /// gone, or targetable again with its health back, waiting.
    fn freeze(&mut self, play: &mut PlayState) {
        self.actor.color_filter_timer = 1;
        self.skel.update();
        if self.skel.on_frame(0.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_NUTS_FAINT);
        }
        if self.anim_flag_and_timer == 0 {
            let c = *puzzle_counter(play, self.actor.room);
            if c == self.turns {
                enemy::set_beaten(play, &self.thing);
                if let Some(ch) = self.actor.child {
                    change_category(play, ch, ACTORCAT_PROP);
                }
                self.anim_flag_and_timer = 1;
            } else if c == -self.turns - 1 {
                self.anim_flag_and_timer = 2;
            }
        } else if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 35.0, 7.0) {
            if self.anim_flag_and_timer == 1 {
                self.actor.kill();
            } else {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                self.actor.col_chk_info.health = COL_CHK_INFO_INIT.health;
                self.actor.color_filter_timer = 0;
                self.setup_wait(play);
            }
        }
    }

    /// `EnHintnuts_ColliderCheck`: hit (its drop flag set) by anything but a scrub's nut, down;
    /// by a nut (or the hammer's shock wave), knocked out.
    fn collider_check(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            let elem = self.collider.info;
            self.actor.set_drop_flag(&elem, true);
            let ac_id = self.collider.base.ac.and_then(|h| play.actors.actor(h)).map(|a| a.id);
            if ac_id != Some(crate::en_nutsball::ACTOR_EN_NUTSBALL) {
                self.setup_burrow(play);
            } else {
                self.hit_by_scrub_projectile1(play);
                self.hit_by_scrub_projectile2(play);
            }
        } else if play.actors.unk_02 != 0 {
            self.hit_by_scrub_projectile1(play);
            self.hit_by_scrub_projectile2(play);
        }
    }
}

impl ActorImpl for EnHintnuts {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnHintnuts_Update` (nothing for the flower; frozen, it doesn't move).
    fn update(&mut self, play: &mut PlayState) {
        if self.is_flower() {
            return;
        }
        self.collider_check(play);
        match self.action {
            Action::Wait => self.wait(play),
            Action::LookAround => self.look_around(play),
            Action::Stand => self.stand(play),
            Action::ThrowNut => self.throw_nut(play),
            Action::Burrow => self.burrow(play),
            Action::BeginRun => self.begin_run(),
            Action::BeginFreeze => self.begin_freeze(play),
            Action::Run => self.run(play),
            Action::Talk => self.talk(play),
            Action::Leave => self.leave(play),
            Action::Freeze => self.freeze(play),
        }
        if self.action != Action::Freeze && self.action != Action::BeginFreeze {
            self.actor.move_forward();
            let (r, h) = (self.collider.dim.radius as f32, self.collider.dim.height as f32);
            self.actor.update_bg_check_info(&play.col, 20.0, r, h, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        }
        self.collider.update(&self.actor);
        if self.collider.base.ac_flags & AC_ON != 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if self.action == Action::Wait {
            self.actor.set_focus(self.skel.cur_frame);
        } else if self.action == Action::Burrow {
            self.actor.set_focus(20.0 - ((self.skel.cur_frame * 20.0) / self.last_frame(|a| &a.burrow)));
        } else {
            self.actor.set_focus(20.0);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.is_flower() as u32, (self.action == Action::ThrowNut) as u32];
        rs.values = vec![self.skel.cur_frame];
        rs
    }

    /// `EnHintnuts_Draw`: the flower (`gHintNutsFlowerDL`), or the skeleton, its nose (limb 5)
    /// swelling while it spits (`EnHintnuts_OverrideLimbDraw`: along on y, across on x and z).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let ([flower, throwing], [cur_frame]) = (rs.switches.as_slice(), rs.values.as_slice()) else { return };
        if *flower != 0 {
            crate::helpers::gfx_draw_dlist_opa(out, OBJECT, "gHintNutsFlowerDL", rs);
            return;
        }
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let nose = if *throwing != 0 { spit_nose_scale(*cur_frame) } else { None };
        let bones = skeleton.pose_override(&joints.rot, |limb, _pos, _rot| match nose {
            Some((across, along)) if limb == 5 => Mat4::from_scale(Vec3::new(across, along, across)),
            _ => Mat4::IDENTITY,
        });
        let model = kit_world::play::actor_draw_matrix(rs);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::mesh(OBJECT, "gHintNutsSkel")), transform: model, bones, params: Default::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
