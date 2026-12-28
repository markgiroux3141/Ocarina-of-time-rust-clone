//! The whole editor run without a window: what's clicked and typed is found by its words on the
//! screen, and the screen can be kept as a picture (`UI_PICTURES`, a folder).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use eframe::egui_wgpu::{self, wgpu};

use kit_project::Kind;

use super::super::{App, Options, Sel, Tool, widgets};
use super::*;

const SIZE: Vec2 = Vec2::new(1600.0, 960.0);

struct Screen {
    app: App,
    ctx: egui::Context,
    rs: Option<egui_wgpu::RenderState>,
    time: f64,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl Screen {
    fn open(doc: Option<&Path>, gpu: bool) -> Screen {
        let ctx = egui::Context::default();
        let mut cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let rs = gpu.then(|| {
            let instance = wgpu::Instance::default();
            pollster::block_on(egui_wgpu::RenderState::create(&egui_wgpu::WgpuConfiguration::default(), &instance, None, egui_wgpu::RendererOptions::default())).unwrap()
        });
        cc.wgpu_render_state = rs.clone();
        let app = App::new(&cc, Options { doc: doc.map(Path::to_path_buf), theme: None, textures: None, kit: None, select: None });
        let mut s = Screen { app, ctx, rs, time: 0.0, shapes: vec![] };
        s.settle();
        s
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 30.0;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)), time: Some(self.time), focused: true, events, ..Default::default() };
        let app = &mut self.app;
        let out = self.ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest()));
        if let Some(rs) = &self.rs {
            let mut r = rs.renderer.write();
            for (id, all) in &out.textures_delta.set {
                all.iter().for_each(|d| r.update_texture(&rs.device, &rs.queue, *id, d));
            }
        }
        self.shapes = out.shapes;
    }

    /// Runs until the level's built, the models are written and the checks are in.
    fn settle(&mut self) {
        let until = Instant::now() + Duration::from_secs(40);
        let mut quiet = 0;
        while quiet < 8 && Instant::now() < until {
            self.frame(vec![]);
            let busy = self.app.building() || self.app.world.as_mut().is_some_and(|w| w.exports.busy());
            quiet = if busy { 0 } else { quiet + 1 };
            std::thread::sleep(Duration::from_millis(if busy { 15 } else { 40 }));
        }
        assert!(quiet >= 8, "it's still busy");
    }

    /// Where `text` is on the screen: the `n`th.
    fn find(&self, text: &str, n: usize) -> Option<Rect> {
        fn look(s: &egui::Shape, clip: Rect, text: &str, out: &mut Vec<Rect>) {
            match s {
                egui::Shape::Text(t) if t.galley.text() == text => {
                    let r = t.visual_bounding_rect().intersect(clip);
                    if r.is_positive() {
                        out.push(r);
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| look(s, clip, text, out)),
                _ => {}
            }
        }
        let mut out = vec![];
        self.shapes.iter().for_each(|s| look(&s.shape, s.clip_rect, text, &mut out));
        out.get(n).copied()
    }

    fn click_at(&mut self, p: Pos2, times: usize) {
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..times {
            for pressed in [true, false] {
                self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
            }
        }
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }

    fn click(&mut self, text: &str) {
        self.click_nth(text, 0);
    }

    fn click_nth(&mut self, text: &str, n: usize) {
        let at = self.sure(text, n).center();
        self.click_at(at, 1);
    }

    fn sure(&self, text: &str, n: usize) -> Rect {
        self.find(text, n).unwrap_or_else(|| panic!("there's no \"{text}\" on the screen: {:?}", self.words()))
    }

    /// Everything written on the screen.
    fn words(&self) -> Vec<String> {
        fn look(s: &egui::Shape, out: &mut Vec<String>) {
            match s {
                egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| look(s, out)),
                _ => {}
            }
        }
        let mut out = vec![];
        self.shapes.iter().for_each(|s| look(&s.shape, &mut out));
        out
    }

    /// Clicks the control `label` is beside: the value of its row.
    fn click_beside(&mut self, label: &str) {
        let r = self.sure(label, 0);
        self.click_at(Pos2::new(r.left() + widgets::LABEL_W + 30.0, r.center().y), 1);
    }

    /// Writes over what the field beside `label` says.
    fn fill(&mut self, label: &str, text: &str) {
        self.click_beside(label);
        self.key(Key::A, CTRL);
        self.write(text);
        self.key(Key::Enter, Modifiers::NONE);
    }

    /// Chooses `what` from the list that's open, by searching for it.
    fn choose(&mut self, what: &str) {
        self.write(what);
        self.key(Key::Enter, Modifiers::NONE);
        self.frame(vec![]);
    }

    /// Clicks `what` in the list beside `label`, wherever in it that is.
    fn pick(&mut self, label: &str, what: &str) {
        let r = self.sure(label, 0);
        self.click_beside(label);
        for _ in 0..60 {
            if self.find(what, 0).is_some() {
                // (it glides on a little)
                (0..20).for_each(|_| self.frame(vec![]));
                return self.click(what);
            }
            self.scroll(Pos2::new(r.left() + widgets::LABEL_W + 40.0, r.bottom() + 60.0), -150.0);
        }
        panic!("there's no {what:?} in the list of {label:?}");
    }

    fn world(&mut self) -> &mut World {
        self.app.world.as_mut().unwrap()
    }

    fn thing(&self, id: &str) -> &Thing {
        self.place().things.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("there's no {id}"))
    }

    fn undo(&mut self) {
        self.key(Key::Z, CTRL);
        self.settle();
    }

    fn save(&mut self) {
        self.key(Key::S, CTRL);
        self.settle();
        assert!(!self.app.dirty(), "{}", self.app.status);
    }

    fn problems(&mut self) -> Vec<String> {
        self.settle();
        self.app.world_problems().iter().map(|p| p.to_string()).collect()
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
        for k in 1..=6 {
            self.frame(vec![Event::PointerMoved(from.lerp(to, k as f32 / 6.0))]);
        }
        self.frame(vec![Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
        self.frame(vec![]);
    }

    fn scroll(&mut self, at: Pos2, by: f32) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, by), phase: egui::TouchPhase::Move, modifiers: Modifiers::NONE }]);
        // it glides there
        (0..30).for_each(|_| self.frame(vec![]));
    }

    fn write(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.into())]);
        self.frame(vec![]);
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(vec![Event::ModifiersChanged(modifiers)]);
        for pressed in [true, false] {
            self.frame(vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }]);
        }
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    }

    /// A spot of the place, in the plan.
    fn on_plan(&self, p: P2) -> Pos2 {
        self.app.view.to_screen(p)
    }

    fn place(&self) -> &Place {
        self.app.world.as_ref().unwrap().place()
    }

    fn picture(&mut self, name: &str) {
        let (Some(rs), Some(dir)) = (self.rs.clone(), std::env::var_os("UI_PICTURES").map(PathBuf::from)) else { return };
        // once more, for what was only just measured
        self.frame(vec![]);
        let (w, h) = (SIZE.x as u32, SIZE.y as u32);
        let jobs = self.ctx.tessellate(std::mem::take(&mut self.shapes), 1.0);
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let tex = rs.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: rs.target_format,
            usage,
            view_formats: &[],
        });
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: [w, h], pixels_per_point: 1.0 };
        let mut enc = rs.device.create_command_encoder(&Default::default());
        let mut r = rs.renderer.write();
        r.update_buffers(&rs.device, &rs.queue, &mut enc, &jobs, &screen);
        {
            let view = tex.create_view(&Default::default());
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
            let attachment = wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(attachment)], ..Default::default() }).forget_lifetime();
            r.render(&mut pass, &jobs, &screen);
        }
        let row = (w * 4).next_multiple_of(256);
        let buf =
            rs.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        enc.copy_texture_to_buffer(tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout }, size);
        rs.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        rs.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buf.slice(..).get_mapped_range().unwrap();
        let bgra = matches!(rs.target_format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let img = image::RgbaImage::from_fn(w, h, |x, y| {
            let i = (y * row + x * 4) as usize;
            let p = &data[i..i + 4];
            image::Rgba(if bgra { [p[2], p[1], p[0], 255] } else { [p[0], p[1], p[2], 255] })
        });
        img.save(dir.join(format!("{name}.png"))).unwrap();
        drop(r);
        self.frame(vec![]);
    }
}

/// A copy of a world, to do as one likes with.
fn copy(from: &Path, name: &str) -> PathBuf {
    fn all(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let to = to.join(e.file_name());
            if e.path().is_dir() { all(&e.path(), &to) } else { assert!(std::fs::copy(e.path(), &to).is_ok()) }
        }
    }
    let to = scratch(name);
    all(from, &to);
    to
}

