//! Dynamic (actor-owned) collision, ported from `z_bgcheck.c`'s `DynaPoly_*` and
//! `BgCheck_*Dyna*` functions and `z_bg_collect.c` (carrying actors that stand on them).
//!
//! Each frame `DynaPoly_UpdateContext` transforms every registered collision header by its
//! actor's scale/rotation/position (`SkinMatrix_SetTranslateRotateYXZScale`) into one shared
//! vertex and poly list, with per-actor floor/wall/ceiling lists and a bounding sphere. The
//! entity checks in `bgcheck` test these after the static mesh. At the end of the frame
//! `DynaPoly_UpdateBgActorTransforms` stores the transform as "previous", which is what
//! `DynaPolyActor_UpdateCarriedActorPos` uses to move an actor standing on the platform by the platform's motion.

use std::sync::Arc;

use eng_math::{cos_s, is_zero, sin_s};
use glam::{Mat4, Vec3, Vec4};

use crate::collision::{CollisionHeader, CollisionPoly, VTX_INDEX_MASK};

/// `BG_ACTOR_MAX`; also `BGCHECK_SCENE`, the bg id of the static mesh.
pub const BG_ACTOR_MAX: u16 = 50;
pub const BGCHECK_SCENE: u16 = BG_ACTOR_MAX;

/// `DynaPolyActor.transformFlags`: `DYNA_TRANSFORM_POS` (1) carries actors standing on it; bit 1 also turns
/// them with it.
pub const DYNA_TRANSFORM_POS: u32 = 1;
pub const DPM_ROTATE: u32 = 2;

/// `bgActorFlags` (`bgcheck.h`): the slot holds a bg actor; it's to be freed at the next
/// `DynaPoly_UpdateContext` (`DynaPoly_DeleteBgActor`).
pub const BGACTOR_IN_USE: u8 = 1 << 0;
pub const BGACTOR_1: u8 = 1 << 1;

/// `DynaPolyActor.interactFlags` (`actor.h`): what stood on or over the bg actor since its last
/// update. Player sets the two Player flags from his floor (`DynaPoly_SetPlayerOnTop`,
/// `DynaPoly_SetPlayerAbove`); `Actor_UpdateBgCheckInfo` sets the actor flags (`func_80043334`);
/// `Actor_UpdateAll` clears them after the owner's update (`DynaPoly_UnsetAllInteractFlags`).
pub const DYNA_INTERACT_ACTOR_ON_TOP: u8 = 1 << 0;
pub const DYNA_INTERACT_PLAYER_ON_TOP: u8 = 1 << 1;
pub const DYNA_INTERACT_PLAYER_ABOVE: u8 = 1 << 2;
pub const DYNA_INTERACT_ACTOR_SWITCH_PRESSED: u8 = 1 << 3;

/// `ScaleRotPos`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScaleRotPos {
    pub scale: Vec3,
    pub rot: [i16; 3],
    pub pos: Vec3,
}

/// `SkinMatrix_SetTranslateRotateYXZScale`: T · RotYXZ · S, with `SkinMatrix_SetRotateYXZ`'s
/// entries (Math_SinS / Math_CosS). Columns-major glam matrix of the same row/column values.
pub fn srt_matrix(t: &ScaleRotPos) -> Mat4 {
    let [x, y, z] = t.rot;
    let (sy, cy) = (sin_s(y), cos_s(y));
    // Row-major entries named row·column as in MtxF (xx, xy, xz / yx ... ).
    let (mut xx, mut xy, xz, yx, mut yy, yz, mut zx, mut zy, zz);
    xx = cy;
    zx = -sy;
    if x != 0 {
        let (s, c) = (sin_s(x), cos_s(x));
        zz = cy * c;
        zy = cy * s;
        xz = sy * c;
        xy = sy * s;
        yz = -s;
        yy = c;
    } else {
        zz = cy;
        xz = sy;
        xy = 0.0;
        zy = 0.0;
        yz = 0.0;
        yy = 1.0;
    }
    if z != 0 {
        let (s, c) = (sin_s(z), cos_s(z));
        let (oxx, oxy) = (xx, xy);
        xx = oxx * c + oxy * s;
        xy = oxy * c - oxx * s;
        let (ozy, ozx) = (zy, zx);
        zx = ozx * c + ozy * s;
        zy = ozy * c - ozx * s;
        yx = yy * s;
        yy *= c;
    } else {
        yx = 0.0;
    }
    let r = Mat4::from_cols(Vec4::new(xx, yx, zx, 0.0), Vec4::new(xy, yy, zy, 0.0), Vec4::new(xz, yz, zz, 0.0), Vec4::W);
    Mat4::from_translation(t.pos) * r * Mat4::from_scale(t.scale)
}

