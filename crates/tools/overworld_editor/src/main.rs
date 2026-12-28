//! overworld-editor [level.json, or a world's folder] [--theme <theme.json>] [--textures <dir>] [--kit <dir>] [--select <region, path or prop:N>]
//!
//! overworld-editor --build <a world's folder> [--all]
//!
//! Draw an overworld level's outline, regions, paths and props over a plan of the built level, which
//! rebuilds in the background as you edit. Walk it in pd-walk from the editor. See README.md.
//! With --build it makes the models of a world's drawn places that are missing or older than what they're made
//! of (all of them with --all), says what's wrong with them, and opens no window.

mod actors;
mod app;
mod captures;
mod edit;
mod profile;
mod reference;
mod scene;
mod text_box;
mod view3d;
mod worker;
mod world;

use std::path::PathBuf;

/// Makes a world's models. The program's exit code: 1 if one couldn't be made.
fn make_models(folder: &std::path::Path, all: bool, opts: &app::Options) -> i32 {
    let made = match world::make_models(folder, all, &app::load_parts(opts).0) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let mut code = 0;
    for (place, r) in made {
        match r {
            Ok(wrong) => {
                println!("made {place}");
                wrong.iter().for_each(|w| println!("  {w}"));
            }
            Err(e) => {
                eprintln!("{place}: {e}");
                code = 1;
            }
        }
    }
    code
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = app::Options { doc: None, theme: None, textures: None, kit: None, select: None };
    let all = args.iter().any(|a| a == "--all");
    let mut build = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--theme" => opts.theme = it.next().map(PathBuf::from),
            "--textures" => opts.textures = it.next().map(PathBuf::from),
            "--kit" => opts.kit = it.next().map(PathBuf::from),
            "--build" => build = Some(PathBuf::from(it.next().unwrap_or_default())),
            "--all" => {}
            "--select" => opts.select = it.next(),
            "-h" | "--help" => {
                println!("usage: overworld-editor [level.json, or a world's folder] [--theme <theme.json>] [--textures <dir>] [--kit <dir>] [--select <region, path or prop:N>]\n       overworld-editor --build <a world's folder> [--all]");
                return Ok(());
            }
            _ => opts.doc = Some(PathBuf::from(a)),
        }
    }
    if let Some(folder) = build {
        std::process::exit(make_models(&folder, all, &opts));
    }
    let native = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1500.0, 950.0]).with_title("Overworld editor"),
        ..Default::default()
    };
    eframe::run_native("Overworld editor", native, Box::new(|cc| Ok(Box::new(app::App::new(cc, opts)))))
}