/// An empty folder of the test's own.
fn scratch(name: &str) -> PathBuf {
    let to = std::env::temp_dir().join(format!("editor_world_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    to
}

/// Pictures of the panels, of a world there is: `UI_WORLD` (a copy of it's used). `UI_PICTURES=folder
/// cargo test -p overworld_editor --release pictures_of_a_world -- --ignored`.
#[test]
#[ignore]
fn pictures_of_a_world() {
    let Some(from) = std::env::var_os("UI_WORLD").map(PathBuf::from) else { return };
    let folder = copy(&from, "pictures");
    let mut s = Screen::open(Some(&folder), true);
    s.picture("1_open");
    let find = |s: &Screen, id: &str| Sel::Thing(s.place().things.iter().position(|t| t.id == id).unwrap());
    for (n, id) in [("2_gate", "gate"), ("3_dampe", "dampe"), ("4_owl", "owl"), ("5_sign", "welcome"), ("6_torch", "torch_1"), ("6_shop", "shop")] {
        if s.place().things.iter().any(|t| t.id == id) {
            s.app.sel = find(&s, id);
            s.app.frame_sel();
            s.frame(vec![]);
            s.settle();
            s.picture(n);
        }
    }
    s.app.set_tool(Tool::Thing);
    s.frame(vec![]);
    s.app.wui.settings = true;
    s.settle();
    s.picture("7_palette");
    s.app.wui.settings = false;
    s.app.wui.facts = true;
    s.settle();
    s.picture("8_story");
    s.app.wui.facts = false;
    for (k, c) in s.app.world.as_ref().unwrap().project.conversations.keys().cloned().collect::<Vec<_>>().iter().enumerate() {
        s.app.wui.talk = Some(c.clone());
        s.settle();
        s.picture(&format!("9_talk_{k}"));
    }
    s.app.wui.talk = None;
    let other: Vec<String> = s.app.world.as_ref().unwrap().project.places.keys().cloned().collect();
    for p in other {
        s.app.go_to_place(&p);
        s.app.show_level = true;
        s.settle();
        s.picture(&format!("10_place_{p}"));
    }
    s.app.show_level = false;
    s.app.add_place_of(&Path::new(ROOT).join("crates/tools/overworld/examples/sketch/sketch_hills.json"), "hills").unwrap();
    s.settle();
    for (k, p) in ["people/dampe", "chests/big", "exits/box", "torches/timed"].iter().enumerate() {
        s.app.wui.prefab = p.to_string();
        s.app.place_mark([k as f64 * 150.0, 100.0], None);
    }
    s.app.sel = Sel::Thing(1);
    s.app.frame_sel();
    s.settle();
    s.picture("11_drawn");
    drop(s);
    let _ = std::fs::remove_dir_all(folder);
}

/// A new world in a folder of the test's own, as File > New world makes it.
fn made(name: &str) -> (Screen, PathBuf) {
    let folder = scratch(name).join(name);
    let mut s = Screen::open(None, std::env::var_os("UI_PICTURES").is_some());
    s.app.new_world(&folder);
    s.settle();
    assert!(s.app.world.is_some(), "{}", s.app.status);
    (s, folder)
}

fn gone(folder: &Path) {
    let _ = std::fs::remove_dir_all(folder.parent().unwrap());
}

const CTRL: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true };

/// Nothing in the panels asks for more room than there is: they'd grow wider every frame.
#[test]
fn the_panels_stay_as_wide_as_they_are() {
    let (mut s, folder) = made("wide");
    let all: Vec<_> = s.app.world.as_ref().unwrap().kinds.prefabs.iter().map(|p| p.name).collect();
    let kinds = s.world().kinds.clone();
    s.world().project.info.facts.insert("eggs".into(), Default::default());
    for (i, p) in all.iter().enumerate() {
        let place = s.app.world.as_mut().unwrap().place_mut();
        // with something said for every setting it has
        let all = kinds.prefab(p).unwrap().settings.iter().map(|s| {
            let v = match s.kind {
                Kind::YesNo(on) => serde_json::json!(!on),
                Kind::Number(from, to, _) => ((from + to) / 2.0).into(),
                Kind::Choice(names) => names[names.len() - 1].into(),
                Kind::When => "thing_1.on and not eggs >= 3 or time from 18:00 to 21:00 and (day or has bow)".into(),
                Kind::Text(_) => "What it says\n\nin two boxes.".into(),
                Kind::Size(d) => serde_json::json!(d.map(|n| n * 3.0)),
                Kind::Color(_) => "#c08040".into(),
                Kind::Values => serde_json::json!({ "one": 1, "another": "word" }),
                Kind::Goods => serde_json::json!([{"item": "hookshot", "price": 120, "name": "An old hookshot with a name that is long", "says": "It pulls.", "left": 2, "when": "day and has bow"}, null, "deku_shield"]),
                _ => "something".into(),
            };
            (s.name.to_string(), v)
        });
        let all = all.collect();
        place.things.push(Thing {
            id: format!("thing_{i}"),
            prefab: p.to_string(),
            at: [i as f32 * 50.0 - 700.0, 0.0, 0.0],
            facing: Default::default(),
            when: Some(kit_project::Condition::All(vec![kit_project::Condition::Day, kit_project::Condition::Has("lens_of_truth".into())])),
            rooms: vec![],
            settings: all,
        });
    }
    s.settle();
    // the plan is what the panels leave
    let was = s.app.view.rect;
    let mut wide = vec![];
    for (i, p) in all.iter().enumerate() {
        s.app.sel = Sel::Thing(i);
        s.ctx.data_mut(|d| d.clear());
        (0..2).for_each(|_| s.frame(vec![]));
        let before = s.app.view.rect;
        (0..12).for_each(|_| s.frame(vec![]));
        let after = s.app.view.rect;
        if (after.width() - before.width()).abs() > 0.5 {
            wide.push((*p, before.width() - after.width()));
        }
    }
    gone(&folder);
    assert!(wide.is_empty(), "from {was:?}: {wide:?}");
}

/// Nor do the windows.
#[test]
fn the_windows_stay_as_wide_as_they_are() {
    let (mut s, folder) = made("windows");
    let talk = r#"{"lines": [
        {"id": "first", "when": "day and has bow", "says": "Hello!", "choices": [{"says": "Yes", "costs": 20, "too_poor": "poor", "sets": {"eggs": 3}, "gives": "bow"}, {"says": "No", "then": "poor"}]},
        {"id": "poor", "says": "Off with you.", "once": true, "gestures": [{"box": 2, "does": "a_gesture_with_quite_a_long_name"}], "sets": {"eggs": 1}, "gives": "bow", "then": "first"}]}"#;
    let w = s.world();
    w.project.conversations.insert("chat".into(), serde_json::from_str(talk).unwrap());
    w.project.info.facts.insert("eggs".into(), Default::default());
    s.app.wui.adding = None;
    let mut wide = vec![];
    for what in ["conversation", "The world", "Story", "add a place", "level settings"] {
        s.app.wui.talk = (what == "conversation").then(|| "chat".into());
        s.app.wui.settings = what == "The world";
        s.app.wui.facts = what == "Story";
        s.app.wui.adding = (what == "add a place").then(windows::Adding::blank);
        s.app.show_level = what == "level settings";
        (0..6).for_each(|_| s.frame(vec![]));
        let width = |s: &Screen| s.ctx.memory(|m| m.area_rect(egui::Id::new(what))).unwrap_or_else(|| panic!("no window {what}")).width();
        let before = width(&s);
        (0..12).for_each(|_| s.frame(vec![]));
        if (width(&s) - before).abs() > 0.5 {
            wide.push((what, before, width(&s)));
        }
    }
    gone(&folder);
    assert!(wide.is_empty(), "{wide:?}");
}

/// A world made with the mouse and the keyboard, saved, and opened again as it was.
#[test]
fn a_world_made_by_hand_is_saved_and_opened_as_it_was() {
    let (mut s, folder) = made("by_hand");
    s.key(Key::C, Modifiers::NONE);
    s.click("Search: pot, chest, door…");
    s.write("floor");
    s.click("Floor switch");
    let at = s.on_plan([-300.0, 100.0]);
    s.click_at(at, 1);
    s.click("floor");
    s.key(Key::A, CTRL);
    s.write("bars");
    s.click("Small bars");
    let at = s.on_plan([200.0, 300.0]);
    s.click_at(at, 1);
    let ids: Vec<_> = s.place().things.iter().map(|t| (t.id.clone(), t.at)).collect();
    assert_eq!(ids, [("switch".to_string(), [-300.0, 0.0, -100.0]), ("gate".to_string(), [200.0, 0.0, -300.0])]);
    assert_eq!(s.app.sel, Sel::Thing(1));
    // a gate needs to know when to open: it says so until it does
    assert!(s.problems().iter().any(|p| p.contains("opens_when")), "{:?}", s.problems());
    let r = s.sure("Opens when", 0);
    s.click_at(Pos2::new(r.left() + 60.0, r.bottom() + 20.0), 1);
    s.choose("switch.on");
    assert_eq!(s.thing("gate").settings["opens_when"], "switch.on");
    assert_eq!(s.problems(), [""; 0]);
    // what's named follows its name
    s.app.sel = Sel::Thing(0);
    s.frame(vec![]);
    s.fill("Name", "old switch");
    assert_eq!(s.thing("gate").settings["opens_when"], "old_switch.on");
    // dragged, and turned by the keys
    let (from, to) = (s.on_plan([-300.0, 100.0]), s.on_plan([-100.0, -200.0]));
    s.drag(from, to);
    let t = s.thing("old_switch");
    assert!((t.at[0] + 100.0).abs() < 8.0 && (t.at[2] - 200.0).abs() < 8.0, "{:?}", t.at);
    let was = t.facing.0;
    s.key(Key::E, Modifiers::NONE);
    assert_ne!(s.thing("old_switch").facing.0, was);
    s.save();
    let (project, doc) = (s.world().project.clone(), s.app.doc.clone());
    drop(s);
    assert!(folder.join("places/start/model/level.json").is_file());
    assert!(folder.join("places/start/shape.json").is_file());
    let s = Screen::open(Some(&folder), false);
    let w = s.app.world.as_ref().unwrap();
    assert_eq!((&w.project.places, &w.project.info), (&project.places, &project.info));
    assert_eq!(s.app.doc, doc);
    assert!(w.drawn && !s.app.dirty());
    drop(s);
    gone(&folder);
}

