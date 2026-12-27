//! `z_kaleido_equipment.c`: the equipment page (`KaleidoScope_DrawEquipment`: the upgrades'
//! column and the 3x4 grid of swords, shields, tunics and boots, the cursor over them, A putting
//! one on, the outlines on what's worn) and Link in the middle in what he wears
//! (`KaleidoScope_DrawPlayerWork`, with `z_player_lib.c`'s `Player_DrawPause`).
//!
//! **Link's picture.** The game draws Link into a 64x112 frame buffer of its own, copies it into
//! the pause segment (`KaleidoScope_SetupPlayerPreRender`), filters it
//! (`KaleidoScope_ProcessPlayerPreRender`: the VI's anti-aliasing, done by the CPU) and draws the
//! copy on the page in four strips, point sampled (`KaleidoScope_DrawEquipmentImage`). The copy is
//! made when the menu opens and when a piece is put on, so the picture is what Link wore then:
//! `PausePlayer`, kept in `PauseContext::player_image`. The frame draws it from that
//! (`PlayState::kaleido_player_portrait`, `eng_gfx::Portrait`: the engine's own multisampling is
//! the filter), and the strips take the picture as their texture (`KTex::PlayerImage`).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, Portrait, SegmentValues};
use glam::{Mat4, Vec3};

use super::gfx::{Cc, KTex};
use super::scope::{move_cursor_to_special_pos, set_cursor_pos};
use super::*;
use crate::audio::sfx::{NA_SE_SY_CURSOR, NA_SE_SY_DECIDE, NA_SE_SY_ERROR};
use crate::item::*;
use crate::player_lib::{Age, BOOT_BAKES, BRACELET_BAKE, GAUNTLET_BAKES, GAUNTLET_COLORS, Loadout, PLAYER_STR_NONE, SEG_GAUNTLET_COLOR, SEG_TUNIC, player_get_strength};
use crate::save::{EQUIP_AGE_REQS, INFTABLE_INDEX_1DX, LINK_AGE_ADULT, LINK_AGE_CHILD, SaveContext};
use eng_input::pad::BTN_A;

/// `EQUIP_CURSOR_X_UPG`, `EQUIP_CURSOR_Y_BULLETBAG_QUIVER` (`z_kaleido_scope.h`).
const EQUIP_CURSOR_X_UPG: i16 = 0;
const EQUIP_CURSOR_Y_BULLETBAG_QUIVER: i16 = 0;
/// `EQUIP_QUAD_SELECTED_SWORD`, `EQUIP_QUAD_PLAYER_FIRST`.
const EQUIP_QUAD_SELECTED_SWORD: usize = 16;
const EQUIP_QUAD_PLAYER_FIRST: usize = 20;
/// `EQUIP_VALUE_SWORD_BIGGORON`, `PLAYER_SWORD_BIGGORON` (`SWORD_EQUIP_TO_PLAYER` is the value).
const EQUIP_VALUE_SWORD_BIGGORON: u16 = 3;
/// `EQUIP_TYPE_MAX`.
const EQUIP_TYPE_MAX: usize = 4;

/// `PAUSE_EQUIP_PLAYER_WIDTH`, `PAUSE_EQUIP_PLAYER_HEIGHT` (`z64pause.h`), and the height
/// `KaleidoScope_DrawEquipmentImage` loads at a time (`TMEM_SIZE / (64 * 2)`).
pub const PAUSE_EQUIP_PLAYER_WIDTH: u32 = 64;
pub const PAUSE_EQUIP_PLAYER_HEIGHT: u32 = 112;
pub const PAUSE_EQUIP_PLAYER_FRAG_HEIGHT: u32 = 32;
/// `textureCount`: 112 rows, 32 at a time.
pub const PAUSE_EQUIP_PLAYER_FRAGS: u8 = 4;

