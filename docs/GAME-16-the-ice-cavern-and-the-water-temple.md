# GAME-16: The Ice Cavern and the Water Temple

**Goal:** Phase 16 of the [roadmap](ROADMAP.md): adult Link finds Zora's Domain frozen, brings blue
fire and the Iron Boots out of the Ice Cavern, learns the Serenade of Water from Sheik, thaws King
Zora for the Zora Tunic, and clears the Water Temple: Ruto, the three water levels, Dark Link and
the Longshot, Morpha. The blue warp gives the Water Medallion and Lake Hylia fills again. Exit
(ROADMAP's outline): the Water Medallion.

**Status:** built whole 2026-12-25; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). The
phase starts from the preset `fire-medallion` (Phase 15's exit). Surveyed and decided under the
standing order ("just keep working through this list"): the recommended call taken on each point.

| # | Milestone | Status |
|---|---|---|
| 1 | Zora's Domain and Fountain as an adult, the Ice Cavern, the Serenade of Water | built (2026-12-25), the hand test owed |
| 2 | The Water Temple's set pieces, Ruto, the water levels, the Iron Boots | built (2026-12-25), the hand test owed |
| 3 | Dark Link and the Longshot | built (2026-12-25), the hand test owed |
| 4 | Morpha and the Water Medallion (the exit) | built (2026-12-25), the hand test owed |

Scripts: `scripts\run\game-water-temple.bat` (menu 205), `test-water-temple.bat` (206), `sandbox-water-temple.bat` (207).
[ADR 0104](adr/0104-the-ice-cavern-and-the-water-temple.md).

## The survey

Checked against the decomp and the original's pack: `ootx scene-info` on `ice_doukutu` (12 rooms),
`MIZUsin` (23 rooms), `MIZUsin_bs`, and the layers of `spot06`, `spot07` and `spot08` an adult meets.

| Scene | What was missing | Notes |
|---|---|---|
| `spot07` (Zora's Domain) | `En_Kz`'s adult half, `Bg_Ice_Shelter` | King Zora in red ice; blue fire melts it, he gives the Zora Tunic |
| `spot08` (Zora's Fountain) | `Bg_Spot08_Iceblock` | the floes that tip under Link, the iceberg |
| `ice_doukutu` (the Ice Cavern) | `Bg_Ice_Shelter`, `_Objects`, `_Shutter`, `_Turara`, `En_Ice_Hono`, `Bg_Haka_Sgami`, `En_Fz`, `En_Tubo_Trap`, `En_Xc` type 8 | the block room (5), the scythe's silver rupees (3), blue fire (5, 9, 11), the White Wolfos, the Iron Boots (7) |
| `MIZUsin` (the Water Temple) | `Bg_Mizu_Movebg`, `_Water`, `_Shutter`, `_Bwall`, `_Uzu`, `En_Stream`, `En_Sb`, `En_Ny`, `En_Ru2`, `En_Blkobj`, `En_Torch2` | the triforces are `En_Okarina_Tag` in rooms 0, 1 and 17 |
| `MIZUsin_bs` (Morpha's room) | `Boss_Mo` | one overlay, 3,900 lines with its collision tables |
| `spot06` (Lake Hylia) | `En_Xc` type 3; `Bg_Spot06_Objects`' adult half (missed here, built in GAME-18) | Sheik at the lake as it fills |
| `kenjyanoma` (the Chamber) | `En_Ru2` 0 (BACKLOG #110) | `CHAMBER_CS_WATER` |
| Link | the Iron and Hover Boots, `FLOOR_TYPE_5` ice | |

About 12,500 lines of C; Morpha 3,870 of them.

### The calls

- **Four milestones,** the enemies and Morpha by helpers in worktrees of their own.
- **`En_Ru2` whole:** her Water Trial and credits halves are the same functions; the scenes that call
  them are Phase 19's.
- **The Hover Boots go in with the Iron Boots:** the same switch in `Player_SetBootData`. Their chest
  is Phase 17's.
- **No fight is scripted,** nor the temple's route: its keys, levels and gates are the hand test's,
  from a start in each room.

## What was built

**Milestone 1**
- **The Ice Cavern's overlays** (`Bg_Ice_*`), whole: red ice in its five shapes, melted by blue fire;
  the ice block that slides; the bars; stalactites that fall or stand.
- **Blue fire** (`En_Ice_Hono`): on its pedestal, bottled, poured, its flames.
- **The enemies:** the Freezard, the flying pot, the spinning scythe.
- **Ice underfoot** and Link's sliding on it.
- **King Zora thawed;** the floes and the iceberg.
- **`En_Xc` type 8:** Sheik over the Iron Boots: the Serenade. One-points 3120, 3130, 4510.

**Milestone 2**
- **The Water Temple's overlays** (`Bg_Mizu_*`), whole: the water of every room that moves with it,
  the floating and hookshot platforms, the dragon statues, the gates, the walls to bomb, the whirl
  with `En_Stream`.
- **The Iron Boots:** Link sinks, walks the bottom, strikes with the sword and fires the hookshot
  under water. The Hover Boots' half with them.
- **Ruto** at the bottom, and up ahead. **The Shell Blade and the Spike.**

**Milestone 3**
- **Dark Link** (`En_Torch2`): Player's own update run for him on a pad that `En_Torch2` presses, as
  in the game. His room (`En_Blkobj`): the illusion, then the bare walls.

**Milestone 4**
- **Morpha:** the core, the tentacles, the water's surface, the wet spots, his title card.
- **The way out:** Lake Hylia by the blue warp, Ruto's medallion, Sheik and the lake filling.

**Shared:** the indoor limit on Link's speed (`R_RUN_SPEED_LIMIT` 500 where a room says so); the
texture scale of a shiny surface; a scene's draw parameters (`roomCtx.drawParams`).

**The presets** `ice-cavern`, `water-temple`, `water-longshot`, `water-boss-beaten`,
`water-medallion`. **The runs** `serenade`, `serenade-warp`, `water-ruto`, `water-level`,
`water-boss`, `water-medallion`.

## Results

- `water-medallion`: 4,197 frames from the heart to Link free at the full lake.
- Tests: `water_runs` 6, `ice_objects` 5, `mizu_objects` 7, `en_kz` 7, `en_xc` 15, `en_fz` 6,
  `en_sb` 6, `en_ny` 7, `en_tubo_trap` 5, `bg_haka_sgami` 3, `en_torch2` 6, `boss_mo` 20.
- Goldens: 26 new cases. 100 of the 498 earlier hashes changed, each proved
  ([golden/README.md](../golden/README.md)).
- Every actor of the Ice Cavern, the Water Temple and Morpha's room is ported.

## Corrections and findings

- **Shiny surfaces were a little off everywhere:** the texture coordinates of environment-mapped
  surfaces ignored `gSPTexture`'s scale, and `G_TEXTURE_GEN_LINEAR` was drawn as the other kind.
  Swords, medallions, bottles and the Spiritual Stones changed slightly with the fix.
- **Link ran too fast indoors:** the C lowers his speed limit to 5.0 in rooms of the indoor kind.
- **The swim's stroke starts over** when Link enters the water (`func_8083D36C` clears `unk_854`).
- **Ruto's meeting starts by x alone,** as in the C: Link anywhere at her -x, near enough, starts it.
- **A new save's Water Temple is full:** a new file sets the temple's switch 0x1E, so the water starts
  at its highest.
- **Dark Link appears only once the tree is out of view** and Link is far enough into the room.
- **`@bug (game)`s kept,** each in its module's docs: three of the bombable walls' colliders lie on
  the floor; a floe's roll takes a square for a distance; a moving Freezard never vanishes on
  touching Link; a burning Shell Blade's flames never show; Morpha's first ring has a list that is
  never drawn.

- **Corrected by [GAME-18](GAME-18-gerudo-valley-the-fortress-and-the-spirit-temple.md):** in this phase the adult's lake was never low, and the temple's gate
  couldn't be opened from outside: `Bg_Spot06_Objects`' adult half (the water, the gate's lock, the ice
  block) was a placeholder this survey didn't see. Built on 2026-12-26.

## Known gaps

- **No rumble** (BACKLOG #115): Dark Link, the gates, the water, Morpha.
- **The scythe seen only through the Lens of Truth** (Shadow Temple room 16) stays hidden until Phase
  17.
- **Morpha:** the tentacle's reflection keeps one scale (350; the C lets it breathe from 320 to 380);
  the highlights turn with the view.
- **Not carried over:** `BossMo_SfxTest` (debug).

## How to check

```
scripts\run\test-water-temple.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-water-temple.bat
```

## By hand

`scripts\run\game-water-temple.bat` (menu 205). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left (**blue fire** up to `boots`, the ocarina after), K C-Down (the hammer), L C-Right (the
ocarina; **the longshot** from `river` on), I C-Up, Enter Start (the boots are on the equipment page).

1. **`domain`**: the frozen Domain. **`king`**: blue fire on King Zora: the ice melts, his talk, the
   tunic.
2. **`fountain`**: the floes tip and sink under Link; the great iceberg; into the cavern.
3. **`cavern`**: the stalactites, standing and falling; ice underfoot. **`freezards`**: their breath
   (Link frozen), a chipped horn and head, the one that grows and slides at him, the hookshot on one.
4. **`scythe`**: its blow and its trail; the five silver rupees; the flying pot, broken on the shield.
5. **`map`**: blue fire into a bottle at the pedestal, then poured on the red ice before the chest.
6. **`block`**: the ice block slides until it strikes something; over the edge it comes back; the
   silver rupees from its top.
7. **`boots`**: the White Wolfos, the Iron Boots, Sheik, the Serenade. Then the Serenade anywhere:
   the warp to the lake.
8. **`lake`**: nearly dry; into what's left in the Iron Boots, the hookshot at the lock over the gate:
   it rises (since GAME-18). **Empty**: the temple's door and its first
   room: boots on, down; walk, strike and use the hookshot on the bottom; boots off, up; the Zora
   Tunic off: the timer.
9. **`ruto`**: her words, and up she goes.
10. **`triforce`**: Zelda's Lullaby at each of the three: the water moves, the platforms and torches
    with it.
11. **`platforms`**: the waterfall's hookshot platforms, going and coming. **`dragons`**: the crystal
    raises the water; the statues with their targets; the Like Like.
12. **`darklink`**: to the far door and back: he's at the tree. He mirrors Link, stands on a thrust
    sword, grows darker and stronger; the hammer; the end: the room without its illusion, the
    Longshot beyond.
13. **`river`**: the whirls and the current, the crystal by the gate. **`whirl`**: the great whirl
    and the dragon's mouth.
14. **`boulders`**, **`blocks`** (the walls to bomb, the block, the water that rises), **`jets`** (the
    boss key's way).
15. **The enemies on the way:** a Shell Blade (the thrust as it opens), a Spike (its thorns out and
    in, the rocks as it dies), a Stinger.
16. **`ramp`**: the blade traps on the slope, the boss's door.
17. **`boss`**: his intro; the core pulled out of the tentacle by the longshot, then the sword; caught
    (mash A and B); Din's Fire isn't in yet; the second tentacle after three hits; the core after Link
    under water. The tentacle's shine, the wet spots, the last drop. The sound throughout.
18. **`beaten`**: the heart, the warp, Ruto and the medallion, Sheik, the lake filling.
19. **Anything shiny** (swords, the medallions and stones on the pause menu, bottles): the highlight
    has moved a little; and Link's speed indoors.

## Phase 16's end (the exit review, 2026-12-25)

- **Exit met, headless:** the Water Medallion (`water-medallion`), the lake full, Link free.
- **Owed:** the whole phase's hand test.
- **Phase 17** (the Bottom of the Well and the Shadow Temple) starts from the preset
  `water-medallion`.