/// Ground drawn in a place: what stands on it comes with it, in the same step.
#[test]
fn what_stands_on_the_ground_moves_with_it() {
    let (mut s, folder) = made("ground");
    let put = |id: &str, y: f32| Thing { id: id.into(), prefab: "pots/clay".into(), at: [100.0, y, 100.0], facing: Default::default(), when: None, rooms: vec![], settings: Default::default() };
    s.world().place_mut().things = vec![put("on_it", 0.0), put("over_it", 50.0)];
    s.settle();
    let mut doc = serde_json::to_value(&s.app.doc).unwrap();
    doc["outline"]["z"] = 120.into();
    s.app.doc = serde_json::from_value(doc).unwrap();
    s.settle();
    assert_eq!((s.thing("on_it").at[1], s.thing("over_it").at[1]), (120.0, 50.0));
    s.undo();
    assert_eq!((s.thing("on_it").at[1], s.thing("over_it").at[1]), (0.0, 50.0));
    assert_eq!(s.app.doc.outline.z, 0.0);
    drop(s);
    gone(&folder);
}

/// A door, a start and a way out go to their spots in a house's doorway, and along with the house.
#[test]
fn doors_go_in_the_doorways_of_houses() {
    let (mut s, folder) = made("fronts");
    if s.app.kit.as_ref().is_none_or(|k| k.get("kak_boss_house").is_none()) {
        return eprintln!("skipped: no kit pieces");
    }
    s.app.layout = super::super::Layout::Plan;
    s.app.view.fit([-600.0, -600.0, 600.0, 600.0]);
    let prop = |piece: &str, at: P2| serde_json::from_value(serde_json::json!({ "piece": piece, "at": at, "yaw": -90 })).unwrap();
    s.app.doc.props = vec![prop("kak_boss_house", [-200.0, 0.0]), prop("mido_house", [100.0, -300.0])];
    s.settle();
    let click = |s: &mut Screen, tool: Tool, prefab: &str, p: P2| {
        s.app.set_tool(tool);
        s.app.wui.prefab = prefab.into();
        s.frame(vec![]);
        let at = s.on_plan(p);
        s.click_at(at, 1);
        s.app.set_tool(Tool::Select);
        s.settle();
    };
    // turned to the east, its door is 175 out from its middle and 95 to the north
    click(&mut s, Tool::Thing, "doors/field", [0.0, 70.0]);
    let door = s.place().things[0].clone();
    assert_eq!((door.at, door.facing.0), ([-25.0, 0.0, -95.0], 90.0));
    click(&mut s, Tool::Spawn, "", [20.0, 85.0]);
    let out = *s.place().spawns.values().find(|w| w.walks_in).expect("a start before the door");
    assert_eq!((out.at, out.facing.0), ([8.0, 0.0, -95.0], 90.0));
    s.picture("fronts");

    // the open doorway of the other gets a way out that fills it, from its own panel
    s.app.sel = Sel::Prop(1);
    s.frame(vec![]);
    s.frame(vec![]);
    s.picture("fronts_house");
    s.click("Make it a way in");
    s.settle();
    let exit = s.place().things[1].clone();
    assert_eq!((exit.prefab.as_str(), &exit.settings["size"]), ("exits/box", &serde_json::json!([60.0, 100.0, 60.0])));
    assert!(s.place().spawns.contains_key(&exit.id));
    s.picture("fronts_exit");

    // the house is moved and turned, and they go along, in the same step
    s.app.doc.props[0] = serde_json::from_value(serde_json::json!({ "piece": "kak_boss_house", "at": [-300, 100], "yaw": 0 })).unwrap();
    s.settle();
    assert_eq!((s.place().things[0].at, s.place().things[0].facing.0), ([-395.0, 0.0, -275.0], 0.0));
    let out = |s: &Screen| s.place().spawns.values().find(|w| w.walks_in && w.facing.0 == 0.0).map(|w| w.at);
    assert_eq!(out(&s), Some([-395.0, 0.0, -308.0]));
    assert_eq!(s.place().things[1], exit, "the other house's stays");
    s.undo();
    assert_eq!((s.place().things[0].at, out(&s)), (door.at, None));

    // dragged away by hand, it's an ordinary door
    let (a, b) = (s.on_plan([-25.0, 95.0]), s.on_plan([200.0, 300.0]));
    s.drag(a, b);
    s.settle();
    assert_eq!(s.place().things[0].at, [200.0, 0.0, -300.0]);
    drop(s);
    gone(&folder);
}

/// What the selected thing gets to is drawn, and how big it is said.
#[test]
fn what_a_thing_reaches_is_shown() {
    let (mut s, folder) = made("reaches");
    let gpu = s.rs.is_some();
    s.app.layout = if gpu { super::super::Layout::Split } else { super::super::Layout::Plan };
    s.app.view.fit([-400.0, -400.0, 400.0, 400.0]);
    let put = |id: &str, prefab: &str, at: [f32; 3]| Thing { id: id.into(), prefab: prefab.into(), at, facing: Default::default(), when: None, rooms: vec![], settings: Default::default() };
    s.world().place_mut().things = vec![put("ladder", "ladders/falling", [0.0, 280.0, 0.0]), put("fence", "gates/fence", [0.0, 0.0, 0.0]), put("call", "spots/navi_calls", [150.0, 0.0, -100.0])];
    s.world().place_mut().things[2].settings.insert("within".into(), 120.into());
    s.settle();
    for (i, says) in ["falls 280", "open: 150", "within 120"].iter().enumerate() {
        assert!(s.find(says, 0).is_none());
        s.app.sel = Sel::Thing(i);
        s.app.frame_sel();
        (0..3).for_each(|_| s.frame(vec![]));
        s.sure(says, 0);
        s.picture(&format!("reach_{i}"));
        s.frame(vec![]);
    }
    drop(s);
    gone(&folder);
}

/// Undo goes back through what was done in other places too, and what's saved is what there is.
#[test]
fn undo_goes_back_across_places() {
    let (mut s, folder) = made("undo");
    s.app.add_place("cave", new_place(), Some(edit::blank_doc()));
    s.settle();
    s.app.set_tool(Tool::Thing);
    s.app.place_mark([10.0, 20.0], None);
    s.settle();
    s.app.set_tool(Tool::Spawn);
    s.app.place_mark([50.0, 20.0], None);
    s.settle();
    s.save();
    assert!(folder.join("places/cave/shape.json").is_file());
    s.app.go_to_place("start");
    s.settle();
    s.app.set_tool(Tool::Thing);
    s.app.wui.prefab = "doors/plain".into();
    s.app.place_mark([0.0, 0.0], None);
    if let Some(t) = s.world().place_mut().things.last_mut() {
        t.settings.insert("leads_to".into(), "cave.start_2".into());
    }
    s.settle();
    // the ways to it follow its name, and so does its folder
    assert!(s.app.rename(&kit_project::Named::Place, "cave", "grotto"));
    s.settle();
    assert_eq!(s.thing("door").settings["leads_to"], "grotto.start_2");
    s.save();
    assert!(folder.join("places/grotto/shape.json").is_file() && !folder.join("places/cave").exists());
    assert_eq!(s.problems(), [""; 0]);
    s.undo();
    assert_eq!(s.thing("door").settings["leads_to"], "cave.start_2");
    s.undo();
    assert!(s.place().things.is_empty());
    // the spawn, then the pot, in the place they're in
    s.undo();
    assert_eq!(s.world().project.places["cave"].spawns.len(), 1);
    s.undo();
    assert!(s.world().project.places["cave"].things.is_empty());
    s.undo();
    assert_eq!(s.world().project.places.keys().collect::<Vec<_>>(), ["start"]);
    s.save();
    assert!(!folder.join("places/cave").exists() && !folder.join("places/grotto").exists());
    for _ in 0..6 {
        s.key(Key::Y, CTRL);
        s.settle();
    }
    s.save();
    assert!(folder.join("places/grotto/shape.json").is_file());
    drop(s);
    let mut s = Screen::open(Some(&folder), false);
    assert_eq!(s.world().project.places["grotto"].spawns.len(), 2);
    s.app.go_to_place("grotto");
    s.settle();
    assert!(s.app.drawn() && s.app.scene.is_some());
    drop(s);
    gone(&folder);
}

