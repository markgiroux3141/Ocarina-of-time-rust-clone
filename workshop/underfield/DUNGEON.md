# Where the sword and the slingshot are earned

Decided on 2026-12-29:

- **The sword** is in a cage in the basement of the manor. How one gets it: [MANOR.md](MANOR.md).
- **The slingshot** is in [the Whorl](../whorl/README.md), the first dungeon. Its door is the round stone in the cave at the foot of the falls.
- **The Deku shield** is sold at the lamp house for 40 rupees.

The order: village, shield, sword, the cave behind the falls, the Whorl, slingshot, and then the whole of the Coil.

The two chests that used to hold the sword and the slingshot are gone. 
## How the Whorl is joined on

- **In:** two ropes hold the round stone (`shell`). Cobb tied them, after his slingshot fell in and the stone began to turn. The sword cuts them, so nobody gets in without it. Nothing at the stone asks for the shield, but the second chamber can't be passed without one: a sword does nothing to a Spitter, and its spittle has to go back to it. Navi says so there, and says where a shield is to be had if Link has none. He can walk back out for it.
- **Out on foot:** the same ring of old blocks stands at the dungeon's end of the passage, and leads back out behind the falls (`from_whorl`).
- **Out by the blue warp,** once the tenant is beaten: Link comes down on the path before the falls (`whorl_beaten`).
- In the village's own things and scripts, `whorl.tenant.beaten` says whether the dungeon is done, and `has slingshot` whether he found it. The first is what lets go of the water:

## What beating it changes

Something in the shell has been drinking the river. Before: the falls come down thin, brook and pond are murky and warm, the mill wheel creeps. A hoist stands under
the falls that ought to hold up a walkway high behind them (`behind`), and the thin water misses its paddles, so the walkway hangs straight down the rock and **the way up the Coil stops there**.

Once the tenant is dead and Link stands on the path before the falls, three things are shown in turn (`spring.luau`): the falls swell and strike the hoist's wheel; the walkway
is hauled up level; the brook by the mill runs clear, and its wheel picks up. After that Mott, Nobb, Dreb, Cobb, Sprake, Wenna, Mido, Saria, Fado and the girl by the falls have something
new to say, and six young snails have come out into the open. They do nobody any harm.

| To try it | |
|---|---|
| Before | `world.bat underfield --spawn whorl_beaten`, and `--spawn fungus` for the place where the way stops |
| The event | Beat the tenant: `world.bat underfield --spawn tenant --all-items`, then into the blue light |

The Whorl can still be played by itself (`world.bat whorl`). Underfield has a copy: make it again with `python workshop/make.py underfield whorl` after changing anything there.

## Ideas left over, for later

- **The mole's cellar.** The burrow under the smith's shed goes further down than the smith admits: blocks to push, a dark room where glow-worms are carried from hollow to hollow, and
  the mole himself, large and blind, made to run into his own props.
- **The mill's works.** The water runs warm, and the mill turns though nobody grinds. Three sluices change which wheels turn.
