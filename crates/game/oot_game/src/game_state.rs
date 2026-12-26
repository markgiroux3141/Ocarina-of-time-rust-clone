//! The game states around `Play_Init` (docs/adr/0101-the-title-screen-and-the-file-select.md):
//! `SET_NEXT_GAMESTATE`'s choice when one ends, the title screen's set-up (`z_opening.c`) and the
//! file select's state (`FileSelect_Init`, `FileSelect_Main`; its menu is `crate::file_select`).
//!
//! The game has a state of its own kind for each (`GameState`, its overlay). Here every state is a
//! `PlayState`, which the frontends hold, feed and draw: the title screen is one in the C too (the
//! title's cutscenes in `Play_Init`), and the file select's is one with no scene, no actors and no
//! Player, whose frame is [`FileSelect::main`]'s ([`PlayState::is_file_select`]).
//!
//! The order in the C: `ConsoleLogo_Init` (the Nintendo logo, not ported: [`console_logo`] does what
//! it does to the save), `TitleSetup_Init` ([`title_setup`]), `Play_Init` on the title's cutscene,
//! `En_Mag` (Start: `GAMEMODE_FILE_SELECT` and a transition), `FileSelect_Init`, a file opened,
//! `Play_Init`. "No" to the game over's "Continue playing?", and `ENTR_LOAD_OPENING`, go to
//! `TitleSetup_Init`. The debug ROM's map select (`z_select.c`) isn't ported.

use std::sync::Arc;

use eng_collision::bgcheck::CollisionContext;
use eng_input::pad::Input;
use glam::Vec3;

use crate::audio::GameAudio;
use crate::data::GameData;
use crate::file_select::{FileSelect, FileSelectState};
use crate::play::PlayState;
use crate::play_scene::GameAssets;
use crate::player_lib::PlayerRules;
use crate::save::*;
use crate::skybox::{SKYBOX_DRAW_128, SKYBOX_NORMAL_SKY, SkyboxContext};
use crate::sram::{Sram, SramContext, sram_init_sram};

/// `SET_NEXT_GAMESTATE`'s: what `Graph_Update` runs once this state's `running` is cleared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextGameState {
    /// `Play_Init`.
    Play,
    /// `TitleSetup_Init`.
    TitleSetup,
    /// `FileSelect_Init`.
    FileSelect,
}

/// `CS_INDEX_3` (`z64cutscene.h`): the title screen's first scene layer.
const CS_INDEX_3: u16 = 0xFFF3;
/// `R_UPDATE_RATE` in the file select (`FileSelect_InitContext`'s `SREG(30) = 1`): 60 frames a
/// second.
pub const FILE_SELECT_UPDATE_RATE: u16 = 1;
/// `FileSelect_SetView`'s `fovy`.
const FILE_SELECT_FOVY: f32 = 60.0;

/// What `ConsoleLogo_Init`, `_Main` and `_Destroy` (`z_title.c`) do but for the logo: `fileNum`
/// 0xFF, `Sram_InitSram` (the settings, and a blank cartridge's header), the sound setting, and on
/// to the title screen with no music kept.
pub fn console_logo(sram: &mut Sram, audio: &mut GameAudio) -> SaveContext {
    let mut save = SaveContext::blank(0, false, 0);
    save.file_num = 0xFF;
    let mut sram_ctx = SramContext::sram_alloc();
    sram_init_sram(&mut save, &mut sram_ctx, sram, false);
    audio.audio_set_sound_output_mode(save.sound_setting as i8);
    save.seq_id = crate::audio::NA_BGM_DISABLED as u8;
    save.nature_ambience_id = crate::audio::NATURE_ID_DISABLED;
    save.game_mode = GAMEMODE_TITLE_SCREEN;
    save
}

/// `TitleSetup_SetupTitleScreen` (`z_opening.c`): the title screen's save, the debug save's
/// (`Sram_InitDebugSave`, whose entrance is Hyrule Field's) for an adult, on `CS_INDEX_3`.
pub fn title_setup(save: &mut SaveContext) {
    save.game_mode = GAMEMODE_TITLE_SCREEN;
    save.adult = true;
    save.init_debug_save();
    save.cutscene_index = CS_INDEX_3;
    save.scene_layer = crate::scene::SCENE_LAYER_CUTSCENE_FIRST + (CS_INDEX_3 & 0xF) as usize;
}

impl PlayState {
    /// Whether this state is the file select's.
    pub fn is_file_select(&self) -> bool {
        self.file_select.is_some()
    }

