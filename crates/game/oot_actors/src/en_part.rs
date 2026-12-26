//! `En_Part` (`ovl_En_Part/z_en_part.c`): a piece of a dying enemy (a limb's list), thrown off
//! and fading in a puff; and `z_actor.c`'s `BodyBreak`, which takes an enemy's limbs' matrices
//! and lists as it's drawn and spawns them as parts (GAME-06 milestone 4).
//!
//! Its params are the kind. 0 drifts and falls; 1, 4, 9, 10, 14 fly up and puff out (14 on fire);
//! 2 flies up; 3 and 11 jump out (11 on fire); 5 to 8 an Iron Knuckle's armour sliding off; 12 and
//! 13 fall and stay (13 till its maker goes); a part spawned by `Actor_SpawnPartsOnDeath`-like
//! callers with action 2 is a shock wave (`func_80ACE5C8`) or a Stalfos' head (`func_80ACE7E8`).
//!
//! The whole overlay is ported. The Iron Knuckle's armour (`object_ik`'s lists) has its colours on
//! segments 8 to 10 by kind, 5 to 7 (a bake of each). The Tektite's body (`object_tite_DL_002FF0`, the one list of
//! `object_tite` on segments 8 to 10) gets the blue's textures as kind 9 and the red's as kind 10
//! (a bake of each); another kind leaves the segments as the last draw set them, which the bake
//! can't keep: it draws the red's (logged). `func_8002EBCC` (the lists' shine) isn't, as for
//! every actor. A part's list is a limb's, which the pack keeps only in its skeleton's mesh: every
//! ported enemy's breakable limbs are baked on their own (`bakes`).
//!
//! Params: `params` whole, the kind (`BodyBreak_SpawnParts`' `type`: -1 `En_Mb`'s, bouncing; 0
//! drifts and falls; 1 the Stalchild's, 2, 4, 9 and 10 (the blue and red Tektites') fly up, all
//! but 2 puffing out; 3 and 11 the Bubble's, jumping out, 11 on fire; 5 to 8 the Iron Knuckles'
//! armour; 12 and 13 fall and stay, 13 till its maker goes; 14 flies up on fire). Never placed:
//! the enemies spawn it as they die. `rot.z` at its spawn is the object slot its list is drawn
//! from (`Actor_Spawn` takes it for `ACTOR_EN_PART` alone and zeroes it).
//! Flags: none.

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::smooth_step_to_f;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::sys_matrix::MtxF;

/// `ACTOR_EN_PART` (`actor_table.h`: 0x0007).
pub const ACTOR_EN_PART: i16 = 0x0007;

/// `En_Part_Profile`: `ACTORCAT_ITEMACTION`, `ACTOR_FLAG_UPDATE_CULLING_DISABLED`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_PART, name: "En_Part", category: ACTORCAT_ITEMACTION, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// `this->actor.params`: the kind, as its maker passes it.
pub const KIND: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-1, "En_Mb's: bounces (func_800358DC, action 2)"),
        (0, "drifts and falls"),
        (1, "flies up and puffs out (the Stalchild's)"),
        (2, "flies up"),
        (3, "jumps out (the Bubble's)"),
        (4, "flies up and puffs out (Nabooru's Iron Knuckle)"),
        (5, "armour sliding off (the silver Iron Knuckle's)"),
        (6, "armour sliding off (the black Iron Knuckle's)"),
        (7, "armour sliding off (the white Iron Knuckle's)"),
        (8, "armour sliding off"),
        (9, "flies up and puffs out (the blue Tektite's)"),
        (10, "flies up and puffs out (the red Tektite's)"),
        (11, "jumps out on fire (the Bubble's)"),
        (12, "falls and stays"),
        (13, "falls and stays till its maker goes"),
        (14, "flies up on fire and puffs out"),
    ]),
    "how the piece is thrown off and goes",
);

/// En_Part's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND], flags: &[], todo: false, objects: &[], texts: &[] };


/// `NA_SE_EN_MONBLIN_GNDWAVE`, `NA_SE_EN_STAL_DAMAGE` (`enemybank_table.h`).
const NA_SE_EN_MONBLIN_GNDWAVE: u16 = 0x38E0;
const NA_SE_EN_STAL_DAMAGE: u16 = 0x383A;

