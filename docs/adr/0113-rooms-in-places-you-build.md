# 0113: Rooms in places you build

- **Status:** accepted (2026-12-27), built
- **Date:** 2026-12-27
- **Builds on:** [ADR 0112](0112-rooms-doors-between-them-and-ways-out.md) (rooms, doors between them), whose point 2 it replaces;
  [ADR 0111](0111-the-editor-edits-worlds.md) (the editor edits worlds)
- **In the files:** [PROJECT-FORMAT.md](../engine/PROJECT-FORMAT.md), the builder's
  [README](../../crates/tools/overworld/README.md)

## Context

Only places with the original's shape had more than one room, so nobody could build a dungeon. The builder draws a place as one
outline with regions in it, and storeys over that. Rooms are something else: each has a shape of its own, one is loaded at a time,
and what joins them is a door, which in the kit is a thing with a name, facts and settings.

Measured in the original's scenes: two rooms with an ordinary door between them stand 40 apart, the opening is 60 wide and 100
high, and the door is in the middle. The great doors have 120 by 160. The door itself stops nobody. The scene has unseen walls 10
units before it and behind it (20 at the great ones), and going through is the door's own doing. Passages have none.

## Decision

1. **A room is a drawing of its own.** A place's document lists its other rooms (`rooms`), each with everything a drawing has
   (outline, regions, storeys, paths, props), in the place's own measures. The document's own fields are one of them, as with
   storeys. A place without the list builds as it did.
2. **Openings are derived and never kept.** Wherever a door or a passage between two rooms stands, the builder cuts through the wall
   of each. Moving the door moves the opening, and there's never one without the other. A door that no wall is near, or that's too
   near a corner, is said to be so, and both walls stay whole.
3. **They're cut from finished rooms.** The cutting asks for walls and floors, not for a plan, so it will work the same
   on a room that was carved by hand or came from elsewhere ([GEOMETRY.md](../engine/GEOMETRY.md)).
4. **As the original's:** 40 apart, its sizes, its unseen walls before and behind a door. Each room has its own half of the way
   through, so the half behind an opening door is there as soon as that room is.
5. **A room keeps its number.** Taking one out leaves a gap, so `room_3.cleared` never comes to mean another room. A
   place has at most 63.
6. **One collision for the whole place,** as the original has it. The 8,192 corners a place may have are for all its rooms
   together.

## Consequences

- The editor has a tool for rooms (M). A new one lines up with the ones there, 40 from the next. Doors snap into the wall between
  two, and know which two.
- A test makes a place of three rooms as the editor does and walks Link through it in the game: the shut door stops him, A takes
  him through and back, the passage is just walked through, and what's in each room comes and goes
  (`overworld_editor`, `world/walk.rs`).
- Holes from a room to one under it aren't cut yet: the passages down (`passages/shaft`) still need the original's rooms.
- Rooms with an open sky have cliffs and trees round them, which can reach into the room beside them.
- A room's painted ground moves with it. Its bumps (`noise`) come from where it stands, so they change as it's moved.
- Light, echo, heat and theme are still the place's, not the room's.
