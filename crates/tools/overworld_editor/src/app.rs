//! The editor window: a plan view of the level with its outline, regions, paths and props drawn
//! over the built level, tools to draw and edit them, and panels for their properties. Every edit
//! is rebuilt in the background; with live export on, the build is also written out for the game
//! (`oot --level`), which reloads it.

use crate::actors::{Catalogue, Group};
use crate::edit::{self, NodeRef, Shapes};
use crate::profile::ProfileView;
use crate::scene::{self, Scene, Shading, View};
use crate::view3d::{View3d, FOV};
use crate::worker::{Done, Job, Msg, Worker};
use crate::world::{Kept, Parts, World, fronts};
use eframe::egui::{self, Align2, Color32, FontId, Key, KeyboardShortcut, Modifiers, PointerButton, Pos2, Sense, Shape, Stroke, Vec2};
use carve_ui::Eye;
use overworld::doc::Prop;
use overworld::geom::{dist, dist_to_loop, point_in_poly, signed_area, P2};
use overworld::openings::Preview;
use overworld::pieces::Kit;
use overworld::props::Ground;
use overworld::terrain::{Brush, Mode, Terrain};
use overworld::textures::Library;
use overworld::{export, Doc, Level, Theme};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Arc;

mod actor_ui;
mod carve_ui;
mod dialogue_ui;
mod chrome;
mod icons;
mod inspector;
mod outliner;
mod palette;
mod reference_ui;
mod rooms_ui;
mod style;
mod thumbs;
mod widgets;
mod world_ui;

/// The repository root (the editor lives in crates/tools/overworld_editor).
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

