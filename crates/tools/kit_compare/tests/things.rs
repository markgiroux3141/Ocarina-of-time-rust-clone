//! The kit's first things do as the port's actors they came from, update by update, with Link at them
//! (docs/engine/ARCHITECTURE.md, section 6). Skipped without a current pack (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Ground, Start, pads};
use kit_world::item::ITEM_BOTTLE_EMPTY;
use serde_json::json;

const START: Start = Start { child: false, all_items: true, at: Some((Vec3::new(0.0, 0.0, 300.0), i16::MIN)), target: None, items: None, hour: 12, strength: None };

/// Link, facing north from (0, 0, 300), does `pad` among `pairs`. Returns the facts it left.
fn same(pairs: Vec<Pair>, start: Start, pad: &str) -> std::collections::BTreeMap<String, i32> {
    let Some(pack) = kit_compare::current_pack() else { return Default::default() };
    let ground = Ground::things(&pack, pairs).unwrap();
    let (c, d) = kit_compare::run(&pack, &ground, start, &pads::parse(pad)).unwrap();
    assert!(d.is_none(), "{pad}: {}", d.unwrap());
    c.facts
}

fn both_ages(pairs: &[Pair], pad: &str) -> Vec<std::collections::BTreeMap<String, i32>> {
    let run = |child| same(pairs.to_vec(), Start { child, ..START }, pad);
    std::thread::scope(|s| [true, false].map(|c| s.spawn(move || run(c))).map(|h| h.join().unwrap()).to_vec())
}

fn skip() -> bool {
    kit_compare::current_pack().is_none()
}

/// `Obj_Switch`'s params: its type, how it works, flag 5.
fn switch(ty: i32, works: i32, prefab: &'static str, settings: serde_json::Value, at: [f32; 3]) -> Pair {
    Pair::new("Obj_Switch", ty | works << 4 | 5 << 8, "switch", prefab, settings, at).same(Flag::Switch(5), "on")
}

fn opens() -> serde_json::Value {
    json!({ "opens_when": "switch.on" })
}

#[test]
fn a_floor_switch_and_the_gates() {
    if skip() {
        return;
    }
    let step = || switch(0, 0, "switches/floor", json!({}), [0.0, 0.0, 200.0]);
    let at = [0.0, 0.0, -100.0];
    let gates = [
        Pair::new("Bg_Mizu_Shutter", 0x3F << 6 | 5, "gate", "gates/bars_small", opens(), at),
        Pair::new("Bg_Mizu_Shutter", 1 << 12 | 0x3F << 6 | 5, "gate", "gates/bars_large", opens(), at),
        Pair::new("Bg_Hidan_Kousi", 5 << 8, "gate", "gates/fence_slanted", opens(), at),
        Pair::new("Bg_Hidan_Kousi", 5 << 8 | 1, "gate", "gates/fence", opens(), at),
        Pair::new("Bg_Hidan_Kousi", 5 << 8 | 2, "gate", "gates/fence_tall", opens(), at),
    ];
    std::thread::scope(|s| {
        for g in gates {
            s.spawn(move || {
                let facts = same(vec![step(), g], START, "n5,u14,n330,u30");
                assert_eq!(facts.get("ground.switch.on"), Some(&1));
            });
        }
    });
}

#[test]
fn switches_held_and_toggled() {
    if skip() {
        return;
    }
    for f in both_ages(&[switch(0, 2, "switches/floor", json!({"works": "held"}), [0.0, 0.0, 200.0])], "n5,u14,n40,u20,n60") {
        assert_eq!(f.get("ground.switch.on"), Some(&0), "stepped off");
    }
    for f in both_ages(&[switch(0, 1, "switches/floor", json!({"works": "toggle"}), [0.0, 0.0, 200.0])], "n5,u14,n150,u20,n40") {
        assert_eq!(f.get("ground.switch.on"), Some(&1));
    }
}

#[test]
fn a_crystal_is_struck() {
    if skip() {
        return;
    }
    let at = [0.0, 0.0, 250.0];
    for f in both_ages(&[switch(3, 0, "switches/crystal", json!({}), at)], "n5,b1,n150,b1,n40") {
        assert_eq!(f.get("ground.switch.on"), Some(&1));
    }
    for f in both_ages(&[switch(4, 1, "switches/crystal", json!({"works": "toggle", "target": true}), at)], "n5,z8,b1,n150,b1,n150,b1,n40") {
        assert!(f.contains_key("ground.switch.on"));
    }
}

