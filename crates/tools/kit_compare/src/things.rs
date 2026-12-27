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
    /// The rooms a door or a passage is between, the one behind it first.
    pub rooms: Option<[u8; 2]>,
    /// The points of its path, which has its name in the kit.
    pub path: Vec<[f32; 3]>,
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
    Collectible(i32),
    /// `INFTABLE_*`, `ITEMGETINF_*`.
    Inf(u16),
    /// `EVENTCHKINF_*`.
    Event(u16),
    ItemGet(u16),
    /// A Gold Skulltula's, `GET_GS_FLAGS`' index and bits.
    Token(i32, u32),
}

impl Pair {
    pub fn new(actor: &'static str, params: i32, id: &'static str, prefab: &'static str, settings: serde_json::Value, at: [f32; 3]) -> Pair {
        Pair { actor, params: params as u16 as i16, rot_z: 0, id, prefab, settings, at: Vec3::from(at), yaw: 0, rooms: None, path: vec![], same: vec![], text: None, apart: &[] }
    }
    pub fn yaw(self, yaw: i32) -> Pair {
        Pair { yaw: yaw as i16, ..self }
    }
    pub fn between(self, behind: u8, front: u8) -> Pair {
        Pair { rooms: Some([behind, front]), ..self }
    }
    pub fn path(self, path: &[[f32; 3]]) -> Pair {
        Pair { path: path.to_vec(), ..self }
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

    /// In the port, one of the scene's list of what joins its rooms.
    pub(crate) fn is_link(&self) -> bool {
        ["En_Door", "Door_Shutter", "En_Holl"].contains(&self.actor)
    }
    pub(crate) fn transition(&self) -> oot_game::scene::TransitionActorEntry {
        let id = oot_actors::PROFILES.iter().find(|p| p.name == self.actor).map_or(0, |p| p.id);
        oot_game::scene::TransitionActorEntry { sides: self.rooms.unwrap_or_default().map(|r| (r as i8, -1)), id, pos: self.at.to_array().map(|c| c as i16), rot_y: self.yaw, params: self.params }
    }
    pub(crate) fn entry(&self) -> oot_game::scene::ActorEntry {
        let t = self.transition();
        oot_game::scene::ActorEntry { id: t.id, pos: t.pos, rot: [0, self.yaw, self.rot_z], params: self.params }
    }
    /// The points of `En_Wonder_Item`'s trail are actors of their own, one mode up.
    pub(crate) fn level_actors(&self) -> Vec<LevelActor> {
        let of = |pos, params, rot_z| LevelActor { actor: self.actor.into(), pos, rot: [0, self.yaw, rot_z], params, layers: [true; 4] };
        let points: &[_] = if self.actor == "En_Wonder_Item" { &self.path } else { &[] };
        points.iter().enumerate().map(|(i, &p)| of(p.into(), (self.params + (1 << 11)) | 0x3F, i as i16)).chain([of(self.at, self.params, self.rot_z)]).collect()
    }
    pub(crate) fn level_text(&self) -> Option<LevelText> {
        let words = self.settings.get("says")?.as_str()?;
        // A sign's wood; the rest talk in the black box.
        Some(LevelText { id: self.text?, box_type: ["En_Kanban", "En_A_Obj"].contains(&self.actor) as u8, box_pos: 0, text: words.into() })
    }
    pub(crate) fn thing(&self) -> Thing {
        // The original's chests have their front at their back.
        let yaw = if self.actor == "En_Box" { self.yaw.wrapping_add(i16::MIN) } else { self.yaw };
        let settings = self.settings.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
        Thing { id: self.id.into(), prefab: self.prefab.into(), at: self.at.to_array(), facing: Facing::from_game_angle(yaw), when: None, rooms: self.rooms.map(Vec::from).unwrap_or_default(), settings }
    }
}

/// What an actor needs loaded besides its own object, as its schema has it.
pub(crate) fn needs(name: &str, params: i16, rot: [i16; 3]) -> Vec<&'static str> {
    oot_actors::PROFILES.iter().find(|p| p.name == name).map(|p| p.schema.needed_objects(params, rot)).unwrap_or_default()
}

/// In the port one more actor, whose child the block is.
pub(crate) const MAKES_A_BLOCK: &str = "Obj_Makeoshihiki";