/// `sChildUpgrades`, `sAdultUpgrades`: the upgrades' column, by row.
const CHILD_UPGRADES: [usize; 4] = [UPG_BULLET_BAG, UPG_BOMB_BAG, UPG_STRENGTH, UPG_SCALE];
const ADULT_UPGRADES: [usize; 4] = [UPG_QUIVER, UPG_BOMB_BAG, UPG_STRENGTH, UPG_SCALE];
/// `sChildUpgradeItemBases`, `sAdultUpgradeItemBases`.
const CHILD_UPGRADE_ITEM_BASES: [u8; 4] = [ITEM_BULLET_BAG_30, ITEM_BOMB_BAG_20, ITEM_STRENGTH_GORONS_BRACELET, ITEM_SCALE_SILVER];
const ADULT_UPGRADE_ITEM_BASES: [u8; 4] = [ITEM_QUIVER_30, ITEM_BOMB_BAG_20, ITEM_STRENGTH_GORONS_BRACELET, ITEM_SCALE_SILVER];
/// `sUpgradeItemOffsets`: by row, from `ITEM_QUIVER_30`.
const UPGRADE_ITEM_OFFSETS: [u16; 4] = [
    0,
    (ITEM_BOMB_BAG_20 - ITEM_QUIVER_30) as u16,
    (ITEM_STRENGTH_GORONS_BRACELET - ITEM_QUIVER_30) as u16,
    (ITEM_SCALE_SILVER - ITEM_QUIVER_30) as u16,
];
/// `sEquipmentItemOffsets`: by cursor point, from `ITEM_SWORD_KOKIRI` (0 the upgrades').
const EQUIPMENT_ITEM_OFFSETS: [u16; 16] = [0, 0, 1, 2, 0, 3, 4, 5, 0, 6, 7, 8, 0, 9, 10, 11];

/// `CHECK_AGE_REQ_EQUIP(y, x)` (`gEquipAgeReqs`): Link's age can wear the piece at the cursor.
pub fn check_age_req_equip(y: usize, x: usize, adult: bool) -> bool {
    let r = EQUIP_AGE_REQS[y][x];
    r == AGE_REQ_NONE || r == if adult { LINK_AGE_ADULT } else { LINK_AGE_CHILD }
}

/// The tables of the menu that come from the ROM (`table/kaleido`).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KaleidoTables {
    /// Link's poses on the equipment page (`gameplay_keep`), each its root's place then the
    /// limbs' rotations: `gLinkPauseChildJointTable`, `gLinkPauseChildDekuShieldJointTable`,
    /// `gLinkPauseAdultBgsJointTable`, `gLinkPauseAdultJointTable`, `gLinkPauseAdultShieldJointTable`.
    pub link_pause_joint_tables: Vec<Vec<[i16; 3]>>,
}

/// The joint tables' names, in `KaleidoTables::link_pause_joint_tables`' order.
pub const LINK_PAUSE_JOINT_TABLES: [&str; 5] =
    ["gLinkPauseChildJointTable", "gLinkPauseChildDekuShieldJointTable", "gLinkPauseAdultBgsJointTable", "gLinkPauseAdultJointTable", "gLinkPauseAdultShieldJointTable"];

/// What Link wears in the equipment page's picture: what `KaleidoScope_DrawPlayerWork` gives
/// `Player_DrawPause`, and what that reads of the save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PausePlayer {
    pub adult: bool,
    /// `PLAYER_SWORD_*`, `PLAYER_SHIELD_*`: the equipment values themselves.
    pub sword: u16,
    pub shield: u16,
    /// `PLAYER_TUNIC_*`, `PLAYER_BOOTS_*`: the values less one (-1 with none worn).
    pub tunic: i16,
    pub boots: i16,
    /// `CUR_UPG_VALUE(UPG_STRENGTH)`, `Player_GetStrength() > PLAYER_STR_NONE`.
    pub strength: u32,
    pub bracelet: bool,
    /// `swordHealth <= 0`: the Giant's Knife broken.
    pub knife_broken: bool,
}

impl PausePlayer {
    /// `KaleidoScope_DrawPlayerWork`'s arguments, from the save.
    pub fn of(s: &SaveContext) -> PausePlayer {
        PausePlayer {
            adult: s.adult,
            sword: s.cur_equip_value(EQUIP_TYPE_SWORD),
            shield: s.cur_equip_value(EQUIP_TYPE_SHIELD),
            tunic: s.cur_equip_value(EQUIP_TYPE_TUNIC) as i16 - 1,
            boots: s.cur_equip_value(EQUIP_TYPE_BOOTS) as i16 - 1,
            strength: s.cur_upg_value(UPG_STRENGTH),
            bracelet: player_get_strength(s) > PLAYER_STR_NONE,
            knife_broken: s.sword_health == 0,
        }
    }