#[test]
fn a_rusty_switch_and_an_eye() {
    if skip() {
        return;
    }
    // ITEM_HAMMER, ITEM_BOW, ITEM_HOOKSHOT.
    let items = Some([0x11, 0x03, 0x0A]);
    let hammer = same(vec![switch(1, 0, "switches/rusty", json!({}), [0.0, 0.0, 250.0])], Start { items, ..START }, "n5,x1,n30,x1,n150");
    assert_eq!(hammer.get("ground.switch.on"), Some(&1));
    let eye = |works: i32, name| switch(2, works, "switches/eye", json!({ "works": name }), [0.0, 50.0, 100.0]);
    let pad = "n5,c1,n30,n20,c1,n160,c1,n40,c1,n160";
    assert_eq!(same(vec![eye(0, "once")], Start { items, ..START }, pad).get("ground.switch.on"), Some(&1));
    assert!(same(vec![eye(1, "toggle")], Start { items, ..START }, pad).contains_key("ground.switch.on"));
}

/// `En_Box`'s params: its type, what's in it, chest flag 3.
fn chest(ty: i32, gi: i32, prefab: &'static str, settings: serde_json::Value, z: f32) -> Pair {
    Pair::new("En_Box", ty << 12 | gi << 5 | 3, "chest", prefab, settings, [0.0, 0.0, z]).yaw(-0x8000).same(Flag::Chest(3), "opened")
}

#[test]
fn chests_are_opened() {
    if skip() {
        return;
    }
    let pad = "n5,u12,n6,a1,n260,a1,n30,a1,n40";
    let all = [
        (true, chest(0, 0x2F, "chests/big", json!({"holds": "hover_boots"}), 200.0)),
        (false, chest(0, 0x2F, "chests/big", json!({"holds": "hover_boots"}), 200.0)),
        (true, chest(5, 0x4D, "chests/small", json!({"holds": "blue_rupee"}), 200.0)),
        (false, chest(5, 0x7C, "chests/small", json!({"holds": "ice_trap"}), 200.0)),
        (false, chest(2, 0x42, "chests/boss", json!({"holds": "small_key"}), 200.0)),
    ];
    std::thread::scope(|s| {
        for (child, c) in all {
            s.spawn(move || {
                let f = same(vec![c.clone()], Start { child, ..START }, pad);
                assert_eq!(f.get("ground.chest.opened"), Some(&1), "{c:?}");
            });
        }
    });
}

#[test]
fn chests_appear() {
    if skip() {
        return;
    }
    let pad = "n5,u14,n300";
    let step = || switch(0, 0, "switches/floor", json!({}), [0.0, 0.0, 200.0]);
    std::thread::scope(|s| {
        for c in [
            chest(11, 0x4D, "chests/big", json!({"holds": "blue_rupee", "appears_when": "switch.on"}), 0.0),
            chest(3, 0x4D, "chests/big", json!({"holds": "blue_rupee", "appears_when": "switch.on", "appears": "falling"}), 0.0),
            chest(8, 0x4D, "chests/small", json!({"holds": "blue_rupee", "appears_when": "switch.on", "appears": "falling"}), 0.0),
        ] {
            let mut c = c.rot_z(5);
            c.at.y = if c.params >> 12 == 11 { 0.0 } else { 150.0 };
            s.spawn(move || assert_eq!(same(vec![step(), c], START, pad).get("ground.switch.on"), Some(&1)));
        }
    });
}

#[test]
fn pots_are_lifted_and_broken() {
    if skip() {
        return;
    }
    let pot = |kind: i32, drop: i32, prefab, settings| Pair::new("Obj_Tsubo", kind << 8 | drop, "pot", prefab, settings, [0.0, 0.0, 250.0]);
    both_ages(&[pot(0, 0x1F, "pots/dungeon", json!({}))], "n5,a1,n40,u10,a1,n60");
    both_ages(&[pot(1, 0x02, "pots/clay", json!({"holds": "red_rupee"}))], "n5,b1,n20,u20,n60");
    both_ages(&[pot(0, 0x0F, "pots/dungeon", json!({"holds": "small_magic_jar"}))], "n5,b1,n20,u20,n60");
}

