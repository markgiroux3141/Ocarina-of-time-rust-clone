# GAME-20: breadth

**Goal:** Phase 20 of the [roadmap](ROADMAP.md): what the story passes by. Castle Town's and
Kakariko's games, the masks, every shop, the side quests, fishing, the last actors; and the gaps every
phase left for later: the pause menu's pages, the minimap, the lights' halos, Navi's hints, the rumble.
Exit (ROADMAP's outline): every actor ported, no placeholder left in the game.

**Status:** built whole 2026-12-26; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). Decided
under the standing order ("just keep working through this list"): the recommended call taken on each
point.

| # | Milestone | Status |
|---|---|---|
| 1 | The towns' games: the bowling alley, the shooting galleries, the treasure box shop | built (2026-12-26), the hand test owed |
| 2 | The masks and every shop | built (2026-12-26), the hand test owed |
| 3 | The side quests: Grog, Fado, the poe collector, the magic beans, the grottos | built (2026-12-26), the hand test owed |
| 4 | Fishing | built (2026-12-26), the hand test owed |
| 5 | The pause menu's pages, the minimap, the picture, Navi, the rumble | built (2026-12-26), the hand test owed |
| 6 | The last actors, and the gaps the earlier phases left (the exit) | built (2026-12-26), the hand test owed |

Scripts: `scripts\run\game-breadth.bat` (menu 217), `test-breadth.bat` (218).
[ADR 0108](adr/0108-breadth-and-the-last-gaps.md).

### The calls

- **No game is played by a script:** a debug start for each, tests from the C, and the hand test.
- **Every actor of the table,** the unused ones too: the game's editor shows them all.
- **The console's map select and logo stay out** (BACKLOG #114): the debug starts do more.

## What was built

**Milestone 1**
- **The Bombchu Bowling Alley:** the Bombchus themselves (over walls and ceilings, wherever the game
  has them), the two walls that fall, the cucco and the crawling things in the way, five prizes.
- **The shooting galleries,** the child's with the slingshot and the adult's with the bow: the ten
  rupees in their order, the count, the prizes.
- **The Treasure Box Shop:** the keys, the chests that hold one thing or the other, the Lens.

