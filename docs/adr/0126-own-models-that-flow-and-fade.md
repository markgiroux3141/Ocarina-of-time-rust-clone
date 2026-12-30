# 0126: Own models that flow and fade

- **Status:** accepted (2026-12-29), built
- **Date:** 2026-12-29
- **Builds on:** [ADR 0119](0119-a-worlds-own-models.md) (a world's own models), [ADR 0122](0122-land-out-of-doors-and-flowing-water.md) (pictures that flow), [ADR 0110](0110-scripts-are-luau.md) (scripts)
- **In the files:** [kit_world/src/places.rs](../../crates/kit/kit_world/src/places.rs), [kit_world/src/place_model.rs](../../crates/kit/kit_world/src/place_model.rs),
  [kit_play/src/scripted.rs](../../crates/kit/kit_play/src/scripted.rs), [kit_app/tests/creatures.rs](../../crates/apps/kit_app/tests/creatures.rs)

## Context

Beating the Whorl changes Underfield's water: thin falls come down whole, and a murky brook runs clear. A place's own water could flow already, but it's part of the ground
and nothing can change it as one plays. A scripted thing could change, but its model was drawn as solid and still.

## Decision

1. **A model of the project's own is drawn as its materials say.** `scroll` flows and `alpha: "blend"` is seen through, as in a place's model. What's solid and what isn't
   are two meshes, one in each of the game's two lists, so that the see-through part comes after everything solid. A model with neither is drawn as before.
2. **`me:fade(0..1)`** is how much there is of the see-through part. It's the prim colour's alpha, multiplied in a second cycle of the combiner, which is how the original
   fades its own effects. At 0 it isn't drawn.
3. **What can be faded is only what's seen through.** Something solid that fades would have to change lists and be sorted, which the original doesn't do either.

## Consequences

- A change in the land can be a thing over it: the clear water lies in the ground, and the murk is a sheet a little above, which fades and is gone.
- See-through things aren't sorted among themselves by triangle, so large sheets are better cut into parts.
- `me:fade` on a model with nothing see-through does nothing, and says nothing.
- Creatures out of a `.glb` neither flow nor fade.
