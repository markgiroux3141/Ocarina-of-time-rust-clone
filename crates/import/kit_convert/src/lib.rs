//! The original's places as a project's, from the asset pack (docs/engine/ARCHITECTURE.md, section 5):
//! where Link can start, the paths, and the actors the kit has things for, each with when it's there
//! and the conversation it holds.
//!
//! What comes out names the original's shapes and texts and has none of their data; where things
//! stand does come from the ROM, so a converted place belongs in a folder of the user's.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use kit_project::conversation::{Choice, Line};
use kit_project::{Conversation, Facing, Place, Spawn, Thing};
use kit_world::face_reaction::{MASK_REACTION_SET_DAMPE, MASK_REACTION_SET_TEXT_IDS};
use kit_world::item_names::MASKS;
use kit_world::pack::GamePack;
use kit_world::scene::{ActorEntry, LayerData};

/// The four times a place is made for: a child by day and by night, an adult by day and by night.
const LAYERS: usize = 4;

/// A place of the original's, as far as the kit has what's in it.
#[derive(Debug, Clone, Default)]
pub struct Converted {
    pub place: Place,
    pub conversations: BTreeMap<String, Conversation>,
    /// The actors there's nothing for yet, by name, and how many of each.
    pub left_out: BTreeMap<String, usize>,
}

/// The original's place `name`: its scene file (`spot02`) or its name (`graveyard`).
pub fn place(pack: &GamePack, name: &str) -> Result<Converted> {
    let table = pack.scene_table()?;
    let entry = kit_world::places::like(&table, name).with_context(|| format!("the original has no place \"{name}\""))?;
    let scene = pack.scene(&entry.file)?;
    let names = pack.actor_table()?;
    let layers: Vec<&LayerData> = (0..LAYERS).map(|l| scene.layer(l).1).collect();

    let mut out = Converted::default();
    out.place.original = Some(name.into());
    out.place.model = kit_project::MODEL.into();
    for (i, s) in layers[0].entrances.iter().enumerate() {
        let Some(p) = layers[0].spawns.get(s.spawn as usize) else { continue };
        let name = if i == 0 { kit_project::DEFAULT_SPAWN.into() } else { format!("entrance_{i}") };
        // PLAYER_START_MODE_MOVE_FORWARD, and its slow one.
        let walks_in = matches!(p.params >> 8 & 0xF, 0xE | 0xF);
        out.place.spawns.insert(name, Spawn { at: at(p), facing: Facing::from_game_angle(p.rot[1]), walks_in, room: s.room });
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
                if out.place.paths.contains_key(&name) { format!("path_{i}_{}", WHEN[l].0) } else { name }
            });
            out.place.paths.insert(name.clone(), points);
            paths[l].insert(i, name);
        }
    }

    // An actor that stands the same in several layers is one thing.
    let mut placed: Vec<(ActorEntry, BTreeSet<usize>)> = Vec::new();
    for (l, layer) in layers.iter().enumerate() {
        let mut here = Vec::new();
        for r in &layer.rooms {
            here.extend(pack.room(r)?.actors);
        }
        let mut taken = BTreeSet::new();
        for a in here {
            match placed.iter().enumerate().position(|(i, (b, _))| *b == a && !taken.contains(&i)) {
                Some(i) => {
                    placed[i].1.insert(l);
                    taken.insert(i);
                }
                None => {
                    taken.insert(placed.len());
                    placed.push((a, [l].into()));
                }
            }
        }
    }
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for (a, layers) in &placed {
        let actor = names.name(a.id);
        let Some(mut t) = thing(a, &actor, &paths[*layers.first().unwrap_or(&0)], &mut out.conversations) else {
            *out.left_out.entry(actor).or_default() += 1;
            continue;
        };
        let n = count.entry(t.id.clone()).or_default();
        *n += 1;
        if *n > 1 {
            t.id = format!("{}_{n}", t.id);
        }
        // His own rule on top of the layers': only that is left to say.
        if t.when.is_none() {
            t.when = when(layers).map(|w| w.parse()).transpose().map_err(anyhow::Error::msg)?;
        }
        out.place.things.push(t);
    }
    Ok(out)
}

fn at(a: &ActorEntry) -> [f32; 3] {
    a.pos.map(f32::from)
}

/// Each layer's name in a path's, and its condition.
const WHEN: [(&str, &str); LAYERS] = [("child_day", "child and day"), ("child_night", "child and night"), ("adult_day", "adult and day"), ("adult_night", "adult and night")];

/// When something that's in these layers is there. Always, if it's in all of them.
fn when(layers: &BTreeSet<usize>) -> Option<String> {
    let has = |l: &[usize]| layers.len() == l.len() && l.iter().all(|x| layers.contains(x));
    Some(match () {
        _ if layers.len() == LAYERS => return None,
        _ if has(&[0, 1]) => "child".into(),
        _ if has(&[2, 3]) => "adult".into(),
        _ if has(&[0, 2]) => "day".into(),
        _ if has(&[1, 3]) => "night".into(),
        _ => layers.iter().map(|&l| WHEN[l].1).collect::<Vec<_>>().join(" or "),
    })
}

/// What the kit has for the actor `name` placed as `a`.
fn thing(a: &ActorEntry, name: &str, paths: &BTreeMap<usize, String>, conversations: &mut BTreeMap<String, Conversation>) -> Option<Thing> {
    let new = |id: &str, prefab: &str| Thing { id: id.into(), prefab: prefab.into(), at: at(a), facing: Facing::from_game_angle(a.rot[1]), when: None, settings: BTreeMap::new() };
    Some(match name {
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
        // Always lit. The others hang on their scene's switches.
        "Obj_Syokudai" if a.params & 0x400 != 0 => {
            let mut t = new("torch", *["torches/golden", "torches/timed", "torches/wooden"].get((a.params as u16 >> 12) as usize)?);
            t.settings.insert("lit".into(), true.into());
            t
        }
        _ => return None,
    })
}

fn original(id: u16) -> String {
    format!("{{ORIGINAL:{id:#06x}}}")
}

/// `EnTk_GetTextId`, `EnTk_UpdateTalkState` and the end of `EnTk_Dig`.
fn dampe_tour() -> Conversation {
    let ids = MASK_REACTION_SET_TEXT_IDS[MASK_REACTION_SET_DAMPE];
    let mut lines: Vec<Line> =
        MASKS.iter().zip(&ids[1..]).filter(|(_, id)| **id != 0).map(|(m, &id)| Line { when: format!("wears {m}").parse().ok(), says: original(id), aside: true, ..Default::default() }).collect();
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
        let w = |l: &[usize]| when(&l.iter().copied().collect()).unwrap_or_default();
        assert_eq!([w(&[0, 1, 2, 3]), w(&[0, 1]), w(&[1, 3]), w(&[1])], ["", "child", "night", "child and night"]);
        assert_eq!(w(&[0, 2, 3]), "child and day or adult and day or adult and night");
    }

    #[test]
    fn dampes_words_stay_the_originals() {
        for l in dampe_tour().lines {
            assert!(kit_project::conversation::original_text(&l.says).is_some(), "{l:?}");
        }
    }
}