/// Pick and snap distance, in pixels.
const PICK: f64 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Select,
    Region,
    Path,
    /// In a world: drawing another room of the place.
    Room,
    /// Pushing, cutting and painting a room's faces (`carve_ui`).
    Carve,
    Brush,
    /// Placing kit pieces.
    Prop,
    /// Placing the game's actors.
    Actor,
    /// In a world: placing its things, where Link can start, and drawing paths to walk.
    Thing,
    Spawn,
    Walk,
    /// Drawing a line of a kind: "dirt", "fence", "bridge", "hedge" (a closed shape), "tunnel",
    /// "rock" (a closed shape) or "arch".
    Line(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sel {
    None,
    Loop(usize),
    Path(usize),
    Node(NodeRef),
    Prop(usize),
    /// One of `doc.actors`.
    Actor(usize),
    /// In a world, of the place being edited: a thing, a spawn (by its order), a path to walk (by
    /// its), and one of its points.
    Thing(usize),
    Spawn(usize),
    Walk(usize),
    Step(usize, usize),
    Line(usize),
    /// A region's edges, to give them a profile: (loop, the edge clicked, by the node it starts
    /// from). Shift-clicked edges of the same loop are in `edge_multi`.
    Edge(usize, usize),
}

enum Gesture {
    None,
    Nodes(Vec<NodeRef>),
    /// Moving a whole region, path or line: its nodes where they were, and where the drag began.
    Whole { start: Vec<(NodeRef, P2)>, from: P2 },
    Pan,
    Prop(PropDrag),
    Actor(ActorDrag),
    Mark(world_ui::MarkDrag),
    /// Dragging out a new room from this corner.
    NewRoom(P2),
    /// Moving the room being edited.
    Room(rooms_ui::Moving),
}

/// Dragging an actor in the plan: moving it (the grab point's offset), or turning it by its
/// facing handle.
#[derive(Clone, Copy)]
enum ActorDrag {
    Move { i: usize, off: P2 },
    Turn { i: usize },
}

/// Dragging a prop in the plan: moving it (the grab point's offset from its origin), turning it by
/// its facing handle, or scaling it by its corner handle (its scale at the start, and the handle's
/// distance from the origin at scale 1).
#[derive(Clone, Copy)]
enum PropDrag {
    Move { i: usize, off: P2 },
    Turn { i: usize },
    Scale { i: usize, start: [f64; 3], d0: f64 },
}

/// A drag in the 3D view.
enum Gesture3 {
    None,
    Orbit,
    /// Raising or sinking the selected loops: each one's height at the start, world units per
    /// pixel, pixels dragged.
    Height { ls: Vec<(usize, f64)>, per_px: f64, dy: f64 },
    /// Painting terrain.
    Paint,
    /// Moving a prop over the plane at its height (the grab point's offset, that height).
    Prop { i: usize, off: P2, z: f64 },
    /// Sliding a wall piece or opening along the walls under the pointer.
    WallProp { i: usize },
    /// Moving an actor over the plane at its height.
    Actor { i: usize, off: P2, z: f64 },
    /// Moving a thing, a spawn or a path's point over the plane at the height it's at.
    Mark { drag: world_ui::MarkDrag, z: f64 },
    /// Pushing a face, moving an edge, drawing on one (`carve_ui`).
    Carve,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    Plan,
    Split,
    ThreeD,
}

enum Action {
    PlayAt(P2),
    Insert(P2),
    Delete,
    ToggleSharp,
    Raise(f64),
    Fit,
}

pub struct Options {
    pub doc: Option<PathBuf>,
    pub theme: Option<PathBuf>,
    pub textures: Option<PathBuf>,
    /// The kit props come from (`pieces.json`); by default every region's in out/overworld/kit.
    pub kit: Option<PathBuf>,
    /// A region or path to select at the start, by name.
    pub select: Option<String>,
}

pub struct App {
    doc: Doc,
    file: Option<PathBuf>,
    /// The world being edited (`crate::world`): `doc` is then its current place's.
    world: Option<World>,
    wui: world_ui::WorldUi,
    saved: Kept,
    /// Undo: `committed` is the last settled state; edits since then become one step.
    committed: Kept,
    undo: Vec<Kept>,
    redo: Vec<Kept>,
    shapes: Shapes,
    shapes_doc: Doc,
    /// The storey under the one being edited (`Doc::storeys`): its name and its loops, drawn faded
    /// in the plan.
    below: Option<(String, Vec<Vec<P2>>)>,
    /// The storey over this one's holes: where its ceiling opens.
    above_holes: Option<(String, Vec<Vec<P2>>)>,
    /// The place's rooms from above, the one being edited too; none if it's all one.
    plots: Vec<crate::world::rooms::Plot>,
    sel: Sel,
    tool: Tool,
    drawing: Vec<P2>,
    gesture: Gesture,
    menu_at: Option<P2>,
    view: View,
    fit_pending: bool,
    theme: Arc<Theme>,
    theme_file: Option<PathBuf>,
    lib: Option<Arc<Library>>,
    worker: Worker,
    sent: Option<(Doc, bool)>,
    built: Option<Doc>,
    level: Option<Arc<Level>>,
    /// The last build's floors, for fitting wall pieces where they'd go (the ghost).
    ground: Option<Arc<Ground>>,
    scene: Option<Arc<Scene>>,
    /// The rooms that aren't being edited.
    others: Option<Arc<Scene>>,
    /// Every storey's and room's floors, for what stands on them (`scene` has only the edited one's).
    floors: Option<Arc<Scene>>,
    build_error: Option<String>,
    problems: Vec<String>,
    build_ms: f64,
    /// Plan view textures by name.
    textures: HashMap<String, Option<egui::TextureHandle>>,
    shading: Shading,
    show_nodes: bool,
    out_dir: PathBuf,
    live: bool,
    walker: Option<Child>,
    /// The arguments the running game was started with (a change starts it again).
    walker_args: Vec<String>,
    /// How ▶ Play starts the game: Link's age, the time of day and the save.
    play_opts: PlayOptions,
    status: String,
    cursor: Option<P2>,
    title: String,
    profile: ProfileView,
    /// The point on the selected path under the pointer in the profile.
    profile_hover: Option<P2>,
    v3: Option<View3d>,
    /// The game's text boxes for the Dialogue section (`crate::text_box`).
    text_boxes: Option<crate::text_box::TextBoxes>,
    layout: Layout,
    gesture3: Gesture3,
    menu3_at: Option<P2>,
    brush: Brush,
    /// What grows here that the brush paints (`outline.growth`), rather than the ground's height.
    painting: Option<usize>,
    carve: carve_ui::Carving,
    /// Flatten's target: the offset where the stroke started.
    flatten_to: f64,
    /// Loops selected besides `sel` (Shift-click).
    multi: Vec<usize>,
    /// The other selected edges of `Sel::Edge`'s loop.
    edge_multi: Vec<usize>,
    kit: Option<Arc<Kit>>,
    /// The piece the Prop tool places, and the turn it places it with.
    piece: String,
    place_yaw: f64,
    /// What new regions, paths and lines start as (the palette's choices).
    new: NewThings,
    /// The palette's kit search, category and region, and the pieces chosen most recently.
    kit_query: String,
    kit_cat: String,
    kit_region: String,
    recent: Vec<String>,
    /// The outliner's filter.
    filter: String,
    /// What clicks in the plan pick.
    pickable: Pickable,
    thumbs: thumbs::Thumbs,
    /// The world's own models that are in the kit, and the textures they were made with.
    kit_of: (Arc<overworld::models::Models>, String),
    show_keys: bool,
    show_level: bool,
    /// The actors there are to place, and how the game places them.
    catalogue: Catalogue,
    /// The actor the Actors tool places, and what it starts as (params, rotation): a variant the
    /// game places it with, or all zero.
    actor_pick: String,
    actor_start: (u16, [i16; 3]),
    /// The actors palette's search, group, and whether actors only others spawn are listed.
    actor_query: String,
    actor_group: Option<Group>,
    actor_spawned: bool,
    /// The actors as the game draws them (`captures`), and each placed actor's this frame (its own
    /// configuration's capture, the nearest one, or its area), by index.
    captures: crate::captures::Captures,
    actor_found: Vec<Option<(crate::captures::Found, Arc<Vec<[f32; 2]>>)>>,
    /// The level's configurations last asked of the capture.
    actor_wanted: Vec<oot_game::actor_capture::CaptureKey>,
    /// The Reference mode: the game's dungeons (`reference_ui`).
    reference: reference_ui::Reference,
}

/// How ▶ Play starts the game (the menu beside it): Link's age, the time of day (`--time`), and a
/// debug save preset (`--preset`, `oot_game::save::SAVE_PRESETS`) for something to play with.
#[derive(Clone, PartialEq)]
pub(crate) struct PlayOptions {
    pub adult: bool,
    pub time: &'static str,
    pub preset: Option<&'static str>,
}

impl Default for PlayOptions {
    fn default() -> Self {
        // a new save's time
        PlayOptions { adult: false, time: "10:00", preset: None }
    }
}

/// The play menu's times of day: the label and `--time`.
pub(crate) const PLAY_TIMES: [(&str, &str); 4] = [("Morning (6:30)", "06:30"), ("Day (10:00)", "10:00"), ("Evening (17:30)", "17:30"), ("Night (22:00)", "22:00")];

/// The play menu's saves: the label and the game's `--preset` (the Deku Tree's presets, for their
/// items: the flags they set mean nothing in a custom level).
pub(crate) const PLAY_SAVES: [(&str, Option<&str>); 4] = [
    ("A new save", None),
    ("Sword and shield", Some("deku-tree-open")),
    ("…and Deku Sticks", Some("deku-tree-sticks")),
    ("…and the slingshot and nuts", Some("deku-tree-slingshot")),
];

/// What the drawing tools make: the palette sets these before you draw.
struct NewThings {
    /// "floor" or "water".
    region_kind: String,
    /// A new pit's depth below the ground round it.
    pit_depth: f64,
    /// A new floor's height above the ground it's drawn on.
    rise: f64,
    /// A new floor starts level with the floor it's drawn on (the region it's inside), not `rise`
    /// above it: to sink it into a hill as a cave, or cover it, from there.
    level: bool,
    /// A new pond's depth, from its surface (20 below the ground) to its bed.
    depth: f64,
    edge: Option<String>,
    path_mode: String,
    path_width: f64,
    path_shape: Option<String>,
    /// "fence" (rails) or "lattice".
    fence: String,
    closed: bool,
    dirt_width: Option<f64>,
    bridge_width: Option<f64>,
    tunnel_width: Option<f64>,
    tunnel_height: Option<f64>,
    tunnel_rough: bool,
    /// The look a new rock starts with (`overworld::doc::rock_looks`).
    rock_look: usize,
    arch_width: Option<f64>,
    arch_height: Option<f64>,
}

impl Default for NewThings {
    fn default() -> Self {
        NewThings {
            region_kind: "floor".into(),
            pit_depth: 600.0,
            rise: 120.0,
            level: false,
            depth: 80.0,
            edge: None,
            path_mode: "attached".into(),
            path_width: 160.0,
            path_shape: None,
            fence: "fence".into(),
            closed: false,
            dirt_width: None,
            bridge_width: None,
            tunnel_width: None,
            tunnel_height: None,
            tunnel_rough: false,
            rock_look: 0,
            arch_width: None,
            arch_height: None,
        }
    }
}

/// The kinds of thing a click in the plan can pick.
struct Pickable {
    regions: bool,
    /// Regions' edges (near an edge, a click picks it rather than the region).
    edges: bool,
    paths: bool,
    lines: bool,
    props: bool,
    actors: bool,
}

impl Pickable {
    fn node(&self, r: &NodeRef) -> bool {
        match r {
            NodeRef::Loop(..) => self.regions,
            NodeRef::Path(..) => self.paths,
            NodeRef::Line(..) => self.lines,
        }
    }
}

/// Every region's textures and pieces, cut from the extracted scenes the first time. With what there is
/// to say of it.
pub fn load_parts(opts: &Options) -> (Parts, Option<String>) {
    let mut said = None;
    // every region's library, each made from its extracted scene the first time
    let tex_dirs: Vec<PathBuf> = match &opts.textures {
        Some(d) => vec![d.clone()],
        None => overworld::kit::scenes()
            .iter()
            .filter_map(|sc| {
                let d = Path::new(ROOT).join("out/overworld/textures").join(&sc.theme);
                let glb = Path::new(ROOT).join(&sc.glb);
                let time = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
                let stale = time(&d.join("textures.json")).is_none_or(|t| time(&overworld::kit::manifest_path(&sc.theme)).is_some_and(|m| m > t));
                if stale && glb.exists() {
                    match overworld::kit::export(sc, &glb, &d) {
                        Ok(n) => said = Some(format!("made the {} texture library ({n} textures) in {}", sc.label, d.display())),
                        Err(e) => said = Some(format!("{} textures: {e}", sc.label)),
                    }
                }
                d.join("textures.json").exists().then_some(d)
            })
            .collect(),
    };
    let lib = (!tex_dirs.is_empty()).then(|| Library::load_all(&tex_dirs)).and_then(|r| match r {
        Ok(l) => Some(Arc::new(l)),
        Err(e) => {
            said = Some(e);
            None
        }
    });
    // every region's kit, each cut from its extracted scene the first time (and again when
    // its manifest changes)
    let kit = match &opts.kit {
        Some(d) => Kit::load(d).ok().map(Arc::new),
        None => {
            let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            for sc in overworld::kit::scenes() {
                let manifest = overworld::kit::manifest_path(&sc.theme);
                let kit_dir = overworld::pieces::kit_dir(Path::new(ROOT), &sc.theme);
                let stale = modified(&kit_dir.join("pieces.json")).is_none_or(|k| modified(&manifest).is_some_and(|m| m > k));
                if stale && Path::new(ROOT).join(&sc.glb).exists() {
                    match overworld::pieces::export(&manifest, Path::new(ROOT), &kit_dir) {
                        Ok(k) if !k.pieces.is_empty() => said = Some(format!("cut the {} kit ({} pieces) into {}", sc.label, k.pieces.len(), kit_dir.display())),
                        Ok(_) => {}
                        Err(e) => said = Some(format!("{} kit: {e}", sc.label)),
                    }
                }
            }
            match overworld::pieces::load_regions(Path::new(ROOT)) {
                Ok(k) => Some(Arc::new(k)),
                Err(e) => {
                    said = Some(e);
                    None
                }
            }
        }
    };
    (Parts { lib, kit }, said)
}

impl App {
    pub fn new(cc: &eframe::CreationContext, opts: Options) -> App {
        style::apply(&cc.egui_ctx);
        let v3 = cc.wgpu_render_state.as_ref().map(View3d::new);
        let text_boxes = cc.wgpu_render_state.as_ref().map(crate::text_box::TextBoxes::new);
        let ctx = cc.egui_ctx.clone();
        let worker = Worker::new(move || ctx.request_repaint());
        let mut status = String::new();
        let mut world = None;
        let (doc, file) = match &opts.doc {
            Some(p) if world_ui::folder_of(p).is_some() => match World::open(&world_ui::folder_of(p).unwrap()) {
                Ok((w, d)) => {
                    world = Some(w);
                    (d.unwrap_or_else(edit::blank_doc), None)
                }
                Err(e) => {
                    status = e;
                    (edit::blank_doc(), None)
                }
            },
            Some(p) => match load_doc(p) {
                Ok(d) => (d, Some(p.clone())),
                Err(e) => {
                    status = e;
                    (edit::blank_doc(), None)
                }
            },
            None => (edit::blank_doc(), None),
        };
        // the document's theme, or a theme file's
        let file_theme = opts.theme.as_ref().and_then(|p| match Theme::load(&p.to_string_lossy()) {
            Ok(t) => Some(t),
            Err(e) => {
                status = e;
                None
            }
        });
        let own = world.as_ref().map_or_else(Default::default, |w| w.own.clone());
        let theme = Theme::for_world(&doc, file_theme, &own).unwrap_or_else(|e| {
            status = e;
            Theme::kokiri().with_others(&[Theme::kakariko()])
        });
        let (parts, said) = load_parts(&opts);
        status = said.unwrap_or(status);
        let Parts { lib, kit } = parts.clone();
        // a world that came without its models, as its folder does without the game's own: made now
        if let Some(w) = &mut world {
            w.make_stale(&parts);
        }
        let piece = kit.as_ref().and_then(|k| k.pieces.first()).map(|p| p.name.clone()).unwrap_or_default();
        let out_dir = out_dir_for(&doc);
        let sel = match &opts.select {
            Some(n) => match (doc.regions.iter().position(|r| &r.name == n), doc.paths.iter().position(|p| &p.name == n)) {
                (Some(i), _) => Sel::Loop(i + 1),
                (None, Some(k)) => Sel::Path(k),
                _ => match (n.strip_prefix("prop:").and_then(|i| i.parse::<usize>().ok()), n.strip_prefix("line:").and_then(|i| i.parse::<usize>().ok())) {
                    (Some(i), _) if i < doc.props.len() => Sel::Prop(i),
                _ if n.strip_prefix("actor:").and_then(|i| i.parse::<usize>().ok()).is_some_and(|i| i < doc.actors.len()) => Sel::Actor(n[6..].parse().unwrap()),
                    (_, Some(k)) if k < doc.lines.len() => Sel::Line(k),
                    // edge:<region name>:<k>, or edge:outline:<k>
                    _ => n
                        .strip_prefix("edge:")
                        .and_then(|e| e.rsplit_once(':'))
                        .and_then(|(name, k)| {
                            let l = if name == "outline" { 0 } else { doc.regions.iter().position(|r| r.name == name)? + 1 };
                            Some((l, k.parse::<usize>().ok()?))
                        })
                        .filter(|&(l, k)| k < edit::loop_nodes(&doc, l).len())
                        .map_or(Sel::None, |(l, k)| Sel::Edge(l, k)),
                },
            },
            None => Sel::None,
        };
        let kept = Kept::of(&doc, world.as_ref(), None);
        let mut app = App {
            shapes: Shapes::new(&doc),
            shapes_doc: doc.clone(),
            below: None,
            above_holes: None,
            plots: App::plots_of(&doc),
            saved: kept.clone(),
            committed: kept,
            world,
            wui: world_ui::WorldUi::default(),
            doc,
            file,
            undo: vec![],
            redo: vec![],
            sel,
            tool: Tool::Select,
            drawing: vec![],
            gesture: Gesture::None,
            menu_at: None,
            view: View { center: [0.0, 0.0], scale: 0.1, rect: egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)) },
            fit_pending: true,
            theme: Arc::new(theme),
            theme_file: opts.theme,
            lib,
            worker,
            sent: None,
            built: None,
            level: None,
            ground: None,
            scene: None,
            others: None,
            floors: None,
            build_error: None,
            problems: vec![],
            build_ms: 0.0,
            textures: HashMap::new(),
            shading: Shading::Textured,
            show_nodes: true,
            out_dir,
            live: false,
            walker: None,
            walker_args: Vec::new(),
            play_opts: PlayOptions::default(),
            status,
            cursor: None,
            title: String::new(),
            profile: ProfileView::default(),
            profile_hover: None,
            layout: if v3.is_some() { Layout::Split } else { Layout::Plan },
            v3,
            text_boxes,
            gesture3: Gesture3::None,
            menu3_at: None,
            brush: Brush::default(),
            painting: None,
            carve: carve_ui::Carving::new(),
            flatten_to: 0.0,
            multi: vec![],
            edge_multi: vec![],
            kit,
            piece,
            place_yaw: 0.0,
            new: NewThings::default(),
            kit_query: String::new(),
            kit_cat: "all".into(),
            kit_region: "all".into(),
            recent: vec![],
            filter: String::new(),
            pickable: Pickable { regions: true, edges: true, paths: true, lines: true, props: true, actors: true },
            thumbs: thumbs::Thumbs::default(),
            kit_of: Default::default(),
            show_keys: false,
            show_level: false,
            catalogue: Catalogue::load(Path::new(ROOT)),
            actor_pick: "Obj_Tsubo".into(),
            actor_start: (0, [0; 3]),
            actor_query: String::new(),
            actor_group: None,
            actor_spawned: false,
            captures: {
                let mut c = crate::captures::Captures::new(Path::new(ROOT));
                let ctx = cc.egui_ctx.clone();
                c.run(Path::new(ROOT), move || ctx.request_repaint());
                c
            },
            actor_found: vec![],
            actor_wanted: vec![],
            reference: reference_ui::Reference::new(cc.wgpu_render_state.as_ref()),
        };
        app.arrive();
        app
    }

    // ---- document state -------------------------------------------------------------------

    fn refresh_shapes(&mut self) {
        if self.shapes_doc != self.doc {
            self.shapes = Shapes::new(&self.doc);
            self.shapes_doc = self.doc.clone();
            self.plots = App::plots_of(&self.doc);
            let stack = self.doc.stack();
            let k = stack.iter().position(|s| s.at.is_none()).unwrap_or(0);
            self.below = (k > 0).then(|| {
                let at = stack[k - 1].at;
                let s = Shapes::new(&self.doc.storey_doc(at));
                (self.doc.storey_name(at), s.loops.iter().skip(1).map(|l| l.iter().map(|q| q.0).collect()).collect())
            });
            self.above_holes = stack.get(k + 1).map(|n| {
                let d = self.doc.storey_doc(n.at);
                let s = Shapes::new(&d);
                let holes = d.regions.iter().zip(s.loops.iter().skip(1)).filter(|(r, _)| r.kind == "open").map(|(_, l)| l.iter().map(|q| q.0).collect()).collect();
                (self.doc.storey_name(n.at), holes)
            });
        }
    }

    // ---- storeys (docs/EDITOR-ROOFS-STOREYS-DUNGEONS.md, slice 1) ---------------------------

    /// Edits storey `i` (`storeys[i]`): swaps it into the document's own fields, where every tool
    /// works on it. Not an edit: the level is the same, so it's no undo step and changes nothing
    /// to save.
    fn to_storey(&mut self, i: usize) {
        self.commit();
        self.doc.swap_storey(i);
        let at = self.committed.at.clone();
        self.committed.change_doc(&at, |d| d.swap_storey(i));
        self.saved.change_doc(&at, |d| {
            if i < d.storeys.len() {
                d.swap_storey(i);
            }
        });
        self.sel = Sel::None;
        self.multi.clear();
        self.edge_multi.clear();
        self.drawing.clear();
        self.status = format!("editing {}", self.doc.storey_name(None));
    }

    /// Edits the storey over (or under) the one being edited, if there is one.
    fn step_storey(&mut self, up: bool) {
        let stack = self.doc.stack();
        let k = stack.iter().position(|s| s.at.is_none()).unwrap_or(0);
        let next = if up { stack.get(k + 1) } else { k.checked_sub(1).and_then(|j| stack.get(j)) };
        if let Some(i) = next.and_then(|s| s.at) {
            self.to_storey(i);
        }
    }

    /// Adds an empty storey over the top one or under the bottom one, and edits it.
    fn add_storey(&mut self, above: bool) {
        if self.doc.carved.is_some() {
            self.status = "this room is carved: its floors are its faces".into();
            return;
        }
        self.commit();
        let i = edit::add_storey(&mut self.doc, above);
        self.commit();
        self.to_storey(i);
    }

    fn fix_sel(&mut self) {
        self.fix_carving();
        let ok = match self.sel {
            // what a carved room was drawn with isn't there to change
            Sel::Loop(_) | Sel::Path(_) | Sel::Edge(..) | Sel::Node(NodeRef::Loop(..) | NodeRef::Path(..)) if self.doc.carved.is_some() => false,
            Sel::None => true,
            Sel::Loop(l) => l < edit::loop_count(&self.doc),
            Sel::Path(p) => p < self.doc.paths.len(),
            Sel::Node(NodeRef::Loop(l, i)) => l < edit::loop_count(&self.doc) && i < edit::loop_nodes(&self.doc, l).len(),
            Sel::Node(NodeRef::Path(p, i)) => p < self.doc.paths.len() && i < self.doc.paths[p].nodes.len(),
            Sel::Prop(i) => i < self.doc.props.len(),
            Sel::Actor(i) => i < self.doc.actors.len(),
            Sel::Line(k) => k < self.doc.lines.len(),
            Sel::Node(NodeRef::Line(k, i)) => k < self.doc.lines.len() && i < self.doc.lines[k].nodes.len(),
            Sel::Edge(l, k) => l < edit::loop_count(&self.doc) && k < edit::loop_nodes(&self.doc, l).len(),
            Sel::Thing(_) | Sel::Spawn(_) | Sel::Walk(_) | Sel::Step(..) => self.standing_there(self.sel),
        };
        if !ok {
            self.sel = Sel::None;
        }
    }

    /// Everything as it is now.
    fn now(&self) -> Kept {
        Kept::of(&self.doc, self.world.as_ref(), Some(&self.committed))
    }

    fn commit(&mut self) {
        let now = self.now();
        if now.same(&self.committed) {
            // where it's being edited may be another place
            self.committed = now;
        } else {
            self.undo.push(std::mem::replace(&mut self.committed, now));
            self.redo.clear();
            if self.undo.len() > 300 {
                self.undo.remove(0);
            }
        }
    }

    /// Makes everything as it was when `committed` was kept.
    fn restore(&mut self) {
        let k = self.committed.clone();
        let now = std::mem::replace(&mut self.doc, edit::blank_doc());
        match &mut self.world {
            Some(w) => {
                let was = w.key();
                self.doc = w.restore(&k).unwrap_or_else(edit::blank_doc);
                if w.key() != was {
                    self.arrive();
                }
            }
            None => self.doc = k.doc().cloned().unwrap_or_else(edit::blank_doc),
        }
        // what changed is in a room: it's shown; anything else changes nothing of which is
        if crate::world::same_place(&self.doc, &now) {
            self.doc.to_front(now.room);
        }
        self.drawing.clear();
        self.fix_sel();
    }

    fn undo(&mut self) {
        self.commit();
        if let Some(prev) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.committed, prev));
            self.restore();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.committed, next));
            self.restore();
        }
    }

    fn dirty(&self) -> bool {
        !self.now().same(&self.saved)
    }

    fn replace_doc(&mut self, doc: Doc, file: Option<PathBuf>) {
        self.out_dir = out_dir_for(&doc);
        self.doc = doc;
        self.file = file;
        self.world = None;
        self.keep_as_saved();
        self.undo.clear();
        self.redo.clear();
        self.live = false;
        self.arrive();
    }

    /// What there is now is what's on disk.
    fn keep_as_saved(&mut self) {
        self.committed = self.now();
        self.saved = self.committed.clone();
    }

    fn confirm_discard(&self) -> bool {
        !self.dirty()
            || rfd::MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description(format!("Discard the changes to {}?", self.world.as_ref().map_or(&self.doc.name, |w| &w.project.info.name)))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }

    fn new_doc(&mut self) {
        if self.confirm_discard() {
            self.replace_doc(edit::blank_doc(), None);
            self.status = "new level".into();
        }
    }

    fn open(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        let mut dlg = rfd::FileDialog::new().add_filter("level document", &["json"]);
        if let Some(d) = self.file.as_ref().and_then(|f| f.parent()) {
            dlg = dlg.set_directory(d);
        } else {
            dlg = dlg.set_directory(Path::new(ROOT).join("crates/tools/overworld/examples"));
        }
        if let Some(p) = dlg.pick_file() {
            match load_doc(&p) {
                Ok(d) => {
                    self.replace_doc(d, Some(p.clone()));
                    self.status = format!("opened {}", p.display());
                }
                Err(e) => self.status = e,
            }
        }
    }

    fn save(&mut self, ask: bool) {
        if self.world.is_some() {
            self.save_world();
            return;
        }
        let path = match (&self.file, ask) {
            (Some(f), false) => f.clone(),
            _ => {
                let mut dlg = rfd::FileDialog::new().add_filter("level document", &["json"]).set_file_name(format!("{}.json", self.doc.name));
                if let Some(d) = self.file.as_ref().and_then(|f| f.parent()) {
                    dlg = dlg.set_directory(d);
                }
                match dlg.save_file() {
                    Some(p) => p,
                    None => return,
                }
            }
        };
        match std::fs::write(&path, edit::to_json(&self.doc)) {
            Ok(()) => {
                self.saved = self.now();
                self.status = format!("saved {}", path.display());
                self.file = Some(path);
            }
            Err(e) => self.status = format!("{}: {e}", path.display()),
        }
    }

    // ---- building -------------------------------------------------------------------------

    /// The theme follows the document: its `settings.theme` (unless a theme file was loaded), and the
    /// colours it wants things in.
    fn sync_theme(&mut self) {
        let own = self.own();
        if self.theme_file.is_some() || self.theme.asked == Theme::asked_by(&self.doc, &own) {
            return;
        }
        match Theme::for_world(&self.doc, None, &own) {
            Ok(t) => {
                self.theme = Arc::new(t);
                self.thumbs = Default::default();
            }
            Err(e) => self.status = e,
        }
    }

    /// The world's own textures.
    fn own(&self) -> Arc<overworld::own::Set> {
        self.world.as_ref().map_or_else(Default::default, |w| w.own.clone())
    }

    fn send_build(&mut self) {
        // the library has the world's own textures as they are now
        let own = self.own();
        if let Some(l) = self.lib.as_ref().filter(|l| !Arc::ptr_eq(l.own(), &own) && own.mark() != l.own().mark()) {
            self.lib = Some(Arc::new(l.with_own(own.clone())));
            self.sent = None;
        }
        // and the kit its own models
        let of = self.world.as_ref().map_or_else(Default::default, |w| (w.models.clone(), own.mark()));
        if !Arc::ptr_eq(&of.0, &self.kit_of.0) || of.1 != self.kit_of.1 {
            self.kit = of.0.with(self.kit.as_ref(), &own);
            self.kit_of = of;
            self.thumbs = Default::default();
            self.sent = None;
        }
        if self.world.as_ref().is_some_and(|w| !w.drawn) {
            return;
        }
        let doc = match &self.world {
            Some(w) => crate::world::rooms::with_doorways(&self.doc, w.place()),
            None => self.doc.clone(),
        };
        let key = (doc, self.live);
        if self.sent.as_ref() == Some(&key) {
            return;
        }
        self.sync_theme();
        self.worker.send(Job {
            place: self.world.as_ref().map_or(0, |w| w.key()),
            doc: key.0.clone(),
            theme: self.theme.clone(),
            lib: self.lib.clone(),
            kit: self.kit.clone(),
            export: self.live.then(|| self.out_dir.clone()),
        });
        self.sent = Some(key);
    }

    fn receive_build(&mut self) {
        // one of another place, left since, is of no use
        let place = self.world.as_ref().map_or(0, |w| w.key());
        let msgs: Vec<Msg> = self.worker.poll().into_iter().filter(|m| !matches!(m, Msg::Built(d) if d.place != place)).collect();
        // only the newest build is worth showing; export problems apply in order
        let last = msgs.iter().rposition(|m| matches!(m, Msg::Built(_)));
        for (i, m) in msgs.into_iter().enumerate() {
            match m {
                Msg::Built(d) if Some(i) == last => self.show_build(d),
                Msg::Built(_) => {}
                Msg::Exported(p) => self.problems = p,
            }
        }
    }

    fn show_build(&mut self, d: Done) {
        {
            match d.level {
                Ok(l) => {
                    let t = std::time::Instant::now();
                    // the doorways as they were, of the same houses
                    let same = self.built.as_ref().is_some_and(|b| b.room == d.doc.room && b.props.len() == d.doc.props.len());
                    let was = if same { self.fronts() } else { vec![] };
                    // with storeys, the plan shows the one being edited, and the 3D view cuts away
                    // what's over it
                    let band = l.band(None);
                    let own = d.doc.room;
                    let many = l.rooms.len() > 1;
                    let scene = Scene::new(&l, &self.theme, self.lib.as_deref(), band, &|r| r == own || !many);
                    self.others = many.then(|| Arc::new(Scene::new(&l, &self.theme, self.lib.as_deref(), None, &|r| r != own)));
                    let t_scene = t.elapsed().as_secs_f64() * 1000.0;
                    if let Some(v) = &mut self.v3 {
                        v.set_level(&l, &scene.mats, self.lib.as_deref());
                        v.fog = self.theme.fog.clone();
                        v.cut = band.map(|b| b.1 as f32).filter(|h| h.is_finite());
                        if !v.framed {
                            let mut bb = scene.bounds;
                            if let Some(o) = self.others.as_ref().map(|s| s.bounds) {
                                bb = [bb[0].min(o[0]), bb[1].min(o[1]), bb[2].max(o[2]), bb[3].max(o[3])];
                            }
                            v.cam.frame(bb, self.doc.outline.z, v.aspect);
                            v.framed = true;
                        }
                    }
                    if std::env::var_os("OW_TIMING").is_some() {
                        eprintln!("build {:.1} ms, plan scene {t_scene:.1} ms, 3D upload {:.1} ms", d.ms, t.elapsed().as_secs_f64() * 1000.0 - t_scene);
                    }
                    let scene = Arc::new(scene);
                    let floors = if band.is_some() || many { Arc::new(Scene::new(&l, &self.theme, None, None, &|_| true)) } else { scene.clone() };
                    let fronts = self.kit.as_ref().map_or(vec![], |k| fronts::fronts(k, &l.props));
                    self.follow_houses(&was, &fronts);
                    self.stand_on(&floors);
                    self.floors = Some(floors);
                    self.scene = Some(scene);
                    self.ground = Some(Arc::new(Ground::new_of(&l.mesh, band, many.then_some(own))));
                    self.level = Some(l);
                    self.build_error = None;
                }
                Err(e) => self.build_error = Some(e),
            }
            self.problems = d.problems;
            self.build_ms = d.ms;
            self.built = Some(d.doc);
        }
    }

    fn building(&self) -> bool {
        self.world.as_ref().is_none_or(|w| w.drawn) && self.sent.as_ref().map(|s| &s.0) != self.built.as_ref()
    }

    /// Writes the last good build and plays it in the game (`oot --level`): entered by `Play_Init`
    /// as a scene of its own, in its theme's scene's music, sky and light, with Link (child or
    /// adult), the time and the save of the play menu, at `at` facing north if given (its spawn
    /// there). Live export then keeps it up to date, and the game reloads each rebuild with Link
    /// where he stands.
    fn play(&mut self, at: Option<P2>) {
        if self.world.is_some() {
            self.play_world(at);
            return;
        }
        // the game built beside the editor (scripts\run\editor.bat builds both into the scripts'
        // target), else the default release build's
        let name = if cfg!(windows) { "oot.exe" } else { "oot" };
        let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(name))).filter(|p| p.exists());
        let exe = beside.unwrap_or_else(|| Path::new(ROOT).join("target/release").join(name));
        if !exe.exists() {
            self.status = "the game isn't built: run cargo build --release -p oot".into();
            return;
        }
        let (Some(level), Some(doc)) = (&self.level, &self.built) else {
            self.status = "nothing built yet".into();
            return;
        };
        if let Err(e) = export::write(doc, &self.theme, level, self.lib.as_deref(), &self.out_dir) {
            self.status = format!("export: {e}");
            return;
        }
        self.live = true;
        let o = &self.play_opts;
        let mut args = vec!["--level".to_string(), self.out_dir.display().to_string(), "--time".into(), o.time.into()];
        if o.adult {
            args.push("--adult".into());
        }
        if let Some(p) = o.preset {
            args.extend(["--preset".into(), p.into()]);
        }
        let running = self.walker.as_mut().is_some_and(|c| matches!(c.try_wait(), Ok(None)));
        if running && at.is_none() && args == self.walker_args {
            self.status = "the game is open: it reloads the level by itself".into();
            return;
        }
        if let Some(mut c) = self.walker.take() {
            let _ = c.kill();
        }
        self.walker_args = args.clone();
        if let Some(p) = at {
            // the game's axes are (x, z up, -y); binary angle 0x8000 faces -z, which is north
            let z = self.scene.as_ref().and_then(|s| s.floor_z(p)).unwrap_or_else(|| edit::base_z(&self.doc, &self.shapes, p));
            args.push(format!("--at={:.0},{:.0},{:.0},-32768", p[0], z + 2.0, -p[1]));
        }
        // from the repo root, so the game finds oot.toml (the pad's settings) and its pack
        match Command::new(&exe).args(&args).current_dir(ROOT).spawn() {
            Ok(c) => {
                self.walker = Some(c);
                self.status = format!("playing {} (pad or keyboard: WASD, Space A, E B, Q Z-target)", self.out_dir.display());
            }
            Err(e) => self.status = format!("the game: {e}"),
        }
    }

    // ---- edits ----------------------------------------------------------------------------

    fn delete_selection(&mut self) {
        match self.sel {
            Sel::Node(r) => match edit::delete_node(&mut self.doc, r) {
                Ok(()) => self.sel = Sel::None,
                Err(e) => self.status = e,
            },
            Sel::Loop(_) => {
                let mut ls: Vec<usize> = self.selected_loops().into_iter().filter(|&l| l > 0).collect();
                if ls.is_empty() {
                    self.status = "the outline can't be deleted".into();
                    return;
                }
                ls.sort_by(|a, b| b.cmp(a));
                for l in ls {
                    self.doc.regions.remove(l - 1);
                }
                self.sel = Sel::None;
                self.multi.clear();
            }
            Sel::Path(p) => {
                self.doc.paths.remove(p);
                self.sel = Sel::None;
            }
            Sel::Prop(i) => {
                self.doc.props.remove(i);
                self.sel = Sel::None;
            }
            Sel::Actor(i) => {
                self.doc.actors.remove(i);
                self.sel = Sel::None;
            }
            Sel::Line(k) => {
                self.doc.lines.remove(k);
                self.sel = Sel::None;
            }
            Sel::Thing(_) | Sel::Spawn(_) | Sel::Walk(_) | Sel::Step(..) => self.delete_mark(),
            // an edge isn't deleted: it goes back to its region's profile (the outline's to the forest)
            Sel::Edge(0, _) => {
                let ks = self.selected_edges();
                edit::set_beyond(&mut self.doc, &ks, None);
                self.status = format!("{} outline edge{} back to the forest", ks.len(), if ks.len() == 1 { "" } else { "s" });
            }
            Sel::Edge(l, _) => {
                let ks = self.selected_edges();
                edit::set_edge_profile(&mut self.doc, l, &ks, None);
                self.status = format!("{} edge{} back to {}'s profile", ks.len(), if ks.len() == 1 { "" } else { "s" }, edit::loop_name(&self.doc, l));
            }
            Sel::None => {}
        }
    }

    // ---- props ----------------------------------------------------------------------------

    /// A prop's footprint in the level (from the kit, so it follows edits before the rebuild).
    fn prop_footprint(&self, i: usize) -> Vec<P2> {
        let prop = &self.doc.props[i];
        match self.kit.as_ref().and_then(|k| k.get(&prop.piece)) {
            // set into a wall: where the builder fitted it
            Some(piece) if self.on_wall(i) => self
                .level
                .as_ref()
                .and_then(|l| l.props.iter().find(|pl| pl.storey.is_none() && pl.index == i && pl.piece == prop.piece))
                .map(|pl| pl.footprint.clone())
                .unwrap_or_else(|| overworld::props::footprint(piece, prop)),
            Some(piece) => overworld::props::footprint(piece, prop),
            None => (0..8).map(|k| {
                let a = k as f64 / 8.0 * std::f64::consts::TAU;
                [prop.at[0] + 60.0 * a.cos(), prop.at[1] + 60.0 * a.sin()]
            }).collect(),
        }
    }

    /// Whether a prop fits itself to the nearest wall (an opening or a wall piece).
    fn on_wall(&self, i: usize) -> bool {
        let prop = &self.doc.props[i];
        self.kit.as_ref().and_then(|k| k.get(&prop.piece)).is_some_and(|p| p.kind == "opening" || p.kind == "wall")
    }

    /// The prop under p, the topmost (last) first. A wall piece seen from above is a line along
    /// the wall: it's under p when p is near it.
    fn prop_at(&self, p: P2) -> Option<usize> {
        let reach = (PICK / self.view.scale).max(10.0);
        (0..self.doc.props.len()).rev().find(|&i| {
            let fp = self.prop_footprint(i);
            point_in_poly(p, &fp) || (self.on_wall(i) && fp.len() >= 2 && dist_to_loop(p, &fp) <= reach)
        })
    }

    /// Whether the Prop tool's piece fits itself to a wall (an opening or a wall piece).
    fn chosen_on_wall(&self) -> bool {
        self.kit.as_ref().and_then(|k| k.get(&self.piece)).is_some_and(|p| p.kind == "opening" || p.kind == "wall")
    }

    /// Where a wall piece or opening would go in the last build if it were `prop` (the ghost), or
    /// why it can't go there. None before a build, or for a piece the kit hasn't got.
    fn ghost(&self, prop: &Prop) -> Option<Result<Preview, String>> {
        let piece = self.kit.as_ref()?.get(&prop.piece)?;
        let (l, g) = (self.level.as_ref()?, self.ground.as_ref()?);
        Some(overworld::openings::preview(piece, prop, &l.mesh, g))
    }

    /// The wall piece or opening (as last built) at a point on its face or in its mouth.
    fn wall_prop_near(&self, q: [f64; 3]) -> Option<usize> {
        let (kit, l) = (self.kit.as_ref()?, self.level.as_ref()?);
        l.props
            .iter()
            .rev()
            .filter(|pl| pl.storey.is_none() && self.doc.props.get(pl.index).is_some_and(|p| p.piece == pl.piece) && self.on_wall(pl.index))
            .find(|pl| {
                let Some(piece) = kit.get(&pl.piece) else { return false };
                // into the piece's own frame: unturned, unscaled
                let (s, c) = pl.yaw.to_radians().sin_cos();
                let d = [q[0] - pl.origin[0], q[1] - pl.origin[1], q[2] - pl.origin[2]];
                let x = (d[0] * c + d[1] * s) / pl.scale[0].max(1e-6);
                let y = (-d[0] * s + d[1] * c) / pl.scale[1].max(1e-6);
                let z = d[2] / pl.scale[2].max(1e-6);
                let b = piece.bounds;
                x >= b[0][0] - 10.0 && x <= b[1][0] + 10.0 && y >= b[0][1] - 10.0 && y <= b[1][1] + 30.0 && z >= b[0][2] - 10.0 && z <= b[1][2] + 10.0
            })
            .map(|pl| pl.index)
    }

    /// Where a prop's origin stands in the last build (its height), if it's been built.
    fn prop_z(&self, i: usize) -> Option<f64> {
        self.level.as_ref().and_then(|l| l.props.iter().find(|pl| pl.storey.is_none() && pl.index == i)).map(|pl| pl.origin[2])
    }

    /// The handles of a prop in the plan: (turn handle, scale handle, the scale handle's distance
    /// from the origin at scale 1), in level coordinates.
    fn prop_handles(&self, i: usize) -> Option<(P2, P2, f64)> {
        if self.on_wall(i) {
            return None;
        }
        let prop = &self.doc.props[i];
        let piece = self.kit.as_ref()?.get(&prop.piece)?;
        let scale = piece.scale.clamp(prop.scale);
        let r = piece.footprint.iter().map(|q| (q[0] * scale[0]).hypot(q[1] * scale[1])).fold(0.0, f64::max);
        let len = (r * 1.15).max(36.0 / self.view.scale);
        let f = overworld::props::facing(prop.yaw);
        let turn = [prop.at[0] + f[0] * len, prop.at[1] + f[1] * len];
        let corner = [piece.bounds[1][0], piece.bounds[1][1]];
        let w = overworld::props::transform([corner[0], corner[1], 0.0], [prop.at[0], prop.at[1], 0.0], prop.yaw, scale);
        Some((turn, [w[0], w[1]], corner[0].hypot(corner[1]).max(1.0)))
    }

    /// Places the chosen piece at p, turned as the last one placed, and selects it.
    fn place_prop(&mut self, p: P2) {
        let Some(piece) = self.kit.as_ref().and_then(|k| k.get(&self.piece)) else {
            self.status = "no kit piece chosen (Kit panel)".into();
            return;
        };
        let label = piece.label.clone();
        let name = self.piece.clone();
        self.recent.retain(|n| *n != name);
        self.recent.insert(0, name);
        self.recent.truncate(4);
        self.doc.props.push(Prop { level: None, piece: self.piece.clone(), at: [p[0].round(), p[1].round()], z: None, yaw: self.place_yaw, scale: [1.0; 3] });
        self.sel = Sel::Prop(self.doc.props.len() - 1);
        self.status = format!("{label} placed: drag to move, its arrow's handle turns it (Q / E), its corner scales it");
    }

    /// Turns the selected prop by `d` degrees.
    fn turn_prop(&mut self, d: f64) {
        if let Sel::Prop(i) = self.sel {
            let y = &mut self.doc.props[i].yaw;
            *y = ((*y + d) % 360.0 + 360.0) % 360.0;
            if *y > 180.0 {
                *y -= 360.0;
            }
            self.place_yaw = *y;
        }
    }

    fn duplicate_prop(&mut self) {
        if let Sel::Prop(i) = self.sel {
            let mut p = self.doc.props[i].clone();
            p.at[0] += 120.0;
            p.at[1] -= 120.0;
            self.doc.props.push(p);
            self.sel = Sel::Prop(self.doc.props.len() - 1);
        }
    }

    fn toggle_sharp(&mut self) {
        if let Sel::Node(r @ NodeRef::Loop(..)) = self.sel {
            let g = edit::group(&self.doc, r);
            let s = edit::is_sharp(&self.doc, &g);
            edit::set_sharp(&mut self.doc, &g, !s);
        }
    }

    /// Raise (or sink) the selection: a region or the outline, or a path node's height.
    fn raise(&mut self, dz: f64) {
        match self.sel {
            Sel::Loop(_) => {
                for l in self.selected_loops() {
                    if l == 0 {
                        self.doc.outline.z += dz;
                    } else {
                        self.doc.regions[l - 1].z += dz;
                    }
                }
            }
            Sel::Node(NodeRef::Path(p, i)) => {
                let xy = edit::node_pos(&self.doc, NodeRef::Path(p, i));
                let cur = self.doc.paths[p].nodes[i].get(2).copied().flatten();
                let z = cur.unwrap_or_else(|| self.scene.as_ref().and_then(|s| s.floor_z(xy)).unwrap_or(edit::base_z(&self.doc, &self.shapes, xy)).round());
                let n = &mut self.doc.paths[p].nodes[i];
                n.resize(n.len().max(3), None);
                n[2] = Some(z + dz);
            }
            Sel::Node(NodeRef::Loop(l, _)) | Sel::Edge(l, _) => {
                self.sel = Sel::Loop(l);
                self.raise(dz);
            }
            Sel::Prop(i) => {
                let z = self.doc.props[i].z.or(self.prop_z(i)).unwrap_or(0.0);
                self.doc.props[i].z = Some((z + dz).round());
            }
            Sel::Actor(i) => {
                let z = self.actor_z(i).unwrap_or(0.0);
                self.doc.actors[i].z = Some((z + dz).round());
            }
            Sel::Thing(_) | Sel::Spawn(_) | Sel::Step(..) => self.raise_mark(dz),
            // a rock grows taller (its contours keep their proportions), an arch's crown rises
            Sel::Line(k) if self.doc.lines[k].kind == "rock" => edit::rock_taller(&mut self.doc.lines[k], dz),
            Sel::Line(k) if self.doc.lines[k].kind == "arch" => {
                let h = self.doc.lines[k].height.unwrap_or(self.theme.rocks.as_ref().map_or(560.0, |r| r.arch.height));
                self.doc.lines[k].height = Some((h + dz).max(40.0));
            }
            _ => {}
        }
    }

    /// The selected loops: the primary selection and the Shift-clicked ones.
    fn selected_loops(&self) -> Vec<usize> {
        let mut out = vec![];
        if let Sel::Loop(l) = self.sel {
            out.push(l);
        }
        for &l in &self.multi {
            if !out.contains(&l) {
                out.push(l);
            }
        }
        out
    }

    /// The height of the floor beside region loop l: the innermost loop just outside its first
    /// edge (the outline's ground outside every loop).
    fn beside_z(&self, l: usize) -> f64 {
        let c = &self.shapes.loops[l];
        if c.len() < 3 {
            return self.doc.outline.z;
        }
        let poly: Vec<P2> = c.iter().map(|x| x.0).collect();
        let (a, b) = (poly[0], poly[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-9);
        // out is right of the walk round a counter-clockwise loop
        let s = if signed_area(&poly) > 0.0 { 1.0 } else { -1.0 };
        let m = [(a[0] + b[0]) / 2.0 + s * d[1] / len * 3.0, (a[1] + b[1]) / 2.0 - s * d[0] / len * 3.0];
        self.shapes.loop_at(m).filter(|&x| x != l).map_or(self.doc.outline.z, |x| edit::loop_z(&self.doc, x))
    }

    /// The selected edges of `Sel::Edge`'s loop: the one clicked first, then the Shift-clicked.
    fn selected_edges(&self) -> Vec<usize> {
        match self.sel {
            Sel::Edge(_, k) => std::iter::once(k).chain(self.edge_multi.iter().copied().filter(|&j| j != k)).collect(),
            _ => vec![],
        }
    }

    /// A click selecting `s`: with Shift, a loop joins (or leaves) the selected loops, and an edge
    /// of the selected edges' loop joins (or leaves) them.
    fn click_select(&mut self, s: Sel, shift: bool) {
        if let (Sel::Edge(l, k), true, Sel::Edge(l0, _)) = (s, shift, self.sel) {
            if l == l0 {
                let mut ks = self.selected_edges();
                if let Some(i) = ks.iter().position(|&x| x == k) {
                    ks.remove(i);
                } else {
                    ks.push(k);
                }
                self.sel = ks.first().map_or(Sel::None, |&k| Sel::Edge(l, k));
                self.edge_multi = ks.into_iter().skip(1).collect();
                return;
            }
        }
        self.edge_multi.clear();
        match (s, shift) {
            (Sel::Loop(l), true) => {
                let mut ls = self.selected_loops();
                if let Some(i) = ls.iter().position(|&x| x == l) {
                    ls.remove(i);
                } else {
                    ls.push(l);
                }
                self.sel = ls.first().map_or(Sel::None, |&l| Sel::Loop(l));
                self.multi = ls.into_iter().skip(1).collect();
            }
            _ => {
                self.sel = s;
                self.multi.clear();
            }
        }
    }

    /// What grows here that the brush paints, if it's that.
    fn painted_growth(&self) -> Option<usize> {
        self.painting.filter(|&k| self.doc.outline.growth.get(k).is_some_and(|g| g.at == overworld::doc::Where::Painted))
    }

    /// One brush dab at w (in a stroke that `start`s now or goes on).
    fn paint_terrain(&mut self, w: P2, ctx: &egui::Context, start: bool) {
        let (dt, ctrl, shift) = ctx.input(|i| (i.stable_dt.clamp(0.0, 0.1) as f64, i.modifiers.command, i.modifiers.shift));
        let mut b = self.brush;
        // Ctrl turns raise into lower (and back); Shift smooths, as in most terrain editors
        b.mode = match (b.mode, ctrl, shift) {
            (_, _, true) => Mode::Smooth,
            (Mode::Raise, true, _) => Mode::Lower,
            (Mode::Lower, true, _) => Mode::Raise,
            (m, _, _) => m,
        };
        let growth = self.painted_growth();
        let of = match growth {
            Some(k) => &mut self.doc.outline.growth[k].painted,
            None if self.doc.carved.is_some() => return,
            None => &mut self.doc.terrain,
        };
        let t = of.get_or_insert_with(Terrain::default);
        if start {
            self.flatten_to = t.at(w);
        }
        t.paint(&b, w, dt, self.flatten_to);
        if growth.is_some() {
            t.clamp(0.0, 100.0);
        }
        if t.chunks.is_empty() {
            *of = None;
        }
        ctx.request_repaint();
    }

    /// Inserts a node on the nearest curve or path line at w, if one is close.
    fn insert_at(&mut self, w: P2) -> bool {
        let tol = PICK / self.view.scale;
        if self.insert_step(w, tol) {
            return true;
        }
        if let Some((k, i, q)) = self.shapes.line_near(&self.doc, w, tol, false) {
            self.sel = Sel::Node(edit::insert_line_node(&mut self.doc, k, i, q));
            return true;
        }
        if let Some((k, i, q)) = self.shapes.path_near(&self.doc, w, tol, false) {
            if self.doc.paths[k].is_stairs() {
                self.status = format!("{} is stairs: one straight flight between two nodes. Set its surface to Ground to give it more", self.doc.paths[k].name);
                return true;
            }
            self.sel = Sel::Node(edit::insert_path_node(&mut self.doc, k, i, q));
            return true;
        }
        if let Some((l, k, q)) = self.shapes.loop_edge_near(w, tol).filter(|_| self.planned()) {
            self.sel = Sel::Node(edit::insert_loop_node(&mut self.doc, l, k, q));
            return true;
        }
        false
    }

    /// What a drag from w moves whole (not a node or a prop: those come first): any line on it or
    /// round it (a rock, its footprint), else the selected path on it, else the selected regions
    /// round it (not the outline: that would be the whole level). The selection it makes, and the
    /// nodes it moves, where they are.
    fn whole_at(&self, w: P2) -> Option<(Sel, Vec<(NodeRef, P2)>)> {
        let tol = PICK / self.view.scale;
        let pk = &self.pickable;
        let line = self.shapes.line_near(&self.doc, w, tol, true).map(|x| x.0).or_else(|| self.shapes.line_at(&self.doc, w));
        if let Some(k) = line.filter(|_| pk.lines) {
            return Some((Sel::Line(k), edit::line_whole(&self.doc, k)));
        }
        if let Sel::Path(k) = self.sel {
            if self.shapes.path_near(&self.doc, w, tol, true).is_some_and(|x| x.0 == k) {
                return Some((Sel::Path(k), edit::path_whole(&self.doc, k)));
            }
        }
        if let Sel::Loop(l) = self.sel {
            let ls: Vec<usize> = self.selected_loops().into_iter().filter(|&l| l > 0).collect();
            if ls.iter().any(|&q| point_in_poly(w, &self.shapes.poly(q))) {
                let mut start: Vec<(NodeRef, P2)> = vec![];
                for q in ls {
                    for x in edit::loop_whole(&self.doc, q) {
                        if !start.iter().any(|y| y.0 == x.0) {
                            start.push(x);
                        }
                    }
                }
                return Some((Sel::Loop(l), start));
            }
        }
        None
    }

    /// Whether a node is there to be moved: a carved room's walls are only where its faces are.
    fn can_change(&self, r: &NodeRef) -> bool {
        self.planned() || matches!(r, NodeRef::Line(..))
    }

    /// What a click at w picks: nodes, then props, lines, paths and regions, of the kinds the
    /// palette lets clicks pick.
    fn pick(&self, w: P2) -> Sel {
        let tol = PICK / self.view.scale;
        let pk = &self.pickable;
        if self.world.is_some() {
            if let Some(s) = self.mark_at(w).filter(|_| pk.actors) {
                return s;
            }
            if !self.drawn() {
                return Sel::None;
            }
        }
        if let Some(r) = edit::node_near(&self.doc, w, tol).filter(|r| self.show_nodes && pk.node(r) && self.can_change(r)) {
            return Sel::Node(r);
        }
        if let Some(i) = self.actor_at(w).filter(|_| pk.actors) {
            return Sel::Actor(i);
        }
        if let Some(i) = self.prop_at(w).filter(|_| pk.props) {
            return Sel::Prop(i);
        }
        if let Some((k, _, _)) = self.shapes.line_near(&self.doc, w, tol, true).filter(|_| pk.lines) {
            return Sel::Line(k);
        }
        if let Some(k) = self.shapes.line_at(&self.doc, w).filter(|_| pk.lines) {
            return Sel::Line(k);
        }
        if !self.planned() {
            return Sel::None;
        }
        if let Some((k, _, _)) = self.shapes.path_near(&self.doc, w, tol, true).filter(|_| pk.paths) {
            return Sel::Path(k);
        }
        if let Some(e) = self.edge_at(w).filter(|_| pk.edges) {
            return e;
        }
        self.shapes.loop_at(w).filter(|_| pk.regions).map_or(Sel::None, Sel::Loop)
    }

    /// A loop's edge near w. An edge two loops share is the selected one's, else the outline's (a
    /// region's edges on the outline face the edge of the world: what's beyond is the outline's),
    /// else the higher region's (whose wall it is).
    fn edge_at(&self, w: P2) -> Option<Sel> {
        let tol = PICK / self.view.scale;
        let near = self.shapes.loop_edges_near(w, tol);
        let d0 = near.first()?.2;
        let cur = match self.sel {
            Sel::Loop(l) | Sel::Edge(l, _) | Sel::Node(NodeRef::Loop(l, _)) => Some(l),
            _ => None,
        };
        let (l, k, _) = near
            .iter()
            .copied()
            .filter(|c| c.2 <= d0 + 0.25 * tol)
            .max_by(|a, b| {
                (Some(a.0) == cur)
                    .cmp(&(Some(b.0) == cur))
                    .then((a.0 == 0).cmp(&(b.0 == 0)))
                    .then(edit::loop_z(&self.doc, a.0).total_cmp(&edit::loop_z(&self.doc, b.0)))
            })?;
        Some(Sel::Edge(l, k))
    }

    /// A drawing click: onto an existing loop node (shared), onto a loop's edge (a node is
    /// inserted there, so the edge is shared), or a free point.
    fn draw_click(&mut self, w: P2) {
        let tol = PICK / self.view.scale;
        if matches!(self.tool, Tool::Region | Tool::Room | Tool::Line("hedge" | "rock")) && self.drawing.len() >= 3 && dist(w, self.drawing[0]) <= tol {
            self.finish_drawing();
            return;
        }
        if self.tool == Tool::Room {
            let p = self.room_corner(w, false);
            if self.drawing.last() != Some(&p) {
                self.drawing.push(p);
            }
            return;
        }
        if matches!(self.tool, Tool::Path | Tool::Line(_) | Tool::Walk) {
            // no snapping: a path end exactly on a region's edge could take either side's height.
            // Ends go inside the floor they start from: a ramp slopes on to its end (cutting into a
            // plateau it runs into), a bridge's floating end lands at the floor's edge.
            let p = [w[0].round(), w[1].round()];
            if self.drawing.last() != Some(&p) {
                self.drawing.push(p);
            }
            return;
        }
        let p = match edit::node_near(&self.doc, w, tol) {
            Some(r @ NodeRef::Loop(..)) => edit::node_pos(&self.doc, r),
            _ => match self.shapes.loop_edge_near(w, tol) {
                Some((l, k, q)) => {
                    let r = edit::insert_loop_node(&mut self.doc, l, k, q);
                    self.refresh_shapes();
                    edit::node_pos(&self.doc, r)
                }
                None => [w[0].round(), w[1].round()],
            },
        };
        if self.drawing.last() != Some(&p) {
            self.drawing.push(p);
        }
    }

    fn finish_drawing(&mut self) {
        let pts = std::mem::take(&mut self.drawing);
        match self.tool {
            Tool::Region if pts.len() >= 3 => {
                let n = pts.len() as f64;
                let c = [pts.iter().map(|p| p[0]).sum::<f64>() / n, pts.iter().map(|p| p[1]).sum::<f64>() / n];
                let ground = edit::base_z(&self.doc, &self.shapes, c);
                let water = self.new.region_kind == "water";
                let pit = self.new.region_kind == "pit";
                let hole = self.new.region_kind == "open";
                // drawn outside everything, a new area: at the ground's height, with its own edge of the world
                let area = self.shapes.outside_everything(&pts);
                // a pond's surface 20 below the ground round it, its bed `depth` below that
                let z = if water {
                    ground - 20.0 - self.new.depth
                } else if pit {
                    ground - self.new.pit_depth
                } else if hole {
                    self.doc.outline.z
                } else if area || self.new.level {
                    ground
                } else {
                    ground + self.new.rise
                };
                let mut r = edit::new_region(&self.doc, pts, z);
                r.edge = self.new.edge.clone();
                if water {
                    r.kind = "water".into();
                    r.surface = Some(ground - 20.0);
                }
                if pit {
                    r.kind = "pit".into();
                }
                if hole {
                    r.kind = "open".into();
                }
                self.status = if hole {
                    format!("{} added: a hole down to the storey under this one", r.name)
                } else if area {
                    format!("{} added: a new area at the ground's height ({z:.0}), with an edge of the world of its own. Join it to the rest with a tunnel (U)", r.name)
                } else if self.new.level && !water && !pit {
                    format!("{} added level with the floor it's in ({z:.0}): PageUp/PageDown raise and sink it", r.name)
                } else {
                    format!("{} added at height {z:.0}: PageUp/PageDown raise and sink it", r.name)
                };
                self.doc.regions.push(r);
                self.sel = Sel::Loop(self.doc.regions.len());
                self.tool = Tool::Select;
            }
            Tool::Path if pts.len() >= 2 => {
                let mut p = edit::new_path(&self.doc, pts);
                p.width = self.new.path_width;
                p.mode = self.new.path_mode.clone();
                p.shape = self.new.path_shape.clone();
                self.status = if self.doc.settings.theme == "kakariko" && !p.is_stairs() {
                    format!("{} added as ground: stairs are one straight flight between two nodes", p.name)
                } else {
                    format!("{} added: its ends take the floor's height", p.name)
                };
                self.doc.paths.push(p);
                self.sel = Sel::Path(self.doc.paths.len() - 1);
                self.tool = Tool::Select;
            }
            Tool::Line("hedge") if pts.len() < 3 => self.status = "a hedge needs 3 points".into(),
            Tool::Line("rock") if pts.len() < 3 => self.status = "a rock needs 3 points round its footprint".into(),
            Tool::Line(kind) if pts.len() >= 2 => {
                let kind = if kind == "fence" { self.new.fence.as_str() } else { kind };
                let mut l = edit::new_line(&self.doc, kind, pts);
                match kind {
                    "fence" | "lattice" => l.closed = self.new.closed,
                    "dirt" => l.width = self.new.dirt_width,
                    "bridge" => l.width = self.new.bridge_width,
                    "rock" => {
                        let looks = overworld::doc::rock_looks();
                        let look = &looks[self.new.rock_look.min(looks.len() - 1)];
                        edit::rock_shape(&mut l, look);
                    }
                    "arch" => {
                        l.width = self.new.arch_width;
                        l.height = self.new.arch_height;
                    }
                    "tunnel" => {
                        l.width = self.new.tunnel_width;
                        l.height = self.new.tunnel_height;
                        if self.new.tunnel_rough {
                            l.noise = Some(edit::rough_walls());
                        }
                    }
                    _ => {}
                }
                self.status = format!("{} added", l.name);
                self.doc.lines.push(l);
                self.sel = Sel::Line(self.doc.lines.len() - 1);
                self.tool = Tool::Select;
            }
            Tool::Walk if !pts.is_empty() => self.finish_walk(pts),
            Tool::Room => self.finish_room(pts),
            Tool::Region => self.status = "a region needs 3 points".into(),
            Tool::Path | Tool::Line(_) => self.status = "it needs 2 points".into(),
            Tool::Select | Tool::Carve | Tool::Brush | Tool::Prop | Tool::Actor | Tool::Thing | Tool::Spawn | Tool::Walk => {}
        }
    }

    fn set_tool(&mut self, t: Tool) {
        let shapes = matches!(t, Tool::Region | Tool::Path | Tool::Line("dirt" | "tunnel" | "rock" | "arch")) || (t == Tool::Brush && self.painted_growth().is_none());
        if self.drawn() && self.doc.carved.is_some() && shapes {
            self.status = "this room is carved: it doesn't follow a plan any more. Change it with Carve (I), in 3D".into();
            return;
        }
        if t == Tool::Carve && self.layout == Layout::Plan && self.v3.is_some() {
            self.layout = Layout::Split;
        }
        // a place the builder doesn't draw keeps its shape
        if !self.drawn() && !chrome::PLACING.contains(&t) && t != Tool::Select {
            self.status = "this place's shape isn't drawn here: only things, starts and paths can be placed in it".into();
            return;
        }
        if t == Tool::Room && self.world.is_none() {
            self.status = "rooms are for the places of a world: make one with New world".into();
            return;
        }
        self.tool = t;
        self.drawing.clear();
    }

    fn fit(&mut self) {
        // every loop's nodes: areas drawn outside the outline too
        let pts: Vec<P2> = (0..edit::loop_count(&self.doc)).flat_map(|l| edit::loop_nodes(&self.doc, l).iter()).filter(|n| n.len() >= 2).map(|n| [n[0], n[1]]).collect();
        let mut bb = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for p in &pts {
            bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])];
        }
        if !self.drawn() {
            bb = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        }
        if let Some(s) = &self.scene {
            bb = [bb[0].min(s.bounds[0]), bb[1].min(s.bounds[1]), bb[2].max(s.bounds[2]), bb[3].max(s.bounds[3])];
        }
        if self.fit_pending {
            // all of it to begin with; after that, the room being edited
            for p in self.plots.iter().flat_map(|p| &p.walls) {
                bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])];
            }
        }
        if bb[0].is_finite() {
            self.view.fit(bb);
            if let Some(v) = &mut self.v3 {
                v.cam.frame(bb, self.doc.outline.z, v.aspect);
            }
        }
    }

    // ---- input ----------------------------------------------------------------------------

    fn keys(&mut self, ctx: &egui::Context) {
        let sc = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        if sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || sc(Modifiers::COMMAND, Key::Y) {
            self.redo();
        }
        if sc(Modifiers::COMMAND, Key::Z) {
            self.undo();
        }
        if sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            self.save(true);
        }
        if sc(Modifiers::COMMAND, Key::S) {
            self.save(false);
        }
        if sc(Modifiers::COMMAND, Key::O) {
            self.open();
        }
        if sc(Modifiers::COMMAND, Key::N) {
            self.new_doc();
        }
        // the storey over or under the one being edited
        for (k, up) in [(Key::PageUp, true), (Key::PageDown, false)] {
            if sc(Modifiers::COMMAND, k) {
                self.step_storey(up);
            }
        }
        if sc(Modifiers::COMMAND, Key::D) {
            self.duplicate_prop();
            self.duplicate_actor();
            self.duplicate_mark();
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Questionmark) || i.key_pressed(Key::F1)) {
            self.show_keys = !self.show_keys;
        }
        let (shift, ctrl) = ctx.input(|i| (i.modifiers.shift, i.modifiers.command));
        if ctrl {
            return;
        }
        let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
        let step = if shift { 100.0 } else { 20.0 };
        if self.carving() && self.carve_keys(ctx) {
            return;
        }
        if pressed(Key::Escape) {
            if !self.drawing.is_empty() {
                self.drawing.clear();
            } else if self.tool != Tool::Select {
                self.tool = Tool::Select;
            } else {
                self.sel = Sel::None;
            }
        }
        if pressed(Key::Enter) && !self.drawing.is_empty() {
            self.finish_drawing();
        }
        if pressed(Key::Backspace) && !self.drawing.is_empty() {
            self.drawing.pop();
        } else if pressed(Key::Delete) || pressed(Key::Backspace) {
            self.delete_selection();
        }
        if pressed(Key::V) {
            self.set_tool(Tool::Select);
        }
        if pressed(Key::R) {
            self.set_tool(Tool::Region);
        }
        if pressed(Key::B) {
            self.set_tool(Tool::Brush);
        }
        if pressed(Key::I) {
            self.set_tool(Tool::Carve);
        }
        if pressed(Key::K) {
            self.set_tool(Tool::Prop);
        }
        if pressed(Key::C) {
            self.set_tool(if self.world.is_some() { Tool::Thing } else { Tool::Actor });
        }
        if self.world.is_some() {
            if pressed(Key::X) {
                self.set_tool(Tool::Spawn);
            }
            if pressed(Key::L) {
                self.set_tool(Tool::Walk);
            }
            if pressed(Key::M) {
                self.set_tool(Tool::Room);
            }
        }
        if pressed(Key::D) {
            self.set_tool(Tool::Line("dirt"));
        }
        if pressed(Key::G) {
            self.set_tool(Tool::Line("fence"));
        }
        if pressed(Key::H) {
            self.set_tool(Tool::Line("bridge"));
        }
        if pressed(Key::J) {
            self.set_tool(Tool::Line("hedge"));
        }
        if pressed(Key::U) {
            self.set_tool(Tool::Line("tunnel"));
        }
        if pressed(Key::O) {
            self.set_tool(Tool::Line("rock"));
        }
        if pressed(Key::A) {
            self.set_tool(Tool::Line("arch"));
        }
        let fine = if shift { 1.0 } else { 15.0 };
        if pressed(Key::Q) {
            self.turn_prop(fine);
            self.turn_actor(fine);
            self.turn_mark(fine);
        }
        if pressed(Key::E) {
            self.turn_prop(-fine);
            self.turn_actor(-fine);
            self.turn_mark(-fine);
        }
        if self.tool == Tool::Brush {
            for (k, m) in [(Key::Num1, Mode::Raise), (Key::Num2, Mode::Lower), (Key::Num3, Mode::Smooth), (Key::Num4, Mode::Flatten), (Key::Num5, Mode::Bumps), (Key::Num6, Mode::Erase)] {
                if pressed(k) {
                    self.brush.mode = m;
                }
            }
            if pressed(Key::CloseBracket) {
                self.brush.radius = (self.brush.radius * 1.2).min(5000.0);
            }
            if pressed(Key::OpenBracket) {
                self.brush.radius = (self.brush.radius / 1.2).max(30.0);
            }
        }
        if pressed(Key::P) {
            self.set_tool(Tool::Path);
        }
        if pressed(Key::S) {
            self.toggle_sharp();
        }
        if pressed(Key::F) {
            self.fit();
        }
        if pressed(Key::T) {
            self.shading = match self.shading {
                Shading::Textured => Shading::Height,
                Shading::Height => Shading::Off,
                Shading::Off => Shading::Textured,
            };
        }
        if pressed(Key::N) {
            self.show_nodes = !self.show_nodes;
        }
        if pressed(Key::W) {
            if let Some(c) = self.cursor {
                self.play(Some(c));
            }
        }
        let brush = self.tool == Tool::Brush;
        if pressed(Key::PageUp) || (pressed(Key::CloseBracket) && !brush) {
            self.raise(step);
        }
        if pressed(Key::PageDown) || (pressed(Key::OpenBracket) && !brush) {
            self.raise(-step);
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = fixed_painter(ui, "plan");
        self.view.rect = resp.rect;
        if self.fit_pending && resp.rect.width() > 50.0 {
            self.fit();
            self.fit_pending = false;
        }
        let ctx = ui.ctx().clone();
        let hover = resp.hover_pos();
        self.cursor = hover.map(|p| self.view.to_world(p));

        // zoom and pan
        if resp.hovered() {
            let (scroll, zoom) = ctx.input(|i| (i.smooth_scroll_delta.y as f64, i.zoom_delta() as f64));
            let f = zoom * (scroll * 0.0018).exp();
            if (f - 1.0).abs() > 1e-6 {
                if let Some(h) = hover {
                    self.view.zoom_at(h, f);
                }
            }
        }
        if resp.dragged_by(PointerButton::Middle) || resp.dragged_by(PointerButton::Secondary) {
            self.pan(resp.drag_delta());
        }
        let tol = PICK / self.view.scale;
        if self.tool == Tool::Brush && resp.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_down()) {
            if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
                let start = ctx.input(|i| i.pointer.primary_pressed());
                self.paint_terrain(self.view.to_world(p), &ctx, start);
            }
        }
        if resp.drag_started_by(PointerButton::Primary) {
            let origin = ctx.input(|i| i.pointer.press_origin()).map(|p| self.view.to_world(p));
            self.gesture = if self.tool == Tool::Brush { Gesture::None } else { Gesture::Pan };
            let actor_handle = match self.sel {
                Sel::Actor(i) => self.actor_handle(i).map(|h| (i, h)),
                _ => None,
            };
            let tag = ctx.input(|i| i.pointer.press_origin()).filter(|_| self.tool == Tool::Select).and_then(|p| self.tag_at(p, &painter));
            let mark = origin.filter(|_| self.world.is_some() && tag.is_none()).and_then(|o| self.grab_mark(o));
            if let (Some(n), Some(o)) = (tag, origin) {
                self.go_to_room(n);
                if let Some(g) = self.start_moving_room(o) {
                    self.gesture = g;
                }
            } else if let (Tool::Room, true, Some(o)) = (self.tool, self.drawing.is_empty(), origin) {
                self.gesture = Gesture::NewRoom(self.room_corner(o, ctx.input(|i| i.modifiers.alt)));
            } else if let Some(d) = mark {
                self.gesture = Gesture::Mark(d);
            } else if let (Tool::Select | Tool::Prop | Tool::Actor, Some(o)) = (self.tool, origin.filter(|_| self.drawn())) {
                // the selected actor's handle and the actors (small, drawn on top), then the selected
                // prop's handles, then nodes, then any prop's footprint
                let handles = match self.sel {
                    Sel::Prop(i) => self.prop_handles(i).map(|h| (i, h)),
                    _ => None,
                };
                let actors = (self.pickable.actors && self.tool == Tool::Select) || self.tool == Tool::Actor;
                if let Some((i, _)) = actor_handle.filter(|(_, h)| dist(o, *h) <= tol * 1.3) {
                    self.gesture = Gesture::Actor(ActorDrag::Turn { i });
                } else if let Some(i) = self.actor_at(o).filter(|_| actors) {
                    self.sel = Sel::Actor(i);
                    let at = self.doc.actors[i].at;
                    self.gesture = Gesture::Actor(ActorDrag::Move { i, off: [at[0] - o[0], at[1] - o[1]] });
                } else if self.tool == Tool::Actor {
                    // the Actors tool drags only actors: elsewhere, the plan pans
                } else if let Some((i, _)) = handles.filter(|(_, (t, _, _))| dist(o, *t) <= tol * 1.3) {
                    self.gesture = Gesture::Prop(PropDrag::Turn { i });
                } else if let Some((i, (_, _, d0))) = handles.filter(|(_, (_, c, _))| dist(o, *c) <= tol * 1.3) {
                    self.gesture = Gesture::Prop(PropDrag::Scale { i, start: self.doc.props[i].scale, d0 });
                } else if let Some(r) = edit::node_near(&self.doc, o, tol).filter(|r| self.show_nodes && self.tool == Tool::Select && self.pickable.node(r) && self.can_change(r)) {
                    self.sel = Sel::Node(r);
                    self.gesture = Gesture::Nodes(edit::group(&self.doc, r));
                } else if let Some(i) = self.prop_at(o).filter(|_| self.pickable.props || self.tool == Tool::Prop) {
                    self.sel = Sel::Prop(i);
                    let at = self.doc.props[i].at;
                    self.gesture = Gesture::Prop(PropDrag::Move { i, off: [at[0] - o[0], at[1] - o[1]] });
                } else if let Some((sel, start)) = self.whole_at(o).filter(|_| self.tool == Tool::Select) {
                    self.sel = sel;
                    self.gesture = Gesture::Whole { start, from: o };
                }
            }
        }
        if resp.dragged_by(PointerButton::Primary) {
            match &self.gesture {
                Gesture::Nodes(refs) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let w = self.view.to_world(p);
                        let alt = ctx.input(|i| i.modifiers.alt);
                        // snap onto another loop node (welding to it), else whole units
                        let target = edit::node_near_except(&self.doc, w, tol, refs)
                            .filter(|r| !alt && matches!(r, NodeRef::Loop(..)))
                            .map(|r| edit::node_pos(&self.doc, r))
                            .unwrap_or([w[0].round(), w[1].round()]);
                        let refs = refs.clone();
                        edit::move_group(&mut self.doc, &refs, target);
                    }
                }
                Gesture::Prop(d) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let w = self.view.to_world(p);
                        let alt = ctx.input(|i| i.modifiers.alt);
                        self.drag_prop(*d, w, alt);
                    }
                }
                Gesture::Actor(d) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let w = self.view.to_world(p);
                        let alt = ctx.input(|i| i.modifiers.alt);
                        self.drag_actor(*d, w, alt);
                    }
                }
                Gesture::Mark(d) => {
                    let d = *d;
                    if let Some(p) = resp.interact_pointer_pos() {
                        let (w, alt) = (self.view.to_world(p), ctx.input(|i| i.modifiers.alt));
                        self.drag_mark(d, w, alt);
                    }
                }
                &Gesture::NewRoom(a) => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let b = self.room_corner(self.view.to_world(p), ctx.input(|i| i.modifiers.alt));
                        self.drawing = vec![a, [b[0], a[1]], b, [a[0], b[1]]];
                    }
                }
                Gesture::Room(_) => {
                    if let (Some(p), Gesture::Room(m)) = (resp.interact_pointer_pos(), std::mem::replace(&mut self.gesture, Gesture::None)) {
                        self.move_room(&m, self.view.to_world(p), ctx.input(|i| i.modifiers.alt));
                        self.gesture = Gesture::Room(m);
                    }
                }
                Gesture::Whole { start, from } => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let w = self.view.to_world(p);
                        let d = [w[0] - from[0], w[1] - from[1]];
                        let start = start.clone();
                        edit::move_whole(&mut self.doc, &start, d);
                        self.status = format!("moving by {:.0}, {:.0}", d[0].round(), d[1].round());
                    }
                }
                Gesture::Pan => self.pan(resp.drag_delta()),
                Gesture::None => {}
            }
        }
        if resp.drag_stopped() {
            if matches!(self.gesture, Gesture::NewRoom(_)) && !self.drawing.is_empty() {
                self.finish_drawing();
            }
            self.gesture = Gesture::None;
        }
        if resp.clicked() {
            let tag = resp.interact_pointer_pos().filter(|_| self.tool == Tool::Select).and_then(|p| self.tag_at(p, &painter));
            if let Some(n) = tag {
                self.go_to_room(n);
                self.click_select(Sel::Loop(0), false);
            } else if let Some(w) = resp.interact_pointer_pos().map(|p| self.view.to_world(p)) {
                match self.tool {
                    Tool::Select if resp.double_clicked() => {
                        if let Some(n) = self.other_room_at(w).filter(|_| self.shapes.loop_at(w).is_none()) {
                            self.go_to_room(n);
                        } else if !matches!(self.pick(w), Sel::Node(_)) && !self.insert_at(w) {
                            self.status = "double-click on a line to add a node".into();
                        }
                    }
                    Tool::Select => {
                        let shift = ctx.input(|i| i.modifiers.shift);
                        self.click_select(self.pick(w), shift);
                    }
                    Tool::Brush | Tool::Carve => {}
                    Tool::Prop => match self.prop_at(w) {
                        Some(i) => self.sel = Sel::Prop(i),
                        None => self.place_prop(w),
                    },
                    Tool::Actor => match self.actor_at(w) {
                        Some(i) => self.sel = Sel::Actor(i),
                        None => self.place_actor(w),
                    },
                    Tool::Thing | Tool::Spawn => match self.mark_at(w) {
                        Some(s) => self.sel = s,
                        None => self.place_mark(w, None),
                    },
                    Tool::Walk if resp.double_clicked() => self.finish_drawing(),
                    Tool::Path | Tool::Line(_) if resp.double_clicked() => self.finish_drawing(),
                    _ => self.draw_click(w),
                }
            }
        }
        if resp.secondary_clicked() {
            self.menu_at = resp.interact_pointer_pos().map(|p| self.view.to_world(p));
        }
        let mut action = None;
        if let Some(at) = self.menu_at {
            let near_node = edit::node_near(&self.doc, at, tol).filter(|r| self.drawn() && self.can_change(r));
            let near_line = self.planned() && self.shapes.loop_edge_near(at, tol).is_some() || self.shapes.path_near(&self.doc, at, tol, false).is_some();
            resp.context_menu(|ui| {
                if ui.button("Play from here").clicked() {
                    action = Some(Action::PlayAt(at));
                    ui.close();
                }
                if let Some(r) = near_node {
                    self.sel = Sel::Node(r);
                    if ui.button("Delete node").clicked() {
                        action = Some(Action::Delete);
                        ui.close();
                    }
                    if matches!(r, NodeRef::Loop(..)) && ui.button("Sharp / smooth corner").clicked() {
                        action = Some(Action::ToggleSharp);
                        ui.close();
                    }
                } else if near_line && ui.button("Add node here").clicked() {
                    action = Some(Action::Insert(at));
                    ui.close();
                }
                if near_node.is_none() && self.planned() {
                    if let Some(l) = self.shapes.loop_at(at) {
                        ui.separator();
                        ui.label(edit::loop_name(&self.doc, l));
                        if ui.button("Raise 20").clicked() {
                            self.sel = Sel::Loop(l);
                            action = Some(Action::Raise(20.0));
                        }
                        if ui.button("Sink 20").clicked() {
                            self.sel = Sel::Loop(l);
                            action = Some(Action::Raise(-20.0));
                        }
                    }
                }
                ui.separator();
                if ui.button("Fit view").clicked() {
                    action = Some(Action::Fit);
                    ui.close();
                }
            });
        }
        match action {
            Some(Action::PlayAt(p)) => self.play(Some(p)),
            Some(Action::Insert(p)) => {
                self.insert_at(p);
            }
            Some(Action::Delete) => self.delete_selection(),
            Some(Action::ToggleSharp) => self.toggle_sharp(),
            Some(Action::Raise(dz)) => self.raise(dz),
            Some(Action::Fit) => self.fit(),
            None => {}
        }

        self.refresh_shapes();
        self.paint(&painter, &ctx, hover);
        self.plan_overlays(ui, resp.rect);
    }

    /// A prop drag in the plan or 3D at w (Alt: no snapping).
    fn drag_prop(&mut self, d: PropDrag, w: P2, alt: bool) {
        match d {
            PropDrag::Move { i, off } => {
                let p = [w[0] + off[0], w[1] + off[1]];
                self.doc.props[i].at = if alt { p } else { [p[0].round(), p[1].round()] };
            }
            PropDrag::Turn { i } => {
                let at = self.doc.props[i].at;
                let a = (w[1] - at[1]).atan2(w[0] - at[0]).to_degrees() - 90.0;
                let a = if alt { a } else { (a / 15.0).round() * 15.0 };
                let a = ((a % 360.0) + 540.0) % 360.0 - 180.0;
                self.doc.props[i].yaw = (a * 100.0).round() / 100.0;
                self.place_yaw = self.doc.props[i].yaw;
            }
            PropDrag::Scale { i, start, d0 } => {
                let at = self.doc.props[i].at;
                let f = dist(w, at) / d0;
                let f = if alt { f } else { (f / 0.05).round() * 0.05 };
                let s = [f, f, start[2] * f / start[0].max(1e-6)];
                let lim = self.kit.as_ref().and_then(|k| k.get(&self.doc.props[i].piece)).map(|p| p.scale.clone()).unwrap_or_default();
                // the footprint scales; the height follows only where the piece scales evenly
                let s = if lim.uniform { lim.clamp(s) } else { lim.clamp([s[0], s[1], start[2]]) };
                self.doc.props[i].scale = s.map(|x| (x * 1000.0).round() / 1000.0);
            }
        }
    }

    /// The 3D view: orbit, pan and zoom; click to select; drag the selected region to raise or
    /// sink it.
    fn view3d_ui(&mut self, ui: &mut egui::Ui) {
        let Some(mut cam) = self.v3.as_ref().map(|v| v.cam) else {
            ui.label("The 3D view needs the wgpu backend.");
            return;
        };
        let (resp, painter) = fixed_painter(ui, "3d view");
        let rect = resp.rect;
        if rect.width() < 4.0 || rect.height() < 4.0 {
            return;
        }
        let ctx = ui.ctx().clone();
        let aspect = rect.width() / rect.height();
        let ray = |cam: &crate::view3d::Camera, p: Pos2| {
            let ndc = [(p.x - rect.left()) / rect.width() * 2.0 - 1.0, 1.0 - (p.y - rect.top()) / rect.height() * 2.0];
            let (o, d) = cam.ray(aspect, ndc);
            ([o.x as f64, o.y as f64, o.z as f64], [d.x as f64, d.y as f64, d.z as f64])
        };
        let scene = self.scene.clone();
        let hit_at = |cam: &crate::view3d::Camera, p: Pos2| {
            let (o, d) = ray(cam, p);
            scene.as_ref().and_then(|s| s.raycast(o, d))
        };
        // for wall pieces: the point under the pointer (a wall's face, or a floor) and where to put
        // one down for it to fit there (a little out from a face, so that face is the nearest wall)
        let wall_spot = |cam: &crate::view3d::Camera, p: Pos2| -> Option<([f64; 3], P2)> {
            let (o, d) = ray(cam, p);
            let s = scene.as_ref()?;
            let floor = s.raycast(o, d);
            match s.raycast_wall(o, d) {
                Some((t, q, n)) if floor.is_none_or(|f| t < f.0) => Some((q, [q[0] + n[0] * 5.0, q[1] + n[1] * 5.0])),
                _ => floor.map(|(_, q)| (q, [q[0], q[1]])),
            }
        };
        let wall_tool = self.tool == Tool::Prop && self.chosen_on_wall();
        if let Some(h) = resp.hover_pos() {
            if let Some((_, q)) = hit_at(&cam, h) {
                self.cursor = Some([q[0], q[1]]);
            }
            let (scroll, zoom) = ctx.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let f = (-scroll * 0.0018).exp() / zoom;
            if (f - 1.0).abs() > 1e-6 {
                cam.zoom(f);
            }
        }
        let alt = ctx.input(|i| i.modifiers.alt);
        let painting = self.tool == Tool::Brush && !alt;
        let carving = self.carving() && !alt;
        let step3 = if ctx.input(|i| i.modifiers.shift) { 1.0 } else { 10.0 };
        if painting && resp.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_down()) {
            let start = ctx.input(|i| i.pointer.primary_pressed());
            if let Some(q) = ctx.input(|i| i.pointer.interact_pos()).and_then(|p| hit_at(&cam, p)).map(|x| x.1) {
                self.paint_terrain([q[0], q[1]], &ctx, start);
            }
        }
        if resp.drag_started_by(PointerButton::Primary) {
            self.gesture3 = if painting { Gesture3::Paint } else { Gesture3::Orbit };
            let origin = ctx.input(|i| i.pointer.press_origin());
            if carving && origin.is_some_and(|o| self.carve_grab(&Eye { cam: &cam, rect }, o, step3)) {
                self.gesture3 = Gesture3::Carve;
            }
            let origin = origin.filter(|_| !self.carving());
            // dragging an actor or a prop moves it, over the plane at its height; a wall piece or
            // opening slides along the walls under the pointer
            let mark = origin.filter(|_| !painting && self.world.is_some() && (self.pickable.actors || self.tool != Tool::Select)).and_then(|o| self.mark_at_3d(&cam, rect, o));
            if let Some(s) = mark {
                let at = self.mark_point(s).unwrap_or_default();
                let q = origin.map(|o| ray(&cam, o)).and_then(|(o, d)| (d[2].abs() > 1e-6).then(|| (at[2] - o[2]) / d[2]).filter(|&t| t > 0.0).map(|t| [o[0] + d[0] * t, o[1] + d[1] * t])).unwrap_or([at[0], at[1]]);
                self.sel = s;
                self.gesture3 = Gesture3::Mark { drag: self.move_from(s, [at[0] - q[0], at[1] - q[1]]), z: at[2] };
            }
            let origin = origin.filter(|_| mark.is_none() && self.drawn());
            let actor = origin.filter(|_| !painting && (self.pickable.actors || self.tool == Tool::Actor)).and_then(|o| self.actor_at_3d(&cam, rect, o));
            if let Some(i) = actor {
                let a = &self.doc.actors[i];
                let z = self.actor_z(i).unwrap_or(0.0);
                let q = origin.map(|o| ray(&cam, o)).and_then(|(o, d)| (d[2].abs() > 1e-6).then(|| (z - o[2]) / d[2]).filter(|&t| t > 0.0).map(|t| [o[0] + d[0] * t, o[1] + d[1] * t])).unwrap_or(a.at);
                self.sel = Sel::Actor(i);
                self.gesture3 = Gesture3::Actor { i, off: [a.at[0] - q[0], a.at[1] - q[1]], z };
            } else if let (Some(o), false) = (origin, painting) {
                if let Some(i) = wall_spot(&cam, o).and_then(|(q, _)| self.wall_prop_near(q)) {
                    self.sel = Sel::Prop(i);
                    self.gesture3 = Gesture3::WallProp { i };
                } else if let Some((_, q)) = hit_at(&cam, o) {
                    if let Some(i) = self.prop_at([q[0], q[1]]) {
                        let at = self.doc.props[i].at;
                        self.sel = Sel::Prop(i);
                        self.gesture3 = if self.on_wall(i) { Gesture3::WallProp { i } } else { Gesture3::Prop { i, off: [at[0] - q[0], at[1] - q[1]], z: q[2] } };
                    }
                }
            }
            if let (Sel::Loop(_), Some(o), false) = (self.sel, origin, painting) {
                if let Some((t, q)) = hit_at(&cam, o) {
                    let ls = self.selected_loops();
                    if self.shapes.loop_at([q[0], q[1]]).is_some_and(|l| ls.contains(&l)) {
                        let per_px = 2.0 * t * (FOV.to_radians() as f64 * 0.5).tan() / rect.height() as f64;
                        let ls = ls.into_iter().map(|l| (l, edit::loop_z(&self.doc, l))).collect();
                        self.gesture3 = Gesture3::Height { ls, per_px, dy: 0.0 };
                    }
                }
            }
        }
        if resp.dragged_by(PointerButton::Primary) {
            let d = resp.drag_delta();
            let snap = if ctx.input(|i| i.modifiers.shift) { 1.0 } else { 5.0 };
            match &mut self.gesture3 {
                Gesture3::Orbit => cam.orbit(d, self.tool == Tool::Carve),
                Gesture3::Height { ls, per_px, dy } => {
                    *dy += d.y as f64;
                    // the first region snaps; the others keep their heights relative to it
                    let delta = ((ls[0].1 - *dy * *per_px) / snap).round() * snap - ls[0].1;
                    for &(l, start) in ls.iter() {
                        if l == 0 {
                            self.doc.outline.z = start + delta;
                        } else {
                            self.doc.regions[l - 1].z = start + delta;
                        }
                    }
                }
                Gesture3::Prop { i, off, z } => {
                    let (i, off, z) = (*i, *off, *z);
                    if let Some(p) = resp.interact_pointer_pos() {
                        let (o, d) = ray(&cam, p);
                        if d[2].abs() > 1e-6 {
                            let t = (z - o[2]) / d[2];
                            if t > 0.0 {
                                let w = [o[0] + d[0] * t - off[0], o[1] + d[1] * t - off[1]];
                                let alt = ctx.input(|i| i.modifiers.alt);
                                self.drag_prop(PropDrag::Move { i, off: [0.0, 0.0] }, w, alt);
                            }
                        }
                    }
                }
                Gesture3::WallProp { i } => {
                    let i = *i;
                    if let Some((_, at)) = resp.interact_pointer_pos().and_then(|p| wall_spot(&cam, p)) {
                        self.doc.props[i].at = at.map(|x| x.round());
                    }
                }
                Gesture3::Actor { i, off, z } => {
                    let (i, off, z) = (*i, *off, *z);
                    if let Some(p) = resp.interact_pointer_pos() {
                        let (o, d) = ray(&cam, p);
                        if d[2].abs() > 1e-6 {
                            let t = (z - o[2]) / d[2];
                            if t > 0.0 {
                                let w = [o[0] + d[0] * t + off[0], o[1] + d[1] * t + off[1]];
                                let alt = ctx.input(|i| i.modifiers.alt);
                                self.drag_actor(ActorDrag::Move { i, off: [0.0, 0.0] }, w, alt);
                            }
                        }
                    }
                }
                Gesture3::Mark { drag, z } => {
                    let (drag, z) = (*drag, *z);
                    if let Some(p) = resp.interact_pointer_pos() {
                        let (o, d) = ray(&cam, p);
                        let t = (z - o[2]) / d[2];
                        if d[2].abs() > 1e-6 && t > 0.0 {
                            let alt = ctx.input(|i| i.modifiers.alt);
                            self.drag_mark(drag, [o[0] + d[0] * t, o[1] + d[1] * t], alt);
                        }
                    }
                }
                Gesture3::Carve => {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let more = ctx.input(|i| i.modifiers.command);
                        self.carve_drag(&Eye { cam: &cam, rect }, p, step3, more);
                    }
                }
                Gesture3::Paint | Gesture3::None => {}
            }
        }
        if resp.dragged_by(PointerButton::Middle) {
            cam.orbit(resp.drag_delta(), self.tool == Tool::Carve);
        }
        if resp.dragged_by(PointerButton::Secondary) {
            cam.pan(resp.drag_delta(), rect.height());
        }
        if resp.drag_stopped() {
            if matches!(self.gesture3, Gesture3::Carve) {
                self.carve_drop();
            }
            self.gesture3 = Gesture3::None;
        }
        if resp.clicked() && self.tool == Tool::Carve {
            if let Some(p) = resp.interact_pointer_pos().filter(|_| carving) {
                if !resp.double_clicked() {
                    self.carve_click(&Eye { cam: &cam, rect }, p, step3, ctx.input(|i| i.modifiers.shift));
                } else if let Some((_, q)) = hit_at(&cam, p) {
                    cam.target = glam::Vec3::from(q.map(|x| x as f32));
                }
            }
        } else if resp.clicked() && !painting {
            let hit = resp.interact_pointer_pos().and_then(|p| hit_at(&cam, p));
            let spot = resp.interact_pointer_pos().and_then(|p| wall_spot(&cam, p));
            let on_wall_prop = spot.and_then(|(q, _)| self.wall_prop_near(q));
            let actor = resp.interact_pointer_pos().filter(|_| self.pickable.actors || self.tool == Tool::Actor).and_then(|p| self.actor_at_3d(&cam, rect, p));
            let s = match (on_wall_prop, hit) {
                _ if actor.is_some() => Sel::Actor(actor.unwrap()),
                (Some(i), _) => Sel::Prop(i),
                (None, Some((_, q))) => {
                    let w = [q[0], q[1]];
                    match (self.prop_at(w), self.shapes.line_near(&self.doc, w, 1.0, true), self.shapes.path_near(&self.doc, w, 1.0, true)) {
                        (Some(i), _, _) => Sel::Prop(i),
                        (None, Some((k, _, _)), _) => Sel::Line(k),
                        (None, None, Some((k, _, _))) => Sel::Path(k),
                        _ => match self.shapes.line_at(&self.doc, w) {
                            Some(k) => Sel::Line(k),
                            None => self.shapes.loop_at(w).map_or(Sel::None, Sel::Loop),
                        },
                    }
                }
                (None, None) => Sel::None,
            };
            let shift = ctx.input(|i| i.modifiers.shift);
            let mark = resp.interact_pointer_pos().filter(|_| self.world.is_some() && (self.pickable.actors || self.tool != Tool::Select)).and_then(|p| self.mark_at_3d(&cam, rect, p));
            match (self.tool, hit, s) {
                (Tool::Walk, Some((_, q)), _) => {
                    if resp.double_clicked() {
                        self.finish_drawing();
                    } else {
                        self.draw_click([q[0], q[1]]);
                    }
                }
                _ if mark.is_some() => self.sel = mark.unwrap(),
                (Tool::Thing | Tool::Spawn, Some((_, q)), _) => self.place_mark([q[0], q[1]], Some(q[2])),
                _ if !self.drawn() => self.sel = Sel::None,
                (Tool::Prop, _, Sel::Loop(_) | Sel::Path(_) | Sel::Line(_) | Sel::None) if wall_tool => {
                    if let Some((_, at)) = spot {
                        self.place_prop(at);
                    }
                }
                (Tool::Prop, Some((_, q)), Sel::Loop(_) | Sel::Path(_) | Sel::None) => self.place_prop([q[0], q[1]]),
                (Tool::Actor, Some((_, q)), Sel::Loop(_) | Sel::Path(_) | Sel::Line(_) | Sel::Prop(_) | Sel::None) => self.place_actor([q[0], q[1]]),
                _ => self.click_select(s, shift),
            }
            if resp.double_clicked() {
                if let Some((_, q)) = hit {
                    cam.target = glam::Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32);
                }
            }
        }
        if resp.secondary_clicked() {
            self.menu3_at = resp.interact_pointer_pos().and_then(|p| hit_at(&cam, p)).map(|(_, q)| [q[0], q[1]]);
        }
        let mut walk_at = None;
        let mut frame = false;
        let menu_at = self.menu3_at;
        resp.context_menu(|ui| {
            if let Some(at) = menu_at {
                if ui.button("Play from here").clicked() {
                    walk_at = Some(at);
                    ui.close();
                }
            }
            if ui.button("Frame the level").clicked() {
                frame = true;
                ui.close();
            }
        });

        let draws = if self.world.is_some() { self.mark_draws() } else { self.actor_draws() };
        let generation = self.looks_generation();
        let v3 = self.v3.as_mut().unwrap();
        v3.cam = cam;
        v3.set_actors(generation, &draws);
        let ppp = ctx.pixels_per_point();
        let id = v3.render((rect.width() * ppp) as u32, (rect.height() * ppp) as u32);
        painter.image(id, rect, egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);

        // overlays: the selection at its height, drawn over everything like a gizmo
        let line3 = |pts: &[[f64; 3]], closed: bool, stroke: Stroke| {
            let n = pts.len();
            let m = if closed { n } else { n.saturating_sub(1) };
            for i in 0..m {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                let pa = cam.project(rect, glam::Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32));
                let pb = cam.project(rect, glam::Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32));
                if let (Some(pa), Some(pb)) = (pa, pb) {
                    painter.line_segment([pa, pb], stroke);
                }
            }
        };
        let mut sel_loops = self.selected_loops();
        if let Sel::Node(NodeRef::Loop(l, _)) = self.sel {
            sel_loops.push(l);
        }
        // outlines at the design height plus the painted terrain under them
        let field = self.doc.terrain.as_ref().map(|t| {
            let polys: Vec<Vec<P2>> = (0..self.shapes.loops.len()).map(|l| self.shapes.poly(l)).collect();
            (t, polys)
        });
        let field = field.as_ref().map(|(t, polys)| overworld::terrain::Field::new(t, &self.doc, polys));
        let lift = |p: P2| field.as_ref().map_or(0.0, |f| f.at(p));
        for (n, &l) in sel_loops.iter().enumerate() {
            let z = edit::loop_z(&self.doc, l);
            let pts: Vec<[f64; 3]> = self.shapes.loops[l].iter().map(|x| [x.0[0], x.0[1], z + 1.0 + lift(x.0)]).collect();
            line3(&pts, true, Stroke::new(4.0, Color32::from_black_alpha(120)));
            line3(&pts, true, Stroke::new(2.0, Color32::from_rgb(255, 150, 50)));
            if let (Gesture3::Height { .. }, 0) = (&self.gesture3, n) {
                if let Some(p) = resp.interact_pointer_pos() {
                    let more = if sel_loops.len() > 1 { format!(" (+{} more)", sel_loops.len() - 1) } else { String::new() };
                    painter.text(p + Vec2::new(14.0, -14.0), Align2::LEFT_BOTTOM, format!("{}  {z:.0}{more}", edit::loop_name(&self.doc, l)), FontId::proportional(14.0), Color32::WHITE);
                }
            }
        }
        if self.carving() {
            self.paint_carving(&painter, &Eye { cam: &cam, rect }, resp.hover_pos(), step3);
        }
        if self.tool == Tool::Brush {
            if let Some((_, q)) = resp.hover_pos().and_then(|h| hit_at(&cam, h)) {
                let scene = self.scene.as_ref();
                for (r, w) in [(self.brush.radius, 2.0), (self.brush.radius * self.brush.falloff, 1.0)] {
                    let pts: Vec<[f64; 3]> = (0..48)
                        .map(|k| {
                            let a = k as f64 / 48.0 * std::f64::consts::TAU;
                            let p = [q[0] + r * a.cos(), q[1] + r * a.sin()];
                            [p[0], p[1], scene.and_then(|s| s.floor_z(p)).unwrap_or(q[2]) + 3.0]
                        })
                        .collect();
                    line3(&pts, true, Stroke::new(w, brush_colour(self.brush.mode)));
                }
            }
        }
        let sel_path = match self.sel {
            Sel::Path(k) | Sel::Node(NodeRef::Path(k, _)) => Some(k),
            _ => None,
        };
        if let Some(k) = sel_path {
            if let Ok(pr) = crate::profile::profile(&self.doc, &self.shapes, k) {
                let pts: Vec<[f64; 3]> = pr.geo.st.iter().map(|x| [x.p[0], x.p[1], x.z + 2.0]).collect();
                line3(&pts, false, Stroke::new(3.0, Color32::from_rgb(235, 130, 255)));
            }
        }
        // the selected line, prop or node, in the selection's orange: a rock as a cage of its
        // contours, an arch along its top, anything else along the ground
        let hi = |pts: &[[f64; 3]], closed: bool| {
            line3(pts, closed, Stroke::new(4.0, Color32::from_black_alpha(120)));
            line3(pts, closed, Stroke::new(2.0, Color32::from_rgb(255, 150, 50)));
        };
        let ground = |p: P2| edit::base_z(&self.doc, &self.shapes, p) + lift(p);
        let floor = |p: P2| self.scene.as_ref().and_then(|s| s.floor_z(p)).unwrap_or_else(|| ground(p));
        let sel_line = match self.sel {
            Sel::Line(k) | Sel::Node(NodeRef::Line(k, _)) => Some(k),
            _ => None,
        };
        if let Some(k) = sel_line.filter(|&k| k < self.shapes.lines.len()) {
            let l = &self.doc.lines[k];
            let c = &self.shapes.lines[k];
            let plan: Vec<P2> = c.iter().map(|x| x.0).collect();
            match l.kind.as_str() {
                "rock" if plan.len() > 3 => {
                    // its foot on the design ground (the build's floor there may be its own top)
                    let foot = plan.iter().map(|&p| ground(p)).fold(f64::INFINITY, f64::min);
                    let base: Vec<[f64; 3]> = plan.iter().map(|p| [p[0], p[1], foot + 1.0]).collect();
                    hi(&base, true);
                    let rings = edit::rock_contours(l, &plan);
                    for (ring, ct) in rings.iter().zip(&l.contours) {
                        let pts: Vec<[f64; 3]> = ring.iter().map(|p| [p[0], p[1], foot + ct.z + 1.0]).collect();
                        hi(&pts, true);
                    }
                    // a few uprights joining them
                    let n = plan.len().saturating_sub(1).max(1);
                    for j in (0..n).step_by((n / 6).max(1)) {
                        let mut up = vec![base[j]];
                        up.extend(rings.iter().zip(&l.contours).map(|(r, ct)| [r[j][0], r[j][1], foot + ct.z + 1.0]));
                        hi(&up, false);
                    }
                }
                "arch" if plan.len() >= 2 => {
                    let h = l.height.or(self.theme.rocks.as_ref().map(|r| r.arch.height)).unwrap_or(560.0);
                    let feet = [ground(plan[0]), ground(plan[plan.len() - 1])];
                    let total: f64 = plan.windows(2).map(|w| dist(w[0], w[1])).sum::<f64>().max(1e-9);
                    let mut s = 0.0;
                    let mut pts = vec![];
                    for (i, p) in plan.iter().enumerate() {
                        if i > 0 {
                            s += dist(plan[i - 1], *p);
                        }
                        pts.push([p[0], p[1], overworld::rocks::arch_z(feet, h, s / total) + 3.0]);
                    }
                    hi(&pts, false);
                }
                "tunnel" => {
                    let built = self.level.as_ref().and_then(|lv| lv.tunnels.iter().find(|t| t.0 == k)).map(|t| t.1.iter().map(|q| [q[0], q[1], q[2] + 3.0]).collect::<Vec<_>>());
                    hi(&built.unwrap_or_else(|| plan.iter().map(|&p| [p[0], p[1], floor(p) + 3.0]).collect()), false);
                }
                _ => {
                    let pts: Vec<[f64; 3]> = plan.iter().map(|&p| [p[0], p[1], floor(p) + 3.0]).collect();
                    hi(&pts, false);
                }
            }
        }
        if let Sel::Prop(i) = self.sel {
            if i < self.doc.props.len() {
                let fp = self.prop_footprint(i);
                let z = self.doc.props[i].z.or(self.prop_z(i)).unwrap_or_else(|| floor(self.doc.props[i].at));
                let tall = self.kit.as_ref().and_then(|k| k.get(&self.doc.props[i].piece)).map_or(60.0, |p| (p.bounds[1][2] - p.bounds[0][2]) * self.doc.props[i].scale[2]);
                let lo: Vec<[f64; 3]> = fp.iter().map(|p| [p[0], p[1], z + 1.0]).collect();
                let up: Vec<[f64; 3]> = fp.iter().map(|p| [p[0], p[1], z + tall]).collect();
                hi(&lo, true);
                hi(&up, true);
                for (a, b) in lo.iter().zip(&up) {
                    hi(&[*a, *b], false);
                }
            }
        }
        // a node: a post standing on it
        if let Sel::Node(r) = self.sel {
            let p = edit::node_pos(&self.doc, r);
            let z = match r {
                NodeRef::Path(k, i) => self.doc.paths[k].nodes[i].get(2).copied().flatten().unwrap_or_else(|| floor(p)),
                _ => floor(p),
            };
            hi(&[[p[0], p[1], z], [p[0], p[1], z + 150.0]], false);
            if let Some(q) = cam.project(rect, glam::Vec3::new(p[0] as f32, p[1] as f32, (z + 150.0) as f32)) {
                painter.circle(q, 5.0, Color32::from_rgb(255, 150, 50), Stroke::new(1.5, Color32::BLACK));
            }
        }
        if let Some(p) = self.profile_hover {
            if let Some(z) = self.scene.as_ref().and_then(|s| s.floor_z(p)) {
                if let Some(s) = cam.project(rect, glam::Vec3::new(p[0] as f32, p[1] as f32, z as f32)) {
                    painter.circle_stroke(s, 9.0, Stroke::new(2.5, Color32::WHITE));
                }
            }
        }
        // the selected prop: its footprint at its base, and which way it faces
        if let Sel::Prop(i) = self.sel {
            let prop = &self.doc.props[i];
            let z = prop.z.or(self.prop_z(i)).or_else(|| self.scene.as_ref().and_then(|s| s.floor_z(prop.at))).unwrap_or(0.0) + 2.0;
            let pts: Vec<[f64; 3]> = self.prop_footprint(i).iter().map(|q| [q[0], q[1], z]).collect();
            line3(&pts, true, Stroke::new(4.0, Color32::from_black_alpha(120)));
            line3(&pts, true, Stroke::new(2.0, PROP_COLOUR));
            let f = overworld::props::facing(prop.yaw);
            let r = pts.iter().map(|q| (q[0] - prop.at[0]).hypot(q[1] - prop.at[1])).fold(40.0, f64::max);
            line3(&[[prop.at[0], prop.at[1], z], [prop.at[0] + f[0] * r * 1.15, prop.at[1] + f[1] * r * 1.15, z]], false, Stroke::new(2.0, PROP_COLOUR));
        }
        if self.world.is_some() {
            self.paint_marks_3d(&painter, &cam, rect, resp.hover_pos());
        } else {
            self.paint_actors_3d(&painter, &cam, rect, resp.hover_pos());
        }
        // the ghost: where a wall piece would go (the one being put down, or dragged), or why not
        let ghost = match (&self.gesture3, resp.hover_pos()) {
            (Gesture3::WallProp { i }, _) => self.doc.props.get(*i).cloned().zip(resp.interact_pointer_pos()),
            (_, Some(h)) if wall_tool => wall_spot(&cam, h).map(|(_, at)| (Prop { level: None, piece: self.piece.clone(), at, z: None, yaw: 0.0, scale: [1.0; 3] }, h)),
            _ => None,
        };
        if let Some((prop, h)) = ghost {
            match self.ghost(&prop) {
                Some(Ok(pv)) => {
                    let fill = Color32::from_rgba_unmultiplied(90, 235, 170, 70);
                    let mut mesh = egui::epaint::Mesh::default();
                    for t in &pv.tris {
                        let s: Vec<Pos2> = t.iter().filter_map(|q| cam.project(rect, glam::Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32))).collect();
                        if s.len() == 3 {
                            let base = mesh.vertices.len() as u32;
                            for p in s {
                                mesh.colored_vertex(p, fill);
                            }
                            mesh.add_triangle(base, base + 1, base + 2);
                        }
                    }
                    painter.add(Shape::mesh(mesh));
                    // its foot along the wall, and which way it faces
                    let f = overworld::props::facing(pv.prop.yaw);
                    let z = pv.prop.z.unwrap_or(0.0) + 1.0;
                    let (o, ac) = (pv.prop.at, [f[1], -f[0]]);
                    let w = pv.tris.iter().flatten().map(|q| ((q[0] - o[0]) * ac[0] + (q[1] - o[1]) * ac[1]).abs()).fold(20.0, f64::max);
                    line3(&[[o[0] - ac[0] * w, o[1] - ac[1] * w, z], [o[0] + ac[0] * w, o[1] + ac[1] * w, z]], false, Stroke::new(3.0, PROP_COLOUR));
                    line3(&[[o[0], o[1], z], [o[0] + f[0] * 60.0, o[1] + f[1] * 60.0, z]], false, Stroke::new(2.0, PROP_COLOUR));
                    let what = if matches!(self.gesture3, Gesture3::WallProp { .. }) { "let go: move it here" } else { "click: put it here" };
                    let text = format!("{what} · the wall is {:.0} wide here", pv.room);
                    painter.text(h + Vec2::new(15.0, 1.0), Align2::LEFT_BOTTOM, &text, FontId::proportional(13.0), Color32::from_black_alpha(220));
                    painter.text(h + Vec2::new(14.0, 0.0), Align2::LEFT_BOTTOM, &text, FontId::proportional(13.0), PROP_COLOUR);
                }
                Some(Err(e)) => {
                    let red = Color32::from_rgb(255, 110, 90);
                    painter.circle_stroke(h, 10.0, Stroke::new(2.5, red));
                    let e = e.split_once(": ").map_or(e.as_str(), |x| x.1).to_string();
                    painter.text(h + Vec2::new(15.0, 1.0), Align2::LEFT_BOTTOM, &e, FontId::proportional(13.0), Color32::from_black_alpha(220));
                    painter.text(h + Vec2::new(14.0, 0.0), Align2::LEFT_BOTTOM, &e, FontId::proportional(13.0), red);
                }
                None => {}
            }
        }
        let hint = {
            if self.tool == Tool::Brush {
                "drag: paint · Alt-drag or middle-drag: orbit · right-drag: pan · wheel: zoom · Ctrl: lower · Shift: smooth"
            } else if self.tool == Tool::Carve {
                self.carve_hint()
            } else if wall_tool {
                "hover a wall: the ghost shows where it goes (red: why it can't) · click: put it there · drag one along the walls · drag elsewhere: orbit"
            } else if self.tool == Tool::Prop {
                "click: place the Kit panel's piece · drag a prop: move it · Q / E: turn · drag elsewhere: orbit · right-drag: pan"
            } else if matches!(self.tool, Tool::Thing | Tool::Spawn) {
                "click the ground: place it · drag one: move it · Q / E: turn · PgUp / PgDn: raise · drag elsewhere: orbit · right-drag: pan"
            } else if self.tool == Tool::Walk {
                "click the ground: a point of the path · double-click or Enter: finish · drag: orbit · right-drag: pan"
            } else if self.tool == Tool::Actor {
                "click the ground: place the palette's actor · drag an actor: move it · Q / E: turn · PgUp / PgDn: raise · drag elsewhere: orbit"
            } else {
                "drag: orbit · right-drag: pan · wheel: zoom · double-click: orbit round that spot · drag the selected regions: raise / sink"
            }
        };
        // over the sky and over dark ground alike
        for (by, col) in [(1.0, Color32::from_black_alpha(200)), (0.0, Color32::from_white_alpha(225))] {
            painter.text(rect.left_bottom() + Vec2::new(10.0 + by, -8.0 + by), Align2::LEFT_BOTTOM, hint, FontId::proportional(11.0), col);
        }
        if let Some(at) = walk_at {
            self.play(Some(at));
        }
        if frame {
            self.fit();
        }
    }

    fn pan(&mut self, d: Vec2) {
        self.view.center[0] -= d.x as f64 / self.view.scale;
        self.view.center[1] += d.y as f64 / self.view.scale;
    }

    // ---- drawing --------------------------------------------------------------------------

    fn texture_ids(&mut self, ctx: &egui::Context) -> Vec<Option<egui::TextureId>> {
        let (Some(scene), Some(lib)) = (&self.scene, &self.lib) else { return vec![] };
        scene
            .mats
            .iter()
            .map(|m| {
                let h = self.textures.entry(m.name.clone()).or_insert_with(|| {
                    let (w, h, px) = lib.rgba(&m.name)?;
                    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px);
                    Some(ctx.load_texture(m.name.clone(), ci, scene::texture_options(&m.info)))
                });
                h.as_ref().map(|h| h.id())
            })
            .collect()
    }

    /// Regions' edge profiles in the plan: hachures pointing in over a slope (as maps draw them),
    /// a second line just inside for terraces; the selected edges thick, the one under the
    /// pointer (Select) lit.
    fn paint_edges(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        use overworld::doc::Profile;
        let v = self.view;
        let sel = match self.sel {
            Sel::Edge(l, _) => Some((l, self.selected_edges())),
            _ => None,
        };
        let hovered = match (self.tool, hover, &self.gesture) {
            (Tool::Select, Some(h), Gesture::None) if self.pickable.edges => match self.edge_at(v.to_world(h)) {
                Some(Sel::Edge(l, k)) => Some((l, k)),
                _ => None,
            },
            _ => None,
        };
        for (l, c) in self.shapes.loops.iter().enumerate() {
            let n = c.len();
            if n < 3 || l > self.doc.regions.len() {
                continue;
            }
            let ccw = signed_area(&c.iter().map(|x| x.0).collect::<Vec<_>>()) > 0.0;
            // runs of points along one document edge each
            let mut runs: Vec<(usize, Vec<P2>)> = vec![];
            for i in 0..n {
                let (a, b, k) = (c[i].0, c[(i + 1) % n].0, c[i].1);
                match runs.last_mut() {
                    Some((k0, pts)) if *k0 == k => pts.push(b),
                    _ => runs.push((k, vec![a, b])),
                }
            }
            for (k, pts) in runs {
                let screen: Vec<Pos2> = pts.iter().map(|&q| v.to_screen(q)).collect();
                let is_sel = sel.as_ref().is_some_and(|(sl, ks)| *sl == l && ks.contains(&k));
                if is_sel {
                    painter.add(Shape::line(screen.clone(), Stroke::new(8.0, Color32::from_black_alpha(140))));
                    painter.add(Shape::line(screen.clone(), Stroke::new(4.0, style::ACCENT)));
                } else if hovered == Some((l, k)) {
                    painter.add(Shape::line(screen.clone(), Stroke::new(4.0, style::ACCENT.gamma_multiply(0.55))));
                }
                let col = Color32::from_rgb(255, 226, 150);
                if l == 0 {
                    // ground beyond the outline: ticks pointing out over it, a line along its foot
                    if edit::beyond_of(&self.doc, k).is_some() {
                        let sky = Color32::from_rgb(170, 205, 255);
                        let mut along = 6.0f32;
                        for i in 0..pts.len() - 1 {
                            let (a, b) = (screen[i], screen[i + 1]);
                            let len = (b - a).length();
                            let d = [pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1]];
                            let dl = d[0].hypot(d[1]).max(1e-9);
                            let w = if ccw { [d[1] / dl, -d[0] / dl] } else { [-d[1] / dl, d[0] / dl] };
                            let out = Vec2::new(w[0] as f32, -w[1] as f32);
                            while along < len {
                                let p = a + (b - a) * (along / len);
                                painter.line_segment([p + out * 2.0, p + out * 11.0], Stroke::new(1.4, sky));
                                along += 9.0;
                            }
                            along -= len;
                        }
                    }
                    continue;
                }
                let prof = self.doc.regions[l - 1].edge_profile(k);
                if prof.is_none() {
                    continue;
                }
                // inward, in screen space (the plan's y points up)
                let inward = |a: P2, b: P2| -> Vec2 {
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let len = d[0].hypot(d[1]).max(1e-9);
                    let w = if ccw { [-d[1] / len, d[0] / len] } else { [d[1] / len, -d[0] / len] };
                    Vec2::new(w[0] as f32, -w[1] as f32)
                };
                match prof {
                    Some(Profile::Slope { .. }) => {
                        let mut along = 6.0f32;
                        for i in 0..pts.len() - 1 {
                            let (a, b) = (screen[i], screen[i + 1]);
                            let len = (b - a).length();
                            let nrm = inward(pts[i], pts[i + 1]);
                            while along < len {
                                let p = a + (b - a) * (along / len);
                                painter.line_segment([p, p + nrm * 9.0], Stroke::new(1.4, col));
                                along += 11.0;
                            }
                            along -= len;
                        }
                    }
                    Some(Profile::Overhang { .. }) => {
                        // a second line just outside, as the lip over the undercut
                        let outer: Vec<Pos2> = (0..pts.len())
                            .map(|i| {
                                let (a, b) = if i + 1 < pts.len() { (pts[i], pts[i + 1]) } else { (pts[i - 1], pts[i]) };
                                screen[i] - inward(a, b) * 4.0
                            })
                            .collect();
                        painter.extend(Shape::dashed_line(&outer, Stroke::new(1.4, col), 5.0, 3.0));
                    }
                    Some(Profile::Ragged { .. }) => {
                        // a zig-zag along it
                        let mut along = 0.0f32;
                        let mut zig: Vec<Pos2> = vec![];
                        for i in 0..pts.len() - 1 {
                            let (a, b) = (screen[i], screen[i + 1]);
                            let len = (b - a).length();
                            let nrm = inward(pts[i], pts[i + 1]);
                            while along < len {
                                let k = (zig.len() % 2) as f32 * 2.0 - 1.0;
                                zig.push(a + (b - a) * (along / len) + nrm * (3.0 * k + 3.0));
                                along += 6.0;
                            }
                            along -= len;
                        }
                        painter.add(Shape::line(zig, Stroke::new(1.2, col)));
                    }
                    Some(Profile::Stack { parts }) => {
                        // a line where it starts with a wall, ticks where it slopes
                        if parts.first().is_some_and(|p| p.kind == "wall") {
                            let inner: Vec<Pos2> = (0..pts.len())
                                .map(|i| {
                                    let (a, b) = if i + 1 < pts.len() { (pts[i], pts[i + 1]) } else { (pts[i - 1], pts[i]) };
                                    screen[i] + inward(a, b) * 3.0
                                })
                                .collect();
                            painter.add(Shape::line(inner, Stroke::new(1.6, col)));
                        }
                        if parts.iter().any(|p| p.kind == "slope") {
                            let mut along = 6.0f32;
                            for i in 0..pts.len() - 1 {
                                let (a, b) = (screen[i], screen[i + 1]);
                                let len = (b - a).length();
                                let nrm = inward(pts[i], pts[i + 1]);
                                while along < len {
                                    let p = a + (b - a) * (along / len);
                                    painter.line_segment([p + nrm * 6.0, p + nrm * 13.0], Stroke::new(1.4, col));
                                    along += 11.0;
                                }
                                along -= len;
                            }
                        }
                    }
                    Some(Profile::Terraces { .. }) => {
                        let inner: Vec<Pos2> = (0..pts.len())
                            .map(|i| {
                                let (a, b) = if i + 1 < pts.len() { (pts[i], pts[i + 1]) } else { (pts[i - 1], pts[i]) };
                                screen[i] + inward(a, b) * 5.0
                            })
                            .collect();
                        painter.add(Shape::line(inner, Stroke::new(1.4, col)));
                    }
                    _ => {}
                }
            }
        }
    }

    fn paint(&mut self, painter: &egui::Painter, ctx: &egui::Context, hover: Option<Pos2>) {
        let rect = self.view.rect;
        painter.rect_filled(rect, 0.0, style::VIEW_BG);
        let ids = self.texture_ids(ctx);
        let v = self.view;
        self.paint_others(painter, &ids);
        if let Some(s) = &self.scene {
            s.paint(painter, &v, self.shading, &|m| ids.get(m).copied().flatten());
        }
        if !self.drawn() {
            self.paint_marks(painter, hover);
            self.paint_drawing(painter, hover);
            self.paint_scale(painter);
            return;
        }
        let font = FontId::proportional(12.0);
        let label = |p: Pos2, text: &str, col: Color32| {
            painter.text(p + Vec2::new(1.0, 1.0), Align2::CENTER_CENTER, text, font.clone(), Color32::from_black_alpha(200));
            painter.text(p, Align2::CENTER_CENTER, text, font.clone(), col);
        };

        // the storey under this one, faded: its regions dashed, each with the storey's name
        if let Some((name, loops)) = &self.below {
            let col = Color32::from_white_alpha(70);
            for c in loops.iter().filter(|c| c.len() >= 3) {
                let pts: Vec<Pos2> = c.iter().chain(c.first()).map(|&q| v.to_screen(q)).collect();
                painter.extend(Shape::dashed_line(&pts, Stroke::new(1.2, col), 5.0, 5.0));
                let top = pts.iter().fold(pts[0], |a, p| if p.y < a.y { *p } else { a });
                painter.text(top + Vec2::new(0.0, -2.0), Align2::CENTER_BOTTOM, name, FontId::proportional(10.5), col);
            }
        }
        // the storey over this one's holes: the ceiling opens there
        if let Some((name, holes)) = &self.above_holes {
            let col = HOLE_COLOUR.gamma_multiply(0.6);
            for c in holes.iter().filter(|c| c.len() >= 3) {
                let pts: Vec<Pos2> = c.iter().chain(c.first()).map(|&q| v.to_screen(q)).collect();
                painter.extend(Shape::dashed_line(&pts, Stroke::new(1.2, col), 2.0, 4.0));
                let top = pts.iter().fold(pts[0], |a, p| if p.y < a.y { *p } else { a });
                painter.text(top + Vec2::new(0.0, -2.0), Align2::CENTER_BOTTOM, format!("{name}'s hole"), FontId::proportional(10.5), col);
            }
        }
        // stairwells (`Level::stairwells`): this storey's, as its holes are drawn, and the storey
        // over's, dotted, where stairs from here go up through the ceiling
        let stack = self.doc.stack();
        if let Some(lvl) = &self.level {
            let up = stack.iter().position(|s| s.at.is_none()).and_then(|k| stack.get(k + 1)).map(|s| s.at);
            for (at, w) in lvl.stairwells.iter().filter(|w| w.1.len() >= 3) {
                let pts: Vec<Pos2> = w.iter().chain(w.first()).map(|&q| v.to_screen(q)).collect();
                let top = pts.iter().fold(pts[0], |a, p| if p.y < a.y { *p } else { a });
                if at.is_none() {
                    painter.extend(Shape::dashed_line(&pts, Stroke::new(1.4, HOLE_COLOUR), 6.0, 4.0));
                    painter.text(top + Vec2::new(0.0, -2.0), Align2::CENTER_BOTTOM, "stairwell", FontId::proportional(10.5), HOLE_COLOUR);
                } else if up == Some(*at) {
                    let col = HOLE_COLOUR.gamma_multiply(0.6);
                    painter.extend(Shape::dashed_line(&pts, Stroke::new(1.2, col), 2.0, 4.0));
                    painter.text(top + Vec2::new(0.0, -2.0), Align2::CENTER_BOTTOM, format!("{}'s stairwell", self.doc.storey_name(*at)), FontId::proportional(10.5), col);
                }
            }
        }
        // the storey over this one: its slab is this one's ceiling
        let over = stack.iter().position(|s| s.at.is_none()).and_then(|k| stack.get(k + 1)).map(|n| (self.doc.storey_name(n.at), n.z - n.slab - self.doc.outline.z));

        // loops
        let sel_loops = self.selected_loops();
        let sel_loop = |l: usize| sel_loops.contains(&l);
        for (l, c) in self.shapes.loops.iter().enumerate() {
            if c.len() < 2 {
                continue;
            }
            let water = l > 0 && self.doc.regions[l - 1].kind == "water";
            let pit = l > 0 && self.doc.regions[l - 1].kind == "pit";
            let hole = l > 0 && self.doc.regions[l - 1].kind == "open";
            let col = if l == 0 {
                Color32::from_rgb(235, 235, 235)
            } else if hole {
                HOLE_COLOUR
            } else if water {
                Color32::from_rgb(110, 180, 255)
            } else if pit {
                Color32::from_rgb(190, 130, 255)
            } else {
                Color32::from_rgb(255, 196, 80)
            };
            let width = if sel_loop(l) { 3.5 } else { 1.6 };
            let pts: Vec<Pos2> = c.iter().map(|x| v.to_screen(x.0)).collect();
            if sel_loop(l) {
                painter.add(Shape::closed_line(pts.clone(), Stroke::new(7.0, Color32::from_black_alpha(110))));
            }
            painter.add(Shape::closed_line(pts.clone(), Stroke::new(width, col)));
            // covered (`ceilings.rs`): a dashed ring just inside (a region's ceiling is said under its name);
            // an enclosed level's ceiling at its top
            let ceiling = if l == 0 { self.doc.outline.ceiling.as_ref() } else { self.doc.regions[l - 1].ceiling.as_ref() };
            if let (0, Some((name, gap))) = (l, &over) {
                let mid = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
                let inner: Vec<Pos2> = pts.iter().map(|p| *p + (mid - p.to_vec2()).normalized() * 5.0).collect();
                painter.extend(Shape::dashed_line(&[inner.clone(), vec![inner[0]]].concat(), Stroke::new(1.2, CEILING_COLOUR), 6.0, 4.0));
                let top = pts.iter().fold(pts[0], |a, p| if p.y < a.y { *p } else { a });
                label(top + Vec2::new(0.0, 16.0), &format!("under {name} · ceiling {gap:.0}"), CEILING_COLOUR);
            } else if let Some(overworld::doc::Ceiling::Closed(cv)) = ceiling {
                let mid = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
                let inner: Vec<Pos2> = pts.iter().map(|p| *p + (mid - p.to_vec2()).normalized() * 5.0).collect();
                painter.extend(Shape::dashed_line(&[inner.clone(), vec![inner[0]]].concat(), Stroke::new(1.2, CEILING_COLOUR), 6.0, 4.0));
                if l == 0 {
                    let top = pts.iter().fold(pts[0], |a, p| if p.y < a.y { *p } else { a });
                    label(top + Vec2::new(0.0, 16.0), &format!("enclosed · ceiling {:.0}", cv.height), CEILING_COLOUR);
                }
            }
        }
        self.paint_edges(painter, hover);
        // props: footprints, which way they face, and the selected one's handles
        for i in 0..self.doc.props.len() {
            let sel = self.sel == Sel::Prop(i);
            let pts: Vec<Pos2> = self.prop_footprint(i).iter().map(|&q| v.to_screen(q)).collect();
            if sel {
                painter.add(Shape::closed_line(pts.clone(), Stroke::new(6.0, Color32::from_black_alpha(110))));
            }
            painter.add(Shape::closed_line(pts, Stroke::new(if sel { 2.5 } else { 1.3 }, PROP_COLOUR)));
            let prop = &self.doc.props[i];
            let o = v.to_screen(prop.at);
            let f = overworld::props::facing(prop.yaw);
            painter.arrow(o, Vec2::new(f[0] as f32, -f[1] as f32) * 16.0, Stroke::new(1.5, PROP_COLOUR));
            if sel {
                if let Some((turn, corner, _)) = self.prop_handles(i) {
                    let (t, c) = (v.to_screen(turn), v.to_screen(corner));
                    painter.line_segment([o, t], Stroke::new(1.5, PROP_COLOUR));
                    painter.circle(t, 6.0, PROP_COLOUR, Stroke::new(1.0, Color32::BLACK));
                    painter.rect(egui::Rect::from_center_size(c, Vec2::splat(10.0)), 0.0, PROP_COLOUR, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Middle);
                }
            }
        }
        // lines: dirt paths as their band, others as their line
        for (k, c) in self.shapes.lines.iter().enumerate() {
            let l = &self.doc.lines[k];
            let pts: Vec<Pos2> = c.iter().map(|x| v.to_screen(x.0)).collect();
            let sel = self.sel == Sel::Line(k) || matches!(self.sel, Sel::Node(NodeRef::Line(j, _)) if j == k);
            let col = line_colour(&l.kind);
            if l.kind == "dirt" {
                let w = l.width.or(self.theme.dirt.as_ref().map(|d| d.width)).unwrap_or(160.0);
                let px = (w * v.scale) as f32;
                painter.add(Shape::line(pts.clone(), Stroke::new(px.max(2.0), col.gamma_multiply(if sel { 0.45 } else { 0.25 }))));
            }
            // a tunnel is under the ground: its width as a dark band, edged, where it was built (from
            // mouth to mouth, going straight in at each), else along its line
            if l.kind == "tunnel" {
                let w = l.width.or(self.theme.tunnel.as_ref().map(|t| t.width)).unwrap_or(200.0);
                let px = (w * v.scale) as f32;
                let built = self.level.as_ref().and_then(|lv| lv.tunnels.iter().find(|t| t.0 == k)).map(|t| t.1.iter().map(|q| v.to_screen([q[0], q[1]])).collect::<Vec<Pos2>>());
                let band = built.unwrap_or_else(|| pts.clone());
                painter.add(Shape::line(band.clone(), Stroke::new(px.max(2.0) + 2.0, col.gamma_multiply(if sel { 0.5 } else { 0.3 }))));
                painter.add(Shape::line(band, Stroke::new(px.max(2.0) - 1.0, Color32::from_rgba_unmultiplied(20, 16, 30, if sel { 150 } else { 110 }))));
            }
            // a rock: its footprint solid, its contours dashed inside (or outside, overhanging)
            if l.kind == "rock" {
                if sel {
                    painter.add(Shape::line(pts.clone(), Stroke::new(6.0, Color32::from_black_alpha(110))));
                }
                let foot: Vec<P2> = c.iter().map(|x| x.0).collect();
                let n = l.contours.len();
                for (j, ring) in edit::rock_contours(l, &foot).iter().enumerate() {
                    let rp: Vec<Pos2> = ring.iter().map(|&q| v.to_screen(q)).collect();
                    let top = j + 1 == n;
                    let a = if sel { 1.0 } else { 0.55 };
                    painter.extend(Shape::dashed_line(&rp, Stroke::new(if top { 1.8 } else { 1.0 }, col.gamma_multiply(a)), if top { 7.0 } else { 3.0 }, 3.0));
                }
                painter.add(Shape::line(pts, Stroke::new(if sel { 3.0 } else { 1.8 }, col)));
                continue;
            }
            // an arch: its width as a band, its crown marked
            if l.kind == "arch" {
                let w = l.width.or(self.theme.rocks.as_ref().map(|r| r.arch.width)).unwrap_or(200.0);
                painter.add(Shape::line(pts.clone(), Stroke::new(((w * v.scale) as f32).max(2.0), col.gamma_multiply(if sel { 0.4 } else { 0.22 }))));
                if let Some(m) = edit::along(c, 0.5) {
                    let s = v.to_screen(m.0);
                    let d = Vec2::new(m.1[0] as f32, -m.1[1] as f32);
                    let n = Vec2::new(-d.y, d.x) * (((w * 0.5 * v.scale) as f32).max(4.0) + 3.0);
                    painter.line_segment([s - n, s + n], Stroke::new(if sel { 2.5 } else { 1.5 }, col));
                }
            }
            if sel {
                painter.add(Shape::line(pts.clone(), Stroke::new(5.0, Color32::from_black_alpha(110))));
            }
            painter.extend(Shape::dashed_line(&pts, Stroke::new(if sel { 3.0 } else { 1.6 }, col), 10.0, 4.0));
        }
        // paths: dashed centre lines
        for (k, c) in self.shapes.paths.iter().enumerate() {
            let pts: Vec<Pos2> = c.iter().map(|x| v.to_screen(x.0)).collect();
            let w = if self.sel == Sel::Path(k) { 3.0 } else { 1.6 };
            painter.extend(Shape::dashed_line(&pts, Stroke::new(w, Color32::from_rgb(235, 130, 255)), 8.0, 5.0));
        }
        // labels
        if v.scale > 0.02 {
            for l in 1..self.shapes.loops.len() {
                let c = &self.shapes.loops[l];
                if c.is_empty() || self.shapes.areas[l] * v.scale * v.scale < 2500.0 {
                    continue;
                }
                let n = c.len() as f64;
                let m = [c.iter().map(|x| x.0[0]).sum::<f64>() / n, c.iter().map(|x| x.0[1]).sum::<f64>() / n];
                let r = &self.doc.regions[l - 1];
                label(v.to_screen(m), &format!("{}  {:.0}", edit::loop_name(&self.doc, l), r.z), Color32::WHITE);
                let over = match &r.ceiling {
                    Some(overworld::doc::Ceiling::Closed(cv)) => Some(format!("ceiling {:.0}", r.z + cv.height)),
                    Some(overworld::doc::Ceiling::Sky) => Some("open to the sky".to_string()),
                    None => None,
                };
                if let Some(t) = over {
                    label(v.to_screen(m) + Vec2::new(0.0, 14.0), &t, CEILING_COLOUR);
                }
            }
            for (k, c) in self.shapes.paths.iter().enumerate() {
                if let Some(m) = c.get(c.len() / 2) {
                    label(v.to_screen(m.0) + Vec2::new(0.0, -12.0), &edit::path_name(&self.doc, k), Color32::from_rgb(245, 200, 255));
                }
            }
            // rocks and arches: their name and how tall they are
            for (k, c) in self.shapes.lines.iter().enumerate() {
                let l = &self.doc.lines[k];
                let h = match l.kind.as_str() {
                    "rock" => l.contours.last().map(|t| t.z),
                    "arch" => l.height.or(self.theme.rocks.as_ref().map(|r| r.arch.height)),
                    _ => continue,
                };
                let at = if l.kind == "rock" && c.len() > 3 {
                    let foot: Vec<P2> = c[..c.len() - 1].iter().map(|x| x.0).collect();
                    Some(overworld::rocks::centroid(&foot))
                } else {
                    edit::along(c, 0.5).map(|m| m.0)
                };
                if let (Some(at), Some(h)) = (at, h) {
                    label(v.to_screen(at) + Vec2::new(0.0, -12.0), &format!("{}  {h:.0}", edit::line_name(&self.doc, k)), Color32::from_rgb(240, 220, 190));
                }
            }
            if v.scale > 0.06 {
                for prop in &self.doc.props {
                    let name = self.kit.as_ref().and_then(|k| k.get(&prop.piece)).map_or(prop.piece.as_str(), |p| p.label.as_str());
                    label(v.to_screen(prop.at) + Vec2::new(0.0, 14.0), name, Color32::from_rgb(200, 255, 230));
                }
            }
        }
        // nodes
        let sel_group: Vec<NodeRef> = match self.sel {
            Sel::Node(r) => edit::group(&self.doc, r),
            _ => vec![],
        };
        if self.show_nodes && self.planned() {
            let hovered = hover.filter(|_| self.tool == Tool::Select).and_then(|h| edit::node_near(&self.doc, v.to_world(h), PICK / v.scale));
            for l in 0..edit::loop_count(&self.doc) {
                for (i, n) in edit::loop_nodes(&self.doc, l).iter().enumerate() {
                    if n.len() < 2 {
                        continue;
                    }
                    let p = v.to_screen([n[0], n[1]]);
                    if !rect.expand(10.0).contains(p) {
                        continue;
                    }
                    let r = NodeRef::Loop(l, i);
                    let shared = edit::group(&self.doc, r).len() > 1;
                    let sharp = overworld::doc::node_sharp(n);
                    let fill = if sel_group.contains(&r) {
                        Color32::from_rgb(255, 120, 40)
                    } else if l == 0 {
                        Color32::from_rgb(240, 240, 240)
                    } else {
                        Color32::from_rgb(255, 200, 90)
                    };
                    let rad = if shared { 5.0 } else { 3.8 } + if hovered == Some(r) { 2.0 } else { 0.0 };
                    let stroke = Stroke::new(if shared { 2.0 } else { 1.0 }, if shared { Color32::from_rgb(40, 220, 160) } else { Color32::BLACK });
                    if sharp {
                        painter.rect(egui::Rect::from_center_size(p, Vec2::splat(rad * 2.0)), 0.0, fill, stroke, egui::StrokeKind::Middle);
                    } else {
                        painter.circle(p, rad, fill, stroke);
                    }
                }
            }
            for (k, line) in self.doc.lines.iter().enumerate() {
                for i in 0..line.nodes.len() {
                    let r = NodeRef::Line(k, i);
                    let p = v.to_screen(edit::node_pos(&self.doc, r));
                    let rad = 4.5 + if hovered == Some(r) { 2.0 } else { 0.0 };
                    let fill = if sel_group.contains(&r) { Color32::from_rgb(255, 120, 40) } else { line_colour(&line.kind) };
                    painter.rect(egui::Rect::from_center_size(p, Vec2::splat(rad * 2.0)), 2.0, fill, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Middle);
                }
            }
            for (k, path) in self.doc.paths.iter().enumerate() {
                for (i, n) in path.nodes.iter().enumerate() {
                    let r = NodeRef::Path(k, i);
                    let p = v.to_screen(edit::node_pos(&self.doc, r));
                    let rad = 5.5 + if hovered == Some(r) { 2.0 } else { 0.0 };
                    let fill = if sel_group.contains(&r) { Color32::from_rgb(255, 120, 40) } else { Color32::from_rgb(235, 130, 255) };
                    let pts = vec![p + Vec2::new(0.0, -rad), p + Vec2::new(rad, 0.0), p + Vec2::new(0.0, rad), p + Vec2::new(-rad, 0.0)];
                    painter.add(Shape::convex_polygon(pts, fill, Stroke::new(1.0, Color32::BLACK)));
                    if let Some(z) = n.get(2).copied().flatten() {
                        painter.text(p + Vec2::new(8.0, -8.0), Align2::LEFT_BOTTOM, format!("z {z:.0}"), FontId::proportional(11.0), Color32::from_rgb(245, 200, 255));
                    }
                }
            }
        }
        if self.world.is_some() {
            self.paint_marks(painter, hover);
        } else {
            self.paint_actors(painter, hover);
        }
        // the ghost of a wall piece about to be put down: where it fits, or why it can't
        if let (Tool::Prop, true, Some(h), Gesture::None) = (self.tool, self.chosen_on_wall(), hover, &self.gesture) {
            let probe = Prop { level: None, piece: self.piece.clone(), at: v.to_world(h), z: None, yaw: 0.0, scale: [1.0; 3] };
            let piece = self.kit.as_ref().and_then(|k| k.get(&self.piece)).cloned();
            match (self.ghost(&probe), piece) {
                (Some(Ok(pv)), Some(piece)) => {
                    let pts: Vec<Pos2> = overworld::props::footprint(&piece, &pv.prop).iter().map(|&q| v.to_screen(q)).collect();
                    painter.add(Shape::closed_line(pts, Stroke::new(2.5, PROP_COLOUR)));
                    let f = overworld::props::facing(pv.prop.yaw);
                    painter.arrow(v.to_screen(pv.prop.at), Vec2::new(f[0] as f32, -f[1] as f32) * 18.0, Stroke::new(2.0, PROP_COLOUR));
                }
                (Some(Err(e)), _) => {
                    let e = e.split_once(": ").map_or(e.as_str(), |x| x.1).to_string();
                    painter.text(h + Vec2::new(14.0, 0.0), Align2::LEFT_BOTTOM, e, FontId::proportional(12.0), Color32::from_rgb(255, 110, 90));
                }
                _ => {}
            }
        }
        self.paint_drawing(painter, hover);
        // the brush
        if let (Tool::Brush, Some(h)) = (self.tool, hover) {
            let col = brush_colour(self.brush.mode);
            painter.circle_stroke(h, (self.brush.radius * v.scale) as f32, Stroke::new(2.0, col));
            painter.circle_stroke(h, (self.brush.radius * self.brush.falloff * v.scale) as f32, Stroke::new(1.0, col));
        }
        // where the profile's pointer is
        if let Some(p) = self.profile_hover {
            let s = v.to_screen(p);
            painter.circle_stroke(s, 9.0, Stroke::new(2.5, Color32::WHITE));
            painter.circle_filled(s, 3.0, Color32::WHITE);
        }
        // where the build failed
        if let Some(e) = &self.build_error {
            if let Some(p) = error_point(e) {
                let s = v.to_screen(p);
                painter.circle_stroke(s, 14.0, Stroke::new(3.0, Color32::from_rgb(255, 60, 60)));
                painter.circle_stroke(s, 22.0, Stroke::new(1.5, Color32::from_rgb(255, 60, 60)));
            }
        }
        self.paint_tags(painter, hover);
        self.paint_scale(painter);
    }

    /// What's being drawn, a click at a time.
    fn paint_drawing(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        let v = self.view;
        // drawing in progress
        if matches!(self.gesture, Gesture::NewRoom(_)) {
            self.paint_new_room(painter);
        } else if !self.drawing.is_empty() {
            let col = match self.tool {
                Tool::Region => Color32::from_rgb(255, 230, 120),
                Tool::Room => style::ACCENT,
                Tool::Line(kind) => line_colour(kind),
                Tool::Walk => world_ui::WALK_COLOUR,
                _ => Color32::from_rgb(235, 130, 255),
            };
            let mut pts: Vec<Pos2> = self.drawing.iter().map(|&p| v.to_screen(p)).collect();
            if let Some(h) = hover {
                pts.push(h);
            }
            painter.add(Shape::line(pts.clone(), Stroke::new(2.0, col)));
            for p in &pts[..self.drawing.len()] {
                painter.circle_filled(*p, 4.0, col);
            }
            if matches!(self.tool, Tool::Region | Tool::Room | Tool::Line("hedge" | "rock")) && self.drawing.len() >= 3 {
                let first = v.to_screen(self.drawing[0]);
                let close = hover.is_some_and(|h| h.distance(first) as f64 <= PICK);
                painter.circle_stroke(first, if close { 10.0 } else { 7.0 }, Stroke::new(2.0, col));
            }
        }
    }

    fn paint_scale(&self, painter: &egui::Painter) {
        let (v, rect) = (self.view, self.view.rect);
        let target = 140.0 / v.scale;
        let len = [10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0].into_iter().rfind(|&l| l <= target).unwrap_or(10.0);
        let a = rect.left_bottom() + Vec2::new(16.0, -18.0);
        let b = a + Vec2::new((len * v.scale) as f32, 0.0);
        painter.line_segment([a, b], Stroke::new(3.0, Color32::WHITE));
        painter.line_segment([a + Vec2::new(0.0, -5.0), a + Vec2::new(0.0, 5.0)], Stroke::new(2.0, Color32::WHITE));
        painter.line_segment([b + Vec2::new(0.0, -5.0), b + Vec2::new(0.0, 5.0)], Stroke::new(2.0, Color32::WHITE));
        painter.text(a + Vec2::new(0.0, -8.0), Align2::LEFT_BOTTOM, format!("{len:.0} units"), FontId::proportional(12.0), Color32::WHITE);
    }

    // ---- panels ---------------------------------------------------------------------------

    fn profile_ui(&mut self, ui: &mut egui::Ui, k: usize) {
        let selected = match self.sel {
            Sel::Node(NodeRef::Path(p, i)) if p == k => Some(i),
            _ => None,
        };
        let max_slope = self.theme.paths.as_ref().map_or(35.0, |p| p.max_slope);
        let out = self.profile.show(ui, &self.doc, &self.shapes, k, selected, max_slope);
        if let Some(i) = out.select {
            self.sel = Sel::Node(NodeRef::Path(k, i));
        }
        if let Some((i, z)) = out.set_z {
            let n = &mut self.doc.paths[k].nodes[i];
            n.resize(n.len().max(3), None);
            n[2] = z;
            while n.len() > 2 && n.last() == Some(&None) {
                n.pop();
            }
        }
        self.profile_hover = out.hover;
    }
}