/// A level drawn before there were worlds, and a place of the original's, as places.
#[test]
fn a_level_and_a_place_of_the_originals_are_places_too() {
    let (mut s, folder) = made("places");
    let level = Path::new(ROOT).join("crates/tools/overworld/examples/sketch/sketch_hills.json");
    s.app.add_place_of(&level, "hills").unwrap();
    s.settle();
    assert_eq!(s.world().at, "hills");
    // the start has come down on the ground there is
    let start = s.place().spawns[kit_project::DEFAULT_SPAWN].at;
    let floor = s.app.floors.as_ref().unwrap().floor_z(world::plan(start)).unwrap();
    assert!((start[1] as f64 - floor).abs() < 1.0, "{start:?} {floor}");
    if kit_world::pack::GamePack::open_default().is_ok() {
        s.app.wui.adding = Some(windows::Adding::blank());
        s.settle();
        s.click("The original's");
        s.click("kokiri_forest");
        s.choose("graveyard");
        s.click("Add it");
        s.settle();
        assert!(!s.app.drawn() && s.app.scene.is_some(), "{}", s.app.status);
        assert_eq!(s.place().original.as_deref(), Some("graveyard"));
        assert!(!s.place().things.is_empty());
    }
    assert_eq!(s.problems(), [""; 0]);
    s.save();
    let places = s.world().project.places.clone();
    drop(s);
    let mut s = Screen::open(Some(&folder), false);
    assert_eq!(s.world().project.places, places);
    drop(s);
    gone(&folder);
}

/// What's put down in a dungeon of the original's is in the room it stands in, a door between the two
/// it stands between; and the ground that led out leads where one says.
#[test]
fn a_dungeon_has_rooms_and_ways_out() {
    if kit_world::pack::GamePack::open_default().is_err() {
        return;
    }
    let (mut s, folder) = made("rooms");
    s.app.add_original("tree", "deku_tree").unwrap();
    s.app.add_original("forest", "kokiri_forest").unwrap();
    s.settle();
    s.app.go_to_place("tree");
    s.settle();
    // what the original says of its doors is what's found by where they stand
    let doors: Vec<Thing> = s.place().things.iter().filter(|t| t.rooms.len() == 2).cloned().collect();
    assert!(doors.len() > 8, "{}", doors.len());
    let wrong: Vec<_> = doors.iter().map(|t| (&t.id, &t.rooms, s.app.rooms_here(&t.prefab, t.at, t.facing))).filter(|(_, a, b)| *a != b).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    let door = &doors[0];
    let ahead = [door.facing.0.to_radians().sin() as f64, door.facing.0.to_radians().cos() as f64];
    for (n, d) in [(0, -150.0), (1, 150.0)] {
        let at = world::plan(door.at);
        s.app.wui.prefab = "enemies/keese".into();
        s.app.set_tool(Tool::Thing);
        s.app.place_mark([at[0] + ahead[0] * d, at[1] + ahead[1] * d], Some(door.at[1] as f64 + 40.0));
        assert_eq!(s.place().things.last().unwrap().rooms, [door.rooms[n]]);
    }
    s.app.set_tool(Tool::Select);
    s.settle();
    let here = format!("room {}", door.rooms[1]);
    s.click(&here);
    s.choose("room 7");
    assert_eq!(s.thing("keese_2").rooms, [7]);
    s.click(&format!("It stands in {here}"));
    assert_eq!(s.thing("keese_2").rooms, [door.rooms[1]]);
    // a room's cleared once its enemies are beaten: something to ask for, and to go to
    let w = s.world();
    assert!(w.project.fact_uses(&w.kinds).iter().any(|f| f.name == format!("tree.room_{}.cleared", door.rooms[0])));
    s.app.go_to_spot(&kit_project::Spot::Thing { place: "tree".into(), thing: format!("room_{}", door.rooms[0]), setting: None });
    let first = s.place().things.iter().find(|t| t.prefab.starts_with("enemies/") && t.rooms == [door.rooms[0]]).unwrap().id.clone();
    assert_eq!(s.app.named(s.app.sel).unwrap().1, first);

    // the ground
    assert!(s.world().project.places["forest"].exits.contains(&"tree".to_string()), "{:?}", s.world().project.places["forest"].exits);
    s.app.go_to_spot(&kit_project::Spot::Exit("tree".into()));
    s.settle();
    let was = s.place().exits[0].clone();
    assert!(was.starts_with("forest."), "{was}");
    s.click(&was);
    let first = s.world().project.places.keys().find(|p| !["tree", "forest"].contains(&p.as_str())).unwrap().clone();
    s.choose(&format!("{first}."));
    assert!(s.place().exits[0].starts_with(&format!("{first}.")), "{:?}", s.place().exits);
    s.click("Show");
    s.undo();
    assert_eq!(s.place().exits[0], was);
    s.click("Go");
    s.settle();
    assert_eq!(s.world().at, "forest");
    assert_eq!(s.problems(), [""; 0]);
    s.picture("exits");
    drop(s);
    gone(&folder);
}

/// Somebody to talk to, what they say and what comes of it.
#[test]
fn a_conversation_is_made_from_who_says_it() {
    let (mut s, folder) = made("talk");
    s.app.set_tool(Tool::Thing);
    s.app.wui.prefab = "people/dampe".into();
    s.app.place_mark([0.0, 0.0], None);
    s.settle();
    // (its settings are below the fold)
    s.scroll(s.sure("SETTINGS", 0).center(), -300.0);
    let r = s.sure("Talks", 0);
    s.click_at(Pos2::new(r.left() + 60.0, r.bottom() + 20.0), 1);
    s.choose("Night Watch");
    assert_eq!(s.thing("dampe").settings["talks"], "night_watch");
    assert_eq!(s.app.wui.talk.as_deref(), Some("night_watch"));
    s.settle();
    s.click("Two");
    let lines = |s: &mut Screen| s.world().project.conversations["night_watch"].lines.clone();
    assert_eq!(lines(&mut s)[0].choices.len(), 2);
    s.scroll(s.sure("Hello!", 0).center(), -2000.0);
    s.click("+ Another line");
    assert_eq!(lines(&mut s).len(), 2);
    s.undo();
    assert_eq!(lines(&mut s).len(), 1);
    // a fact the first answer changes, made as it's named
    s.scroll(s.sure("+ Another line", 0).center(), 300.0);
    s.click_beside("Sets");
    s.choose("met dampe");
    assert_eq!(lines(&mut s)[0].choices[0].sets["met_dampe"], 1);
    assert!(s.world().project.info.facts.contains_key("met_dampe"));
    s.save();
    assert!(folder.join("conversations/night_watch.json").is_file());
    drop(s);
    gone(&folder);
}

/// Files changed by hand, or by another program, while the world's open.
#[test]
fn what_another_program_writes_is_read() {
    let (mut s, folder) = made("outside");
    let file = folder.join("places/start/place.json");
    let mut place: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let write = |v: &serde_json::Value| std::fs::write(&file, v.to_string()).unwrap();
    let wait = |s: &mut Screen| {
        std::thread::sleep(Duration::from_millis(1100));
        s.settle();
    };
    place["things"] = serde_json::json!([{ "id": "pot", "prefab": "pots/clay", "at": [0, 0, 0] }]);
    write(&place);
    wait(&mut s);
    assert_eq!(s.place().things.len(), 1);
    assert!(!s.app.dirty());
    s.undo();
    assert!(s.place().things.is_empty(), "it's a step like any other");
    // something unsaved here: nothing's thrown away
    place["things"] = serde_json::json!([]);
    place["hot"] = true.into();
    write(&place);
    s.app.place_mark([0.0, 0.0], None);
    wait(&mut s);
    assert!(s.app.wui.clash);
    drop(s);
    gone(&folder);
}

