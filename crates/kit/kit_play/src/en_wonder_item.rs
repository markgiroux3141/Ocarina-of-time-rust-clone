//! Spots nobody sees where something's found: `En_Wonder_Item` (`ovl_En_Wonder_Item/z_en_wonder_item.c`),
//! one Link walks to, one he strikes, and a trail he follows. Each is the fact `found`, and
//! what it gives is up to `drops`; without that it's only the fact.
//!
//! What's walked to is Link's at once; what's struck out pops up and falls.

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use glam::Vec3;
use kit_project::{Fact, Kind, Prefab, REMEMBERED, Setting};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, Actor};
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorImpl};
use kit_world::collision_check::*;
use kit_world::play::PlayState;
use kit_world::things::{Loot, Thing, ThingKind};

use crate::en_item00::{ITEM00_FLEXIBLE, item_drop_collectible};
use crate::loot;

pub const ACTOR_EN_WONDER_ITEM: i16 = 0x0112;
const WALKED_TO: usize = 0;
const STRUCK: usize = 1;
const TRAIL: usize = 2;

const DROPS: Setting = Setting::new("drops", Kind::Loot, "what's found there (left out: nothing, it only counts as found)");
const HOW_MANY: Setting = Setting::new("how_many", Kind::Number(1.0, 20.0, Some(1.0)), "how many of it");
const FOUND: Fact = Fact::new("found", "Link has found it");

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: &[FOUND], acts: &[] },
        id: ACTOR_EN_WONDER_ITEM,
        category: ACTORCAT_PROP,
        flags: 0,
        object: "gameplay_keep",
        needs: &[],
        look,
        init: EnWonderItem::init,
    }
}

pub static KINDS: [ThingKind; 3] = [
    kind(
        "spots/walked_to",
        "a spot that can't be seen, found as Link comes to it",
        &[
            DROPS,
            HOW_MANY,
            Setting::new("rolling", Kind::YesNo(false), "only when he rolls through it"),
            Setting::new("within", Kind::Number(10.0, 5000.0, Some(50.0)), "how close he has to come"),
            Setting::new("height", Kind::Number(5.0, 5000.0, Some(30.0)), "how far above or below it still counts"),
            REMEMBERED,
        ],
        WALKED_TO,
    ),
    kind(
        "spots/struck",
        "a spot that can't be seen, found as it's struck",
        &[
            DROPS,
            HOW_MANY,
            Setting::new("by", Kind::Choice(&["sword", "arrow", "hammer", "explosion", "slingshot", "boomerang", "hookshot"]), "what it takes (the sword: a stick too)"),
            Setting::new("across", Kind::Number(5.0, 1000.0, Some(40.0)), "how wide it is"),
            Setting::new("height", Kind::Number(5.0, 1000.0, Some(30.0)), "how high it is"),
            REMEMBERED,
        ],
        STRUCK,
    ),
    kind(
        "spots/trail",
        "points that can't be seen, found once Link has been to all of them",
        &[
            DROPS,
            HOW_MANY,
            Setting::new("points", Kind::Path, "the path whose points they are").needed(),
            Setting::new("in_order", Kind::YesNo(false), "only one after the other: a wrong one, and it's over until he comes again"),
            Setting::new("time", Kind::Number(1.0, 600.0, Some(4.0)), "the seconds he has from each to the next"),
            REMEMBERED,
        ],
        TRAIL,
    ),
];

/// `DMG_ARROW`.
const DMG_ARROW: u32 = DMG_ARROW_NORMAL | (1 << 11) | (1 << 12) | (1 << 13) | (1 << 14) | (1 << 15) | (1 << 16);

/// `EnWonderItem_Init`'s `damageFlags`: what hits an interact switch, by `rot.z`.
const DAMAGE_FLAGS: [u32; 7] = [DMG_SLASH | DMG_DEKU_STICK, DMG_ARROW, DMG_HAMMER_SWING, DMG_EXPLOSIVE, DMG_SLINGSHOT, DMG_BOOMERANG, DMG_HOOKSHOT];

/// `sCylinderInit` (the radius and height are set by the mode).
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 20, height: 30, y_shift: 0, pos: [0; 3] },
};

/// How near Link comes to a trail's point.
const POINT_REACH: f32 = 50.0;

pub struct EnWonderItem {
    pub actor: Actor,
    thing: Arc<Thing>,
    /// The trail's points, and which of them he's been to.
    points: Vec<(Vec3, bool)>,
    pub timer: i32,
    pub collider: ColliderCylinder,
}

