//! Plays projects (docs/engine/PROJECT-FORMAT.md). The drawing started as a copy of the port's
//! client (`oot`); the binary, `kit`, also makes and checks projects.

pub mod draw;
pub mod looks;
pub mod meshes;
pub mod rooms;
pub mod save;
pub mod session;
pub mod speed;
pub mod things_page;
pub mod window;

use std::path::Path;

use anyhow::Result;
use eng_input::pad::{BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, PadState};
use glam::Vec3;
use kit_world::play::scripted_input;

use session::{Session, Start};

/// The picture after what's held on the `pad`, update by update, without a window. (A game saved
/// meanwhile isn't written.)
pub fn picture(start: Start, pad: &[PadState], view: Option<(Vec3, Vec3)>, smooth_afar: bool, to: &Path) -> Result<()> {
    const SIZE: (u32, u32) = (960, 720);
    let mut s = Session::new(start)?;
    // The ocarina is played by the audio's updates.
    if pad.iter().any(|p| p.button & (BTN_CLEFT | BTN_CDOWN | BTN_CRIGHT) != 0) {
        let data = s.world.assets.pack.audio_data()?;
        s.play.audio_side = Some(Box::new(kit_world::audio::offline::OfflineAudio::new(&data, false)));
    }
    let mut prev = PadState::default();
    for (k, &cur) in pad.iter().enumerate() {
        if let Some((eye, at)) = view.filter(|_| k + 2 == pad.len().max(2)) {
            s.play.watch(eye, at, 100);
        }
        s.play.tick_with(scripted_input(prev, cur));
        prev = cur;
    }
    let (device, queue) = eng_render::headless_on(eng_render::windows_backend())?;
    let mut r = eng_render::Renderer::new(&device, &queue);
    r.smooth_afar = smooth_afar;
    let mut gfx = draw::SceneGfx::new(&s.world.assets.pack)?;
    let target = eng_render::Target::new(&device, SIZE.0, SIZE.1);
    let frame = s.play.current_frame();
    draw::draw_frame(&mut r, &device, &queue, &target, &mut gfx, &s.play, &frame, false);
    eng_app::save_png(to, SIZE.0, SIZE.1, &target.read_rgba(&device, &queue)?)
}