    /// `KaleidoScope_DrawPlayerWork`: where Link stands before the camera, and his scale.
    pub fn place(&self) -> (Vec3, f32) {
        if !self.adult {
            (Vec3::new(2.0, -130.0, -150.0), 0.046)
        } else if self.sword != EQUIP_VALUE_SWORD_MASTER {
            (Vec3::new(25.0, -228.0, 60.0), 0.056)
        } else {
            (Vec3::new(20.0, -180.0, -40.0), 0.047)
        }
    }

    /// `Player_DrawPause`: which joint table (an index into `LINK_PAUSE_JOINT_TABLES`).
    pub fn joint_table(&self) -> usize {
        if !self.adult {
            // PLAYER_SHIELD_DEKU.
            if self.shield == EQUIP_VALUE_SHIELD_DEKU { 1 } else { 0 }
        } else if self.sword == EQUIP_VALUE_SWORD_BIGGORON {
            2
        } else if self.shield != 0 {
            4
        } else {
            3
        }
    }

    /// `Player_OverrideLimbDrawPause`'s model group (`sPauseModelGroupBySword`), by name.
    ///
    /// @bug (game): with no sword the table is read at -1, the zero before it:
    /// `PLAYER_MODELGROUP_0`.
    pub fn model_group(&self) -> &'static str {
        match self.sword {
            0 => "0",
            EQUIP_VALUE_SWORD_BIGGORON => "BGS",
            _ if !self.adult && self.shield == EQUIP_VALUE_SHIELD_HYLIAN => "CHILD_HYLIAN_SHIELD",
            _ => "SWORD_AND_SHIELD",
        }
    }
}

/// The upgrade at the cursor as the C reads it going left, up, and from the left arrow.
///
/// @bug (game): the first row is the bullet bag's for an adult too (`UPG_QUIVER` is his). Going
/// right and down, and from the right arrow, `CUR_UPG_VALUE(cursorY)` is the quiver's for both.
fn upgrade_by_bullet_bag(s: &SaveContext, y: i16) -> u32 {
    if y == EQUIP_CURSOR_Y_BULLETBAG_QUIVER { s.cur_upg_value(UPG_BULLET_BAG) } else { s.cur_upg_value(y as usize) }
}

