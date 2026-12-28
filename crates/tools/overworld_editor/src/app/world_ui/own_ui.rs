//! The world's own textures (`overworld::own`): what's in its `textures` folder, brought to the console's size,
//! and ones drawn from a few settings. What's changed here is kept at once, in the texture's own file; Undo
//! has no part in it.

use std::path::Path;
use std::sync::Arc;

use eframe::egui::{self, Color32, RichText};
use overworld::own::{self, Drawing, Kind, Texture};

use super::super::App;
use super::super::style::{self, FAINT, WARN};
use super::super::widgets::{self, field, hint, section};
use crate::world::Parts;

#[derive(Default)]
pub(super) struct Own {
    pub open: bool,
    /// The one that's chosen, and the name being typed for it.
    pub at: Option<String>,
    name: String,
    /// It was changed, and its file isn't written yet: a slider is being dragged.
    unsaved: bool,
}

const KINDS: [(Kind, &str); 6] = [(Kind::Bricks, "Bricks"), (Kind::Blocks, "Blocks"), (Kind::Planks, "Planks"), (Kind::Layers, "Layered rock"), (Kind::Cobbles, "Cobbles"), (Kind::Chain, "Chain")];
const SURFACES: [(&str, &str); 6] = [("stone", "Stone"), ("ground", "Grass"), ("dirt", "Earth"), ("sand", "Sand"), ("planks", "Boards"), ("wood", "Wood")];

/// `name` as one may be called that isn't there yet.
fn free(set: &own::Set, name: &str) -> String {
    let mut n: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if n.is_empty() {
        n = "texture".into();
    }
    (1..).map(|k| if k == 1 { n.clone() } else { format!("{n}_{k}") }).find(|n| !set.all.contains_key(n)).unwrap()
}

