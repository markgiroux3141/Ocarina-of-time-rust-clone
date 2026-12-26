//! `En_Torch2` (`ovl_En_Torch2/z_en_torch2.c`): Dark Link, in the Water Temple.
//!
//! He's a second `Player`: the C's actor is a `Player` struct run by Player's own functions
//! (`play->playerInit`, `play->playerUpdate`), with a controller of his own (`sInput`) that this
//! overlay plays. Here too ([`EnTorch2::player`], `Player::player_update_common`); the branches the
//! C has on `actor.category` tell the two apart (`Player::is_link`). His registers are Link's
//! (`REG(..)` are the game's: Link's boots change his speeds too).
//!
//! - **Waiting**: 25 from his place, on Link's side of it, facing him, until Link is within 120, locks
//!   on to him, or something flies or is about to go off near; then the mini-boss music and the fight.
//! - **Fighting** ([`EnTorch2::attack`]): Z held on Link (`sZTargetFlag`). He rolls at what's thrown;
//!   hops aside from a jump slash, then slashes back; mirrors Link's slashes with his own (the
//!   swords clank, `sCounterState`; too many different ones staggers him); jumps on to a stab's
//!   blade (`sSwordJumpState`) and off behind it; backflips from spins; else he closes in and slashes.
//!   Under 5 hearts he's kinder, and he only fades in as they fight (`sAlpha`, from 95, a step every
//!   8 frames): until he's solid he hardly attacks and doesn't slash back.
//! - **Hit**: knocked down through the floor (`PLAYER_STATE3_0`), and up again behind Link, or at his
//!   place if that's over 800 from it.
//! - **Beaten** (health: Link's hearts, `healthCapacity / 8`): thrown down, fading, gone; the drop.
//!
//! The whole overlay is ported. His model is a bake (`gDarkLinkSkel`), posed as Player's limbs are.
//!
//! Params: none read (0 placed).
//! Flags: none (the room's clear flag opens the doors, by his category, `ACTORCAT_BOSS`).

use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use eng_input::pad::{BTN_A, BTN_B, BTN_R, BTN_Z, Input};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorHandle, ActorImpl, ActorProfile, actor_is_locked_on, enemy_start_finishing_blow, func_80033684, func_800354b4};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::magic::MAGIC_STATE_METER_FLASH_1;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::en_bigokuta::NA_BGM_MINI_BOSS;
use crate::player::{COLLIDER_SWORD_0, COLLIDER_SWORD_1, Player, STATE1_22, STATE1_26};

/// `ACTOR_EN_TORCH2` (`actor_table.h`: 0x0033).
pub const ACTOR_EN_TORCH2: i16 = 0x0033;
pub const OBJECT: &str = "object_torch2";
/// `NAVI_ENEMY_DARK_LINK` (`actor.h`: 0x26).
pub const NAVI_ENEMY_DARK_LINK: u8 = 0x26;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_12, false)`.
const DROP_TABLE_12: i16 = 12 * 16;

/// `En_Torch2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_TORCH2,
    name: "En_Torch2",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// En_Torch2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0626).cond("C-Up while it's targeted").note("Navi: Dark Link: conquer yourself"),
    ],
};

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x1), // Deku nut
        dmg_entry(2, 0x0), // Deku stick
        dmg_entry(1, 0x0), // Slingshot
        dmg_entry(2, 0x0), // Explosive
        dmg_entry(0, 0x1), // Boomerang
        dmg_entry(2, 0x0), // Normal arrow
        dmg_entry(2, 0x0), // Hammer swing
        dmg_entry(0, 0x1), // Hookshot
        dmg_entry(1, 0x0), // Kokiri sword
        dmg_entry(2, 0x0), // Master sword
        dmg_entry(4, 0x0), // Giant's Knife
        dmg_entry(2, 0x0), // Fire arrow
        dmg_entry(2, 0x0), // Ice arrow
        dmg_entry(2, 0x0), // Light arrow
        dmg_entry(2, 0x0), // Unk arrow 1
        dmg_entry(2, 0x0), // Unk arrow 2
        dmg_entry(2, 0x0), // Unk arrow 3
        dmg_entry(2, 0xE), // Fire magic
        dmg_entry(0, 0x6), // Ice magic
        dmg_entry(3, 0xD), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0x0), // Kokiri spin
        dmg_entry(4, 0x0), // Giant spin
        dmg_entry(2, 0x0), // Master spin
        dmg_entry(2, 0x0), // Kokiri jump
        dmg_entry(8, 0x0), // Giant jump
        dmg_entry(4, 0x0), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `PLAYER_STATE3_0` (falling through the floor, knocked down), `PLAYER_STATE3_2` (Player's action
/// not run this frame).
const PLAYER_STATE3_0: u32 = 1 << 0;
const PLAYER_STATE3_2: u32 = 1 << 2;
/// `PLAYER_SHIELD_HYLIAN`, `PLAYER_CSACTION_24` (falling dead), `PLAYER_KNOCKBACK_SMALL`, `_LARGE`.
const PLAYER_SHIELD_HYLIAN: u8 = 2;
const PLAYER_CSACTION_24: u8 = 24;
const PLAYER_KNOCKBACK_SMALL: u8 = 1;
const PLAYER_KNOCKBACK_LARGE: u8 = 2;
/// `PlayerMeleeWeaponAnimation` (`player.h`).
const PLAYER_MWA_FORWARD_COMBO_2H: usize = 3;
const PLAYER_MWA_RIGHT_COMBO_2H: usize = 7;
const PLAYER_MWA_LEFT_COMBO_2H: usize = 11;
const PLAYER_MWA_STAB_1H: usize = 12;
const PLAYER_MWA_JUMPSLASH_START: usize = 17;
const PLAYER_MWA_HAMMER_SIDE: usize = 23;
const PLAYER_MWA_SPIN_ATTACK_1H: usize = 24;
const PLAYER_MWA_BIG_SPIN_2H: usize = 27;

/// `EnTorch2ActionStates`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionState {
    Wait,
    Attack,
    Death,
    Damage,
}

