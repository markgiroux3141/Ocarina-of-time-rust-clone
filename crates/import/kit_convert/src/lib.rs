//! The original's places as a project's, from the asset pack (docs/engine/ARCHITECTURE.md, section 5):
//! where Link can start, the paths, and the actors the kit has things for, each with when it's there
//! and the conversation it holds.
//!
//! What comes out names the original's shapes and texts and has none of their data; where things
//! stand does come from the ROM, so a converted place belongs in a folder of the user's.

mod flags;
mod people;

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use kit_project::conversation::{Choice, Line};
use serde_json::Value as Json;
use kit_project::{Conversation, FactInfo, Facing, Place, Spawn, Thing};
use kit_world::face_reaction::MASK_REACTION_SET_DAMPE;
use kit_world::item_names::{drop_name, given_name, mix_name};
use kit_world::pack::GamePack;
use kit_world::places::place_name;
use kit_world::scene::{ActorEntry, EntranceInfo, LayerData, SceneTable, TransitionActorEntry};

use crate::flags::{FOR_GOOD, Wire, Wired, Without};

/// The four times a place is made for: a child by day and by night, an adult by day and by night.
const LAYERS: usize = 4;

/// A place of the original's, as far as the kit has what's in it.
#[derive(Debug, Clone, Default)]
pub struct Converted {
    pub place: Place,
    pub conversations: BTreeMap<String, Conversation>,
    /// The story's facts its people change and ask for.
    pub facts: BTreeMap<String, FactInfo>,
    /// The actors there's nothing for yet, by name, and how many of each.
    pub left_out: BTreeMap<String, usize>,
    /// What's in it but not as it was: the thing, and how it differs.
    pub loose: Vec<String>,
}