#[test]
fn a_sign_is_read_and_cut() {
    if skip() {
        return;
    }
    // The post stands north of Link, its board facing him.
    let sign = Pair::new("En_Kanban", 0x50, "sign", "signs/square", json!({"says": "North: the village.\nSouth: not the village."}), [0.0, 0.0, 250.0]).text(0x350);
    both_ages(std::slice::from_ref(&sign), "n5,a1,n60,a1,n40,a1,n20");
    both_ages(&[sign], "n5,b1,n30,b1,n60");
}

#[test]
fn doors_are_opened() {
    if skip() {
        return;
    }
    let at = [0.0, 0.0, 250.0];
    let plain = Pair::new("En_Door", 0x3F, "door", "doors/field", json!({}), at);
    let double = Pair::new("En_Door", 0x3F | 1 << 6, "door", "doors/field", json!({"double": true}), at);
    both_ages(std::slice::from_ref(&plain), "n5,a1,n100,d20,n10");
    both_ages(&[plain.yaw(-0x8000)], "n5,a1,n100");
    let start = Start { at: Some((Vec3::new(-30.0, 0.0, 285.0), i16::MIN)), ..START };
    same(vec![double], start, "n5,a1,n100");
}

/// Bushes and grass: `En_Kusa`'s type, its bugs (0x10) and its drop table.
#[test]
fn bushes_are_cut_and_pulled_up() {
    if skip() {
        return;
    }
    let at = [0.0, 0.0, 250.0];
    let bush = |params, settings| Pair::new("En_Kusa", params, "bush", "plants/bush", settings, at);
    let grass = |params, settings| Pair::new("En_Kusa", params, "bush", "plants/grass", settings, at);
    // Cut; then lifted, thrown, and waited for.
    let (cut, lift) = ("n5,b1,n60,u10,n150", "n5,a1,n40,u10,a1,n60,n200");
    std::thread::scope(|s| {
        for p in [
            bush(0x0000, json!({"drops": "mix_rupees"})),
            bush(0x0010, json!({"drops": "mix_rupees", "bugs": true})),
            bush(0x0200, json!({})),
            bush(0x0700, json!({"drops": "mix_adult"})),
            grass(0x0001, json!({})),
            grass(0x0011, json!({"bugs": true})),
            grass(0x0402, json!({"drops": "mix_bombs", "grows_back": false})),
        ] {
            for pad in [cut, lift] {
                let p = p.clone();
                s.spawn(move || both_ages(&[p], pad));
            }
        }
    });
}

#[test]
fn rocks_are_lifted_and_broken() {
    if skip() {
        return;
    }
    let small = |params, settings| Pair::new("En_Ishi", params, "rock", "rocks/small", settings, [0.0, 0.0, 250.0]);
    let lift = "n5,a1,n40,u10,a1,n60";
    both_ages(&[small(0x0200, json!({}))], lift);
    both_ages(&[small(0x0010, json!({"drops": "mix_rupees", "bugs": true}))], lift);
    both_ages(&[small(0x0320, json!({"drops": "mix_nuts", "floats": true}))], "n5,b1,n40,b1,n40");
    // The hammer.
    let start = Start { items: Some([0x11, 0x03, 0x0A]), ..START };
    same(vec![small(0x0200, json!({}))], start, "n5,x1,n30,x1,n60");
    // Flag 5: its low two bits at 6, the rest at 12.
    let silver = Pair::new("En_Ishi", 1 | 1 << 6 | 1 << 12, "rock", "rocks/silver", json!({}), [0.0, 0.0, 200.0]).same(Flag::Switch(5), "thrown");
    let f = same(vec![silver], Start { strength: Some(2), ..START }, "n5,u12,n10,a1,n160,a1,n80");
    assert_eq!(f.get("ground.rock.thrown"), Some(&1));
}

