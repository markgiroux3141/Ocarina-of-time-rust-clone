# GAME-14: The title screen and the file select

**Goal:** the game starts as the console starts it: Epona's ride with the logo, Start, the three
files, a name, the options, a file opened. Taken out of Phase 20 ahead of its turn (2026-12-25): it
stands between the player and every other part. Not a phase of the story; the Fire Temple (Phase 15)
is GAME-15.

**Status:** built 2026-12-25; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). One
milestone.

**The answer:**
- **The title screen:** Hyrule Field at dawn, Link on Epona, the logo fading in by itself in its
  flames, "PRESS START" pulsing. Left alone it goes through its demos and comes round again. A
  button in a demo brings the logo back.
- **Start** on the logo opens **the file select**: the files with their names, hearts, medallions
  and deaths; an empty one asks for a name; Copy and Erase with their confirmations; Options (the
  sound, the targeting, the brightness bars).
- **A file opened** starts the game: a new one with the opening. The save prompt's save is there the
  next time.
- **F5** and "Continue playing? No" go back to the title.

[ADR 0101](adr/0101-the-title-screen-and-the-file-select.md). Scripts: `scripts\run\game-title.bat`
(menu 199: empty, `reset`), `test-title.bat` (200), `sandbox-title.bat` (201).

## What was built

- **`game_state.rs`:** the states and what each hands to the next: `ConsoleLogo`'s, `TitleSetup`'s
  and `FileSelect_Init`'s parts.
- **`file_select/`:** `choose.rs` (`z_file_choose.c`), `copy_erase.rs`, `nameset.rs`, `draw.rs`.
- **`en_mag.rs`:** the logo, whole.
- **The importer's `file_select.rs`** and the pack's `table/file_select` (format 39 still).
- **`title_walk.rs`:** `TitleWalk`, a run by the state it sees: Start twice, file 1 named "Li", the
  sound to mono, a copy to file 2, file 2 erased, file 1 opened.
- **The game's `--title`**, the sandbox's `--title` with the script `title`.

## Results

- The run `title`: 643 frames from the title to the opening in Link's house.
- Tests: `title` 9; `targeting`'s "Hold"; the file select's and the save's; the importer's
  `the_file_selects_tables_are_the_overlays`.
- Goldens: 7 new cases (8 hashes): the run, the logo, the name, the options, the copy, the erase, a
  demo.

## Corrections and findings

- **The overlay's symbols are offsets into its data section**, not into its file: read as the latter
  the keyboard was garbage and "Li" was saved as another name.
- **The debug ROM skips any cutscene on Start after frame 20**, the title's too: the first Start went
  to a demo. Kept for play, not for the title.
- **"Hold" targeting read the wrong save:** while Player updates, the save is in `PlayIo`.
- **`@bug (game)`s kept,** none of them seen: "Quit" after an empty file in the copy menu leaves the
  warning set; file 1 is left out of the fade back in after a copy; a file with no sword worn, and
  the keyboard's 65th key, each read one entry past a table.

## Known gaps

- The Nintendo logo before the title; the map select (BACKLOG #114); the other languages.

## How to check

```
scripts\run\test-title.bat
scripts\run\sandbox-title.bat
```

## By hand

`scripts\run\game-title.bat` (menu 199). WASD the stick, Space A, E B, Enter Start, Q Z, F5 the
reset. **`reset`** plays on empty files of its own, so your own save isn't touched.

1. **Leave the title alone:** the music, the logo by itself, then the demos, round to the title
   again. A button in a demo: the logo at once.
2. **`reset`, Start, Start:** the file select. A new file: the keyboard with the stick, A, B to
   delete, Start to END, "END". Its file on the menu.
3. **Options:** the sound (mono, stereo, headset by ear), targeting to Hold. Leave with B.
4. **Copy** the file to another, **erase** it: the windows' moves, the sounds, "No" at the
   confirmations.
5. **Open the file:** the opening plays. With Hold set, Z targets only while it's held.
6. **Save** from the pause menu, **F5**: the title; Start: the file with its hearts and rupees; open
   it: Link in his house.
7. **Die, and "No"** at "Continue playing?": the title.
8. **Your own save** (no `reset`): your files as you left them.
