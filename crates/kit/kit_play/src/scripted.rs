//! Things that do what a script says (docs/engine/SCRIPTS.md): a **figure** (a person, a statue, or
//! nothing one can see), an **enemy** (`foe`), and **ground** to stand on that a script moves. The
//! original has none of them.
//!
//! The script's functions run in the thing's update, wherever Link is. `kit_script` runs them; here
//! is what they can ask (`Scripted::answer`), and how a script's words get into the message box:
//!
//! - **Link has to be listening** before anything is said to him. When he asked (`on_talk`), he is;
//!   otherwise the thing speaks to him as people who stop him do in the original (a talk accepted for
//!   him), once he's free.
//! - **He listens until the script has done talking:** in `on_talk` until that ends, whatever it does
//!   in between; otherwise until something else than words comes next.

pub mod foe;

use std::f32::consts::PI;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::dyna::{BG_ACTOR_MAX, BGCHECK_SCENE, DYNA_INTERACT_PLAYER_ON_TOP, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use glam::Vec3;
use kit_project::songs::{NOTES, SONGS};
use kit_project::{Asset, Condition, Facing, Fact, Kind, OWN, Prefab, REMEMBERED, Setting, Value as Set, nearest};
use kit_script::{Script, Value};
use kit_world::actor::{
    ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_HOSTILE, ACTOR_FLAG_TALK, ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_UPDATE_DURING_OCARINA, Actor, BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2,
};
use kit_world::actor_ctx::{ACTORCAT_BG, ACTORCAT_ENEMY, ACTORCAT_NPC, ActorImpl, Handling, PLAYER_STATE1_10, actor_set_player_knockback_small, audio_play_actor_sfx2};
use kit_world::afar;
use kit_world::camera::f_atan2f;
use kit_world::collision_check::*;
use kit_world::conversation::script_message;
use kit_world::get_item::{actor_has_parent, offer_get_item_range};
use kit_world::interface::{DO_ACTION_CHECK, DO_ACTION_CLIMB, DO_ACTION_DROP, DO_ACTION_ENTER, DO_ACTION_GRAB, DO_ACTION_OPEN, DO_ACTION_SPEAK, DO_ACTION_STOP};
use kit_world::item::rupees_change_by;
use kit_world::item_names;
use kit_world::message::*;
use kit_world::npc::{offer_talk, offer_talk_default, offer_talk_range, process_talk_request};
use kit_world::pack::keys;
use kit_world::flames::Flame;
use kit_world::place_model::FADE_SEGMENT;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::places::see_through;
use kit_world::scene_table::own_scroll_values;
use kit_world::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};
use kit_world::things::{Thing, ThingKind};

use crate::en_item00::item_drop_collectible;
use crate::enemy;
use crate::helpers::{NOTICED_FROM, player_pos, set_bg_actor};
use crate::player::{STATE2_23, STATE2_24, STATE2_25};
use foe::Foe;

/// No actor of the original's.
const ID: i16 = 0x7E02;

const ON: Fact = Fact::new("on", "whatever its script means by it");
const COUNT: Fact = Fact::new("count", "a number its script keeps");
const FACTS: &[Fact] = &[ON, COUNT];

const SCRIPT: Setting = Setting::new("script", Kind::Script, "what it does: a file in scripts").needed();
const PATH: Setting = Setting::new("path", Kind::Path, "a path for the script, as me:path()");
const VALUES: Setting = Setting::new("values", Kind::Values, "for the script, as me.values, so that one script can do for many things");
const SCALE: Setting = Setting::new("scale", Kind::Number(0.0001, 100.0, Some(0.01)), "how big the model is drawn: 0.01 for most, 0.1 for some of the large ones");
const MODEL: Setting = Setting::new("model", Kind::Asset(Asset::Model), "how it looks: the file and the name of any model of the original's, or own/ and the name of one of the world's");
const ANIMATION: Setting = Setting::new("animation", Kind::Asset(Asset::Animation), "how it moves until its script says otherwise, if the model has bones");
const RADIUS: Setting = Setting::new("radius", Kind::Number(0.0, 1000.0, Some(20.0)), "how wide its body is, which Link can't walk through; 0: it has none");
const HEIGHT: Setting = Setting::new("height", Kind::Number(0.0, 1000.0, Some(60.0)), "how high its body is");
const SHADOW: Setting = Setting::new("shadow", Kind::Number(0.0, 500.0, Some(20.0)), "how big its round shadow is");
const REACH: Setting = Setting::new("reach", Kind::Number(0.0, 1000.0, None), "how near Link has to be to speak to it, for one behind a counter (left out: 50 from its body)");
const ON_GROUND: Setting = Setting::new("stands", Kind::YesNo(true), "it falls to the ground and stops at walls; no: it stays in the air wherever it's put");

pub static KINDS: [ThingKind; 3] = [
    ThingKind {
        prefab: Prefab {
            name: "scripted/figure",
            about: "someone or something that does what its script says",
            settings: &[
                SCRIPT, MODEL, ANIMATION, SCALE, RADIUS, HEIGHT, SHADOW, ON_GROUND, REACH, PATH, VALUES, REMEMBERED,
            ],
            facts: FACTS,
            acts: &[],
        },
        id: ID,
        category: ACTORCAT_NPC,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: "gameplay_keep",
        needs: &[],
        look: 0,
        init: Scripted::init,
    },
    ThingKind {
        prefab: Prefab {
            name: "scripted/ground",
            about: "something to stand on, a lift or a bridge, that does what its script says",
            settings: &[
                SCRIPT,
                MODEL.needed(),
                Setting::new("shape", Kind::Asset(Asset::Shape), "what Link stands on and bumps into: the file and the name of the model's collision, or own/ and the name of one of the world's").needed(),
                Setting::new("scale", Kind::Number(0.0001, 100.0, Some(0.1)), "how big the two are: 0.1 for most, 1 for some"),
                PATH,
                VALUES,
                REMEMBERED,
            ],
            facts: FACTS,
            acts: &[],
        },
        id: ID,
        category: ACTORCAT_BG,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: "gameplay_keep",
        needs: &[],
        look: 1,
        init: Scripted::init,
    },
    ThingKind {
        prefab: Prefab {
            name: "scripted/enemy",
            about: "an enemy of your own: it does what its script says, and can be beaten",
            settings: &[
                SCRIPT, MODEL, ANIMATION, SCALE, RADIUS, HEIGHT, SHADOW, ON_GROUND, enemy::health(4.0), enemy::hurts(0.5), foe::TOUCH, foe::STEADY, NOTICED_FROM, enemy::DROPS, PATH, VALUES,
                enemy::STAYS_BEATEN,
            ],
            facts: &[ON, COUNT, enemy::FACTS[0], enemy::FACTS[1]],
            acts: &[],
        },
        id: ID,
        category: ACTORCAT_ENEMY,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE,
        object: "gameplay_keep",
        needs: &[],
        look: 2,
        init: Scripted::init,
    },
];

/// Its body: Link can't walk through it, and it feels his weapons.
const BODY: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: DMG_DEFAULT, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 0, height: 0, y_shift: 0, pos: [0; 3] },
};

const BODY_INFO: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 0, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

/// From how far it speaks to Link, across and up or down: from anywhere he can be.
const EARSHOT: (f32, f32) = (30000.0, 30000.0);