impl PlayState {
    /// `KaleidoScope_DrawEquipment`.
    pub(super) fn kaleido_scope_draw_equipment(&mut self) {
        const IDX: usize = PAUSE_EQUIP as usize;
        let press = self.input.press;
        let adult = self.save.adult;
        let cur_equip: [u16; 4] = std::array::from_fn(|i| self.save.cur_equip_value(i));

        // The outlines on what's worn. The page's G_CC_MODULATEIA doesn't read these colours:
        // the primitive's ZREG(39) to ZREG(41) are R_C_BTN_COLOR's (`z_construct.c`), the
        // environment's ZREG(43) to ZREG(45) are never set.
        let p = &mut self.pause_ctx;
        p.gfx.prim_color(255, 160, 0, p.alpha as i16);
        p.gfx.env_color(0, 0, 0, 0);
        for (i, &value) in cur_equip.iter().enumerate() {
            if value != 0 {
                p.gfx.vertex(&p.equip_vtx[(EQUIP_QUAD_SELECTED_SWORD + i) * 4..], 4, 0);
                p.gfx.quad(KTex::EquippedOutline, 0);
            }
        }

        // @bug (game): `cursorSlot` is read uninitialised in the enlarging loop below when the
        // first branch here doesn't run: as on the item page, what that branch last left.
        let mut cursor_slot = p.cursor_slot[IDX];

        if p.state == PAUSE_STATE_MAIN && p.main_state == PAUSE_MAIN_STATE_IDLE && p.page_index == PAUSE_EQUIP {
            let old_cursor_point = p.cursor_point[IDX];
            let save = &mut self.save;
            let audio = &mut self.audio;
            // gBitFlags[point - 1] & equipment.
            let owned = |s: &SaveContext, point: i16| s.inventory.equipment & (1u16 << (point - 1)) != 0;
            p.cursor_color_set = 0;

            if p.cursor_special_pos == 0 {
                p.name_color_set = 0;
                let cursor_item = p.cursor_item[IDX];
                if (ITEM_SWORD_KOKIRI as u16..=ITEM_BOOTS_HOVER as u16).contains(&cursor_item) {
                    p.cursor_color_set = 8;
                }

                let cursor_point = p.cursor_point[IDX];
                let cursor_x = p.cursor_x[IDX];
                let cursor_y = p.cursor_y[IDX];
                // Past the row's end: back to the starting column a row down; round to the
                // starting row, onto the arrow.
                let next_row = |p: &mut PauseContext, audio: &mut crate::audio::GameAudio, arrow: i16| {
                    p.cursor_x[IDX] = cursor_x;
                    p.cursor_y[IDX] += 1;
                    if p.cursor_y[IDX] >= 4 {
                        p.cursor_y[IDX] = 0;
                    }
                    p.cursor_point[IDX] = p.cursor_x[IDX] + p.cursor_y[IDX] * 4;
                    if p.cursor_point[IDX] >= 16 {
                        p.cursor_point[IDX] = p.cursor_x[IDX];
                    }
                    if cursor_y == p.cursor_y[IDX] {
                        p.cursor_x[IDX] = cursor_x;
                        p.cursor_point[IDX] = cursor_point;
                        move_cursor_to_special_pos(p, audio, arrow);
                        return true;
                    }
                    false
                };
                loop {
                    let done = if p.stick_adj_x < -30 {
                        if p.cursor_x[IDX] != EQUIP_CURSOR_X_UPG {
                            p.cursor_x[IDX] -= 1;
                            p.cursor_point[IDX] -= 1;
                            if p.cursor_x[IDX] == EQUIP_CURSOR_X_UPG { upgrade_by_bullet_bag(save, p.cursor_y[IDX]) != 0 } else { owned(save, p.cursor_point[IDX]) }
                        } else {
                            next_row(p, audio, PAUSE_CURSOR_PAGE_LEFT)
                        }
                    } else if p.stick_adj_x > 30 {
                        if p.cursor_x[IDX] < 3 {
                            p.cursor_x[IDX] += 1;
                            p.cursor_point[IDX] += 1;
                            if p.cursor_x[IDX] == EQUIP_CURSOR_X_UPG { save.cur_upg_value(p.cursor_y[IDX] as usize) != 0 } else { owned(save, p.cursor_point[IDX]) }
                        } else {
                            next_row(p, audio, PAUSE_CURSOR_PAGE_RIGHT)
                        }
                    } else {
                        true
                    };
                    if done {
                        break;
                    }
                }

                let cursor_point = p.cursor_point[IDX];
                let cursor_y = p.cursor_y[IDX];
                loop {
                    let done = if p.stick_adj_y > 30 {
                        if p.cursor_y[IDX] != 0 {
                            p.cursor_y[IDX] -= 1;
                            p.cursor_point[IDX] -= 4;
                            if p.cursor_x[IDX] == EQUIP_CURSOR_X_UPG { upgrade_by_bullet_bag(save, p.cursor_y[IDX]) != 0 } else { owned(save, p.cursor_point[IDX]) }
                        } else {
                            p.cursor_y[IDX] = cursor_y;
                            p.cursor_point[IDX] = cursor_point;
                            true
                        }
                    } else if p.stick_adj_y < -30 {
                        if p.cursor_y[IDX] < 3 {
                            p.cursor_y[IDX] += 1;
                            p.cursor_point[IDX] += 4;
                            if p.cursor_x[IDX] == EQUIP_CURSOR_X_UPG { save.cur_upg_value(p.cursor_y[IDX] as usize) != 0 } else { owned(save, p.cursor_point[IDX]) }
                        } else {
                            p.cursor_y[IDX] = cursor_y;
                            p.cursor_point[IDX] = cursor_point;
                            true
                        }
                    } else {
                        true
                    };
                    if done {
                        break;
                    }
                }
            } else if p.cursor_special_pos == PAUSE_CURSOR_PAGE_LEFT {
                if p.stick_adj_x > 30 {
                    p.name_display_timer = 0;
                    p.cursor_special_pos = 0;
                    audio.play_sfx_centered(NA_SE_SY_CURSOR);
                    // Column by column from the top left: the first thing owned.
                    let (mut cursor_point, mut cursor_x, mut cursor_y) = (0i16, 0i16, 0i16);
                    loop {
                        let there = if cursor_x == EQUIP_CURSOR_X_UPG { upgrade_by_bullet_bag(save, cursor_y) != 0 } else { owned(save, cursor_point) };
                        if there {
                            p.cursor_point[IDX] = cursor_point;
                            p.cursor_x[IDX] = cursor_x;
                            p.cursor_y[IDX] = cursor_y;
                            break;
                        }
                        cursor_y += 1;
                        cursor_point += 4;
                        if cursor_y >= 4 {
                            cursor_y = 0;
                            cursor_point = cursor_x + 1;
                            cursor_x = cursor_point;
                            if cursor_x >= 4 {
                                move_cursor_to_special_pos(p, audio, PAUSE_CURSOR_PAGE_RIGHT);
                                break;
                            }
                        }
                    }
                }
            } else if p.stick_adj_x < -30 {
                // On the right arrow, the stick left: column by column from the top right.
                p.name_display_timer = 0;
                p.cursor_special_pos = 0;
                audio.play_sfx_centered(NA_SE_SY_CURSOR);
                let (mut cursor_point, mut cursor_x, mut cursor_y) = (3i16, 3i16, 0i16);
                loop {
                    let there = if cursor_x == EQUIP_CURSOR_X_UPG { save.cur_upg_value(cursor_y as usize) != 0 } else { owned(save, cursor_point) };
                    if there {
                        p.cursor_point[IDX] = cursor_point;
                        p.cursor_x[IDX] = cursor_x;
                        p.cursor_y[IDX] = cursor_y;
                        break;
                    }
                    cursor_y += 1;
                    cursor_point += 4;
                    if cursor_y >= 4 {
                        cursor_y = 0;
                        cursor_point = cursor_x - 1;
                        cursor_x = cursor_point;
                        if cursor_x < 0 {
                            move_cursor_to_special_pos(p, audio, PAUSE_CURSOR_PAGE_LEFT);
                            break;
                        }
                    }
                }
            }

            // The item under the cursor.
            let (x, y) = (p.cursor_x[IDX], p.cursor_y[IDX]);
            let mut cursor_item = if x == EQUIP_CURSOR_X_UPG {
                p.cursor_color_set = 0;
                // The first row: a child's bullet bag, an adult's without a quiver.
                let bullet_bag = y == EQUIP_CURSOR_Y_BULLETBAG_QUIVER && if adult { save.cur_upg_value(UPG_QUIVER) == 0 } else { save.cur_upg_value(UPG_BULLET_BAG) != 0 };
                if bullet_bag {
                    (ITEM_BULLET_BAG_30 as u16 + save.cur_upg_value(UPG_BULLET_BAG) as u16).wrapping_sub(1)
                } else {
                    (ITEM_QUIVER_30 as u16 + UPGRADE_ITEM_OFFSETS[y as usize] + save.cur_upg_value(y as usize) as u16).wrapping_sub(1)
                }
            } else {
                if p.cursor_special_pos == 0 {
                    p.cursor_color_set = 8;
                }
                ITEM_SWORD_KOKIRI as u16 + EQUIPMENT_ITEM_OFFSETS[p.cursor_point[IDX] as usize]
            };
            let broken_knife = save.check_owned_equip(EQUIP_TYPE_SWORD, EQUIP_INV_SWORD_BROKENGIANTKNIFE);
            if y == EQUIP_TYPE_SWORD as i16 && x == EQUIP_VALUE_SWORD_BIGGORON as i16 {
                if save.bgs_flag {
                    cursor_item = ITEM_HEART_PIECE_2 as u16;
                } else if broken_knife {
                    cursor_item = ITEM_GIANTS_KNIFE as u16;
                }
            }
            cursor_slot = p.cursor_point[IDX] as u16;
            p.cursor_slot[IDX] = cursor_slot;
            p.cursor_item[IDX] = cursor_item;

            // What Link's age can't use has a grey name.
            let wearable = check_age_req_equip(y as usize, x as usize, adult);
            if !wearable {
                p.name_color_set = 1;
            }
            if cursor_item == ITEM_STRENGTH_GORONS_BRACELET as u16 {
                p.name_color_set = if adult { 1 } else { 0 };
            }
            if x == EQUIP_CURSOR_X_UPG && y == EQUIP_CURSOR_Y_BULLETBAG_QUIVER {
                let bullet_bag = (ITEM_BULLET_BAG_30 as u16..=ITEM_BULLET_BAG_50 as u16).contains(&cursor_item);
                p.name_color_set = if adult && bullet_bag { 1 } else { 0 };
            }

            set_cursor_pos(&mut p.cursor_vtx, cursor_slot as usize * 4, &p.equip_vtx);

            // A puts the piece on.
            if p.cursor_special_pos == 0 && cursor_item != PAUSE_ITEM_NONE && press.held(BTN_A) && x != EQUIP_CURSOR_X_UPG {
                if wearable {
                    save.inventory_change_equipment(y as usize, x as u16);
                    if y == EQUIP_TYPE_SWORD as i16 {
                        save.inf_table[INFTABLE_INDEX_1DX] = 0;
                        save.equips.button_items[0] = cursor_item as u8;
                        if x == EQUIP_VALUE_SWORD_BIGGORON as i16 && save.bgs_flag {
                            save.equips.button_items[0] = ITEM_SWORD_BIGGORON;
                            save.sword_health = 8;
                        } else {
                            if save.equips.button_items[0] == ITEM_HEART_PIECE_2 {
                                save.equips.button_items[0] = ITEM_SWORD_BIGGORON;
                            }
                            if save.equips.button_items[0] == ITEM_SWORD_BIGGORON && !save.bgs_flag && broken_knife {
                                save.equips.button_items[0] = ITEM_GIANTS_KNIFE;
                            }
                        }
                        // (Interface_LoadItemIcon1: the HUD draws the button's item.)
                    }
                    audio.play_sfx_centered(NA_SE_SY_DECIDE);
                    // 10 frames before the page takes input again.
                    p.main_state = PAUSE_MAIN_STATE_EQUIP_CHANGED;
                    p.statics.equip_timer = 10;
                } else {
                    audio.play_sfx_centered(NA_SE_SY_ERROR);
                }
            }
            if old_cursor_point != p.cursor_point[IDX] {
                audio.play_sfx_centered(NA_SE_SY_CURSOR);
            }
        } else if p.main_state == PAUSE_MAIN_STATE_EQUIP_CHANGED && p.page_index == PAUSE_EQUIP {
            set_cursor_pos(&mut p.cursor_vtx, p.cursor_slot[IDX] as usize * 4, &p.equip_vtx);
            p.cursor_color_set = 8;
            p.statics.equip_timer -= 1;
            if p.statics.equip_timer == 0 {
                p.main_state = PAUSE_MAIN_STATE_IDLE;
            }
        }

        // The piece under the cursor larger, if Link's age can wear it.
        let equipment = self.save.inventory.equipment;
        let p = &mut self.pause_ctx;
        for i in 0..EQUIP_TYPE_MAX {
            for k in 0..3 {
                let owned = equipment & (1u16 << (i * 4 + k)) != 0;
                if owned && p.cursor_special_pos == 0 && check_age_req_equip(i, k + 1, adult) && i * 4 + 1 + k == cursor_slot as usize {
                    let j = (i * 4 + 1 + k) * 4;
                    enlarge(&mut p.equip_vtx[j..j + 4]);
                }
            }
        }

        // The upgrades and what's owned.
        p.gfx.combine(Cc::ModulateIaPrim);
        p.gfx.prim_color(255, 255, 255, p.alpha as i16);
        // The icons as the menu greyed them when it opened (gItemAgeReqs).
        let icon = |item: u8| if check_age_req_item(item as usize, adult) { KTex::ItemIcon(item) } else { KTex::ItemIconGray(item) };
        for i in 0..4 {
            p.gfx.vertex(&p.equip_vtx[i * 4 * 4..], 4 * 4, 0);
            let child_upg = self.save.cur_upg_value(CHILD_UPGRADES[i]) as u8;
            let adult_upg = self.save.cur_upg_value(ADULT_UPGRADES[i]) as u8;
            if !adult {
                if child_upg != 0 {
                    p.gfx.quad(icon(CHILD_UPGRADE_ITEM_BASES[i] + child_upg - 1), 0);
                }
            } else if i == 0 && adult_upg == 0 {
                // @bug (game): the bullet bag in place of a quiver, taken as owned: without one,
                // the icon before ITEM_BULLET_BAG_30's, the hover boots'.
                p.gfx.quad(icon(CHILD_UPGRADE_ITEM_BASES[i] + child_upg - 1), 0);
            } else if adult_upg != 0 {
                p.gfx.quad(icon(ADULT_UPGRADE_ITEM_BASES[i] + adult_upg - 1), 0);
            }
            for k in 0..3usize {
                let bit = i * 4 + k;
                let point = (k + 1) * 4;
                let biggoron = i == EQUIP_TYPE_SWORD && k == EQUIP_INV_SWORD_BIGGORON as usize;
                if biggoron && self.save.bgs_flag {
                    p.gfx.quad(icon(ITEM_SWORD_BIGGORON), point);
                } else if biggoron && equipment & (1u16 << (bit + 1)) != 0 {
                    p.gfx.quad(icon(ITEM_GIANTS_KNIFE), point);
                } else if equipment & (1u16 << bit) != 0 {
                    p.gfx.quad(icon(ITEM_SWORD_KOKIRI + (i * 3 + k) as u8), point);
                }
            }
        }

        // KaleidoScope_DrawPlayerWork, every frame in the C; its picture is read only when it's
        // copied (`sEquipTimer` 10, then filtered at 9).
        if p.main_state == PAUSE_MAIN_STATE_EQUIP_CHANGED && p.statics.equip_timer == 10 {
            self.kaleido_scope_setup_player_pre_render();
        }
        self.kaleido_scope_draw_equipment_image();
    }

