//! `z_kaleido_map.c`'s `KaleidoScope_DrawWorldMap`: the map page outside a dungeon. The map
//! (`gWorldMapImageTex`), the clouds over the areas not visited (`worldMapAreaData`, which
//! `Scene_CommandMiscSettings` sets as Link comes into a scene: `scene_command_misc_settings`), the
//! box round the area he's in and its name, the points where the cursor goes (shown or flashing by
//! what he has done: `world_map_points`), the adult trade quest's arrow (`trade_quest_marker`), and
//! "current position".

use super::gfx::{Cc, KTex};
use super::scope::{PAGE_BG_QUADS, WORLD_MAP_IMAGE_FRAG_NUM, WORLD_MAP_QUAD_POINT_FIRST, WORLD_MAP_QUAD_TRADE_QUEST_MARKER, approach, move_cursor_to_special_pos, set_cursor_pos};
use super::*;
use crate::audio::sfx::NA_SE_SY_CURSOR;
use crate::item::*;
use crate::save::{ITEM_NONE, SaveContext};

// `WorldMapArea` (`save.h`).
pub const WORLD_MAP_AREA_HYRULE_FIELD: u8 = 0;
pub const WORLD_MAP_AREA_KAKARIKO_VILLAGE: u8 = 1;
pub const WORLD_MAP_AREA_GRAVEYARD: u8 = 2;
pub const WORLD_MAP_AREA_ZORAS_RIVER: u8 = 3;
pub const WORLD_MAP_AREA_SACRED_FOREST_MEADOW: u8 = 5;
pub const WORLD_MAP_AREA_LAKE_HYLIA: u8 = 6;
pub const WORLD_MAP_AREA_ZORAS_DOMAIN: u8 = 7;
pub const WORLD_MAP_AREA_ZORAS_FOUNTAIN: u8 = 8;
pub const WORLD_MAP_AREA_GERUDO_VALLEY: u8 = 9;
pub const WORLD_MAP_AREA_LOST_WOODS: u8 = 10;
pub const WORLD_MAP_AREA_DESERT_COLOSSUS: u8 = 11;
pub const WORLD_MAP_AREA_GERUDOS_FORTRESS: u8 = 12;
pub const WORLD_MAP_AREA_MARKET: u8 = 14;
pub const WORLD_MAP_AREA_HYRULE_CASTLE: u8 = 15;
pub const WORLD_MAP_AREA_DEATH_MOUNTAIN_TRAIL: u8 = 16;
pub const WORLD_MAP_AREA_GORON_CITY: u8 = 18;
pub const WORLD_MAP_AREA_LON_LON_RANCH: u8 = 19;
/// Also the grottos' and the fairies' fountains': no area.
pub const WORLD_MAP_AREA_MAX: u8 = 22;

// `WorldMapPoint` (`pause.h`).
pub const WORLD_MAP_POINT_HAUNTED_WASTELAND: usize = 0;
pub const WORLD_MAP_POINT_GERUDOS_FORTRESS: usize = 1;
pub const WORLD_MAP_POINT_GERUDO_VALLEY: usize = 2;
pub const WORLD_MAP_POINT_LAKE_HYLIA: usize = 3;
pub const WORLD_MAP_POINT_LON_LON_RANCH: usize = 4;
pub const WORLD_MAP_POINT_MARKET: usize = 5;
pub const WORLD_MAP_POINT_HYRULE_FIELD: usize = 6;
pub const WORLD_MAP_POINT_DEATH_MOUNTAIN: usize = 7;
pub const WORLD_MAP_POINT_KAKARIKO_VILLAGE: usize = 8;
pub const WORLD_MAP_POINT_LOST_WOODS: usize = 9;
pub const WORLD_MAP_POINT_KOKIRI_FOREST: usize = 10;
pub const WORLD_MAP_POINT_ZORAS_DOMAIN: usize = 11;

// `WorldMapPointState` (`pause.h`).
pub const WORLD_MAP_POINT_STATE_HIDE: u8 = 0;
pub const WORLD_MAP_POINT_STATE_SHOW: u8 = 1;
pub const WORLD_MAP_POINT_STATE_HIGHLIGHT: u8 = 2;

