//! Records what a game's window shows, and what it plays, into an .mp4: F8 starts, F8 again stops.
//!
//! The picture is the game's own (`eng_render::Target`), drawn at `SIZE` while it's recorded
//! whatever the window's size, so nothing the window draws over it is in the video. ffmpeg, which
//! has to be on the PATH, encodes it: on the graphics card if that has H.264, else on the processor.
//!
//! Both clocks are the computer's. The video has exactly `FPS` frames a second: a frame shown
//! between two of them is left out, and one that's late has the frame before it held in its place
//! (`Pace`). The sound comes in pieces that say when they were due, and is written at those places,
//! with silence where the sound itself had stopped (`SoundTrack`). So neither runs ahead of the other,
//! however the game stutters.
//!
//! One thread feeds ffmpeg and another keeps the sound in a file beside it (`.part.mp4`, `.part.pcm`);
//! at the end they're joined, without encoding the picture again. If the game is killed before
//! that, those two are what's left, and both can be read (docs/engine/RECORDING.md).

use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use eframe::egui;
use eng_render::Target;
use eng_render::video::{VideoFrame, VideoFrames};

/// The video's size: 1440p, which YouTube gives more to than 1080p.
pub const SIZE: (u32, u32) = (2560, 1440);
pub const FPS: u32 = 60;
pub const KEY: egui::Key = egui::Key::F8;
/// Where the videos go, if not `out/recordings` under the folder the game runs in.
pub const ENV_RECORD_DIR: &str = "OOT_RECORD_DIR";
/// How good the picture is: a `Quality` by name.
pub const ENV_RECORD_QUALITY: &str = "OOT_RECORD_QUALITY";

/// How much of the picture the encoder keeps, and so how large the file is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    High,
    /// About half the size of `High`.
    #[default]
    Medium,
    /// About a quarter of it.
    Small,
}

impl Quality {
    pub const ALL: [Quality; 3] = [Quality::High, Quality::Medium, Quality::Small];

    pub fn name(self) -> &'static str {
        match self {
            Quality::High => "high",
            Quality::Medium => "medium",
            Quality::Small => "small",
        }
    }

    pub fn named(name: &str) -> Option<Quality> {
        Quality::ALL.into_iter().find(|q| q.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The graphics card's encoder (NVIDIA's), then the processor's. Each has its own scale, on which
    /// more is worse.
    fn encoders(self) -> [Vec<&'static str>; 2] {
        let (cq, crf) = match self {
            Quality::High => ("19", "18"),
            Quality::Medium => ("25", "24"),
            Quality::Small => ("30", "29"),
        };
        [
            vec!["-c:v", "h264_nvenc", "-preset", "p5", "-tune", "hq", "-rc", "vbr", "-cq", cq, "-b:v", "0", "-profile:v", "high", "-g", "120", "-bf", "2"],
            vec!["-c:v", "libx264", "-preset", "veryfast", "-crf", crf, "-profile:v", "high", "-g", "120"],
        ]
    }
}

/// What a game plays, as it plays it: interleaved stereo at `rate` a second, each piece with when
/// it was due (`eng_audio::output::AudioOutput::listen`).
pub struct Sound {
    pub rate: f64,
    pub pieces: Receiver<(Instant, Vec<i16>)>,
}

/// What a finished video is like.
#[derive(Debug)]
pub struct Saved {
    pub path: PathBuf,
    /// Its length in frames.
    pub frames: u64,
    /// Which of them are the frame before held, because the game had no new one in time.
    pub held: Vec<u64>,
}

enum Order {
    Frame(u64, VideoFrame),
    /// The end: how many frames the video has, and the sound's rate and thread.
    End(u64, Option<(f64, JoinHandle<Result<()>>)>),
}

enum Report {
    /// ffmpeg takes frames; the sound goes in this file.
    Ready(PathBuf),
    Done(Result<Saved>),
}

/// Which frame of the video a moment belongs to.
#[derive(Default)]
struct Pace {
    next: u64,
}

impl Pace {
    /// The place in the video of a picture shown `t` seconds in, if it's to have one. A picture is
    /// taken up to half a frame early, so that a screen at `FPS` gives each of its pictures one place
    /// though they don't come perfectly evenly.
    fn place(&mut self, t: f64) -> Option<u64> {
        let x = t * FPS as f64;
        if x < self.next as f64 - 0.5 {
            return None;
        }
        let place = self.next.max(x as u64);
        self.next = place + 1;
        Some(place)
    }