/// The segments `EnTorch2_Draw` sets: the setup list on 0xC, and the env colour (0xE here, run
/// before the skeleton).
const SEG_SETUP: u8 = 0x0C;
const SEG_ENV: u8 = 0x0E;
/// Solid (`sAlpha` 255), and fading.
pub const BAKES: [&str; 2] = ["En_Torch2/opa", "En_Torch2/xlu"];

/// His bakes.
pub fn bakes() -> Vec<MeshBake> {
    [false, true]
        .into_iter()
        .map(|xlu| MeshBake {
            name: BAKES[xlu as usize].into(),
            object: OBJECT.into(),
            segments: vec![
                (SEG_SETUP, BakeSegment::Commands(if xlu { crate::demo_sa::actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
                (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }),
            ],
            prelude: vec![SEG_ENV],
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gDarkLinkSkel".into(), limbs: Vec::new() },
        })
        .collect()
}

pub struct EnTorch2 {
    /// `(Player*)thisx`: the Player struct he is.
    pub player: Player,
    // The overlay's statics (there's one of him).
    /// `sInput`: his controller.
    pub input: Input,
    /// `sStickTilt`, `sStickAngle`: the stick's push, and the way it points in the world.
    pub stick_tilt: f32,
    pub stick_angle: i16,
    /// `sSwordJumpHeight`, `sSwordJumpState`, `sSwordJumpTimer`: up on Link's blade.
    pub sword_jump_height: f32,
    pub sword_jump_state: u8,
    pub sword_jump_timer: u8,
    /// `sHoldShieldTimer` (never set).
    pub hold_shield_timer: i32,
    pub z_target_flag: bool,
    pub death_flag: bool,
    pub spawn_point: Vec3,
    pub jumpslash_timer: u8,
    pub jumpslash_flag: bool,
    pub action_state: ActionState,
    pub counter_state: u8,
    pub dodge_roll_state: u8,
    pub stagger_count: u8,
    pub stagger_timer: u8,
    pub last_sword_anim: i8,
    pub alpha: u8,
}

/// `(s8)f`, the sticks' (toward zero, then the low byte).
fn s8(f: f32) -> i8 {
    f as i32 as i8
}

fn abs16(v: i16) -> i32 {
    (v as i32).abs()
}

impl EnTorch2 {
    /// `EnTorch2_Init`: the Hylian Shield and the Master Sword, `Player_InitCommon`, an enemy's
    /// colliders, health by Link's hearts, `func_80853080`.
    pub fn init(base: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let data = play.data.clone();
        let mut p = Player::new(&data, play.save.adult, base.world_pos, base.shape_rot.y);
        p.current_shield = PLAYER_SHIELD_HYLIAN;
        // heldItemAction = heldItemId = PLAYER_IA_SWORD_MASTER.
        p.held_item_ap = data.items.ap("SWORD_MASTER");
        p.held_item_id = p.held_item_ap as u8;
        p.item_ap = 0;
        p.player_set_model_group(&data, data.items.model_group("SWORD_AND_SHIELD"));
        // Player_InitCommon.
        p.melee_weapon_effect_index = play.effect_add(oot_game::effect::EffectInit::Blure(oot_game::effect::blure::EffectBlureInit::Two(crate::player::D_8085470C)));
        p.actor = Actor { gravity: p.actor.gravity, target_arrow_offset: 500.0, ..base };
        p.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Feet, p.age.shadow_scale);
        p.current_yaw = p.actor.world_rot.y;
        p.actor.navi_enemy_id = NAVI_ENEMY_DARK_LINK;
        p.cylinder.base.ac_flags = AC_ON | AC_TYPE_PLAYER;
        for q in &mut p.melee_weapon_quads {
            q.base.at_flags = AT_ON | AT_TYPE_ENEMY;
            q.base.ac_flags = AC_ON | AC_HARD | AC_TYPE_PLAYER;
            q.base.col_type = COL_MATERIAL_METAL;
            q.info.at_dmg_info.damage = 8;
            q.info.ac_elem_flags = ACELEM_ON;
        }
        p.shield_quad.base.at_flags = AT_ON | AT_TYPE_ENEMY;
        p.shield_quad.base.ac_flags = AC_ON | AC_HARD | AC_TYPE_PLAYER;
        let c = &mut p.actor.col_chk_info;
        c.damage_table = Some(&S_DAMAGE_TABLE);
        c.health = (play.save.health_capacity >> 3) as u8;
        c.cyl_radius = 60;
        c.cyl_height = 100;
        p.func_80853080(&data);
        let spawn_point = p.actor.home_pos;
        Box::new(EnTorch2 {
            player: p,
            input: Input::default(),
            stick_tilt: 0.0,
            stick_angle: 0,
            sword_jump_height: 0.0,
            sword_jump_state: 0,
            sword_jump_timer: 0,
            hold_shield_timer: 0,
            z_target_flag: false,
            death_flag: false,
            spawn_point,
            jumpslash_timer: 0,
            jumpslash_flag: false,
            action_state: ActionState::Wait,
            counter_state: 0,
            dodge_roll_state: 0,
            stagger_count: 0,
            stagger_timer: 0,
            last_sword_anim: 0,
            alpha: 95,
        })
    }

    /// `EnTorch2_GetAttackItem`: something thrown within 4000, or a blast near him.
    fn get_attack_item(&self, play: &PlayState) -> Option<ActorHandle> {
        let me = play.cur_actor;
        crate::actor_get_projectile_actor(play, &self.player.actor, me, 4000.0).or_else(|| func_80033684(play, me, &self.player.actor))
    }

    /// `EnTorch2_SwingSword`: B, by chance: every 8th frame (every 16th, and less, with Link under 5
    /// hearts; not until he's solid), two times in seven a side step with it.
    fn swing_sword(&mut self, play: &mut PlayState, link: &LinkView) -> bool {
        let mut no_attack_chance = 0.0;
        let mut attack_delay = 7;
        if self.player.linear_velocity < 0.0 || link.speed < 0.0 {
            return false;
        }
        if play.save.health < 0x50 {
            attack_delay = 15;
            no_attack_chance += 0.3;
        }
        if self.alpha != 255 {
            no_attack_chance += 2.0;
        }
        if (play.gameplay_frames & attack_delay == 0 || self.sword_jump_state != 0) && no_attack_chance <= play.rand.zero_one() {
            if self.sword_jump_state == 0 {
                match (play.rand.zero_one() * 7.0) as i32 {
                    1 | 5 => {
                        self.stick_angle = self.stick_angle.wrapping_add(0x4000);
                        self.stick_tilt = 127.0;
                    }
                    2 | 6 => {
                        self.stick_angle = self.stick_angle.wrapping_sub(0x4000);
                        self.stick_tilt = 127.0;
                    }
                    _ => {}
                }
            }
            self.input.cur.button = BTN_B;
            return true;
        }
        false
    }

    /// `EnTorch2_Backflip`: A with the stick away from Link, locked on.
    fn backflip(&mut self) {
        self.face_link();
        self.stick_angle = self.player.actor.yaw_towards_player.wrapping_add(i16::MIN);
        self.stick_tilt = 127.0;
        self.z_target_flag = true;
        self.input.cur.button = BTN_A;
        self.player.invincibility_timer = 10;
        self.counter_state = 0;
    }

    /// `actor.world.rot.y = actor.shape.rot.y = actor.yawTowardsPlayer`.
    fn face_link(&mut self) {
        let a = &mut self.player.actor;
        a.shape_rot.y = a.yaw_towards_player;
        a.world_rot.y = a.yaw_towards_player;
    }

    /// The stick from the world's angle to the camera's: `sInput.cur.stick_x`, `stick_y`.
    fn point_stick(&mut self, play: &PlayState) {
        let a = play.game_camera.cam_dir[1].wrapping_sub(self.stick_angle);
        self.input.cur.stick_x = s8(self.stick_tilt * sin_s(a));
        self.input.cur.stick_y = s8(self.stick_tilt * cos_s(a));
    }

    /// The approach: the stick at Link, round to his back unless Link is locked on to him.
    fn close_in(&mut self, link: &LinkView) {
        self.stick_tilt = 127.0;
        self.stick_angle = self.player.actor.yaw_towards_player;
        if !self.player.actor.is_targeted {
            smooth_step_to_s(&mut self.stick_angle, link.yaw.wrapping_add(0x7FFF), 1, 0x2328, 0);
        }
    }

    /// `ENTORCH2_WAIT`.
    fn wait(&mut self, play: &mut PlayState, attack_item: Option<ActorHandle>) {
        self.face_link();
        self.player.skel.cur_frame = 0.0;
        self.player.skel.play_speed = 0.0;
        let a = &mut self.player.actor;
        a.world_pos.x = sin_s(a.world_rot.y) * 25.0 + self.spawn_point.x;
        a.world_pos.z = cos_s(a.world_rot.y) * 25.0 + self.spawn_point.z;
        if a.xz_dist_to_player <= 120.0 || actor_is_locked_on(play, &self.player.actor) || attack_item.is_some() {
            if attack_item.is_some() {
                self.dodge_roll_state = 1;
                self.stick_angle = self.player.actor.yaw_towards_player;
                self.stick_tilt = 127.0;
                self.input.cur.button = BTN_A;
                self.z_target_flag = false;
                self.point_stick(play);
            }
            play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
            self.action_state = ActionState::Attack;
        }
    }

    /// `ENTORCH2_ATTACK`: what he does with the controller this frame.
    fn attack(&mut self, play: &mut PlayState, link: &LinkView, attack_item: Option<ActorHandle>) {
        let sp5a = link.yaw.wrapping_sub(self.player.actor.shape_rot.y);
        self.stick_tilt = 0.0;
        // His sword clanked on Link's.
        if self.player.melee_weapon_quads.iter().any(|q| q.base.ac_flags & AC_BOUNCED != 0) {
            for q in &mut self.player.melee_weapon_quads {
                q.base.ac_flags &= !AC_BOUNCED;
                q.base.at_flags |= AT_BOUNCED;
            }
            self.player.cylinder.base.ac_flags &= !AC_HIT;
            if self.last_sword_anim != self.player.melee_weapon_animation as i8 {
                self.stagger_count = self.stagger_count.wrapping_add(1);
                self.last_sword_anim = self.player.melee_weapon_animation as i8;
            }
            // @bug (game): only with Link under 5 hearts; else the counter's state stays at 2 until
            // something else resets it, and he can't shield (the decomp's note).
            if play.save.health < 0x50 && self.counter_state != 0 {
                self.counter_state = 0;
                self.stagger_timer = 50;
            }
        }
        if self.counter_state != 0 && self.player.melee_weapon_state != 0 {
            let p = &mut self.player;
            play.collision_check_set_ac(&p.actor, COLLIDER_SWORD_0, &mut p.melee_weapon_quads[0]);
            play.collision_check_set_ac(&p.actor, COLLIDER_SWORD_1, &mut p.melee_weapon_quads[1]);
        }
        // Up on Link's blade, no hits.
        if self.player.invincibility_timer < 0 && self.player.cylinder.base.ac_flags & AC_HIT != 0 {
            self.player.cylinder.base.ac_flags &= !AC_HIT;
        }
        let dist = self.player.actor.xz_dist_to_player;
        let to_link = self.player.actor.yaw_towards_player;
        if self.dodge_roll_state != 0 {
            self.stick_tilt = 127.0;
        } else if attack_item.is_some() {
            self.dodge_roll_state = 1;
            self.stick_angle = to_link;
            self.stick_tilt = 127.0;
            self.input.cur.button = BTN_A;
        } else if self.jumpslash_timer == 0 {
            if (link.melee_weapon_state != 0 || link.velocity_y > -3.0) && link.melee_weapon_animation == PLAYER_MWA_JUMPSLASH_START {
                // A jump slash: aside, one way or the other.
                self.face_link();
                self.stick_angle = if play.gameplay_frames % 2 != 0 { to_link.wrapping_add(0x4000) } else { to_link.wrapping_sub(0x4000) };
                self.stick_tilt = 127.0;
                self.jumpslash_timer = 15;
                self.jumpslash_flag = false;
                self.input.cur.button |= BTN_A;
            } else if self.sword_jump_state != 0 {
                self.on_the_blade(play, link);
            } else {
                // This does nothing, as sHoldShieldTimer is never set.
                if self.hold_shield_timer != 0 {
                    self.hold_shield_timer -= 1;
                    self.input.cur.button = BTN_R;
                }
                if func_800354b4(play, &self.player.actor, 120.0, 0x7FFF, 0x7FFF, self.player.actor.world_rot.y) {
                    self.react(play, link);
                } else {
                    // Nothing to answer: closing in, and slashing.
                    self.stick_angle = to_link;
                    if 90.0 >= dist && dist > 70.0 && abs16(sp5a) >= 0x7800 && (self.player.actor.is_targeted || !link.shielding) {
                        self.swing_sword(play, link);
                    } else if (dist <= 70.0 || (dist <= 80.0 && link.melee_weapon_state != 0)) && self.player.melee_weapon_state == 0 {
                        if !self.swing_sword(play, link) && self.player.melee_weapon_state == 0 && self.counter_state == 0 {
                            self.backflip();
                        }
                    } else if dist <= 50.0 {
                        self.close_in(link);
                    } else if dist > 100.0 {
                        let spinning = (PLAYER_MWA_SPIN_ATTACK_1H..=PLAYER_MWA_BIG_SPIN_2H).contains(&link.melee_weapon_animation);
                        if link.melee_weapon_state == 0 || !spinning || dist >= 280.0 {
                            self.close_in(link);
                        } else {
                            self.backflip();
                        }
                    } else if (abs16(sp5a) < 0x7800 && abs16(sp5a) >= 0x3000) || !self.swing_sword(play, link) {
                        self.close_in(link);
                    }
                }
            }
        } else if self.jumpslash_flag && self.alpha == 255 && self.player.actor.velocity.y > 0.0 {
            // The answer to a jump slash: his own, in the air.
            self.input.cur.button |= BTN_B;
        } else if !self.jumpslash_flag && self.player.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.face_link();
            self.stick_angle = to_link;
            if self.alpha != 255 {
                self.stick_angle = self.stick_angle.wrapping_add(i16::MIN);
                self.stick_tilt = 127.0;
                self.z_target_flag = true;
            }
            self.input.cur.button |= BTN_A;
            self.jumpslash_flag = true;
            self.player.invincibility_timer = 10;
        }
        self.point_stick(play);
        if self.alpha != 255 && play.gameplay_frames % 8 == 0 {
            self.alpha += 1;
        }
    }

    /// `sSwordJumpState`: standing on Link's blade, Link held (`PLAYER_STATE3_2`), a slash at its
    /// 16th frame down; off behind it as the time's up or Link's hit.
    fn on_the_blade(&mut self, play: &mut PlayState, link: &LinkView) {
        self.stick_tilt = 0.0;
        set_link(play, |l| l.state3 |= PLAYER_STATE3_2);
        let a = &mut self.player.actor;
        smooth_step_to_f(&mut a.world_pos.x, sin_s(link.yaw.wrapping_sub(0x3E8)) * 45.0 + link.pos.x, 1.0, 5.0, 0.0);
        smooth_step_to_f(&mut a.world_pos.z, cos_s(link.yaw.wrapping_sub(0x3E8)) * 45.0 + link.pos.z, 1.0, 5.0, 0.0);
        self.sword_jump_timer = self.sword_jump_timer.wrapping_sub(1);
        if self.sword_jump_timer == 0 || (link.invincibility_timer > 0 && self.player.melee_weapon_state == 0) {
            self.face_link();
            self.input.cur.button = BTN_A;
            set_link(play, |l| {
                l.state3 &= !PLAYER_STATE3_2;
                l.skel.cur_frame = 3.0;
            });
            self.stick_tilt = 127.0;
            self.stick_angle = self.player.actor.yaw_towards_player.wrapping_add(i16::MIN);
            self.sword_jump_timer = 0;
            self.sword_jump_state = 0;
            self.player.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        } else if self.sword_jump_state == 1 {
            if self.sword_jump_timer < 16 {
                self.swing_sword(play, link);
                self.sword_jump_state += 1;
            } else if self.sword_jump_timer == 19 {
                self.sfx_f4190(play, NA_SE_VO_LI_AUTO_JUMP);
            }
        }
    }

    /// His answer to a swing of Link's sword at him (`func_800354B4`): on to a stab's blade, or away
    /// from it; to a slash, his own the same way (the swords clank); a shield up to the hammer; a
    /// backflip from the rest.
    fn react(&mut self, play: &mut PlayState, link: &LinkView) {
        let dist = self.player.actor.xz_dist_to_player;
        if link.melee_weapon_animation == PLAYER_MWA_STAB_1H && dist < 90.0 {
            if self.player.melee_weapon_state == 0 && self.counter_state == 0 && link.invincibility_timer == 0 && dist <= 85.0 && actor_is_locked_on(play, &self.player.actor) {
                self.stick_tilt = 0.0;
                self.sword_jump_state = 1;
                self.player.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.sword_jump_timer = 27;
                self.player.invincibility_timer = -7;
                self.player.linear_velocity = 0.0;
                let data = play.data.clone();
                set_link(play, |l| {
                    l.state3 |= PLAYER_STATE3_2;
                    l.melee_weapon_state = 0;
                    l.linear_velocity = 0.0;
                    l.skel.cur_frame = 2.0;
                    l.skel.update(&data);
                });
                self.hold_shield_timer = 0;
                self.input.cur.button = BTN_A;
            } else {
                self.backflip();
            }
            return;
        }
        self.stick_angle = self.player.actor.yaw_towards_player;
        self.input.cur.button = BTN_B;
        let mwa = link.melee_weapon_animation;
        if mwa <= PLAYER_MWA_FORWARD_COMBO_2H {
            self.stick_tilt = 0.0;
        } else if mwa <= PLAYER_MWA_RIGHT_COMBO_2H {
            self.stick_tilt = 127.0;
            self.stick_angle = self.stick_angle.wrapping_add(0x4000);
        } else if mwa <= PLAYER_MWA_LEFT_COMBO_2H {
            self.stick_tilt = 127.0;
            self.stick_angle = self.stick_angle.wrapping_sub(0x4000);
        } else if mwa <= PLAYER_MWA_HAMMER_SIDE {
            self.input.cur.button = BTN_R;
        } else {
            self.backflip();
        }
        if self.input.cur.button & (BTN_A | BTN_R) == 0 && self.player.melee_weapon_state == 0 && link.melee_weapon_state != 0 {
            self.counter_state = 1;
        }
    }

    /// `ENTORCH2_DAMAGE`: knocked down through the floor; 160 below it, up again 120 behind Link, or
    /// near his place when that's over 800 from it.
    fn damage(&mut self, play: &mut PlayState, link: &LinkView) {
        self.player.melee_weapon_state = 0;
        self.input.cur.stick_x = 0;
        self.input.cur.stick_y = 0;
        let a = &mut self.player.actor;
        if self.player.invincibility_timer > 0 && a.world_pos.y < a.floor_height - 160.0 {
            self.player.state3 &= !PLAYER_STATE3_0;
            a.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.player.invincibility_timer = 0;
            a.velocity.y = 0.0;
            a.world_pos.y = self.spawn_point.y + 40.0;
            a.world_pos.x = sin_s(link.yaw) * -120.0 + link.pos.x;
            a.world_pos.z = cos_s(link.yaw) * -120.0 + link.pos.z;
            if a.world_pos.distance(self.spawn_point) > 800.0 {
                let sp50 = play.rand.zero_one() * 20.0;
                let sp4e = play.rand.centered_float(4000.0) as i16;
                let yaw = oot_game::target::yaw_to(self.spawn_point, link.pos);
                a.world_rot.y = yaw;
                a.shape_rot.y = yaw;
                a.world_pos.x = sin_s(yaw.wrapping_add(sp4e)) * (25.0 + sp50) + self.spawn_point.x;
                a.world_pos.z = cos_s(yaw.wrapping_add(sp4e)) * (25.0 + sp50) + self.spawn_point.z;
                a.world_pos.y = self.spawn_point.y;
            } else {
                a.world_pos.y = a.floor_height;
            }
            a.home_pos = a.world_pos;
            let data = play.data.clone();
            self.player.func_80853080(&data);
            self.action_state = ActionState::Attack;
            self.stick_tilt = 0.0;
            if self.alpha != 255 {
                self.stagger_count = 0;
                self.stagger_timer = 0;
            }
        }
    }

    /// The hit this frame's collisions left him: beaten, frozen (a nut, the boomerang, the
    /// hookshot), or knocked down.
    fn take_hits(&mut self, play: &mut PlayState) {
        if self.player.actor.col_chk_info.health == 0 && self.death_flag {
            self.player.cs_mode = PLAYER_CSACTION_24;
            // csActor = &player->actor, cv.haltActorsDuringCsAction = true.
            self.player.cs_actor = play.player;
            self.player.door_bg_cam_index = 1;
            self.death_flag = false;
        }
        let p = &mut self.player;
        if p.invincibility_timer == 0
            && p.actor.col_chk_info.health != 0
            && p.cylinder.base.ac_flags & AC_HIT != 0
            && p.state1 & STATE1_26 == 0
            && p.melee_weapon_quads.iter().all(|q| q.base.at_flags & AT_HIT == 0)
        {
            // Solid, his colour filter is the OPA list's.
            let buf_flag = if self.alpha == 255 { COLORFILTER_BUFFLAG_OPA } else { COLORFILTER_BUFFLAG_XLU };
            if p.actor.apply_damage() == 0 {
                play.audio.func_800f5b58();
                p.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
                p.knockback_type = PLAYER_KNOCKBACK_LARGE;
                p.knockback_speed = 6.0;
                p.knockback_y_velocity = 6.0;
                p.knockback_damage = p.actor.col_chk_info.damage;
                p.knockback_rot = p.actor.yaw_towards_player.wrapping_add(i16::MIN);
                self.death_flag = true;
                self.action_state = ActionState::Death;
                enemy_start_finishing_blow(play, &p.actor);
                crate::en_item00::item_drop_collectible_random(play, Some(&p.actor), p.actor.world_pos, DROP_TABLE_12);
                p.state3 &= !PLAYER_STATE3_2;
            } else {
                play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
                if p.actor.col_chk_info.damage_reaction == 1 {
                    p.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 255, buf_flag, 80);
                } else {
                    p.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                    p.knockback_damage = p.actor.col_chk_info.damage;
                    p.knockback_type = PLAYER_KNOCKBACK_SMALL;
                    p.knockback_y_velocity = 6.0;
                    p.knockback_speed = 8.0;
                    p.knockback_rot = p.actor.yaw_towards_player.wrapping_add(i16::MIN);
                    p.actor.set_drop_flag(&p.cylinder.info, true);
                    p.state3 &= !PLAYER_STATE3_2;
                    p.state3 |= PLAYER_STATE3_0;
                    self.action_state = ActionState::Damage;
                    p.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, buf_flag, 12);
                }
            }
            p.actor.col_chk_info.damage = 0;
            p.knockback_damage = 0;
        }
    }

    /// `func_800F4190(&this->actor.projectedPos, id)`.
    fn sfx_f4190(&self, play: &mut PlayState, id: u16) {
        if let Some(h) = play.cur_actor {
            play.audio.func_800f4190(SfxPos::Actor(h), id);
        }
    }
}