/// Both sides' parts without what's bound to differ: how the two number things.
pub(crate) fn level_out(parts: Vec<Part>, pairs: &[Pair]) -> Vec<Part> {
    parts
        .into_iter()
        // The kit's things remember by name; `Pair::same` compares the two.
        .filter(|p| p.0 != "the place's flags" && !(p.0 == "a thing" && p.1.starts_with(MAKES_A_BLOCK)))
        .map(|(part, mut s)| {
            for p in pairs {
                s = s.replace(p.prefab, if p.actor == MAKES_A_BLOCK { "Obj_Oshihiki" } else { p.actor });
            }
            s = s.replace(&format!("\"{MAKES_A_BLOCK}\", "), "");
            // The kit numbers its words from here on, thing by thing.
            for (i, id) in pairs.iter().filter_map(|p| p.text).enumerate() {
                s = s.replace(&format!("{}", kit_world::message_text::FIRST_NEW_TEXT_ID as usize + i), &id.to_string());
            }
            // They're somewhere else in its file.
            if part == "the message box" && pairs.iter().any(|p| p.text.is_some()) {
                without(&mut s, "msg_offset");
            }
            // Nor does it keep the original's story flags: what `Pair::same` has of them is compared.
            if part == "the save" && pairs.iter().any(|p| p.same.iter().any(|(f, _)| matches!(f, Flag::Inf(_) | Flag::ItemGet(_)))) {
                for f in ["inf_table", "item_get_inf"] {
                    without_list(&mut s, f);
                }
            }
            // A trail's points were actors of the port's, and so are the Kokiri who find they aren't to
            // be there: it's some handles ahead. A shopkeeper's shelves come with him in the kit, and
            // Queen Gohma's slab is there from the start.
            if pairs.iter().any(|p| p.actor == "En_Wonder_Item" && !p.path.is_empty() || ["En_Ko", "En_Ossan", "Boss_Goma", MAKES_A_BLOCK].contains(&p.actor)) {
                let mut from = 0;
                while let Some(i) = s[from..].find("ActorHandle { ").map(|i| from + i + "ActorHandle { ".len()) {
                    let n = s[i..].find('}').unwrap_or(0);
                    s.replace_range(i..i + n, "_ ");
                    from = i;
                }
            }
            if part == "a thing" && pairs.iter().any(|p| p.actor == MAKES_A_BLOCK) && s.starts_with("Obj_Oshihiki") {
                s = s.replace("parent: Some(ActorHandle { _ })", "parent: None");
            }
            // The slab is her child in the port, until she lays an egg.
            if part == "a thing" && s.starts_with("Boss_Goma") {
                s = s.replace("child: Some(ActorHandle { _ })", "child: None");
            }
            if part == "the save" && pairs.iter().any(|p| p.same.iter().any(|(f, _)| matches!(f, Flag::Token(..)))) {
                without_list(&mut s, "gs_flags");
            }
            if part == "a thing" {
                // The port's `rot.z`, a number of its own to several.
                for z in pairs.iter().filter(|p| p.rot_z != 0 && s.starts_with(p.actor)).map(|p| format!("z: {} }}", p.rot_z)).collect::<Vec<_>>() {
                    for key in ["world_rot: ", "home_rot: ", "shape_rot: ", "focus_rot: "] {
                        if let Some(i) = s.find(key)
                            && let Some(n) = s[i..].find('}')
                            && s[..=i + n].ends_with(&z)
                        {
                            s.replace_range(i + n + 1 - z.len()..=i + n, "z: 0 }");
                        }
                    }
                }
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

/// The same for a list or a place.
pub(crate) fn without_list(s: &mut String, field: &str) {
    for (opens, closes) in [("[", ']'), ("Vec3(", ')')] {
        let key = format!(" {field}: {opens}");
        if let Some(i) = s.find(&key).map(|i| i + key.len())
            && let Some(n) = s[i..].find(closes)
        {
            s.replace_range(i..i + n, "_");
        }
    }
}

/// Unsets `flag` in the actor `s` writes out.
pub(crate) fn without_flag(s: &mut String, flag: u32) {
    const FIELD: &str = ", flags: ";
    let Some(from) = s.find(FIELD).map(|i| i + FIELD.len()) else { return };
    let to = from + s[from..].find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len() - from);
    if let Ok(n) = s[from..to].parse::<u32>() {
        s.replace_range(from..to, &(n & !flag).to_string());
    }
}
