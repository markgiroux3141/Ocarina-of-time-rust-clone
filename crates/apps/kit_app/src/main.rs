//! `kit`: makes, checks and plays projects.

use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use clap::{Args, Parser, Subcommand};
use eng_input::pad::{self, PadState};
use glam::Vec3;
use kit_app::session::{self, Start};
use kit_project::{Age, Facing, Project, TimeOfDay, nearest};

#[derive(Parser)]
#[command(about = "Makes, checks and plays worlds of your own")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Makes a new project out of a level the builder exported.
    New {
        /// The folder to make.
        project: PathBuf,
        /// The exported level: a folder with level.json.
        #[arg(long)]
        level: PathBuf,
        /// The project's name (the folder's otherwise).
        #[arg(long)]
        name: Option<String>,
        /// What to call the place.
        #[arg(long, default_value = "start")]
        place: String,
    },
    /// Adds a place, or gives one its level again after you've changed it in the builder. With
    /// --original it's one of the original's places, with what the kit already has of it.
    Place {
        project: PathBuf,
        /// The place's name: small letters, digits and _.
        place: String,
        /// The exported level: a folder with level.json.
        #[arg(long, required_unless_present = "original")]
        level: Option<PathBuf>,
        /// The original's place, such as graveyard or spot02.
        #[arg(long, conflicts_with = "level")]
        original: Option<String>,
    },
    /// Says what's wrong with a project.
    Check {
        project: PathBuf,
        /// An asset pack other than the current one.
        #[arg(long)]
        pack: Option<PathBuf>,
    },
    /// Says what there is to place, with its settings.
    Things {
        /// Only the ones with this in their name, such as doors.
        only: Option<String>,
    },
    /// Finds the original's models, animations, shapes to stand on and sounds by a part of their
    /// name, for things with scripts.
    Find {
        /// Such as owl, or object_tk.
        name: String,
        /// An asset pack other than the current one.
        #[arg(long)]
        pack: Option<PathBuf>,
    },
    /// Makes what the editor shows of each thing: as its own code draws it.
    Looks {
        /// The folder they're in.
        folder: PathBuf,
        /// An asset pack other than the current one.
        #[arg(long)]
        pack: Option<PathBuf>,
    },
    /// Measures how long a picture takes in a project's places, one after another, without a window.
    /// Nothing else should be running. (`python workshop/craft/speed.py` says what's too slow.)
    Speed {
        project: PathBuf,
        /// place or place/spawn; every place without any.
        places: Vec<String>,
        /// How many of a place's spawns, if none is given.
        #[arg(long, default_value_t = 2)]
        spawns: usize,
        /// How many pictures at each.
        #[arg(long, default_value_t = 90)]
        frames: usize,
        /// Without smaller copies of its pictures for afar.
        #[arg(long)]
        sharp: bool,
    },
    /// Plays a project. It follows your changes to the files as it runs.
    Play(Play),
}

