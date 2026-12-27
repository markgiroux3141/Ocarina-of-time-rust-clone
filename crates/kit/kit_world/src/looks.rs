//! What things look like, for the editor's views: each kind of thing in each way it's set up, drawn
//! once by its own code and kept as one still mesh. `kit looks` makes them (`kit_app::looks`) and the
//! editor asks for them. They come from the ROM, so they stay on the player's own computer.
//!
//! In the folder: `wanted.json`, what the editor asks for; `looks.json`, what came of each; and a
//! file with the mesh of each that drew something.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use kit_project::{Catalogue, Kind, REMEMBERED};
use serde::{Deserialize, Serialize};

pub const WANTED: &str = "wanted.json";
const MADE: &str = "looks.json";
/// Goes up when what's kept changes: all are made again.
const FORMAT: u32 = 1;

/// A kind of thing in one way it's set up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookKey {
    pub prefab: String,
    /// The settings that can change how it looks.
    pub settings: BTreeMap<String, serde_json::Value>,
}

impl LookKey {
    /// The look of a `prefab` with these settings, whatever it does or says.
    pub fn new(kinds: &Catalogue, prefab: &str, settings: &BTreeMap<String, serde_json::Value>) -> LookKey {
        let looks = |name: &String| {
            let s = kinds.prefab(prefab).and_then(|p| p.settings.iter().find(|s| s.name == name));
            s.is_some_and(|s| matches!(s.kind, Kind::YesNo(_) | Kind::Number(..) | Kind::Choice(_) | Kind::Size(_) | Kind::Color(_) | Kind::Asset(_)) && s.name != REMEMBERED.name && s.name != "camera")
        };
        LookKey { prefab: prefab.into(), settings: settings.iter().filter(|(n, v)| looks(n) && !v.is_null()).map(|(n, v)| (n.clone(), v.clone())).collect() }
    }

    /// Its name in the folder.
    pub fn name(&self) -> String {
        // FNV-1a over how it's written, which is always in the same order.
        let s = serde_json::to_string(&self.settings).unwrap_or_default();
        let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        format!("{}_{h:016x}", self.prefab.replace('/', "_"))
    }
}

/// A look: as the thing faces south (the game's angle 0), standing on the origin, y up.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Look {
    pub mesh: eng_gfx::DrawList,
    /// Its box.
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

impl Look {
    pub fn read(folder: &Path, key: &LookKey) -> Result<Look> {
        eng_asset::decode_compressed(&std::fs::read(file(folder, key))?)
    }

    pub fn write(&self, folder: &Path, key: &LookKey) -> Result<()> {
        eng_asset::write_file_atomic(&file(folder, key), &eng_asset::encode_compressed(self)?)
    }
}

fn file(folder: &Path, key: &LookKey) -> PathBuf {
    folder.join(key.name() + ".bin")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Made {
    pub key: LookKey,
    /// Why there's nothing to see, if there isn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nothing: Option<String>,
}

/// The light they were drawn in: the ambient colour, then two lights' directions and colours.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Light {
    pub ambient: [u8; 3],
    pub dirs: [[i8; 3]; 2],
    pub colors: [[u8; 3]; 2],
}

/// `looks.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Looks {
    format: u32,
    /// What they were made from: the asset pack, and the program that made them.
    pub from: String,
    pub light: Light,
    pub made: Vec<Made>,
}

/// What tells one asset pack from another.
pub fn pack_name(h: &eng_asset::PackHeader) -> String {
    let at = h.info.get("imported_at_unix").map_or("", String::as_str);
    format!("{}.{}.{}.{at}", h.format_version, h.importer_version, &h.source_sha1[..h.source_sha1.len().min(12)])
}

impl Looks {
    pub fn new(from: String, light: Light) -> Looks {
        Looks { format: FORMAT, from, light, made: Vec::new() }
    }

    pub fn read(folder: &Path) -> Option<Looks> {
        let l: Looks = serde_json::from_slice(&std::fs::read(folder.join(MADE)).ok()?).ok()?;
        (l.format == FORMAT).then_some(l)
    }

    pub fn write(&self, folder: &Path) -> Result<()> {
        eng_asset::write_file_atomic(&folder.join(MADE), serde_json::to_string_pretty(self)?.as_bytes())
    }

    pub fn of(&self, key: &LookKey) -> Option<&Made> {
        self.made.iter().find(|m| m.key == *key)
    }
}