const PROP_COLOUR: Color32 = Color32::from_rgb(90, 235, 170);
/// Ceilings in the plan: a covered region's inner ring and its label.
const CEILING_COLOUR: Color32 = Color32::from_rgb(150, 200, 235);
/// Holes down to the storey under (`"open"` regions), and in the plan the storey over's holes.
const HOLE_COLOUR: Color32 = Color32::from_rgb(120, 230, 230);

fn line_colour(kind: &str) -> Color32 {
    match kind {
        "dirt" => Color32::from_rgb(235, 200, 110),
        "fence" | "lattice" => Color32::from_rgb(190, 130, 80),
        "bridge" => Color32::from_rgb(160, 210, 240),
        "hedge" => Color32::from_rgb(127, 191, 77),
        "tunnel" => Color32::from_rgb(190, 170, 255),
        "rock" | "arch" => Color32::from_rgb(214, 186, 150),
        _ => Color32::from_rgb(200, 150, 100),
    }
}

/// A view's whole area, sensing clicks and drags under a fixed id. An automatic id would count the
/// panels laid out before it, and the path profile's panel comes and goes with the selection: a
/// selection changing mid-drag (a path's node grabbed, say) would give the view a new id, and
/// egui would lose the drag.
fn fixed_painter(ui: &mut egui::Ui, name: &str) -> (egui::Response, egui::Painter) {
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let resp = ui.interact(rect, egui::Id::new(("overworld view", name)), Sense::click_and_drag());
    (resp, ui.painter_at(rect))
}

