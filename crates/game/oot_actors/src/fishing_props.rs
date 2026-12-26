//! The pond's scenery (`ovl_Fishing/z_fishing.c`: `sPondProps` and `sGroupFishes`), which its owner
//! moves and draws: the reeds, the lily pads, the rocks and the wooden posts (`FishingProp`), and the
//! three schools of small fish (`FishingGroupFish`) that go round near the banks.
//!
//! - **Reeds** bend from Link and the fish; **lily pads** turn from them, and bob for a fish that's just
//!   splashed (its `lilyTimer`). For a child the reeds and the pads are smaller, and every fourth pad is
//!   missing. The rocks and the posts are solid (the owner's collider).
//! - **The schools**: 20 fish each, 15 for an adult (the C's loop leaves out the last five of each). Link,
//!   or the lure as it lands and with a fish on it, scares them; at dawn and dusk (a fish leaping,
//!   `sFishGroupVar`) they come up and go round fast.

use eng_math::{approach_f, approach_s, approach_zero_f, atan2_s, cos_s, f2s, sin_s};
use glam::Vec3;
use oot_game::actor_ctx::ACTORCAT_NPC;
use oot_game::collision_check::ColliderJntSph;
use oot_game::play::PlayState;
use std::f32::consts::PI;

use crate::boss_mo_effects::DrawRand;
use crate::fishing::{ACTOR_FISHING, EN_FISH_PARAM, Fishing, Statics, atan2f, project, smooth_step_to_s};
use crate::fishing_effects::{spawn_ripple, water_surface_y};

/// `FishingPropType`.
pub const FS_PROP_NONE: u8 = 0;
pub const FS_PROP_REED: u8 = 1;
pub const FS_PROP_LILY_PAD: u8 = 2;
pub const FS_PROP_ROCK: u8 = 3;
pub const FS_PROP_WOOD_POST: u8 = 4;

/// `POND_PROP_COUNT`, `GROUP_FISH_COUNT`.
pub const POND_PROP_COUNT: usize = 140;
pub const GROUP_FISH_COUNT: usize = 60;

