//! Collision meshes with the game's `CollisionHeader` layout (`bgcheck.h`): Vec3s
//! vertices, `CollisionPoly`s, `SurfaceType` pairs and `WaterBox`es. The binary codec (from a
//! ROM file, and back for synthetic geometry) is in `oot_import::z64`.

use glam::Vec3;

/// `COLPOLY_VTX_INDEX`: which of a poly's vertex words is the index; the top 3 bits are flags.
/// The game has 16-bit words, 13 of them the index. Here they're 32, so a place of one's own can
/// have more than 8192 vertices; `game_word` is what the game has, and what's stored.
pub const VTX_INDEX_MASK: u32 = (1 << VTX_FLAGS_SHIFT) - 1;
/// Where the flags of a vertex word start.
pub const VTX_FLAGS_SHIFT: u32 = 29;
const GAME_INDEX_MASK: u16 = 0x1FFF;

/// A vertex word as the game has it: from ours, and to ours. The flags sit in the first two of the
/// three; the third is all index.
pub fn game_word(v: u32) -> u16 {
    (v & VTX_INDEX_MASK) as u16 | ((v >> VTX_FLAGS_SHIFT) as u16) << 13
}
pub fn from_game(vtx: [u16; 3]) -> [u32; 3] {
    let two = |v: u16| (v & GAME_INDEX_MASK) as u32 | ((v >> 13) as u32) << VTX_FLAGS_SHIFT;
    [two(vtx[0]), two(vtx[1]), vtx[2] as u32]
}

