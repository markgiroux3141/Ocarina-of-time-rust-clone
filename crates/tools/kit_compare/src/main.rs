//! `kit_compare [--level DIR] [--random N] [--updates N]`: the port's Link against the kit's.

use std::path::PathBuf;
use std::sync::Mutex;

use clap::Parser;
use kit_compare::{Covered, Ground, Start, pads};

#[derive(Parser)]
struct Cli {
    /// A level exported by the builder (a folder with level.json) in place of the test course.
    #[arg(long)]
    level: Option<PathBuf>,
    /// How many runs of random play.
    #[arg(long, default_value_t = 16)]
    random: u64,
    /// The first run's number (to repeat one: --seed 12 --random 1).
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// How many updates each lasts (20 a second).
    #[arg(long, default_value_t = 2000)]
    updates: usize,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let pack = kit_compare::current_pack().ok_or_else(|| anyhow::anyhow!("no current asset pack (OOT_DATA_DIR)"))?;
    let ground = match &cli.level {
        Some(d) => Ground::exported(&pack, d)?,
        None => Ground::course(&pack)?,
    };
    let mut jobs = Vec::new();
    for child in [true, false] {
        if cli.level.is_none() && cli.seed == 1 {
            for m in pads::MOVES {
                let start = Start { child, all_items: true, at: m.start, target: (m.name == "target").then_some(200.0), items: None, hour: 12, strength: None };
                jobs.push((format!("{} ({})", m.name, if child { "child" } else { "adult" }), start, pads::parse(m.pad)));
            }
        }
    }
    for s in cli.seed..cli.seed + cli.random {
        let child = s % 2 == 0;
        let start = Start { child, all_items: true, at: None, target: (s % 3 == 0).then_some(300.0), items: Some(pads::random_items(s)), hour: 12, strength: None };
        jobs.push((format!("random {s} ({})", if child { "child" } else { "adult" }), start, pads::random(s, cli.updates)));
    }
    let n = jobs.len();
    let queue = Mutex::new(jobs.into_iter());
    let total = Mutex::new((Covered::default(), Vec::<String>::new()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(1, 8);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((name, start, pad)) = queue.lock().unwrap().next() else { break };
                    let r = kit_compare::run(&pack, &ground, start, &pad);
                    let mut t = total.lock().unwrap();
                    match r {
                        Ok((c, d)) => {
                            t.0.updates += c.updates;
                            t.0.actions.extend(c.actions);
                            if let Some(d) = d {
                                t.1.push(format!("{name}: {d}"));
                            }
                        }
                        Err(e) => t.1.push(format!("{name}: {e:#}")),
                    }
                }
            });
        }
    });
    let (c, faults) = total.into_inner().unwrap();
    for f in &faults {
        println!("{f}\n");
    }
    println!("{n} runs of {}, {} updates, {} of Link's actions met; {} differ", ground.level.name, c.updates, c.actions.len(), faults.len());
    println!("actions: {}", c.actions.into_iter().collect::<Vec<_>>().join(", "));
    drop(ground);
    std::process::exit(!faults.is_empty() as i32);
}