/// `sPondPropInits`, up to its `FS_PROP_INIT_STOP`.
#[rustfmt::skip]
pub const POND_PROP_INITS: [(u8, [i16; 3]); 140] = [
    (FS_PROP_ROCK, [529, -53, -498]),
    (FS_PROP_ROCK, [461, -66, -480]),
    (FS_PROP_ROCK, [398, -73, -474]),
    (FS_PROP_ROCK, [-226, -52, -691]),
    (FS_PROP_ROCK, [-300, -41, -710]),
    (FS_PROP_ROCK, [-333, -50, -643]),
    (FS_PROP_ROCK, [-387, -46, -632]),
    (FS_PROP_ROCK, [-484, -43, -596]),
    (FS_PROP_ROCK, [-409, -57, -560]),
    (FS_PROP_WOOD_POST, [444, -87, -322]),
    (FS_PROP_WOOD_POST, [447, -91, -274]),
    (FS_PROP_WOOD_POST, [395, -109, -189]),
    (FS_PROP_REED, [617, -29, 646]),
    (FS_PROP_REED, [698, -26, 584]),
    (FS_PROP_REED, [711, -29, 501]),
    (FS_PROP_REED, [757, -28, 457]),
    (FS_PROP_REED, [812, -29, 341]),
    (FS_PROP_REED, [856, -30, 235]),
    (FS_PROP_REED, [847, -31, 83]),
    (FS_PROP_REED, [900, -26, 119]),
    (FS_PROP_LILY_PAD, [861, -22, 137]),
    (FS_PROP_LILY_PAD, [836, -22, 150]),
    (FS_PROP_LILY_PAD, [829, -22, 200]),
    (FS_PROP_LILY_PAD, [788, -22, 232]),
    (FS_PROP_LILY_PAD, [803, -22, 319]),
    (FS_PROP_LILY_PAD, [756, -22, 348]),
    (FS_PROP_LILY_PAD, [731, -22, 377]),
    (FS_PROP_LILY_PAD, [700, -22, 392]),
    (FS_PROP_LILY_PAD, [706, -22, 351]),
    (FS_PROP_LILY_PAD, [677, -22, 286]),
    (FS_PROP_LILY_PAD, [691, -22, 250]),
    (FS_PROP_LILY_PAD, [744, -22, 290]),
    (FS_PROP_LILY_PAD, [766, -22, 201]),
    (FS_PROP_LILY_PAD, [781, -22, 128]),
    (FS_PROP_LILY_PAD, [817, -22, 46]),
    (FS_PROP_LILY_PAD, [857, -22, -50]),
    (FS_PROP_LILY_PAD, [724, -22, 110]),
    (FS_PROP_LILY_PAD, [723, -22, 145]),
    (FS_PROP_LILY_PAD, [728, -22, 202]),
    (FS_PROP_LILY_PAD, [721, -22, 237]),
    (FS_PROP_LILY_PAD, [698, -22, 312]),
    (FS_PROP_LILY_PAD, [660, -22, 349]),
    (FS_PROP_LILY_PAD, [662, -22, 388]),
    (FS_PROP_LILY_PAD, [667, -22, 432]),
    (FS_PROP_LILY_PAD, [732, -22, 429]),
    (FS_PROP_LILY_PAD, [606, -22, 366]),
    (FS_PROP_LILY_PAD, [604, -22, 286]),
    (FS_PROP_LILY_PAD, [620, -22, 217]),
    (FS_PROP_LILY_PAD, [663, -22, 159]),
    (FS_PROP_LILY_PAD, [682, -22, 73]),
    (FS_PROP_LILY_PAD, [777, -22, 83]),
    (FS_PROP_LILY_PAD, [766, -22, 158]),
    (FS_PROP_REED, [1073, 0, -876]),
    (FS_PROP_REED, [970, 0, -853]),
    (FS_PROP_REED, [896, 0, -886]),
    (FS_PROP_REED, [646, -27, -651]),
    (FS_PROP_REED, [597, -29, -657]),
    (FS_PROP_REED, [547, -32, -651]),
    (FS_PROP_REED, [690, -29, -546]),
    (FS_PROP_REED, [720, -29, -490]),
    (FS_PROP_REED, [-756, -30, -409]),
    (FS_PROP_REED, [-688, -34, -458]),
    (FS_PROP_REED, [-613, -34, -581]),
    (FS_PROP_LILY_PAD, [-593, -22, -479]),
    (FS_PROP_LILY_PAD, [-602, -22, -421]),
    (FS_PROP_LILY_PAD, [-664, -22, -371]),
    (FS_PROP_LILY_PAD, [-708, -22, -316]),
    (FS_PROP_LILY_PAD, [-718, -22, -237]),
    (FS_PROP_REED, [-807, -36, -183]),
    (FS_PROP_REED, [-856, -29, -259]),
    (FS_PROP_LILY_PAD, [-814, -22, -317]),
    (FS_PROP_LILY_PAD, [-759, -22, -384]),
    (FS_PROP_LILY_PAD, [-718, -22, -441]),
    (FS_PROP_LILY_PAD, [-474, -22, -567]),
    (FS_PROP_LILY_PAD, [-519, -22, -517]),
    (FS_PROP_LILY_PAD, [-539, -22, -487]),
    (FS_PROP_LILY_PAD, [-575, -22, -442]),
    (FS_PROP_LILY_PAD, [-594, -22, -525]),
    (FS_PROP_LILY_PAD, [-669, -22, -514]),
    (FS_PROP_LILY_PAD, [-653, -22, -456]),
    (FS_PROP_REED, [-663, -28, -606]),
    (FS_PROP_REED, [-708, -26, -567]),
    (FS_PROP_REED, [-739, -27, -506]),
    (FS_PROP_REED, [-752, -28, -464]),
    (FS_PROP_REED, [-709, -29, -513]),
    (FS_PROP_LILY_PAD, [-544, -22, -436]),
    (FS_PROP_LILY_PAD, [-559, -22, -397]),
    (FS_PROP_LILY_PAD, [-616, -22, -353]),
    (FS_PROP_LILY_PAD, [-712, -22, -368]),
    (FS_PROP_LILY_PAD, [-678, -22, -403]),
    (FS_PROP_LILY_PAD, [-664, -22, -273]),
    (FS_PROP_LILY_PAD, [-630, -22, -276]),
    (FS_PROP_LILY_PAD, [-579, -22, -311]),
    (FS_PROP_LILY_PAD, [-588, -22, -351]),
    (FS_PROP_LILY_PAD, [-555, -22, -534]),
    (FS_PROP_LILY_PAD, [-547, -22, -567]),
    (FS_PROP_LILY_PAD, [-592, -22, -571]),
    (FS_PROP_LILY_PAD, [-541, -22, -610]),
    (FS_PROP_LILY_PAD, [-476, -22, -629]),
    (FS_PROP_LILY_PAD, [-439, -22, -598]),
    (FS_PROP_LILY_PAD, [-412, -22, -550]),
    (FS_PROP_LILY_PAD, [-411, -22, -606]),
    (FS_PROP_LILY_PAD, [-370, -22, -634]),
    (FS_PROP_LILY_PAD, [-352, -22, -662]),
    (FS_PROP_LILY_PAD, [-413, -22, -641]),
    (FS_PROP_LILY_PAD, [-488, -22, -666]),
    (FS_PROP_LILY_PAD, [-578, -22, -656]),
    (FS_PROP_LILY_PAD, [-560, -22, -640]),
    (FS_PROP_LILY_PAD, [-531, -22, -654]),
    (FS_PROP_LILY_PAD, [-451, -22, -669]),
    (FS_PROP_LILY_PAD, [-439, -22, -699]),
    (FS_PROP_LILY_PAD, [-482, -22, -719]),
    (FS_PROP_LILY_PAD, [-524, -22, -720]),
    (FS_PROP_LILY_PAD, [-569, -22, -714]),
    (FS_PROP_REED, [-520, -27, -727]),
    (FS_PROP_REED, [-572, -28, -686]),
    (FS_PROP_REED, [-588, -32, -631]),
    (FS_PROP_REED, [-622, -34, -571]),
    (FS_PROP_REED, [-628, -36, -510]),
    (FS_PROP_REED, [-655, -36, -466]),
    (FS_PROP_REED, [-655, -41, -393]),
    (FS_PROP_REED, [-661, -47, -328]),
    (FS_PROP_REED, [-723, -40, -287]),
    (FS_PROP_REED, [-756, -33, -349]),
    (FS_PROP_REED, [-755, -43, -210]),
    (FS_PROP_LILY_PAD, [-770, -22, -281]),
    (FS_PROP_LILY_PAD, [-750, -22, -313]),
    (FS_PROP_LILY_PAD, [-736, -22, -341]),
    (FS_PROP_LILY_PAD, [-620, -22, -418]),
    (FS_PROP_LILY_PAD, [-601, -22, -371]),
    (FS_PROP_LILY_PAD, [-635, -22, -383]),
    (FS_PROP_LILY_PAD, [-627, -22, -311]),
    (FS_PROP_LILY_PAD, [-665, -22, -327]),
    (FS_PROP_LILY_PAD, [-524, -22, -537]),
    (FS_PROP_LILY_PAD, [-514, -22, -579]),
    (FS_PROP_LILY_PAD, [-512, -22, -623]),
    (FS_PROP_LILY_PAD, [-576, -22, -582]),
    (FS_PROP_LILY_PAD, [-600, -22, -608]),
    (FS_PROP_LILY_PAD, [-657, -22, -531]),
    (FS_PROP_LILY_PAD, [-641, -22, -547]),
];