fn brush_colour(m: Mode) -> Color32 {
    match m {
        Mode::Raise => Color32::from_rgb(255, 200, 80),
        Mode::Lower => Color32::from_rgb(120, 180, 255),
        Mode::Smooth => Color32::from_rgb(200, 255, 200),
        Mode::Flatten => Color32::from_rgb(255, 255, 255),
        Mode::Bumps => Color32::from_rgb(255, 140, 220),
        Mode::Erase => Color32::from_rgb(255, 90, 90),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.receive_build();
        if self.catalogue.poll() || self.catalogue.reading() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.reference.on {
            self.reference_keys(&ctx);
        } else {
            self.keys(&ctx);
        }
        self.refresh_shapes();
        self.refresh_captures(&ctx);
        self.refresh_world(&ctx);

        egui::Panel::top("top").frame(chrome::panel_frame(style::PANEL, egui::Margin::symmetric(10, 6))).show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").frame(chrome::panel_frame(style::BG, egui::Margin::symmetric(12, 4))).show(ui, |ui| self.status_bar(ui));
        if self.reference.on {
            // the game's dungeons in place of the level (which stays as it is)
            egui::Panel::left("reference").resizable(true).default_size(320.0).size_range(260.0..=460.0).frame(chrome::panel_frame(style::PANEL, egui::Margin::ZERO)).show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("reference").auto_shrink([false, false]).show(ui, |ui| self.reference_panel(ui));
            });
            egui::CentralPanel::no_frame().show(ui, |ui| self.reference_view(ui));
        } else {
            self.editor_panels(ui);
        }
        self.windows(&ctx);
        self.after_frame(&ctx);
    }
}

