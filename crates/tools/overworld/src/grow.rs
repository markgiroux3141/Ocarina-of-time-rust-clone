//! Taking a wall's texture apart (docs/engine/TEXTURES.md). The original's cliffs are three things in
//! one picture: an edge of grass, rock, and a foot. From one come a *body*, which repeats both ways at
//! one grain however tall the wall is, and strips for the *edge* and the *foot*, cut out along where
//! they look most like the rock, so they lie on any wall.
//!
//! Every texel is one of the original's, so the colours are too.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

/// A picture: w, h, RGBA8 rows from the top.
pub type Picture = (u32, u32, Vec<u8>);

/// A body's side in texels: the most the console holds in one texture.
pub const SIDE: usize = 64;

type Rgb = [f32; 3];

fn far(a: Rgb, b: Rgb) -> f32 {
    (0..3).map(|c| (a[c] - b[c]) * (a[c] - b[c])).sum()
}

fn mean(p: impl Iterator<Item = Rgb>) -> Rgb {
    let (mut s, mut n) = ([0.0; 3], 0.0f32);
    for x in p {
        (0..3).for_each(|c| s[c] += x[c]);
        n += 1.0;
    }
    s.map(|v| v / n.max(1.0))
}

fn rgb(p: &Picture, x: usize, y: usize) -> Rgb {
    let i = (y * p.0 as usize + x) * 4;
    [0, 1, 2].map(|c| p.2[i + c] as f32)
}

/// The cheapest way through `cost` from its first line to its last, a step to either side at most:
/// where it is on each line. `round`: it ends where it began.
fn seam(cost: &[Vec<f32>], round: bool) -> Vec<usize> {
    let n = cost[0].len();
    let run = |from: Option<usize>| {
        let mut best = vec![cost[0].iter().enumerate().map(|(i, &c)| if from.is_none_or(|f| f == i) { c } else { 1e12 }).collect::<Vec<f32>>()];
        for line in &cost[1..] {
            let last = best.last().unwrap();
            best.push((0..n).map(|i| line[i] + last[i.saturating_sub(1)..(i + 2).min(n)].iter().fold(f32::MAX, |a, &b| a.min(b))).collect());
        }
        let end = |i: usize| from.is_none_or(|f| f.abs_diff(i) <= 1);
        let last = best.last().unwrap();
        let mut at = (0..n).filter(|&i| end(i)).min_by(|&a, &b| last[a].total_cmp(&last[b])).unwrap();
        let total = last[at];
        let mut way = vec![at];
        for line in best.iter().rev().skip(1) {
            at = (at.saturating_sub(1)..(at + 2).min(n)).min_by(|&a, &b| line[a].total_cmp(&line[b])).unwrap();
            way.push(at);
        }
        way.reverse();
        (total, way)
    };
    if round { (0..n).map(|i| run(Some(i))).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1 } else { run(None).1 }
}

/// Rows r0 to r1 of `src`, grown to a `SIDE` square that repeats both ways: patches of it laid over
/// one another where they agree, each cut along the way that shows least (Efros and Freeman's image
/// quilting, on a torus). For rock, bark, moss and grass; a wall laid in courses wants `laid`.
pub fn body(src: &Picture, r0: usize, r1: usize) -> Picture {
    grown(src, r0, r1, None)
}

/// The same of a picture that repeats every `of`: no patch goes on as the ones beside it do there, or
/// what's grown would be the same repeat again.
pub fn ground(src: &Picture, of: [usize; 2]) -> Picture {
    grown(src, 0, src.1 as usize, Some(of))
}

