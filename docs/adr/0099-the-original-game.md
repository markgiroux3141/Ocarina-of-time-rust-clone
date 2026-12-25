# 0099: The original game, not Master Quest

- **Status:** accepted (2026-12-25)
- **Date:** 2026-12-25
- **Supersedes:** the choice of dungeons in [ADR 0003](0003-rom-version.md) (the ROM to develop
  against), [ADR 0028](0028-phase-6-master-quest-and-the-decomp-upgrade.md) (Master Quest's Deku
  Tree, one ROM) and [ADR 0062](0062-the-aim-master-quest-and-the-game-editor.md) ("Master Quest
  throughout"). The rest of those records stands: the aim, the pinned decomp, the pack.

## Context

The clone was built on the Master Quest debug ROM (gc-eu-mq-dbg), so its dungeons were Master
Quest's. The user asked to move to the original game. They have the original's debug ROM too
(gc-eu-dbg, `ZELOOTD.z64`), and the pinned decomp commit (52a510f, ADR 0031) builds both versions.

What differs between the two, comparing the two ROMs' packs record by record:

- the dungeons' scenes and rooms: which actors stand where, their params, the chests, the switch
  flags, some doors, a few spawns and camera settings; the rooms' shapes are the same;
- the pause map's tables for the dungeons (the chests' marks, the floors);
- the title's logo;
- one block of the audio driver's noise;
- the addresses of code and overlays, which matters where a table or texture is read by address.

Everything else (the overworld, the towns, the bosses' own fights, objects, texts, sounds,
animations) is byte for byte the same.

## Decision

- **The game is the original.** `oot import` takes the original's debug ROM (`rom` in `oot.toml`),
  and the game refuses a default pack that isn't its. There is no switch between the two games.
- **The importer knows both versions** (`oot_import::symbols::Version`): each reads its own
  symbols, segments and extracted C. The pack's header says which it came from (`INFO_VERSION`).
- **Master Quest stays as a test fixture only.** About 60 test files check an actor in the Master
  Quest room where it was ported: they place Link beside that room's switch, torch or enemy. An
  actor's behaviour doesn't depend on the version, so those tests are still the proof that the
  port follows the C, and rewriting them would prove nothing new. `oot import --mq-fixture` writes
  their pack (`packs/mq.pak`, from `mq_rom` in `oot.toml`, optional); without it those tests skip.
  Nothing the game runs opens it.
- **Presets are the original's.** A dungeon preset (`cavern-*`, `jabu-*`) sets the flags the
  original's rooms use. The same name with `mq:` in front puts Master Quest's, for the tests and
  the runs. A few moments exist only in Master Quest and only have the `mq:` form
  (`mq:cavern-stairs`, `mq:cavern-song-of-time`, `mq:cavern-rooms`, `mq:jabu-room-14`,
  `mq:jabu-web`).
- **Scripted runs:** those that only pass through a dungeon, or whose way is the same in both, run
  on the original (the way into the Deku Tree, the push block, the pause menu, the map, saving, the
  boss door, the Bomb Flowers at the cavern's door, the bosses). Those written along Master Quest's
  rooms stay the fixture's (the sandbox's `--mq-fixture`). They aren't rewritten for the original:
  the new dungeon routes are hand tests from debug starts.
- **Debug starts are the original's** (`scripts/run/game-*.bat`). `tests/run_starts.rs` reads every
  dungeon start out of those scripts and checks that Link can stand there and stays in the room.

## Consequences

- **`En_Trap`** (the blade traps) is ported: the one actor the original's first three dungeons
  place that wasn't. `run_starts.rs` checks that no room of the three has an
  unported actor.
- Dungeon phases from here on are surveyed on the original's rooms. The Forest Temple's survey
  (GAME-13) is redone; the actors it still needs are the same as Master Quest's.
- An actor placed only in Master Quest is still worth porting for the editor (ADR 0062's aim: every
  object and dynamic), but no phase needs it.
- Records of finished phases (GAME-05, GAME-09, GAME-10, their ADRs and handoffs) describe Master
  Quest's rooms, as they were built. They stay as written, with a note at the top.
- A test for an actor first met in a dungeon is written in the original's room from now on.
- A machine with only the original's ROM can build, play and run every test but the fixture's.