/// A dungeon drawn a room at a time: a door and a passage make their own openings, each room has its own
/// things, and a room that's moved, deleted or gone back to takes them along. `UI_KEEP_ROOMS`, a folder,
/// keeps it, to play.
#[test]
fn rooms_are_drawn_beside_each_other() {
    let gpu = std::env::var_os("UI_PICTURES").is_some();
    let folder = scratch("dungeon").join("dungeon");
    let mut s = Screen::open(None, gpu);
    s.app.new_world(&folder);
    s.app.add_place("tomb", new_place(), Some(edit::blank_room()));
    s.app.layout = if gpu { super::super::Layout::Split } else { super::super::Layout::Plan };
    s.settle();
    assert!(s.app.room_labels().is_empty(), "one room is only a place");
    let put = |s: &mut Screen, prefab: &str, p: P2| {
        s.app.set_tool(Tool::Thing);
        s.app.wui.prefab = prefab.into();
        s.frame(vec![]);
        let at = s.on_plan(p);
        s.click_at(at, 1);
        s.app.set_tool(Tool::Select);
        s.settle();
        s.place().things.last().unwrap().clone()
    };
    let pot = put(&mut s, "pots/clay", [100.0, 100.0]);
    assert!(pot.rooms.is_empty());

    // a room to the east, dragged out by eye
    s.app.view.fit([-600.0, -1200.0, 1600.0, 1000.0]);
    let room = |s: &mut Screen, a: P2, b: P2| {
        s.key(Key::M, Modifiers::NONE);
        assert_eq!(s.app.tool, Tool::Room);
        let (a, b) = (s.on_plan(a), s.on_plan(b));
        s.drag(a, b);
        s.settle();
    };
    room(&mut s, [447.0, -296.0], [1196.0, 304.0]);
    assert_eq!((s.app.doc.room, s.app.doc.rooms.len(), s.app.tool), (1, 1, Tool::Select));
    let corners = |s: &Screen| s.app.doc.outline.nodes.iter().map(|n| [n[0], n[1]]).collect::<Vec<_>>();
    let walls = corners(&s);
    assert_eq!((walls[0], walls[2]), ([440.0, -300.0], [1200.0, 300.0]));
    assert_eq!(s.thing(&pot.id).rooms, [0], "what was in the place is in its first room");
    assert_eq!(s.place().spawns["start"].room, 0);

    // a door near the wall is in it, and the wall is open there
    let door = put(&mut s, "sliding_doors/plain", [405.0, 23.0]);
    assert_eq!((door.at, door.rooms.clone()), ([420.0, 0.0, -23.0], if door.facing.0 == 90.0 { vec![0, 1] } else { vec![1, 0] }));
    // each room's half of one has a floor, two sides and a top
    let open = |s: &Screen| s.app.level.as_ref().unwrap().mesh.objects.iter().filter(|o| o.name == "doorways").map(|o| o.tris.len()).sum::<usize>() / 8;
    assert_eq!((open(&s), s.app.problems.clone()), (2, vec![]));
    let keese = put(&mut s, "enemies/keese", [800.0, 100.0]);
    assert_eq!(keese.rooms, [1]);

    // and one to the south of the first, by its corners, with a passage
    s.key(Key::M, Modifiers::NONE);
    for p in [[-400.0, -340.0], [400.0, -340.0], [400.0, -1000.0], [0.0, -1000.0], [0.0, -700.0], [-400.0, -700.0]] {
        let at = s.on_plan(p);
        s.click_at(at, 1);
    }
    s.key(Key::Enter, Modifiers::NONE);
    s.settle();
    assert_eq!((s.app.doc.room, corners(&s).len()), (2, 6), "{}", s.app.status);
    let way = put(&mut s, "passages/dark", [-100.0, -330.0]);
    assert_eq!((way.at, way.facing.0 % 180.0), ([-100.0, 0.0, 320.0], 0.0));
    assert_eq!((open(&s), s.app.problems.clone()), (4, vec![]));
    let torch = put(&mut s, "torches/wooden", [200.0, -900.0]);
    assert_eq!(torch.rooms, [2]);
    s.picture("rooms_1");
    let find = |s: &Screen, id: &str| Sel::Thing(s.place().things.iter().position(|t| t.id == id).unwrap());
    s.app.sel = find(&s, &door.id);
    s.settle();
    s.picture("rooms_2_door");

    // the bar goes from one to the other, which is no edit
    s.save();
    let bar = |s: &mut Screen, name: &str| {
        s.app.sel = Sel::None;
        s.frame(vec![]);
        // (its name in the plan is the first)
        s.click_nth(name, 1);
        s.settle();
    };
    bar(&mut s, "room 1");
    assert_eq!((s.app.doc.room, s.app.dirty()), (1, false));
    s.settle();
    assert!(!s.app.dirty());
    s.click_at(s.on_plan([0.0, 200.0]), 2);
    assert_eq!(s.app.doc.room, 0);
    let level = |s: &Screen| kit_world::place_model::read(&s.app.world.as_ref().unwrap().project.model_folder("tomb").unwrap()).unwrap();
    let m = level(&s);
    assert_eq!(m.rooms.len(), 3);
    assert!(m.rooms.iter().all(|r| r.entries[0].opa.as_ref().is_some_and(|d| !d.batches.is_empty())));

    // the door along the wall, and its opening with it
    s.app.sel = find(&s, &door.id);
    let (a, b) = (s.on_plan([420.0, 23.0]), s.on_plan([428.0, 203.0]));
    s.drag(a, b);
    s.settle();
    assert_eq!(s.thing(&door.id).at, [420.0, 0.0, -203.0]);
    assert_eq!((open(&s), s.app.problems.clone()), (4, vec![]));
    assert!(s.app.dirty());
    s.save();
    assert_ne!(level(&s).collision.vertices, m.collision.vertices, "the wall is as it was");

    // the pot carried over to the next room is in that one
    s.app.sel = find(&s, &pot.id);
    let (a, b) = (s.on_plan([100.0, 100.0]), s.on_plan([600.0, -100.0]));
    s.drag(a, b);
    assert_eq!(s.thing(&pot.id).rooms, [1]);
    s.undo();
    assert_eq!(s.thing(&pot.id).rooms, [0]);

    // a whole room by its name: what's in it comes along, and the door stays in the wall
    bar(&mut s, "room 1");
    let from = s.sure("room 1", 0).center();
    let by = Vec2::new(0.0, -(100.0 * s.app.view.scale) as f32);
    s.drag(from, from + by);
    s.settle();
    assert_eq!(corners(&s)[0], [440.0, -200.0]);
    assert_eq!(s.thing(&keese.id).at, [800.0, keese.at[1], -200.0]);
    assert_eq!((s.thing(&door.id).at, s.app.problems.clone()), ([420.0, 0.0, -203.0], vec![]));
    // up: the door's on the higher floor, and the Keese as high over its own as it was
    edit::move_room(&mut s.app.doc, [0.0, 0.0, 40.0]);
    s.settle();
    assert_eq!((s.thing(&door.id).at[1], s.app.problems.clone()), (40.0, vec![]));
    s.undo();
    s.settle();
    assert_eq!(s.thing(&door.id).at[1], 0.0);
    s.undo();
    assert_eq!((corners(&s)[0], s.thing(&keese.id).at), ([440.0, -300.0], keese.at));

    // gone, with what was in it and the door that led there; and back
    s.app.delete_room();
    s.settle();
    assert_eq!((s.app.doc.room, s.place().things.len()), (0, 3), "{}", s.app.status);
    assert_eq!((open(&s), s.app.problems.clone()), (2, vec![]));
    s.undo();
    assert_eq!((s.app.doc.rooms.len(), s.place().things.len()), (2, 5));

    // a door that can't be says why, and leads to itself
    let place = s.world().place_mut();
    place.things.iter_mut().find(|t| t.id == door.id).unwrap().at[2] = -290.0;
    s.settle();
    assert!(s.app.problems.len() == 1 && s.app.problems[0].starts_with(&format!("{}: ", door.id)), "{:?}", s.app.problems);
    assert_eq!(s.app.problem_target(&s.app.problems[0]), Some(find(&s, &door.id)));
    s.undo();
    assert!(s.app.problems.is_empty());

    // kept as it is
    let place = s.world().place_mut();
    let keep = place.things.iter_mut().find(|t| t.id == door.id).unwrap();
    keep.settings.insert(if keep.rooms[0] == 1 { "opens_behind_when" } else { "opens_when" }.into(), "room_1.cleared".into());
    s.settle();
    assert_eq!(s.problems(), [""; 0]);
    s.save();
    let (doc, things) = (s.app.doc.in_order(), s.place().things.clone());
    drop(s);
    let mut s = Screen::open(Some(&folder), false);
    s.app.go_to_place("tomb");
    s.settle();
    assert_eq!((s.app.doc.in_order(), s.place().things.clone()), (doc, things));
    assert!(!s.app.dirty());
    drop(s);
    if let Some(to) = std::env::var_os("UI_KEEP_ROOMS") {
        let _ = std::fs::rename(copy(&folder, "kept_rooms"), to);
    }
    gone(&folder);
}