**Milestone 2**
- **The masks:** what everyone says to each (`z_face_reaction.c`'s table whole), borrowed, sold and paid
  back; the running man and the Bunny Hood; the Forest Stage and its judges; the Mask of Truth and the
  gossip stones.
- **Every shop:** the bazaars, the potion shops, the Bombchu shop, the Goron and Zora shops, and the
  empty shelves of a child without rupees.

**Milestone 3**
- **The trade sequence closed:** Cojiro to Grog, the Odd Potion to Fado for the saw.
- **The poe collector,** the card and the bottle for the tenth Big Poe.
- **The magic beans:** the seller, the ten soft soils, the plants, the lifts an adult rides.

**Milestone 4**
- **The fishing pond** as a child and as an adult: the cast, the lure, the bite, the fight, the catch,
  the weighing, the prizes, the loach, the sinking lure, the owner's cap.

**Milestone 5**
- **The pause menu:** the equipment page worn from, the quest page with its songs, the world map.
- **The minimap,** in the dungeons, the field and the towns.
- **The picture:** the lights' halos behind what hides them, Navi's sparkles, the signs' shadows, the
  pieces of a Poe's lantern, the noise in the Nocturne's shadow, the last five scenes' moving textures.
- **Navi:** her hints for a targeted enemy, the C-Up prompt, her arrow to an enemy before anyone else.
- **The rumble,** and the Stone of Agony near a secret.

**Milestone 6**
- **The last 13 actors:** the unused ones among them (the Arwing, the light box).
- **Twenty gaps** found by a pass over every module's notes: falling into a void costs a heart; the
  plain doors of five dungeons that take a key; snow over the Zoras' water as an adult; rain kept through
  an exit and cleared by a warp; flames under Link's feet on hot floors; the light out of a big chest;
  white rims on the doubled hearts; the red cross on a wrong note while a song is taught; two camera
  modes for climbs and towers, and the narrower view with one heart left; Ganondorf's flames as he rides.

**The presets** `town-games`, `adult-gallery`, `masks`, `masks-2`, `masks-3`, `mask-shop`, `mask-sold`,
`side-quests`, `beans`, `beanstalks`, `fishing`, `fishing-adult`, `fishing-late`.

## Results

- **429 of the 429 actors** in the table are ported ([COVERAGE](COVERAGE.md)).
- **The tests:** the whole workspace, 2,576 in 339 binaries, all pass.
- **The reference renders:** 650 hashes from 501 cases, the same over two runs. 260 of the 631 before
  are unchanged; the rest were looked through side by side, and each run's first difference traced to a
  change of this phase ([golden/README.md](../golden/README.md)). 19 cases are new.
- **The hand-test starts:** every start of the menu's scripts that names a spot was run and lands on a floor.

## Corrections and findings

Mistakes of earlier phases, found here and put right:

- **The same luck in every place.** The game seeds its random numbers from the clock each time a scene
  loads; ours began each scene from the same number. Played, it's the clock now; the tests, the stills
  and the scripted runs keep a number of their own (`SaveContext::play_seed`).
- **The masks' item numbers were wrong,** and no actor was told which one Link wears.
- **An angle rounded where the game cuts it off,** in the signs, the streams and the camera.
- **A followed route is luck.** Three scripted runs (the graveyard's, the meadow's, the castle's) stopped
  passing when something new drew a random number before them. They were looked at as a fault first:
  with other numbers they pass, so each has its number named.

- **Six hand-test starts dropped Link into nothing or onto the wrong floor:** the Fire Temple's `wall` and `pillar`,
  the Shadow Temple's `platforms` and `statue`, the Spirit Temple's `lift` and `bossdoor`. Two reference
  pictures had photographed such a fall, a third the entrance Link came back to. All moved.

From the C:

- **While a place's name shows, A only clears it** when there's something in reach.
- **An item offered as a talk ends** is in Link's hands on that very frame.

## Known gaps

- **No sound of the phase has been listened to,** nor anything compared with the console side by side.
- **Not seen in a picture yet:** a bowling wall falling, the prizes of the games, the catch in the pond,
  a beanstalk grown by the rain, the trade quest's mark on the map.
- **A few writes into a texture's memory** (BACKLOG #119), the debug map select (#114).

## How to check

```
scripts\run\test-breadth.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
```

## By hand

`scripts\run\game-breadth.bat` (menu 217). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left, K C-Down, L C-Right, I C-Up, Enter Start; what's on the C buttons is in the preset.

**The games**

1. **Empty** (the bowling alley): a whole game, won and lost; both walls falling; a Bombchu over a wall,
   a ceiling and an edge; one near a Wolfos or a Lizalfos elsewhere.
2. **`gallery`** and **`adultgallery`**: ten hits, eight or nine, fewer.
3. **`chests`**: the wrong chests, then with the Lens to the piece of heart.

**The masks and the shops**

4. **`maskshop`**: borrow, sell in Kakariko, pay back; without the rupees (thrown out); all four sold: the
   Mask of Truth. **`masksold`** starts at the paying.
5. **`masks`**: what people say; the Bunny Hood's ears while running. **`runningman`**: sold to him.
   **`stage`**, **`stage2`**: each mask at the Forest Stage.
6. **`bazaar`**, **`potions`**, **`bombchus`**, **`goronshop`**, **`zorashop`**: something bought in each,
   and something too dear.

**The side quests**

7. **`grog`**: Cojiro, the Odd Mushroom and its three minutes. Fado in the same clearing with the Odd
   Potion. **`poes`**: a Poe sold, then the tenth Big Poe and its bottle.
8. **`beans`**: bought and planted. **`beanstalks`**: each lift ridden; Epona through a plant; the Lost
   Woods' camera.

**The pond**

9. **`fishing`**, **`adultfishing`**: pay, cast, reel, wiggle the lure, hook one, land it: the camera and
   the words as it's held up; weighed (9 pounds a piece of heart, 13 the Golden Scale); kept or swapped;
   leaving with the rod. **`latefishing`**: a loach, the sinking lure, the owner's cap. The sounds: the
   reel, the rain, the stream.

**Everywhere**

10. **Navi:** C-Up at a targeted enemy; her arrow with an enemy and someone nearer.
11. **The picture:** torches' halos behind walls, Navi's sparkles, a sign's shadow and its cut pieces, a
    Poe's lantern breaking, the shadow over Kakariko in the Nocturne.
12. **The pause menu and the minimap** (their own row in the list).
13. **A pad with a motor:** hits, bombs, landings; the Stone of Agony near a hidden grotto.
14. **Medigoron's knife** and a bean from the seller: handed over right as the words end.

**The gaps closed**

15. **Falling into a void** in a dungeon: one heart. **A locked door** in the Fire Temple, with and
    without a key. **The hot floor** there. **A low ledge** with a floor just under Link's feet.
16. **Rain** in Kakariko: through an exit and back, then a warp out. **`snow`**: the Zoras' water frozen.
17. **Epona** through a bush, then standing (the music calms). **Ingo's rental**, dismounted: only the
    ocarina on the C buttons.
18. **A big chest's light. A wrong note** while a song is taught. **One heart left:** the view.
19. **The camera** on Zora's River's climbs and in the tower.
