//! One texture in another's colours (docs/engine/TEXTURES.md, 4): the drawing stays, and its colours are
//! moved as a whole onto the other's, so what was light, dark or greener than the rest still is.
//!
//! The map is the straight one between two spreads of colour that moves them least (Monge and
//! Kantorovich's), in Oklab, where equal steps look equal.

use crate::grow::Picture;

type M3 = [[f64; 3]; 3];

/// How little a colour may vary before it's taken for noise, so that nothing grey bursts into colour.
const LEAST: f64 = 4e-5;

fn to_lab(c: [u8; 3]) -> [f64; 3] {
    let l = c.map(|v| { let v = v as f64 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } });
    let m = [[0.4122214708, 0.5363325363, 0.0514459929], [0.2119034982, 0.6806995451, 0.1073969566], [0.0883024619, 0.2817188376, 0.6299787005]];
    let q = m.map(|r| (r[0] * l[0] + r[1] * l[1] + r[2] * l[2]).cbrt());
    [[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]].map(|r| r[0] * q[0] + r[1] * q[1] + r[2] * q[2])
}

fn from_lab(c: [f64; 3]) -> [u8; 3] {
    let q = [[1.0, 0.3963377774, 0.2158037573], [1.0, -0.1055613458, -0.0638541728], [1.0, -0.0894841775, -1.2914855480]].map(|r: [f64; 3]| (r[0] * c[0] + r[1] * c[1] + r[2] * c[2]).powi(3));
    [[4.0767416621, -3.3077115913, 0.2309699292], [-1.2684380046, 2.6097574011, -0.3413193965], [-0.0041960863, -0.7034186147, 1.7076147010]].map(|r| {
        let v = (r[0] * q[0] + r[1] * q[1] + r[2] * q[2]).clamp(0.0, 1.0);
        let v = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        // the console's colours have five bits each
        let v = (v * 31.0).round() as u8;
        v << 3 | v >> 2
    })
}

fn mul(a: M3, b: M3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// `f` of a symmetric matrix: of what it stretches by, along the ways it does (Jacobi's rotations).
fn of(m: M3, f: impl Fn(f64) -> f64) -> M3 {
    let (mut a, mut v) = (m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    for _ in 0..12 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q].abs() < 1e-15 {
                continue;
            }
            let t = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
            let (s, c) = t.sin_cos();
            let mut r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            (r[p][p], r[q][q], r[p][q], r[q][p]) = (c, c, s, -s);
            let back = std::array::from_fn(|i| std::array::from_fn(|j| r[j][i]));
            a = mul(mul(back, a), r);
            v = mul(v, r);
        }
    }
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| v[i][k] * f(a[k][k].max(0.0)) * v[j][k]).sum()))
}

/// The middle of a picture's colours, and how they're spread about it. What's cut out doesn't count.
fn spread(p: &Picture) -> Option<([f64; 3], M3)> {
    let c: Vec<[f64; 3]> = p.2.chunks_exact(4).filter(|c| c[3] > 127).map(|c| to_lab([c[0], c[1], c[2]])).collect();
    let n = c.len() as f64;
    let mid: [f64; 3] = std::array::from_fn(|k| c.iter().map(|c| c[k]).sum::<f64>() / n);
    let m = std::array::from_fn(|i| std::array::from_fn(|j| c.iter().map(|c| (c[i] - mid[i]) * (c[j] - mid[j])).sum::<f64>() / n + if i == j { LEAST } else { 0.0 }));
    (!c.is_empty()).then_some((mid, m))
}

/// `src` in the colours of `like`.
pub fn recolour(src: &Picture, like: &Picture) -> Picture {
    let (Some((m0, a)), Some((m1, mut b))) = (spread(src), spread(like)) else { return src.clone() };
    // how light and dark it goes is half the drawing's own: a dull texture's colours don't dull it
    let k = (a[0][0] / b[0][0]).powf(0.25).clamp(0.5, 2.0);
    for i in 0..3 {
        b[0][i] *= k;
        b[i][0] *= k;
    }
    let (root, over) = (of(a, f64::sqrt), of(a, |x| 1.0 / x.sqrt()));
    let t = mul(mul(over, of(mul(mul(root, b), root), f64::sqrt)), over);
    let px = src.2.chunks_exact(4).flat_map(|c| {
        let l = to_lab([c[0], c[1], c[2]]);
        let d = [0, 1, 2].map(|k| l[k] - m0[k]);
        let [r, g, b] = from_lab(std::array::from_fn(|i| m1[i] + (0..3).map(|j| t[i][j] * d[j]).sum::<f64>()));
        [r, g, b, c[3]]
    });
    (src.0, src.1, px.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(of: impl Fn(usize) -> [u8; 3]) -> Picture {
        (16, 16, (0..256).flat_map(|i| { let c = of(i); [c[0], c[1], c[2], 255] }).collect())
    }

    #[test]
    fn a_drawing_keeps_its_lights_and_darks_in_anothers_colours() {
        let grey = picture(|i| [(60 + i / 2) as u8; 3]);
        let red = picture(|i| [(100 + (i * 37 % 256) / 3) as u8, 40, 20]);
        let out = recolour(&grey, &red);
        let (m, _) = spread(&out).unwrap();
        let (want, _) = spread(&red).unwrap();
        assert!((0..3).all(|k| (m[k] - want[k]).abs() < 0.02), "{m:?} for {want:?}");
        // lighter is still lighter, and it's red all over
        let at = |i: usize| &out.2[i * 4..i * 4 + 3];
        assert!(at(255)[0] > at(128)[0] && at(128)[0] > at(0)[0]);
        assert!((0..256).all(|i| at(i)[0] > at(i)[2] + 20));
        // into its own it's as it was, but for the console's steps
        let same = recolour(&red, &red);
        assert!(same.2.iter().zip(&red.2).all(|(a, b)| a.abs_diff(*b) <= 6));
    }

    #[test]
    fn whats_cut_out_stays_so() {
        let mut p = picture(|_| [90, 120, 60]);
        p.2[3] = 0;
        let out = recolour(&p, &picture(|i| [i as u8, 10, 10]));
        assert_eq!((out.2[3], out.2[7]), (0, 255));
    }
}