/// A display list: its object file and symbol.
pub type DList = (&'static str, &'static str);

/// `object_ik_DL_015380`: the Iron Knuckle's piece that slides the other way.
const OBJECT_IK_DL_015380: DList = (crate::en_ik::OBJECT, crate::en_ik::CHEST_ARMOR_BACK_DL);

/// The bake of a piece of the Iron Knuckle's armour as kind 5 (the silver one's), 6 (the black's) or 7
/// (the white's).
pub fn ik_armor_bake_name(symbol: &str, kind: i16) -> String {
    format!("{}/{kind}", part_bake_name(crate::en_ik::OBJECT, symbol))
}

/// A part's bake: its list after `Gfx_SetupDL_25Opa`.
pub fn part_bake_name(file: &str, symbol: &str) -> String {
    format!("En_Part/{file}/{symbol}")
}

/// `object_tite_DL_002FF0`: the Tektite's body, its list on segments 8 to 10.
pub const OBJECT_TITE_DL_002FF0: DList = (crate::en_tite::OBJECT, "object_tite_DL_002FF0");

/// The bake of the Tektite's body as kind 9 (the blue's textures, `blue`) or 10 (the red's).
pub fn tite_body_bake_name(blue: bool) -> String {
    format!("{}/{}", part_bake_name(OBJECT_TITE_DL_002FF0.0, OBJECT_TITE_DL_002FF0.1), if blue { "blue" } else { "red" })
}

/// The parts the ported enemies break into: the Stalchild's limbs, the Bubble's, the Tektite's (its
/// body twice, with the blue's and the red's textures), the Stalfos', the Iron Knuckle's chest armour
/// in each type's colours.
pub fn bakes() -> Vec<MeshBake> {
    let dl = |file: &str, sym: &str| MeshBake {
        name: part_bake_name(file, sym),
        object: file.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::DLists(vec![(file.into(), sym.into())]),
    };
    let mut v: Vec<MeshBake> = crate::en_skb::LIMB_DLISTS.iter().flatten().map(|sym| dl(crate::en_skb::OBJECT, sym)).collect();
    v.extend(crate::en_tite::DLISTS.iter().filter(|&&s| s != OBJECT_TITE_DL_002FF0.1).map(|sym| dl(crate::en_tite::OBJECT, sym)));
    v.extend(crate::en_test::LIMB_DLISTS.iter().map(|(_, sym)| dl(crate::en_test::OBJECT, sym)));
    v.extend(crate::en_bb::LIMB_DLISTS.iter().flatten().map(|sym| dl(crate::en_bb::OBJECT, sym)));
    for blue in [true, false] {
        v.push(MeshBake {
            name: tite_body_bake_name(blue),
            object: crate::en_tite::OBJECT.into(),
            segments: crate::en_tite::texture_segments(blue),
            prelude: Vec::new(),
            body: BakeBody::DLists(vec![(OBJECT_TITE_DL_002FF0.0.into(), OBJECT_TITE_DL_002FF0.1.into())]),
        });
    }
    for symbol in [crate::en_ik::CHEST_ARMOR_FRONT_DL, crate::en_ik::CHEST_ARMOR_BACK_DL] {
        for kind in 5..=7 {
            v.push(MeshBake { name: ik_armor_bake_name(symbol, kind), segments: crate::en_ik::color_segments(kind as usize - 4), ..dl(crate::en_ik::OBJECT, symbol) });
        }
    }
    v
}

pub struct EnPart {
    pub actor: Actor,
    pub action: u8,
    pub timer: i16,
    /// `displayList`.
    pub display_list: Option<DList>,
    pub rot_z: f32,
    pub rot_z_speed: f32,
}