/// What `DynaPoly_UpdateContext` reads from the owning actor each frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BgActorSource {
    pub pos: Vec3,
    pub shape_rot: [i16; 3],
    pub scale: Vec3,
    pub shape_y_offset: f32,
}

/// `BgActor` (plus the owner's `DynaPolyActor.transformFlags`, and the slot's `bgActorFlags`).
#[derive(Clone)]
pub struct BgActor {
    /// `dyna->bgActorFlags[bgId]`'s `BGACTOR_IN_USE` and `BGACTOR_1` (collision disabling is
    /// kept in `collision_disabled` and `ceiling_disabled`).
    pub flags: u8,
    pub header: Arc<CollisionHeader>,
    pub source: BgActorSource,
    pub move_flags: u32,
    pub prev: ScaleRotPos,
    pub cur: ScaleRotPos,
    pub collision_disabled: bool,
    pub ceiling_disabled: bool,
    pub poly_start: usize,
    pub vtx_start: usize,
    /// Visit order of the `DynaLookup` lists (each poly is inserted at the head).
    pub floor: Vec<u16>,
    pub wall: Vec<u16>,
    pub ceiling: Vec<u16>,
    /// `Sphere16` bounding sphere.
    pub sphere_center: [i16; 3],
    pub sphere_radius: i16,
    pub min_y: f32,
    pub max_y: f32,
    /// The owner's `interactFlags` (`DYNA_INTERACT_*`). A `Cell`, since the C sets them from
    /// code that only reads the collision (`Actor_UpdateBgCheckInfo`, Player's floor check).
    pub interact_flags: std::cell::Cell<u8>,
    /// The owner's `DynaPolyActor.unk_150`, `unk_154` and `unk_158`: the push or pull on it.
    /// Player at its wall adds his force to `unk_150` (2 pushing, -2 pulling) and sets `unk_158` to
    /// his yaw (`func_8002DFA4`); the owner reads them in its update and zeroes `unk_150` when it's
    /// done with them. Cells, as the interact flags: Player writes them while he only reads the
    /// collision.
    pub unk_150: std::cell::Cell<f32>,
    pub unk_154: std::cell::Cell<f32>,
    pub unk_158: std::cell::Cell<i16>,
}

/// `DynaCollisionContext`.
#[derive(Default, Clone)]
pub struct Dyna {
    pub actors: Vec<BgActor>,
    pub polys: Vec<CollisionPoly>,
    /// `vtxList` (Vec3s), and the same as floats for the geometry tests.
    pub verts_s: Vec<[i16; 3]>,
    pub verts: Vec<Vec3>,
    invalidate: bool,
    /// More than the original's `BG_ACTOR_MAX`: ids go on past it (which stays the static mesh's).
    pub unlimited: bool,
}

impl BgActor {
    /// `bgActorFlags & BGACTOR_IN_USE`: the slot is in the lookup (a deleted one stays in it
    /// until the next `DynaPoly_UpdateContext`).
    pub fn in_use(&self) -> bool {
        self.flags & BGACTOR_IN_USE != 0
    }

    pub fn sphere_center(&self) -> Vec3 {
        Vec3::new(self.sphere_center[0] as f32, self.sphere_center[1] as f32, self.sphere_center[2] as f32)
    }

    /// `Math3D_XZInSphere`.
    pub fn xz_in_sphere(&self, x: f32, z: f32) -> bool {
        let dx = self.sphere_center[0] as f32 - x;
        let dz = self.sphere_center[2] as f32 - z;
        let r = self.sphere_radius as f32;
        dx * dx + dz * dz <= r * r
    }
}

