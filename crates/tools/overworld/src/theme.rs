//! A theme says how every surface is textured, so the level document never does: the builder
//! classifies each piece of geometry (floor, water, a wall and how tall it is and what's below
//! it, the edge of the world) and the theme maps that to a material, a tiling and overlays.
//! Material names are roles ("ground", "cliff"); `textures` maps them to what an engine or the
//! Blender kit calls them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::own::{OWN, Set};
use crate::textures::Part;

/// The built-in themes, one per region, in the order the editor lists them; each draws from its region's texture library
/// (`kit::scenes`) and may borrow others' textures by name.
pub const BUILTIN: [&str; 36] = [
    "kokiri",
    "lost_woods",
    "sacred_meadow",
    "hyrule_field",
    "lon_lon",
    "hyrule_castle",
    "kakariko",
    "graveyard",
    "dm_trail",
    "dm_crater",
    "goron_city",
    "zora_river",
    "zora_domain",
    "zora_fountain",
    "lake_hylia",
    "gerudo_valley",
    "gerudo_fortress",
    "wasteland",
    "colossus",
    "deku_tree",
    "dodongos_cavern",
    "jabu_jabu",
    "forest_temple",
    "fire_temple",
    "water_temple",
    "shadow_temple",
    "spirit_temple",
    "well",
    "ice_cavern",
    "training_ground",
    "ganons_castle",
    "royal_tomb",
    "grotto",
    "temple_of_time",
    "lon_lon_buildings",
    "fairy_fountain",
];

/// How many of them are outdoors; the rest are dungeons, caves and houses.
pub const OUTDOORS: usize = 19;

const BUILTIN_JSON: [(&str, &str); 36] = [
    ("kokiri", include_str!("../themes/kokiri.json")),
    ("lost_woods", include_str!("../themes/lost_woods.json")),
    ("sacred_meadow", include_str!("../themes/sacred_meadow.json")),
    ("hyrule_field", include_str!("../themes/hyrule_field.json")),
    ("lon_lon", include_str!("../themes/lon_lon.json")),
    ("hyrule_castle", include_str!("../themes/hyrule_castle.json")),
    ("kakariko", include_str!("../themes/kakariko.json")),
    ("graveyard", include_str!("../themes/graveyard.json")),
    ("dm_trail", include_str!("../themes/dm_trail.json")),
    ("dm_crater", include_str!("../themes/dm_crater.json")),
    ("goron_city", include_str!("../themes/goron_city.json")),
    ("zora_river", include_str!("../themes/zora_river.json")),
    ("zora_domain", include_str!("../themes/zora_domain.json")),
    ("zora_fountain", include_str!("../themes/zora_fountain.json")),
    ("lake_hylia", include_str!("../themes/lake_hylia.json")),
    ("gerudo_valley", include_str!("../themes/gerudo_valley.json")),
    ("gerudo_fortress", include_str!("../themes/gerudo_fortress.json")),
    ("wasteland", include_str!("../themes/wasteland.json")),
    ("colossus", include_str!("../themes/colossus.json")),
    ("deku_tree", include_str!("../themes/deku_tree.json")),
    ("dodongos_cavern", include_str!("../themes/dodongos_cavern.json")),
    ("jabu_jabu", include_str!("../themes/jabu_jabu.json")),
    ("forest_temple", include_str!("../themes/forest_temple.json")),
    ("fire_temple", include_str!("../themes/fire_temple.json")),
    ("water_temple", include_str!("../themes/water_temple.json")),
    ("shadow_temple", include_str!("../themes/shadow_temple.json")),
    ("spirit_temple", include_str!("../themes/spirit_temple.json")),
    ("well", include_str!("../themes/well.json")),
    ("ice_cavern", include_str!("../themes/ice_cavern.json")),
    ("training_ground", include_str!("../themes/training_ground.json")),
    ("ganons_castle", include_str!("../themes/ganons_castle.json")),
    ("royal_tomb", include_str!("../themes/royal_tomb.json")),
    ("grotto", include_str!("../themes/grotto.json")),
    ("temple_of_time", include_str!("../themes/temple_of_time.json")),
    ("lon_lon_buildings", include_str!("../themes/lon_lon_buildings.json")),
    ("fairy_fountain", include_str!("../themes/fairy_fountain.json")),
];