/// How high above its feet Link looks when he speaks to somebody tall.
const AT_HIS_HEIGHT: f32 = 50.0;

/// A heart, as Link's knockback has it.
const HEART: f32 = 16.0;

/// How it looks.
enum Model {
    None,
    Still(MeshKey),
    /// The project's own, with parts that flow or are seen through.
    Own {
        solid: Option<MeshKey>,
        through: Option<MeshKey>,
        scrolls: String,
        flames: Vec<Flame>,
    },
    /// `file` and `name`, for its animations.
    Jointed {
        mesh: MeshKey,
        /// Of the world's own: its size, and what's drawn of it from afar.
        afar: Option<(f32, [MeshKey; afar::LEVELS.len()])>,
        file: String,
        name: String,
        skeleton: Arc<Skeleton>,
        skel: SkelAnimeStd,
    },
}

/// What the A button can say beside it (`me:button`).
const BUTTONS: [(&str, u16); 8] = [
    ("speak", DO_ACTION_SPEAK),
    ("open", DO_ACTION_OPEN),
    ("check", DO_ACTION_CHECK),
    ("grab", DO_ACTION_GRAB),
    ("enter", DO_ACTION_ENTER),
    ("climb", DO_ACTION_CLIMB),
    ("drop", DO_ACTION_DROP),
    ("stop", DO_ACTION_STOP),
];

/// Where what it's saying is.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Speech {
    #[default]
    Quiet,
    /// Until Link can listen.
    Waiting(Vec<u8>),
    /// In the box.
    Said,
    /// Read, and the box still up.
    Read,
}

/// How far Link is with a song it teaches him (`me:teach`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Lesson {
    #[default]
    None,
    /// It's played for him.
    Shown,
    /// He plays it himself.
    Tried,
}

/// A note it holds: which, from how far it's heard, and how much higher than Link's.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Note {
    button: u8,
    heard: f32,
    bend: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gift {
    None,
    /// Link is taking it, or reading what it is.
    Taken,
}

pub struct Scripted {
    pub actor: Actor,
    thing: Arc<Thing>,
    /// None once something in it went wrong.
    pub script: Option<Script>,
    model: Model,
    shown: bool,
    /// How much of its see-through parts there is, 255 for all.
    seen_through: u8,
    /// How big its shadow is while it's shown: what isn't to be seen has none.
    shadow: f32,
    /// Whether an animation played once has ended.
    played: bool,
    pub body: Option<ColliderCylinder>,
    pub bg: u16,
    stands: bool,
    /// From how far Link can speak to it, if it says so.
    reach: Option<f32>,
    pub speech: Speech,
    /// Which of the answers, from 1, or 1 for having read it.
    answer: Option<usize>,
    /// Link is talking to it.
    pub listening: bool,
    /// The talk is over, but he may not have noticed: he puts away what's in his hands first.
    leaving: bool,
    /// What the A button says beside it; none: "Speak".
    button: Option<u16>,
    gift: Gift,
    lesson: Lesson,
    note: Option<Note>,
    /// How many songs Link had played when it last listened.
    songs_heard: u32,
    /// Where it last stood on the ground.
    stood: Option<Vec3>,
    /// Counts its updates, from a number of its own.
    beat: u32,
    /// Its script's `on_start` has been called.
    begun: bool,
    /// What makes it an enemy, if it is one.
    pub foe: Option<Foe>,
}