    /// `KaleidoScope_SetupPlayerPreRender` (`PreRender_SaveFramebuffer` of what
    /// `KaleidoScope_DrawPlayerWork` just drew): the picture is of Link as he is now.
    pub(super) fn kaleido_scope_setup_player_pre_render(&mut self) {
        self.pause_ctx.player_image = Some(PausePlayer::of(&self.save));
    }

    /// `KaleidoScope_DrawEquipmentImage`: Link's picture in four strips (`Gfx_SetupDL_42Opa`,
    /// `G_CC_MODULATEIA_PRIM`, `G_TF_POINT`, the page's alpha).
    fn kaleido_scope_draw_equipment_image(&mut self) {
        let p = &mut self.pause_ctx;
        p.gfx.combine(Cc::ModulateIaPrim);
        p.gfx.prim_color(255, 255, 255, p.alpha as i16);
        for i in 0..PAUSE_EQUIP_PLAYER_FRAGS {
            p.gfx.vertex(&p.equip_vtx[(EQUIP_QUAD_PLAYER_FIRST + i as usize) * 4..], 4, 0);
            p.gfx.quad(KTex::PlayerImage(i), 0);
        }
    }

    /// The equipment page's Link as `Player_DrawPause` and `Player_DrawPauseImpl` draw him into
    /// the menu's own frame buffer (`DrawLists::portrait`), while the page is drawn.
    pub fn kaleido_player_portrait(&self) -> Option<Portrait> {
        let p = &self.pause_ctx;
        let link = p.player_image?;
        if !p.gfx.quads.iter().any(|q| matches!(q.tex, KTex::PlayerImage(_))) {
            return None;
        }
        let assets = self.assets.as_ref()?;
        let joints = assets.kaleido.link_pause_joint_tables.get(link.joint_table())?;
        let rules = &self.rules;
        let age = Age::from_adult(link.adult);
        let rig = &self.data.rigs[age as usize];
        let limb_rot = |limb: usize| joints.get(limb + 1).copied().unwrap_or_default();

        // SkelAnime_DrawFlexLod with Player_OverrideLimbDrawPause, which moves no limb.
        let n = rig.parents.len();
        let mut bones = vec![Mat4::IDENTITY; n];
        let mut done = vec![false; n];
        while done.iter().any(|d| !d) {
            for l in 0..n {
                if done[l] || rig.parents[l].is_some_and(|p| !done[p as usize]) {
                    continue;
                }
                let parent = rig.parents[l].map(|p| bones[p as usize]).unwrap_or(Mat4::IDENTITY);
                let pos = if l == 0 { joints[0] } else { rig.joint_pos[l] };
                bones[l] = parent * eng_anim::skeleton::local_transform(Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32), limb_rot(l));
                done[l] = true;
            }
        }