/// Every built-in theme, parsed once.
fn builtins() -> &'static [Theme] {
    static THEMES: std::sync::OnceLock<Vec<Theme>> = std::sync::OnceLock::new();
    THEMES.get_or_init(|| BUILTIN_JSON.iter().map(|(n, j)| serde_json::from_str(j).unwrap_or_else(|e| panic!("built-in {n} theme: {e}"))).collect())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    #[serde(default)]
    pub textures: BTreeMap<String, String>,
    pub floor: Surface,
    /// Other floors a region can have by name (`Region::floor`): tiles, a carpet, planks.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub floors: BTreeMap<String, Surface>,
    /// The colour its closed rooms are painted, where they're lightest: a dungeon's scene has no
    /// lights, only the shade in its vertices, and that has a hue (the Water Temple's is blue).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<[f64; 3]>,
    pub water: Water,
    pub bank: Surface,
    pub wall_styles: BTreeMap<String, WallStyle>,
    /// First match wins; a rule with no conditions always matches.
    pub wall_rules: Vec<WallRule>,
    pub boundary_style: String,
    pub trees: Trees,
    /// Lighting baked into vertex colours, as the N64 lights geometry by its normals.
    #[serde(default)]
    pub light: Option<Light>,
    /// Breaking up texture repetition.
    #[serde(default)]
    pub variation: Option<Variation>,
    /// Embankment sides and bridge decks (needed by levels with paths).
    #[serde(default)]
    pub paths: Option<PathTheme>,
    /// Dirt paths painted into the ground (needed by levels with dirt lines).
    #[serde(default)]
    pub dirt: Option<Dirt>,
    /// Fence styles by line kind ("fence", "lattice").
    #[serde(default)]
    pub fences: std::collections::BTreeMap<String, FenceStyle>,
    /// Hanging bridges (needed by levels with bridge lines).
    #[serde(default)]
    pub hanging: Option<Hanging>,
    /// Walk-through hedges (needed by levels with hedge lines).
    #[serde(default)]
    pub hedge: Option<HedgeStyle>,
    /// Tunnels (needed by levels with tunnel lines).
    #[serde(default)]
    pub tunnel: Option<TunnelStyle>,
    /// Stairs (paths whose look is "steps"). A theme without its own borrows another's
    /// (`with_others`).
    #[serde(default)]
    pub steps: Option<Steps>,
    /// Freestanding rocks and arches (needed by levels with rock or arch lines).
    #[serde(default)]
    pub rocks: Option<Rocks>,
    /// Ceilings (`ceilings.rs`): a uniform rock that tiles seamlessly both ways, never a wall's
    /// texture (a wall's has grass along its top, caps, bands).
    #[serde(default)]
    pub ceiling: Option<CeilingLook>,
    /// How bright its scene draws each vertex-coloured texture (`overworld kit-shades`: the mean
    /// vertex colour's brightness over the triangles using it, 0-1, as a grey), by texture name.
    /// Those textures are shaded with it instead of `light` (`Mesh::shade_with`). No hue: a
    /// texture's comes from where the scene happens to use it, and a place's colour is its fog
    /// and water (Zora's Domain's teal). Lit scenes' textures have none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shades: BTreeMap<String, [f64; 3]>,
    /// Its scene's fog, as the game sets it for child Link at 10:00 (read from the game:
    /// `oot_sandbox --scene <scene>` prints it). The game plays a level in its scene's environment
    /// itself (`level.json`'s `scene`); this is for the editor's 3D view, to look the same.
    #[serde(default)]
    pub fog: Option<FogLook>,
    /// What it was made for (`asked_by`).
    #[serde(skip)]
    pub asked: String,
    /// What there is for a wall's edge or foot that isn't of a wall style: the world's own.
    #[serde(skip)]
    strips: BTreeMap<String, Along>,
}

/// A style's, a floor's or a material's name in the colours of theme `of`, or in its own: the theme's name
/// follows a `^`, before what says which part of it is meant.
pub fn in_colours(name: &str, of: Option<&str>) -> String {
    let cut = name.find(['~', '+']).unwrap_or(name.len());
    let (whole, part) = name.split_at(cut);
    let whole = whole.split('^').next().unwrap_or(whole);
    match of {
        Some(t) => format!("{whole}^{t}{part}"),
        None => format!("{whole}{part}"),
    }
}

/// Which theme's colours such a name asks for.
pub fn colours_in(name: &str) -> Option<&str> {
    let t = name.split_once('^')?.1;
    Some(&t[..t.find(['~', '+']).unwrap_or(t.len())])
}

/// Everything a document names in another theme's colours, wherever it does.
fn coloured(doc: &crate::Doc) -> std::collections::BTreeSet<String> {
    fn walk(v: &serde_json::Value, out: &mut std::collections::BTreeSet<String>) {
        match v {
            serde_json::Value::String(s) if s.contains('^') => { out.insert(in_colours(&s[..s.find(['~', '+']).unwrap_or(s.len())], colours_in(s))); }
            serde_json::Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            serde_json::Value::Object(o) => o.values().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Default::default();
    walk(&serde_json::to_value(doc).unwrap_or_default(), &mut out);
    out
}

/// The textures that a place may have more of (`Part::Grown`): ground, sand and rough rock with nothing in
/// them that has to be where it is. Chosen by eye: tiles, planks and what has a light from one side
/// come apart, and what's as big as the console holds, or has a finer layer over it, has no need.
const GROWN: [&str; 47] = [
    "btw_moss", "dc_stone_rough", "dcv_boulders", "dcv_cracked", "dcv_dirt", "dcv_dirt_light", "dcv_grey_rock", "dcv_stones", "dcv_stones_ceiling", "dmc_ground", "dmc_rock", "dmt_dirt", "dt_leaves", "dt_moss",
    "dt_rock", "dt_rock_floor", "dt_stone", "fit_ash", "fit_cave_floor", "fit_rock", "fot_grass", "fot_stone", "gc_ceiling", "gc_ground", "gcs_blue_rock", "gcs_cobbles", "gcs_stone", "gf_ground", "gro_brown_rock",
    "gro_sand", "gro_speckled", "gtg_crazy_paving", "gtg_moss", "gtg_plain", "gtg_rock", "gtg_sand", "ice_rock", "jj_bile", "jj_flesh", "jj_green_gut", "jj_gut", "jj_red", "jj_web", "spt_red_rock", "spt_round_stones", "spt_sand",
    "spt_sandstone",
];

/// A scene's fog: its colour, where it starts (`near`, 0-1000 of the depth range, as
/// `gSPFogPosition` takes it) and the far plane, which it reaches (`far`, units).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FogLook {
    pub scene: String,
    pub color: [u8; 3],
    pub near: i32,
    pub far: f64,
}

/// A ceiling's texture, world-projected: `tile` units a repeat across (x), `tile_v` along (y; by
/// default `tile`), and its collision surface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CeilingLook {
    pub material: String,
    pub tile: f64,
    #[serde(default)]
    pub tile_v: Option<f64>,
    pub surface: String,
}

/// Freestanding rocks and arches (`rocks.rs`): their sides are the wall style `style` (a line's own
/// overrides it), their tops `top` (world-projected on a rock, along and across an arch). Their
/// faces push in and out by `lumps`, in lumps about `lump_scale` across, unless a line sets its own.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rocks {
    pub style: String,
    pub top: Surface,
    pub lumps: f64,
    pub lump_scale: f64,
    pub arch: ArchStyle,
}

