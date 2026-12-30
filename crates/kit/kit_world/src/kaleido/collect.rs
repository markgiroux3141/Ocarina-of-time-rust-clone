//! `z_kaleido_collect.c`: the quest status page (`KaleidoScope_DrawQuestStatus`): the medallions,
//! the songs, the spiritual stones, the Stone of Agony, the Gerudo card, the Gold Skulltulas and
//! their count, the pieces of heart, the cursor's ways between them; and the songs: the cursor on
//! one shows its notes (`PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG`), A plays it (`_SONG_PLAYBACK_START`,
//! `_SONG_PLAYBACK`), then Link plays it back (`_SONG_PROMPT_INIT`, `_SONG_PROMPT`; the states'
//! ends are `KaleidoScope_Update`'s, `scope`).

use super::equipment::enlarge;
use super::gfx::{Cc, KTex};
use super::scope::{QUEST_HEART_PIECE, QUEST_KOKIRI_EMERALD, QUEST_QUAD_SKULL_TOKENS_DIGIT1_SHADOW, QUEST_SKULL_TOKEN, QUEST_SONG_MINUET, approach, move_cursor_to_special_pos, set_cursor_pos, set_quad_ob, set_quad_tc_cn};
use super::*;
use crate::audio::ocarina::{OCARINA_INSTRUMENT_DEFAULT, OCARINA_INSTRUMENT_OFF};
use crate::audio::sfx::NA_SE_SY_CURSOR;
use crate::item::*;
use crate::message::OCARINA_SONG_ITEM_MAP;
use crate::save::SaveContext;
use eng_input::pad::BTN_A;

/// `SONG_MAX_LENGTH`.
pub const SONG_MAX_LENGTH: usize = 8;
/// `OCARINA_BTN_A`, `OCARINA_BTN_C_UP`, `OCARINA_BTN_INVALID` (`ocarina.h`).
const OCARINA_BTN_A: u8 = 0;
const OCARINA_BTN_C_UP: u8 = 4;
const OCARINA_BTN_INVALID: u8 = 0xFF;
/// `QUEST_OCARINA_BTN_A_COLOR_*` on GameCube, and the C buttons' colour.
const OCARINA_BTN_A_COLOR: [i16; 3] = [80, 255, 150];
const OCARINA_BTN_C_COLOR: [i16; 3] = [255, 255, 50];

/// `QuestItem`'s other indices (`QUEST_SONG_MINUET` and the like are `scope`'s).
const QUEST_MEDALLION_FOREST_I: usize = 0;
const QUEST_STONE_OF_AGONY_I: usize = 0x15;
/// `QUEST_QUAD_SONG_NOTE_A1`, `QUEST_QUAD_SONG_NOTE_B1`.
const QUEST_QUAD_SONG_NOTE_A1: usize = 25;
const QUEST_QUAD_SONG_NOTE_B1: usize = 33;

/// `sHpPrimColors`.
const HP_PRIM_COLORS: [[i16; 4]; 4] = [[255, 0, 0, 255], [255, 70, 0, 150], [255, 70, 0, 150], [255, 0, 0, 255]];
/// `sMedallionsEnvColors`: `sMedallionsEnvShineState` 0's targets, then 2's.
const MEDALLIONS_ENV_COLORS: [[i16; 3]; 12] = [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 60, 0], [90, 0, 0], [0, 40, 110], [80, 40, 0], [70, 0, 90], [90, 90, 0]];
/// `sSongsPrimRed`, `sSongsPrimGreen`, `sSongsPrimBlue`, from `QUEST_SONG_MINUET`.
pub const SONGS_PRIM: [[i16; 3]; 12] = [
    [150, 255, 100],
    [255, 80, 40],
    [100, 150, 255],
    [255, 160, 0],
    [255, 100, 255],
    [255, 240, 100],
    [255, 255, 255],
    [255, 255, 255],
    [255, 255, 255],
    [255, 255, 255],
    [255, 255, 255],
    [255, 255, 255],
];