/// `WORLD_MAP_QUAD_28` (the area's box), `WORLD_MAP_QUAD_IMAGE_FIRST`.
const WORLD_MAP_QUAD_28: usize = 28;
const WORLD_MAP_QUAD_IMAGE_FIRST: usize = 32;

/// `cloudFlagNums`: the clouds' areas, in their quads' order.
const CLOUD_FLAG_NUMS: [u8; 16] = [
    WORLD_MAP_AREA_SACRED_FOREST_MEADOW,
    WORLD_MAP_AREA_HYRULE_FIELD,
    WORLD_MAP_AREA_LON_LON_RANCH,
    WORLD_MAP_AREA_MARKET,
    WORLD_MAP_AREA_HYRULE_CASTLE,
    WORLD_MAP_AREA_KAKARIKO_VILLAGE,
    WORLD_MAP_AREA_GRAVEYARD,
    WORLD_MAP_AREA_DEATH_MOUNTAIN_TRAIL,
    WORLD_MAP_AREA_GORON_CITY,
    WORLD_MAP_AREA_ZORAS_RIVER,
    WORLD_MAP_AREA_ZORAS_DOMAIN,
    WORLD_MAP_AREA_ZORAS_FOUNTAIN,
    WORLD_MAP_AREA_GERUDO_VALLEY,
    WORLD_MAP_AREA_GERUDOS_FORTRESS,
    WORLD_MAP_AREA_DESERT_COLOSSUS,
    WORLD_MAP_AREA_LAKE_HYLIA,
];
/// `cloudTexs`, with their sizes (`gVtxPageMapWorldQuadsWidth`, `_Height`).
pub(super) const CLOUD_TEXS: [(&str, u32, u32); 16] = [
    ("gWorldMapCloudSacredForestMeadowTex", 32, 24),
    ("gWorldMapCloudHyruleFieldTex", 112, 72),
    ("gWorldMapCloudLonLonRanchTex", 32, 13),
    ("gWorldMapCloudMarketTex", 48, 22),
    ("gWorldMapCloudHyruleCastleTex", 32, 19),
    ("gWorldMapCloudKakarikoVillageTex", 32, 20),
    ("gWorldMapCloudGraveyardTex", 32, 19),
    ("gWorldMapCloudDeathMountainTrailTex", 48, 27),
    ("gWorldMapCloudGoronCityTex", 32, 14),
    ("gWorldMapCloudZorasRiverTex", 64, 26),
    ("gWorldMapCloudZorasDomainTex", 32, 22),
    ("gWorldMapCloudZorasFountainTex", 48, 21),
    ("gWorldMapCloudGerudoValleyTex", 48, 49),
    ("gWorldMapCloudGerudosFortressTex", 48, 32),
    ("gWorldMapCloudDesertColossusTex", 48, 45),
    ("gWorldMapCloudLakeHyliaTex", 64, 60),
];

/// `gWorldMapAreaBox1Tex` to `gWorldMapAreaBox8Tex`'s sizes (`areaBoxWidths`, `areaBoxHeights`).
pub(super) const AREA_BOX_SIZES: [(u32, u32); 8] = [(32, 19), (48, 38), (32, 17), (32, 13), (32, 26), (48, 19), (96, 59), (16, 16)];
/// `areaBoxPosX`, `areaBoxPosY`, `areaBoxTexs` (the texture's number), by `WorldMapArea`.
const AREA_BOXES: [(i16, i16, u8); 22] = [
    (-41, 30, 7),
    (19, 36, 1),
    (44, 35, 4),
    (40, 26, 6),
    (49, 7, 2),
    (51, 11, 3),
    (-49, -31, 2),
    (83, 30, 3),
    (80, 38, 4),
    (-67, 23, 5),
    (50, 2, 8),
    (-109, 42, 5),
    (-76, 40, 5),
    (-86, 32, 8),
    (-10, 38, 1),
    (-6, 50, 3),
    (19, 57, 5),
    (24, 58, 4),
    (11, 56, 3),
    (-17, 12, 3),
    (37, 36, 8),
    (-6, 50, 3),
];