impl Scripted {
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let s = &thing.settings;
        let script = thing.script.as_ref().and_then(|s| s.read().map_err(|e| trouble(play, &s.file, &e)).ok());
        actor.scale = Vec3::splat(s.number("scale").unwrap_or(0.01));
        (actor.culling_volume_distance, actor.culling_volume_scale, actor.culling_volume_downward) = (8000.0, 1500.0, 1500.0);
        let figure = thing.kind.look != 1;
        let enemy = thing.kind.look == 2;
        let (radius, height) = (s.number("radius").unwrap_or(0.0), s.number("height").unwrap_or(0.0));
        let mut body = (figure && radius > 0.0).then(|| {
            let mut c = ColliderCylinder::new(&BODY);
            (c.dim.radius, c.dim.height) = (radius as i16, height as i16);
            c
        });
        if figure {
            actor.shape_init(0.0, kit_world::shadow::ShadowDraw::Circle, s.number("shadow").unwrap_or(0.0));
            actor.gravity = -1.0;
        }
        actor.col_chk_info.set_info2(None, &BODY_INFO);
        (actor.col_chk_info.cyl_radius, actor.col_chk_info.cyl_height) = (radius as i16, height as i16);
        let foe = enemy.then(|| Foe::new(&mut actor, body.as_mut(), &thing));
        if enemy && enemy::is_beaten(play, &thing) {
            actor.kill();
        }
        if !enemy && script.as_ref().is_some_and(|s| s.has("on_talk")) {
            actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
            // Seen from as far as people are (`ATTENTION_RANGE_6`).
            actor.target_mode = 6;
        }
        let bg = match s.asset("shape") {
            Some((Some(file), name)) => set_bg_actor(play, &actor, file, name, DYNA_TRANSFORM_POS | 2),
            _ => BG_ACTOR_MAX,
        };
        let model = model(play, &thing).unwrap_or_else(|e| {
            log::error!("{}: {e}", thing.name);
            Model::None
        });
        let stands = figure && s.yes("stands");
        let reach = s.number("reach");
        let shadow = actor.shape_shadow_scale;
        Box::new(Scripted {
            actor,
            script,
            model,
            shown: true,
            seen_through: 255,
            shadow,
            played: false,
            body,
            bg,
            stands,
            reach,
            speech: Speech::Quiet,
            answer: None,
            listening: false,
            leaving: false,
            button: None,
            gift: Gift::None,
            lesson: Lesson::None,
            note: None,
            songs_heard: play.msg_ctx.songs_played,
            stood: None,
            beat: play.actors.total() as u32,
            begun: false,
            foe,
            thing,
        })
    }

    /// Where its joint `n` is just now, counted from 1 (`limbIndex`), if its model has bones.
    fn joint(&self, n: usize) -> Result<Option<Vec3>, String> {
        let Model::Jointed { skeleton, skel, .. } = &self.model else { return Ok(None) };
        let bones = skeleton.pose(&eng_anim::anim::JointTable { rot: skel.joint_table.clone(), face: 0 });
        let bone = n.checked_sub(1).and_then(|i| bones.get(i)).ok_or_else(|| format!("it has {} joints", bones.len()))?;
        let stands = kit_world::play::actor_draw_matrix(&kit_world::play::RenderState::of(&self.actor));
        Ok(Some(stands.transform_point3(bone.w_axis.truncate())))
    }

    /// What the message box did since the last update, and whether Link wants to talk.
    fn listen(&mut self, play: &mut PlayState) {
        if self.leaving {
            self.see_off(play);
        }
        match std::mem::take(&mut self.speech) {
            Speech::Waiting(words) => {
                if process_talk_request(&mut self.actor) {
                    self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                    self.listening = true;
                    self.show(play, words, false);
                } else {
                    // Without words of its own: they're shown once he listens.
                    self.actor.text_id = 0;
                    self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                    offer_talk_range(play, &self.actor, EARSHOT.0, EARSHOT.1, 0);
                    self.speech = Speech::Waiting(words);
                }
            }
            Speech::Said => {
                self.speech = match play.message_state() {
                    TEXT_STATE_CHOICE if play.message_should_advance() => {
                        self.answer = Some(play.msg_ctx.choice_index as usize + 1);
                        Speech::Read
                    }
                    TEXT_STATE_EVENT if play.message_should_advance() => {
                        self.answer = Some(1);
                        Speech::Read
                    }
                    // Words that close by themselves.
                    TEXT_STATE_CLOSING | TEXT_STATE_NONE => {
                        self.answer = Some(1);
                        self.listening = false;
                        Speech::Quiet
                    }
                    _ => Speech::Said,
                };
            }
            other => self.speech = other,
        }
        let Some(script) = self.script.as_mut().filter(|_| self.foe.is_none()) else { return };
        if self.speech == Speech::Quiet && !self.listening && !self.leaving && self.gift == Gift::None && script.has("on_talk") && !script.running("on_talk") {
            if process_talk_request(&mut self.actor) {
                self.listening = true;
                let _ = script.start("on_talk");
                return;
            }
            // The original asks whether the head's in the picture. Of somebody tall it isn't to who stands before them, so
            // that a part at Link's own height will do.
            let mut near = self.actor.focus_pos;
            near.y = near.y.min(self.actor.world_pos.y + AT_HIS_HEIGHT);
            let seen = |p: Vec3| {
                let (p, inv_w) = kit_world::target::project_pos(play.view_proj, p);
                (p.x * inv_w).abs() <= 1.0 && (p.y * inv_w).abs() <= 1.0
            };
            if seen(self.actor.focus_pos) || seen(near) {
                self.actor.text_id = 0;
                match self.reach {
                    Some(r) => offer_talk(play, &self.actor, r),
                    None => offer_talk_default(play, &self.actor),
                };
            }
        }
    }

    fn show(&mut self, play: &mut PlayState, words: Vec<u8>, go_on: bool) {
        play.say(words, play.cur_actor, go_on);
        self.speech = Speech::Said;
    }

    /// The box, once the script has gone on: up while it's still talking, else closed.
    fn settle(&mut self, play: &mut PlayState) {
        if !self.listening || self.speech == Speech::Said {
            return;
        }
        let talks = self.script.as_ref().is_some_and(|s| s.running("on_talk"));
        if !talks || self.gift != Gift::None {
            self.close(play);
        } else if self.speech == Speech::Read {
            play.msg_ctx.msg_mode = MSGMODE_PAUSED;
            self.speech = Speech::Quiet;
        }
    }

    fn close(&mut self, play: &mut PlayState) {
        play.with_msg(|m, f| m.let_go(f.audio));
        self.speech = Speech::Quiet;
        self.listening = false;
        self.leaving = true;
    }

    /// Lets Link go again until he has gone.
    fn see_off(&mut self, play: &mut PlayState) {
        let Some(p) = play.player.and_then(|h| play.actors.get(h)) else { return };
        let mine = p.as_player().is_some_and(|p| p.talk_target().0 == play.cur_actor);
        if p.base().flags & ACTOR_FLAG_TALK == 0 || !mine {
            self.leaving = false;
        } else if play.message_state() == TEXT_STATE_NONE {
            play.with_msg(|m, f| m.let_go(f.audio));
        }
    }

    /// Where `there` is from it: across only, if it stands on the ground.
    fn towards(&self, there: Vec3) -> Vec3 {
        let d = there - self.actor.world_pos;
        if self.stands { Vec3 { y: 0.0, ..d } } else { d }
    }

    /// The angle `v` says: degrees as in a place's file, or towards a point.
    fn angle(&self, v: Option<&Value>) -> Result<i16, String> {
        match v {
            Some(Value::Number(n)) => Ok(Facing(*n as f32).game_angle()),
            Some(Value::Vector(p)) => {
                let d = Vec3::from(*p) - self.actor.world_pos;
                Ok(if d.x == 0.0 && d.z == 0.0 { self.actor.shape_rot.y } else { (f_atan2f(d.x, d.z) * (32768.0 / PI)) as i32 as i16 })
            }
            _ => Err("wants a facing in degrees, or a vector to face".into()),
        }
    }

    fn face(&mut self, yaw: i16) {
        self.actor.shape_rot.y = yaw;
        self.actor.world_rot.y = yaw;
    }

    /// Whether any of it is in the picture, with no wall before it: its foot, its middle, its top or its sides.
    fn seen(&self, play: &PlayState) -> bool {
        let (at, eye) = (self.actor.world_pos, play.active_camera().eye);
        let (radius, height) = (self.actor.col_chk_info.cyl_radius as f32, (self.actor.col_chk_info.cyl_height as f32).max(10.0));
        let across = Vec3::new(eye.z - at.z, 0.0, at.x - eye.x).normalize_or_zero() * radius;
        [Vec3::Y * 5.0, Vec3::Y * height / 2.0, Vec3::Y * height, across + Vec3::Y * height / 2.0, Vec3::Y * height / 2.0 - across].iter().any(|&d| {
            let p = play.view_proj * (at + d).extend(1.0);
            p.w > 0.0 && p.x.abs() <= p.w && p.y.abs() <= p.w && play.col.entity_line_test(eye, at + d, true, true, true, true).is_none()
        })
    }

    fn animation(&self, play: &PlayState, name: &str) -> Result<Anim, String> {
        let Model::Jointed { file, name: model, .. } = &self.model else { return Err("its model has no bones to move".into()) };
        let assets = play.assets.as_ref().ok_or("no assets")?;
        // One of the world's own has its movements by their names alone.
        let own = format!("{model}_");
        if file == OWN && !name.contains('/') && !name.starts_with(&own) {
            let whole = format!("{own}{name}");
            if !assets.pack.assets.contains(&keys::anim(OWN, &whole)) {
                let all = assets.pack.assets.names(&keys::anim(OWN, &own));
                let all: Vec<String> = all.iter().filter_map(|n| Some(n.rsplit_once('/')?.1[own.len()..].to_string())).collect();
                let has = if all.is_empty() { "none at all".into() } else { all.join(", ") };
                return Err(format!("own/{model} has no movement \"{name}\": it has {has}"));
            }
            return assets.animation(OWN, &whole).map_err(|e| format!("{e:#}"));
        }
        let (file, name) = name.split_once('/').unwrap_or((file, name));
        if !assets.pack.assets.contains(&keys::anim(file, name)) {
            let all: Vec<String> = assets.pack.assets.names(&format!("anim/{file}/")).iter().filter_map(|n| Some(n.rsplit_once('/')?.1.to_string())).collect();
            return Err(format!("{file} has no animation \"{name}\"{}", nearest(name, all.iter())));
        }
        assets.animation(file, name).map_err(|e| format!("{e:#}"))
    }

    /// What the script asks. An error is told to it, on its own line.
    fn answer(&mut self, play: &mut PlayState, asked: &str, a: &[Value]) -> Result<Value, String> {
        let vector = |v: Vec3| Ok(Value::Vector(v.to_array()));
        match asked {
            "pos" => vector(self.actor.world_pos),
            "home" => vector(self.actor.home_pos),
            "facing" => Ok(Value::Number(Facing::from_game_angle(self.actor.shape_rot.y).0 as f64)),
            "put" => {
                self.actor.world_pos = point(a.first())?;
                self.actor.prev_pos = self.actor.world_pos;
                self.actor.velocity = Vec3::ZERO;
                Ok(Value::Nothing)
            }
            "face" => {
                let yaw = self.angle(a.first())?;
                self.face(yaw);
                Ok(Value::Nothing)
            }
            // By so many degrees at most; what's left.
            "turn" => {
                let to = self.angle(a.first())?;
                let by = (number(a.get(1), "a speed")?.max(0.0) * (65536.0 / 360.0)).min(32767.0) as i32;
                let left = to.wrapping_sub(self.actor.shape_rot.y) as i32;
                self.face(self.actor.shape_rot.y.wrapping_add(left.clamp(-by, by) as i16));
                Ok(Value::Number((left.abs() - by).max(0) as f64))
            }
            // So far at most; what's left.
            "step" => {
                let d = self.towards(point(a.first())?);
                let by = number(a.get(1), "a speed")?.max(0.0) as f32;
                let left = d.length();
                self.actor.world_pos += if left <= by { d } else { d / left * by };
                Ok(Value::Number((left - by).max(0.0) as f64))
            }
            "near_link" => Ok(Value::YesNo(self.actor.world_pos.distance(player_pos(play)) < number(a.first(), "a distance")? as f32)),
            "link_distance" => Ok(Value::Number(self.actor.world_pos.distance(player_pos(play)) as f64)),
            "seen" => Ok(Value::YesNo(self.shown && self.seen(play))),
            "sees_link" => {
                let from = self.actor.world_pos + Vec3::Y * (self.actor.col_chk_info.cyl_height as f32 * 0.8).max(10.0);
                Ok(Value::YesNo(play.col.entity_line_test(from, player_pos(play) + Vec3::Y * 40.0, true, true, true, true).is_none()))
            }
            "path" => {
                let Some(p) = self.thing.paths.get("path").and_then(|&p| play.setup_path_list().get(p)) else { return Err("it has no path: give it its setting \"path\"".into()) };
                Ok(Value::List((0..p.count()).map(|i| Value::Vector(p.point(i).to_array())).collect()))
            }
            "play" | "play_once" => {
                let anim = self.animation(play, text(a.first(), "an animation's name")?)?;
                let Model::Jointed { skel, .. } = &mut self.model else { return Ok(Value::Nothing) };
                let last = anim.last_frame();
                let fast = if let None | Some(Value::Nothing) = a.get(1) { 1.0 } else { number(a.get(1), "how fast, 1 for as it was made")?.clamp(0.0, 10.0) as f32 };
                self.played = false;
                if asked == "play_once" {
                    // Into it from how it stands, but for one that takes up where the last one ended: `raise`, then `blow`.
                    let on = skel.mode == ANIMMODE_ONCE && skel.cur_frame >= skel.end_frame - 1.5;
                    // One that never ended would be waited for in vain.
                    skel.change(anim, fast.max(0.05), 0.0, last, ANIMMODE_ONCE, if on { 0.0 } else { -3.0 });
                } else if !skel.is(&anim.name) || skel.mode != ANIMMODE_LOOP {
                    // Into it from how it stands.
                    skel.change(anim, fast, 0.0, last, ANIMMODE_LOOP, -4.0);
                } else {
                    skel.play_speed = fast;
                }
                Ok(Value::Nothing)
            }
            "played" => Ok(Value::YesNo(self.played)),
            // `hum`: one the original asks for every update it's to be heard, and that otherwise goes on by itself for minutes.
            "sound" | "hum" | "world_sound" => {
                let name = text(a.first(), "a sound's name, such as NA_SE_EV_DIG_UP")?;
                let tables = play.assets.as_ref().map(|a| a.audio.clone()).ok_or("no assets")?;
                let id = tables.sfx_id(name).ok_or_else(|| format!("there's no sound \"{name}\"{}", nearest(name, tables.sfx_names())))?;
                if asked == "hum" {
                    audio_play_actor_sfx2(play, id & !kit_world::audio::sfx::SFX_FLAG)
                } else if asked == "sound" {
                    audio_play_actor_sfx2(play, id)
                } else {
                    play.audio.play_sfx_centered(id)
                }
                Ok(Value::Nothing)
            }
            "note" => {
                self.note = match a.first() {
                    None | Some(Value::Nothing) => None,
                    v => {
                        let name = text(v, "a note: \"a\", \"down\", \"right\", \"left\" or \"up\"")?;
                        let button = NOTES.iter().position(|n| *n == name).ok_or_else(|| unknown("note", name, NOTES.iter()))? as u8;
                        let or = |v: Option<&Value>, what: &str, d: f64| if let None | Some(Value::Nothing) = v { Ok(d) } else { number(v, what) };
                        let (heard, bend) = (or(a.get(1), "from how far it's heard", 1000.0)?, or(a.get(2), "how much higher than Link's it is, 1 for the same", 1.0)?);
                        Some(Note { button, heard: heard.max(1.0) as f32, bend: bend.clamp(0.25, 4.0) as f32 })
                    }
                };
                let loud = self.loud(play);
                play.audio.other_plays(self.note.map(|n| n.button), loud, self.note.map_or(1.0, |n| n.bend));
                Ok(Value::Nothing)
            }
            "teach" => {
                let song = song_number(text(a.first(), "a song's name")?)?;
                let near = if let None | Some(Value::Nothing) = a.get(1) { 80.0 } else { number(a.get(1), "how near he has to be")? };
                Ok(Value::YesNo(self.teach(play, song, near as f32)))
            }
            "show" => {
                self.shown = matches!(a.first(), None | Some(Value::YesNo(true)));
                self.actor.shape_shadow_scale = if self.shown { self.shadow } else { 0.0 };
                Ok(Value::Nothing)
            }
            "scale" => {
                self.actor.scale = match a.first() {
                    Some(Value::Vector(v)) => Vec3::from(*v),
                    v => Vec3::splat(number(v, "a scale, such as 0.01, or one each way in a vector")? as f32),
                };
                Ok(Value::Nothing)
            }
            // Forward, then to its right.
            "tilt" => {
                let angle = |v: Option<&Value>| match v {
                    None | Some(Value::Nothing) => Ok(0),
                    v => number(v, "how far it leans, in degrees").map(|d| (d * (65536.0 / 360.0)).round() as i64 as i16),
                };
                (self.actor.shape_rot.x, self.actor.shape_rot.z) = (angle(a.first())?, angle(a.get(1))?);
                Ok(Value::Nothing)
            }
            // What of it one sees through, from 0 to 1.
            // The original's people have their eyes and mouths swapped as they draw: each face is a mesh of its own.
            "look" => {
                let name = text(a.first(), "a face's name, such as En_Go2/eye1_mouth0")?;
                let assets = play.assets.as_ref().ok_or("no assets")?;
                let face = keys::bake(name);
                if !assets.pack.assets.contains(&face) {
                    return Err(format!("there's no face \"{name}\""));
                }
                if let Model::Jointed { mesh, afar, .. } = &mut self.model {
                    *mesh = MeshKey::named(face);
                    *afar = None;
                }
                Ok(Value::Nothing)
            }
            "fade" => {
                self.seen_through = (number(a.first(), "how much of it there is, from 0 to 1")?.clamp(0.0, 1.0) * 255.0).round() as u8;
                Ok(Value::Nothing)
            }
            "effect" => {
                let name = text(a.first(), "what to show: \"dust\", \"fire\" or \"splash\"")?;
                let at = if let None | Some(Value::Nothing) = a.get(1) { self.actor.world_pos } else { point(a.get(1))? };
                let size = if let None | Some(Value::Nothing) = a.get(2) { 1.0 } else { number(a.get(2), "how big, 1 for as usual")? };
                self.effect(play, name, at, size.clamp(0.05, 20.0) as f32)
            }
            "button" => {
                let word = text(a.first(), "what the A button says, such as \"open\"")?;
                let known = BUTTONS.iter().find(|b| b.0 == word).ok_or_else(|| unknown("word for the A button", word, BUTTONS.iter().map(|b| &b.0)))?;
                self.button = Some(known.1);
                Ok(Value::Nothing)
            }
            "link_on" => Ok(Value::YesNo(self.bg != BG_ACTOR_MAX && play.col.dyna.interact_flag(self.bg, DYNA_INTERACT_PLAYER_ON_TOP))),
            "drop" => {
                let name = text(a.first(), "something to drop")?;
                let what = item_names::dropped(name).ok_or_else(|| unknown("thing to drop", name, item_names::names()[2].iter()))?;
                let at = if a.get(1).is_some_and(|v| *v != Value::Nothing) { point(a.get(1))? } else { self.actor.world_pos };
                item_drop_collectible(play, at, what);
                Ok(Value::Nothing)
            }
            "remove" => {
                self.actor.kill();
                Ok(Value::Nothing)
            }
            "say" => {
                if self.speech != Speech::Quiet && self.speech != Speech::Read || self.gift != Gift::None {
                    return Ok(Value::YesNo(false));
                }
                let answers = match a.get(1) {
                    Some(Value::List(l)) => {
                        let l: Vec<String> = l.iter().map(|v| text(Some(v), "each answer in quotes").map(str::to_string)).collect::<Result<_, _>>()?;
                        if l.is_empty() {
                            return Err("me:ask wants two or three answers after the words: { \"Yes\", \"No\" }".into());
                        }
                        l
                    }
                    Some(Value::Nothing) | None => Vec::new(),
                    _ => return Err("the answers go in a list: { \"Yes\", \"No\" }".into()),
                };
                let words = script_message(text(a.first(), "words")?, &answers)?;
                self.answer = None;
                if self.listening {
                    self.show(play, words, self.speech == Speech::Read)
                } else {
                    self.speech = Speech::Waiting(words)
                }
                Ok(Value::YesNo(true))
            }
            "said" => Ok(self.answer.take().map_or(Value::Nothing, |n| Value::Number(n as f64))),
            "give" => {
                let name = text(a.first(), "an item")?;
                let items = play.assets.as_ref().map(|a| &a.items);
                let item = items.and_then(|i| i.given(name)).ok_or_else(|| unknown("item", name, all_items(play, 0).iter()))?;
                if self.listening {
                    // His hands are free once he's done listening.
                    if self.speech != Speech::Said {
                        self.close(play);
                    }
                    return Ok(Value::YesNo(false));
                }
                if actor_has_parent(&self.actor) {
                    self.actor.parent = None;
                    self.gift = Gift::Taken;
                    return Ok(Value::YesNo(true));
                }
                offer_get_item_range(play, &self.actor, item, EARSHOT.0, EARSHOT.1);
                Ok(Value::YesNo(false))
            }
            "given" => {
                let holds_up = play.player_view().is_some_and(|p| p.state1 & PLAYER_STATE1_10 != 0);
                let done = !holds_up && matches!(play.message_state(), TEXT_STATE_NONE | TEXT_STATE_CLOSING);
                if done {
                    self.gift = Gift::None;
                }
                Ok(Value::YesNo(done))
            }
            // Another of the place's things, if it's there.
            "world_where" => {
                let id = text(a.first(), "a thing's id")?;
                let place = self.thing.name.split('.').next().unwrap_or_default();
                let whole = if id == "me" { self.thing.name.clone() } else { format!("{place}.{id}") };
                let Some(t) = play.things.iter().find(|t| t.thing.name == whole) else {
                    let all: Vec<String> = play.things.iter().map(|t| t.thing.name[place.len() + 1..].to_string()).collect();
                    return Err(format!("there's no thing \"{id}\" here{}", nearest(id, all.iter())));
                };
                if whole == self.thing.name {
                    return vector(self.actor.world_pos);
                }
                let Some(h) = t.actor.filter(|&h| play.actors.actor(h).is_some_and(|a| !a.killed)) else { return Ok(Value::Nothing) };
                // Or one of its joints.
                if !matches!(a.get(1), None | Some(Value::Nothing)) {
                    let n = number(a.get(1), "which of its joints, from 1")? as usize;
                    if let Some(p) = play.actors.downcast::<Scripted>(h).map(|s| s.joint(n)).transpose()?.flatten() {
                        return vector(p);
                    }
                }
                Ok(play.actors.actor(h).map_or(Value::Nothing, |a| Value::Vector(a.world_pos.to_array())))
            }
            "world_shake" => {
                let how = number(a.first(), "how hard: 1 to 10")?.clamp(0.0, 40.0);
                let long = if let None | Some(Value::Nothing) = a.get(1) { 1.0 } else { number(a.get(1), "for how many seconds")? };
                play.actor_request_quake_and_rumble(0.0, how.round() as i16, (long * 20.0).clamp(1.0, 600.0) as i16);
                Ok(Value::Nothing)
            }
            "world_watch" => {
                let (from, at) = (point(a.first())?, point(a.get(1))?);
                if from.distance(at) < 1.0 {
                    return Err("wants two places: where to look from, and what to look at".into());
                }
                play.watch(from, at, (number(a.get(2), "for how many seconds")? * 20.0).clamp(1.0, 1200.0) as i16);
                Ok(Value::Nothing)
            }
            "world_dark" => {
                play.shut_eyes((number(a.first(), "for how many seconds")? * 20.0).clamp(1.0, 1200.0) as i16);
                Ok(Value::Nothing)
            }
            "world_music" => {
                use kit_world::audio::scene::MUSIC;
                let music = match a.first() {
                    None | Some(Value::Nothing) => None,
                    _ => {
                        let name = text(a.first(), "what music")?;
                        let names: Vec<&str> = MUSIC.iter().map(|m| m.0).collect();
                        Some(MUSIC.iter().find(|m| m.0 == name).ok_or_else(|| unknown("music", name, names.iter()))?.1)
                    }
                };
                play.play_music(music);
                Ok(Value::Nothing)
            }
            "link_pos" => vector(player_pos(play)),
            "link_facing" => Ok(Value::Number(play.player_view().map_or(0.0, |p| Facing::from_game_angle(p.shape_yaw).0 as f64))),
            // As the nut that comes off it reads it (`EnNutsball_Projectile`): `shieldMf`'s yaw, from the last draw, turned about.
            "link_shield" => {
                let yaw = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).map(|p| p.shield_mf().to_yxz_rot_s(false)[1].wrapping_add(-0x8000i16));
                Ok(Value::Number(yaw.map_or(0.0, |y| Facing::from_game_angle(y).0 as f64)))
            }
            // As out of an `exits/box`. Not yet, while he listens or comes in.
            "link_go_to" => {
                let s = text(a.first(), "a place, or place.spawn")?;
                let ways = play.assets.as_ref().map(|a| &a.ways).ok_or("no assets")?;
                let Some(&way) = ways.get(s) else {
                    let place = s.split('.').next().unwrap_or_default();
                    let of = |spawns: bool| ways.keys().filter(move |w| w.contains('.') == spawns);
                    return Err(match ways.contains_key(place) {
                        true => format!("\"{place}\" has no such spawn as \"{s}\"{}", nearest(s, of(true).filter(|w| w.split('.').next() == Some(place)))),
                        false => format!("there's no place \"{place}\"{}", nearest(place, of(false))),
                    });
                };
                let white = match a.get(1) {
                    None | Some(Value::Nothing) => false,
                    Some(Value::Text(t)) if t == "white" || t == "black" => t == "white",
                    _ => return Err("the fade is \"black\" or \"white\"".into()),
                };
                if self.listening {
                    if self.speech != Speech::Said {
                        self.close(play);
                    }
                    return Ok(Value::YesNo(false));
                }
                Ok(Value::YesNo(!self.leaving && self.gift == Gift::None && play.send_link(way, white)))
            }
            // One of the project's own that he hands over.
            "link_take" => {
                let name = text(a.first(), "an item")?;
                let own: Vec<&str> = play.assets.iter().flat_map(|a| &a.items.own).map(|i| i.name.as_str()).collect();
                if !own.contains(&name) {
                    return Err(match all_items(play, 0).contains(&name) {
                        true => format!("it can't take \"{name}\": only items of the project's own can be taken"),
                        false => unknown("item", name, own.iter()),
                    });
                }
                Ok(Value::YesNo(play.take_own_item(name)))
            }
            // Counted down as a shop's price is. What's still being counted off isn't there to be spent again.
            "link_pay" => {
                let n = number(a.first(), "how many Rupees")?;
                if n.fract() != 0.0 || !(0.0..=999.0).contains(&n) {
                    return Err("wants a whole number of Rupees, up to 999".into());
                }
                let has = play.save.rupees + play.save.rupee_accumulator.min(0) >= n as i16;
                if has {
                    rupees_change_by(&mut play.save, -(n as i16));
                }
                Ok(Value::YesNo(has))
            }
            "link_hurt" => {
                let hearts = number(a.first(), "how many hearts")?;
                let yaw = self.actor.yaw_towards_player;
                actor_set_player_knockback_small(play, 6.0, yaw, 4.0, (hearts as f32 * HEART).round().clamp(0.0, 255.0) as u8);
                Ok(Value::Nothing)
            }
            "get" | "set" | "world_get" | "world_set" => {
                let name = text(a.first(), "a fact's name")?;
                let name = if asked.starts_with("world") { name.to_string() } else { format!("me.{name}") };
                let name = self.fact(play, &name)?;
                if asked.ends_with("get") {
                    return Ok(Value::Number(play.fact(&name) as f64));
                }
                let v = match a.get(1) {
                    Some(Value::YesNo(b)) => *b as i32,
                    Some(Value::Number(n)) if n.fract() == 0.0 && n.abs() <= i32::MAX as f64 => *n as i32,
                    _ => return Err("wants what to set it to: true, false or a whole number".into()),
                };
                play.set_fact(&name, v);
                Ok(Value::Nothing)
            }
            "world_is" => {
                let s = text(a.first(), "a condition")?;
                let mut c: Condition = s.parse().map_err(|e| format!("\"{s}\": {e}"))?;
                let mut wrong = None;
                c.facts_mut(&mut |n| match self.fact(play, n) {
                    Ok(whole) => *n = whole,
                    Err(e) => wrong = Some(e),
                });
                c.asks(&mut |of| match of {
                    Condition::Has(i) if !all_items(play, 1).contains(&i.as_str()) => wrong = Some(unknown("item", i, all_items(play, 1).iter())),
                    Condition::Wears(m) if !item_names::wearable().contains(&m.as_str()) => wrong = Some(unknown("something to wear", m, item_names::wearable().iter())),
                    _ => {}
                });
                wrong.map_or_else(|| Ok(Value::YesNo(play.holds(Some(&c)))), Err)
            }
            // Where its body begins and ends, from its spot: what hangs has it below.
            // Where one of its joints is just now, for what hangs on it.
            "joint" => match self.joint(number(a.first(), "which joint, from 1")? as usize)? {
                Some(p) => vector(p),
                None => Ok(Value::Nothing),
            },
            "body" => {
                let (low, high) = (number(a.first(), "where its body begins")? as i16, number(a.get(1), "where it ends")? as i16);
                if high <= low {
                    return Err(format!("its body begins at {low} and ends at {high}: the second must be higher"));
                }
                let b = self.body.as_mut().ok_or("it has no body: its radius is 0")?;
                (b.dim.y_shift, b.dim.height) = (low, high - low);
                (self.actor.col_chk_info.cyl_y_shift, self.actor.col_chk_info.cyl_height) = (low, high - low);
                Ok(Value::Nothing)
            }
            "strike" | "landed" | "guard" | "lie_low" | "health" | "heal" => self.foe_answer(asked, a),
            _ => Err(format!("there's no {asked}")),
        }
    }

    /// How loud its note is where Link is.
    fn loud(&self, play: &PlayState) -> f32 {
        self.note.map_or(0.0, |n| (1.0 - self.actor.world_pos.distance(player_pos(play)) / n.heard).clamp(0.0, 1.0).powf(1.5))
    }

    /// As the original's who teach a song (`EnMa1`): Link takes his ocarina out beside it, hears the song,
    /// and plays it after it. `true` once he has.
    fn teach(&mut self, play: &mut PlayState, song: u8, near: f32) -> bool {
        // Everybody else stands still while he has it out.
        self.actor.flags |= ACTOR_FLAG_UPDATE_DURING_OCARINA;
        let me = play.cur_actor;
        let distance = self.actor.world_pos.distance(player_pos(play));
        let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) else { return false };
        match self.lesson {
            Lesson::None if p.state_flags2() & STATE2_24 != 0 && distance < near * 1.5 => {
                p.change_state_flags2(STATE2_25, 0);
                p.set_unk_6a8(me);
                play.message_start_ocarina(OCARINA_ACTION_TEACH_MINUET + song as u16);
                self.lesson = Lesson::Shown;
            }
            Lesson::None if distance < near => p.change_state_flags2(STATE2_23, 0),
            Lesson::None => {}
            Lesson::Shown => {
                p.change_state_flags2(STATE2_23, 0);
                if play.msg_ctx.msg_mode == MSGMODE_SONG_DEMONSTRATION_DONE {
                    play.message_start_ocarina(OCARINA_ACTION_PLAYBACK_MINUET + song as u16);
                    self.lesson = Lesson::Tried;
                }
            }
            Lesson::Tried if play.msg_ctx.ocarina_mode >= OCARINA_MODE_03 => {
                let learned = play.msg_ctx.ocarina_mode == OCARINA_MODE_03;
                play.msg_ctx.ocarina_mode = OCARINA_MODE_04;
                self.lesson = Lesson::None;
                return learned;
            }
            Lesson::Tried => p.change_state_flags2(STATE2_23, 0),
        }
        false
    }

    /// The song Link has just played to its end, if he has.
    fn heard(&mut self, play: &PlayState) -> Option<&'static str> {
        let n = play.msg_ctx.songs_played;
        (std::mem::replace(&mut self.songs_heard, n) != n).then(|| SONGS.get(play.msg_ctx.last_played_song as usize).copied()).flatten()
    }

    fn effect(&mut self, play: &mut PlayState, name: &str, at: Vec3, size: f32) -> Result<Value, String> {
        let up = Vec3::new(0.0, 0.3, 0.0);
        match name {
            // A ring of it, going out.
            "dust" => {
                let (scale, n) = ((300.0 * size) as i16, 12);
                play.with_ss(|ss| {
                    for k in 0..n {
                        let turn = k as f32 / n as f32 * 2.0 * PI + ss.rand.zero_one() * 0.4;
                        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
                        ss.func_800286cc(at + out * 20.0 * size, out * 3.0 * size.sqrt(), up - out * 0.12, scale, 30);
                    }
                })
            }
            "fire" => play.with_ss(|ss| ss.d_fire_spawn(at, Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, (100.0 * size) as i16, 35, 255, 20, 8)),
            "splash" => play.with_ss(|ss| ss.g_splash_spawn(at, None, None, 0, (500.0 * size) as i16)),
            // Off hot iron: they fly up and out, and fall.
            "sparks" => play.with_ss(|ss| {
                for _ in 0..(10.0 * size.clamp(0.5, 3.0)) as i32 {
                    let turn = ss.rand.zero_one() * 2.0 * PI;
                    let (out, rise) = ((1.5 + 3.5 * ss.rand.zero_one()) * size.sqrt(), (2.5 + 4.0 * ss.rand.zero_one()) * size.sqrt());
                    let (life, big) = (9 + (8.0 * ss.rand.zero_one()) as i16, (22.0 + 26.0 * ss.rand.zero_one()) * size.sqrt());
                    ss.func_8002836c(at, Vec3::new(turn.sin() * out, rise, turn.cos() * out), Vec3::new(0.0, -0.75, 0.0), [255, 240, 150, 255], [255, 90, 0, 255], big as i16, -2, life);
                }
            }),
            _ => return Err(unknown("effect", name, ["dust", "fire", "splash", "sparks"].iter())),
        }
        Ok(Value::Nothing)
    }

    /// A fact's whole name, from how a condition in this place would write it.
    fn fact(&self, play: &PlayState, name: &str) -> Result<String, String> {
        let place = self.thing.name.split('.').next().unwrap_or_default();
        let whole = match name.split('.').collect::<Vec<_>>()[..] {
            ["me", f] => self.thing.fact(f),
            [_, _] => format!("{place}.{name}"),
            _ => name.to_string(),
        };
        let facts = play.assets.as_ref().map(|a| &a.facts).ok_or("no assets")?;
        if facts.contains_key(&whole) {
            return Ok(whole);
        }
        // As they're written here.
        let all: Vec<String> = facts.keys().map(|f| f.strip_prefix(place).and_then(|f| f.strip_prefix('.')).unwrap_or(f).to_string()).collect();
        Err(match name.strip_prefix("me.") {
            Some(f) => format!("it has no fact \"{f}\", only {}", self.thing.kind.prefab.facts.iter().map(|f| f.name).collect::<Vec<_>>().join(", ")),
            None => format!("there's no fact \"{name}\"{}", nearest(name, all.iter())),
        })
    }

    /// One of Link's weapons has struck it: what `on_hit` is told, if that counts.
    fn struck(&mut self, play: &mut PlayState) -> Option<Vec<Value>> {
        let b = self.body.as_mut().filter(|b| b.base.ac_flags & AC_HIT != 0)?;
        b.base.ac_flags &= !(AC_HIT | AC_BOUNCED);
        let by = struck_by(b.info.ac_hit_elem.map_or(0, |h| h.at_dmg_info.dmg_flags));
        let mut told = vec![Value::Text(by.into())];
        if self.foe.is_some() {
            told.push(Value::Number(self.foe_struck(play, by)? as f64));
        }
        Some(told)
    }

    fn run(&mut self, play: &mut PlayState) {
        let (struck, heard) = (self.struck(play), self.heard(play));
        if self.note.is_some() {
            play.audio.ocarina.other_volume = self.loud(play);
        }
        let beaten = self.foe.as_ref().is_some_and(|f| f.fall != foe::Fall::Stands);
        let Some(mut script) = self.script.take() else { return };
        let mut r = Ok(());
        if !std::mem::replace(&mut self.begun, true) && !beaten {
            r = script.start("on_start").map(drop);
        }
        if let Some(told) = struck.filter(|_| !beaten) {
            r = r.and(script.start_with("on_hit", told).map(drop));
        }
        if let Some(song) = heard.filter(|_| !beaten) {
            r = r.and(script.start_with("on_song", vec![Value::Text(song.into())]).map(drop));
        }
        // `answer` is this thing's own, so the script is out of it meanwhile.
        let r = r.and_then(|()| script.update(&mut |asked, args| self.answer(play, asked, args)));
        match r {
            Ok(()) => self.script = Some(script),
            // It does nothing more; the thing stays as it is.
            Err(e) => trouble(play, self.thing.script.as_ref().map_or("", |s| &s.file), &e),
        }
    }
}