/// The original's place `name`: its scene file (`spot02`) or its name (`graveyard`).
pub fn place(pack: &GamePack, name: &str) -> Result<Converted> {
    let table = pack.scene_table()?;
    let entry = kit_world::places::like(&table, name).with_context(|| format!("the original has no place \"{name}\""))?;
    let scene = pack.scene(&entry.file)?;
    let names = pack.actor_table()?;
    let layers: Vec<&LayerData> = (0..LAYERS).map(|l| scene.layer(l).1).collect();

    let mut out = Converted::default();
    out.place.original = Some(place_name(entry));
    out.place.model = kit_project::MODEL.into();
    for (i, s) in layers[0].entrances.iter().enumerate() {
        let Some(p) = layers[0].spawns.get(s.spawn as usize) else { continue };
        // PLAYER_START_MODE_MOVE_FORWARD, and its slow one.
        let walks_in = matches!(p.params >> 8 & 0xF, 0xE | 0xF);
        out.place.spawns.insert(spawn_name(i), Spawn { at: at(p), facing: Facing::from_game_angle(p.rot[1]), walks_in, room: s.room });
    }
    ensure!(!out.place.spawns.is_empty(), "\"{name}\" has nowhere for Link to start");

    // Each layer's path has a name of its own only if it isn't the first's.
    let mut paths = vec![BTreeMap::new(); LAYERS];
    for (l, layer) in layers.iter().enumerate() {
        for (i, p) in layer.paths.iter().enumerate() {
            let points: Vec<[f32; 3]> = p.points.iter().map(|p| p.map(f32::from)).collect();
            let known = out.place.paths.iter().find(|(_, q)| **q == points).map(|(n, _)| n.clone());
            let name = known.unwrap_or_else(|| {
                let name = format!("path_{i}");
                if out.place.paths.contains_key(&name) { format!("path_{i}_{}", LAYER[l]) } else { name }
            });
            out.place.paths.insert(name.clone(), points);
            paths[l].insert(i, name);
        }
    }

    out.place.exits = exits(pack, &table, layers[0])?;

    // An actor that stands the same in several layers is one thing.
    let mut placed: Vec<((ActorEntry, u8), BTreeSet<usize>)> = Vec::new();
    for (l, layer) in layers.iter().enumerate() {
        let mut here = Vec::new();
        for (n, r) in layer.rooms.iter().enumerate() {
            let r = pack.room(r)?;
            // A few are placed in rooms that don't load what they're drawn from: they never come.
            let comes = |a: &ActorEntry| {
                let object = names.get(a.id).and_then(|i| i.init.as_ref()).map_or(OBJECT_GAMEPLAY_KEEP, |i| i.object_id);
                object == OBJECT_GAMEPLAY_KEEP || layer.keep_object_id == Some(object) || r.objects.contains(&object)
            };
            here.extend(r.actors.iter().filter(|a| comes(a)).map(|a| (*a, n as u8)));
        }
        merge(&mut placed, here, l);
    }
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    let mut name_it = |t: &mut Thing| {
        let n = count.entry(t.id.clone()).or_default();
        *n += 1;
        if *n > 1 {
            t.id = format!("{}_{n}", t.id);
        }
    };
    let several = layers[0].rooms.len() > 1;
    let file = entry.file.strip_suffix("_scene").unwrap_or(&entry.file);
    let mut wires: Vec<Wired> = Vec::new();
    for ((a, room), layers) in &placed {
        let actor = names.name(a.id);
        // A trail's points: they're its path.
        if actor == "En_Wonder_Item" && matches!(a.params as u16 >> 11, 1 | 6) {
            continue;
        }
        let trail: Vec<[f32; 3]> = match a.params as u16 >> 11 {
            mode @ (0 | 5) if actor == "En_Wonder_Item" => (0..a.rot[2] % 10).filter_map(|i| points(&placed, (mode + 1, i), a.id, (*room, layers))).collect(),
            _ => vec![],
        };
        let path = (!trail.is_empty()).then(|| {
            let n = (1..).find(|n| !out.place.paths.contains_key(&format!("trail_{n}"))).unwrap_or(0);
            out.place.paths.insert(format!("trail_{n}"), trail);
            format!("trail_{n}")
        });
        let here = Here { file, paths: &paths[*layers.first().unwrap_or(&0)], points: &out.place.paths, trail: path, room: *room };
        // Who's there, and how they stand, is the story's to say.
        if actor == "En_Ko" && here.file != "spot10" {
            for mut t in people::kokiri(a, &here, layers, &mut out.conversations) {
                name_it(&mut t);
                if several {
                    t.rooms = vec![*room];
                }
                out.place.things.push(t);
            }
            continue;
        }
        if actor == "Boss_Goma" {
            out.place.spawns.insert(MET.into(), Spawn { at: [150.0, -640.0, 300.0], facing: Facing::from_game_angle(-0x705C), walks_in: false, room: *room });
            for mut t in gohma(leads_to(pack, &table, "ENTR_KOKIRI_FOREST_11")) {
                name_it(&mut t);
                if several {
                    t.rooms = vec![*room];
                }
                out.place.things.push(t);
            }
            continue;
        }
        let people = match actor.as_str() {
            "En_Md" => people::mido(file, here.paths.get(&((a.params as u16 >> 8) as usize)), &mut out.facts),
            "En_Sa" => people::saria(file, &mut out.facts).map(|p| vec![p]),
            "En_Ossan" => people::shopkeeper(a.params).map(|p| vec![p]),
            // Whoever sells brings the shelves.
            "En_Tana" if placed.iter().any(|((b, _), _)| names.name(b.id) == "En_Ossan" && people::shopkeeper(b.params).is_some()) => Some(vec![]),
            _ => None,
        };
        for p in people.iter().flatten() {
            let settings = [("talks", Json::from(p.talks.0))].into_iter().chain(p.settings.iter().cloned()).map(|(k, v)| (k.to_string(), v)).collect();
            let mut t = Thing { id: p.id.into(), prefab: p.prefab.into(), at: at(a), facing: Facing::from_game_angle(a.rot[1]), when: None, rooms: if several { vec![*room] } else { vec![] }, settings };
            let ahead = f32::from(a.rot[1]) * (std::f32::consts::PI / 32768.0);
            t.at = [t.at[0] + ahead.sin() * p.ahead, t.at[1], t.at[2] + ahead.cos() * p.ahead];
            name_it(&mut t);
            let both: Vec<String> = when(layers, file).into_iter().chain(p.when.map(str::to_string)).collect();
            t.when = (!both.is_empty()).then(|| both.join(" and ").parse()).transpose().map_err(anyhow::Error::msg)?;
            out.conversations.insert(p.talks.0.into(), p.talks.1.clone());
            out.loose.extend(p.loose.map(|w| format!("{} {w}", t.id)));
            out.place.things.push(t);
        }
        if people.is_some() {
            continue;
        }
        let Some(Made { mut t, loose, wires: w, hides }) = thing(a, &actor, &here, &mut out.conversations) else {
            *out.left_out.entry(actor).or_default() += 1;
            continue;
        };
        if actor == "En_Cow" && file == WON_COWS_HOUSE {
            out.facts.insert(COW_WON.into(), FactInfo::default());
        }
        name_it(&mut t);
        out.loose.extend(loose.map(|w| format!("{} {w}", t.id)));
        if several {
            t.rooms = vec![*room];
        }
        // A rule of its own is on top of its layers'. Dampé's says it all.
        t.when = match (t.when.take(), when(layers, here.file)) {
            (Some(own), Some(l)) if actor != "En_Tk" => Some(format!("({l}) and {own}").parse()),
            (Some(own), _) => Some(Ok(own)),
            (None, l) => l.map(|l| l.parse()),
        }
        .transpose()
        .map_err(anyhow::Error::msg)?;
        wires.extend(w.into_iter().map(|(flag, wire)| Wired { thing: out.place.things.len(), flag, layers: layers.clone(), wire }));
        let hidden = match hides {
            Some(mut h) => {
                name_it(&mut h);
                h.rooms = t.rooms.clone();
                let and = |more: String| t.when.as_ref().map_or(more.clone(), |w| format!("({w}) and {more}")).parse().map_err(anyhow::Error::msg);
                h.when = Some(and(format!("{}.fed", t.id))?);
                t.when = Some(and(format!("not {}.taken", h.id))?);
                Some(h)
            }
            None => None,
        };
        out.place.things.push(t);
        out.place.things.extend(hidden);
    }
    // What waits for a room to be cleared that has nothing in it to beat.
    for i in 0..out.place.things.len() {
        let t = &out.place.things[i];
        let empty = |w: &str| w.strip_suffix(".cleared").and_then(kit_project::room_of).is_some_and(|r| !out.place.has_enemies(r));
        if t.settings.get("appears_when").and_then(|w| w.as_str()).is_some_and(empty) {
            out.loose.push(format!("{} is there from the start: the enemies of its room aren't in the kit yet", t.id));
            out.place.things[i].settings.remove("appears_when");
        }
    }

    // What joins the rooms.
    let mut joins: Vec<(TransitionActorEntry, BTreeSet<usize>)> = Vec::new();
    for (l, layer) in layers.iter().enumerate() {
        merge(&mut joins, layer.transition_actors.clone(), l);
    }
    for (a, layers) in &joins {
        let actor = names.name(a.id);
        let Some(Made { mut t, loose, wires: w, .. }) = link(a, &actor, &out.place, entry.file.as_str(), entry_keep(&scene.layers[0])) else {
            *out.left_out.entry(actor).or_default() += 1;
            continue;
        };
        name_it(&mut t);
        out.loose.extend(loose.map(|w| format!("{} {w}", t.id)));
        if several {
            t.rooms = a.sides.iter().map(|s| s.0.max(0) as u8).collect();
        }
        t.when = when(layers, file).map(|w| w.parse()).transpose().map_err(anyhow::Error::msg)?;
        wires.extend(w.into_iter().map(|(flag, wire)| Wired { thing: out.place.things.len(), flag, layers: layers.clone(), wire }));
        out.place.things.push(t);
    }

    let fights = (0..layers[0].rooms.len() as u8).filter(|&r| out.place.has_enemies(r)).collect();
    let (loose, left_out) = flags::join(&mut out.place.things, &wires, &fights);
    out.loose.extend(loose);
    for i in left_out.into_iter().rev() {
        out.place.things.remove(i);
    }
    Ok(out)
}

/// Adds what's `here` in the layer `l` to what the others have: the same in both is one.
fn merge<T: PartialEq>(all: &mut Vec<(T, BTreeSet<usize>)>, here: Vec<T>, l: usize) {
    let mut taken = BTreeSet::new();
    for a in here {
        match all.iter().enumerate().position(|(i, (b, _))| *b == a && !taken.contains(&i)) {
            Some(i) => {
                all[i].1.insert(l);
                taken.insert(i);
            }
            None => {
                taken.insert(all.len());
                all.push((a, [l].into()));
            }
        }
    }
}

/// What the `i`th place Link can start at is called.
fn spawn_name(i: usize) -> String {
    if i == 0 { kit_project::DEFAULT_SPAWN.into() } else { format!("entrance_{i}") }
}