/// Stored as the game's words.
mod game_words {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &[u32; 3], s: S) -> Result<S::Ok, S::Error> {
        if v[0] & super::VTX_INDEX_MASK > 0x1FFF || v[1] & super::VTX_INDEX_MASK > 0x1FFF || v[2] > 0xFFFF {
            return Err(serde::ser::Error::custom("more vertices than the game's format holds"));
        }
        [super::game_word(v[0]), super::game_word(v[1]), v[2] as u16].serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u32; 3], D::Error> {
        <[u16; 3]>::deserialize(d).map(super::from_game)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct CollisionPoly {
    /// Index into `surface_types`.
    pub ty: u16,
    /// `flags_vIA`, `flags_vIB`, `vIC`. The top 3 bits of the first are the exclusion
    /// flags (`COLPOLY_IGNORE_*`), the top bits of the second are conveyor flags.
    #[serde(with = "game_words")]
    pub vtx: [u32; 3],
    /// Unit normal scaled to ±0x7FFF.
    pub normal: [i16; 3],
    /// Plane distance from the origin: `n·p + dist = 0` for points on the plane.
    pub dist: i16,
}

impl CollisionPoly {
    pub fn a(&self) -> usize {
        (self.vtx[0] & VTX_INDEX_MASK) as usize
    }
    pub fn b(&self) -> usize {
        (self.vtx[1] & VTX_INDEX_MASK) as usize
    }
    pub fn c(&self) -> usize {
        self.vtx[2] as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct SurfaceType {
    pub data: [u32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct WaterBox {
    pub x_min: i16,
    pub y_surface: i16,
    pub z_min: i16,
    pub x_length: i16,
    pub z_length: i16,
    pub properties: u32,
}

/// `BgCamInfo`: a camera setting and its data, which a surface type, a water box, a spawn or a
/// transition actor names by index. The data is `count` `Vec3s`, usually a `BgCamFuncData`
/// (position, rotation, then fov / flags / unused), empty for a NULL pointer.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct BgCamInfo {
    /// `CAM_SET_*`.
    pub setting: u16,
    pub count: i16,
    pub data: Vec<[i16; 3]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollisionHeader {
    pub min_bounds: [i16; 3],
    pub max_bounds: [i16; 3],
    pub vertices: Vec<[i16; 3]>,
    pub polys: Vec<CollisionPoly>,
    pub surface_types: Vec<SurfaceType>,
    /// `bgCamList`. The header has no count; see the codec for how far it's read.
    pub bg_cams: Vec<BgCamInfo>,
    pub water_boxes: Vec<WaterBox>,
}

/// The most vertices the game's 13 bits can name.
const GAME_VERTICES: usize = GAME_INDEX_MASK as usize + 1;
const STORED: [&str; 8] = ["min_bounds", "max_bounds", "vertices", "polys", "surface_types", "bg_cams", "water_boxes", "high_bits"];

/// Stored as the game has it. Only a header with more vertices than the game's words can name has
/// one more field: for each poly, what those words left out of its first two indices.
impl serde::Serialize for CollisionHeader {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let wide = self.vertices.len() > GAME_VERTICES;
        let low = |v: u32| v & !(VTX_INDEX_MASK ^ GAME_INDEX_MASK as u32);
        let polys: std::borrow::Cow<[CollisionPoly]> = if wide {
            self.polys.iter().map(|p| CollisionPoly { vtx: [low(p.vtx[0]), low(p.vtx[1]), p.vtx[2]], ..*p }).collect()
        } else {
            (&self.polys).into()
        };
        let mut o = s.serialize_struct("CollisionHeader", 7 + wide as usize)?;
        o.serialize_field(STORED[0], &self.min_bounds)?;
        o.serialize_field(STORED[1], &self.max_bounds)?;
        o.serialize_field(STORED[2], &self.vertices)?;
        o.serialize_field(STORED[3], &polys)?;
        o.serialize_field(STORED[4], &self.surface_types)?;
        o.serialize_field(STORED[5], &self.bg_cams)?;
        o.serialize_field(STORED[6], &self.water_boxes)?;
        if wide {
            let high: Vec<[u8; 2]> = self.polys.iter().map(|p| [(p.a() >> 13) as u8, (p.b() >> 13) as u8]).collect();
            o.serialize_field(STORED[7], &high)?;
        }
        o.end()
    }
}

impl<'de> serde::Deserialize<'de> for CollisionHeader {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> serde::de::Visitor<'de> for Fields {
            type Value = CollisionHeader;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a collision header's fields in order")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<CollisionHeader, A::Error> {
                fn next<'de, T: serde::Deserialize<'de>, A: serde::de::SeqAccess<'de>>(a: &mut A, i: usize) -> Result<T, A::Error> {
                    a.next_element()?.ok_or_else(|| serde::de::Error::missing_field(STORED[i]))
                }
                let mut h = CollisionHeader {
                    min_bounds: next(&mut a, 0)?,
                    max_bounds: next(&mut a, 1)?,
                    vertices: next(&mut a, 2)?,
                    polys: next(&mut a, 3)?,
                    surface_types: next(&mut a, 4)?,
                    bg_cams: next(&mut a, 5)?,
                    water_boxes: next(&mut a, 6)?,
                };
                if h.vertices.len() > GAME_VERTICES {
                    let high: Vec<[u8; 2]> = next(&mut a, 7)?;
                    for (p, h) in h.polys.iter_mut().zip(high) {
                        p.vtx[0] |= (h[0] as u32) << 13;
                        p.vtx[1] |= (h[1] as u32) << 13;
                    }
                }
                Ok(h)
            }
        }
        d.deserialize_struct("CollisionHeader", &STORED, Fields)
    }
}

impl CollisionHeader {
    pub fn vertex(&self, i: usize) -> Vec3 {
        let v = self.vertices[i];
        Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
    }

    pub fn triangle(&self, p: &CollisionPoly) -> [Vec3; 3] {
        [self.vertex(p.a()), self.vertex(p.b()), self.vertex(p.c())]
    }
}

/// Builds collision geometry the way the game's tools do: vertices are deduplicated, each
/// triangle's normal is the normalized cross product of its edges scaled to s16, and `dist`
/// is `-n·v0` rounded to s16.
#[derive(Debug, Default, Clone)]
pub struct CollisionBuilder {
    pub header: CollisionHeader,
    /// Each vertex's index, so deduplicating stays fast on big meshes (custom levels).
    index: std::collections::HashMap<[i16; 3], u32>,
}

impl CollisionBuilder {
    pub fn new() -> CollisionBuilder {
        CollisionBuilder::default()
    }

