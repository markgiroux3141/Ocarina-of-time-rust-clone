//! The original's people where it has them: the port's own, and the kit's in the place `kit_convert`
//! makes of theirs, on the same pad input. Skipped without a current pack (`OOT_DATA_DIR`).

use std::collections::BTreeSet;
use std::thread;

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Ground, Start, Story, pads};
use kit_world::item::{ITEM_OCARINA_FAIRY, QUEST_SONG_SARIA, QUEST_KOKIRI_EMERALD, QUEST_MEDALLION_FOREST};
use eng_input::pad::PadState;
use serde_json::Value;

const BEFORE: Story = Story::NEW;
const EMERALD: Story = Story { has: &[QUEST_KOKIRI_EMERALD], ..Story::NEW };
const LETTER: Story = Story { has: &[QUEST_KOKIRI_EMERALD], letter: true, ..Story::NEW };
const SAVED: Story = Story { has: &[QUEST_KOKIRI_EMERALD, QUEST_MEDALLION_FOREST], letter: true, ..Story::NEW };

fn kokiri() -> Vec<Pair> {
    ["people/kokiri_boy", "people/kokiri_girl", "people/fado"].map(|p| Pair::new("En_Ko", 0, "a_kokiri", p, Value::Null, [0.0; 3]).rot_z(1)).to_vec()
}

/// Link, a `child` or not, at `at` facing `yaw` in the original's `place`, at noon.
fn at(place: &str, (at, yaw): ([f32; 3], i32), child: bool, story: Story, pad: &[PadState]) -> Option<kit_compare::Covered> {
    let pack = kit_compare::current_pack()?;
    // The one who guards the way starts at it in the original, and is moved to where he stands once
    // Link has the emerald.
    // And one brother is turned by his `rot.z` of 1, which says when he's there.
    let but = match (place, child, story.has) {
        ("spot04", true, [_, ..]) => Some((3, "guard_boy_2")),
        ("kokiri_home", false, [_]) => Some((0xFF07u16 as i16, "brother_of_icons_4")),
        _ => None,
    };
    stand(&pack, place, (at, yaw, 0), child, story, kokiri(), but, pad)
}

/// Link at a place and facing a way in a room.
type Stands = ([f32; 3], i32, u8);

#[allow(clippy::too_many_arguments)]
fn stand(pack: &std::path::Path, place: &str, (at, yaw, room): Stands, child: bool, story: Story, who: Vec<Pair>, but: Option<(i16, &str)>, pad: &[PadState]) -> Option<kit_compare::Covered> {
    let mut ground = Ground::original_but(pack, place, if child { 0 } else { 2 }, (Vec3::from(at), yaw as i16), room, who, but).unwrap();
    ground.story = story;
    let start = Start { child, all_items: false, at: None, target: None, items: None, hour: 12, strength: None };
    let (c, d) = kit_compare::run(pack, &ground, start, pad).unwrap();
    assert!(d.is_none(), "{place} {at:?} {child} {story:?}: {}", d.unwrap());
    Some(c)
}

/// Talks and reads on, choosing the second answer now and then, and moves about between.
fn chat(seed: u64, updates: usize) -> Vec<PadState> {
    let [a, down, target] = ["a1", "d1", "z1"].map(|p| pads::parse(p)[0]);
    pads::random(seed, updates)
        .into_iter()
        .enumerate()
        .map(|(i, p)| match i % 400 {
            340.. => p,
            // From further away, he has to target them.
            2..6 if i > 400 => target,
            n if n % 17 == 0 => a,
            n if n % 97 < 3 => down,
            _ => PadState::default(),
        })
        .collect()
}

