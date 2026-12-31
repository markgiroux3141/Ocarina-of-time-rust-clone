//! Creatures of a world's own seen from afar: a person has ten thousand triangles and a dozen pictures,
//! and from the gate of a city there are eighty of them, most a finger's breadth high.
//!
//! - `LEVELS` are what's drawn in a creature's place where it's so small on the screen that a cell of it
//!   is a pixel or two: all its corners in a cell of a grid become one, and the triangles that leaves with
//!   nothing between their corners go. Corners keep to their bones, so it moves as it did.
//! - The last one has no pictures either: the colours that they have there are its corners', and so it's a
//!   single draw.

use std::collections::HashMap;

use eng_gfx::{Batch, BlendMode, CullMode, DrawList, MeshKey, TextureImage, Vertex};
use glam::{Vec2, Vec3};

use crate::pack::keys;

pub struct Level {
    /// Drawn where the creature's size is less than this share of its distance.
    pub under: f32,
    /// How many cells to a creature's size.
    cells: f32,
    pictures: bool,
}

/// From the finest. (On a picture 1440 high a creature whose size is a tenth of its distance is 125 high.)
pub const LEVELS: [Level; 2] = [Level { under: 0.24, cells: 90.0, pictures: true }, Level { under: 0.11, cells: 46.0, pictures: false }];

/// The keys of what a creature of the world's own is from afar.
pub fn keys_of(name: &str) -> [MeshKey; LEVELS.len()] {
    std::array::from_fn(|k| MeshKey::named(keys::mesh(kit_project::OWN, &format!("{name}~{k}"))))
}

/// A creature's meshes from afar, and its size: the longest of its three.
pub struct Afar {
    pub size: f32,
    pub meshes: [DrawList; LEVELS.len()],
}

/// `at`: where each bone is as it rests, in the units of the mesh.
pub fn of(mesh: &DrawList, at: &[Vec3]) -> Afar {
    let place = |v: &Vertex| at.get(v.bone as usize).copied().unwrap_or_default() + v.pos;
    let all = || mesh.batches.iter().flat_map(|b| &b.vertices).map(place);
    let (low, high) = all().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let size = (high - low).max_element().max(0.0);
    Afar { size, meshes: LEVELS.map(|l| lighter(mesh, size / l.cells, l.pictures)) }
}

type Cell = (u16, [i32; 3]);