    /// Adds a surface type and returns its index.
    pub fn surface(&mut self, data0: u32, data1: u32) -> u16 {
        let s = SurfaceType { data: [data0, data1] };
        if let Some(i) = self.header.surface_types.iter().position(|t| *t == s) {
            return i as u16;
        }
        self.header.surface_types.push(s);
        (self.header.surface_types.len() - 1) as u16
    }

    fn vertex(&mut self, p: Vec3) -> u32 {
        let v = [p.x.round() as i16, p.y.round() as i16, p.z.round() as i16];
        if let Some(&i) = self.index.get(&v) {
            return i;
        }
        self.header.vertices.push(v);
        let i = (self.header.vertices.len() - 1) as u32;
        self.index.insert(v, i);
        i
    }

    /// Adds a triangle (counter-clockwise when viewed from the side the normal faces).
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, ty: u16) {
        let (ia, ib, ic) = (self.vertex(a), self.vertex(b), self.vertex(c));
        let (va, vb, vc) = (self.header.vertex(ia as usize), self.header.vertex(ib as usize), self.header.vertex(ic as usize));
        let n = (vb - va).cross(vc - va);
        if n.length_squared() < 1e-6 {
            return;
        }
        let n = n.normalize();
        let normal = [(n.x * 32767.0) as i16, (n.y * 32767.0) as i16, (n.z * 32767.0) as i16];
        let dist = (-n.dot(va)).round() as i16;
        self.header.polys.push(CollisionPoly { ty, vtx: [ia, ib, ic], normal, dist });
    }

    /// Adds a water box (`WaterBox`); `room` 0x3F is `WATERBOX_ROOM_ALL`.
    pub fn water_box(&mut self, x_min: i16, z_min: i16, x_length: i16, z_length: i16, y_surface: i16, room: u32) {
        self.header.water_boxes.push(WaterBox { x_min, y_surface, z_min, x_length, z_length, properties: (room & 0x3F) << 13 });
    }

    /// Adds a quad as two triangles; corners counter-clockwise from the facing side.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, ty: u16) {
        self.tri(a, b, c, ty);
        self.tri(a, c, d, ty);
    }

    pub fn finish(mut self) -> CollisionHeader {
        let h = &mut self.header;
        let mut min = [i16::MAX; 3];
        let mut max = [i16::MIN; 3];
        for v in &h.vertices {
            for k in 0..3 {
                min[k] = min[k].min(v[k]);
                max[k] = max[k].max(v[k]);
            }
        }
        if h.vertices.is_empty() {
            min = [0; 3];
            max = [0; 3];
        }
        h.min_bounds = min;
        h.max_bounds = max;
        self.header
    }
}

#[cfg(test)]
mod stored {
    use super::*;

    fn flat(n: i32) -> CollisionHeader {
        let mut b = CollisionBuilder::new();
        let ty = b.surface(1, 2);
        let at = |i: i32| Vec3::new((i % 150) as f32 * 10.0, 0.0, (i / 150) as f32 * 10.0);
        for i in (0..n).filter(|i| i % 150 != 149) {
            b.tri(at(i), at(i + 150), at(i + 1), ty);
        }
        b.header.polys[0].vtx[0] |= 5 << VTX_FLAGS_SHIFT;
        b.finish()
    }

    #[test]
    fn a_small_one_is_stored_as_it_always_was() {
        let h = flat(300);
        let as_before = (h.min_bounds, h.max_bounds, &h.vertices, &h.polys, &h.surface_types, &h.bg_cams, &h.water_boxes);
        let bytes = bincode::serialize(&h).unwrap();
        assert_eq!(bytes, bincode::serialize(&as_before).unwrap());
        assert_eq!(bincode::deserialize::<CollisionHeader>(&bytes).unwrap(), h);
    }

    #[test]
    fn a_large_one_comes_back_whole() {
        let h = flat(20_000);
        assert!(h.vertices.len() > GAME_VERTICES * 2);
        let after = (h.clone(), 77u32);
        let bytes = bincode::serialize(&after).unwrap();
        assert_eq!(bincode::deserialize::<(CollisionHeader, u32)>(&bytes).unwrap(), after);
    }
}
