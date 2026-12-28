//! The kit's enemies and torches against the port's: Link among them, doing whatever the same random
//! pad has him do in both. Skipped without a current pack (`OOT_DATA_DIR`).

use std::collections::BTreeMap;

use eng_input::pad::PadState;
use glam::Vec3;
use kit_compare::things::{Flag, Pair};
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
/// runs had each fact true at some time.
fn random(pairs: Vec<Pair>, seeds: std::ops::Range<u64>, updates: usize) -> BTreeMap<String, usize> {
    run(pads::random, pairs, seeds, updates)
}

/// The same with `pad`'s pads.
fn run(pad: fn(u64, usize) -> Vec<PadState>, pairs: Vec<Pair>, seeds: std::ops::Range<u64>, updates: usize) -> BTreeMap<String, usize> {
    let Some(pack) = kit_compare::current_pack() else { return Default::default() };
    run_on(&Ground::things(&pack, pairs).unwrap(), (Vec3::new(0.0, 0.0, 200.0), i16::MIN), true, pad, seeds, updates)
}

/// The same on `ground`, Link starting `at` there: `any` age and hour, or a child by day.
fn run_on(ground: &Ground, at: (Vec3, i16), any: bool, pad: fn(u64, usize) -> Vec<PadState>, seeds: std::ops::Range<u64>, updates: usize) -> BTreeMap<String, usize> {
    let Some(pack) = kit_compare::current_pack() else { return Default::default() };
    let mut left = BTreeMap::new();
    std::thread::scope(|s| {
        let runs: Vec<_> = seeds
            .map(|seed| {
                let pack = &pack;
                s.spawn(move || {
                    let child = !any || seed % 2 == 0;
                    let items = if child { CHILD } else { ADULT }[(seed / 2 % 4) as usize];
                    let start = Start { child, all_items: true, at: Some(at), target: None, items: Some(items), hour: if !any || seed % 4 < 2 { 12 } else { 22 }, strength: None };
                    let (c, d) = kit_compare::run(pack, ground, start, &pad(seed, updates)).unwrap();
                    assert!(d.is_none(), "random {seed}: {}", d.unwrap());
                    c.ever
                })
            })
            .collect();
        for r in runs {
            for f in r.join().unwrap() {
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

/// Some of each are beaten, in one run or another.
fn all_beaten(foes: Vec<Pair>, seeds: std::ops::Range<u64>, updates: usize) {
    all_beaten_with(pads::random, foes, seeds, updates);
}

fn all_beaten_with(pad: fn(u64, usize) -> Vec<PadState>, foes: Vec<Pair>, seeds: std::ops::Range<u64>, updates: usize) {
    if kit_compare::current_pack().is_none() {
        return;
    }
    let ids: Vec<&str> = foes.iter().map(|p| p.id).collect();
    let left = run(pad, foes, seeds, updates);
    for id in ids {
        assert!(left.contains_key(&format!("ground.{id}.beaten")), "{id}: {left:?}");
    }
}

#[test]
fn withered_deku_babas_spring_up() {
    let baba = |id, at| Pair::new("En_Karebaba", 1, id, "enemies/withered_deku_baba", json!({}), at);
    all_beaten(vec![baba("near", [0.0, 0.0, 100.0]), baba("left", [-160.0, 0.0, -40.0]), baba("right", [190.0, 0.0, 20.0])], 1..17, 2000);
}

#[test]
fn deku_babas_rise_and_lunge() {
    let baba = |id, big: bool, at| Pair::new("En_Dekubaba", big.into(), id, if big { "enemies/big_deku_baba" } else { "enemies/deku_baba" }, json!({}), at);
    all_beaten(vec![baba("near", false, [0.0, 0.0, 60.0]), baba("left", false, [-200.0, 0.0, -80.0]), baba("big", true, [300.0, 0.0, -200.0])], 1..17, 2000);
}

/// One that drops in, and a Dinolfos. (What each keeps in its params is nobody else's business.)
#[test]
fn lizalfos_and_dinolfos_fight() {
    if kit_compare::current_pack().is_none() {
        return;
    }
    random(vec![Pair::new("En_Zf", 0xFFFF, "lizalfos", "enemies/lizalfos", json!({ "drops_in": true }), [0.0, 0.0, 0.0]).apart(&["params"])], 1..5, 1500);
    random(vec![Pair::new("En_Zf", 0xFFFE, "dinolfos", "enemies/dinolfos", json!({}), [0.0, 0.0, 0.0]).apart(&["params"])], 1..5, 1500);
}

/// Link behind his shield, sending nuts back where he looks, with a while of `random` in between.
fn behind_a_shield(seed: u64, updates: usize) -> Vec<PadState> {
    let up = pads::parse("s1")[0];
    pads::random(seed, updates).into_iter().enumerate().map(|(i, p)| if i % 500 < 150 + 20 * seed as usize { up } else { p }).collect()
}

/// Its own nut back at it has it out of its leaves, and then a cut beats it.
#[test]
fn mad_scrubs_spit_and_run() {
    let scrub = |id, nuts: i32, at| Pair::new("En_Dekunuts", nuts << 8, id, "enemies/mad_scrub", json!({ "nuts": nuts }), at);
    let ever = run(behind_a_shield, vec![scrub("near", 1, [0.0, 0.0, 0.0]), scrub("left", 3, [-250.0, 0.0, 200.0]), scrub("right", 2, [250.0, 0.0, 300.0])], 1..17, 3000);
    assert!(kit_compare::current_pack().is_none() || ever.contains_key("ground.near.beaten"), "{ever:?}");
}

/// One that talks once its own nut is back at it.
#[test]
fn a_deku_scrub_is_caught() {
    let scrub = Pair::new("En_Hintnuts", 0x1A00, "scrub", "enemies/deku_scrub", json!({ "says": "Don't tell the queen!{EVENT}" }), [0.0, 0.0, -100.0]).text(0x1A);
    all_beaten_with(behind_a_shield, vec![scrub], 1..9, 3000);
}

/// Three to knock out in turn, Link behind his shield targeting one after another; the wrong way
/// round they come back.
#[test]
fn deku_scrubs_have_an_order() {
    let scrub = |id, order: i32, at| {
        // Their places in the kit are the original's 1, 2, 3 whatever the numbers.
        let settings = if order == 3 { json!({ "says": "How did you know our secret?{EVENT}", "order": 9 }) } else { json!({ "order": order }) };
        let p = Pair::new("En_Hintnuts", order | if order == 3 { 0x1A00 } else { 0 }, id, "enemies/deku_scrub", settings, at);
        if order == 3 { p.text(0x1A) } else { p }
    };
    let pad = |_, _| pads::parse(&["n5,s80,n30", &",z6,sz150,n2".repeat(2), &",z6,zu60,n2".repeat(4), ",n400"].concat());
    let ([near, right, left], seeds) = ([[0.0, 0.0, -20.0], [100.0, 0.0, 0.0], [-120.0, 0.0, -60.0]], 1..3);
    all_beaten_with(pad, vec![scrub("first", 1, near), scrub("second", 2, right), scrub("last", 3, left)], seeds.clone(), 0);
    let wrong = run(pad, vec![scrub("first", 1, near), scrub("second", 2, left), scrub("last", 3, right)], seeds, 0);
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Hanging 200 up, the big one and one that only the Lens of Truth shows among them.
#[test]
fn skulltulas_drop() {
    let spider = |id, ty: i32, at| Pair::new("En_St", ty, id, if ty == 1 { "enemies/big_skulltula" } else { "enemies/skulltula" }, json!({ "hidden": ty == 2 }), at);
    all_beaten(vec![spider("near", 0, [0.0, 200.0, 50.0]), spider("big", 1, [250.0, 200.0, 100.0]), spider("hidden", 2, [-250.0, 180.0, 150.0])], 1..17, 3000);
}

/// On the ground: always there, only out at night, and the two that jump out.
#[test]
fn gold_skulltulas_leave_a_token() {
    if kit_compare::current_pack().is_none() {
        return;
    }
    let spider = |n: i32, at| {
        let (id, comes) = [("day", "by_day_too"), ("night", "at_night"), ("ground", "out_of_the_ground"), ("jumping", "jumping_out")][n as usize];
        Pair::new("En_Sw", 0x8000 | n << 13 | 2 << 8 | 1 << n, id, "skulltulas/gold", json!({ "comes": comes }), at).same(Flag::Token(1, 1 << n), "taken")
    };
    let ever = random(vec![spider(0, [0.0, 0.0, 100.0]), spider(1, [-120.0, 0.0, 60.0]), spider(2, [120.0, 0.0, 60.0]), spider(3, [0.0, 0.0, -80.0])], 1..17, 2500);
    for id in ["day", "night", "ground", "jumping"] {
        assert!(ever.contains_key(&format!("ground.{id}.beaten")), "{id}: {ever:?}");
    }
    assert!(ever.keys().any(|f| f.ends_with(".taken")), "{ever:?}");
}

#[test]
fn gohma_eggs_hatch() {
    let egg = |id, hangs: bool, at| Pair::new("En_Goma", if hangs { 8 } else { 6 }, id, "enemies/gohma_egg", json!({ "hangs": hangs }), at);
    if kit_compare::current_pack().is_none() {
        return;
    }
    let left = random(vec![egg("near", false, [0.0, 0.0, 50.0]), egg("left", false, [-150.0, 0.0, 100.0]), egg("above", true, [100.0, 200.0, 100.0])], 1..17, 2500);
    for id in ["near", "left", "above"] {
        assert!(left.contains_key(&format!("ground.{id}.beaten")), "{id}: {left:?}");
    }
}

/// What `kit_convert` calls an actor, compared where it stands.
fn part(actor: &'static str, id: &'static str, prefab: &'static str) -> Pair {
    Pair::new(actor, 0, id, prefab, serde_json::Value::Null, [0.0; 3])
}

/// The Deku Tree's on its climbable wall, Link climbing towards them.
#[test]
fn skullwalltulas_guard_a_wall() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let spider = |id| part("En_Sw", id, "enemies/skullwalltula");
    let at = (Vec3::new(237.0, 480.0, 298.0), 0x1B4E);
    let ground = Ground::original(&pack, "ydan", 0, at, 0, vec![spider("skullwalltula"), spider("skullwalltula_2"), spider("skullwalltula_3")]).unwrap();
    let ever = run_on(&ground, at, false, pads::random, 1..17, 2500);
    assert!(ever.keys().any(|f| f.ends_with(".beaten")), "{ever:?}");
}

/// One in Zora's River, Link on the bank by it.
#[test]
fn octoroks_spit_rocks() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let at = (Vec3::new(-133.0, 160.0, 130.0), i16::MIN);
    let ground = Ground::original(&pack, "spot03", 0, (at.0 + Vec3::new(0.0, 40.0, 20.0), at.1), 0, vec![part("En_Okuta", "octorok", "enemies/octorok"), part("En_Okuta", "octorok_2", "enemies/octorok")]).unwrap();
    // Looking at it he uses what's on C-Left, and what's on C-Down, a boomerang in a few, then his shield.
    let pad = |seed, updates| {
        let look = pads::parse(&[&",n3,z6,zc9,z7".repeat(20)[1..], &",n3,z6,zx9,z7".repeat(20), ",sz200,n4"].concat());
        look.into_iter().chain(pads::random(seed, updates)).take(updates).collect()
    };
    let ever = run_on(&ground, at, false, pad, 1..9, 2500);
    assert!(ever.keys().any(|f| f.ends_with(".beaten")), "{ever:?}");
}