    /// The video's length if it ends `t` seconds in.
    fn end(&self, t: f64) -> u64 {
        self.next.max((t * FPS as f64) as u64)
    }
}

/// The sound file: each piece at its place from `start`.
struct SoundTrack<W> {
    out: W,
    start: Instant,
    rate: f64,
    /// Stereo frames written.
    written: u64,
}

impl<W: Write> SoundTrack<W> {
    /// A piece this much out of its place still follows on from the last (5 ms): the pieces are
    /// whole frames, and when they're due is rounded.
    const SLACK: f64 = 0.005;

    fn add(&mut self, due: Instant, piece: &[i16]) -> Result<()> {
        let at = match due.checked_duration_since(self.start) {
            Some(d) => d.as_secs_f64(),
            None => -(self.start - due).as_secs_f64(),
        };
        let off = at * self.rate - self.written as f64;
        let mut piece = piece;
        if off > Self::SLACK * self.rate {
            self.silence(off.round() as u64)?;
        } else if off < -Self::SLACK * self.rate {
            // From before the start.
            piece = &piece[piece.len().min((-off).round() as usize * 2)..];
        }
        let bytes: Vec<u8> = piece.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.out.write_all(&bytes)?;
        self.written += piece.len() as u64 / 2;
        Ok(())
    }

    fn silence(&mut self, frames: u64) -> Result<()> {
        std::io::copy(&mut std::io::Read::take(std::io::repeat(0), frames * 4), &mut self.out)?;
        self.written += frames;
        Ok(())
    }
}

/// Keeps what's played in the file at `path`, from `start` until the moment `ends` gives.
fn keep_sound(path: &Path, sound: Sound, start: Instant, ends: &Receiver<Instant>) -> Result<()> {
    /// How long after the end a piece from before it may still come.
    const LATE: Duration = Duration::from_millis(300);
    let file = File::create(path).with_context(|| format!("making {}", path.display()))?;
    let mut track = SoundTrack { out: BufWriter::new(file), start, rate: sound.rate, written: 0 };
    let mut end = None;
    loop {
        if end.is_none() {
            match ends.try_recv() {
                Ok(e) => end = Some(e),
                Err(TryRecvError::Empty) => {}
                // The video failed.
                Err(TryRecvError::Disconnected) => break,
            }
        }
        match sound.pieces.recv_timeout(Duration::from_millis(50)) {
            Ok((due, _)) if end.is_some_and(|e| due >= e) => break,
            Ok((due, piece)) => track.add(due, &piece)?,
            Err(RecvTimeoutError::Timeout) if end.is_some_and(|e| Instant::now() > e + LATE) => break,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                end = end.or_else(|| ends.recv().ok());
                break;
            }
        }
    }
    // As long as the video, to the frame.
    let whole = end.map_or(track.written, |e| ((e - start).as_secs_f64() * track.rate).round() as u64);
    track.silence(whole.saturating_sub(track.written))?;
    track.out.into_inner().map_err(|e| e.into_error())?.set_len(whole * 4)?;
    Ok(())
}

/// A recording under way.
struct Take {
    device: wgpu::Device,
    grabber: VideoFrames,
    start: Instant,
    pace: Pace,
    sound: Option<(f64, JoinHandle<Result<()>>)>,
    /// Tells the sound's thread when the video ends.
    sound_end: Sender<Instant>,
}

enum State {
    Idle,
    /// Until ffmpeg is there.
    Starting,
    /// ffmpeg is there: the next picture is the first. Where the sound goes.
    Ready(PathBuf),
    Recording(Box<Take>),
    Saving,
}

/// The recorder of a window. Dropping it ends the recording and waits until it's saved.
pub struct Recorder {
    folder: PathBuf,
    quality: Quality,
    state: State,
    orders: Option<Sender<Order>>,
    reports: Option<Receiver<Report>>,
    thread: Option<JoinHandle<()>>,
    /// What to say, and until when.
    message: Option<(String, Instant)>,
    saved: Option<Saved>,
}

impl Default for Recorder {
    fn default() -> Self {
        let folder = std::env::var_os(ENV_RECORD_DIR).filter(|v| !v.is_empty()).map_or_else(|| Path::new("out").join("recordings"), PathBuf::from);
        let mut r = Recorder::new(folder);
        if let Some(v) = std::env::var_os(ENV_RECORD_QUALITY).filter(|v| !v.is_empty()) {
            let v = v.to_string_lossy();
            match Quality::named(&v) {
                Some(q) => r.quality = q,
                None => r.say(format!("{ENV_RECORD_QUALITY} is \"{v}\", not high, medium or small: videos are {}", r.quality.name()), 12),
            }
        }
        r
    }
}