/// The first slice's yard, by hand: a wall across it with a way through, a gate in the way, the switch
/// that opens it, and Dampé by a sign. `UI_KEEP`, a folder, keeps it, to play.
#[test]
fn a_yard_is_drawn_and_filled() {
    let (mut s, folder) = made("own_yard");
    for (x0, x1) in [(-1500.0, -50.0), (50.0, 1500.0)] {
        s.key(Key::R, Modifiers::NONE);
        for p in [[x0, 300.0], [x1, 300.0], [x1, 420.0], [x0, 420.0]] {
            let at = s.on_plan(p);
            s.click_at(at, 1);
        }
        s.key(Key::Enter, Modifiers::NONE);
        s.settle();
        (0..8).for_each(|_| s.key(Key::PageUp, Modifiers::NONE));
        s.settle();
    }
    let floor = |s: &Screen, p: P2| s.app.floors.as_ref().unwrap().floor_z(p).unwrap();
    assert!(floor(&s, [-600.0, 360.0]) > 100.0 && floor(&s, [600.0, 360.0]) > 100.0 && floor(&s, [0.0, 360.0]) < 1.0);
    let put = |s: &mut Screen, prefab: &str, p: P2| {
        s.app.set_tool(Tool::Thing);
        s.app.wui.prefab = prefab.into();
        s.frame(vec![]);
        let at = s.on_plan(p);
        s.click_at(at, 1);
        s.place().things.last().unwrap().id.clone()
    };
    let switch = put(&mut s, "switches/floor", [-300.0, 0.0]);
    let gate = put(&mut s, "gates/bars_small", [0.0, 360.0]);
    let sign = put(&mut s, "signs/square", [250.0, 100.0]);
    let dampe = put(&mut s, "people/dampe", [400.0, -100.0]);
    let place = s.world().place_mut();
    let mut set = |id: &str, name: &str, v: &str| {
        place.things.iter_mut().find(|t| t.id == id).unwrap().settings.insert(name.into(), v.into());
    };
    set(&gate, "opens_when", &format!("{switch}.on"));
    set(&sign, "says", "Mine.");
    set(&dampe, "talks", "hello");
    s.app.open_talk("hello");
    s.settle();
    assert_eq!(s.problems(), [""; 0]);
    s.save();
    if let Some(to) = std::env::var_os("UI_KEEP") {
        copy(&folder, "kept");
        let _ = std::fs::rename(std::env::temp_dir().join(format!("editor_world_{}_kept", std::process::id())), to);
    }
    drop(s);
    gone(&folder);
}

/// A room of a dungeon's materials: its theme, its floors, and once it's carved whose they are.
#[test]
fn a_dungeon_is_made_of_a_dungeons_materials() {
    use super::super::carve_ui::Eye;
    let gpu = std::env::var_os("UI_PICTURES").is_some();
    let folder = scratch("stone").join("stone");
    let mut s = Screen::open(None, gpu);
    s.app.new_world(&folder);
    s.app.add_place("hall", new_place(), Some(edit::blank_room()));
    s.app.layout = if gpu { super::super::Layout::Split } else { super::super::Layout::Plan };
    s.settle();

    // the place's theme, from the list
    s.app.show_level = true;
    s.settle();
    s.click_beside("Theme");
    s.picture("stone_1_themes");
    s.click_beside("Theme");
    s.pick("Theme", "Forest Temple");
    s.settle();
    s.app.show_level = false;
    assert_eq!((s.app.doc.settings.theme.as_str(), s.app.theme.name.as_str()), ("forest_temple", "forest_temple"));

    // the ground's, and a ledge's own
    let z = s.app.doc.outline.z;
    let n = s.app.doc.outline.nodes.len();
    s.app.doc.regions.push(serde_json::from_value(serde_json::json!({"name": "ledge", "nodes": [[-150, -150, 1], [150, -150, 1], [150, 50, 1], [-150, 50, 1]], "z": z + 60.0})).unwrap());
    assert!(n > 2);
    s.settle();
    s.app.sel = Sel::Loop(1);
    s.frame(vec![]);
    s.click_beside("Made of");
    s.picture("stone_2_floors");
    s.click_beside("Made of");
    s.pick("Made of", "checkers");
    s.settle();
    assert_eq!(s.app.doc.regions[0].floor.as_deref(), Some("checkers"));
    s.app.sel = Sel::Loop(0);
    s.frame(vec![]);
    s.pick("Made of", "grass");
    s.settle();
    assert_eq!((s.app.doc.outline.floor.as_deref(), s.app.problems.clone()), (Some("grass"), vec![]));

    // carved: a wall's picked with its trim, and once more without it
    s.key(Key::I, Modifiers::NONE);
    s.click("Carve this room");
    s.settle();
    let cam = crate::view3d::Camera { target: glam::Vec3::new(0.0, 0.0, z as f32 + 60.0), yaw: -1.4, pitch: 0.3, dist: 1300.0 };
    let eye = Eye { cam: &cam, rect: Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(900.0, 700.0)) };
    let north = s.app.doc.outline.nodes.iter().map(|n| n[1]).fold(f64::MIN, f64::max);
    let p = eye.see([0.0, north, z + 120.0]).unwrap();
    s.app.carve_click(&eye, p, 10.0, false);
    assert_eq!(s.app.carve.faces.len(), 2, "{}", s.app.status);
    s.frame(vec![]);
    s.picture("stone_3_carved");

    // another theme's material, for the wall and not the trim
    let fs = s.app.carve.faces.clone();
    s.pick("From", "Spirit Temple");
    s.settle();
    for _ in 0..20 {
        if s.find("cobbles", 0).is_none_or(|r| r.height() < 8.0) {
            s.scroll(Pos2::new(SIZE.x - 150.0, 400.0), -60.0);
        }
    }
    s.click("cobbles");
    s.settle();
    let made: Vec<String> = fs.iter().map(|&f| s.app.doc.carved.as_ref().unwrap().faces[f].material.clone()).collect();
    assert_eq!(made, ["spirit_temple:cobbles", "relief"]);
    s.picture("stone_4_cobbles");
    s.app.carve_click(&eye, p, 10.0, false);
    assert_eq!(s.app.carve.faces.len(), 1);

    // and the place's theme again: the walls follow, what was chosen stays
    s.app.show_level = true;
    s.settle();
    s.pick("Theme", "Fire Temple");
    s.settle();
    s.app.show_level = false;
    let c = s.app.doc.carved.clone().unwrap();
    assert_eq!(c.faces[fs[0]].material, "spirit_temple:cobbles");
    assert!(c.faces.iter().any(|f| f.material == s.app.theme.wall_styles["wall"].material) && c.faces.iter().any(|f| f.material == "forest_temple:grass"));
    assert_eq!(s.app.problems, [""; 0]);
    s.picture("stone_5_fire");
    s.undo();
    assert_eq!(s.app.doc.settings.theme, "forest_temple");
    drop(s);
    gone(&folder);
}

