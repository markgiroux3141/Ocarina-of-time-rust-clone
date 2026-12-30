# 0125: Items of a project's own, and scripts that lead Link away

- **Status:** accepted (2026-12-29), built
- **Date:** 2026-12-29
- **Builds on:** [ADR 0119](0119-a-worlds-own-models.md) (a world's own models), [ADR 0121](0121-creatures-of-ones-own.md) (creatures out of a `.glb`), [ADR 0110](0110-scripts-are-luau.md) (scripts)
- **In the files:** [kit_project/src/items.rs](../../crates/kit/kit_project/src/items.rs), [kit_project/src/scripts.rs](../../crates/kit/kit_project/src/scripts.rs),
  [kit_world/src/own_items.rs](../../crates/kit/kit_world/src/own_items.rs), [kit_play/src/player.rs](../../crates/kit/kit_play/src/player.rs), [kit_app/tests/items.rs](../../crates/apps/kit_app/tests/items.rs)

## Context

Underfield's quest has villagers who hand Link a clock's key, a pendulum, an apron and a pie, and others who take them. The kit could give only the original's items,
and nothing could be taken from him again. The quest also needs a script to lead him from one place to another.

## Decision

1. **`project.json` lists a project's `items`,** each with a name, one of the project's own models, the words as he gets it and an icon. From then on its name goes wherever
   an item's name goes: `gives`, a chest's `holds`, `start.has`, `has` in any condition, `me:give`. A name the original has already is refused.
2. **They go the original's way.** Each has a get-item number past the original's (from 0x100), so that offering, turning to the camera, holding it up, the jingle, the
   box and a big chest's long opening are Link's own code, unchanged. Only its model, its words and where it's kept are different.
3. **`scale` 1 is as large as the original's things are.** All of those fit a box of 12 units, whether it's a key or a hammer. An own model's longest side is made as long, and
   it turns about its middle. So a pendulum as tall as a door and a pie both look right without trying sizes out.
4. **What he carries is a fact,** `link.clock_key`, saved with the others. So it needed nothing new in a saved game, and old ones still load. No thing's fact and no story's has a name of
   that shape, so nothing else can meet it. He has one or he hasn't: they aren't counted.
5. **Only a project's own items can be taken** (`takes`, `link:take`). The original's would leave holes: a bow gone from a C button, a tunic he's wearing.
   A line that takes what he hasn't got takes nothing, so its `when` should ask.
6. **On the pause screen** they're a row of icons over the staff on Quest Status, the one spot of the four pages that's empty but for a moment. They make way for a song's notes.
   There's no cursor on them, and no name.
7. **`link:go_to("cave.mouth")`** starts the same change of place as a way out, black or white, with Link held where he stands. He doesn't walk on, as over an exit, for he may be
   facing whoever spoke to him. The script ends there.
8. **`kit check` reads names out of scripts** where they're said outright: in `link:go_to`, `link:take` and `me:give`. It doesn't run anything. What's put together as the script runs is
   said on the screen then, as before.

## Consequences

- `pickups/one` can't lie about as an own item: what lies on the ground is one of the original's fixed kinds, down to its behaviour. A `scripted/figure` with the same model and `me:give` does it.
- A shop can't sell them.
- The box doesn't show the icon beside the words, as it does for the original's.
- The editor keeps `items` and `takes` as they are in the files, and has nothing yet to change them with. Its lists of items to give name only the original's.
- An older game can't read a project with `items` or `takes` in it.