/// Where each number in the ground leads. The ones no ground has are left empty.
fn exits(pack: &GamePack, table: &SceneTable, layer: &LayerData) -> Result<Vec<String>> {
    let col = pack.collision(&layer.collision)?;
    let used: BTreeSet<usize> = col.polys.iter().filter_map(|p| col.surface_types.get(p.ty as usize)).map(|s| (s.data[0] >> 8 & 0x1F) as usize).filter(|&n| n != 0).collect();
    let to = |n: usize| way(pack, table, table.entrances.get(*layer.exits.get(n - 1)? as usize)?);
    Ok((1..=used.last().copied().unwrap_or(0)).map(|n| if used.contains(&n) { to(n).unwrap_or_default() } else { String::new() }).collect())
}

/// Where the entrance `e` is.
fn way(pack: &GamePack, table: &SceneTable, e: &EntranceInfo) -> Option<String> {
    let s = table.scenes.iter().find(|s| s.id == e.scene)?;
    // (One leads to a spawn its place hasn't got.)
    let there = pack.scene(&s.file).is_ok_and(|s| (e.spawn as usize) < s.layers[0].entrances.len());
    Some(if e.spawn == 0 || !there { place_name(s) } else { format!("{}.{}", place_name(s), spawn_name(e.spawn as usize)) })
}

/// Where the entrance `name` (`ENTR_...`) is.
fn leads_to(pack: &GamePack, table: &SceneTable, name: &str) -> Option<String> {
    way(pack, table, table.entrances.iter().find(|e| e.name == name)?)
}

/// Where Queen Gohma meets Link.
const MET: &str = "met_by_gohma";

/// Queen Gohma, who has her room's numbers in her, and the slab she shuts it with. Beaten, she sends
/// Link to `leads_to` with the Kokiri's Emerald.
fn gohma(leads_to: Option<String>) -> [Thing; 2] {
    let settings = |all: Vec<(&str, Json)>| all.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let mut she = vec![("meets_at", MET.into()), ("gives", "kokiris_emerald".into()), ("light", 4.into()), ("light_as_it_shuts", 3.into())];
    she.extend(leads_to.map(|l| ("leads_to", l.into())));
    let thing = |id: &str, prefab: &str, at: [f32; 3], turned: i16, s| Thing { id: id.into(), prefab: prefab.into(), at, facing: Facing::from_game_angle(turned), when: None, rooms: vec![], settings: settings(s) };
    [thing("gohma", "bosses/gohma", [-150.0, -640.0, -350.0], 0, she), thing("slab", "gates/slab", [164.72, -620.0, 397.68002], -0x705C, vec![("opens_when", "not gohma.awake".into()), ("camera", false.into()), ("quiet_when", "gohma.met".into())])]
}

/// `gameplay_field_keep`, the outside's own things.
const OBJECT_GAMEPLAY_KEEP: i16 = 1;
const OBJECT_GAMEPLAY_FIELD_KEEP: i16 = 2;

fn entry_keep(layer: &LayerData) -> bool {
    layer.keep_object_id == Some(OBJECT_GAMEPLAY_FIELD_KEEP)
}

/// Where the cow is that's won in a race (`EVENTCHKINF_HORSE_RACE_COW_UNLOCK`), and the fact that it has been.
const WON_COWS_HOUSE: &str = "link_home";
const COW_WON: &str = "cow_won";

/// A thing made of an actor, how it differs, and what it has to do with the place's switches.
struct Made {
    t: Thing,
    loose: Option<&'static str>,
    wires: Vec<(u16, Wire)>,
    /// What comes out of it once it's fed, and is gone for good once Link has it.
    hides: Option<Thing>,
}

/// What the kit has for the door or passage `name` placed as `a` in the scene `file` (`outside`: with
/// the outside's own things), and what's not as it was.
fn link(a: &TransitionActorEntry, name: &str, place: &Place, file: &str, outside: bool) -> Option<Made> {
    let new = |id: &str, prefab: &str| Thing { id: id.into(), prefab: prefab.into(), at: a.pos.map(f32::from), facing: Facing::from_game_angle(a.rot_y), when: None, rooms: vec![], settings: BTreeMap::new() };
    let p = a.params as u16;
    let file = file.strip_suffix("_scene").unwrap_or(file);
    let mut loose = None;
    let mut wires = Vec::new();
    let flag = p & 0x3F;
    let t = match name {
        "En_Holl" => {
            let (prefab, width) = match p >> 6 & 7 {
                0 => ("dark", None),
                1 => ("pit", None),
                2 => ("shaft", None),
                3 => ("blackout", None),
                4 => ("open", None),
                5 => ("shaft_dark", None),
                _ => ("open", Some(200)),
            };
            let mut t = new("passage", &format!("passages/{prefab}"));
            t.settings.extend(width.map(|w| ("width".into(), w.into())));
            if prefab == "dark" && file == "jyasinzou" {
                t.settings.insert("close".into(), true.into());
            }
            if prefab == "blackout" {
                wires.push((flag, Wire::Asks("works_when", Without::Loose("always works: what turns it on isn't in the kit yet"))));
            }
            t
        }
        "Door_Shutter" => {
            let ty = p >> 6 & 0xF;
            // Phantom Ganon's bars and Gohma's slab are theirs.
            if [4, 6, 8].contains(&ty) {
                return None;
            }
            let (look, sign) = if ty == 5 { ("boss", BOSS_SIGNS.iter().find(|s| s.0.contains(&file)).map(|s| s.1)) } else { (SLIDING.iter().find(|s| s.0.contains(&file)).map_or("plain", |s| s.1), None) };
            let mut t = new("sliding_door", &format!("sliding_doors/{look}"));
            t.settings.extend(sign.map(|s| ("sign".into(), s.into())));
            let mut cleared = |setting: &str, side: usize| {
                let room = a.sides[side].0.max(0) as u8;
                if place.things.iter().any(|t| t.rooms == [room] && t.prefab.starts_with("enemies/")) {
                    t.settings.insert(setting.into(), format!("{}.cleared", kit_project::room_name(room)).into());
                } else {
                    loose = Some("isn't barred: the enemies of its room aren't in the kit yet");
                }
            };
            match ty {
                1 => cleared("opens_when", 1),
                7 => cleared("opens_behind_when", 0),
                _ => {}
            }
            match ty {
                2 | 7 => wires.push((flag, Wire::Asks("opens_when", Without::Loose("isn't barred: what opens it isn't in the kit yet")))),
                3 => drop(t.settings.insert("one_way".into(), true.into())),
                11 => drop(t.settings.insert("needs_key".into(), true.into())),
                _ => {}
            }
            if ty == 5 || ty == 11 {
                wires.push((flag, Wire::Turns("unlocked")));
            }
            t
        }
        "En_Door" => {
            let ty = p >> 7 & 7;
            // One that stands ajar.
            if ty == 4 {
                return None;
            }
            let look = HANDLES.iter().find(|h| h.0.contains(&file)).map_or(if outside { "field" } else { "plain" }, |h| h.1);
            let mut t = new("door", &format!("doors/{look}"));
            if p & 1 << 6 != 0 {
                t.settings.insert("double".into(), true.into());
            }
            if ty == 1 {
                t.settings.insert("needs_key".into(), true.into());
                wires.push((flag, Wire::Turns("unlocked")));
            }
            if ty == 5 || ty == 6 {
                t.settings.insert("says".into(), original(0x200 + (p & 0x3F)).into());
            }
            if ty == 6 {
                t.settings.insert("opens_when".into(), "time from 18:00 to 21:00".into());
            }
            t
        }
        _ => return None,
    };
    Some(Made { t, loose, wires, hides: None })
}