#[test]
fn plants_that_only_stand_there() {
    if skip() {
        return;
    }
    let of = |n: i32, id, prefab, x: f32| Pair::new("Obj_Hana", n, id, prefab, json!({}), [x, 0.0, 200.0]);
    both_ages(&[of(0, "flower", "plants/flower", -40.0), of(1, "rock", "rocks/still", 0.0), of(2, "bush", "plants/still_bush", 40.0)], "n5,u40,n10,r20,u20");
    let stump = Pair::new("En_A_Obj", 8, "stump", "plants/stump", json!({}), [0.0, 0.0, 150.0]);
    let tuft = Pair::new("En_A_Obj", 7, "tuft", "plants/tuft", json!({}), [60.0, 0.0, 150.0]);
    both_ages(&[stump, tuft], "n5,u40,n10,r20,u20");
}

#[test]
fn groups_come_and_go() {
    if skip() {
        return;
    }
    let of = |params, prefab, drops: &str| Pair::new("Obj_Mure2", params, "group", prefab, json!({ "drops": drops }), [0.0, 0.0, 200.0]);
    let far = Start { at: Some((Vec3::new(0.0, 0.0, 950.0), i16::MIN)), ..START };
    std::thread::scope(|s| {
        for (p, start) in [
            (of(0x0000, "plants/bush_ring", "mix_rupees"), START),
            (of(0x0701, "plants/bush_patch", "mix_adult"), START),
            (of(0x0202, "rocks/ring", "mix_child"), START),
            (of(0x0202, "rocks/ring", "mix_child"), far),
        ] {
            s.spawn(move || same(vec![p], start, "n5,b1,n20,u20,b1,n20,a1,n40,u10,a1,n60"));
        }
    });
}

#[test]
fn what_lies_there_is_picked_up() {
    if skip() {
        return;
    }
    let pad = "n5,u25,n60,u30,n60";
    let at = [0.0, 0.0, 200.0];
    std::thread::scope(|s| {
        for (n, prefab) in [(0, "pickups/rupee_tower"), (1, "pickups/rupee_row"), (2, "pickups/rupee_ring")] {
            s.spawn(move || both_ages(&[Pair::new("Obj_Mure3", n << 13 | 0x3F, "rupees", prefab, json!({}), at)], pad));
        }
        for (n, is) in [(0x01, "blue_rupee"), (0x03, "recovery_heart"), (0x06, "heart_piece"), (0x11, "small_key"), (0x0F, "small_magic_jar"), (0x12, "fairy")] {
            s.spawn(move || {
                let one = Pair::new("En_Item00", 7 << 8 | n, "one", "pickups/one", json!({ "is": is }), at).same(Flag::Collectible(7), "taken");
                both_ages(&[one], "n5,u25,n60,a1,n30,a1,n60");
            });
        }
    });
}

#[test]
fn signposts_are_read() {
    if skip() {
        return;
    }
    let sign = |n: i32, prefab| Pair::new("En_A_Obj", 0x50 << 8 | n, "sign", prefab, json!({"says": "North: the village."}), [0.0, 0.0, 240.0]).text(0x350);
    let pad = "n5,a1,n60,a1,n40,a1,n20";
    both_ages(&[sign(9, "signs/post")], pad);
    both_ages(&[sign(0xA, "signs/arrow")], pad);
    both_ages(&[sign(9, "signs/post").yaw(-0x8000)], pad);
    both_ages(&[sign(0xA, "signs/arrow").yaw(-0x8000)], pad);
}

/// `En_Wonder_Item`'s params: its mode, what it drops, flag 5.
fn spot(mode: i32, drop: i32, prefab: &'static str, settings: serde_json::Value, at: [f32; 3]) -> Pair {
    Pair::new("En_Wonder_Item", mode << 11 | drop << 6 | 5, "spot", prefab, settings, at).same(Flag::Switch(5), "found")
}