impl Recorder {
    /// One that puts its videos in `folder`, at the default quality.
    pub fn new(folder: PathBuf) -> Recorder {
        Recorder { folder, quality: Quality::default(), state: State::Idle, orders: None, reports: None, thread: None, message: None, saved: None }
    }

    /// Starts or stops when the key is pressed. A video is called `name` and a number.
    pub fn keys(&mut self, ctx: &egui::Context, name: &str) {
        self.hear();
        if ctx.input(|i| i.key_pressed(KEY)) {
            if self.is_idle() { self.start(name) } else { self.stop() }
        }
    }

    /// Starts a recording: the first picture once ffmpeg is there is its first.
    pub fn start(&mut self, name: &str) {
        if !self.is_idle() {
            return;
        }
        let (orders, todo) = channel();
        let (say, reports) = channel();
        let (folder, name, quality) = (self.folder.clone(), name.to_string(), self.quality);
        let thread = std::thread::Builder::new().name("recorder".into()).spawn(move || {
            if let Some(done) = film(&folder, &name, quality, &todo, &say).transpose() {
                let _ = say.send(Report::Done(done));
            }
        });
        match thread {
            Ok(t) => {
                (self.thread, self.orders, self.reports) = (Some(t), Some(orders), Some(reports));
                self.message = None;
                self.state = State::Starting;
            }
            Err(e) => self.say(format!("Can't record: {e}"), 12),
        }
    }

    /// Ends the recording; it's saved in the background. One that hasn't begun is forgotten.
    pub fn stop(&mut self) {
        match std::mem::replace(&mut self.state, State::Idle) {
            State::Idle => {}
            State::Starting | State::Ready(_) => (self.orders, self.reports) = (None, None),
            State::Saving => self.state = State::Saving,
            State::Recording(take) => {
                self.state = State::Saving;
                let frames = take.pace.end(take.start.elapsed().as_secs_f64());
                let _ = take.sound_end.send(take.start + Duration::from_secs_f64(frames as f64 / FPS as f64));
                // The frames on their way arrive before the end does.
                let _ = take.device.poll(wgpu::PollType::wait_indefinitely());
                if let Some(o) = self.orders.take() {
                    let _ = o.send(Order::End(frames, take.sound));
                }
            }
        }
    }

    /// The size to draw the game at, while it's recorded.
    pub fn size(&self) -> Option<(u32, u32)> {
        matches!(self.state, State::Ready(_) | State::Recording(_)).then_some(SIZE)
    }

    /// Whether nothing's under way: no recording, and none still being saved.
    pub fn is_idle(&self) -> bool {
        matches!(self.state, State::Idle)
    }

    /// The last video saved.
    pub fn saved(&self) -> Option<&Saved> {
        self.saved.as_ref()
    }

    /// Takes the picture just drawn into `target`, if it's being recorded (and drawn at `size`).
    /// `sound` is asked once, as the recording begins, for what the game plays; without it the
    /// video has none.
    pub fn frame(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, target: &Target, sound: impl FnOnce() -> Option<Sound>) {
        self.hear();
        if target.size != SIZE {
            return;
        }
        if let State::Ready(path) = &self.state {
            match begin(device, path.clone(), sound()) {
                Ok(take) => self.state = State::Recording(Box::new(take)),
                Err(e) => {
                    self.stop();
                    self.say(format!("Can't record: {e:#}"), 12);
                }
            }
        }
        if let (State::Recording(take), Some(orders)) = (&mut self.state, &self.orders) {
            // The frames the GPU has finished go on their way.
            let _ = device.poll(wgpu::PollType::Poll);
            if let Some(place) = take.pace.place(take.start.elapsed().as_secs_f64()) {
                let orders = orders.clone();
                // With no buffer free the encoder is behind: the frame before is held.
                take.grabber.grab(device, queue, target, move |f| {
                    let _ = orders.send(Order::Frame(place, f));
                });
            }
        }
    }