impl Dyna {
    /// `DynaPoly_SetBgActor` + `BgActor_SetActor`: registers `header` for an actor in the first
    /// free slot and returns its bg id, or `BG_ACTOR_MAX` when all 50 are taken. The previous
    /// transform's x rotation is offset by one so the first update always expands it.
    pub fn set_bg_actor(&mut self, header: Arc<CollisionHeader>, source: BgActorSource, move_flags: u32) -> u16 {
        const SCENE: usize = BGCHECK_SCENE as usize;
        let slot = self.actors.iter().enumerate().position(|(i, a)| !a.in_use() && i != SCENE).unwrap_or(self.actors.len());
        if slot >= SCENE && !(self.unlimited && slot < u16::MAX as usize) {
            log::warn!("DynaPolyInfo_setActor(): no free dynamic polygon index");
            return BG_ACTOR_MAX;
        }
        let cur = ScaleRotPos { scale: source.scale, rot: source.shape_rot, pos: source.pos };
        let mut prev = cur;
        prev.rot[0] = prev.rot[0].wrapping_sub(1);
        let a = BgActor {
            flags: BGACTOR_IN_USE,
            header,
            source,
            move_flags,
            prev,
            cur,
            collision_disabled: false,
            ceiling_disabled: false,
            poly_start: 0,
            vtx_start: 0,
            floor: Vec::new(),
            wall: Vec::new(),
            ceiling: Vec::new(),
            sphere_center: [0; 3],
            sphere_radius: 0,
            min_y: 0.0,
            max_y: 0.0,
            // DynaPolyActor_Init's interactFlags = 0, unk_150 = unk_154 = 0 (and unk_158 the
            // zeroed actor's).
            interact_flags: std::cell::Cell::new(0),
            unk_150: std::cell::Cell::new(0.0),
            unk_154: std::cell::Cell::new(0.0),
            unk_158: std::cell::Cell::new(0),
        };
        if slot == SCENE {
            // Nothing's ever there: it's the static mesh's id.
            self.actors.push(BgActor { flags: 0, ..a });
            return self.set_bg_actor(self.actors[SCENE].header.clone(), source, move_flags);
        }
        if slot == self.actors.len() {
            self.actors.push(a);
        } else {
            self.actors[slot] = a;
        }
        self.invalidate = true;
        slot as u16
    }

    /// `DynaPoly_InvalidateLookup`: the next `DynaPoly_UpdateContext` rebuilds the lookup whole.
    pub fn invalidate_lookup(&mut self) {
        self.invalidate = true;
    }

    /// `DynaPoly_DeleteBgActor`: marks bg actor `bg` for deletion (`BGACTOR_1`). It keeps
    /// colliding until the next `DynaPoly_UpdateContext` frees the slot. An id that isn't a
    /// bg actor in use (`BGACTOR_NEG_ONE`, a failed `set_bg_actor`) is ignored, as the C only
    /// logs it.
    pub fn delete_bg_actor(&mut self, bg: u16) {
        match self.actors.get_mut(bg as usize) {
            // DynaPoly_GetActor: NULL for a slot not in use or already marked.
            Some(a) if a.in_use() && a.flags & BGACTOR_1 == 0 => a.flags |= BGACTOR_1,
            _ => log::debug!("DynaPolyInfo_delReserve(): index {bg} isn't a bg actor in use"),
        }
    }

    /// `DynaPoly_GetActor`'s test: `bg` is a bg actor in use and not marked for deletion.
    pub fn is_bg_actor(&self, bg: u16) -> bool {
        self.actors.get(bg as usize).is_some_and(|a| a.in_use() && a.flags & BGACTOR_1 == 0)
    }

    /// `DynaPoly_DisableCollision` / `DynaPoly_EnableCollision` (`BGACTOR_COLLISION_DISABLED`):
    /// the bg actor stops or starts colliding from the next `DynaPoly_UpdateContext`.
    pub fn set_collision_disabled(&mut self, bg: u16, disabled: bool) {
        // DynaPoly_IsBgIdBgActor: any id below BG_ACTOR_MAX.
        if let Some(a) = self.actors.get_mut(bg as usize) {
            a.collision_disabled = disabled;
            self.invalidate = true;
        }
    }

    /// `DynaPoly_DisableCeilingCollision` (`BGACTOR_CEILING_COLLISION_DISABLED`): its
    /// ceilings aren't in the lookup.
    pub fn disable_ceiling_collision(&mut self, bg: u16) {
        if let Some(a) = self.actors.get_mut(bg as usize) {
            a.ceiling_disabled = true;
            self.invalidate = true;
        }
    }

    /// Sets `flag` (`DYNA_INTERACT_*`) on bg actor `bg`, if it's one in use (`DynaPoly_GetActor`
    /// non-NULL): `DynaPolyActor_SetActorOnTop`, `_SetPlayerOnTop`, `_SetPlayerAbove`,
    /// `_SetSwitchPressed`, reached through `DynaPoly_SetPlayerOnTop` and the like.
    pub fn set_interact_flag(&self, bg: u16, flag: u8) {
        if self.is_bg_actor(bg) {
            let a = &self.actors[bg as usize];
            a.interact_flags.set(a.interact_flags.get() | flag);
        }
    }