/// `gItemIcons` from `ITEM_MEDALLION_FOREST`, `ITEM_KOKIRI_EMERALD` and `ITEM_STONE_OF_AGONY`: the
/// page's 24x24 icons.
pub(super) const MEDALLION_TEXS: [&str; 6] =
    ["gQuestIconMedallionForestTex", "gQuestIconMedallionFireTex", "gQuestIconMedallionWaterTex", "gQuestIconMedallionSpiritTex", "gQuestIconMedallionShadowTex", "gQuestIconMedallionLightTex"];
pub(super) const STONE_TEXS: [&str; 3] = ["gQuestIconKokiriEmeraldTex", "gQuestIconGoronRubyTex", "gQuestIconZoraSapphireTex"];
pub(super) const AGONY_TEXS: [&str; 3] = ["gQuestIconStoneOfAgonyTex", "gQuestIconGerudosCardTex", "gQuestIconGoldSkulltulaTex"];

/// `CURSOR_TO_LEFT`, `CURSOR_TO_RIGHT`, `CURSOR_NONE`: the page's arrows, or no way.
const TO_LEFT: i8 = -3;
const TO_RIGHT: i8 = -2;
const NONE: i8 = -1;
/// `sCursorPointLinks`: by cursor point, the next one up, down, left, right.
const CURSOR_POINT_LINKS: [[i8; 4]; 25] = [
    // The Forest, Fire, Water, Spirit, Shadow and Light Medallions.
    [5, 1, 5, TO_RIGHT],
    [0, 2, 2, TO_RIGHT],
    [NONE, 19, 3, 1],
    [4, 2, 17, 2],
    [5, 3, 24, 5],
    [NONE, NONE, 4, 0],
    // The Minuet, Bolero, Serenade, Requiem, Nocturne and Prelude.
    [12, NONE, TO_LEFT, 7],
    [13, NONE, 6, 8],
    [14, NONE, 7, 9],
    [15, NONE, 8, 10],
    [16, NONE, 9, 11],
    [17, NONE, 10, 18],
    // Zelda's Lullaby, Epona's, Saria's, the Sun's, the Song of Time, the Song of Storms.
    [23, 6, TO_LEFT, 13],
    [23, 7, 12, 14],
    [23, 8, 13, 15],
    [24, 9, 14, 16],
    [24, 10, 15, 17],
    [24, 11, 16, 3],
    // The Kokiri Emerald, the Goron Ruby, the Zora Sapphire.
    [2, NONE, 11, 19],
    [2, NONE, 18, 20],
    [2, NONE, 19, TO_RIGHT],
    // The Stone of Agony, the Gerudo card, the Gold Skulltulas, the pieces of heart.
    [NONE, 23, TO_LEFT, 22],
    [NONE, 23, 21, 24],
    [21, 12, TO_LEFT, 24],
    [NONE, 16, 22, 4],
];

/// `KaleidoScope_DrawQuestStatus`' statics.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestStatics {
    /// `sMedallionsEnvRed`, `_Green`, `_Blue`, `sMedallionsEnvTimer`, `sMedallionsEnvShineState`.
    pub medallions_env: [[i16; 3]; 6],
    pub medallions_env_timer: i16,
    pub medallions_env_shine_state: usize,
    /// `sHpPrimRed`, `_Green`, `_Blue`, `_Alpha`, `sHpPrimTimer`, `sHpPrimState`.
    pub hp_prim: [i16; 4],
    pub hp_prim_timer: i16,
    pub hp_prim_state: usize,
    /// `sPlayedSongBtnsNum`, `sPlaybackSongStartDelayTimer`, `sPlayedSongBtns`, `sPlayedSongBtnsAlpha`.
    pub played_song_btns_num: i16,
    pub playback_song_start_delay_timer: i16,
    pub played_song_btns: [u8; SONG_MAX_LENGTH + 1],
    pub played_song_btns_alpha: [i16; SONG_MAX_LENGTH],
}