/// `FishingProp`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FishingProp {
    pub pos: Vec3,
    pub rot_x: f32,
    pub rot_y: f32,
    pub reed_angle: f32,
    pub projected_pos: Vec3,
    pub scale: f32,
    pub lily_pad_angle: i16,
    pub lily_pad_offset: f32,
    pub ty: u8,
    pub timer: i16,
    pub should_draw: bool,
    pub draw_distance: f32,
}

/// `FishingGroupFish`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FishingGroupFish {
    /// `type`: `FS_GROUP_FISH_NORMAL`, or none.
    pub there: bool,
    pub timer: i16,
    pub pos: Vec3,
    pub home_pos: Vec3,
    pub projected_pos: Vec3,
    pub vel_y: f32,
    pub scale_x: f32,
    pub unk_30: f32,
    pub unk_34: f32,
    pub unk_38: f32,
    /// `unk_3C`, `unk_3E`: its pitch and yaw. (`unk_40` is set and never read.)
    pub unk_3c: i16,
    pub unk_3e: i16,
    pub unk_42: i16,
    pub should_draw: bool,
}

/// `Fishing_SetColliderElement`.
fn set_collider_element(collider: &mut ColliderJntSph, index: usize, pos: Vec3, scale: f32) {
    let dim = &mut collider.elements[index].dim;
    dim.world_sphere.center = [f2s(pos.x), f2s(pos.y), f2s(pos.z)];
    dim.world_sphere.radius = f2s(dim.model_sphere.radius as f32 * dim.scale * scale * 1.6);
}