    /// The game from the console's start: the logo's work on `sram`, then the title screen.
    pub fn title_screen(assets: Arc<GameAssets>, data: Arc<GameData>, rules: Arc<PlayerRules>, mut sram: Sram, mut audio: GameAudio) -> anyhow::Result<PlayState> {
        let mut save = console_logo(&mut sram, &mut audio);
        title_setup(&mut save);
        let mut play = PlayState::play_init_with(assets, data, rules, save, audio)?;
        play.sram = sram;
        Ok(play)
    }

    /// `FileSelect_Init`: the file select's state, over `save` and `sram`.
    pub fn file_select_init(assets: Arc<GameAssets>, data: Arc<GameData>, rules: Arc<PlayerRules>, save: SaveContext, sram: Sram, audio: GameAudio) -> PlayState {
        let mut play = PlayState::new(data, rules, CollisionContext::new(Default::default()), (Vec3::ZERO, 0), save.adult);
        play.save = save;
        play.sram = sram;
        play.audio = audio;
        play.r_update_rate = FILE_SELECT_UPDATE_RATE;
        play.file_select = Some(Box::new(FileSelectState::init(&mut play.save, &play.sram, &mut play.audio)));
        // FileSelect_InitContext's sky: Skybox_Init at midnight, envCtx's fields (the clear days'
        // config 2), and the first Environment_UpdateSkybox.
        play.skybox_ctx = SkyboxContext::init(SKYBOX_NORMAL_SKY, SKYBOX_DRAW_128, &assets.env, play.save.skybox_time, false).0;
        play.env_ctx.skybox_config = 2;
        play.env_ctx.skybox1_index = 99;
        play.env_ctx.skybox2_index = 99;
        play.env_ctx.skybox_blend = 0;
        play.assets = Some(assets);
        play.file_select_update_skybox();
        play.reset_blending();
        play
    }

    /// `Environment_UpdateSkybox(SKYBOX_NORMAL_SKY, &this->envCtx, &this->skyboxCtx)`.
    fn file_select_update_skybox(&mut self) {
        let Some(assets) = self.assets.clone() else { return };
        self.env_ctx.update_skybox(&assets.env, SKYBOX_NORMAL_SKY, &mut self.skybox_ctx, &mut self.env_statics, false, self.save.skybox_time);
    }

    /// The file select's frame (`FileSelect_Main`); once a file is opened, on to `Play_Init`.
    pub(crate) fn file_select_update(&mut self, input: Input) {
        let Some(mut fs) = self.file_select.take() else { return };
        self.input = input;
        if let Some(assets) = self.assets.clone() {
            FileSelect { fs: &mut fs, save: &mut self.save, sram: &mut self.sram, audio: &mut self.audio, rumble: &mut self.rumble, input, tables: &assets.file_select }.main();
        }
        if !fs.running {
            self.next_state = Some(NextGameState::Play);
        }
        self.file_select = Some(fs);
        // The draw's (the modes' draws update the sky they've just drawn).
        self.file_select_update_skybox();
    }

    /// The view the file select draws its sky with (`FileSelect_SetView`: at the origin).
    pub(crate) fn file_select_view(&self) -> Option<crate::camera::CamView> {
        let fs = self.file_select.as_ref()?;
        // Before the first draw the eye is where the first one puts it.
        let eye = if fs.sky_eye == [0.0; 3] { [1000.0, -700.0, 1000.0] } else { fs.sky_eye };
        Some(crate::camera::CamView::new(Vec3::from(eye), Vec3::ZERO, FILE_SELECT_FOVY))
    }

    /// The file select's draws: the menu and the controls' label in the menu's view, then the black
    /// over the screen.
    pub(crate) fn file_select_draw(&self, out: &mut eng_gfx::DrawLists) {
        let Some(fs) = &self.file_select else { return };
        out.pillarbox = true;
        if self.updated {
            out.pause = fs.draw_cmds();
            out.pause_view = Some(crate::kaleido::gfx::PAUSE_VIEW);
        }
        out.overlay_fill = self.file_select_fill();
    }

    /// `sScreenFillAlpha`'s black.
    pub(crate) fn file_select_fill(&self) -> Option<[u8; 4]> {
        let fs = self.file_select.as_ref()?;
        let a = if self.updated { fs.screen_fill_alpha.clamp(0, 255) as u8 } else { 255 };
        (a > 0).then_some([0, 0, 0, a])
    }
}
