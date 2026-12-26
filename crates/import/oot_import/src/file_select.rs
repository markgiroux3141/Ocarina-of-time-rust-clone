//! The file select's static vertices and its keyboard (`ovl_file_choose`'s data), from the ROM's
//! overlay. The offsets are into its data section, which follows the code: the overlay's relocation
//! header (its last word is how far back it starts) begins with the code's size.

use anyhow::{Context, Result, ensure};
use oot_game::file_select::FileSelectTables;
use oot_game::kaleido::gfx::Vtx;

use crate::rom::Rom;

/// Into the data section.
const G_NAME_ENTRY_VTX: usize = 0x0;
const G_OPTIONS_MENU_HEADERS_VTX: usize = 0x180;
const G_OPTIONS_MENU_SETTINGS_VTX: usize = 0x380;
const G_OPTIONS_DIVIDER_TOP_VTX: usize = 0x780;
const G_OPTIONS_DIVIDER_MIDDLE_VTX: usize = 0x7C0;
const G_OPTIONS_DIVIDER_BOTTOM_VTX: usize = 0x800;
const G_CHAR_PAGE_ENG: usize = 0x840;

fn s16(d: &[u8], o: usize) -> i16 {
    i16::from_be_bytes([d[o], d[o + 1]])
}

fn vtxs(d: &[u8], at: usize, n: usize) -> Vec<Vtx> {
    (0..n)
        .map(|i| {
            let o = at + i * 16;
            Vtx { ob: std::array::from_fn(|k| s16(d, o + k * 2)), tc: [s16(d, o + 8), s16(d, o + 10)], cn: std::array::from_fn(|k| d[o + 12 + k]) }
        })
        .collect()
}

fn be32(d: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?) as usize)
}

/// An overlay's data section (`OverlayRelocationSection`: `textSize`, `dataSize`, ...).
fn data_section(file: &[u8]) -> Option<&[u8]> {
    let header = file.len().checked_sub(be32(file, file.len().checked_sub(4)?)?)?;
    let text = be32(file, header)?;
    file.get(text..text + be32(file, header + 4)?)
}

pub fn load(rom: &Rom) -> Result<FileSelectTables> {
    let file = rom.file_by_name("ovl_file_choose").context("ovl_file_choose")?;
    let d = data_section(&file).context("ovl_file_choose's relocation header")?;
    ensure!(d.len() > G_CHAR_PAGE_ENG + 65 * 2, "ovl_file_choose's data is {} bytes", d.len());
    let t = FileSelectTables {
        name_entry_vtx: vtxs(d, G_NAME_ENTRY_VTX, 24),
        options_headers_vtx: vtxs(d, G_OPTIONS_MENU_HEADERS_VTX, 16),
        options_settings_vtx: vtxs(d, G_OPTIONS_MENU_SETTINGS_VTX, 32),
        options_divider_vtx: [G_OPTIONS_DIVIDER_TOP_VTX, G_OPTIONS_DIVIDER_MIDDLE_VTX, G_OPTIONS_DIVIDER_BOTTOM_VTX].map(|at| vtxs(d, at, 4)),
        char_page_eng: (0..65).map(|i| s16(d, G_CHAR_PAGE_ENG + i * 2)).collect(),
    };
    // The keyboard: the capitals, the small letters, 1 to 9 and 0, the full stop, the dash, the space.
    let keys: Vec<i16> = (0x0A..=0x3D).chain(1..=9).chain([0, 0x40, 0x3F, 0x3E]).collect();
    ensure!(t.char_page_eng == keys, "gCharPageEng isn't where it was looked for: {:x?}", t.char_page_eng);
    Ok(t)
}
