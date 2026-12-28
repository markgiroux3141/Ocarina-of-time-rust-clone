# A world's own models

For what the original never had: a pair of scales, a bell, a counter, the beam under your own ceiling. A model is a file in
the world's `models` folder that puts simple solids together, the way most of the original's furniture was made. Nothing of
the game's is in the file, so a world can be shared with its models in it. For what has bones and moves, a person or a creature, see
[CREATURES.md](CREATURES.md).

```json
{
  "about": "One of the posts the lamps stand on.",
  "theme": "lon_lon_buildings",
  "parts": [
    { "box": [40, 40, 10], "material": "lon_lon_buildings:wall" },
    { "round": [[12, 0], [8, 10], [8, 90], [14, 100], [0, 100]], "at": [0, 0, 10], "sides": 8, "material": "own:bronze" },
    { "cross": [10, 60], "at": [0, 0, 110], "material": "own:chain", "solid": false }
  ]
}
```

That's `models/post.json`. It's used in two ways:

| Where | Called | For |
|---|---|---|
| In a place, as a piece | `own:post` | What only stands there. In the editor: K (Props), under *own*. In `shape.json`: `{ "piece": "own:post", "at": [100, 200], "yaw": 90 }` |
| On a thing with a [script](SCRIPTS.md) | `own/post` | What moves: `"model": "own/post"`, and `"shape": "own/post"` for what Link stands on. With `"scale": 1`: it's as large as you drew it |

## The parts

Lengths are in the game's units (an adult Link is about 60 tall). **x** is east, **y** north and **z** up, from the point where the model
is put. A piece without a turn, or a thing with `facing` 0, stands as you drew it.

Each part is one of these:

| Part | Is |
|---|---|
| `"box": [w, d, h]` | A box: how wide, deep and high. It stands on `at`, which is the middle of its bottom |
| `"round": [[r, z], …]` | An outline turned round, as on a lathe: how far out, how high. Written from the bottom up it's seen from outside, from the top down from inside |
| `"cross": [w, h]` | Two flat pictures across each other, seen from both sides: a chain, a rope of leaves. Nothing bumps into it |

| Setting | Left out | Means |
|---|---|---|
| `material` | needed | What it's made of: a floor's or a wall's name (`boards`, `ganons_castle:wall`, `wall^spirit_temple`), or a [texture of your own](MAKING-A-WORLD.md#your-own-textures) (`own:bronze`) |
| `color` | none | `"#c89868"`: a colour over it, which darkens. One material does for light and dark wood |
| `at` | `[0, 0, 0]` | Where it goes |
| `turn` | `[0, 0, 0]` | Degrees about its x, then its y, then its z |
| `around` | 1 | So many of it, evenly round the model's middle: four legs, eight spokes |
| `sides` | 12 | How many sides a `round` has, 3 to 48. More than 8 look smooth |
| `across` | as the material has it | How far one repeat of the picture goes |
| `fit` | none | `[1, 1]`: the picture goes over a face exactly once, whatever the face's size. `[2, 1]`: twice across, for half a front that's mirrored. 0 for one of them keeps the picture's shape: `[1, 0]` is once across and as often up as that makes |
| `faces` | none | What's different about one face of a box or one end of a `round`: `front` (north), `back`, `left`, `right`, `top`, `bottom`, or `sides` and `ends` (left and right) together. Each has its own `material`, `fit`, `across` and `color` |
| `solid` | `true` | Link bumps into it. Leave it out of small parts: what can't be reached needs none |
| `surface` | `stone` | What it is to walk on |

`theme` says whose materials are meant when a name doesn't. `about` is for you. `grounded` (0 to 1) darkens the model towards its foot, as
the original's shadows in corners do: 0.35 suits furniture.

## Painting it

Wood on a counter's six sides is still a box with wood on it. The original painted each thing: a chest's front has its lock, its
iron bands and their nails, and the shadow under the bands, all in one small picture that covers that front once. So make a picture for
each face that's looked at, and lay it on with `fit` and `faces`:

```json
{ "box": [70, 44, 30], "material": "own:coffer_front", "fit": [1, 1],
  "faces": { "top": { "material": "own:coffer_in", "fit": [1, 1] },
             "ends": { "material": "own:coffer_side", "fit": [1, 1] } } }
```

- **Put the picture in the world's `textures` folder,** as a PNG. It's then `own:` and its name
  ([more](MAKING-A-WORLD.md#your-own-textures)). Paint it again and save, and the model is made again.
- **32 × 32, 64 × 32 or 32 × 64** is what the original gave a face. At most 64 × 64, and in 16 colours if it's larger than 2048 pixels in all.
- **Paint the depth in:** light on upper edges, dark below them, a shadow under whatever stands out, dirt towards the
  edges. The game has no other relief.
- **Half is enough** for what's the same left and right. Say `"mirrored": true` in the picture's `.json` and lay it on with `[2, 1]`; a round dish is a
  quarter, `[2, 2]`. That's how the original got its detail from so few pixels.
- **Use a picture again** where it makes sense: one iron band does for every band, one end of a counter for both.
- A `round` takes its picture round it and up the whole outline. For a bell with a rim, a body and a shoulder, make three parts, each
  with its own picture.

`worlds/weighhouse/textures` has some forty to look at.

## Good to know

- **Save the file and it's made again,** and so are the places it stands in, if the editor is open. `overworld_editor --build WORLD`
  makes them without a window. What's made lies in `models/<name>/`, which holds textures from your ROM: don't share those folders.
- **What's wrong is said** by the editor and by `kit check`, with the part's number.
- **Its light is painted on once,** from above, as in the original's dungeons. It doesn't follow the time of day.
- **Hidden faces still count.** A box inside a box is drawn. A few hundred triangles are plenty for one thing; the original's
  were less.
- **The editor doesn't draw them on things yet,** only as pieces: a thing with an own model shows as a mark there.

The Weighhouse ([worlds/README.md](../../worlds/README.md#the-weighhouse)) is furnished with them: 50 or so, from a sack to the great scales.