impl Default for QuestStatics {
    fn default() -> QuestStatics {
        QuestStatics {
            medallions_env: [[255, 255, 150]; 6],
            medallions_env_timer: 20,
            medallions_env_shine_state: 0,
            hp_prim: [0; 4],
            hp_prim_timer: 20,
            hp_prim_state: 0,
            played_song_btns_num: 0,
            playback_song_start_delay_timer: 0,
            played_song_btns: [0; SONG_MAX_LENGTH + 1],
            played_song_btns_alpha: [0; SONG_MAX_LENGTH],
        }
    }
}

impl QuestStatics {
    /// The played notes cleared (the loops over `SONG_MAX_LENGTH`; `sPlayedSongBtns[8]` stays).
    fn clear_played(&mut self) {
        self.played_song_btns[..SONG_MAX_LENGTH].fill(OCARINA_BTN_INVALID);
        self.played_song_btns_alpha = [0; SONG_MAX_LENGTH];
        self.played_song_btns_num = 0;
    }

    /// A played note's alpha a step (`R_OCARINA_BUTTONS_APPEAR_ALPHA_STEP`) nearer 255.
    fn appear(&mut self, i: usize, step: i16) -> i16 {
        let a = &mut self.played_song_btns_alpha[i];
        if *a != 255 {
            *a = (*a + step).min(255);
        }
        *a
    }
}

/// `pauseCtx->cursorItem[PAUSE_QUEST]` for a cursor point: what's there if Link has it.
fn quest_item(s: &SaveContext, point: usize) -> u16 {
    if point == QUEST_HEART_PIECE {
        return if s.inventory.quest_items & 0xF000_0000 != 0 { ITEM_HEART_CONTAINER as u16 } else { PAUSE_ITEM_NONE };
    }
    if !s.check_quest_item(point as u32) {
        PAUSE_ITEM_NONE
    } else if point < QUEST_SONG_MINUET {
        ITEM_MEDALLION_FOREST as u16 + point as u16
    } else if point < QUEST_KOKIRI_EMERALD {
        ITEM_SONG_MINUET as u16 + (point - QUEST_SONG_MINUET) as u16
    } else {
        ITEM_KOKIRI_EMERALD as u16 + (point - QUEST_KOKIRI_EMERALD) as u16
    }
}

