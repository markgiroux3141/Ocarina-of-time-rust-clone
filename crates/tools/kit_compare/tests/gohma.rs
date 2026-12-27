//! Queen Gohma in her room: the port's own, and the kit's as `kit_convert` puts her there. Skipped
//! without a current pack (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Both, Covered, Ground, Start, Story, pads};
use serde_json::Value;

const START: Start = Start { child: true, all_items: true, at: None, target: None, items: None, hour: 12, strength: None };
/// Link comes in, is met, looks up at her, and she comes down: she's on the floor and he's let go.
const MET: &str = "u60,n280,^2,wd20,n300";
/// `EVENTCHKINF_BEGAN_GOHMA_BATTLE`.
const BEGAN: u16 = 0x70;
const AGAIN: Story = Story { events: &[BEGAN], facts: &["ground.gohma.met"], ..Story::NEW };

fn part(actor: &'static str, id: &'static str, prefab: &'static str) -> Pair {
    Pair::new(actor, 0, id, prefab, Value::Null, [0.0; 3])
}

/// Link comes in by the door and does `pad`, then what a player at random might for `n` updates.
fn gohma(story: Story, pad: &str, then: Vec<(usize, Both)>, random: (u64, usize)) -> Option<Covered> {
    let pack = kit_compare::current_pack()?;
    let parts = vec![
        part("Boss_Goma", "gohma", "bosses/gohma").same(Flag::Event(BEGAN), "met"),
        part("Door_Shutter", "slab", "gates/slab"),
        part("Door_Warp1", "warp", "exits/blue_warp"),
        part("Item_B_Heart", "heart", "bosses/heart_container"),
    ];
    let mut ground = Ground::original(&pack, "ydan_boss", 0, (Vec3::new(321.0, -640.0, 772.0), -0x705C), 1, parts).unwrap();
    // The kit's slab is there from the start.
    ground.but = vec!["Door_Shutter", "which things there are"];
    ground.story = story;
    ground.then = then;
    let mut pads = pads::parse(pad);
    pads.extend(pads::random(random.0, random.1));
    let (c, d) = kit_compare::run(&pack, &ground, START, &pads).unwrap();
    assert!(d.is_none(), "{pad} {random:?}: {}", d.unwrap());
    Some(c)
}

/// The same to both sides' Queen Gohma, and to Link.
macro_rules! both {
    (|$she:ident, $w:ident| $do:block) => {
        Both {
            port: |$w| {
                use oot_actors::{
                    PlayExt as _,
                    boss_goma::{Action, BossGoma},
                };
                let h = $w.actors.all().into_iter().find(|&h| $w.actors.downcast::<BossGoma>(h).is_some()).unwrap();
                let _ = Action::Encounter;
                let $she = $w.actors.downcast_mut::<BossGoma>(h).unwrap();
                $do
            },
            kit: |$w| {
                use kit_play::{
                    PlayExt as _,
                    boss_goma::{Action, BossGoma},
                };
                let h = $w.actors.all().into_iter().find(|&h| $w.actors.downcast::<BossGoma>(h).is_some()).unwrap();
                let _ = Action::Encounter;
                let $she = $w.actors.downcast_mut::<BossGoma>(h).unwrap();
                $do
            },
        }
    };
}

/// She lies stunned for a while with Link in front of her, one cut from being beaten.
fn nearly_beaten() -> Both {
    both!(|she, w| {
        she.action = Action::FloorStunned;
        she.frames_until_next_action = 300;
        she.patience_timer = 0;
        she.actor.speed_xz = 0.0;
        she.actor.col_chk_info.health = 1;
        let yaw = she.actor.world_rot.y;
        let a = eng_math::binang_to_rad(yaw);
        let at = she.actor.world_pos + Vec3::new(a.sin(), 0.0, a.cos()) * 110.0;
        w.place_player(at, yaw.wrapping_add(i16::MIN));
    })
}

/// Link stands in the warp she's left.
fn into_the_warp() -> Both {
    macro_rules! go {
        ($w:ident, $actors:ident) => {{
            use $actors::{PlayExt as _, door_warp1::DoorWarp1};
            let at = $w.actors.all().into_iter().find_map(|h| $w.actors.downcast::<DoorWarp1>(h)).unwrap().actor.world_pos;
            $w.place_player(at + Vec3::new(20.0, 0.0, 10.0), 0);
        }};
    }
    Both { port: |w| go!(w, oot_actors), kit: |w| go!(w, kit_play) }
}

#[test]
fn she_is_met_and_fights() {
    let mut did = std::collections::BTreeSet::new();
    for seed in 1..=4 {
        let Some(c) = gohma(Story::NEW, MET, vec![], (seed, 1500)) else { return };
        assert!(c.ever.contains("ground.gohma.met"));
        did.extend(c.actions);
    }
    for a in ["Damaged", "Attack"] {
        assert!(did.contains(a), "{did:?}");
    }
}

#[test]
fn she_is_met_again() {
    gohma(AGAIN, "u60", vec![], (7, 1500));
}

/// The last cut, her end, what she leaves, and the way out until he leaves: 1 more, and the port is on its
/// way to its forest, the kit to where the project says.
#[test]
fn she_is_beaten() {
    let pad = format!("{MET},n40,b1,n998");
    if let Some(c) = gohma(Story::NEW, &pad, vec![(660, nearly_beaten()), (1600, into_the_warp())], (1, 0)) {
        assert_eq!(c.facts.get("ground.gohma.beaten"), Some(&1));
    }
}

#[test]
fn she_was_beaten_before() {
    let story = Story { cleared: true, events: &[BEGAN], facts: &["ground.gohma.met", "ground.gohma.beaten"], ..Story::NEW };
    if let Some(c) = gohma(story, "u60", vec![], (3, 600)) {
        assert!(!c.ever.contains("ground.gohma.awake"));
    }
}