impl App {
    pub(super) fn own_textures(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &self.world else { return };
        let (set, folder) = (w.own.clone(), w.project.folder.join(own::FOLDER));
        let mut choose = None;
        section(ui, "own all", "The world's own", (!set.all.is_empty()).then(|| set.all.len().to_string()), true, |ui| {
            hint(ui, "A PNG in the world's textures folder is a texture here, brought to the console's size and colours, and it follows what you paint. Or have one drawn. Each is a floor and a wall, under Your own; one with parts cut out runs along a wall's edge or foot.");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                egui::ComboBox::from_id_salt("own new").selected_text("Draw one…").width(130.0).show_ui(ui, |ui| {
                    for (k, name) in KINDS {
                        if ui.selectable_label(false, name).clicked() {
                            choose = self.draw_texture(k, name);
                        }
                    }
                });
                if widgets::button(ui, None, "Bring a PNG…", None, false).clicked()
                    && let Some(p) = rfd::FileDialog::new().add_filter("picture", &["png"]).pick_file()
                {
                    choose = self.bring_texture(&p);
                }
                if widgets::button(ui, None, "Open its folder", None, false).clicked() {
                    let _ = std::fs::create_dir_all(&folder);
                    self.open_folder(&folder);
                }
            });
            for p in &set.problems {
                widgets::callout(ui, p, WARN);
            }
            let w = (ui.available_width() - 16.0) / 3.0;
            let names: Vec<&String> = set.all.keys().collect();
            for three in names.chunks(3) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for n in three {
                        let t = &set.all[*n];
                        let tex = set.called(n).cloned().and_then(|c| self.lib_texture(ui.ctx(), &c));
                        let size = format!("{} × {}", t.picture.0, t.picture.1);
                        if widgets::card(ui, w, self.wui.textures.at.as_ref() == Some(*n), n, &size, |p, r| widgets::texture_swatch(p, r, tex, 2.0, Color32::WHITE, style::PANEL2)).clicked() {
                            choose = Some((*n).clone());
                        }
                    }
                });
            }
        });
        if let Some(n) = choose {
            self.wui.textures.name = n.clone();
            self.wui.textures.at = Some(n);
        }
        if let Some(n) = self.wui.textures.at.clone() {
            match self.world.as_ref().and_then(|w| w.own.all.get(&n).cloned()) {
                Some(t) => self.own_texture(ui, &n, t),
                None => self.wui.textures.at = None,
            }
        }
        // a slider is let go of before it's written
        if self.wui.textures.unsaved && !ui.input(|i| i.pointer.any_down()) {
            self.keep_texture();
        }
    }

    /// A new one of a kind, as it usually is.
    fn draw_texture(&mut self, kind: Kind, name: &str) -> Option<String> {
        let w = self.world.as_mut()?;
        let n = free(&w.own, name);
        let mut t = Texture { drawn: Some(Drawing::of(kind)), surface: if kind == Kind::Planks { "planks" } else { "stone" }.into(), ..Default::default() };
        t.make(&n, None).ok()?;
        Arc::make_mut(&mut w.own).put(&n, t);
        self.wui.textures.at = Some(n.clone());
        self.keep_texture();
        Some(n)
    }

    /// A copy of a picture, in the world's folder.
    fn bring_texture(&mut self, from: &Path) -> Option<String> {
        let w = self.world.as_mut()?;
        let dir = w.project.folder.join(own::FOLDER);
        let n = free(&w.own, &from.file_stem().unwrap_or_default().to_string_lossy());
        let to = dir.join(format!("{n}.png"));
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(from, &to)) {
            self.status = format!("{}: {e}", to.display());
            return None;
        }
        w.read_textures();
        w.own.all.contains_key(&n).then_some(n)
    }

    /// Writes the one that's chosen, and has the places' models follow.
    fn keep_texture(&mut self) {
        self.wui.textures.unsaved = false;
        let parts = Parts { lib: self.lib.clone(), kit: self.kit.clone() };
        if let (Some(w), Some(n)) = (&mut self.world, &self.wui.textures.at) {
            match w.write_texture(n) {
                Ok(()) => w.make_again(&parts),
                Err(e) => self.status = e,
            }
        }
    }

    fn own_texture(&mut self, ui: &mut egui::Ui, name: &str, mut t: Texture) {
        let folder = self.world.as_ref().unwrap().project.folder.clone();
        let png = Some(folder.join(own::FOLDER).join(format!("{name}.png"))).filter(|p| p.exists());
        let was = t.clone();
        let called = self.world.as_ref().and_then(|w| w.own.called(name).cloned());
        let tex = called.and_then(|c| self.lib_texture(ui.ctx(), &c));
        section(ui, "own one", name, None, true, |ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 130.0), egui::Sense::hover());
            widgets::texture_swatch(ui.painter(), r, tex, 6.0, Color32::WHITE, style::PANEL2);
            field(ui, "Called", Some("own:<name> in the places' files. Small letters, digits and _"), |ui| ui.label(RichText::new(format!("own:{name}")).color(FAINT)));
            field(ui, "Across", Some("How far one repeat goes, in units. Link is 40 to 68 high; most of the original's dungeon walls are 60 to 160 across"), |ui| ui.add(egui::DragValue::new(&mut t.across).speed(1.0).range(8.0..=4000.0)));
            field(ui, "Texels", Some("Its longer side. The console holds 64 at most, and with that many 16 colours; most of the original's have 32"), |ui| {
                let all: &[(u32, &str)] = if t.drawn.is_some() && png.is_none() { &[(0, "32"), (64, "64")] } else { &[(0, "As it is"), (16, "16"), (32, "32"), (64, "64")] };
                widgets::segmented(ui, &mut t.size, all)
            });
            field(ui, "Underfoot", Some("How it sounds and what it kicks up, as a floor"), |ui| {
                let label = SURFACES.iter().find(|s| s.0 == t.surface).map_or(t.surface.as_str(), |s| s.1).to_string();
                egui::ComboBox::from_id_salt("own surface").selected_text(label).width(ui.available_width()).show_ui(ui, |ui| {
                    for (s, l) in SURFACES {
                        ui.selectable_value(&mut t.surface, s.to_string(), l);
                    }
                });
            });
            if png.is_some() {
                widgets::toggle(ui, &mut t.mirrored, "Mirrored").on_hover_text("Every other repeat turned over, so that a picture that wasn't made to repeat shows no edge");
            }
        });
        if let Some(d) = t.drawn.as_mut().filter(|_| png.is_none()) {
            section(ui, "own drawn", "How it's drawn", None, true, |ui| {
                field(ui, "What", None, |ui| {
                    egui::ComboBox::from_id_salt("own kind").selected_text(KINDS.iter().find(|k| k.0 == d.kind).unwrap().1).width(ui.available_width()).show_ui(ui, |ui| {
                        for (k, l) in KINDS {
                            ui.selectable_value(&mut d.kind, k, l);
                        }
                    });
                });
                let count = |ui: &mut egui::Ui, n: &mut u32| ui.add(egui::DragValue::new(n).speed(0.1).range(1..=16));
                if d.kind != Kind::Layers {
                    field(ui, "Side by side", None, |ui| count(ui, &mut d.across));
                }
                field(ui, "Up", Some("How many one on another. Bricks come in pairs of courses"), |ui| count(ui, &mut d.up));
                if d.kind != Kind::Layers || d.joint > 0.0 {
                    field(ui, "Joints", Some("How wide, in texels"), |ui| ui.add(egui::Slider::new(&mut d.joint, 0.0..=4.0).show_value(false)));
                }
                field(ui, "Rough", None, |ui| ui.add(egui::Slider::new(&mut d.rough, 0.0..=1.0).show_value(false)));
                field(ui, "Uneven", Some("How much one differs from the next"), |ui| ui.add(egui::Slider::new(&mut d.uneven, 0.0..=1.0).show_value(false)));
                for (label, c) in [("Dark", &mut d.dark), ("Light", &mut d.light)] {
                    field(ui, label, None, |ui| {
                        let mut rgb = own::colour(c).unwrap_or_default();
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            *c = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                        }
                    });
                }
                field(ui, "Seed", Some("Another like it"), |ui| ui.add(egui::DragValue::new(&mut d.seed)));
                hint(ui, "For the colours of one of the original's places, choose them where it's used: the spots of paint beside its name.");
            });
        }
        let mut gone = false;
        section(ui, "own files", "Its files", None, false, |ui| {
            field(ui, "New name", Some("The places that use it follow"), |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.wui.textures.name).desired_width(ui.available_width() - 80.0));
                let to = self.wui.textures.name.clone();
                if to != name && own::good_name(&to) && widgets::button(ui, None, "Rename", None, false).clicked() {
                    self.rename_texture(name, &to);
                }
            });
            gone = widgets::button(ui, None, "Delete it", None, true).on_hover_text("Its files go to the world's .deleted").clicked();
        });
        if gone {
            self.wui.textures.at = None;
            if let Some(Err(e)) = self.world.as_mut().map(|w| w.delete_texture(name)) {
                self.status = e;
            }
            return;
        }
        if t == was || self.wui.textures.at.as_deref() != Some(name) {
            return;
        }
        if (t.size, &t.drawn) != (was.size, &was.drawn)
            && let Err(e) = t.make(name, png.as_deref())
        {
            self.status = e;
            return;
        }
        if let Some(w) = &mut self.world {
            Arc::make_mut(&mut w.own).put(name, t);
            self.wui.textures.unsaved = true;
        }
    }

    /// Calls a texture something else, in every place that uses it too: an edit, and its files.
    pub(super) fn rename_texture(&mut self, from: &str, to: &str) {
        let Some(w) = &mut self.world else { return };
        if w.own.all.contains_key(to) {
            self.status = format!("there's one called {to} already");
            return;
        }
        let dir = w.project.folder.join(own::FOLDER);
        for x in ["png", "json"] {
            let f = dir.join(format!("{from}.{x}"));
            if f.exists()
                && let Err(e) = std::fs::rename(&f, dir.join(format!("{to}.{x}")))
            {
                self.status = format!("{}: {e}", f.display());
                return;
            }
        }
        w.read_textures();
        w.docs.values_mut().for_each(|d| *d = Arc::new(own::renamed(d, from, to)));
        self.doc = own::renamed(&self.doc, from, to);
        self.wui.textures.at = Some(to.into());
        self.status = format!("{from} is {to} now, in every place: save the world to keep that");
    }
}