impl PlayState {
    /// `KaleidoScope_DrawQuestStatus`.
    pub(super) fn kaleido_scope_draw_quest_status(&mut self) {
        const IDX: usize = PAUSE_QUEST as usize;
        const LINK_UP: usize = 0;
        const LINK_DOWN: usize = 1;
        const LINK_LEFT: usize = 2;
        const LINK_RIGHT: usize = 3;

        // `cursor`: with the cursor on an arrow, and before the playback starts, the C leaves it
        // uninitialised; no song is enlarged on an arrow here, the one picked is before it plays.
        let mut cursor = self.pause_ctx.cursor_slot[IDX] as usize;
        let p = &mut self.pause_ctx;
        if (p.main_state == PAUSE_MAIN_STATE_IDLE || p.main_state == PAUSE_MAIN_STATE_SONG_PROMPT || p.main_state == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG) && p.page_index == PAUSE_QUEST {
            p.cursor_color_set = 0;
            if p.cursor_special_pos == 0 {
                p.name_color_set = 0;
                if !(p.state != PAUSE_STATE_MAIN || (p.stick_adj_x == 0 && p.stick_adj_y == 0)) {
                    let prev = p.cursor_point[IDX];
                    // KaleidoScope_UpdateQuestStatusPoint always answers true: every link is taken.
                    let link = |way: usize| CURSOR_POINT_LINKS[prev as usize][way];
                    if p.stick_adj_x < -30 {
                        match link(LINK_LEFT) {
                            TO_LEFT => {
                                move_cursor_to_special_pos(p, &mut self.audio, PAUSE_CURSOR_PAGE_LEFT);
                                p.main_state = PAUSE_MAIN_STATE_IDLE;
                            }
                            n if n >= 0 => p.cursor_point[IDX] = n as i16,
                            _ => {}
                        }
                    } else if p.stick_adj_x > 30 {
                        match link(LINK_RIGHT) {
                            TO_RIGHT => {
                                move_cursor_to_special_pos(p, &mut self.audio, PAUSE_CURSOR_PAGE_RIGHT);
                                p.main_state = PAUSE_MAIN_STATE_IDLE;
                            }
                            n if n >= 0 => p.cursor_point[IDX] = n as i16,
                            _ => {}
                        }
                    }
                    // Up and down from the same point: with both, they win.
                    let vertical = if p.stick_adj_y < -30 {
                        link(LINK_DOWN)
                    } else if p.stick_adj_y > 30 {
                        link(LINK_UP)
                    } else {
                        NONE
                    };
                    if vertical >= 0 {
                        p.cursor_point[IDX] = vertical as i16;
                    }

                    if p.cursor_point[IDX] != prev {
                        p.main_state = PAUSE_MAIN_STATE_IDLE;
                        self.audio.play_sfx_centered(NA_SE_SY_CURSOR);
                    }
                    cursor = p.cursor_point[IDX] as usize;
                    p.cursor_item[IDX] = quest_item(&self.save, cursor);
                    p.cursor_slot[IDX] = cursor as u16;
                }
                set_cursor_pos(&mut p.cursor_vtx, cursor * 4, &p.quest_vtx);

                let on_song = (QUEST_SONG_MINUET..QUEST_KOKIRI_EMERALD).contains(&cursor);
                if p.state == PAUSE_STATE_MAIN && p.main_state == PAUSE_MAIN_STATE_IDLE && p.cursor_special_pos == 0 {
                    if on_song && self.save.check_quest_item(p.cursor_point[IDX] as u32) {
                        cursor = p.cursor_slot[IDX] as usize;
                        p.ocarina_song_idx = OCARINA_SONG_ITEM_MAP[cursor - QUEST_SONG_MINUET] as i16;
                        p.statics.quest.playback_song_start_delay_timer = 10;
                        p.statics.quest.clear_played();
                        // AudioOcarina_GetPlaybackStaff.
                        self.kaleido_start_song_prompt(0xFF);
                        self.pause_ctx.regs.song_oca_btn_y = SONG_OCA_BTN_Y;
                        self.pause_ctx.main_state = PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG;
                        self.audio.audio_ocarina_set_instrument(OCARINA_INSTRUMENT_OFF);
                    }
                } else if p.main_state == PAUSE_MAIN_STATE_SONG_PROMPT {
                    // The stick moved: Link isn't to play it after all.
                    if p.stick_adj_x != 0 || p.stick_adj_y != 0 {
                        p.main_state = PAUSE_MAIN_STATE_IDLE;
                        self.audio.audio_ocarina_set_instrument(OCARINA_INSTRUMENT_OFF);
                    }
                } else if p.main_state == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG && self.input.press.held(BTN_A) && on_song {
                    p.main_state = PAUSE_MAIN_STATE_SONG_PLAYBACK_START;
                    p.statics.quest.playback_song_start_delay_timer = 10;
                }
            } else {
                // On an arrow: the stick towards the page puts the cursor on the Stone of Agony
                // (from the left) or the Forest Medallion.
                let (there, point) = if p.cursor_special_pos == PAUSE_CURSOR_PAGE_LEFT { (p.stick_adj_x > 30, QUEST_STONE_OF_AGONY_I) } else { (p.stick_adj_x < -30, QUEST_MEDALLION_FOREST_I) };
                cursor = usize::MAX;
                if there {
                    p.cursor_point[IDX] = point as i16;
                    p.name_display_timer = 0;
                    p.cursor_special_pos = 0;
                    cursor = point;
                    set_cursor_pos(&mut p.cursor_vtx, cursor * 4, &p.quest_vtx);
                    self.audio.play_sfx_centered(NA_SE_SY_CURSOR);
                    p.cursor_item[IDX] = quest_item(&self.save, point);
                    p.cursor_slot[IDX] = point as u16;
                }
            }
        } else if p.main_state == PAUSE_MAIN_STATE_SONG_PLAYBACK_START {
            p.cursor_color_set = 8;
            p.statics.quest.playback_song_start_delay_timer -= 1;
            if p.statics.quest.playback_song_start_delay_timer == 0 {
                p.statics.quest.clear_played();
                p.regs.song_oca_btn_y = SONG_OCA_BTN_Y;
                cursor = p.cursor_slot[IDX] as usize;
                p.ocarina_song_idx = OCARINA_SONG_ITEM_MAP.get(cursor.wrapping_sub(QUEST_SONG_MINUET)).copied().unwrap_or(0) as i16;
                p.main_state = PAUSE_MAIN_STATE_SONG_PLAYBACK;
                let song = p.ocarina_song_idx as i8 + 1;
                self.audio.audio_ocarina_set_instrument(OCARINA_INSTRUMENT_DEFAULT);
                self.audio.audio_ocarina_set_instrument(OCARINA_INSTRUMENT_DEFAULT);
                self.audio.audio_ocarina_set_playback_song(song, 1);
                let staff = self.audio.audio_ocarina_get_playback_staff();
                self.audio.ocarina.staff_mut(staff).pos = 0;
                let p = &mut self.pause_ctx;
                set_cursor_pos(&mut p.cursor_vtx, cursor * 4, &p.quest_vtx);
            }
        } else {
            set_cursor_pos(&mut p.cursor_vtx, cursor * 4, &p.quest_vtx);
        }

        let has = |point: usize| self.save.check_quest_item(point as u32);
        let p = &mut self.pause_ctx;
        let alpha = p.alpha as i16;
        let q = &mut p.statics.quest;

        // The medallions, shining: their env colours to the darkness (state 0), 1 frame there, to
        // their own colour (state 2), 20 frames there.
        p.gfx.combine(Cc::PrimEnvTexel);
        q.medallions_env_timer -= 1;
        for (j, tex) in MEDALLION_TEXS.into_iter().enumerate() {
            let state = q.medallions_env_shine_state;
            if state != 1 && state != 3 {
                let target = MEDALLIONS_ENV_COLORS[if state != 0 { j + 6 } else { j }];
                for (c, t) in q.medallions_env[j].iter_mut().zip(target) {
                    if q.medallions_env_timer != 0 {
                        approach(c, t, q.medallions_env_timer);
                    } else {
                        *c = t;
                    }
                }
            }
            if has(QUEST_MEDALLION_FOREST_I + j) {
                let [r, g, b] = q.medallions_env[j];
                p.gfx.prim_color(255, 255, 255, alpha);
                p.gfx.env_color(r, g, b, 0);
                p.gfx.vertex(&p.quest_vtx[j * 4..], 4, 0);
                p.gfx.quad(KTex::Icon24(tex), 0);
            }
        }
        if q.medallions_env_timer == 0 {
            q.medallions_env_timer = p.regs.quest_medallion_shine_time[q.medallions_env_shine_state];
            q.medallions_env_shine_state = (q.medallions_env_shine_state + 1) % 4;
        }

        // The songs, the one under the cursor larger.
        p.gfx.env_color(0, 0, 0, 255);
        for (j, [r, g, b]) in SONGS_PRIM.into_iter().enumerate() {
            let point = QUEST_SONG_MINUET + j;
            if has(point) {
                if point == cursor {
                    enlarge(&mut p.quest_vtx[point * 4..point * 4 + 4]);
                }
                p.gfx.prim_color(r, g, b, alpha);
                p.gfx.vertex(&p.quest_vtx[point * 4..], 4, 0);
                p.gfx.quad(KTex::SongNote, 0);
            }
        }

        // The spiritual stones, then the Stone of Agony, the Gerudo card and the Gold Skulltula.
        p.gfx.prim_color(255, 255, 255, alpha);
        p.gfx.env_color(0, 0, 0, 255);
        for (point, tex) in (QUEST_KOKIRI_EMERALD..).zip(STONE_TEXS).chain((QUEST_STONE_OF_AGONY_I..).zip(AGONY_TEXS)) {
            if has(point) {
                p.gfx.vertex(&p.quest_vtx[point * 4..], 4, 0);
                p.gfx.quad(KTex::Icon24(tex), 0);
            }
        }

        // The pieces of heart, pulsing.
        let target = HP_PRIM_COLORS[q.hp_prim_state];
        for (c, t) in q.hp_prim.iter_mut().zip(target) {
            approach(c, t, q.hp_prim_timer);
        }
        q.hp_prim_timer -= 1;
        if q.hp_prim_timer == 0 {
            q.hp_prim = target;
            q.hp_prim_timer = p.regs.zreg24[q.hp_prim_state];
            q.hp_prim_state = (q.hp_prim_state + 1) % HP_PRIM_COLORS.len();
        }
        let pieces = self.save.inventory.quest_items >> QUEST_HEART_PIECE_COUNT;
        if pieces != 0 {
            let [r, g, b, a] = if p.state == PAUSE_STATE_OPENING_1 || p.state == PAUSE_STATE_CLOSING { [HP_PRIM_COLORS[0][0], HP_PRIM_COLORS[0][1], HP_PRIM_COLORS[0][2], alpha] } else { q.hp_prim };
            p.gfx.prim_color(r, g, b, a);
            p.gfx.env_color(0, 0, 0, 255);
            p.gfx.vertex(&p.quest_vtx[QUEST_HEART_PIECE * 4..], 4, 0);
            // gItemIcons[ITEM_HEART_PIECE_2 - 1 + pieces]: a fourth piece makes a container.
            p.gfx.quad(KTex::HeartPieces((pieces - 1).min(2) as u8), 0);
        }

        if self.pause_ctx.state == PAUSE_STATE_MAIN {
            self.kaleido_draw_song_notes(cursor);
        }
        self.kaleido_draw_own_items();

        // The Gold Skulltulas' count: the shadow, then the digits from the first that isn't 0.
        if self.save.check_quest_item(QUEST_SKULL_TOKEN as u32) {
            let tokens = self.save.inventory.gs_tokens;
            let digits = [tokens / 100, tokens % 100 / 10, tokens % 10];
            let p = &mut self.pause_ctx;
            p.gfx.combine(Cc::PrimEnvTexel);
            p.gfx.env_color(0, 0, 0, 0);
            p.gfx.vertex(&p.quest_vtx[QUEST_QUAD_SKULL_TOKENS_DIGIT1_SHADOW * 4..], 6 * 4, 0);
            for i in 0..2 {
                match (i, tokens) {
                    (0, _) => p.gfx.prim_color(0, 0, 0, alpha),
                    (_, 100) => p.gfx.prim_color(200, 50, 50, alpha),
                    _ => p.gfx.prim_color(255, 255, 255, alpha),
                }
                let mut shown = false;
                for (k, &d) in digits.iter().enumerate() {
                    if k >= 2 || d != 0 || shown {
                        p.gfx.quad(KTex::CounterDigit(d.clamp(0, 9) as u8), (i * 3 + k) * 4);
                        shown = true;
                    }
                }
            }
        }
    }

