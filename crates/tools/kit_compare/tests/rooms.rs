//! What joins a place's rooms: the kit's doors and passages do as the port's, in the original's own
//! places, and Link comes out in the other room. Skipped without a current pack (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{DRAWN, Covered, Ground, Start, pads};
use serde_json::{Value, json};

const START: Start = Start { child: true, all_items: true, at: None, target: None, items: None, hour: 12, strength: None };

/// Link's first spawn in the original's place `file`: where, which way, and in which of how many rooms.
fn entry(file: &str) -> Option<(Vec3, i16, u8, u8)> {
    let p = oot_game::pack::GamePack::open(&kit_compare::current_pack()?).unwrap();
    let s = p.scene(&format!("{file}_scene")).unwrap();
    let l = &s.layers[0];
    let e = l.entrances[0];
    let a = &l.spawns[e.spawn as usize];
    Some((Vec3::from(a.pos.map(f32::from)), a.rot[1], e.room, l.rooms.len() as u8))
}

/// `pairs` in `file`, each so far ahead of Link and up, facing him, and between his room and another if
/// it's between two: he does `pad`.
fn among(file: &str, start: Start, pairs: Vec<(Pair, f32, f32)>, pad: &str) -> Option<Covered> {
    let pack = kit_compare::current_pack()?;
    let (at, yaw, room, rooms) = entry(file)?;
    let r = eng_math::binang_to_rad(yaw);
    let place = |(p, ahead, up): (Pair, f32, f32)| {
        // `between(0, 1)`: the other room behind it, his before it.
        let rooms = p.rooms.map(|b| b.map(|n| if n == 1 { room } else { (room + 1) % rooms }));
        Pair { at: (at + Vec3::new(r.sin() * ahead, up, r.cos() * ahead)).round(), yaw: p.yaw.wrapping_add(yaw).wrapping_add(i16::MIN), rooms, ..p }
    };
    let pairs = pairs.into_iter().map(place).collect();
    let ground = Ground::original(&pack, file, 0, (at, yaw), room, pairs).unwrap();
    let (c, d) = kit_compare::run(&pack, &ground, start, &pads::parse(pad)).unwrap();
    assert!(d.is_none(), "{file}, {pad}: {}", d.unwrap());
    Some(c)
}

fn link(actor: &'static str, params: i32, prefab: &'static str, settings: Value) -> Pair {
    Pair::new(actor, params, "link", prefab, settings, [0.0; 3]).between(0, 1)
}

/// `Obj_Switch`: one to step on, or that's on while he does, with switch flag 5.
fn step(works: i32, name: &str) -> Pair {
    Pair::new("Obj_Switch", works << 4 | 5 << 8, "switch", "switches/floor", json!({ "works": name }), [0.0; 3]).same(Flag::Switch(5), "on")
}

#[test]
fn passages_lead_to_the_next_room() {
    let all: [(&str, i32, &'static str, Value, f32, f32, &str); 8] = [
        ("spot04", 4, "passages/open", json!({}), 200.0, 0.0, "u40,n30,d40,n20"),
        ("spot04", 6, "passages/open", json!({"width": 200}), 200.0, 0.0, "u40,n30,d40,n20"),
        ("spot04", 0, "passages/dark", json!({}), 250.0, 0.0, "u50,n30,d60,n20"),
        ("jyasinzou", 0, "passages/dark", json!({"close": true}), 150.0, 0.0, "u40,n30,d40,n20"),
        ("spot04", 2, "passages/shaft", json!({}), 150.0, -120.0, "u40,n20"),
        ("spot04", 5, "passages/shaft_dark", json!({}), 150.0, -120.0, "u40,n20"),
        ("spot04", 1, "passages/pit", json!({}), 600.0, 0.0, "u40,n20,u40,n40"),
        ("ydan", 3, "passages/blackout", json!({"works_when": "switch.on"}), 300.0, 0.0, "u15,n150,u40,n20,d40,n20"),
    ];
    std::thread::scope(|s| {
        for (file, ty, prefab, settings, ahead, up, pad) in all {
            s.spawn(move || {
                let mut p = link("En_Holl", ty << 6 | 5, prefab, settings);
                if ty == 1 {
                    // It leads to the room before it.
                    p = p.between(1, 0);
                }
                let mut pairs = vec![(p, ahead, up)];
                if ty == 3 {
                    pairs.push((step(0, "once"), 60.0, 0.0));
                }
                let Some(c) = among(file, START, pairs, pad) else { return };
                assert_eq!(c.rooms.len(), 2, "{prefab}: {:?}", c.rooms);
            });
        }
    });
}

/// Each of `all` on a thread of its own, six at a time.
fn each<T: Sync>(all: &[T], f: impl Fn(&T) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                while let Some(x) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    f(x);
                }
            });
        }
    });
}