#[test]
fn hidden_things_are_found() {
    if skip() {
        return;
    }
    let at = [0.0, 0.0, 150.0];
    let found = |p: Pair, start, pad: &str| assert_eq!(same(vec![p], start, pad).get("ground.spot.found"), Some(&1), "{pad}");
    found(spot(2, 8, "spots/walked_to", json!({"drops": "green_rupee"}), at), START, "n5,u25,n60");
    found(spot(2, 4, "spots/walked_to", json!({"drops": "recovery_heart", "how_many": 3}), at).rot_z(3), START, "n5,u25,n60");
    found(spot(2, 0xB, "spots/walked_to", json!({"drops": "fairy"}), at), START, "n5,u25,n60");
    found(spot(2, 0xC, "spots/walked_to", json!({"drops": "mix_rupees"}), at), START, "n5,u25,n60");
    found(spot(7, 0, "spots/walked_to", json!({}), at), START, "n5,u25,n60");
    found(spot(9, 9, "spots/walked_to", json!({"drops": "blue_rupee", "rolling": true}), [0.0, 0.0, 130.0]), START, "n5,u10,ua1,u30,n60");
    let items = Start { items: Some([0x11, 0x03, 0x0A]), ..START };
    let struck = |by: i16, name, at| spot(3, 0xA, "spots/struck", json!({"drops": "red_rupee", "by": name}), at).rot_z(by);
    found(struck(0, "sword", [0.0, 20.0, 250.0]), items, "n5,b1,n40,u15,n60");
    found(struck(1, "arrow", [0.0, 20.0, 250.0]), items, "n5,c1,n30,n20,c1,n60");
    found(struck(2, "hammer", [0.0, 0.0, 250.0]), items, "n5,x1,n30,x1,n60");
}

#[test]
fn a_trail_is_followed() {
    if skip() {
        return;
    }
    let points = [[0.0, 0.0, 250.0], [0.0, 0.0, 120.0], [0.0, 0.0, 0.0]];
    let trail = |mode, rot_z: i16, settings| spot(mode, 9, "spots/trail", settings, [40.0, 0.0, 0.0]).path(&points).rot_z(rot_z);
    let free = same(vec![trail(0, 3, json!({"points": "spot", "drops": "blue_rupee"}))], START, "n5,u60,n40");
    let ordered = same(vec![trail(5, 23, json!({"points": "spot", "drops": "blue_rupee", "in_order": true, "time": 6}))], START, "n5,u60,n40");
    let slow = same(vec![trail(0, 3, json!({"points": "spot", "drops": "blue_rupee"}))], START, "n5,u10,n100,u60,n40");
    assert_eq!([free, ordered, slow].map(|f| f.get("ground.spot.found").copied()), [Some(1), Some(1), None]);
}

#[test]
fn hidden_words_are_read() {
    if skip() {
        return;
    }
    // Facing Link; `rot.z` 3 is 120 further, noticed from 100.
    let words = |mode: i32, flag: i32, settings| Pair::new("En_Wonder_Talk2", mode << 14 | 0xF0 << 6 | flag, "words", "spots/to_read", settings, [0.0, 0.0, 200.0]).rot_z(3).text(0x2F0);
    let settings = |more: serde_json::Value| {
        let mut j = json!({"says": "Something's carved here.", "within": 160, "noticed_from": 100});
        j.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        j
    };
    let pad = "n5,a1,n60,a1,n60,a1,n60,d20,n40,u30,n60,a1,n40";
    both_ages(&[words(0, 0x3F, settings(json!({})))], pad);
    let once = both_ages(&[words(0, 5, settings(json!({"once": true}))).same(Flag::Switch(5), "read")], pad);
    assert!(once.iter().all(|f| f.get("ground.words.read") == Some(&1)));
    both_ages(&[words(1, 0x3F, settings(json!({"by_itself": true})))], pad);
    both_ages(&[words(1, 5, settings(json!({"by_itself": true, "once": true}))).same(Flag::Switch(5), "read")], pad);
    let target = Pair::new("En_Wonder_Talk2", 0xFFFF, "target", "spots/to_target", json!({"noticed_from": 170}), [0.0, 0.0, 200.0]).rot_z(21);
    both_ages(&[target], "n5,z30,n20,z20,u20,n20");
}

#[test]
fn a_boulder_rolls() {
    if skip() {
        return;
    }
    let of = |params: i32, settings| Pair::new("En_Goroiwa", params, "boulder", "traps/boulder", settings, [0.0, 0.0, 0.0]);
    let round = [[0.0, 0.0, -300.0], [0.0, 0.0, 300.0], [300.0, 0.0, 300.0], [300.0, 0.0, -300.0], [0.0, 0.0, -300.0]];
    let climb = [[0.0, 0.0, -200.0], [0.0, 60.0, 0.0], [0.0, 200.0, 0.0], [0.0, 200.0, 100.0], [0.0, 60.0, 100.0], [0.0, 60.0, 400.0]];
    std::thread::scope(|s| {
        for p in [
            of(0x0C00, json!({"rolls": "boulder"})).rot_z(1).path(&round),
            of(0x0D00, json!({"rolls": "boulder", "at_the_end": "breaks"})).rot_z(1).path(&round[..2]),
            of(0x0F00, json!({"rolls": "boulder", "at_the_end": "turns_back", "relentless": true})).path(&round[..3]),
            of(0x0000, json!({"rolls": "boulder", "climbs": true})).rot_z(1).path(&climb),
            of(0x0000, json!({"rolls": "boulder", "climbs": true, "relentless": true})).path(&climb),
        ] {
            s.spawn(move || both_ages(&[p], "n400"));
        }
    });
}