/// Runs each of `spots` at each point of the story, and says who was talked to in all of them.
fn chats(place: &'static str, child: bool, spots: &[([f32; 3], i32)], stories: &[Story]) -> BTreeSet<String> {
    thread::scope(|s| {
        let runs: Vec<_> = spots
            .iter()
            .enumerate()
            .map(|(i, &spot)| {
                s.spawn(move || {
                    let runs = stories.iter().enumerate().filter_map(|(n, &story)| at(place, spot, child, story, &chat((i * 3 + n) as u64, 1200)));
                    runs.flat_map(|c| c.ever).collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    })
}

const NORTH: i32 = -0x8000;
const WEST: i32 = -0x4000;
const EAST: i32 = 0x4000;

fn talked(to: &BTreeSet<String>, who: &[&str]) {
    if kit_compare::current_pack().is_some() {
        who.iter().for_each(|w| assert!(to.contains(&format!("ground.{w}.talked")), "{w}: {to:?}"));
    }
}

#[test]
fn kokiri_in_their_forest() {
    let spots = [
        ([-292.0, 0.0, -390.0], NORTH),
        ([45.0, 0.0, -310.0], 0),
        ([-608.0, 120.0, 980.0], 0),
        ([669.0, 0.0, 480.0], 0),
        ([853.0, 0.0, -215.0], NORTH),
        ([-640.0, 1.0, -179.0], WEST),
        ([-10.0, 180.0, 20.0], NORTH),
        ([-1380.0, -80.0, -294.0], WEST),
    ];
    let to = chats("spot04", true, &spots, &[BEFORE, EMERALD, LETTER]);
    talked(&to, &["rock_boy", "rock_boy_2", "fairy_admirer", "fairy_admirer_2", "jumping_boy", "grass_boy", "training_girl", "training_girl_2", "guard_boy", "fado"]);
}

/// Up there she's out of reach: Link targets her and talks to nobody.
#[test]
fn a_kokiri_on_the_awning() {
    let pad = [pads::random(1, 60), pads::parse(&format!("n60,{}n60", "z6,a1,n20,a1,n20,a1,n20,".repeat(20)))].concat();
    for z in [-250.0, -200.0] {
        for story in [BEFORE, LETTER] {
            at("spot04", ([853.0, 0.0, z], NORTH), true, story, &pad);
        }
    }
}

#[test]
fn kokiri_at_home() {
    for (child, stories) in [(true, &[BEFORE, EMERALD, LETTER][..]), (false, &[EMERALD, SAVED])] {
        let brothers = chats("kokiri_home", child, &[([40.0, 0.0, -60.0], NORTH), ([-30.0, 0.0, 90.0], EAST), ([60.0, 0.0, 60.0], EAST)], stories);
        let twins = chats("kokiri_home3", child, &[([-80.0, 0.0, 60.0], WEST), ([-20.0, 0.0, 40.0], 0)], stories);
        let shop = chats("kokiri_shop", child, &[([-80.0, 0.0, 30.0], WEST), ([50.0, 0.0, 10.0], EAST)], stories);
        if child {
            talked(&brothers, &["brother_of_icons", "brother_of_maps", "brother_of_views"]);
            talked(&twins, &["twin_at_home"]);
            talked(&shop, &["twin_shopping"]);
        } else {
            talked(&brothers, &["brother_of_icons_3", "brother_of_maps_4", "brother_of_views_3"]);
            talked(&twins, &["twin_at_home_2", "fairy_admirer"]);
            talked(&shop, &["twin_shopping_2", "awning_girl"]);
        }
    }
    let midos = chats("kokiri_home4", false, &[([-30.0, 0.0, 90.0], 0), ([-80.0, 0.0, 60.0], WEST)], &[EMERALD]);
    talked(&midos, &["grass_boy", "rock_boy"]);
    let sarias = chats("kokiri_home5", false, &[([-40.0, 0.0, -4.0], EAST)], &[EMERALD]);
    talked(&sarias, &["training_girl"]);
}

/// `EVENTCHKINF_04`, `_0A`: he's let Link by; `_1C`: he's gone home.
fn mido(id: &'static str) -> Pair {
    Pair::new("En_Md", 0, id, "people/mido", Value::Null, [0.0; 3])
}

/// Before Link plays him the song: he keeps in his way, and says what he said again.
#[test]
fn mido_in_the_woods() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let who = || vec![mido("mido").same(Flag::Event(0x0A), "stepped_aside")];
    // EVENTCHKINF_48: the Forest Temple is over.
    for (seed, story) in [EMERALD, Story { events: &[0x48], ..SAVED }].into_iter().enumerate() {
        let c = stand(&pack, "spot10", ([1599.0, 0.0, -880.0], NORTH, 3), false, story, who(), None, &chat(seed as u64, 1500)).unwrap();
        assert_eq!((c.facts.get("ground.mido.talked"), c.facts.get("ground.mido.stepped_aside")), (Some(&1), None), "{:?}", c.facts);
    }
}

/// `INFTABLE_SARIA_GREETED_LINK`, which her cutscene in Kokiri Forest sets.
const GREETED: Story = Story { inf: &[0x00], ..Story::NEW };

fn saria() -> Pair {
    Pair::new("En_Sa", 0, "saria", "people/saria", Value::Null, [0.0; 3])
}

/// Reads on and on.
fn reads(times: usize) -> Vec<PadState> {
    pads::parse(&format!("n20,{}n60", "n14,a1,".repeat(times)))
}

#[test]
fn mido_lets_nobody_by_without_a_sword_and_a_shield() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let before = ([1450.0, 0.0, 105.0], EAST, 0);
    let who = || vec![mido("mido").same(Flag::Event(0x04), "stepped_aside")];
    for seed in 0..3 {
        let c = stand(&pack, "spot04", before, true, BEFORE, who(), None, &chat(seed, 1500)).unwrap();
        assert_eq!((c.facts.get("mido_refused"), c.facts.get("ground.mido.stepped_aside")), (Some(&1), None), "{:?}", c.facts);
        let armed = Story { wears: 0x11, ..BEFORE };
        let c = stand(&pack, "spot04", before, true, armed, who(), None, &chat(seed, 1500)).unwrap();
        assert_eq!((c.facts.get("mido_refused"), c.facts.get("ground.mido.stepped_aside")), (None, Some(&1)), "{:?}", c.facts);
    }
    let who = || vec![mido("mido_2").same(Flag::Event(0x1C), "gone")];
    let c = stand(&pack, "spot04", before, true, EMERALD, who(), None, &reads(40)).unwrap();
    assert_eq!((c.facts.get("mido_went_home"), c.facts.get("ground.mido_2.gone")), (Some(&1), Some(&1)), "{:?}", c.facts);
}

#[test]
fn mido_at_home() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let home = Story { events: &[0x1C], facts: &["mido_went_home"], ..EMERALD };
    for story in [home, LETTER] {
        let c = stand(&pack, "kokiri_home4", ([3.0, 0.0, 60.0], 0, 0), true, story, vec![mido("mido")], None, &chat(1, 1500)).unwrap();
        assert_eq!(c.facts.get("ground.mido.talked"), Some(&1), "{:?}", c.facts);
    }
}

#[test]
fn saria_talks_in_the_forest_and_at_home() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let refused = Story { events: &[0x02], facts: &["mido_refused"], ..GREETED };
    let forest = ([-10.0, -80.0, 840.0], 0x2000, 0);
    for (n, story) in [GREETED, refused].into_iter().enumerate() {
        let c = stand(&pack, "spot04", forest, true, story, vec![saria()], None, &chat(n as u64, 2000)).unwrap();
        assert_eq!(c.facts.get("ground.saria.talked"), Some(&1), "{:?}", c.facts);
    }
    let ocarina = Story { items: &[ITEM_OCARINA_FAIRY], ..EMERALD };
    let c = stand(&pack, "kokiri_home5", ([-50.0, 0.0, -4.0], EAST, 0), true, ocarina, vec![saria()], None, &chat(3, 2000)).unwrap();
    assert_eq!(c.facts.get("ground.saria.talked"), Some(&1), "{:?}", c.facts);
}

#[test]
fn saria_plays_in_the_meadow() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let song = Story { has: &[QUEST_KOKIRI_EMERALD, QUEST_SONG_SARIA], ..LETTER };
    let c = stand(&pack, "spot05", ([104.0, 480.0, -2896.0], NORTH, 0), true, song, vec![saria()], None, &chat(3, 2000)).unwrap();
    assert_eq!(c.facts.get("ground.saria.talked"), Some(&1), "{:?}", c.facts);
}