/// What he reads of Link this frame.
#[derive(Clone, Copy, Debug)]
struct LinkView {
    pos: Vec3,
    yaw: i16,
    velocity_y: f32,
    speed: f32,
    melee_weapon_state: i8,
    melee_weapon_animation: usize,
    invincibility_timer: i8,
    /// `PLAYER_STATE1_SHIELDING`.
    shielding: bool,
}

fn link_view(play: &PlayState) -> Option<LinkView> {
    let l = play.player.and_then(|h| play.actors.downcast::<Player>(h))?;
    Some(LinkView {
        pos: l.actor.world_pos,
        yaw: l.actor.shape_rot.y,
        velocity_y: l.actor.velocity.y,
        speed: l.linear_velocity,
        melee_weapon_state: l.melee_weapon_state,
        melee_weapon_animation: l.melee_weapon_animation,
        invincibility_timer: l.invincibility_timer,
        shielding: l.state1 & STATE1_22 != 0,
    })
}

/// Writes to `GET_PLAYER(play)`.
fn set_link(play: &mut PlayState, f: impl FnOnce(&mut Player)) {
    if let Some(l) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
        f(l);
    }
}

impl ActorImpl for EnTorch2 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.player.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.player.actor
    }

    /// `EnTorch2_Update`: the controller by what he's doing, then `Player_UpdateCommon` with it.
    fn update(&mut self, play: &mut PlayState) {
        let Some(link) = link_view(play) else { return };
        self.input.cur.button = 0;
        let attack_item = self.get_attack_item(play);
        match self.action_state {
            ActionState::Wait => self.wait(play, attack_item),
            ActionState::Attack => self.attack(play, &link, attack_item),
            ActionState::Damage => self.damage(play, &link),
            ActionState::Death => {
                if self.alpha as i32 - 13 <= 0 {
                    self.alpha = 0;
                    self.player.actor.kill();
                    return;
                }
                self.alpha -= 13;
                self.player.actor.shape_shadow_alpha = self.player.actor.shape_shadow_alpha.wrapping_sub(13);
            }
        }
        // Link's magic other than the spin attack: the shield up where he stands. (He may have been
        // moved or held above: Link as he is now.)
        let link = link_view(play).unwrap_or(link);
        let spinning = (PLAYER_MWA_SPIN_ATTACK_1H..=PLAYER_MWA_BIG_SPIN_2H).contains(&link.melee_weapon_animation);
        if play.save.magic_state == MAGIC_STATE_METER_FLASH_1 && (link.melee_weapon_state == 0 || !spinning) {
            self.stick_tilt = 0.0;
            self.input.cur.stick_x = 0;
            self.input.cur.stick_y = 0;
            self.input.cur.button = BTN_R;
        }
        if self.action_state == ActionState::Attack && self.player.actor.xz_dist_to_player <= 610.0 && self.z_target_flag {
            self.input.cur.button |= BTN_Z;
        }
        // His "controller": presses and releases from the last frame's buttons (A and B always new;
        // R dropped while he's slashing or countering).
        let i = &mut self.input;
        let temp = i.prev.button ^ i.cur.button;
        i.press.button = i.cur.button & temp;
        if i.cur.button & BTN_R != 0 {
            i.cur.button = if self.counter_state == 0 && self.player.melee_weapon_state == 0 { BTN_R } else { i.cur.button ^ BTN_R };
        }
        i.rel.button = i.prev.button & temp;
        i.prev.button = i.cur.button & !(BTN_A | BTN_B);
        i.update_rel();
        i.press.stick_x = i.press.stick_x.wrapping_add(i.cur.stick_x.wrapping_sub(i.prev.stick_x));
        i.press.stick_y = i.press.stick_y.wrapping_add(i.cur.stick_y.wrapping_sub(i.prev.stick_y));
        self.take_hits(play);
        // Frozen by a Deku Nut (the blue filter): held.
        let p = &mut self.player;
        if p.actor.color_filter_timer == 0 || p.actor.color_filter_params & 0x4000 != 0 {
            p.state3 &= !PLAYER_STATE3_2;
        } else {
            p.state3 |= PLAYER_STATE3_2;
            p.state1 &= !STATE1_26;
            p.invincibility_timer = 0;
            self.input.press.stick_x = 0;
            self.input.press.stick_y = 0;
            // @bug (game): no Z either, so he lets go of Link; an A press then puts his sword away
            // for good, and he can't attack any more (the decomp's note).
            self.input.cur.button = 0;
            self.input.press.button = 0;
            p.linear_velocity = 0.0;
        }

        // The registers (REG(..)) are the game's: as Link's boots set them.
        if let Some(l) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) {
            self.player.regs = l.regs.clone();
        }
        self.player.player_update_common(play, self.input);

        // The clanks: both Links' recoil (-18) taken off, by how far apart they are; after enough
        // different slashes answered he staggers.
        let dist = self.player.actor.xz_dist_to_player;
        let recoil = if dist > 80.0 {
            1.2
        } else if dist < 70.0 {
            -1.5
        } else {
            1.0
        };
        if self.player.linear_velocity == -18.0 {
            // (u32)Rand_CenteredFloat(2.0f) + 6: toward zero.
            let mut stagger_threshold = (play.rand.centered_float(2.0) as i32 + 6) as u8;
            if play.save.health < 0x50 {
                stagger_threshold = (play.rand.centered_float(2.0) as i32 + 3) as u8;
            }
            self.player.linear_velocity = recoil;
            if stagger_threshold < self.stagger_count {
                self.player.skel.play_speed *= 0.6;
                self.sfx_f4190(play, NA_SE_PL_DAMAGE);
                self.stagger_timer = 0;
                self.stagger_count = 0;
            }
        }
        set_link(play, |l| {
            if l.linear_velocity == -18.0 {
                l.linear_velocity = recoil;
            }
        });
        // His counter is Link's own slash, frame for frame.
        if self.counter_state == 1 {
            if self.player.melee_weapon_state == 0 {
                self.counter_state = 0;
            } else {
                self.counter_state = 2;
                self.player.melee_weapon_state = 1;
                let data = play.data.clone();
                if let Some(l) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) {
                    self.player.skel.cur_frame = l.skel.cur_frame - l.skel.play_speed;
                    self.player.skel.play_speed = l.skel.play_speed;
                }
                self.player.skel.update(&data);
                for q in &mut self.player.melee_weapon_quads {
                    q.reset_at();
                }
            }
        }
        if self.stagger_timer != 0 {
            self.stagger_timer -= 1;
            if self.stagger_timer == 0 {
                self.counter_state = 0;
                self.stagger_count = 0;
            }
        }
        if self.dodge_roll_state != 0 {
            if self.dodge_roll_state == 1 {
                self.player.invincibility_timer = 20;
            }
            self.dodge_roll_state = if self.player.invincibility_timer > 0 { 2 } else { 0 };
        }
        let p = &mut self.player;
        if p.invincibility_timer != 0 {
            p.cylinder.base.col_type = COL_MATERIAL_NONE;
            p.cylinder.info.elem_material = ELEM_MATERIAL_UNK5;
        } else {
            p.cylinder.base.col_type = COL_MATERIAL_HIT5;
            p.cylinder.info.elem_material = ELEM_MATERIAL_UNK1;
        }
        // On to Link's blade he only draws higher; off it, he's moved up there.
        if self.sword_jump_state != 0 {
            smooth_step_to_f(&mut self.sword_jump_height, 2630.0, 1.0, 2000.0, 0.0);
            p.actor.velocity.y -= 0.6;
        } else if self.sword_jump_height != 0.0 {
            p.actor.world_pos.y += self.sword_jump_height * 0.01;
            self.sword_jump_height = 0.0;
        }
        self.z_target_flag = !(self.action_state == ActionState::Wait || p.invincibility_timer < 0);
        if self.jumpslash_timer != 0 {
            self.jumpslash_timer -= 1;
        }
        p.actor.focus_pos = p.actor.world_pos + Vec3::Y * 20.0;
        p.actor.shape_y_offset = self.sword_jump_height;
    }

    fn animation_update(&mut self) {
        self.player.animation_update();
    }

    /// `Player_OverrideLimbDrawGameplayCommon` and `Player_PostLimbDrawGameplay`: the feet on the
    /// ground, the body parts, the sword's and shield's colliders.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.player.draw_update(play);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        self.player.collider_mut(id)
    }

    fn render_state(&self) -> RenderState {
        let p = &self.player;
        let mut rs = RenderState::of(&p.actor);
        rs.joints = Some(p.draw_joints());
        let look = p.look_rotations();
        rs.angles = vec![look.head[0], look.head[1], look.head[2], look.upper_y, look.upper_x, look.upper_z, look.root_pitch];
        rs.switches = vec![self.alpha as u32];
        rs
    }

    /// `EnTorch2_Draw`: in red (env), solid in the OPA list, fading in the XLU.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[h0, h1, h2, upper_y, upper_x, upper_z, root_pitch], &[alpha]) = (&rs.joints, &rs.angles[..], &rs.switches[..]) else { return };
        let look = crate::player::LookRotations { head: [h0, h1, h2], upper_y, upper_x, upper_z, root_pitch };
        let rig = &play.data.rigs[if self.player.adult { 0 } else { 1 }];
        let bones = crate::player::pose(rig, joints, &look, play.data.limb("HEAD"), play.data.limb("UPPER"));
        let solid = alpha == 255;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([255, 0, 0, alpha as u8]);
        let cmd = DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKES[!solid as usize])),
            transform: oot_game::play::actor_draw_matrix(rs),
            bones,
            params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() },
        };
        if solid {
            out.opa.push(cmd);
        } else {
            out.xlu.push(cmd);
        }
    }

    /// `EnTorch2_Destroy`: the sword's trail deleted, the music back.
    fn destroy(&mut self, play: &mut PlayState) {
        play.effect_delete(self.player.melee_weapon_effect_index);
        play.audio.func_800f5b58();
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
