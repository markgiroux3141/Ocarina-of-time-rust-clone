# 0127: Songs of a project's own

- **Status:** accepted (2026-12-29), built
- **Date:** 2026-12-29
- **Builds on:** [ADR 0125](0125-items-of-a-projects-own.md) (items of a project's own), [ADR 0110](0110-scripts-are-luau.md) (scripts)
- **In the files:** [kit_project/src/songs.rs](../../crates/kit/kit_project/src/songs.rs), [kit_world/src/own_songs.rs](../../crates/kit/kit_world/src/own_songs.rs),
  [kit_play/src/scripted.rs](../../crates/kit/kit_play/src/scripted.rs), [kit_app/tests/songs.rs](../../crates/apps/kit_app/tests/songs.rs)

## Context

What lies under Ringstead turns on a tune: a skeleton plays it without its last note, the dead can't rest for it, and Link learns the whole of it and plays it to them. A
script couldn't hear a song, teach one or play one, and the tune would have had to be one everybody knows.

## Decision

1. **A song of one's own takes the place of one of the original's** (`songs` in `project.json`). The original has room for twelve songs in the saved game, on the pause
   screen and in the ocarina's own code. A thirteenth would need all of those made anew, and a new game hardly needs twelve.
2. **Scripts:** `on_song(me, song)` when one has been played, `me:teach(song, near)` at a stone or a person, `me:note(button, heard_from, bend)` for somebody who plays. The
   notes are the ocarina's own instrument, so that a script's tune and Link's sound alike.
3. **Learning a song counts as playing it.** He has just played it through, and whoever listens heard it.
4. **`words`** gives one of the original's items words of the project's own as Link gets it.
5. **An `exits/box` takes Link off a ladder, too, and out of the air.** An exit in the ground still waits until he's near it.
6. **A surface `brink`** for the ground round a hole one is meant to go down: he neither jumps across nor catches hold of the edge. It's the original's floor property 9.
7. **A place that has been entered is kept ready** while the game runs. Coming out of a house into the field took four seconds.

## Consequences

- Where a thing of the original's listens for the song that was replaced, it hears the new one.
- A place that's kept takes memory for as long as the game runs. Its things, facts and weather are made anew each time as before.
- Changing a file as the game runs lets go of what was kept.
