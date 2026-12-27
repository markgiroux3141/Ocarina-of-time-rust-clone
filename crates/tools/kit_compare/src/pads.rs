//! The pad input both sides run: scripted moves, and long random play from a seed.

use eng_input::pad::{BTN_A, BTN_B, BTN_CDOWN, BTN_CLEFT, BTN_CRIGHT, BTN_CUP, BTN_R, BTN_START, BTN_Z, PadState};
use glam::Vec3;

/// A scripted move on the test course: its name, where Link starts, and the pad.
pub struct Move {
    pub name: &'static str,
    pub start: Option<(Vec3, i16)>,
    /// `u40,n5,zd12`: each step its held letters and how many updates. u d l r the stick's ways
    /// (w: half), z a b s (R) the buttons, x c v C-Left, C-Down and C-Right, n nothing.
    pub pad: &'static str,
}

const fn at(x: f32, y: f32, z: f32, yaw: i32) -> Option<(Vec3, i16)> {
    Some((Vec3::new(x, y, z), yaw as i16))
}

/// The moves of the first slice (docs/engine/ARCHITECTURE.md, section 8) on `oot_game::course`.
pub const MOVES: &[Move] = &[
    Move { name: "idle", start: None, pad: "n400" },
    Move { name: "run-roll", start: at(-300.0, 0.0, 800.0, -0x8000), pad: "n6,u40,ua1,u14,n20" },
    Move { name: "ledge-jump", start: at(-700.0, 150.0, -700.0, 0x4000), pad: "n4,u26,n30" },
    Move { name: "pit", start: at(600.0, 0.0, -300.0, -0x8000), pad: "u14,n80" },
    Move { name: "stairs", start: at(150.0, 0.0, -300.0, -0x8000), pad: "u50,n10" },
    Move { name: "walls", start: at(-300.0, 0.0, 600.0, -0x8000), pad: "u60,ul30,ur30" },
    Move { name: "turn", start: at(-300.0, 0.0, 900.0, -0x8000), pad: "wl12,r12,d16,n10" },
    Move { name: "climb-50", start: at(560.0, 0.0, 550.0, 0x4000), pad: "u45,n15" },
    Move { name: "climb-70", start: at(560.0, 0.0, 700.0, 0x4000), pad: "u45,n15" },
    Move { name: "climb-100", start: at(560.0, 0.0, 850.0, 0x4000), pad: "u45,n15" },
    Move { name: "hang", start: at(-540.0, 150.0, -700.0, 0x4000), pad: "wu32,n16,u40,n10" },
    Move { name: "swim", start: at(-450.0, 0.0, 800.0, -0x4000), pad: "u30,n36,a50,n70,d80" },
    Move { name: "parallel", start: None, pad: "n1,z4,zl16,zd16,zr8,za1,z14,n8" },
    Move { name: "target", start: None, pad: "n4,z1,n12,l24,la1,n16,d1,da1,n20,u10,ub1,n20,z1,n8" },
    Move { name: "sword", start: None, pad: "n2,b1,n14,b1,n5,b1,n5,b1,n20,zub1,n20,a1,n16" },
    Move { name: "spin", start: None, pad: "n2,b75,n40" },
    Move { name: "shield", start: None, pad: "n4,s20,su10,sl10,sb1,s10,n10" },
    Move { name: "items", start: None, pad: "n10,x1,n30,x10,n30,c1,n40,c12,n40,v1,n60,v10,n60" },
    Move { name: "look", start: None, pad: "n30,^1,n10,u10,l10,n10,a1,n30" },
    Move { name: "pause", start: None, pad: "n60,m1,n40,s1,n30,s1,n30,m1,n40,u20" },
];

/// A pad string's updates.
pub fn parse(s: &str) -> Vec<PadState> {
    let mut out = Vec::new();
    for step in s.split(',') {
        let digits = step.trim_start_matches(|c: char| !c.is_ascii_digit());
        let held = &step[..step.len() - digits.len()];
        let mut p = PadState::default();
        let full = if held.contains('w') { 30 } else { 80 };
        for c in held.chars() {
            match c {
                'u' => p.stick_y = full,
                'd' => p.stick_y = -full,
                'l' => p.stick_x = -full,
                'r' => p.stick_x = full,
                'z' => p.button |= BTN_Z,
                'a' => p.button |= BTN_A,
                'b' => p.button |= BTN_B,
                's' => p.button |= BTN_R,
                'x' => p.button |= BTN_CLEFT,
                'c' => p.button |= BTN_CDOWN,
                'v' => p.button |= BTN_CRIGHT,
                '^' => p.button |= BTN_CUP,
                'm' => p.button |= BTN_START,
                'w' | 'n' => {}
                c => panic!("no pad letter {c:?} in {s:?}"),
            }
        }
        out.extend(std::iter::repeat_n(p, digits.parse().unwrap_or_else(|_| panic!("{step:?} has no count"))));
    }
    out
}

/// `n` updates of random play from `seed`: the stick held some way for a while, buttons pressed
/// and held as a player might.
pub fn random(seed: u64, n: usize) -> Vec<PadState> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = move |m: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 16) % m
    };
    let mut out = Vec::with_capacity(n);
    let mut p = PadState::default();
    while out.len() < n {
        // The stick: mostly full one way, sometimes half, sometimes let go.
        if next(3) != 0 {
            let a = next(16) as f32 * std::f32::consts::TAU / 16.0;
            let r = match next(6) {
                0 => 0.0,
                1 => 35.0,
                _ => 80.0,
            };
            (p.stick_x, p.stick_y) = ((a.cos() * r) as i8, (a.sin() * r) as i8);
        }
        p.button = match next(24) {
            0..=5 => BTN_A,
            6..=9 => BTN_B,
            10 => BTN_CLEFT,
            11 => BTN_CDOWN,
            12 => BTN_CRIGHT,
            13 | 14 => BTN_R,
            15 | 16 => BTN_Z,
            17 => BTN_Z | BTN_B,
            18 => BTN_Z | BTN_A,
            _ => 0,
        };
        let hold = 1 + if next(4) == 0 { next(40) } else { next(3) };
        for _ in 0..hold {
            out.push(p);
        }
        // Let go of most buttons, and carry on a while with the stick.
        if next(5) != 0 {
            p.button &= BTN_Z;
        }
        for _ in 0..next(24) {
            out.push(p);
        }
    }
    out.truncate(n);
    out
}

/// The three items a random run has on C: a bow in one run, a hookshot in another.
pub fn random_items(seed: u64) -> [u8; 3] {
    // ITEM_DEKU_STICK (0x00) to ITEM_MASK_TRUTH (0x2B), stepping so that few seeds meet them all.
    [0, 1, 2].map(|i| ((seed * 3 + i) * 17 % 0x2C) as u8)
}