/// `Fishing_InitPondProps`: the props and the owner's collider.
pub(crate) fn init_pond_props(s: &mut Statics, play: &mut PlayState, collider: &mut ColliderJntSph) {
    // Fishing_SeedRand(1, 29100, 9786).
    let mut rand = DrawRand::new();
    for (i, (prop, &(ty, pos))) in s.pond_props.iter_mut().zip(&POND_PROP_INITS).enumerate() {
        prop.ty = ty;
        prop.pos = Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32);
        prop.rot_x = 0.0;
        prop.reed_angle = 0.0;
        prop.timer = f2s(play.rand.zero_float(100.0));
        prop.draw_distance = 800.0;
        match ty {
            FS_PROP_REED => {
                prop.scale = (rand.zero_one() * 0.25) + 0.75;
                prop.reed_angle = play.rand.zero_float(2.0 * PI);
                if !s.adult {
                    prop.scale *= 0.6;
                }
                prop.draw_distance = 1200.0;
            }
            FS_PROP_WOOD_POST => {
                prop.scale = 0.08;
                prop.draw_distance = 1200.0;
                set_collider_element(collider, i, prop.pos + Vec3::new(0.0, 50.0, 0.0), prop.scale * 3.5);
            }
            FS_PROP_LILY_PAD => {
                prop.scale = (rand.zero_one() * 0.3) + 0.5;
                prop.rot_y = play.rand.zero_float(2.0 * PI);
                if !s.adult {
                    if !i.is_multiple_of(4) {
                        prop.scale *= 0.6;
                    } else {
                        prop.ty = FS_PROP_NONE;
                    }
                }
            }
            _ => {
                prop.scale = (rand.zero_one() * 0.1) + 0.3;
                prop.rot_y = play.rand.zero_float(2.0 * PI);
                prop.draw_distance = 1000.0;
                set_collider_element(collider, i, prop.pos, prop.scale);
            }
        }
    }
}

/// `Fishing_Init`'s schools, round their homes.
pub(crate) fn init_group_fishes(s: &mut Statics, play: &mut PlayState) {
    s.fish_group_angles = [0.7, 2.3, 4.6];
    for (i, fish) in s.group_fishes.iter_mut().enumerate() {
        fish.there = true;
        let angle = s.fish_group_angles[group_of(i)];
        fish.pos = Vec3::new(angle.sin() * 720.0, -35.0, angle.cos() * 720.0);
        fish.home_pos = fish.pos;
        fish.timer = f2s(play.rand.zero_float(100.0));
        fish.unk_3c = 0;
        fish.unk_3e = 0;
        if s.adult && ((15..20).contains(&i) || (35..40).contains(&i) || (55..60).contains(&i)) {
            fish.there = false;
        }
    }
}