impl App {
    /// The editor's panels round the plan and the 3D view, and the views.
    fn editor_panels(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("rail").exact_size(54.0).resizable(false).frame(chrome::panel_frame(style::BG, egui::Margin::symmetric(0, 6))).show(ui, |ui| self.rail(ui));
        egui::Panel::left("palette").resizable(true).default_size(284.0).size_range(240.0..=420.0).frame(chrome::panel_frame(style::PANEL, egui::Margin::ZERO)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("palette").auto_shrink([false, false]).show(ui, |ui| self.palette(ui));
        });
        egui::Panel::right("side").resizable(true).default_size(316.0).size_range(260.0..=460.0).frame(chrome::panel_frame(style::PANEL, egui::Margin::ZERO)).show(ui, |ui| {
            // the inspector takes what it needs, up to 60%; the outliner the rest
            let h = ui.available_height();
            egui::ScrollArea::vertical().id_salt("inspector").max_height(h * 0.6).auto_shrink([false, true]).show(ui, |ui| self.inspector(ui));
            let r = ui.available_rect_before_wrap();
            ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, style::LINE));
            self.outliner(ui);
        });
        self.profile_hover = None;
        let profile_path = match self.sel {
            Sel::Path(k) | Sel::Node(NodeRef::Path(k, _)) => Some(k),
            _ => None,
        };
        if let Some(k) = profile_path {
            egui::Panel::bottom("profile").resizable(true).default_size(240.0).show(ui, |ui| self.profile_ui(ui, k));
        }
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let r = ui.max_rect();
            match self.layout {
                Layout::Plan => self.canvas(ui),
                Layout::ThreeD => self.view3d_ui(ui),
                Layout::Split => {
                    let (a, b) = r.split_left_right_at_fraction(0.5);
                    self.canvas(&mut ui.new_child(egui::UiBuilder::new().max_rect(a.shrink2(Vec2::new(1.0, 0.0)))));
                    self.view3d_ui(&mut ui.new_child(egui::UiBuilder::new().max_rect(b.shrink2(Vec2::new(1.0, 0.0)))));
                }
            }
            self.layout_overlay(ui, r);
            self.failed_overlay(ui, r);
        });
    }

    /// Every frame, in either mode: edits settle into undo steps, the selection is kept valid, the
    /// level is sent to be built, the window's title.
    fn after_frame(&mut self, ctx: &egui::Context) {
        // edits settle into one undo step once the mouse is up and no field is being typed in
        if !ctx.input(|i| i.pointer.any_down()) && !ctx.egui_wants_keyboard_input() {
            self.commit();
        }
        self.fix_sel();
        let n = edit::loop_count(&self.doc);
        let primary = match self.sel {
            Sel::Loop(l) => Some(l),
            _ => None,
        };
        match self.sel {
            Sel::Edge(l, k) => {
                let nodes = edit::loop_nodes(&self.doc, l).len();
                self.edge_multi.retain(|&j| j < nodes && j != k);
            }
            _ => self.edge_multi.clear(),
        }
        self.multi.retain(|&l| l < n && Some(l) != primary);
        if primary.is_none() {
            self.multi.clear();
        }
        self.send_build();

        let name = match &self.world {
            Some(w) => w.project.info.name.clone(),
            None => self.file.as_ref().and_then(|f| f.file_name()).map_or(self.doc.name.clone(), |f| f.to_string_lossy().into()),
        };
        let title = format!("{name}{} — Overworld editor", if self.dirty() { " *" } else { "" });
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.confirm_discard() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }
}

fn load_doc(p: &Path) -> Result<Doc, String> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

fn out_dir_for(doc: &Doc) -> PathBuf {
    let name: String = doc.name.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    Path::new(ROOT).join("out/overworld").join(if name.is_empty() { "untitled".into() } else { name })
}

/// The point a build error names ("... near (x, y) ...").
fn error_point(e: &str) -> Option<P2> {
    let i = e.find("near (")? + 6;
    let rest = &e[i..];
    let j = rest.find(')')?;
    let mut it = rest[..j].split(',').map(|s| s.trim().parse::<f64>());
    Some([it.next()?.ok()?, it.next()?.ok()?])
}