/// `pointPrimColors`, `pointEnvColors`: 0 a shown point's, and the pulse's two ends.
const POINT_PRIM_COLORS: [[i16; 3]; 2] = [[0, 0, 255], [255, 255, 0]];
const POINT_ENV_COLORS: [[i16; 3]; 2] = [[255, 255, 0], [0, 0, 255]];

/// `D_8082AE30`: a point's area in `gsFlags`, for "all its Gold Skulltulas".
pub(super) const POINT_GS_AREAS: [usize; 12] = [21, 20, 19, 18, 11, 14, 10, 15, 16, 13, 12, 17];

/// `KaleidoScope_DrawWorldMap`'s statics (`D_8082A6D4`, a count nothing reads, left out).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldMapStatics {
    /// `pointPulsePrimColor`, `pointPulseEnvColor`, `pointPulseTimer`, `pointPulseStage`.
    pub point_pulse_prim: [i16; 3],
    pub point_pulse_env: [i16; 3],
    pub point_pulse_timer: i16,
    pub point_pulse_stage: usize,
}

impl Default for WorldMapStatics {
    fn default() -> WorldMapStatics {
        WorldMapStatics { point_pulse_prim: [0, 0, 255], point_pulse_env: [255, 255, 0], point_pulse_timer: 20, point_pulse_stage: 1 }
    }
}

