//! What a **scripted enemy** has besides a figure's (docs/engine/SCRIPTS.md): health, blows that
//! Link's shield can stop, a touch that hurts, and being beaten.
//!
//! The script says when it does what. The rest is as with the original's enemies: it turns red and
//! goes back a step when it's hurt, can't be hurt again for a moment, and the picture stands still
//! for the last blow. Then `on_beaten` runs, or its movement `die` plays if it has one; it burns
//! away, and leaves what it does.

use kit_world::actor::{COLORFILTER_BUFFLAG_OPA, COLORFILTER_COLORFLAG_BLUE, COLORFILTER_COLORFLAG_RED};
use kit_world::actor_ctx::enemy_start_finishing_blow;

use super::*;
use crate::enemy;

pub(super) const TOUCH: Setting = Setting::new("touch", Kind::Number(0.0, 15.0, Some(0.0)), "how many hearts only touching it costs Link, in quarters");
pub(super) const STEADY: Setting = Setting::new("steady", Kind::YesNo(false), "blows don't push it back");

/// What it's hurt by, and how much: as a Deku Baba, which each of Link's weapons does something to.
use crate::dummy_target::DAMAGE_TABLE;

/// For so many updates after a blow it can't be hurt by the next.
const HURT: i32 = 10;
/// How fast it goes back then, and how much of that it loses each update.
const PUSHED: f32 = 8.0;
const SLOWS: f32 = 1.2;
/// A beaten one without a movement for it stands so long before it burns, and burns so long.
const STANDS: i32 = 8;
const BURNS: i32 = 14;
/// What it leaves behind by chance, if the project doesn't say: the original's first mixture (`mix_rupees`).
const COLLECTIBLE_DROP_TABLE_0: i16 = 0;

/// Its blow, out only while it strikes. The shield stops it.
const BLOW: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: HURTS_LINK, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 0, height: 0, y_shift: 0, pos: [0; 3] },
};
/// What every enemy's `toucher` has.
const HURTS_LINK: u32 = 0xFFCF_FFFF;

