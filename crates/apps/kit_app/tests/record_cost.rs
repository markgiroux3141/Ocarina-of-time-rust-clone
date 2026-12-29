//! What recording costs a game: a world played for some seconds at 60 frames a second without a window,
//! first only drawn, then recorded. `KIT_RECORD_WORLD` is the world, `KIT_RECORD_TO` where the video
//! goes. By hand: `cargo test --release -p kit_app --test record_cost -- --ignored --nocapture`.

use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use eng_app::record::{Recorder, SIZE, Sound};
use eng_input::pad::PadState;
use eng_render::{Renderer, Target};
use kit_app::draw::{SceneGfx, draw_frame};
use kit_app::session::{Session, Start};

const SECONDS: u64 = 5;

#[test]
#[ignore = "measures; by hand"]
fn what_recording_costs() {
    let folder = PathBuf::from(std::env::var_os("KIT_RECORD_WORLD").expect("KIT_RECORD_WORLD"));
    let to = PathBuf::from(std::env::var_os("KIT_RECORD_TO").expect("KIT_RECORD_TO"));
    let mut s = Session::new(Start { folder, saves: Some(to.join("saves")), ..Default::default() }).unwrap();
    let (device, queue) = eng_render::headless_device().unwrap();
    let mut r = Renderer::new(&device, &queue);
    let mut gfx = SceneGfx::new(&s.world.assets.pack).unwrap();
    let mut audio = eng_audio::Renderer::new(&s.world.assets.pack.audio_data().unwrap());
    let rate = audio.output_rate() as f64;
    let mut rec = Recorder::new(to);

    for (what, size) in [("window", (960, 720)), ("1440p", SIZE), ("recorded", SIZE)] {
        let target = Target::new(&device, size.0, size.1);
        let recorded = what == "recorded";
        let (tx, rx) = channel();
        let mut rx = Some(rx);
        if recorded {
            rec.start("cost");
            while rec.size().is_none() {
                rec.frame(&device, &queue, &target, || rx.take().map(|pieces| Sound { rate, pieces }));
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let start = Instant::now();
        let mut played = 0u64;
        let mut took = Vec::new();
        for k in 0..SECONDS * 60 {
            std::thread::sleep((start + Duration::from_secs_f64(k as f64 / 60.0)).saturating_duration_since(Instant::now()));
            let t0 = Instant::now();
            // Running in a circle.
            s.play.poll(PadState { stick_x: 30, stick_y: 60, ..Default::default() });
            s.play.advance_with(1.0 / 60.0, |_| {}, |a| {
                let view = audio.game_frame(&a.take_ops(), a.update_rate as u64);
                a.set_view(view);
            });
            let piece = std::mem::take(&mut audio.out);
            let due = start + Duration::from_secs_f64(played as f64 / rate);
            played += piece.len() as u64 / 2;
            let _ = tx.send((due, piece));
            let frame = s.play.render_frame();
            if let Some(d) = draw_frame(&mut r, &device, &queue, &target, &mut gfx, &s.play, &frame, false) {
                s.play.environment_graph_callback(&d);
            }
            if recorded {
                rec.frame(&device, &queue, &target, || rx.take().map(|pieces| Sound { rate, pieces }));
            } else {
                let _ = device.poll(wgpu::PollType::Poll);
            }
            took.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        took.sort_by(f64::total_cmp);
        let late = took.iter().filter(|&&t| t > 1000.0 / 60.0).count();
        println!("{what}: {late} of {} frames over 1/60 s; a frame takes {:.1} ms (the middle one), {:.1} ms (99 of 100), {:.1} ms at most; {:.2} s for {SECONDS}", took.len(), took[took.len() / 2], took[took.len() * 99 / 100], took[took.len() - 1], start.elapsed().as_secs_f64());
    }
    let t0 = Instant::now();
    rec.stop();
    let small = Target::new(&device, 1, 1);
    while !rec.is_idle() {
        rec.frame(&device, &queue, &small, || None);
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("saved in {:.1} s, held {:?}", t0.elapsed().as_secs_f64(), rec.saved().map(|s| &s.held));
}