/// The song a script calls so.
fn song_number(name: &str) -> Result<u8, String> {
    kit_world::own_songs::number(name).ok_or_else(|| unknown("song", name, SONGS.iter()))
}

/// What Link struck it with, as a script reads it.
fn struck_by(flags: u32) -> &'static str {
    const NAMES: [(u32, &str); 12] = [
        (DMG_FIRE, "fire"),
        (DMG_ARROW_ICE | DMG_MAGIC_ICE, "ice"),
        (DMG_ARROW_LIGHT | DMG_MAGIC_LIGHT, "light"),
        (DMG_ARROW, "arrow"),
        (DMG_SWORD, "sword"),
        (DMG_HAMMER, "hammer"),
        (DMG_EXPLOSIVE, "bomb"),
        (DMG_HOOKSHOT, "hookshot"),
        (DMG_SLINGSHOT, "slingshot"),
        (DMG_BOOMERANG, "boomerang"),
        (DMG_DEKU_STICK, "stick"),
        (DMG_DEKU_NUT, "nut"),
    ];
    NAMES.iter().find(|(f, _)| flags & f != 0).map_or("something", |n| n.1)
}

/// Says what went wrong, once.
fn trouble(play: &mut PlayState, file: &str, e: &kit_script::Error) {
    let said = format!("{file}, {e}");
    if !play.troubles.contains(&said) {
        println!("{said}");
        play.troubles.push(said);
    }
}

