# 0112: Rooms, the doors between them, and ways out

- **Status:** accepted (2026-12-27), built; point 2 replaced by [ADR 0113](0113-rooms-in-places-you-build.md)
- **Date:** 2026-12-27
- **Builds on:** [ADR 0109](0109-a-general-engine-beside-the-port.md) (projects, things, facts)
- **In the files:** [PROJECT-FORMAT.md](../engine/PROJECT-FORMAT.md)

## Context

A dungeon of the original's is a list of rooms, of which one is loaded, or two while Link goes from one to the next. What's in a
room is listed with it. The doors and passages between rooms are in a list of the scene's own, spawned by their place in it.
A room is cleared by a flag with its number, set when its last enemy goes. The ground that leads out has a number, which
stands for a number in the scene's list, which stands for a row of one table for the whole game.

All of it has to be in a project for the Deku Tree to be one, without the numbers that only that game has.

## Decision

1. **A thing says which rooms it's in** (`rooms`): one, or the two it joins, or none said, which is all of them. There is no
   second list for doors: a door is a thing like any other, with a name, facts and settings.
2. **The rooms are the shape's.** Only a place with the original's shape has more than one. Levels from the builder are one
   room, as they were; nothing so far needs them to be more.
3. **`room_N.cleared` is a fact** like a thing's own, and can be asked for wherever a condition can. It's set when the last
   enemy in the room is beaten (not when it goes for another reason), and only if something in the project asks for it. So an
   enemy in a room without a puzzle comes back, as one in the open does.
4. **What bars a door is a condition for each side.** The original's types (a switch, the room's enemies, a boss, behind
   Link only) are all `opens_when` and `opens_behind_when`.
5. **Where the ground leads is the place's** (`exits`), by the number it has in the shape, to a place and a start by name.
   There's no table for the whole game. A way to a place that isn't in the project is kept as it is, noted, and leads nowhere:
   places can be added one at a time and find each other.
6. **The editor finds a thing's rooms** by the floor under it, and a door's by what's on either side. It's a suggestion: the
   file holds what's said.

## Consequences

- `kit_compare` puts doors and passages between two of the Deku Tree's rooms in both programs and drives Link through them; the
  two match in every update, rooms loaded and dropped included.
- All 110 of the original's places convert into one world without a problem (`kit_app/tests/rooms.rs`), and the editor finds the
  original's own rooms for each of the Deku Tree's doors and passages (`world_ui/tests.rs`).
- A grotto or a shop used in several places led back by a value the original kept aside. That isn't in the format yet.