/// A standalone arch's defaults (`rocks::arch`): `width` across its top, `height` from the ground
/// to the top of its crown, `depth` thick there; its cross-section is a bridge rock's (`lip` down
/// from the top's edge, sides bulging out by `bulge` of the half-width, a rounded underside).
/// Towards its feet it grows `foot` times as thick and half that again as wide.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchStyle {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub lip: f64,
    pub bulge: f64,
    pub foot: f64,
}

/// Stairs as Kakariko's are: a ramp with steps drawn on it. The ramp is `tread`, repeating
/// `across` times across the stair's width (Kakariko's twice, mirrored, so its middle is a seam
/// whatever its width) and once per step, every `step` along its surface, colliding as `surface`;
/// its sides are the wall style `side`, its texture stretched once over the whole stair (from its
/// low end to its high end, from its foot to its top), so the stairs' profile in it runs along the
/// slope. That only fits stairs of Kakariko's slope (1 in 2, within `PROFILE_FIT` degrees); others'
/// sides are the wall style `tiled`, a plain wall repeating along them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Steps {
    pub tread: String,
    pub across: f64,
    pub step: f64,
    pub side: String,
    #[serde(default)]
    pub tiled: Option<String>,
    /// The walls beside stairs cut into higher ground (above the stairs, up to the floor beside).
    #[serde(default)]
    pub cutting: Option<String>,
    pub surface: String,
}

/// How far (degrees) a stair's slope may be from 1 in 2 (26.6°) for the stairs' profile texture on
/// its sides; steeper or shallower stairs get `Steps::tiled`.
pub const PROFILE_FIT: f64 = 5.0;

/// A tunnel (`tunnels.rs`): `width` across its floor and `height` from its floor to its roof (a
/// line's own override them), walls rising to an arch. Its floor is `floor` (world-projected; a
/// `<floor>+dirt` blend is dirt all over), its walls and roof `wall`, `tile_u` along the tunnel
/// and `tile_v` round it per repeat, colliding as `wall_surface`. Inside, the light falls to `dark`
/// of what it is outside, `dark_depth` in from a mouth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelStyle {
    pub width: f64,
    pub height: f64,
    pub floor: Surface,
    pub wall: String,
    pub tile_u: f64,
    pub tile_v: f64,
    pub wall_surface: String,
    pub dark: f64,
    pub dark_depth: f64,
}

/// A walk-through hedge (Kokiri's tall grass): over a closed line of nodes, a top `height` above
/// the ground (`top`, world-projected, `top_tile` per repeat), with skirts (`side`, `side_tile`
/// per repeat along) down to the ground round it. Points every `spacing` inside and along its
/// edge, so it follows the ground. Only drawn: Link wades through it, on a floor of `surface`
/// footsteps a hair above the ground.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HedgeStyle {
    pub top: String,
    pub top_tile: f64,
    pub side: String,
    pub side_tile: f64,
    pub height: f64,
    pub spacing: f64,
    pub surface: String,
}

/// A hanging bridge between two anchors: a deck of planks `width` across (`deck` on top, `under`
/// beneath; the texture `across` times across, one plank every `plank` along), sagging on a
/// catenary by `sag` of its span; ropes (`rope`, a strip `rope_width` tall) `rail` above each edge
/// with uprights every `spacing`; a post (`post`, `post_size`: width, height) at each corner. The
/// deck collides as `surface`, with invisible walls (`side_surface`) `side` tall along both edges.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hanging {
    pub deck: String,
    pub under: String,
    pub width: f64,
    pub across: f64,
    pub plank: f64,
    pub sag: f64,
    pub rope: String,
    pub rope_width: f64,
    pub rail: f64,
    pub spacing: f64,
    pub post: String,
    pub post_size: [f64; 2],
    pub surface: String,
    pub side_surface: String,
    pub side: f64,
}

/// A fence: panels `height` tall standing on the ground along a line, the texture repeating every
/// `tile` (a post in each repeat), drawn double-sided, colliding as `surface` from both sides.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FenceStyle {
    pub material: String,
    pub height: f64,
    pub tile: f64,
    pub surface: String,
}

/// A dirt path: the floor under it blends from its own material to `<floor>+dirt`, whose second
/// texture is the floor's with the dirt drawn over it (`textures::composite_name`): the decal's
/// `texture` (a strip, its `columns` middle mirrored across so it tiles), multiplied by `tint`, at
/// `opacity`, `repeats` times per floor tile. The weight is 1 within `width` / 2 - `soft` / 2 of
/// the centre line and falls to 0 at `width` / 2 + `soft` / 2; the edge wanders by up to
/// `wobble`. Floor that's mostly dirt collides as `surface` (dirt footsteps).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dirt {
    pub texture: String,
    pub tint: [f64; 3],
    pub opacity: f64,
    pub repeats: u32,
    pub columns: [u32; 2],
    pub width: f64,
    pub soft: f64,
    pub wobble: f64,
    pub surface: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathTheme {
    /// The wall style of an embankment's sides (a path's `edge` overrides it).
    pub side: String,
    /// The steepest walkable slope, in degrees: steeper paths are reported.
    pub max_slope: f64,
    pub bridge: Bridge,
}

/// A floating deck: `top` (world-projected), then either a `slab` (an underside `under`,
/// world-projected, and edge strips `side` over its `thickness`) or `rock`: a natural arch
/// whose sides bulge out from under the deck's edges and curve round to a rounded underside,
/// deep where it meets the ground and thinner mid-span.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bridge {
    /// "slab" or "rock" (a path's `shape` overrides it).
    #[serde(default = "slab")]
    pub shape: String,
    pub thickness: f64,
    pub top: Surface,
    pub side: Band,
    pub under: Surface,
    #[serde(default)]
    pub rock: Option<Rock>,
}

