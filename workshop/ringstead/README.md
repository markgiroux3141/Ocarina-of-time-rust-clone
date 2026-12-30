# Ringstead

The castle town in the middle of the field, as a world of its own to walk about in: `scripts\run\world.bat ringstead`. It's what one
meets after Underfield, and is meant to be the opposite of it: old, wet, poor and mostly empty.

One starts on the road, and the drawbridge is up. Everything inside the walls can be walked round, and six doors open: the alehouse,
the longhouse, the cottage, the stone hut, the church, and the keep up its stair.

It also stands in [the field](../field/README.md), on the lower step of `steps`: `world.bat field --place steps --spawn above`.

Under the church lie the dead, and somebody is playing the old queen's ocarina down there: [below](#under-the-church). Where the idea comes from, and two that
weren't taken: [CATACOMBS.md](CATACOMBS.md).

## Making it

```
python workshop/ringstead/place.py                     all of it
python workshop/ringstead/place.py ringstead keep      only these of its places
set DRAFT=1                                            a fifth of the paint, for trying things out
python workshop/ringstead/try_.py OUT.png gatehouse    one building or thing by itself, under a grey sky
python workshop/ringstead/walk.py OUT.png ringstead 0,0,1900,0 u60 u60,a1    Link does what the pad says, and a picture of it
```

The painting is shared out among several programs (`SHARES`, else 8). It's kept in `out/workshop/ringstead` for as long as the files it was
made from stay the same, so changing people, words or scripts takes under a minute. A run that's broken off goes on where it was.

## Where things are

| File | Has |
|---|---|
| `worn.py` | What it's made of: unpointed stone, limewash the rain has run down, grey thatch, mud, ivy. `settle` lets a whole house sag |
| `cots.py` | The village's houses |
| `stone.py` | Walls, towers, the breach, both gates, the drawbridge, the keep, the church |
| `things.py` | What stands about. `aged` greys an object of [objects/](../objects/README.md) |
| `town.py` | Where it all stands, the land, the ways, the moat, the grass |
| `within.py` | The six insides |
| `under.py` | The catacombs, and everything that happens in them |
| `dead.py` | The four kinds of dead: `python workshop/ringstead/dead.py look OUT.png [NAME or ANIM ...]`, `faces OUT.png` |
| `people.py` | Who's there, what they say, the bridge |
| `paints.py`, `place.py` | The sharing out, and what writes the world |
| `scripts/` | The guard who calls, the leaf, its chains, what can be read; the dead, the Piper, the gate, the stone, the King behind his door |

The fifteen people are in [ringstead_folk.py](../creatures/designs/ringstead_folk.py): one `face` with some thirty measures makes all of them.

## How the bridge works

The leaf turns on its hinge at the sill, and a chain on each side runs from a ring near its far end into a slot over the gate. While it's
up it stands in the gateway and closes it. Osric, over the gate, sees whoever comes within reach of the road's end and calls down; then
it's let down, and it stays down (`drawbridge.on`). The chains are eleven pieces a side that go by how far up the leaf is, and go in at
the slot one by one.

Whoever gets in another way and comes to the gate from inside is let out too.

## Under the church

The way in is the open grave beside the church. Its bottom has fallen through, and Ulf has put his ladder down. The place is `catacombs`; each of its rooms has a start:
`world.bat ringstead --place catacombs --spawn` `grave`, `gallery`, `bones`, `well`, `gate`, `crypt` or `stone`.

**What holds it together is one fact, `piper.on`:** he's playing. He plays for about eight seconds, gets one note short of the end, and is out of breath for five.

| | While he plays | While he's out of breath |
|---|---|---|
| The dead (`dead.luau`) | Those near Link get up and come | They fall down where they are, and can't be struck |
| The two at the gate (`holder.luau`) | Hang on to its bars, so it's shut | Let go, and the weight on its chain lifts it |
| The deaf ones (`stopped.luau`) | Walk | Walk: they hear nothing, but they see |

**The Piper** (`piper.luau`) goes from tomb to tomb while he plays, and leaps away from whoever comes near. Out of breath he comes down and can be struck three times. A seed from the
slingshot stops him early. From half his health on he plays longer and rests less. Two of the six round him get up each time, by turns.

**A deaf one** drags himself up and down until he sees Link; from behind one can cut him first. From a little way off he sinks back and throws himself at Link, all his length: a
step aside or the shield, and he lies there for more than a second and has to push himself up. Near by his long arm comes round, and a shield throws him back off it. Cuts don't stop him; a
stone from the slingshot does, before he has let himself go. His movements are poses with the feet where they were put (`keyed` in `dead.py`), so the good foot never slides.

**The heads in the bone room** are each one there (`skull1` in `under.py`), stacked on thigh bones in eight recesses (`kept`). The walls are plain stone. A picture of skulls on the walls
was tried first and looked bad.

**Weapons work down there** because the place is like `royal_familys_tomb`. One like `links_house` puts sword and slingshot away, so nothing that fights may stand in it.

**Afterwards** Link has the ocarina, and the dead at the gate won't let him out. The queen's tomb has the whole tune cut in it: before it he takes out the ocarina and learns it, and with that
they lie down for good (`hush.on`). The bar on the door to the church can be lifted from below. That door is the quick way from then on.

**In the town** Ulf, Nan, Pell and Wren have something else to say after that (`LATER` in `people.py`). Whoever plays the tune at the King's barred door puts him to sleep (`keep.king.on`):
the steps stop, the rain thins, and Hild, Godwin and Tam notice.

Not explained on purpose, for later: who barred the door from the side of the dead, and what knocks behind the sealed one.

The open grave is `PIT` in `town.py`: three squares of the ground each way are left out and filled with one that has a hole in it, of a surface Link drops from rather than jumping across.