fn model(play: &PlayState, thing: &Thing) -> Result<Model, String> {
    let Some((Some(file), name)) = thing.settings.asset("model") else { return Ok(Model::None) };
    let assets = play.assets.as_ref().ok_or("no assets")?;
    let mesh = MeshKey::named(keys::mesh(file, name));
    if !assets.pack.assets.contains(&keys::skeleton(file, name)) {
        if let Some(look) = assets.own_looks.get(name).filter(|_| file == OWN) {
            let through = look.through.then(|| MeshKey::named(keys::mesh(OWN, &see_through(name))));
            return Ok(Model::Own { solid: look.solid.then_some(mesh), through, scrolls: look.scrolls.clone(), flames: look.flames.clone() });
        }
        return Ok(Model::Still(mesh));
    }
    let wrong = |e| format!("{e:#}");
    let skeleton = assets.skeleton(file, name).map_err(wrong)?;
    let anim = match thing.settings.0.get("animation") {
        Some(Set::Asset { file: of, name }) => Some(assets.animation(of.as_deref().unwrap_or(file), name).map_err(wrong)?),
        // One of the world's own stands so by itself.
        _ => (file == OWN).then(|| format!("{name}_idle")).filter(|n| assets.pack.assets.contains(&keys::anim(OWN, n))).and_then(|n| assets.animation(OWN, &n).ok()),
    };
    let afar = assets.creature_sizes.get(name).filter(|_| file == OWN).map(|&size| (size, afar::keys_of(name)));
    Ok(Model::Jointed { mesh, afar, file: file.into(), name: name.into(), skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), anim), skeleton })
}