/// Two rooms with a door between them, the first carved: its faces pushed, moved, cut and painted as the
/// pointer does it, and then undone, moved, saved and opened. `UI_KEEP_CARVED`, a folder, keeps it.
#[test]
fn a_room_is_carved() {
    use super::super::carve_ui::{Eye, Mode};
    let gpu = std::env::var_os("UI_PICTURES").is_some();
    let folder = scratch("carved").join("carved");
    let mut s = Screen::open(None, gpu);
    s.app.new_world(&folder);
    s.app.add_place("tomb", new_place(), Some(edit::blank_room()));
    s.app.layout = if gpu { super::super::Layout::Split } else { super::super::Layout::Plan };
    s.settle();
    s.app.view.fit([-600.0, -600.0, 1600.0, 600.0]);
    s.key(Key::M, Modifiers::NONE);
    s.drag(s.on_plan([440.0, -300.0]), s.on_plan([1200.0, 300.0]));
    s.settle();
    s.app.set_tool(Tool::Thing);
    s.app.wui.prefab = "sliding_doors/plain".into();
    s.frame(vec![]);
    s.click_at(s.on_plan([405.0, 23.0]), 1);
    s.app.set_tool(Tool::Select);
    s.app.go_to_room(0);
    s.settle();
    assert_eq!(s.app.problems, [""; 0]);
    let z = s.app.doc.outline.z;
    let open = |s: &Screen| s.app.level.as_ref().unwrap().mesh.objects.iter().filter(|o| o.name == "doorways").map(|o| o.tris.len()).sum::<usize>() / 8;
    assert_eq!(open(&s), 2);

    // drawn, until the button's clicked
    s.key(Key::I, Modifiers::NONE);
    assert_eq!((s.app.tool, s.app.carving()), (Tool::Carve, false));
    s.click("Carve this room");
    s.settle();
    assert!(s.app.carving() && s.app.doc.rooms[0].carved.is_none(), "{}", s.app.status);
    let count = |s: &Screen| s.app.doc.carved.as_ref().unwrap().faces.len();
    let plain = count(&s);
    assert_eq!((plain, open(&s), s.app.problems.clone()), (6, 2, vec![]));
    s.picture("carve_1");

    if gpu {
        carved_with_the_pointer(&mut s);
    }

    // from the south and above: the north wall's in sight, and the floor
    let mut cam = crate::view3d::Camera { target: glam::Vec3::new(0.0, 0.0, z as f32 + 60.0), yaw: -1.4, pitch: 0.45, dist: 1300.0 };
    let rect = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(900.0, 700.0));
    let at = |cam: &crate::view3d::Camera, p: [f64; 3]| Eye { cam, rect }.see(p).unwrap();
    let drag = |s: &mut Screen, cam: &crate::view3d::Camera, from: [f64; 3], to: [f64; 3], more: bool| {
        let eye = Eye { cam, rect };
        let (a, b) = (at(cam, from), at(cam, to));
        assert!(s.app.carve_grab(&eye, a, 10.0));
        (1..=6).for_each(|k| s.app.carve_drag(&eye, a.lerp(b, k as f32 / 6.0), 10.0, more));
        s.app.carve_drop();
        s.app.fix_carving();
        s.settle();
    };
    let north = s.app.doc.outline.nodes.iter().map(|n| n[1]).fold(f64::MIN, f64::max);

    // a panel on the wall, in line with the tens, and pushed back: an alcove
    s.app.carve.mode = Mode::Panel;
    drag(&mut s, &cam, [-198.0, north, z + 42.0], [-61.0, north, z + 139.0], false);
    assert_eq!((count(&s), s.app.carve.mode, s.app.carve.faces.len()), (plain + 1, Mode::Push, 1), "{}", s.app.status);
    let c = s.app.doc.carved.clone().unwrap();
    let f = s.app.carve.faces[0];
    assert_eq!(c.area(f).round(), 140.0 * 100.0);
    drag(&mut s, &cam, [-130.0, north, z + 90.0], [-130.0, north + 80.0, z + 90.0], false);
    assert_eq!(count(&s), plain + 5, "{}", s.app.status);
    let c = s.app.doc.carved.clone().unwrap();
    assert!((c.middle(s.app.carve.faces[0])[1] - north - 80.0).abs() < 0.01);
    s.picture("carve_2_alcove");

    // its lower edge up: the sill's a slope
    s.app.carve.mode = Mode::Move;
    drag(&mut s, &cam, [-130.0, north + 80.0, z + 40.0], [-130.0, north + 80.0, z + 70.0], true);
    let c = s.app.doc.carved.clone().unwrap();
    assert!((0..c.faces.len()).any(|f| c.normal(f)[2] > 0.5 && c.normal(f)[2] < 0.99), "{}", s.app.status);

    // what can't be done changes nothing, and says why
    let was = s.app.doc.clone();
    s.app.carve.faces = (0..c.faces.len()).filter(|&f| c.normal(f)[2] < -0.9 && c.area(f) > 1e5).collect();
    assert_eq!(s.app.carve.faces.len(), 1);
    s.app.push_picked(5000.0, false);
    assert!(s.app.doc == was && !s.app.status.is_empty());

    // the floor cut across, and one half of it painted
    s.app.carve.mode = Mode::Cut;
    s.app.carve.faces.clear();
    let n = count(&s);
    let eye = Eye { cam: &cam, rect };
    s.app.carve_click(&eye, at(&cam, [100.0, 103.0, z]), 10.0, false);
    assert_eq!(count(&s), n + 1, "{}", s.app.status);
    s.app.carve.mode = Mode::Push;
    s.app.carve_click(&eye, at(&cam, [100.0, 0.0, z]), 10.0, false);
    s.settle();
    assert_eq!(s.app.carve.faces.len(), 1);
    let looks = overworld::carve::Looks::of(&s.app.theme);
    let f = s.app.carve.faces[0];
    let is = s.app.doc.carved.as_ref().unwrap().faces[f].material.clone();
    let other = looks.all.iter().find(|l| l.material != is).unwrap().clone();
    s.click(&other.name);
    s.settle();
    assert_eq!(s.app.doc.carved.as_ref().unwrap().faces[f].material, other.material);
    // down it goes, by a key
    s.key(Key::PageDown, Modifiers::NONE);
    s.settle();
    assert!(s.app.doc.carved.as_ref().unwrap().corners.iter().any(|c| (c[2] - z + 10.0).abs() < 0.01), "{}", s.app.status);
    assert_eq!((open(&s), s.app.problems.clone()), (2, vec![]));
    s.picture("carve_3_floor");
    s.undo();
    s.undo();
    assert_eq!(s.app.doc.carved.as_ref().unwrap().faces[f].material, is);

    // from below, the ceiling
    cam.pitch = -0.6;
    s.app.carve_click(&Eye { cam: &cam, rect }, at(&cam, [100.0, 0.0, was.outline.z + ceiling(&was)]), 10.0, false);
    assert!(s.app.carve.faces.first().is_some_and(|&f| s.app.doc.carved.as_ref().unwrap().normal(f)[2] < -0.9));

    // the drawing tools say no, and there's nothing of the plan to take hold of
    s.app.set_tool(Tool::Region);
    assert_eq!(s.app.tool, Tool::Carve);
    assert!(s.app.status.contains("carved"), "{}", s.app.status);
    s.app.set_tool(Tool::Select);
    s.frame(vec![]);
    let (doc, a) = (s.app.doc.clone(), s.app.doc.outline.nodes[0].clone());
    s.drag(s.on_plan([a[0], a[1]]), s.on_plan([a[0] - 80.0, a[1]]));
    s.settle();
    assert!(s.app.doc == doc && s.app.sel == Sel::None);

    s.app.add_storey(true);
    assert!(s.app.doc.storeys.is_empty());

    // the other room's still drawn, and this one moves as a whole
    s.app.go_to_room(1);
    s.app.set_tool(Tool::Region);
    assert_eq!(s.app.tool, Tool::Region);
    s.app.set_tool(Tool::Select);
    s.app.go_to_room(0);
    let corner = s.app.doc.carved.as_ref().unwrap().corners[0];
    edit::move_room(&mut s.app.doc, [0.0, 0.0, 20.0]);
    s.settle();
    assert_eq!(s.app.doc.carved.as_ref().unwrap().corners[0][2], corner[2] + 20.0);
    assert_eq!(s.app.problems, [""; 0]);

    // kept as it is
    s.save();
    // (as it reads back: a number's last digit may change on the way through a file)
    let doc: overworld::Doc = serde_json::from_str(&serde_json::to_string(&s.app.doc.in_order()).unwrap()).unwrap();
    drop(s);
    let mut s = Screen::open(Some(&folder), false);
    s.app.go_to_place("tomb");
    s.settle();
    assert_eq!(s.app.doc.in_order(), doc);
    assert!(!s.app.dirty() && s.app.doc.carved.is_some());
    drop(s);
    if let Some(to) = std::env::var_os("UI_KEEP_CARVED") {
        let _ = std::fs::rename(copy(&folder, "kept_carved"), to);
    }
    gone(&folder);
}

/// The same through the 3D view itself, which there only is with `UI_PICTURES`; then undone.
fn carved_with_the_pointer(s: &mut Screen) {
    use super::super::carve_ui::{Eye, Mode};
    let was = s.app.doc.clone();
    let z = was.outline.z;
    let north = was.outline.nodes.iter().map(|n| n[1]).fold(f64::MIN, f64::max);
    s.app.v3.as_mut().unwrap().cam = crate::view3d::Camera { target: glam::Vec3::new(0.0, 100.0, z as f32 + 80.0), yaw: -1.3, pitch: 0.4, dist: 900.0 };
    s.frame(vec![]);
    // the view's the biggest picture there is
    let rect = s.shapes.iter().filter_map(|x| {
        let r = x.shape.visual_bounding_rect();
        (x.shape.texture_id() != egui::TextureId::default()).then_some(r)
    });
    let rect = rect.max_by(|a, b| a.area().total_cmp(&b.area())).unwrap();
    let see = |s: &Screen, p: [f64; 3]| Eye { cam: &s.app.v3.as_ref().unwrap().cam, rect }.see(p).unwrap();
    let count = |s: &Screen| s.app.doc.carved.as_ref().unwrap().faces.len();
    let hover = |s: &mut Screen, p: Pos2| {
        s.frame(vec![Event::PointerMoved(p)]);
        s.frame(vec![]);
    };
    hover(s, see(s, [100.0, 0.0, z]));
    s.picture("carve_view_1_hover");
    // a panel, out into the room: a block
    s.key(Key::Num3, Modifiers::NONE);
    let (a, b) = (see(s, [-100.0, north, z + 40.0]), see(s, [60.0, north, z + 120.0]));
    s.drag(a, b);
    s.settle();
    assert_eq!((count(s), s.app.carve.mode), (7, Mode::Push), "{}", s.app.status);
    let (a, b) = (see(s, [0.0, north, z + 80.0]), see(s, [0.0, north - 100.0, z + 80.0]));
    s.drag(a, b);
    s.settle();
    assert_eq!(count(s), 11, "{}", s.app.status);
    hover(s, b);
    s.picture("carve_view_2_block");
    // a cut all round, shown before it's made
    s.key(Key::Num4, Modifiers::NONE);
    s.app.carve.round = true;
    hover(s, see(s, [100.0, north, z + 180.0]));
    s.picture("carve_view_3_cut");
    s.app.carve.round = false;
    // an edge, by the pointer, and what's under the floor
    s.key(Key::Num2, Modifiers::NONE);
    hover(s, see(s, [-50.0, north - 100.0, z + 120.0]));
    s.picture("carve_view_4_edge");
    s.app.v3.as_mut().unwrap().cam.pitch = -0.5;
    s.key(Key::Num1, Modifiers::NONE);
    s.click_at(rect.center(), 1);
    s.picture("carve_view_5_below");
    s.key(Key::Escape, Modifiers::NONE);
    s.app.doc = was;
    s.settle();
}

