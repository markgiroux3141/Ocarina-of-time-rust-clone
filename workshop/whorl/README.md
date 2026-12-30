# The Whorl

The first dungeon, for a child with a sword and a Deku shield; the slingshot is inside. All of it can be played from the crack to the blue warp.
What it's like to fight in it hasn't been tried by hand yet: see [what's owed](#what-was-tried-and-what-wasnt).

It's a giant shell in the rock behind the falls of [Underfield](../underfield/README.md), behind a round stone cut like its lid. This is
the dungeon by itself, whose ways out lead nowhere; `python workshop/make.py underfield whorl` puts a copy of it into Underfield, where they lead to the falls.

```
python workshop/make.py whorl                   makes it, under a minute (DRAFT=1: smaller pictures)
python workshop/make.py whorl whorl things      only what's placed in it, its scripts and creatures: seconds
scripts\run\world.bat whorl                     plays it
scripts\run\world.bat whorl --spawn heart       starts elsewhere
python workshop/whorl/armed.py                  a second copy, `whorl_armed`, with the slingshot from the start: for trying what comes after it
python workshop/whorl/see.py s.png hall:30      pictures, from a copy of the game of its own (out/workshop/whorl/game; delete it to get a newer one)
python workshop/whorl/plan.py                   the plan: out/workshop/whorl/plan.png
```

## The way through

| Start | Room | What happens |
|---|---|---|
| `start` | The crack | A tunnel from the ring of old blocks behind the falls (`gear.round_way` in Underfield: the same at both ends) |
| `hall`, `door` | 1 The first chamber | Daylight, a pool, the tenant's great lid. High up, out of reach, the end of a broken gutter and an eye |
| `second` | 2 The second chamber | Two Spitters. The lid behind them opens once both are beaten. Navi says what a shield is for as one comes in: one thing without a shield, another with it put away, another with it on |
| `third` | 3 The drowned chamber | Three stones over deep water, with a Spitter on the far beach shooting at whoever jumps |
| `fourth` | 4 The fourth chamber | Two Lodgers among empty shells hold the lid. A barred gap: the tenant, asleep below |
| `nursery` | 5 The nursery | Eggs. Whoever runs wakes what's in them |
| `heart` | 6 The heart | A lid comes up behind Link, and the Borer out of the floor. The slingshot. An eye opens the hatch |
| `balcony`, `gutter`, `brink` | The way above | From the hatch along the gutter and back over rooms 1, 2 and 3. Where it has fallen down, two snails hang from the roof: shot down, they plug the broken props and are steps. At its end a boulder rocks on a last stub of it, over a cracked lid that bubbles at the bottom of the drowned chamber: a seed knocks it off, it goes through the lid and the water goes out. A Spitter sits beyond the steps and shoots at who jumps. A last one holds the ladder down to the first chamber |
| `basin`, `tunnel` | The way below | The drowned chamber's bottom, then under the heart to the first chamber. Two Lodgers |
| `tenant` | 7 The tenant's chamber | The boss, then a heart container and the way home |

The great lid has three eyes in it (`mark`), one for each eye on a column that holds it shut. When one is shot its twin on the lid shuts, and Navi
says how many are left and where (`tell` in `lid.luau`). Once the water has gone the third is shown coming up (`late` in `eyestalk.luau`).

Balls of seeds stand about (`puff`): struck, they burst, leave some or a heart, and grow again.

Three eyes hold the great lid shut, and it says so by winding on a step for each: `one` in the first chamber and
`two` in the second look only at what's as high up as they are, so they're shot from the way above, and `two` peeps out only now and then; `three`
stands in the drowned chamber, and comes out once the water has gone.

## Who lives in it

| Who | How it fights | How it's beaten |
|---|---|---|
| Spitter | Stands still and spits | Its spittle, off the shield, or a seed while it's open. The spittle goes the way the shield faces, as a Deku Scrub's nut does: back only if it's held square, and it can be sent into the other one. Near by it's all shell, and a sword does nothing |
| Lodger | Looks like one of the empty shells until Link is beside it, then has legs, comes round him and throws itself at him | The sword, just after it has thrown itself. Off a held shield it goes over on its back, and stays there longer |
| Hatchling | Runs up and bites | One blow. Better not to wake them |
| Borer | Runs straight at Link, point first. Its shell turns everything. It runs into a shield or a pillar and is out of it for a while | A shield dazes it (3.6 seconds, `dazed`): it doesn't turn, and can be cut from the side or behind, not from before. Or stand behind a pillar: it drills itself fast (3.1 seconds, `held`), and can be cut from anywhere |
| The tenant | Slams, spits; once hurt it takes to the roof as well and lets go over Link | Both its eyes shut at once (a seed each; one opens again after 4.5 seconds): it sinks down and can be cut. On the roof: the same, and it falls |

Their bodies are in `beasts.py`, made like the [creatures](../creatures/README.md); what each does is the script of its name.

## Its rule

An eye on a stalk goes in when Link comes near and comes out again when he has gone, so a sword never reaches it. A seed shuts it for good.
`scripts/eyestalk.luau`; `shy` is how near. A `lid` winds down into the ground once its condition `opens` holds, or once all its `locks` do.

## Its shape

A nautilus: each time round is 2.6 times narrower, and Link goes against the way it grew. So neighbours in the spiral are far apart on foot and one
wall apart in the rock: the heart lies against the first chamber, the fourth against the tenant's. `shape.py` says a place by its turn and by how
far across the tube it is; `at(t, u)` gives the point. The gutter is what's left of the tube that runs through every wall of a real one.

| File | What |
|---|---|
| `shape.py` | The spiral, the walls across it, the floor, what broke in, the ways above and below |
| `paint.py` | Mother-of-pearl, the floor, the slime trail, and the light of what shines |
| `props.py`, `pictures.py` | What stands there and what moves; their pictures |
| `beasts.py` | The creatures |
| `place.py` | Puts it together, `place.json` |

## What was tried, and what wasn't

Tried without a window, piece by piece: each lid and what opens it, the snails as steps and the jumps over them, the ladder up, a real seed at every eye, hanging snail and knot (not at the tenant's eyes), the water going out and
the whole way below, the Spitters' spittle turned back by the shield, the Lodgers and hatchlings waking, the Borer's charge at Link, at a wall and
into a pillar, and the tenant's slam, spitting, sinking down, climbing and letting go.

Not tried: any fight won by hand, the dungeon in one go, whether three hearts and the seeds lying about are enough, aiming at the tenant's eyes, going
down the ladder, how smoothly it runs, and the sounds.

The music is the Deku Tree's, for now. The Borer has the original's mini-boss music while it fights. The tenant has its boss music, then its fanfare, then nothing until Link is out of its chamber.
