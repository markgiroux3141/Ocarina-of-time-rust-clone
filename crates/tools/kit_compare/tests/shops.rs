//! The original's shops: the port's own, and the kit's in the places `kit_convert` makes of them, on the
//! same pad input. Skipped without a current pack (`OOT_DATA_DIR`).

use std::thread;

use eng_input::pad::PadState;
use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Covered, Ground, Start, Story, pads};
use kit_world::item::*;
use serde_json::Value;

const NORTH: i32 = -0x8000;
const CHUS: [(u16, &str); 8] = [(3, "sold_3"), (4, "sold_2"), (5, "sold_1"), (6, "sold_8"), (7, "sold_7"), (8, "sold_6"), (9, "sold_5"), (0xA, "sold_4")];

/// Link at `at`, on his way north to the counter of `place`, whose keeper is `who`.
fn shop(place: &str, who: &'static str, at: [f32; 3], child: bool, story: Story, pad: &[PadState]) -> Option<Covered> {
    let pack = kit_compare::current_pack()?;
    let pairs = [("En_Ossan", who), ("En_Tana", "people/shelves"), ("En_GirlA", "people/good")].map(|(a, p)| Pair::new(a, 0, "shopkeeper", p, Value::Null, [0.0; 3]));
    let mut pairs = pairs.to_vec();
    // Here they stand in Link's way.
    pairs[1] = pairs[1].clone().apart(&["mass"]);
    if who == "people/bombchu_shopkeeper" {
        // `ITEMGETINF_03` to `_0A`: each pack is sold once.
        pairs[0] = CHUS.iter().fold(pairs[0].clone(), |p, &(flag, spot)| p.same(Flag::ItemGet(flag), spot));
    }
    let mut ground = Ground::original(&pack, place, if child { 0 } else { 2 }, (Vec3::from(at), NORTH as i16), 0, pairs).unwrap();
    ground.story = story;
    let start = Start { child, all_items: false, at: None, target: None, items: None, hour: 12, strength: None };
    let (c, d) = kit_compare::run(&pack, &ground, start, pad).unwrap();
    assert!(d.is_none(), "{place} {child} {story:?}: {}", d.unwrap());
    Some(c)
}

/// Up to the counter, and past the welcome.
const IN: &str = "n20,u20,n5,a1,n40,a1,n25,";

/// Which spots on the shelves something was bought from.
fn sold(c: &Covered) -> Vec<usize> {
    (1..=8).filter(|n| c.facts.get(&format!("ground.shopkeeper.sold_{n}")).copied().unwrap_or_default() > 0).collect()
}

/// About the shelves with a mind to buy: the stick tapped or held, A, and seldom B, each left to settle.
fn shopping(seed: u64, steps: usize) -> Vec<PadState> {
    let keys = ["l3", "r3", "u3", "d3", "l14", "r14", "a1", "a1", "a1", "a1", "a1", "a1", "a1", "b1"].map(pads::parse);
    let picks = pads::random(seed, steps * 40);
    let which = |i: usize| (picks[i * 40].stick_x as usize ^ (picks[i * 40].stick_y as usize) << 3 ^ picks[i * 40 + 7].stick_x as usize ^ i * 5) % keys.len();
    (0..steps).flat_map(|i| [keys[which(i)].clone(), vec![PadState::default(); 34]].concat()).collect()
}

#[test]
fn the_kokiri_shop() {
    let rich = Story { rupees: Some(99), ..Story::NEW };
    let hurt = Story { rupees: Some(99), health: Some(0x20), items: &[ITEM_DEKU_NUT, ITEM_SLINGSHOT], ..Story::NEW };
    // The shield: to the right shelf, then "Buy", and its words.
    let shield = "r12,n12,a1,n40,a1,n260,a1,n60,a1,n60,a1,n60,a1,n60,b1,n60";
    // The other end of it, up and down, off it and back, and out.
    let about = "r12,n12,r3,n5,u3,n5,l3,n5,d3,n5,l3,n40,l12,n20,l3,n5,u3,n5,d3,n5,l3,n5,r3,n5,a1,n40,b1,n20,a1,n40,d1,n5,a1,n20,r3,n10,r3,n40,d3,n5,a1,n60";
    // Nuts he has and a heart: "Thanks a lot!" But no arrows without a bow.
    let quick = "r12,n12,u3,n6,a1,n40,a1,n30,a1,n30,l12,n30,l12,n30,a1,n40,a1,n30,a1,n30,l3,n5,u3,n5,a1,n40,a1,n30,a1,n30,b1,n60";
    let owner = "a1,n40,a1,n40,a1,n40,a1,n40,b1,n40";
    let runs = [(rich, shield, &[7][..]), (rich, about, &[]), (hurt, quick, &[1, 3]), (rich, owner, &[]), (Story::NEW, shield, &[]), (Story::NEW, quick, &[])];
    thread::scope(|s| {
        for (story, pad, buys) in runs {
            s.spawn(move || {
                let Some(c) = shop("kokiri_shop", "people/kokiri_shopkeeper", [0.0, 0.0, 60.0], true, story, &pads::parse(&format!("{IN}{pad}"))) else { return };
                assert_eq!(sold(&c), buys, "{:x?}", c.texts);
            });
        }
    });
}

#[test]
fn every_shop() {
    let child = Story { rupees: Some(99), health: Some(0x18), items: &[ITEM_BOTTLE_EMPTY, ITEM_SLINGSHOT, ITEM_BOMB_BAG_20], has: &[QUEST_GORON_RUBY], events: &[0x25], ..Story::NEW };
    let adult = Story { items: &[ITEM_BOW, ITEM_BOTTLE_EMPTY, ITEM_BOTTLE_EMPTY, ITEM_ADULTS_WALLET], rupees: Some(200), ..child };
    let shops = [
        ("kokiri_shop", "people/kokiri_shopkeeper", [0.0, 0.0, 60.0]),
        ("drag", "people/potion_shopkeeper", [30.0, 0.0, 70.0]),
        ("night_shop", "people/bombchu_shopkeeper", [0.0, 0.0, 70.0]),
        ("alley_shop", "people/potion_shopkeeper", [40.0, 0.0, 30.0]),
        ("shop1", "people/bazaar_shopkeeper", [-30.0, 0.0, 70.0]),
        ("zoora", "people/zora_shopkeeper", [0.0, 0.0, -80.0]),
        ("golon", "people/goron_shopkeeper", [0.0, 0.0, -80.0]),
    ];
    thread::scope(|s| {
        for (n, (place, who, at)) in shops.into_iter().enumerate() {
            // (The Kakariko potion shop has nobody in it for a child, and the bazaar's keeper says to him what
            // he does to whoever comes in from Kakariko.)
            let grown = ["drag", "shop1"].contains(&place);
            for (k, story) in [child, adult, Story { rupees: Some(40), ..child }].into_iter().enumerate() {
                s.spawn(move || {
                    let pad = [pads::parse(IN.trim_end_matches(',')), shopping((n * 3 + k) as u64, 60)].concat();
                    let c = shop(place, who, at, k != 1 && !grown, story, &pad);
                    println!("{place} {k} {:?} {:x?}", c.as_ref().map(sold), c.map(|c| c.texts.len()));
                });
            }
        }
    });
}