/// What grows in a place: chosen in the inspector, painted with the brush, also once it's carved, and
/// in the colours of another place.
#[test]
fn what_grows_is_chosen_and_painted() {
    use overworld::doc::Where;
    let (mut s, folder) = made("growth");
    s.app.sel = Sel::Loop(0);
    (0..3).for_each(|_| s.frame(vec![]));
    s.click("WHAT GROWS HERE");
    s.click("Grow something");
    s.settle();
    let mats = |s: &Screen| s.app.level.as_ref().unwrap().mesh.materials.clone();
    assert_eq!(s.app.problems, [""; 0]);
    assert!(mats(&s).iter().any(|m| m.contains("+dirt")), "{:?}", mats(&s));
    s.picture("growth_1_list");
    // (the rest of the list is further down than the panel is high)
    s.app.doc.outline.growth.push(overworld::doc::Growth::new("colossus:floor", Where::Walls));
    s.settle();
    s.scroll(Pos2::new(SIZE.x - 200.0, 300.0), -500.0);
    s.picture("growth_1_more");
    s.click_nth("Along the walls", 1);
    s.click("Painted by hand");
    s.settle();
    assert_eq!((s.app.tool, s.app.painted_growth(), s.app.doc.outline.growth[1].at), (Tool::Brush, Some(1), Where::Painted));
    let paint = |s: &mut Screen| {
        let (a, b) = (s.on_plan([-150.0, 0.0]), s.on_plan([150.0, 60.0]));
        for _ in 0..4 {
            s.drag(a, b);
        }
        s.settle();
    };
    paint(&mut s);
    let most = |s: &Screen| s.app.doc.outline.growth.iter().filter_map(|g| g.painted.as_ref()).flat_map(|t| t.chunks.values().flatten().copied()).fold(0.0, f64::max);
    assert!(most(&s) > 50.0 && most(&s) <= 100.0 && s.app.doc.terrain.is_none(), "{}", most(&s));
    s.picture("growth_2_painted");
    // the one that's painted first, and the brush goes with it
    s.app.sel = Sel::Loop(0);
    (0..3).for_each(|_| s.frame(vec![]));
    s.scroll(Pos2::new(SIZE.x - 200.0, 300.0), -500.0);
    s.click("Put it first");
    s.settle();
    assert_eq!((s.app.painted_growth(), s.app.doc.outline.growth[0].what.as_str()), (Some(0), "colossus:floor"));
    assert!(mats(&s).iter().any(|m| m.contains("+colossus:sand*")), "{:?}", mats(&s));
    // the ground's height again
    s.app.painting = None;
    paint(&mut s);
    assert!(s.app.doc.terrain.is_some());
    (0..4).for_each(|_| s.undo());
    assert!(s.app.doc.terrain.is_none() && most(&s) > 50.0);
    // the whole place in another's colours, and not
    s.app.doc.settings.colours = "ice_cavern".into();
    s.settle();
    assert_eq!(s.app.problems, [""; 0]);
    assert!(s.app.theme.texture_name("ground").contains("@in-"), "{}", s.app.theme.texture_name("ground"));
    s.picture("growth_3_colours");
    s.app.doc.settings.colours.clear();
    // it's kept, and moves with the room
    s.save();
    let was = s.app.doc.outline.growth.clone();
    crate::edit::move_room(&mut s.app.doc, [500.0, 0.0, 0.0]);
    assert_eq!(s.app.doc.outline.growth[0].painted.as_ref().unwrap().at([500.0, 0.0]), was[0].painted.as_ref().unwrap().at([0.0, 0.0]));
    // and taken away again
    s.app.tool = Tool::Select;
    (0..3).for_each(|_| s.frame(vec![]));
    s.click("Take it away");
    s.click("Take it away");
    s.settle();
    assert!(s.app.doc.outline.growth.is_empty() && !mats(&s).iter().any(|m| m.contains('+')));
    drop(s);
    gone(&folder);
}

/// A world's own textures: drawn, brought, chosen for a floor and a wall, changed from outside, called
/// something else and deleted; and the models follow.
#[test]
fn a_world_has_textures_of_its_own() {
    use overworld::doc::Growth;
    let (mut s, folder) = made("textures");
    s.click("Textures…");
    s.click("Draw one…");
    s.click("Bricks");
    let dir = folder.join("textures");
    assert!(dir.join("bricks.json").exists(), "{}", s.app.status);
    s.picture("textures_1_drawn");
    // chosen as any floor or wall is
    s.app.doc.outline.floor = Some("own:bricks".into());
    s.app.doc.outline.growth = vec![Growth::new("own:bricks^fire_temple", overworld::doc::Where::Walls)];
    s.settle();
    assert_eq!(s.app.problems, [""; 0]);
    let drawn = |s: &Screen| s.app.theme.texture_name("own:bricks");
    let first = drawn(&s);
    assert!(first.starts_with("own-bricks-"), "{first}");
    assert!(s.app.theme.floor_names().iter().any(|n| n == "own:bricks"));
    s.save();
    s.settle();
    let made_of = |folder: &Path| std::fs::read_to_string(folder.join("places/start/model/level.json")).unwrap();
    if s.app.lib.is_some() {
        assert!(made_of(&folder).contains(&first), "the model has it");
        assert!(folder.join(format!("places/start/model/textures/{first}.png")).exists());
    }
    // how it's drawn, changed: the file and the model follow
    let mut t = s.app.world.as_ref().unwrap().own.all["bricks"].clone();
    t.drawn.as_mut().unwrap().light = "#4060c0".into();
    std::fs::write(dir.join("bricks.json"), serde_json::to_string(&t).unwrap()).unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    s.frame(vec![]);
    s.settle();
    let second = drawn(&s);
    assert!(second != first && !s.app.dirty(), "{second}");
    if s.app.lib.is_some() {
        assert!(made_of(&folder).contains(&second));
    }
    // a picture of any size
    let px: Vec<u8> = (0..300 * 150u32).flat_map(|i| [(i % 300) as u8, (i / 300) as u8, 40, 255]).collect();
    std::fs::write(dir.join("mine.png"), overworld::textures::encode_png(300, 150, &px)).unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    s.frame(vec![]);
    s.settle();
    assert_eq!(s.app.own().all["mine"].picture.0, 64);
    s.click("mine");
    s.picture("textures_2_brought");
    s.app.wui.textures.at = Some("bricks".into());
    s.settle();
    s.scroll(egui::pos2(580.0, 600.0), -2000.0);
    s.picture("textures_3_drawn_how");
    s.app.rename_texture("bricks", "wall_1");
    s.settle();
    assert_eq!((s.app.doc.outline.floor.as_deref(), s.app.doc.outline.growth[0].what.as_str()), (Some("own:wall_1"), "own:wall_1^fire_temple"));
    assert!(s.app.problems.is_empty() && dir.join("wall_1.json").exists() && !dir.join("bricks.json").exists(), "{:?}", s.app.problems);
    // deleted, it's said where it's missed
    s.app.world.as_mut().unwrap().delete_texture("wall_1").unwrap();
    s.settle();
    assert!(folder.join(".deleted/textures/wall_1.json").exists());
    assert!(s.app.problems.iter().any(|p| p.contains("own:wall_1")), "{:?}", s.app.problems);
    drop(s);
    gone(&folder);
}

/// The same in a carved room.
#[test]
fn a_carved_room_has_strips_and_growth() {
    use overworld::doc::{Growth, Where};
    let (mut s, folder) = made("carved_growth");
    s.app.doc.outline.ceiling = Some(overworld::doc::Ceiling::Closed(overworld::doc::Cover { height: 400.0, ..Default::default() }));
    s.settle();
    s.app.doc = overworld::build::carve(&s.app.doc, &s.app.theme).unwrap();
    s.settle();
    s.app.set_tool(Tool::Brush);
    assert_ne!(s.app.tool, Tool::Brush, "there's no plan to raise");
    s.app.set_tool(Tool::Carve);
    (0..3).for_each(|_| s.frame(vec![]));
    assert!(s.find("Foot", 0).is_some(), "{:?}", s.words());
    s.app.doc.outline.growth = vec![Growth::new("path", Where::Painted)];
    s.app.doc.outline.wall_foot = Some("cliff".into());
    (0..3).for_each(|_| s.frame(vec![]));
    s.ctx.data_mut(|d| d.clear());
    s.settle();
    s.click("Paint it");
    assert_eq!((s.app.tool, s.app.painted_growth()), (Tool::Brush, Some(0)), "{}", s.app.status);
    let (a, b) = (s.on_plan([-150.0, 0.0]), s.on_plan([150.0, 60.0]));
    (0..4).for_each(|_| s.drag(a, b));
    s.settle();
    assert!(s.app.doc.outline.growth[0].painted.is_some() && s.app.doc.terrain.is_none());
    let l = s.app.level.as_ref().unwrap();
    assert!(l.mesh.materials.iter().any(|m| m.ends_with("+dirt")), "{:?}", l.mesh.materials);
    assert!(l.mesh.materials.iter().any(|m| m.ends_with("~foot")), "{:?}", l.mesh.materials);
    s.picture("growth_4_carved");
    drop(s);
    gone(&folder);
}

fn ceiling(doc: &overworld::doc::Doc) -> f64 {
    match &doc.outline.ceiling {
        Some(overworld::doc::Ceiling::Closed(c)) => c.height,
        _ => panic!("it has no ceiling"),
    }
}