#[test]
fn sliding_doors_lead_to_the_next_room() {
    let all = [
        ("Bmori1", "sliding_doors/plain"),
        ("ydan", "sliding_doors/deku_tree"),
        ("ddan", "sliding_doors/cavern"),
        ("bdan", "sliding_doors/belly"),
        ("ice_doukutu", "sliding_doors/ice"),
        ("HIDAN", "sliding_doors/fire"),
        // (In its own temple Link starts under water.)
        ("ydan", "sliding_doors/water"),
        ("HAKAdan", "sliding_doors/shadow"),
        ("jyasinzou", "sliding_doors/spirit"),
        ("hakaana_ouke", "sliding_doors/tomb"),
        ("men", "sliding_doors/training"),
        ("ganontika", "sliding_doors/castle"),
        ("ganon", "sliding_doors/tower"),
    ];
    each(&all, |&(file, prefab)| {
        // The living door hangs from its middle.
        let up = if file == "bdan" { 80.0 } else { 0.0 };
        let p = link("Door_Shutter", 0x3F, prefab, json!({}));
        // (In another place it looks as that one's do.)
        let p = if prefab == "sliding_doors/water" { p.apart(&[DRAWN]) } else { p };
        let Some(c) = among(file, START, vec![(p, 45.0, up)], "n5,a1,n120,d10,n10") else { return };
        assert_eq!(c.rooms.len(), 2, "{file}: {:?}", c.actions);
    });
}

#[test]
fn sliding_doors_are_barred_and_locked() {
    // From its front: a switch of flag 5 unbars it, or Link standing on one. He has every key.
    let step_first = |works: i32, name, pad| (vec![(link("Door_Shutter", 2 << 6 | 5, "sliding_doors/deku_tree", json!({"opens_when": "switch.on"})), 110.0, 0.0), (step(works, name), 40.0, 0.0)], pad);
    let one = |ty: i32, prefab, settings| (vec![(link("Door_Shutter", ty << 6 | 5, prefab, settings), 45.0, 0.0)], "n5,a1,n150");
    let all = [
        ("ydan", true, step_first(0, "once", "n5,u12,n200,u10,n8,a1,n150")),
        ("ydan", false, step_first(2, "held", "n5,u12,n200,u10,n8,a1,n60")),
        ("ydan", false, one(2, "sliding_doors/deku_tree", json!({"opens_when": "adult"}))),
        ("ydan", false, one(3, "sliding_doors/deku_tree", json!({"one_way": true}))),
        ("ydan", true, one(11, "sliding_doors/deku_tree", json!({"needs_key": true}))),
        ("Bmori1", true, one(5, "sliding_doors/boss", json!({"sign": "forest"}))),
    ];
    each(&all, |(file, opens, (pairs, pad))| {
        let Some(c) = among(file, START, pairs.clone(), pad) else { return };
        assert_eq!(c.rooms.len(), 1 + *opens as usize, "{:?}: {:?}", pairs[0].0.settings, c.facts);
    });
    // From behind, the bars and the lock on its front aren't there; the boss's opens only from its front.
    let behind = [
        ("ydan", 2, 2, "sliding_doors/deku_tree", json!({"opens_when": "adult"})),
        ("ydan", 2, 3, "sliding_doors/deku_tree", json!({"one_way": true})),
        ("Bmori1", 1, 5, "sliding_doors/boss", json!({"sign": "forest"})),
    ];
    each(&behind, |(file, rooms, ty, prefab, settings)| {
        let p = link("Door_Shutter", ty << 6 | 5, prefab, settings.clone()).between(1, 0).yaw(-0x8000);
        let Some(c) = among(file, START, vec![(p, 45.0, 0.0)], "n5,a1,n150") else { return };
        assert_eq!(c.rooms.len(), *rooms, "{prefab} {settings}");
    });
}
