//! Songs of the project's own (`project.json`'s `songs`, `kit_project::songs`), each in the place of one
//! of the original's: its notes among the ocarina's, its name in what's said, and on the pause screen.

use anyhow::{Context, Result};
use kit_project::songs::{NOTES, SONGS};
use kit_project::{Problem, Project};
use std::sync::Arc;

use crate::audio::ocarina::{OCARINA_PITCH_NONE, OcarinaNote, OcarinaSongButtons};
use crate::play_scene::GameAssets;
use crate::item::ITEM_SONG_MINUET;
use crate::message::OCARINA_SONG_ITEM_MAP;
use crate::message_text::TextOverride;

/// The original's names for them, as its texts have them.
const THEIRS: [&str; 12] = [
    "Minuet of Forest",
    "Bolero of Fire",
    "Serenade of Water",
    "Requiem of Spirit",
    "Nocturne of Shadow",
    "Prelude of Light",
    "Saria's Song",
    "Epona's Song",
    "Zelda's Lullaby",
    "Sun's Song",
    "Song of Time",
    "Song of Storms",
];
/// As loud as the original's.
const VOLUME: u8 = 84;
/// The audio's tasks in a second, which notes are counted in.
const TASKS: f32 = 60.0;
/// A song's name on the pause screen.
const TITLE: (u32, u32) = (128, 16);

/// The number of a song a script calls by its name.
pub fn number(name: &str) -> Option<u8> {
    SONGS.iter().position(|s| *s == name).map(|n| n as u8)
}

/// The project's songs in the places of the original's.
pub fn put(assets: &mut Arc<GameAssets>, project: &Project, problems: &mut Vec<Problem>) -> Result<()> {
    if project.info.songs.is_empty() {
        return Ok(());
    }
    let assets = Arc::get_mut(assets).context("the tables are in use")?;
    let audio = Arc::make_mut(&mut assets.audio);
    let mut texts = Vec::new();
    for (id, song) in &project.info.songs {
        // (`check` has said it if there's none of that name)
        let Some(n) = number(id) else { continue };
        let silent = OcarinaNote { pitch: OCARINA_PITCH_NONE, ..Default::default() };
        let mut notes: Vec<_> = song
            .notes
            .iter()
            .map(|(name, long)| {
                let pitch = NOTES.iter().position(|x| x == name).and_then(|b| audio.button_to_pitch_map.get(b).copied());
                OcarinaNote { pitch: pitch.unwrap_or(OCARINA_PITCH_NONE), length: (long * TASKS).round() as u16, volume: VOLUME, ..Default::default() }
            })
            .collect();
        notes.push(silent);
        let mut buttons = OcarinaSongButtons::default();
        for (b, to) in song.buttons().zip(&mut buttons.buttons_index) {
            *to = b;
            buttons.num_buttons += 1;
        }
        if let (Some(a), Some(b)) = (audio.ocarina_song_notes.get_mut(n as usize), audio.ocarina_song_buttons.get_mut(n as usize)) {
            // As long as the longest was: what's past it is silence.
            notes.resize(notes.len().max(a.len()), silent);
            (*a, *b) = (notes, buttons);
            audio.own_songs |= 1 << n;
        }
        let theirs = THEIRS[n as usize].as_bytes();
        for e in &assets.messages.entries {
            let Some(raw) = assets.messages.raw(e.text_id).filter(|_| e.text_id < 0xFFFC) else { continue };
            if let Some(at) = raw.windows(theirs.len()).position(|w| w == theirs) {
                let bytes = [&raw[..at], song.name.as_bytes(), &raw[at + theirs.len()..]].concat();
                texts.push(TextOverride { text_id: e.text_id, type_pos: e.type_pos, bytes });
            }
        }
        if let Some(p) = song.title.as_ref().map(|t| project.picture(t)).filter(|p| p.is_file()) {
            match image::open(&p) {
                Ok(i) if (i.width(), i.height()) == TITLE => {
                    let item = (ITEM_SONG_MINUET + OCARINA_SONG_ITEM_MAP[n as usize]) as u16;
                    assets.items.titles.push((item, eng_gfx::DrawImage { width: TITLE.0, height: TITLE.1, rgba: i.to_rgba8().into_raw().into() }));
                }
                Ok(i) => problems.push(wrong(id, format!("its title should be {} by {}, not {} by {}", TITLE.0, TITLE.1, i.width(), i.height()))),
                Err(e) => problems.push(wrong(id, format!("its title: {e}"))),
            }
        }
    }
    if !texts.is_empty() {
        assets.messages = Arc::new(assets.messages.layered(&texts));
    }
    Ok(())
}

fn wrong(id: &str, what: String) -> Problem {
    Problem { file: "project.json".into(), what: format!("the song \"{id}\": {what}") }
}
