//! Smaller copies of a world's own pictures for where they're seen from afar (mipmaps), so that they
//! don't glitter as the camera moves. The original has none and its pictures (`eng_gfx::G_AFAR` not
//! set) never get any.
//!
//! - They're averaged as light, not as numbers: a rock keeps its brightness as it goes away.
//! - Large pictures are many pieces side by side, clamped at their edges. Those stop after
//!   `PIECES` halvings, before pieces run into each other, and what's wholly black between them counts
//!   for nothing.
//! - What's cut out keeps as much of itself as it had: averaged alone, leaves and railings thin away.

use std::sync::Mutex;

use eng_gfx::texture::WrapMode;
use eng_gfx::{BlendMode, DrawList, G_AFAR};

/// Halvings of a picture that doesn't repeat.
const PIECES: u32 = 3;

/// How a picture is used, for its smaller copies.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Use {
    repeats: bool,
    /// The alpha it's cut out at.
    cut: Option<u8>,
}

/// How each of a mesh's pictures is used; `None` for one that stays as it is.
fn uses(draw: &DrawList) -> Vec<Option<Use>> {
    let mut o: Vec<Option<Use>> = vec![None; draw.textures.len()];
    for m in draw.materials.iter().filter(|m| m.geometry_mode & G_AFAR != 0) {
        for s in m.textures.iter().flatten() {
            let repeats = s.wrap_s != WrapMode::Clamp && s.wrap_t != WrapMode::Clamp;
            let cut = if let BlendMode::Cutout(t) = m.blend { Some(t) } else { None };
            let u = o[s.image].get_or_insert(Use { repeats, cut });
            u.repeats &= repeats;
            u.cut = u.cut.or(cut);
        }
    }
    o
}

/// A smaller copy: width, height and pixels.
pub(crate) type Copy = (u32, u32, Vec<u8>);

/// The smaller copies of all a mesh's pictures. A place has a dozen of 2048 x 2048, a tenth of a second
/// each, so they're shared out among the processor's cores.
pub(crate) fn all(draw: &DrawList) -> Vec<Vec<Copy>> {
    let mut left: Vec<(usize, Use)> = uses(draw).into_iter().enumerate().filter_map(|(i, u)| Some((i, u?))).collect();
    // the largest last, which is taken first
    left.sort_by_key(|&(i, _)| draw.textures[i].image.rgba.len());
    let helpers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8)).min(left.len());
    let (left, o) = (Mutex::new(left), Mutex::new(vec![Vec::new(); draw.textures.len()]));
    std::thread::scope(|s| {
        for _ in 0..helpers {
            s.spawn(|| {
                loop {
                    let next = left.lock().unwrap().pop();
                    let Some((i, u)) = next else { break };
                    let p = &draw.textures[i].image;
                    let copies = smaller(p.width, p.height, &p.rgba, u);
                    o.lock().unwrap()[i] = copies;
                }
            });
        }
    });
    o.into_inner().unwrap()
}

struct Picture {
    w: usize,
    h: usize,
    /// Light (the numbers squared) times how much it counts, then that, then the alpha.
    at: Vec<[f32; 5]>,
}

/// The copies after the picture itself, each half as wide and high.
fn smaller(w: u32, h: u32, rgba: &[u8], u: Use) -> Vec<Copy> {
    let levels = w.max(h).max(1).ilog2().min(if u.repeats { u32::MAX } else { PIECES });
    let light: [f32; 256] = std::array::from_fn(|i| (i as f32 / 255.0).powi(2));
    let first = |p: &[u8]| {
        let a = p[3] as f32 / 255.0;
        let hole = !u.repeats && p[..3] == [0, 0, 0];
        // never nothing at all, so that what's black or see-through throughout stays so
        let much = if hole { 1e-6 } else { a.max(1e-6) };
        [light[p[0] as usize] * much, light[p[1] as usize] * much, light[p[2] as usize] * much, much, a]
    };
    let mut p = Picture { w: w as usize, h: h as usize, at: rgba.chunks_exact(4).map(first).collect() };
    let covers = |p: &Picture, cut: f32| p.at.iter().filter(|x| x[4] >= cut).count() as f32 / p.at.len() as f32;
    let had = u.cut.map(|c| (c as f32 / 255.0, covers(&p, c as f32 / 255.0)));
    (0..levels)
        .map(|_| {
            p = halved(&p);
            let more = had.map_or(1.0, |(cut, had)| {
                // the alpha that as much lies above as was there before; it becomes the one it's cut at
                let mut a: Vec<f32> = p.at.iter().map(|x| x[4]).collect();
                a.sort_by(|x, y| y.total_cmp(x));
                let k = (had * a.len() as f32).round() as usize;
                if k == 0 { 1.0 } else { cut / a[k.min(a.len()) - 1].max(1e-3) }
            });
            let of = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            let out = p.at.iter().flat_map(|x| [of((x[0] / x[3]).sqrt()), of((x[1] / x[3]).sqrt()), of((x[2] / x[3]).sqrt()), of(x[4] * more)]).collect();
            (p.w as u32, p.h as u32, out)
        })
        .collect()
}

