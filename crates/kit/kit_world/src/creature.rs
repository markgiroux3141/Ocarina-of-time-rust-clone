//! A creature of the world's own (`models/<name>.glb`, docs/engine/CREATURES.md): glTF, as every
//! modelling program writes it. It becomes what the original's skeletons are among the pack's
//! records, so whatever plays those plays these.
//!
//! The original's skeletons do less than glTF's:
//!
//! - A corner hangs on one bone: the one that pulls most.
//! - Bones turn, and only the first one moves. What the file does beyond that is left out, and said
//!   (`notes`) where it shows.
//! - Movements have 20 frames a second.
//!
//! The lights of the place fall on it as on the original's characters. Its corners' colours are
//! multiplied with that (`G_PAINTED`), which the original's lit models have no room for.
//!
//! The file may be anybody's: nothing in it may bring the game down.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use eng_anim::anim::{JointTable, StandardAnimation};
use eng_anim::skeleton::{Limb, LimbType, Skeleton};
use eng_gfx::texture::WrapMode;
use eng_gfx::{Batch, BlendMode, CullMode, DrawList, G_PAINTED, Vertex};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4};
use serde::Deserialize;

use crate::afar::{self, Afar};
use crate::place_model;

/// How the game has a unit of the file: with the usual scale of a model, 0.01, it's one of its own.
const UNIT: f32 = 100.0;
/// How far a bone can be from the next in the game's records, in the file's units.
const FAR: f32 = 320.0;
/// A limb's number is a byte, and 255 is none.
const MOST_BONES: usize = 254;
const MOST_CORNERS: usize = 600_000;
/// Twenty minutes; a movement is a few seconds.
const MOST_FRAMES: usize = 24_000;
/// What a corner may be out by before it's worth saying, in the game's units.
const SHOWS: f32 = 2.0;