        // Matrix_SetTranslateRotateYXZ(pos, rot) and Matrix_Scale: rot.y 32300, x and z 0.
        let (pos, scale) = link.place();
        let root = Mat4::from_translation(pos) * Mat4::from_rotation_y(eng_math::binang_to_rad(32300)) * Mat4::from_scale(Vec3::splat(scale));

        let loadout = Loadout {
            model_group: rules.model_group(link.model_group()).unwrap_or(0),
            shield: link.shield as usize,
            knife_broken: link.knife_broken,
            // Player_OverrideLimbDrawPause has no case for a child without the Kokiri Sword.
            child_has_kokiri_sword: true,
            ..Loadout::default_for(rules, age)
        };
        // PLAYER_FACE_NEUTRAL: jointTable[22] is Player_InitPauseDrawData's
        // gPlayerAnim_link_normal_wait's, which picks no face.
        let (eye, mouth) = rules.face_indices(0, 0);
        let mut cmds = Vec::new();
        let env = |seg: u8, c: [u8; 3]| {
            let mut sv = SegmentValues::default();
            sv.env[seg as usize] = Some([c[0], c[1], c[2], 0]);
            DrawParams { segments: Some(sv), ..Default::default() }
        };
        // @bug (game): with no tunic worn, sTunicColors[-1]: here the Kokiri Tunic's, as
        // `Player_Draw`'s port.
        let tunic = rules.tunics.get(link.tunic.max(0) as usize).map(|t| t.1).unwrap_or([30, 105, 27]);
        let mesh = MeshKey { name: loadout.variant_key(rules), segment_textures: vec![(8, eye as u16), (9, mouth as u16)] };
        cmds.push(DrawCmd { mesh, transform: root, bones: bones.clone(), params: env(SEG_TUNIC, tunic) });
        // Player_DrawImpl's tail: the gauntlets' plates and the boots, or the child's bracelet.
        let mut tail = |bake: &str, params: DrawParams| cmds.push(DrawCmd { mesh: MeshKey::named(crate::pack::keys::bake(bake)), transform: root, bones: bones.clone(), params });
        if link.adult {
            if link.strength >= 2 {
                let (left, right) = rules.hand_types(&loadout);
                let closed = [left != rules.model_type("LH_OPEN"), right != rules.model_type("RH_OPEN")];
                tail(GAUNTLET_BAKES[closed[0] as usize * 2 + closed[1] as usize], env(SEG_GAUNTLET_COLOR, GAUNTLET_COLORS[(link.strength - 2).min(1) as usize]));
            }
            // (sBootDListGroups[boots - PLAYER_BOOTS_IRON]; with no boots on the C reads before it.)
            if link.boots > 0 {
                tail(BOOT_BAKES[(link.boots - 1) as usize], DrawParams::default());
            }
        } else if link.bracelet {
            tail(BRACELET_BAKE, DrawParams::default());
        }

