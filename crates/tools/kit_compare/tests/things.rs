//! The kit's first things do as the port's actors they came from, update by update, with Link at them
//! (docs/engine/ARCHITECTURE.md, section 6). Skipped without a current pack (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Ground, Start, pads};
use serde_json::json;

const START: Start = Start { child: false, all_items: true, at: Some((Vec3::new(0.0, 0.0, 300.0), i16::MIN)), target: None, items: None, hour: 12 };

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
    let plain = Pair::new("En_Door", 0x3F, "door", "doors/plain", json!({}), at);
    let double = Pair::new("En_Door", 0x3F | 1 << 6, "door", "doors/plain", json!({"double": true}), at);
    both_ages(std::slice::from_ref(&plain), "n5,a1,n100,d20,n10");
    both_ages(&[plain.yaw(-0x8000)], "n5,a1,n100");
    let start = Start { at: Some((Vec3::new(-30.0, 0.0, 285.0), i16::MIN)), ..START };
    same(vec![double], start, "n5,a1,n100");
}
