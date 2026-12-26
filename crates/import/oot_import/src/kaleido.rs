//! The pause menu's tables (`oot_game::kaleido::equipment::KaleidoTables`, `table/kaleido`): Link's
//! joint tables on the equipment page, from the ROM's `gameplay_keep`.

use anyhow::{Context, Result};
use oot_game::kaleido::equipment::{KaleidoTables, LINK_PAUSE_JOINT_TABLES};

use crate::project::Project;

/// `skelAnime->limbCount` for Link (`PLAYER_LIMB_MAX`): what `Player_DrawPause` copies of a table
/// (its 24 entries end with two unused ones).
const PLAYER_LIMB_MAX: usize = 22;

/// `table/kaleido`.
pub fn load(p: &Project) -> Result<KaleidoTables> {
    let keep = p.symbols.file("gameplay_keep").context("no gameplay_keep in the XMLs")?;
    let file = p.rom.file_by_name("gameplay_keep")?;
    let table = |name: &str| -> Result<Vec<[i16; 3]>> {
        let at = keep.find(name).with_context(|| format!("no {name} in gameplay_keep"))?.offset as usize;
        let bytes = file.get(at..at + PLAYER_LIMB_MAX * 6).with_context(|| format!("{name} is outside gameplay_keep"))?;
        Ok(bytes.chunks_exact(6).map(|v| std::array::from_fn(|k| i16::from_be_bytes([v[k * 2], v[k * 2 + 1]]))).collect())
    };
    Ok(KaleidoTables { link_pause_joint_tables: LINK_PAUSE_JOINT_TABLES.iter().map(|n| table(n)).collect::<Result<_>>()? })
}
