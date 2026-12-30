//! Items of the project's own (`project.json`'s `items`, `kit_project::OwnItem`), beside the
//! original's: made ready once the world is read, and which of them Link has.
//!
//! Each has a `GetItemID` past the original's, from `GI_OWN`, so that it's offered, taken and held up
//! as theirs are. What's of its own is what follows from that: its model, its words, and where it's
//! kept. That's the story's facts, as `link.clock_key`: they're saved with the game and go with him
//! from place to place, and no thing or fact of the project's can have a name of that shape.

use eng_gfx::{DrawCmd, DrawImage, MeshKey};
use glam::{Mat4, Vec3};
use kit_project::OWN;

use crate::item::{GetItemEntry, ItemTables};
use crate::pack::{GamePack, keys};
use crate::play::PlayState;

/// The first one's `GetItemID`. The original's end at `GI_MAX`.
pub const GI_OWN: i16 = 0x100;
/// The `ITEM_*` they all have: none of the original's, so nothing that asks after those finds it.
pub const ITEM_OWN: u8 = 0xF0;
/// Their words' ids, over the places' own (`FIRST_NEW_TEXT_ID`).
pub const FIRST_ITEM_TEXT_ID: u16 = 0xF000;
/// How many there can be: up to the last text id, which is the scripts'.
pub const MOST: usize = 0xF00;

/// How long the longest side of what Link holds up is: all of the original's fit such a box.
const LONG: f32 = 12.0;
/// Over Link's hands: the middle of what he holds up, as with the original's; and the bottom of what's
/// so tall that it would come down on his head.
const MIDDLE: f32 = 14.0;
const LOWEST: f32 = 3.0;

/// An icon's sides, as the original's items have them.
pub const ICON: u32 = 32;

#[derive(Debug, Clone, PartialEq)]
pub struct OwnItem {
    /// `clock_key`.
    pub name: String,
    /// Its row among the original's: held up as something Link hasn't got yet, and with a big chest's
    /// long opening.
    pub entry: GetItemEntry,
    pub text: u16,
    pub model: Option<HeldUp>,
    pub icon: Option<DrawImage>,
}

/// Its model as Link holds it up.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldUp {
    mesh: MeshKey,
    /// A creature's, at rest.
    bones: Vec<Mat4>,
    scale: f32,
    /// The middle of it, in its own units: it turns about that.
    middle: Vec3,
    /// How far over Link's hands the middle is.
    up: f32,
}

impl HeldUp {
    /// The project's model `name`, `scale` times as large as the original's things are, however large
    /// it was made. Without it, or with nothing to see in it, none.
    pub fn new(pack: &GamePack, name: &str, scale: f32) -> Option<HeldUp> {
        let drawn = pack.mesh(OWN, name).ok()?;
        let skeleton = pack.assets.contains(&keys::skeleton(OWN, name)).then(|| pack.skeleton(OWN, name).ok()).flatten();
        let bones = skeleton.map_or(Vec::new(), |s| s.bind_pose());
        let at = |v: &eng_gfx::Vertex| bones.get(v.bone as usize).map_or(v.pos, |b| b.transform_point3(v.pos));
        let corners = drawn.batches.iter().flat_map(|b| &b.vertices).map(at);
        let (low, high) = corners.fold(None, |b: Option<(Vec3, Vec3)>, p| Some(b.map_or((p, p), |(l, h)| (l.min(p), h.max(p)))))?;
        let scale = scale * LONG / (high - low).max_element().max(f32::EPSILON);
        let up = MIDDLE.max((high.y - low.y) / 2.0 * scale + LOWEST);
        Some(HeldUp { mesh: MeshKey::named(keys::mesh(OWN, name)), bones, scale, middle: (low + high) / 2.0, up })
    }

    /// Over `hands`, turned by `spin`.
    pub fn draw(&self, hands: Vec3, spin: f32) -> DrawCmd {
        let at = Mat4::from_translation(hands + Vec3::Y * self.up) * Mat4::from_rotation_y(spin) * Mat4::from_scale(Vec3::splat(self.scale)) * Mat4::from_translation(-self.middle);
        DrawCmd { mesh: self.mesh.clone(), transform: at, bones: self.bones.clone(), params: Default::default() }
    }
}

/// Whether a `GetItemID` is one of the project's own.
pub fn is_own(get_item_id: i16) -> bool {
    get_item_id >= GI_OWN
}

impl ItemTables {
    /// The project's own item with this `GetItemID`.
    pub fn own_item(&self, get_item_id: i16) -> Option<&OwnItem> {
        self.own.get(usize::try_from(get_item_id.checked_sub(GI_OWN)?).ok()?)
    }

    /// The `GetItemID` of `name`, the project's own or the original's.
    pub fn given(&self, name: &str) -> Option<i16> {
        let own = self.own.iter().position(|i| i.name == name).map(|i| GI_OWN + i as i16);
        own.or_else(|| crate::item_names::given(name))
    }

    pub fn is_own_name(&self, name: &str) -> bool {
        self.own.iter().any(|i| i.name == name)
    }
}

/// The fact that Link has it.
pub fn fact(name: &str) -> String {
    format!("link.{name}")
}

impl PlayState {
    pub fn has_own_item(&self, name: &str) -> bool {
        self.facts.for_good.get(&fact(name)).is_some_and(|n| *n != 0)
    }

    /// Link has the project's own item with this `GetItemID` from now on.
    pub fn give_own_item(&mut self, get_item_id: i16) {
        if let Some(f) = self.assets.as_ref().and_then(|a| a.items.own_item(get_item_id)).map(|i| fact(&i.name)) {
            self.facts.for_good.insert(f, 1);
        }
    }

    /// It's taken from him. Whether he had it.
    pub fn take_own_item(&mut self, name: &str) -> bool {
        self.facts.for_good.remove(&fact(name)).is_some_and(|n| n != 0)
    }

    /// Those he has, in the order of their names.
    pub fn own_items(&self) -> impl Iterator<Item = &OwnItem> {
        self.assets.iter().flat_map(|a| &a.items.own).filter(|i| self.has_own_item(&i.name))
    }
}
