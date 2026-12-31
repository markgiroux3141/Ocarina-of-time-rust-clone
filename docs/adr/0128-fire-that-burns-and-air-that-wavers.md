# 0128: Fire that burns, and air that wavers

- **Status:** accepted (2026-12-30), built
- **Date:** 2026-12-30
- **Builds on:** [ADR 0033](0033-effects.md) (effects), [ADR 0122](0122-land-out-of-doors-and-flowing-water.md) (pictures that flow), [ADR 0110](0110-scripts-are-luau.md) (scripts)
- **In the files:** [kit_world/src/flames.rs](../../crates/kit/kit_world/src/flames.rs), [kit_play/src/embers.rs](../../crates/kit/kit_play/src/embers.rs),
  [kit_play/src/scripted.rs](../../crates/kit/kit_play/src/scripted.rs), [workshop/buildings/site.py](../../workshop/buildings/site.py)

## Context

Every fire in a world made by code was a picture on two or three crossed cards, which a script made larger and smaller. One saw what it was at once. The original has torches
that burn, but they're things: a city of forges needs a hundred fires, and a place has room for only so many things. The Hold also wanted the heat of Death Mountain Crater, and
in the original that comes with the clock that burns Link up without the red tunic.

## Decision

1. **A place's or a model's `level.json` can hold `flames`.** The engine draws them; no thing and no script is behind one. Each is the original's flame, a card that turns to
   the camera about its foot with two pictures sliding over each other. A wide one has several tongues side by side, each at its own point of the picture, and each leans and
   stretches a little, never two alike.
2. **Smoke is a flame of `kind` `smoke`:** a string of the original's puffs of dust that grow and thin out as they rise.
3. **Nothing is kept between frames.** Where a tongue or a puff is follows from the frame's number and the place, so a hundred fires cost only their drawing.
4. **In the workshop a card with a flame on it only says where a fire is.** `Site.burning` gathers the cards that stand in one another and writes one flame. Whatever was
   built before gets real fire by being made again.
5. **`shimmers`:** the view wavers as in the original's hot places, but Link can stay. `hot` does both, as before.
6. **`air/embers`:** specks that rise out of a fire below, round the camera, as many as one says.
7. **Scripts can throw `"sparks"`** (`me:effect`), for a hammer on hot iron.
8. **A figure that stands still and far off doesn't look for the ground each update**, and nothing can bump into it. Seventy-six people in one place took 14 ms an update; now it's 4.

## Consequences

- A fire far away isn't seen through what stands in front of it, but two fires behind each other can be drawn in the wrong order, as in the original.
- `flames` light nothing. What a fire lights is still painted, or a lamp's.
- Worlds made before 2026-12-30 keep their old cards until they're made again.
