//! Songs of a project's own, each in the place of one of the original's: Link learns it, plays it and
//! finds it on the pause screen where that was.
//!
//! ```json
//! "songs": { "lullaby": { "name": "the King's Lullaby", "notes": [["left", 0.6], ["down", 0.3], ["left", 0.9]] } }
//! ```

use serde::{Deserialize, Serialize};

use crate::things::unknown;
use crate::{PICTURES, Project};

/// The original's songs, in the ocarina's order, as scripts and `songs` call them.
pub const SONGS: [&str; 12] = ["minuet", "bolero", "serenade", "requiem", "nocturne", "prelude", "saria", "epona", "lullaby", "sun", "time", "storms"];
/// The ocarina's five notes by their buttons, lowest first; and the one that's silence.
pub const NOTES: [&str; 5] = ["a", "down", "right", "left", "up"];
pub const REST: &str = "rest";
/// How many of them Link has to play, at least and at most, and how many there can be with the rests.
const PLAYED: (usize, usize) = (4, 8);
const WHOLE: usize = 19;

/// `project.json`'s `songs`, one of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnSong {
    /// What it's called in "You played ...": `the King's Lullaby`.
    pub name: String,
    /// Which note, and for how many seconds. Link plays the notes; how long he holds them is his affair.
    pub notes: Vec<(String, f32)>,
    /// Its name on the pause screen: a PNG in `textures`, 128 wide and 16 high, white on nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl OwnSong {
    /// The buttons Link has to press, 0 to 4 from `NOTES`.
    pub fn buttons(&self) -> impl Iterator<Item = u8> {
        self.notes.iter().filter_map(|(n, _)| NOTES.iter().position(|x| x == n)).map(|n| n as u8)
    }
}

impl Project {
    /// What's wrong with the songs of its own.
    pub(crate) fn check_songs(&self, say: &mut dyn FnMut(String)) {
        for (id, song) in &self.info.songs {
            let mut say = |what: String| say(format!("the song \"{id}\": {what}"));
            if !SONGS.contains(&id.as_str()) {
                say(unknown("song of the original's to take the place of", id, &SONGS));
            }
            for (n, long) in &song.notes {
                if n != REST && !NOTES.contains(&n.as_str()) {
                    say(unknown("note", n, &[&NOTES[..], &[REST]].concat()));
                }
                if !(0.05..=10.0).contains(long) {
                    say(format!("a note lasts from 0.05 to 10 seconds, not {long}"));
                }
            }
            let played = song.buttons().count();
            if !(PLAYED.0..=PLAYED.1).contains(&played) || song.notes.len() > WHOLE {
                say(format!("it has {played} notes to play and {} with the rests: there should be {} to {}, and no more than {WHOLE} with the rests", song.notes.len(), PLAYED.0, PLAYED.1));
            }
            if let Some(t) = song.title.as_ref().filter(|t| !self.picture(t).is_file()) {
                say(format!("there's no picture {PICTURES}/{t}.png for its title"));
            }
        }
    }
}
