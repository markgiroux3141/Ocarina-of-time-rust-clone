//! The kit's enemies and torches against the port's: Link among them, doing whatever the same random
//! pad has him do in both. Skipped without a current pack (`OOT_DATA_DIR`).

use std::collections::BTreeMap;

use glam::Vec3;
use kit_compare::things::Pair;
use kit_compare::{Ground, Start, pads};
use serde_json::json;

/// ITEM_DEKU_STICK, ITEM_DEKU_NUT, ITEM_BOW, ITEM_ARROW_FIRE, ITEM_DINS_FIRE, ITEM_SLINGSHOT,
/// ITEM_HOOKSHOT, ITEM_ARROW_ICE, ITEM_BOOMERANG, ITEM_LENS, ITEM_ARROW_LIGHT, ITEM_MASK_SKULL.
const STICK: u8 = 0x00;
const DINS_FIRE: u8 = 0x05;
const FIRE_ARROW: u8 = 0x04;
const CHILD: [[u8; 3]; 4] = [[STICK, 0x01, DINS_FIRE], [0x06, 0x0E, DINS_FIRE], [STICK, 0x0F, 0x01], [0x01, 0x25, 0x06]];
const ADULT: [[u8; 3]; 4] = [[0x03, 0x01, DINS_FIRE], [FIRE_ARROW, 0x0C, 0x0F], [0x0C, 0x0A, 0x01], [FIRE_ARROW, 0x12, DINS_FIRE]];

/// Runs `pairs` with random pads from `seeds`, some as a child and some as an adult. Returns how many
/// runs left each fact that isn't 0.
fn random(pairs: Vec<Pair>, seeds: std::ops::Range<u64>, updates: usize) -> BTreeMap<String, usize> {
    let Some(pack) = kit_compare::current_pack() else { return Default::default() };
    let ground = Ground::things(&pack, pairs).unwrap();
    let mut left = BTreeMap::new();
    std::thread::scope(|s| {
        let runs: Vec<_> = seeds
            .map(|seed| {
                let (pack, ground) = (&pack, &ground);
                s.spawn(move || {
                    let child = seed % 2 == 0;
                    let items = if child { CHILD } else { ADULT }[(seed / 2 % 4) as usize];
                    let start = Start { child, all_items: true, at: Some((Vec3::new(0.0, 0.0, 200.0), i16::MIN)), target: None, items: Some(items), hour: 12 };
                    let (c, d) = kit_compare::run(pack, ground, start, &pads::random(seed, updates)).unwrap();
                    assert!(d.is_none(), "random {seed}: {}", d.unwrap());
                    c.facts
                })
            })
            .collect();
        for r in runs {
            for (f, _) in r.join().unwrap().into_iter().filter(|(_, v)| *v != 0) {
                *left.entry(f).or_default() += 1;
            }
        }
    });
    left
}

/// `En_Firefly`'s params: an `EnFireflyType`, and whether only the Lens of Truth shows it.
fn keese(id: &'static str, ty: i32, hidden: bool, at: [f32; 3]) -> Pair {
    let prefab = ["enemies/fire_keese", "enemies/fire_keese", "enemies/keese", "enemies/keese", "enemies/ice_keese"][ty as usize];
    Pair::new("En_Firefly", ty | (hidden as i32) << 15, id, prefab, json!({ "perches": ty == 1 || ty == 3, "hidden": hidden }), at)
}

fn wooden(id: &'static str, at: [f32; 3]) -> Pair {
    Pair::new("Obj_Syokudai", 0x2400, id, "torches/wooden", json!({ "lit": true }), at)
}

#[test]
fn keese_fly_perch_and_bite() {
    if kit_compare::current_pack().is_none() {
        return;
    }
    let roost = vec![
        keese("fire", 0, false, [-150.0, 60.0, 0.0]),
        keese("fire_perched", 1, false, [150.0, 60.0, 0.0]),
        keese("plain", 2, false, [0.0, 20.0, -100.0]),
        keese("perched", 3, false, [80.0, 90.0, 100.0]),
        keese("ice", 4, false, [-80.0, 30.0, 150.0]),
        keese("hidden", 2, true, [0.0, 40.0, 300.0]),
        wooden("torch", [300.0, 0.0, -200.0]),
    ];
    let left = random(roost, 1..17, 2000);
    let beaten: Vec<&String> = left.keys().filter(|f| f.ends_with(".beaten")).collect();
    assert!(beaten.len() >= 4, "some of each are beaten: {left:?}");
}

#[test]
fn torches_are_lit() {
    if kit_compare::current_pack().is_none() {
        return;
    }
    // Two that burn 50 * 2 + 110 updates, and for good once both do.
    let both = json!({ "lasts": 10.5, "lit_when": "left.lit and right.lit" });
    let timed = |id, x: f32| Pair::new("Obj_Syokudai", 1 << 12 | 2 << 6 | 7, id, "torches/timed", both.clone(), [x, 0.0, 100.0]);
    let left = random(vec![timed("left", -60.0), timed("right", 60.0), wooden("torch", [0.0, 0.0, 0.0])], 1..9, 1500);
    assert!(left.contains_key("ground.left.lit") && left.contains_key("ground.right.lit"), "{left:?}");
}