    /// `func_80043334` (`Actor_UpdateBgCheckInfo`'s floor): an actor on bg actor `bg`; one with
    /// `ACTOR_FLAG_CAN_PRESS_SWITCHES` presses it too.
    pub fn set_actor_on_top(&self, bg: u16, can_press_switches: bool) {
        // DynaPoly_IsBgIdBgActor, then DynaPoly_GetActor.
        self.set_interact_flag(bg, DYNA_INTERACT_ACTOR_ON_TOP);
        if can_press_switches {
            self.set_interact_flag(bg, DYNA_INTERACT_ACTOR_SWITCH_PRESSED);
        }
    }

    /// `DynaPolyActor_IsActorOnTop`, `_IsPlayerOnTop`, `_IsPlayerAbove`, `_IsSwitchPressed`:
    /// whether bg actor `bg`'s `interactFlags` has `flag`.
    pub fn interact_flag(&self, bg: u16, flag: u8) -> bool {
        self.actors.get(bg as usize).is_some_and(|a| a.interact_flags.get() & flag != 0)
    }

    /// Bg actor `bg`'s `dyna.unk_150` (0 for an id that isn't a bg actor).
    pub fn unk_150(&self, bg: u16) -> f32 {
        self.actors.get(bg as usize).map_or(0.0, |a| a.unk_150.get())
    }

    /// Sets bg actor `bg`'s `dyna.unk_150` (the owner's write: `this->dyna.unk_150 = 0.0f`).
    pub fn set_unk_150(&self, bg: u16, v: f32) {
        if let Some(a) = self.actors.get(bg as usize) {
            a.unk_150.set(v);
        }
    }

    /// Bg actor `bg`'s `dyna.unk_154`.
    pub fn unk_154(&self, bg: u16) -> f32 {
        self.actors.get(bg as usize).map_or(0.0, |a| a.unk_154.get())
    }

    /// Sets bg actor `bg`'s `dyna.unk_154`.
    pub fn set_unk_154(&self, bg: u16, v: f32) {
        if let Some(a) = self.actors.get(bg as usize) {
            a.unk_154.set(v);
        }
    }

    /// Bg actor `bg`'s `dyna.unk_158` (the yaw it's pushed along).
    pub fn unk_158(&self, bg: u16) -> i16 {
        self.actors.get(bg as usize).map_or(0, |a| a.unk_158.get())
    }

    /// `z_actor.c`'s `func_8002DF90`: `unk_150` and `unk_154` zeroed.
    #[allow(non_snake_case)]
    pub fn func_8002DF90(&self, bg: u16) {
        self.set_unk_150(bg, 0.0);
        self.set_unk_154(bg, 0.0);
    }

    /// `z_actor.c`'s `func_8002DFA4` on `DynaPoly_GetActor(bg)`: `arg1` added to `unk_150`, `unk_158`
    /// set to `arg2`. Nothing for an id that isn't a bg actor in use (`DynaPoly_GetActor`'s NULL).
    #[allow(non_snake_case)]
    pub fn func_8002DFA4(&self, bg: u16, arg1: f32, arg2: i16) {
        if self.is_bg_actor(bg) {
            let a = &self.actors[bg as usize];
            a.unk_150.set(a.unk_150.get() + arg1);
            a.unk_158.set(arg2);
        }
    }

    /// `DynaPoly_UnsetAllInteractFlags` (after the owner's update in `Actor_UpdateAll`):
    /// `DynaPolyActor_UnsetAllInteractFlags` on bg actor `bg`, if it's in use.
    pub fn unset_all_interact_flags(&self, bg: u16) {
        if let Some(a) = self.actors.get(bg as usize)
            && a.in_use()
        {
            a.interact_flags.set(0);
        }
    }