impl EnPart {
    /// `EnPart_Init`: nothing (its spawner sets its list, rotation and scale).
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnPart { actor, action: 0, timer: 0, display_list: None, rot_z: 0.0, rot_z_speed: 0.0 })
    }

    /// `func_80ACDDE8`: the kind's throw.
    fn func_80acdde8(&mut self, play: &mut PlayState) {
        let mut sign = 1.0;
        self.action = 1;
        self.actor.world_rot.y = (play.rand.zero_one() * 20000.0) as i32 as i16;
        let a = &mut self.actor;
        match KIND.get(a.params) {
            0 => {
                a.velocity.y = 0.0;
                a.gravity = -0.3 - play.rand.zero_one() * 0.5;
                self.rot_z_speed = 0.3;
                self.timer = 25;
                self.actor.speed_xz = (play.rand.zero_one() - 0.5) * 2.0;
            }
            12 | 13 => {
                if KIND.get(self.actor.params) == 13 {
                    self.timer = 400;
                }
                let a = &mut self.actor;
                a.speed_xz = play.rand.centered_float(6.0);
                a.home_pos = a.world_pos;
                self.timer += 60;
                let a = &mut self.actor;
                a.velocity.y = play.rand.zero_one() * 5.0 + 4.0;
                a.gravity = -0.6 - play.rand.zero_one() * 0.5;
                self.rot_z_speed = 0.15;
            }
            14 | 1 | 4 | 9 | 10 | 2 => {
                if KIND.get(a.params) == 14 {
                    let pos = a.world_pos;
                    if let Some(me) = play.cur_actor {
                        let r = self.actor.shape_rot;
                        let actor = oot_game::effect::SsActor { handle: me, world_pos: pos, shape_rot: [r.x, r.y, r.z] };
                        play.with_ss(|s| s.en_fire_spawn_vec3f(Some(actor), pos, 40, 0x8001u16 as i16, 0, -1));
                    }
                }
                if KIND.get(self.actor.params) != 2 {
                    self.timer += (play.rand.zero_one() * 17.0) as i16 + 5;
                }
                let a = &mut self.actor;
                a.velocity.y = play.rand.zero_one() * 5.0 + 4.0;
                a.gravity = -0.6 - play.rand.zero_one() * 0.5;
                self.rot_z_speed = 0.15;
            }
            11 | 3 => {
                if KIND.get(a.params) == 11 {
                    let pos = a.world_pos;
                    if let Some(me) = play.cur_actor {
                        let r = self.actor.shape_rot;
                        let actor = oot_game::effect::SsActor { handle: me, world_pos: pos, shape_rot: [r.x, r.y, r.z] };
                        play.with_ss(|s| s.en_fire_spawn_vec3f(Some(actor), pos, 40, 0x8001u16 as i16, 0, -1));
                    }
                }
                let a = &mut self.actor;
                a.speed_xz = (play.rand.zero_one() - 0.5) * 3.0;
                self.timer = (play.rand.zero_one() * 17.0) as i16 + 10;
                let a = &mut self.actor;
                a.velocity.y = play.rand.zero_one() * 3.0 + 8.0;
                a.gravity = -0.6 - play.rand.zero_one() * 0.3;
                self.rot_z_speed = 0.15;
            }
            5..=8 => {
                if let Some(p) = a.parent.and_then(|h| play.actors.actor(h)) {
                    self.actor.world_rot.y = p.shape_rot.y;
                }
                if self.display_list == Some(OBJECT_IK_DL_015380) {
                    sign = -1.0;
                }
                let a = &mut self.actor;
                a.velocity.y = 0.0;
                a.speed_xz = 6.0 * sign;
                a.gravity = -1.2;
                self.rot_z_speed = 0.15 * sign;
                a.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
                self.timer = 18;
            }
            _ => {}
        }
    }

    /// `func_80ACE13C`: 12 and 13 fall till they land (13 forgets a gone maker); the others, their
    /// time out, puff out (white with green or blue, or bubbles, or five blue puffs) and go.
    fn func_80ace13c(&mut self, play: &mut PlayState) {
        let zero = Vec3::ZERO;
        let p = KIND.get(self.actor.params);
        if p == 12 || p == 13 {
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info(&play.col, 5.0, 15.0, 0.0, flags);
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 || self.actor.world_pos.y <= self.actor.floor_height {
                self.action = 4;
                self.actor.speed_xz = 0.0;
                self.actor.gravity = 0.0;
                self.actor.velocity.y = 0.0;
            }
            if p == 13 && self.actor.parent.is_some_and(|h| play.actors.actor(h).is_none_or(|a| a.killed)) {
                self.actor.parent = None;
            }
        } else if self.timer <= 0 {
            let scale = ((self.actor.scale.y * 100.0) as i16).wrapping_mul(40);
            let pos = self.actor.world_pos;
            match p {
                1 | 9 | 10 | 14 => play.with_ss(|s| s.dead_db_spawn(pos, zero, zero, scale, 7, [255, 255, 255, 255], [0, 255, 0], 1, 9, 1)),
                3 | 11 => play.with_ss(|s| s.dead_db_spawn(pos, zero, zero, scale, 7, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1)),
                4 => {
                    // Eight bubbles about the part (60 across, 50 up and down from its model's
                    // offset), rising at 1 to 2, profile 0, wobbling, 25 frames.
                    let (mut velocity, accel) = (Vec3::ZERO, Vec3::ZERO);
                    let y_offset = self.actor.shape_y_offset * self.actor.scale.y;
                    play.with_ss(|s| {
                        for _ in 0..8 {
                            let x = pos.x + s.rand.centered_float(60.0);
                            let y = pos.y + y_offset + s.rand.centered_float(50.0);
                            let z = pos.z + s.rand.centered_float(60.0);
                            velocity.y = s.rand.zero_one() + 1.0;
                            let scale = s.rand.s16_offset(80, 100);
                            s.dt_bubble_spawn_color_profile(Vec3::new(x, y, z), velocity, accel, scale, 25, 0, 1);
                        }
                    });
                }
                5..=8 => {
                    for _ in 0..5 {
                        let x = pos.x + play.rand.centered_float(25.0);
                        let y = pos.y + play.rand.centered_float(40.0);
                        let z = pos.z + play.rand.centered_float(25.0);
                        let at = Vec3::new(x, y, z);
                        play.with_ss(|s| s.dead_db_spawn(at, zero, zero, 40, 7, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1));
                    }
                }
                _ => {}
            }
            self.actor.kill();
            return;
        }
        self.timer -= 1;
        self.rot_z += self.rot_z_speed;
    }

    /// `func_80ACE5C8`: a shock wave along the ground for its timer: Link within 40 is hurt half a
    /// heart (unless invincible) and knocked back from its maker; dust, a piece, the rumble.
    fn func_80ace5c8(&mut self, play: &mut PlayState) {
        self.timer -= 1;
        if self.timer == 0 {
            self.actor.kill();
            return;
        }
        let mut velocity = Vec3::new(0.0, 8.0, 0.0);
        let accel = Vec3::new(0.0, -1.5, 0.0);
        if self.actor.xyz_dist_to_player_sq.sqrt() <= 40.0 {
            let ph = play.player;
            let prev = ph.and_then(|h| play.actors.downcast::<crate::player::Player>(h)).map(|p| p.invincibility_timer).unwrap_or(0);
            if prev <= 0 {
                if let Some(p) = ph.and_then(|h| play.actors.downcast_mut::<crate::player::Player>(h)) {
                    let was = p.invincibility_timer;
                    p.invincibility_timer = 0;
                    if was > -40 {
                        crate::player::play_damage_player(play, -8);
                    }
                }
            }
            if let Some(parent) = self.actor.parent.and_then(|h| play.actors.actor(h)).cloned() {
                actor_set_player_knockback_large_no_damage(play, (650.0 - parent.xz_dist_to_player) * 0.04 + 4.0, parent.world_rot.y, 8.0);
            }
            if let Some(p) = ph.and_then(|h| play.actors.downcast_mut::<crate::player::Player>(h)) {
                p.invincibility_timer = prev;
            }
            self.timer = 1;
        }
        let pos = self.actor.world_pos;
        oot_game::actor_ctx::func_80033480(play, pos, 0.0, 1, 300, 150, 1);
        velocity.x = play.rand.centered_float(16.0);
        let scale = ((play.rand.zero_one() * 5.0 + 12.0) * 2.0) as i32 as i16;
        play.with_ss(|s| s.hahen_spawn(pos, velocity, accel, 20, scale, -1, 10, None));
        audio_play_actor_sfx2(play, NA_SE_EN_MONBLIN_GNDWAVE - oot_game::audio::sfx::SFX_FLAG);
    }

    /// `func_80ACE7E8`: a Stalfos' head waiting to go back: its maker gone, a green puff and it
    /// goes; its timer out, it eases home and tells its maker; it goes when its maker is alive.
    fn func_80ace7e8(&mut self, play: &mut PlayState) {
        let parent = self.actor.parent.and_then(|h| play.actors.actor(h)).filter(|a| !a.killed).cloned();
        let Some(parent) = parent else {
            let scale = ((self.actor.scale.y * 100.0) as i16).wrapping_mul(40);
            let pos = self.actor.world_pos;
            play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, scale, 7, [255, 255, 255, 255], [0, 255, 0], 1, 9, 1));
            self.actor.kill();
            return;
        };
        if self.timer == 0 {
            let home = self.actor.home_pos;
            let a = &mut self.actor;
            let mut sum = smooth_step_to_f(&mut a.world_pos.x, home.x, 1.0, 5.0, 0.0);
            sum += smooth_step_to_f(&mut a.world_pos.y, home.y, 1.0, 5.0, 0.0);
            sum += smooth_step_to_f(&mut a.world_pos.z, home.z, 1.0, 5.0, 0.0);
            sum += smooth_step_to_f(&mut self.rot_z, 0.0, 1.0, 0.25, 0.0);
            if sum == 0.0 {
                if let Some(p) = self.actor.parent.and_then(|h| play.actors.actor_mut(h)) {
                    p.home_rot.x = p.home_rot.x.wrapping_sub(1);
                }
                self.timer -= 1;
                audio_play_actor_sfx2(play, NA_SE_EN_STAL_DAMAGE);
            }
        } else if self.timer > 0 {
            self.timer -= 1;
        }
        if parent.col_chk_info.health != 0 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnPart {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnPart_Update`: moved; the armour (5 to 8) and the negative kinds bounce off the floor
    /// (the armour slowing), then the action (`sActionFuncs`).
    fn update(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        let p = KIND.get(self.actor.params);
        if (p > 4 && p < 9) || p < 0 {
            self.actor.update_bg_check_info(&play.col, 5.0, 15.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
            if p >= 0 {
                smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
                if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
                    self.actor.velocity.y = 6.0;
                }
            }
        }
        match self.action {
            0 => self.func_80acdde8(play),
            1 => self.func_80ace13c(play),
            // func_80ACE5B8.
            2 => self.action = 3,
            3 => self.func_80ace5c8(play),
            4 => self.func_80ace7e8(play),
            _ => {}
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = vec![self.rot_z];
        rs
    }

    /// `EnPart_Draw`: its list at its matrix, turned by `rotZ` (kinds above 0), after
    /// `Gfx_SetupDL_25Opa`; the Tektite's body with the blue's textures on segments 8 to 10 as
    /// kind 9, the red's as kind 10; the Iron Knuckle's armour in the colours of its kind.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some((file, symbol)) = self.display_list else { return };
        let mut m = actor_draw_matrix(rs);
        let kind = KIND.get(self.actor.params);
        if kind > 0 {
            m *= Mat4::from_rotation_z(rs.values.first().copied().unwrap_or(0.0));
        }
        let bake = if (file, symbol) == OBJECT_TITE_DL_002FF0 {
            if kind != 9 && kind != 10 {
                log::debug!("En_Part: kind {kind} draws object_tite_DL_002FF0 with whatever segments 8 to 10 hold (drawn red)");
            }
            tite_body_bake_name(kind == 9)
        } else if file == crate::en_ik::OBJECT {
            // (Only kinds 5 to 7 set them, the only ones thrown.)
            ik_armor_bake_name(symbol, kind.clamp(5, 7))
        } else {
            part_bake_name(file, symbol)
        };
        out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&bake)), m));
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// `BODYBREAK_OBJECT_SLOT_DEFAULT`, `BODYBREAK_STATUS_READY`, `BODYBREAK_STATUS_FINISHED`.
pub const BODYBREAK_OBJECT_SLOT_DEFAULT: i16 = -1;
pub const BODYBREAK_STATUS_READY: i16 = -1;
pub const BODYBREAK_STATUS_FINISHED: i16 = 0;

/// `BodyBreak` (`z_actor.c`): the limbs an enemy breaks into, taken as it's drawn.
#[derive(Debug, Clone, Default)]
pub struct BodyBreak {
    /// `matrices`: each piece's matrix in the world (the draw's, model times limb).
    pub matrices: Vec<Mat4>,
    pub dlists: Vec<Option<DList>>,
    pub object_slots: Vec<i16>,
    pub val: i16,
    pub prev_limb_index: i16,
    pub count: i16,
}

impl BodyBreak {
    /// `BodyBreak_Alloc`: room for `count` pieces (and the unused 0th), zeroed; `val` 1.
    pub fn alloc(&mut self, count: usize) {
        self.matrices = vec![Mat4::ZERO; count + 1];
        self.dlists = vec![None; count + 1];
        self.object_slots = vec![0; count + 1];
        self.val = 1;
    }

    /// `BodyBreak_SetInfo` for limb `limb_index` drawn with `dlist` at `matrix` (no freeze flash
    /// running): a limb from `min` to `max` with a list is taken; after `count` limbs, ready.
    #[allow(clippy::too_many_arguments)]
    pub fn set_info(&mut self, freeze_flash_timer: u8, limb_index: i32, min: i32, max: i32, count: u32, dlist: Option<DList>, object_slot: i16, matrix: Mat4) {
        if freeze_flash_timer == 0 && self.val > 0 {
            if limb_index >= min && limb_index <= max && dlist.is_some() {
                let v = self.val as usize;
                if v < self.dlists.len() {
                    self.dlists[v] = dlist;
                    self.matrices[v] = matrix;
                    self.object_slots[v] = object_slot;
                }
                self.val += 1;
            }
            if self.prev_limb_index as i32 != limb_index {
                self.count += 1;
            }
            if self.count as u32 >= count {
                self.count = self.val - 1;
                self.val = BODYBREAK_STATUS_READY;
            }
        }
        self.prev_limb_index = limb_index as i16;
    }

    /// `BodyBreak_SpawnParts`: once ready, each piece (from the last) as an `En_Part` of `ty`, the
    /// actor's child, where its matrix (without the actor's scale) puts it, turned as it is
    /// (PAL: `Matrix_MtxFToYXZRotS`), the actor's scale. True once done.
    pub fn spawn_parts(&mut self, actor: &mut Actor, play: &mut PlayState, ty: i16) -> bool {
        if self.val != BODYBREAK_STATUS_READY {
            return false;
        }
        while self.count > 0 {
            let i = self.count as usize;
            let m = self.matrices[i] * Mat4::from_scale(Vec3::new(1.0 / actor.scale.x, 1.0 / actor.scale.y, 1.0 / actor.scale.z));
            self.matrices[i] = m;
            // (The object slot is the En_Part's rotation's z: its list names its object here.)
            let pos = m.w_axis.truncate();
            match play.actor_spawn_as_child(actor, ACTOR_EN_PART, pos, [0, 0, 0], ty) {
                Ok(h) => {
                    let rot = MtxF::from_mat4(m).to_yxz_rot_s(false);
                    let (dl, scale) = (self.dlists[i], actor.scale);
                    if let Some(p) = play.actors.downcast_mut::<EnPart>(h) {
                        p.actor.shape_rot = Rot { x: rot[0], y: rot[1], z: rot[2] };
                        p.display_list = dl;
                        p.actor.scale = scale;
                    }
                }
                Err(e) => log::debug!("BodyBreak_SpawnParts: {e:?}"),
            }
            self.count -= 1;
        }
        self.val = BODYBREAK_STATUS_FINISHED;
        self.matrices.clear();
        self.dlists.clear();
        self.object_slots.clear();
        true
    }
}