/// What a blow does besides (`HIT_SPECIAL_EFFECT_*`), as a script says it.
const EFFECTS: [(&str, u8); 4] = [("fire", HIT_SPECIAL_EFFECT_FIRE), ("ice", HIT_SPECIAL_EFFECT_ICE), ("shock", HIT_SPECIAL_EFFECT_ELECTRIC), ("knock", HIT_SPECIAL_EFFECT_KNOCKBACK)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fall {
    Stands,
    /// Beaten: for so many updates yet, if neither its script nor a movement says how long.
    Falls(Option<i32>),
    /// For so many updates yet.
    Burns(i32),
}

pub struct Foe {
    /// Where its blow is, while `out` updates are left of it, and how far ahead.
    pub blow: ColliderCylinder,
    out: i32,
    ahead: f32,
    /// What came of the last one.
    landed: Option<&'static str>,
    /// What its blow does to Link, in sixteenths of a heart.
    hurts: u8,
    steady: bool,
    /// Weapons bounce off it.
    guards: bool,
    /// Nobody notices it, and nothing touches it.
    low: bool,
    /// For so many updates it can't be hurt.
    hurt: i32,
    /// How fast it's going back, and which way.
    pushed: f32,
    away: i16,
    pub fall: Fall,
}

impl Foe {
    pub(super) fn new(actor: &mut Actor, body: Option<&mut ColliderCylinder>, thing: &Thing) -> Foe {
        let s = &thing.settings;
        let mut foe = Foe {
            blow: ColliderCylinder::new(&BLOW),
            out: 0,
            ahead: 0.0,
            landed: None,
            hurts: 0,
            steady: s.yes(STEADY.name),
            guards: false,
            low: false,
            hurt: 0,
            pushed: 0.0,
            away: 0,
            fall: Fall::Stands,
        };
        actor.col_chk_info.damage_table = Some(&DAMAGE_TABLE);
        // Link and others push it aside a little, so that several don't stand in one another.
        actor.col_chk_info.mass = if foe.steady { MASS_HEAVY } else { 80 };
        enemy::set_strength(actor, &mut foe.hurts, thing);
        actor.target_mode = crate::helpers::noticed_from(thing);
        let touch = s.number(TOUCH.name).unwrap_or(0.0);
        if let Some(b) = body.filter(|_| touch > 0.0) {
            b.base.at_flags = AT_ON | AT_TYPE_ENEMY;
            b.info.at_elem_flags = ATELEM_ON | ATELEM_SFX_NORMAL;
            b.info.at_dmg_info = ColliderElementDamageInfoAT { dmg_flags: HURTS_LINK, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: enemy::sixteenths(touch) };
        }
        foe
    }

    fn stands(&self) -> bool {
        self.fall == Fall::Stands
    }

    pub fn guards(&self) -> bool {
        self.guards
    }

    /// Whether weapons find it.
    pub(super) fn open(&self) -> bool {
        self.stands() && !self.low && self.hurt == 0
    }

    pub(super) fn touches(&self) -> bool {
        self.stands() && !self.low
    }
}

impl Scripted {
    /// Before its script: what came of its blow, and time going by.
    pub(super) fn foe_before(&mut self) {
        let Some(foe) = &mut self.foe else { return };
        foe.hurt = (foe.hurt - 1).max(0);
        let flags = std::mem::replace(&mut foe.blow.base.at_flags, AT_ON | AT_TYPE_ENEMY);
        if foe.out > 0 {
            foe.out -= 1;
            if flags & (AT_HIT | AT_BOUNCED) != 0 {
                foe.landed = Some(if flags & AT_BOUNCED != 0 { "blocked" } else { "hit" });
                foe.out = 0;
            } else if foe.out == 0 {
                foe.landed = Some("missed");
            }
        }
    }

    /// Struck by `by`: what that cost it, or none if it doesn't count.
    pub(super) fn foe_struck(&mut self, play: &mut PlayState, by: &str) -> Option<u8> {
        let foe = self.foe.as_mut().filter(|f| f.stands())?;
        if foe.guards {
            return Some(0);
        }
        let had = self.actor.col_chk_info.health;
        let left = self.actor.apply_damage();
        if had == left && by != "nut" {
            return Some(0);
        }
        foe.hurt = HURT;
        let color = if had == left { COLORFILTER_COLORFLAG_BLUE } else { COLORFILTER_COLORFLAG_RED };
        self.actor.set_color_filter(color, 255, COLORFILTER_BUFFLAG_OPA, HURT as u16 - 2);
        if had != left && !foe.steady {
            (foe.pushed, foe.away) = (PUSHED, self.actor.yaw_towards_player.wrapping_add(i16::MIN));
        }
        if left == 0 {
            if let Some(b) = &self.body {
                let elem = b.info;
                self.actor.set_drop_flag(&elem, false);
            }
            enemy_start_finishing_blow(play, &self.actor);
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            foe.out = 0;
            let own = self.script.as_ref().is_some_and(|s| s.has("on_beaten"));
            let mut stands = Some(STANDS);
            if own {
                stands = None;
            } else if let Ok(die) = self.animation(play, "die")
                && let Model::Jointed { skel, .. } = &mut self.model
            {
                self.played = false;
                skel.play_once(die);
                stands = None;
            }
            if let Some(s) = &mut self.script {
                s.leave_off();
                let _ = s.start("on_beaten");
            }
            if let Some(foe) = &mut self.foe {
                foe.fall = Fall::Falls(stands);
            }
        }
        Some(had - left)
    }

    /// After its script: falling and burning away. False once it's gone.
    pub(super) fn foe_after(&mut self, play: &mut PlayState) -> bool {
        let running = self.script.as_ref().map(|s| (s.has("on_beaten"), s.running("on_beaten")));
        let Some(foe) = &mut self.foe else { return true };
        foe.fall = match foe.fall {
            Fall::Stands => return true,
            Fall::Falls(Some(n)) => if n > 0 { Fall::Falls(Some(n - 1)) } else { Fall::Burns(BURNS) },
            Fall::Falls(None) => {
                let done = match running {
                    Some((true, running)) => !running,
                    // Its script went wrong meanwhile.
                    None => true,
                    _ => self.played,
                };
                if done { Fall::Burns(BURNS) } else { return true }
            }
            Fall::Burns(0) => {
                enemy::beaten(play, &self.actor, &self.thing, COLLECTIBLE_DROP_TABLE_0);
                self.actor.kill();
                return false;
            }
            Fall::Burns(n) => {
                let (radius, height) = (self.actor.col_chk_info.cyl_radius as f32, self.actor.col_chk_info.cyl_height as f32);
                let at = self.actor.world_pos;
                let size = (height * 2.0).clamp(60.0, 400.0) as i16;
                play.with_ss(|ss| {
                    let mut some = || ss.rand.zero_one() * 2.0 - 1.0;
                    let from = at + Vec3::new(some() * radius, (some() * 0.5 + 0.5) * height, some() * radius);
                    let up = Vec3::new(0.0, 0.4, 0.0);
                    ss.dead_db_spawn(from, up, up, size, 0, [255, 255, 255, 255], [0, 0, 255], 1, 9, (n == BURNS) as i16);
                });
                if n <= 8 {
                    self.actor.scale *= 0.72;
                    self.actor.shape_shadow_scale *= 0.72;
                }
                Fall::Burns(n - 1)
            }
        };
        true
    }

    /// Going back from a blow, before walls stop it.
    pub(super) fn foe_pushed(&mut self) {
        if let Some(foe) = &mut self.foe
            && foe.pushed > 0.0
        {
            self.actor.world_pos += Vec3::new(eng_math::sin_s(foe.away), 0.0, eng_math::cos_s(foe.away)) * foe.pushed;
            foe.pushed -= SLOWS;
        }
    }

    /// Its blow and its touch, for this update.
    pub(super) fn foe_reaches(&mut self, play: &mut PlayState) {
        let Some(foe) = &mut self.foe else { return };
        if foe.out > 0 {
            let yaw = self.actor.shape_rot.y;
            let at = self.actor.world_pos + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * foe.ahead;
            foe.blow.set_position([at.x as i16, at.y as i16, at.z as i16]);
            play.collision_check_set_at(&self.actor, 1, &mut foe.blow);
        }
        if let Some(b) = self.body.as_mut().filter(|b| foe.touches() && b.base.at_flags & AT_ON != 0) {
            b.base.at_flags &= !(AT_HIT | AT_BOUNCED);
            play.collision_check_set_at(&self.actor, 0, b);
        }
    }

    /// What only an enemy's script can ask.
    pub(super) fn foe_answer(&mut self, asked: &str, a: &[Value]) -> Result<Value, String> {
        let health = self.actor.col_chk_info.health;
        let foe = self.foe.as_mut().ok_or_else(|| format!("only a scripted/enemy has me:{asked}"))?;
        let yes = |v: Option<&Value>| match v {
            None | Some(Value::YesNo(true)) => Ok(true),
            Some(Value::YesNo(false)) => Ok(false),
            _ => Err("wants true or false".to_string()),
        };
        match asked {
            "strike" => {
                let reach = number(a.first(), "how far it reaches, such as 60")?.clamp(1.0, 2000.0) as f32;
                let wide = if let None | Some(Value::Nothing) = a.get(1) { 40.0 } else { number(a.get(1), "how wide it is")?.clamp(2.0, 2000.0) as f32 };
                let long = if let None | Some(Value::Nothing) = a.get(2) { 0.2 } else { number(a.get(2), "for how many seconds")? };
                let hearts = if let None | Some(Value::Nothing) = a.get(3) { foe.hurts } else { enemy::sixteenths(number(a.get(3), "how many hearts it costs")?.clamp(0.0, 15.0) as f32) };
                let effect = match a.get(4) {
                    None | Some(Value::Nothing) => HIT_SPECIAL_EFFECT_NONE,
                    v => {
                        let name = text(v, "what it does besides, such as \"knock\"")?;
                        EFFECTS.iter().find(|e| e.0 == name).ok_or_else(|| unknown("blow", name, EFFECTS.each_ref().map(|e| &e.0).into_iter()))?.1
                    }
                };
                let info = &mut foe.blow.info.at_dmg_info;
                (info.damage, info.hit_special_effect) = (hearts, effect);
                foe.blow.dim.radius = (wide / 2.0) as i16;
                foe.blow.dim.height = (self.actor.col_chk_info.cyl_height as i16).max(40);
                foe.ahead = reach - wide / 2.0;
                foe.landed = None;
                if foe.stands() {
                    foe.out = (long * 20.0).round().clamp(1.0, 600.0) as i32;
                } else {
                    foe.landed = Some("missed");
                }
                Ok(Value::Nothing)
            }
            "landed" => Ok(foe.landed.map_or(Value::Nothing, |l| Value::Text(l.into()))),
            "guard" => {
                foe.guards = yes(a.first())?;
                if let Some(b) = &mut self.body {
                    b.base.col_type = if foe.guards { COL_MATERIAL_HARD } else { COL_MATERIAL_HIT0 };
                    b.base.ac_flags = b.base.ac_flags & !AC_HARD | if foe.guards { AC_HARD } else { 0 };
                }
                Ok(Value::Nothing)
            }
            "lie_low" => {
                foe.low = yes(a.first())?;
                let noticed = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
                if foe.low {
                    self.actor.flags &= !noticed;
                } else if foe.stands() {
                    self.actor.flags |= noticed;
                }
                Ok(Value::Nothing)
            }
            "health" => Ok(Value::Number(health as f64)),
            _ => {
                let more = number(a.first(), "how much")?.clamp(0.0, 250.0) as u8;
                if foe.stands() {
                    self.actor.col_chk_info.health = health.saturating_add(more).min(250);
                }
                Ok(Value::Nothing)
            }
        }
    }
}
