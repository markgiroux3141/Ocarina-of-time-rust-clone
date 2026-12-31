# The wardrobe

A trial (2026-12-29): other clothes for one of the original's people. Most of them have their clothes built into their model, so Saria gets a new
body between her own head and hands, in a plain undershirt and shorts, and anything can be put on over it. **It hasn't been looked at in the game yet.**

```
python workshop/wardrobe/make.py                all outfits, as .glb files in out/workshop/wardrobe
python workshop/wardrobe/make.py winter ranger  only these
```

It reads her model out of `extracted/` (`cargo run --release -p oot_extract`), which comes from your own ROM. Nothing of the original's is kept here, and
what's made has her head and hands in it, so it isn't for passing on.

| File | What |
|---|---|
| `outfits.py` | What she can wear: `kokiri` (her own clothes, redrawn), `sage` (robe and cape), `winter` (coat, scarf, boots), `summer` (dress and straw hat), `ranger` (jerkin and cloak). `plain` is the base. To make another, copy the nearest and add it to `F` |
| `craft/cloth.py` | The garments: tops, trousers, boots, belts, collars, hats, and skirts and capes that hang on bones of their own |
| `craft/saria.py` | The base, and her movements: all of the original's, a walk made from her run, and blinking |
| `craft/figure.py` | A person with a body one can measure clothes on |
| `craft/source.py` | Takes one of the original's people apart |

- **A garment is measured on the body:** from here to there, so far out. A sleeve's corners are on the same bones as the arm in it, so nothing comes through when she bends.
- **Skirts and capes** are worked out beforehand for every frame of every movement: how far the arms and legs push them out.
- **Another person** needs a file like `saria.py`: the names of the bones, an even pose, and the body's measures.