/// The scenes whose sliding doors look like each of the kit's (`sSceneInfo`).
const SLIDING: [(&[&str], &str); 12] = [
    (&["ydan"], "deku_tree"),
    (&["ddan", "ddan_boss"], "cavern"),
    (&["bdan"], "belly"),
    (&["HIDAN"], "fire"),
    (&["MIZUsin"], "water"),
    (&["HAKAdan", "HAKAdanCH"], "shadow"),
    (&["jyasinzou", "jyasinboss"], "spirit"),
    (&["ice_doukutu"], "ice"),
    (&["ganon", "ganon_boss"], "tower"),
    (&["men"], "training"),
    (&["ganontika"], "castle"),
    (&["hakaana_ouke"], "tomb"),
];

/// The signs on the boss doors (`sBossDoorInfo`).
const BOSS_SIGNS: [(&[&str], &str); 6] = [
    (&["HIDAN", "FIRE_bs"], "fire"),
    (&["MIZUsin", "MIZUsin_bs"], "water"),
    (&["HAKAdan", "HAKAdan_bs"], "shadow"),
    (&["ganon", "ganon_boss"], "ganon"),
    (&["Bmori1", "moribossroom"], "forest"),
    (&["jyasinzou", "jyasinboss"], "spirit"),
];

/// The scenes whose doors with handles look their own (`sDoorInfo`).
const HANDLES: [(&[&str], &str); 3] = [(&["HIDAN"], "fire"), (&["MIZUsin"], "water"), (&["HAKAdan", "HAKAdanCH"], "shadow")];

fn at(a: &ActorEntry) -> [f32; 3] {
    a.pos.map(f32::from)
}

/// What each layer is called in a path's name.
const LAYER: [&str; LAYERS] = ["child_day", "child_night", "adult_day", "adult_night"];

/// When each layer of the scene `file` is there. `Play_Init` picks two scenes' by the story.
fn times(file: &str) -> [&'static str; LAYERS] {
    let [day, night, adult_day, adult_night] = ["child and day", "child and night", "adult and day", "adult and night"];
    match file {
        "spot04" => [day, night, "adult and not has forest_medallion", "adult and has forest_medallion"],
        "spot00" => ["child and not (has kokiris_emerald and has gorons_ruby and has zoras_sapphire)", "child and has kokiris_emerald and has gorons_ruby and has zoras_sapphire", adult_day, adult_night],
        _ => [day, night, adult_day, adult_night],
    }
}

/// When something that's in these layers only is there. `None`: always.
fn when(layers: &BTreeSet<usize>, file: &str) -> Option<String> {
    let of = times(file);
    let both = |l: [usize; 2]| *layers == l.into() && l.iter().all(|&l| of[l].ends_with(["day", "night"][l % 2]));
    Some(match () {
        _ if layers.len() == LAYERS => return None,
        _ if both([0, 2]) => "day".into(),
        _ if both([1, 3]) => "night".into(),
        _ => [("child", 0), ("adult", 2)]
            .iter()
            .flat_map(|&(age, l)| match [l, l + 1].map(|l| layers.contains(&l)) {
                [true, true] => vec![age],
                here => (0..2).filter(|&i| here[i]).map(|i| of[l + i]).collect(),
            })
            .collect::<Vec<_>>()
            .join(" or "),
    })
}

/// What's around an actor.
struct Here<'a> {
    /// Its scene, without `_scene`.
    file: &'a str,
    /// Its layer's paths, by number.
    paths: &'a BTreeMap<usize, String>,
    /// The place's paths by name.
    points: &'a BTreeMap<String, Vec<[f32; 3]>>,
    /// The points that belong to it, as a path.
    trail: Option<String>,
    room: u8,
}

/// Where the `En_Wonder_Item` (`id`) of `mode` numbered `n` is, among those of a room and its layers.
fn points(placed: &[((ActorEntry, u8), BTreeSet<usize>)], (mode, n): (u16, i16), id: i16, (room, layers): (u8, &BTreeSet<usize>)) -> Option<[f32; 3]> {
    placed.iter().find(|((a, r), l)| a.id == id && a.params as u16 >> 11 == mode && a.rot[2] & 0xFF == n && *r == room && !l.is_disjoint(layers)).map(|((a, _), _)| at(a))
}

/// A flag of a place's that lasts for good: the first 32 (0 is none, of what's picked up).
fn for_good(flag: u16) -> bool {
    flag < FOR_GOOD
}

