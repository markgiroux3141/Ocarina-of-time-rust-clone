//! How far what's placed gets, and how near Link has to come to it, for an editor to show: where a
//! ladder comes down to, how far a gate opens, the ground a spot watches.

use std::collections::BTreeMap;

use kit_project::{Kind, Prefab};
use serde_json::Value;

/// What a thing reaches, beside or round where it's placed.
#[derive(Debug, Clone, PartialEq)]
pub enum Reach {
    /// It gets to another spot: so far to its right, up, and ahead.
    Goes { by: [f32; 3], about: String },
    /// It counts Link in: so far across from its middle, round or square, and so far below and above
    /// if that matters.
    Counts { within: f32, square: bool, heights: Option<[f32; 2]>, about: String },
}

/// What `prefab` reaches with these settings, as a place's file has them.
pub fn reaches(prefab: &Prefab, settings: &BTreeMap<String, Value>) -> Vec<Reach> {
    let left_out = |name: &str| prefab.settings.iter().find(|s| s.name == name).map(|s| s.kind);
    let number = |name: &str| match left_out(name)? {
        Kind::Number(_, _, d) => settings.get(name).and_then(Value::as_f64).map(|v| v as f32).or(d),
        _ => None,
    };
    let yes = |name: &str| settings.get(name).and_then(Value::as_bool).unwrap_or(false);
    let goes = |by: [f32; 3], about: String| Reach::Goes { by, about };
    let mut out = vec![];
    if let Some(by) = crate::gate::opens(prefab.name) {
        let [right, up, _] = by;
        let far = if up != 0.0 { up } else { right.abs() };
        out.push(goes(by, if prefab.name == "gates/slab" { format!("open, {far} up") } else { format!("open: {far}") }));
    }
    match prefab.name {
        "ladders/falling" => out.extend(number("falls").map(|n| goes([0.0, -n, 0.0], format!("falls {n}")))),
        "platforms/rising" => out.extend(number("by").map(|n| goes([0.0, n, 0.0], format!("comes up {n}")))),
        "water/sinking" => out.extend(number("by").map(|n| goes([0.0, -n, 0.0], format!("sinks {n}")))),
        "platforms/floating" => out.extend(number("slides").into_iter().flat_map(|n| [n, -n].map(|n| goes([0.0, 0.0, n], format!("{} each way", n.abs()))))),
        "bosses/gohma" => out.extend(number("hangs").map(|n| goes([0.0, n, 0.0], format!("hangs {n} up")))),
        _ => {}
    }
    let mut counts = |name: &str, times: f32, heights: Option<[f32; 2]>, about: &str| {
        // (0: never)
        if let Some(n) = number(name).filter(|n| *n > 0.0) {
            out.push(Reach::Counts { within: n * times, square: yes("square"), heights, about: format!("{about} {n}") });
        }
    };
    let high = number("height").unwrap_or(0.0);
    match prefab.name {
        "spots/walked_to" => counts("within", 1.0, Some([high, high]), "within"),
        "spots/navi_calls" => counts("within", 1.0, Some([0.0, high]), "within"),
        "spots/struck" => counts("across", 0.5, Some([0.0, high]), "across"),
        _ => counts("within", 1.0, None, "within"),
    }
    counts("noticed_from", 1.0, None, "Navi notices it within");
    counts("seen_within", 1.0, None, "seen within");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(name: &str, settings: Value) -> Vec<Reach> {
        reaches(&crate::kinds().find(|k| k.prefab.name == name).unwrap().prefab, &serde_json::from_value(settings).unwrap())
    }

    #[test]
    fn a_ladder_a_gate_and_a_spot_reach_as_far_as_they_do() {
        let none = serde_json::json!({});
        assert_eq!(of("ladders/falling", none.clone()), [Reach::Goes { by: [0.0, -280.0, 0.0], about: "falls 280".into() }]);
        assert_eq!(of("ladders/falling", serde_json::json!({ "falls": 100 })), [Reach::Goes { by: [0.0, -100.0, 0.0], about: "falls 100".into() }]);
        assert_eq!(of("gates/fence_slanted", none.clone()), [Reach::Goes { by: [-120.0, 0.0, 0.0], about: "open: 120".into() }]);
        assert_eq!(of("platforms/floating", none.clone()).len(), 2);
        assert_eq!(of("spots/walked_to", none.clone()), [Reach::Counts { within: 50.0, square: false, heights: Some([30.0, 30.0]), about: "within 50".into() }]);
        // what's always seen, and a pot, reach nowhere
        assert_eq!(of("people/mido", none.clone()), []);
        assert_eq!(of("pots/clay", none), []);
    }
}