/// Which school fish `i` is of.
fn group_of(i: usize) -> usize {
    if i <= 20 {
        0
    } else if i <= 40 {
        1
    } else {
        2
    }
}

/// `Fishing_HandleReedContact`.
fn handle_reed_contact(prop: &mut FishingProp, entity_pos: Vec3) {
    let (dx, dz) = (prop.pos.x - entity_pos.x, prop.pos.z - entity_pos.z);
    let dist_xz = (dx * dx + dz * dz).sqrt();
    if dist_xz <= 20.0 {
        prop.rot_y = atan2f(dz, dx);
        approach_f(&mut prop.rot_x, (20.0 - dist_xz) * 0.03, 0.2, 0.2);
    }
}

/// `Fishing_HandleLilyPadContact`.
fn handle_lily_pad_contact(prop: &mut FishingProp, entity_pos: Vec3, fish_timer: u8) {
    let (dx, dz) = (prop.pos.x - entity_pos.x, prop.pos.z - entity_pos.z);
    let dist_xz = (dx * dx + dz * dz).sqrt();
    if dist_xz <= 40.0 {
        approach_s(&mut prop.lily_pad_angle, atan2_s(dz, dx), 10, 0x300);
    }
    if fish_timer != 0 && dist_xz <= 60.0 {
        let height_target = if fish_timer >= 21 { 1.5 } else { 1.0 };
        approach_f(&mut prop.lily_pad_offset, height_target, 0.1, 0.2);
    }
}

/// `Fishing_UpdatePondProps`, but its `CollisionCheck_SetOC`, the owner's.
pub(crate) fn update_pond_props(s: &mut Statics, play: &PlayState, player_pos: Vec3) {
    let water = water_surface_y(play);
    // actorLists[ACTORCAT_NPC]'s fish (the owner, updating, has params under EN_FISH_PARAM).
    let fish: Vec<(Vec3, u8)> = play
        .actors
        .category(ACTORCAT_NPC)
        .iter()
        .filter_map(|&h| play.actors.downcast::<Fishing>(h))
        .filter(|f| f.actor.id == ACTOR_FISHING && f.actor.params >= EN_FISH_PARAM)
        .map(|f| (f.actor.world_pos, f.lily_timer))
        .collect();
    for prop in s.pond_props.iter_mut().filter(|p| p.ty != FS_PROP_NONE) {
        prop.should_draw = false;
        prop.timer = prop.timer.wrapping_add(1);
        prop.projected_pos = project(play, prop.pos);
        let p = prop.projected_pos;
        let in_view = p.x.abs() < 100.0 + p.z;
        if p.z < prop.draw_distance && in_view {
            prop.should_draw = true;
        }
        if p.z < 500.0 && in_view {
            if prop.ty == FS_PROP_REED {
                handle_reed_contact(prop, player_pos);
                for &(pos, _) in &fish {
                    handle_reed_contact(prop, pos);
                }
                approach_zero_f(&mut prop.rot_x, 0.05, 0.05);
            } else if prop.ty == FS_PROP_LILY_PAD {
                handle_lily_pad_contact(prop, player_pos, 0);
                for &(pos, timer) in &fish {
                    handle_lily_pad_contact(prop, pos, timer);
                }
                approach_s(&mut prop.lily_pad_angle, 0, 20, 80);
                prop.pos.y = water + 2.0 + (sin_s((prop.timer as i32 * 0x1000) as i16) * prop.lily_pad_offset);
                approach_zero_f(&mut prop.lily_pad_offset, 0.1, 0.02);
            }
        }
    }
}

