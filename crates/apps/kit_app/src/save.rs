//! A game saved: where Link is, what he has, and what the world remembers, in one file beside the
//! port's own save (`out/saves/worlds/<project>.json`). It's the player's, so it isn't in the project.
//!
//! The pause menu's save writes it (`Session::keep_save`). The original starts a saved game in Link's
//! house, or where a dungeon begins; a world of your own has neither, so here it starts where he came
//! into the place he saved in.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use kit_world::places::World;
use kit_world::play::PlayState;
use kit_world::save::SaveContext;
use serde::{Deserialize, Serialize};

const FORMAT: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub format: u32,
    pub place: String,
    pub spawn: String,
    /// The world's facts that last for good.
    pub facts: BTreeMap<String, i32>,
    /// Link: his age, hearts, items and the time of day, as the original's save file holds them.
    pub link: String,
}

/// Where the game of the project in `folder` is saved: among `saves`, or the player's saves.
pub fn path(folder: &Path, saves: Option<&Path>) -> Result<PathBuf> {
    let folder = std::fs::canonicalize(folder).with_context(|| format!("no project at {}", folder.display()))?;
    let name = folder.file_name().context("a project needs a folder of its own")?.to_owned();
    let players = kit_world::pack::save_path("");
    let saves = saves.or(players.parent()).unwrap_or(Path::new(""));
    Ok(saves.join("worlds").join(name).with_added_extension("json"))
}

impl Saved {
    pub fn of(world: &World, play: &PlayState) -> Option<Saved> {
        let (place, spawn) = world.entered_by(play.save.entrance_index)?;
        let link = play.save.save_bytes().iter().map(|b| format!("{b:02x}")).collect();
        Some(Saved { format: FORMAT, place: place.into(), spawn: spawn.into(), facts: play.facts.for_good.clone(), link })
    }

    pub fn read(file: &Path) -> Result<Saved> {
        let text = std::fs::read_to_string(file).with_context(|| format!("nothing saved yet ({})", file.display()))?;
        let s: Saved = serde_json::from_str(&text).with_context(|| file.display().to_string())?;
        ensure!(s.format == FORMAT, "{} is from another version of the kit", file.display());
        Ok(s)
    }

    /// Written whole beside the old one first, so that a game is never half saved.
    pub fn write(&self, file: &Path) -> Result<()> {
        std::fs::create_dir_all(file.parent().context("no folder to save in")?)?;
        let new = file.with_added_extension("new");
        std::fs::write(&new, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&new, file).with_context(|| format!("saving {}", file.display()))
    }

    /// `base`, a new game's, with what was saved in it, as `Sram_OpenSave` starts a file.
    pub fn link(&self, world: &World, mut base: SaveContext) -> Result<SaveContext> {
        let entrance = world.entrance(&self.place, &self.spawn).with_context(|| format!("the game was saved in \"{}\" at \"{}\", which is gone", self.place, self.spawn))?;
        let bytes: Option<Vec<u8>> = (0..self.link.len() / 2).map(|i| u8::from_str_radix(self.link.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
        let bytes = bytes.filter(|b| b.len() == base.save_bytes().len()).context("the saved game is damaged")?;
        base.read_save(&bytes);
        base.entrance_index = entrance;
        // At least three hearts; the magic meter fills in again.
        base.health = base.health.max(0x30);
        base.magic_level = 0;
        Ok(base)
    }
}
