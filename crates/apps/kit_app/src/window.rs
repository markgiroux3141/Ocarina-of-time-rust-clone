//! The window a project is played in.

use std::time::Instant;

use anyhow::Result;
use eframe::egui;
use eng_app::ViewportTarget;
use eng_app::record::{Recorder, Sound};
use eng_input::device::{PadConfig, Pads, merge};
use eng_render::Renderer;
use kit_play::PlayExt;
use kit_world::save::PlaySeed;

use crate::draw::{SceneGfx, draw_frame};
use crate::session::{Session, Start};

/// How often the project's files are looked at, in seconds.
const LOOK_EVERY: f32 = 0.5;

const KEYS: &str = "WASD stick (Shift walks), Space A, E B, Q target, R shield, J K L I the C buttons, Enter pause\n\
    F1 collision, F2 this, F5 start again, F8 record a video (F8 again stops), F9 the saved game, F6 copy where Link stands (for place.json), F7 smooth or sharp far away, Tab child or adult, Backspace back to the entrance";

struct App {
    device: wgpu::Device,
    queue: wgpu::Queue,
    render_state: egui_wgpu::RenderState,
    renderer: Renderer,
    gfx: SceneGfx,
    session: Session,
    pads: Option<Pads>,
    target: ViewportTarget,
    recorder: Recorder,
    /// Held: dropping it stops the sound.
    audio: Option<eng_audio::output::AudioOutput>,
    last: Instant,
    looked: Instant,
    show_wire: bool,
    show_info: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext, session: Session, sound: bool, smooth_afar: bool) -> Result<App> {
        let (device, queue, render_state) = eng_app::wgpu_state(cc)?;
        let mut renderer = Renderer::new(&device, &queue);
        renderer.smooth_afar = smooth_afar;
        let pack = &session.world.assets.pack;
        let gfx = SceneGfx::new(pack)?;
        let pads = Pads::new(PadConfig::find(&std::env::current_dir()?, "oot.toml")).map_err(|e| log::warn!("no pad: {e:#}")).ok();
        let audio = sound.then(|| pack.audio_data().and_then(eng_audio::output::AudioOutput::start)).and_then(|r| r.map_err(|e| log::warn!("no sound: {e:#}")).ok());
        let now = Instant::now();
        Ok(App { device, queue, render_state, renderer, gfx, session, pads, target: ViewportTarget::default(), recorder: Recorder::default(), audio, last: now, looked: now, show_wire: false, show_info: false })
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let pressed = |k| ctx.input(|i| i.key_pressed(k));
        self.show_wire ^= pressed(egui::Key::F1);
        self.show_info ^= pressed(egui::Key::F2);
        if pressed(egui::Key::F7) {
            self.renderer.smooth_afar ^= true;
            self.gfx.forget();
        }
        let r = if pressed(egui::Key::F5) {
            self.session.restart()
        } else if pressed(egui::Key::F9) {
            self.session.carry_on()
        } else if pressed(egui::Key::Tab) {
            self.session.change_age()
        } else {
            Ok(())
        };
        if let Err(e) = r {
            log::error!("{e:#}");
        }
        if pressed(egui::Key::F6) {
            ctx.copy_text(self.session.here());
        }
        if pressed(egui::Key::Backspace) {
            self.session.play.trigger_void_out();
        }
    }

    fn tick(&mut self, dt: f32) {
        let w = &mut self.session.play;
        // Played, not scripted: the random numbers from the clock.
        if w.save.play_seed != PlaySeed::Clock {
            w.save.play_seed = PlaySeed::Clock;
            w.rand = w.save.play_seed.rand();
        }
        w.rumble.has_pak = self.pads.as_ref().is_some_and(|p| p.has_motor());
        // The audio library's view back before each update, what the update asked of it after.
        let audio = &self.audio;
        w.advance_with(
            dt,
            |a| {
                if let Some(out) = audio {
                    a.set_view(out.take_view());
                }
            },
            |a| {
                let ops = a.take_ops();
                if let Some(out) = audio {
                    out.send_ops(ops);
                }
            },
        );
        if let Some(p) = &mut self.pads {
            p.rumble(w.rumble.strength());
        }
        if let Err(e) = self.session.after_update() {
            log::error!("{e:#}");
        }
    }

    /// What's wrong with the project and what its scripts got wrong, then (F2) where Link is and the keys.
    fn text(&self) -> String {
        let s = &self.session;
        let mut t = String::new();
        if let Some(e) = &s.stuck {
            t += &format!("The files have changed, but can't be played yet:\n  {e}\n");
        }
        for p in s.problems() {
            t += &format!("{p}\n");
        }
        for w in &s.play.troubles {
            t += &format!("{w}\n");
        }
        if self.show_info {
            t += &format!("{} | {} | {}\n{KEYS}", s.project.info.name, s.place(), s.here());
        }
        t.trim_end().to_string()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        if let Some(p) = &mut self.pads {
            p.update();
        }
        self.session.play.poll(merge(self.pads.as_ref().and_then(|p| p.state()), &eng_app::keyboard(&ctx)));
        self.keys(&ctx);
        self.recorder.keys(&ctx, &self.session.project.info.name);
        if self.looked.elapsed().as_secs_f32() >= LOOK_EVERY {
            self.looked = now;
            if self.session.keep_up() {
                self.gfx.forget();
            }
        }
        self.tick(dt);

        let frame = self.session.play.render_frame();
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            let avail = ui.available_size();
            let ppp = ui.ctx().pixels_per_point();
            let window = (((avail.x * ppp) as u32).max(1), ((avail.y * ppp) as u32).max(1));
            // Recorded, it's drawn at the video's size.
            let video = self.recorder.size();
            let (w, h) = video.unwrap_or(window);
            let id = self.target.ensure(&self.device, &self.render_state, w, h);
            let depths = draw_frame(&mut self.renderer, &self.device, &self.queue, self.target.target(), &mut self.gfx, &self.session.play, &frame, self.show_wire);
            // Environment_GraphCallback: the depths under the sun and the glowing lights, for the
            // next update.
            if let Some(d) = depths {
                self.session.play.environment_graph_callback(&d);
            }
            let audio = &self.audio;
            self.recorder.frame(&self.device, &self.queue, self.target.target(), || audio.as_ref().map(|a| Sound { rate: a.rate, pieces: a.listen() }));
            let rect = if video.is_some() { eng_app::show_tall(ui, id, (w, h)) } else { ui.add(egui::Image::new((id, avail))).rect };
            self.recorder.show(ui, rect);
            let text = self.text();
            if !text.is_empty() {
                let painter = ui.painter_at(rect);
                let galley = painter.layout(text, egui::FontId::proportional(14.0), egui::Color32::WHITE, rect.width() - 28.0);
                let r = egui::Rect::from_min_size(rect.min + egui::vec2(8.0, 8.0), galley.size() + egui::vec2(12.0, 8.0));
                painter.rect_filled(r, 4.0, egui::Color32::from_black_alpha(170));
                painter.galley(r.min + egui::vec2(6.0, 4.0), galley, egui::Color32::WHITE);
            }
        });
        ctx.request_repaint();
    }
}

/// Plays a project in a window until it's closed.
pub fn run(start: Start, sound: bool, smooth_afar: bool, size: (u32, u32)) -> Result<()> {
    let session = Session::new(start)?;
    for p in session.problems() {
        println!("{p}");
    }
    for n in &session.world.notes {
        println!("note: {n}");
    }
    let p = session.play.player();
    println!("{}: {} Link in {}", session.project.info.name, if p.adult { "adult" } else { "child" }, session.place());
    let title = session.project.info.name.clone();
    eng_app::run_window("kit", &title, [size.0 as f32, size.1 as f32], move |cc| App::new(cc, session, sound, smooth_afar))
}