#[derive(Args)]
struct Play {
    project: PathBuf,
    /// Start in this place rather than where a new game does.
    #[arg(long)]
    place: Option<String>,
    /// Start at this spawn of the place.
    #[arg(long)]
    spawn: Option<String>,
    /// Start at x,y,z or x,y,z,facing (degrees clockwise from north).
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
    at: Vec<f32>,
    /// Start as a child.
    #[arg(long, conflicts_with = "adult")]
    child: bool,
    /// Start as an adult.
    #[arg(long)]
    adult: bool,
    /// The time of day to start at, as 18:30.
    #[arg(long)]
    time: Option<TimeOfDay>,
    /// Every item, upgrade and song.
    #[arg(long)]
    all_items: bool,
    /// Carry on with the saved game.
    #[arg(long = "continue", conflicts_with_all = ["place", "spawn", "at", "child", "adult", "time", "all_items"])]
    carry_on: bool,
    #[arg(long)]
    no_audio: bool,
    /// The world's own pictures sharp however far off, as the original's: they glitter (F7 in the game).
    #[arg(long)]
    sharp: bool,
    #[arg(long, default_value_t = 960)]
    width: u32,
    #[arg(long, default_value_t = 720)]
    height: u32,
    /// No window: a picture of the start into this .png.
    #[arg(long)]
    picture: Option<PathBuf>,
    /// With --picture: after this many updates (20 a second).
    #[arg(long, default_value_t = 60)]
    after: usize,
    /// With --picture: what's held on the pad until then, such as n20,u40,a1: letters and for how many
    /// updates (u d l r the stick, a b z, s for R, x c v C-Left, C-Down and C-Right, n nothing).
    #[arg(long)]
    pad: Option<String>,
    /// With --picture: seen from x,y,z rather than from behind Link.
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true, requires = "towards")]
    from: Vec<f32>,
    /// With --from: the point it looks at, x,y,z.
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true, requires = "from")]
    towards: Vec<f32>,
    /// An asset pack other than the current one.
    #[arg(long)]
    pack: Option<PathBuf>,
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match Cli::parse().cmd {
        Cmd::New { project, level, name, place } => {
            let name = name.or_else(|| Some(project.file_name()?.to_string_lossy().into_owned())).context("the project needs a name (--name)")?;
            Project::create(&project, &name, &place, &level)?;
            println!("Made {} with one place, \"{place}\".", project.display());
        }
        Cmd::Place { project, place, level, original } => {
            let mut p = Project::read(&project)?;
            if let Some(o) = original {
                let c = kit_convert::place(&kit_world::pack::GamePack::open_default()?, &o)?;
                let things = c.place.things.len();
                p.add_ready(&place, c.place, c.conversations, c.facts)?;
                p.write()?;
                println!("Added the place \"{place}\", with {things} things.");
                if !c.left_out.is_empty() {
                    println!("Not in the kit yet: {}.", c.left_out.iter().map(|(n, k)| format!("{n} ({k})")).collect::<Vec<_>>().join(", "));
                }
                for l in &c.loose {
                    println!("Not as it was: {l}.");
                }
                return Ok(());
            }
            let level = level.context("--level or --original")?;
            if p.places.contains_key(&place) {
                p.replace_model(&place, &level)?;
                println!("\"{place}\" has its level again.");
            } else {
                p.add_place(&place, &level)?;
                p.write()?;
                println!("Added the place \"{place}\".");
            }
        }
        Cmd::Check { project, pack } => {
            let (_, world) = session::load(&Start { folder: project, pack, ..Default::default() })?;
            for n in &world.notes {
                println!("note: {n}");
            }
            for p in &world.problems {
                println!("{p}");
            }
            match world.problems.len() {
                0 => println!("Nothing wrong."),
                n => {
                    println!("{n} to fix.");
                    std::process::exit(1);
                }
            }
        }
        Cmd::Things { only } => {
            let page = kit_app::things_page::page(&kit_play::overlays().catalogue(), only.as_deref());
            anyhow::ensure!(!page.trim().is_empty(), "nothing has \"{}\" in its name", only.unwrap_or_default());
            print!("{page}");
        }
        Cmd::Find { name, pack } => {
            let found = kit_app::things_page::find(&session::open_pack(pack.as_deref())?, &name)?;
            ensure!(!found.is_empty(), "the original has nothing with \"{name}\" in its name");
            print!("{found}");
        }
        Cmd::Looks { folder, pack } => {
            let looks = kit_app::looks::make(&folder, pack.as_deref(), |n, all| println!("{n}/{all}"))?;
            println!("{} looks.", looks.made.iter().filter(|m| m.nothing.is_none()).count());
        }
        Cmd::Speed { project, places, spawns, frames, sharp } => {
            ensure!(frames > 0 && spawns > 0, "--frames and --spawns want at least 1");
            let starts = kit_app::speed::starts(&Project::read(&project)?, &places, spawns)?;
            let gpu = eng_render::headless_on(eng_render::windows_backend())?;
            let saves = std::env::temp_dir().join("kit_speed");
            println!("place spawn first game game_slow drawing drawing_slow all all_slow (ms)");
            for at in &starts {
                let s = kit_app::speed::measure(&gpu, &project, &saves, at, !sharp, frames)?;
                println!("{} {} {:.0} {:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", s.place, s.spawn, s.first, s.game.middle, s.game.slow, s.drawing.middle, s.drawing.slow, s.all.middle, s.all.slow);
            }
        }
        Cmd::Play(o) => {
            let at = match o.at[..] {
                [] => None,
                [x, y, z] => Some((Vec3::new(x, y, z), Facing(0.0))),
                [x, y, z, facing] => Some((Vec3::new(x, y, z), Facing(facing))),
                _ => anyhow::bail!("--at wants x,y,z or x,y,z,facing"),
            };
            if let Some(place) = &o.place {
                let p = Project::read(&o.project)?;
                ensure!(p.places.contains_key(place), "there's no place \"{place}\"{}", nearest(place, p.places.keys()));
            }
            let link = if o.adult { Some(Age::Adult) } else { o.child.then_some(Age::Child) };
            let start = Start { folder: o.project, place: o.place, spawn: o.spawn, at, link, time: o.time, all_items: o.all_items, pack: o.pack, carry_on: o.carry_on, saves: None };
            match o.picture {
                Some(to) => {
                    let pad = o.pad.map_or_else(|| Ok(vec![PadState::default(); o.after]), |p| pad::script(&p)).map_err(anyhow::Error::msg)?;
                    let view = match (&o.from[..], &o.towards[..]) {
                        ([], []) => None,
                        (&[x, y, z], &[a, b, c]) => Some((Vec3::new(x, y, z), Vec3::new(a, b, c))),
                        _ => anyhow::bail!("--from and --towards want x,y,z"),
                    };
                    kit_app::picture(start, &pad, view, !o.sharp, &to)?;
                    println!("{}", to.display());
                }
                None => kit_app::window::run(start, !o.no_audio, !o.sharp, (o.width, o.height))?,
            }
        }
    }
    Ok(())
}
