//! `kit_compare [--level DIR] [--random N] [--updates N]`: the port's Link against the kit's.
//! `kit_compare --shape PLACE:ROOM --level DIR`: a room of the original's against one made again.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use clap::Parser;
use kit_compare::{Covered, Ground, Start, pads};

#[derive(Parser)]
struct Cli {
    /// A level exported by the builder (a folder with level.json) in place of the test course.
    #[arg(long)]
    level: Option<PathBuf>,
    /// Compare the level's shape with this room of the original's, such as deku_tree:0.
    #[arg(long, requires = "level")]
    shape: Option<String>,
    /// With --shape: only what's higher up than this.
    #[arg(long, default_value_t = f32::MIN, allow_negative_numbers = true)]
    over: f32,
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

fn shape(pack: &Path, room: &str, level: &Path, over: f32) -> anyhow::Result<()> {
    use kit_compare::shape::{built, fit, original};
    let (place, n) = room.split_once(':').unwrap_or((room, "0"));
    let theirs = original(&kit_world::pack::GamePack::open(pack)?, place, n.parse()?)?.over(over);
    let ours = built(level)?.over(over);
    println!("drawn with {} triangles, the original with {}; {} to walk on or into, the original {}", ours.triangles, theirs.triangles, ours.solid.len(), theirs.solid.len());
    let (there, extra) = ("of the original's is there", "of ours is the original's");
    let fits = [("seen", there, &theirs.drawn, &ours.drawn), ("seen", extra, &ours.drawn, &theirs.drawn), ("solid", there, &theirs.solid, &ours.solid), ("solid", extra, &ours.solid, &theirs.solid)];
    for (kind, what, f) in fits.map(|(kind, what, a, b)| (kind, what, fit(a, b))) {
        println!("{kind}: {:.1}% {what} within 2, {:.1}% within 5, {:.1}% within 10, {:.1}% within 20", 100.0 * f.within(2.0), 100.0 * f.within(5.0), 100.0 * f.within(10.0), 100.0 * f.within(20.0));
        for (p, n, d) in f.worst.iter().filter(|w| w.2 > 5.0) {
            println!("    {d:.0} off at {:.0} {:.0} {:.0}, looking {:.1} {:.1} {:.1}", p.x, p.y, p.z, n.x, n.y, n.z);
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let pack = kit_compare::current_pack().ok_or_else(|| anyhow::anyhow!("no current asset pack (OOT_DATA_DIR)"))?;
    if let (Some(room), Some(level)) = (&cli.shape, &cli.level) {
        return shape(&pack, room, level, cli.over);
    }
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
