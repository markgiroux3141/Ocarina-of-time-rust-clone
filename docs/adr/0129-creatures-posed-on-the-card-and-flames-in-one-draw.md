# 0129: Creatures posed on the card, and flames in one draw

Date: 2026-12-30. Status: accepted.

## Context

The Winding took some 50 ms a picture on its rings; 60 a second leaves 16.7. Each creature of ours has 20,000 to 40,000 corners, all moved on
the processor and sent to the card for every picture. Each flame and ember was a model of its own, and there are hundreds.

## Decision

1. **Creatures of a world's own (`G_PAINTED`) are posed on the card** (`vs_bones`), which gets only their bones. The original's models are posed
   on the processor as before: the port's pictures are the ground truth, and stay the same bit for bit.
2. **`DrawParams::together`**: neighbours in the list with the same mesh are one draw with many copies, in the same order. Flames and embers set it.
   The original's draws never do.
3. **Creatures of one kind share their corners and textures** on the card, and are made ready as a place opens (`ActorImpl::looks`), not when one
   first turns towards them (12 ms each).
4. **Who stands still near by looks for the ground every fourth update**, unless pushed. Enemies always look.

## Result

On the RTX 3080, at 1920x1440: the Winding's rings take 6 to 8 ms in the middle, 13 to 23 at most. Pictures of 16 places of ours differ by at most
2 of 255 in a few pixels; those of ten of the original's scenes not at all.
`eng_render/tests/posing.rs` holds both new ways against the old one. `python workshop/craft/speed.py WORLD` measures a place, with
DirectX 12 as the window has it (Vulkan is many times slower with small writes here).

## Not done then

The search for floors and walls goes through every surface of a place, one after another (`eng_collision::bgcheck`, a single subdivision): up to
16 ms an update in the field's Steps. The original has a grid. One that keeps the lists' order would give the same answers: built since,
[ADR 0130](0130-a-grid-for-floors-and-walls-and-pictures-for-afar.md).