fn slab() -> String {
    "slab".into()
}

/// A rock arch's cross-section, below the deck: a `lip` down from the deck's edge, the sides
/// bulging out by `bulge` (a fraction of the half-width), then a rounded curve to the bottom,
/// `depth_end` below the deck where it meets the ground and `depth_mid` mid-span. `lumps`
/// pushes the surface in and out (smooth noise about `lump_scale` across). Textured by the wall
/// style `style` (top-anchored caps: the grass lip under the deck's edge, rock below).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rock {
    pub depth_mid: f64,
    pub depth_end: f64,
    pub bulge: f64,
    pub lip: f64,
    pub lumps: f64,
    pub lump_scale: f64,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Band {
    pub material: String,
    pub tile_u: f64,
    #[serde(default = "wall")]
    pub surface: String,
}

/// Breaking up repetition without seams. Along walls the texture's u advances at a speed that
/// drifts by up to `u_speed` (0.2 = 0.8x to 1.2x) over about `u_scale` units, so its streaks
/// stop landing at regular intervals. The baked shade is multiplied by 1 +- `shade` over about
/// `shade_scale` units. Both are smooth noise, so nothing jumps.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variation {
    pub u_speed: f64,
    pub u_scale: f64,
    pub shade: f64,
    pub shade_scale: f64,
    #[serde(default)]
    pub seed: u32,
}

/// An ambient colour plus directional lights (0-255 colours; `dir` points towards the light,
/// in level axes: x east, y north, z up). Shade = ambient + sum of max(0, n . dir) * colour.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Light {
    pub ambient: [f64; 3],
    pub lights: Vec<DirLight>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirLight {
    pub dir: [f64; 3],
    pub color: [f64; 3],
}

/// A wall texture with a fixed top and bottom (grass edges) and a middle that repeats: v from 0
/// to `bottom` is the bottom cap, from `1 - top` to 1 the top cap, and the rows between repeat
/// as many times as the wall needs. `tile_v` is the texture's full height in units (so caps
/// keep their size on every wall). Walls no taller than `tile_v` show the texture once,
/// stretched. A mirrored middle repeats a whole odd number of times; what's left is folded (a
/// part-repeat up and back down at its foot), so it keeps its size on every wall, or, where
/// triangles count more (three-band walls), the repeats stretch a little to fill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Caps {
    pub tile_v: f64,
    pub bottom: f64,
    pub top: f64,
    /// The texture's height in texels: the middle runs from texel centre to texel centre, so
    /// filtering at a repeat never blends in the rows either side of it.
    #[serde(default)]
    pub rows: u32,
    /// Every other repeat runs upside down, so repeats meet texel for texel (no seam at all).
    /// The repeat count is then odd, so the last one meets the top cap the right way up.
    #[serde(default)]
    pub mirror: bool,
    /// "top": the top cap sits at the wall's top and the middle repeats down from it, cut off
    /// wherever the wall's foot is (no bottom cap). For walls whose height runs to nothing, such as
    /// an embankment's sides: the texture keeps its size and its grass lip follows the top edge.
    #[serde(default)]
    pub anchor: String,
    /// Laid in courses: this many rows of its middle are a whole number of them, and repeat as they
    /// are when the wall is taken apart (`WallStyle::body`). 0: rock, which is grown.
    #[serde(default)]
    pub laid: u32,
    /// How much of its top is cut out, the skyline (a share of the texture).
    #[serde(default)]
    pub open: f64,
}

/// A strip that runs along a wall's edge or foot, over whatever the wall is.
#[derive(Debug, Clone, PartialEq)]
pub struct Along {
    pub material: String,
    pub tile: f64,
    pub height: f64,
    /// How much of its height, from the top, has the sky showing through: the wall stops short of it.
    pub open: f64,
}

impl Caps {
    /// The middle's height in units.
    pub fn unit(&self) -> f64 {
        (1.0 - self.bottom - self.top) * self.tile_v
    }

    /// The middle's v range.
    pub fn middle(&self) -> (f64, f64) {
        let h = if self.rows > 0 { 0.5 / self.rows as f64 } else { 0.0 };
        (self.bottom + h, 1.0 - self.top - h)
    }

    /// How many times the middle repeats on a wall `h` tall (0: show the texture once,
    /// stretched). Mirrored, an odd count: with `fold`, the most that fit whole (the fold takes
    /// the rest); without, the one that stretches or squeezes them least. Not mirrored, the
    /// nearest count, stretched to fit.
    pub fn repeats(&self, h: f64, fold: bool) -> usize {
        if h <= self.tile_v {
            return 0;
        }
        let x = (h - (self.bottom + self.top) * self.tile_v) / self.unit();
        if !self.mirror {
            return (x.round() as usize).max(1);
        }
        let below = ((((x - 1.0) / 2.0).floor().max(0.0)) as usize) * 2 + 1;
        if fold || (x / below as f64).ln() <= ((below + 2) as f64 / x).ln() {
            below
        } else {
            below + 2
        }
    }
}

/// A horizontal-ish surface, textured by world projection (`tile` units per repeat), so it's
/// seamless across faces, regions and slopes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Surface {
    pub material: String,
    pub tile: f64,
    pub surface: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Water {
    pub material: String,
    pub tile: f64,
    pub surface: String,
    pub bed: Surface,
}

/// A wall: u runs along it (`tile_u` units per repeat, continuous round corners, snapped to
/// whole repeats round closed loops), v is stretched over its height as one band, or repeated
/// once per `band` units up from z 0 (a short wall shows part of a repeat, at the same size).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallStyle {
    pub material: String,
    pub tile_u: f64,
    #[serde(default)]
    pub band: Option<f64>,
    #[serde(default)]
    pub caps: Option<Caps>,
    #[serde(default = "wall")]
    pub surface: String,
    /// Along the foot (not under water): Kokiri's grass tufts.
    #[serde(default)]
    pub skirt: Option<Overlay>,
    /// Hanging from the top, on walls over `fringe_min` tall: roots.
    #[serde(default)]
    pub fringe: Option<Overlay>,
    #[serde(default = "fringe_min")]
    pub fringe_min: f64,
    /// In a closed room: another style along its foot, and one along its top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foot: Option<Strip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim: Option<Strip>,
}

