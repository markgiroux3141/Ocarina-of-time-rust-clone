# Creatures by code

People, creatures and bosses the original never had: 266 of them, each with bones, painted pictures and movements, made out of numbers in
Python. None of it reads anything of the original's. The game reads them as [CREATURES.md](../../docs/engine/CREATURES.md) says, and any
other program that knows `.glb` can open them, Blender for one.

`scripts\run\menagerie.bat` (menu 224) is a walk past those that are kept, and the newest 87: 130 so far. The people talk. The others look on until they're
struck; after that they're as they would be in a dungeon.

All 266 can go into a world. The other 136 haven't been fought yet: until [sheet.py](craft/sheet.py) says more of one, an enemy among them has its kind's
usual health and ways, and a person says the line about them from the list. Past some 50 in one room the original's limit is reached, and
the rest can't be struck or bumped into.

## Putting some into a world

```
python workshop/creatures/make.py list                      who there is, or only a group: list below_worst
python workshop/creatures/make.py into gullet mawk usher    their models and scripts into out/worlds/gullet
```

The second also prints what goes into `place.json` for each, with its size, reach and strength filled in. Only `at` and `facing` are left
to say. A folder's path will do for the world's name, so worlds made in the editor can have them too.

In a world made here, `write()` does it:

```python
from creatures import creatures
c = creatures('usher', 'mawk')                        # after begin()
c(things, 'usher', (0, 0, 300))                       # x is the workshop's
c(things, 'mawk', (90, 0, 800), scale=1.4, name='second_mawk', when='lever.on', health=5, values=dict(wakes=200))
```

The Tor and the Shoal who fight can be friends as well: `c(things, 'hobnail', (0, 0, 500), friend=True)` stands there and talks, and `make.py into` prints both.
Whichever it is, it's the same model, so one world can have both.

Give them light: a `lights/lamp` at each candle, or they stand there black ([why](../../docs/engine/CREATURES.md#light)).
[menagerie/place.py](../menagerie/place.py) does both.

## What they do

Three scripts do for all of them. What sets one apart is in [sheet.py](craft/sheet.py), and `values=` changes it for one place.

**`hunt`**, for creatures. It sees Link, comes, lifts its arm, strikes, and rests.

| Value | Means |
|---|---|
| `sees`, `leash`, `roams` | From how far it notices him, how far from home it follows, and how far it wanders with nobody about |
| `speed`, `haste`, `turns` | Units a second; how many times that from further off; how quickly it turns |
| `reach`, `wide`, `quick`, `rest` | Its blow, how fast that is, and how long it stands open afterwards |
| `lunge` | It leaps so far as it strikes |
| `how` | What the blow does besides: `knock`, `fire`, `ice`, `shock` |
| `wakes` | It lies there like a thing, and nobody notices it, until Link is this near |
| `shy` | It only moves while it isn't in the picture |
| `guards` | Weapons bounce off it until it has struck |
| `calm` | It does nothing to Link until he strikes it |

**`boss`** wakes with a look at it, falls on Link close by, sends what it strikes along the floor from further off (`wave`: `dust`, `fire`
or `splash`), and can only be hurt while it's out of breath. With half its health gone it's faster.

**`tell`** is for people. `says` is a list: the first time the first, and so on, then the last again and again. `watches` is from how near
they turn after Link, `walks` how fast they go up and down their `path`.

## Making more

Each is a function in one of the files in `designs/`, with its name and a line about it in the `F` at the end of the file. Copy one that's near what
you want. It makes a `Body`: bones, then skin, each corner on one bone, then pictures, then movements as functions of the time from 0 to 1.
Every one needs `idle`, `walk`, and `strike` or `talk`. Of `strike`, the first 42 hundredths are the lifting (`raise` in the game), the rest is the `blow`.

| File in `craft/` | Has |
|---|---|
| [body.py](craft/body.py) | Bones, tubes, boxes, cards; y is up, it looks towards +z, its left is +x, an adult Link is 60 tall |
| [flesh.py](craft/flesh.py) | Soft bodies that melt into each other, for the deformed ones |
| [clay.py](craft/clay.py) | Bodies out of wet clay, matted hair, rust and brass. They move smoothly: its `snap` goes gently from pose to pose, where flesh.py's jolts. [puppets.py](designs/puppets.py) (17, the Works) and [wilds.py](designs/wilds.py) (12, one or two for each kind of country) and [giants.py](designs/giants.py) (11, the large ones, up to three times Link's height) are made with it |
| [crag.py](craft/crag.py), [tor.py](craft/tor.py) | Living rock in flat facets, with cracks that glow or are filled with brass, and what is forged: plate, straps, blades. `tor()` is the body the Tor share ([tors.py](designs/tors.py), 16; [spall_folk.py](designs/spall_folk.py), the four who live only in [Spall](../spall/PLAN.md): their idle movement is their work, and `HITS` says when a blow lands; [hold_folk.py](designs/hold_folk.py), fourteen workers of [the Hold](../hold/BACKLOG.md), from half a man's height to a giant's). The stone is made of far more triangles than the game gets: `lighten` takes most of them away and keeps their look in one picture |
| [sleek.py](craft/sleek.py), [shoal.py](craft/shoal.py), [shoal_faces.py](craft/shoal_faces.py) | Wet skin, scales, fins and tails. `shoal()` is the slim body the Shoal share ([shoals.py](designs/shoals.py), 17). Their faces are made the game's way: `fair` is the smooth head, and `painted`, `lips_` and `cap` draw the eyes, the mouth and the colour of the head on it. There are three kinds, and `WHOSE` says who has which |
| [people.py](craft/people.py), [folk.py](craft/folk.py), [looks.py](craft/looks.py), [gear.py](craft/gear.py) | People: figures, faces, hair, clothes, what they carry |
| [mugs.py](craft/mugs.py) | Faces with bones in them, for people who aren't pretty: modelled in clay and skinned with few triangles, a jaw that moves, scowls, warts, fists and pointing fingers. `person(..., mug=f)` puts one on; [underfield_folk.py](designs/underfield_folk.py) has ten, and [ringstead_folk.py](designs/ringstead_folk.py) fifteen worn-out ones, all out of one `face` with some thirty measures |
| [beasts.py](craft/beasts.py) | Legs, wings, tails, shells |
| [paint.py](craft/paint.py) | Their pictures |
| [glb.py](craft/glb.py) | Writes the file |
| [sheet.py](craft/sheet.py) | What each is in the game, and what the people say |

```
python workshop/creatures/look.py three mawk     from two sides, in out/workshop/creatures/_look; `two` for how it moves, `work` for what it does all day, `one` for many
python workshop/creatures/clips.py mawk          a moving picture of it
python workshop/creatures/page.py                the page to pick from, out/workshop/creatures/gallery.html
```

A creature is only made again when a file it's made with changes, so a new file costs the others nothing.

A boss that isn't in a file of bosses goes into `LORDS` in [roster.py](craft/roster.py).

A name like `mawk` is also the model's in the world, so a world can't have a piece of its own called the same.