/// What the kit has for the actor `name` placed as `a`, and what's not as it was.
fn thing(a: &ActorEntry, name: &str, here: &Here, conversations: &mut BTreeMap<String, Conversation>) -> Option<Made> {
    let paths = here.paths;
    let p = a.params as u16;
    let mut loose = None;
    let new = |id: &str, prefab: &str| Thing { id: id.into(), prefab: prefab.into(), at: at(a), facing: Facing::from_game_angle(a.rot[1]), when: None, rooms: vec![], settings: BTreeMap::new() };
    let with = |id: &str, prefab: &str, settings: Vec<(&str, Option<Json>)>| {
        let mut t = new(id, prefab);
        t.settings.extend(settings.into_iter().filter_map(|(k, v)| Some((k.to_string(), v?))));
        t
    };
    let yes = |b: bool| b.then(|| Json::from(true));
    let no = |b: bool| (!b).then(|| Json::from(false));
    // How many of its shots it fires at once: 0 and 0xFF are one.
    let several = |n: u16| (!matches!(n, 0 | 1 | 0xFF)).then(|| n.into());
    let degrees = |r: i16| (r != 0).then(|| number(f64::from(r) * 360.0 / 65536.0));
    let mut wires = Vec::new();
    let mut hides = None;
    // The drop table the original asks for: 13 and up are 0. A bush's and a small rock's own isn't said.
    let mix = || {
        let n = p >> 8 & 0xF;
        mix_name(if n >= 13 { 0 } else { n as i16 }).filter(|_| n != 2).map(Json::from)
    };
    let t = match name {
        "En_Tk" => {
            conversations.insert("dampe_tour".into(), dampe_tour());
            let mut t = new("dampe", "people/dampe");
            // EnTk_Init: only for a child, from 18:00 to 21:00.
            t.when = "child and time from 18:00 to 21:00".parse().ok();
            t.settings.insert("talks".into(), "dampe_tour".into());
            // ITEMGETINF_1C's.
            t.settings.insert("treasure".into(), "heart_piece".into());
            if let Some(p) = paths.get(&0).filter(|_| a.params >= 0) {
                t.settings.insert("walks".into(), p.as_str().into());
            }
            t
        }
        "En_It" => new("dig_spot", "ground/dig_spot"),
        "En_Cow" => {
            let mut t = new("cow", "animals/cow");
            if a.rot[0] != 0 || a.rot[2] != 0 {
                loose = Some("stands straight: the original's leans on the wall");
            }
            if here.file == WON_COWS_HOUSE {
                t.when = format!("adult and {COW_WON}").parse().ok();
                loose = Some("comes once the story's fact cow_won is set: the race it's won in isn't in the kit yet");
            }
            t
        }
        "En_Firefly" => {
            // An `EnFireflyType`; bit 15, seen only with the Lens of Truth.
            let ty = a.params & 0x7FFF;
            let (id, prefab) = match ty {
                0 | 1 => ("fire_keese", "enemies/fire_keese"),
                2 | 3 => ("keese", "enemies/keese"),
                4 => ("ice_keese", "enemies/ice_keese"),
                _ => return None,
            };
            let mut t = new(id, prefab);
            for (setting, _) in [("perches", ty == 1 || ty == 3), ("hidden", a.params < 0)].into_iter().filter(|s| s.1) {
                t.settings.insert(setting.into(), true.into());
            }
            t
        }
        "En_Dekubaba" => new("deku_baba", if p == 1 { "enemies/big_deku_baba" } else { "enemies/deku_baba" }),
        "En_Karebaba" => new("withered_deku_baba", "enemies/withered_deku_baba"),
        "En_Dekunuts" => with("mad_scrub", "enemies/mad_scrub", vec![("nuts", several(p >> 8))]),
        "En_Hintnuts" => {
            let (order, text) = (p & 0xFF, 0x1000 | p >> 8);
            // The one whose words are about the three to knock out in order goes with them.
            if text == 0x109B {
                wires.push((9, Wire::GoneCleared));
            }
            let puzzle = (1..=3).contains(&order);
            with("deku_scrub", "enemies/deku_scrub", vec![("says", (text != 0x1000).then(|| original(text).into())), ("order", puzzle.then(|| order.into())), ("remembered", yes(puzzle))])
        }
        "En_Goma" if (6..=9).contains(&p) => with("gohma_egg", "enemies/gohma_egg", vec![("hangs", yes(p >= 8))]),
        "En_St" => with("skulltula", if p == 1 { "enemies/big_skulltula" } else { "enemies/skulltula" }, vec![("hidden", yes(p == 2))]),
        "En_Sw" if p >> 13 == 0 => new("skullwalltula", "enemies/skullwalltula"),
        "En_Sw" if p >> 15 == 1 => with("gold_skulltula", "skulltulas/gold", vec![("comes", GOLD_COMES[(p >> 13 & 3) as usize].map(Json::from))]),
        "En_Okuta" => with("octorok", "enemies/octorok", vec![("rocks", several(p >> 8))]),
        "Obj_Makekinsuta" => {
            hides = Some(with("gold_skulltula", "skulltulas/gold", vec![("comes", GOLD_COMES[(p >> 13 & 3) as usize].map(Json::from))]));
            new("bug_soil", "ground/bug_soil")
        }
        "Obj_Syokudai" => {
            let (flag, count, ty) = (p & 0x3F, p >> 6 & 0xF, p >> 12);
            let prefab = *["torches/golden", "torches/timed", "torches/wooden"].get(ty as usize)?;
            let lit = p & 1 << 10 != 0;
            // Only the golden ones leave fire alone.
            let mut set = vec![("lit", yes(lit)), ("by_fire", no(ty != 0 || lit))];
            if !lit && ty != 0 {
                set.push(("remembered", no(for_good(flag))));
                if count > 1 {
                    set.push(("lasts", Some(number(f64::from(count * 50 + 110) / 20.0))));
                    // sTorchCount's 10 is 24.
                    wires.push((flag, Wire::Together(if count == 10 { 24 } else { count.into() })));
                } else {
                    wires.push((flag, Wire::Turns("lit")));
                }
            }
            if !lit && count != 0 {
                wires.push((flag, Wire::Asks("lit_when", if ty == 0 { Without::Loose("never burns: what lights it isn't in the kit yet") } else { Without::Fine })));
            }
            with("torch", prefab, set)
        }
        "Obj_Switch" => {
            let (ty, sub, flag) = (p & 7, p >> 4 & 7, p >> 8 & 0x3F);
            let prefab = *["switches/floor", "switches/rusty", "switches/eye", "switches/crystal", "switches/crystal"].get(ty as usize)?;
            let works = match (ty, sub) {
                (0, 3) => return None,
                (1, _) | (_, 0 | 4) => None,
                (_, 1) => Some("toggle".into()),
                _ => Some("held".into()),
            };
            if p & 1 << 7 != 0 {
                loose = Some("isn't frozen: the ice isn't in the kit yet");
            } else if a.rot[0] != 0 || a.rot[2] != 0 {
                loose = Some("stands straight: the original's is tilted");
            }
            wires.push((flag, Wire::Turns("on")));
            with("switch", prefab, vec![("works", works), ("target", yes(ty == 4)), ("remembered", no(for_good(flag)))])
        }
        "Obj_Oshihiki" => {
            let (ty, flag) = (p & 0xF, p >> 8);
            let prefab = *["blocks/small", "blocks/medium", "blocks/large", "blocks/huge"].get((ty & 3) as usize)?;
            let color = BLOCK_COLORS.iter().find(|c| c.0.contains(&here.file)).map_or([255; 3], |c| c.1[(p >> 6 & 3) as usize]);
            // One of a switch's own number can't leave it. (Those that start gone it holds up: none do.)
            if flag < 0x40 {
                wires.push((flag, if ty < 4 { Wire::Gone } else { Wire::There }));
            }
            with("block", prefab, vec![("color", (color != [232, 210, 176]).then(|| kit_project::Color(color).to_string().into()))])
        }
        "Obj_Makeoshihiki" if a.rot[2] & 1 == 1 => {
            // sBlocks' second: where it starts is in there. It comes down 5 cells away, the switch for it.
            wires.push((p & 0x3F, Wire::Turns("settled")));
            let color = BLOCK_COLORS.iter().find(|c| c.0.contains(&here.file)).map_or([255; 3], |c| c.1[3]);
            let mut t = with("block", "blocks/small", vec![("color", Some(kit_project::Color(color).to_string().into())), ("stays_down", yes(true))]);
            t.at = [-605.0, -820.0, -290.0];
            t
        }
        "Obj_Lift" => {
            let (small, flag, waits) = (p >> 1 & 1 != 0, p >> 2 & 0x3F, p >> 8 & 7);
            wires.extend([(flag, Wire::Turns("broken")), (flag, Wire::Gone)]);
            // sFallTimerDurations, 10 updates apart; the last goes without a shake.
            let holds = if waits == 7 { 6.0 } else { f64::from(waits) / 2.0 };
            with(
                "platform",
                if small { "platforms/collapsing_small" } else { "platforms/collapsing" },
                vec![("holds", (waits != 0).then(|| number(holds))), ("shakes", no(waits != 7)), ("leans", degrees(a.rot[0])), ("rolls", degrees(a.rot[2])), ("remembered", no(for_good(flag)))],
            )
        }
        "Bg_Breakwall" => {
            let flag = p & 0x3F;
            let (id, prefab) = match p >> 13 & 3 {
                0 | 1 => ("wall", "walls/bombable"),
                2 => ("floor", "walls/bombable_floor"),
                _ => return None,
            };
            if p >> 13 & 3 == 0 {
                loose = Some("breaks without the cutscene the original has the first time");
            }
            wires.extend([(flag, Wire::Turns("broken")), (flag, Wire::Gone)]);
            with(id, prefab, vec![("chime", yes(a.params < 0)), ("remembered", no(for_good(flag)))])
        }
        "Bg_Ydan_Sp" => {
            let (flag, burns, wall) = (p & 0x3F, p >> 6 & 0x3F, p >> 12 != 0);
            wires.extend([(flag, Wire::Turns("gone")), (flag, Wire::Gone)]);
            let tilt = |r: i16| degrees(r).filter(|_| wall);
            if wall {
                wires.push((burns, Wire::Asks("burns_when", Without::Fine)));
            }
            with("web", if wall { "webs/wall" } else { "webs/floor" }, vec![("leans", tilt(a.rot[0])), ("rolls", tilt(a.rot[2])), ("remembered", no(for_good(flag)))])
        }
        "Bg_Ydan_Hasi" => {
            let flag = p >> 8 & 0x3F;
            match p & 0xFF {
                0 => new("platform", "platforms/floating"),
                // It sinks 47 at 0.5, waits 600 updates, and turns its switch off to rise.
                1 => {
                    wires.push((flag, Wire::Lasts("sinks_when", 34.75)));
                    let mut t = new("water", "water/sinking");
                    // The water it moves is 5 under where it stands.
                    t.at[1] -= 5.0;
                    t
                }
                // 260 updates.
                2 => {
                    wires.push((flag, Wire::Lasts("rises_when", 13.0)));
                    new("platforms", "platforms/rising")
                }
                _ => return None,
            }
        }
        "Bg_Ydan_Maruta" if p >> 8 == 0 => new("log", "traps/spiked_log"),
        "Bg_Ydan_Maruta" => {
            wires.extend([(p & 0xFF, Wire::Turns("down")), (p & 0xFF, Wire::Asks("falls_when", Without::Fine))]);
            with("ladder", "ladders/falling", vec![("remembered", no(for_good(p & 0xFF)))])
        }
        "Elf_Msg" | "Elf_Msg2" => {
            let (flag, z) = (p >> 8 & 0x3F, a.rot[2]);
            if flag != 0x3F {
                wires.extend([(flag, Wire::Turns("said")), (flag, Wire::Gone)]);
            }
            match a.rot[1] {
                -1 => wires.push((here.room.into(), Wire::GoneCleared)),
                r @ 1..=0x40 => wires.push((r as u16 - 1, Wire::Gone)),
                r @ 0x41..=0x80 => wires.push((r as u16 - 0x41, Wire::There)),
                _ => {}
            }
            let says = ("says", Some(original(0x100 | p & 0xFF).into()));
            let remembered = ("remembered", no(for_good(flag)));
            let size = |r: i16| (r != 0 && r != 10).then(|| (i32::from(r) * 4).into());
            let mut t = if name == "Elf_Msg" {
                with("navi", "spots/navi_calls", vec![says, ("within", size(a.rot[0])), ("height", size(z)), ("square", yes(p & 1 << 14 != 0)), ("hint", yes(p & 1 << 15 != 0)), remembered])
            } else {
                let from = [70, 170, 280, 350, 700, 1000, 100].get((a.rot[0] - 1) as usize).filter(|&&f| f != 350).map(|&f| f.into());
                with("navi", "spots/to_ask_navi", vec![says, ("noticed_from", from), ("again", yes(z == 1)), remembered])
            };
            t.facing = Facing::default();
            t
        }
        "En_Kusa" => match p & 3 {
            0 => with("bush", "plants/bush", vec![("drops", mix()), ("bugs", yes(p & 0x10 != 0))]),
            1 => with("grass", "plants/grass", vec![("bugs", yes(p & 0x10 != 0))]),
            _ => with("grass", "plants/grass", vec![("drops", mix_name((p >> 8 & 0xF) as i16).or(mix_name(0)).map(Json::from)), ("grows_back", Some(false.into())), ("bugs", yes(p & 0x10 != 0))]),
        },
        "En_Ishi" if p & 1 == 0 => with("rock", "rocks/small", vec![("drops", mix()), ("bugs", yes(p & 0x10 != 0)), ("floats", yes(p & 0x20 != 0))]),
        "En_Ishi" => {
            let flag = p >> 10 & 0x3C | p >> 6 & 3;
            wires.push((flag, Wire::Turns("thrown")));
            with("silver_boulder", "rocks/silver", vec![("bugs", yes(p & 0x10 != 0)), ("floats", yes(p & 0x20 != 0)), ("remembered", (!for_good(flag)).then(|| false.into()))])
        }
        "Obj_Hana" => {
            if p & 3 == 2 {
                loose = Some("stays: the original's goes once Link has Zelda's letter");
            }
            match p & 3 {
                0 => new("flower", "plants/flower"),
                1 => new("still_rock", "rocks/still"),
                _ => new("still_bush", "plants/still_bush"),
            }
        }
        "Obj_Mure2" => {
            let (id, prefab) = *[("bushes", "plants/bush_ring"), ("bushes", "plants/bush_patch"), ("rocks", "rocks/ring")].get((p & 3) as usize)?;
            with(id, prefab, vec![("drops", mix())])
        }
        "Obj_Mure3" => new("rupees", ["pickups/rupee_tower", "pickups/rupee_row", "pickups/rupee_ring"].get((p >> 13) as usize)?),
        "En_Item00" => {
            let (is, flag) = (drop_name((p & 0xFF) as i16)?, p >> 8 & 0x3F);
            if a.rot[2] != 0 {
                loose = Some("lies straight: the original's is turned on its side");
            }
            with(is, "pickups/one", vec![("is", Some(is.into())), ("remembered", (flag == 0 || !for_good(flag)).then(|| false.into()))])
        }
        "En_Kanban" if p != 0x300 => with("sign", "signs/square", vec![("says", Some(original(p | 0x300).into()))]),
        "En_A_Obj" => match p & 0xFF {
            7 => new("tuft", "plants/tuft"),
            8 => new("stump", "plants/stump"),
            look @ (9 | 0xA) => with("sign", if look == 9 { "signs/post" } else { "signs/arrow" }, vec![("says", Some(original(0x300 | p >> 8).into()))]),
            _ => return None,
        },
        "En_Box" => {
            let ty = p >> 12;
            let prefab = match ty {
                2 => "chests/boss",
                5..=8 => "chests/small",
                _ => "chests/big",
            };
            let appears = match ty {
                1 | 7 => Some(format!("{}.cleared", kit_project::room_name(here.room)).into()),
                _ => None,
            };
            if [3, 8, 11].contains(&ty) {
                wires.push((a.rot[2] as u16 & 0xFF, Wire::Asks("appears_when", Without::Loose("is there from the start: what brings it isn't in the kit yet"))));
            }
            loose = match ty {
                9 | 10 => Some("is there from the start: the song that brings it isn't in the kit yet"),
                _ if matches!(p >> 5 & 0x7F, 0x40 | 0x41) => Some("holds it, but a dungeon's map isn't in the kit yet, so it shows nothing"),
                _ => None,
            };
            let mut t = with("chest", prefab, vec![("holds", Some(given_name((p >> 5 & 0x7F) as i16)?.into())), ("appears_when", appears), ("appears", (ty == 3 || ty == 8).then(|| "falling".into())), ("lens", yes(ty == 4 || ty == 6))]);
            // Its front is at its back.
            t.facing = Facing::from_game_angle(a.rot[1].wrapping_add(i16::MIN));
            t
        }
        "Obj_Tsubo" => {
            let (holds, flag) = (drop_name((p & 0x1F) as i16), p >> 9 & 0x3F);
            let once = holds.is_some() && flag != 0;
            with("pot", if p >> 8 & 1 == 0 { "pots/dungeon" } else { "pots/clay" }, vec![("holds", holds.map(Json::from)), ("once", yes(once)), ("remembered", (once && !for_good(flag)).then(|| false.into()))])
        }
        "En_Wonder_Item" => {
            let (mode, drop, flag) = (p >> 11, p >> 6 & 0x1F, p & 0x3F);
            let z = a.rot[2];
            wires.push((flag, Wire::Turns("found")));
            // The drops by chance start anywhere in the tables, 16 to each.
            let drops = match drop {
                _ if mode == 7 => None,
                0..=0xB => drop_name(WONDER_DROPS[drop as usize]),
                n => {
                    loose = Some("drops out of a mixture near the original's");
                    mix_name(((n - 0xC) / 16) as i16)
                }
            };
            let count = if matches!(mode, 2 | 9) { (z & 0xFF).max(1) } else { 1 };
            let mut settings = vec![("drops", drops.map(Json::from)), ("how_many", (count > 1).then(|| count.into())), ("remembered", (!for_good(flag)).then(|| false.into()))];
            match mode {
                2 | 7 | 9 => {
                    settings.push(("rolling", yes(mode == 9)));
                    with("find", "spots/walked_to", settings)
                }
                3 => {
                    settings.push(("by", ["sword", "arrow", "hammer", "explosion", "slingshot", "boomerang", "hookshot"].get((z & 0xFF) as usize).map(|&b| b.into())));
                    with("find", "spots/struck", settings)
                }
                0 | 5 => {
                    settings.extend([("points", Some(here.trail.clone()?.into())), ("in_order", yes(mode == 5)), ("time", (z >= 10).then(|| (4 + z / 10).into()))]);
                    with("trail", "spots/trail", settings)
                }
                _ => return None,
            }
        }
        "En_Wonder_Talk2" => {
            let (mode, flag, z) = (p >> 14, p & 0x3F, a.rot[2]);
            // `D_80B3A8E0`: how far off it's noticed, by the tens of `rot.z`; the rest is how near.
            let noticed = (z > 0).then(|| [100, 70, 170, 280, 350, 700, 1000].get(((z - 1) / 10) as usize).copied().unwrap_or(100)).map(Json::from);
            if mode == 3 {
                with("target", "spots/to_target", vec![("noticed_from", noticed)])
            } else {
                // The training ground's by themselves are read once each visit but for three.
                let training = mode == 1 && here.file == "men" && !matches!(flag, 0x08 | 0x16 | 0x2F);
                let once = (flag != 0x3F && mode != 2) || training;
                if flag != 0x3F {
                    wires.push((flag, Wire::Gone));
                    if once {
                        wires.push((flag, Wire::Turns("read")));
                    }
                }
                let within = (z > 0).then(|| 40 + ((z - 1) % 10 + 1) * 40).map(Json::from);
                with(
                    "words",
                    "spots/to_read",
                    vec![
                        ("says", Some(original(0x200 | p >> 6 & 0xFF).into())),
                        ("by_itself", yes(mode == 1)),
                        ("within", within),
                        ("noticed_from", noticed),
                        ("once", yes(once)),
                        ("remembered", (once && (training || !for_good(flag))).then(|| false.into())),
                    ],
                )
            }
        }
        "En_River_Sound" => {
            let what = |w: &str| vec![("what", Some(Json::from(w)))];
            match p & 0xFF {
                0 | 4 | 5 => with("river", "sounds/river", vec![("along", Some(paths.get(&((p >> 8) as usize))?.as_str().into())), ("pitch", [("", 0), ("low", 4), ("high", 5)].iter().find(|x| x.1 == p & 0xFF && x.1 != 0).map(|x| x.0.into()))]),
                0x0B => new("quieter", "sounds/quieter_music"),
                0x0C => {
                    let mut t = new("melody", "sounds/melody");
                    t.when = "has zeldas_lullaby and not has sarias_song".parse().ok();
                    t
                }
                0x0D => new("music", "sounds/music_nearby"),
                0x13 => with("music", "sounds/music_nearby", vec![("plays", Some("great_fairy".into()))]),
                n => match (SOUNDS.iter().find(|s| s.0 == n), EVERYWHERE.iter().find(|s| s.0 == n)) {
                    (Some(s), _) => with(s.1, "sounds/here", what(s.1)),
                    (_, Some(s)) => with(s.1, "sounds/everywhere", what(s.1)),
                    _ => return None,
                },
            }
        }
        "En_Goroiwa" => {
            let end = [None, Some("breaks"), None, Some("turns_back")][(p >> 8 & 3) as usize];
            // Kokiri Forest's are slower.
            let speed = (here.file == "spot04").then(|| 9.2.into());
            with(
                "boulder",
                "traps/boulder",
                vec![
                    ("rolls", Some(paths.get(&((p & 0xFF) as usize))?.as_str().into())),
                    ("at_the_end", end.map(Json::from)),
                    ("speed", speed),
                    ("climbs", yes(p & 1 << 10 == 0)),
                    ("relentless", yes(a.rot[2] & 1 == 0)),
                ],
            )
        }
        "En_Gs" => with("gossip_stone", "stones/gossip", vec![("hint", Some(original(0x400 | p & 0xFF).into())), ("remembered", yes(for_good(p >> 8 & 0x3F)))]),
        "Object_Kankyo" if p == 0 => new("lights", "air/fairies"),
        _ => return None,
    };
    Some(Made { t, loose, wires, hides })
}