        let (w, h) = (PAUSE_EQUIP_PLAYER_WIDTH, PAUSE_EQUIP_PLAYER_HEIGHT);
        Some(Portrait {
            width: w,
            height: h,
            cmds,
            // guLookAt from (0, 0, -400) at the origin; guPerspective(60, 64 / 112, 10, 4000).
            view: glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, -400.0), Vec3::ZERO, Vec3::Y),
            proj: glam::camera::rh::proj::directx::perspective(60f32.to_radians(), w as f32 / h as f32, 10.0, 4000.0),
            // lights1: gdSPDefLights1(80, 80, 80, 255, 255, 255, 84, 84, -84).
            light_dir: Vec3::new(84.0, 84.0, -84.0),
            light_color: Vec3::ONE,
            ambient: Vec3::splat(80.0 / 255.0),
            // GPACK_RGBA5551(0, 0, 0, 1).
            clear: [0.0, 0.0, 0.0, 1.0],
        })
    }
}

/// The cursor's piece's and song's quad larger: 2 to the left and up, 4 to the right and down.
pub(super) fn enlarge(v: &mut [gfx::Vtx]) {
    let x0 = v[0].ob[0] - 2;
    let x1 = v[1].ob[0] + 4;
    let y0 = v[0].ob[1] + 2;
    let y1 = v[2].ob[1] - 4;
    (v[0].ob[0], v[2].ob[0]) = (x0, x0);
    (v[1].ob[0], v[3].ob[0]) = (x1, x1);
    (v[0].ob[1], v[1].ob[1]) = (y0, y0);
    (v[2].ob[1], v[3].ob[1]) = (y1, y1);
}
