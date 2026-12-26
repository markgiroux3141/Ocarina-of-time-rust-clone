# 0101: The title screen and the file select

- **Status:** accepted, built in GAME-14 (2026-12-25)
- **Date:** 2026-12-25
- **Builds on:** [ADR 0049](0049-saving.md) (the SRAM, `--file N`),
  [ADR 0047](0047-the-pause-menu.md) (the pause menu's recorder).

## Context

The game started in the middle: a file by `--file N`, a new one always named "LINK", copy and erase
by a tool, F5 straight back into the scene (BACKLOG #21, #22). A feature-complete game starts at its
title screen. Its parts are three game states (`z_opening.c`, `z_file_choose.c` with its two
halves, `z_select.c`) and one actor (`En_Mag`, the logo).

## Decision

1. **A game state is a play state.** `PlayState::next_state` (`NextGameState`: play, title set-up,
   file select) stands for `SET_NEXT_GAMESTATE`; the file select is a play state with no scene and no
   Player that runs `FileSelect::main`. The app, the sandbox and the tests hold, feed and draw one
   thing.
2. **`En_Mag` and the file select whole:** the menu, copy, erase, the name entry, the options, the
   files' details, each `ConfigMode` and `SelectMode` with the C's timers, drawn through the pause
   menu's recorder (`KaleidoGfx`). Its tables (the window's vertices, the keyboard, the labels'
   textures) are read from the overlay's data section by the importer (`table/file_select`).
3. **As the retail game where the debug ROM differs:**
   - file 1 is a file like the others, not the debug save (`debug_features` brings it back, for
     `--file 1 --entrance X`);
   - Start doesn't skip a title cutscene after frame 20: the first press brings the logo up. In
     play the debug skip stays, for the debug starts.
4. **The options work:** the sound setting reaches the audio library, and "Hold" Z-targeting
   reaches Player.
5. **The console's reset goes to the title** for a game started from it. **A game started with no
   place and no save starts at the title screen**, on the save file; every debug start is as it was.
6. **Not ported:** the Nintendo logo (`z_title.c`: only what it does to the save), the debug ROM's
   map select (`z_select.c`, BACKLOG #114), the 64DD, the other languages' labels.

## Consequences

- BACKLOG #21 and #22 are closed. "Continue playing? No" goes to the title screen.
- The HUD, the timers and the pause menu exist only in `GAMEMODE_NORMAL`, as in `Play_Draw` and
  `KaleidoSetup_Update`.
