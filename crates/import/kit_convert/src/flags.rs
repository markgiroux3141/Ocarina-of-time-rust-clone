//! The original's things speak to each other through numbered switches: one turns number 5 on, others
//! wait for it. A project's name each other. What each has to do with its number is a `Wire`; `join`
//! turns those into conditions, once everything has its name.

use std::collections::BTreeSet;

use kit_project::Thing;

/// What a thing has to do with one of the place's switches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wire {
    /// This fact of its turns it on.
    Turns(&'static str),
    /// So many torches with this number, burning at once, turn it on.
    Together(usize),
    /// This setting of its is whether it's on.
    Asks(&'static str, Without),
    /// The same, and it turns the switch off itself, so many seconds after.
    Lasts(&'static str, f32),
    /// It's gone once it's on, if anything else turns it on.
    Gone,
    /// It's only there once it's on.
    There,
    /// It's gone once the room with this number is cleared.
    GoneCleared,
}

/// If nothing in the kit turns it on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Without {
    /// The thing goes without the setting, which is as it was.
    Fine,
    /// And this is how it differs.
    Loose(&'static str),
    /// It never does anything: it's left out.
    Pointless,
}

/// A thing's place among the others, the switch's number, the layers it's in, and what it does.
pub struct Wired {
    pub thing: usize,
    pub flag: u16,
    pub layers: BTreeSet<usize>,
    pub wire: Wire,
}

/// Switches 0x20 and up are forgotten when Link leaves, 0x38 and up when he goes to another room.
pub const FOR_GOOD: u16 = 0x20;
const ROOMS_OWN: u16 = 0x38;

/// Gives the things their conditions, with the rooms that have something to beat in them. What comes
/// back: how some differ, and which are left out.
pub fn join(things: &mut [Thing], wires: &[Wired], fights: &BTreeSet<u8>) -> (Vec<String>, BTreeSet<usize>) {
    let mut loose = Vec::new();
    let mut out = BTreeSet::new();
    let mut lasting = Vec::new();
    let settled = settle(things, wires);
    out.extend(settled.iter().filter(|i| i.1).map(|i| i.0));
    for w in wires {
        if settled.iter().any(|i| i.0 == w.thing) {
            continue;
        }
        let burns = matches!(w.wire, Wire::Asks("lit_when", _));
        let (setting, without) = match w.wire {
            Wire::Turns(_) | Wire::Together(_) => continue,
            Wire::Asks(s, without) => (Some(s), without),
            Wire::Lasts(s, _) => (Some(s), Without::Pointless),
            Wire::Gone => (None, Without::Fine),
            Wire::GoneCleared => (None, Without::Loose("stays: the enemies of its room aren't in the kit yet")),
            Wire::There => (None, Without::Pointless),
        };
        // Torches that name each other name themselves too.
        let near = |v: &Wired| {
            let (a, b) = (&things[v.thing].rooms, &things[w.thing].rooms);
            w.flag < ROOMS_OWN || a.is_empty() || a.iter().any(|r| b.contains(r))
        };
        let turn_it = |v: &&Wired| v.flag == w.flag && near(v) && w.wire != Wire::GoneCleared && !v.layers.is_disjoint(&w.layers) && (v.thing != w.thing || burns && matches!(v.wire, Wire::Together(_)));
        let id = |v: &Wired| things[v.thing].id.clone();
        let mut on: Vec<String> = wires.iter().filter(turn_it).filter_map(|v| if let Wire::Turns(fact) = v.wire { Some(format!("{}.{fact}", id(v))) } else { None }).collect();
        let torches: Vec<(String, usize)> = wires.iter().filter(turn_it).filter_map(|v| if let Wire::Together(n) = v.wire { Some((format!("{}.lit", id(v)), n)) } else { None }).collect();
        if let Some(&(_, n)) = torches.first().filter(|t| t.1 <= torches.len()) {
            let all = torches.iter().map(|t| t.0.as_str()).collect::<Vec<_>>().join(" and ");
            if n < torches.len() {
                loose.push(format!("{} waits for all {} torches: any {n} of them did", id(w), torches.len()));
            }
            on.push(if on.is_empty() { all } else { format!("({all})") });
        }
        if w.wire == Wire::GoneCleared && fights.contains(&(w.flag as u8)) {
            on.push(format!("{}.cleared", kit_project::room_name(w.flag as u8)));
        }
        let turners: Vec<usize> = wires.iter().filter(turn_it).filter(|v| matches!(v.wire, Wire::Turns(_) | Wire::Together(_))).map(|v| v.thing).collect();
        let me = things[w.thing].id.clone();
        if on.is_empty() {
            match without {
                Without::Fine => {}
                Without::Loose(how) => loose.push(format!("{me} {how}")),
                Without::Pointless => {
                    if out.insert(w.thing) {
                        loose.push(format!("{me} ({}) is left out: nothing turns on what it waits for", things[w.thing].prefab));
                    }
                }
            }
            continue;
        }
        let several = on.len() > 1;
        let on = on.join(" or ");
        let t = &mut things[w.thing];
        match setting {
            Some(s) => drop(t.settings.insert(s.into(), on.clone().into())),
            None => {
                let mine = match w.wire {
                    Wire::There if several || on.contains(' ') => format!("({on})"),
                    Wire::There => on.clone(),
                    _ if on.contains(' ') => format!("not ({on})"),
                    _ => format!("not {on}"),
                };
                let when = match &t.when {
                    Some(w) => format!("({w}) and {mine}"),
                    None => mine,
                };
                match when.parse() {
                    Ok(c) => t.when = Some(c),
                    Err(e) => loose.push(format!("{me} is always there: {e}")),
                }
            }
        }
        if let Wire::Lasts(_, seconds) = w.wire {
            lasting.extend(turners.into_iter().map(|t| (t, seconds)));
        }
    }
    for (i, seconds) in lasting {
        let t = &mut things[i];
        if t.prefab.starts_with("switches/") {
            t.settings.insert("lasts".into(), if seconds.fract() == 0.0 { (seconds as i64).into() } else { f64::from(seconds).into() });
        } else {
            loose.push(format!("{} never turns off what it works: the original's did, after {seconds} seconds", t.id));
        }
    }
    (loose, out)
}

/// A block to push onto a switch it holds down is two in the original: the one to push, gone once the
/// switch is on, and one that's on the switch from then on. Here the first stays there. Both, with
/// whether each is left out.
fn settle(things: &mut [Thing], wires: &[Wired]) -> Vec<(usize, bool)> {
    let held = |w: &Wired| {
        wires.iter().any(|v| v.flag == w.flag && v.wire == Wire::Turns("on") && !v.layers.is_disjoint(&w.layers) && things[v.thing].settings.get("works").is_some_and(|x| x == "held"))
    };
    let blocks: Vec<(usize, bool)> = wires.iter().filter(|w| things[w.thing].prefab.starts_with("blocks/") && held(w)).map(|w| (w.thing, w.wire == Wire::There)).collect();
    for &(i, _) in &blocks {
        things[i].settings.insert("stays_on_switch".into(), true.into());
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(all: &[(&str, &str, u16, Wire)]) -> (Vec<Thing>, Vec<String>, BTreeSet<usize>) {
        let mut things: Vec<Thing> = Vec::new();
        let mut wires = Vec::new();
        for &(id, prefab, flag, wire) in all {
            let thing = things.iter().position(|t| t.id == id).unwrap_or_else(|| {
                things.push(serde_json::from_value(serde_json::json!({"id": id, "prefab": prefab, "at": [0, 0, 0]})).unwrap());
                things.len() - 1
            });
            wires.push(Wired { thing, flag, layers: [0].into(), wire });
        }
        let (loose, out) = join(&mut things, &wires, &BTreeSet::new());
        (things, loose, out)
    }

    #[test]
    fn a_number_becomes_a_condition() {
        let (t, loose, out) = joined(&[
            ("switch", "switches/floor", 1, Wire::Turns("on")),
            ("platforms", "platforms/rising", 1, Wire::Lasts("rises_when", 13.0)),
            ("more", "platforms/rising", 2, Wire::Lasts("rises_when", 13.0)),
            ("left", "torches/timed", 3, Wire::Together(2)),
            ("left", "torches/timed", 3, Wire::Asks("lit_when", Without::Fine)),
            ("right", "torches/timed", 3, Wire::Together(2)),
            ("door", "sliding_doors/plain", 3, Wire::Asks("opens_when", Without::Loose("isn't barred"))),
            ("gate", "sliding_doors/plain", 4, Wire::Asks("opens_when", Without::Loose("isn't barred"))),
            ("web", "webs/floor", 5, Wire::Turns("gone")),
            ("hint", "spots/navi_calls", 5, Wire::Gone),
            ("navi", "spots/navi_calls", 6, Wire::Turns("said")),
            ("navi", "spots/navi_calls", 6, Wire::Gone),
            ("navi_2", "spots/navi_calls", 6, Wire::Turns("said")),
            ("navi_3", "spots/navi_calls", 6, Wire::There),
        ]);
        let of = |id: &str| t.iter().find(|t| t.id == id).unwrap();
        let set = |id: &str, s: &str| of(id).settings.get(s).cloned().unwrap_or_default();
        let when = |id: &str| of(id).when.as_ref().map(|w| w.to_string()).unwrap_or_default();
        assert_eq!((set("platforms", "rises_when"), set("switch", "lasts")), ("switch.on".into(), 13.into()));
        assert_eq!((set("left", "lit_when"), set("door", "opens_when")), ("left.lit and right.lit".into(), "left.lit and right.lit".into()));
        assert_eq!([when("hint"), when("navi"), when("navi_3")], ["not web.gone", "not navi_2.said", "navi.said or navi_2.said"]);
        assert_eq!(loose, ["more (platforms/rising) is left out: nothing turns on what it waits for", "gate isn't barred"]);
        assert_eq!(out.into_iter().map(|i| t[i].id.as_str()).collect::<Vec<_>>(), ["more"]);
    }
}