impl EnWonderItem {
    /// `EnWonderItem_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.target_mode = 1;
        let mut collider = ColliderCylinder::default();
        let mut points = vec![];
        if play.thing_fact(&thing, FOUND.name) {
            actor.kill();
        } else if thing.kind.look == STRUCK {
            collider = ColliderCylinder::new(&CYLINDER_INIT);
            collider.info.ac_dmg_info.dmg_flags = DAMAGE_FLAGS[thing.settings.choice("by")];
            collider.dim.radius = (thing.settings.number("across").unwrap_or(40.0) * 0.5) as i16;
            collider.dim.height = thing.settings.number("height").unwrap_or(30.0) as i16;
        } else if thing.kind.look == TRAIL {
            let path = thing.paths.get("points").and_then(|&p| play.setup_path_list().get(p));
            points = path.map(|p| (0..p.count()).map(|i| (p.point(i), false)).collect()).unwrap_or_default();
        }
        Box::new(EnWonderItem { actor, thing, points, timer: 0, collider })
    }

    /// `EnWonderItem_DropCollectible`: its drops at its position, with the item sound (`auto_collect`:
    /// Link's at once, but for the fairy); then it's found, and goes.
    fn drop_collectible(&mut self, play: &mut PlayState, auto_collect: bool) {
        let loot = self.thing.loot(DROPS.name);
        if !matches!(loot, Loot::ByChance | Loot::Nothing) {
            play.audio.play_sfx_centered(kit_world::audio::sfx::NA_SE_SY_GET_ITEM);
        }
        let pos = self.actor.world_pos;
        // `0x8000`.
        let at_once = if auto_collect { i16::MIN } else { 0 };
        for _ in 0..self.thing.settings.number(HOW_MANY.name).unwrap_or(1.0) as usize {
            match loot {
                Loot::This(ITEM00_FLEXIBLE) => drop(item_drop_collectible(play, pos, ITEM00_FLEXIBLE)),
                Loot::This(item) => drop(item_drop_collectible(play, pos, item | at_once)),
                Loot::Mix(n) => loot::from_mix(play, None, pos, n, at_once),
                Loot::ByChance | Loot::Nothing => {}
            }
        }
        play.set_thing_fact(&self.thing, FOUND.name, true);
        self.actor.kill();
    }

    /// Player's position, if there's a Player.
    fn player_pos(play: &PlayState) -> Option<Vec3> {
        play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos)
    }

    /// `EnWonderItem_MultitagFree` and `EnWonderItem_MultitagOrdered`: a point Link comes to is
    /// one he's been to (in order, only the next; a wrong one ends it), and he has as long as it takes
    /// again. Having been to all, he's found it. Out of time, it's over.
    fn multitag(&mut self, play: &mut PlayState) {
        let Some(link) = Self::player_pos(play) else { return };
        let near = |p: &Vec3| {
            let d = link - *p;
            (d.x * d.x + d.y * d.y + d.z * d.z).sqrt() < POINT_REACH
        };
        if let Some(i) = self.points.iter().position(|(p, been)| !been && near(p)) {
            if self.thing.settings.yes("in_order") && self.points[..i].iter().any(|p| !p.1) {
                self.actor.kill();
                return;
            }
            self.points[i].1 = true;
            self.timer = (self.thing.settings.number("time").unwrap_or(4.0) * 20.0) as i32 + 1;
        } else if self.timer == 1 {
            self.actor.kill();
        } else if self.points.iter().all(|p| p.1) {
            self.drop_collectible(play, true);
        }
    }

    /// Link's there: across, and above or below.
    fn near(&self, play: &PlayState) -> bool {
        let n = |s, left_out| self.thing.settings.number(s).unwrap_or(left_out);
        Self::player_pos(play).is_some_and(|p| self.actor.xz_dist_to_player < n("within", 50.0) && (self.actor.world_pos.y - p.y).abs() < n("height", 30.0))
    }
}

impl ActorImpl for EnWonderItem {
    fn name(&self) -> &'static str {
        "En_Wonder_Item"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnWonderItem_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        match self.thing.kind.look {
            // EnWonderItem_ProximityDrop, _ProximitySwitch, _RollDrop: a roll is Link's
            // invincibility below 0.
            WALKED_TO => {
                let rolls = || play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|pi| pi.invincibility_timer() < 0);
                if (!self.thing.settings.yes("rolling") || rolls()) && self.near(play) {
                    self.drop_collectible(play, true);
                }
            }
            // EnWonderItem_InteractSwitch.
            STRUCK => {
                if self.collider.base.ac_flags & AC_HIT != 0 {
                    self.collider.base.ac_flags &= !AC_HIT;
                    self.drop_collectible(play, false);
                }
                self.collider.update(&self.actor);
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
            _ => self.multitag(play),
        }
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn unseen(&self) -> bool {
        true
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
