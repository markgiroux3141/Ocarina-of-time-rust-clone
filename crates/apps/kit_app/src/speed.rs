//! What a picture takes in a place, without a window: the game's own work, then the drawing's, which
//! waits for the graphics card (it reads depths back), then whatever of the card's is left.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, ensure};
use eng_input::pad::PadState;
use eng_render::{Renderer, Target};
use kit_project::{Project, nearest};

use crate::draw::{SceneGfx, draw_frame};
use crate::session::{Session, Start};

/// The first ones load what's drawn, and the view fades in.
const BEFORE: usize = 40;
const SIZE: (u32, u32) = (1920, 1440);

/// In milliseconds: the middle one, and the one that 95 of 100 are quicker than. The game's work comes
/// with one picture in three, so the second has it in it.
#[derive(Debug, Clone, Copy)]
pub struct Took {
    pub middle: f64,
    pub slow: f64,
}

#[derive(Debug)]
pub struct Speed {
    pub place: String,
    pub spawn: String,
    /// The first picture: everything it draws goes to the card.
    pub first: f64,
    pub game: Took,
    pub drawing: Took,
    pub all: Took,
}

fn took(mut v: Vec<f64>) -> Took {
    v.sort_by(f64::total_cmp);
    let at = |hundredth: usize| v[(v.len() * hundredth / 100).min(v.len() - 1)];
    Took { middle: at(50), slow: at(95) }
}

/// The places asked for (all of them if none is), each as `place` or `place/spawn`; of a place without
/// a spawn, `spawns` of its own, from the first to the last.
pub fn starts(p: &Project, asked: &[String], spawns: usize) -> Result<Vec<(String, String)>> {
    let all: Vec<String> = p.places.keys().cloned().collect();
    let mut o = Vec::new();
    for a in if asked.is_empty() { &all } else { asked } {
        let (name, spawn) = a.split_once('/').map_or((a.as_str(), None), |(n, s)| (n, Some(s)));
        let place = p.places.get(name).with_context(|| format!("there's no place \"{name}\"{}", nearest(name, p.places.keys())))?;
        let names: Vec<&String> = place.spawns.keys().collect();
        if let Some(s) = spawn {
            ensure!(place.spawns.contains_key(s), "{name} has no spawn \"{s}\"{}", nearest(s, place.spawns.keys()));
            o.push((name.into(), s.into()));
            continue;
        }
        let n = spawns.min(names.len());
        o.extend((0..n).map(|i| (name.to_string(), names[i * (names.len() - 1) / (n - 1).max(1)].clone())));
    }
    Ok(o)
}

/// Link runs in a circle there for `frames` pictures, 60 a second.
pub fn measure(gpu: &(wgpu::Device, wgpu::Queue), folder: &Path, saves: &Path, (place, spawn): &(String, String), smooth_afar: bool, frames: usize) -> Result<Speed> {
    let (device, queue) = gpu;
    let mut s = Session::new(Start { folder: folder.into(), place: Some(place.clone()), spawn: Some(spawn.clone()), saves: Some(saves.into()), ..Default::default() })?;
    let mut r = Renderer::new(device, queue);
    r.smooth_afar = smooth_afar;
    let mut gfx = SceneGfx::new(&s.world.assets.pack)?;
    let target = Target::new(device, SIZE.0, SIZE.1);
    let (mut first, mut v) = (0.0, <[Vec<f64>; 3]>::default());
    for k in 0..BEFORE + frames {
        let t0 = Instant::now();
        s.play.poll(PadState { stick_x: 30, stick_y: 40, ..Default::default() });
        s.play.advance_with(1.0 / 60.0, |_| {}, |_| {});
        let t1 = Instant::now();
        let frame = s.play.render_frame();
        let depths = draw_frame(&mut r, device, queue, &target, &mut gfx, &s.play, &frame, false);
        device.poll(wgpu::PollType::wait_indefinitely())?;
        let t2 = Instant::now();
        if let Some(d) = depths {
            s.play.environment_graph_callback(&d);
        }
        let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1000.0;
        if k == 0 {
            first = ms(t0, t2);
        }
        if k >= BEFORE {
            for (v, d) in v.iter_mut().zip([ms(t0, t1), ms(t1, t2), ms(t0, t2)]) {
                v.push(d);
            }
        }
    }
    let [game, drawing, all] = v.map(took);
    Ok(Speed { place: place.clone(), spawn: spawn.clone(), first, game, drawing, all })
}