/// No strip, where one is chosen (`Theme::edge`).
pub const NONE: &str = "none";

impl Caps {
    /// The texture's rows, how many are its top or its foot, and how many the strip cut from it takes:
    /// enough past them for their shadow.
    fn strip_rows(&self, share: f64) -> (u32, u32) {
        let cap = (share * self.rows as f64).round() as u32;
        (cap, (cap + self.rows.div_ceil(5)).min(self.rows * 7 / 10))
    }
}

impl WallStyle {
    /// Its texture's top as a strip of its own, for a style that has one.
    pub fn edge(&self) -> Option<Along> {
        self.strip(|c| c.top, "~edge").map(|s| Along { open: self.caps.as_ref().map_or(0.0, |c| c.open * c.tile_v), ..s })
    }

    /// Its texture's foot as a strip of its own.
    pub fn footing(&self) -> Option<Along> {
        self.strip(|c| c.bottom, "~foot")
    }

    fn strip(&self, share: impl Fn(&Caps) -> f64, part: &str) -> Option<Along> {
        let c = self.caps.as_ref().filter(|c| c.rows > 0 && share(c) > 0.0)?;
        Some(Along { material: format!("{}{part}", self.material), tile: self.tile_u, height: c.strip_rows(share(c)).1 as f64 / c.rows as f64 * c.tile_v, open: 0.0 })
    }

    /// The rock between, on its own: its material, and how high one repeat of it is.
    pub fn body(&self) -> Option<(String, f64)> {
        let c = self.caps.as_ref().filter(|c| c.rows > 0)?;
        let rows = if c.laid > 0 { c.laid } else { crate::grow::SIDE as u32 };
        Some((format!("{}~body", self.material), rows as f64 / c.rows as f64 * c.tile_v))
    }
}

/// A strip of a wall in a style of its own, `height` tall.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Strip {
    pub style: String,
    pub height: f64,
}

fn wall() -> String {
    "wall".into()
}