#[test]
fn a_gossip_stone_answers() {
    if skip() {
        return;
    }
    let stone = || Pair::new("En_Gs", 5 << 8 | 0x1E, "stone", "stones/gossip", json!({"remembered": true}), [0.0, 0.0, 240.0]).same(Flag::Switch(5), "gave_a_fairy");
    both_ages(&[stone()], "n5,a1,n60,a1,n40");
    both_ages(&[stone()], "n5,b1,n120,a1,n40");
    let items = Start { items: Some([0x11, 0x02, 0x0A]), ..START };
    same(vec![stone()], items, "n5,x1,n30,x1,n300");
}

#[test]
fn places_make_sounds() {
    if skip() {
        return;
    }
    let sound = |params: i32, prefab, settings| Pair::new("En_River_Sound", params, "sound", prefab, settings, [100.0, 0.0, 0.0]);
    let pad = "n5,u40,n20";
    same(vec![sound(0x01, "sounds/here", json!({}))], START, pad);
    same(vec![sound(0x0E, "sounds/everywhere", json!({}))], START, pad);
    same(vec![sound(0x0D, "sounds/music_nearby", json!({}))], START, pad);
    same(vec![sound(0x00, "sounds/river", json!({"along": "sound"})).path(&[[-300.0, 0.0, 100.0], [100.0, 0.0, 0.0], [300.0, 0.0, -300.0]])], START, pad);
}

#[test]
fn lights_drift_in_the_air() {
    if skip() {
        return;
    }
    let lights = || vec![Pair::new("Object_Kankyo", 0, "lights", "air/fairies", json!({}), [0.0; 3])];
    same(lights(), START, "n5,u40,n350,u20,n20");
}

#[test]
fn a_floor_web_bounces_and_burns() {
    if skip() {
        return;
    }
    let web = |at| Pair::new("Bg_Ydan_Sp", 0x3F << 6 | 5, "web", "webs/floor", json!({}), at).same(Flag::Switch(5), "gone");
    // Walked over, 30 up, and jumped off.
    for f in both_ages(&[web([0.0, 10.0, 200.0])], "n5,u60,n60,u20,n60") {
        assert_ne!(f.get("ground.web.gone"), Some(&1));
    }
    // From a long way up onto its middle.
    let fall = Start { at: Some((Vec3::new(0.0, 1200.0, 0.0), 0)), ..START };
    assert_eq!(same(vec![web([0.0, 200.0, 0.0])], fall, "n160").get("ground.web.gone"), Some(&1));
    let near = Start { at: Some((Vec3::new(0.0, 700.0, 0.0), 0)), ..START };
    assert_eq!(same(vec![web([0.0, 200.0, 0.0])], near, "n160").get("ground.web.gone"), None);
    // Din's Fire.
    let magic = Start { items: Some([0x05, 0x03, 0x0A]), ..START };
    assert_eq!(same(vec![web([0.0, 10.0, 150.0])], magic, "n5,x1,n160").get("ground.web.gone"), Some(&1));
}

#[test]
fn a_web_in_a_doorway_burns() {
    if skip() {
        return;
    }
    let web = |params: i32, settings, at: [f32; 3]| Pair::new("Bg_Ydan_Sp", 1 << 12 | params, "web", "webs/wall", settings, at).same(Flag::Switch(6), "gone");
    let magic = Start { items: Some([0x05, 0x03, 0x0A]), ..START };
    assert_eq!(same(vec![web(0x3F << 6 | 6, json!({}), [0.0, 0.0, 200.0])], magic, "n5,u20,n5,x1,n160,u40").get("ground.web.gone"), Some(&1));
    // By a switch.
    let step = switch(0, 0, "switches/floor", json!({}), [0.0, 0.0, 200.0]);
    let f = same(vec![step, web(5 << 6 | 6, json!({"burns_when": "switch.on"}), [0.0, 0.0, -150.0]).yaw(0x2000)], START, "n5,u14,n200");
    assert_eq!(f.get("ground.web.gone"), Some(&1));
}

