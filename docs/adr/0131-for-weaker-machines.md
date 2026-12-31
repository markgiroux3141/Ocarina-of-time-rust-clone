# 0131: For weaker machines: lighter people far off, and fewer draws

Date: 2026-12-30. Status: accepted, built.

## Context

After [ADR 0130](0130-a-grid-for-floors-and-walls-and-pictures-for-afar.md) the user chose the smooth pictures for afar, and asked for weaker machines to
be thought of where possible. What was left to do in the heaviest place, the Winding, was its people: 77 of them in view, 2.5 million corners, 831 draws.

## Decision

1. **The smooth pictures are the default.** F7 still goes back and forth in the game; `--sharp` begins without them. The original's pictures never get any.
2. **Two lighter shapes for each creature of our own** (`kit_world::afar`), made as a place opens; no creature has to be made again. All corners in one cell of a
   grid become one, each still on its own bone, so it moves as it did. The first is taken where somebody is less than 0.24 of the picture high, the second under
   0.11: it has the picture's colours in its corners, and is a single draw.
3. **What's the same is drawn together** (`eng_render::lists`): copies of a mesh in a frame share one model, and round shadows are one draw.
4. **Our own models are posed on the card**, as creatures have been since [ADR 0129](0129-creatures-posed-on-the-card-and-flames-in-one-draw.md). The original's
   keep the old way, and their pictures are the same to the last bit.

## Result

On the RTX 3080 at 1920x1440, in milliseconds; "slow" is what 95 of 100 pictures are quicker than.

| | Slow, before | Slow, now |
|---|---|---|
| The Winding, at its gate | 10 | 6.5 |
| The Winding, third ring | 9 to 11 | 6.4 |
| The Gullet's supper | 9.2 | 5.0 |
| Ringstead | not noted | 5.6 |
| The field | 2.7 | 2.4 to 3.0 |

Kept as they were: ten pictures of the original and Link's movement in six of its scenes. In 16 pictures of our own places at most 0.18% of the points differ by
more than 8 of 255, all of them people far off.

It hasn't been tried on a weaker machine; these numbers only say how much less there is to do.

## Left out

- **Compressed pictures:** the Winding's take some 250 MB, which even small cards have, and compressing leaves marks on painted surfaces.
- **A switch for smooth edges:** they cost next to nothing here.