fn lighter(mesh: &DrawList, cell: f32, pictures: bool) -> DrawList {
    let of = |v: &Vertex| -> Cell { (v.bone, (v.pos / cell).floor().as_ivec3().to_array()) };
    let mut sums: HashMap<Cell, (Vec3, f32)> = HashMap::new();
    for v in mesh.batches.iter().flat_map(|b| &b.vertices) {
        let s = sums.entry(of(v)).or_default();
        *s = (s.0 + v.pos, s.1 + 1.0);
    }
    // One that's there, the nearest to the middle of them all: a middle would lie inside what's round.
    let mut best: HashMap<Cell, (f32, Vec3)> = HashMap::new();
    for v in mesh.batches.iter().flat_map(|b| &b.vertices) {
        let k = of(v);
        let far = v.pos.distance_squared(sums[&k].0 / sums[&k].1);
        let b = best.entry(k).or_insert((far, v.pos));
        if far < b.0 {
            *b = (far, v.pos);
        }
    }
    let mut out = DrawList::default();
    let mut batches: Vec<Batch> = Vec::new();
    let white = TextureImage { image: eng_gfx::texture::DecodedImage { width: 1, height: 1, rgba: vec![255; 4] }, fmt: 0, siz: 3, hash: 1, source_segments: 0, source_addr: None };
    for b in &mesh.batches {
        let from = &mesh.materials[b.material];
        let picture = from.textures[0].map(|s| &mesh.textures[s.image]);
        let mut m = from.clone();
        if let Some(s) = &mut m.textures[0] {
            let p = if pictures { &mesh.textures[s.image] } else { &white };
            s.image = out.intern_texture(p.hash, || p.clone());
        }
        let cut = if let BlendMode::Cutout(t) = m.blend { t } else { 0 };
        if !pictures {
            (m.blend, m.cull) = (BlendMode::Opaque, if m.cull == CullMode::Back && cut == 0 { CullMode::Back } else { CullMode::None });
        }
        let material = out.intern_material(m);
        let k = batches.iter().position(|b| b.material == material).unwrap_or_else(|| {
            batches.push(Batch { material, vertices: Vec::new(), sources: Vec::new() });
            batches.len() - 1
        });
        for t in b.vertices.as_chunks::<3>().0 {
            let cells = [of(&t[0]), of(&t[1]), of(&t[2])];
            let [p, q, r] = cells.map(|c| best[&c].1);
            let flat = cells[0] == cells[1] || cells[1] == cells[2] || cells[0] == cells[2];
            // (corners of one bone can be told to lie on a line; those of several may only do so at rest)
            if flat || (t.iter().all(|v| v.bone == t[0].bone) && (q - p).cross(r - p).length_squared() < 1e-6) {
                continue;
            }
            let mut to = [(0, p), (1, q), (2, r)].map(|(i, pos)| Vertex { pos, ..t[i].clone() });
            if let Some(p) = picture.filter(|_| !pictures) {
                let of = seen(t, p, cell);
                if of.iter().all(|c| c[3] < cut) {
                    continue;
                }
                for (v, c) in to.iter_mut().zip(of) {
                    for (v, c) in v.color.iter_mut().zip(c).take(3) {
                        *v = (*v as u32 * c as u32 / 255) as u8;
                    }
                    v.uv = [Vec2::splat(0.5); 2];
                }
            }
            batches[k].vertices.extend(to);
        }
    }
    batches.retain(|b| !b.vertices.is_empty());
    out.stats.triangles = batches.iter().map(|b| b.vertices.len() / 3).sum();
    out.batches = batches;
    out
}

