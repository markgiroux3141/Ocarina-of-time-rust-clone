//! Link in the kit moves as the port's does, update by update (docs/engine/ARCHITECTURE.md,
//! section 6). Skipped without a current pack (`OOT_DATA_DIR`). `kit_compare` itself runs longer.

use kit_compare::{Ground, Start, pads};

const START: Start = Start { child: true, all_items: true, at: None, target: None, items: None, hour: 12, strength: None };

#[test]
fn the_scripted_moves_match() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let ground = Ground::course(&pack).unwrap();
    let mut actions = std::collections::BTreeSet::new();
    std::thread::scope(|s| {
        let runs: Vec<_> = [true, false]
            .into_iter()
            .map(|child| {
                let (pack, ground) = (&pack, &ground);
                s.spawn(move || {
                    let mut actions = std::collections::BTreeSet::new();
                    for m in pads::MOVES {
                        let start = Start { child, at: m.start, target: (m.name == "target").then_some(200.0), ..START };
                        let (c, d) = kit_compare::run(pack, ground, start, &pads::parse(m.pad)).unwrap();
                        assert!(d.is_none(), "{} (child {child}): {}", m.name, d.unwrap());
                        actions.extend(c.actions);
                    }
                    actions
                })
            })
            .collect();
        for r in runs {
            actions.extend(r.join().unwrap());
        }
    });
    // The moves do what they're named for.
    for a in ["Run", "Roll", "Midair", "ClimbLedge", "Hang", "Swim", "Dive", "Sidestep", "Attack", "ChargeSpin", "Guard", "FirstPerson"] {
        assert!(actions.contains(a), "no {a} in {actions:?}");
    }
}

#[test]
fn random_play_matches() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let ground = Ground::course(&pack).unwrap();
    std::thread::scope(|s| {
        for seed in 1..=4 {
            let (pack, ground) = (&pack, &ground);
            s.spawn(move || {
                let start = Start { child: seed % 2 == 0, target: Some(300.0), items: Some(pads::random_items(seed)), ..START };
                let (_, d) = kit_compare::run(pack, ground, start, &pads::random(seed, 600)).unwrap();
                assert!(d.is_none(), "random {seed}: {}", d.unwrap());
            });
        }
    });
}

/// One update of the stick a hair off on one side is caught at that update.
#[test]
fn a_difference_is_found() {
    let Some(pack) = kit_compare::current_pack() else { return };
    let ground = Ground::course(&pack).unwrap();
    let pad = pads::parse("n5,u40");
    let mut off = pad.clone();
    off[20].stick_x = 12;
    let (_, d) = kit_compare::run_each(&pack, &ground, START, &pad, &off).unwrap();
    let d = d.expect("a difference");
    assert_eq!(d.update, 21, "{d}");
}