fn number(v: Option<&Value>, what: &str) -> Result<f64, String> {
    match v {
        Some(Value::Number(n)) if n.is_finite() => Ok(*n),
        _ => Err(format!("wants {what}")),
    }
}

fn text<'a>(v: Option<&'a Value>, what: &str) -> Result<&'a str, String> {
    match v {
        Some(Value::Text(s)) => Ok(s),
        _ => Err(format!("wants {what}")),
    }
}

fn point(v: Option<&Value>) -> Result<Vec3, String> {
    match v {
        Some(Value::Vector(p)) if p.iter().all(|c| c.abs() <= i16::MAX as f32) => Ok(Vec3::from(*p)),
        Some(Value::Vector(_)) => Err(format!("that's too far out: a place reaches {} units from its middle", i16::MAX)),
        _ => Err("wants a place, such as vector.create(0, 100, 0) or link:pos()".into()),
    }
}

/// The names of items: the original's that can be given (0) or asked after (1), and the project's own.
fn all_items(play: &PlayState, of: usize) -> Vec<&str> {
    let own = play.assets.iter().flat_map(|a| &a.items.own).map(|i| i.name.as_str());
    item_names::names()[of].iter().copied().chain(own).collect()
}

fn unknown<'a>(what: &str, name: &str, names: impl Iterator<Item = &'a &'a str>) -> String {
    let all: Vec<String> = names.map(|n| n.to_string()).collect();
    format!("there's no {what} \"{name}\"{}", nearest(name, all.iter()))
}

