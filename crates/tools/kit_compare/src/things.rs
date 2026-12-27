//! The port's actors beside the kit's things that came from them, each doing the same in the same
//! place: what `Ground::things` is made of, and what's bound to differ between the two and is left out.

use glam::Vec3;
use kit_project::{Facing, Thing};
use oot_import::level::{LevelActor, LevelText};

use crate::Part;

/// Something in the port's place and in the kit's.
#[derive(Debug, Clone)]
pub struct Pair {
    /// The port's: its overlay, params and `rot.z`.
    pub actor: &'static str,
    pub params: i16,
    pub rot_z: i16,
    /// The kit's.
    pub id: &'static str,
    pub prefab: &'static str,
    pub settings: serde_json::Value,
    pub at: Vec3,
    pub yaw: i16,
    /// The port's flags that say what the kit's facts do.
    pub same: Vec<(Flag, &'static str)>,
    /// The port's text id for the words the kit's thing says.
    pub text: Option<u16>,
    /// Fields of the two actors that differ on purpose.
    pub apart: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub enum Flag {
    Switch(i32),
    Chest(i32),
    /// `INFTABLE_*`, `ITEMGETINF_*`.
    Inf(u16),
    ItemGet(u16),
}

impl Pair {
    pub fn new(actor: &'static str, params: i32, id: &'static str, prefab: &'static str, settings: serde_json::Value, at: [f32; 3]) -> Pair {
        Pair { actor, params: params as u16 as i16, rot_z: 0, id, prefab, settings, at: Vec3::from(at), yaw: 0, same: vec![], text: None, apart: &[] }
    }
    pub fn yaw(self, yaw: i32) -> Pair {
        Pair { yaw: yaw as i16, ..self }
    }
    pub fn rot_z(self, rot_z: i16) -> Pair {
        Pair { rot_z, ..self }
    }
    pub fn same(mut self, flag: Flag, fact: &'static str) -> Pair {
        self.same.push((flag, fact));
        self
    }
    pub fn text(self, id: u16) -> Pair {
        Pair { text: Some(id), ..self }
    }
    pub fn apart(self, apart: &'static [&'static str]) -> Pair {
        Pair { apart, ..self }
    }

    pub(crate) fn level_actor(&self) -> LevelActor {
        LevelActor { actor: self.actor.into(), pos: self.at, rot: [0, self.yaw, self.rot_z], params: self.params, layers: [true; 4] }
    }
    pub(crate) fn level_text(&self) -> Option<LevelText> {
        let words = self.settings.get("says")?.as_str()?;
        // A sign's wood; the rest talk in the black box.
        Some(LevelText { id: self.text?, box_type: (self.actor == "En_Kanban") as u8, box_pos: 0, text: words.into() })
    }
    pub(crate) fn thing(&self) -> Thing {
        // The original's chests have their front at their back.
        let yaw = if self.actor == "En_Box" { self.yaw.wrapping_add(i16::MIN) } else { self.yaw };
        let settings = self.settings.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
        Thing { id: self.id.into(), prefab: self.prefab.into(), at: self.at.to_array(), facing: Facing::from_game_angle(yaw), when: None, settings }
    }
}

/// What an actor needs loaded besides its own object, as its schema has it.
pub(crate) fn needs(name: &str, params: i16, rot: [i16; 3]) -> Vec<&'static str> {
    oot_actors::PROFILES.iter().find(|p| p.name == name).map(|p| p.schema.needed_objects(params, rot)).unwrap_or_default()
}

/// Both sides' parts without what's bound to differ: how the two number things.
pub(crate) fn level_out(parts: Vec<Part>, pairs: &[Pair]) -> Vec<Part> {
    parts
        .into_iter()
        // The kit's things remember by name; `Pair::same` compares the two.
        .filter(|p| p.0 != "the place's flags")
        .map(|(part, mut s)| {
            for p in pairs {
                s = s.replace(p.prefab, p.actor);
            }
            // The kit numbers its words from here on, thing by thing.
            for (i, id) in pairs.iter().filter_map(|p| p.text).enumerate() {
                s = s.replace(&format!("{}", kit_world::message_text::FIRST_NEW_TEXT_ID as usize + i), &id.to_string());
            }
            // Nor does it keep the original's story flags: what `Pair::same` has of them is compared.
            if part == "the save" && pairs.iter().any(|p| p.same.iter().any(|(f, _)| matches!(f, Flag::Inf(_) | Flag::ItemGet(_)))) {
                for f in ["inf_table", "item_get_inf"] {
                    without_list(&mut s, f);
                }
            }
            if part == "a thing" {
                let mut out = vec!["params", "obj_bank_index"];
                out.extend(pairs.iter().filter(|p| s.starts_with(p.actor)).flat_map(|p| p.apart));
                for f in out {
                    without(&mut s, f);
                }
            }
            (part, s)
        })
        .collect()
}

/// `s`, a struct's `Debug` text, with the value of its number `field` gone.
pub(crate) fn without(s: &mut String, field: &str) {
    let key = format!(" {field}: ");
    if let Some(i) = s.find(&key).map(|i| i + key.len())
        && let Some(n) = s[i..].find([',', '}'])
    {
        s.replace_range(i..i + n, "_");
    }
}

/// The same for a list.
fn without_list(s: &mut String, field: &str) {
    let key = format!(" {field}: [");
    if let Some(i) = s.find(&key).map(|i| i + key.len())
        && let Some(n) = s[i..].find(']')
    {
        s.replace_range(i..i + n, "_");
    }
}