    /// The items of the project's own that Link carries, those with an icon: a row over the staff,
    /// closer together the more there are. They make way for a song's notes.
    fn kaleido_draw_own_items(&mut self) {
        const SIZE: i16 = 20;
        const LEFT: i16 = -108;
        const RIGHT: i16 = -2;
        const TOP: i16 = -47;
        let ms = self.pause_ctx.main_state;
        let song = ms == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG || (PAUSE_MAIN_STATE_SONG_PLAYBACK..=PAUSE_MAIN_STATE_SONG_PROMPT_DONE).contains(&ms);
        if song && self.pause_ctx.state == PAUSE_STATE_MAIN {
            return;
        }
        let icons: Vec<eng_gfx::DrawImage> = self.own_items().filter_map(|i| i.icon.clone()).collect();
        let step = (RIGHT - LEFT - SIZE) as f32 / (icons.len() as f32 - 1.0).max(1.0);
        let p = &mut self.pause_ctx;
        p.gfx.combine(Cc::ModulateIaPrim);
        p.gfx.prim_color(255, 255, 255, p.alpha as i16);
        for (i, icon) in icons.into_iter().enumerate() {
            let x = LEFT + (i as f32 * step.min(SIZE as f32 + 2.0)) as i16;
            let mut v = [Vtx::default(); 4];
            set_quad_ob(&mut v, x, x + SIZE, TOP, TOP - SIZE);
            set_quad_tc_cn(&mut v, crate::own_items::ICON as i16, crate::own_items::ICON as i16, [255, 255, 255, p.alpha as u8]);
            p.gfx.vertex(&v, 4, 0);
            // Any of the original's icons, with these texels in place of its own.
            p.gfx.quad(KTex::ItemIcon(0), 0);
            if let Some(q) = p.gfx.quads.last_mut() {
                q.image = Some(icon);
            }
        }
    }