/// `KaleidoScope_Update`'s "World map points" (`PAUSE_STATE_INIT`): which points show, and which
/// flash: where to go next, as far as what Link has and has done tells. Of each point's conditions
/// the last that holds is the one that counts.
pub fn world_map_points(s: &SaveContext) -> [u8; 20] {
    const SHOW: u8 = WORLD_MAP_POINT_STATE_SHOW;
    const HIGHLIGHT: u8 = WORLD_MAP_POINT_STATE_HIGHLIGHT;
    const QUEST_MEDALLION_WATER: u32 = 2;
    const QUEST_MEDALLION_SPIRIT: u32 = 3;
    const QUEST_MEDALLION_SHADOW: u32 = 4;
    const QUEST_SONG_SUN: u32 = 0x0F;
    const QUEST_SONG_STORMS: u32 = 0x11;
    const QUEST_GERUDOS_CARD: u32 = 0x16;
    /// `SLOT_HOOKSHOT`, `SLOT_ARROW_LIGHT`.
    const SLOT_HOOKSHOT: usize = 0x09;
    const SLOT_ARROW_LIGHT: usize = 0x10;
    // `EVENTCHKINF_OBTAINED_ZELDAS_LETTER` and the like (`save.h`).
    const ZELDAS_LETTER: u16 = 0x40;
    const MASTER_SWORD: u16 = 0x45;
    const DRAINED_WELL: u16 = 0x67;
    const TALON_WOKEN_IN_KAKARIKO: u16 = 0x6A;
    const EPONA_OBTAINED: u16 = 0x18;

    let quest = |q: u32| s.check_quest_item(q);
    let event = |e: u16| s.get_event_chk_inf(e);
    let has = |slot: usize, item: u8| s.inventory.items[slot] == item;
    let area = |a: u8| s.world_map_area_data & (1 << a) != 0;
    let hookshot = has(SLOT_HOOKSHOT, ITEM_HOOKSHOT);
    let longshot = has(SLOT_HOOKSHOT, ITEM_LONGSHOT);
    let iron_boots = s.check_owned_equip(EQUIP_TYPE_BOOTS, 1);

    let mut points = [WORLD_MAP_POINT_STATE_HIDE; 20];
    let mut set = |point: usize, conditions: &[(bool, u8)]| {
        for &(met, state) in conditions {
            if met {
                points[point] = state;
            }
        }
    };
    set(WORLD_MAP_POINT_HAUNTED_WASTELAND, &[(quest(QUEST_GERUDOS_CARD), HIGHLIGHT), (quest(QUEST_MEDALLION_SPIRIT), SHOW)]);
    set(WORLD_MAP_POINT_GERUDOS_FORTRESS, &[(longshot, HIGHLIGHT), (quest(QUEST_GERUDOS_CARD), SHOW)]);
    set(WORLD_MAP_POINT_GERUDO_VALLEY, &[(event(0xB2), SHOW), (longshot, HIGHLIGHT), (quest(QUEST_GERUDOS_CARD), SHOW)]);
    set(WORLD_MAP_POINT_LAKE_HYLIA, &[(s.cur_upg_value(UPG_SCALE) != 0, SHOW), (iron_boots, HIGHLIGHT), (quest(QUEST_MEDALLION_WATER), SHOW)]);
    set(
        WORLD_MAP_POINT_LON_LON_RANCH,
        &[(event(0x09), SHOW), (!has(SLOT_OCARINA, ITEM_NONE), HIGHLIGHT), (quest(QUEST_SONG_EPONA), SHOW), (event(TALON_WOKEN_IN_KAKARIKO), HIGHLIGHT), (event(EPONA_OBTAINED), SHOW)],
    );
    set(
        WORLD_MAP_POINT_MARKET,
        &[
            (event(0x09), HIGHLIGHT),
            (event(ZELDAS_LETTER), SHOW),
            (has(SLOT_OCARINA, ITEM_OCARINA_OF_TIME), HIGHLIGHT),
            (event(MASTER_SWORD), SHOW),
            (has(SLOT_ARROW_LIGHT, ITEM_ARROW_LIGHT), HIGHLIGHT),
        ],
    );
    set(WORLD_MAP_POINT_HYRULE_FIELD, &[(event(0x09), SHOW)]);
    set(WORLD_MAP_POINT_DEATH_MOUNTAIN, &[(event(ZELDAS_LETTER), HIGHLIGHT), (event(0x25), SHOW), (hookshot, HIGHLIGHT), (event(0x49), SHOW)]);
    set(
        WORLD_MAP_POINT_KAKARIKO_VILLAGE,
        &[
            (area(WORLD_MAP_AREA_KAKARIKO_VILLAGE), SHOW),
            (quest(QUEST_SONG_LULLABY), HIGHLIGHT),
            (quest(QUEST_SONG_SUN), SHOW),
            (event(MASTER_SWORD), HIGHLIGHT),
            (hookshot, SHOW),
            (quest(QUEST_SONG_STORMS), HIGHLIGHT),
            (event(DRAINED_WELL), SHOW),
            (event(0xAA), HIGHLIGHT),
            (quest(QUEST_MEDALLION_SHADOW), SHOW),
        ],
    );
    set(WORLD_MAP_POINT_LOST_WOODS, &[(area(WORLD_MAP_AREA_LOST_WOODS), SHOW), (event(0x0F), HIGHLIGHT), (quest(QUEST_SONG_SARIA), SHOW), (hookshot, HIGHLIGHT), (event(0x48), SHOW)]);
    set(WORLD_MAP_POINT_KOKIRI_FOREST, &[(true, HIGHLIGHT), (event(0x09), SHOW), (event(0x6E), HIGHLIGHT), (event(0x0F), SHOW)]);
    set(WORLD_MAP_POINT_ZORAS_DOMAIN, &[(quest(QUEST_SONG_LULLABY), SHOW), (event(0x25), HIGHLIGHT), (event(0x37), SHOW), (hookshot, HIGHLIGHT), (iron_boots, SHOW)]);
    points
}