/// `Fishing_UpdateGroupFishes`.
pub(crate) fn update_group_fishes(s: &mut Statics, play: &mut PlayState, player_pos: Vec3) {
    let water = water_surface_y(play);
    let ref_pos = if s.d_80b7e114 != 0 || s.rod_cast_state == 4 { s.lure_pos } else { player_pos };
    let mut contact = [false; 3];
    let mut base_pos = [Vec3::ZERO; 3];
    // Each school's way round when it's touched and when it's up, and where it stays.
    const TURN: [(f32, f32, f32); 3] = [(0.3, 0.05, 0.7), (-0.3, -0.05, 2.3), (-0.3, -0.05, 4.6)];
    for (g, (touched, up, home)) in TURN.into_iter().enumerate() {
        let angle = &mut s.fish_group_angles[g];
        base_pos[g] = Vec3::new(angle.sin() * 720.0, -35.0, angle.cos() * 720.0);
        let (dx, dz) = (ref_pos.x - base_pos[g].x, ref_pos.z - base_pos[g].z);
        if dx * dx + dz * dz < 50.0 * 50.0 {
            *angle += touched;
            contact[g] = true;
        } else if s.fish_group_var != 0.0 {
            *angle += up;
            base_pos[g].y = water - 5.0;
        } else {
            approach_f(angle, home, 1.0, 0.001);
        }
    }
    let speed_scale = if s.adult { 1.0 } else { 0.8 };
    for i in 0..GROUP_FISH_COUNT {
        if !s.group_fishes[i].there {
            continue;
        }
        let g = group_of(i);
        let fish = &mut s.group_fishes[i];
        fish.timer = fish.timer.wrapping_add(1);
        fish.projected_pos = project(play, fish.pos);
        fish.should_draw = fish.projected_pos.z < 400.0 && fish.projected_pos.x.abs() < 100.0 + fish.projected_pos.z;
        let d = fish.home_pos - fish.pos;
        let yaw = atan2_s(d.z, d.x);
        let dist = (d.x * d.x + d.z * d.z).sqrt();
        let pitch = atan2_s(dist, d.y);
        if dist < 10.0 || (fish.timer % 32 == 0 && play.rand.zero_one() > 0.5) {
            fish.home_pos.y = base_pos[g].y + play.rand.centered_float(10.0);
            let spread = if s.fish_group_var != 0.0 { 200.0 } else { 100.0 };
            fish.home_pos.x = base_pos[g].x + play.rand.centered_float(spread);
            fish.home_pos.z = base_pos[g].z + play.rand.centered_float(spread);
            let ripple_pos = Vec3::new(fish.pos.x, water, fish.pos.z);
            let size = play.rand.zero_float(50.0) + 100.0;
            spawn_ripple(&mut s.effects, Some(fish.projected_pos), ripple_pos, 20.0, size, 150, 90);
            if fish.vel_y < 1.5 {
                fish.vel_y = 1.5;
            }
            fish.unk_34 = 1.5;
            fish.unk_38 = 1.0;
        }
        let target = f2s(smooth_step_to_s(&mut fish.unk_3e, yaw, 5, 0x4000) as f32 * 3.0).clamp(-8000, 8000);
        approach_s(&mut fish.unk_42, target, 3, 5000);
        let offset = fish.unk_42 as f32 * -0.0001;
        approach_s(&mut fish.unk_3c, pitch, 5, 0x4000);
        if contact[g] {
            fish.unk_38 = 1.0;
            fish.vel_y = 6.0;
            fish.unk_34 = 2.0;
        }
        if s.fish_group_var != 0.0 {
            fish.unk_38 = 1.0;
            fish.vel_y = 4.0;
            fish.unk_34 = 2.0;
        }
        approach_f(&mut fish.vel_y, 0.75, 1.0, 0.05);
        let temp1 = fish.vel_y * speed_scale;
        let temp2 = temp1 * cos_s(fish.unk_3c);
        fish.pos.x += temp2 * sin_s(fish.unk_3e);
        fish.pos.y += temp1 * sin_s(fish.unk_3c);
        fish.pos.z += temp2 * cos_s(fish.unk_3e);
        if fish.should_draw {
            approach_f(&mut fish.unk_34, 1.0, 1.0, 0.1);
            approach_f(&mut fish.unk_38, 0.4, 1.0, 0.04);
            fish.unk_30 += fish.unk_34;
            fish.scale_x = (fish.unk_30.cos() * fish.unk_38) + offset;
        }
    }
    s.fish_group_var = 0.0;
}