    /// Over the game's picture at `rect`, and not in the video: a red dot and the time so far, or how the
    /// last one came out.
    pub fn show(&self, ui: &egui::Ui, rect: egui::Rect) {
        let red = egui::Color32::from_rgb(230, 40, 40);
        let (text, dot) = match &self.state {
            State::Recording(t) => {
                let s = t.start.elapsed().as_secs();
                (format!("{}:{:02}", s / 60, s % 60), Some(red))
            }
            State::Starting | State::Ready(_) => ("Starting to record".to_string(), Some(egui::Color32::GRAY)),
            State::Saving => ("Saving the video".to_string(), Some(egui::Color32::GRAY)),
            State::Idle => match &self.message {
                Some((m, until)) if Instant::now() < *until => (m.clone(), None),
                _ => return,
            },
        };
        let painter = ui.painter_at(rect);
        let galley = painter.layout(text, egui::FontId::proportional(15.0), egui::Color32::WHITE, (rect.width() - 60.0).max(80.0));
        let left = if dot.is_some() { 26.0 } else { 8.0 };
        let size = galley.size() + egui::vec2(left + 8.0, 8.0);
        let r = egui::Rect::from_min_size(egui::pos2(rect.right() - 8.0 - size.x, rect.top() + 8.0), size);
        painter.rect_filled(r, 4.0, egui::Color32::from_black_alpha(170));
        if let Some(c) = dot {
            painter.circle_filled(egui::pos2(r.left() + 14.0, r.center().y), 6.0, c);
        }
        painter.galley(r.min + egui::vec2(left, 4.0), galley, egui::Color32::WHITE);
    }

    fn say(&mut self, text: String, seconds: u64) {
        println!("{text}");
        self.message = Some((text, Instant::now() + Duration::from_secs(seconds)));
    }

    /// What the thread has to say.
    fn hear(&mut self) {
        while let Some(r) = self.reports.as_ref().and_then(|r| r.try_recv().ok()) {
            match r {
                Report::Ready(sound) => self.state = State::Ready(sound),
                Report::Done(done) => {
                    self.state = State::Idle;
                    (self.orders, self.reports) = (None, None);
                    match done {
                        Ok(s) => {
                            let seconds = s.frames / FPS as u64;
                            let mut text = format!("Saved {} ({}:{:02})", s.path.display(), seconds / 60, seconds % 60);
                            // One in fifty: seen as a stutter.
                            if s.held.len() as u64 * 50 > s.frames {
                                text += &format!("\n{} of its {} frames are the one before held: the game didn't keep up", s.held.len(), s.frames);
                            }
                            self.say(text, 8);
                            self.saved = Some(s);
                        }
                        Err(e) => self.say(format!("The recording failed: {e:#}"), 12),
                    }
                }
            }
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.stop();
        if let Some(t) = self.thread.take() {
            if matches!(self.state, State::Saving) {
                println!("Saving the video");
            }
            let _ = t.join();
            self.hear();
        }
    }
}

fn begin(device: &wgpu::Device, path: PathBuf, sound: Option<Sound>) -> Result<Take> {
    let grabber = VideoFrames::new(device, SIZE)?;
    let start = Instant::now();
    let (sound_end, ends) = channel();
    let sound = match sound {
        Some(s) => {
            let rate = s.rate;
            Some((rate, std::thread::Builder::new().name("recorder sound".into()).spawn(move || keep_sound(&path, s, start, &ends))?))
        }
        None => None,
    };
    Ok(Take { device: device.clone(), grabber, start, pace: Pace::default(), sound, sound_end })
}

/// ffmpeg, without a console window (or the game's console: closing that doesn't stop it).
fn ffmpeg() -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-hide_banner", "-loglevel", "warning", "-nostdin", "-n"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// The first encoder that works here: tried on a few black frames.
fn encoder(quality: Quality) -> Result<Vec<&'static str>> {
    let mut said = String::new();
    for e in quality.encoders() {
        let black = format!("color=black:size={}x{}:rate={FPS}", SIZE.0, SIZE.1);
        let out = ffmpeg().args(["-f", "lavfi", "-i", &black, "-frames:v", "4", "-pix_fmt", "nv12"]).args(&e).args(["-f", "null", "-"]).output();
        match out {
            Ok(o) if o.status.success() => return Ok(e),
            Ok(o) => said = String::from_utf8_lossy(&o.stderr).into_owned(),
            Err(e) if e.kind() == ErrorKind::NotFound => bail!("ffmpeg isn't on the PATH"),
            Err(e) => return Err(e).context("running ffmpeg"),
        }
    }
    bail!("ffmpeg has no H.264 encoder that works here: {}", last_lines(&said))
}