/// Which of the larger ones each of the smaller lies over, and by how much. (Three where the larger
/// number is odd.)
fn over(large: usize, small: usize) -> Vec<Vec<(usize, f32)>> {
    let k = large as f32 / small as f32;
    (0..small)
        .map(|i| {
            let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
            (a as usize..large.min(b.ceil() as usize)).map(|j| (j, (b.min(j as f32 + 1.0) - a.max(j as f32)) / k)).filter(|x| x.1 > 1e-4).collect()
        })
        .collect()
}

fn halved(p: &Picture) -> Picture {
    let (w, h) = ((p.w / 2).max(1), (p.h / 2).max(1));
    let (across, down) = (over(p.w, w), over(p.h, h));
    let mut at = Vec::with_capacity(w * h);
    for rows in &down {
        for columns in &across {
            let mut sum = [0.0f32; 5];
            for &(y, ky) in rows {
                for &(x, kx) in columns {
                    let from = &p.at[y * p.w + x];
                    for (s, f) in sum.iter_mut().zip(from) {
                        *s += f * kx * ky;
                    }
                }
            }
            at.push(sum);
        }
    }
    Picture { w, h, at }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Use = Use { repeats: true, cut: None };

    #[test]
    fn a_picture_halves_down_to_one_pixel_and_keeps_its_light() {
        // half black, half white: as much light as the grey of 180, not of 128
        let checks: Vec<u8> = (0..12 * 6).flat_map(|i| if (i % 12 + i / 12) % 2 == 0 { [255, 255, 255, 255] } else { [0, 0, 0, 255] }).collect();
        let o = smaller(12, 6, &checks, PLAIN);
        assert_eq!(o.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>(), [(6, 3), (3, 1), (1, 1)]);
        assert!(o.iter().all(|x| x.2.len() == (x.0 * x.1 * 4) as usize && x.2.chunks(4).all(|p| p == [180, 180, 180, 255])));
    }

    #[test]
    fn what_lies_between_pieces_doesnt_darken_them() {
        let half: Vec<u8> = (0..16 * 16).flat_map(|i| if i % 16 < 5 { [90, 60, 30, 255] } else { [0, 0, 0, 255] }).collect();
        let o = smaller(16, 16, &half, Use { repeats: false, cut: None });
        assert_eq!(o.len(), PIECES as usize);
        assert_eq!(o[1].2[4..8], [90, 60, 30, 255]);
        assert_eq!(o[1].2[8..12], [0, 0, 0, 255]);
    }

    #[test]
    fn what_is_cut_out_keeps_as_much_of_itself() {
        // bars one wide in every four: averaged alone they'd be gone at once
        let bars: Vec<u8> = (0..64 * 64).flat_map(|i| [200, 100, 50, if i % 4 == 0 { 255 } else { 0 }]).collect();
        for (w, h, p) in smaller(64, 64, &bars, Use { repeats: true, cut: Some(128) }).into_iter().take(1) {
            let share = p.chunks(4).filter(|x| x[3] >= 128).count() as f32 / (w * h) as f32;
            assert!((0.2..=0.51).contains(&share), "{share}");
            assert!(p.chunks(4).filter(|x| x[3] >= 128).all(|x| x[..3] == [200, 100, 50]));
        }
    }
}