/// `KaleidoScope_Update`'s "Trade quest marker" (`PAUSE_STATE_INIT`): the point an adult's trade item
/// is for (`TRADE_QUEST_MARKER_NONE`: none).
pub fn trade_quest_marker(s: &SaveContext) -> u8 {
    const ITEM_COJIRO: u8 = 0x2F;
    const ITEM_ODD_MUSHROOM: u8 = 0x30;
    const ITEM_ODD_POTION: u8 = 0x31;
    const ITEM_BROKEN_GORONS_SWORD: u8 = 0x33;
    const ITEM_PRESCRIPTION: u8 = 0x34;
    const ITEM_EYEBALL_FROG: u8 = 0x35;
    const ITEM_EYE_DROPS: u8 = 0x36;
    if !s.adult {
        return scope::TRADE_QUEST_MARKER_NONE;
    }
    (match s.inventory.items[SLOT_TRADE_ADULT] {
        0..=ITEM_POCKET_CUCCO | ITEM_ODD_MUSHROOM => WORLD_MAP_POINT_KAKARIKO_VILLAGE,
        ITEM_COJIRO | ITEM_ODD_POTION => WORLD_MAP_POINT_LOST_WOODS,
        ITEM_POACHERS_SAW => WORLD_MAP_POINT_GERUDO_VALLEY,
        ITEM_BROKEN_GORONS_SWORD | ITEM_EYE_DROPS => WORLD_MAP_POINT_DEATH_MOUNTAIN,
        ITEM_PRESCRIPTION => WORLD_MAP_POINT_ZORAS_DOMAIN,
        ITEM_EYEBALL_FROG => WORLD_MAP_POINT_LAKE_HYLIA,
        ITEM_CLAIM_CHECK if !s.bgs_flag => WORLD_MAP_POINT_DEATH_MOUNTAIN,
        _ => return scope::TRADE_QUEST_MARKER_NONE,
    }) as u8
}

/// `Scene_CommandMiscSettings`' other half (`z_scene.c`): the scene's area on the world map
/// (`gSaveContext.worldMapArea`; the Bazaar's and the Shooting Gallery's an adult's Kakariko's), and
/// outdoors, out of a cutscene, the area visited (`worldMapAreaData`: its clouds go).
pub fn scene_command_misc_settings(s: &mut SaveContext, scene_id: u16, area: u8) {
    const SCENE_BAZAAR: u16 = 0x2C;
    const SCENE_SHOOTING_GALLERY: u16 = 0x42;
    const SCENE_HYRULE_FIELD: u16 = 0x51;
    const SCENE_OUTSIDE_GANONS_CASTLE: u16 = 0x64;
    const SCENE_MARKET_ENTRANCE_DAY: u16 = 0x1B;
    const SCENE_TEMPLE_OF_TIME_EXTERIOR_RUINS: u16 = 0x25;
    s.world_map_area = area;
    if (scene_id == SCENE_BAZAAR || scene_id == SCENE_SHOOTING_GALLERY) && s.adult {
        s.world_map_area = WORLD_MAP_AREA_KAKARIKO_VILLAGE;
    }
    if ((SCENE_HYRULE_FIELD..=SCENE_OUTSIDE_GANONS_CASTLE).contains(&scene_id) || (SCENE_MARKET_ENTRANCE_DAY..=SCENE_TEMPLE_OF_TIME_EXTERIOR_RUINS).contains(&scene_id)) && s.cutscene_index < 0xFFF0 {
        // gBitFlags[worldMapArea].
        s.world_map_area_data |= 1u32.checked_shl(s.world_map_area as u32).unwrap_or(0);
    }
}

