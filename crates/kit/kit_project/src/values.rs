//! The values a project's files are written with.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Link's age.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Age {
    #[default]
    Child,
    Adult,
}

/// A time of day, written `18:30`, in minutes past midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeOfDay(u16);

impl TimeOfDay {
    pub fn new(hours: u16, minutes: u16) -> Option<TimeOfDay> {
        (hours < 24 && minutes < 60).then_some(TimeOfDay(hours * 60 + minutes))
    }

    pub fn minutes(self) -> u16 {
        self.0
    }

    /// The game's clock: 0 to 0xFFFF over the day, rounded as the original's `CLOCK_TIME`.
    pub fn game_clock(self) -> u16 {
        ((self.0 as u32 * 0x10000 + 720) / (24 * 60)) as u16
    }
}

impl Default for TimeOfDay {
    /// 10:00, as a new save of the original.
    fn default() -> Self {
        TimeOfDay(600)
    }
}

impl FromStr for TimeOfDay {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let two = |t: &str| (!t.is_empty() && t.len() <= 2 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse::<u16>().ok()).flatten();
        s.split_once(':').and_then(|(h, m)| TimeOfDay::new(two(h)?, two(m).filter(|_| m.len() == 2)?)).ok_or_else(|| format!("\"{s}\" isn't a time of day: write it as 18:30, from 00:00 to 23:59"))
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

impl Serialize for TimeOfDay {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for TimeOfDay {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

/// Which way something faces, as on a map: degrees clockwise from north, 90 east.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Facing(pub f32);

impl Facing {
    /// The game's angle: 0x10000 to the turn, 0 south, 0x4000 east.
    pub fn game_angle(self) -> i16 {
        ((180.0 - self.0 as f64) * (65536.0 / 360.0)).round() as i64 as i16
    }

    pub fn from_game_angle(a: i16) -> Facing {
        Facing((180.0 - a as f64 * (360.0 / 65536.0)).rem_euclid(360.0) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_the_originals() {
        assert_eq!(TimeOfDay::default().to_string(), "10:00");
        // CLOCK_TIME(10, 0) and CLOCK_TIME(18, 0): 0x6AAB and 0xC000
        assert_eq!(TimeOfDay::new(10, 0).unwrap().game_clock(), 0x6AAB);
        assert_eq!(TimeOfDay::new(18, 0).unwrap().game_clock(), 0xC000);
        assert_eq!("6:05".parse::<TimeOfDay>().unwrap().minutes(), 365);
        for bad in ["24:00", "12:60", "12", "12:5", "+1:00", "noon", ""] {
            assert!(bad.parse::<TimeOfDay>().is_err(), "{bad}");
        }
    }

    #[test]
    fn facing_is_as_on_a_map() {
        // north is -z: the game's 0x8000; east +x, 0x4000; south 0; west -0x4000
        assert_eq!([0.0, 90.0, 180.0, 270.0, 360.0].map(|d| Facing(d).game_angle()), [-0x8000, 0x4000, 0, -0x4000, -0x8000]);
        for a in i16::MIN..=i16::MAX {
            assert_eq!(Facing::from_game_angle(a).game_angle(), a);
        }
    }
}