fn grown(src: &Picture, r0: usize, r1: usize, of: Option<[usize; 2]>) -> Picture {
    static MADE: OnceLock<Mutex<HashMap<u64, Arc<Picture>>>> = OnceLock::new();
    let mut h = DefaultHasher::new();
    (src, r0, r1, of).hash(&mut h);
    let key = h.finish();
    let made = MADE.get_or_init(Default::default);
    if let Some(p) = made.lock().unwrap().get(&key) {
        return (**p).clone();
    }
    // the best of a few: one unlucky patch shows on every repeat
    let tries: Vec<(f32, Picture)> = std::thread::scope(|s| {
        let all: Vec<_> = (1..=4).map(|seed| s.spawn(move || quilt(src, r0, r1, of, seed))).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let best = tries.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
    made.lock().unwrap().insert(key, Arc::new(best.clone()));
    best
}

/// `body` by one seed, and how badly its worst patch fits.
fn quilt(src: &Picture, r0: usize, r1: usize, of: Option<[usize; 2]>, seed: u64) -> (f32, Picture) {
    let (w, rows) = (src.0 as usize, r1 - r0);
    let size = 18.min(rows);
    let lap = (size * 2 / 5).max(1);
    let px: Vec<Rgb> = (r0..r1).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| rgb(src, x, y)).collect();
    let from = |x: usize, y: usize| px[y * w + x % w];
    let whole = mean(px.iter().copied());
    // every patch there is to take, and how unlike the rest of the rock it is: a dark band under the
    // grass would come back as blotches
    let patches: Vec<(usize, usize, f32)> = (0..=rows - size)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| (x, y, far(whole, mean((0..size * size).map(|i| from(x + i % size, y + i / size))))))
        .collect();
    let mut out: Vec<Option<Rgb>> = vec![None; SIDE * SIDE];
    let mut rng = seed;
    let mut next = || {
        rng = rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut worst = 0.0f32;
    let step = size - lap;
    let mut laid: Vec<([usize; 2], [usize; 2])> = vec![];
    for y in (0..SIDE).step_by(step) {
        for x in (0..SIDE).step_by(step) {
            let at = |i: usize, j: usize| ((y + j) % SIDE) * SIDE + (x + i) % SIDE;
            let under: Vec<(usize, usize, Rgb)> = (0..size * size).filter_map(|k| Some((k % size, k / size, out[at(k % size, k / size)]?))).collect();
            let fit: Vec<f32> = patches.iter().map(|&(px, py, odd)| under.iter().map(|&(i, j, c)| far(c, from(px + i, py + j))).sum::<f32>() / under.len().max(1) as f32 + 0.5 * odd).collect();
            // where in the repeat a patch would have to be to go on as one beside it does
            let same = |k: usize| of.is_some_and(|of| laid.iter().any(|&(at, from)| {
                let by = [x, y].iter().zip(at).map(|(&a, b)| (a as i64 - b as i64 + SIDE as i64 / 2).rem_euclid(SIDE as i64) - SIDE as i64 / 2).collect::<Vec<_>>();
                let to = [patches[k].0, patches[k].1];
                (0..2).all(|i| (by[i].unsigned_abs() as usize) < 2 * size) && (0..2).all(|i| {
                    let n = of[i] as i64;
                    let off = (to[i] as i64 - from[i] as i64 - by[i]).rem_euclid(n);
                    off.min(n - off) < 4
                })
            }));
            let fit: Vec<f32> = fit.into_iter().enumerate().map(|(k, f)| if same(k) { f32::MAX } else { f }).collect();
            let least = fit.iter().fold(f32::MAX, |a, &b| a.min(b));
            worst = worst.max(least);
            let good: Vec<usize> = (0..fit.len()).filter(|&k| fit[k] <= least * 1.1 + 1e-3).collect();
            let (px, py, _) = patches[good[(next() % good.len() as u64) as usize]];
            laid.push(([x, y], [px, py]));
            let old: Vec<Option<Rgb>> = (0..size * size).map(|k| out[at(k % size, k / size)]).collect();
            let gap = |i: usize, j: usize| old[j * size + i].map_or(0.0, |c| far(c, from(px + i, py + j)));
            let mut take = vec![true; size * size];
            // a cut through the overlap on each side that has one
            for side in 0..4 {
                // k along the side, d in from it
                let cell = |k: usize, d: usize| match side {
                    0 => (d, k),
                    1 => (k, d),
                    2 => (size - 1 - d, k),
                    _ => (k, size - 1 - d),
                };
                let there = (0..size * lap).filter(|n| old[{ let (i, j) = cell(n / lap, n % lap); j * size + i }].is_some()).count();
                if there * 10 < size * lap * 9 {
                    continue;
                }
                let cost: Vec<Vec<f32>> = (0..size).map(|k| (0..lap).map(|d| { let (i, j) = cell(k, d); gap(i, j) }).collect()).collect();
                for (k, &cut) in seam(&cost, false).iter().enumerate() {
                    for d in 0..cut {
                        let (i, j) = cell(k, d);
                        take[j * size + i] = false;
                    }
                }
            }
            for k in 0..size * size {
                if take[k] || old[k].is_none() {
                    out[at(k % size, k / size)] = Some(from(px + k % size, py + k / size));
                }
            }
        }
    }
    let bytes = out.iter().flat_map(|c| { let c = c.unwrap_or(whole).map(|v| v as u8); [c[0], c[1], c[2], 255] }).collect();
    (worst, (SIDE as u32, SIDE as u32, bytes))
}

/// `n` rows of `src` from row `r0`, made to follow on from themselves: for walls laid in courses, where
/// `n` is a whole number of them. The rows after them are laid over the first, cut where it shows least.
pub fn laid(src: &Picture, r0: usize, n: usize) -> Picture {
    let w = src.0 as usize;
    let last = src.1 as usize;
    let lap = (last.saturating_sub(r0 + n)).min(n / 3).min(8);
    let mut out: Vec<Rgb> = (0..n).flat_map(|y| (0..w).map(move |x| (x, r0 + y))).map(|(x, y)| rgb(src, x, y)).collect();
    if lap > 1 {
        let after = |x: usize, y: usize| rgb(src, x, r0 + n + y);
        let cost: Vec<Vec<f32>> = (0..w).map(|x| (0..lap).map(|y| far(after(x, y), out[y * w + x])).collect()).collect();
        for (x, &cut) in seam(&cost, true).iter().enumerate() {
            for y in 0..cut {
                out[y * w + x] = after(x, y);
            }
        }
    }
    (src.0, n as u32, out.iter().flat_map(|c| [c[0] as u8, c[1] as u8, c[2] as u8, 255]).collect())
}

/// The edge of `src`: its first `n` rows (its last, for a `foot`), cut out along where they look most like
/// the rock beyond them. The first `cap` always stay: they're the grass.
pub fn strip(src: &Picture, cap: usize, n: usize, foot: bool) -> Picture {
    let (w, h) = (src.0 as usize, src.1 as usize);
    let row = |d: usize| if foot { h - 1 - d } else { d };
    let rock = mean((n..h.saturating_sub(n).max(n + 1).min(h)).flat_map(|d| (0..w).map(move |x| (x, d))).map(|(x, d)| rgb(src, x, row(d))));
    let from = cap.saturating_sub(1);
    // along the wall, each column's rows below the grass; a little dearer the further in
    let cost: Vec<Vec<f32>> = (0..w).map(|x| (from..n).map(|d| far(rock, rgb(src, x, row(d))) + 40.0 * (d - from) as f32).collect()).collect();
    let cut = seam(&cost, true);
    let mut px = vec![0; w * n * 4];
    for d in 0..n {
        for (x, &cut) in cut.iter().enumerate() {
            let (i, y) = ((row(d) * w + x) * 4, if foot { n - 1 - d } else { d });
            let to = (y * w + x) * 4;
            px[to..to + 4].copy_from_slice(&src.2[i..i + 4]);
            if d >= from + cut {
                px[to + 3] = 0;
            }
        }
    }
    (src.0, n as u32, px)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 32 x 64: a green edge 8 rows deep, a darker band to row 14, grey rock, a pale foot of 6.
    fn cliff() -> Picture {
        let px = (0..64u32).flat_map(|y| (0..32u32).map(move |x| (x, y))).flat_map(|(x, y)| {
            let n = ((x * 7 + y * 13) ^ (x * y)) as u8 % 24;
            match y {
                0..8 => [20, 150 + n, 20, 255],
                8..14 => [50 + n, 50 + n, 50 + n, 255],
                58.. => [220, 230, 180 + n, 255],
                _ => [110 + n, 105 + n, 100 + n, 255],
            }
        });
        (32, 64, px.collect())
    }

    #[test]
    fn a_body_is_rock_alone_and_repeats() {
        let (w, h, px) = body(&cliff(), 8, 58);
        assert_eq!((w, h), (64, 64));
        assert!(px.chunks(4).all(|c| c[1].abs_diff(c[0]) < 10 && c[0] < 140 && c[3] == 255), "no grass and no foot");
        // the dark band is a tenth of the rows it's grown from, and is left out as unlike the rest
        assert!(px.chunks(4).filter(|c| c[0] < 80).count() < 64 * 64 / 20);
        assert_eq!(body(&cliff(), 8, 58).2, px, "the same every time");
    }

    #[test]
    fn strips_keep_the_grass_and_stop_at_the_rock() {
        let c = cliff();
        let (w, h, px) = strip(&c, 8, 20, false);
        assert_eq!((w, h), (32, 20));
        let a = |x: usize, y: usize| px[(y * 32 + x) * 4 + 3];
        for x in 0..32 {
            assert_eq!(a(x, 0), 255);
            assert_eq!(a(x, 7), 255, "the grass is whole");
            assert_eq!(a(x, 13), 255, "and its shadow, which isn't the rock's colour");
            assert_eq!(a(x, 19), 0);
        }
        let (_, h, px) = strip(&c, 6, 18, true);
        assert_eq!(h, 18);
        assert!((0..32).all(|x| px[(17 * 32 + x) * 4 + 3] == 255 && px[x * 4 + 3] == 0), "the foot, the right way up");
    }

    #[test]
    fn courses_follow_on_from_themselves() {
        // courses of 8 rows, a dark joint first
        let px: Vec<u8> = (0..40u32).flat_map(|y| (0..16u32).map(move |x| (x, y))).flat_map(|(_, y)| if y % 8 == 0 { [10, 10, 10, 255] } else { [120, 110, 100, 255] }).collect();
        let (w, h, out) = laid(&(16, 40, px), 4, 24);
        assert_eq!((w, h), (16, 24));
        let dark: Vec<usize> = (0..24).filter(|&y| out[y * 16 * 4] == 10).collect();
        assert_eq!(dark, [4, 12, 20], "a joint every 8 rows, across the repeat too");
    }
}