    /// The ocarina made ready to play the song at the cursor: `AudioOcarina_SetInstrument`,
    /// `AudioOcarina_Start` for that song alone, and the playback's staff at no note with `state`.
    fn kaleido_start_song_prompt(&mut self, state: u8) {
        self.audio.audio_ocarina_set_instrument(OCARINA_INSTRUMENT_DEFAULT);
        self.audio.audio_ocarina_start((1u16 << self.pause_ctx.ocarina_song_idx) + 0x8000);
        let staff = self.audio.audio_ocarina_get_playback_staff();
        let staff = self.audio.ocarina.staff_mut(staff);
        staff.pos = 0;
        staff.state = state;
    }

    /// `KaleidoScope_DrawQuestStatus`' last part, with the menu open: the cursor's colour on a song,
    /// and the song's notes: as they're played to Link, or all of them (grey while he plays, his own
    /// over them).
    fn kaleido_draw_song_notes(&mut self, cursor: usize) {
        let alpha_step = self.msg_ctx.regs.ocarina_buttons_appear_alpha_step;
        let p = &mut self.pause_ctx;
        p.gfx.combine(Cc::ModulateIaPrim);

        let ms = p.main_state;
        // (The C then clears it from PAUSE_MAIN_STATE_SONG_PLAYBACK to _SONG_PROMPT_DONE.)
        if p.cursor_special_pos == 0
            && (QUEST_SONG_MINUET..QUEST_KOKIRI_EMERALD).contains(&cursor)
            && (ms < PAUSE_MAIN_STATE_3 || ms == PAUSE_MAIN_STATE_SONG_PROMPT || ms == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG)
            && p.cursor_item[p.page_index.min(3) as usize] != PAUSE_ITEM_NONE
        {
            p.cursor_color_set = if (PAUSE_MAIN_STATE_SONG_PLAYBACK..=PAUSE_MAIN_STATE_SONG_PROMPT_DONE).contains(&ms) { 0 } else { 8 };
        }

        // A note's icon at its height, in this colour.
        let note = |p: &mut PauseContext, quad: usize, button: u8, color: [i16; 3], alpha: i16| {
            let y = p.regs.song_oca_btn_y[button as usize];
            let v = &mut p.quest_vtx[quad * 4..quad * 4 + 4];
            (v[0].ob[1], v[1].ob[1]) = (y, y);
            (v[2].ob[1], v[3].ob[1]) = (y - 12, y - 12);
            p.gfx.prim_color(color[0], color[1], color[2], alpha);
            p.gfx.env_color(10, 10, 10, 0);
            p.gfx.vertex(&p.quest_vtx[quad * 4..], 4, 0);
            p.gfx.quad(KTex::OcarinaBtn(button), 0);
        };
        let color = |button: u8| if button == OCARINA_BTN_A { OCARINA_BTN_A_COLOR } else { OCARINA_BTN_C_COLOR };

        if ms == PAUSE_MAIN_STATE_SONG_PLAYBACK {
            let staff = self.audio.audio_ocarina_get_playback_staff();
            let staff = *self.audio.ocarina.staff(staff);
            let p = &mut self.pause_ctx;
            if staff.pos != 0 {
                let q = &mut p.statics.quest;
                if q.played_song_btns_num == staff.pos as i16 - 1 {
                    q.played_song_btns_num += 1;
                    if let Some(b) = q.played_song_btns.get_mut(staff.pos as usize - 1) {
                        *b = staff.button_index;
                    }
                }
                for j in 0..SONG_MAX_LENGTH {
                    let button = p.statics.quest.played_song_btns[j];
                    if button > OCARINA_BTN_C_UP {
                        break;
                    }
                    let a = p.statics.quest.appear(j, alpha_step);
                    note(p, QUEST_QUAD_SONG_NOTE_A1 + j, button, color(button), a);
                }
            }
        } else if (PAUSE_MAIN_STATE_SONG_PROMPT_INIT..=PAUSE_MAIN_STATE_SONG_PROMPT_DONE).contains(&ms) || ms == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG {
            let song = self.audio.ocarina.song_buttons(p.ocarina_song_idx as u8);
            for (i, &button) in song.buttons_index.iter().take(song.num_buttons as usize).enumerate() {
                let (c, a) = if ms == PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG { (color(button), 200) } else { ([150, 150, 150], 150) };
                note(p, QUEST_QUAD_SONG_NOTE_A1 + i, button, c, a);
            }

            if ms != PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG {
                let staff = self.audio.audio_ocarina_get_playing_staff();
                let staff = *self.audio.ocarina.staff(staff);
                let p = &mut self.pause_ctx;
                let q = &mut p.statics.quest;
                if staff.pos != 0 && q.played_song_btns_num == staff.pos as i16 - 1 && staff.button_index <= OCARINA_BTN_C_UP && (staff.pos as usize) <= SONG_MAX_LENGTH {
                    q.played_song_btns[staff.pos as usize - 1] = staff.button_index;
                    q.played_song_btns[staff.pos as usize] = OCARINA_BTN_INVALID;
                    q.played_song_btns_num += 1;
                }
                for i in 0..SONG_MAX_LENGTH {
                    let button = p.statics.quest.played_song_btns[i];
                    if button > OCARINA_BTN_C_UP {
                        continue;
                    }
                    let a = p.statics.quest.appear(i, alpha_step);
                    note(p, QUEST_QUAD_SONG_NOTE_B1 + i, button, color(button), a);
                }
                if ms == PAUSE_MAIN_STATE_SONG_PROMPT_INIT {
                    p.statics.quest.clear_played();
                    p.main_state = PAUSE_MAIN_STATE_SONG_PROMPT;
                    self.kaleido_start_song_prompt(0xFE);
                }
            }
        }
    }
}

/// `R_PAUSE_SONG_OCA_BTN_Y(0..4)` as the page sets them: A, C-Down, C-Right, C-Left, C-Up.
pub const SONG_OCA_BTN_Y: [i16; 5] = [-62, -56, -49, -46, -41];