impl ActorImpl for Scripted {
    fn looks(&self) -> Vec<MeshKey> {
        match &self.model {
            Model::None => Vec::new(),
            Model::Still(mesh) => vec![mesh.clone()],
            Model::Jointed { mesh, afar, .. } => std::iter::once(mesh).chain(afar.iter().flat_map(|a| &a.1)).cloned().collect(),
            Model::Own { solid, through, .. } => solid.iter().chain(through).cloned().collect(),
        }
    }
    fn handling(&self) -> Handling {
        Handling { offers: self.button, ..Default::default() }
    }
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn destroy(&mut self, play: &mut PlayState) {
        if self.note.is_some() {
            play.audio.other_plays(None, 0.0, 1.0);
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }
    fn update(&mut self, play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        self.listen(play);
        self.foe_before();
        self.run(play);
        self.settle(play);
        if self.actor.killed || !self.foe_after(play) {
            return;
        }
        if let Model::Jointed { skel, .. } = &mut self.model
            && skel.animation.is_some()
        {
            self.played |= skel.update();
        }
        // Nobody can bump into or strike who's further off than this, and the lists only hold some 50: a town can
        // have more people than that.
        let near = self.foe.is_some() || self.actor.xz_dist_to_player < 1200.0 + self.actor.col_chk_info.cyl_radius as f32;
        // Nor does the ground change under who stands still over there: looking for it is most of what a figure costs.
        // Nor, for the most part, under who stands near by and isn't pushed: looked for now and then, in case
        // something has moved up to them or away, and not for all of them at once.
        self.beat = self.beat.wrapping_add(1);
        let still = self.stood == Some(self.actor.world_pos) && self.actor.speed_xz == 0.0;
        let left_alone = self.foe.is_none() && self.actor.col_chk_info.displacement == Vec3::ZERO && self.actor.floor_bg_id == BGCHECK_SCENE;
        let rests = still && (!near || left_alone && !self.beat.is_multiple_of(4));
        if self.stands && !rests {
            self.foe_pushed();
            self.actor.move_forward();
            let (radius, height) = (self.actor.col_chk_info.cyl_radius as f32, self.actor.col_chk_info.cyl_height as f32);
            self.actor.update_bg_check_info(&play.col, height / 2.0, radius.max(1.0), 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            self.stood = (self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0).then_some(self.actor.world_pos);
        }
        // The end that's further from its spot: its head, whether it stands or hangs.
        let (low, tall) = (self.actor.col_chk_info.cyl_y_shift as f32, self.actor.col_chk_info.cyl_height as f32);
        self.actor.set_focus(if -low > low + tall { low } else { low + tall });
        if let Some(b) = self.body.as_mut().filter(|_| near) {
            b.update(&self.actor);
            if self.foe.as_ref().is_none_or(|f| f.touches()) {
                play.collision_check_set_oc(&self.actor, 0, b);
            }
            if self.foe.as_ref().map_or_else(|| self.script.as_ref().is_some_and(|s| s.has("on_hit")), |f| f.open()) {
                play.collision_check_set_ac(&self.actor, 0, b);
            }
        }
        self.foe_reaches(play);
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Model::Jointed { skel, .. } = &self.model {
            rs.joints = Some(eng_anim::anim::JointTable { rot: skel.joint_table.clone(), face: 0 });
        }
        rs.switches = vec![self.shown as u32, self.seen_through as u32];
        rs
    }
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if rs.switches.first() != Some(&1) {
            return;
        }
        let at = actor_draw_matrix(rs);
        match &self.model {
            Model::None => {}
            Model::Still(mesh) => out.opa.push(DrawCmd::new(mesh.clone(), at)),
            Model::Own { solid, through, scrolls, flames } => {
                let mut v = own_scroll_values(scrolls, play.gameplay_frames);
                let a = rs.switches.get(1).map_or(255, |&a| a as u8);
                v.prim[FADE_SEGMENT] = Some([255, 255, 255, a]);
                let cmd = |mesh: &MeshKey| DrawCmd { params: DrawParams { segments: Some(v.clone()), ..Default::default() }, ..DrawCmd::new(mesh.clone(), at) };
                out.opa.extend(solid.iter().map(cmd));
                out.xlu.extend(through.iter().filter(|_| a > 0).map(cmd));
                if a > 0 {
                    kit_world::flames::draw(flames.iter(), at, play.gameplay_frames, view, &mut out.xlu);
                }
            }
            Model::Jointed { mesh, afar, skeleton, .. } => {
                let Some(joints) = &rs.joints else { return };
                let mesh = afar.as_ref().map_or(mesh, |(size, meshes)| {
                    let large = size * rs.scale.abs().max_element() / view.eye.distance(at.w_axis.truncate()).max(1.0);
                    meshes.iter().zip(&afar::LEVELS).rev().find(|(_, l)| large < l.under).map_or(mesh, |(m, _)| m)
                });
                out.opa.push(DrawCmd { mesh: mesh.clone(), transform: at, bones: skeleton.pose(joints), params: Default::default() });
            }
        }
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => self.body.as_mut().map(ColliderMut::Cylinder),
            1 => self.foe.as_mut().map(|f| ColliderMut::Cylinder(&mut f.blow)),
            _ => None,
        }
    }
}