/// What a triangle's picture has round each of its corners, half a cell each way, averaged as light.
fn seen(t: &[Vertex; 3], p: &TextureImage, cell: f32) -> [[u8; 4]; 3] {
    const STEPS: i32 = 2;
    let (w, h) = (p.image.width as f32, p.image.height as f32);
    let size = Vec2::new(w, h);
    // how much of the picture a unit is, and never more than to the triangle's middle and a bit: past
    // its edge lies something else's part of the picture
    let long = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (t[a].pos.distance(t[b].pos), ((t[a].uv[0] - t[b].uv[0]) * size).length())).into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default();
    let reach = if long.0 > 0.0 { (long.1 / long.0 * cell * 0.5).min(24.0) } else { 0.0 };
    let middle = (t[0].uv[0] + t[1].uv[0] + t[2].uv[0]) / 3.0;
    [0, 1, 2].map(|i| {
        // a step in from the corner, which lies on the piece's edge as often as not
        let at = (t[i].uv[0] * 0.75 + middle * 0.25) * size;
        let (mut sum, mut much, mut alpha) = ([0.0f32; 3], 0.0f32, 0.0f32);
        for y in -STEPS..=STEPS {
            for x in -STEPS..=STEPS {
                let q = at + Vec2::new(x as f32, y as f32) * (reach / STEPS as f32);
                let (x, y) = (q.x.floor().rem_euclid(w) as usize, q.y.floor().rem_euclid(h) as usize);
                let k = (y.min(p.image.height as usize - 1) * p.image.width as usize + x.min(p.image.width as usize - 1)) * 4;
                let c = &p.image.rgba[k..k + 4];
                let a = c[3] as f32 / 255.0;
                alpha += a;
                // black throughout is what lies between the pieces
                let a = if c[..3] == [0; 3] { a * 1e-3 } else { a } + 1e-6;
                much += a;
                for (s, c) in sum.iter_mut().zip(c) {
                    *s += (*c as f32 / 255.0).powi(2) * a;
                }
            }
        }
        let n = ((2 * STEPS + 1) * (2 * STEPS + 1)) as f32;
        let [r, g, b] = sum.map(|s| ((s / much).sqrt() * 255.0).round() as u8);
        [r, g, b, (alpha / n * 255.0).round() as u8]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use eng_gfx::texture::{DecodedImage, WrapMode};

    /// A ball of two bones, its upper half red and its lower half blue, `n` round.
    fn ball(n: usize) -> DrawList {
        let mut d = DrawList::default();
        let rgba = [[200u8, 0, 0, 255], [0, 0, 200, 255]].iter().flat_map(|c| c.repeat(8)).collect();
        d.intern_texture(9, || TextureImage { image: DecodedImage { width: 4, height: 4, rgba }, fmt: 0, siz: 3, hash: 9, source_segments: 0, source_addr: None });
        let m = d.intern_material(crate::place_model::material(0, None, WrapMode::Clamp, WrapMode::Clamp, BlendMode::Opaque, CullMode::Back, false));
        let v = |i: usize, j: usize| {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, j as f32 / n as f32 * std::f32::consts::PI);
            let p = Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
            Vertex { bone: (p.y < 0.0) as u16, pos: p * 1000.0, normal: p, color: [255; 4], uv: [Vec2::new(0.5, if j * 2 < n { 0.2 } else { 0.8 }); 2] }
        };
        let faces = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).flat_map(|(i, j)| [(i, j), (i + 1, j), (i + 1, j + 1), (i, j), (i + 1, j + 1), (i, j + 1)]);
        d.batches.push(Batch { material: m, vertices: faces.map(|(i, j)| v(i, j)).collect(), sources: Vec::new() });
        d
    }

    #[test]
    fn a_ball_from_afar_is_a_lighter_ball_of_the_same_size() {
        let whole = ball(300);
        let a = of(&whole, &[Vec3::ZERO; 2]);
        assert!((a.size - 2000.0).abs() < 2.0);
        let n = a.meshes.each_ref().map(|m| m.triangle_count());
        assert!(n[0] < whole.triangle_count() / 2 && n[1] < n[0] / 2 && n[1] > 2000, "{n:?} of {}", whole.triangle_count());
        // how much of its surface there is, and how much of that looks outwards (below 0: inwards)
        let surface = |m: &DrawList| {
            m.batches[0].vertices.as_chunks::<3>().0.iter().fold((0.0, 0.0), |(all, out), t| {
                let n = (t[1].pos - t[0].pos).cross(t[2].pos - t[0].pos);
                (all + n.length(), out + n.dot((t[0].pos + t[1].pos + t[2].pos).normalize_or_zero()))
            })
        };
        let (was, faced) = surface(&whole);
        for m in &a.meshes {
            // still where it was, as large, and looking the same way
            assert!(m.batches[0].vertices.iter().all(|v| (v.pos.length() - 1000.0).abs() < 1.0));
            let (all, out) = surface(m);
            assert!((all / was - 1.0).abs() < 0.03 && out / all * faced.signum() > 0.98, "{} of the surface, {} of it outwards", all / was, out / all);
        }
        // and the last has the picture's colours without the picture
        let last = &a.meshes[1];
        assert_eq!((last.batches.len(), last.textures.len(), last.textures[0].image.rgba.len()), (1, 1, 4));
        for t in last.batches[0].vertices.as_chunks::<3>().0.iter().filter(|t| t.iter().all(|v| v.pos.y.abs() > 200.0)) {
            assert!(t.iter().all(|v| v.color == if v.pos.y > 0.0 { [200, 0, 0, 255] } else { [0, 0, 200, 255] }), "{t:?}");
        }
    }
}
