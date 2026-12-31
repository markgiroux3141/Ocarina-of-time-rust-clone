# 0132: Trees as copies of a few models, which give way to lighter ones

Date: 2026-12-31. Status: accepted, built.

## Context

The trees of our own places were balls with cards stuck to them, and cones on a pole. The user asked for better ones that don't cost much, thought of
lighter versions for afar, and, once they had seen the trial ("much much better"), asked for no popping between the versions.

## Decision

1. **Trees are grown by code** ([workshop/trees](../../workshop/trees/README.md)): a few seeds of each kind, three models each (whole, about a third of the
   triangles, two crossed cards with its portrait).
2. **A place lists its trees** (`copies` in `level.json`, `kit_world::copies`): the models, from which distance each is the one, and for every tree where it
   stands, how far it's turned, how large it is and what its colours are multiplied with. A larger tree changes later. All with the same model are one draw.
3. **One version gives way to the next in half a second** (`"fade"` in `copies` for another time), however fast or slowly one moves. Both are drawn meanwhile, and share
   the four samples each pixel has anyway: as many as the one that comes has, the one that goes lacks (`eng_gfx::G_GIVES_WAY`, `share` in `shader.wgsl`). So
   nothing shows through, nothing has to be sorted, and there's hardly a grid to be seen.
   - **The two distances differ** (the user's idea): the lighter one comes 8 % beyond its distance, the fuller one comes back 8 % before it. Whoever stands in
     between changes nothing. One who turns back halfway sees it go back from as far as it got.
   - For that the game keeps, frame by frame, what each tree is shown with (`copies::Shown`); the picture's time lies between two of its frames. After a
     cut of the view, and out of view, trees change at once.
   - With `"fade": 0` one is there instead of the other from one picture to the next.
4. **What's bumped into is the place's own shape.** Copies are only drawn.

Not done: see-through blending of the whole tree (it would have to be drawn from back to front, and its leaves would show through one another).

## The first two tries

It went by distance alone (8 % before and after), with no time in it, and **it never worked in the game**: `upload_copies` refused every mesh whose pictures have
smaller versions of themselves (`G_AFAR`), which all of a world's own have. So each tree was drawn on its own by the ordinary shader, which knows nothing of
the samples: both versions whole all the way, and two pops instead of a fade. The user saw it; the test hadn't, since its mesh had no such flag. It has now.
The same fault had kept trees from ever sharing a draw.

The second, by time, **faded under Vulkan and popped under DirectX 12**, which the game's window uses on Windows. `share` made its samples as
`(1u << n) - 1u`; under DirectX 12 that came out as all four, whatever `n` was, though the HLSL that naga writes reads right. It's four comparisons now.
Pictures without a window and the tests had used Vulkan. So `kit play --picture` and `kit speed` now draw with what the window has
(`eng_render::windows_backend`), and `posing.rs` runs on every backend there is.

## Result

On the RTX 3080 at 1920x1440, in milliseconds a picture ("middle", two runs each, by turns):

| | Before the fault was found | Now, with `"fade": 0` | With the half second |
|---|---|---|---|
| 1100 trees on hills | 1.6 to 1.8 | 1.6 | |
| 6900 trees | 14.1 to 16.5 | 4.5 to 4.7 | 5.1 to 5.2 |

`eng_render/tests/posing.rs` checks that the two together make a whole one at every step, `kit_world::copies` the half second, the gap and the turning back.

The user saw it first in a room of its own (`world.bat trees --place fade`: "perfect"); since then every place with trees has it.