fn last_lines(s: &str) -> String {
    let lines: Vec<&str> = s.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(3)..].join("; ")
}

/// A recording's files: the video, and what it's made from until it's done.
struct Files {
    video: PathBuf,
    picture: PathBuf,
    sound: PathBuf,
    log: PathBuf,
}

impl Files {
    /// The next number `name` has in `folder`.
    fn new(folder: &Path, name: &str) -> Result<Files> {
        std::fs::create_dir_all(folder).with_context(|| format!("making {}", folder.display()))?;
        let name: String = name.chars().map(|c| if c.is_alphanumeric() || " -_'".contains(c) { c } else { '_' }).collect();
        let name = if name.trim().is_empty() { "video" } else { name.trim() };
        let at = |n: u32, end: &str| folder.join(format!("{name} {n}.{end}"));
        let n = (1..).find(|&n| ["mp4", "part.mp4", "part.pcm"].iter().all(|e| !at(n, e).exists())).expect("a number that's free");
        Ok(Files { video: at(n, "mp4"), picture: at(n, "part.mp4"), sound: at(n, "part.pcm"), log: at(n, "part.log") })
    }

    fn forget_parts(&self) {
        for p in [&self.picture, &self.sound, &self.log] {
            let _ = std::fs::remove_file(p);
        }
    }

    /// Why ffmpeg stopped, as it says itself.
    fn why(&self) -> String {
        last_lines(&std::fs::read_to_string(&self.log).unwrap_or_default())
    }
}

/// ffmpeg taking the frames, for a picture that can be read however it ends.
fn encode(files: &Files, encoder: &[&str]) -> Result<Child> {
    // What the renderer makes of the colours (`eng_render::video`).
    const COLOURS: [&str; 8] = ["-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"];
    let log = File::create(&files.log)?;
    ffmpeg()
        .args(["-f", "rawvideo", "-pixel_format", "nv12", "-video_size", &format!("{}x{}", SIZE.0, SIZE.1), "-framerate", &FPS.to_string()])
        .args(COLOURS)
        .args(["-i", "pipe:0"])
        .args(encoder)
        .args(COLOURS)
        .args(["-movflags", "+frag_keyframe+empty_moov"])
        .arg(&files.picture)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .context("starting ffmpeg")
}

