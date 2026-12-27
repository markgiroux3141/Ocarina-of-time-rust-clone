//! What the tests share.

use std::path::{Path, PathBuf};

/// A folder of the test's own, gone when it's over.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(name: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("kit_app_{name}_{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(&f.0).unwrap();
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn no_pack() -> bool {
    kit_world::pack::default_pack_path().is_err()
}

/// A level as the builder exports one: a square floor at `height`.
#[allow(dead_code)] // Not every test file makes one.
pub fn export(dir: &Path, height: f32) {
    std::fs::create_dir_all(dir.join("textures")).unwrap();
    image::RgbaImage::from_fn(8, 8, |x, y| image::Rgba([90 + 20 * (x as u8 % 2), 150, 70 + 30 * (y as u8 % 2), 255])).save(dir.join("textures/g.png")).unwrap();
    let h = height;
    let j = serde_json::json!({
        "name": "yard", "scene": "spot04",
        "materials": [{"name": "ground", "file": "textures/g.png", "wrap_u": "repeat", "wrap_v": "repeat", "alpha": "opaque", "opacity": 1.0, "cull": "back"}],
        "surfaces": ["ground"],
        "objects": [{"name": "ground", "verts": [-1000, -1000, h, 1000, -1000, h, 1000, 1000, h, -1000, 1000, h], "tris": [0, 1, 2, 0, 2, 3],
            "uvs": [0, 0, 9, 0, 9, 9, 0, 0, 9, 9, 0, 9], "colors": [], "material": [0, 0], "surface": [0, 0]}],
    });
    std::fs::write(dir.join("level.json"), j.to_string()).unwrap();
}
