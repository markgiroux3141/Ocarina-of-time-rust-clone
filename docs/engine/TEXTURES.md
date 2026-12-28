# Textures that fit any shape

- **Status:** built (2026-12-27), all six: items 1 and 2 in [ADR 0117](../adr/0117-second-layers-and-walls-in-parts.md), 3 to 6 in
  [ADR 0118](../adr/0118-colours-growth-and-a-worlds-own-textures.md). "Today" below is before that. The pictures are mock-ups, in `out/trial/textures/` (not in the
  repo: they're made from the ROM's textures), and so are the scripts that drew them.
- **Asked for:** texturing that bends to the shape. A wall with grass at its foot can only repeat or stretch today.

## What's in the way

1. **We drop half of many textures.** The original mixes two textures on a lot of what it draws: 45% of the surface
   outdoors, 30% in dungeons. One is large and soft, the other usually repeats 4 to 16 times finer and gives the grain up
   close. Of the 480 materials our themes draw with, 74 are such mixes. We have both layers for three of them (Kokiri's ground and
   Kakariko's two). The other 71 show only the soft one, so Hyrule Field's ground is a blur (picture 1).
2. **A cliff's texture is three things in one picture:** an edge of grass, the rock, and a foot. So the rock can only
   get taller by turning over and over, which makes mirrored shapes, or by stretching, and a low wall squashes all three
   (picture 2).
3. **An edge belongs to its rock.** Grass comes with Hyrule Field's cliff, not with a temple's brick.
4. **One small picture repeats.** Most of the original's are 32 by 32 texels. Its artists hid that with shapes and shade; a tool
   can't count on that.

## What to build, in order

1. **Both layers, everywhere the original has them** (built)**.** A material gets a second texture with its own size and strength. The
   renderer can already draw two at once. This is a repair more than an idea, and it helps every place already made.
2. **Walls in three parts: edge, body, foot** (built)**.** The body keeps one grain at any height. The edge and the foot are strips
   that keep their own size and follow the wall's top and bottom, on slopes too. The builder takes the original's cliffs apart by itself.
   Then any edge goes on any wall: grass on tomb blocks, snow on bark. In the editor: *Edge*, *Wall* and *Foot*, each a
   choice, and *none* is one.
3. **Grown from a sample** (built, for rock and for ground)**.** Patches of an original's texture are put together again, cut where the seam shows least. That
   gives a larger piece, or several that fit beside each other, with the original's own texels. It works for rock, moss, bark and
   grass. It's no help for anything with a design, and little for a strong pattern such as Zora's cliffs.
4. **One drawing, any palette** (built)**.** The forest temple's brick in the fire temple's colours. A place could have a palette
   of its own, and everything in it would belong together.
5. **What grows where** (built)**.** Moss up from a wet foot, sand against a wall, wear on a path: a second material, blended in by
   the wall's own points. Rules place it (near water, at the foot, on ledges), and a brush changes it. The dirt paths are drawn this
   way already.
6. **Drawn by rules, and your own pictures** (built)**.** Bricks, blocks, planks and layered rock, from a few settings, in an
   original's palette. They're plainer than the original's, which were painted by hand. Their worth is that they are ours: a world
   could be shared with them in it. Your own PNGs go in the same way, brought to the console's sizes and colours.

## Limits to keep

The look is the original's, so these are rules of the tool, not settings:

- At most 64 by 64 texels a texture, or the same amount in another shape, and few colours.
- At most two layers on a surface. What blends them is stored at the corners, so a finer blend needs more corners.
- The size of a texel stays near what the original uses in such a place.
- Everything is made when a place is built. The game itself only draws textures, as the original does.
- A world stores the recipe (which texture, which seed, which palette), never a picture made from the ROM.

What this rules out: sharp modern textures, many layers with painted masks, and textures computed while playing. They
are more flexible, and they would stop looking like this game.

## What it costs

- The strips for edge and foot are more triangles. The body needs fewer, as it no longer has to be cut at every repeat.
- Several bodies beside each other need a cut where one changes to the next. One larger body is cheaper; try that first.
- Places already made would look different, better in most cases. They keep the old way until you choose the new one, except for the
  second layer, which is only a repair.