#[test]
fn a_log_with_spikes_knocks_link_down() {
    if skip() {
        return;
    }
    both_ages(&[Pair::new("Bg_Ydan_Maruta", 0xFF, "log", "traps/spiked_log", json!({}), [0.0, 20.0, 150.0])], "n5,u40,n120");
}

#[test]
fn a_ladder_is_shot_down() {
    if skip() {
        return;
    }
    let ladder = |settings| Pair::new("Bg_Ydan_Maruta", 1 << 8 | 5, "ladder", "ladders/falling", settings, [0.0, 280.0, -100.0]).same(Flag::Switch(5), "down");
    // It isn't shot here: from below it's out of the aim's way. Then as its flag has it from the start.
    both_ages(&[ladder(json!({}))], "n5,u40,n40");
    let low = Pair::new("Bg_Ydan_Maruta", 1 << 8 | 5, "ladder", "ladders/falling", json!({}), [0.0, 0.0, 100.0]).same(Flag::Switch(5), "down");
    let sling = Start { items: Some([0x06, 0x03, 0x0A]), child: true, ..START };
    assert_eq!(same(vec![low], sling, "n5,x1,n30,x10,n160").get("ground.ladder.down"), Some(&1));
}

#[test]
fn a_platform_falls_under_link() {
    if skip() {
        return;
    }
    let lift = |params: i32, prefab, settings| Pair::new("Obj_Lift", params | 5 << 2, "lift", prefab, settings, [0.0, 300.0, 0.0]).same(Flag::Switch(5), "broken");
    let on = Start { at: Some((Vec3::new(0.0, 310.0, 0.0), 0)), ..START };
    std::thread::scope(|s| {
        for l in [
            lift(0, "platforms/collapsing", json!({})),
            lift(3 << 8, "platforms/collapsing", json!({"holds": 1.5})),
            lift(2, "platforms/collapsing_small", json!({})),
            lift(7 << 8, "platforms/collapsing", json!({"holds": 6, "shakes": false})),
        ] {
            s.spawn(move || assert_eq!(same(vec![l], on, "n260").get("ground.lift.broken"), Some(&1)));
        }
    });
}

#[test]
fn blocks_are_pushed_and_pulled() {
    if skip() {
        return;
    }
    let block = |size: i32, prefab| Pair::new("Obj_Oshihiki", 0xFFC0 | size, "block", prefab, json!({"color": "#000000"}), [0.0, 0.0, 200.0]);
    std::thread::scope(|s| {
        for (n, prefab, strength) in [(0, "blocks/small", 0), (1, "blocks/medium", 0), (2, "blocks/large", 0), (2, "blocks/large", 1), (3, "blocks/huge", 1), (3, "blocks/huge", 2)] {
            s.spawn(move || {
                for child in [true, false] {
                    same(vec![block(n, prefab)], Start { child, strength: Some(strength), ..START }, "n5,u20,n5,a1,ua100,n20,a1,da60,n40");
                }
            });
        }
    });
}

#[test]
fn a_block_holds_a_switch_down() {
    if skip() {
        return;
    }
    let held = || switch(0, 2, "switches/floor", json!({"works": "held"}), [0.0, 0.0, 200.0]);
    let block = |flag: i32, settings| Pair::new("Obj_Oshihiki", flag << 8 | 0xC0, "block", "blocks/small", settings, [0.0, 40.0, 200.0]).apart(&[kit_compare::DRAWN]);
    // It lands on it, and Link pulls: off it comes, unless it stays.
    let pad = "n100,u11,n3,a1,da200,n40";
    let on = |f: std::collections::BTreeMap<String, i32>| f.get("ground.switch.on").copied();
    assert_eq!(on(same(vec![held(), block(0xFF, json!({}))], START, pad)), Some(0));
    assert_eq!(on(same(vec![held(), block(5, json!({"stays_on_switch": true}))], START, pad)), Some(1));
}