/// The recorder's thread: a video from the first order to the end, or `None` if none comes.
fn film(folder: &Path, name: &str, quality: Quality, orders: &Receiver<Order>, say: &Sender<Report>) -> Result<Option<Saved>> {
    let encoder = encoder(quality)?;
    let files = Files::new(folder, name)?;
    let mut child = encode(&files, &encoder)?;
    let mut pipe = child.stdin.take().expect("piped");
    let _ = say.send(Report::Ready(files.sound.clone()));

    let (mut next, mut held) = (0, Vec::new());
    let mut last: Option<VideoFrame> = None;
    let mut write = |f: &VideoFrame| -> Result<()> { pipe.write_all(&f.bytes()?).map_err(|e| anyhow::anyhow!("ffmpeg stopped: {e}; {}", files.why())) };
    let (frames, sound) = loop {
        match orders.recv() {
            Ok(Order::Frame(place, f)) => {
                while next < place {
                    write(last.as_ref().unwrap_or(&f))?;
                    held.push(next);
                    next += 1;
                }
                write(&f)?;
                next += 1;
                last = Some(f);
            }
            Ok(Order::End(frames, sound)) => break (frames, sound),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                files.forget_parts();
                return Ok(None);
            }
        }
    };
    let last = last.context("it ended before it began")?;
    while next < frames {
        write(&last)?;
        held.push(next);
        next += 1;
    }
    drop(last);
    drop(pipe);
    ensure!(child.wait()?.success(), "ffmpeg: {}", files.why());

    // The picture as it is, the sound encoded, and the index first, so it plays as it loads.
    let mut join = ffmpeg();
    join.arg("-i").arg(&files.picture);
    if let Some((rate, thread)) = sound {
        thread.join().map_err(|_| anyhow::anyhow!("the sound's thread stopped"))?.context("keeping the sound")?;
        join.args(["-f", "s16le", "-ar", &format!("{rate:.0}"), "-ac", "2", "-i"]).arg(&files.sound);
        join.args(["-map", "0:v", "-map", "1:a", "-c:a", "aac", "-b:a", "320k", "-ar", "48000"]);
    }
    let out = join.args(["-c:v", "copy", "-movflags", "+faststart"]).arg(&files.video).output().context("running ffmpeg")?;
    ensure!(out.status.success(), "joining {} and its sound: {}", files.picture.display(), last_lines(&String::from_utf8_lossy(&out.stderr)));
    files.forget_parts();
    Ok(Some(Saved { path: files.video, frames, held }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The places in the video of pictures shown at `times` (in seconds).
    fn places(times: impl Iterator<Item = f64>) -> Vec<Option<u64>> {
        let mut p = Pace::default();
        times.map(|t| p.place(t)).collect()
    }

    #[test]
    fn a_60_hz_screen_gives_each_picture_one_place() {
        // Up to 4 ms early or late, as a screen's frames come.
        let wobble = |k: u64| [0.0, 0.004, -0.004, 0.002, -0.003][k as usize % 5];
        let got = places((0..600).map(|k| (k as f64 / 60.0 + if k > 0 { wobble(k) } else { 0.0 }).max(0.0)));
        assert_eq!(got, (0..600).map(Some).collect::<Vec<_>>());
    }

    #[test]
    fn other_screens_fill_the_same_number_of_places() {
        for hz in [50.0, 75.0, 144.0, 240.0] {
            let got: Vec<u64> = places((0..(hz * 10.0) as u64).map(|k| k as f64 / hz)).into_iter().flatten().collect();
            assert!(got.is_sorted_by(|a, b| a < b), "{hz} Hz");
            assert!((599..=601).contains(&(got.last().unwrap() + 1)), "{hz} Hz: {got:?}");
            if hz >= 60.0 {
                assert_eq!(got.len() as u64, got.last().unwrap() + 1, "{hz} Hz leaves gaps");
            }
        }
    }

    #[test]
    fn a_stall_leaves_its_places_to_be_held() {
        assert_eq!(places([0.0, 1.0 / 60.0, 1.0, 1.0 + 1.0 / 60.0].into_iter()), [Some(0), Some(1), Some(60), Some(61)]);
    }

    #[test]
    fn a_quality_goes_by_its_name() {
        for q in Quality::ALL {
            assert_eq!(Quality::named(q.name()), Some(q));
        }
        assert_eq!(Quality::named(" Small "), Some(Quality::Small));
        assert_eq!(Quality::named("tiny"), None);
    }

    /// With each encoder that works here; skipped without ffmpeg.
    #[test]
    fn a_lower_quality_is_a_smaller_file() {
        for i in 0..2 {
            let sizes: Vec<usize> = Quality::ALL
                .into_iter()
                .map_while(|q| {
                    // A moving picture with some grain: a flat one is as small at any quality.
                    let moving = format!("testsrc2=size=1280x720:rate={FPS}:duration=1,noise=alls=12:allf=t");
                    let out = ffmpeg().args(["-f", "lavfi", "-i", &moving, "-pix_fmt", "nv12"]).args(&q.encoders()[i]).args(["-f", "h264", "-"]).output().ok()?;
                    out.status.success().then_some(out.stdout.len())
                })
                .collect();
            println!("{}: {sizes:?}", Quality::High.encoders()[i][1]);
            match sizes[..] {
                [] => println!("skipped: it doesn't work here"),
                [high, medium, small] => assert!(high > medium && medium > small, "{sizes:?}"),
                _ => panic!("it works at some qualities only: {sizes:?}"),
            }
        }
    }

    #[test]
    fn sound_goes_where_it_was_due() {
        let start = Instant::now() + Duration::from_secs(1);
        let at = |ms: i64| if ms < 0 { start - Duration::from_millis(-ms as u64) } else { start + Duration::from_millis(ms as u64) };
        let mut t = SoundTrack { out: Vec::new(), start, rate: 1000.0, written: 0 };
        // 20 ms, the first half from before the start.
        t.add(at(-10), &[[1; 20], [2; 20]].concat()).unwrap();
        // A little late: still follows on.
        t.add(at(12), &[3; 20]).unwrap();
        // After a gap.
        t.add(at(120), &[4; 20]).unwrap();
        let s: Vec<i16> = t.out.chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(s, [vec![2; 20], vec![3; 20], vec![0; 200], vec![4; 20]].concat());
        assert_eq!(t.written, 130);
    }
}