pub struct Creature {
    pub mesh: DrawList,
    pub afar: Afar,
    pub skeleton: Skeleton,
    /// By the names they have in the file, as scripts write them.
    pub moves: BTreeMap<String, StandardAnimation>,
    /// What's in the file and can't be in the game.
    pub notes: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct File {
    accessors: Vec<Accessor>,
    animations: Vec<Animation>,
    buffer_views: Vec<View>,
    images: Vec<Image>,
    materials: Vec<Material>,
    meshes: Vec<Mesh>,
    nodes: Vec<Node>,
    samplers: Vec<Sampler>,
    scene: Option<usize>,
    scenes: Vec<Scene>,
    skins: Vec<Skin>,
    textures: Vec<Texture>,
    extensions_required: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Accessor {
    buffer_view: Option<usize>,
    byte_offset: usize,
    component_type: u32,
    count: usize,
    normalized: bool,
    sparse: Option<serde_json::Value>,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct View {
    byte_offset: usize,
    byte_length: usize,
    byte_stride: Option<usize>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Image {
    buffer_view: Option<usize>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Material {
    pbr_metallic_roughness: Surface,
    alpha_mode: String,
    alpha_cutoff: Option<f32>,
    double_sided: bool,
    extensions: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Surface {
    base_color_factor: Option<[f32; 4]>,
    base_color_texture: Option<Index>,
}

#[derive(Deserialize)]
struct Index {
    index: usize,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Mesh {
    primitives: Vec<Primitive>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Primitive {
    attributes: BTreeMap<String, usize>,
    indices: Option<usize>,
    material: Option<usize>,
    mode: Option<u32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Node {
    name: String,
    children: Vec<usize>,
    mesh: Option<usize>,
    skin: Option<usize>,
    matrix: Option<[f32; 16]>,
    translation: Option<[f32; 3]>,
    rotation: Option<[f32; 4]>,
    scale: Option<[f32; 3]>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Sampler {
    wrap_s: Option<u32>,
    wrap_t: Option<u32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Scene {
    nodes: Vec<usize>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Skin {
    inverse_bind_matrices: Option<usize>,
    joints: Vec<usize>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Texture {
    source: Option<usize>,
    sampler: Option<usize>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Animation {
    name: String,
    channels: Vec<Channel>,
    samplers: Vec<Curve>,
}

#[derive(Deserialize)]
struct Channel {
    sampler: usize,
    target: Target,
}

#[derive(Deserialize)]
struct Target {
    node: Option<usize>,
    path: String,
}

#[derive(Deserialize)]
struct Curve {
    input: usize,
    output: usize,
    #[serde(default)]
    interpolation: String,
}

/// The file's two halves: what it says, and its numbers.
struct Glb {
    file: File,
    bin: Vec<u8>,
}

/// Where a node is from the one it hangs on.
#[derive(Clone, Copy)]
struct Place {
    at: Vec3,
    turn: Quat,
    scale: Vec3,
}

impl Place {
    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.turn, self.at)
    }
}

/// A node's part of a movement.
struct Track {
    node: usize,
    path: String,
    times: Vec<f32>,
    values: Vec<Vec4>,
    /// Which way a value goes in and out of its key, if it's a curve.
    bends: Option<Vec<[Vec4; 2]>>,
    steps: bool,
}

/// A corner, before its bone is known by the game's number.
struct Corner {
    node: usize,
    pos: Vec3,
    normal: Vec3,
    color: [u8; 4],
    uv: Vec2,
}

impl Glb {
    fn open(bytes: Vec<u8>) -> Result<Glb> {
        let word = |at: usize| bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        ensure!(bytes.starts_with(b"glTF"), "it isn't a .glb: export it as glTF Binary");
        ensure!(word(4) == Some(2), "it's an old glTF: only version 2 is read");
        let (mut at, mut file, mut bin) = (12, None, Vec::new());
        while let (Some(len), Some(kind)) = (word(at), word(at + 4)) {
            let part = bytes.get(at + 8..(at + 8).saturating_add(len as usize)).context("the file is cut off")?;
            match kind {
                0x4E4F_534A => file = Some(serde_json::from_slice(part).context("reading what's in it")?),
                0x004E_4942 => bin = part.to_vec(),
                _ => {}
            }
            at += 8 + (len as usize).next_multiple_of(4);
        }
        let file: File = file.context("there's nothing in it")?;
        let can = ["KHR_materials_unlit", "KHR_texture_transform"];
        if let Some(e) = file.extensions_required.iter().find(|e| !can.contains(&e.as_str())) {
            bail!("it needs {e}, which isn't read here: export it without compression");
        }
        Ok(Glb { file, bin })
    }

    fn view(&self, i: usize) -> Result<(&[u8], Option<usize>)> {
        let v = self.file.buffer_views.get(i).context("malformed: a view that isn't there")?;
        let to = v.byte_offset.checked_add(v.byte_length).context("malformed: a view too long")?;
        Ok((self.bin.get(v.byte_offset..to).context("malformed: a view past the end")?, v.byte_stride))
    }

    /// Accessor `i`: how many numbers to an entry, and all of them. Whole ones as they are, unless
    /// they stand for 0 to 1.
    fn numbers(&self, i: usize) -> Result<(usize, Vec<f32>)> {
        let a = self.file.accessors.get(i).context("malformed: numbers that aren't there")?;
        ensure!(a.sparse.is_none(), "it has sparse numbers in it: export it without shape keys");
        let n = match a.kind.as_str() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            k => bail!("malformed: numbers of the kind {k}"),
        };
        let wide = match a.component_type {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            k => bail!("malformed: numbers of the kind {k}"),
        };
        ensure!(a.count <= 4 * MOST_CORNERS, "it's too large");
        let Some(view) = a.buffer_view else { return Ok((n, vec![0.0; a.count * n])) };
        let (bytes, stride) = self.view(view)?;
        let stride = stride.unwrap_or(n * wide);
        let mut out = Vec::with_capacity(a.count * n);
        for k in 0..a.count {
            let from = k.checked_mul(stride).and_then(|b| b.checked_add(a.byte_offset)).context("malformed: numbers too far")?;
            let entry = bytes.get(from..from + n * wide).context("malformed: numbers past the end")?;
            for b in entry.chunks_exact(wide) {
                let (v, most) = match a.component_type {
                    5120 => (b[0] as i8 as f32, 127.0),
                    5121 => (b[0] as f32, 255.0),
                    5122 => (i16::from_le_bytes([b[0], b[1]]) as f32, 32767.0),
                    5123 => (u16::from_le_bytes([b[0], b[1]]) as f32, 65535.0),
                    // (exact up to 2^24, far more corners than are let in)
                    5125 => (u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32, u32::MAX as f32),
                    _ => (f32::from_le_bytes([b[0], b[1], b[2], b[3]]), 1.0),
                };
                ensure!(v.is_finite(), "malformed: a number that is none");
                out.push(if a.normalized && a.component_type != 5126 { (v / most).max(-1.0) } else { v });
            }
        }
        Ok((n, out))
    }

    fn vectors<const N: usize>(&self, i: usize) -> Result<Vec<[f32; N]>> {
        let (n, v) = self.numbers(i)?;
        ensure!(n == N, "malformed: {n} numbers where there should be {N}");
        Ok(v.chunks_exact(N).map(|c| std::array::from_fn(|k| c[k])).collect())
    }

    /// Each node's parent, and the nodes, each after its parent. Nodes outside the scene are left out.
    fn order(&self) -> Result<(Vec<Option<usize>>, Vec<usize>)> {
        let nodes = &self.file.nodes;
        let (mut parents, mut order, mut seen) = (vec![None; nodes.len()], Vec::new(), vec![false; nodes.len()]);
        let mut next: Vec<(usize, Option<usize>)> = match self.file.scenes.get(self.file.scene.unwrap_or(0)) {
            Some(s) => s.nodes.iter().rev().map(|&n| (n, None)).collect(),
            None => (0..nodes.len()).filter(|n| !nodes.iter().any(|p| p.children.contains(n))).map(|n| (n, None)).collect(),
        };
        while let Some((n, parent)) = next.pop() {
            let node = nodes.get(n).context("malformed: a node that isn't there")?;
            ensure!(!std::mem::replace(&mut seen[n], true), "malformed: \"{}\" hangs on two others", node.name);
            parents[n] = parent;
            order.push(n);
            next.extend(node.children.iter().rev().map(|&c| (c, Some(n))));
        }
        Ok((parents, order))
    }

    fn rest(&self) -> Vec<Place> {
        let place = |n: &Node| match n.matrix {
            Some(m) => {
                let (scale, turn, at) = Mat4::from_cols_array(&m).to_scale_rotation_translation();
                Place { at, turn, scale }
            }
            None => Place {
                at: n.translation.map_or(Vec3::ZERO, Vec3::from),
                turn: n.rotation.map_or(Quat::IDENTITY, |r| turn(Vec4::from(r))),
                scale: n.scale.map_or(Vec3::ONE, Vec3::from),
            },
        };
        self.file.nodes.iter().map(place).collect()
    }

    fn tracks(&self, a: &Animation) -> Result<Vec<Track>> {
        let mut out = Vec::new();
        for c in &a.channels {
            let Some(node) = c.target.node.filter(|n| *n < self.file.nodes.len()) else { continue };
            let n = match c.target.path.as_str() {
                "translation" | "scale" => 3,
                "rotation" => 4,
                _ => continue,
            };
            let curve = a.samplers.get(c.sampler).context("malformed: a curve that isn't there")?;
            let (_, times) = self.numbers(curve.input)?;
            let (k, v) = self.numbers(curve.output)?;
            let bent = curve.interpolation == "CUBICSPLINE";
            ensure!(k == n && !times.is_empty() && v.len() == times.len() * n * if bent { 3 } else { 1 }, "malformed: a curve that doesn't fit its times");
            ensure!(times.is_sorted(), "malformed: a curve that goes back in time");
            let v: Vec<Vec4> = v.chunks_exact(n).map(|c| Vec4::new(c[0], c[1], c[2], c.get(3).copied().unwrap_or(0.0))).collect();
            let (values, bends) = if bent { (v.iter().skip(1).step_by(3).copied().collect(), Some(v.chunks_exact(3).map(|c| [c[0], c[2]]).collect())) } else { (v, None) };
            out.push(Track { node, path: c.target.path.clone(), times, values, bends, steps: curve.interpolation == "STEP" });
        }
        Ok(out)
    }
}

/// A turn as glTF writes it; none if it's no turn at all.
fn turn(v: Vec4) -> Quat {
    let q = Quat::from_vec4(v);
    if q.length_squared() > 1e-12 { q.normalize() } else { Quat::IDENTITY }
}

impl Track {
    fn at(&self, t: f32) -> Vec4 {
        let after = self.times.partition_point(|x| *x <= t);
        let Some(i) = after.checked_sub(1) else { return self.values[0] };
        let (a, Some(b)) = (self.values[i], self.values.get(after).copied()) else { return self.values[i] };
        if self.steps {
            return a;
        }
        let long = self.times[after] - self.times[i];
        let x = (t - self.times[i]) / long;
        if let Some(bends) = &self.bends {
            let (x2, x3) = (x * x, x * x * x);
            return a * (2.0 * x3 - 3.0 * x2 + 1.0) + bends[i][1] * long * (x3 - 2.0 * x2 + x) + b * (3.0 * x2 - 2.0 * x3) + bends[after][0] * long * (x3 - x2);
        }
        if self.path == "rotation" {
            return Vec4::from(turn(a).slerp(turn(b), x));
        }
        a.lerp(b, x)
    }
}

/// Where every node is, from the middle.
fn worlds(places: &[Place], parents: &[Option<usize>], order: &[usize]) -> Vec<Mat4> {
    let mut out = vec![Mat4::IDENTITY; places.len()];
    for &n in order {
        out[n] = parents[n].map_or(Mat4::IDENTITY, |p| out[p]) * places[n].matrix();
    }
    out
}

/// What of `m` is a turn.
fn turned(m: Mat4) -> Mat3 {
    let m = Mat3::from_mat4(m);
    let (x, y) = (m.x_axis.normalize_or(Vec3::X), m.y_axis.normalize_or(Vec3::Y));
    let z = x.cross(y).normalize_or(Vec3::Z);
    Mat3::from_cols(x, z.cross(x), z)
}

/// `m` as the game's angles, `Rz * Ry * Rx`: of the two ways to say it the one nearer to `before`,
/// since between two frames each angle goes its own way.
fn angles(m: Mat3, before: [i16; 3]) -> [i16; 3] {
    let game = |r: f32| (r * (32768.0 / std::f32::consts::PI)).round() as i32 as i16;
    let sin = -m.x_axis.z.clamp(-1.0, 1.0);
    let half = i16::MIN;
    if sin.abs() > 0.99999 {
        // Straight up or down: only the sum of the other two says anything.
        let x = before[0];
        let around = game(f32::atan2(-m.y_axis.x, m.y_axis.y));
        return [x, game(sin.asin()), if sin > 0.0 { around.wrapping_add(x) } else { around.wrapping_sub(x) }];
    }
    let a = [game(f32::atan2(m.y_axis.z, m.z_axis.z)), game(sin.asin()), game(f32::atan2(m.x_axis.y, m.x_axis.x))];
    let b = [a[0].wrapping_add(half), half.wrapping_sub(a[1]), a[2].wrapping_add(half)];
    let far = |c: [i16; 3]| (0..3).map(|k| (c[k].wrapping_sub(before[k]) as i32).abs()).sum::<i32>();
    if far(b) < far(a) { b } else { a }
}

/// A colour as the game multiplies it, from one that light adds up in.
fn painted(c: f32) -> f32 {
    c.clamp(0.0, 1.0).powf(1.0 / 2.2)
}

pub fn read(path: &Path) -> Result<Creature> {
    let glb = Glb::open(std::fs::read(path)?)?;
    let f = &glb.file;
    let mut notes = Vec::new();
    let (parents, order) = glb.order()?;
    let rest = glb.rest();
    let still = worlds(&rest, &parents, &order);
    ensure!(order.iter().all(|&n| still[n].is_finite()), "malformed: a node that's nowhere");

    // Every corner where it is at rest, on the node it hangs on.
    let mut parts: Vec<(Option<usize>, Vec<Corner>)> = Vec::new();
    let mut total = 0;
    for &n in &order {
        let node = &f.nodes[n];
        let Some(mesh) = node.mesh else { continue };
        let skin = node.skin.map(|s| f.skins.get(s).context("malformed: a skin that isn't there")).transpose()?;
        let binds = match skin.and_then(|s| s.inverse_bind_matrices) {
            Some(i) => glb.vectors::<16>(i)?.iter().map(Mat4::from_cols_array).collect(),
            None => vec![Mat4::IDENTITY; skin.map_or(0, |s| s.joints.len())],
        };
        for p in &f.meshes.get(mesh).context("malformed: a mesh that isn't there")?.primitives {
            if p.mode.unwrap_or(4) != 4 {
                notes.push(format!("\"{}\" has lines, points or strips in it, which are left out: only triangles are drawn", node.name));
                continue;
            }
            let has = |name: &str| p.attributes.get(name).copied();
            let pos = glb.vectors::<3>(has("POSITION").context("malformed: a mesh without corners")?)?;
            let normal = has("NORMAL").map(|i| glb.vectors::<3>(i)).transpose()?;
            let uv = has("TEXCOORD_0").map(|i| glb.vectors::<2>(i)).transpose()?;
            let color = has("COLOR_0").map(|i| glb.numbers(i)).transpose()?;
            let pulls = match (has("JOINTS_0"), has("WEIGHTS_0"), skin) {
                (Some(j), Some(w), Some(s)) => Some((glb.vectors::<4>(j)?, glb.vectors::<4>(w)?, s)),
                _ => None,
            };
            let turns: Vec<usize> = match p.indices {
                Some(i) => glb.numbers(i)?.1.iter().map(|x| *x as usize).collect(),
                None => (0..pos.len()).collect(),
            };
            total += turns.len();
            ensure!(total <= MOST_CORNERS, "it has more than {} triangles, which is too many", MOST_CORNERS / 3);
            ensure!(turns.iter().all(|&i| i < pos.len()), "malformed: a corner that isn't there");
            let fits = |n: usize| n >= pos.len();
            let all = normal.as_ref().is_none_or(|v| fits(v.len())) && uv.as_ref().is_none_or(|v| fits(v.len())) && color.as_ref().is_none_or(|(n, v)| *n >= 3 && fits(v.len() / n));
            ensure!(all && pulls.as_ref().is_none_or(|(j, w, _)| fits(j.len()) && fits(w.len())), "malformed: corners with something missing");
            let factor = p.material.and_then(|m| f.materials.get(m)).and_then(|m| m.pbr_metallic_roughness.base_color_factor).unwrap_or([1.0; 4]);
            let mut corners = Vec::with_capacity(turns.len());
            for t in turns.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(pos[i]));
                let flat = (b - a).cross(c - a).normalize_or(Vec3::Y);
                for &i in t {
                    let (on, to) = match &pulls {
                        Some((j, w, s)) => {
                            let most = (0..4).max_by(|a, b| w[i][*a].total_cmp(&w[i][*b])).unwrap_or(0);
                            let j = j[i][most] as usize;
                            let on = *s.joints.get(j).filter(|n| **n < f.nodes.len()).context("malformed: a bone that isn't there")?;
                            (on, still[on] * *binds.get(j).context("malformed: a bone that isn't bound")?)
                        }
                        None => (n, still[n]),
                    };
                    let normal = normal.as_ref().map_or(flat, |v| Vec3::from(v[i]));
                    let tint = |k: usize| (painted(factor[k]) * color.as_ref().map_or(1.0, |(n, v)| painted(v[i * n + k])) * 255.0).round() as u8;
                    corners.push(Corner {
                        node: on,
                        pos: to.transform_point3(Vec3::from(pos[i])),
                        normal: to.transform_vector3(normal).normalize_or(Vec3::Y),
                        color: [tint(0), tint(1), tint(2), 255],
                        uv: uv.as_ref().map_or(Vec2::ZERO, |v| Vec2::from(v[i])),
                    });
                }
            }
            if !corners.is_empty() {
                parts.push((p.material, corners));
            }
        }
    }
    ensure!(!parts.is_empty(), "there's nothing to see in it");
    ensure!(parts.iter().flat_map(|p| &p.1).all(|c| c.pos.is_finite()), "malformed: a corner that's nowhere");

    // The bones: what has corners, and what those hang on, up to where they all meet.
    let mut used = vec![false; f.nodes.len()];
    for c in parts.iter().flat_map(|p| &p.1) {
        ensure!(order.contains(&c.node) || used[c.node], "malformed: a bone outside the scene");
        used[c.node] = true;
    }
    let mut needed = used.clone();
    for &n in order.iter().rev().filter(|n| parents[**n].is_some()) {
        if needed[n] {
            needed[parents[n].unwrap_or(n)] = true;
        }
    }
    let below = |of: Option<usize>| order.iter().copied().filter(|&n| needed[n] && parents[n] == of).collect::<Vec<_>>();
    let (mut first, mut next) = (None, below(None));
    while let [only] = next[..] {
        first = Some(only);
        next = if used[only] { Vec::new() } else { below(first) };
    }
    // Without one they all hang on, one is put in: the middle.
    let mut bones: Vec<Option<usize>> = vec![first];
    let mut number: BTreeMap<usize, usize> = first.map(|n| (n, 0)).into_iter().collect();
    let mut ups: Vec<Option<u8>> = vec![None];
    for &n in order.iter().filter(|n| needed[**n]) {
        if let Some(up) = parents[n].map_or(first.is_none().then_some(0), |p| number.get(&p).copied()) {
            number.insert(n, bones.len());
            ups.push(Some(up as u8));
            bones.push(Some(n));
            ensure!(bones.len() <= MOST_BONES, "it has more than {MOST_BONES} bones, which is too many");
        }
    }
    let whole = |at: Vec3| -> Result<[i32; 3]> {
        ensure!(at.abs().max_element() < FAR, "it's too large: a bone is more than {FAR} units from the middle. Make the model smaller, and the thing's `scale` larger");
        Ok((at * UNIT).round().as_ivec3().to_array())
    };
    let ats: Vec<[i32; 3]> = bones.iter().map(|b| whole(b.map_or(Vec3::ZERO, |n| still[n].w_axis.truncate()))).collect::<Result<_>>()?;
    let at = |b: usize| Vec3::from(ats[b].map(|x| x as f32)) / UNIT;
    let mut from_ups = Vec::with_capacity(bones.len());
    for b in 0..bones.len() {
        let from = ups[b].map_or(Vec3::ZERO, |p| at(p as usize));
        from_ups.push(whole(at(b) - from)?.map(|x| x as i16));
    }
    let skeleton = skeleton(from_ups, ups.clone());

    // What's drawn. Corners are said from their bone.
    let mut mesh = DrawList::default();
    let mut boxes: Vec<Option<(Vec3, Vec3)>> = vec![None; bones.len()];
    for (m, corners) in &parts {
        let of = m.and_then(|m| f.materials.get(m));
        let look = of.map(|m| &m.pbr_metallic_roughness);
        let texture = look.and_then(|l| l.base_color_texture.as_ref()).map(|t| f.textures.get(t.index).context("malformed: a picture that isn't there")).transpose()?;
        let picture = match texture.and_then(|t| t.source) {
            Some(i) => {
                let view = f.images.get(i).and_then(|i| i.buffer_view).context("its pictures aren't in the file: export them with it")?;
                image::load_from_memory_with_format(glb.view(view)?.0, image::ImageFormat::Png).context("a picture of its is no PNG: export them as PNG")?.to_rgba8()
            }
            None => image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])),
        };
        let image = place_model::picture(picture);
        let texture_id = mesh.intern_texture(image.hash, || image.clone());
        let sampler = texture.and_then(|t| f.samplers.get(t.sampler?));
        let [s, t] = [sampler.and_then(|s| s.wrap_s), sampler.and_then(|s| s.wrap_t)].map(|w| match w {
            Some(33071) => WrapMode::Clamp,
            Some(33648) => WrapMode::Mirror,
            _ => WrapMode::Repeat,
        });
        let blend = match of.map_or("", |m| m.alpha_mode.as_str()) {
            "MASK" => BlendMode::Cutout((of.and_then(|m| m.alpha_cutoff).unwrap_or(0.5).clamp(0.0, 1.0) * 255.0) as u8),
            "BLEND" => BlendMode::Cutout(128),
            _ => BlendMode::Opaque,
        };
        let cull = if of.is_some_and(|m| m.double_sided) { CullMode::None } else { CullMode::Back };
        let lit = !of.is_some_and(|m| m.extensions.contains_key("KHR_materials_unlit"));
        let material = eng_gfx::Material { lit, geometry_mode: eng_gfx::G_AFAR | if lit { G_PAINTED } else { 0 }, ..place_model::material(texture_id, None, s, t, blend, cull, false) };
        let material = mesh.intern_material(material);
        let vertices = corners.iter().map(|c| {
            let bone = number[&c.node];
            let pos = c.pos - at(bone);
            let (low, high) = boxes[bone].unwrap_or((pos, pos));
            boxes[bone] = Some((low.min(pos), high.max(pos)));
            Vertex { bone: bone as u16, pos: pos * UNIT, normal: c.normal, color: c.color, uv: [c.uv; 2] }
        });
        mesh.batches.push(Batch { material, vertices: vertices.collect(), sources: Vec::new() });
        mesh.stats.triangles += corners.len() / 3;
    }

    // How it moves. The bones' axes at rest are the game's, whatever the file's are: a bone's turn
    // is how far it has turned since.
    let back: Vec<Mat4> = bones.iter().map(|b| b.map_or(Mat4::IDENTITY, |n| still[n].inverse())).collect();
    ensure!(back.iter().all(|m| m.is_finite()), "a bone of it is flat: its scale is 0");
    let mut moves = BTreeMap::new();
    for a in &f.animations {
        let tracks = glb.tracks(a)?;
        let Some(from) = tracks.iter().map(|t| t.times[0]).min_by(f32::total_cmp) else { continue };
        let to = tracks.iter().map(|t| t.times[t.times.len() - 1]).fold(from, f32::max);
        let count = ((to - from) * 20.0).round() as usize + 1;
        ensure!(count <= MOST_FRAMES, "its movement \"{}\" is too long", a.name);
        let mut frames: Vec<JointTable> = Vec::with_capacity(count);
        let mut out_by = (0.0f32, 0);
        for k in 0..count {
            let mut now = rest.clone();
            for t in &tracks {
                let v = t.at(from + k as f32 / 20.0);
                match t.path.as_str() {
                    "translation" => now[t.node].at = v.truncate(),
                    "rotation" => now[t.node].turn = turn(v),
                    _ => now[t.node].scale = v.truncate(),
                }
            }
            let now = worlds(&now, &parents, &order);
            ensure!(order.iter().all(|&n| now[n].is_finite()), "malformed: its movement \"{}\"", a.name);
            // As it is in the file, and as it will be in the game.
            let since: Vec<Mat4> = bones.iter().zip(&back).map(|(b, back)| b.map_or(Mat4::IDENTITY, |n| now[n] * *back)).collect();
            let mut game: Vec<Mat4> = Vec::with_capacity(bones.len());
            let root = since[0].transform_point3(at(0));
            let mut rot = vec![whole(root)?.map(|x| x as i16)];
            for b in 0..bones.len() {
                let t = turned(since[b]);
                let (local, from) = match ups[b] {
                    Some(p) => (turned(since[p as usize]).transpose() * t, game[p as usize].transform_point3(at(b))),
                    None => (t, root),
                };
                rot.push(angles(local, frames.last().map_or([0; 3], |f| f.rot[b + 1])));
                game.push(Mat4::from_translation(from) * Mat4::from_mat3(t) * Mat4::from_translation(-at(b)));
                let Some((low, high)) = boxes[b] else { continue };
                for c in 0..8 {
                    let p = at(b) + Vec3::new([low.x, high.x][c & 1], [low.y, high.y][c >> 1 & 1], [low.z, high.z][c >> 2]);
                    let d = game[b].transform_point3(p).distance(since[b].transform_point3(p));
                    if d > out_by.0 {
                        out_by = (d, b);
                    }
                }
            }
            frames.push(JointTable { rot, face: 0 });
        }
        if out_by.0 > SHOWS {
            let which = bones[out_by.1].map_or("", |n| f.nodes[n].name.as_str());
            notes.push(format!("in its movement \"{}\", \"{which}\" isn't where the file has it, by {:.0} units: a bone here can only turn, and only the first can move", a.name, out_by.0));
        }
        // A movement that goes round ends as it began, which would be there twice.
        if frames.len() > 2 && frames[0].rot.iter().zip(&frames[count - 1].rot).all(|(a, b)| (0..3).all(|k| (a[k].wrapping_sub(b[k]) as i32).abs() < 40)) {
            frames.pop();
        }
        moves.insert(name(&a.name), StandardAnimation { frames });
    }
    if bones.iter().flatten().any(|&n| still[n].determinant() < 0.0) {
        notes.push("a part of it is mirrored by its scale, and may be seen from inside: apply the scale before exporting".into());
    }
    let rests: Vec<Vec3> = (0..bones.len()).map(|b| at(b) * UNIT).collect();
    let afar = afar::of(&mesh, &rests);
    Ok(Creature { mesh, afar, skeleton, moves, notes })
}

/// A movement's name as a script can write it. Blender's puts the armature's before it, after a bar.
fn name(of: &str) -> String {
    of.rsplit('|').next().unwrap_or_default().trim().to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "_")
}

fn skeleton(ats: Vec<[i16; 3]>, parents: Vec<Option<u8>>) -> Skeleton {
    let n = ats.len();
    let children = |of: u8| (0..n as u8).filter(|&i| parents[i as usize] == Some(of)).collect::<Vec<_>>();
    let mut limbs: Vec<Limb> = ats.into_iter().map(|joint_pos| Limb { joint_pos, child: None, sibling: None, dlists: vec![0] }).collect();
    for i in 0..n as u8 {
        let c = children(i);
        limbs[i as usize].child = c.first().copied();
        c.windows(2).for_each(|w| limbs[w[0] as usize].sibling = Some(w[1]));
    }
    // Each bone, what hangs on it, then its siblings.
    let (mut draw_order, mut next) = (Vec::new(), vec![0u8]);
    while let Some(i) = next.pop() {
        draw_order.push(i);
        next.extend(children(i).into_iter().rev());
    }
    Skeleton { limbs, limb_type: LimbType::Standard, flex: true, dlist_count: n as u8, parents, draw_order }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A file with `bin` after what it says.
    fn glb(mut says: serde_json::Value, bin: &[f32]) -> Vec<u8> {
        let bin: Vec<u8> = bin.iter().flat_map(|x| x.to_le_bytes()).collect();
        says["buffers"] = json!([{ "byteLength": bin.len() }]);
        let mut text = says.to_string().into_bytes();
        text.resize(text.len().next_multiple_of(4), b' ');
        let mut out = [b"glTF".to_vec(), 2u32.to_le_bytes().to_vec(), ((28 + text.len() + bin.len()) as u32).to_le_bytes().to_vec()].concat();
        for (kind, part) in [(0x4E4F_534Au32, &text), (0x004E_4942, &bin)] {
            out.extend((part.len() as u32).to_le_bytes());
            out.extend(kind.to_le_bytes());
            out.extend(part);
        }
        out
    }

    fn read_bytes(name: &str, bytes: &[u8]) -> Result<Creature> {
        let path = std::env::temp_dir().join(format!("kit-creature-{}-{name}.glb", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        let r = read(&path);
        std::fs::remove_file(&path).unwrap();
        r
    }

    /// An arm of two bones that lie along x, the second 10 out, with a triangle on each: the first's
    /// axes are turned, as a modelling program's are. It lifts the second by a quarter turn about z
    /// in half a second, and the first goes up by 5.
    fn arm() -> (serde_json::Value, Vec<f32>) {
        let quarter = std::f32::consts::FRAC_1_SQRT_2;
        let mut bin: Vec<f32> = vec![];
        let mut views = vec![];
        let mut put = |v: &[f32]| {
            views.push(json!({ "buffer": 0, "byteOffset": bin.len() * 4, "byteLength": v.len() * 4 }));
            bin.extend(v);
        };
        put(&[0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 5.0, 0.0, 10.0, 0.0, 0.0, 20.0, 0.0, 0.0, 10.0, 5.0, 0.0]);
        put(&[[0.0, 0.0, 0.0, 0.0]; 3].into_iter().chain([[1.0, 0.0, 0.0, 0.0]; 3]).flatten().collect::<Vec<_>>());
        put(&[[0.6, 0.4, 0.0, 0.0]; 6].concat());
        // Bound with the bones' own axes: the first is turned a quarter about x.
        let first = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        let second = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)) * first;
        put(&[first.inverse().to_cols_array(), second.inverse().to_cols_array()].concat());
        put(&[1.0, 1.5]);
        // About z, which is y for the second: the first has turned its axes.
        put(&[0.0, 0.0, 0.0, 1.0, 0.0, quarter, 0.0, quarter]);
        put(&[0.0, 0.0, 0.0, 0.0, 5.0, 0.0]);
        put(&[[0.25, 1.0, 0.0]; 6].concat());
        let accessor = |view: usize, count: usize, kind: &str| json!({ "bufferView": view, "componentType": 5126, "count": count, "type": kind });
        let says = json!({
            "asset": { "version": "2.0" },
            "scenes": [{ "nodes": [2, 0] }],
            "nodes": [
                { "name": "first", "rotation": [quarter, 0, 0, quarter], "children": [1] },
                { "name": "second", "translation": [10, 0, 0] },
                { "name": "skin", "mesh": 0, "skin": 0 }
            ],
            "skins": [{ "joints": [0, 1], "inverseBindMatrices": 3 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2, "COLOR_0": 7 } }] }],
            "accessors": [accessor(0, 6, "VEC3"), accessor(1, 6, "VEC4"), accessor(2, 6, "VEC4"), accessor(3, 2, "MAT4"), accessor(4, 2, "SCALAR"), accessor(5, 2, "VEC4"), accessor(6, 2, "VEC3"), accessor(7, 6, "VEC3")],
            "bufferViews": views,
            "animations": [{ "name": "Armature|Lift Up", "samplers": [{ "input": 4, "output": 5 }, { "input": 4, "output": 6 }],
                "channels": [{ "sampler": 0, "target": { "node": 1, "path": "rotation" } }, { "sampler": 1, "target": { "node": 0, "path": "translation" } }] }]
        });
        (says, bin)
    }

    #[test]
    fn a_files_bones_turn_as_the_games() {
        let (says, bin) = arm();
        let c = read_bytes("arm", &glb(says, &bin)).unwrap();
        assert_eq!(c.notes, Vec::<String>::new());
        assert_eq!((c.skeleton.limbs.len(), c.skeleton.limbs[1].joint_pos, c.skeleton.parents.clone()), (2, [1000, 0, 0], vec![None, Some(0)]));
        let v = &c.mesh.batches[0].vertices;
        assert_eq!((v.len(), v[4].bone, v[4].pos), (6, 1, Vec3::new(1000.0, 0.0, 0.0)));
        assert_eq!(v[0].color, [136, 255, 0, 255], "a quarter of the light looks half as bright");
        assert!(v[0].normal.abs_diff_eq(Vec3::Z, 1e-5));
        let m = &c.moves["lift_up"].frames;
        assert_eq!(m.len(), 11);
        assert_eq!((m[0].rot[0], m[10].rot[0]), ([0, 0, 0], [0, 500, 0]));
        let tip = |f: &JointTable| c.skeleton.pose(f)[1].transform_point3(v[4].pos) / 100.0;
        assert!(tip(&m[0]).abs_diff_eq(Vec3::new(20.0, 0.0, 0.0), 0.02), "{}", tip(&m[0]));
        assert!(tip(&m[10]).abs_diff_eq(Vec3::new(10.0, 15.0, 0.0), 0.02), "{}", tip(&m[10]));
        let half = tip(&m[5]);
        assert!(half.abs_diff_eq(Vec3::new(10.0 + 50f32.sqrt(), 2.5 + 50f32.sqrt(), 0.0), 0.02), "{half}");
    }

    #[test]
    fn what_a_bone_cant_do_is_said() {
        let (mut says, bin) = arm();
        // The second bone moves away from the first.
        says["animations"][0]["channels"][1]["target"]["node"] = json!(1);
        let c = read_bytes("away", &glb(says, &bin)).unwrap();
        assert_eq!(c.notes.len(), 1, "{:?}", c.notes);
        assert!(c.notes[0].contains("\"lift_up\"") || c.notes[0].contains("\"second\" isn't where the file has it"), "{}", c.notes[0]);
    }

    #[test]
    fn a_broken_file_is_said_not_a_crash() {
        let (says, bin) = arm();
        let whole = glb(says.clone(), &bin);
        let wrong = |name: &str, b: &[u8]| format!("{:#}", read_bytes(name, b).err().unwrap_or_else(|| panic!("{name}: nothing wrong")));
        assert!(wrong("text", b"hello").contains("glTF Binary"));
        for cut in (12..whole.len()).step_by(97) {
            let _ = read_bytes("cut", &whole[..cut]);
        }
        // Every number there is, spoiled one at a time.
        let paths = ["/scenes/0/nodes/0", "/nodes/2/mesh", "/nodes/2/skin", "/nodes/0/children/0", "/skins/0/joints/1", "/skins/0/inverseBindMatrices", "/accessors/0/count", "/accessors/0/bufferView", "/accessors/0/componentType", "/bufferViews/0/byteLength", "/bufferViews/3/byteOffset", "/meshes/0/primitives/0/attributes/POSITION", "/animations/0/samplers/0/input", "/animations/0/channels/0/sampler", "/animations/0/channels/0/target/node"];
        for p in paths {
            for v in [0u64, 1, 2, 7, 99, u32::MAX as u64, u64::MAX / 2] {
                let mut s = says.clone();
                *s.pointer_mut(p).unwrap() = json!(v);
                let _ = read_bytes("spoiled", &glb(s, &bin));
            }
        }
        for at in 0..bin.len() {
            let mut b = bin.clone();
            b[at] = f32::NAN;
            let _ = read_bytes("nan", &glb(says.clone(), &b));
        }
    }

    #[test]
    fn angles_say_the_same_turn() {
        let mut before = [0; 3];
        for k in 0..400 {
            let t = k as f32 * 0.05;
            let m = Mat3::from_rotation_z(t * 1.3) * Mat3::from_rotation_y((t * 0.7).sin() * 1.5) * Mat3::from_rotation_x(t);
            let a = angles(m, before);
            let back = Mat3::from_mat4(eng_anim::skeleton::local_transform(Vec3::ZERO, a));
            assert!(back.abs_diff_eq(m, 1e-3), "{k}: {a:?}");
            before = a;
        }
        for up in [1.0, -1.0] {
            let m = Mat3::from_rotation_z(0.4) * Mat3::from_rotation_y(up * std::f32::consts::FRAC_PI_2) * Mat3::from_rotation_x(0.9);
            let a = angles(m, [1000, 0, 0]);
            assert!(Mat3::from_mat4(eng_anim::skeleton::local_transform(Vec3::ZERO, a)).abs_diff_eq(m, 1e-3), "{up}: {a:?}");
        }
    }
}