impl PlayState {
    /// `KaleidoScope_DrawWorldMap`.
    pub(super) fn kaleido_scope_draw_world_map(&mut self) {
        const MAP: usize = PAUSE_MAP as usize;
        const WORLD: usize = PAUSE_WORLD_MAP as usize;
        let area = self.save.world_map_area;
        let p = &mut self.pause_ctx;

        if p.state == PAUSE_STATE_MAIN && p.main_state == PAUSE_MAIN_STATE_IDLE && p.page_index == PAUSE_MAP {
            p.cursor_color_set = 0;
            let old_cursor_point = p.cursor_point[WORLD];
            // The cursor on its point: cursorItem, cursorSlot, KaleidoScope_SetCursorPos.
            let on_point = |p: &mut PauseContext| {
                p.cursor_item[MAP] = p.cursor_point[WORLD] as u16;
                p.cursor_slot[MAP] = (PAGE_BG_QUADS + WORLD_MAP_QUAD_POINT_FIRST) as u16 + p.cursor_point[WORLD] as u16;
                set_cursor_pos(&mut p.cursor_vtx, p.cursor_slot[MAP] as usize * 4, &p.map_page_vtx);
            };
            let hidden = |p: &PauseContext| p.world_map_points[p.cursor_point[WORLD] as usize] == WORLD_MAP_POINT_STATE_HIDE;
            if p.cursor_special_pos == 0 {
                if p.stick_adj_x > 30 {
                    loop {
                        p.cursor_point[WORLD] += 1;
                        if p.cursor_point[WORLD] >= WORLD_MAP_POINT_MAX as i16 {
                            p.cursor_point[WORLD] = WORLD_MAP_POINT_MAX as i16 - 1;
                            move_cursor_to_special_pos(p, &mut self.audio, PAUSE_CURSOR_PAGE_RIGHT);
                            break;
                        }
                        if !hidden(p) {
                            break;
                        }
                    }
                } else if p.stick_adj_x < -30 {
                    loop {
                        p.cursor_point[WORLD] -= 1;
                        if p.cursor_point[WORLD] < 0 {
                            p.cursor_point[WORLD] = 0;
                            move_cursor_to_special_pos(p, &mut self.audio, PAUSE_CURSOR_PAGE_LEFT);
                            break;
                        }
                        if !hidden(p) {
                            break;
                        }
                    }
                }
                on_point(p);
            } else {
                // @bug (game): KaleidoScope_UpdateNamePanel loads a name's texture by this, past the
                // point names (nothing draws it: the panel's name needs the cursor on the page).
                p.cursor_item[MAP] = area as u16 + 0x18;
                let left = p.cursor_special_pos == PAUSE_CURSOR_PAGE_LEFT;
                if if left { p.stick_adj_x > 30 } else { p.stick_adj_x < -30 } {
                    // Onto the first point shown from that side (the Kokiri Forest's always is).
                    p.cursor_special_pos = 0;
                    p.cursor_point[WORLD] = if left { 0 } else { WORLD_MAP_POINT_MAX as i16 - 1 };
                    while hidden(p) {
                        p.cursor_point[WORLD] += if left { 1 } else { -1 };
                    }
                    on_point(p);
                    self.audio.play_sfx_centered(NA_SE_SY_CURSOR);
                }
            }
            if hidden(p) {
                p.cursor_item[MAP] = PAUSE_ITEM_NONE;
            }
            if old_cursor_point != p.cursor_point[WORLD] {
                self.audio.play_sfx_centered(NA_SE_SY_CURSOR);
            }
        }

        // The map in strips (HREG(15) 0), under the page's G_CC_MODULATEIA.
        let alpha = p.alpha as i16;
        let quad = |k: usize| (PAGE_BG_QUADS + k) * 4;
        p.gfx.prim_color(255, 255, 255, alpha);
        for (first, n) in [(0, 8), (8, WORLD_MAP_IMAGE_FRAG_NUM - 8)] {
            p.gfx.vertex(&p.map_page_vtx[quad(WORLD_MAP_QUAD_IMAGE_FIRST + first)..], n * 4, 0);
            for i in 0..n {
                p.gfx.quad(KTex::WorldMapImage((first + i) as u8), i * 4);
            }
        }

        // The clouds (ZREG(38) 0).
        p.gfx.combine(Cc::PrimTexelAlpha);
        p.gfx.prim_color(235, 235, 235, alpha);
        for k in [0, 8] {
            p.gfx.vertex(&p.map_page_vtx[quad(k)..], 32, 0);
            for i in 0..8 {
                if self.save.world_map_area_data & (1 << CLOUD_FLAG_NUMS[k + i]) == 0 {
                    p.gfx.quad(KTex::WorldMapCloud((k + i) as u8), i * 4);
                }
            }
        }

        // The box round Link's area.
        if let Some(&(x, y, tex)) = AREA_BOXES.get(area as usize) {
            let (w, h) = AREA_BOX_SIZES[tex as usize - 1];
            let (w, h) = (w as i16, h as i16);
            let y = y + p.pages_y_origin1;
            let v = &mut p.map_page_vtx[quad(WORLD_MAP_QUAD_28)..quad(WORLD_MAP_QUAD_28) + 4];
            for (k, v) in v.iter_mut().enumerate() {
                let (right, bottom) = (k & 1 != 0, k & 2 != 0);
                v.ob[0] = if right { x + w } else { x };
                v.ob[1] = if bottom { y - h } else { y };
                if right {
                    v.tc[0] = w << 5;
                }
                if bottom {
                    v.tc[1] = h << 5;
                }
            }
            p.gfx.vertex(&p.map_page_vtx[quad(WORLD_MAP_QUAD_28)..], 4, 0);
            p.gfx.combine(Cc::ModulateIaPrim);
            p.gfx.prim_color(100, 255, 255, alpha);
            p.gfx.quad(KTex::WorldMapAreaBox(tex), 0);
        }

        // The points, the ones to go to pulsing.
        let s = &mut p.statics.world_map;
        for k in 0..3 {
            approach(&mut s.point_pulse_prim[k], POINT_PRIM_COLORS[s.point_pulse_stage][k], s.point_pulse_timer);
            approach(&mut s.point_pulse_env[k], POINT_ENV_COLORS[s.point_pulse_stage][k], s.point_pulse_timer);
        }
        s.point_pulse_timer -= 1;
        if s.point_pulse_timer == 0 {
            s.point_pulse_prim = POINT_PRIM_COLORS[s.point_pulse_stage];
            s.point_pulse_env = POINT_ENV_COLORS[s.point_pulse_stage];
            s.point_pulse_timer = 20;
            s.point_pulse_stage ^= 1;
        }
        let (pulse_prim, pulse_env) = (s.point_pulse_prim, s.point_pulse_env);
        p.gfx.combine(Cc::PrimEnvTexel);
        for i in 0..WORLD_MAP_POINT_MAX {
            let (prim, env) = match p.world_map_points[i] {
                WORLD_MAP_POINT_STATE_HIDE => continue,
                WORLD_MAP_POINT_STATE_SHOW => (POINT_PRIM_COLORS[0], POINT_ENV_COLORS[0]),
                _ => (pulse_prim, pulse_env),
            };
            p.gfx.prim_color(prim[0], prim[1], prim[2], alpha);
            p.gfx.env_color(env[0], env[1], env[2], 0);
            p.gfx.vertex(&p.map_page_vtx[quad(WORLD_MAP_QUAD_POINT_FIRST + i)..], 4, 0);
            p.gfx.quad(KTex::WorldMapDot, 0);
        }

        if p.cursor_special_pos == 0 {
            self.kaleido_scope_draw_cursor(PAUSE_MAP);
        }

        // WORLD_MAP_QUAD_TRADE_QUEST_MARKER, then the area's name and "current position".
        let p = &mut self.pause_ctx;
        p.gfx.vertex(&p.map_page_vtx[quad(WORLD_MAP_QUAD_TRADE_QUEST_MARKER)..], 16, 0);
        if p.trade_quest_marker != scope::TRADE_QUEST_MARKER_NONE {
            p.gfx.combine(Cc::ModulateIaPrim);
            p.gfx.prim_color(255, pulse_prim[0], 0, alpha);
            p.gfx.quad(KTex::WorldMapArrow, 0);
        }
        if area < WORLD_MAP_AREA_MAX {
            p.gfx.combine(Cc::PrimEnvTexel);
            p.gfx.prim_color(150, 255, 255, alpha);
            p.gfx.env_color(0, 0, 0, 0);
            p.gfx.quad(KTex::PositionName(area), 4);
        }
        p.gfx.combine(Cc::PrimTexelAlpha);
        p.gfx.prim_color(0, 0, 0, alpha);
        p.gfx.quad(KTex::CurrentPosition, 8);
    }
}