#[test]
fn walls_are_bombed() {
    if skip() {
        return;
    }
    let hammer = Start { items: Some([0x11, 0x02, 0x0A]), ..START };
    let wall = |params: i32, prefab, settings, at| Pair::new("Bg_Breakwall", params | 5, "wall", prefab, settings, at).same(Flag::Switch(5), "broken");
    let front = [0.0, 0.0, 240.0];
    for w in [wall(1 << 13, "walls/bombable", json!({}), front), wall(1 << 13 | 1 << 15, "walls/bombable", json!({"chime": true}), front)] {
        let f = same(vec![w], hammer, "n5,x1,n30,x1,n200");
        assert_eq!(f.get("ground.wall.broken"), Some(&1));
    }
    let floor = same(vec![wall(2 << 13, "walls/bombable_floor", json!({}), [0.0, 0.0, 250.0])], hammer, "n5,x1,n30,x1,n200");
    assert_eq!(floor.get("ground.wall.broken"), Some(&1));
}

#[test]
fn navi_speaks_up() {
    if skip() {
        return;
    }
    let at = [0.0, 0.0, 150.0];
    // (0x1F0 isn't one of the original's.)
    let calls = |params: i32, settings: serde_json::Value| {
        let mut j = json!({"says": "Hey! Look at this!"});
        j.as_object_mut().unwrap().extend(settings.as_object().unwrap().clone());
        Pair::new("Elf_Msg", params | 5 << 8 | 0xF0, "navi", "spots/navi_calls", j, at).text(0x1F0).same(Flag::Switch(5), "said")
    };
    let pad = "n5,u25,n80,a1,n60,a1,n60";
    for p in [calls(0, json!({})), calls(1 << 14, json!({"square": true}))] {
        assert!(both_ages(&[p], pad).iter().all(|f| f.get("ground.navi.said") == Some(&1)));
    }
    both_ages(&[calls(1 << 15, json!({"hint": true}))], pad);
    let ask = |rot_z: i16, settings| Pair::new("Elf_Msg2", 5 << 8 | 0xF0, "navi", "spots/to_ask_navi", settings, at).rot_z(rot_z).text(0x1F0).same(Flag::Switch(5), "said");
    both_ages(&[ask(0, json!({"says": "It's a wall."}))], "n5,z60,n20,z20,u20,n20");
    both_ages(&[ask(1, json!({"says": "It's a wall.", "again": true}))], "n5,z60,n20,z20,u20,n20");
}

/// Played its song by a Link with an empty bottle, by one behind it, and by one with nothing to put milk in.
#[test]
fn a_cow_gives_milk_for_its_song() {
    if skip() {
        return;
    }
    let cow = |id, at| Pair::new("En_Cow", 0, id, "animals/cow", json!({}), at);
    let pad = "n120,a1,n40,a1,n60,a1,n60,a1,n60,a1,n60,a1,n60";
    let play = |all_items, z, yaw| Start { all_items, at: Some((Vec3::new(0.0, 0.0, z), yaw)), ..START };
    let milked = |start: Start| {
        let pack = kit_compare::current_pack().unwrap();
        let mut ground = Ground::things(&pack, vec![cow("cow", [0.0, 0.0, 200.0]), cow("other", [200.0, 0.0, 200.0])]).unwrap();
        ground.epona = Some(20);
        ground.story.items = if start.all_items { &[ITEM_BOTTLE_EMPTY] } else { &[] };
        let (c, d) = kit_compare::run(&pack, &ground, start, &pads::parse(pad)).unwrap();
        assert!(d.is_none(), "{}", d.unwrap());
        (c.facts.get("ground.cow.milked").copied().unwrap_or(0), c.texts.iter().map(|t| t.0).collect::<Vec<_>>())
    };
    std::thread::scope(|s| {
        for (all_items, z, yaw, says) in [(true, 290.0, i16::MIN, Some(0x2007)), (true, 110.0, 0, None), (false, 290.0, i16::MIN, Some(0x2013))] {
            s.spawn(move || {
                let (gave, texts) = milked(play(all_items, z, yaw));
                assert!(gave == (says == Some(0x2007)) as i32 && says.is_none_or(|t| texts.contains(&t)) && (says.is_some() || !texts.contains(&0x2006)), "{gave} {texts:x?}");
            });
        }
    });
}