/// A number, whole if it is, and else no longer than it has to be.
fn number(n: f64) -> Json {
    let n = (n * 1000.0).round() / 1000.0;
    if n.fract() == 0.0 { Json::from(n as i64) } else { Json::from(n) }
}

/// The scenes whose blocks to push have each of these four colours (`sColors`).
const BLOCK_COLORS: [(&[&str], [[u8; 3]; 4]); 8] = [
    (&["ydan"], [[110, 86, 40]; 4]),
    (&["ddan"], [[106, 120, 110], [104, 80, 20], [0; 3], [0; 3]]),
    (&["Bmori1"], [[142, 99, 86], [72, 118, 96], [0; 3], [0; 3]]),
    (&["HIDAN"], [[210, 150, 80], [210, 170, 80], [0; 3], [0; 3]]),
    (&["MIZUsin"], [[102, 144, 182], [176, 167, 100], [100, 167, 100], [117, 97, 96]]),
    (&["jyasinzou", "men"], [[232, 210, 176]; 4]),
    (&["HAKAdan"], [[135, 125, 95]; 4]),
    (&["ganon"], [[255; 3]; 4]),
];

/// A Gold Skulltula's types from 1 (`EnSw_Init`).
const GOLD_COMES: [Option<&str>; 4] = [None, Some("at_night"), Some("out_of_the_ground"), Some("jumping_out")];

