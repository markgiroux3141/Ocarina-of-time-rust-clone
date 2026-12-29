//! A recording from end to end: a picture that flashes as the sound beeps, with a stall in the middle,
//! read back out of the .mp4. Skipped without ffmpeg or a GPU.

use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use eng_app::record::{FPS, Recorder, SIZE, Sound};
use eng_render::Target;

const RATE: f64 = 32006.0;
/// Seconds: how long it runs, and when neither pictures nor sound come.
const LENGTH: f64 = 5.0;
const STALL: (f64, f64) = (2.3, 2.7);
/// A flash and a beep start on every second but the first, and last this long.
const FLASH: f64 = 0.2;
const DARK: [u8; 3] = [200, 40, 90];
const BRIGHT: [u8; 3] = [60, 230, 250];

fn flashing(t: f64) -> bool {
    t >= 1.0 && t.fract() < FLASH
}

fn paint(device: &wgpu::Device, queue: &wgpu::Queue, target: &Target, c: [u8; 3]) {
    let [r, g, b] = c.map(|v| v as f64 / 255.0);
    let mut enc = device.create_command_encoder(&Default::default());
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target.resolve_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 }), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    queue.submit([enc.finish()]);
}

fn read(video: &Path, args: &[&str]) -> Vec<u8> {
    let out = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(video).args(args).arg("-").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    out.stdout
}

/// When each run of `true` starts, in steps.
fn starts(on: &[bool]) -> Vec<usize> {
    (0..on.len()).filter(|&i| on[i] && (i == 0 || !on[i - 1])).collect()
}

#[test]
fn the_picture_and_the_sound_stay_together() {
    if Command::new("ffmpeg").arg("-version").output().is_err() {
        return eprintln!("skipped: no ffmpeg");
    }
    let Ok((device, queue)) = eng_render::headless_device() else { return eprintln!("skipped: no GPU") };
    let folder = std::env::temp_dir().join(format!("eng_app_record_{}", std::process::id()));
    let target = Target::new(&device, SIZE.0, SIZE.1);
    let mut rec = Recorder::new(folder.clone());
    rec.start("a/test");
    let asked = Instant::now();
    paint(&device, &queue, &target, DARK);
    let (tx, rx) = channel();
    let mut rx = Some(rx);
    while rx.is_some() {
        assert!(asked.elapsed() < Duration::from_secs(20) && !rec.is_idle(), "it doesn't start");
        rec.frame(&device, &queue, &target, || rx.take().map(|pieces| Sound { rate: RATE, pieces }));
        std::thread::sleep(Duration::from_millis(1));
    }
    // From here on a screen at 60 Hz.
    let start = Instant::now();
    let mut played = 0u64;
    for k in 1.. {
        let t = k as f64 / 60.0;
        std::thread::sleep((start + Duration::from_secs_f64(t)).saturating_duration_since(Instant::now()));
        if t >= LENGTH {
            break;
        }
        // The sound's thread, one period at a time.
        let until = (t * RATE) as u64;
        let piece: Vec<i16> = (played..until).flat_map(|i| if flashing(i as f64 / RATE) { [if i / 16 % 2 == 0 { 9000 } else { -9000 }; 2] } else { [0; 2] }).collect();
        let due = start + Duration::from_secs_f64(played as f64 / RATE);
        played = until;
        if t > STALL.0 && t < STALL.1 {
            continue;
        }
        let _ = tx.send((due, piece));
        paint(&device, &queue, &target, if flashing(t) { BRIGHT } else { DARK });
        rec.frame(&device, &queue, &target, || None);
    }
    rec.stop();
    drop(tx);
    while !rec.is_idle() {
        assert!(start.elapsed() < Duration::from_secs(30), "it isn't saved");
        rec.frame(&device, &queue, &target, || None);
        std::thread::sleep(Duration::from_millis(5));
    }
    let saved = rec.saved().expect("saved");
    println!("held {:?}", saved.held);
    let stalled = |&&k: &&u64| (STALL.0 - 0.05..STALL.1 + 0.05).contains(&(k as f64 / FPS as f64));
    assert!(saved.held.iter().filter(stalled).count() >= 20, "the stall isn't held");
    // A few for a computer that's busy.
    assert!(saved.held.iter().filter(|k| !stalled(k)).count() <= 5, "frames held without a stall");

    let left: Vec<String> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(left, ["a_test 1.mp4"]);
    assert_eq!(saved.path, folder.join(&left[0]));
    assert_eq!(saved.frames as f64 / FPS as f64, LENGTH);
    let video = folder.join(&left[0]);

    // The middle pixel of every frame.
    let px: Vec<[u8; 3]> = read(&video, &["-vf", "crop=2:2,scale=1:1:in_color_matrix=bt709:in_range=tv,format=rgb24", "-f", "rawvideo"]).chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let near = |p: [u8; 3], c: [u8; 3]| (0..3).all(|i| p[i].abs_diff(c[i]) <= 4);
    assert!(px.iter().all(|&p| near(p, DARK) || near(p, BRIGHT)), "other colours than were drawn: {:?}", px.iter().find(|&&p| !near(p, DARK) && !near(p, BRIGHT)));
    let seconds = px.len() as f64 / FPS as f64;
    assert!((seconds - LENGTH).abs() < 0.1, "{seconds} s of pictures");

    // The sound as the .mp4 has it.
    let sound: Vec<i16> = read(&video, &["-ac", "1", "-ar", "48000", "-f", "s16le"]).chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    assert!((sound.len() as f64 / 48000.0 - seconds).abs() < 0.05, "{} s of sound, {seconds} s of pictures", sound.len() as f64 / 48000.0);
    let loud: Vec<bool> = sound.chunks(48).map(|c| c.iter().any(|s| s.abs() > 3000)).collect();

    let flashes: Vec<f64> = starts(&px.iter().map(|&p| near(p, BRIGHT)).collect::<Vec<_>>()).iter().map(|&i| i as f64 / FPS as f64).collect();
    // A beep's own dips aren't new ones.
    let mut beeps: Vec<f64> = starts(&loud).iter().map(|&i| i as f64 / 1000.0).collect();
    beeps.dedup_by(|b, a| *b - *a < 0.5);
    println!("flashes {flashes:?}\nbeeps {beeps:?}");
    assert_eq!((flashes.len(), beeps.len()), (4, 4));
    for (f, b) in flashes.iter().zip(&beeps) {
        // Within two frames.
        assert!((f - b).abs() < 2.0 / 60.0, "a flash at {f} s and its beep at {b} s");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}