    /// A write into a collision header that bg actors share: the C's bg actors point at their
    /// object's `CollisionHeader` (`DynaPoly_SetBgActor`), so an actor that rewrites its object's
    /// vertices (`BgYdanSp_UpdateFloorWebCollision`) changes them for every bg actor made from
    /// it. Every bg actor in use whose header is `old` (the same `Arc`) now has `new`. Nothing
    /// is rebuilt here, as in the C: `DynaPoly_UpdateContext` reads the header again only for a
    /// bg actor whose transform changed since last frame, or when the lookup is invalidated
    /// (`DynaPoly_AddBgActorToLookup`); one standing still keeps the vertices it last expanded.
    pub fn replace_shared_header(&mut self, old: &Arc<CollisionHeader>, new: Arc<CollisionHeader>) {
        for a in self.actors.iter_mut().filter(|a| a.in_use() && Arc::ptr_eq(&a.header, old)) {
            a.header = new.clone();
        }
    }

    /// The owning actor's per-frame state (what its `update` changed).
    pub fn set_source(&mut self, bg: u16, source: BgActorSource) {
        if let Some(a) = self.actors.get_mut(bg as usize) {
            a.source = source;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.actors.is_empty()
    }

    /// `DynaPoly_UpdateContext` (after the BG category's actors update): frees the slots
    /// marked by `delete_bg_actor` (`BgActor_Initialize`), then adds every slot in use to the
    /// lookup. (Its second case, an actor killed without deleting its bg actor, can't happen
    /// here: the actor's destroy deletes it.)
    pub fn update_context(&mut self) {
        for a in &mut self.actors {
            a.floor.clear();
            a.wall.clear();
            a.ceiling.clear();
            if a.flags & BGACTOR_1 != 0 {
                a.flags = 0;
                a.collision_disabled = false;
                a.ceiling_disabled = false;
                self.invalidate = true;
            }
        }
        let (mut vtx_start, mut poly_start) = (0usize, 0usize);
        for i in 0..self.actors.len() {
            if self.actors[i].in_use() {
                self.add_to_lookup(i, &mut vtx_start, &mut poly_start);
            }
        }
        self.invalidate = false;
    }

    /// `DynaPoly_UpdateBgActorTransforms` (end of `Actor_UpdateAll`).
    pub fn update_prev_transforms(&mut self) {
        for a in self.actors.iter_mut().filter(|a| a.in_use()) {
            a.prev = a.cur;
        }
    }

    /// `DynaPoly_AddBgActorToLookup` (`DynaPolyInfo_expandSRT`).
    fn add_to_lookup(&mut self, i: usize, vtx_start: &mut usize, poly_start: &mut usize) {
        let invalidate = self.invalidate;
        let a = &mut self.actors[i];
        a.floor.clear();
        a.wall.clear();
        a.ceiling.clear();
        a.poly_start = *poly_start;
        a.vtx_start = *vtx_start;
        let mut pos = a.source.pos;
        pos.y += a.source.shape_y_offset * a.source.scale.y;
        a.cur = ScaleRotPos { scale: a.source.scale, rot: a.source.shape_rot, pos };
        if a.collision_disabled {
            return;
        }
        let h = a.header.clone();
        let (np, nv) = (h.polys.len(), h.vertices.len());
        if self.polys.len() < *poly_start + np {
            self.polys.resize(*poly_start + np, CollisionPoly::default());
        }
        if self.verts_s.len() < *vtx_start + nv {
            self.verts_s.resize(*vtx_start + nv, [0; 3]);
            self.verts.resize(*vtx_start + nv, Vec3::ZERO);
        }
        let head = |list: &mut Vec<u16>, id: usize| list.insert(0, id as u16);
        if !invalidate && a.prev == a.cur {
            // Unchanged: rebuild the lists from last frame's polys.
            for pi in *poly_start..*poly_start + np {
                let ny = self.polys[pi].normal[1];
                if ny > (0.5f32 * 32767.0) as i16 {
                    head(&mut a.floor, pi);
                } else if ny < (-0.8f32 * 32767.0) as i16 {
                    if !a.ceiling_disabled {
                        head(&mut a.ceiling, pi);
                    }
                } else {
                    head(&mut a.wall, pi);
                }
            }
        } else {
            let m = srt_matrix(&a.cur);
            let inv_n = 1.0 / nv as f32;
            let mut center = Vec3::ZERO;
            for k in 0..nv {
                let v = h.vertices[k];
                let t = mtx_mult_xyz(&m, Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32));
                // BgCheck_Vec3fToVec3s truncates.
                let s = [t.x as i16, t.y as i16, t.z as i16];
                self.verts_s[*vtx_start + k] = s;
                self.verts[*vtx_start + k] = Vec3::new(s[0] as f32, s[1] as f32, s[2] as f32);
                if k == 0 {
                    a.min_y = t.y;
                    a.max_y = t.y;
                } else if t.y < a.min_y {
                    a.min_y = t.y;
                } else if a.max_y < t.y {
                    a.max_y = t.y;
                }
                center += t;
            }
            center *= inv_n;
            a.sphere_center = [center.x as i16, center.y as i16, center.z as i16];
            let mut r2 = -100.0f32;
            for k in 0..nv {
                let d = self.verts[*vtx_start + k].distance_squared(center);
                if r2 < d {
                    r2 = d;
                }
            }
            a.sphere_radius = (r2.sqrt() * 1.1) as i16;
            for k in 0..np {
                let mut p = h.polys[k];
                let vs = *vtx_start as u32;
                p.vtx[0] = ((p.vtx[0] & VTX_INDEX_MASK) + vs) | (p.vtx[0] & !VTX_INDEX_MASK);
                p.vtx[1] = ((p.vtx[1] & VTX_INDEX_MASK) + vs) | (p.vtx[1] & !VTX_INDEX_MASK);
                p.vtx[2] = vs + p.vtx[2];
                let (va, vb, vc) = (self.verts[p.a()], self.verts[p.b()], self.verts[p.c()]);
                // Math3D_SurfaceNorm.
                let mut n = (vb - va).cross(vc - va);
                let mag = n.length();
                if !is_zero(mag) {
                    n *= 1.0 / mag;
                    p.normal = [(n.x * 32767.0) as i16, (n.y * 32767.0) as i16, (n.z * 32767.0) as i16];
                }
                p.dist = (-n.dot(va)) as i16;
                let id = *poly_start + k;
                self.polys[id] = p;
                if n.y > 0.5 {
                    head(&mut a.floor, id);
                } else if n.y < -0.8 {
                    head(&mut a.ceiling, id);
                } else {
                    head(&mut a.wall, id);
                }
            }
        }
        *poly_start += np;
        *vtx_start += nv;
    }