/// `EnWonderItem_DropCollectible`'s `dropTable`: `ITEM00_*`.
const WONDER_DROPS: [i16; 12] = [0x0C, 0x06, 0x0E, 0x0F, 0x03, 0x08, 0x09, 0x0A, 0x00, 0x01, 0x02, 0x12];

/// `RiverSoundType`s that come from where they stand, and from everywhere.
const SOUNDS: [(u16, &str); 11] = [
    (0x01, "waterfall"),
    (0x02, "lava"),
    (0x03, "large_waterfall"),
    (0x06, "lava_middling"),
    (0x07, "lava_large"),
    (0x08, "dripping"),
    (0x09, "fountain"),
    (0x0A, "crowd"),
    (0x0F, "bubbles"),
    (0x14, "torch"),
    (0x15, "cow"),
];
const EVERYWHERE: [(u16, &str); 4] = [(0x0E, "sandstorm"), (0x10, "hum"), (0x11, "deep_hum"), (0x12, "rumbling")];

pub(crate) fn original(id: u16) -> String {
    format!("{{ORIGINAL:{id:#06x}}}")
}

/// `EnTk_GetTextId`, `EnTk_UpdateTalkState` and the end of `EnTk_Dig`.
fn dampe_tour() -> Conversation {
    let mut lines = people::about_masks(MASK_REACTION_SET_DAMPE);
    let line = |id: &str, text: u16| Line { id: Some(id.into()), says: original(text), ..Default::default() };
    let then = |id: &str| Some(id.to_string());
    lines.extend([
        Line { when: "not me.talked".parse().ok(), then: then("offer"), ..line("hello", 0x5018) },
        Line {
            choices: vec![Choice { costs: 10, too_poor: then("too_poor"), does: then("dig"), then: then("nothing"), ..Default::default() }, Choice { then: then("thanks"), ..Default::default() }],
            ..line("offer", 0x5019)
        },
        line("thanks", 0x0084),
        line("too_poor", 0x0085),
        Line { when: "not me.found".parse().ok(), ..line("nothing", 0x501A) },
    ]);
    Conversation { lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_say_when() {
        let w = |l: &[usize]| when(&l.iter().copied().collect(), "spot01").unwrap_or_default();
        assert_eq!([w(&[0, 1, 2, 3]), w(&[0, 1]), w(&[1, 3]), w(&[1])], ["", "child", "night", "child and night"]);
        assert_eq!(w(&[0, 2, 3]), "child and day or adult");
        assert_eq!(when(&[1, 3].into(), "spot04").unwrap_or_default(), "child and night or adult and has forest_medallion");
    }

    #[test]
    fn dampes_words_stay_the_originals() {
        for l in dampe_tour().lines {
            assert!(kit_project::conversation::original_text(&l.says).is_some(), "{l:?}");
        }
    }
}