fn fringe_min() -> f64 {
    150.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Overlay {
    pub material: String,
    pub tile: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallRule {
    #[serde(default)]
    pub max_height: Option<f64>,
    #[serde(default)]
    pub over_water: Option<bool>,
    pub style: String,
}

/// The boundary forest: trunks standing on the rim, foliage over them and a little in front.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trees {
    pub trunks: f64,
    pub trunk_material: String,
    pub trunk_tile: f64,
    pub foliage: f64,
    pub foliage_material: String,
    pub foliage_tile: f64,
    pub overlap: f64,
    pub foliage_in: f64,
    pub surface: String,
}

impl Theme {
    pub fn load(path: &str) -> Result<Theme, String> {
        let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        serde_json::from_str(&s).map_err(|e| format!("{path}: {e}"))
    }

    pub fn kokiri() -> Theme {
        Theme::builtin("kokiri").expect("built-in kokiri theme")
    }

    pub fn kakariko() -> Theme {
        Theme::builtin("kakariko").expect("built-in kakariko theme")
    }

    /// A built-in theme by name (`BUILTIN`).
    pub fn builtin(name: &str) -> Option<Theme> {
        BUILTIN.iter().position(|n| *n == name).map(|i| builtins()[i].clone())
    }

    /// The theme a document builds with: its `settings.theme` (or `main`, a theme file's, if
    /// given), with every built-in theme's styles reachable as `<theme>:<style>` (`with_others`).
    pub fn for_doc(doc: &crate::Doc, main: Option<Theme>) -> Result<Theme, String> {
        Theme::for_world(doc, main, &Set::default())
    }

    /// The same, for a document of a world with textures of its own.
    pub fn for_world(doc: &crate::Doc, main: Option<Theme>, own: &Set) -> Result<Theme, String> {
        let main = match main {
            Some(t) => t,
            None => Theme::builtin(&doc.settings.theme)
                .ok_or_else(|| format!("no theme {:?} (themes: {})", doc.settings.theme, BUILTIN.join(", ")))?,
        };
        let mut t = main.with_others(builtins());
        if doc.settings.grown {
            t.grow();
        }
        t.add_own(own);
        for name in coloured(doc) {
            t.add_coloured(&name);
        }
        t.wear(&doc.settings.colours);
        t.asked = Theme::asked_by(doc, own);
        Ok(t)
    }

    /// What of a document its theme is made for: another of these, and it has to be made again.
    pub fn asked_by(doc: &crate::Doc, own: &Set) -> String {
        let names: Vec<String> = coloured(doc).into_iter().collect();
        format!("{}|{}|{}|{}|{}", doc.settings.theme, doc.settings.colours, doc.settings.grown, names.join("|"), own.mark())
    }

    /// The world's own textures, each a floor and a wall style called `own:<name>`; one with parts cut out is
    /// something for a wall's edge or its foot.
    fn add_own(&mut self, own: &Set) {
        for (name, t) in &own.all {
            let (Some(called), role) = (own.called(name), format!("{OWN}:{name}")) else { continue };
            self.textures.insert(role.clone(), called.clone());
            if t.cut_out() {
                self.strips.insert(role.clone(), Along { material: format!("{role}~strip"), tile: t.across, height: t.high(), open: 0.0 });
                continue;
            }
            let ws = WallStyle { material: role.clone(), tile_u: t.across, band: Some(t.high()), caps: None, surface: wall(), skirt: None, fringe: None, fringe_min: fringe_min(), foot: None, trim: None };
            self.wall_styles.insert(role.clone(), ws);
            // a floor's repeats are as long as they're wide
            let (w, h) = (t.picture.0, t.picture.1);
            let material = if w == h { role.clone() } else { format!("{role}.floor") };
            if w != h {
                self.textures.insert(material.clone(), format!("{called}@t{}x{}", (h / w).max(1), (w / h).max(1)));
            }
            self.floors.insert(role, Surface { material, tile: t.across.max(t.high()), surface: t.surface.clone() });
        }
    }

    /// Its plain ground and rock grown to pieces that don't repeat so soon (`GROWN`), wherever they're used
    /// but in a cliff that's taken apart: that one's rock is grown on its own.
    fn grow(&mut self) {
        let capped: std::collections::BTreeSet<&str> = self.wall_styles.values().filter(|w| w.caps.as_ref().is_some_and(|c| c.rows > 0)).map(|w| w.material.as_str()).collect();
        for (_, t) in self.textures.iter_mut().filter(|(r, _)| !capped.contains(r.as_str())) {
            let (name, rest) = t.split_at(t.find('@').unwrap_or(t.len()));
            if GROWN.contains(&name) {
                *t = format!("{}{rest}", crate::textures::Part::Grown.of(name));
            }
        }
    }

    /// A style or a floor in another theme's colours, by the name a document has for it:
    /// `<style>^<theme>`.
    pub(crate) fn add_coloured(&mut self, name: &str) {
        let Some((base, of)) = name.split_once('^') else { return };
        if Theme::builtin(of).is_none() {
            return;
        }
        let role = |m: &str| in_colours(m, Some(of));
        if let Some(mut ws) = self.wall_styles.get(base).cloned() {
            for m in [Some(&mut ws.material), ws.skirt.as_mut().map(|x| &mut x.material), ws.fringe.as_mut().map(|x| &mut x.material)].into_iter().flatten() {
                *m = role(m);
            }
            // its own foot and trim go with it
            for s in [ws.foot.as_mut(), ws.trim.as_mut()].into_iter().flatten() {
                let n = in_colours(&s.style, Some(of));
                if !self.wall_styles.contains_key(&n) {
                    self.add_coloured(&n);
                }
                s.style = n;
            }
            self.wall_styles.insert(name.to_string(), ws);
        }
        if let Some(s) = self.strips.get(base).cloned() {
            self.strips.insert(name.to_string(), Along { material: format!("{}~strip", role(base)), ..s });
        }
        if let Some(f) = self.floors.get(base).cloned() {
            self.floors.insert(name.to_string(), Surface { material: role(&f.material), ..f });
        }
    }

    /// Everything it builds with in the colours of `of`, another theme's name: its ground as that one's
    /// ground, its walls as that one's walls. Water, trees, fences and pieces stay as they are.
    fn wear(&mut self, of: &str) {
        if Theme::builtin(of).is_none() || of == self.name {
            return;
        }
        let mut roles: Vec<String> = self.wall_styles.values().flat_map(|w| [Some(&w.material), w.skirt.as_ref().map(|s| &s.material), w.fringe.as_ref().map(|s| &s.material)]).flatten().cloned().collect();
        roles.extend(self.floors.values().chain([&self.floor, &self.bank, &self.water.bed]).map(|f| f.material.clone()));
        roles.extend(self.rocks.iter().map(|r| r.top.material.clone()));
        roles.extend(self.ceiling.iter().map(|c| c.material.clone()));
        roles.extend(self.steps.iter().map(|s| s.tread.clone()));
        roles.extend(self.hedge.iter().flat_map(|h| [h.top.clone(), h.side.clone()]));
        roles.extend(self.tunnel.iter().flat_map(|t| [t.wall.clone(), t.floor.material.clone()]));
        roles.extend(self.paths.iter().flat_map(|p| [p.bridge.top.material.clone(), p.bridge.side.material.clone(), p.bridge.under.material.clone()]));
        // (a texture of the world's own is as it was made)
        roles.retain(|r| !r.contains('^') && !r.starts_with("own:"));
        roles.iter_mut().for_each(|r| r.truncate(r.find(['~', '+']).unwrap_or(r.len())));
        roles.sort();
        roles.dedup();
        let worn: Vec<(String, String)> = roles.into_iter().map(|r| { let t = self.coloured_texture(&r, of); (r, t) }).collect();
        self.textures.extend(worn);
        // a closed room is painted in a colour too
        self.tint = Theme::builtin(of).and_then(|t| t.tint);
    }

    /// The texture of `role` in the colours theme `of` has for such a thing.
    fn coloured_texture(&self, role: &str, of: &str) -> String {
        let own = self.textures.get(role).cloned().unwrap_or_else(|| role.to_string());
        let own = own.split_once("@in-").map_or(own.clone(), |x| x.0.to_string());
        let Some(t) = builtins().iter().find(|t| t.name == of) else { return own };
        let ground = |f: &Surface| f.material == role;
        let floor = self.floors.values().chain([&self.floor, &self.bank, &self.water.bed]).any(ground)
            || self.wall_styles.values().any(|w| [&w.skirt, &w.fringe].into_iter().flatten().any(|s| s.material == role))
            || self.hedge.as_ref().is_some_and(|h| h.top == role || h.side == role);
        let like = if self.floor.material != role && self.ceiling.as_ref().is_some_and(|c| c.material == role) {
            t.ceiling.as_ref().map(|c| &c.material)
        } else if self.floor.material == role || floor && !self.wall_styles.values().any(|w| w.material == role) {
            Some(&t.floor.material)
        } else {
            // of a style both have the same way, if they do
            let of = self.wall_styles.iter().filter(|(_, w)| w.material == role).find_map(|(n, _)| t.wall_styles.get(n.rsplit(':').next().unwrap_or(n)));
            of.or_else(|| t.wall_styles.get(t.wall_style(200.0, false))).map(|w| &w.material)
        };
        crate::textures::coloured_name(&own, &t.texture_name(like.unwrap_or(&t.floor.material)))
    }

    /// This theme, plus every theme's wall styles under `<theme>:<style>` (its own too, so a style
    /// pinned to the level's own theme still resolves). Their materials become `<theme>:<role>`,
    /// whose textures are that theme's, so a level can mix themes while each style keeps its look.
    pub fn with_others(mut self, others: &[Theme]) -> Theme {
        let own = self.clone();
        for o in std::iter::once(&own).chain(others.iter().filter(|o| o.name != own.name)) {
            let q = |role: &str| format!("{}:{role}", o.name);
            for (k, ws) in &o.wall_styles {
                let mut ws = ws.clone();
                for m in [Some(&mut ws.material), ws.skirt.as_mut().map(|x| &mut x.material), ws.fringe.as_mut().map(|x| &mut x.material)].into_iter().flatten() {
                    self.textures.insert(q(m), o.texture_name(m));
                    *m = q(m);
                }
                for s in [ws.foot.as_mut(), ws.trim.as_mut()].into_iter().flatten() {
                    s.style = q(&s.style);
                }
                self.wall_styles.insert(q(k), ws);
            }
            for (k, f) in std::iter::once(("floor", &o.floor)).chain(o.floors.iter().map(|(k, f)| (k.as_str(), f))) {
                self.textures.insert(q(&f.material), o.texture_name(&f.material));
                self.floors.insert(q(k), Surface { material: q(&f.material), ..f.clone() });
            }
        }
        // the shades of the textures it borrows (texture names are unique across regions)
        for o in others {
            for (k, v) in &o.shades {
                self.shades.entry(k.clone()).or_insert(*v);
            }
        }
        // stairs: a theme without its own borrows Kakariko's (else the first other theme's)
        if self.steps.is_none() {
            let with_steps = |o: &'_ Theme| o.steps.is_some();
            let from = others.iter().find(|o| o.name == "kakariko" && with_steps(o)).or_else(|| others.iter().find(|o| with_steps(o)));
            if let Some((o, st)) = from.and_then(|o| Some((o, o.steps.as_ref()?))) {
                let tread = format!("{}:{}", o.name, st.tread);
                self.textures.insert(tread.clone(), o.texture_name(&st.tread));
                let q = |t: &String| format!("{}:{t}", o.name);
                let (side, tiled, cutting) = (q(&st.side), st.tiled.as_ref().map(q), st.cutting.as_ref().map(q));
                self.steps = Some(Steps { tread, side, tiled, cutting, ..st.clone() });
            }
        }
        self
    }

    /// The wall styles a document can name, the theme's own first (plain), then the other themes'
    /// (`<theme>:<style>`), each group sorted.
    pub fn style_names(&self) -> Vec<String> {
        let (mut plain, mut pinned): (Vec<String>, Vec<String>) = self.wall_styles.keys().cloned().partition(|k| !k.contains(':'));
        pinned.retain(|k| !k.starts_with(&format!("{}:", self.name)));
        // (those in other colours are of a style that's there)
        plain.retain(|k| !k.contains('^'));
        pinned.retain(|k| !k.contains('^'));
        plain.sort();
        pinned.sort();
        pinned.sort_by_key(|k| !k.starts_with("own:"));
        plain.into_iter().chain(pinned).collect()
    }

    /// The strip for a wall's edge that a document calls `name`: the top of a wall style that has one, or
    /// what some theme trims its walls with.
    pub fn edge(&self, name: &str) -> Option<Along> {
        if let Some(s) = self.strips.get(name) {
            return Some(s.clone());
        }
        self.wall_styles.get(name)?.edge().or_else(|| self.whole_strip(name, |s| &s.trim))
    }

    /// The strip for a wall's foot that a document calls `name`.
    pub fn footing(&self, name: &str) -> Option<Along> {
        if let Some(s) = self.strips.get(name) {
            return Some(s.clone());
        }
        self.wall_styles.get(name)?.footing().or_else(|| self.whole_strip(name, |s| &s.foot))
    }

    fn whole_strip(&self, name: &str, of: impl Fn(&WallStyle) -> &Option<Strip>) -> Option<Along> {
        let height = self.wall_styles.values().filter_map(|s| of(s).as_ref()).find(|s| s.style == name)?.height;
        let ws = self.wall_styles.get(name)?;
        Some(Along { material: format!("{}~strip", ws.material), tile: ws.tile_u, height, open: 0.0 })
    }

    /// The edges there are to choose from, and the feet: `NONE`, the theme's own, then the other
    /// themes'. A texture several styles draw is there once, by the plainest of their names.
    pub fn edge_names(&self) -> Vec<String> {
        self.strip_names(|n| self.edge(n))
    }

    pub fn foot_names(&self) -> Vec<String> {
        self.strip_names(|n| self.footing(n))
    }

    fn strip_names(&self, of: impl Fn(&str) -> Option<Along>) -> Vec<String> {
        let plain = |n: &str| ["cliff", "ledge", "brick"].iter().position(|p| *p == n.rsplit(':').next().unwrap_or(n)).unwrap_or(match n.rsplit(':').next().unwrap_or(n) {
            "shore" | "vines" | "boundary_cliff" | "embankment" | "terrace" => 9,
            _ => 5,
        });
        let names = self.style_names();
        let mut best: BTreeMap<String, &String> = BTreeMap::new();
        for n in &names {
            let Some(s) = of(n) else { continue };
            let e = best.entry(self.texture_name(&s.material)).or_insert(n);
            if (e.contains(':'), plain(e)) > (n.contains(':'), plain(n)) {
                *e = n;
            }
        }
        let kept: Vec<&String> = best.into_values().collect();
        let own = self.strips.keys().filter(|n| !n.contains('^')).cloned();
        std::iter::once(NONE.to_string()).chain(own).chain(names.iter().filter(|n| kept.contains(n)).cloned()).collect()
    }

    /// The floors a document can name, sorted as `style_names` is.
    pub fn floor_names(&self) -> Vec<String> {
        let (plain, pinned): (Vec<String>, Vec<String>) = self.floors.keys().filter(|k| !k.contains('^')).cloned().partition(|k| !k.contains(':'));
        let mut pinned: Vec<String> = pinned.into_iter().filter(|k| !k.starts_with(&format!("{}:", self.name))).collect();
        pinned.sort_by_key(|k| !k.starts_with("own:"));
        plain.into_iter().chain(pinned).collect()
    }

    /// The texture a material role uses. A role `<material>~mid` is the middle rows of the
    /// texture that capped walls of that material use (`Detail::walls3`).
    /// The shade the game draws material `role`'s texture with, if its scene vertex-colours it.
    pub fn shade_of(&self, role: &str) -> Option<[f64; 3]> {
        if self.shades.is_empty() {
            return None;
        }
        let name = self.texture_name(role);
        // (in another's colours, as light as that one is)
        let name = name.split_once("@in-").map_or(name.as_str(), |x| x.1);
        self.shades.get(name.split('@').next().unwrap_or(name)).copied()
    }

    pub fn texture_name(&self, role: &str) -> String {
        // a blend (the ground under a dirt path) draws its base as texture 0
        if let Some((base, _)) = role.split_once('+') {
            return self.texture_name(base);
        }
        if let Some(base) = role.strip_suffix("~mid") {
            let name = self.texture_name(base);
            let base = base.split('^').next().unwrap_or(base);
            let caps = self.wall_styles.values().filter(|w| w.material == base).find_map(|w| w.caps.as_ref().filter(|c| c.rows > 0));
            return match caps {
                Some(c) => {
                    let rows = c.rows as f64;
                    let (r0, r1) = ((c.top * rows).round() as u32, c.rows - (c.bottom * rows).round() as u32);
                    crate::textures::derived_name(&name, r0, r1, c.mirror)
                }
                None => name,
            };
        }
        if let Some((base, part)) = role.rsplit_once('~') {
            let name = self.texture_name(base);
            let base = base.split('^').next().unwrap_or(base);
            let caps = || self.wall_styles.values().filter(|w| w.material == base).find_map(|w| w.caps.as_ref().filter(|c| c.rows > 0));
            let part = match (part, caps()) {
                ("strip", _) => Part::Strip,
                ("edge", Some(c)) => { let (cap, n) = c.strip_rows(c.top); Part::Edge(cap, n) }
                ("foot", Some(c)) => { let (cap, n) = c.strip_rows(c.bottom); Part::Foot(cap, n) }
                ("body", Some(c)) => {
                    let (r0, r1) = ((c.top * c.rows as f64).round() as u32, c.rows - (c.bottom * c.rows as f64).round() as u32);
                    if c.laid > 0 { Part::Laid(r0, c.laid) } else { Part::Body(r0, r1) }
                }
                _ => return name,
            };
            return part.of(&name);
        }
        if let Some((base, of)) = role.split_once('^') {
            return self.coloured_texture(base, of);
        }
        self.textures.get(role).cloned().unwrap_or_else(|| role.to_string())
    }

    /// A blend role's second texture (`<base>+dirt`: the base with the dirt drawn over it), blended
    /// in by each vertex's weight. None for every other role.
    pub fn overlay_texture(&self, role: &str) -> Option<String> {
        let (base, over) = role.split_once('+')?;
        match over {
            "dirt" => {
                let d = self.dirt.as_ref()?;
                Some(crate::textures::composite_name(&self.texture_name(base), &self.texture_name(&d.texture), d.tint, d.opacity, d.repeats, d.columns))
            }
            // something that grows on it: `<base>+<floor>*<x>x<y>`
            _ => {
                let (cover, of) = over.rsplit_once('*')?;
                let (x, y) = of.split_once('x')?;
                Some(crate::textures::over_name(&self.texture_name(base), &self.texture_name(cover), x.parse().ok()?, y.parse().ok()?))
            }
        }
    }

    /// This theme with the walls and the ceiling a room asks for, and what's wrong with what it asks.
    pub fn dressed(&self, o: &crate::doc::Outline) -> (Theme, Vec<String>) {
        let (mut t, mut wrong) = (self.clone(), vec![]);
        match &o.walls {
            Some(w) if self.wall_styles.contains_key(w) => {
                t.wall_rules = vec![WallRule { max_height: None, over_water: None, style: w.clone() }];
                if let Some(r) = &mut t.rocks {
                    r.style = w.clone();
                }
            }
            Some(w) => wrong.push(format!("theme {} has no wall style {w:?}, so the walls are as usual", self.name)),
            None => {}
        }
        if let Some(c) = &o.ceiling_of {
            let look = |material: &String, tile, tile_v| CeilingLook { material: material.clone(), tile, tile_v, surface: wall() };
            match (self.floors.get(c), self.wall_styles.get(c)) {
                (Some(f), _) => t.ceiling = Some(look(&f.material, f.tile, None)),
                (None, Some(w)) => t.ceiling = Some(look(&w.material, w.tile_u, w.band.or(w.caps.as_ref().map(|c| c.tile_v)))),
                _ => wrong.push(format!("theme {} has no floor or wall style {c:?} for a ceiling, so it's as usual", self.name)),
            }
        }
        (t, wrong)
    }

    pub fn wall_style(&self, height: f64, over_water: bool) -> &str {
        for r in &self.wall_rules {
            if r.max_height.is_some_and(|m| height > m) {
                continue;
            }
            if r.over_water.is_some_and(|w| w != over_water) {
                continue;
            }
            return &r.style;
        }
        "cliff"
    }
}