    /// `DynaPolyActor_TransformCarriedActor`: moves (and with `DPM_ROTATE`, turns) an actor standing on bg actor
    /// `bg` by the platform's motion since last frame. Returns the new position and the yaw
    /// change (`DynaPolyActor_UpdateCarriedActorPos`, `DynaPolyActor_UpdateCarriedActorRotY`).
    pub fn carry(&self, bg: u16, pos: Vec3) -> Option<(Vec3, i16)> {
        let a = self.actors.get(bg as usize)?;
        let mut out = pos;
        let mut dyaw = 0i16;
        let mut moved = false;
        if a.move_flags & DYNA_TRANSFORM_POS != 0 {
            // SkinMatrix_Invert fails (returns 2) only for singular matrices.
            let prev = srt_matrix(&a.prev);
            if prev.determinant() != 0.0 {
                let local = mtx_mult_xyz(&prev.inverse(), pos);
                out = mtx_mult_xyz(&srt_matrix(&a.cur), local);
            }
            moved = true;
        }
        if a.move_flags & DPM_ROTATE != 0 {
            dyaw = a.cur.rot[1].wrapping_sub(a.prev.rot[1]);
            moved = true;
        }
        moved.then_some((out, dyaw))
    }
}

/// `SkinMatrix_Vec3fMtxFMultXYZ`.
pub fn mtx_mult_xyz(m: &Mat4, v: Vec3) -> Vec3 {
    let r = |i: usize| m.row(i);
    let f = |row: Vec4| row.w + ((v.x * row.x) + (v.y * row.y) + (v.z * row.z));
    Vec3::new(f(r(0)), f(r(1)), f(r(2)))
}

/// `Math3D_LineVsSph`.
pub fn line_vs_sph(center: Vec3, radius: i16, a: Vec3, b: Vec3) -> bool {
    let r = radius as f32;
    // Math3D_PointInSph: Math3D_DistXYZ16toF(center, point) < radius.
    if center.distance(a) < r || center.distance(b) < r {
        return true;
    }
    let d = b - a;
    let len_sq = d.x * d.x + d.y * d.y + d.z * d.z;
    if is_zero(len_sq) {
        return false;
    }
    let t = ((center.x - a.x) * d.x + (center.y - a.y) * d.y + (center.z - a.z) * d.z) / len_sq;
    if !(0.0..=1.0).contains(&t) {
        return false;
    }
    let p = d * t + a;
    (p - center).length_squared() <= r * r
}
